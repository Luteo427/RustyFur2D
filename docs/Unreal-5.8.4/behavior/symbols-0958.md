# Записи 957001–958000

[По модулям](README.md) · [Предыдущий том](symbols-0957.md) · [Следующий том](symbols-0959.md)

<a id="sym-957001"></a>

## SMergeAssetPickerPanel::IsTempAssetSelected

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 139 · function

```
bool SMergeAssetPickerPanel::IsTempAssetSelected() const
```

AST · строки 139–143

```
141 Возвращает (SelectedAsset != nullptr) && (!SelectedAsset->IsAsset() ||(SelectedAsset->GetOutermost() == GetTransientPackage()) || SelectedAsset->GetPathName().StartsWith("/Temp/"))
```

<a id="sym-957002"></a>

## SMergeAssetPickerPanel::MakeAssetPicker

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 146 · function

```
TSharedRef<SWidget> SMergeAssetPickerPanel::MakeAssetPicker()
```

AST · строки 146–202

```
148 Объявляет — TSharedPtr<SButton> BrowseButton;
149 Операция — SAssignNew(BrowseButton, SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(FOnClicked::CreateSP(this, &SMergeAssetPickerPanel::OnBrowseToPickedAsset)) .ContentPadding(0) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Browse", "Show the selected asset in the content browser.")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.Search"))) ]
158 Вызывает BrowseButton->SetEnabled(TAttribute<bool>(this, &SMergeAssetPickerPanel::IsBrowseButtonEnabled))
160 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 0) .MaxWidth(150.0f) [ SAssignNew(AssetPicker, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2, 2, 2, 1)) .OnGetMenuContent(this, &SMergeAssetPickerPanel::MakeAssetPickerMenu) .ButtonContent() [ SNew(SBox).WidthOverride(150.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &SMergeAssetPickerPanel::GetAssetPickerTextValue) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(FOnClicked::CreateSP(this, &SMergeAssetPickerPanel::OnUseSelectedAssetClick)) .ContentPadding(1.f) .ToolTipText(NSLOCTEXT("GraphEditor", "ObjectGraphPin_Use", "Use content browser selection.")) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(1, 0) .VAlign(VAlign_Center) [ BrowseButton.ToSharedRef() ]
```

<a id="sym-957003"></a>

## SMergeAssetPickerPanel::GetAssetPickerTextValue

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 205 · function

```
FText SMergeAssetPickerPanel::GetAssetPickerTextValue() const
```

AST · строки 205–220

```
207 Объявляет — FText AssetPickerTitle = LOCTEXT("SelectAsset", "Select an Asset...");
208 Если (SelectedAsset != nullptr)
210   Если (UClass* BlueprintClass = SelectedAsset->GeneratedClass)
212     Записывает в AssetPickerTitle значение BlueprintClass->GetDisplayNameText()
214   Иначе
216     Записывает в AssetPickerTitle значение FText::FromString(SelectedAsset->GetName())
219 Возвращает AssetPickerTitle
```

<a id="sym-957004"></a>

## SMergeAssetPickerPanel::OnUseSelectedAssetClick

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 223 · function

```
FReply SMergeAssetPickerPanel::OnUseSelectedAssetClick()
```

AST · строки 223–234

```
225 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
227 Объявляет — UObject* SelectedObject = GEditor->GetSelectedObjects()->GetTop(AssetClass);
228 Если (SelectedObject != nullptr)
230   Вызывает ResetSelectedAsset(SelectedObject)
233 Возвращает FReply::Handled()
```

<a id="sym-957005"></a>

## SMergeAssetPickerPanel::ResetSelectedAsset

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 237 · function

```
void SMergeAssetPickerPanel::ResetSelectedAsset(const UObject * NewSelection)
```

AST · строки 237–245

```
239 Записывает в SelectedAsset значение Cast<UBlueprint>(NewSelection)
240 Вызывает OnAssetChanged.ExecuteIfBound(SelectedAsset)
243 Записывает в SelectedRevision значение FRevisionInfo::InvalidRevision()
244 Вызывает OnRevisionChanged.ExecuteIfBound(SelectedRevision)
```

<a id="sym-957006"></a>

## SMergeAssetPickerPanel::IsBrowseButtonEnabled

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 248 · function

```
bool SMergeAssetPickerPanel::IsBrowseButtonEnabled() const
```

AST · строки 248–251

```
250 Возвращает (SelectedAsset != nullptr)
```

<a id="sym-957007"></a>

## SMergeAssetPickerPanel::OnBrowseToPickedAsset

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 254 · function

```
FReply SMergeAssetPickerPanel::OnBrowseToPickedAsset()
```

AST · строки 254–265

```
256 Если (SelectedAsset != nullptr)
258   Объявляет — TArray<UObject*> BrowseObjects;
260   Вызывает BrowseObjects.Add(const_cast<UBlueprint*>(SelectedAsset))
262   Вызывает GEditor->SyncBrowserToObjects(BrowseObjects)
264 Возвращает FReply::Handled()
```

<a id="sym-957008"></a>

## SMergeAssetPickerPanel::MakeAssetPickerMenu

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 268 · function

```
TSharedRef<SWidget> SMergeAssetPickerPanel::MakeAssetPickerMenu()
```

AST · строки 268–290

```
270 Объявляет — FAssetPickerConfig AssetPickerConfig;
271 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(AssetClass->GetClassPathName())
272 Записывает в AssetPickerConfig.bAllowNullSelection значение true
273 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
274 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SMergeAssetPickerPanel::OnAssetSelected)
275 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
276 Записывает в AssetPickerConfig.bAllowDragging значение false
278 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
280 Возвращает SNew(SBox) .WidthOverride(300) .HeightOverride(300) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-957009"></a>

## SMergeAssetPickerPanel::OnAssetSelected

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 293 · function

```
void SMergeAssetPickerPanel::OnAssetSelected(FAssetData const & AssetData)
```

AST · строки 293–297

```
295 Вызывает AssetPicker->SetIsOpen(false)
296 Вызывает ResetSelectedAsset(AssetData.GetAsset())
```

<a id="sym-957010"></a>

## SMergeAssetPickerPanel::MakeRevisionPicker

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 300 · function

```
TSharedRef<SWidget> SMergeAssetPickerPanel::MakeRevisionPicker()
```

AST · строки 300–322

```
302 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2, 0) .MaxWidth(150.0f) [ SAssignNew(AssetPicker, SComboButton) .ButtonStyle(FAppStyle::Get(), "PropertyEditor.AssetComboStyle") .ContentPadding(FMargin(2, 2, 2, 1)) .OnGetMenuContent(this, &SMergeAssetPickerPanel::MakeRevisionPickerMenu) .ButtonContent() [ SNew(SBox).WidthOverride(150.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PropertyEditor.AssetClass") .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(this, &SMergeAssetPickerPanel::GetRevisionTextValue) ] ] ]
```

<a id="sym-957011"></a>

## SMergeAssetPickerPanel::GetRevisionTextValue

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 325 · function

```
FText SMergeAssetPickerPanel::GetRevisionTextValue() const
```

AST · строки 325–345

```
327 Объявляет — FText RevisionText = LOCTEXT("UnknownRevision", "Unknown Revision");
328 Если (SelectedAsset == nullptr)
330   Записывает в RevisionText значение LOCTEXT("PickRevision", "Pick a Revision...")
332 Иначе
332   Если (!SelectedRevision.Revision.IsEmpty())
334     Записывает в RevisionText значение FText::Format(LOCTEXT("RevisionNum", "Revision {0}"), FText::FromString(SelectedRevision.Revision))
336   Иначе
336     Если (!IsTempAssetSelected())
338       Записывает в RevisionText значение LOCTEXT("LocalRevision", "Local Copy")
340     Иначе
342       Записывает в RevisionText значение LOCTEXT("UnknownRevision", "Unknown Revision")
344 Возвращает RevisionText
```

<a id="sym-957012"></a>

## SMergeAssetPickerPanel::MakeRevisionPickerMenu

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 348 · function

```
TSharedRef<SWidget> SMergeAssetPickerPanel::MakeRevisionPickerMenu()
```

AST · строки 348–381

```
350 Если (SelectedAsset == nullptr)
352   Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(STextBlock).Text(LOCTEXT("SelectAssetFirst", "Select an asset first.")) ]
358 Иначе
358   Если (!IsTempAssetSelected())
360     Возвращает SNew(SBlueprintRevisionMenu, SelectedAsset) .bIncludeLocalRevision(true) .OnRevisionSelected(this, &SMergeAssetPickerPanel::OnRevisionSelected)
364   Иначе
366     Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection =*/true, /*CommandList =*/nullptr);
367     Вызывает MenuBuilder.BeginSection("RevisionSection", LOCTEXT("Revisions", "Revisions"))
369     Объявляет — FText const RevisionTooltip = LOCTEXT("UnknownRevisionTip", "The selected asset must be a temporary one created by the merge-tool (with this preordained revision).");
370     Вызывает MenuBuilder.AddMenuEntry(TAttribute<FText>(this, &SMergeAssetPickerPanel::GetRevisionTextValue), RevisionTooltip, FSlateIcon(), FUIAction())
373     Вызывает MenuBuilder.EndSection()
375     Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ MenuBuilder.MakeWidget() ]
```

<a id="sym-957013"></a>

## SMergeAssetPickerPanel::OnRevisionSelected

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 384 · function

```
void SMergeAssetPickerPanel::OnRevisionSelected(FRevisionInfo const & RevisionInfo)
```

AST · строки 384–388

```
386 Записывает в SelectedRevision значение RevisionInfo
387 Вызывает OnRevisionChanged.ExecuteIfBound(RevisionInfo)
```

<a id="sym-957014"></a>

## SMergeAssetPickerView::Construct

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 395 · function

```
void SMergeAssetPickerView::Construct(const FArguments InArgs,const FBlueprintMergeData & InData)
```

AST · строки 395–434

```
397 Записывает в MergeAssetSet[EMergeAssetId::MergeRemote].AssetName значение InData.BlueprintRemote->GetOutermost()->GetName()
398 Записывает в MergeAssetSet[EMergeAssetId::MergeRemote].Revision значение InData.RevisionRemote
399 Записывает в MergeAssetSet[EMergeAssetId::MergeBase].AssetName значение InData.BlueprintBase->GetOutermost()->GetName()
400 Записывает в MergeAssetSet[EMergeAssetId::MergeBase].Revision значение InData.RevisionBase
401 Записывает в MergeAssetSet[EMergeAssetId::MergeLocal].AssetName значение InData.BlueprintLocal->GetOutermost()->GetName()
402 Записывает в MergeAssetSet[EMergeAssetId::MergeLocal].Revision значение InData.RevisionLocal
404 Записывает в OnAssetChanged значение InArgs._OnAssetChanged
406 Операция — ChildSlot [ SNew(SSplitter) + SSplitter::Slot() [ SNew(SMergeAssetPickerPanel) .SelectedAsset(InData.BlueprintRemote) .RevisionInfo(InData.RevisionRemote) .OnRevisionChanged(this, &SMergeAssetPickerView::HandleRevisionChange, EMergeAssetId::MergeRemote) .OnAssetChanged(this, &SMergeAssetPickerView::HandleAssetChange, EMergeAssetId::MergeRemote) ] + SSplitter::Slot() [ SNew(SMergeAssetPickerPanel) .SelectedAsset(InData.BlueprintBase) .RevisionInfo(InData.RevisionBase) .OnRevisionChanged(this, &SMergeAssetPickerView::HandleRevisionChange, EMergeAssetId::MergeBase) .OnAssetChanged(this, &SMergeAssetPickerView::HandleAssetChange, EMergeAssetId::MergeBase) ] + SSplitter::Slot() [ SNew(SMergeAssetPickerPanel) .SelectedAsset(InData.BlueprintLocal) .RevisionInfo(InData.RevisionLocal) .OnRevisionChanged(this, &SMergeAssetPickerView::HandleRevisionChange, EMergeAssetId::MergeLocal) .OnAssetChanged(this, &SMergeAssetPickerView::HandleAssetChange, EMergeAssetId::MergeLocal) ] ]
```

<a id="sym-957015"></a>

## SMergeAssetPickerView::HandleAssetChange

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 437 · function

```
void SMergeAssetPickerView::HandleAssetChange(const UObject * NewAsset,EMergeAssetId::Type PanelId)
```

AST · строки 437–448

```
439 Если (NewAsset == nullptr)
441   Вызывает MergeAssetSet[PanelId].AssetName.Empty()
443 Иначе
445   Записывает в MergeAssetSet[PanelId].AssetName значение NewAsset->GetOutermost()->GetName()
447 Вызывает OnAssetChanged.ExecuteIfBound(PanelId, MergeAssetSet[PanelId])
```

<a id="sym-957016"></a>

## SMergeAssetPickerView::HandleRevisionChange

Source/Developer/Merge/Private/SMergeAssetPickerView.cpp, строка 451 · function

```
void SMergeAssetPickerView::HandleRevisionChange(const FRevisionInfo & NewRevision,EMergeAssetId::Type PanelId)
```

AST · строки 451–455

```
453 Записывает в MergeAssetSet[PanelId].Revision значение NewRevision
454 Вызывает OnAssetChanged.ExecuteIfBound(PanelId, MergeAssetSet[PanelId])
```

<a id="sym-957017"></a>

## SMergeAssetPickerView::SLATE_BEGIN_ARGS

Source/Developer/Merge/Private/SMergeAssetPickerView.h, строка 31 · function

```
SMergeAssetPickerView::SLATE_BEGIN_ARGS(SMergeAssetPickerView)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-957018"></a>

## SMergeAssetPickerView::SLATE_EVENT

Source/Developer/Merge/Private/SMergeAssetPickerView.h, строка 32 · prototype

```
SMergeAssetPickerView::SLATE_EVENT(FOnMergeAssetChanged,OnAssetChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-957019"></a>

## SMergeAssetPickerView::HandleAssetChange

Source/Developer/Merge/Private/SMergeAssetPickerView.h, строка 38 · prototype

```
void SMergeAssetPickerView::HandleAssetChange(const UObject * NewAsset,EMergeAssetId::Type PanelId)
```

[Разбор связанной реализации](symbols-0958.md#sym-957015)

<a id="sym-957020"></a>

## SMergeAssetPickerView::HandleRevisionChange

Source/Developer/Merge/Private/SMergeAssetPickerView.h, строка 39 · prototype

```
void SMergeAssetPickerView::HandleRevisionChange(const FRevisionInfo & NewRevision,EMergeAssetId::Type PanelId)
```

[Разбор связанной реализации](symbols-0958.md#sym-957016)

<a id="sym-957021"></a>

## SMergeDetailsView::Construct

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 8 · function

```
void SMergeDetailsView::Construct(const FArguments InArgs,const FBlueprintMergeData & InData,FOnMergeNodeSelected SelectionCallback,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutConflicts)
```

AST · строки 8–270

```
15 Записывает в Data значение InData
16 Записывает в CurrentMergeConflict значение INDEX_NONE
18 Объявляет — const UObject* RemoteCDO = DiffUtils::GetCDO(InData.BlueprintRemote);
19 Объявляет — const UObject* BaseCDO = DiffUtils::GetCDO(InData.BlueprintBase);
20 Объявляет — const UObject* LocalCDO = DiffUtils::GetCDO(InData.BlueprintLocal);
24 Вызывает DetailsViews.Add( FDetailsDiff(RemoteCDO ) )
30 Вызывает DetailsViews.Add( FDetailsDiff(BaseCDO) )
36 Вызывает DetailsViews.Add( FDetailsDiff(LocalCDO) )
41 Объявляет — TArray<FSingleObjectDiffEntry> RemoteDifferences;
42 Вызывает GetBaseDetails().DiffAgainst(GetRemoteDetails(), RemoteDifferences)
43 Объявляет — TArray<FSingleObjectDiffEntry> LocalDifferences;
44 Вызывает GetBaseDetails().DiffAgainst(GetLocalDetails(), LocalDifferences)
46 Объявляет — const auto GetPropertyNames = [](const TArray<FSingleObjectDiffEntry>& FromDifferences, TArray<FPropertySoftPath>& OutNames) { for (const auto& Entry : FromDifferences) { OutNames.Push(Entry.Identifier); } };
54 Объявляет — TArray<FPropertySoftPath> RemoteDifferingProperties;
55 Вызывает GetPropertyNames(RemoteDifferences, RemoteDifferingProperties)
56 Объявляет — TArray<FPropertySoftPath> LocalDifferingProperties;
57 Вызывает GetPropertyNames(LocalDifferences, LocalDifferingProperties)
59 Объявляет — FPropertySoftPathSet RemoteDifferingPropertiesSet(RemoteDifferingProperties);
60 Объявляет — FPropertySoftPathSet LocalDifferingPropertiesSet(LocalDifferingProperties);
61 Объявляет — FPropertySoftPathSet BaseDifferingPropertiesSet(RemoteDifferingPropertiesSet.Union(LocalDifferingPropertiesSet));
62 Записывает в MergeConflicts значение RemoteDifferingPropertiesSet.Intersect(LocalDifferingPropertiesSet).Array()
64 Объявляет — TArray<FPropertySoftPath> RemoteVisibleProperties = GetRemoteDetails().GetDisplayedProperties();
65 Объявляет — TArray<FPropertySoftPath> BaseVisibleProperties = GetBaseDetails().GetDisplayedProperties();
66 Объявляет — TArray<FPropertySoftPath> LocalVisibleProperties = GetLocalDetails().GetDisplayedProperties();
67 Объявляет — int IterRemote = 0;
68 Объявляет — int IterBase = 0;
69 Объявляет — int IterLocal = 0;
71 Объявляет — bool bDoneRemote = IterRemote == RemoteVisibleProperties.Num();
72 Объявляет — bool bDoneBase = IterBase == BaseVisibleProperties.Num();
73 Объявляет — bool bDoneLocal = IterLocal == LocalVisibleProperties.Num();
75 Объявляет — bool bAnyConflict = false;
77 Операция — struct FDiffPair { FPropertySoftPath Identifier; FText Label; bool bConflicted; }
84 Объявляет — const auto ProcessPotentialDifference = []( const FPropertySoftPath& PropertyIdentifier , TArray<FSingleObjectDiffEntry> const& InRemoteDifferences , TArray<FSingleObjectDiffEntry> const& InLocalDifferences , TArray< FDiffPair >& OutProcessedDifferences , bool& bOutAnyConflict ) { const FText RemoteLabel = NSLOCTEXT("SMergeDetailsView", "RemoteLabel", "Remote"); const FText LocalLabel = NSLOCTEXT("SMergeDetailsView", "LocalLabel", "Local"); const auto FindDiffering = [](TArray< FSingleObjectDiffEntry > const& InDifferences, const FPropertySoftPath& InPropertyIdentifier) -> const FSingleObjectDiffEntry* { for (const auto& Difference : InDifferences) { if (Difference.Identifier == InPropertyIdentifier) { return &Difference; } } return nullptr; }; const FSingleObjectDiffEntry* RemoteDiffering = FindDiffering(InRemoteDifferences, PropertyIdentifier); const FSingleObjectDiffEntry* LocalDiffering = FindDiffering(InLocalDifferences, PropertyIdentifier); if (RemoteDiffering && LocalDiffering) { // conflicting change: bOutAnyConflict = true; FText Label1 = DiffViewUtils::PropertyDiffMessage(*RemoteDiffering, RemoteLabel); FText Label2 = DiffViewUtils::PropertyDiffMessage(*LocalDiffering, LocalLabel); FText FinalLabel = FText::Format(NSLOCTEXT("SMergeDetailsView", "PropertyConflict", "Conflict: {0} and {1}"), Label1, Label2); FDiffPair Difference = { RemoteDiffering->Identifier, FinalLabel, true }; OutProcessedDifferences.Push(Difference); } else if (RemoteDiffering) { FText Label = DiffViewUtils::PropertyDiffMessage(*RemoteDiffering, RemoteLabel); FDiffPair Difference = { RemoteDiffering->Identifier, Label, false }; OutProcessedDifferences.Push(Difference); } else if (LocalDiffering) { FText Label = DiffViewUtils::PropertyDiffMessage(*LocalDiffering, LocalLabel); FDiffPair Difference = { LocalDiffering->Identifier, Label, false }; OutProcessedDifferences.Push(Difference); } };
142 Объявляет — const auto AddPropertiesOrdered = [](FPropertySoftPath const& Property, const FPropertySoftPathSet& InDifferingProperties, TArray<FPropertySoftPath>& ResultingProperties) { // contains check here is O(n), so we're needlessly n^2: if (!ResultingProperties.Contains(Property)) { if (InDifferingProperties.Contains(Property)) { ResultingProperties.Add(Property); } } };
154 Объявляет — TArray< FDiffPair > OrderedDifferences;
155 Цикл с условием — while( !bDoneRemote || !bDoneBase || !bDoneLocal )
157   Объявляет — bool bLocalMatchesBase = !bDoneLocal && !bDoneBase && BaseVisibleProperties[IterBase] == LocalVisibleProperties[IterLocal];
158   Объявляет — bool bRemoteMatchesBase = !bDoneRemote && !bDoneBase && BaseVisibleProperties[IterBase] == RemoteVisibleProperties[IterRemote];
160   Если ( (bRemoteMatchesBase && bLocalMatchesBase) || (bDoneLocal && bRemoteMatchesBase ) || (bDoneRemote && bLocalMatchesBase ) )
164     Вызывает ProcessPotentialDifference(BaseVisibleProperties[IterBase], RemoteDifferences, LocalDifferences, OrderedDifferences, bAnyConflict )
165     Вызывает AddPropertiesOrdered(BaseVisibleProperties[IterBase], BaseDifferingPropertiesSet, DifferingProperties)
167     Если (!bDoneLocal)
169       Операция — ++IterLocal
171     Если (!bDoneRemote)
173       Операция — ++IterRemote
175     Если (!bDoneBase )
177       Операция — ++IterBase
180   Иначе
180     Если ( !bDoneRemote && !bRemoteMatchesBase )
182       Вызывает ProcessPotentialDifference(RemoteVisibleProperties[IterRemote], RemoteDifferences, LocalDifferences, OrderedDifferences, bAnyConflict)
183       Вызывает AddPropertiesOrdered(RemoteVisibleProperties[IterRemote], RemoteDifferingPropertiesSet, DifferingProperties)
184       Операция — ++IterRemote
186     Иначе
186       Если ( !bDoneLocal && !bLocalMatchesBase )
188         Вызывает ProcessPotentialDifference(LocalVisibleProperties[IterLocal], RemoteDifferences, LocalDifferences, OrderedDifferences, bAnyConflict)
189         Вызывает AddPropertiesOrdered(LocalVisibleProperties[IterLocal], LocalDifferingPropertiesSet, DifferingProperties)
190         Операция — ++IterLocal
192       Иначе
192         Если ( bDoneLocal && bDoneRemote && !bDoneBase )
194           Операция — ++IterBase
197   Записывает в bDoneRemote значение IterRemote == RemoteVisibleProperties.Num()
198   Записывает в bDoneBase значение IterBase == BaseVisibleProperties.Num()
199   Записывает в bDoneLocal значение IterLocal == LocalVisibleProperties.Num()
202 Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
203 Если ( OrderedDifferences.Num() == 0 )
205   Вызывает Children.Push( FBlueprintDifferenceTreeEntry::NoDifferencesEntry() )
207 Иначе
209   Объявляет — const auto CreateDetailsMergeWidget = [](FDiffPair Entry) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(Entry.Label) .ColorAndOpacity(Entry.bConflicted ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs()); };
216   Объявляет — const auto FocusDetailsDifferenceEntry = []( FPropertySoftPath PropertyIdentifier, SMergeDetailsView* Parent, FOnMergeNodeSelected InSelectionCallback ) { InSelectionCallback.ExecuteIfBound(); Parent->HighlightDifference(PropertyIdentifier); };
222   Перебор — for( const auto& Difference : OrderedDifferences )
224     Объявляет — auto Entry = TSharedPtr<FBlueprintDifferenceTreeEntry>( new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused::CreateStatic(FocusDetailsDifferenceEntry, Difference.Identifier, this, SelectionCallback) , FGenerateDiffEntryWidget::CreateStatic(CreateDetailsMergeWidget, Difference) , TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> >() ) );
231     Вызывает Children.Push(Entry)
232     Вызывает OutRealDifferences.Push(Entry)
233     Если ( Difference.bConflicted )
235       Вызывает OutConflicts.Push(Entry)
240 Объявляет — const auto ForwardSelection = [](FOnMergeNodeSelected InSelectionCallback) { // This allows the owning control to focus the correct tab (or do whatever else it likes): InSelectionCallback.ExecuteIfBound(); };
246 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Category = FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge( NSLOCTEXT("FBlueprintDifferenceTreeEntry", "DefaultsLabel", "Defaults"), NSLOCTEXT("FBlueprintDifferenceTreeEntry", "DefaultsTooltip", "The list of changes made in the Defaults panel"), FOnDiffEntryFocused::CreateStatic(ForwardSelection, SelectionCallback), Children, RemoteDifferences.Num() != 0, LocalDifferences.Num() != 0, bAnyConflict);
251 Вызывает OutTreeEntries.Push(Category)
253 Записывает в CurrentDifference значение -1
255 Операция — ChildSlot[ SNew(SSplitter) + SSplitter::Slot() [ GetRemoteDetails().DetailsWidget() ] + SSplitter::Slot() [ GetBaseDetails().DetailsWidget() ] + SSplitter::Slot() [ GetLocalDetails().DetailsWidget() ] ]
```

<a id="sym-957022"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80102

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 47 · function

```
SMergeDetailsView::Construct::__anon4d7aeaf80102(const TArray<FSingleObjectDiffEntry>& FromDifferences, TArray<FPropertySoftPath>& OutNames)
```

Лямбда AST · строки 47–52

```
46 Захват лямбды — []
48 Перебор — for (const auto& Entry : FromDifferences)
50   Вызывает OutNames.Push(Entry.Identifier)
```

<a id="sym-957023"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80202

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 89 · function

```
SMergeDetailsView::Construct::__anon4d7aeaf80202( const FPropertySoftPath& PropertyIdentifier , TArray<FSingleObjectDiffEntry> const& InRemoteDifferences , TArray<FSingleObjectDiffEntry> const& InLocalDifferences , TArray< FDiffPair >& OutProcessedDifferences , bool& bOutAnyConflict )
```

Лямбда AST · строки 89–131

```
84 Захват лямбды — []
90 Объявляет — const FText RemoteLabel = NSLOCTEXT("SMergeDetailsView", "RemoteLabel", "Remote");
91 Объявляет — const FText LocalLabel = NSLOCTEXT("SMergeDetailsView", "LocalLabel", "Local");
93 Объявляет — const auto FindDiffering = [](TArray< FSingleObjectDiffEntry > const& InDifferences, const FPropertySoftPath& InPropertyIdentifier) -> const FSingleObjectDiffEntry* { for (const auto& Difference : InDifferences) { if (Difference.Identifier == InPropertyIdentifier) { return &Difference; } } return nullptr; };
105 Объявляет — const FSingleObjectDiffEntry* RemoteDiffering = FindDiffering(InRemoteDifferences, PropertyIdentifier);
106 Объявляет — const FSingleObjectDiffEntry* LocalDiffering = FindDiffering(InLocalDifferences, PropertyIdentifier);
107 Если (RemoteDiffering && LocalDiffering)
110   Записывает в bOutAnyConflict значение true
112   Объявляет — FText Label1 = DiffViewUtils::PropertyDiffMessage(*RemoteDiffering, RemoteLabel);
113   Объявляет — FText Label2 = DiffViewUtils::PropertyDiffMessage(*LocalDiffering, LocalLabel);
114   Объявляет — FText FinalLabel = FText::Format(NSLOCTEXT("SMergeDetailsView", "PropertyConflict", "Conflict: {0} and {1}"), Label1, Label2);
116   Объявляет — FDiffPair Difference = { RemoteDiffering->Identifier, FinalLabel, true };
117   Вызывает OutProcessedDifferences.Push(Difference)
119 Иначе
119   Если (RemoteDiffering)
121     Объявляет — FText Label = DiffViewUtils::PropertyDiffMessage(*RemoteDiffering, RemoteLabel);
122     Объявляет — FDiffPair Difference = { RemoteDiffering->Identifier, Label, false };
123     Вызывает OutProcessedDifferences.Push(Difference)
125   Иначе
125     Если (LocalDiffering)
127       Объявляет — FText Label = DiffViewUtils::PropertyDiffMessage(*LocalDiffering, LocalLabel);
128       Объявляет — FDiffPair Difference = { LocalDiffering->Identifier, Label, false };
129       Вызывает OutProcessedDifferences.Push(Difference)
```

<a id="sym-957024"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80202::__anon4d7aeaf80302

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 94 · function

```
const FSingleObjectDiffEntry * SMergeDetailsView::Construct::__anon4d7aeaf80202::__anon4d7aeaf80302(TArray< FSingleObjectDiffEntry > const& InDifferences, const FPropertySoftPath& InPropertyIdentifier)
```

Лямбда AST · строки 94–103

```
93 Захват лямбды — []
95 Перебор — for (const auto& Difference : InDifferences)
97   Если (Difference.Identifier == InPropertyIdentifier)
99     Возвращает &Difference
102 Возвращает nullptr
```

<a id="sym-957025"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80402

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 143 · function

```
SMergeDetailsView::Construct::__anon4d7aeaf80402(FPropertySoftPath const& Property, const FPropertySoftPathSet& InDifferingProperties, TArray<FPropertySoftPath>& ResultingProperties)
```

Лямбда AST · строки 143–152

```
142 Захват лямбды — []
145 Если (!ResultingProperties.Contains(Property))
147   Если (InDifferingProperties.Contains(Property))
149     Вызывает ResultingProperties.Add(Property)
```

<a id="sym-957026"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80502

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 210 · function

```
TSharedRef<SWidget> SMergeDetailsView::Construct::__anon4d7aeaf80502(FDiffPair Entry)
```

Лямбда AST · строки 210–214

```
209 Захват лямбды — []
211 Возвращает SNew(STextBlock) .Text(Entry.Label) .ColorAndOpacity(Entry.bConflicted ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs())
```

<a id="sym-957027"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80602

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 217 · function

```
SMergeDetailsView::Construct::__anon4d7aeaf80602( FPropertySoftPath PropertyIdentifier, SMergeDetailsView* Parent, FOnMergeNodeSelected InSelectionCallback )
```

Лямбда AST · строки 217–220

```
216 Захват лямбды — []
218 Вызывает InSelectionCallback.ExecuteIfBound()
219 Вызывает Parent->HighlightDifference(PropertyIdentifier)
```

<a id="sym-957028"></a>

## SMergeDetailsView::Construct::__anon4d7aeaf80702

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 241 · function

```
SMergeDetailsView::Construct::__anon4d7aeaf80702(FOnMergeNodeSelected InSelectionCallback)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — []
243 Вызывает InSelectionCallback.ExecuteIfBound()
```

<a id="sym-957029"></a>

## SMergeDetailsView::HighlightDifference

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 272 · function

```
void SMergeDetailsView::HighlightDifference(FPropertySoftPath Path)
```

AST · строки 272–278

```
274 Перебор — for (auto& DetailDiff : DetailsViews)
276   Вызывает DetailDiff.HighlightProperty(Path)
```

<a id="sym-957030"></a>

## SMergeDetailsView::GetRemoteDetails

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 280 · function

```
FDetailsDiff & SMergeDetailsView::GetRemoteDetails()
```

Возвращает результат индексирования DetailsViews значением EMergeParticipant::Remote. Проверка допустимости индекса внутри оператора [] зависит от типа DetailsViews.

Границы Ctags · строки 280–283

```
282 Возвращает DetailsViews[EMergeParticipant::Remote]
```

<a id="sym-957031"></a>

## SMergeDetailsView::GetBaseDetails

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 285 · function

```
FDetailsDiff & SMergeDetailsView::GetBaseDetails()
```

Возвращает результат индексирования DetailsViews значением EMergeParticipant::Base. Проверка допустимости индекса внутри оператора [] зависит от типа DetailsViews.

Границы Ctags · строки 285–288

```
287 Возвращает DetailsViews[EMergeParticipant::Base]
```

<a id="sym-957032"></a>

## SMergeDetailsView::GetLocalDetails

Source/Developer/Merge/Private/SMergeDetailsView.cpp, строка 290 · function

```
FDetailsDiff & SMergeDetailsView::GetLocalDetails()
```

Возвращает результат индексирования DetailsViews значением EMergeParticipant::Local. Проверка допустимости индекса внутри оператора [] зависит от типа DetailsViews.

Границы Ctags · строки 290–293

```
292 Возвращает DetailsViews[EMergeParticipant::Local]
```

<a id="sym-957033"></a>

## SMergeDetailsView::~SMergeDetailsView

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 14 · prototype

```
SMergeDetailsView::~SMergeDetailsView()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957034"></a>

## SMergeDetailsView::SLATE_BEGIN_ARGS

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 16 · function

```
SMergeDetailsView::SLATE_BEGIN_ARGS(SMergeDetailsView)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-957035"></a>

## SMergeDetailsView::SLATE_END_ARGS

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 18 · prototype

```
SMergeDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-957036"></a>

## SMergeDetailsView::HighlightDifference

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 27 · prototype

```
void SMergeDetailsView::HighlightDifference(FPropertySoftPath Path)
```

[Разбор связанной реализации](symbols-0958.md#sym-957029)

<a id="sym-957037"></a>

## SMergeDetailsView::GetRemoteDetails

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 28 · prototype

```
FDetailsDiff & SMergeDetailsView::GetRemoteDetails()
```

[Разбор связанной реализации](symbols-0958.md#sym-957030)

<a id="sym-957038"></a>

## SMergeDetailsView::GetBaseDetails

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 29 · prototype

```
FDetailsDiff & SMergeDetailsView::GetBaseDetails()
```

[Разбор связанной реализации](symbols-0958.md#sym-957031)

<a id="sym-957039"></a>

## SMergeDetailsView::GetLocalDetails

Source/Developer/Merge/Private/SMergeDetailsView.h, строка 30 · prototype

```
FDetailsDiff & SMergeDetailsView::GetLocalDetails()
```

[Разбор связанной реализации](symbols-0958.md#sym-957032)

<a id="sym-957040"></a>

## FBlueprintRevPair::FBlueprintRevPair

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 20 · function

```
FBlueprintRevPair::FBlueprintRevPair(const UBlueprint * InBlueprint,const FRevisionInfo & InRevData)
```

AST · строки 20–24

```
21 Инициализирует — : Blueprint(InBlueprint) , RevData(InRevData)
23 Пустое тело функции.
```

<a id="sym-957041"></a>

## FindGraphByPath

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 30 · function

```
UEdGraph * FindGraphByPath(UBlueprint const & FromBlueprint,const FString & GraphPath)
```

AST · строки 30–44

```
32 Объявляет — TArray<UEdGraph*> Graphs;
33 Вызывает FromBlueprint.GetAllGraphs(Graphs)
35 Перебор — for (UEdGraph* Graph : Graphs)
37   Объявляет — FString SearchGraphPath = FGraphDiffControl::GetGraphPath(Graph);
38   Если (SearchGraphPath.Equals(GraphPath))
40     Возвращает Graph
43 Возвращает nullptr
```

<a id="sym-957042"></a>

## GenerateDiffListItems

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 79 · function

```
TArray<FMergeGraphEntry> GenerateDiffListItems(const FBlueprintRevPair & RemoteBlueprint,const FBlueprintRevPair & BaseBlueprint,const FBlueprintRevPair & LocalBlueprint)
```

AST · строки 79–264

```
83 Объявляет — TMap< FString, UEdGraph* > RemoteGraphMap, BaseGraphMap, LocalGraphMap;
86 Объявляет — TSet< FString > AllGraphPaths;
88 Объявляет — TArray<UEdGraph*> GraphsRemote, GraphsBase, GraphsLocal;
89 Вызывает RemoteBlueprint.Blueprint->GetAllGraphs(GraphsRemote)
90 Вызывает BaseBlueprint.Blueprint->GetAllGraphs(GraphsBase)
91 Вызывает LocalBlueprint.Blueprint->GetAllGraphs(GraphsLocal)
93 Объявляет — const auto ToMap = [&AllGraphPaths](const TArray<UEdGraph*>& InList, TMap<FString, UEdGraph*>& OutMap) { for (UEdGraph* Graph : InList) { FString GraphPath = FGraphDiffControl::GetGraphPath(Graph); OutMap.Add(GraphPath, Graph); AllGraphPaths.Add(GraphPath); } };
103 Вызывает ToMap(GraphsRemote, RemoteGraphMap)
104 Вызывает ToMap(GraphsBase, BaseGraphMap)
105 Вызывает ToMap(GraphsLocal, LocalGraphMap)
108 Объявляет — TArray< FMergeGraphEntry > Ret;
110 Объявляет — const auto GenerateDifferences = [](UEdGraph* GraphNew, UEdGraph** GraphOld) { TArray<FDiffSingleResult> Results; FGraphDiffControl::DiffGraphs(GraphOld ? *GraphOld : nullptr, GraphNew, Results); Algo::SortBy(Results, [](const FDiffResultItem& Data) { return Data.Result.Diff; }); return Results; };
119 Перебор — for (const FString& GraphPath : AllGraphPaths)
121   Объявляет — TArray< FDiffSingleResult > RemoteDifferences;
122   Объявляет — TArray< FDiffSingleResult > LocalDifferences;
123   Объявляет — bool bExistsInRemote, bExistsInBase, bExistsInLocal;
125   Объявляет — FMergeGraphEntry GraphEntry;
126   Записывает в GraphEntry.GraphPath значение GraphPath
128   Объявляет — UEdGraph** RemoteGraph = RemoteGraphMap.Find(GraphPath);
129   Объявляет — UEdGraph** BaseGraph = BaseGraphMap.Find(GraphPath);
130   Объявляет — UEdGraph** LocalGraph = LocalGraphMap.Find(GraphPath);
132   Записывает в GraphEntry.bAnyConflics значение false
133   Записывает в GraphEntry.bExistsInRemote значение RemoteGraph != nullptr
134   Записывает в GraphEntry.bExistsInBase значение BaseGraph != nullptr
135   Записывает в GraphEntry.bExistsInLocal значение LocalGraph != nullptr
137   Если (RemoteGraph)
139     Записывает в RemoteDifferences значение GenerateDifferences(*RemoteGraph, BaseGraph)
142   Если (LocalGraph)
144     Записывает в LocalDifferences значение GenerateDifferences(*LocalGraph, BaseGraph)
150   Объявляет — TMap< const FDiffSingleResult*, const FDiffSingleResult*> ConflictMap;
152   Перебор — for (const auto& RemoteDifference : RemoteDifferences)
154     Объявляет — const FDiffSingleResult* ConflictingDifference = nullptr;
156     Перебор — for (const auto& LocalDifference : LocalDifferences)
158       Если (RemoteDifference.Node1 == LocalDifference.Node1)
160         Если (RemoteDifference.Diff == EDiffType::NODE_REMOVED || LocalDifference.Diff == EDiffType::NODE_REMOVED || RemoteDifference.Pin1 == LocalDifference.Pin1)
164           Записывает в ConflictingDifference значение &LocalDifference
165           Выходит из ближайшего цикла или switch — break;
168       Иначе
168         Если (RemoteDifference.Pin1 != nullptr && (RemoteDifference.Pin1 == LocalDifference.Pin1))
173           Записывает в ConflictingDifference значение &LocalDifference
174           Выходит из ближайшего цикла или switch — break;
178     Если (ConflictingDifference != nullptr)
181       Если (RemoteDifference.Diff == EDiffType::NODE_MOVED || RemoteDifference.Diff == EDiffType::NODE_COMMENT)
184         Переходит к следующей итерации — continue;
187       Вызывает ConflictMap.Add(&RemoteDifference, ConflictingDifference)
188       Вызывает ConflictMap.Add(ConflictingDifference, &RemoteDifference)
193   Перебор — for( const auto& Difference : RemoteDifferences )
195     Объявляет — FText Label;
197     Объявляет — const FDiffSingleResult** ConflictingDifference = ConflictMap.Find(&Difference);
199     Если ( ConflictingDifference )
201       Записывает в Label значение FText::Format( NSLOCTEXT("SMergeGraphView", "ConflictIdentifier", "CONFLICT: {0} conflicts with {1}" ), (*ConflictingDifference)->DisplayString, Difference.DisplayString )
203     Иначе
205       Записывает в Label значение Difference.DisplayString
208     Объявляет — FMergeGraphRowEntry NewEntry = { Label , Difference.OwningObjectPath , ConflictingDifference ? (*ConflictingDifference)->Node2 : nullptr /*UEdGraphNode* LocalNode*/ , Difference.Node1 /*UEdGraphNode* BaseNode*/ , Difference.Node2 /*UEdGraphNode* RemoteNode*/ , ConflictingDifference ? (*ConflictingDifference)->Pin2 : nullptr /*UEdGraphPin* LocalPin*/ , Difference.Pin1 /*UEdGraphPin* BasePin*/ , Difference.Pin2 /*UEdGraphPin* RemotePin*/ , Difference.GetDisplayColor() , ConflictingDifference ? true : false };
221     Обновляет GraphEntry.bAnyConflics операцией |= с NewEntry.bHasConflicts
222     Вызывает GraphEntry.Changes.Push( NewEntry )
225   Перебор — for (const auto& Difference : LocalDifferences)
227     Объявляет — FText Label;
229     Объявляет — const FDiffSingleResult** ConflictingDifference = ConflictMap.Find( &Difference );
231     Если (!ConflictingDifference)
233       Объявляет — FMergeGraphRowEntry NewEntry = { Difference.DisplayString , Difference.OwningObjectPath , Difference.Node2 /*UEdGraphNode* LocalNode*/ , Difference.Node1 /*UEdGraphNode* BaseNode*/ , nullptr , Difference.Pin2 /*UEdGraphPin* LocalPin*/ , Difference.Pin1 /*UEdGraphPin* BasePin*/ , nullptr , Difference.GetDisplayColor() , false };
246       Вызывает GraphEntry.Changes.Push(NewEntry)
250   Записывает в GraphEntry.bLocalDifferences значение LocalDifferences.Num() != 0
251   Записывает в GraphEntry.bRemoteDifferences значение RemoteDifferences.Num() != 0
254   Вызывает Ret.Add(GraphEntry)
256   Записывает в bExistsInRemote значение RemoteGraph != nullptr
257   Записывает в bExistsInBase значение BaseGraph != nullptr
258   Записывает в bExistsInLocal значение LocalGraph != nullptr
263 Возвращает Ret
```

<a id="sym-957043"></a>

## GenerateDiffListItems::__anonc18c04e40102

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 94 · function

```
GenerateDiffListItems::__anonc18c04e40102(const TArray<UEdGraph*>& InList, TMap<FString, UEdGraph*>& OutMap)
```

Лямбда AST · строки 94–102

```
93 Захват лямбды — [&AllGraphPaths]
95 Перебор — for (UEdGraph* Graph : InList)
97   Объявляет — FString GraphPath = FGraphDiffControl::GetGraphPath(Graph);
99   Вызывает OutMap.Add(GraphPath, Graph)
100   Вызывает AllGraphPaths.Add(GraphPath)
```

<a id="sym-957044"></a>

## GenerateDiffListItems::__anonc18c04e40202

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 111 · function

```
GenerateDiffListItems::__anonc18c04e40202(UEdGraph* GraphNew, UEdGraph** GraphOld)
```

Лямбда AST · строки 111–117

```
110 Захват лямбды — []
112 Объявляет — TArray<FDiffSingleResult> Results;
113 Вызывает FGraphDiffControl::DiffGraphs(GraphOld ? *GraphOld : nullptr, GraphNew, Results)
115 Вызывает Algo::SortBy(Results, [](const FDiffResultItem& Data) { return Data.Result.Diff; })
116 Возвращает Results
```

<a id="sym-957045"></a>

## GenerateDiffListItems::__anonc18c04e40202::__anonc18c04e40302

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 115 · function

```
GenerateDiffListItems::__anonc18c04e40202::__anonc18c04e40302(const FDiffResultItem& Data)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает Data.Result.Diff
```

<a id="sym-957046"></a>

## LockViews

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 266 · function

```
void LockViews(TArray<FDiffPanel> & Views,bool bAreLocked)
```

AST · строки 266–292

```
268 Перебор — for (auto& Panel : Views)
270   Объявляет — auto GraphEditor = Panel.GraphEditor.Pin();
271   Если (GraphEditor.IsValid())
274     Перебор — for (auto& OtherPanel : Views)
276       Объявляет — auto OtherGraphEditor = OtherPanel.GraphEditor.Pin();
277       Если (OtherGraphEditor.IsValid() && OtherGraphEditor != GraphEditor)
280         Если (bAreLocked)
282           Вызывает GraphEditor->LockToGraphEditor(OtherGraphEditor)
284         Иначе
286           Вызывает GraphEditor->UnlockFromGraphEditor(OtherGraphEditor)
```

<a id="sym-957047"></a>

## GetDiffPanelForNode

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 294 · function

```
FDiffPanel & GetDiffPanelForNode(const UEdGraphNode & Node,TArray<FDiffPanel> & Panels)
```

Границы Ctags · строки 294–310

```
296 Перебор — for (auto& Panel : Panels)
298   Объявляет — auto GraphEditor = Panel.GraphEditor.Pin();
299   Если (GraphEditor.IsValid())
301     Если (Node.GetGraph() == GraphEditor->GetCurrentGraph())
303       Возвращает Panel
307 Вызывает checkf(false, TEXT("Looking for node %s but it cannot be found in provided panels"), *Node.GetName())
308 Объявляет — static FDiffPanel Default;
309 Возвращает Default
```

<a id="sym-957048"></a>

## SMergeGraphView::Construct

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 312 · function

```
void SMergeGraphView::Construct(const FArguments InArgs,const FBlueprintMergeData & InData,FOnMergeNodeSelected SelectionCallback,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutConflicts)
```

AST · строки 312–514

```
320 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
323 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(MajorTab)
325 Вызывает TabManager->RegisterTabSpawner(MergeGraphTabId, FOnSpawnTab::CreateRaw(this, &SMergeGraphView::CreateGraphDiffViews)) .SetDisplayName(LOCTEXT("MergeGraphsTabTitle", "Graphs")) .SetTooltipText(LOCTEXT("MergeGraphsTooltipText", "Differences in the various graphs present in the blueprint"))
330 Вызывает TabManager->RegisterTabSpawner(MergeMyBluerpintTabId, FOnSpawnTab::CreateRaw(this, &SMergeGraphView::CreateMyBlueprintsViews)) .SetDisplayName(LOCTEXT("MergeMyBlueprintTabTitle", "My Blueprint")) .SetTooltipText(LOCTEXT("MergeMyBlueprintTooltipText", "Differences in the 'My Blueprints' attributes of the blueprint"))
335 Записывает в Data значение InData
336 Записывает в bViewsAreLocked значение true
338 Объявляет — TArray<FBlueprintRevPair> BlueprintsForDisplay;
340 Вызывает BlueprintsForDisplay.Add(FBlueprintRevPair(InData.BlueprintRemote, InData.RevisionRemote))
342 Вызывает BlueprintsForDisplay.Add(FBlueprintRevPair(InData.BlueprintBase, InData.RevisionBase))
344 Вызывает BlueprintsForDisplay.Add(FBlueprintRevPair(InData.BlueprintLocal, FRevisionInfo()))
346 Объявляет — const TSharedRef<FTabManager::FLayout> DefaultLayout = FTabManager::NewLayout("BlueprintMerge_Layout_v1") ->AddArea ( FTabManager::NewPrimaryArea() ->Split ( FTabManager::NewStack() ->AddTab(MergeMyBluerpintTabId, ETabState::OpenedTab) ->AddTab(MergeGraphTabId, ETabState::OpenedTab) ) );
358 Цикл — for (int32 i = 0; i < EMergeParticipant::Max_None; ++i)
360   Вызывает DiffPanels.Add(FDiffPanel())
361   Объявляет — FDiffPanel& NewPanel = DiffPanels[i];
362   Записывает в NewPanel.Blueprint значение BlueprintsForDisplay[i].Blueprint
363   Записывает в NewPanel.RevisionInfo значение BlueprintsForDisplay[i].RevData
364   Записывает в NewPanel.bShowAssetName значение false
367 Объявляет — auto GraphPanelContainer = TabManager->RestoreFrom(DefaultLayout, TSharedPtr<SWindow>()).ToSharedRef();
369 Перебор — for (auto& Panel : DiffPanels )
371   Вызывает Panel.InitializeDiffPanel()
374 Объявляет — auto DetailsPanelContainer = SNew(SSplitter);
375 Перебор — for( auto& Panel : DiffPanels )
377   Операция — DetailsPanelContainer->AddSlot() [ Panel.GetDetailsWidget() ]
383 Записывает в Differences значение TSharedPtr< TArray< FMergeGraphEntry > >( new TArray< FMergeGraphEntry >( GenerateDiffListItems(BlueprintsForDisplay[EMergeParticipant::Remote] , BlueprintsForDisplay[EMergeParticipant::Base] , BlueprintsForDisplay[EMergeParticipant::Local]) ) )
388 Перебор — for( const auto& Difference : *Differences)
390   Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
391   Перебор — for( const auto& Change : Difference.Changes )
393     Объявляет — const auto ChangeWidget = [](FText Label, FLinearColor Color) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(Label) .ColorAndOpacity(Color); };
400     Объявляет — const auto SelectGraphNode = [](FOnMergeNodeSelected InSelectionCallback, FMergeGraphRowEntry DiffEntry, SMergeGraphView* Parent) { InSelectionCallback.ExecuteIfBound(); Parent->HighlightEntry( DiffEntry ); };
406     Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused::CreateStatic(SelectGraphNode, SelectionCallback, Change, this) , FGenerateDiffEntryWidget::CreateStatic(ChangeWidget, Change.Label, Change.DisplayColor ) , TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> >() ));
411     Вызывает Children.Push(Entry)
412     Вызывает OutRealDifferences.Push(Entry)
413     Если ( Change.LocalNode && Change.RemoteNode )
415       Вызывает OutConflicts.Push(Entry)
419   Объявляет — const auto Widget = []( const FMergeGraphEntry* InDifference ) -> TSharedRef<SWidget> { // blue indicates added, red indicates changed, yellow indicates removed, white indicates no change: const auto ComputeColor = [](const bool bAnyConflicts, const bool bAnyDifferences) -> FLinearColor { if( bAnyConflicts ) { return DiffViewUtils::Conflicting(); } else if( bAnyDifferences ) { return DiffViewUtils::Differs(); } return DiffViewUtils::Identical(); }; const auto Box = [](bool bIsPresent, FLinearColor Color) -> SHorizontalBox::FSlot::FSlotArguments { return MoveTemp(SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .MaxWidth(8.0f) [ SNew(SImage) .ColorAndOpacity(Color) .Image(bIsPresent ? FAppStyle::GetBrush("BlueprintDif.HasGraph") : FAppStyle::GetBrush("BlueprintDif.MissingGraph")) ]); }; FLinearColor RemoteColor = ComputeColor(InDifference->bAnyConflics, InDifference->bRemoteDifferences); FLinearColor BaseColor = ComputeColor(InDifference->bAnyConflics, false); FLinearColor LocalColor = ComputeColor(InDifference->bAnyConflics, InDifference->bLocalDifferences); FLinearColor TextColor = ComputeColor(InDifference->bAnyConflics, InDifference->bLocalDifferences || InDifference->bRemoteDifferences); FString DisplayString = InDifference->GraphPath; int32 PeriodIndex = INDEX_NONE; if (DisplayString.FindLastChar('.', PeriodIndex)) { DisplayString.MidInline(PeriodIndex + 1, MAX_int32, EAllowShrinking::No); } return SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity( TextColor ) .Text(FText::FromString(DisplayString)) ] + DiffViewUtils::Box(InDifference->bExistsInRemote, RemoteColor) + DiffViewUtils::Box(InDifference->bExistsInBase, BaseColor) + DiffViewUtils::Box(InDifference->bExistsInLocal, LocalColor); };
473   Объявляет — const auto FocusGraph = [](FOnMergeNodeSelected InSelectionCallback, SMergeGraphView* Parent, FString GraphPath) { InSelectionCallback.ExecuteIfBound(); Parent->FocusGraph( GraphPath ); };
479   Если ( Children.Num() == 0 )
481     Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
484   Вызывает OutTreeEntries.Push( TSharedPtr<FBlueprintDifferenceTreeEntry>(new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused::CreateStatic(FocusGraph, SelectionCallback, this, Difference.GraphPath) , FGenerateDiffEntryWidget::CreateStatic(Widget, &Difference) , Children )) )
493 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(0.9f) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(.8f) [ GraphPanelContainer ] + SSplitter::Slot() .Value(.2f) [ DetailsPanelContainer ] ] ]
```

<a id="sym-957049"></a>

## SMergeGraphView::Construct::__anonc18c04e40402

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 394 · function

```
TSharedRef<SWidget> SMergeGraphView::Construct::__anonc18c04e40402(FText Label, FLinearColor Color)
```

Лямбда AST · строки 394–398

```
393 Захват лямбды — []
395 Возвращает SNew(STextBlock) .Text(Label) .ColorAndOpacity(Color)
```

<a id="sym-957050"></a>

## SMergeGraphView::Construct::__anonc18c04e40502

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 401 · function

```
SMergeGraphView::Construct::__anonc18c04e40502(FOnMergeNodeSelected InSelectionCallback, FMergeGraphRowEntry DiffEntry, SMergeGraphView* Parent)
```

Лямбда AST · строки 401–404

```
400 Захват лямбды — []
402 Вызывает InSelectionCallback.ExecuteIfBound()
403 Вызывает Parent->HighlightEntry( DiffEntry )
```

<a id="sym-957051"></a>

## SMergeGraphView::Construct::__anonc18c04e40602

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 420 · function

```
TSharedRef<SWidget> SMergeGraphView::Construct::__anonc18c04e40602( const FMergeGraphEntry* InDifference )
```

Лямбда AST · строки 420–471

```
419 Захват лямбды — []
422 Объявляет — const auto ComputeColor = [](const bool bAnyConflicts, const bool bAnyDifferences) -> FLinearColor { if( bAnyConflicts ) { return DiffViewUtils::Conflicting(); } else if( bAnyDifferences ) { return DiffViewUtils::Differs(); } return DiffViewUtils::Identical(); };
435 Объявляет — const auto Box = [](bool bIsPresent, FLinearColor Color) -> SHorizontalBox::FSlot::FSlotArguments { return MoveTemp(SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .MaxWidth(8.0f) [ SNew(SImage) .ColorAndOpacity(Color) .Image(bIsPresent ? FAppStyle::GetBrush("BlueprintDif.HasGraph") : FAppStyle::GetBrush("BlueprintDif.MissingGraph")) ]); };
449 Объявляет — FLinearColor RemoteColor = ComputeColor(InDifference->bAnyConflics, InDifference->bRemoteDifferences);
450 Объявляет — FLinearColor BaseColor = ComputeColor(InDifference->bAnyConflics, false);
451 Объявляет — FLinearColor LocalColor = ComputeColor(InDifference->bAnyConflics, InDifference->bLocalDifferences);
452 Объявляет — FLinearColor TextColor = ComputeColor(InDifference->bAnyConflics, InDifference->bLocalDifferences || InDifference->bRemoteDifferences);
454 Объявляет — FString DisplayString = InDifference->GraphPath;
455 Объявляет — int32 PeriodIndex = INDEX_NONE;
456 Если (DisplayString.FindLastChar('.', PeriodIndex))
458   Вызывает DisplayString.MidInline(PeriodIndex + 1, MAX_int32, EAllowShrinking::No)
461 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity( TextColor ) .Text(FText::FromString(DisplayString)) ] + DiffViewUtils::Box(InDifference->bExistsInRemote, RemoteColor) + DiffViewUtils::Box(InDifference->bExistsInBase, BaseColor) + DiffViewUtils::Box(InDifference->bExistsInLocal, LocalColor)
```

<a id="sym-957052"></a>

## SMergeGraphView::Construct::__anonc18c04e40602::__anonc18c04e40702

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 423 · function

```
FLinearColor SMergeGraphView::Construct::__anonc18c04e40602::__anonc18c04e40702(const bool bAnyConflicts, const bool bAnyDifferences)
```

Лямбда AST · строки 423–433

```
422 Захват лямбды — []
424 Если ( bAnyConflicts )
426   Возвращает DiffViewUtils::Conflicting()
428 Иначе
428   Если ( bAnyDifferences )
430     Возвращает DiffViewUtils::Differs()
432 Возвращает DiffViewUtils::Identical()
```

<a id="sym-957053"></a>

## SMergeGraphView::Construct::__anonc18c04e40602::__anonc18c04e40802

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 436 · function

```
SHorizontalBox::FSlot::FSlotArguments SMergeGraphView::Construct::__anonc18c04e40602::__anonc18c04e40802(bool bIsPresent, FLinearColor Color)
```

Лямбда AST · строки 436–447

```
435 Захват лямбды — []
437 Возвращает MoveTemp(SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .MaxWidth(8.0f) [ SNew(SImage) .ColorAndOpacity(Color) .Image(bIsPresent ? FAppStyle::GetBrush("BlueprintDif.HasGraph") : FAppStyle::GetBrush("BlueprintDif.MissingGraph")) ])
```

<a id="sym-957054"></a>

## SMergeGraphView::Construct::__anonc18c04e40902

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 474 · function

```
SMergeGraphView::Construct::__anonc18c04e40902(FOnMergeNodeSelected InSelectionCallback, SMergeGraphView* Parent, FString GraphPath)
```

Лямбда AST · строки 474–477

```
473 Захват лямбды — []
475 Вызывает InSelectionCallback.ExecuteIfBound()
476 Вызывает Parent->FocusGraph( GraphPath )
```

<a id="sym-957055"></a>

## SMergeGraphView::FocusGraph

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 516 · function

```
void SMergeGraphView::FocusGraph(const FString & GraphPath)
```

AST · строки 516–527

```
518 Объявляет — UEdGraph* GraphRemote = FindGraphByPath(*GetRemotePanel().Blueprint, GraphPath);
519 Объявляет — UEdGraph* GraphBase = FindGraphByPath(*GetBasePanel().Blueprint, GraphPath);
520 Объявляет — UEdGraph* GraphLocal = FindGraphByPath(*GetLocalPanel().Blueprint, GraphPath);
522 Вызывает GetBasePanel().GeneratePanel(GraphBase, nullptr)
523 Вызывает GetRemotePanel().GeneratePanel(GraphRemote, GraphBase)
524 Вызывает GetLocalPanel().GeneratePanel(GraphLocal, GraphBase)
526 Вызывает LockViews(DiffPanels, bViewsAreLocked)
```

<a id="sym-957056"></a>

## SMergeGraphView::HighlightEntry

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 529 · function

```
void SMergeGraphView::HighlightEntry(const struct FMergeGraphRowEntry & Conflict)
```

AST · строки 529–550

```
531 Вызывает FocusGraph(Conflict.GraphPath)
533 Объявляет — const auto FocusPinOrNode = [this]( UEdGraphPin* Pin, UEdGraphNode* Node ) { if (Pin) { // then look for the diff panel and focus on the change: GetDiffPanelForNode(*Pin->GetOwningNode(), DiffPanels).FocusDiff(*Pin); } else if (Node) { GetDiffPanelForNode(*Node, DiffPanels).FocusDiff(*Node); } };
547 Вызывает FocusPinOrNode(Conflict.RemotePin, Conflict.RemoteNode)
548 Вызывает FocusPinOrNode(Conflict.LocalPin, Conflict.LocalNode)
549 Вызывает FocusPinOrNode(Conflict.BasePin, Conflict.BaseNode)
```

<a id="sym-957057"></a>

## SMergeGraphView::HighlightEntry::__anonc18c04e40a02

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 534 · function

```
SMergeGraphView::HighlightEntry::__anonc18c04e40a02( UEdGraphPin* Pin, UEdGraphNode* Node )
```

Лямбда AST · строки 534–544

```
533 Захват лямбды — [this]
535 Если (Pin)
538   Вызывает GetDiffPanelForNode(*Pin->GetOwningNode(), DiffPanels).FocusDiff(*Pin)
540 Иначе
540   Если (Node)
542     Вызывает GetDiffPanelForNode(*Node, DiffPanels).FocusDiff(*Node)
```

<a id="sym-957058"></a>

## SMergeGraphView::CreateGraphDiffViews

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 552 · function

```
TSharedRef<SDockTab> SMergeGraphView::CreateGraphDiffViews(const FSpawnTabArgs & Args)
```

AST · строки 552–571

```
554 Объявляет — auto PanelContainer = SNew(SSplitter);
555 Перебор — for (auto& Panel : DiffPanels)
557   Операция — PanelContainer->AddSlot() [ SAssignNew(Panel.GraphEditorBox, SBox) .VAlign(VAlign_Fill) [ SBlueprintDiff::DefaultEmptyPanel() ] ]
567 Возвращает SNew(SDockTab) [ PanelContainer ]
```

<a id="sym-957059"></a>

## SMergeGraphView::CreateMyBlueprintsViews

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 573 · function

```
TSharedRef<SDockTab> SMergeGraphView::CreateMyBlueprintsViews(const FSpawnTabArgs & Args)
```

AST · строки 573–588

```
575 Объявляет — auto PanelContainer = SNew(SSplitter);
576 Перебор — for (auto& Panel : DiffPanels)
578   Операция — PanelContainer->AddSlot() [ Panel.GenerateMyBlueprintWidget() ]
584 Возвращает SNew(SDockTab) [ PanelContainer ]
```

<a id="sym-957060"></a>

## SMergeGraphView::OnToggleLockView

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 590 · function

```
FReply SMergeGraphView::OnToggleLockView()
```

AST · строки 590–596

```
592 Записывает в bViewsAreLocked значение !bViewsAreLocked
594 Вызывает LockViews(DiffPanels, bViewsAreLocked)
595 Возвращает FReply::Handled()
```

<a id="sym-957061"></a>

## SMergeGraphView::GetLockViewImage

Source/Developer/Merge/Private/SMergeGraphView.cpp, строка 598 · function

```
const FSlateBrush * SMergeGraphView::GetLockViewImage() const
```

AST · строки 598–601

```
600 Возвращает bViewsAreLocked ? FAppStyle::GetBrush("Icons.Lock") : FAppStyle::GetBrush("Icons.Unlock")
```

<a id="sym-957062"></a>

## SMergeGraphView::SLATE_BEGIN_ARGS

Source/Developer/Merge/Private/SMergeGraphView.h, строка 17 · function

```
SMergeGraphView::SLATE_BEGIN_ARGS(SMergeGraphView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-957063"></a>

## SMergeGraphView::SLATE_END_ARGS

Source/Developer/Merge/Private/SMergeGraphView.h, строка 18 · prototype

```
SMergeGraphView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-957064"></a>

## SMergeGraphView::FocusGraph

Source/Developer/Merge/Private/SMergeGraphView.h, строка 28 · prototype

```
void SMergeGraphView::FocusGraph(const FString & GraphPath)
```

[Разбор связанной реализации](symbols-0958.md#sym-957055)

Комментарий исходника

```
Helper functions and event handlers:
```

<a id="sym-957065"></a>

## SMergeGraphView::HighlightEntry

Source/Developer/Merge/Private/SMergeGraphView.h, строка 29 · prototype

```
void SMergeGraphView::HighlightEntry(const struct FMergeGraphRowEntry & Conflict)
```

[Разбор связанной реализации](symbols-0958.md#sym-957056)

<a id="sym-957066"></a>

## SMergeGraphView::HasNoDifferences

Source/Developer/Merge/Private/SMergeGraphView.h, строка 30 · prototype

```
bool SMergeGraphView::HasNoDifferences() const
```

Реализация для этой записи пока не установлена.

<a id="sym-957067"></a>

## SMergeGraphView::CreateGraphDiffViews

Source/Developer/Merge/Private/SMergeGraphView.h, строка 32 · prototype

```
TSharedRef<SDockTab> SMergeGraphView::CreateGraphDiffViews(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0958.md#sym-957058)

<a id="sym-957068"></a>

## SMergeGraphView::CreateMyBlueprintsViews

Source/Developer/Merge/Private/SMergeGraphView.h, строка 33 · prototype

```
TSharedRef<SDockTab> SMergeGraphView::CreateMyBlueprintsViews(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0958.md#sym-957059)

<a id="sym-957069"></a>

## SMergeGraphView::GetRemotePanel

Source/Developer/Merge/Private/SMergeGraphView.h, строка 35 · function

```
FDiffPanel & SMergeGraphView::GetRemotePanel()
```

Возвращает результат индексирования DiffPanels значением EMergeParticipant::Remote. Проверка допустимости индекса внутри оператора [] зависит от типа DiffPanels.

Границы Ctags · строки 35–35

```
35 Возвращает DiffPanels[EMergeParticipant::Remote]
```

<a id="sym-957070"></a>

## SMergeGraphView::GetBasePanel

Source/Developer/Merge/Private/SMergeGraphView.h, строка 36 · function

```
FDiffPanel & SMergeGraphView::GetBasePanel()
```

Возвращает результат индексирования DiffPanels значением EMergeParticipant::Base. Проверка допустимости индекса внутри оператора [] зависит от типа DiffPanels.

Границы Ctags · строки 36–36

```
36 Возвращает DiffPanels[EMergeParticipant::Base]
```

<a id="sym-957071"></a>

## SMergeGraphView::GetLocalPanel

Source/Developer/Merge/Private/SMergeGraphView.h, строка 37 · function

```
FDiffPanel & SMergeGraphView::GetLocalPanel()
```

Возвращает результат индексирования DiffPanels значением EMergeParticipant::Local. Проверка допустимости индекса внутри оператора [] зависит от типа DiffPanels.

Границы Ctags · строки 37–37

```
37 Возвращает DiffPanels[EMergeParticipant::Local]
```

<a id="sym-957072"></a>

## SMergeGraphView::OnToggleLockView

Source/Developer/Merge/Private/SMergeGraphView.h, строка 39 · prototype

```
FReply SMergeGraphView::OnToggleLockView()
```

[Разбор связанной реализации](symbols-0958.md#sym-957060)

<a id="sym-957073"></a>

## SMergeGraphView::GetLockViewImage

Source/Developer/Merge/Private/SMergeGraphView.h, строка 40 · prototype

```
const FSlateBrush * SMergeGraphView::GetLockViewImage() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957061)

<a id="sym-957074"></a>

## SMergeTreeView::Construct

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 8 · function

```
void SMergeTreeView::Construct(const FArguments InArgs,const FBlueprintMergeData & InData,FOnMergeNodeSelected SelectionCallback,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutConflicts)
```

AST · строки 8–268

```
15 Записывает в Data значение InData
16 Записывает в CurrentDifference значение -1
17 Записывает в CurrentMergeConflict значение -1
22 Вызывает SCSViews.Push( MakeShareable(new FSCSDiff(InData.BlueprintRemote)) )
28 Вызывает SCSViews.Push( MakeShareable(new FSCSDiff(InData.BlueprintBase)) )
34 Вызывает SCSViews.Push( MakeShareable(new FSCSDiff(InData.BlueprintLocal)) )
39 Объявляет — TArray< FSCSResolvedIdentifier > RemoteHierarchy = GetRemoteView()->GetDisplayedHierarchy();
40 Объявляет — TArray< FSCSResolvedIdentifier > BaseHierarchy = GetBaseView()->GetDisplayedHierarchy();
41 Объявляет — TArray< FSCSResolvedIdentifier > LocalHierarchy = GetLocalView()->GetDisplayedHierarchy();
43 Объявляет — FSCSDiffRoot RemoteDifferingProperties;
44 Вызывает DiffUtils::CompareUnrelatedSCS(InData.BlueprintBase, BaseHierarchy, InData.BlueprintRemote, RemoteHierarchy, RemoteDifferingProperties )
45 Объявляет — FSCSDiffRoot LocalDifferingProperties;
46 Вызывает DiffUtils::CompareUnrelatedSCS(InData.BlueprintBase, BaseHierarchy, InData.BlueprintLocal, LocalHierarchy, LocalDifferingProperties)
48 Записывает в DifferingProperties значение RemoteDifferingProperties
49 Вызывает DifferingProperties.Entries.Append( LocalDifferingProperties.Entries )
51 Операция — struct FSCSDiffPair { const FSCSDiffEntry* Local; const FSCSDiffEntry* Remote; }
56 Объявляет — TArray < FSCSDiffPair > ConflictingDifferences;
70 Объявляет — const auto SortTreePredicate = []( const FSCSDiffEntry& A, const FSCSDiffEntry& B ) { int32 Idx = 0; const TArray<int32>& ATreeAddress = A.TreeIdentifier.TreeLocation; const TArray<int32>& BTreeAddress = B.TreeIdentifier.TreeLocation; while(true) { if( !ATreeAddress.IsValidIndex(Idx) ) { // A has a shorter address, show it first: return true; } else if( !BTreeAddress.IsValidIndex(Idx) ) { // B has a shorter address, show it first: return false; } else if( ATreeAddress[Idx] < BTreeAddress[Idx] ) { // A has a lower index, show it first: return true; } else if( ATreeAddress[Idx] > BTreeAddress[Idx] ) { // B has a lower index, show it first: return false; } else { // tie, go to the next level of the tree: ++Idx; } } };
105 Вызывает RemoteDifferingProperties.Entries.Sort(SortTreePredicate)
106 Вызывает LocalDifferingProperties.Entries.Sort(SortTreePredicate)
108 Объявляет — const FText RemoteLabel = NSLOCTEXT("SMergeTreeView", "RemoteLabel", "Remote");
109 Объявляет — const FText LocalLabel = NSLOCTEXT("SMergeTreeView", "LocalLabel", "Local");
111 Операция — struct FSCSMergeEntry { FText Label; FSCSIdentifier Identifier; FPropertySoftPath PropertyIdentifier; bool bConflicted; }
119 Объявляет — TArray<FSCSMergeEntry> Entries;
120 Объявляет — bool bAnyConflict = false;
121 Объявляет — int RemoteIter = 0;
122 Объявляет — int LocalIter = 0;
123 Цикл с условием — while( RemoteIter != RemoteDifferingProperties.Entries.Num() || LocalIter != LocalDifferingProperties.Entries.Num() )
126   Если (RemoteIter != RemoteDifferingProperties.Entries.Num() && LocalIter != LocalDifferingProperties.Entries.Num())
130     Объявляет — const FSCSDiffEntry& Remote = RemoteDifferingProperties.Entries[RemoteIter];
131     Объявляет — const FSCSDiffEntry& Local = LocalDifferingProperties.Entries[LocalIter];
132     Если ( Remote.TreeIdentifier == Local.TreeIdentifier)
134       Объявляет — bool bConflicting = true;
136       Если ( Remote.DiffType == ETreeDiffType::NODE_PROPERTY_CHANGED && Local.DiffType == ETreeDiffType::NODE_PROPERTY_CHANGED )
140         Записывает в bConflicting значение Remote.PropertyDiff.Identifier == Local.PropertyDiff.Identifier
143       Если ( bConflicting )
145         Записывает в bAnyConflict значение true
147         Объявляет — FSCSMergeEntry Entry = { FText::Format(NSLOCTEXT("SMergeTreeView", "ConflictIdentifier", "CONFLICT: {0} conflicts with {1}"), DiffViewUtils::SCSDiffMessage(Remote, RemoteLabel), DiffViewUtils::SCSDiffMessage(Local, LocalLabel)), Remote.TreeIdentifier, Remote.DiffType == ETreeDiffType::NODE_PROPERTY_CHANGED ? Remote.PropertyDiff.Identifier : Local.PropertyDiff.Identifier, true };
156         Вызывает Entries.Push( Entry )
158         Операция — ++RemoteIter
159         Операция — ++LocalIter
160         Переходит к следующей итерации — continue;
167   Объявляет — const FSCSDiffEntry* Remote = RemoteIter != RemoteDifferingProperties.Entries.Num() ? &RemoteDifferingProperties.Entries[RemoteIter] : nullptr;
168   Объявляет — const FSCSDiffEntry* Local = LocalIter != LocalDifferingProperties.Entries.Num() ? &LocalDifferingProperties.Entries[LocalIter] : nullptr;
170   Если ( Local && ( !Remote || SortTreePredicate( *Local, *Remote ) ) )
172     Объявляет — FSCSMergeEntry Entry = { DiffViewUtils::SCSDiffMessage(*Local, LocalLabel), Local->TreeIdentifier, Local->PropertyDiff.Identifier, false };
179     Вызывает Entries.Push( Entry )
181     Операция — ++LocalIter
183   Иначе
185     Объявляет — FSCSMergeEntry Entry = { DiffViewUtils::SCSDiffMessage(*Remote, RemoteLabel), Remote->TreeIdentifier, Remote->PropertyDiff.Identifier, false };
192     Вызывает Entries.Push( Entry )
194     Операция — ++RemoteIter
198 Объявляет — const auto CreateSCSMergeWidget = [](FSCSMergeEntry Entry) -> TSharedRef<SWidget> { return SNew(STextBlock) .Text(Entry.Label) .ColorAndOpacity(Entry.bConflicted ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs()); };
205 Объявляет — const auto FocusSCSDifferenceEntry = [](FSCSMergeEntry Entry, SMergeTreeView* Parent, FOnMergeNodeSelected InSelectionCallback) { InSelectionCallback.ExecuteIfBound(); Parent->HighlightDifference(Entry.Identifier, Entry.PropertyIdentifier); };
211 Объявляет — TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> > Children;
212 Перебор — for ( const auto& Difference : Entries )
214   Объявляет — auto Entry = TSharedPtr<FBlueprintDifferenceTreeEntry>( new FBlueprintDifferenceTreeEntry( FOnDiffEntryFocused::CreateStatic(FocusSCSDifferenceEntry, Difference, this, SelectionCallback) , FGenerateDiffEntryWidget::CreateStatic(CreateSCSMergeWidget, Difference) , TArray< TSharedPtr<FBlueprintDifferenceTreeEntry> >() ) );
221   Вызывает Children.Push(Entry)
222   Вызывает OutRealDifferences.Push(Entry)
223   Если ( Difference.bConflicted )
225     Вызывает OutConflicts.Push(Entry)
229 Вызывает DifferingProperties.Entries.Sort(SortTreePredicate)
231 Объявляет — const auto ForwardSelection = [](FOnMergeNodeSelected InSelectionCallback) { // This allows the owning control to focus the correct tab (or do whatever else it likes): InSelectionCallback.ExecuteIfBound(); };
237 Объявляет — const bool bHasDiffferences = Children.Num() != 0;
238 Если ( !bHasDiffferences )
240   Вызывает Children.Push( FBlueprintDifferenceTreeEntry::NoDifferencesEntry() )
243 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Category = FBlueprintDifferenceTreeEntry::CreateCategoryEntryForMerge( NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SCSLabel", "Components"), NSLOCTEXT("FBlueprintDifferenceTreeEntry", "SCSTooltip", "The list of changes made in the Components panel"), FOnDiffEntryFocused::CreateStatic(ForwardSelection, SelectionCallback), Children, RemoteDifferingProperties.Entries.Num() != 0, LocalDifferingProperties.Entries.Num() != 0, bAnyConflict);
251 Вызывает OutTreeEntries.Push(Category)
253 Операция — ChildSlot[ SNew(SSplitter) + SSplitter::Slot() [ GetRemoteView()->TreeWidget() ] + SSplitter::Slot() [ GetBaseView()->TreeWidget() ] + SSplitter::Slot() [ GetLocalView()->TreeWidget() ] ]
```

<a id="sym-957075"></a>

## SMergeTreeView::Construct::__anonba0be9e20102

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 71 · function

```
SMergeTreeView::Construct::__anonba0be9e20102( const FSCSDiffEntry& A, const FSCSDiffEntry& B )
```

Лямбда AST · строки 71–103

```
70 Захват лямбды — []
72 Объявляет — int32 Idx = 0;
73 Объявляет — const TArray<int32>& ATreeAddress = A.TreeIdentifier.TreeLocation;
74 Объявляет — const TArray<int32>& BTreeAddress = B.TreeIdentifier.TreeLocation;
75 Цикл с условием — while(true)
77   Если ( !ATreeAddress.IsValidIndex(Idx) )
80     Возвращает true
82   Иначе
82     Если ( !BTreeAddress.IsValidIndex(Idx) )
85       Возвращает false
87     Иначе
87       Если ( ATreeAddress[Idx] < BTreeAddress[Idx] )
90         Возвращает true
92       Иначе
92         Если ( ATreeAddress[Idx] > BTreeAddress[Idx] )
95           Возвращает false
97         Иначе
100           Операция — ++Idx
```

<a id="sym-957076"></a>

## SMergeTreeView::Construct::__anonba0be9e20202

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 199 · function

```
TSharedRef<SWidget> SMergeTreeView::Construct::__anonba0be9e20202(FSCSMergeEntry Entry)
```

Лямбда AST · строки 199–203

```
198 Захват лямбды — []
200 Возвращает SNew(STextBlock) .Text(Entry.Label) .ColorAndOpacity(Entry.bConflicted ? DiffViewUtils::Conflicting() : DiffViewUtils::Differs())
```

<a id="sym-957077"></a>

## SMergeTreeView::Construct::__anonba0be9e20302

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 206 · function

```
SMergeTreeView::Construct::__anonba0be9e20302(FSCSMergeEntry Entry, SMergeTreeView* Parent, FOnMergeNodeSelected InSelectionCallback)
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — []
207 Вызывает InSelectionCallback.ExecuteIfBound()
208 Вызывает Parent->HighlightDifference(Entry.Identifier, Entry.PropertyIdentifier)
```

<a id="sym-957078"></a>

## SMergeTreeView::Construct::__anonba0be9e20402

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 232 · function

```
SMergeTreeView::Construct::__anonba0be9e20402(FOnMergeNodeSelected InSelectionCallback)
```

Лямбда AST · строки 232–235

```
231 Захват лямбды — []
234 Вызывает InSelectionCallback.ExecuteIfBound()
```

<a id="sym-957079"></a>

## SMergeTreeView::HighlightDifference

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 270 · function

```
void SMergeTreeView::HighlightDifference(FSCSIdentifier TreeIdentifier,FPropertySoftPath Property)
```

AST · строки 270–276

```
272 Перебор — for (auto& View : SCSViews)
274   Вызывает View->HighlightProperty(TreeIdentifier.Name, Property)
```

<a id="sym-957080"></a>

## SMergeTreeView::GetRemoteView

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 278 · function

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetRemoteView()
```

Возвращает результат индексирования SCSViews значением EMergeParticipant::Remote. Проверка допустимости индекса внутри оператора [] зависит от типа SCSViews.

Границы Ctags · строки 278–281

```
280 Возвращает SCSViews[EMergeParticipant::Remote]
```

<a id="sym-957081"></a>

## SMergeTreeView::GetBaseView

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 283 · function

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetBaseView()
```

Возвращает результат индексирования SCSViews значением EMergeParticipant::Base. Проверка допустимости индекса внутри оператора [] зависит от типа SCSViews.

Границы Ctags · строки 283–286

```
285 Возвращает SCSViews[EMergeParticipant::Base]
```

<a id="sym-957082"></a>

## SMergeTreeView::GetLocalView

Source/Developer/Merge/Private/SMergeTreeView.cpp, строка 288 · function

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetLocalView()
```

Возвращает результат индексирования SCSViews значением EMergeParticipant::Local. Проверка допустимости индекса внутри оператора [] зависит от типа SCSViews.

Границы Ctags · строки 288–291

```
290 Возвращает SCSViews[EMergeParticipant::Local]
```

<a id="sym-957083"></a>

## SMergeTreeView::~SMergeTreeView

Source/Developer/Merge/Private/SMergeTreeView.h, строка 15 · prototype

```
SMergeTreeView::~SMergeTreeView()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957084"></a>

## SMergeTreeView::SLATE_BEGIN_ARGS

Source/Developer/Merge/Private/SMergeTreeView.h, строка 17 · function

```
SMergeTreeView::SLATE_BEGIN_ARGS(SMergeTreeView)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-957085"></a>

## SMergeTreeView::SLATE_END_ARGS

Source/Developer/Merge/Private/SMergeTreeView.h, строка 19 · prototype

```
SMergeTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-957086"></a>

## SMergeTreeView::HighlightDifference

Source/Developer/Merge/Private/SMergeTreeView.h, строка 28 · prototype

```
void SMergeTreeView::HighlightDifference(FSCSIdentifier VarName,FPropertySoftPath Property)
```

[Разбор связанной реализации](symbols-0958.md#sym-957079)

<a id="sym-957087"></a>

## SMergeTreeView::GetRemoteView

Source/Developer/Merge/Private/SMergeTreeView.h, строка 30 · prototype

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetRemoteView()
```

[Разбор связанной реализации](symbols-0958.md#sym-957080)

<a id="sym-957088"></a>

## SMergeTreeView::GetBaseView

Source/Developer/Merge/Private/SMergeTreeView.h, строка 31 · prototype

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetBaseView()
```

[Разбор связанной реализации](symbols-0958.md#sym-957081)

<a id="sym-957089"></a>

## SMergeTreeView::GetLocalView

Source/Developer/Merge/Private/SMergeTreeView.h, строка 32 · prototype

```
TSharedRef<FSCSDiff> & SMergeTreeView::GetLocalView()
```

[Разбор связанной реализации](symbols-0958.md#sym-957082)

<a id="sym-957090"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/Merge/Public/Merge.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnMergeResolved,UPackage *,EMergeResult::Type)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMergeResolved,UPackage *,EMergeResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-957091"></a>

## IMerge::Get

Source/Developer/Merge/Public/Merge.h, строка 36 · function

```
IMerge & IMerge::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает FModuleManager::LoadModuleChecked< IMerge >( "Merge" )
```

<a id="sym-957092"></a>

## IMerge::IsAvailable

Source/Developer/Merge/Public/Merge.h, строка 46 · function

```
bool IMerge::IsAvailable()
```

AST · строки 46–49

```
48 Возвращает FModuleManager::Get().IsModuleLoaded( "Merge" )
```

<a id="sym-957093"></a>

## IMerge::GenerateMergeWidget

Source/Developer/Merge/Public/Merge.h, строка 56 · prototype

```
TSharedPtr<class SDockTab> IMerge::GenerateMergeWidget(const UBlueprint & Object,TSharedRef<class FBlueprintEditor> Editor)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957094"></a>

## IMerge::GenerateMergeWidget

Source/Developer/Merge/Public/Merge.h, строка 57 · prototype

```
TSharedPtr<class SDockTab> IMerge::GenerateMergeWidget(const UBlueprint * BaseBlueprint,const UBlueprint * RemoteBlueprint,const UBlueprint * LocalBlueprint,const FOnMergeResolved & MergeResolutionCallback,TSharedRef<class FBlueprintEditor> Editor)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957095"></a>

## IMerge::PendingMerge

Source/Developer/Merge/Public/Merge.h, строка 62 · prototype

```
bool IMerge::PendingMerge(const UBlueprint & BlueprintObj) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957096"></a>

## FMeshBoneReductionModule::StartupModule

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 26 · prototype

```
void FMeshBoneReductionModule::StartupModule()
```

[Разбор связанной реализации](symbols-0958.md#sym-957116)

Комментарий исходника

```
IModuleInterface interface.
```

<a id="sym-957097"></a>

## FMeshBoneReductionModule::ShutdownModule

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 27 · prototype

```
void FMeshBoneReductionModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0958.md#sym-957117)

<a id="sym-957098"></a>

## FMeshBoneReductionModule::GetMeshBoneReductionInterface

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 30 · prototype

```
class:IMeshBoneReduction * FMeshBoneReductionModule::GetMeshBoneReductionInterface()
```

[Разбор связанной реализации](symbols-0958.md#sym-957118)

Комментарий исходника

```
IMeshBoneReductionModule interface.
```

<a id="sym-957099"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshBoneReduction,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-957100"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 34 · prototype

```
IMPLEMENT_MODULE(FMeshBoneReductionModule,MeshBoneReduction)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-957101"></a>

## FMeshBoneReduction::~FMeshBoneReduction

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 40 · function

```
FMeshBoneReduction::~FMeshBoneReduction()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-957102"></a>

## FMeshBoneReduction::EnsureChildrenPresents

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 44 · function

```
void FMeshBoneReduction::EnsureChildrenPresents(int32 BoneIndex,const TArray<FMeshBoneInfo> & RefBoneInfo,TArray<int32> & OutBoneIndicesToRemove)
```

AST · строки 44–55

```
47 Цикл — for (int32 ChildBoneIndex = 0; ChildBoneIndex < static_cast<int32>( RefBoneInfo.Num()); ++ChildBoneIndex)
49   Если (RefBoneInfo[ChildBoneIndex].ParentIndex == BoneIndex)
51     Вызывает OutBoneIndicesToRemove.AddUnique(ChildBoneIndex)
52     Вызывает EnsureChildrenPresents(ChildBoneIndex, RefBoneInfo, OutBoneIndicesToRemove)
```

<a id="sym-957103"></a>

## FMeshBoneReduction::GetBoneReductionData

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 57 · function

```
bool FMeshBoneReduction::GetBoneReductionData(const USkeletalMesh * SkeletalMesh,int32 DesiredLOD,TMap<FBoneIndexType,FBoneIndexType> & OutBonesToReplace,const TArray<FName> * BoneNamesToRemove=nullptr)
```

AST · строки 57–135

```
59 Если (!SkeletalMesh)
61   Возвращает false
64 Если (!SkeletalMesh->IsValidLODIndex(DesiredLOD))
66   Возвращает false
69 Объявляет — const TArray<FMeshBoneInfo> & RefBoneInfo = SkeletalMesh->GetRefSkeleton().GetRawRefBoneInfo();
70 Объявляет — TArray<int32> BoneIndicesToRemove;
76 Объявляет — const TArray<FName>& BonesToRemoveSetting = [BoneNamesToRemove, SkeletalMesh, DesiredLOD]() { if (BoneNamesToRemove) { return *BoneNamesToRemove; } else { TArray<FName> RetrievedNames; const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(DesiredLOD); for (const FBoneReference& BoneReference : LODInfo->BonesToRemove) { RetrievedNames.AddUnique(BoneReference.BoneName); } RetrievedNames.Remove(NAME_None); return RetrievedNames; } }();
97 Цикл — for (int32 Index = 0; Index < BonesToRemoveSetting.Num(); ++Index)
99   Если (BonesToRemoveSetting[Index] != NAME_None)
101     Объявляет — int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindRawBoneIndex(BonesToRemoveSetting[Index]);
104     Если (BoneIndex > 0)
106       Вызывает BoneIndicesToRemove.AddUnique(BoneIndex)
108       Вызывает EnsureChildrenPresents(BoneIndex, RefBoneInfo, BoneIndicesToRemove)
115 Если (BoneIndicesToRemove.Num() <= 0)
117   Возвращает false
121 Цикл — for (int32 Index = 0; Index < BoneIndicesToRemove.Num(); ++Index)
123   Объявляет — int32 BoneIndex = BoneIndicesToRemove[Index];
124   Объявляет — int32 ParentIndex = RefBoneInfo[BoneIndex].ParentIndex;
126   Цикл с условием — while (BoneIndicesToRemove.Contains(ParentIndex))
128     Записывает в ParentIndex значение RefBoneInfo[ParentIndex].ParentIndex
131   Вызывает OutBonesToReplace.Add(IntCastChecked<FBoneIndexType>(BoneIndex), IntCastChecked<FBoneIndexType>(ParentIndex))
134 Возвращает ( OutBonesToReplace.Num() > 0 )
```

<a id="sym-957104"></a>

## FMeshBoneReduction::GetBoneReductionData::__anon89524e800102

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 77 · function

```
FMeshBoneReduction::GetBoneReductionData::__anon89524e800102()
```

Лямбда AST · строки 77–94

```
76 Захват лямбды — [BoneNamesToRemove, SkeletalMesh, DesiredLOD]
78 Если (BoneNamesToRemove)
80   Возвращает *BoneNamesToRemove
82 Иначе
84   Объявляет — TArray<FName> RetrievedNames;
85   Объявляет — const FSkeletalMeshLODInfo* LODInfo = SkeletalMesh->GetLODInfo(DesiredLOD);
86   Перебор — for (const FBoneReference& BoneReference : LODInfo->BonesToRemove)
88     Вызывает RetrievedNames.AddUnique(BoneReference.BoneName)
90   Вызывает RetrievedNames.Remove(NAME_None)
92   Возвращает RetrievedNames
```

<a id="sym-957105"></a>

## FMeshBoneReduction::FixUpSectionBoneMaps

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 137 · function

```
void FMeshBoneReduction::FixUpSectionBoneMaps(FSkelMeshSection & Section,const TMap<FBoneIndexType,FBoneIndexType> & BonesToRepair,TMap<FName,FImportedSkinWeightProfileData> & SkinWeightProfiles)
```

AST · строки 137–279

```
142 Объявляет — const int32 FBoneIndexTypeMax = 65536;
143 Объявляет — TMap<FBoneIndexType, FBoneIndexType> BoneMapRemapTable;
145 Объявляет — int32 BoneMapSize = Section.BoneMap.Num();
146 Объявляет — int32 AdjustIndex=0;
148 Цикл — for (int32 BoneMapIndex=0; BoneMapIndex < BoneMapSize; ++BoneMapIndex )
151   Объявляет — const FBoneIndexType* ParentBoneIndex = BonesToRepair.Find(Section.BoneMap[BoneMapIndex]);
152   Если ( ParentBoneIndex )
155     Вызывает check (*ParentBoneIndex!=INDEX_NONE)
158     Объявляет — int32 ParentBoneMapIndex = Section.BoneMap.Find(*ParentBoneIndex);
161     Если (ParentBoneMapIndex != INDEX_NONE)
164       Если (ParentBoneMapIndex > BoneMapIndex)
166         Операция — --ParentBoneMapIndex
170       Вызывает Section.BoneMap.RemoveAt(BoneMapIndex)
172     Иначе
176       Вызывает Section.BoneMap.RemoveAt(BoneMapIndex)
177       Записывает в ParentBoneMapIndex значение Section.BoneMap.Add(*ParentBoneIndex)
181     Цикл — for (auto Iter = BoneMapRemapTable.CreateIterator(); Iter; ++Iter)
183       Объявляет — FBoneIndexType& Value = Iter.Value();
185       Вызывает check (Value != BoneMapIndex)
186       Если (Value > BoneMapIndex)
188         Операция — --Value
192     Объявляет — int32 OldIndex = BoneMapIndex+AdjustIndex;
193     Объявляет — int32 NewIndex = ParentBoneMapIndex;
197     Вызывает check (OldIndex < FBoneIndexTypeMax && OldIndex >= 0)
198     Вызывает check (NewIndex < FBoneIndexTypeMax && NewIndex >= 0)
199     Вызывает check (BoneMapRemapTable.Contains((FBoneIndexType)OldIndex) == false)
200     Вызывает BoneMapRemapTable.Add((FBoneIndexType)OldIndex, (FBoneIndexType)NewIndex)
204     Операция — --BoneMapIndex
205     Операция — --BoneMapSize
208     Операция — ++AdjustIndex
210   Иначе
210     Если (AdjustIndex > 0)
212       Объявляет — int32 OldIndex = BoneMapIndex+AdjustIndex;
213       Объявляет — int32 NewIndex = BoneMapIndex;
214       Вызывает check (OldIndex < FBoneIndexTypeMax && OldIndex >= 0)
215       Вызывает check (NewIndex < FBoneIndexTypeMax && NewIndex >= 0)
216       Вызывает check (BoneMapRemapTable.Contains((FBoneIndexType)OldIndex) == false)
217       Вызывает BoneMapRemapTable.Add((FBoneIndexType)OldIndex, (FBoneIndexType)NewIndex)
221 Если ( BoneMapRemapTable.Num() > 0 )
223   Объявляет — int32 BaseVertexIndex = Section.BaseVertexIndex;
225   Цикл — for (int32 VertIndex=0; VertIndex < Section.SoftVertices.Num(); ++VertIndex)
227     Объявляет — FSoftSkinVertex & Vert = Section.SoftVertices[VertIndex];
229     Объявляет — auto RemapBoneInfluenceVertexIndex = [&BoneMapRemapTable](FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES], uint16 InfluenceWeights[MAX_TOTAL_INFLUENCES]) { bool ShouldRenormalize = false; for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++) { FBoneIndexType *RemappedBone = BoneMapRemapTable.Find(InfluenceBones[InfluenceIndex]); if (RemappedBone) { InfluenceBones[InfluenceIndex] = *RemappedBone; ShouldRenormalize = true; } } if (ShouldRenormalize) { // should see if same bone exists for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++) { for (int32 InfluenceIndex2 = InfluenceIndex + 1; InfluenceIndex2 < MAX_TOTAL_INFLUENCES; InfluenceIndex2++) { // cannot be 0 because we don't allow removing root if (InfluenceBones[InfluenceIndex] != 0 && InfluenceBones[InfluenceIndex] == InfluenceBones[InfluenceIndex2]) { InfluenceWeights[InfluenceIndex] += InfluenceWeights[InfluenceIndex2]; // reset InfluenceBones[InfluenceIndex2] = 0; InfluenceWeights[InfluenceIndex2] = 0; } } } } };
263     Вызывает RemapBoneInfluenceVertexIndex(Vert.InfluenceBones, Vert.InfluenceWeights)
265     Объявляет — int32 RealVertexIndex = BaseVertexIndex + VertIndex;
267     Перебор — for (auto Kvp : SkinWeightProfiles)
269       Объявляет — FImportedSkinWeightProfileData& SkinWeightProfile = SkinWeightProfiles.FindChecked(Kvp.Key);
271       Если (SkinWeightProfile.SkinWeights.IsValidIndex(RealVertexIndex))
273         Вызывает RemapBoneInfluenceVertexIndex(SkinWeightProfile.SkinWeights[RealVertexIndex].InfluenceBones, SkinWeightProfile.SkinWeights[RealVertexIndex].InfluenceWeights)
```

<a id="sym-957106"></a>

## FMeshBoneReduction::FixUpSectionBoneMaps::__anon89524e800202

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 230 · function

```
FMeshBoneReduction::FixUpSectionBoneMaps::__anon89524e800202(FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES], uint16 InfluenceWeights[MAX_TOTAL_INFLUENCES])
```

Лямбда AST · строки 230–261

```
229 Захват лямбды — [&BoneMapRemapTable]
231 Объявляет — bool ShouldRenormalize = false;
233 Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
235   Объявляет — FBoneIndexType *RemappedBone = BoneMapRemapTable.Find(InfluenceBones[InfluenceIndex]);
236   Если (RemappedBone)
238     Записывает в InfluenceBones[InfluenceIndex] значение *RemappedBone
239     Записывает в ShouldRenormalize значение true
243 Если (ShouldRenormalize)
246   Цикл — for (int32 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; InfluenceIndex++)
248     Цикл — for (int32 InfluenceIndex2 = InfluenceIndex + 1; InfluenceIndex2 < MAX_TOTAL_INFLUENCES; InfluenceIndex2++)
251       Если (InfluenceBones[InfluenceIndex] != 0 && InfluenceBones[InfluenceIndex] == InfluenceBones[InfluenceIndex2])
253         Обновляет InfluenceWeights[InfluenceIndex] операцией += с InfluenceWeights[InfluenceIndex2]
255         Записывает в InfluenceBones[InfluenceIndex2] значение 0
256         Записывает в InfluenceWeights[InfluenceIndex2] значение 0
```

<a id="sym-957107"></a>

## FMeshBoneReduction::RetrieveBoneMatrices

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 281 · function

```
void FMeshBoneReduction::RetrieveBoneMatrices(USkeletalMesh * SkeletalMesh,const int32 LODIndex,const TArray<int32> & BonesToRemove,TArray<FMatrix> & InOutMatrices) const
```

AST · строки 281–395

```
283 Если (!SkeletalMesh->IsValidLODIndex(LODIndex))
285   Завершает вызов без значения
289 Объявляет — TArray<FName> BoneNames;
290 Объявляет — const int32 NumBones = SkeletalMesh->GetRefSkeleton().GetNum();
291 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
293   Вызывает BoneNames.Add(SkeletalMesh->GetRefSkeleton().GetBoneName(BoneIndex))
297 Объявляет — TArray<FMatrix> RelativeToRefPoseMatrices;
298 Вызывает RelativeToRefPoseMatrices.AddDefaulted(NumBones)
301 Цикл — for (int32 Index = 0; Index < NumBones; ++Index)
303   Записывает в RelativeToRefPoseMatrices[Index] значение FMatrix::Identity
307 Если (const UAnimSequence* BakePoseAnim = SkeletalMesh->GetBakePose(LODIndex))
309   Объявляет — FMemMark Mark(FMemStack::Get());
311   Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
315   Объявляет — TArray<FBoneIndexType> RequiredBoneIndexArray;
316   Вызывает RequiredBoneIndexArray.AddUninitialized(RefSkeleton.GetNum())
318   Объявляет — FBoneIndexType RequiredBoneIndexNum = IntCastChecked<FBoneIndexType>(RequiredBoneIndexArray.Num());
319   Цикл — for (FBoneIndexType BoneIndex = 0; BoneIndex < RequiredBoneIndexNum; ++BoneIndex)
321     Записывает в RequiredBoneIndexArray[BoneIndex] значение BoneIndex
324   Объявляет — FBoneContainer RequiredBones(RequiredBoneIndexArray, UE::Anim::ECurveFilterMode::DisallowAll, *SkeletalMesh);
325   Вызывает RequiredBones.SetUseRAWData(true)
327   Объявляет — FCompactPose Pose;
328   Вызывает Pose.SetBoneContainer(&RequiredBones)
329   Вызывает Pose.ResetToRefPose()
331   Объявляет — FBlendedCurve TempCurve;
332   Вызывает TempCurve.InitFrom(RequiredBones)
333   Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
335   Объявляет — FAnimationPoseData AnimPoseData(Pose, TempCurve, TempAttributes);
338   Объявляет — TArray<FTransform> ComponentSpaceRefPose;
339   Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(SkeletalMesh->GetRefSkeleton(), SkeletalMesh->GetRefSkeleton().GetRefBonePose(), ComponentSpaceRefPose)
342   Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
343   Объявляет — const FName RetargetSource = Skeleton->GetRetargetSourceForMesh(SkeletalMesh);
344   Вызывает UE::Anim::BuildPoseFromModel(BakePoseAnim->GetDataModel(), AnimPoseData, 0.0, EAnimInterpolationType::Step, RetargetSource, Skeleton->GetRefLocalPoses(RetargetSource))
347   Объявляет — TArray<FMatrix> ComponentSpaceAnimatedPose;
348   Вызывает ComponentSpaceAnimatedPose.AddDefaulted(NumBones)
350   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
352     Объявляет — const FCompactPoseBoneIndex PoseBoneIndex(BoneIndex);
353     Объявляет — const int32 ParentIndex = RefSkeleton.GetParentIndex(BoneIndex);
354     Если (ParentIndex != INDEX_NONE)
357       Если (BonesToRemove.Contains(BoneIndex))
359         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение Pose[PoseBoneIndex].ToMatrixWithScale() * ComponentSpaceAnimatedPose[ParentIndex]
362       Иначе
364         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale()
367     Иначе
370       Если (BonesToRemove.Contains(BoneIndex))
372         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение Pose[PoseBoneIndex].ToMatrixWithScale()
375       Иначе
377         Записывает в ComponentSpaceAnimatedPose[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale()
383   Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
385     Записывает в RelativeToRefPoseMatrices[BoneIndex] значение ComponentSpaceRefPose[BoneIndex].ToMatrixWithScale().Inverse() * ComponentSpaceAnimatedPose[BoneIndex]
390 Вызывает InOutMatrices.Reset(BonesToRemove.Num())
391 Перебор — for (const int32 Index : BonesToRemove)
393   Вызывает InOutMatrices.Add(RelativeToRefPoseMatrices[Index])
```

<a id="sym-957108"></a>

## FMeshBoneReduction::FindBonesUsedBySkinWeights

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 399 · function

```
void FMeshBoneReduction::FindBonesUsedBySkinWeights(const USkeletalMesh * SkeletalMesh,TSet<int32> & OutBoneIndices)
```

AST · строки 399–430

```
401 Если (!SkeletalMesh)
403   Завершает вызов без значения
406 Объявляет — const FSkeletalMeshModel* ImportedModel = SkeletalMesh->GetImportedModel();
407 Если (!ImportedModel)
409   Завершает вызов без значения
412 Вызывает OutBoneIndices.Reset()
415 Объявляет — const int32 NumLODs = ImportedModel->LODModels.Num();
416 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
418   Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
419   Перебор — for (const FSkelMeshSection& Section : LODModel.Sections)
421     Перебор — for (const int32 BoneIndex : Section.BoneMap)
423       Если (BoneIndex != INDEX_NONE)
425         Вызывает OutBoneIndices.Add(BoneIndex)
```

<a id="sym-957109"></a>

## FMeshBoneReduction::AddAllParentBonesToRoot

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 432 · function

```
void FMeshBoneReduction::AddAllParentBonesToRoot(const USkeletalMesh * SkeletalMesh,TSet<int32> & InOutBoneIndices)
```

AST · строки 432–460

```
434 Если (!SkeletalMesh)
436   Завершает вызов без значения
439 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
440 Если (ReferenceSkeleton.GetNum() == 0)
442   Завершает вызов без значения
445 Объявляет — const TSet<int32> Copy = InOutBoneIndices;
446 Перебор — for (int32 BoneIndex : Copy)
448   Если (!ReferenceSkeleton.IsValidIndex(BoneIndex))
450     Переходит к следующей итерации — continue;
453   Объявляет — int32 ParentBoneIndex = ReferenceSkeleton.GetParentIndex(BoneIndex);
454   Цикл с условием — while (ParentBoneIndex != INDEX_NONE)
456     Вызывает InOutBoneIndices.Add(ParentBoneIndex)
457     Записывает в ParentBoneIndex значение ReferenceSkeleton.GetParentIndex(ParentBoneIndex)
```

<a id="sym-957110"></a>

## FMeshBoneReduction::AddBonesToKeepByName

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 462 · function

```
void FMeshBoneReduction::AddBonesToKeepByName(const USkeletalMesh * SkeletalMesh,const TArray<FName> & ForceKeepBones,TSet<int32> & InOutKeepBones)
```

AST · строки 462–479

```
464 Если (!SkeletalMesh || ForceKeepBones.Num() == 0)
466   Завершает вызов без значения
469 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
471 Перебор — for (const FName BoneName : ForceKeepBones)
473   Объявляет — const int32 BoneIndex = ReferenceSkeleton.FindBoneIndex(BoneName);
474   Если (BoneIndex != INDEX_NONE)
476     Вызывает InOutKeepBones.Add(BoneIndex)
```

<a id="sym-957111"></a>

## FMeshBoneReduction::BuildBonesToBeRemoved

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 481 · function

```
void FMeshBoneReduction::BuildBonesToBeRemoved(const USkeletalMesh * SkeletalMesh,const TSet<int32> & KeepBoneIndices,TArray<FName> & OutBonesToRemove)
```

AST · строки 481–501

```
483 Если (!SkeletalMesh)
485   Завершает вызов без значения
488 Объявляет — const FReferenceSkeleton& ReferenceSkeleton = SkeletalMesh->GetRefSkeleton();
489 Объявляет — const int32 NumBones = ReferenceSkeleton.GetNum();
491 Вызывает OutBonesToRemove.Reset()
492 Вызывает OutBonesToRemove.Reserve(NumBones)
494 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
496   Если (!KeepBoneIndices.Contains(BoneIndex))
498     Вызывает OutBonesToRemove.Add(ReferenceSkeleton.GetBoneName(BoneIndex))
```

<a id="sym-957112"></a>

## FMeshBoneReduction::BuildBonesToBeRemovedUsedBySkinWeights

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 503 · function

```
void FMeshBoneReduction::BuildBonesToBeRemovedUsedBySkinWeights(const USkeletalMesh * SkeletalMesh,const TArray<FName> & ForceKeepBones,TArray<FName> & OutBonesToRemove)
```

AST · строки 503–513

```
506 Объявляет — TSet<int32> KeepBoneIndices;
507 Вызывает FindBonesUsedBySkinWeights(SkeletalMesh, KeepBoneIndices)
508 Вызывает AddBonesToKeepByName(SkeletalMesh, ForceKeepBones, KeepBoneIndices)
509 Вызывает AddAllParentBonesToRoot(SkeletalMesh, KeepBoneIndices)
512 Вызывает BuildBonesToBeRemoved(SkeletalMesh, KeepBoneIndices, OutBonesToRemove)
```

<a id="sym-957113"></a>

## FMeshBoneReduction::ReduceBoneCounts

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 515 · function

```
void FMeshBoneReduction::ReduceBoneCounts(USkeletalMesh * SkeletalMesh,const TArray<FName> & ForceKeepBones,const TArray<FName> BonesToRemove,int32 LODIndex,bool bIncludeBelowLODs)
```

AST · строки 515–610

```
517 Если (BonesToRemove.Num() == 0)
519   Завершает вызов без значения
523 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMesh);
526 Объявляет — const FReferenceSkeleton& RefSkel = SkeletalMesh->GetRefSkeleton();
527 Объявляет — const int32 TotalRefBones = RefSkel.GetNum();
528 Объявляет — int32 RequiredBonesBefore = 0;
530 Если (const FSkeletalMeshModel* Model = SkeletalMesh->GetImportedModel())
532   Если (Model->LODModels.IsValidIndex(LODIndex))
534     Записывает в RequiredBonesBefore значение Model->LODModels[LODIndex].RequiredBones.Num()
539 Вызывает UE_LOGF(LogTemp, Display, "[ReduceBoneCounts] %ls: RefBones: %d | ForceKeep: %d | Removing: %d", *SkeletalMesh->GetName(), TotalRefBones, ForceKeepBones.Num(), BonesToRemove.Num())
548 Перебор — for (const FName& BoneName : BonesToRemove)
550   Вызывает SkeletalMesh->AddBoneToReductionSetting(LODIndex, BoneName)
553 Объявляет — constexpr bool bCallPostEditChange = false;
555 Если (bIncludeBelowLODs)
557   Объявляет — const int32 TotalLOD = SkeletalMesh->GetLODNum();
558   Цикл — for (int32 Index = LODIndex + 1; Index < TotalLOD; ++Index)
560     Вызывает SkeletalMesh->AddBoneToReductionSetting(Index, BonesToRemove)
561     Вызывает ReduceBoneCounts(SkeletalMesh, Index, nullptr, bCallPostEditChange)
565 Вызывает ReduceBoneCounts(SkeletalMesh, LODIndex, nullptr, bCallPostEditChange)
569 Объявляет — int32 RequiredBonesAfter = 0;
570 Объявляет — TSet<int32> RequiredBoneSetAfter;
572 Если (const FSkeletalMeshModel* Model = SkeletalMesh->GetImportedModel())
574   Если (Model->LODModels.IsValidIndex(LODIndex))
576     Объявляет — const FSkeletalMeshLODModel& LODModel = Model->LODModels[LODIndex];
577     Записывает в RequiredBonesAfter значение LODModel.RequiredBones.Num()
579     Перебор — for (int32 BoneIndex : LODModel.RequiredBones)
581       Вызывает RequiredBoneSetAfter.Add(BoneIndex)
587 Перебор — for (const FName& RemovedBoneName : BonesToRemove)
589   Объявляет — const int32 RemovedIndex = RefSkel.FindBoneIndex(RemovedBoneName);
590   Если (RemovedIndex != INDEX_NONE && RequiredBoneSetAfter.Contains(RemovedIndex))
592     Вызывает UE_LOGF(LogTemp, Warning, "[ReduceBoneCounts] %ls: Bone '%ls' could not be removed.", *SkeletalMesh->GetName(), *RemovedBoneName.ToString())
599 Объявляет — const int32 RemovedCount = FMath::Max(0, RequiredBonesBefore - RequiredBonesAfter);
601 Вызывает UE_LOGF(LogTemp, Display, "[ReduceBoneCounts] %ls: Removed %d bones (RequiredBones: %d -> %d)", *SkeletalMesh->GetName(), RemovedCount, RequiredBonesBefore, RequiredBonesAfter)
609 Вызывает SkeletalMesh->InvalidateDeriveDataCacheGUID()
```

<a id="sym-957114"></a>

## FMeshBoneReduction::ReduceBoneCounts

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 612 · function

```
bool FMeshBoneReduction::ReduceBoneCounts(USkeletalMesh * SkeletalMesh,int32 DesiredLOD,const TArray<FName> * BoneNamesToRemove,bool bCallPostEditChange)
```

AST · строки 612–759

```
614 Если (!SkeletalMesh)
616   Вызывает UE_LOGF(LogMeshBoneReduction, Error, "Failed to remove Skeletal Mesh LOD %i bones, as the Skeletal Mesh is invalid.", DesiredLOD)
617   Возвращает false
620 Если (!SkeletalMesh->GetSkeleton())
622   Вызывает UE_LOGF(LogMeshBoneReduction, Error, "Failed to remove bones from LOD %i in %ls, as its Skeleton is invalid.", DesiredLOD, *SkeletalMesh->GetPathName())
623   Возвращает false
627 Объявляет — TMap<FBoneIndexType, FBoneIndexType> BonesToRemove;
629 Объявляет — bool bNeedsRemoval = GetBoneReductionData(SkeletalMesh, DesiredLOD, BonesToRemove, BoneNamesToRemove);
631 Вызывает SkeletalMesh->CalculateRequiredBones(SkeletalMesh->GetImportedModel()->LODModels[DesiredLOD], SkeletalMesh->GetRefSkeleton(), &BonesToRemove)
633 Если (IsInGameThread())
635   Вызывает SkeletalMesh->ReleaseResources()
636   Вызывает SkeletalMesh->ReleaseResourcesFence.Wait()
638 Иначе
641   Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMesh->GetResourceForRendering();
642   Вызывает ensureMsgf(!RenderData || !RenderData->IsInitialized(), TEXT("Release Resource of async SkeletalMesh build must be done before going async!"))
645 Объявляет — FSkeletalMeshModel* SkeletalMeshResource = SkeletalMesh->GetImportedModel();
646 Вызывает check(SkeletalMeshResource)
648 Объявляет — FSkeletalMeshLODModel** LODModels = SkeletalMeshResource->LODModels.GetData();
649 Объявляет — FSkeletalMeshLODModel* SrcModel = LODModels[DesiredLOD];
650 Объявляет — FSkeletalMeshLODModel* NewModel = nullptr;
652 Если (bNeedsRemoval)
654   Записывает в NewModel значение new FSkeletalMeshLODModel()
655   Записывает в LODModels[DesiredLOD] значение NewModel
657   Вызывает FSkeletalMeshLODModel::CopyStructure(NewModel, SrcModel)
659   Объявляет — TArray<int32> BoneIndices;
660   Объявляет — TArray<FMatrix> RemovedBoneMatrices;
661   Объявляет — const bool bBakePoseToRemovedInfluences = (SkeletalMesh->GetBakePose(DesiredLOD) != nullptr);
662   Если (bBakePoseToRemovedInfluences)
664     Перебор — for (const FBoneReference& BoneReference : SkeletalMesh->GetLODInfo(DesiredLOD)->BonesToRemove)
666       Объявляет — const int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindRawBoneIndex(BoneReference.BoneName);
667       Если (BoneIndex != INDEX_NONE)
669         Вызывает BoneIndices.AddUnique(BoneIndex)
673     Перебор — for (const TPair<FBoneIndexType, FBoneIndexType>& BonePair : BonesToRemove)
675       Если (BonePair.Key != INDEX_NONE)
677         Вызывает BoneIndices.AddUnique(BonePair.Key)
681     Вызывает RetrieveBoneMatrices(SkeletalMesh, DesiredLOD, BoneIndices, RemovedBoneMatrices)
685   Вызывает ParallelFor(NewModel->Sections.Num(), [this, NewModel, bBakePoseToRemovedInfluences, &RemovedBoneMatrices, &BoneIndices, &BonesToRemove](const int32 SectionIndex) { FSkelMeshSection& Section = NewModel->Sections[SectionIndex]; if (bBakePoseToRemovedInfluences) { using UE::AnimationCore::InvMaxRawBoneWeightFloat; for (FSoftSkinVertex& Vertex : Section.SoftVertices) { FVector TangentX = (FVector)Vertex.TangentX; FVector TangentY = (FVector)Vertex.TangentY; FVector TangentZ = (FVector)Vertex.TangentZ; FVector Position = (FVector)Vertex.Position; for (uint8 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex) { if (Vertex.InfluenceWeights[InfluenceIndex] > 0) { const int32 ArrayIndex = BoneIndices.IndexOfByKey(Section.BoneMap[Vertex.InfluenceBones[InfluenceIndex]]); if (ArrayIndex != INDEX_NONE) { Position += (FVector(RemovedBoneMatrices[ArrayIndex].TransformPosition((FVector)Vertex.Position)) - FVector(Vertex.Position)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat); TangentX += (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentX)) - FVector(Vertex.TangentX)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat); TangentY += (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentY)) - FVector(Vertex.TangentY)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat); TangentZ += (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentZ)) - FVector(Vertex.TangentZ)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat); } } } Vertex.Position = (FVector3f)Position; Vertex.TangentX = (FVector3f)TangentX.GetSafeNormal(); Vertex.TangentY = (FVector3f)TangentY.GetSafeNormal(); const uint8 WComponent = static_cast<uint8>(Vertex.TangentZ.W); Vertex.TangentZ = (FVector3f)TangentZ.GetSafeNormal(); Vertex.TangentZ.W = WComponent; } } FixUpSectionBoneMaps(Section, BonesToRemove, NewModel->SkinWeightProfiles); })
726   Цикл — for (auto Iter = BonesToRemove.CreateIterator(); Iter; ++Iter)
728     Объявляет — FBoneIndexType BoneIndex = Iter.Key();
729     Объявляет — FBoneIndexType MappingIndex = Iter.Value();
730     Вызывает NewModel->ActiveBoneIndices.Remove(BoneIndex)
731     Вызывает NewModel->RequiredBones.Remove(BoneIndex)
733     Вызывает NewModel->ActiveBoneIndices.AddUnique(MappingIndex)
734     Вызывает NewModel->RequiredBones.AddUnique(MappingIndex)
737   Операция — delete SrcModel
739 Иначе
741   Записывает в NewModel значение SrcModel
744 Вызывает NewModel->ActiveBoneIndices.Sort()
745 Вызывает NewModel->RequiredBones.Sort()
748 Если (bCallPostEditChange)
750   Объявляет — FScopedSkeletalMeshPostEditChange ScopedSkeletalMeshPostEditChange(SkeletalMesh);
753 Если (IsInGameThread())
755   Вызывает SkeletalMesh->MarkPackageDirty()
758 Возвращает true
```

<a id="sym-957115"></a>

## FMeshBoneReduction::ReduceBoneCounts::__anon89524e800302

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 686 · function

```
FMeshBoneReduction::ReduceBoneCounts::__anon89524e800302(const int32 SectionIndex)
```

Лямбда AST · строки 686–723

```
685 Захват лямбды — [this, NewModel, bBakePoseToRemovedInfluences, &RemovedBoneMatrices, &BoneIndices, &BonesToRemove]
687 Объявляет — FSkelMeshSection& Section = NewModel->Sections[SectionIndex];
688 Если (bBakePoseToRemovedInfluences)
690   Объявляет — using UE::AnimationCore::InvMaxRawBoneWeightFloat;
692   Перебор — for (FSoftSkinVertex& Vertex : Section.SoftVertices)
694     Объявляет — FVector TangentX = (FVector)Vertex.TangentX;
695     Объявляет — FVector TangentY = (FVector)Vertex.TangentY;
696     Объявляет — FVector TangentZ = (FVector)Vertex.TangentZ;
697     Объявляет — FVector Position = (FVector)Vertex.Position;
698     Цикл — for (uint8 InfluenceIndex = 0; InfluenceIndex < MAX_TOTAL_INFLUENCES; ++InfluenceIndex)
700       Если (Vertex.InfluenceWeights[InfluenceIndex] > 0)
702         Объявляет — const int32 ArrayIndex = BoneIndices.IndexOfByKey(Section.BoneMap[Vertex.InfluenceBones[InfluenceIndex]]);
703         Если (ArrayIndex != INDEX_NONE)
705           Обновляет Position операцией += с (FVector(RemovedBoneMatrices[ArrayIndex].TransformPosition((FVector)Vertex.Position)) - FVector(Vertex.Position)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat)
707           Обновляет TangentX операцией += с (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentX)) - FVector(Vertex.TangentX)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat)
708           Обновляет TangentY операцией += с (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentY)) - FVector(Vertex.TangentY)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat)
709           Обновляет TangentZ операцией += с (FVector(RemovedBoneMatrices[ArrayIndex].TransformVector((FVector)Vertex.TangentZ)) - FVector(Vertex.TangentZ)) * ((float)Vertex.InfluenceWeights[InfluenceIndex] * InvMaxRawBoneWeightFloat)
714     Записывает в Vertex.Position значение (FVector3f)Position
715     Записывает в Vertex.TangentX значение (FVector3f)TangentX.GetSafeNormal()
716     Записывает в Vertex.TangentY значение (FVector3f)TangentY.GetSafeNormal()
717     Объявляет — const uint8 WComponent = static_cast<uint8>(Vertex.TangentZ.W);
718     Записывает в Vertex.TangentZ значение (FVector3f)TangentZ.GetSafeNormal()
719     Записывает в Vertex.TangentZ.W значение WComponent
722 Вызывает FixUpSectionBoneMaps(Section, BonesToRemove, NewModel->SkinWeightProfiles)
```

<a id="sym-957116"></a>

## FMeshBoneReductionModule::StartupModule

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 764 · function

```
void FMeshBoneReductionModule::StartupModule()
```

AST · строки 764–767

```
766 Записывает в GMeshBoneReduction значение MakeUnique<FMeshBoneReduction>()
```

<a id="sym-957117"></a>

## FMeshBoneReductionModule::ShutdownModule

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 769 · function

```
void FMeshBoneReductionModule::ShutdownModule()
```

Выполняет присваивание GMeshBoneReduction из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 769–772

```
771 Записывает в GMeshBoneReduction значение nullptr
```

<a id="sym-957118"></a>

## FMeshBoneReductionModule::GetMeshBoneReductionInterface

Source/Developer/MeshBoneReduction/Private/MeshBoneReduction.cpp, строка 774 · function

```
IMeshBoneReduction * FMeshBoneReductionModule::GetMeshBoneReductionInterface()
```

Возвращает результат GMeshBoneReduction.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 774–777

```
776 Возвращает GMeshBoneReduction.Get()
```

<a id="sym-957119"></a>

## IMeshBoneReduction::FixUpSectionBoneMaps

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 28 · prototype

```
void IMeshBoneReduction::FixUpSectionBoneMaps(FSkelMeshSection & Section,const TMap<FBoneIndexType,FBoneIndexType> & BonesToRepair,TMap<FName,FImportedSkinWeightProfileData> & SkinWeightProfiles)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957120"></a>

## IMeshBoneReduction::GetBoneReductionData

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 40 · prototype

```
bool IMeshBoneReduction::GetBoneReductionData(const USkeletalMesh * SkeletalMesh,int32 DesiredLOD,TMap<FBoneIndexType,FBoneIndexType> & OutBonesToReplace,const TArray<FName> * BoneNamesToRemove=NULL)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957121"></a>

## IMeshBoneReduction::BuildBonesToBeRemovedUsedBySkinWeights

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 56 · prototype

```
void IMeshBoneReduction::BuildBonesToBeRemovedUsedBySkinWeights(const USkeletalMesh * SkeletalMesh,const TArray<FName> & ForceKeepBones,TArray<FName> & OutBonesToRemove)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957122"></a>

## IMeshBoneReduction::ReduceBoneCounts

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 73 · prototype

```
void IMeshBoneReduction::ReduceBoneCounts(USkeletalMesh * SkeletalMesh,const TArray<FName> & ForceKeepBones,const TArray<FName> BonesToRemove,int32 LODIndex,bool bIncludeBelowLODs)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957123"></a>

## IMeshBoneReduction::ReduceBoneCounts

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 82 · prototype

```
bool IMeshBoneReduction::ReduceBoneCounts(USkeletalMesh * SkeletalMesh,int32 DesiredLOD,const TArray<FName> * BoneNamesToRemove,bool bCallPostEditChange=true)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957124"></a>

## IMeshBoneReductionModule::GetMeshBoneReductionInterface

Source/Developer/MeshBoneReduction/Public/MeshBoneReduction.h, строка 94 · prototype

```
class:IMeshBoneReduction * IMeshBoneReductionModule::GetMeshBoneReductionInterface()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957125"></a>

## BuildOptimizationHelper::FIndexAndZ::FIndexAndZ

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 20 · function

```
BuildOptimizationHelper::FIndexAndZ::FIndexAndZ()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-957126"></a>

## BuildOptimizationHelper::FIndexAndZ::FIndexAndZ

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 23 · function

```
BuildOptimizationHelper::FIndexAndZ::FIndexAndZ(int32 InIndex,FVector V)
```

AST · строки 23–27

```
25 Записывает в Z значение 0.30f * V.X + 0.33f * V.Y + 0.37f * V.Z
26 Записывает в Index значение InIndex
```

<a id="sym-957127"></a>

## BuildOptimizationHelper::FCompareIndexAndZ::operator ()

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 33 · function

```
bool BuildOptimizationHelper::FCompareIndexAndZ::operator ()(FIndexAndZ const & A,FIndexAndZ const & B) const
```

Результат определяет оператор < для левого операнда A.Z и правого операнда B.Z.

AST · строки 33–33

```
33 Возвращает A.Z < B.Z
```

<a id="sym-957128"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::FindOppositeEdge

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 76 · function

```
FMeshEdge * BuildOptimizationHelper::FMeshEdgeBuilder::FindOppositeEdge(int32 Index1,int32 Index2)
```

AST · строки 76–96

```
78 Объявляет — FMeshEdge* Edge = nullptr;
79 Объявляет — TArray<FMeshEdge*> EdgeList;
82 Вызывает VertexToEdgeList.MultiFind((FVector)Vertices.Position[Index2], EdgeList)
85 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < EdgeList.Num() && Edge == nullptr; ++EdgeIndex)
87   Объявляет — FMeshEdge* OtherEdge = EdgeList[EdgeIndex];
89   Если (OtherEdge != nullptr && DoesEdgeMatch(Index1, Index2, OtherEdge))
92     Записывает в Edge значение OtherEdge
95 Возвращает Edge
```

<a id="sym-957129"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::AddEdge

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 105 · function

```
void BuildOptimizationHelper::FMeshEdgeBuilder::AddEdge(int32 Index1,int32 Index2,int32 Triangle)
```

AST · строки 105–126

```
109 Объявляет — FMeshEdge* OtherEdge = FindOppositeEdge(Index1, Index2);
110 Если (OtherEdge == nullptr)
113   Объявляет — int32 EdgeIndex = Edges.AddZeroed();
114   Записывает в Edges[EdgeIndex].Vertices[0] значение Index1
115   Записывает в Edges[EdgeIndex].Vertices[1] значение Index2
116   Записывает в Edges[EdgeIndex].Faces[0] значение Triangle
117   Записывает в Edges[EdgeIndex].Faces[1] значение INDEX_NONE
120   Вызывает VertexToEdgeList.Add((FVector)Vertices.Position[Index1], &Edges[EdgeIndex])
122 Иначе
124   Записывает в OtherEdge->Faces[1] значение Triangle
```

<a id="sym-957130"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::FMeshEdgeBuilder

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 132 · function

```
BuildOptimizationHelper::FMeshEdgeBuilder::FMeshEdgeBuilder(const TArray<uint32> & InIndices,const FConstMeshBuildVertexView & InVertices,TArray<FMeshEdge> & OutEdges)
```

AST · строки 132–141

```
136 Инициализирует — : Indices(InIndices), Vertices(InVertices), Edges(OutEdges)
140 Вызывает Edges.Empty(Indices.Num())
```

<a id="sym-957131"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::~FMeshEdgeBuilder

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 146 · prototype

```
BuildOptimizationHelper::FMeshEdgeBuilder::~FMeshEdgeBuilder()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957132"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::FindEdges

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 152 · function

```
void BuildOptimizationHelper::FMeshEdgeBuilder::FindEdges(void)
```

AST · строки 152–173

```
155 Объявляет — int32 TriangleCount = Indices.Num() / 3;
156 Объявляет — int32 EdgeCount = 0;
158 Цикл — for (int32 Triangle = 0; Triangle < TriangleCount; Triangle++)
161   Объявляет — int32 TriangleIndex = Triangle * 3;
163   Объявляет — int32 Index1 = Indices[TriangleIndex];
164   Объявляет — int32 Index2 = Indices[TriangleIndex + 1];
165   Объявляет — int32 Index3 = Indices[TriangleIndex + 2];
167   Вызывает AddEdge(Index1, Index2, Triangle)
169   Вызывает AddEdge(Index2, Index3, Triangle)
171   Вызывает AddEdge(Index3, Index1, Triangle)
```

<a id="sym-957133"></a>

## BuildOptimizationHelper::FMeshEdgeBuilder::DoesEdgeMatch

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 184 · function

```
bool BuildOptimizationHelper::FMeshEdgeBuilder::DoesEdgeMatch(int32 Index1,int32 Index2,FMeshEdge * OtherEdge)
```

AST · строки 184–188

```
186 Возвращает Vertices.Position[OtherEdge->Vertices[1]] == Vertices.Position[Index1] && OtherEdge->Faces[1] == INDEX_NONE
```

<a id="sym-957134"></a>

## BuildOptimizationHelper::BuildDepthOnlyIndexBuffer

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 191 · function

```
void BuildOptimizationHelper::BuildDepthOnlyIndexBuffer(TArray<uint32> & OutDepthIndices,const FConstMeshBuildVertexView & InVertices,const TArray<uint32> & InIndices,const TArrayView<FStaticMeshSection> & InSections)
```

AST · строки 191–255

```
198 Объявляет — int32 NumVertices = InVertices.Position.Num();
199 Если (InIndices.Num() <= 0 || NumVertices <= 0)
201   Вызывает OutDepthIndices.Empty()
202   Завершает вызов без значения
206 Объявляет — TArray<FIndexAndZ> VertIndexAndZ;
207 Вызывает VertIndexAndZ.Empty(NumVertices)
208 Цикл — for (int32 VertIndex = 0; VertIndex < NumVertices; VertIndex++)
210   Вызывает VertIndexAndZ.Emplace(VertIndex, FVector(InVertices.Position[VertIndex]))
212 Вызывает VertIndexAndZ.Sort(FCompareIndexAndZ())
215 Объявляет — TArray<uint32> IndexMap;
216 Вызывает IndexMap.AddUninitialized(NumVertices)
217 Вызывает FMemory::Memset(IndexMap.GetData(), 0xFF, NumVertices * sizeof(uint32))
220 Цикл — for (int32 i = 0; i < VertIndexAndZ.Num(); i++)
222   Объявляет — uint32 SrcIndex = VertIndexAndZ[i].Index;
223   Объявляет — float Z = VertIndexAndZ[i].Z;
224   Записывает в IndexMap[SrcIndex] значение FMath::Min(IndexMap[SrcIndex], SrcIndex)
227   Цикл — for (int32 j = i + 1; j < VertIndexAndZ.Num(); j++)
229     Если (FMath::Abs(VertIndexAndZ[j].Z - Z) > THRESH_POINTS_ARE_SAME * 4.01f)
230       Выходит из ближайшего цикла или switch — break;
232     Объявляет — uint32 OtherIndex = VertIndexAndZ[j].Index;
233     Если (InVertices.Position[SrcIndex].Equals(InVertices.Position[OtherIndex], 0.0f))
235       Записывает в IndexMap[SrcIndex] значение FMath::Min(IndexMap[SrcIndex], OtherIndex)
236       Записывает в IndexMap[OtherIndex] значение FMath::Min(IndexMap[OtherIndex], SrcIndex)
243 Вызывает OutDepthIndices.Empty()
244 Цикл — for (int32 SectionIndex = 0; SectionIndex < InSections.Num(); ++SectionIndex)
246   Объявляет — const FStaticMeshSection& Section = InSections[SectionIndex];
247   Объявляет — int32 FirstIndex = Section.FirstIndex;
248   Объявляет — int32 LastIndex = FirstIndex + Section.NumTriangles * 3;
249   Цикл — for (int32 SrcIndex = FirstIndex; SrcIndex < LastIndex; ++SrcIndex)
251     Объявляет — uint32 VertIndex = InIndices[SrcIndex];
252     Вызывает OutDepthIndices.Add(IndexMap[VertIndex])
```

<a id="sym-957135"></a>

## BuildOptimizationHelper::CacheOptimizeVertexAndIndexBuffer

Source/Developer/MeshBuilder/Private/BuildOptimizationHelper.h, строка 257 · function

```
void BuildOptimizationHelper::CacheOptimizeVertexAndIndexBuffer(FMeshBuildVertexData & Vertices,TArray<TArray<uint32>> & PerSectionIndices,TArray<int32> & WedgeMap)
```

AST · строки 257–347

```
263 Если (Vertices.Position.Num() <= 0)
265   Завершает вызов без значения
269 Объявляет — FMeshBuildVertexData OriginalVertices;
270 Записывает в OriginalVertices.Position значение Vertices.Position
271 Записывает в OriginalVertices.TangentX значение Vertices.TangentX
272 Записывает в OriginalVertices.TangentY значение Vertices.TangentY
273 Записывает в OriginalVertices.TangentZ значение Vertices.TangentZ
274 Записывает в OriginalVertices.CurveRadius значение Vertices.CurveRadius
275 Записывает в OriginalVertices.Color значение Vertices.Color
276 Записывает в OriginalVertices.UVs значение Vertices.UVs
279 Объявляет — TArray<int32> IndexCache;
280 Вызывает IndexCache.AddUninitialized(Vertices.Position.Num())
281 Вызывает FMemory::Memset(IndexCache.GetData(), INDEX_NONE, IndexCache.Num() * IndexCache.GetTypeSize())
282 Объявляет — int32 NextAvailableIndex = 0;
287 Цикл — for (int32 SectionIndex = 0; SectionIndex < PerSectionIndices.Num(); SectionIndex++)
289   Объявляет — TArray<uint32>& Indices = PerSectionIndices[SectionIndex];
291   Если (Indices.Num())
294     Вызывает BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(Indices)
297     Объявляет — TArray<uint32> OriginalIndices = Indices;
300     Цикл — for (int32 Index = 0; Index < Indices.Num(); Index++)
302       Объявляет — const int32 CachedIndex = IndexCache[OriginalIndices[Index]];
304       Если (CachedIndex == INDEX_NONE)
307         Записывает в Indices[Index] значение NextAvailableIndex
309         Записывает в IndexCache[OriginalIndices[Index]] значение NextAvailableIndex
310         Операция — NextAvailableIndex++
312       Иначе
315         Записывает в Indices[Index] значение CachedIndex
319       Записывает в Vertices.Position[Indices[Index]] значение OriginalVertices.Position[OriginalIndices[Index]]
320       Записывает в Vertices.TangentX[Indices[Index]] значение OriginalVertices.TangentX[OriginalIndices[Index]]
321       Записывает в Vertices.TangentY[Indices[Index]] значение OriginalVertices.TangentY[OriginalIndices[Index]]
322       Записывает в Vertices.TangentZ[Indices[Index]] значение OriginalVertices.TangentZ[OriginalIndices[Index]]
323       Если (Vertices.CurveRadius.Num() > 0)
325         Записывает в Vertices.CurveRadius[Indices[Index]] значение OriginalVertices.CurveRadius[OriginalIndices[Index]]
327       Если (Vertices.Color.Num() > 0)
329         Записывает в Vertices.Color[Indices[Index]] значение OriginalVertices.Color[OriginalIndices[Index]]
331       Цикл — for (int32 TexCoord = 0; TexCoord < Vertices.UVs.Num(); ++TexCoord)
333         Записывает в Vertices.UVs[TexCoord][Indices[Index]] значение OriginalVertices.UVs[TexCoord][OriginalIndices[Index]]
339 Цикл — for (int32 WedgeIndex = 0; WedgeIndex < WedgeMap.Num(); ++WedgeIndex)
341   Объявляет — const int32 MappedIndex = WedgeMap[WedgeIndex];
342   Если (MappedIndex != INDEX_NONE)
344     Записывает в WedgeMap[WedgeIndex] значение IndexCache[MappedIndex]
```

<a id="sym-957136"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshBuilder/Private/BuildStatisticManager.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshDescriptionBuildStatistic,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-957137"></a>

## BuildStatisticManager::FStatisticData::FStatisticData

Source/Developer/MeshBuilder/Private/BuildStatisticManager.h, строка 15 · function

```
BuildStatisticManager::FStatisticData::FStatisticData()
```

AST · строки 15–18

```
16 Инициализирует — : TotalTime(0.0) , Counter(0)
18 Пустое тело функции.
```

<a id="sym-957138"></a>

## BuildStatisticManager::FBuildStatisticScope::FBuildStatisticScope

Source/Developer/MeshBuilder/Private/BuildStatisticManager.h, строка 26 · function

```
BuildStatisticManager::FBuildStatisticScope::FBuildStatisticScope(const FString & InTimerDescription,FStatisticData & InStatisticData)
```

AST · строки 26–31

```
27 Инициализирует — : TimerDescription(InTimerDescription) , StatisticData(InStatisticData)
30 Записывает в StartTime значение FPlatformTime::Cycles()
```

<a id="sym-957139"></a>

## BuildStatisticManager::FBuildStatisticScope::~FBuildStatisticScope

Source/Developer/MeshBuilder/Private/BuildStatisticManager.h, строка 32 · function

```
BuildStatisticManager::FBuildStatisticScope::~FBuildStatisticScope()
```

AST · строки 32–38

```
34 Объявляет — double ScopeTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles() - StartTime);
35 Обновляет StatisticData.TotalTime операцией += с ScopeTime
36 Обновляет StatisticData.Counter операцией += с 1
37 Вызывает UE_LOGF(LogMeshDescriptionBuildStatistic, Log, "%ls: %f seconds - Counter: %d - Total Time: %f", *TimerDescription, ScopeTime, StatisticData.Counter, StatisticData.TotalTime)
```

<a id="sym-957140"></a>

## FMeshBuilder::FMeshBuilder

Source/Developer/MeshBuilder/Private/MeshBuilder.cpp, строка 7 · function

```
FMeshBuilder::FMeshBuilder()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-957141"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Private/MeshBuilder.cpp, строка 19 · function

```
bool FMeshBuilder::Build(FStaticMeshRenderData & OutRenderData,UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup,bool bAllowNanite)
```

AST · строки 19–26

```
25 Возвращает Build(OutRenderData, FStaticMeshBuildParameters(StaticMesh, nullptr, LODGroup))
```

<a id="sym-957142"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Private/MeshBuilder.cpp, строка 28 · function

```
bool FMeshBuilder::Build(const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

AST · строки 28–32

```
30 Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMeshBuildParameters.SkeletalMesh->GetResourceForRendering();
31 Возвращает Build(*RenderData, SkeletalMeshBuildParameters)
```

<a id="sym-957143"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshBuilderModule,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-957144"></a>

## FMeshBuilderModule::FMeshBuilderModule

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 18 · function

```
FMeshBuilderModule::FMeshBuilderModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-957145"></a>

## FMeshBuilderModule::StartupModule

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 22 · function

```
void FMeshBuilderModule::StartupModule()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-957146"></a>

## FMeshBuilderModule::ShutdownModule

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 27 · function

```
void FMeshBuilderModule::ShutdownModule()
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-957147"></a>

## FMeshBuilderModule::BuildMesh

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 32 · prototype

```
bool FMeshBuilderModule::BuildMesh(class FStaticMeshRenderData & OutRenderData,const FStaticMeshBuildParameters & BuildParameters)
```

[Разбор связанной реализации](symbols-0958.md#sym-957151)

<a id="sym-957148"></a>

## FMeshBuilderModule::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 34 · prototype

```
bool FMeshBuilderModule::BuildMeshVertexPositions(UObject * StaticMesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

[Разбор связанной реализации](symbols-0958.md#sym-957152)

<a id="sym-957149"></a>

## FMeshBuilderModule::BuildSkeletalMesh

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 40 · prototype

```
bool FMeshBuilderModule::BuildSkeletalMesh(FSkeletalMeshRenderData & OutRenderData,const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

[Разбор связанной реализации](symbols-0958.md#sym-957153)

<a id="sym-957150"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 46 · prototype

```
IMPLEMENT_MODULE(FMeshBuilderModule,MeshBuilder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-957151"></a>

## FMeshBuilderModule::BuildMesh

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 48 · function

```
bool FMeshBuilderModule::BuildMesh(FStaticMeshRenderData & OutRenderData,const FStaticMeshBuildParameters & BuildParameters)
```

AST · строки 48–52

```
51 Возвращает FStaticMeshBuilder().Build(OutRenderData, BuildParameters)
```

<a id="sym-957152"></a>

## FMeshBuilderModule::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 54 · function

```
bool FMeshBuilderModule::BuildMeshVertexPositions(UObject * Mesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

AST · строки 54–78

```
60 Объявляет — UStaticMesh* StaticMesh = Cast< UStaticMesh >(Mesh);
61 Если (StaticMesh)
64   Возвращает FStaticMeshBuilder().BuildMeshVertexPositions(StaticMesh, Indices, Vertices, Sections)
68 Если ( Mesh==nullptr )
70   Вызывает UE_LOGF(LogMeshBuilderModule, Warning, "NULL Mesh UObject passed to BuildMeshVertexPositions")
72 Иначе
72   Если (StaticMesh == nullptr)
74     Вызывает UE_LOGF(LogMeshBuilderModule, Warning, "Mesh UObject %ls (%ls) passed to BuildMeshVertexPositions could not be converted to a UStaticMesh", *Mesh->GetFName().ToString(), *Mesh->GetPathName())
77 Возвращает false
```

<a id="sym-957153"></a>

## FMeshBuilderModule::BuildSkeletalMesh

Source/Developer/MeshBuilder/Private/MeshBuilderModule.cpp, строка 80 · function

```
bool FMeshBuilderModule::BuildSkeletalMesh(FSkeletalMeshRenderData & OutRenderData,const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

AST · строки 80–84

```
83 Возвращает FSkeletalMeshBuilder().Build(OutRenderData, SkeletalMeshBuildParameters)
```

<a id="sym-957154"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/MeshBuilder/Private/MeshDescriptionHelper.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshDescriptionBuildStatistic)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-957155"></a>

## FMeshDescriptionHelper::FMeshDescriptionHelper

Source/Developer/MeshBuilder/Private/MeshDescriptionHelper.cpp, строка 29 · function

```
FMeshDescriptionHelper::FMeshDescriptionHelper(FMeshBuildSettings * InBuildSettings)
```

AST · строки 29–32

```
30 Инициализирует — : BuildSettings(InBuildSettings)
31 Пустое тело функции.
```

<a id="sym-957156"></a>

## FMeshDescriptionHelper::SetupRenderMeshDescription

Source/Developer/MeshBuilder/Private/MeshDescriptionHelper.cpp, строка 34 · function

```
void FMeshDescriptionHelper::SetupRenderMeshDescription(UObject * Owner,FMeshDescription & RenderMeshDescription,bool bForNanite,bool bNeedTangents)
```

AST · строки 34–130

```
36 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionHelper::SetupRenderMeshDescription)
38 Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(Owner);
39 Вызывает check(StaticMesh)
41 Объявляет — float ComparisonThreshold = (BuildSettings->bRemoveDegenerates && !bForNanite) ? THRESH_POINTS_ARE_SAME : 0.0f;
44 Если (RenderMeshDescription.NeedsCompact())
46   Объявляет — FElementIDRemappings Remappings;
47   Вызывает RenderMeshDescription.Compact(Remappings)
51 Вызывает FStaticMeshOperations::ValidateAndFixData(RenderMeshDescription, Owner->GetName())
54 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(RenderMeshDescription, ComparisonThreshold, *Owner->GetPathName())
56 Объявляет — FVertexInstanceArray& VertexInstanceArray = RenderMeshDescription.VertexInstances();
58 Объявляет — FStaticMeshAttributes Attributes(RenderMeshDescription);
59 Объявляет — TVertexInstanceAttributesRef<FVector3f> Normals = Attributes.GetVertexInstanceNormals();
60 Объявляет — TVertexInstanceAttributesRef<FVector3f> Tangents = Attributes.GetVertexInstanceTangents();
61 Объявляет — TVertexInstanceAttributesRef<float> BinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
63 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
65   Завершает вызов без значения
69 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, RenderMeshDescription, ComparisonThreshold)
71 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
73   Завершает вызов без значения
77 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals;
78 Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bComputeWeightedNormals ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None
79 Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRecomputeNormals ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None
80 Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bUseMikkTSpace ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None
83 Если (!bForNanite)
85   Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRemoveDegenerates ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None
88 Если (bNeedTangents)
90   Обновляет ComputeNTBsOptions операцией |= с BuildSettings->bRecomputeTangents ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None
94 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(RenderMeshDescription, ComputeNTBsOptions)
96 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
98   Завершает вызов без значения
101 Если (BuildSettings->bGenerateLightmapUVs && VertexInstanceArray.Num() > 0)
103   Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
104   Объявляет — int32 NumIndices = VertexInstanceUVs.GetNumChannels();
106   Если (BuildSettings->SrcLightmapIndex >= NumIndices)
108     Записывает в BuildSettings->SrcLightmapIndex значение 0
111   Если (BuildSettings->DstLightmapIndex >= NumIndices)
114     Если (BuildSettings->DstLightmapIndex >= MAX_MESH_TEXTURE_COORDS_MD)
116       Записывает в BuildSettings->DstLightmapIndex значение MAX_MESH_TEXTURE_COORDS_MD - 1
120     Вызывает VertexInstanceUVs.SetNumChannels(BuildSettings->DstLightmapIndex + 1)
121     Записывает в BuildSettings->DstLightmapIndex значение NumIndices
123   Вызывает FStaticMeshOperations::CreateLightMapUVLayout(RenderMeshDescription, BuildSettings->SrcLightmapIndex, BuildSettings->DstLightmapIndex, BuildSettings->MinLightmapResolution, (ELightmapUVVersion)StaticMesh->GetLightmapUVVersion(), OverlappingCorners)
```

<a id="sym-957157"></a>

## FMeshDescriptionHelper::ReduceLOD

Source/Developer/MeshBuilder/Private/MeshDescriptionHelper.cpp, строка 132 · function

```
void FMeshDescriptionHelper::ReduceLOD(const FMeshDescription & BaseMesh,FMeshDescription & DestMesh,const FMeshReductionSettings & ReductionSettings,const FOverlappingCorners & InOverlappingCorners,float & OutMaxDeviation)
```

AST · строки 132–147

```
134 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
135 Объявляет — IMeshReduction* MeshReduction = MeshReductionModule.GetStaticMeshReductionInterface();
138 Если (!MeshReduction)
141   Записывает в OutMaxDeviation значение 0.f
142   Завершает вызов без значения
145 Записывает в OutMaxDeviation значение ReductionSettings.MaxDeviation
146 Вызывает MeshReduction->ReduceMeshDescription(DestMesh, OutMaxDeviation, BaseMesh, InOverlappingCorners, ReductionSettings)
```

<a id="sym-957158"></a>

## FMeshDescriptionHelper::FindOverlappingCorners

Source/Developer/MeshBuilder/Private/MeshDescriptionHelper.cpp, строка 149 · function

```
void FMeshDescriptionHelper::FindOverlappingCorners(const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

Передаёт управление FStaticMeshOperations::FindOverlappingCorners с аргументами OverlappingCorners, MeshDescription, ComparisonThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, MeshDescription, ComparisonThreshold)
```

<a id="sym-957159"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogSkeletalMeshBuilder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-957160"></a>

## BuildNaniteFallbackMeshDescription

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 34 · function

```
void BuildNaniteFallbackMeshDescription(const USkeletalMesh * InSkeletalMesh,const Nanite::IBuilderModule::FOutputMeshData & InMeshData,FMeshDescription & OutMesh,const FSkeletalMeshUnifiedBoneIndices & UnifiedBoneIndices)
```

AST · строки 34–181

```
41 Объявляет — using UE::AnimationCore::FBoneWeights;
43 Вызывает OutMesh.Empty()
45 Объявляет — FSkeletalMeshAttributes Attributes(OutMesh);
46 Вызывает Attributes.Register()
48 Объявляет — const TArray<FSkinWeightProfileInfo>& SkinWeightProfiles = InSkeletalMesh->GetSkinWeightProfiles();
49 Перебор — for (const FSkinWeightProfileInfo& SkinWeightProfileInfo : SkinWeightProfiles)
51   Вызывает Attributes.RegisterSkinWeightAttribute(SkinWeightProfileInfo.Name)
54 Объявляет — const FReferenceSkeleton& RefSkeleton = InSkeletalMesh->GetRefSkeleton();
55 Объявляет — const int NumBones = RefSkeleton.GetRawBoneNum();
57 Объявляет — const int32 NumVertices = InMeshData.Vertices.Position.Num();
58 Объявляет — const int32 NumUVChannels = InMeshData.Vertices.UVs.Num();
59 Объявляет — const int32 NumTriangles = InMeshData.TriangleIndices.Num() / 3;
60 Объявляет — const int32 NumPolyGroups = InMeshData.Sections.Num();
62 Вызывает OutMesh.ReserveNewVertices(NumVertices)
63 Вызывает OutMesh.ReserveNewVertexInstances(NumVertices)
64 Вызывает OutMesh.ReserveNewTriangles(NumTriangles)
65 Вызывает OutMesh.ReserveNewPolygonGroups(NumPolyGroups)
67 Вызывает OutMesh.SetNumUVChannels(NumUVChannels)
68 Вызывает OutMesh.VertexInstanceAttributes().SetAttributeChannelCount(MeshAttribute::VertexInstance::TextureCoordinate, NumUVChannels)
69 Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
71   Вызывает OutMesh.ReserveNewUVs(NumVertices, UVChannelIndex)
74 Вызывает Attributes.ReserveNewBones(NumBones)
76 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
77 Объявляет — FSkinWeightsVertexAttributesRef VertexSkinWeights = Attributes.GetVertexSkinWeights();
79 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
80 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
81 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
82 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
83 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
85 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
87 Объявляет — FSkeletalMeshAttributes::FBoneNameAttributesRef BoneNames = Attributes.GetBoneNames();
88 Объявляет — FSkeletalMeshAttributes::FBoneParentIndexAttributesRef BoneParentIndices = Attributes.GetBoneParentIndices();
89 Объявляет — FSkeletalMeshAttributes::FBonePoseAttributesRef BonePoses = Attributes.GetBonePoses();
91 Цикл — for (int32 InVertIndex = 0; InVertIndex < NumVertices; ++InVertIndex)
93   Объявляет — const FVertexID VertexID(InVertIndex);
94   Объявляет — const FVertexInstanceID VertexInstanceID(InVertIndex);
97   Вызывает OutMesh.CreateVertexWithID(VertexID)
98   Вызывает OutMesh.CreateVertexInstanceWithID(VertexInstanceID, VertexID)
100   Объявляет — FVector3f Position = InMeshData.Vertices.Position[InVertIndex];
101   Объявляет — FVector3f TangentX = InMeshData.Vertices.TangentX[InVertIndex];
102   Объявляет — FVector3f TangentY = InMeshData.Vertices.TangentY[InVertIndex];
103   Объявляет — FVector3f TangentZ = InMeshData.Vertices.TangentZ[InVertIndex];
105   Объявляет — const uint32 NumBoneInfluences = InMeshData.Vertices.BoneIndices.Num();
106   Вызывает check(NumBoneInfluences == InMeshData.Vertices.BoneWeights.Num() && NumBoneInfluences <= MAX_TOTAL_INFLUENCES)
108   Объявляет — const float BinormalSign = GetBasisDeterminantSign(FVector(TangentX), FVector(TangentY), FVector(TangentZ));
109   Объявляет — const FColor Color = InMeshData.Vertices.Color.IsValidIndex(InVertIndex) ? InMeshData.Vertices.Color[InVertIndex] : FColor::White;
112   Вызывает VertexPositions.Set(VertexID, Position)
113   Вызывает VertexInstanceNormals.Set(VertexInstanceID, TangentZ)
114   Вызывает VertexInstanceTangents.Set(VertexInstanceID, TangentX)
115   Вызывает VertexInstanceBinormalSigns.Set(VertexInstanceID, BinormalSign)
116   Вызывает VertexInstanceColors.Set(VertexInstanceID, FVector4f(FLinearColor(Color)))
118   Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
120     Объявляет — const FVector2f UV = InMeshData.Vertices.UVs[UVChannelIndex][InVertIndex];
121     Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVChannelIndex, UV)
125   Объявляет — FBoneIndexType InfluenceBones[MAX_TOTAL_INFLUENCES] = {};
126   Объявляет — uint16 InfluenceWeights[MAX_TOTAL_INFLUENCES] = {};
128   Цикл — for (uint32 InfluenceIndex = 0; InfluenceIndex < NumBoneInfluences; ++InfluenceIndex)
130     Объявляет — const TArray<uint16>& BoneIndices = InMeshData.Vertices.BoneIndices[InfluenceIndex];
131     Объявляет — const TArray<uint16>& BoneWeights = InMeshData.Vertices.BoneWeights[InfluenceIndex];
133     Объявляет — uint16 BoneIndex = BoneIndices[InVertIndex];
135     Если (UnifiedBoneIndices.IsValid())
139       Записывает в BoneIndex значение UnifiedBoneIndices.GetUnifiedToSkeletonIndex(BoneIndex)
142     Записывает в InfluenceBones[InfluenceIndex] значение BoneIndex
143     Записывает в InfluenceWeights[InfluenceIndex] значение BoneWeights[InVertIndex]
146   Вызывает VertexSkinWeights.Set(VertexID, FBoneWeights::Create(InfluenceBones, InfluenceWeights))
149 Объявляет — const TArray<FSkeletalMaterial>& Materials = InSkeletalMesh->GetMaterials();
150 Перебор — for (const Nanite::FMeshDataSection& Section : InMeshData.Sections)
152   Объявляет — const FPolygonGroupID PolygonGroupID = OutMesh.CreatePolygonGroup();
153   Объявляет — const FName MaterialSlotName = Materials.IsValidIndex(Section.MaterialIndex) ? Materials[Section.MaterialIndex].ImportedMaterialSlotName : NAME_None;
155   Вызывает PolygonGroupMaterialSlotNames.Set(PolygonGroupID, MaterialSlotName)
157   Цикл — for (uint32 TriIndex = 0; TriIndex < Section.NumTriangles; ++TriIndex)
159     Объявляет — const FVertexInstanceID TriVertInstanceIDs[] = { FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 0]), FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 1]), FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 2]) };
165     Вызывает OutMesh.CreateTriangle(PolygonGroupID, MakeConstArrayView(TriVertInstanceIDs, 3))
170 Цикл — for (int Index = 0; Index < NumBones; ++Index)
172   Объявляет — const FMeshBoneInfo& BoneInfo = RefSkeleton.GetRawRefBoneInfo()[Index];
173   Объявляет — const FTransform& BoneTransform = RefSkeleton.GetRawRefBonePose()[Index];
175   Объявляет — const FBoneID BoneID = Attributes.CreateBone();
177   Вызывает BoneNames.Set(BoneID, BoneInfo.Name)
178   Вызывает BoneParentIndices.Set(BoneID, BoneInfo.ParentIndex)
179   Вызывает BonePoses.Set(BoneID, BoneTransform)
```

<a id="sym-957161"></a>

## SkeletalMeshBuilderPrivate::FContext::FContext

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 210 · function

```
SkeletalMeshBuilderPrivate::FContext::FContext(const FSkeletalMeshBuildParameters & InBuildParameters,const FMeshDescription * InSourceMeshDescription,FMeshDescription * OutFallbackMeshDescription,bool bInBuildNanite,bool bInBuildNaniteFallback,Nanite::FMeshDataSectionArray && InNaniteFallbackMeshSections={},TConstArrayView<uint16> UnifiedBoneMap={} )
```

AST · строки 210–237

```
219 Инициализирует — : SkeletalMesh(InBuildParameters.SkeletalMesh) , MeshUtilities(&FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities")) , SourceMeshDescription(InSourceMeshDescription) , FallbackMeshDescription(OutFallbackMeshDescription) , TargetPlatform(InBuildParameters.TargetPlatform) , LODIndex(InBuildParameters.LODIndex) , bRegenDepLODs(InBuildParameters.bRegenDepLODs) , bBuildNaniteFallback(bInBuildNaniteFallback) , NaniteFallbackMeshSections(InNaniteFallbackMeshSections) , UnifiedBoneIndices(UnifiedBoneMap)
230 Если (bInBuildNanite && SkeletalMesh->IsNaniteEnabled())
232   Записывает в NaniteBuilder значение &Nanite::IBuilderModule::Get()
233   Записывает в bNaniteAssembly значение SkeletalMesh->IsNaniteAssembly()
236 Вызывает Init()
```

<a id="sym-957162"></a>

## SkeletalMeshBuilderPrivate::FContext::FContext

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 239 · function

```
SkeletalMeshBuilderPrivate::FContext::FContext(const FContext & ParentContext,USkeletalMesh & AssemblyPartMesh)
```

AST · строки 239–250

```
240 Инициализирует — : SkeletalMesh(&AssemblyPartMesh) , MeshUtilities(ParentContext.MeshUtilities) , NaniteBuilder(ParentContext.NaniteBuilder) , TargetPlatform(ParentContext.TargetPlatform) , LODIndex(0) , bNaniteAssemblyPart(true) , UnifiedBoneIndices(ParentContext.UnifiedBoneIndices)
248 Записывает в SourceMeshDescription значение AssemblyPartMesh.GetMeshDescription(LODIndex)
249 Вызывает Init(&ParentContext)
```

<a id="sym-957163"></a>

## SkeletalMeshBuilderPrivate::FContext::IsNaniteBuildEnabled

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 252 · function

```
bool SkeletalMeshBuilderPrivate::FContext::IsNaniteBuildEnabled() const
```

Результат определяет оператор != для левого операнда NaniteBuilder и правого операнда nullptr.

AST · строки 252–252

```
252 Возвращает NaniteBuilder != nullptr
```

<a id="sym-957164"></a>

## SkeletalMeshBuilderPrivate::FContext::IsNaniteAssemblyBuild

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 253 · function

```
bool SkeletalMeshBuilderPrivate::FContext::IsNaniteAssemblyBuild() const
```

AST · строки 253–253

```
253 Возвращает bNaniteAssembly
```

<a id="sym-957165"></a>

## SkeletalMeshBuilderPrivate::FContext::IsNaniteAssemblyPartBuild

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 254 · function

```
bool SkeletalMeshBuilderPrivate::FContext::IsNaniteAssemblyPartBuild() const
```

AST · строки 254–254

```
254 Возвращает bNaniteAssemblyPart
```

<a id="sym-957166"></a>

## SkeletalMeshBuilderPrivate::FContext::GetLODModel

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 256 · function

```
FSkeletalMeshLODModel & SkeletalMeshBuilderPrivate::FContext::GetLODModel()
```

Границы Ctags · строки 256–265

```
258 Если (LODModelClone.IsValid())
260   Возвращает *LODModelClone
264 Возвращает SkeletalMesh->GetImportedModel()->LODModels[LODIndex]
```

<a id="sym-957167"></a>

## SkeletalMeshBuilderPrivate::FContext::GetNumTexCoords

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 267 · function

```
int32 SkeletalMeshBuilderPrivate::FContext::GetNumTexCoords() const
```

AST · строки 267–271

```
270 Возвращает FMath::Max<int32>(1, ImportData.NumTexCoords)
```

<a id="sym-957168"></a>

## SkeletalMeshBuilderPrivate::FContext::UnbindClothingAndBackup

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 273 · function

```
void SkeletalMeshBuilderPrivate::FContext::UnbindClothingAndBackup()
```

AST · строки 273–278

```
276 Записывает в BackupBuildStringID значение SkeletalMesh->GetImportedModel()->LODModels[LODIndex].BuildStringID
277 Вызывает FLODUtilities::UnbindClothingAndBackup(SkeletalMesh, ClothingBindings, LODIndex)
```

<a id="sym-957169"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildLODModel

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 280 · function

```
void SkeletalMeshBuilderPrivate::FContext::BuildLODModel()
```

AST · строки 280–349

```
282 Объявляет — FSkeletalMeshLODModel& LODModel = GetLODModel();
284 Объявляет — TArray<FVector3f> LODPoints;
285 Объявляет — TArray<SkeletalMeshImportData::FMeshWedge> LODWedges;
286 Объявляет — TArray<SkeletalMeshImportData::FMeshFace> LODFaces;
287 Объявляет — TArray<SkeletalMeshImportData::FVertInfluence> LODInfluences;
288 Объявляет — TArray<int32> LODPointToRawMap;
289 Вызывает ImportData.CopyLODImportData(LODPoints, LODWedges, LODFaces, LODInfluences, LODPointToRawMap)
292 Вызывает FLODUtilities::AdjustImportDataFaceMaterialIndex(SkeletalMesh->GetMaterials(), ImportData.Materials, LODFaces, LODIndex)
295 Вызывает MeshUtilities->BuildSkeletalMesh( LODModel, SkeletalMesh->GetPathName(), SkeletalMesh->GetRefSkeleton(), LODInfluences, LODWedges, LODFaces, LODPoints, LODPointToRawMap, Options )
308 Записывает в LODModel.NumTexCoords значение GetNumTexCoords()
311 Объявляет — TArray<FInlineReductionCacheData>& InlineReductionCacheDatas = SkeletalMesh->GetImportedModel()->InlineReductionCacheDatas;
312 Если (!InlineReductionCacheDatas.IsValidIndex(LODIndex))
314   Вызывает InlineReductionCacheDatas.AddDefaulted((LODIndex + 1) - InlineReductionCacheDatas.Num())
316 Если (ensure(InlineReductionCacheDatas.IsValidIndex(LODIndex)))
318   Вызывает InlineReductionCacheDatas[LODIndex].SetCacheGeometryInfo(LODModel)
323 Перебор — for (const Nanite::FMeshDataSection& FallbackSection : NaniteFallbackMeshSections)
325   Объявляет — int32 MaxOriginalDataSectionIndex = -1;
326   Если (LODModel.Sections.FindByPredicate( [&MaxOriginalDataSectionIndex, &FallbackSection](const FSkelMeshSection& Section) { MaxOriginalDataSectionIndex = FMath::Max(MaxOriginalDataSectionIndex, Section.OriginalDataSectionIndex); return Section.MaterialIndex == FallbackSection.MaterialIndex; }) == nullptr)
334     Объявляет — FSkelMeshSection& NewSection = LODModel.Sections.Emplace_GetRef();
335     Вызывает FMemory::Memzero(NewSection)
337     Записывает в NewSection.MaterialIndex значение FallbackSection.MaterialIndex
338     Записывает в NewSection.bDisabled значение true
339     Записывает в NewSection.bCastShadow значение EnumHasAnyFlags(FallbackSection.Flags, Nanite::EMeshDataSectionFlags::CastShadow)
340     Записывает в NewSection.bVisibleInRayTracing значение EnumHasAnyFlags(FallbackSection.Flags, Nanite::EMeshDataSectionFlags::VisibleInRayTracing)
341     Записывает в NewSection.OriginalDataSectionIndex значение MaxOriginalDataSectionIndex + 1
342     Записывает в NewSection.ChunkedParentSectionIndex значение INDEX_NONE
343     Записывает в NewSection.CorrespondClothAssetIndex значение INDEX_NONE
348 Вызывает LODModel.SyncronizeUserSectionsDataArray()
```

<a id="sym-957170"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildLODModel::__anon412a07410102

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 328 · function

```
SkeletalMeshBuilderPrivate::FContext::BuildLODModel::__anon412a07410102(const FSkelMeshSection& Section)
```

Лямбда AST · строки 328–331

```
327 Захват лямбды — [&MaxOriginalDataSectionIndex, &FallbackSection]
329 Записывает в MaxOriginalDataSectionIndex значение FMath::Max(MaxOriginalDataSectionIndex, Section.OriginalDataSectionIndex)
330 Возвращает Section.MaterialIndex == FallbackSection.MaterialIndex
```

<a id="sym-957171"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildNaniteAssemblyData

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 351 · function

```
bool SkeletalMeshBuilderPrivate::FContext::BuildNaniteAssemblyData()
```

AST · строки 351–434

```
353 Если (!NaniteAssembliesSupported())
355   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Failed to build Nanite Assembly skeletal mesh %ls. Nanite assemblies are not enabled for the project. " "Enable Nanite Foliage in the project settings or configure r.Nanite.AllowAssemblies=1 to enable support.", *SkeletalMesh->GetPathName())
358   Возвращает false
360 Если (!SkeletalMesh->HasCachedNaniteAssemblyReferences())
362   Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Failed to build Nanite Assembly skeletal mesh %ls. The referenced skeletal meshes were not cached before build.", *SkeletalMesh->GetPathName())
365   Возвращает false
369 Объявляет — const FNaniteAssemblyData& InAssemblyData = NaniteSettings.NaniteAssemblyData;
370 Объявляет — const TArray<TObjectPtr<USkeletalMesh>>& PartReferences = SkeletalMesh->GetCachedNaniteAssemblyReferences();
371 Вызывает check(PartReferences.Num() == InAssemblyData.Parts.Num())
373 Объявляет — TMap<USkeletalMesh*, Nanite::FAssemblyPartResourceRef> ResourceLookup;
374 Вызывает ResourceLookup.Reserve(PartReferences.Num())
376 Цикл — for (int32 PartIndex = 0; PartIndex < InAssemblyData.Parts.Num(); ++PartIndex)
378   Объявляет — Nanite::FAssemblyPartResourceRef Resource;
380   Если (USkeletalMesh* PartMesh = PartReferences[PartIndex])
382     Если (Nanite::FAssemblyPartResourceRef* ExistingResource = ResourceLookup.Find(PartMesh))
384       Записывает в Resource значение *ExistingResource
386     Иначе
388       Объявляет — FContext ChildContext(*this, *PartMesh);
392       Вызывает ChildContext.BuildLODModel()
394       Записывает в Resource значение ChildContext.BuildNaniteAssemblyPart()
395       Вызывает ResourceLookup.Add(PartMesh, Resource)
399   Если (!Resource.IsValid())
401     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Failed to build Nanite Assembly part from skeletal mesh (%ls). See previous line(s) for details.", *InAssemblyData.Parts[PartIndex].MeshObjectPath.GetAssetName())
404     Возвращает false
407   Объявляет — auto& OutPart = NaniteAssemblyData.Parts.AddDefaulted_GetRef();
408   Записывает в OutPart.Resource значение Resource
411   Объявляет — const TArray<int32>& MaterialRemap = InAssemblyData.Parts[PartIndex].MaterialRemap;
412   Цикл — for (int32 i = 0; i < Nanite::MaxSectionArraySize; ++i)
414     Если (MaterialRemap.Num() == 0)
417       Записывает в OutPart.MaterialRemap[i] значение i
419     Иначе
419       Если (MaterialRemap.IsValidIndex(i))
421         Записывает в OutPart.MaterialRemap[i] значение MaterialRemap[i]
423       Иначе
426         Записывает в OutPart.MaterialRemap[i] значение 0
431 Записывает в NaniteAssemblyData.Nodes значение InAssemblyData.Nodes
433 Возвращает true
```

<a id="sym-957172"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildNanite

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 436 · function

```
bool SkeletalMeshBuilderPrivate::FContext::BuildNanite(FSkeletalMeshRenderData & OutRenderData)
```

AST · строки 436–470

```
438 Вызывает check(IsNaniteBuildEnabled())
439 Вызывает check(!IsNaniteAssemblyBuild() || NaniteAssemblyData.IsValid())
441 Объявляет — Nanite::IBuilderModule::FInputMeshData InputMeshData;
442 Вызывает InitNaniteBuildInput(InputMeshData)
444 Объявляет — const bool bGenerateFallback = AllowFallbackGeneration();
445 Объявляет — Nanite::IBuilderModule::FOutputMeshData FallbackMeshData;
447 Объявляет — Nanite::FResources& NaniteResources = *OutRenderData.NaniteResourcesPtr.Get();
448 Если (!NaniteBuilder->Build( NaniteResources, InputMeshData, bGenerateFallback ? &FallbackMeshData : nullptr, nullptr, // OutRayTracingFallbackMeshData nullptr, // RayTracingFallbackBuildSettings NaniteSettings, IsNaniteAssemblyBuild() ? &NaniteAssemblyData : nullptr))
457   Возвращает false
461 Если (bGenerateFallback)
463   Вызывает check(FallbackMeshDescription)
464   Вызывает BuildNaniteFallbackMeshDescription(SkeletalMesh, FallbackMeshData, *FallbackMeshDescription, UnifiedBoneIndices)
466   Записывает в NaniteFallbackMeshSections значение MoveTemp(FallbackMeshData.Sections)
469 Возвращает true
```

<a id="sym-957173"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildNaniteAssemblyPart

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 472 · function

```
Nanite::FAssemblyPartResourceRef SkeletalMeshBuilderPrivate::FContext::BuildNaniteAssemblyPart()
```

AST · строки 472–481

```
474 Вызывает check(IsNaniteAssemblyPartBuild())
475 Вызывает check(NaniteAssembliesSupported())
477 Объявляет — Nanite::IBuilderModule::FInputMeshData InputMeshData;
478 Вызывает InitNaniteBuildInput(InputMeshData)
480 Возвращает NaniteBuilder->BuildAssemblyPart(InputMeshData, NaniteSettings)
```

<a id="sym-957174"></a>

## SkeletalMeshBuilderPrivate::FContext::RestoreClothingFromBackup

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 483 · function

```
void SkeletalMeshBuilderPrivate::FContext::RestoreClothingFromBackup()
```

AST · строки 483–491

```
485 Вызывает FLODUtilities::RestoreClothingFromBackup(SkeletalMesh, ClothingBindings, LODIndex)
487 Объявляет — FSkeletalMeshLODModel& LODModel = GetLODModel();
488 Вызывает LODModel.SyncronizeUserSectionsDataArray()
489 Записывает в LODModel.NumTexCoords значение GetNumTexCoords()
490 Записывает в LODModel.BuildStringID значение BackupBuildStringID
```

<a id="sym-957175"></a>

## SkeletalMeshBuilderPrivate::FContext::BuildMorphTargets

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 493 · function

```
void SkeletalMeshBuilderPrivate::FContext::BuildMorphTargets()
```

AST · строки 493–499

```
495 Если (ImportData.MorphTargetNames.Num() > 0)
497   Вызывает FLODUtilities::BuildMorphTargets(SkeletalMesh, *SourceMeshDescription, ImportData, LODIndex, !Options.bComputeNormals, !Options.bComputeTangents, Options.bUseMikkTSpace, Options.OverlappingThresholds)
```

<a id="sym-957176"></a>

## SkeletalMeshBuilderPrivate::FContext::UpdateAlternateSkinWeights

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 501 · function

```
void SkeletalMeshBuilderPrivate::FContext::UpdateAlternateSkinWeights()
```

AST · строки 501–510

```
504 Вызывает GetLODModel().SkinWeightProfiles.Reset()
506 Перебор — for (const FSkinWeightProfileInfo& ProfileInfo : SkeletalMesh->GetSkinWeightProfiles())
508   Вызывает FLODUtilities::UpdateAlternateSkinWeights(SkeletalMesh, ProfileInfo.Name, LODIndex, Options)
```

<a id="sym-957177"></a>

## SkeletalMeshBuilderPrivate::FContext::UpdateLODInfoVertexAttributes

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 512 · function

```
void SkeletalMeshBuilderPrivate::FContext::UpdateLODInfoVertexAttributes()
```

Передаёт управление FLODUtilities::UpdateLODInfoVertexAttributes с аргументами SkeletalMesh, LODIndex, LODIndex, /*CopyAttributeValues*/true. Сам вызов записан как отдельная инструкция.

AST · строки 512–515

```
514 Вызывает FLODUtilities::UpdateLODInfoVertexAttributes(SkeletalMesh, LODIndex, LODIndex, /*CopyAttributeValues*/true)
```

<a id="sym-957178"></a>

## SkeletalMeshBuilderPrivate::FContext::PerformReductions

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 517 · function

```
void SkeletalMeshBuilderPrivate::FContext::PerformReductions()
```

AST · строки 517–553

```
519 Объявляет — FSkeletalMeshUpdateContext UpdateContext;
520 Записывает в UpdateContext.SkeletalMesh значение SkeletalMesh
523 Если (SkeletalMesh->IsReductionActive(LODIndex))
526   Если (LODInfo->ReductionSettings.BaseLOD == LODIndex && SkeletalMesh->HasMeshDescription(LODIndex))
528     Ветка препроцессора — #if WITH_EDITORONLY_DATA
529       Если (LODIndex == 0)
531         Если (const UAssetImportData* AssetImportData = SkeletalMesh->GetAssetImportData())
533           Записывает в SkeletalMesh->GetLODInfo(LODIndex)->SourceImportFilename значение AssetImportData->GetFirstFilename()
538   Вызывает FLODUtilities::SimplifySkeletalMeshLOD(UpdateContext, LODIndex, TargetPlatform, false)
540 Иначе
542   Если (LODInfo->BonesToRemove.Num() > 0 && SkeletalMesh->GetSkeleton())
544     Объявляет — TArray<FName> BonesToRemove;
545     Вызывает BonesToRemove.Reserve(LODInfo->BonesToRemove.Num())
546     Перебор — for (const FBoneReference& BoneReference : LODInfo->BonesToRemove)
548       Вызывает BonesToRemove.Add(BoneReference.BoneName)
550     Вызывает MeshUtilities->RemoveBonesFromMesh(SkeletalMesh, LODIndex, &BonesToRemove)
```

<a id="sym-957179"></a>

## SkeletalMeshBuilderPrivate::FContext::RegenerateDependentLODs

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 555 · function

```
void SkeletalMeshBuilderPrivate::FContext::RegenerateDependentLODs()
```

AST · строки 555–561

```
557 Если (bRegenDepLODs)
559   Вызывает FLODUtilities::RegenerateDependentLODs(SkeletalMesh, LODIndex, TargetPlatform)
```

<a id="sym-957180"></a>

## SkeletalMeshBuilderPrivate::FContext::AllowFallbackGeneration

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 563 · function

```
bool SkeletalMeshBuilderPrivate::FContext::AllowFallbackGeneration() const
```

AST · строки 563–566

```
565 Возвращает IsNaniteBuildEnabled() && bBuildNaniteFallback && FallbackMeshDescription != nullptr
```

<a id="sym-957181"></a>

## SkeletalMeshBuilderPrivate::FContext::Init

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 569 · function

```
void SkeletalMeshBuilderPrivate::FContext::Init(const FContext * ParentContext=nullptr)
```

AST · строки 569–665

```
571 Вызывает check(SkeletalMesh->GetImportedModel())
572 Вызывает check(SkeletalMesh->GetImportedModel()->LODModels.IsValidIndex(LODIndex))
574 Записывает в LODInfo значение SkeletalMesh->GetLODInfo(LODIndex)
575 Вызывает check(LODInfo)
577 Вызывает check(SourceMeshDescription)
579 Если (IsNaniteAssemblyPartBuild())
583   Записывает в LODModelClone значение MakeUnique<FSkeletalMeshLODModel>()
584   Вызывает FSkeletalMeshLODModel::CopyStructure(LODModelClone.Get(), &SkeletalMesh->GetImportedModel()->LODModels[LODIndex])
586 Записывает в ImportData значение FSkeletalMeshImportData::CreateFromMeshDescription(*SourceMeshDescription)
589 Вызывает Options.FillOptions(LODInfo->BuildSettings)
590 Записывает в Options.TargetPlatform значение TargetPlatform
593 Обновляет Options.bComputeNormals операцией |= с !ImportData.bHasNormals
594 Обновляет Options.bComputeTangents операцией |= с !ImportData.bHasTangents
596 Если (IsNaniteBuildEnabled())
598   Записывает в NaniteSettings значение SkeletalMesh->NaniteSettings
599   Вызывает Nanite::CorrectFallbackSettings(NaniteSettings, SourceMeshDescription->Triangles().Num(), IsNaniteAssemblyBuild(), /* bIsRayTracing */ false)
600   Если (IsNaniteAssemblyPartBuild())
602     Вызывает check(ParentContext != nullptr)
603     Вызывает Nanite::InheritAssemblySettings(NaniteSettings, ParentContext->NaniteSettings)
607   Если (NaniteSettings.ShapePreservation == ENaniteShapePreservation::Voxelize && !NaniteVoxelsSupported())
609     Вызывает UE_LOGF(LogSkeletalMesh, Warning, "Skeletal mesh %ls has Shape Preservation set to \"Voxelize\", but voxels aren't enabled for the project. " "Voxelization will be disabled for the mesh. Enable Nanite Foliage in the project settings or configure " "r.Nanite.AllowVoxels=1 to enable support.", *SkeletalMesh->GetFullName())
612     Записывает в NaniteSettings.ShapePreservation значение ENaniteShapePreservation::None
615   Если (Options.bComputeNormals && ImportData.bHasNormals)
619     Записывает в Options.bComputeNormals значение false
623   Записывает в Options.bComputeTangents значение false
626   Записывает в Options.bCacheOptimize значение false
629 Объявляет — const int32 NumVertexInstances = SourceMeshDescription->VertexInstances().GetArraySize();
630 Если (NumVertexInstances >= 100000 * 3)
635   Записывает в Options.bCacheOptimize значение false
638 Если (IsNaniteAssemblyBuild())
641   Вызывает SkeletalMesh->CalculateInvRefMatrices()
644   Объявляет — const uint32 NumBones = SkeletalMesh->GetRefSkeleton().GetRawBoneNum();
645   Вызывает NaniteAssemblyData.ComposedRefPose.SetNumUninitialized(NumBones)
646   Цикл — for (uint32 i = 0; i < NumBones; ++i)
648     Записывает в NaniteAssemblyData.ComposedRefPose[i] значение FMatrix44f(SkeletalMesh->GetComposedRefPoseMatrix(i))
656   Если (UnifiedBoneIndices.IsValid())
658     Вызывает NaniteAssemblyData.SkeletonToUnifiedBoneIndex.SetNumUninitialized(NumBones)
659     Цикл — for (uint32 i = 0; i < NumBones; ++i)
661       Записывает в NaniteAssemblyData.SkeletonToUnifiedBoneIndex[i] значение UnifiedBoneIndices.GetSkeletonToUnifiedIndex(i)
```

<a id="sym-957182"></a>

## SkeletalMeshBuilderPrivate::FContext::InitNaniteBuildInput

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 667 · function

```
void SkeletalMeshBuilderPrivate::FContext::InitNaniteBuildInput(Nanite::IBuilderModule::FInputMeshData & InputMeshData)
```

AST · строки 667–795

```
669 Вызывает check(IsNaniteBuildEnabled())
671 Объявляет — const FSkeletalMeshLODModel& LODModel = GetLODModel();
674 Записывает в InputMeshData.NumTexCoords значение LODModel.NumTexCoords
676 Вызывает InputMeshData.MaterialIndices.SetNumUninitialized(LODModel.IndexBuffer.Num() / 3)
678 Вызывает InputMeshData.Vertices.Position.SetNumUninitialized(LODModel.NumVertices)
679 Вызывает InputMeshData.Vertices.TangentX.SetNumUninitialized(LODModel.NumVertices)
680 Вызывает InputMeshData.Vertices.TangentY.SetNumUninitialized(LODModel.NumVertices)
681 Вызывает InputMeshData.Vertices.TangentZ.SetNumUninitialized(LODModel.NumVertices)
683 Вызывает InputMeshData.Vertices.UVs.SetNum(LODModel.NumTexCoords)
684 Цикл — for (uint32 UVCoord = 0; UVCoord < LODModel.NumTexCoords; ++UVCoord)
686   Вызывает InputMeshData.Vertices.UVs[UVCoord].SetNumUninitialized(LODModel.NumVertices)
691 Объявляет — bool b16BitSkinning = false;
692 Записывает в InputMeshData.NumBoneInfluences значение 0
693 Перебор — for (const FSkelMeshSection& Section : LODModel.Sections)
695   Записывает в InputMeshData.NumBoneInfluences значение FMath::Max< uint8 >(InputMeshData.NumBoneInfluences, uint32(Section.MaxBoneInfluences))
696   Обновляет b16BitSkinning операцией |= с Section.Use16BitBoneIndex()
699 Вызывает InputMeshData.Vertices.BoneIndices.SetNum(InputMeshData.NumBoneInfluences)
700 Вызывает InputMeshData.Vertices.BoneWeights.SetNum(InputMeshData.NumBoneInfluences)
701 Цикл — for (uint32 Influence = 0; Influence < InputMeshData.NumBoneInfluences; ++Influence)
703   Вызывает InputMeshData.Vertices.BoneIndices[Influence].SetNumZeroed(LODModel.NumVertices)
704   Вызывает InputMeshData.Vertices.BoneWeights[Influence].SetNumZeroed(LODModel.NumVertices)
710 Записывает в InputMeshData.TriangleIndices значение LODModel.IndexBuffer
712 Объявляет — uint32 CheckIndices = 0;
713 Объявляет — uint32 CheckVertices = 0;
715 Объявляет — bool bLogOnce = false;
717 Цикл — for (int32 SectionIndex = 0; SectionIndex < LODModel.Sections.Num(); ++SectionIndex)
719   Объявляет — const FSkelMeshSection& Section = LODModel.Sections[SectionIndex];
721   Вызывает check(CheckIndices == Section.BaseIndex)
722   Вызывает check(CheckVertices == Section.BaseVertexIndex)
724   Цикл — for (int32 VertIndex = 0; VertIndex < Section.SoftVertices.Num(); ++VertIndex)
726     Объявляет — const FSoftSkinVertex& SoftVertex = Section.SoftVertices[VertIndex];
728     Записывает в InputMeshData.Vertices.Position[Section.BaseVertexIndex + VertIndex] значение SoftVertex.Position
729     Записывает в InputMeshData.Vertices.TangentX[Section.BaseVertexIndex + VertIndex] значение SoftVertex.TangentX
730     Записывает в InputMeshData.Vertices.TangentY[Section.BaseVertexIndex + VertIndex] значение SoftVertex.TangentY
731     Записывает в InputMeshData.Vertices.TangentZ[Section.BaseVertexIndex + VertIndex] значение SoftVertex.TangentZ
733     Обновляет InputMeshData.VertexBounds операцией += с SoftVertex.Position
735     Цикл — for (uint32 UVCoord = 0; UVCoord < LODModel.NumTexCoords; ++UVCoord)
737       Записывает в InputMeshData.Vertices.UVs[UVCoord][Section.BaseVertexIndex + VertIndex] значение SoftVertex.UVs[UVCoord]
740     Цикл — for (int32 Influence = 0; Influence < Section.MaxBoneInfluences; ++Influence)
742       Объявляет — FBoneIndexType BoneIndex = Section.BoneMap[SoftVertex.InfluenceBones[Influence]];
744       Если (UnifiedBoneIndices.IsValid())
746         Объявляет — const FBoneIndexType PreRemapBoneIndex = BoneIndex;
747         Объявляет — const FBoneIndexType PreRemapLocalIndex = SoftVertex.InfluenceBones[Influence];
748         Объявляет — const uint16 InfluenceWeight = SoftVertex.InfluenceWeights[Influence];
751         Записывает в BoneIndex значение UnifiedBoneIndices.GetSkeletonToUnifiedIndex(PreRemapBoneIndex)
753         Если (BoneIndex == INVALID_BONE_INDEX && InfluenceWeight != 0)
755           Если (!bLogOnce)
757             Вызывает UE_LOG(LogSkeletalMesh, Error, TEXT("Nanite ISKM encode: skeleton bone %u (from Section.BoneMap[%u]) has no unified mapping " "but vertex has non-zero weight %u. Nanite vertex would reference an invalid transform slot. " "Falling back to bone 0 (root) with zero weight for this influence."), (uint32)PreRemapBoneIndex, (uint32)PreRemapLocalIndex, (uint32)InfluenceWeight)
764             Записывает в bLogOnce значение true
766           Записывает в BoneIndex значение 0
767           Записывает в InputMeshData.Vertices.BoneIndices[Influence][Section.BaseVertexIndex + VertIndex] значение 0
768           Записывает в InputMeshData.Vertices.BoneWeights[Influence][Section.BaseVertexIndex + VertIndex] значение 0
769           Переходит к следующей итерации — continue;
773       Записывает в InputMeshData.Vertices.BoneIndices[Influence][Section.BaseVertexIndex + VertIndex] значение BoneIndex
774       Записывает в InputMeshData.Vertices.BoneWeights[Influence][Section.BaseVertexIndex + VertIndex] значение SoftVertex.InfluenceWeights[Influence]
780   Цикл — for (uint32 MaterialIndex = 0; MaterialIndex < Section.NumTriangles; ++MaterialIndex)
782     Записывает в InputMeshData.MaterialIndices[(CheckIndices / 3) + MaterialIndex] значение Section.MaterialIndex
785   Обновляет CheckIndices операцией += с Section.NumTriangles * 3
786   Обновляет CheckVertices операцией += с Section.NumVertices
789 Вызывает check(CheckVertices == LODModel.NumVertices)
790 Вызывает check(CheckIndices == LODModel.IndexBuffer.Num())
792 Вызывает InputMeshData.TriangleCounts.Add(LODModel.IndexBuffer.Num() / 3)
794 Записывает в InputMeshData.Sections значение Nanite::BuildMeshSections(LODModel.Sections)
```

<a id="sym-957183"></a>

## FSkeletalMeshBuilder::FSkeletalMeshBuilder

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 804 · function

```
FSkeletalMeshBuilder::FSkeletalMeshBuilder()
```

AST · строки 804–806

```
805 Пустое тело функции.
```

<a id="sym-957184"></a>

## FinalizeContext

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 808 · function

```
bool FinalizeContext(FScopedSlowTask & SlowTask,SkeletalMeshBuilderPrivate::FContext & Context)
```

AST · строки 808–832

```
811 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "RebuildMorphTarget", "Rebuilding morph targets..."))
812 Вызывает Context.BuildMorphTargets()
815 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "RebuildAlternateSkinning", "Rebuilding alternate skinning..."))
816 Вызывает Context.UpdateAlternateSkinWeights()
819 Вызывает Context.UpdateLODInfoVertexAttributes()
821 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "RegenerateLOD", "Regenerate LOD..."))
822 Вызывает Context.PerformReductions()
825 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "RebuildClothing", "Rebuilding clothing..."))
826 Вызывает Context.RestoreClothingFromBackup()
828 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "RegenerateDependentLODs", "Regenerate Dependent LODs..."))
829 Вызывает Context.RegenerateDependentLODs()
831 Возвращает true
```

<a id="sym-957185"></a>

## BuildNanite

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 834 · function

```
bool BuildNanite(FScopedSlowTask & SlowTask,SkeletalMeshBuilderPrivate::FContext & Context,FSkeletalMeshRenderData & OutRenderData)
```

AST · строки 834–860

```
836 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshBuilder::BuildNanite)
838 Вызывает check(Context.IsNaniteBuildEnabled())
840 Вызывает ClearNaniteResources(OutRenderData.NaniteResourcesPtr)
842 Если (Context.IsNaniteAssemblyBuild())
844   Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "BuildingNaniteAssembly", "Building Nanite assembly parts..."))
845   Если (!Context.BuildNaniteAssemblyData())
847     Возвращает false
851 Вызывает SlowTask.EnterProgressFrame(1.0f, NSLOCTEXT("SkeltalMeshBuilder", "BuildingNaniteData", "Building Nanite data..."))
853 Объявляет — bool bBuildSuccess = Context.BuildNanite(OutRenderData);
854 Если (!bBuildSuccess)
856   Вызывает UE_LOGF(LogSkeletalMesh, Error, "Failed to build Nanite for skeletal mesh. See previous line(s) for details.")
859 Возвращает bBuildSuccess
```

<a id="sym-957186"></a>

## FSkeletalMeshBuilder::Build

Source/Developer/MeshBuilder/Private/SkeletalMeshBuilder.cpp, строка 862 · function

```
bool FSkeletalMeshBuilder::Build(FSkeletalMeshRenderData & OutRenderData,const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

AST · строки 862–968

```
864 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshBuilder::Build)
866 Объявляет — FMeshDescription* MeshDescriptionPtr = SkeletalMeshBuildParameters.SkeletalMesh->GetMeshDescription(SkeletalMeshBuildParameters.LODIndex);
867 Если (!MeshDescriptionPtr)
869   Вызывает UE_LOGF(LogSkeletalMesh, Error, "Failed to build skeletal mesh. Invalid Mesh Description at LODIndex %d", SkeletalMeshBuildParameters.LODIndex)
870   Возвращает false
872 Объявляет — FSkeletalMeshConstAttributes MeshAttributes(*MeshDescriptionPtr);
874 Объявляет — const bool bHasClothing = SkeletalMeshBuildParameters.SkeletalMesh->GetMeshClothingAssets().Num() > 0;
875 Объявляет — const bool bHasMorphTargets = MeshAttributes.GetMorphTargetNames().Num() > 0;
876 Объявляет — const bool bBuildNanite = SkeletalMeshBuildParameters.SkeletalMesh->IsNaniteEnabled() && SkeletalMeshBuildParameters.LODIndex == 0;
877 Объявляет — const bool bAssemblyBuild = bBuildNanite && SkeletalMeshBuildParameters.SkeletalMesh->IsNaniteAssembly();
880 Объявляет — const bool bBuildNaniteFallback = bAssemblyBuild;
882 Объявляет — const float TaskTotal = 5.01f /*FinalizeContext*/ + 1.0f /* BuildLODModel */ + (bBuildNanite ? 1.0f : 0.0f) + (bAssemblyBuild ? 1.0f : 0.0f);
888 Объявляет — FScopedSlowTask SlowTask(TaskTotal, NSLOCTEXT("SkeletalMeshBuilder", "BuildingSkeletalMeshLOD", "Building skeletal mesh LOD"));
889 Вызывает SlowTask.MakeDialog()
892 Объявляет — FScopedSkeletalMeshPostEditChange ScopedPostEditChange(SkeletalMeshBuildParameters.SkeletalMesh, false, false);
894 Если (bBuildNaniteFallback)
896   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FSkeletalMeshBuilder::BuildNanite)
898   Объявляет — FMeshDescription FallbackMeshDescription;
899   Объявляет — Nanite::FMeshDataSectionArray NaniteFallbackMeshSections;
901   Объявляет — SkeletalMeshBuilderPrivate::FContext NaniteContext( SkeletalMeshBuildParameters, MeshDescriptionPtr, &FallbackMeshDescription, bBuildNanite, bBuildNaniteFallback, {}, OutRenderData.GetUnifiedBoneMap() );
910   Вызывает check(NaniteContext.IsNaniteBuildEnabled())
913   Вызывает NaniteContext.UnbindClothingAndBackup()
915   Вызывает NaniteContext.BuildLODModel()
917   Если (!BuildNanite(SlowTask, NaniteContext, OutRenderData))
919     Возвращает false
922   Записывает в NaniteFallbackMeshSections значение MoveTemp(NaniteContext.NaniteFallbackMeshSections)
925   Объявляет — SkeletalMeshBuilderPrivate::FContext Context( SkeletalMeshBuildParameters, &FallbackMeshDescription, nullptr /* FallbackMeshDescription */, false /* bBuildNanite */, false /* bBuildNaniteFallback */, MoveTemp(NaniteFallbackMeshSections), OutRenderData.GetUnifiedBoneMap() );
935   Вызывает SlowTask.EnterProgressFrame(1.0f)
936   Вызывает Context.BuildLODModel()
938   Возвращает FinalizeContext(SlowTask, Context)
940 Иначе
942   Объявляет — SkeletalMeshBuilderPrivate::FContext Context( SkeletalMeshBuildParameters, MeshDescriptionPtr, nullptr /* FallbackMeshDescription */, bBuildNanite, false /* bBuildNaniteFallback */, {}, OutRenderData.GetUnifiedBoneMap() );
953   Вызывает Context.UnbindClothingAndBackup()
955   Вызывает SlowTask.EnterProgressFrame(1.0f)
956   Вызывает Context.BuildLODModel()
958   Если (bBuildNanite)
960     Если (!BuildNanite(SlowTask, Context, OutRenderData))
962       Возвращает false
966   Возвращает FinalizeContext(SlowTask, Context)
```

<a id="sym-957187"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogStaticMeshBuilder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-957188"></a>

## BuildAllBufferOptimizations

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 28 · prototype

```
void BuildAllBufferOptimizations(struct FStaticMeshLODResources & StaticMeshLOD,const struct FMeshBuildSettings & LODBuildSettings,TArray<uint32> & IndexBuffer,bool bNeeds32BitIndices,const FConstMeshBuildVertexView & BuildVertices)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 716](symbols-0958.md#sym-957201)

<a id="sym-957189"></a>

## FStaticMeshBuilder::FStaticMeshBuilder

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 36 · function

```
FStaticMeshBuilder::FStaticMeshBuilder()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-957190"></a>

## UseNativeQuadraticReduction

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 41 · function

```
bool UseNativeQuadraticReduction()
```

AST · строки 41–52

```
44 Объявляет — IMeshReduction* ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface").GetStaticMeshReductionInterface();
46 Объявляет — FString VersionString = ReductionModule->GetVersionString();
47 Объявляет — TArray<FString> SplitVersionString;
48 Вызывает VersionString.ParseIntoArray(SplitVersionString, TEXT("_"), true)
50 Объявляет — bool bUseQuadricSimplier = SplitVersionString[0].Equals("QuadricMeshReduction");
51 Возвращает bUseQuadricSimplier
```

<a id="sym-957191"></a>

## ComputeBoundsFromPositionBuffer

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 58 · function

```
void ComputeBoundsFromPositionBuffer(const FPositionVertexBuffer & UsePositionBuffer,FBoxSphereBounds & BoundsOut)
```

AST · строки 58–78

```
61 Объявляет — FBounds3f Bounds;
62 Цикл — for (uint32 VertexIndex = 0; VertexIndex < UsePositionBuffer.GetNumVertices(); VertexIndex++)
64   Обновляет Bounds операцией += с UsePositionBuffer.VertexPosition(VertexIndex)
68 Объявляет — FVector3f Center = Bounds.GetCenter();
69 Объявляет — float RadiusSqr = 0.0f;
70 Цикл — for (uint32 VertexIndex = 0; VertexIndex < UsePositionBuffer.GetNumVertices(); VertexIndex++)
72   Записывает в RadiusSqr значение FMath::Max( RadiusSqr, ( UsePositionBuffer.VertexPosition(VertexIndex) - Center ).SizeSquared() )
75 Записывает в BoundsOut.Origin значение FVector(Center)
76 Записывает в BoundsOut.BoxExtent значение FVector(Bounds.GetExtent())
77 Записывает в BoundsOut.SphereRadius значение FMath::Sqrt( RadiusSqr )
```

<a id="sym-957192"></a>

## ComputeBoundsFromVertexList

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 84 · function

```
void ComputeBoundsFromVertexList(const TArray<FStaticMeshBuildVertex> & Vertices,FBoxSphereBounds & BoundsOut)
```

AST · строки 84–104

```
87 Объявляет — FBounds3f Bounds;
88 Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); VertexIndex++)
90   Обновляет Bounds операцией += с Vertices[VertexIndex].Position
94 Объявляет — FVector3f Center = Bounds.GetCenter();
95 Объявляет — float RadiusSqr = 0.0f;
96 Цикл — for (int32 VertexIndex = 0; VertexIndex < Vertices.Num(); VertexIndex++)
98   Записывает в RadiusSqr значение FMath::Max( RadiusSqr, ( Vertices[VertexIndex].Position - Center ).SizeSquared() )
101 Записывает в BoundsOut.Origin значение FVector(Center)
102 Записывает в BoundsOut.BoxExtent значение FVector(Bounds.GetExtent())
103 Записывает в BoundsOut.SphereRadius значение FMath::Sqrt( RadiusSqr )
```

<a id="sym-957193"></a>

## ScaleStaticMeshVertex

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 106 · function

```
void ScaleStaticMeshVertex(FVector3f & Position,FVector3f & TangentX,FVector3f & TangentY,FVector3f & TangentZ,FVector3f Scale,bool bNeedTangents,bool bUseLegacyTangentScaling)
```

AST · строки 106–141

```
116 Обновляет Position операцией *= с Scale
117 Если (bNeedTangents)
119   Если (bUseLegacyTangentScaling)
122     Обновляет TangentX операцией /= с Scale
123     Обновляет TangentY операцией /= с Scale
125   Иначе
128     Обновляет TangentX операцией *= с Scale
129     Обновляет TangentY операцией *= с Scale
131   Вызывает TangentX.Normalize()
132   Вызывает TangentY.Normalize()
134 Иначе
136   Записывает в TangentX значение FVector3f(1.0f, 0.0f, 0.0f)
137   Записывает в TangentY значение FVector3f(0.0f, 1.0f, 0.0f)
139 Обновляет TangentZ операцией /= с Scale
140 Вызывает TangentZ.Normalize()
```

<a id="sym-957194"></a>

## FStaticMeshNaniteBuildContext::IsValid

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 155 · function

```
bool FStaticMeshNaniteBuildContext::IsValid() const
```

Результат определяет оператор != для левого операнда StaticMesh и правого операнда nullptr.

AST · строки 155–155

```
155 Возвращает StaticMesh != nullptr
```

<a id="sym-957195"></a>

## PrepareNaniteStaticMeshBuild

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 158 · function

```
bool PrepareNaniteStaticMeshBuild(FStaticMeshNaniteBuildContext & OutContext,UStaticMesh * StaticMesh,const ITargetPlatform * TargetPlatform,FStaticMeshNaniteBuildContext * ParentContext=nullptr)
```

AST · строки 158–269

```
164 Вызывает check(ParentContext == nullptr || ParentContext->IsValid())
166 Если (ParentContext == nullptr && !StaticMesh->IsNaniteEnabled())
169   Возвращает false
172 Объявляет — const bool bIsAssembly = StaticMesh->GetNaniteSettings().NaniteAssemblyData.IsValid();
173 Объявляет — const bool bTargetSupportsNanite = DoesTargetPlatformSupportNanite(TargetPlatform);
174 Объявляет — FStaticMeshSourceModel& LOD0SourceModel = StaticMesh->GetSourceModel(0);
175 Объявляет — FStaticMeshSourceModel& HiResSourceModel = StaticMesh->GetHiResSourceModel();
176 Объявляет — const bool bHasHiResSourceModel = HiResSourceModel.IsMeshDescriptionValid();
178 Если (!bTargetSupportsNanite && bHasHiResSourceModel)
186   Возвращает false
189 Объявляет — const FMeshDescription* LOD0MeshDescription = LOD0SourceModel.GetOrCacheMeshDescription();
190 Если (LOD0MeshDescription == nullptr)
192   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Invalid mesh description during Nanite build [%ls].", *StaticMesh->GetFullName())
193   Возвращает false
195 Если (LOD0MeshDescription->IsEmpty())
197   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Empty mesh description during Nanite build [%ls].", *StaticMesh->GetFullName())
198   Возвращает false
206 Объявляет — bool bUseHiResSourceModel = false;
207 Если (bTargetSupportsNanite && bHasHiResSourceModel)
209   Если (const FMeshDescription* HiResMeshDescription = HiResSourceModel.GetOrCacheMeshDescription())
211     Если (HiResMeshDescription->IsEmpty())
213       Вызывает UE_LOGF(LogStaticMeshBuilder, Display, "Invalid hi-res mesh description during Nanite build [%ls]. The hi-res mesh is empty. " "This is not supported and LOD 0 will be used as a fallback to build Nanite data.", *StaticMesh->GetFullName())
217     Иначе
221       Объявляет — const int32 NumLOD0PolyGroups = LOD0MeshDescription->PolygonGroups().Num();
222       Если (HiResMeshDescription->PolygonGroups().Num() > NumLOD0PolyGroups)
224         Вызывает UE_LOGF(LogStaticMeshBuilder, Display, "Invalid hi-res mesh description during Nanite build [%ls]. " "The number of sections from the hires mesh is higher than LOD 0 section count. " "This is not supported and LOD 0 will be used as a fallback to build Nanite data.", *StaticMesh->GetFullName())
228       Иначе
230         Если (HiResMeshDescription->PolygonGroups().Num() < NumLOD0PolyGroups)
232           Вызывает UE_LOGF(LogStaticMeshBuilder, Display, "Nanite hi-res mesh description for [%ls] has fewer sections than lod 0. " "Verify you have the proper material id result when Nanite is turned on.", *StaticMesh->GetFullName())
236         Записывает в bUseHiResSourceModel значение true
242 Записывает в OutContext.Settings значение StaticMesh->GetNaniteSettings()
243 Вызывает Nanite::CorrectFallbackSettings(OutContext.Settings, LOD0MeshDescription->Triangles().Num(), bIsAssembly, /* bIsRayTracing */ false)
245 Объявляет — const bool bIsAssemblyPart = ParentContext != nullptr;
246 Если (bIsAssemblyPart)
248   Вызывает Nanite::InheritAssemblySettings(OutContext.Settings, ParentContext->Settings)
252 Если (OutContext.Settings.ShapePreservation == ENaniteShapePreservation::Voxelize && !NaniteVoxelsSupported())
254   Вызывает UE_LOGF(LogStaticMeshBuilder, Warning, "Static mesh %ls has Shape Preservation set to \"Voxelize\", but voxels aren't enabled for the project. " "Voxelization will be disabled for the mesh. Enable Nanite Foliage in the project settings or configure " "r.Nanite.AllowVoxels=1 to enable support.", *StaticMesh->GetFullName())
257   Записывает в OutContext.Settings.ShapePreservation значение ENaniteShapePreservation::None
260 Записывает в OutContext.StaticMesh значение StaticMesh
261 Записывает в OutContext.SourceModel значение bUseHiResSourceModel ? &HiResSourceModel : &LOD0SourceModel
262 Записывает в OutContext.TargetPlatform значение TargetPlatform
263 Записывает в OutContext.Builder значение bIsAssemblyPart ? ParentContext->Builder : &Nanite::IBuilderModule::Get()
264 Записывает в OutContext.bIsAssembly значение bIsAssembly
265 Записывает в OutContext.bIsAssemblyPart значение bIsAssemblyPart
266 Записывает в OutContext.bHiResSourceModel значение bUseHiResSourceModel
268 Возвращает true
```

<a id="sym-957196"></a>

## InitNaniteBuildInput

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 271 · function

```
bool InitNaniteBuildInput(FStaticMeshNaniteBuildContext & Context,Nanite::IBuilderModule::FInputMeshData & OutData,FBoxSphereBounds & OutVertexBounds)
```

AST · строки 271–376

```
276 Объявляет — FMeshDescription MeshDescription;
277 Если (!Context.SourceModel->CloneMeshDescription(MeshDescription))
279   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Failed to clone mesh description during Nanite build [%ls].", *Context.StaticMesh->GetFullName())
282   Возвращает false
285 Если (MeshDescription.IsEmpty())
287   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Cannot build an empty mesh description during Nanite build [%ls].", *Context.StaticMesh->GetFullName())
290   Возвращает false
293 Объявляет — FMeshBuildSettings& BuildSettings = Context.StaticMesh->GetSourceModel(0).BuildSettings;
297 Объявляет — const bool bFallbackUsesInputMeshData = !Context.bIsAssemblyPart && !Context.bHiResSourceModel && Context.Settings.FallbackPercentTriangles == 1.0f && Context.Settings.FallbackRelativeError == 0.0f;
302 Объявляет — const bool bNeedTangents = Context.Settings.bExplicitTangents || bFallbackUsesInputMeshData;
305 Объявляет — FMeshDescriptionHelper MeshDescriptionHelper(&BuildSettings);
306 Вызывает MeshDescriptionHelper.SetupRenderMeshDescription(Context.StaticMesh, MeshDescription, true, bNeedTangents)
308 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
310   Возвращает false
314 Объявляет — TArray<TArray<uint32>> PerSectionIndices;
315 Вызывает PerSectionIndices.AddDefaulted(MeshDescription.PolygonGroups().Num())
317 Объявляет — FStaticMeshSectionArray StaticMeshSections;
318 Вызывает StaticMeshSections.Empty(MeshDescription.PolygonGroups().Num())
322 Объявляет — TArray<int32> RemapVerts;
325 Объявляет — const bool bNeedWedgeMap = false;
326 Объявляет — TArray<int32> WedgeMap;
329 Вызывает UE::Private::StaticMeshBuilder::BuildVertexBuffer( Context.StaticMesh, MeshDescription, BuildSettings, WedgeMap, StaticMeshSections, PerSectionIndices, OutData.Vertices, MeshDescriptionHelper.GetOverlappingCorners(), RemapVerts, OutVertexBounds, bNeedTangents, bNeedWedgeMap)
344 Объявляет — bool bNeeds32BitIndices = false;
345 Вызывает UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices( PerSectionIndices, StaticMeshSections, OutData.TriangleIndices, bNeeds32BitIndices)
351 Записывает в OutData.Sections значение Nanite::BuildMeshSections(StaticMeshSections)
355 Цикл — for (int32 SectionIndex = 0; SectionIndex < OutData.Sections.Num(); SectionIndex++)
357   Записывает в OutData.Sections[SectionIndex].MaterialIndex значение Context.StaticMesh->GetSectionInfoMap().Get(0, SectionIndex).MaterialIndex
360 Записывает в OutData.VertexBounds.Min значение FVector3f(OutVertexBounds.Origin - OutVertexBounds.BoxExtent)
361 Записывает в OutData.VertexBounds.Max значение FVector3f(OutVertexBounds.Origin + OutVertexBounds.BoxExtent)
363 Объявляет — TVertexInstanceAttributesRef<FVector2f const> VertexInstanceUVs = MeshDescription.VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
364 Записывает в OutData.NumTexCoords значение VertexInstanceUVs.IsValid() ? VertexInstanceUVs.GetNumChannels() : 0
366 Объявляет — const uint32 TriangleCount = OutData.TriangleIndices.Num() / 3;
367 Вызывает OutData.TriangleCounts.Add(TriangleCount)
369 Если (!Context.Builder->BuildMaterialIndices(OutData.Sections, TriangleCount, OutData.MaterialIndices))
371   Вызывает UE_LOGFMT_NSLOC(LogStaticMesh, Warning, "StaticMesh", "NaniteBuildStaticMeshError", "Failed to build Nanite from static mesh. See previous line(s) for details.")
372   Возвращает false
375 Возвращает true
```

<a id="sym-957197"></a>

## BuildNaniteAssemblyPart

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 378 · function

```
Nanite::FAssemblyPartResourceRef BuildNaniteAssemblyPart(FStaticMeshNaniteBuildContext & ParentContext,UStaticMesh * PartMesh)
```

AST · строки 378–397

```
380 Объявляет — FStaticMeshNaniteBuildContext ChildContext;
381 Если (!PrepareNaniteStaticMeshBuild(ChildContext, PartMesh, ParentContext.TargetPlatform, &ParentContext))
383   Возвращает nullptr
386 Объявляет — Nanite::IBuilderModule::FInputMeshData InputMeshData;
387 Объявляет — FBoxSphereBounds VertexBounds;
388 Если (!InitNaniteBuildInput(ChildContext, InputMeshData, VertexBounds))
390   Возвращает nullptr
393 Возвращает ChildContext.Builder->BuildAssemblyPart( InputMeshData, ChildContext.Settings )
```

<a id="sym-957198"></a>

## InitNaniteAssemblyData

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 399 · function

```
bool InitNaniteAssemblyData(FStaticMeshNaniteBuildContext & Context,Nanite::FInputAssemblyData & OutData)
```

AST · строки 399–481

```
403 Вызывает check(Context.bIsAssembly)
405 Если (!NaniteAssembliesSupported())
407   Вызывает UE_LOGFMT_NSLOC(LogStaticMesh, Warning, "StaticMesh", "NaniteBuildAssemblyNotEnabledError", "Failed to build Nanite Assembly static mesh {MeshPath}. Nanite Assemblies are not enabled for the project. " "Enable Nanite Foliage in the project settings or configure r.Nanite.AllowAssemblies=1 to enable support.", ("MeshPath", Context.StaticMesh->GetPathName()))
411   Возвращает false
413 Иначе
413   Если (!Context.StaticMesh->HasCachedNaniteAssemblyReferences())
415     Вызывает UE_LOGFMT_NSLOC(LogStaticMesh, Warning, "StaticMesh", "NaniteBuildAssemblyUncachedError", "Failed to build Nanite Assembly static mesh {MeshPath}. The referenced static meshes were not cached before build.", ("MeshPath", Context.StaticMesh->GetPathName()))
418     Возвращает false
422 Объявляет — const FNaniteAssemblyData& AssemblyData = Context.Settings.NaniteAssemblyData;
423 Объявляет — const TArray<TObjectPtr<UStaticMesh>>& PartReferences = Context.StaticMesh->GetCachedNaniteAssemblyReferences();
424 Вызывает check(PartReferences.Num() == AssemblyData.Parts.Num())
426 Объявляет — TMap<UStaticMesh*, Nanite::FAssemblyPartResourceRef> ResourceLookup;
427 Вызывает ResourceLookup.Reserve(PartReferences.Num())
429 Цикл — for (int32 PartIndex = 0; PartIndex < AssemblyData.Parts.Num(); ++PartIndex)
431   Объявляет — Nanite::FAssemblyPartResourceRef Resource;
433   Если (UStaticMesh* PartMesh = PartReferences[PartIndex])
435     Если (Nanite::FAssemblyPartResourceRef* ExistingResource = ResourceLookup.Find(PartMesh))
437       Записывает в Resource значение *ExistingResource
439     Иначе
441       Записывает в Resource значение BuildNaniteAssemblyPart(Context, PartMesh)
442       Вызывает ResourceLookup.Add(PartMesh, Resource)
446   Если (!Resource.IsValid())
448     Вызывает UE_LOGFMT_NSLOC(LogStaticMesh, Warning, "StaticMesh", "NaniteBuildAssemblyPartError", "Failed to build Nanite assembly part from static mesh ({PartPath}). See previous line(s) for details.", ("PartPath", AssemblyData.Parts[PartIndex].MeshObjectPath.GetAssetName()))
451     Возвращает false
454   Объявляет — auto& OutPart = OutData.Parts.AddDefaulted_GetRef();
455   Записывает в OutPart.Resource значение Resource
458   Объявляет — const TArray<int32>& MaterialRemap = AssemblyData.Parts[PartIndex].MaterialRemap;
459   Цикл — for (int32 i = 0; i < Nanite::MaxSectionArraySize; ++i)
461     Если (MaterialRemap.Num() == 0)
464       Записывает в OutPart.MaterialRemap[i] значение i
466     Иначе
466       Если (MaterialRemap.IsValidIndex(i))
468         Записывает в OutPart.MaterialRemap[i] значение MaterialRemap[i]
470       Иначе
473         Записывает в OutPart.MaterialRemap[i] значение 0
478 Записывает в OutData.Nodes значение AssemblyData.Nodes
480 Возвращает true
```

<a id="sym-957199"></a>

## BuildNaniteFallbackMeshDescription

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 483 · function

```
void BuildNaniteFallbackMeshDescription(FStaticMeshNaniteBuildContext & Context,const Nanite::IBuilderModule::FOutputMeshData & InMeshData,FMeshDescription & OutMesh)
```

AST · строки 483–590

```
489 Вызывает OutMesh.Empty()
492 Объявляет — const FVector3f InverseBuildScale = FVector3f(FVector(1.0) / Context.SourceModel->BuildSettings.BuildScale3D);
493 Объявляет — const bool bBuildScaleActive = !InverseBuildScale.Equals(FVector3f(1.0f), UE_SMALL_NUMBER);
494 Объявляет — const bool bUseLegacyTangentScaling = Context.StaticMesh->GetLegacyTangentScaling();
496 Объявляет — FStaticMeshAttributes Attributes(OutMesh);
497 Вызывает Attributes.Register()
499 Объявляет — const int32 NumVertices = InMeshData.Vertices.Position.Num();
500 Объявляет — const int32 NumUVChannels = InMeshData.Vertices.UVs.Num();
501 Объявляет — const int32 NumTriangles = InMeshData.TriangleIndices.Num() / 3;
502 Объявляет — const int32 NumPolyGroups = InMeshData.Sections.Num();
504 Вызывает OutMesh.ReserveNewVertices(NumVertices)
505 Вызывает OutMesh.ReserveNewVertexInstances(NumVertices)
506 Вызывает OutMesh.ReserveNewTriangles(NumTriangles)
507 Вызывает OutMesh.ReserveNewPolygonGroups(NumPolyGroups)
509 Вызывает OutMesh.SetNumUVChannels(NumUVChannels)
510 Вызывает OutMesh.VertexInstanceAttributes().SetAttributeChannelCount(MeshAttribute::VertexInstance::TextureCoordinate, NumUVChannels)
511 Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
513   Вызывает OutMesh.ReserveNewUVs(NumVertices, UVChannelIndex)
516 Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
517 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
518 Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
519 Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
520 Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
521 Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
522 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
524 Цикл — for (int32 InVertIndex = 0; InVertIndex < NumVertices; ++InVertIndex)
526   Объявляет — const FVertexID VertexID(InVertIndex);
527   Объявляет — const FVertexInstanceID VertexInstanceID(InVertIndex);
530   Вызывает OutMesh.CreateVertexWithID(VertexID)
531   Вызывает OutMesh.CreateVertexInstanceWithID(VertexInstanceID, VertexID)
533   Объявляет — FVector3f Position = InMeshData.Vertices.Position[InVertIndex];
534   Объявляет — FVector3f TangentX = InMeshData.Vertices.TangentX[InVertIndex];
535   Объявляет — FVector3f TangentY = InMeshData.Vertices.TangentY[InVertIndex];
536   Объявляет — FVector3f TangentZ = InMeshData.Vertices.TangentZ[InVertIndex];
538   Если (bBuildScaleActive)
540     Вызывает ScaleStaticMeshVertex( Position, TangentX, TangentY, TangentZ, InverseBuildScale, true, // bNeedTangents bUseLegacyTangentScaling )
552   Вызывает check(InMeshData.Vertices.CurveRadius.Num() == 0)
554   Объявляет — const float BinormalSign = GetBasisDeterminantSign(FVector(TangentX), FVector(TangentY), FVector(TangentZ));
555   Объявляет — const FColor Color = InMeshData.Vertices.Color.IsValidIndex(InVertIndex) ? InMeshData.Vertices.Color[InVertIndex] : FColor::White;
558   Вызывает VertexPositions.Set(VertexID, Position)
559   Вызывает VertexInstanceNormals.Set(VertexInstanceID, TangentZ)
560   Вызывает VertexInstanceTangents.Set(VertexInstanceID, TangentX)
561   Вызывает VertexInstanceBinormalSigns.Set(VertexInstanceID, BinormalSign)
562   Вызывает VertexInstanceColors.Set(VertexInstanceID, FVector4f(FLinearColor(Color)))
564   Цикл — for (int32 UVChannelIndex = 0; UVChannelIndex < NumUVChannels; ++UVChannelIndex)
566     Объявляет — const FVector2f UV = InMeshData.Vertices.UVs[UVChannelIndex][InVertIndex];
567     Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVChannelIndex, UV)
571 Объявляет — const TArray<FStaticMaterial>& StaticMaterials = Context.StaticMesh->GetStaticMaterials();
572 Перебор — for (const Nanite::FMeshDataSection& Section : InMeshData.Sections)
574   Объявляет — const FPolygonGroupID PolygonGroupID = OutMesh.CreatePolygonGroup();
575   Объявляет — const FName MaterialSlotName = StaticMaterials.IsValidIndex(Section.MaterialIndex) ? StaticMaterials[Section.MaterialIndex].ImportedMaterialSlotName : NAME_None;
577   Вызывает PolygonGroupMaterialSlotNames.Set(PolygonGroupID, MaterialSlotName)
579   Цикл — for (uint32 TriIndex = 0; TriIndex < Section.NumTriangles; ++TriIndex)
581     Объявляет — const FVertexInstanceID TriVertInstanceIDs[] = { FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 0]), FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 1]), FVertexInstanceID(InMeshData.TriangleIndices[Section.FirstIndex + TriIndex * 3 + 2]) };
587     Вызывает OutMesh.CreateTriangle(PolygonGroupID, MakeConstArrayView(TriVertInstanceIDs, 3))
```

<a id="sym-957200"></a>

## FRayTracingFallbackBuildContext::NumFallbackLODs

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 598 · function

```
int32 FRayTracingFallbackBuildContext::NumFallbackLODs() const
```

Возвращает результат MeshDescriptions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает MeshDescriptions.Num()
```

<a id="sym-957201"></a>

## BuildNanite

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 604 · function

```
bool BuildNanite(FStaticMeshNaniteBuildContext & Context,FStaticMeshLODResources & LOD0Resources,FMeshDescription & LOD0MeshDescription,Nanite::FResources & NaniteResources,FRayTracingFallbackBuildContext & RayTracingFallbackBuildContext)
```

AST · строки 604–748

```
612 Если (!ensure(Context.IsValid()))
614   Возвращает false
617 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE( FStaticMeshBuilder::BuildNanite )
620 Объявляет — Nanite::FInputAssemblyData InputAssemblyData;
621 Если (Context.bIsAssembly && !InitNaniteAssemblyData(Context, InputAssemblyData))
623   Возвращает false
627 Объявляет — Nanite::IBuilderModule::FInputMeshData InputMeshData;
628 Если (!InitNaniteBuildInput(Context, InputMeshData, LOD0Resources.SourceMeshBounds))
630   Возвращает false
634 Объявляет — const bool bGenerateFallback = !Context.bHiResSourceModel;
635 Объявляет — const bool bGenerateRayTracingFallback = RayTracingFallbackBuildContext.NumFallbackLODs() > 0;
636 Объявляет — Nanite::IBuilderModule::FOutputMeshData FallbackMeshData;
637 Объявляет — Nanite::IBuilderModule::FOutputMeshData RayTracingFallbackMeshData;
639 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
641   Возвращает false
644 Если (!Context.Builder->Build( NaniteResources, InputMeshData, bGenerateFallback ? &FallbackMeshData : nullptr, bGenerateRayTracingFallback ? &RayTracingFallbackMeshData : nullptr, bGenerateRayTracingFallback ? &RayTracingFallbackBuildContext.Settings : nullptr, Context.Settings, &InputAssemblyData ))
654   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
656     Возвращает false
659   Вызывает UE_LOGFMT_NSLOC(LogStaticMesh, Warning, "StaticMesh", "NaniteHiResBuildError", "Failed to build Nanite for HiRes static mesh. See previous line(s) for details.")
660   Возвращает false
663 Объявляет — const FMeshBuildSettings& BuildSettings = Context.StaticMesh->GetSourceModel(0).BuildSettings;
665 Объявляет — auto HasValidSections = [](Nanite::IBuilderModule::FOutputMeshData& MeshData) { bool bHasValidSections = false; for (const Nanite::FMeshDataSection& Section : MeshData.Sections) { if (Section.NumTriangles > 0) { bHasValidSections = true; break; } } return bHasValidSections; };
679 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
681   Возвращает false
687 Если (bGenerateFallback)
690   Если (HasValidSections(FallbackMeshData))
692     Объявляет — bool bNeeds32BitIndices = false;
693     Перебор — for (Nanite::FMeshDataSection& Section : FallbackMeshData.Sections)
695       Обновляет bNeeds32BitIndices операцией |= с Section.MaxVertexIndex > MAX_uint16
698     Записывает в LOD0Resources.Sections значение Nanite::BuildStaticMeshSections(FallbackMeshData.Sections)
700     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshBuilder::Build::BufferInit)
702     Объявляет — FStaticMeshVertexBufferFlags StaticMeshVertexBufferFlags;
703     Записывает в StaticMeshVertexBufferFlags.bNeedsCPUAccess значение true
704     Записывает в StaticMeshVertexBufferFlags.bUseBackwardsCompatibleF16TruncUVs значение BuildSettings.bUseBackwardsCompatibleF16TruncUVs
706     Объявляет — const FConstMeshBuildVertexView OutputMeshVertices = MakeConstMeshBuildVertexView(FallbackMeshData.Vertices);
707     Вызывает LOD0Resources.VertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(BuildSettings.bUseHighPrecisionTangentBasis)
708     Вызывает LOD0Resources.VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(BuildSettings.bUseFullPrecisionUVs)
709     Вызывает LOD0Resources.VertexBuffers.StaticMeshVertexBuffer.Init(OutputMeshVertices, StaticMeshVertexBufferFlags)
710     Вызывает LOD0Resources.VertexBuffers.PositionVertexBuffer.Init(OutputMeshVertices)
711     Вызывает LOD0Resources.VertexBuffers.ColorVertexBuffer.Init(OutputMeshVertices)
713     Объявляет — const EIndexBufferStride::Type IndexBufferStride = bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit;
714     Вызывает LOD0Resources.IndexBuffer.SetIndices(FallbackMeshData.TriangleIndices, IndexBufferStride)
716     Вызывает BuildAllBufferOptimizations(LOD0Resources, BuildSettings, FallbackMeshData.TriangleIndices, bNeeds32BitIndices, OutputMeshVertices)
719     Вызывает BuildNaniteFallbackMeshDescription(Context, FallbackMeshData, LOD0MeshDescription)
721   Иначе
724     Вызывает FStaticMeshAttributes(LOD0MeshDescription).Register()
728 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
730   Возвращает false
733 Если (bGenerateRayTracingFallback)
735   Если (HasValidSections(RayTracingFallbackMeshData))
738     Вызывает BuildNaniteFallbackMeshDescription(Context, RayTracingFallbackMeshData, RayTracingFallbackBuildContext.MeshDescriptions[0])
740   Иначе
743     Вызывает FStaticMeshAttributes(RayTracingFallbackBuildContext.MeshDescriptions[0]).Register()
747 Возвращает true
```

<a id="sym-957202"></a>

## BuildNanite::__anonaf1cf7b40102

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 666 · function

```
BuildNanite::__anonaf1cf7b40102(Nanite::IBuilderModule::FOutputMeshData& MeshData)
```

Лямбда AST · строки 666–677

```
665 Захват лямбды — []
667 Объявляет — bool bHasValidSections = false;
668 Перебор — for (const Nanite::FMeshDataSection& Section : MeshData.Sections)
670   Если (Section.NumTriangles > 0)
672     Записывает в bHasValidSections значение true
673     Выходит из ближайшего цикла или switch — break;
676 Возвращает bHasValidSections
```

<a id="sym-957203"></a>

## PrepareRayTracingFallbackBuild

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 750 · function

```
bool PrepareRayTracingFallbackBuild(const FStaticMeshNaniteBuildContext & NaniteBuildContext,FRayTracingFallbackBuildContext & OutBuildContext)
```

AST · строки 750–798

```
754 Объявляет — const UStaticMesh* StaticMesh = NaniteBuildContext.StaticMesh;
755 Объявляет — const ITargetPlatform* TargetPlatform = NaniteBuildContext.TargetPlatform;
756 Вызывает check(StaticMesh && TargetPlatform)
758 Если (StaticMesh->bSupportRayTracing && TargetPlatform->UsesRayTracing())
760   Объявляет — static const TConsoleVariableData<bool>* CVarRayTracingProxies = IConsoleManager::Get().FindTConsoleVariableDataBool(TEXT("r.StaticMesh.RayTracingProxies"));
761   Объявляет — static const TConsoleVariableData<int32>* CVarRayTracingProxiesLOD1MaxNumOfTriangles = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.StaticMesh.RayTracingProxies.LOD1MaxNumOfTriangles"));
763   Объявляет — const FMeshRayTracingProxySettings& Settings = StaticMesh->GetRayTracingProxySettings();
764   Объявляет — const bool bNeedsRayTracingProxy = (CVarRayTracingProxies && CVarRayTracingProxies->GetValueOnAnyThread()) && (Settings.bEnabled || ShouldGenerateRayTracingProxiesByDefault());
768   Если (bNeedsRayTracingProxy)
770     Объявляет — const uint32 LOD1MaxNumOfTriangles = CVarRayTracingProxiesLOD1MaxNumOfTriangles->GetValueOnAnyThread();
773     Вызывает OutBuildContext.MaxNumOfTriangles.Add(MAX_uint32)
774     Вызывает OutBuildContext.MaxNumOfTriangles.Add(LOD1MaxNumOfTriangles)
776     Вызывает OutBuildContext.MeshDescriptions.SetNum(OutBuildContext.MaxNumOfTriangles.Num())
778     Объявляет — FMeshNaniteSettings NaniteSettings;
779     Записывает в NaniteSettings.FallbackTarget значение Settings.FallbackTarget
780     Записывает в NaniteSettings.FallbackPercentTriangles значение Settings.FallbackPercentTriangles
781     Записывает в NaniteSettings.FallbackRelativeError значение Settings.FallbackRelativeError
782     Объявляет — const FMeshDescription* InputMeshDescription = NaniteBuildContext.SourceModel->GetCachedMeshDescription();
783     Вызывает check(InputMeshDescription)
785     Вызывает Nanite::CorrectFallbackSettings(NaniteSettings, InputMeshDescription->Triangles().Num(), NaniteBuildContext.bIsAssembly, /* bIsRayTracing */ true)
787     Записывает в OutBuildContext.Settings.FallbackPercentTriangles значение NaniteSettings.FallbackPercentTriangles
788     Записывает в OutBuildContext.Settings.FallbackRelativeError значение NaniteSettings.FallbackRelativeError
791     Записывает в OutBuildContext.Settings.FoliageOverOcclusionBias значение FMath::Min(Settings.FoliageOverOcclusionBias, 0.9f)
793     Возвращает true
797 Возвращает false
```

<a id="sym-957204"></a>

## FStaticMeshBuilder::Build

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 800 · function

```
bool FStaticMeshBuilder::Build(FStaticMeshRenderData & StaticMeshRenderData,const FStaticMeshBuildParameters & BuildParameters)
```

AST · строки 800–1405

```
802 Если (BuildParameters.TargetPlatform == nullptr)
804   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Provided FStaticMeshBuildParameters must have a valid TargetPlatform.")
805   Возвращает false
808 Объявляет — UStaticMesh* StaticMesh = BuildParameters.StaticMesh;
809 Объявляет — const FStaticMeshLODGroup& LODGroup = BuildParameters.LODGroup;
811 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
813   Возвращает false
816 Если (!StaticMesh->IsMeshDescriptionValid(0))
819   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Cannot find a valid mesh description to build the asset.")
820   Возвращает false
823 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
825   Возвращает false
828 Если (StaticMeshRenderData.LODResources.Num() > 0)
831   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Cannot build static mesh render data twice [%ls].", *StaticMesh->GetFullName())
834   Вызывает checkSlow(StaticMeshRenderData.LODResources.Num() == 0)
836   Возвращает false
839 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshBuilder::Build)
841 Объявляет — const int32 NumSourceModels = StaticMesh->GetNumSourceModels();
842 Вызывает StaticMeshRenderData.AllocateLODResources(NumSourceModels)
844 Объявляет — FStaticMeshNaniteBuildContext NaniteBuildContext;
845 Объявляет — const bool bBuildNanite = PrepareNaniteStaticMeshBuild(NaniteBuildContext, StaticMesh, BuildParameters.TargetPlatform);
847 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
849   Возвращает false
852 Объявляет — FRayTracingFallbackBuildContext RayTracingFallbackBuildContext;
853 Объявляет — bool bBuildRayTracingFallback = false;
854 Если (bBuildNanite)
856   Записывает в bBuildRayTracingFallback значение PrepareRayTracingFallbackBuild(NaniteBuildContext, RayTracingFallbackBuildContext)
859 Объявляет — int32 NumTasks = NumSourceModels;
860 Обновляет NumTasks операцией += с NaniteBuildContext.bHiResSourceModel ? 1 : 0
861 Обновляет NumTasks операцией += с RayTracingFallbackBuildContext.NumFallbackLODs()
862 Объявляет — FScopedSlowTask SlowTask(NumTasks, NSLOCTEXT("StaticMeshEditor", "StaticMeshBuilderBuild", "Building static mesh render data."));
863 Вызывает SlowTask.MakeDialog()
865 Объявляет — FBoxSphereBounds::Builder MeshBoundsBuilder;
867 Объявляет — const FMeshSectionInfoMap BeforeBuildSectionInfoMap = StaticMesh->GetSectionInfoMap();
868 Объявляет — const FMeshSectionInfoMap BeforeBuildOriginalSectionInfoMap = StaticMesh->GetOriginalSectionInfoMap();
870 Объявляет — TArray<FMeshDescription> MeshDescriptions;
871 Вызывает MeshDescriptions.SetNum(NumSourceModels)
873 Объявляет — int32 NaniteBuiltLevels = 0;
875 Если (bBuildNanite)
877   Вызывает SlowTask.EnterProgressFrame( 1 )
879   Объявляет — Nanite::FResources& NaniteResources = *StaticMeshRenderData.NaniteResourcesPtr.Get();
880   Объявляет — bool bBuildSuccess = BuildNanite( NaniteBuildContext, StaticMeshRenderData.LODResources[0], MeshDescriptions[0], NaniteResources, RayTracingFallbackBuildContext);
887   Если (bBuildSuccess)
889     Объявляет — FBoxSphereBounds NaniteBounds;
890     Записывает в NaniteBounds.Origin значение FVector(NaniteResources.MeshBounds.Origin)
891     Записывает в NaniteBounds.BoxExtent значение FVector(NaniteResources.MeshBounds.BoxExtent)
892     Записывает в NaniteBounds.SphereRadius значение NaniteResources.MeshBounds.SphereRadius
893     Обновляет MeshBoundsBuilder операцией += с NaniteBounds
895     Если (!NaniteBuildContext.bHiResSourceModel)
898       Операция — ++NaniteBuiltLevels
903 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
905   Возвращает false
908 Объявляет — TFunction<void(const FMeshDescription&, const FMeshDescription&)> CheckReduction = [&](const FMeshDescription& InitMesh, const FMeshDescription& ReducedMesh) { FBox BBoxInitMesh = InitMesh.ComputeBoundingBox(); double BBoxInitMeshSize = (BBoxInitMesh.Max - BBoxInitMesh.Min).Length(); FBox BBoxReducedMesh = ReducedMesh.ComputeBoundingBox(); double BBoxReducedMeshSize = (BBoxReducedMesh.Max - BBoxReducedMesh.Min).Length(); constexpr double ThresholdForAbnormalGrowthOfBBox = UE_DOUBLE_SQRT_3; // the reduced mesh must stay in the bounding sphere if (BBoxReducedMeshSize > BBoxInitMeshSize * ThresholdForAbnormalGrowthOfBBox) { UE_LOGF(LogStaticMeshBuilder, Warning, "The generation of LOD could have generated spikes on the mesh for %ls", *StaticMesh->GetName()); } };
924 Цикл — for (int32 LodIndex = NaniteBuiltLevels; LodIndex < NumSourceModels; ++LodIndex)
926   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStaticMeshBuilder::Build LOD")
927   Вызывает SlowTask.EnterProgressFrame((LodIndex > 0 || !bBuildNanite) ? 1.0f : 0.0f)
928   Объявляет — FScopedSlowTask BuildLODSlowTask(3);
929   Вызывает BuildLODSlowTask.EnterProgressFrame(1)
931   Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->GetSourceModel(LodIndex);
935   Объявляет — FMeshBuildSettings LODBuildSettings = SrcModel.BuildSettings;
937   Объявляет — float MaxDeviation = 0.0f;
938   Объявляет — bool bIsMeshDescriptionValid = StaticMesh->CloneMeshDescription(LodIndex, MeshDescriptions[LodIndex]);
939   Обновляет bIsMeshDescriptionValid операцией &= с !MeshDescriptions[LodIndex].IsEmpty()
940   Объявляет — FMeshDescriptionHelper MeshDescriptionHelper(&LODBuildSettings);
942   Объявляет — FMeshReductionSettings ReductionSettings = LODGroup.GetSettings(SrcModel.ReductionSettings, LodIndex);
945   Объявляет — const int32 BaseReduceLodIndex = FMath::Clamp<int32>(ReductionSettings.BaseLODModel, 0, bIsMeshDescriptionValid ? LodIndex : LodIndex - 1);
947   Объявляет — bool bUseReduction = StaticMesh->IsReductionActive(LodIndex);
949   Если (bIsMeshDescriptionValid)
951     Вызывает MeshDescriptionHelper.SetupRenderMeshDescription(StaticMesh, MeshDescriptions[LodIndex], false, true)
953     Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
955       Возвращает false
959     Если (SrcModel.CacheMeshDescriptionTrianglesCount == MAX_uint32)
961       Записывает в SrcModel.CacheMeshDescriptionTrianglesCount значение static_cast<uint32>(MeshDescriptions[LodIndex].Triangles().Num())
963     Если (SrcModel.CacheMeshDescriptionVerticesCount == MAX_uint32)
965       Записывает в SrcModel.CacheMeshDescriptionVerticesCount значение static_cast<uint32>(FStaticMeshOperations::GetUniqueVertexCount(MeshDescriptions[LodIndex], MeshDescriptionHelper.GetOverlappingCorners()))
968     Записывает в bUseReduction значение StaticMesh->IsReductionActive(LodIndex)
970   Иначе
972     Если (bUseReduction)
975       Вызывает FStaticMeshAttributes(MeshDescriptions[LodIndex]).Register()
977     Иначе
980       Записывает в MeshDescriptions[LodIndex] значение MeshDescriptions[BaseReduceLodIndex]
982       Объявляет — float ComparisonThreshold = StaticMesh->GetSourceModel(BaseReduceLodIndex).BuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
983       Вызывает MeshDescriptionHelper.FindOverlappingCorners(MeshDescriptions[LodIndex], ComparisonThreshold)
985       Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
987         Возвращает false
990       Если (LodIndex > 0)
994         Объявляет — int32 SectionNumber = StaticMesh->GetOriginalSectionInfoMap().GetSectionNumber(BaseReduceLodIndex);
995         Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionNumber; ++SectionIndex)
998           Объявляет — bool bHasValidLODInfoMap = StaticMesh->GetSectionInfoMap().IsValidSection(LodIndex, SectionIndex);
1001           Если (!bHasValidLODInfoMap && StaticMesh->GetSectionInfoMap().IsValidSection(BaseReduceLodIndex, SectionIndex))
1004             Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(BaseReduceLodIndex, SectionIndex);
1005             Объявляет — FMeshSectionInfo OriginalSectionInfo = StaticMesh->GetOriginalSectionInfoMap().Get(BaseReduceLodIndex, SectionIndex);
1006             Вызывает StaticMesh->GetSectionInfoMap().Set(LodIndex, SectionIndex, SectionInfo)
1007             Вызывает StaticMesh->GetOriginalSectionInfoMap().Set(LodIndex, SectionIndex, OriginalSectionInfo)
1013     Если (LodIndex > 0)
1015       Записывает в LODBuildSettings значение StaticMesh->GetSourceModel(BaseReduceLodIndex).BuildSettings
1019   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1021     Возвращает false
1025   Если (bUseReduction)
1027     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStaticMeshBuilder::Build - Reduce LOD")
1029     Объявляет — float OverlappingThreshold = LODBuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
1030     Объявляет — FOverlappingCorners OverlappingCorners;
1031     Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, MeshDescriptions[BaseReduceLodIndex], OverlappingThreshold)
1033     Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1035       Возвращает false
1038     Объявляет — int32 OldSectionInfoMapCount = StaticMesh->GetSectionInfoMap().GetSectionNumber(LodIndex);
1040     Если (LodIndex == BaseReduceLodIndex)
1043       Объявляет — FMeshDescription BaseMeshDescription = MeshDescriptions[BaseReduceLodIndex];
1044       Вызывает MeshDescriptionHelper.ReduceLOD(BaseMeshDescription, MeshDescriptions[LodIndex], ReductionSettings, OverlappingCorners, MaxDeviation)
1045       Вызывает CheckReduction(BaseMeshDescription, MeshDescriptions[LodIndex])
1047     Иначе
1049       Вызывает MeshDescriptionHelper.ReduceLOD(MeshDescriptions[BaseReduceLodIndex], MeshDescriptions[LodIndex], ReductionSettings, OverlappingCorners, MaxDeviation)
1050       Вызывает CheckReduction(MeshDescriptions[BaseReduceLodIndex], MeshDescriptions[LodIndex])
1053     Объявляет — const TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = MeshDescriptions[LodIndex].PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
1054     Объявляет — const TPolygonGroupAttributesRef<FName> BasePolygonGroupImportedMaterialSlotNames = MeshDescriptions[BaseReduceLodIndex].PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
1056     Вызывает MeshDescriptionHelper.FindOverlappingCorners(MeshDescriptions[LodIndex], OverlappingThreshold)
1061     Объявляет — TArray<int32> BaseUniqueMaterialIndexes;
1063     Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescriptions[BaseReduceLodIndex].PolygonGroups().GetElementIDs())
1065       Объявляет — int32 MaterialIndex = StaticMesh->GetMaterialIndexFromImportedMaterialSlotName(BasePolygonGroupImportedMaterialSlotNames[PolygonGroupID]);
1066       Если (MaterialIndex == INDEX_NONE)
1068         Записывает в MaterialIndex значение PolygonGroupID.GetValue()
1070       Вызывает BaseUniqueMaterialIndexes.AddUnique(MaterialIndex)
1072     Объявляет — TArray<int32> UniqueMaterialIndex;
1074     Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescriptions[LodIndex].PolygonGroups().GetElementIDs())
1076       Объявляет — int32 MaterialIndex = StaticMesh->GetMaterialIndexFromImportedMaterialSlotName(PolygonGroupImportedMaterialSlotNames[PolygonGroupID]);
1077       Если (MaterialIndex == INDEX_NONE)
1079         Записывает в MaterialIndex значение PolygonGroupID.GetValue()
1081       Вызывает UniqueMaterialIndex.AddUnique(MaterialIndex)
1085     Объявляет — bool bIsOldMappingInvalid = OldSectionInfoMapCount != MeshDescriptions[LodIndex].PolygonGroups().Num();
1087     Объявляет — bool bValidBaseSectionInfoMap = BeforeBuildSectionInfoMap.GetSectionNumber(BaseReduceLodIndex) > 0;
1089     Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueMaterialIndex.Num(); ++SectionIndex)
1092       Объявляет — bool bHasValidLODInfoMap = !bIsOldMappingInvalid && BeforeBuildSectionInfoMap.IsValidSection(LodIndex, SectionIndex);
1097       Если (!bHasValidLODInfoMap)
1099         Объявляет — bool bSectionInfoSet = false;
1100         Если (bValidBaseSectionInfoMap)
1102           Цикл — for (int32 BaseSectionIndex = 0; BaseSectionIndex < BaseUniqueMaterialIndexes.Num(); ++BaseSectionIndex)
1104             Если (UniqueMaterialIndex[SectionIndex] == BaseUniqueMaterialIndexes[BaseSectionIndex])
1107               Объявляет — FMeshSectionInfo SectionInfo = BeforeBuildSectionInfoMap.Get(BaseReduceLodIndex, BaseSectionIndex);
1108               Объявляет — FMeshSectionInfo OriginalSectionInfo = BeforeBuildOriginalSectionInfoMap.Get(BaseReduceLodIndex, BaseSectionIndex);
1109               Вызывает StaticMesh->GetSectionInfoMap().Set(LodIndex, SectionIndex, SectionInfo)
1110               Вызывает StaticMesh->GetOriginalSectionInfoMap().Set(LodIndex, BaseSectionIndex, OriginalSectionInfo)
1111               Записывает в bSectionInfoSet значение true
1112               Выходит из ближайшего цикла или switch — break;
1117         Если (!bSectionInfoSet)
1120           Объявляет — FMeshSectionInfo SectionInfo;
1121           Записывает в SectionInfo.MaterialIndex значение SectionIndex
1122           Вызывает StaticMesh->GetSectionInfoMap().Set(LodIndex, SectionIndex, SectionInfo)
1123           Вызывает StaticMesh->GetOriginalSectionInfoMap().Set(LodIndex, SectionIndex, SectionInfo)
1128   Вызывает BuildLODSlowTask.EnterProgressFrame(1)
1129   Объявляет — const FPolygonGroupArray& PolygonGroups = MeshDescriptions[LodIndex].PolygonGroups();
1131   Объявляет — FStaticMeshLODResources& StaticMeshLOD = StaticMeshRenderData.LODResources[LodIndex];
1132   Записывает в StaticMeshLOD.MaxDeviation значение MaxDeviation
1135   Объявляет — FMeshBuildVertexData BuildVertexData;
1137   Вызывает StaticMeshLOD.Sections.Empty(PolygonGroups.Num())
1138   Объявляет — TArray<int32> RemapVerts;
1141   Объявляет — TArray<int32>& WedgeMap = StaticMeshLOD.WedgeMap;
1142   Вызывает WedgeMap.Reset()
1145   Объявляет — TArray<TArray<uint32> > PerSectionIndices;
1146   Вызывает PerSectionIndices.AddDefaulted(MeshDescriptions[LodIndex].PolygonGroups().Num())
1148   Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1150     Возвращает false
1154   Вызывает UE::Private::StaticMeshBuilder::BuildVertexBuffer( StaticMesh, MeshDescriptions[LodIndex], LODBuildSettings, WedgeMap, StaticMeshLOD.Sections, PerSectionIndices, BuildVertexData, MeshDescriptionHelper.GetOverlappingCorners(), RemapVerts, StaticMeshLOD.SourceMeshBounds, true /* bNeedTangents */, true /* bNeedWedgeMap */ )
1169   Обновляет MeshBoundsBuilder операцией += с StaticMeshLOD.SourceMeshBounds
1171   Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = MeshDescriptions[LodIndex].VertexInstanceAttributes().GetAttributesRef<FVector2f>(MeshAttribute::VertexInstance::TextureCoordinate);
1172   Объявляет — const uint32 NumTextureCoord = VertexInstanceUVs.IsValid() ? VertexInstanceUVs.GetNumChannels() : 0;
1176   Если (NumSourceModels == 1)
1178     Вызывает MeshDescriptions.Empty()
1182   Объявляет — TArray<uint32> CombinedIndices;
1183   Объявляет — bool bNeeds32BitIndices = false;
1184   Вызывает UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices(PerSectionIndices, StaticMeshLOD.Sections, CombinedIndices, bNeeds32BitIndices)
1187   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshBuilder::Build::BufferInit)
1189   Объявляет — FConstMeshBuildVertexView ConstVertexView = MakeConstMeshBuildVertexView(BuildVertexData);
1191   Вызывает StaticMeshLOD.VertexBuffers.StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(LODBuildSettings.bUseHighPrecisionTangentBasis)
1192   Вызывает StaticMeshLOD.VertexBuffers.StaticMeshVertexBuffer.SetUseFullPrecisionUVs(LODBuildSettings.bUseFullPrecisionUVs)
1193   Объявляет — FStaticMeshVertexBufferFlags StaticMeshVertexBufferFlags;
1194   Записывает в StaticMeshVertexBufferFlags.bNeedsCPUAccess значение true
1195   Записывает в StaticMeshVertexBufferFlags.bUseBackwardsCompatibleF16TruncUVs значение LODBuildSettings.bUseBackwardsCompatibleF16TruncUVs
1196   Вызывает StaticMeshLOD.VertexBuffers.StaticMeshVertexBuffer.Init(ConstVertexView, StaticMeshVertexBufferFlags)
1197   Вызывает StaticMeshLOD.VertexBuffers.PositionVertexBuffer.Init(ConstVertexView)
1198   Вызывает StaticMeshLOD.VertexBuffers.ColorVertexBuffer.Init(ConstVertexView)
1200   Объявляет — const EIndexBufferStride::Type IndexBufferStride = bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit;
1201   Вызывает StaticMeshLOD.IndexBuffer.SetIndices(CombinedIndices, IndexBufferStride)
1204   Вызывает BuildLODSlowTask.EnterProgressFrame(1)
1205   Вызывает BuildAllBufferOptimizations(StaticMeshLOD, LODBuildSettings, CombinedIndices, bNeeds32BitIndices, ConstVertexView)
1211 Записывает в StaticMeshRenderData.Bounds значение MeshBoundsBuilder
1213 Если (bBuildRayTracingFallback)
1215   Объявляет — const int32 NumRayTracingLODs = RayTracingFallbackBuildContext.NumFallbackLODs();
1217   Вызывает checkf(!StaticMeshRenderData.RayTracingProxy, TEXT("RayTracingProxy expected to be null. Was the static mesh ray tracing representation already initialized?"))
1218   Записывает в StaticMeshRenderData.RayTracingProxy значение new FStaticMeshRayTracingProxy()
1219   Записывает в StaticMeshRenderData.RayTracingProxy->bUsingRenderingLODs значение false
1221   Объявляет — FStaticMeshRayTracingProxyLODArray& RayTracingLODs = StaticMeshRenderData.RayTracingProxy->LODs;
1222   Вызывает RayTracingLODs.Reserve(NumRayTracingLODs)
1224   Записывает в StaticMeshRenderData.RayTracingProxy->LODVertexFactories значение new FStaticMeshVertexFactoriesArray
1225   Объявляет — FStaticMeshVertexFactoriesArray& RayTracingLODVertexFactories = *StaticMeshRenderData.RayTracingProxy->LODVertexFactories;
1226   Вызывает RayTracingLODVertexFactories.Reserve(NumRayTracingLODs)
1228   Цикл — for (int32 LodIndex = 0; LodIndex < NumRayTracingLODs; ++LodIndex)
1230     Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1232       Возвращает false
1235     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStaticMeshBuilder::Build Ray Tracing Proxy")
1236     Вызывает SlowTask.EnterProgressFrame(1)
1237     Объявляет — FScopedSlowTask BuildLODSlowTask(3);
1238     Вызывает BuildLODSlowTask.EnterProgressFrame(1)
1240     Объявляет — const int32 BaseReduceLodIndex = 0;
1243     Объявляет — FMeshBuildSettings LODBuildSettings = StaticMesh->GetSourceModel(BaseReduceLodIndex).BuildSettings;
1245     Объявляет — FMeshDescriptionHelper MeshDescriptionHelper(&LODBuildSettings);
1247     Объявляет — FMeshReductionSettings ReductionSettings;
1248     Записывает в ReductionSettings.MaxNumOfTriangles значение RayTracingFallbackBuildContext.MaxNumOfTriangles[LodIndex]
1249     Записывает в ReductionSettings.TerminationCriterion значение EStaticMeshReductionTerimationCriterion::Triangles
1251     Объявляет — TArray<FMeshDescription>& RayTracingMeshDescriptions = RayTracingFallbackBuildContext.MeshDescriptions;
1252     Объявляет — const bool bUseReduction = ReductionSettings.PercentTriangles < 1.f || ReductionSettings.MaxNumOfTriangles < (uint32)RayTracingMeshDescriptions[BaseReduceLodIndex].Triangles().Num();
1255     Если (bUseReduction)
1257       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStaticMeshBuilder::Build - Reduce Ray Tracing LOD")
1259       Вызывает FStaticMeshAttributes(RayTracingMeshDescriptions[LodIndex]).Register()
1261       Объявляет — const float OverlappingThreshold = LODBuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
1262       Объявляет — FOverlappingCorners OverlappingCorners;
1263       Вызывает FStaticMeshOperations::FindOverlappingCorners(OverlappingCorners, RayTracingMeshDescriptions[BaseReduceLodIndex], OverlappingThreshold)
1265       Объявляет — float MaxDeviation = 0.f;
1266       Если (LodIndex == BaseReduceLodIndex)
1269         Объявляет — FMeshDescription BaseMeshDescription = RayTracingMeshDescriptions[BaseReduceLodIndex];
1270         Вызывает MeshDescriptionHelper.ReduceLOD(BaseMeshDescription, RayTracingMeshDescriptions[LodIndex], ReductionSettings, OverlappingCorners, MaxDeviation)
1271         Вызывает CheckReduction(BaseMeshDescription, RayTracingMeshDescriptions[LodIndex])
1273       Иначе
1275         Вызывает MeshDescriptionHelper.ReduceLOD(RayTracingMeshDescriptions[BaseReduceLodIndex], RayTracingMeshDescriptions[LodIndex], ReductionSettings, OverlappingCorners, MaxDeviation)
1276         Вызывает CheckReduction(RayTracingMeshDescriptions[BaseReduceLodIndex], RayTracingMeshDescriptions[LodIndex])
1280       Вызывает MeshDescriptionHelper.FindOverlappingCorners(RayTracingMeshDescriptions[LodIndex], OverlappingThreshold)
1282     Иначе
1285       Если (LodIndex > BaseReduceLodIndex)
1287         Записывает в RayTracingMeshDescriptions[LodIndex] значение RayTracingMeshDescriptions[BaseReduceLodIndex]
1291       Объявляет — const float ComparisonThreshold = LODBuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
1292       Вызывает MeshDescriptionHelper.FindOverlappingCorners(RayTracingMeshDescriptions[LodIndex], ComparisonThreshold)
1295     Вызывает BuildLODSlowTask.EnterProgressFrame(1)
1296     Объявляет — const FPolygonGroupArray& PolygonGroups = RayTracingMeshDescriptions[LodIndex].PolygonGroups();
1299     Объявляет — FMeshBuildVertexData BuildVertexData;
1300     Объявляет — FStaticMeshSectionArray Sections;
1301     Объявляет — TArray<int32> RemapVerts;
1302     Объявляет — TArray<int32> WedgeMap;
1303     Объявляет — TArray<TArray<uint32>> PerSectionIndices;
1304     Объявляет — FBoxSphereBounds LODBounds;
1306     Вызывает Sections.Empty(PolygonGroups.Num())
1307     Вызывает PerSectionIndices.AddDefaulted(PolygonGroups.Num())
1310     Вызывает UE::Private::StaticMeshBuilder::BuildVertexBuffer( StaticMesh, RayTracingMeshDescriptions[LodIndex], LODBuildSettings, WedgeMap, Sections, PerSectionIndices, BuildVertexData, MeshDescriptionHelper.GetOverlappingCorners(), RemapVerts, LODBounds, true /* bNeedTangents */, true /* bNeedWedgeMap */ )
1325     Если (LodIndex == NumRayTracingLODs - 1)
1327       Вызывает RayTracingMeshDescriptions.Empty()
1331     Объявляет — TArray<uint32> CombinedIndices;
1332     Объявляет — bool bNeeds32BitIndices = false;
1333     Вызывает UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices(PerSectionIndices, Sections, CombinedIndices, bNeeds32BitIndices)
1335     Объявляет — bool bHasValidSections = false;
1336     Перебор — for (const FStaticMeshSection& Section : Sections)
1338       Если (Section.NumTriangles > 0)
1340         Записывает в bHasValidSections значение true
1341         Выходит из ближайшего цикла или switch — break;
1346     Если (bHasValidSections)
1348       Вызывает RayTracingLODVertexFactories.Add(FStaticMeshVertexFactories(GMaxRHIFeatureLevel))
1350       Объявляет — FStaticMeshRayTracingProxyLOD* RayTracingLOD = new FStaticMeshRayTracingProxyLOD;
1351       Вызывает RayTracingLODs.Add(RayTracingLOD)
1352       Записывает в RayTracingLOD->Sections значение new FStaticMeshSectionArray
1353       Записывает в RayTracingLOD->VertexBuffers значение new FStaticMeshVertexBuffers
1354       Записывает в RayTracingLOD->IndexBuffer значение new FRawStaticIndexBuffer
1355       Записывает в RayTracingLOD->bOwnsBuffers значение true
1356       Записывает в RayTracingLOD->bOwnsRayTracingGeometry значение true
1357       Записывает в RayTracingLOD->RayTracingGeometry значение new FRayTracingGeometry
1359       Вызывает RayTracingLOD->Sections->Empty(Sections.Num())
1360       Перебор — for (const FStaticMeshSection& Section : Sections)
1362         Вызывает RayTracingLOD->Sections->Add(Section)
1365       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshBuilder::Build::BufferInit)
1367       Объявляет — FStaticMeshVertexBufferFlags StaticMeshVertexBufferFlags;
1368       Записывает в StaticMeshVertexBufferFlags.bNeedsCPUAccess значение true
1369       Записывает в StaticMeshVertexBufferFlags.bUseBackwardsCompatibleF16TruncUVs значение LODBuildSettings.bUseBackwardsCompatibleF16TruncUVs
1371       Объявляет — const FConstMeshBuildVertexView OutputMeshVertices = MakeConstMeshBuildVertexView(BuildVertexData);
1372       Вызывает RayTracingLOD->VertexBuffers->StaticMeshVertexBuffer.SetUseHighPrecisionTangentBasis(LODBuildSettings.bUseHighPrecisionTangentBasis)
1373       Вызывает RayTracingLOD->VertexBuffers->StaticMeshVertexBuffer.SetUseFullPrecisionUVs(LODBuildSettings.bUseFullPrecisionUVs)
1374       Вызывает RayTracingLOD->VertexBuffers->StaticMeshVertexBuffer.Init(OutputMeshVertices, StaticMeshVertexBufferFlags)
1375       Вызывает RayTracingLOD->VertexBuffers->PositionVertexBuffer.Init(OutputMeshVertices)
1376       Вызывает RayTracingLOD->VertexBuffers->ColorVertexBuffer.Init(OutputMeshVertices)
1379       Объявляет — const EIndexBufferStride::Type IndexBufferStride = bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit;
1380       Вызывает RayTracingLOD->IndexBuffer->SetIndices(CombinedIndices, IndexBufferStride)
1382       Вызывает BuildLODSlowTask.EnterProgressFrame(1)
1387 Если (StaticMesh->bSupportRayTracing && BuildParameters.TargetPlatform->UsesRayTracing())
1389   Если (!StaticMeshRenderData.RayTracingProxy)
1391     Вызывает StaticMeshRenderData.InitializeRayTracingRepresentationFromRenderingLODs()
1393   Иначе
1395     Вызывает check(!StaticMeshRenderData.RayTracingProxy->bUsingRenderingLODs)
1399 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1401   Возвращает false
1404 Возвращает true
```

<a id="sym-957205"></a>

## FStaticMeshBuilder::Build::__anonaf1cf7b40202

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 909 · function

```
FStaticMeshBuilder::Build::__anonaf1cf7b40202(const FMeshDescription& InitMesh, const FMeshDescription& ReducedMesh)
```

Лямбда AST · строки 909–921

```
908 Захват лямбды — [&]
910 Объявляет — FBox BBoxInitMesh = InitMesh.ComputeBoundingBox();
911 Объявляет — double BBoxInitMeshSize = (BBoxInitMesh.Max - BBoxInitMesh.Min).Length();
913 Объявляет — FBox BBoxReducedMesh = ReducedMesh.ComputeBoundingBox();
914 Объявляет — double BBoxReducedMeshSize = (BBoxReducedMesh.Max - BBoxReducedMesh.Min).Length();
916 Объявляет — constexpr double ThresholdForAbnormalGrowthOfBBox = UE_DOUBLE_SQRT_3;
917 Если (BBoxReducedMeshSize > BBoxInitMeshSize * ThresholdForAbnormalGrowthOfBBox)
919   Вызывает UE_LOGF(LogStaticMeshBuilder, Warning, "The generation of LOD could have generated spikes on the mesh for %ls", *StaticMesh->GetName())
```

<a id="sym-957206"></a>

## FStaticMeshBuilder::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 1407 · function

```
bool FStaticMeshBuilder::BuildMeshVertexPositions(UStaticMesh * StaticMesh,TArray<uint32> & BuiltIndices,TArray<FVector3f> & BuiltVertices,FStaticMeshSectionArray & Sections)
```

AST · строки 1407–1492

```
1413 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStaticMeshBuilder::BuildMeshVertexPositions)
1415 Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->IsHiResMeshDescriptionValid() ? StaticMesh->GetHiResSourceModel() : StaticMesh->GetSourceModel(0);
1416 Если (!SourceModel.IsMeshDescriptionValid())
1419   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Cannot find a valid mesh description to build the asset.")
1420   Возвращает false
1423 Объявляет — FMeshDescription MeshDescription;
1424 Объявляет — const bool bIsMeshDescriptionValid = SourceModel.CloneMeshDescription(MeshDescription);
1426 Если (MeshDescription.IsEmpty())
1428   Вызывает UE_LOGF(LogStaticMeshBuilder, Error, "Cannot build the asset from an empty mesh description.")
1429   Возвращает false
1432 Объявляет — FMeshBuildSettings& BuildSettings = StaticMesh->GetSourceModel(0).BuildSettings;
1434 Объявляет — FMeshDescriptionHelper MeshDescriptionHelper(&BuildSettings);
1435 Вызывает MeshDescriptionHelper.SetupRenderMeshDescription(StaticMesh, MeshDescription, false, false)
1437 Если (UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled())
1439   Возвращает false
1442 Объявляет — const FPolygonGroupArray& PolygonGroups = MeshDescription.PolygonGroups();
1445 Объявляет — FMeshBuildVertexData BuildVertexData;
1447 Вызывает Sections.Empty(PolygonGroups.Num())
1449 Объявляет — TArray<int32> RemapVerts;
1452 Объявляет — TArray<int32> WedgeMap;
1455 Объявляет — TArray<TArray<uint32>> PerSectionIndices;
1456 Вызывает PerSectionIndices.AddDefaulted(MeshDescription.PolygonGroups().Num())
1458 Объявляет — FBoxSphereBounds LODBounds;
1461 Вызывает UE::Private::StaticMeshBuilder::BuildVertexBuffer( StaticMesh, MeshDescription, BuildSettings, WedgeMap, Sections, PerSectionIndices, BuildVertexData, MeshDescriptionHelper.GetOverlappingCorners(), RemapVerts, LODBounds, false /* bNeedTangents */, false /* bNeedWedgeMap */ )
1476 Записывает в BuiltVertices значение BuildVertexData.Position
1479 Вызывает MeshDescription.Empty()
1482 Объявляет — bool bNeeds32BitIndices = false;
1483 Вызывает UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices(PerSectionIndices, Sections, BuiltIndices, bNeeds32BitIndices)
1486 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); SectionIndex++)
1488   Записывает в Sections[SectionIndex].MaterialIndex значение StaticMesh->GetSectionInfoMap().Get(0, SectionIndex).MaterialIndex
1491 Возвращает true
```

<a id="sym-957207"></a>

## UE::Private::StaticMeshBuilder::AreVerticesEqual

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 1508 · function

```
bool UE::Private::StaticMeshBuilder::AreVerticesEqual(const FPendingVertex & Vertex,const FMeshBuildVertexData & VertexData,int32 CompareVertex,float ComparisonThreshold)
```

AST · строки 1508–1557

```
1510 Если (!Vertex.Position.Equals(VertexData.Position[CompareVertex], ComparisonThreshold))
1512   Возвращает false
1516 Если (!NormalsEqual(Vertex.TangentZ, VertexData.TangentZ[CompareVertex]))
1518   Возвращает false
1521 Если (!NormalsEqual(Vertex.TangentX, VertexData.TangentX[CompareVertex]))
1523   Возвращает false
1526 Если (!NormalsEqual(Vertex.TangentY, VertexData.TangentY[CompareVertex]))
1528   Возвращает false
1531 Если (VertexData.CurveRadius.Num() > 0)
1533   Если (Vertex.CurveRadius != VertexData.CurveRadius[CompareVertex])
1535     Возвращает false
1539 Если (VertexData.Color.Num() > 0)
1541   Если (Vertex.Color != VertexData.Color[CompareVertex])
1543     Возвращает false
1548 Цикл — for (int32 UVIndex = 0; UVIndex < VertexData.UVs.Num(); UVIndex++)
1550   Если (!UVsEqual(Vertex.UVs[UVIndex], VertexData.UVs[UVIndex][CompareVertex]))
1552     Возвращает false
1556 Возвращает true
```

<a id="sym-957208"></a>

## UE::Private::StaticMeshBuilder::BuildVertexBuffer

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 1560 · function

```
void UE::Private::StaticMeshBuilder::BuildVertexBuffer(UStaticMesh * StaticMesh,const FMeshDescription & MeshDescription,const FMeshBuildSettings & BuildSettings,TArray<int32> & OutWedgeMap,FStaticMeshSectionArray & OutSections,TArray<TArray<uint32>> & OutPerSectionIndices,FMeshBuildVertexData & BuildVertexData,const FOverlappingCorners & OverlappingCorners,TArray<int32> & RemapVerts,FBoxSphereBounds & MeshBounds,bool bNeedTangents,bool bNeedWedgeMap)
```

AST · строки 1560–1820

```
1575 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildVertexBuffer)
1577 Объявляет — const int32 NumVertexInstances = MeshDescription.VertexInstances().GetArraySize();
1578 Объявляет — const bool bCacheOptimize = (NumVertexInstances < 100000 * 3);
1580 Объявляет — FBounds3f Bounds;
1581 Объявляет — bool bBoundsSet = false;
1583 Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
1585 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
1586 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
1587 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
1588 Объявляет — TVertexInstanceAttributesConstRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
1589 Объявляет — TVertexInstanceAttributesConstRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
1590 Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
1591 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
1593 Объявляет — const bool bHasColors = VertexInstanceColors.IsValid();
1594 Объявляет — bool bValidColors = false;
1595 Объявляет — const int32 NumTextureCoord = VertexInstanceUVs.IsValid() ? VertexInstanceUVs.GetNumChannels() : 0;
1596 Объявляет — const FVector3f BuildScale(BuildSettings.BuildScale3D);
1599 Объявляет — const bool bValidCurveRadius = false;
1602 Вызывает BuildVertexData.Position.Reserve(NumVertexInstances)
1603 Вызывает BuildVertexData.TangentX.Reserve(NumVertexInstances)
1604 Вызывает BuildVertexData.TangentY.Reserve(NumVertexInstances)
1605 Вызывает BuildVertexData.TangentZ.Reserve(NumVertexInstances)
1606 Вызывает BuildVertexData.UVs.SetNum(NumTextureCoord)
1607 Цикл — for (int32 TexCoord = 0; TexCoord < NumTextureCoord; ++TexCoord)
1609   Вызывает BuildVertexData.UVs[TexCoord].Reserve(NumVertexInstances)
1612 Объявляет — TMap<FPolygonGroupID, int32> PolygonGroupToSectionIndex;
1614 Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs())
1616   Объявляет — int32& SectionIndex = PolygonGroupToSectionIndex.FindOrAdd(PolygonGroupID);
1617   Записывает в SectionIndex значение OutSections.Add(FStaticMeshSection())
1618   Объявляет — FStaticMeshSection& StaticMeshSection = OutSections[SectionIndex];
1619   Записывает в StaticMeshSection.MaterialIndex значение StaticMesh->GetMaterialIndexFromImportedMaterialSlotName(PolygonGroupImportedMaterialSlotNames[PolygonGroupID])
1620   Если (StaticMeshSection.MaterialIndex == INDEX_NONE)
1622     Записывает в StaticMeshSection.MaterialIndex значение PolygonGroupID.GetValue()
1626 Объявляет — int32 ReserveIndicesCount = MeshDescription.Triangles().Num() * 3;
1630 Вызывает RemapVerts.AddZeroed(ReserveIndicesCount)
1631 Перебор — for (int32& RemapIndex : RemapVerts)
1633   Записывает в RemapIndex значение INDEX_NONE
1638 Вызывает OutWedgeMap.Reset()
1639 Если (bNeedWedgeMap)
1641   Вызывает OutWedgeMap.AddZeroed(ReserveIndicesCount)
1644 Объявляет — float VertexComparisonThreshold = BuildSettings.bRemoveDegenerates ? THRESH_POINTS_ARE_SAME : 0.0f;
1646 Объявляет — bool bUseLegacyTangentScaling = StaticMesh->GetLegacyTangentScaling();
1648 Объявляет — int32 WedgeIndex = 0;
1649 Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
1651   Объявляет — const FPolygonGroupID PolygonGroupID = MeshDescription.GetTrianglePolygonGroup(TriangleID);
1653   Объявляет — const int32* FoundSectionIndex = PolygonGroupToSectionIndex.Find(PolygonGroupID);
1654   Объявляет — const int32 SectionIndex = ensureMsgf(FoundSectionIndex, TEXT("Static mesh builder found mesh description triangle with invalid polygon group ID not in the mesh description polygon groups list: %d"), PolygonGroupID.GetValue()) ? *FoundSectionIndex : 0;
1657   Объявляет — TArray<uint32>& SectionIndices = OutPerSectionIndices[SectionIndex];
1659   Объявляет — TArrayView<const FVertexID> VertexIDs = MeshDescription.GetTriangleVertices(TriangleID);
1661   Объявляет — FVector3f CornerPositions[3];
1662   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert)
1664     Записывает в CornerPositions[TriVert] значение VertexPositions[VertexIDs[TriVert]]
1666   Объявляет — FOverlappingThresholds OverlappingThresholds;
1667   Записывает в OverlappingThresholds.ThresholdPosition значение VertexComparisonThreshold
1669   Если (PointsEqual(CornerPositions[0], CornerPositions[1], OverlappingThresholds) || PointsEqual(CornerPositions[0], CornerPositions[2], OverlappingThresholds) || PointsEqual(CornerPositions[1], CornerPositions[2], OverlappingThresholds))
1673     Обновляет WedgeIndex операцией += с 3
1674     Переходит к следующей итерации — continue;
1677   Объявляет — TArrayView<const FVertexInstanceID> VertexInstanceIDs = MeshDescription.GetTriangleVertexInstances(TriangleID);
1678   Цикл — for (int32 TriVert = 0; TriVert < 3; ++TriVert, ++WedgeIndex)
1680     Объявляет — const FVertexInstanceID VertexInstanceID = VertexInstanceIDs[TriVert];
1681     Объявляет — const FVector3f& VertexPosition = CornerPositions[TriVert];
1682     Объявляет — const FVector3f& VertexInstanceNormal = VertexInstanceNormals[VertexInstanceID];
1683     Объявляет — const FVector3f& VertexInstanceTangent = VertexInstanceTangents[VertexInstanceID];
1684     Объявляет — const float VertexInstanceBinormalSign = VertexInstanceBinormalSigns[VertexInstanceID];
1686     Объявляет — FPendingVertex PendingVertex;
1688     Записывает в PendingVertex.Position значение VertexPosition
1689     Записывает в PendingVertex.TangentX значение VertexInstanceTangent
1690     Записывает в PendingVertex.TangentY значение (VertexInstanceNormal ^ VertexInstanceTangent) * VertexInstanceBinormalSign
1691     Записывает в PendingVertex.TangentZ значение VertexInstanceNormal
1693     Вызывает ScaleStaticMeshVertex( PendingVertex.Position, PendingVertex.TangentX, PendingVertex.TangentY, PendingVertex.TangentZ, BuildScale, bNeedTangents, bUseLegacyTangentScaling )
1703     Объявляет — FColor VertexColor = FColor::White;
1704     Если (bHasColors)
1706       Объявляет — const FVector4f& VertexInstanceColor = VertexInstanceColors[VertexInstanceID];
1707       Объявляет — const FLinearColor LinearColor(VertexInstanceColor);
1708       Записывает в VertexColor значение LinearColor.ToFColor(true)
1711     Записывает в PendingVertex.Color значение VertexColor
1713     Цикл — for (int32 UVIndex = 0; UVIndex < NumTextureCoord; ++UVIndex)
1715       Записывает в PendingVertex.UVs[UVIndex] значение VertexInstanceUVs.Get(VertexInstanceID, UVIndex)
1718     Объявляет — int32 Index = INDEX_NONE;
1723     Объявляет — const TArray<int32>& DupVerts = OverlappingCorners.FindIfOverlapping(WedgeIndex);
1724     Цикл — for (int32 k = 0; k < DupVerts.Num(); k++)
1726       Если (DupVerts[k] >= WedgeIndex)
1728         Выходит из ближайшего цикла или switch — break;
1730       Объявляет — int32 Location = RemapVerts.IsValidIndex(DupVerts[k]) ? RemapVerts[DupVerts[k]] : INDEX_NONE;
1731       Если (Location != INDEX_NONE && AreVerticesEqual(PendingVertex, BuildVertexData, Location, VertexComparisonThreshold))
1733         Записывает в Index значение Location
1734         Выходит из ближайшего цикла или switch — break;
1739     Если (Index == INDEX_NONE)
1741       Записывает в Index значение BuildVertexData.Position.Emplace(PendingVertex.Position)
1743       Вызывает BuildVertexData.TangentX.Emplace(PendingVertex.TangentX)
1744       Вызывает BuildVertexData.TangentY.Emplace(PendingVertex.TangentY)
1745       Вызывает BuildVertexData.TangentZ.Emplace(PendingVertex.TangentZ)
1747       Если (bHasColors)
1749         Если (PendingVertex.Color != FColor::White)
1751           Записывает в bValidColors значение true
1754         Если (BuildVertexData.Color.Num() == 0 && bValidColors)
1758           Вызывает BuildVertexData.Color.Reserve(NumVertexInstances)
1759           Вызывает BuildVertexData.Color.SetNumUninitialized(BuildVertexData.Position.Num() - 1)
1760           Цикл — for (int32 ColorIndex = 0; ColorIndex < BuildVertexData.Color.Num(); ++ColorIndex)
1762             Записывает в BuildVertexData.Color[ColorIndex] значение FColor::White
1766         Если (bValidColors)
1768           Вызывает BuildVertexData.Color.Emplace(PendingVertex.Color)
1772       Цикл — for (int32 UVIndex = 0; UVIndex < NumTextureCoord; ++UVIndex)
1774         Вызывает BuildVertexData.UVs[UVIndex].Emplace(VertexInstanceUVs.Get(VertexInstanceID, UVIndex))
1779       Обновляет Bounds операцией += с PendingVertex.Position
1780       Записывает в bBoundsSet значение true
1783     Записывает в RemapVerts[WedgeIndex] значение Index
1785     Если (bNeedWedgeMap)
1787       Записывает в OutWedgeMap[WedgeIndex] значение Index
1790     Вызывает SectionIndices.Add(Index)
1794 Если (!bBoundsSet)
1797   Записывает в Bounds значение FVector3f(0.f, 0.f, 0.f)
1801 Объявляет — FVector3f Center = Bounds.GetCenter();
1802 Объявляет — float RadiusSqr = 0.0f;
1803 Цикл — for (int32 VertexIndex = 0; VertexIndex < BuildVertexData.Position.Num(); VertexIndex++)
1805   Записывает в RadiusSqr значение FMath::Max(RadiusSqr, (BuildVertexData.Position[VertexIndex] - Center).SizeSquared())
1808 Записывает в MeshBounds.Origin значение FVector(Center)
1809 Записывает в MeshBounds.BoxExtent значение FVector(Bounds.GetExtent())
1810 Записывает в MeshBounds.SphereRadius значение FMath::Sqrt(RadiusSqr)
1813 Если (bCacheOptimize)
1815   Вызывает BuildOptimizationHelper::CacheOptimizeVertexAndIndexBuffer(BuildVertexData, OutPerSectionIndices, OutWedgeMap)
1819 Вызывает RemapVerts.Empty()
```

<a id="sym-957209"></a>

## UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 1828 · function

```
void UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices(const TArray<TArray<uint32>> & PerSectionIndices,FStaticMeshSectionArray & SectionsOut,TArray<uint32> & CombinedIndicesOut,bool & bNeeds32BitIndicesOut)
```

AST · строки 1828–1867

```
1834 Записывает в bNeeds32BitIndicesOut значение false
1835 Цикл — for (int32 SectionIndex = 0; SectionIndex < SectionsOut.Num(); SectionIndex++)
1837   Объявляет — FStaticMeshSection& Section = SectionsOut[SectionIndex];
1838   Объявляет — const TArray<uint32>& SectionIndices = PerSectionIndices[SectionIndex];
1839   Записывает в Section.FirstIndex значение 0
1840   Записывает в Section.NumTriangles значение 0
1841   Записывает в Section.MinVertexIndex значение 0
1842   Записывает в Section.MaxVertexIndex значение 0
1844   Если (SectionIndices.Num())
1846     Записывает в Section.FirstIndex значение CombinedIndicesOut.Num()
1847     Записывает в Section.NumTriangles значение SectionIndices.Num() / 3
1849     Вызывает CombinedIndicesOut.AddUninitialized(SectionIndices.Num())
1850     Объявляет — uint32* DestPtr = &CombinedIndicesOut[Section.FirstIndex];
1851     Объявляет — uint32 const* SrcPtr = SectionIndices.GetData();
1853     Записывает в Section.MinVertexIndex значение *SrcPtr
1854     Записывает в Section.MaxVertexIndex значение *SrcPtr
1856     Цикл — for (int32 Index = 0; Index < SectionIndices.Num(); Index++)
1858       Объявляет — uint32 VertIndex = *SrcPtr++;
1860       Обновляет bNeeds32BitIndicesOut операцией |= с (VertIndex > MAX_uint16)
1861       Записывает в Section.MinVertexIndex значение FMath::Min<uint32>(VertIndex, Section.MinVertexIndex)
1862       Записывает в Section.MaxVertexIndex значение FMath::Max<uint32>(VertIndex, Section.MaxVertexIndex)
1863       Записывает в *DestPtr++ значение VertIndex
```

<a id="sym-957210"></a>

## BuildAllBufferOptimizations

Source/Developer/MeshBuilder/Private/StaticMeshBuilder.cpp, строка 1871 · function

```
void BuildAllBufferOptimizations(FStaticMeshLODResources & StaticMeshLOD,const FMeshBuildSettings & LODBuildSettings,TArray<uint32> & IndexBuffer,bool bNeeds32BitIndices,const FConstMeshBuildVertexView & BuildVertices)
```

AST · строки 1871–1955

```
1873 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(BuildAllBufferOptimizations)
1875 Объявляет — static const TConsoleVariableData<int32>* CVarDepthOnlyIndexBuffers = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportDepthOnlyIndexBuffers"));
1876 Объявляет — static const TConsoleVariableData<int32>* CVarReversedIndexBuffers = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.SupportReversedIndexBuffers"));
1878 Объявляет — const bool bDepthOnlyIndexBuffers = !!CVarDepthOnlyIndexBuffers->GetValueOnAnyThread();
1879 Объявляет — const bool bReversedIndexBuffers = !!CVarReversedIndexBuffers->GetValueOnAnyThread();
1881 Если (StaticMeshLOD.AdditionalIndexBuffers == nullptr)
1883   Записывает в StaticMeshLOD.AdditionalIndexBuffers значение new FAdditionalStaticMeshIndexBuffers()
1886 Объявляет — const EIndexBufferStride::Type IndexBufferStride = bNeeds32BitIndices ? EIndexBufferStride::Force32Bit : EIndexBufferStride::Force16Bit;
1889 Если (LODBuildSettings.bBuildReversedIndexBuffer && bReversedIndexBuffers)
1891   Объявляет — TArray<uint32> InversedIndices;
1892   Объявляет — const int32 IndexCount = IndexBuffer.Num();
1893   Вызывает InversedIndices.AddUninitialized(IndexCount)
1895   Цикл — for (int32 SectionIndex = 0; SectionIndex < StaticMeshLOD.Sections.Num(); ++SectionIndex)
1897     Объявляет — const FStaticMeshSection& SectionInfo = StaticMeshLOD.Sections[SectionIndex];
1898     Объявляет — const int32 SectionIndexCount = SectionInfo.NumTriangles * 3;
1900     Цикл — for (int32 i = 0; i < SectionIndexCount; ++i)
1902       Записывает в InversedIndices[SectionInfo.FirstIndex + i] значение IndexBuffer[SectionInfo.FirstIndex + SectionIndexCount - 1 - i]
1905   Вызывает StaticMeshLOD.AdditionalIndexBuffers->ReversedIndexBuffer.SetIndices(InversedIndices, IndexBufferStride)
1909 Объявляет — TArray<uint32> DepthOnlyIndices;
1910 Если (bDepthOnlyIndexBuffers)
1912   Вызывает BuildOptimizationHelper::BuildDepthOnlyIndexBuffer( DepthOnlyIndices, BuildVertices, IndexBuffer, StaticMeshLOD.Sections )
1919   Если (DepthOnlyIndices.Num() < 50000 * 3)
1921     Вызывает BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(DepthOnlyIndices)
1924   Вызывает StaticMeshLOD.DepthOnlyIndexBuffer.SetIndices(DepthOnlyIndices, IndexBufferStride)
1928 Если (LODBuildSettings.bBuildReversedIndexBuffer && bReversedIndexBuffers && bDepthOnlyIndexBuffers)
1930   Объявляет — TArray<uint32> ReversedDepthOnlyIndices;
1931   Объявляет — const int32 IndexCount = DepthOnlyIndices.Num();
1932   Вызывает ReversedDepthOnlyIndices.AddUninitialized(IndexCount)
1933   Цикл — for (int32 i = 0; i < IndexCount; ++i)
1935     Записывает в ReversedDepthOnlyIndices[i] значение DepthOnlyIndices[IndexCount - 1 - i]
1937   Вызывает StaticMeshLOD.AdditionalIndexBuffers->ReversedDepthOnlyIndexBuffer.SetIndices(ReversedDepthOnlyIndices, IndexBufferStride)
1942 Объявляет — TArray<BuildOptimizationHelper::FMeshEdge> Edges;
1943 Объявляет — TArray<uint32> WireframeIndices;
1945 Вызывает BuildOptimizationHelper::FMeshEdgeBuilder(IndexBuffer, BuildVertices, Edges).FindEdges()
1946 Вызывает WireframeIndices.Empty(2 * Edges.Num())
1947 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < Edges.Num(); EdgeIndex++)
1949   Объявляет — BuildOptimizationHelper::FMeshEdge& Edge = Edges[EdgeIndex];
1950   Вызывает WireframeIndices.Add(Edge.Vertices[0])
1951   Вызывает WireframeIndices.Add(Edge.Vertices[1])
1953 Вызывает StaticMeshLOD.AdditionalIndexBuffers->WireframeIndexBuffer.SetIndices(WireframeIndices, IndexBufferStride)
```

<a id="sym-957211"></a>

## IMeshBuilderModule::GetForPlatform

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 21 · function

```
IMeshBuilderModule & IMeshBuilderModule::GetForPlatform(const ITargetPlatform * TargetPlatform)
```

Границы Ctags · строки 21–25

```
23 Вызывает check(TargetPlatform)
24 Возвращает FModuleManager::LoadModuleChecked<IMeshBuilderModule>(TargetPlatform->GetMeshBuilderModuleName())
```

<a id="sym-957212"></a>

## IMeshBuilderModule::GetForRunningPlatform

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 27 · function

```
IMeshBuilderModule & IMeshBuilderModule::GetForRunningPlatform()
```

Границы Ctags · строки 27–31

```
29 Объявляет — const ITargetPlatform* TargetPlatform = GetTargetPlatformManagerRef().GetRunningTargetPlatform();
30 Возвращает GetForPlatform(TargetPlatform)
```

<a id="sym-957213"></a>

## IMeshBuilderModule::AppendToDDCKey

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 33 · function

```
void IMeshBuilderModule::AppendToDDCKey(FString & DDCKey,bool bSkeletal)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-957214"></a>

## IMeshBuilderModule::BuildMesh

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 35 · prototype

```
bool IMeshBuilderModule::BuildMesh(class FStaticMeshRenderData & OutRenderData,const struct FStaticMeshBuildParameters & BuildParameters)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957215"></a>

## IMeshBuilderModule::BuildMesh

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 38 · function

```
bool IMeshBuilderModule::BuildMesh(class FStaticMeshRenderData & OutRenderData,class UObject * Mesh,const class FStaticMeshLODGroup & LODGroup,bool bAllowNanite)
```

AST · строки 38–45

```
40 Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Mesh))
42   Возвращает BuildMesh(OutRenderData, FStaticMeshBuildParameters(StaticMesh, nullptr, LODGroup))
44 Возвращает false
```

<a id="sym-957216"></a>

## IMeshBuilderModule::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 47 · prototype

```
bool IMeshBuilderModule::BuildMeshVertexPositions(class UObject * StaticMesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957217"></a>

## IMeshBuilderModule::BuildSkeletalMesh

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 50 · function

```
bool IMeshBuilderModule::BuildSkeletalMesh(const struct FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

AST · строки 50–55

```
52 Объявляет — FSkeletalMeshRenderData* RenderData = SkeletalMeshBuildParameters.SkeletalMesh->GetResourceForRendering();
53 Вызывает check(RenderData != nullptr)
54 Возвращает BuildSkeletalMesh(*RenderData, SkeletalMeshBuildParameters)
```

<a id="sym-957218"></a>

## IMeshBuilderModule::BuildSkeletalMesh

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 57 · prototype

```
bool IMeshBuilderModule::BuildSkeletalMesh(class FSkeletalMeshRenderData & OutRenderData,const struct FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957219"></a>

## IMeshBuilderModule::PostBuildSkeletalMesh

Source/Developer/MeshBuilder/Public/IMeshBuilderModule.h, строка 59 · function

```
void IMeshBuilderModule::PostBuildSkeletalMesh(class FSkeletalMeshRenderData * SkeletalMeshRenderData,class USkinnedAsset * SkinnedAsset)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-957220"></a>

## FMeshBuilder::FMeshBuilder

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 27 · prototype

```
UE_API FMeshBuilder::FMeshBuilder()
```

[Разбор связанной реализации](symbols-0958.md#sym-957140)

<a id="sym-957221"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 32 · prototype

```
bool FMeshBuilder::Build(FStaticMeshRenderData & OutRenderData,const FStaticMeshBuildParameters & BuildParameters)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957222"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 35 · prototype

```
UE_API bool FMeshBuilder::Build(FStaticMeshRenderData & OutRenderData,UStaticMesh * StaticMesh,const FStaticMeshLODGroup & LODGroup,bool bAllowNanite)
```

[Разбор связанной реализации](symbols-0958.md#sym-957141)

<a id="sym-957223"></a>

## FMeshBuilder::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 41 · prototype

```
bool FMeshBuilder::BuildMeshVertexPositions(UStaticMesh * StaticMesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957224"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 50 · prototype

```
bool FMeshBuilder::Build(FSkeletalMeshRenderData & OutRenderData,const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957225"></a>

## FMeshBuilder::Build

Source/Developer/MeshBuilder/Public/MeshBuilder.h, строка 53 · prototype

```
UE_API bool FMeshBuilder::Build(const FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

[Разбор связанной реализации](symbols-0958.md#sym-957142)

<a id="sym-957226"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-957227"></a>

## FMeshDescriptionHelper::FMeshDescriptionHelper

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 23 · prototype

```
UE_API FMeshDescriptionHelper::FMeshDescriptionHelper(FMeshBuildSettings * InBuildSettings)
```

[Разбор связанной реализации](symbols-0958.md#sym-957155)

<a id="sym-957228"></a>

## FMeshDescriptionHelper::SetupRenderMeshDescription

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 26 · prototype

```
UE_API void FMeshDescriptionHelper::SetupRenderMeshDescription(UObject * Owner,FMeshDescription & RenderMeshDescription,bool bForNanite,bool bNeedTangents)
```

[Разбор связанной реализации](symbols-0958.md#sym-957156)

Комментарий исходника

```
Build a render mesh description with the BuildSettings. This will update the RenderMeshDescription in place
```

<a id="sym-957229"></a>

## FMeshDescriptionHelper::ReduceLOD

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 28 · prototype

```
UE_API void FMeshDescriptionHelper::ReduceLOD(const FMeshDescription & BaseMesh,FMeshDescription & DestMesh,const struct FMeshReductionSettings & ReductionSettings,const FOverlappingCorners & InOverlappingCorners,float & OutMaxDeviation)
```

[Разбор связанной реализации](symbols-0958.md#sym-957157)

<a id="sym-957230"></a>

## FMeshDescriptionHelper::FindOverlappingCorners

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 30 · prototype

```
UE_API void FMeshDescriptionHelper::FindOverlappingCorners(const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-0958.md#sym-957158)

<a id="sym-957231"></a>

## FMeshDescriptionHelper::GetOverlappingCorners

Source/Developer/MeshBuilder/Public/MeshDescriptionHelper.h, строка 32 · function

```
const FOverlappingCorners & FMeshDescriptionHelper::GetOverlappingCorners() const
```

Границы Ctags · строки 32–32

```
32 Возвращает OverlappingCorners
```

<a id="sym-957232"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSkeletalMeshBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-957233"></a>

## FSkeletalMeshBuilder::FSkeletalMeshBuilder

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 21 · prototype

```
UE_API FSkeletalMeshBuilder::FSkeletalMeshBuilder()
```

[Разбор связанной реализации](symbols-0958.md#sym-957183)

<a id="sym-957234"></a>

## FSkeletalMeshBuilder::Build

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 24 · function

```
bool FSkeletalMeshBuilder::Build(FStaticMeshRenderData & OutRenderData,const struct FStaticMeshBuildParameters & BuildParameters)
```

AST · строки 24–29

```
26 Объявляет — bool No_Support_For_StaticMesh_Build_In_FSkeletalMeshBuilder_Class = false;
27 Вызывает check(No_Support_For_StaticMesh_Build_In_FSkeletalMeshBuilder_Class)
28 Возвращает false
```

<a id="sym-957235"></a>

## FSkeletalMeshBuilder::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 31 · function

```
bool FSkeletalMeshBuilder::BuildMeshVertexPositions(UStaticMesh * StaticMesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

AST · строки 31–40

```
37 Объявляет — bool No_Support_For_StaticMesh_Build_In_FSkeletalMeshBuilder_Class = false;
38 Вызывает check(No_Support_For_StaticMesh_Build_In_FSkeletalMeshBuilder_Class)
39 Возвращает false
```

<a id="sym-957236"></a>

## FSkeletalMeshBuilder::Build

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 42 · prototype

```
UE_API bool FSkeletalMeshBuilder::Build(FSkeletalMeshRenderData & OutRenderData,const struct FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

[Разбор связанной реализации](symbols-0958.md#sym-957186)

<a id="sym-957237"></a>

## FSkeletalMeshBuilder::~FSkeletalMeshBuilder

Source/Developer/MeshBuilder/Public/SkeletalMeshBuilder.h, строка 44 · prototype

```
FSkeletalMeshBuilder::~FSkeletalMeshBuilder()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957238"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStaticMeshBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-957239"></a>

## FStaticMeshBuilder::FStaticMeshBuilder

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 23 · prototype

```
UE_API FStaticMeshBuilder::FStaticMeshBuilder()
```

[Разбор связанной реализации](symbols-0958.md#sym-957189)

<a id="sym-957240"></a>

## FStaticMeshBuilder::~FStaticMeshBuilder

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 24 · prototype

```
FStaticMeshBuilder::~FStaticMeshBuilder()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957241"></a>

## FStaticMeshBuilder::Build

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 26 · prototype

```
UE_API bool FStaticMeshBuilder::Build(FStaticMeshRenderData & OutRenderData,const FStaticMeshBuildParameters & BuildParameters)
```

[Разбор связанной реализации](symbols-0958.md#sym-957204)

<a id="sym-957242"></a>

## FStaticMeshBuilder::Build

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 29 · function

```
bool FStaticMeshBuilder::Build(FSkeletalMeshRenderData & OutRenderData,const struct FSkeletalMeshBuildParameters & SkeletalMeshBuildParameters)
```

AST · строки 29–34

```
31 Объявляет — bool No_Support_For_SkeletalMesh_Build_In_FStaticMeshBuilder_Class = false;
32 Вызывает check(No_Support_For_SkeletalMesh_Build_In_FStaticMeshBuilder_Class)
33 Возвращает false
```

<a id="sym-957243"></a>

## FStaticMeshBuilder::BuildMeshVertexPositions

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 36 · prototype

```
UE_API bool FStaticMeshBuilder::BuildMeshVertexPositions(UStaticMesh * StaticMesh,TArray<uint32> & Indices,TArray<FVector3f> & Vertices,FStaticMeshSectionArray & Sections)
```

[Разбор связанной реализации](symbols-0958.md#sym-957206)

<a id="sym-957244"></a>

## FStaticMeshBuilder::OnBuildRenderMeshStart

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 44 · prototype

```
UE_API void FStaticMeshBuilder::OnBuildRenderMeshStart(class UStaticMesh * StaticMesh,const bool bInvalidateLighting)
```

Реализация для этой записи пока не установлена.

<a id="sym-957245"></a>

## FStaticMeshBuilder::OnBuildRenderMeshFinish

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 45 · prototype

```
UE_API void FStaticMeshBuilder::OnBuildRenderMeshFinish(class UStaticMesh * StaticMesh,const bool bRebuildBoundsAndCollision)
```

Реализация для этой записи пока не установлена.

<a id="sym-957246"></a>

## UE::Private::StaticMeshBuilder::BuildVertexBuffer

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 54 · prototype

```
void UE::Private::StaticMeshBuilder::BuildVertexBuffer(UStaticMesh * StaticMesh,const FMeshDescription & MeshDescription,const FMeshBuildSettings & BuildSettings,TArray<int32> & OutWedgeMap,FStaticMeshSectionArray & OutSections,TArray<TArray<uint32>> & OutPerSectionIndices,FMeshBuildVertexData & BuildVertexData,const FOverlappingCorners & OverlappingCorners,TArray<int32> & RemapVerts,FBoxSphereBounds & MeshBounds,bool bNeedTangents,bool bNeedWedgeMap)
```

[Разбор связанной реализации](symbols-0958.md#sym-957208)

<a id="sym-957247"></a>

## UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices

Source/Developer/MeshBuilder/Public/StaticMeshBuilder.h, строка 69 · prototype

```
void UE::Private::StaticMeshBuilder::BuildCombinedSectionIndices(const TArray<TArray<uint32>> & PerSectionIndices,FStaticMeshSectionArray & SectionsOut,TArray<uint32> & CombinedIndicesOut,bool & bNeeds32BitIndicesOut)
```

[Разбор связанной реализации](symbols-0958.md#sym-957209)

<a id="sym-957248"></a>

## FMeshBuilderCommonModule::FMeshBuilderCommonModule

Source/Developer/MeshBuilderCommon/Private/MeshBuilderCommonModule.cpp, строка 10 · function

```
FMeshBuilderCommonModule::FMeshBuilderCommonModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-957249"></a>

## FMeshBuilderCommonModule::StartupModule

Source/Developer/MeshBuilderCommon/Private/MeshBuilderCommonModule.cpp, строка 14 · function

```
void FMeshBuilderCommonModule::StartupModule()
```

AST · строки 14–17

```
15 Пустое тело функции.
```

<a id="sym-957250"></a>

## FMeshBuilderCommonModule::ShutdownModule

Source/Developer/MeshBuilderCommon/Private/MeshBuilderCommonModule.cpp, строка 19 · function

```
void FMeshBuilderCommonModule::ShutdownModule()
```

AST · строки 19–22

```
20 Пустое тело функции.
```

<a id="sym-957251"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshBuilderCommon/Private/MeshBuilderCommonModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(FMeshBuilderCommonModule,MeshBuilderCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-957252"></a>

## Nanite::CorrectFallbackSettings

Source/Developer/MeshBuilderCommon/Private/NaniteHelper.cpp, строка 10 · function

```
void Nanite::CorrectFallbackSettings(FMeshNaniteSettings & NaniteSettings,int32 NumTris,bool bIsAssembly,bool bIsRayTracing)
```

AST · строки 10–31

```
12 Объявляет — static const auto CVarFallbackThreshold = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Nanite.Builder.FallbackTriangleThreshold"));
13 Объявляет — static const auto CVarFallbackTargetAutoRelativeError = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Nanite.Builder.FallbackTargetAutoRelativeError"));
14 Объявляет — static const auto CVarRayTracingProxyFallbackTargetAutoRelativeError = IConsoleManager::Get().FindTConsoleVariableDataFloat(TEXT("r.Nanite.Builder.RayTracingProxy.FallbackTargetAutoRelativeError"));
16 Объявляет — const float AutoRelativeError = bIsRayTracing ? CVarRayTracingProxyFallbackTargetAutoRelativeError->GetValueOnAnyThread() : CVarFallbackTargetAutoRelativeError->GetValueOnAnyThread();
18 Выбор ветви — switch (NaniteSettings.FallbackTarget)
20   Ветка ENaniteFallbackTarget::Auto
21     Записывает в NaniteSettings.FallbackPercentTriangles значение 1.0f
22     Записывает в NaniteSettings.FallbackRelativeError значение (!bIsAssembly && NumTris <= CVarFallbackThreshold->GetValueOnAnyThread()) ? 0.0f : AutoRelativeError
23     Выходит из ближайшего цикла или switch — break;
24   Ветка ENaniteFallbackTarget::PercentTriangles
25     Записывает в NaniteSettings.FallbackRelativeError значение 0.0f
26     Выходит из ближайшего цикла или switch — break;
27   Ветка ENaniteFallbackTarget::RelativeError
28     Записывает в NaniteSettings.FallbackPercentTriangles значение 1.0f
29     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-957253"></a>

## Nanite::InheritAssemblySettings

Source/Developer/MeshBuilderCommon/Private/NaniteHelper.cpp, строка 33 · function

```
void Nanite::InheritAssemblySettings(FMeshNaniteSettings & PartMeshSettings,const FMeshNaniteSettings & AssemblyMeshSettings)
```

AST · строки 33–49

```
35 Записывает в PartMeshSettings.bEnabled значение true
39 Записывает в PartMeshSettings.ShapePreservation значение AssemblyMeshSettings.ShapePreservation
40 Записывает в PartMeshSettings.bExplicitTangents значение AssemblyMeshSettings.bExplicitTangents
41 Записывает в PartMeshSettings.bLerpUVs значение AssemblyMeshSettings.bLerpUVs
42 Записывает в PartMeshSettings.MaxEdgeLengthFactor значение AssemblyMeshSettings.MaxEdgeLengthFactor
43 Записывает в PartMeshSettings.NumRays значение AssemblyMeshSettings.NumRays
44 Записывает в PartMeshSettings.VoxelLevel значение AssemblyMeshSettings.VoxelLevel
45 Записывает в PartMeshSettings.RayBackUp значение AssemblyMeshSettings.RayBackUp
46 Записывает в PartMeshSettings.bSeparable значение AssemblyMeshSettings.bSeparable
47 Записывает в PartMeshSettings.bVoxelNDF значение AssemblyMeshSettings.bVoxelNDF
48 Записывает в PartMeshSettings.bVoxelOpacity значение AssemblyMeshSettings.bVoxelOpacity
```

<a id="sym-957254"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::GenerateStrips

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 32 · function

```
void BuildOptimizationThirdParty::NvTriStripHelper::GenerateStrips(const uint8 * Indices,bool Is32Bit,const uint32 NumIndices,PrimitiveGroup ** PrimGroups,uint32 * NumGroups)
```

AST · строки 32–57

```
40 Если (Is32Bit)
42   Вызывает GenerateStrips((uint32*)Indices, NumIndices, PrimGroups, NumGroups)
44 Иначе
47   Объявляет — uint32 Idx;
48   Объявляет — TArray<uint32> NewIndices;
49   Вызывает NewIndices.AddUninitialized(NumIndices)
50   Цикл — for (Idx = 0; Idx < NumIndices; ++Idx)
52     Записывает в NewIndices[Idx] значение ((uint16*)Indices)[Idx]
54   Вызывает GenerateStrips(NewIndices.GetData(), NumIndices, PrimGroups, NumGroups)
```

<a id="sym-957255"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 68 · function

```
void BuildOptimizationThirdParty::NvTriStripHelper::CacheOptimizeIndexBuffer(TArray<IndexDataType,Allocator> & Indices)
```

AST · строки 68–97

```
70 Операция — static_assert(sizeof(IndexDataType) == 2 || sizeof(IndexDataType) == 4, "Indices must be short or int.");
72 Объявляет — PrimitiveGroup* PrimitiveGroups = NULL;
73 Объявляет — uint32 NumPrimitiveGroups = 0;
74 Объявляет — bool Is32Bit = sizeof(IndexDataType) == 4;
76 Вызывает SetListsOnly(true)
77 Вызывает SetCacheSize(CACHESIZE_GEFORCE3)
79 Вызывает GenerateStrips((uint8*)Indices.GetData(), Is32Bit, Indices.Num(), &PrimitiveGroups, &NumPrimitiveGroups)
81 Вызывает Indices.Empty()
82 Вызывает Indices.AddUninitialized(PrimitiveGroups->numIndices)
84 Если (Is32Bit)
86   Вызывает FMemory::Memcpy(Indices.GetData(), PrimitiveGroups->indices, Indices.Num() * sizeof(IndexDataType))
88 Иначе
90   Цикл — for (uint32 I = 0; I < PrimitiveGroups->numIndices; ++I)
92     Записывает в Indices[I] значение (uint16)PrimitiveGroups->indices[I]
96 Операция — delete[] PrimitiveGroups
```

<a id="sym-957256"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::FSkeletalMeshNvRenderBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 107 · function

```
BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::FSkeletalMeshNvRenderBuffer(const TArray<FSoftSkinVertex> & InVertexBuffer,const uint32 InTexCoordCount,const TArray<uint32> & Indices)
```

AST · строки 107–115

```
111 Инициализирует — : VertexBuffer(InVertexBuffer) , TexCoordCount(InTexCoordCount)
114 Записывает в mIb значение new nv::IndexBuffer((void*)Indices.GetData(), nv::IBT_U32, Indices.Num(), false)
```

<a id="sym-957257"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::getVertex

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 118 · function

```
nv::Vertex BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::getVertex(unsigned int Index) const
```

AST · строки 118–142

```
120 Объявляет — nv::Vertex Vertex;
122 Вызывает check(Index < (unsigned int)VertexBuffer.Num())
124 Объявляет — const FSoftSkinVertex& SrcVertex = VertexBuffer[Index];
126 Записывает в Vertex.pos.x значение SrcVertex.Position.X
127 Записывает в Vertex.pos.y значение SrcVertex.Position.Y
128 Записывает в Vertex.pos.z значение SrcVertex.Position.Z
130 Если (TexCoordCount > 0)
132   Записывает в Vertex.uv.x значение SrcVertex.UVs[0].X
133   Записывает в Vertex.uv.y значение SrcVertex.UVs[0].Y
135 Иначе
137   Записывает в Vertex.uv.x значение 0.0f
138   Записывает в Vertex.uv.y значение 0.0f
141 Возвращает Vertex
```

<a id="sym-957258"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::FSkeletalMeshNvRenderBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 150 · prototype

```
BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::FSkeletalMeshNvRenderBuffer(const FSkeletalMeshNvRenderBuffer &)
```

Комментарий исходника

```
Copying is forbidden.
```

<a id="sym-957259"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::operator =

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 151 · prototype

```
FSkeletalMeshNvRenderBuffer & BuildOptimizationThirdParty::NvTriStripHelper::FSkeletalMeshNvRenderBuffer::operator =(const FSkeletalMeshNvRenderBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-957260"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 162 · prototype

```
BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer(const FPositionVertexBuffer & InPositionVertexBuffer,const FStaticMeshVertexBuffer & InVertexBuffer,const TArray<uint32> & Indices)
```

[Разбор связанной реализации](symbols-0958.md#sym-957264)

Комментарий исходника

```
Construct from static mesh render buffers.
```

<a id="sym-957261"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::getVertex

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 168 · prototype

```
nv::Vertex BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::getVertex(unsigned int Index) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957265)

Комментарий исходника

```
Retrieve the position and first texture coordinate of the specified index.
```

<a id="sym-957262"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 179 · prototype

```
BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer(const FStaticMeshNvRenderBuffer &)
```

Комментарий исходника

```
Copying is forbidden.
```

<a id="sym-957263"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::operator =

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 180 · prototype

```
FStaticMeshNvRenderBuffer & BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::operator =(const FStaticMeshNvRenderBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-957264"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 183 · function

```
BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::FStaticMeshNvRenderBuffer(const FPositionVertexBuffer & InPositionVertexBuffer,const FStaticMeshVertexBuffer & InVertexBuffer,const TArray<uint32> & Indices)
```

AST · строки 183–192

```
187 Инициализирует — : PositionVertexBuffer(InPositionVertexBuffer) , VertexBuffer(InVertexBuffer)
190 Вызывает check(PositionVertexBuffer.GetNumVertices() == VertexBuffer.GetNumVertices())
191 Записывает в mIb значение new nv::IndexBuffer((void*)Indices.GetData(), nv::IBT_U32, Indices.Num(), false)
```

<a id="sym-957265"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::getVertex

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 194 · function

```
nv::Vertex BuildOptimizationThirdParty::NvTriStripHelper::FStaticMeshNvRenderBuffer::getVertex(unsigned int Index) const
```

AST · строки 194–218

```
196 Объявляет — nv::Vertex Vertex;
198 Вызывает check(Index < PositionVertexBuffer.GetNumVertices())
200 Объявляет — const FVector3f& Position = PositionVertexBuffer.VertexPosition(Index);
201 Записывает в Vertex.pos.x значение Position.X
202 Записывает в Vertex.pos.y значение Position.Y
203 Записывает в Vertex.pos.z значение Position.Z
205 Если (VertexBuffer.GetNumTexCoords())
207   Объявляет — const FVector2f UV = VertexBuffer.GetVertexUV(Index, 0);
208   Записывает в Vertex.uv.x значение UV.X
209   Записывает в Vertex.uv.y значение UV.Y
211 Иначе
213   Записывает в Vertex.uv.x значение 0.0f
214   Записывает в Vertex.uv.y значение 0.0f
217 Возвращает Vertex
```

<a id="sym-957266"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::BuildStaticAdjacencyIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 220 · function

```
void BuildOptimizationThirdParty::NvTriStripHelper::BuildStaticAdjacencyIndexBuffer(const FPositionVertexBuffer & PositionVertexBuffer,const FStaticMeshVertexBuffer & VertexBuffer,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

AST · строки 220–245

```
227 Если (Indices.Num())
229   Объявляет — FStaticMeshNvRenderBuffer StaticMeshRenderBuffer(PositionVertexBuffer, VertexBuffer, Indices);
230   Объявляет — nv::IndexBuffer* PnAENIndexBuffer = nv::tess::buildTessellationBuffer(&StaticMeshRenderBuffer, nv::DBM_PnAenDominantCorner, true);
231   Вызывает check(PnAENIndexBuffer)
232   Объявляет — const int32 IndexCount = (int32)PnAENIndexBuffer->getLength();
233   Вызывает OutPnAenIndices.Empty(IndexCount)
234   Вызывает OutPnAenIndices.AddUninitialized(IndexCount)
235   Цикл — for (int32 Index = 0; Index < IndexCount; ++Index)
237     Записывает в OutPnAenIndices[Index] значение (*PnAENIndexBuffer)[Index]
239   Операция — delete PnAENIndexBuffer
241 Иначе
243   Вызывает OutPnAenIndices.Empty()
```

<a id="sym-957267"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 247 · function

```
void BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer(const TArray<FSoftSkinVertex> & VertexBuffer,const uint32 TexCoordCount,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

AST · строки 247–272

```
254 Если (Indices.Num())
256   Объявляет — FSkeletalMeshNvRenderBuffer SkeletalMeshRenderBuffer(VertexBuffer, TexCoordCount, Indices);
257   Объявляет — nv::IndexBuffer* PnAENIndexBuffer = nv::tess::buildTessellationBuffer(&SkeletalMeshRenderBuffer, nv::DBM_PnAenDominantCorner, true);
258   Вызывает check(PnAENIndexBuffer)
259   Объявляет — const int32 IndexCount = (int32)PnAENIndexBuffer->getLength();
260   Вызывает OutPnAenIndices.Empty(IndexCount)
261   Вызывает OutPnAenIndices.AddUninitialized(IndexCount)
262   Цикл — for (int32 Index = 0; Index < IndexCount; ++Index)
264     Записывает в OutPnAenIndices[Index] значение (*PnAENIndexBuffer)[Index]
266   Операция — delete PnAENIndexBuffer
268 Иначе
270   Вызывает OutPnAenIndices.Empty()
```

<a id="sym-957268"></a>

## BuildOptimizationThirdParty::ForsythHelper::OptimizeFaces

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 277 · function

```
void BuildOptimizationThirdParty::ForsythHelper::OptimizeFaces(const uint8 * Indices,bool Is32Bit,const uint32 NumIndices,uint32 NumVertices,uint32 * OutIndices,uint16 CacheSize)
```

AST · строки 277–303

```
286 Если (Is32Bit)
288   Вызывает Forsyth::OptimizeFaces((uint32*)Indices, NumIndices, NumVertices, OutIndices, CacheSize)
290 Иначе
293   Объявляет — uint32 Idx;
294   Объявляет — TArray<uint32> NewIndices;
295   Вызывает NewIndices.AddUninitialized(NumIndices)
296   Цикл — for (Idx = 0; Idx < NumIndices; ++Idx)
298     Записывает в NewIndices[Idx] значение ((uint16*)Indices)[Idx]
300   Вызывает Forsyth::OptimizeFaces(NewIndices.GetData(), NumIndices, NumVertices, OutIndices, CacheSize)
```

<a id="sym-957269"></a>

## BuildOptimizationThirdParty::ForsythHelper::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 306 · function

```
void BuildOptimizationThirdParty::ForsythHelper::CacheOptimizeIndexBuffer(TArray<IndexDataType,Allocator> & Indices)
```

AST · строки 306–338

```
308 Операция — static_assert(sizeof(IndexDataType) == 2 || sizeof(IndexDataType) == 4, "Indices must be short or int.");
309 Объявляет — bool Is32Bit = sizeof(IndexDataType) == 4;
312 Объявляет — uint32 NumVertices = 0;
313 Цикл — for (int32 Index = 0; Index < Indices.Num(); ++Index)
315   Если (Indices[Index] > NumVertices)
317     Записывает в NumVertices значение Indices[Index]
320 Обновляет NumVertices операцией += с 1
322 Объявляет — TArray<uint32> OptimizedIndices;
323 Вызывает OptimizedIndices.AddUninitialized(Indices.Num())
324 Объявляет — uint16 CacheSize = 32;
325 Вызывает OptimizeFaces((uint8*)Indices.GetData(), Is32Bit, Indices.Num(), NumVertices, OptimizedIndices.GetData(), CacheSize)
327 Если (Is32Bit)
329   Вызывает FMemory::Memcpy(Indices.GetData(), OptimizedIndices.GetData(), Indices.Num() * sizeof(IndexDataType))
331 Иначе
333   Цикл — for (int32 I = 0; I < OptimizedIndices.Num(); ++I)
335     Записывает в Indices[I] значение (uint16)OptimizedIndices[I]
```

<a id="sym-957270"></a>

## BuildOptimizationThirdParty::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 341 · function

```
void BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(TArray<uint16> & Indices)
```

AST · строки 341–354

```
343 Объявляет — bool bDisableTriangleOrderOptimization = (CVarTriangleOrderOptimization.GetValueOnAnyThread(true) == 2);
344 Объявляет — bool bUsingNvTriStrip = !bDisableTriangleOrderOptimization && (CVarTriangleOrderOptimization.GetValueOnAnyThread(true) == 0);
346 Если (bUsingNvTriStrip)
348   Вызывает NvTriStripHelper::CacheOptimizeIndexBuffer(Indices)
350 Иначе
350   Если (!bDisableTriangleOrderOptimization)
352     Вызывает ForsythHelper::CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-957271"></a>

## BuildOptimizationThirdParty::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Private/ThirdPartyBuildOptimizationHelper.cpp, строка 356 · function

```
void BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(TArray<uint32> & Indices)
```

AST · строки 356–369

```
358 Объявляет — bool bDisableTriangleOrderOptimization = (CVarTriangleOrderOptimization.GetValueOnAnyThread(true) == 2);
359 Объявляет — bool bUsingNvTriStrip = !bDisableTriangleOrderOptimization && (CVarTriangleOrderOptimization.GetValueOnAnyThread(true) == 0);
361 Если (bUsingNvTriStrip)
363   Вызывает NvTriStripHelper::CacheOptimizeIndexBuffer(Indices)
365 Иначе
365   Если (!bDisableTriangleOrderOptimization)
367     Вызывает ForsythHelper::CacheOptimizeIndexBuffer(Indices)
```

<a id="sym-957272"></a>

## IMeshBuilderCommonModule::Get

Source/Developer/MeshBuilderCommon/Public/IMeshBuilderCommonModule.h, строка 19 · function

```
IMeshBuilderCommonModule & IMeshBuilderCommonModule::Get()
```

Границы Ctags · строки 19–22

```
21 Возвращает FModuleManager::LoadModuleChecked<IMeshBuilderCommonModule>( "MeshBuilderCommon" )
```

<a id="sym-957273"></a>

## IMeshBuilderCommonModule::IsAvailable

Source/Developer/MeshBuilderCommon/Public/IMeshBuilderCommonModule.h, строка 29 · function

```
bool IMeshBuilderCommonModule::IsAvailable()
```

AST · строки 29–32

```
31 Возвращает FModuleManager::Get().IsModuleLoaded( "MeshBuilderCommon" )
```

<a id="sym-957274"></a>

## Nanite::CorrectFallbackSettings

Source/Developer/MeshBuilderCommon/Public/NaniteHelper.h, строка 11 · prototype

```
void Nanite::CorrectFallbackSettings(FMeshNaniteSettings & NaniteSettings,int32 NumTris,bool bIsAssembly,bool bIsRayTracing)
```

[Разбор связанной реализации](symbols-0958.md#sym-957252)

<a id="sym-957275"></a>

## Nanite::InheritAssemblySettings

Source/Developer/MeshBuilderCommon/Public/NaniteHelper.h, строка 12 · prototype

```
void Nanite::InheritAssemblySettings(FMeshNaniteSettings & PartMeshSettings,const FMeshNaniteSettings & AssemblyMeshSettings)
```

[Разбор связанной реализации](symbols-0958.md#sym-957253)

<a id="sym-957276"></a>

## BuildOptimizationThirdParty::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Public/ThirdPartyBuildOptimizationHelper.h, строка 13 · prototype

```
void BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(TArray<uint16> & Indices)
```

[Разбор связанной реализации](symbols-0958.md#sym-957270)

<a id="sym-957277"></a>

## BuildOptimizationThirdParty::CacheOptimizeIndexBuffer

Source/Developer/MeshBuilderCommon/Public/ThirdPartyBuildOptimizationHelper.h, строка 14 · prototype

```
void BuildOptimizationThirdParty::CacheOptimizeIndexBuffer(TArray<uint32> & Indices)
```

[Разбор связанной реализации](symbols-0958.md#sym-957271)

<a id="sym-957278"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::BuildStaticAdjacencyIndexBuffer

Source/Developer/MeshBuilderCommon/Public/ThirdPartyBuildOptimizationHelper.h, строка 25 · prototype

```
void BuildOptimizationThirdParty::NvTriStripHelper::BuildStaticAdjacencyIndexBuffer(const FPositionVertexBuffer & PositionVertexBuffer,const FStaticMeshVertexBuffer & VertexBuffer,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

[Разбор связанной реализации](symbols-0958.md#sym-957266)

Комментарий исходника

```
***************************
Skeletal mesh helpers
```

<a id="sym-957279"></a>

## BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer

Source/Developer/MeshBuilderCommon/Public/ThirdPartyBuildOptimizationHelper.h, строка 32 · prototype

```
void BuildOptimizationThirdParty::NvTriStripHelper::BuildSkeletalAdjacencyIndexBuffer(const TArray<FSoftSkinVertex> & VertexBuffer,const uint32 TexCoordCount,const TArray<uint32> & Indices,TArray<uint32> & OutPnAenIndices)
```

[Разбор связанной реализации](symbols-0958.md#sym-957267)

<a id="sym-957280"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 12 · function

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MeshDescriptionOperations)
```

Передаёт управление FStaticMeshOperations::ConvertHardEdgesToSmoothGroup с аргументами SourceMeshDescription, FaceSmoothingMasks. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 12–20

```
19 Вызывает FStaticMeshOperations::ConvertHardEdgesToSmoothGroup(SourceMeshDescription, FaceSmoothingMasks)
```

<a id="sym-957281"></a>

## FMeshDescriptionOperations::ConvertSmoothGroupToHardEdges

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 22 · function

```
void FMeshDescriptionOperations::ConvertSmoothGroupToHardEdges(const TArray<uint32> & FaceSmoothingMasks,FMeshDescription & DestinationMeshDescription)
```

Передаёт управление FStaticMeshOperations::ConvertSmoothGroupToHardEdges с аргументами FaceSmoothingMasks, DestinationMeshDescription. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FStaticMeshOperations::ConvertSmoothGroupToHardEdges(FaceSmoothingMasks, DestinationMeshDescription)
```

<a id="sym-957282"></a>

## FMeshDescriptionOperations::ConvertToRawMesh

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 27 · function

```
void FMeshDescriptionOperations::ConvertToRawMesh(const FMeshDescription & SourceMeshDescription,FRawMesh & DestinationRawMesh,const TMap<FName,int32> & MaterialMap)
```

Передаёт управление FStaticMeshOperations::ConvertToRawMesh с аргументами SourceMeshDescription, DestinationRawMesh, MaterialMap. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает FStaticMeshOperations::ConvertToRawMesh(SourceMeshDescription, DestinationRawMesh, MaterialMap)
```

<a id="sym-957283"></a>

## FMeshDescriptionOperations::ConvertFromRawMesh

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 32 · function

```
void FMeshDescriptionOperations::ConvertFromRawMesh(const FRawMesh & SourceRawMesh,FMeshDescription & DestinationMeshDescription,const TMap<int32,FName> & MaterialMap)
```

Передаёт управление FStaticMeshOperations::ConvertFromRawMesh с аргументами SourceRawMesh, DestinationMeshDescription, MaterialMap. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FStaticMeshOperations::ConvertFromRawMesh(SourceRawMesh, DestinationMeshDescription, MaterialMap)
```

<a id="sym-957284"></a>

## FMeshDescriptionOperations::AppendMeshDescription

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 37 · function

```
void FMeshDescriptionOperations::AppendMeshDescription(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,FAppendSettings & AppendSettings)
```

Передаёт управление FStaticMeshOperations::AppendMeshDescription с аргументами SourceMesh, TargetMesh, AppendSettings. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FStaticMeshOperations::AppendMeshDescription(SourceMesh, TargetMesh, AppendSettings)
```

<a id="sym-957285"></a>

## ConvertTangentOptionsToNTBsFlags

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 45 · function

```
EComputeNTBsFlags ConvertTangentOptionsToNTBsFlags(FMeshDescriptionOperations::ETangentOptions TangentOptions)
```

AST · строки 45–54

```
47 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::None;
48 Обновляет ComputeNTBsOptions операцией |= с (TangentOptions & FMeshDescriptionOperations::BlendOverlappingNormals) ? EComputeNTBsFlags::BlendOverlappingNormals : EComputeNTBsFlags::None
49 Обновляет ComputeNTBsOptions операцией |= с (TangentOptions & FMeshDescriptionOperations::IgnoreDegenerateTriangles) ? EComputeNTBsFlags::IgnoreDegenerateTriangles : EComputeNTBsFlags::None
50 Обновляет ComputeNTBsOptions операцией |= с (TangentOptions & FMeshDescriptionOperations::UseMikkTSpace) ? EComputeNTBsFlags::UseMikkTSpace : EComputeNTBsFlags::None
51 Обновляет ComputeNTBsOptions операцией |= с (TangentOptions & FMeshDescriptionOperations::UseWeightedAreaAndAngle) ? EComputeNTBsFlags::WeightedNTBs : EComputeNTBsFlags::None
53 Возвращает ComputeNTBsOptions
```

<a id="sym-957286"></a>

## FMeshDescriptionOperations::RecomputeNormalsAndTangentsIfNeeded

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 56 · function

```
void FMeshDescriptionOperations::RecomputeNormalsAndTangentsIfNeeded(FMeshDescription & MeshDescription,ETangentOptions TangentOptions,bool bForceRecomputeNormals,bool bForceRecomputeTangents)
```

AST · строки 56–66

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionOperations::RecomputeNormalsAndTangentsIfNeeded)
60 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = ConvertTangentOptionsToNTBsFlags(TangentOptions);
61 Обновляет ComputeNTBsOptions операцией |= с (bForceRecomputeNormals) ? EComputeNTBsFlags::Normals : EComputeNTBsFlags::None
62 Обновляет ComputeNTBsOptions операцией |= с (bForceRecomputeTangents) ? EComputeNTBsFlags::Tangents : EComputeNTBsFlags::None
65 Вызывает FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded(MeshDescription, ComputeNTBsOptions)
```

<a id="sym-957287"></a>

## FMeshDescriptionOperations::CreatePolygonNTB

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 68 · function

```
void FMeshDescriptionOperations::CreatePolygonNTB(FMeshDescription & MeshDescription,float ComparisonThreshold)
```

Передаёт управление FStaticMeshOperations::ComputeTriangleTangentsAndNormals с аргументами MeshDescription, ComparisonThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription, ComparisonThreshold)
```

<a id="sym-957288"></a>

## FMeshDescriptionOperations::CreateNormals

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 73 · function

```
void FMeshDescriptionOperations::CreateNormals(FMeshDescription & MeshDescription,FMeshDescriptionOperations::ETangentOptions TangentOptions,bool bComputeTangent)
```

AST · строки 73–81

```
75 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = ConvertTangentOptionsToNTBsFlags(TangentOptions);
78 Обновляет ComputeNTBsOptions операцией &= с (bComputeTangent) ? ~EComputeNTBsFlags::UseMikkTSpace : ~EComputeNTBsFlags::None
80 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(MeshDescription, ComputeNTBsOptions)
```

<a id="sym-957289"></a>

## FMeshDescriptionOperations::CreateMikktTangents

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 83 · function

```
void FMeshDescriptionOperations::CreateMikktTangents(FMeshDescription & MeshDescription,FMeshDescriptionOperations::ETangentOptions TangentOptions)
```

AST · строки 83–87

```
85 Объявляет — bool bIgnoreDegenerate = (TangentOptions & FMeshDescriptionOperations::IgnoreDegenerateTriangles) != 0;
86 Вызывает FStaticMeshOperations::ComputeMikktTangents(MeshDescription, bIgnoreDegenerate)
```

<a id="sym-957290"></a>

## FMeshDescriptionOperations::FindOverlappingCorners

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 89 · function

```
void FMeshDescriptionOperations::FindOverlappingCorners(FOverlappingCorners & OutOverlappingCorners,const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

Передаёт управление FStaticMeshOperations::FindOverlappingCorners с аргументами OutOverlappingCorners, MeshDescription, ComparisonThreshold. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает FStaticMeshOperations::FindOverlappingCorners(OutOverlappingCorners, MeshDescription, ComparisonThreshold)
```

<a id="sym-957291"></a>

## FMeshDescriptionOperations::GetUVChartCount

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 94 · function

```
int32 FMeshDescriptionOperations::GetUVChartCount(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

Возвращает результат FStaticMeshOperations::GetUVChartCount с аргументами MeshDescription, SrcLightmapIndex, LightmapUVVersion, OverlappingCorners. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FStaticMeshOperations::GetUVChartCount(MeshDescription, SrcLightmapIndex, LightmapUVVersion, OverlappingCorners)
```

<a id="sym-957292"></a>

## FMeshDescriptionOperations::CreateLightMapUVLayout

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 99 · function

```
bool FMeshDescriptionOperations::CreateLightMapUVLayout(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,int32 DstLightmapIndex,int32 MinLightmapResolution,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

Возвращает результат FStaticMeshOperations::CreateLightMapUVLayout с аргументами MeshDescription, SrcLightmapIndex, DstLightmapIndex, MinLightmapResolution, LightmapUVVersion, OverlappingCorners. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–107

```
106 Возвращает FStaticMeshOperations::CreateLightMapUVLayout(MeshDescription, SrcLightmapIndex, DstLightmapIndex, MinLightmapResolution, LightmapUVVersion, OverlappingCorners)
```

<a id="sym-957293"></a>

## FMeshDescriptionOperations::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 109 · function

```
bool FMeshDescriptionOperations::GenerateUniqueUVsForStaticMesh(const FMeshDescription & MeshDescription,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2D> & OutTexCoords)
```

AST · строки 109–119

```
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshDescriptionOperations::GenerateUniqueUVsForStaticMesh)
113 Объявляет — FStaticMeshOperations::FGenerateUVOptions GenerateUVOptions;
114 Записывает в GenerateUVOptions.TextureResolution значение TextureResolution
115 Записывает в GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes значение bMergeIdenticalMaterials
116 Записывает в GenerateUVOptions.UVMethod значение FStaticMeshOperations::EGenerateUVMethod::Legacy
118 Возвращает FStaticMeshOperations::GenerateUV(MeshDescription, GenerateUVOptions, OutTexCoords)
```

<a id="sym-957294"></a>

## FMeshDescriptionOperations::AddUVChannel

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 121 · function

```
bool FMeshDescriptionOperations::AddUVChannel(FMeshDescription & MeshDescription)
```

Возвращает результат FStaticMeshOperations::AddUVChannel с аргументами MeshDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FStaticMeshOperations::AddUVChannel(MeshDescription)
```

<a id="sym-957295"></a>

## FMeshDescriptionOperations::InsertUVChannel

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 126 · function

```
bool FMeshDescriptionOperations::InsertUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

Возвращает результат FStaticMeshOperations::InsertUVChannel с аргументами MeshDescription, UVChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает FStaticMeshOperations::InsertUVChannel(MeshDescription, UVChannelIndex)
```

<a id="sym-957296"></a>

## FMeshDescriptionOperations::RemoveUVChannel

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 131 · function

```
bool FMeshDescriptionOperations::RemoveUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

Возвращает результат FStaticMeshOperations::RemoveUVChannel с аргументами MeshDescription, UVChannelIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FStaticMeshOperations::RemoveUVChannel(MeshDescription, UVChannelIndex)
```

<a id="sym-957297"></a>

## FMeshDescriptionOperations::GeneratePlanarUV

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 136 · function

```
void FMeshDescriptionOperations::GeneratePlanarUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

Передаёт управление FStaticMeshOperations::GeneratePlanarUV с аргументами MeshDescription, Params, OutTexCoords. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает FStaticMeshOperations::GeneratePlanarUV(MeshDescription, Params, OutTexCoords)
```

<a id="sym-957298"></a>

## FMeshDescriptionOperations::GenerateCylindricalUV

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 141 · function

```
void FMeshDescriptionOperations::GenerateCylindricalUV(FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

Передаёт управление FStaticMeshOperations::GenerateCylindricalUV с аргументами MeshDescription, Params, OutTexCoords. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает FStaticMeshOperations::GenerateCylindricalUV(MeshDescription, Params, OutTexCoords)
```

<a id="sym-957299"></a>

## FMeshDescriptionOperations::GenerateBoxUV

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 146 · function

```
void FMeshDescriptionOperations::GenerateBoxUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

Передаёт управление FStaticMeshOperations::GenerateBoxUV с аргументами MeshDescription, Params, OutTexCoords. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает FStaticMeshOperations::GenerateBoxUV(MeshDescription, Params, OutTexCoords)
```

<a id="sym-957300"></a>

## FMeshDescriptionOperations::RemapPolygonGroups

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 151 · function

```
void FMeshDescriptionOperations::RemapPolygonGroups(FMeshDescription & MeshDescription,TMap<FPolygonGroupID,FPolygonGroupID> & Remap)
```

Передаёт управление MeshDescription.RemapPolygonGroups с аргументами Remap. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает MeshDescription.RemapPolygonGroups(Remap)
```

<a id="sym-957301"></a>

## FMeshDescriptionOperations::SwapPolygonPolygonGroup

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 156 · function

```
void FMeshDescriptionOperations::SwapPolygonPolygonGroup(FMeshDescription & MeshDescription,int32 SectionIndex,int32 TriangleIndexStart,int32 TriangleIndexEnd,bool bRemoveEmptyPolygonGroup)
```

Передаёт управление FStaticMeshOperations::SwapPolygonPolygonGroup с аргументами MeshDescription, SectionIndex, TriangleIndexStart, TriangleIndexEnd, bRemoveEmptyPolygonGroup. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает FStaticMeshOperations::SwapPolygonPolygonGroup(MeshDescription, SectionIndex, TriangleIndexStart, TriangleIndexEnd, bRemoveEmptyPolygonGroup)
```

<a id="sym-957302"></a>

## FMeshDescriptionOperations::HasVertexColor

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 161 · function

```
bool FMeshDescriptionOperations::HasVertexColor(const FMeshDescription & MeshDescription)
```

Возвращает результат FStaticMeshOperations::HasVertexColor с аргументами MeshDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FStaticMeshOperations::HasVertexColor(MeshDescription)
```

<a id="sym-957303"></a>

## FMeshDescriptionOperations::BuildWeldedVertexIDRemap

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 166 · function

```
void FMeshDescriptionOperations::BuildWeldedVertexIDRemap(const FMeshDescription & MeshDescription,const float WeldingThreshold,TMap<FVertexID,FVertexID> & OutVertexIDRemap)
```

Передаёт управление FStaticMeshOperations::BuildWeldedVertexIDRemap с аргументами MeshDescription, WeldingThreshold, OutVertexIDRemap. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает FStaticMeshOperations::BuildWeldedVertexIDRemap(MeshDescription, WeldingThreshold, OutVertexIDRemap)
```

<a id="sym-957304"></a>

## FMeshDescriptionOperations::ComputeSHAHash

Source/Developer/MeshDescriptionOperations/Private/MeshDescriptionOperations.cpp, строка 171 · function

```
FSHAHash FMeshDescriptionOperations::ComputeSHAHash(const FMeshDescription & MeshDescription)
```

Возвращает результат FStaticMeshOperations::ComputeSHAHash с аргументами MeshDescription. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FStaticMeshOperations::ComputeSHAHash(MeshDescription)
```

<a id="sym-957305"></a>

## FMeshDescriptionOperations::ConvertToRawMesh

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 43 · prototype

```
void FMeshDescriptionOperations::ConvertToRawMesh(const FMeshDescription & SourceMeshDescription,FRawMesh & DestinationRawMesh,const TMap<FName,int32> & MaterialMap)
```

[Разбор связанной реализации](symbols-0958.md#sym-957282)

Комментарий исходника

```
Convert this mesh description into the old FRawMesh format.
```

<a id="sym-957306"></a>

## FMeshDescriptionOperations::ConvertFromRawMesh

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 47 · prototype

```
void FMeshDescriptionOperations::ConvertFromRawMesh(const FRawMesh & SourceRawMesh,FMeshDescription & DestinationMeshDescription,const TMap<int32,FName> & MaterialMap)
```

[Разбор связанной реализации](symbols-0958.md#sym-957283)

Комментарий исходника

```
Convert old FRawMesh format to MeshDescription.
```

<a id="sym-957307"></a>

## FMeshDescriptionOperations::AppendMeshDescription

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 50 · prototype

```
void FMeshDescriptionOperations::AppendMeshDescription(const FMeshDescription & SourceMesh,FMeshDescription & TargetMesh,FAppendSettings & AppendSettings)
```

[Разбор связанной реализации](symbols-0958.md#sym-957284)

<a id="sym-957308"></a>

## FMeshDescriptionOperations::RecomputeNormalsAndTangentsIfNeeded

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 56 · prototype

```
void FMeshDescriptionOperations::RecomputeNormalsAndTangentsIfNeeded(FMeshDescription & MeshDescription,ETangentOptions TangentOptions,bool bForceRecomputeNormals=false,bool bForceRecomputeTangents=false)
```

[Разбор связанной реализации](symbols-0958.md#sym-957286)

Комментарий исходника

```
Check if all normals and tangents are valid, if not recompute them
```

<a id="sym-957309"></a>

## FMeshDescriptionOperations::CreatePolygonNTB

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 63 · prototype

```
void FMeshDescriptionOperations::CreatePolygonNTB(FMeshDescription & MeshDescription,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-0958.md#sym-957287)

Комментарий исходника

```
Compute normal, tangent and Bi-Normal for every polygon in the mesh description. (this do not compute Vertex NTBs)
It also remove the degenerated polygon from the mesh description
```

<a id="sym-957310"></a>

## FMeshDescriptionOperations::CreateNormals

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 67 · prototype

```
void FMeshDescriptionOperations::CreateNormals(FMeshDescription & MeshDescription,ETangentOptions TangentOptions,bool bComputeTangent)
```

Комментарий исходника

```
Compute normal, tangent and Bi-Normal(only if bComputeTangent is true) for every vertex in the mesh description.
```

<a id="sym-957311"></a>

## FMeshDescriptionOperations::CreateMikktTangents

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 71 · prototype

```
void FMeshDescriptionOperations::CreateMikktTangents(FMeshDescription & MeshDescription,ETangentOptions TangentOptions)
```

Комментарий исходника

```
Compute tangent and Bi-Normal using mikkt space for every vertex in the mesh description.
```

<a id="sym-957312"></a>

## FMeshDescriptionOperations::FindOverlappingCorners

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 75 · prototype

```
void FMeshDescriptionOperations::FindOverlappingCorners(FOverlappingCorners & OverlappingCorners,const FMeshDescription & MeshDescription,float ComparisonThreshold)
```

[Разбор связанной реализации](symbols-0958.md#sym-957290)

Комментарий исходника

```
Find all overlapping vertex using the threshold in the mesh description.
```

<a id="sym-957313"></a>

## FMeshDescriptionOperations::GetUVChartCount

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 79 · prototype

```
int32 FMeshDescriptionOperations::GetUVChartCount(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-0958.md#sym-957291)

Комментарий исходника

```
Find all charts in the mesh description.
```

<a id="sym-957314"></a>

## FMeshDescriptionOperations::CreateLightMapUVLayout

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 96 · prototype

```
bool FMeshDescriptionOperations::CreateLightMapUVLayout(FMeshDescription & MeshDescription,int32 SrcLightmapIndex,int32 DstLightmapIndex,int32 MinLightmapResolution,ELightmapUVVersion LightmapUVVersion,const FOverlappingCorners & OverlappingCorners)
```

[Разбор связанной реализации](symbols-0958.md#sym-957292)

Комментарий исходника

```
Find and pack UV charts for lightmap.
The packing algorithm uses a rasterization method, hence the resolution parameter.

If the given minimum resolution is not enough to handle all the charts, generation will fail.

@param MeshDescription        Edited mesh
@param SrcLightmapIndex       index of the source UV channel
@param DstLightmapIndex       index of the destination UV channel
@param MinLightmapResolution  Minimum resolution used for the packing
@param LightmapUVVersion      Algorithm version
@param OverlappingCorners     Overlapping corners of the given mesh
@return                       UV layout correctly generated
```

<a id="sym-957315"></a>

## FMeshDescriptionOperations::GenerateUniqueUVsForStaticMesh

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 105 · prototype

```
bool FMeshDescriptionOperations::GenerateUniqueUVsForStaticMesh(const FMeshDescription & MeshDescription,int32 TextureResolution,bool bMergeIdenticalMaterials,TArray<FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-0958.md#sym-957293)

Комментарий исходника

```
Create some UVs from the specified mesh description data.
```

<a id="sym-957316"></a>

## FMeshDescriptionOperations::AddUVChannel

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 109 · prototype

```
bool FMeshDescriptionOperations::AddUVChannel(FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957294)

Комментарий исходника

```
Add a UV channel to the MeshDescription.
```

<a id="sym-957317"></a>

## FMeshDescriptionOperations::InsertUVChannel

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 113 · prototype

```
bool FMeshDescriptionOperations::InsertUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957295)

Комментарий исходника

```
Insert a UV channel at the given index to the MeshDescription.
```

<a id="sym-957318"></a>

## FMeshDescriptionOperations::RemoveUVChannel

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 117 · prototype

```
bool FMeshDescriptionOperations::RemoveUVChannel(FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957296)

Комментарий исходника

```
Remove the UV channel at the given index from the MeshDescription.
```

<a id="sym-957319"></a>

## FMeshDescriptionOperations::GeneratePlanarUV

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 121 · prototype

```
void FMeshDescriptionOperations::GeneratePlanarUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-0958.md#sym-957297)

Комментарий исходника

```
Generate planar UV mapping for the MeshDescription
```

<a id="sym-957320"></a>

## FMeshDescriptionOperations::GenerateCylindricalUV

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 125 · prototype

```
void FMeshDescriptionOperations::GenerateCylindricalUV(FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-0958.md#sym-957298)

Комментарий исходника

```
Generate cylindrical UV mapping for the MeshDescription
```

<a id="sym-957321"></a>

## FMeshDescriptionOperations::GenerateBoxUV

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 129 · prototype

```
void FMeshDescriptionOperations::GenerateBoxUV(const FMeshDescription & MeshDescription,const FUVMapParameters & Params,TMap<FVertexInstanceID,FVector2D> & OutTexCoords)
```

[Разбор связанной реализации](symbols-0958.md#sym-957299)

Комментарий исходника

```
Generate box UV mapping for the MeshDescription
```

<a id="sym-957322"></a>

## FMeshDescriptionOperations::RemapPolygonGroups

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 132 · prototype

```
void FMeshDescriptionOperations::RemapPolygonGroups(FMeshDescription & MeshDescription,TMap<FPolygonGroupID,FPolygonGroupID> & Remap)
```

[Разбор связанной реализации](symbols-0958.md#sym-957300)

<a id="sym-957323"></a>

## FMeshDescriptionOperations::SwapPolygonPolygonGroup

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 145 · prototype

```
void FMeshDescriptionOperations::SwapPolygonPolygonGroup(FMeshDescription & MeshDescription,int32 SectionIndex,int32 TriangleIndexStart,int32 TriangleIndexEnd,bool bRemoveEmptyPolygonGroup)
```

[Разбор связанной реализации](symbols-0958.md#sym-957301)

Комментарий исходника

```
Move some polygon to a new PolygonGroup(section)
SectionIndex: The target section we want to assign the polygon. See bRemoveEmptyPolygonGroup to know how its used
TriangleIndexStart: The triangle index is compute as follow: foreach polygon {TriangleIndex += Polygon->NumberTriangles}
TriangleIndexEnd: The triangle index is compute as follow: foreach polygon {TriangleIndex += Polygon->NumberTriangles}
bRemoveEmptyPolygonGroup: If true, any polygonGroup that is empty after moving a polygon will be delete.
                          This parameter impact how SectionIndex is use
                          If param is true  : PolygonGroupTargetID.GetValue() do not necessary equal SectionIndex in case there is less sections then SectionIndex
                          If param is false : PolygonGroupTargetID.GetValue() equal SectionIndex, we will add all necessary missing PolygonGroupID (this can generate empty PolygonGroupID)
```

<a id="sym-957324"></a>

## FMeshDescriptionOperations::ConvertHardEdgesToSmoothGroup

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 148 · prototype

```
void FMeshDescriptionOperations::ConvertHardEdgesToSmoothGroup(const FMeshDescription & SourceMeshDescription,TArray<uint32> & FaceSmoothingMasks)
```

Реализация для этой записи пока не установлена.

<a id="sym-957325"></a>

## FMeshDescriptionOperations::ConvertSmoothGroupToHardEdges

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 151 · prototype

```
void FMeshDescriptionOperations::ConvertSmoothGroupToHardEdges(const TArray<uint32> & FaceSmoothingMasks,FMeshDescription & DestinationMeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957281)

<a id="sym-957326"></a>

## FMeshDescriptionOperations::HasVertexColor

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 154 · prototype

```
bool FMeshDescriptionOperations::HasVertexColor(const FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957302)

<a id="sym-957327"></a>

## FMeshDescriptionOperations::BuildWeldedVertexIDRemap

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 157 · prototype

```
void FMeshDescriptionOperations::BuildWeldedVertexIDRemap(const FMeshDescription & MeshDescription,const float WeldingThreshold,TMap<FVertexID,FVertexID> & OutVertexIDRemap)
```

[Разбор связанной реализации](symbols-0958.md#sym-957303)

<a id="sym-957328"></a>

## FMeshDescriptionOperations::ComputeSHAHash

Source/Developer/MeshDescriptionOperations/Public/MeshDescriptionOperations.h, строка 161 · prototype

```
FSHAHash FMeshDescriptionOperations::ComputeSHAHash(const FMeshDescription & MeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957304)

Комментарий исходника

```
Computes the SHA hash of all the attributes values in the MeshDescription.
```

<a id="sym-957329"></a>

## FMeshMergeDataTracker::FMeshMergeDataTracker

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 11 · function

```
FMeshMergeDataTracker::FMeshMergeDataTracker()
```

AST · строки 11–16

```
12 Инициализирует — : AvailableLightMapUVChannel(INDEX_NONE), SummedLightMapPixels(0)
14 Вызывает FMemory::Memzero(bWithVertexColors)
15 Вызывает FMemory::Memzero(bOcuppiedUVChannels)
```

<a id="sym-957330"></a>

## FMeshMergeDataTracker::AddAndRetrieveRawMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 18 · function

```
FMeshDescription & FMeshMergeDataTracker::AddAndRetrieveRawMesh(int32 MeshIndex,int32 LODIndex,UStaticMesh * InMesh)
```

Границы Ctags · строки 18–24

```
20 Вызывает checkf(!RawMeshLODs.Contains(FMeshLODKey(MeshIndex, LODIndex, InMesh)), TEXT("Raw Mesh already added for this key"))
21 Объявляет — FMeshDescription& MeshDescription = RawMeshLODs.Add(FMeshLODKey(MeshIndex, LODIndex, InMesh));
22 Вызывает FStaticMeshAttributes(MeshDescription).Register()
23 Возвращает MeshDescription
```

<a id="sym-957331"></a>

## FMeshMergeDataTracker::RemoveRawMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 26 · function

```
void FMeshMergeDataTracker::RemoveRawMesh(int32 MeshIndex,int32 LODIndex)
```

AST · строки 26–30

```
28 Вызывает checkf(RawMeshLODs.Contains(FMeshLODKey(MeshIndex, LODIndex)), TEXT("No Raw Mesh for this key"))
29 Вызывает RawMeshLODs.Remove(FMeshLODKey(MeshIndex, LODIndex))
```

<a id="sym-957332"></a>

## FMeshMergeDataTracker::GetConstRawMeshIterator

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 32 · function

```
TConstRawMeshIterator FMeshMergeDataTracker::GetConstRawMeshIterator() const
```

Возвращает результат RawMeshLODs.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает RawMeshLODs.CreateConstIterator()
```

<a id="sym-957333"></a>

## FMeshMergeDataTracker::GetRawMeshIterator

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 37 · function

```
TRawMeshIterator FMeshMergeDataTracker::GetRawMeshIterator()
```

Возвращает результат RawMeshLODs.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает RawMeshLODs.CreateIterator()
```

<a id="sym-957334"></a>

## FMeshMergeDataTracker::AddLightmapChannelRecord

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 42 · function

```
void FMeshMergeDataTracker::AddLightmapChannelRecord(int32 MeshIndex,int32 LODIndex,int32 LightmapChannelIndex)
```

AST · строки 42–45

```
44 Вызывает LightmapChannelLODs.Add(FMeshLODKey(MeshIndex, LODIndex), LightmapChannelIndex)
```

<a id="sym-957335"></a>

## FMeshMergeDataTracker::AddSection

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 47 · function

```
int32 FMeshMergeDataTracker::AddSection(const FSectionInfo & SectionInfo)
```

Возвращает результат UniqueSections.AddUnique с аргументами SectionInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UniqueSections.AddUnique(SectionInfo)
```

<a id="sym-957336"></a>

## FMeshMergeDataTracker::NumberOfUniqueSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 52 · function

```
int32 FMeshMergeDataTracker::NumberOfUniqueSections() const
```

Возвращает результат UniqueSections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UniqueSections.Num()
```

<a id="sym-957337"></a>

## FMeshMergeDataTracker::GetMaterialForSectionIndex

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 57 · function

```
UMaterialInterface * FMeshMergeDataTracker::GetMaterialForSectionIndex(int32 SectionIndex)
```

AST · строки 57–61

```
59 Вызывает checkf(UniqueSections.IsValidIndex(SectionIndex), TEXT("Invalid section index for stored data"))
60 Возвращает UniqueSections[SectionIndex].Material
```

<a id="sym-957338"></a>

## FMeshMergeDataTracker::GetSection

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 63 · function

```
const FSectionInfo & FMeshMergeDataTracker::GetSection(int32 SectionIndex) const
```

Границы Ctags · строки 63–67

```
65 Вызывает checkf(UniqueSections.IsValidIndex(SectionIndex), TEXT("Invalid section index for stored data"))
66 Возвращает UniqueSections[SectionIndex]
```

<a id="sym-957339"></a>

## FMeshMergeDataTracker::AddBakedMaterialSection

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 69 · function

```
void FMeshMergeDataTracker::AddBakedMaterialSection(const FSectionInfo & SectionInfo)
```

AST · строки 69–73

```
71 Вызывает UniqueSections.Empty(1)
72 Вызывает UniqueSections.AddUnique(SectionInfo)
```

<a id="sym-957340"></a>

## FMeshMergeDataTracker::AddMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 75 · function

```
void FMeshMergeDataTracker::AddMaterialSlotName(UMaterialInterface * MaterialInterface,FName MaterialSlotName)
```

AST · строки 75–83

```
77 Объявляет — FName *FindMaterialSlotName = MaterialInterfaceToMaterialSlotName.Find(MaterialInterface);
79 Если (FindMaterialSlotName == nullptr)
81   Вызывает MaterialInterfaceToMaterialSlotName.Add(MaterialInterface, MaterialSlotName)
```

<a id="sym-957341"></a>

## FMeshMergeDataTracker::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 85 · function

```
FName FMeshMergeDataTracker::GetMaterialSlotName(UMaterialInterface * MaterialInterface) const
```

AST · строки 85–89

```
87 Объявляет — const FName *MaterialSlotName = MaterialInterfaceToMaterialSlotName.Find(MaterialInterface);
88 Возвращает MaterialSlotName == nullptr ? NAME_None : *MaterialSlotName
```

<a id="sym-957342"></a>

## FMeshMergeDataTracker::AddLODIndex

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 91 · function

```
void FMeshMergeDataTracker::AddLODIndex(int32 LODIndex)
```

Передаёт управление LODIndices.AddUnique с аргументами LODIndex. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает LODIndices.AddUnique(LODIndex)
```

<a id="sym-957343"></a>

## FMeshMergeDataTracker::GetNumLODsForMergedMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 96 · function

```
int32 FMeshMergeDataTracker::GetNumLODsForMergedMesh() const
```

Возвращает результат LODIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает LODIndices.Num()
```

<a id="sym-957344"></a>

## FMeshMergeDataTracker::GetLODIndexIterator

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 101 · function

```
TConstLODIndexIterator FMeshMergeDataTracker::GetLODIndexIterator() const
```

Возвращает результат LODIndices.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает LODIndices.CreateConstIterator()
```

<a id="sym-957345"></a>

## FMeshMergeDataTracker::AddLightMapPixels

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 106 · function

```
void FMeshMergeDataTracker::AddLightMapPixels(int32 Dimension)
```

AST · строки 106–109

```
108 Обновляет SummedLightMapPixels операцией += с FMath::Max(Dimension, 0)
```

<a id="sym-957346"></a>

## FMeshMergeDataTracker::GetLightMapDimension

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 111 · function

```
int32 FMeshMergeDataTracker::GetLightMapDimension() const
```

AST · строки 111–114

```
113 Возвращает FMath::CeilToInt(FMath::Sqrt(static_cast<float>(SummedLightMapPixels)))
```

<a id="sym-957347"></a>

## FMeshMergeDataTracker::DoesLODContainVertexColors

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 116 · function

```
bool FMeshMergeDataTracker::DoesLODContainVertexColors(int32 LODIndex) const
```

AST · строки 116–120

```
118 Вызывает checkf(FMath::IsWithinInclusive(LODIndex, 0, MAX_STATIC_MESH_LODS - 1), TEXT("Invalid LOD index"))
119 Возвращает bWithVertexColors[LODIndex]
```

<a id="sym-957348"></a>

## FMeshMergeDataTracker::DoesAnyLODContainVertexColors

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 122 · function

```
bool FMeshMergeDataTracker::DoesAnyLODContainVertexColors() const
```

AST · строки 122–132

```
124 Цикл — for(int32 LODIndex = 0; LODIndex < MAX_STATIC_MESH_LODS; ++LODIndex)
126   Если (bWithVertexColors[LODIndex])
128     Возвращает true
131 Возвращает false
```

<a id="sym-957349"></a>

## FMeshMergeDataTracker::DoesUVChannelContainData

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 134 · function

```
bool FMeshMergeDataTracker::DoesUVChannelContainData(int32 UVChannel,int32 LODIndex) const
```

AST · строки 134–139

```
136 Вызывает checkf(FMath::IsWithinInclusive(LODIndex, 0, MAX_STATIC_MESH_LODS - 1), TEXT("Invalid LOD index"))
137 Вызывает checkf(FMath::IsWithinInclusive(UVChannel, 0, MAX_MESH_TEXTURE_COORDS_MD - 1), TEXT("Invalid UV channel index"))
138 Возвращает bOcuppiedUVChannels[LODIndex][UVChannel]
```

<a id="sym-957350"></a>

## FMeshMergeDataTracker::DoesUVChannelContainData

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 141 · function

```
bool FMeshMergeDataTracker::DoesUVChannelContainData(int32 UVChannel) const
```

AST · строки 141–152

```
143 Вызывает checkf(FMath::IsWithinInclusive(UVChannel, 0, MAX_MESH_TEXTURE_COORDS_MD - 1), TEXT("Invalid UV channel index"))
144 Цикл — for(int32 LODIndex = 0; LODIndex < MAX_STATIC_MESH_LODS; LODIndex++)
146   Если (bOcuppiedUVChannels[LODIndex][UVChannel])
148     Возвращает true
151 Возвращает false
```

<a id="sym-957351"></a>

## FMeshMergeDataTracker::DoesMeshLODRequireUniqueUVs

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 154 · function

```
bool FMeshMergeDataTracker::DoesMeshLODRequireUniqueUVs(FMeshLODKey Key)
```

Возвращает результат RequiresUniqueUVs.Contains с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–158

```
157 Возвращает RequiresUniqueUVs.Contains(Key)
```

<a id="sym-957352"></a>

## FMeshMergeDataTracker::GetAvailableLightMapUVChannel

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 160 · function

```
int32 FMeshMergeDataTracker::GetAvailableLightMapUVChannel() const
```

AST · строки 160–163

```
162 Возвращает AvailableLightMapUVChannel
```

<a id="sym-957353"></a>

## FMeshMergeDataTracker::AddComponentToWedgeMapping

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 165 · function

```
void FMeshMergeDataTracker::AddComponentToWedgeMapping(int32 MeshIndex,int32 LODIndex,uint32 WedgeIndex)
```

AST · строки 165–168

```
167 Вызывает ComponentToWedgeOffsets.Add(FMeshLODKey(MeshIndex, LODIndex), WedgeIndex)
```

<a id="sym-957354"></a>

## FMeshMergeDataTracker::GetComponentToWedgeMappng

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 170 · function

```
uint32 FMeshMergeDataTracker::GetComponentToWedgeMappng(int32 MeshIndex,int32 LODIndex) const
```

AST · строки 170–174

```
172 Объявляет — const uint32* MappingPtr = ComponentToWedgeOffsets.Find(FMeshLODKey(MeshIndex, LODIndex));
173 Возвращает MappingPtr ? *MappingPtr : INDEX_NONE
```

<a id="sym-957355"></a>

## FMeshMergeDataTracker::GetRawMeshPtr

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 176 · function

```
FMeshDescription * FMeshMergeDataTracker::GetRawMeshPtr(int32 MeshIndex,int32 LODIndex)
```

AST · строки 176–179

```
178 Возвращает RawMeshLODs.Find(FMeshLODKey(MeshIndex, LODIndex))
```

<a id="sym-957356"></a>

## FMeshMergeDataTracker::GetRawMeshPtr

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 181 · function

```
FMeshDescription * FMeshMergeDataTracker::GetRawMeshPtr(FMeshLODKey Key)
```

Возвращает результат RawMeshLODs.Find с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает RawMeshLODs.Find(Key)
```

<a id="sym-957357"></a>

## FMeshMergeDataTracker::FindRawMeshAndLODIndex

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 186 · function

```
FMeshDescription * FMeshMergeDataTracker::FindRawMeshAndLODIndex(int32 MeshIndex,int32 & OutLODIndex)
```

AST · строки 186–201

```
188 Объявляет — FMeshDescription* FoundMeshPtr = nullptr;
189 Записывает в OutLODIndex значение INDEX_NONE
190 Перебор — for (TPair<FMeshLODKey, FMeshDescription>& Pair : RawMeshLODs)
192   Если (Pair.Key.GetMeshIndex() == MeshIndex)
194     Записывает в FoundMeshPtr значение &Pair.Value
195     Записывает в OutLODIndex значение Pair.Key.GetLODIndex()
196     Выходит из ближайшего цикла или switch — break;
200 Возвращает FoundMeshPtr
```

<a id="sym-957358"></a>

## FMeshMergeDataTracker::TryFindRawMeshForLOD

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 203 · function

```
FMeshDescription * FMeshMergeDataTracker::TryFindRawMeshForLOD(int32 MeshIndex,int32 & InOutDesiredLODIndex)
```

AST · строки 203–223

```
205 Объявляет — FMeshDescription* FoundMeshPtr = RawMeshLODs.Find(FMeshLODKey(MeshIndex, InOutDesiredLODIndex));
206 Объявляет — int32 SearchIndex = InOutDesiredLODIndex - 1;
207 Цикл с условием — while (FoundMeshPtr == nullptr && SearchIndex >= 0)
209   Перебор — for (TPair<FMeshLODKey, FMeshDescription>& Pair : RawMeshLODs)
211     Если (Pair.Key.GetMeshIndex() == MeshIndex && Pair.Key.GetLODIndex() == SearchIndex)
213       Записывает в FoundMeshPtr значение &Pair.Value
214       Записывает в InOutDesiredLODIndex значение SearchIndex
215       Выходит из ближайшего цикла или switch — break;
219   Операция — --SearchIndex
222 Возвращает FoundMeshPtr
```

<a id="sym-957359"></a>

## FMeshMergeDataTracker::AddSectionRemapping

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 225 · function

```
void FMeshMergeDataTracker::AddSectionRemapping(int32 MeshIndex,int32 LODIndex,int32 OriginalIndex,int32 UniqueIndex)
```

AST · строки 225–229

```
227 Вызывает UniqueSectionIndexPerLOD.Add(FMeshLODKey(MeshIndex, LODIndex), SectionRemapPair(OriginalIndex, UniqueIndex))
228 Вызывает UniqueSectionToMeshLOD.Add(UniqueIndex, FMeshLODKey(MeshIndex, LODIndex))
```

<a id="sym-957360"></a>

## FMeshMergeDataTracker::GetMeshLODsMappedToUniqueSection

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 231 · function

```
void FMeshMergeDataTracker::GetMeshLODsMappedToUniqueSection(int32 UniqueIndex,TArray<FMeshLODKey> & InOutMeshLODs)
```

Передаёт управление UniqueSectionToMeshLOD.MultiFind с аргументами UniqueIndex, InOutMeshLODs. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает UniqueSectionToMeshLOD.MultiFind(UniqueIndex, InOutMeshLODs)
```

<a id="sym-957361"></a>

## FMeshMergeDataTracker::GetMappingsForMeshLOD

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 236 · function

```
void FMeshMergeDataTracker::GetMappingsForMeshLOD(FMeshLODKey Key,TArray<SectionRemapPair> & InOutMappings)
```

Передаёт управление UniqueSectionIndexPerLOD.MultiFind с аргументами Key, InOutMappings. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает UniqueSectionIndexPerLOD.MultiFind(Key, InOutMappings)
```

<a id="sym-957362"></a>

## FMeshMergeDataTracker::ProcessRawMeshes

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 241 · function

```
void FMeshMergeDataTracker::ProcessRawMeshes()
```

AST · строки 241–308

```
243 Объявляет — bool bPotentialLightmapUVChannels[MAX_MESH_TEXTURE_COORDS_MD];
244 Вызывает FMemory::Memset(bPotentialLightmapUVChannels, 1)
245 Объявляет — bool bPotentialLODLightmapUVChannels[MAX_STATIC_MESH_LODS][MAX_MESH_TEXTURE_COORDS_MD];
246 Вызывает FMemory::Memset(bPotentialLODLightmapUVChannels, 1)
249 Перебор — for (TPair<FMeshLODKey, FMeshDescription>& MeshPair : RawMeshLODs)
251   Объявляет — FMeshLODKey& Key = MeshPair.Key;
252   Объявляет — const int32 LODIndex = Key.GetLODIndex();
253   Объявляет — const FMeshDescription& RawMesh = MeshPair.Value;
255   Объявляет — FStaticMeshConstAttributes Attributes(RawMesh);
256   Объявляет — TVertexInstanceAttributesConstRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
257   Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
260   Если (VertexInstanceColors.GetNumElements() > 0)
262     Вызывает Key.SetVertexColorHash(RawMesh.VertexInstanceAttributes().GetHash(MeshAttribute::VertexInstance::Color))
265   Объявляет — const int32 LightmapChannelIdx = LightmapChannelLODs.FindRef(Key);
266   Объявляет — bool bNeedsVertexData = false;
268   Если (VertexInstanceUVs.GetNumElements() > 0)
270     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FMath::Min(VertexInstanceUVs.GetNumChannels(), (int32)MAX_MESH_TEXTURE_COORDS_MD); ++ChannelIndex)
272       Записывает в bOcuppiedUVChannels[LODIndex][ChannelIndex] значение true
273       Записывает в bPotentialLODLightmapUVChannels[LODIndex][ChannelIndex] значение (ChannelIndex == LightmapChannelIdx)
275       Объявляет — const bool bWrappingUVs = FMeshMergeHelpers::CheckWrappingUVs(RawMesh, ChannelIndex);
276       Если (bWrappingUVs)
278         Записывает в bNeedsVertexData значение true
284   Цикл — for (int32 ChannelIdx = 1; ChannelIdx < MAX_MESH_TEXTURE_COORDS_MD; ++ChannelIdx)
286     Обновляет bPotentialLightmapUVChannels[ChannelIdx] операцией &= с bPotentialLODLightmapUVChannels[LODIndex][ChannelIdx]
289   Если (bNeedsVertexData)
291     Вызывает RequiresUniqueUVs.Add(Key)
294   Обновляет bWithVertexColors[LODIndex] операцией |= с VertexInstanceColors.GetNumElements() != 0
299 Записывает в AvailableLightMapUVChannel значение INDEX_NONE
300 Цикл — for (int32 ChannelIdx = 1; ChannelIdx < MAX_MESH_TEXTURE_COORDS_MD; ++ChannelIdx)
302   Если (bPotentialLightmapUVChannels[ChannelIdx])
304     Записывает в AvailableLightMapUVChannel значение ChannelIdx
305     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-957363"></a>

## FMeshMergeDataTracker::GetTextureSizeFromTargetTexelDensity

Source/Developer/MeshMergeUtilities/Private/MeshMergeDataTracker.cpp, строка 310 · function

```
double FMeshMergeDataTracker::GetTextureSizeFromTargetTexelDensity(float InTargetTexelDensity) const
```

AST · строки 310–332

```
312 Объявляет — double Mesh3DArea = 0;
313 Объявляет — const double MeshUVArea = 1.0;
315 Перебор — for (const TPair<FMeshLODKey, FMeshDescription>& MeshPair : RawMeshLODs)
317   Объявляет — const FMeshDescription& MeshDescription = MeshPair.Value;
319   Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
320   Объявляет — TVertexAttributesConstRef<FVector3f> Positions = Attributes.GetVertexPositions();
321   Объявляет — TUVAttributesConstRef<FVector2f> UVs = Attributes.GetUVCoordinates(0);
323   Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
326     Объявляет — TArrayView<const FVertexID> TriVertices = MeshDescription.GetTriangleVertices(TriangleID);
327     Обновляет Mesh3DArea операцией += с UE::Geometry::VectorUtil::Area(Positions[TriVertices[0]], Positions[TriVertices[1]], Positions[TriVertices[2]])
331 Возвращает FMaterialUtilities::GetTextureSizeFromTargetTexelDensity(Mesh3DArea, MeshUVArea, InTargetTexelDensity)
```

<a id="sym-957364"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 61 · function

```
void FMeshMergeHelpers::ExtractSections(const UStaticMeshComponent * Component,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

AST · строки 61–111

```
63 Объявляет — static UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
65 Объявляет — const UStaticMesh* StaticMesh = Component->GetStaticMesh();
67 Объявляет — TArray<FName> MaterialSlotNames;
68 Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
70   Ветка препроцессора — #if WITH_EDITOR
71     Вызывает MaterialSlotNames.Add(StaticMaterial.ImportedMaterialSlotName)
72     Ветка препроцессора — #else
73       Вызывает MaterialSlotNames.Add(StaticMaterial.MaterialSlotName)
77 Перебор — for (const FStaticMeshSection& MeshSection : StaticMesh->GetRenderData()->LODResources[LODIndex].Sections)
80   Если (MeshSection.NumTriangles == 0)
82     Переходит к следующей итерации — continue;
86   Объявляет — UMaterialInterface* StoredMaterial = Component->GetMaterial(MeshSection.MaterialIndex);
89   Записывает в StoredMaterial значение (StoredMaterial != nullptr) && StoredMaterial->GetMaterialResource(GMaxRHIShaderPlatform) ? StoredMaterial : DefaultMaterial
92   Объявляет — FSectionInfo SectionInfo;
93   Записывает в SectionInfo.Material значение StoredMaterial
94   Записывает в SectionInfo.MaterialIndex значение MeshSection.MaterialIndex
95   Записывает в SectionInfo.MaterialSlotName значение MaterialSlotNames.IsValidIndex(MeshSection.MaterialIndex) ? MaterialSlotNames[MeshSection.MaterialIndex] : NAME_None
96   Записывает в SectionInfo.StartIndex значение MeshSection.FirstIndex / 3
97   Записывает в SectionInfo.EndIndex значение SectionInfo.StartIndex + MeshSection.NumTriangles
99   Если (MeshSection.bEnableCollision)
101     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FStaticMeshSection, bEnableCollision))
104   Если (MeshSection.bCastShadow && Component->CastShadow)
106     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FStaticMeshSection, bCastShadow))
109   Вызывает OutSections.Add(SectionInfo)
```

<a id="sym-957365"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 113 · function

```
void FMeshMergeHelpers::ExtractSections(const USkeletalMeshComponent * Component,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

AST · строки 113–160

```
115 Объявляет — static UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
116 Объявляет — FSkeletalMeshModel* Resource = Component->GetSkeletalMeshAsset()->GetImportedModel();
118 Вызывает checkf(Resource->LODModels.IsValidIndex(LODIndex), TEXT("Invalid LOD Index"))
120 Объявляет — TArray<FName> MaterialSlotNames = Component->GetMaterialSlotNames();
122 Объявляет — const FSkeletalMeshLODInfo* LODInfoPtr = Component->GetSkeletalMeshAsset()->GetLODInfo(LODIndex);
123 Вызывает check(LODInfoPtr)
124 Объявляет — const FSkeletalMeshLODModel& Model = Resource->LODModels[LODIndex];
125 Цикл — for (int32 SectionIndex = 0; SectionIndex < Model.Sections.Num(); ++SectionIndex)
127   Объявляет — const FSkelMeshSection& MeshSection = Model.Sections[SectionIndex];
129   Объявляет — int32 MaterialIndex = MeshSection.MaterialIndex;
130   Если (LODInfoPtr->LODMaterialMap.IsValidIndex(SectionIndex) && LODInfoPtr->LODMaterialMap[SectionIndex] != INDEX_NONE)
132     Записывает в MaterialIndex значение LODInfoPtr->LODMaterialMap[SectionIndex]
135   Объявляет — UMaterialInterface* StoredMaterial = Component->GetMaterial(MaterialIndex);
137   Записывает в StoredMaterial значение (StoredMaterial != nullptr) && StoredMaterial->GetMaterialResource(GMaxRHIShaderPlatform) ? StoredMaterial : DefaultMaterial
139   Объявляет — FSectionInfo SectionInfo;
140   Записывает в SectionInfo.Material значение StoredMaterial
141   Записывает в SectionInfo.MaterialSlotName значение MaterialSlotNames.IsValidIndex(MaterialIndex) ? MaterialSlotNames[MaterialIndex] : NAME_None
143   Если (MeshSection.bCastShadow && Component->CastShadow)
145     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FSkelMeshSection, bCastShadow))
148   Если (MeshSection.bVisibleInRayTracing)
150     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FSkelMeshSection, bVisibleInRayTracing))
153   Если (MeshSection.bRecomputeTangent)
155     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FSkelMeshSection, bRecomputeTangent))
158   Вызывает OutSections.Add(SectionInfo)
```

<a id="sym-957366"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 162 · function

```
void FMeshMergeHelpers::ExtractSections(const UStaticMesh * StaticMesh,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

AST · строки 162–197

```
164 Объявляет — static UMaterialInterface* DefaultMaterial = UMaterial::GetDefaultMaterial(MD_Surface);
166 Перебор — for (const FStaticMeshSection& MeshSection : StaticMesh->GetRenderData()->LODResources[LODIndex].Sections)
169   Объявляет — UMaterialInterface* StoredMaterial = StaticMesh->GetMaterial(MeshSection.MaterialIndex);
172   Записывает в StoredMaterial значение (StoredMaterial != nullptr) && StoredMaterial->GetMaterialResource(GMaxRHIShaderPlatform) ? StoredMaterial : DefaultMaterial
175   Объявляет — FSectionInfo SectionInfo;
176   Записывает в SectionInfo.Material значение StoredMaterial
177   Записывает в SectionInfo.MaterialIndex значение MeshSection.MaterialIndex
178   Ветка препроцессора — #if WITH_EDITOR
179     Записывает в SectionInfo.MaterialSlotName значение StaticMesh->GetStaticMaterials().IsValidIndex(MeshSection.MaterialIndex) ? StaticMesh->GetStaticMaterials()[MeshSection.MaterialIndex].ImportedMaterialSlotName : NAME_None
180     Ветка препроцессора — #else
181       Записывает в SectionInfo.MaterialSlotName значение StaticMesh->GetStaticMaterials().IsValidIndex(MeshSection.MaterialIndex) ? StaticMesh->GetStaticMaterials()[MeshSection.MaterialIndex].MaterialSlotName : NAME_None
185   Если (MeshSection.bEnableCollision)
187     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FStaticMeshSection, bEnableCollision))
190   Если (MeshSection.bCastShadow)
192     Вызывает SectionInfo.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FStaticMeshSection, bCastShadow))
195   Вызывает OutSections.Add(SectionInfo)
```

<a id="sym-957367"></a>

## FMeshMergeHelpers::ExpandInstances

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 199 · function

```
void FMeshMergeHelpers::ExpandInstances(const UInstancedStaticMeshComponent * InInstancedStaticMeshComponent,FMeshDescription & InOutMeshDescription)
```

AST с фрагментами · строки 199–232

```
201 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeHelpers::ExpandInstances)
203 Объявляет — FMeshDescription CombinedMeshDescription;
204 Вызывает FStaticMeshAttributes(CombinedMeshDescription).Register()
206 Объявляет — FMatrix ComponentToWorld = InInstancedStaticMeshComponent->GetComponentTransform().ToMatrixWithScale();
207 Объявляет — FMatrix WorldToComponent = ComponentToWorld.Inverse();
210 Объявляет — int32 NumInstances = InInstancedStaticMeshComponent->GetInstanceCount();
212 Вызывает CombinedMeshDescription.ReserveNewVertices(InOutMeshDescription.Vertices().Num() * NumInstances)
213 Вызывает CombinedMeshDescription.ReserveNewVertexInstances(InOutMeshDescription.VertexInstances().Num() * NumInstances)
214 Вызывает CombinedMeshDescription.ReserveNewEdges(InOutMeshDescription.Edges().Num() * NumInstances)
215 Вызывает CombinedMeshDescription.ReserveNewTriangles(InOutMeshDescription.Triangles().Num() * NumInstances)
217 Объявляет — FStaticMeshOperations::FAppendSettings AppendSettings;
218 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < FStaticMeshOperations::FAppendSettings::MAX_NUM_UV_CHANNELS; ++ChannelIdx)
220   Записывает в AppendSettings.bMergeUVChannels[ChannelIdx] значение true
223 Объявляет — FMeshDescription InstanceMeshDescription;
224 Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : InInstancedStaticMeshComponent->PerInstanceSMData)
226   Записывает в InstanceMeshDescription значение InOutMeshDescription
227   Вызывает FStaticMeshOperations::ApplyTransform(InstanceMeshDescription, WorldToComponent * InstanceData.Transform * ComponentToWorld)
228   Вызывает FStaticMeshOperations::AppendMeshDescription(InstanceMeshDescription, CombinedMeshDescription, AppendSettings)
231 Записывает в InOutMeshDescription значение CombinedMeshDescription
```

<a id="sym-957368"></a>

## RetrieveMeshInternal

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 235 · function

```
void RetrieveMeshInternal(const UStaticMesh * StaticMesh,const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,FMeshDescription & OutMeshDescription,bool bPropagateVertexColours,bool bApplyComponentTransform)
```

AST с фрагментами · строки 235–302

```
237 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeHelpers::RetrieveMeshInternal)
239 Вызывает check(StaticMesh)
242 Вызывает StaticMesh->ExportStaticMeshLOD(StaticMesh->GetRenderData()->LODResources[LODIndex], OutMeshDescription)
245 Если (OutMeshDescription.VertexInstances().Num() <= 0)
247   Завершает вызов без значения
251 Если (StaticMeshComponent)
254   Объявляет — const bool bIsSplineMeshComponent = StaticMeshComponent->IsA<USplineMeshComponent>();
255   Если (bIsSplineMeshComponent)
257     Объявляет — const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(StaticMeshComponent);
259     Вызывает SplineMeshComponent->PropagateSplineDeformationToMesh(OutMeshDescription)
263   Если (bPropagateVertexColours)
265     Вызывает FMeshMergeHelpers::PropagatePaintedColorsToMesh(StaticMeshComponent, LODIndex, OutMeshDescription)
269   Если (bApplyComponentTransform)
271     Вызывает FStaticMeshOperations::ApplyTransform(OutMeshDescription, StaticMeshComponent->GetComponentTransform())
275 Объявляет — FMeshBuildSettings BuildSettings;
278 Объявляет — const bool bHasSourceModels = StaticMesh->IsSourceModelValid(0);
279 Если (bHasSourceModels)
282   Объявляет — const bool bImportedMesh = bHasSourceModels ? false : StaticMesh->IsMeshDescriptionValid(LODIndex);
285   Записывает в BuildSettings значение bImportedMesh ? StaticMesh->GetSourceModel(LODIndex).BuildSettings : StaticMesh->GetSourceModel(0).BuildSettings
289 Объявляет — EComputeNTBsFlags ComputeNTBsOptions = EComputeNTBsFlags::BlendOverlappingNormals;
290 Если (BuildSettings.bRemoveDegenerates)
293   Обновляет ComputeNTBsOptions операцией |= с EComputeNTBsFlags::IgnoreDegenerateTriangles
295 Если (BuildSettings.bUseMikkTSpace)
297   Обновляет ComputeNTBsOptions операцией |= с EComputeNTBsFlags::UseMikkTSpace
300 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(OutMeshDescription, 0.0f)
301 Вызывает FStaticMeshOperations::RecomputeNormalsAndTangentsIfNeeded(OutMeshDescription, ComputeNTBsOptions)
```

<a id="sym-957369"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 304 · function

```
void FMeshMergeHelpers::RetrieveMesh(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,FMeshDescription & OutMeshDescription,bool bPropagateVertexColours,bool bApplyComponentTransform)
```

AST · строки 304–307

```
306 Вызывает RetrieveMeshInternal(StaticMeshComponent->GetStaticMesh(), StaticMeshComponent, LODIndex, OutMeshDescription, bPropagateVertexColours, bApplyComponentTransform)
```

<a id="sym-957370"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 309 · function

```
void FMeshMergeHelpers::RetrieveMesh(const UStaticMesh * StaticMesh,int32 LODIndex,FMeshDescription & OutMeshDescription)
```

Передаёт управление RetrieveMeshInternal с аргументами StaticMesh, nullptr, LODIndex, OutMeshDescription, /*bPropagateVertexColours*/false, /*bApplyComponentTransform*/false. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает RetrieveMeshInternal(StaticMesh, nullptr, LODIndex, OutMeshDescription, /*bPropagateVertexColours*/false, /*bApplyComponentTransform*/false)
```

<a id="sym-957371"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 314 · function

```
void FMeshMergeHelpers::RetrieveMesh(const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex,FMeshDescription & OutMeshDescription,bool bPropagateVertexColours,bool bApplyComponentTransform)
```

AST · строки 314–433

```
316 Объявляет — FSkeletalMeshModel* Resource = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetImportedModel();
317 Если (Resource->LODModels.IsValidIndex(LODIndex))
319   Объявляет — FSkeletalMeshLODInfo& SrcLODInfo = *(SkeletalMeshComponent->GetSkeletalMeshAsset()->GetLODInfo(LODIndex));
322   Объявляет — TArray<FFinalSkinVertex> FinalVertices;
325   Вызывает SkeletalMeshComponent->GetCPUSkinnedVertices(FinalVertices, LODIndex)
327   Объявляет — FSkeletalMeshLODModel& LODModel = Resource->LODModels[LODIndex];
329   Объявляет — const int32 NumSections = LODModel.Sections.Num();
332   Вызывает OutMeshDescription.Empty()
334   Объявляет — FStaticMeshAttributes Attributes(OutMeshDescription);
335   Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
336   Объявляет — TEdgeAttributesRef<bool> EdgeHardnesses = Attributes.GetEdgeHardnesses();
337   Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
338   Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceNormals = Attributes.GetVertexInstanceNormals();
339   Объявляет — TVertexInstanceAttributesRef<FVector3f> VertexInstanceTangents = Attributes.GetVertexInstanceTangents();
340   Объявляет — TVertexInstanceAttributesRef<float> VertexInstanceBinormalSigns = Attributes.GetVertexInstanceBinormalSigns();
341   Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = Attributes.GetVertexInstanceColors();
342   Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
344   Объявляет — int32 TotalTriangles = 0;
345   Объявляет — int32 TotalCorners = 0;
346   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
348     Объявляет — const FSkelMeshSection& SkelMeshSection = LODModel.Sections[SectionIndex];
349     Обновляет TotalTriangles операцией += с SkelMeshSection.NumTriangles
351   Записывает в TotalCorners значение TotalTriangles * 3
352   Вызывает OutMeshDescription.ReserveNewVertices(FinalVertices.Num())
353   Вызывает OutMeshDescription.ReserveNewPolygons(TotalTriangles)
354   Вызывает OutMeshDescription.ReserveNewVertexInstances(TotalCorners)
355   Вызывает OutMeshDescription.ReserveNewEdges(TotalCorners)
358   Цикл — for (int32 VertIndex = 0; VertIndex < FinalVertices.Num(); ++VertIndex)
360     Объявляет — const FVertexID VertexID = OutMeshDescription.CreateVertex();
361     Записывает в VertexPositions[VertexID] значение FinalVertices[VertIndex].Position
364   Вызывает VertexInstanceUVs.SetNumChannels(MAX_TEXCOORDS)
367   Цикл — for (int32 SectionIndex = 0; SectionIndex < NumSections; SectionIndex++)
369     Объявляет — const FSkelMeshSection& SkelMeshSection = LODModel.Sections[SectionIndex];
370     Объявляет — const int32 NumWedges = SkelMeshSection.NumTriangles * 3;
373     Объявляет — int32 MaterialIndex = SkelMeshSection.MaterialIndex;
375     Если (SrcLODInfo.LODMaterialMap.IsValidIndex(SectionIndex) && SrcLODInfo.LODMaterialMap[SectionIndex] != INDEX_NONE)
377       Записывает в MaterialIndex значение FMath::Clamp<int32>(SrcLODInfo.LODMaterialMap[SectionIndex], 0, SkeletalMeshComponent->GetSkeletalMeshAsset()->GetMaterials().Num() - 1)
380     Объявляет — FName ImportedMaterialSlotName = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetMaterials()[MaterialIndex].ImportedMaterialSlotName;
381     Объявляет — const FPolygonGroupID SectionPolygonGroupID(SectionIndex);
382     Если (!OutMeshDescription.IsPolygonGroupValid(SectionPolygonGroupID))
384       Вызывает OutMeshDescription.CreatePolygonGroupWithID(SectionPolygonGroupID)
385       Записывает в PolygonGroupImportedMaterialSlotNames[SectionPolygonGroupID] значение ImportedMaterialSlotName
387     Объявляет — int32 WedgeIndex = 0;
388     Цикл — for (uint32 SectionTriangleIndex = 0; SectionTriangleIndex < SkelMeshSection.NumTriangles; ++SectionTriangleIndex)
390       Объявляет — FVertexID VertexIndexes[3];
391       Объявляет — TArray<FVertexInstanceID> VertexInstanceIDs;
392       Вызывает VertexInstanceIDs.SetNum(3)
393       Цикл — for (int32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex, ++WedgeIndex)
395         Объявляет — const int32 VertexIndexForWedge = LODModel.IndexBuffer[SkelMeshSection.BaseIndex + WedgeIndex];
396         Записывает в VertexIndexes[CornerIndex] значение FVertexID(VertexIndexForWedge)
397         Объявляет — FVertexInstanceID VertexInstanceID = OutMeshDescription.CreateVertexInstance(VertexIndexes[CornerIndex]);
398         Записывает в VertexInstanceIDs[CornerIndex] значение VertexInstanceID
400         Объявляет — const FSoftSkinVertex& SoftVertex = SkelMeshSection.SoftVertices[VertexIndexForWedge - SkelMeshSection.BaseVertexIndex];
401         Объявляет — const FFinalSkinVertex& SkinnedVertex = FinalVertices[VertexIndexForWedge];
404         Объявляет — const FVector TangentX = SkinnedVertex.TangentX.ToFVector();
405         Объявляет — const FVector TangentZ = SkinnedVertex.TangentZ.ToFVector();
407         Объявляет — const float TangentYSign = SkinnedVertex.TangentZ.ToFVector4f().W;
409         Записывает в VertexInstanceTangents[VertexInstanceID] значение (FVector3f)TangentX
410         Записывает в VertexInstanceBinormalSigns[VertexInstanceID] значение TangentYSign
411         Записывает в VertexInstanceNormals[VertexInstanceID] значение (FVector3f)TangentZ
413         Цикл — for (uint32 TexCoordIndex = 0; TexCoordIndex < MAX_TEXCOORDS; TexCoordIndex++)
416           Вызывает VertexInstanceUVs.Set(VertexInstanceID, TexCoordIndex, SoftVertex.UVs[TexCoordIndex])
420         Записывает в VertexInstanceColors[VertexInstanceID] значение bPropagateVertexColours ? FVector4f(FLinearColor(SoftVertex.Color)) : FVector4f(1.0f, 1.0f, 1.0f)
423       Объявляет — const FPolygonID NewPolygonID = OutMeshDescription.CreatePolygon(SectionPolygonGroupID, VertexInstanceIDs);
428   Если (bApplyComponentTransform)
430     Вызывает FStaticMeshOperations::ApplyTransform(OutMeshDescription, SkeletalMeshComponent->GetComponentTransform())
```

<a id="sym-957372"></a>

## FMeshMergeHelpers::CheckWrappingUVs

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 436 · function

```
bool FMeshMergeHelpers::CheckWrappingUVs(const TArray<FVector2D> & UVs)
```

AST · строки 436–452

```
438 Объявляет — bool bResult = false;
440 Объявляет — FVector2D Min(FLT_MAX, FLT_MAX);
441 Объявляет — FVector2D Max(-FLT_MAX, -FLT_MAX);
442 Перебор — for (const FVector2D& Coordinate : UVs)
444   Если ((Coordinate.X < 0.0f || Coordinate.Y < 0.0f) || (Coordinate.X > (1.0f + KINDA_SMALL_NUMBER) || Coordinate.Y > (1.0f + KINDA_SMALL_NUMBER)))
446     Записывает в bResult значение true
447     Выходит из ближайшего цикла или switch — break;
451 Возвращает bResult
```

<a id="sym-957373"></a>

## FMeshMergeHelpers::CheckWrappingUVs

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 454 · function

```
bool FMeshMergeHelpers::CheckWrappingUVs(const FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

AST · строки 454–476

```
456 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(MeshDescription).GetVertexInstanceUVs();
457 Объявляет — bool bResult = false;
460 Если (UVChannelIndex < 0 || UVChannelIndex >= VertexInstanceUVs.GetNumChannels())
462   Возвращает bResult
465 Перебор — for (const FVertexInstanceID VertexInstanceID : MeshDescription.VertexInstances().GetElementIDs())
467   Объявляет — const FVector2D& Coordinate = FVector2D(VertexInstanceUVs.Get(VertexInstanceID, UVChannelIndex));
468   Если ((Coordinate.X < 0.0f || Coordinate.Y < 0.0f) || (Coordinate.X > (1.0f + KINDA_SMALL_NUMBER) || Coordinate.Y > (1.0f + KINDA_SMALL_NUMBER)))
470     Записывает в bResult значение true
471     Выходит из ближайшего цикла или switch — break;
475 Возвращает bResult
```

<a id="sym-957374"></a>

## FMeshMergeHelpers::CullTrianglesFromVolumesAndUnderLandscapes

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 478 · function

```
void FMeshMergeHelpers::CullTrianglesFromVolumesAndUnderLandscapes(const UWorld * World,const FBoxSphereBounds & Bounds,FMeshDescription & InOutMeshDescription)
```

AST · строки 478–619

```
480 Объявляет — TArray<ALandscapeProxy*> Landscapes;
481 Объявляет — TArray<AMeshMergeCullingVolume*> CullVolumes;
483 Объявляет — FBox BoxBounds = Bounds.GetBox();
485 Перебор — for (ULevel* Level : World->GetLevels())
487   Перебор — for (AActor* Actor : Level->Actors)
489     Объявляет — ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Actor);
490     Если (LandscapeProxy && LandscapeProxy->bUseLandscapeForCullingInvisibleHLODVertices)
492       Объявляет — FVector Origin, Extent;
493       Вызывает LandscapeProxy->GetActorBounds(false, Origin, Extent)
494       Объявляет — FBox LandscapeBox(Origin - Extent, Origin + Extent);
497       Если (LandscapeBox.IntersectXY(BoxBounds))
499         Вызывает Landscapes.Add(LandscapeProxy)
504     Объявляет — AMeshMergeCullingVolume* Volume = Cast<AMeshMergeCullingVolume>(Actor);
505     Если (Volume)
508       Объявляет — const bool bIntersecting = Volume->EncompassesPoint(Bounds.Origin, Bounds.SphereRadius, nullptr);
509       Если (bIntersecting)
511         Вызывает CullVolumes.Add(Volume)
517 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = InOutMeshDescription.GetVertexPositions();
519 Объявляет — TMap<FVertexID, bool> VertexVisible;
520 Вызывает VertexVisible.Reserve(InOutMeshDescription.Vertices().Num())
521 Объявляет — int32 Index = 0;
522 Перебор — for(const FVertexID VertexID : InOutMeshDescription.Vertices().GetElementIDs())
524   Объявляет — const FVector3f& Position = VertexPositions[VertexID];
526   Вызывает VertexVisible.Add(VertexID, true)
529   Если (Landscapes.Num() > 0)
531     Объявляет — bool bVertexWithinLandscapeBounds = false;
533     Перебор — for (ALandscapeProxy* Proxy : Landscapes)
535       Объявляет — FVector Origin, Extent;
536       Вызывает Proxy->GetActorBounds(false, Origin, Extent)
537       Объявляет — FBox LandscapeBox(Origin - Extent, Origin + Extent);
538       Обновляет bVertexWithinLandscapeBounds операцией |= с LandscapeBox.IsInsideXY((FVector)Position)
541     Если (bVertexWithinLandscapeBounds)
543       Объявляет — const FVector Start = (FVector)Position;
544       Объявляет — FVector End = (FVector)Position - (WORLD_MAX * FVector::UpVector);
545       Объявляет — FVector OutHit;
546       Объявляет — const bool IsAboveLandscape = IsLandscapeHit(Start, End, World, Landscapes, OutHit);
548       Записывает в End значение (FVector)Position + (WORLD_MAX * FVector::UpVector)
549       Объявляет — const bool IsUnderneathLandscape = IsLandscapeHit(Start, End, World, Landscapes, OutHit);
552       Записывает в VertexVisible[VertexID] значение (IsAboveLandscape && !IsUnderneathLandscape)
557   Перебор — for (AMeshMergeCullingVolume* Volume : CullVolumes)
559     Объявляет — const bool bVertexIsInsideVolume = Volume->EncompassesPoint((FVector)Position, 0.0f, nullptr);
560     Если (bVertexIsInsideVolume)
563       Записывает в VertexVisible[VertexID] значение false
567   Операция — Index++
572 Объявляет — TArray<FTriangleID> TriangleToRemove;
573 Перебор — for(const FTriangleID TriangleID : InOutMeshDescription.Triangles().GetElementIDs())
575   Объявляет — bool AboveLandscape = false;
576   Цикл — for (int32 Corner = 0; Corner < 3; ++Corner)
578     Обновляет AboveLandscape операцией |= с VertexVisible[InOutMeshDescription.GetVertexInstanceVertex(InOutMeshDescription.GetTriangleVertexInstance(TriangleID, Corner))]
581   Если (!AboveLandscape)
583     Вызывает TriangleToRemove.Add(TriangleID)
589 Объявляет — TArray<FEdgeID> OrphanedEdges;
590 Объявляет — TArray<FVertexInstanceID> OrphanedVertexInstances;
591 Объявляет — TArray<FPolygonGroupID> OrphanedPolygonGroups;
592 Объявляет — TArray<FVertexID> OrphanedVertices;
593 Перебор — for (FTriangleID TriangleID : TriangleToRemove)
595   Вызывает InOutMeshDescription.DeleteTriangle(TriangleID, &OrphanedEdges, &OrphanedVertexInstances, &OrphanedPolygonGroups)
602 Перебор — for (FVertexInstanceID VertexInstanceID : OrphanedVertexInstances)
604   Вызывает InOutMeshDescription.DeleteVertexInstance(VertexInstanceID, &OrphanedVertices)
606 Перебор — for (FEdgeID EdgeID : OrphanedEdges)
608   Вызывает InOutMeshDescription.DeleteEdge(EdgeID, &OrphanedVertices)
610 Перебор — for (FVertexID VertexID : OrphanedVertices)
612   Вызывает InOutMeshDescription.DeleteVertex(VertexID)
616 Объявляет — FElementIDRemappings OutRemappings;
617 Вызывает InOutMeshDescription.Compact(OutRemappings)
```

<a id="sym-957375"></a>

## FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 621 · function

```
void FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry(USplineMeshComponent * SplineMeshComponent,FKAggregateGeom & InOutPhysicsGeometry)
```

AST · строки 621–648

```
623 Объявляет — const FVector Mask = USplineMeshComponent::GetAxisMask(SplineMeshComponent->GetForwardAxis());
625 Перебор — for (FKConvexElem& Elem : InOutPhysicsGeometry.ConvexElems)
627   Перебор — for (FVector& Position : Elem.VertexData)
629     Объявляет — const float& AxisValue = USplineMeshComponent::GetAxisValueRef(Position, SplineMeshComponent->ForwardAxis);
630     Объявляет — FTransform SliceTransform = SplineMeshComponent->CalcSliceTransform(AxisValue);
631     Записывает в Position значение SliceTransform.TransformPosition(Position * Mask)
634   Вызывает Elem.UpdateElemBox()
637 Перебор — for (FKSphereElem& Elem : InOutPhysicsGeometry.SphereElems)
639   Объявляет — const FVector WorldSpaceCenter = Elem.GetTransform().TransformPosition(Elem.Center);
640   Записывает в Elem.Center значение SplineMeshComponent->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(WorldSpaceCenter, SplineMeshComponent->ForwardAxis)).TransformPosition(Elem.Center * Mask)
643 Перебор — for (FKSphylElem& Elem : InOutPhysicsGeometry.SphylElems)
645   Объявляет — const FVector WorldSpaceCenter = Elem.GetTransform().TransformPosition(Elem.Center);
646   Записывает в Elem.Center значение SplineMeshComponent->CalcSliceTransform(USplineMeshComponent::GetAxisValueRef(WorldSpaceCenter, SplineMeshComponent->ForwardAxis)).TransformPosition(Elem.Center * Mask)
```

<a id="sym-957376"></a>

## FMeshMergeHelpers::RetrieveCullingLandscapeAndVolumes

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 650 · function

```
void FMeshMergeHelpers::RetrieveCullingLandscapeAndVolumes(UWorld * InWorld,const FBoxSphereBounds & EstimatedMeshProxyBounds,const TEnumAsByte<ELandscapeCullingPrecision::Type> PrecisionType,TArray<FMeshDescription * > & OutCullingMeshes)
```

AST · строки 650–726

```
653 Объявляет — TArray<ALandscapeProxy*> LandscapeActors;
654 Объявляет — TArray<AMeshMergeCullingVolume*> CullVolumes;
656 Объявляет — uint32 MaxLandscapeExportLOD = 0;
657 Если (InWorld->IsValidLowLevel())
659   Цикл — for (FConstLevelIterator Iterator = InWorld->GetLevelIterator(); Iterator; ++Iterator)
661     Перебор — for (AActor* Actor : (*Iterator)->Actors)
663       Если (Actor)
665         Объявляет — ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Actor);
666         Если (LandscapeProxy && LandscapeProxy->bUseLandscapeForCullingInvisibleHLODVertices)
669           Записывает в MaxLandscapeExportLOD значение FMath::Max(MaxLandscapeExportLOD, FMath::CeilLogTwo(LandscapeProxy->SubsectionSizeQuads + 1) - 1)
670           Вызывает LandscapeActors.Add(LandscapeProxy)
673         Объявляет — AMeshMergeCullingVolume* Volume = Cast<AMeshMergeCullingVolume>(Actor);
674         Если (Volume)
677           Объявляет — const bool bIntersecting = Volume->EncompassesPoint(EstimatedMeshProxyBounds.Origin, EstimatedMeshProxyBounds.SphereRadius, nullptr);
678           Если (bIntersecting)
680             Вызывает CullVolumes.Add(Volume)
689 Объявляет — const uint32 LandscapeExportLOD = ((float)MaxLandscapeExportLOD * (0.5f * (float)PrecisionType));
690 Перебор — for (ALandscapeProxy* Landscape : LandscapeActors)
693   Объявляет — FMeshDescription* MeshDescription = new FMeshDescription();
694   Вызывает FStaticMeshAttributes(*MeshDescription).Register()
695   Объявляет — ALandscapeProxy::FRawMeshExportParams ExportParams;
696   Записывает в ExportParams.ExportLOD значение LandscapeExportLOD
697   Записывает в ExportParams.ExportBounds значение EstimatedMeshProxyBounds
698   Вызывает Landscape->ExportToRawMesh(ExportParams, *MeshDescription)
699   Если (MeshDescription->Vertices().Num())
701     Вызывает OutCullingMeshes.Add(MeshDescription)
706 Перебор — for (AMeshMergeCullingVolume* Volume : CullVolumes)
709   Объявляет — FMeshDescription* VolumeMesh = new FMeshDescription();
710   Объявляет — FStaticMeshAttributes MeshAttributes(*VolumeMesh);
711   Вызывает MeshAttributes.Register()
713   Объявляет — TArray<FStaticMaterial> VolumeMaterials;
714   Вызывает GetBrushMesh(Volume, Volume->Brush, *VolumeMesh, VolumeMaterials)
717   Объявляет — FVector VolumeLocation = Volume->GetActorLocation();
718   Объявляет — TVertexAttributesRef<FVector3f> VertexPositions = MeshAttributes.GetVertexPositions();
719   Перебор — for(const FVertexID VertexID : VolumeMesh->Vertices().GetElementIDs())
721     Обновляет VertexPositions[VertexID] операцией += с (FVector3f)VolumeLocation
724   Вызывает OutCullingMeshes.Add(VolumeMesh)
```

<a id="sym-957377"></a>

## FMeshMergeHelpers::TransformPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 728 · function

```
void FMeshMergeHelpers::TransformPhysicsGeometry(const FTransform & InTransform,const bool bBakeConvexTransform,struct FKAggregateGeom & AggGeom)
```

AST · строки 728–790

```
730 Объявляет — FTransform NoScaleInTransform = InTransform;
731 Вызывает NoScaleInTransform.SetScale3D(FVector(1, 1, 1))
734 Объявляет — const FVector Scale3D = InTransform.GetScale3D();
735 Если (!Scale3D.Equals(FVector(1.f)))
737   Объявляет — const float MinPrimSize = KINDA_SMALL_NUMBER;
739   Перебор — for (FKSphereElem& Elem : AggGeom.SphereElems)
741     Записывает в Elem значение Elem.GetFinalScaled(Scale3D, FTransform::Identity)
744   Перебор — for (FKBoxElem& Elem : AggGeom.BoxElems)
746     Записывает в Elem значение Elem.GetFinalScaled(Scale3D, FTransform::Identity)
749   Перебор — for (FKSphylElem& Elem : AggGeom.SphylElems)
751     Записывает в Elem значение Elem.GetFinalScaled(Scale3D, FTransform::Identity)
756 Перебор — for (FKSphereElem& Elem : AggGeom.SphereElems)
758   Объявляет — FTransform ElemTM = Elem.GetTransform();
759   Вызывает Elem.SetTransform(ElemTM*NoScaleInTransform)
762 Перебор — for (FKBoxElem& Elem : AggGeom.BoxElems)
764   Объявляет — FTransform ElemTM = Elem.GetTransform();
765   Вызывает Elem.SetTransform(ElemTM*NoScaleInTransform)
768 Перебор — for (FKSphylElem& Elem : AggGeom.SphylElems)
770   Объявляет — FTransform ElemTM = Elem.GetTransform();
771   Вызывает Elem.SetTransform(ElemTM*NoScaleInTransform)
774 Перебор — for (FKConvexElem& Elem : AggGeom.ConvexElems)
776   Объявляет — FTransform ElemTM = Elem.GetTransform();
777   Если (bBakeConvexTransform)
779     Перебор — for (FVector& Position : Elem.VertexData)
781       Записывает в Position значение ElemTM.TransformPosition(Position)
783     Вызывает Elem.SetTransform(InTransform)
785   Иначе
787     Вызывает Elem.SetTransform(ElemTM*InTransform)
```

<a id="sym-957378"></a>

## FMeshMergeHelpers::ExtractPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 792 · function

```
void FMeshMergeHelpers::ExtractPhysicsGeometry(UBodySetup * InBodySetup,const FTransform & ComponentToWorld,const bool bBakeConvexTransform,struct FKAggregateGeom & OutAggGeom)
```

AST · строки 792–819

```
794 Если (InBodySetup == nullptr)
796   Завершает вызов без значения
800 Записывает в OutAggGeom значение InBodySetup->AggGeom
803 Цикл — for (int32 BoxIdx = 0; BoxIdx < OutAggGeom.BoxElems.Num(); BoxIdx++)
805   Объявляет — FKConvexElem* NewConvexColl = new(OutAggGeom.ConvexElems) FKConvexElem();
806   Вызывает NewConvexColl->ConvexFromBoxElem(OutAggGeom.BoxElems[BoxIdx])
808 Вызывает OutAggGeom.BoxElems.Empty()
811 Вызывает OutAggGeom.FreeRenderInfo()
812 Перебор — for (FKConvexElem& Elem : OutAggGeom.ConvexElems)
814   Вызывает Elem.ResetChaosConvexMesh()
818 Вызывает TransformPhysicsGeometry(ComponentToWorld, bBakeConvexTransform, OutAggGeom)
```

<a id="sym-957379"></a>

## FMeshMergeHelpers::GetValidUV

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 821 · function

```
FVector2D FMeshMergeHelpers::GetValidUV(const FVector2D & UV)
```

AST · строки 821–847

```
823 Объявляет — FVector2D NewUV = UV;
825 Если (UV.X < 0.0f)
827   Записывает в NewUV.X значение UV.X + FMath::CeilToInt(FMath::Abs(UV.X))
830 Если (UV.Y < 0.0f)
832   Записывает в NewUV.Y значение UV.Y + FMath::CeilToInt(FMath::Abs(UV.Y))
836 Если (UV.X > 1.0f)
838   Записывает в NewUV.X значение FMath::Fmod(NewUV.X, 1.0f)
841 Если (UV.Y > 1.0f)
843   Записывает в NewUV.Y значение FMath::Fmod(NewUV.Y, 1.0f)
846 Возвращает NewUV
```

<a id="sym-957380"></a>

## FMeshMergeHelpers::CalculateTextureCoordinateBoundsForMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 849 · function

```
void FMeshMergeHelpers::CalculateTextureCoordinateBoundsForMesh(const FMeshDescription & InMeshDescription,TArray<FBox2D> & OutBounds)
```

AST · строки 849–869

```
851 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(InMeshDescription).GetVertexInstanceUVs();
852 Вызывает OutBounds.Empty()
853 Перебор — for (const FTriangleID TriangleID : InMeshDescription.Polygons().GetElementIDs())
855   Объявляет — int32 MaterialIndex = InMeshDescription.GetTrianglePolygonGroup(TriangleID).GetValue();
856   Если (OutBounds.Num() <= MaterialIndex)
857     Вызывает OutBounds.SetNumZeroed(MaterialIndex + 1)
859   Объявляет — TArrayView<const FVertexInstanceID> TriangleVertexInstances = InMeshDescription.GetTriangleVertexInstances(TriangleID);
860   Перебор — for (const FVertexInstanceID VertexInstanceID : TriangleVertexInstances)
862     Цикл — for (int32 UVIndex = 0; UVIndex < VertexInstanceUVs.GetNumChannels(); ++UVIndex)
864       Обновляет OutBounds[MaterialIndex] операцией += с FVector2D(VertexInstanceUVs.Get(VertexInstanceID, UVIndex))
```

<a id="sym-957381"></a>

## FMeshMergeHelpers::PropagatePaintedColorsToMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 871 · function

```
bool FMeshMergeHelpers::PropagatePaintedColorsToMesh(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription)
```

AST · строки 871–954

```
873 Если (StaticMeshComponent->LODData.IsValidIndex(LODIndex) && StaticMeshComponent->LODData[LODIndex].OverrideVertexColors != nullptr)
876   Объявляет — FColorVertexBuffer& ColorVertexBuffer = *StaticMeshComponent->LODData[LODIndex].OverrideVertexColors;
877   Объявляет — const UStaticMesh& StaticMesh = *StaticMeshComponent->GetStaticMesh();
879   Если (ColorVertexBuffer.GetNumVertices() == StaticMesh.GetNumVertices(LODIndex))
881     Объявляет — const FStaticMeshLODResources& RenderModel = StaticMesh.GetRenderData()->LODResources[LODIndex];
883     Объявляет — const int32 NumWedges = InOutMeshDescription.VertexInstances().Num();
884     Объявляет — const int32 NumRenderWedges = RenderModel.IndexBuffer.GetNumIndices();
885     Объявляет — const bool bUseRenderWedges = NumWedges == NumRenderWedges;
887     Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = FStaticMeshAttributes(InOutMeshDescription).GetVertexInstanceColors();
889     Если (bUseRenderWedges)
892       Объявляет — TMap<int32, FVertexInstanceID> IndexToVertexInstanceID;
893       Вызывает IndexToVertexInstanceID.Reserve(NumWedges)
894       Объявляет — int32 CurrentWedgeIndex = 0;
895       Перебор — for (const FTriangleID TriangleID : InOutMeshDescription.Triangles().GetElementIDs())
897         Цикл — for (int32 Corner = 0; Corner < 3; ++Corner, ++CurrentWedgeIndex)
899           Вызывает IndexToVertexInstanceID.Add(CurrentWedgeIndex, InOutMeshDescription.GetTriangleVertexInstance(TriangleID, Corner))
903       Объявляет — const FIndexArrayView ArrayView = RenderModel.IndexBuffer.GetArrayView();
904       Цикл — for (int32 WedgeIndex = 0; WedgeIndex < NumRenderWedges; WedgeIndex++)
906         Объявляет — const int32 Index = ArrayView[WedgeIndex];
907         Объявляет — FColor WedgeColor = FColor::White;
908         Если (Index != INDEX_NONE)
910           Записывает в WedgeColor значение ColorVertexBuffer.VertexColor(Index)
912         Записывает в VertexInstanceColors[IndexToVertexInstanceID[WedgeIndex]] значение FLinearColor(WedgeColor)
915       Возвращает true
919     Иначе
921       Если (InOutMeshDescription.Vertices().Num() == ColorVertexBuffer.GetNumVertices())
924         Объявляет — TMap<FVertexID, int32> VertexIDToVertexIndex;
925         Вызывает VertexIDToVertexIndex.Reserve(InOutMeshDescription.Vertices().Num())
926         Объявляет — int32 CurrentVertexIndex = 0;
927         Перебор — for (const FVertexID VertexID : InOutMeshDescription.Vertices().GetElementIDs())
929           Вызывает VertexIDToVertexIndex.Add(VertexID, CurrentVertexIndex++)
932         Перебор — for (const FVertexID VertexID : InOutMeshDescription.Vertices().GetElementIDs())
934           Объявляет — FColor WedgeColor = FColor::White;
935           Объявляет — uint32 VertIndex = VertexIDToVertexIndex[VertexID];
937           Если (VertIndex < ColorVertexBuffer.GetNumVertices())
939             Записывает в WedgeColor значение ColorVertexBuffer.VertexColor(VertIndex)
941           Объявляет — TArrayView<const FVertexInstanceID> VertexInstances = InOutMeshDescription.GetVertexVertexInstanceIDs(VertexID);
942           Перебор — for (const FVertexInstanceID& VertexInstanceID : VertexInstances)
944             Записывает в VertexInstanceColors[VertexInstanceID] значение FLinearColor(WedgeColor)
947         Возвращает true
953 Возвращает false
```

<a id="sym-957382"></a>

## FMeshMergeHelpers::IsLandscapeHit

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 956 · function

```
bool FMeshMergeHelpers::IsLandscapeHit(const FVector & RayOrigin,const FVector & RayEndPoint,const UWorld * World,const TArray<ALandscapeProxy * > & LandscapeProxies,FVector & OutHitLocation)
```

AST · строки 956–982

```
958 Объявляет — TArray<FHitResult> Results;
961 Вызывает World->LineTraceMultiByObjectType(Results, RayOrigin, RayEndPoint, FCollisionObjectQueryParams(ECollisionChannel::ECC_WorldStatic), FCollisionQueryParams(SCENE_QUERY_STAT(LandscapeTrace), true))
963 Объявляет — bool bHitLandscape = false;
965 Перебор — for (const FHitResult& HitResult : Results)
967   Объявляет — ULandscapeHeightfieldCollisionComponent* CollisionComponent = Cast<ULandscapeHeightfieldCollisionComponent>(HitResult.Component.Get());
968   Если (CollisionComponent)
970     Объявляет — ALandscapeProxy* HitLandscape = CollisionComponent->GetLandscapeProxy();
971     Если (HitLandscape && LandscapeProxies.Contains(HitLandscape))
974       Записывает в OutHitLocation значение HitLandscape->LandscapeActorToWorld().InverseTransformPosition(HitResult.Location)
976       Записывает в bHitLandscape значение true
981 Возвращает bHitLandscape
```

<a id="sym-957383"></a>

## FMeshMergeHelpers::MergeImpostersToMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 984 · function

```
void FMeshMergeHelpers::MergeImpostersToMesh(TArray<const UStaticMeshComponent * > ImposterComponents,FMeshDescription & InMeshDescription,const FVector & InPivot,int32 InBaseMaterialIndex,TArray<UMaterialInterface * > & OutImposterMaterials)
```

AST · строки 984–1078

```
986 Объявляет — TMap<UMaterialInterface*, FPolygonGroupID> ImposterMaterialToPolygonGroupID;
987 Перебор — for (const UStaticMeshComponent* Component : ImposterComponents)
990   Объявляет — const int32 LODIndex = Component->GetStaticMesh()->GetNumLODs() - 1;
993   Объявляет — FMeshDescription ImposterMesh;
994   Объявляет — FStaticMeshAttributes ImposterMeshAttributes(ImposterMesh);
995   Вызывает ImposterMeshAttributes.Register()
996   Вызывает FMeshMergeHelpers::RetrieveMesh(Component, LODIndex, ImposterMesh, false)
999   Объявляет — TArray<FSectionInfo> Sections;
1000   Вызывает FMeshMergeHelpers::ExtractSections(Component, LODIndex, Sections)
1002   Объявляет — TArray<int32> SectionImposterUniqueMaterialIndex;
1003   Перебор — for (FSectionInfo& Info : Sections)
1005     Вызывает SectionImposterUniqueMaterialIndex.Add(OutImposterMaterials.AddUnique(Info.Material))
1008   Если (CVarMeshMergeStoreImposterInfoInUVs.GetValueOnAnyThread())
1011     Объявляет — const int32 UVOneIndex = 2;
1012     Объявляет — const int32 UVTwoIndex = UVOneIndex + 1;
1013     Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = ImposterMeshAttributes.GetVertexInstanceUVs();
1014     Вызывает VertexInstanceUVs.SetNumChannels(UVTwoIndex + 1)
1015     Объявляет — const int32 NumIndices = ImposterMesh.VertexInstances().Num();
1016     Объявляет — const FTransform& ComponentToWorld = Component->GetComponentTransform();
1017     Объявляет — const FVector ComponentPosition = ComponentToWorld.TransformPosition(FVector::ZeroVector) - InPivot;
1018     Перебор — for (const FVertexInstanceID VertexInstanceID : ImposterMesh.VertexInstances().GetElementIDs())
1020       Объявляет — FVector2D UVOne;
1021       Объявляет — FVector2D UVTwo;
1023       Записывает в UVOne.X значение ComponentPosition.X
1024       Записывает в UVOne.Y значение ComponentPosition.Y
1025       Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVOneIndex, FVector2f(UVOne))
1027       Записывает в UVTwo.X значение ComponentPosition.Z
1028       Записывает в UVTwo.Y значение FMath::Abs(ComponentToWorld.GetScale3D().X)
1029       Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVTwoIndex, FVector2f(UVTwo))
1032   Иначе
1032     Если (!InPivot.IsZero())
1035       Объявляет — TVertexAttributesRef<FVector3f> ImposterMeshVertexPositions = ImposterMesh.GetVertexPositions();
1036       Перебор — for (FVertexID VertexID : ImposterMesh.Vertices().GetElementIDs())
1038         Обновляет ImposterMeshVertexPositions[VertexID] операцией -= с (FVector3f)InPivot
1042   Объявляет — TPolygonGroupAttributesRef<FName> SourcePolygonGroupImportedMaterialSlotNames = ImposterMeshAttributes.GetPolygonGroupMaterialSlotNames();
1044   Объявляет — FStaticMeshAttributes Attributes(InMeshDescription);
1045   Объявляет — TPolygonGroupAttributesRef<FName> TargetPolygonGroupImportedMaterialSlotNames = Attributes.GetPolygonGroupMaterialSlotNames();
1047   Объявляет — FStaticMeshOperations::FAppendSettings AppendSettings;
1051   Записывает в AppendSettings.PolygonGroupsDelegate значение FAppendPolygonGroupsDelegate::CreateLambda([&](const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups) { RemapPolygonGroups.Reserve(SourceMesh.PolygonGroups().Num()); int32 SectionIndex = 0; for (const FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs()) { UMaterialInterface* MaterialUseBySection = OutImposterMaterials[SectionImposterUniqueMaterialIndex[SectionIndex++]]; FPolygonGroupID* ExistTargetPolygonGroupID = ImposterMaterialToPolygonGroupID.Find(MaterialUseBySection); FPolygonGroupID MatchTargetPolygonGroupID = ExistTargetPolygonGroupID == nullptr ? INDEX_NONE : *ExistTargetPolygonGroupID; if (MatchTargetPolygonGroupID == INDEX_NONE) { MatchTargetPolygonGroupID = TargetMesh.CreatePolygonGroup(); //use the material name to fill the imported material name. Material name will be unique TargetPolygonGroupImportedMaterialSlotNames[MatchTargetPolygonGroupID] = MaterialUseBySection->GetFName(); ImposterMaterialToPolygonGroupID.Add(MaterialUseBySection, MatchTargetPolygonGroupID); } RemapPolygonGroups.Add(SourcePolygonGroupID, MatchTargetPolygonGroupID); } })
1071   Записывает в AppendSettings.bMergeVertexColor значение true
1072   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < FStaticMeshOperations::FAppendSettings::MAX_NUM_UV_CHANNELS; ++ChannelIdx)
1074     Записывает в AppendSettings.bMergeUVChannels[ChannelIdx] значение true
1076   Вызывает FStaticMeshOperations::AppendMeshDescription(ImposterMesh, InMeshDescription, AppendSettings)
```

<a id="sym-957384"></a>

## FMeshMergeHelpers::MergeImpostersToMesh::__anon7d81258d0102

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 1052 · function

```
FMeshMergeHelpers::MergeImpostersToMesh::__anon7d81258d0102(const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups)
```

Лямбда AST · строки 1052–1069

```
1051 Захват лямбды — [&]
1053 Вызывает RemapPolygonGroups.Reserve(SourceMesh.PolygonGroups().Num())
1054 Объявляет — int32 SectionIndex = 0;
1055 Перебор — for (const FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
1057   Объявляет — UMaterialInterface* MaterialUseBySection = OutImposterMaterials[SectionImposterUniqueMaterialIndex[SectionIndex++]];
1058   Объявляет — FPolygonGroupID* ExistTargetPolygonGroupID = ImposterMaterialToPolygonGroupID.Find(MaterialUseBySection);
1059   Объявляет — FPolygonGroupID MatchTargetPolygonGroupID = ExistTargetPolygonGroupID == nullptr ? INDEX_NONE : *ExistTargetPolygonGroupID;
1060   Если (MatchTargetPolygonGroupID == INDEX_NONE)
1062     Записывает в MatchTargetPolygonGroupID значение TargetMesh.CreatePolygonGroup()
1064     Записывает в TargetPolygonGroupImportedMaterialSlotNames[MatchTargetPolygonGroupID] значение MaterialUseBySection->GetFName()
1065     Вызывает ImposterMaterialToPolygonGroupID.Add(MaterialUseBySection, MatchTargetPolygonGroupID)
1067   Вызывает RemapPolygonGroups.Add(SourcePolygonGroupID, MatchTargetPolygonGroupID)
```

<a id="sym-957385"></a>

## FMeshMergeHelpers::FixupNonStandaloneMaterialReferences

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.cpp, строка 1080 · function

```
void FMeshMergeHelpers::FixupNonStandaloneMaterialReferences(UStaticMesh * InStaticMesh)
```

AST · строки 1080–1095

```
1082 Объявляет — UPackage* Package = InStaticMesh->GetPackage();
1086 Перебор — for (FStaticMaterial& StaticMaterial : InStaticMesh->GetStaticMaterials())
1088   Объявляет — TObjectPtr<UMaterialInterface>& MaterialInterface = StaticMaterial.MaterialInterface;
1089   Если (MaterialInterface && !MaterialInterface->HasAnyFlags(RF_Standalone) && MaterialInterface->GetPackage() != Package)
1092     Записывает в MaterialInterface значение DuplicateObject<UMaterialInterface>(MaterialInterface, InStaticMesh)
```

<a id="sym-957386"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 29 · prototype

```
UE_API void FMeshMergeHelpers::ExtractSections(const UStaticMeshComponent * Component,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

[Разбор связанной реализации](symbols-0958.md#sym-957364)

Комментарий исходника

```
Extracting section info data from static, skeletal mesh (components)
```

<a id="sym-957387"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 30 · prototype

```
UE_API void FMeshMergeHelpers::ExtractSections(const USkeletalMeshComponent * Component,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

[Разбор связанной реализации](symbols-0958.md#sym-957365)

<a id="sym-957388"></a>

## FMeshMergeHelpers::ExtractSections

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 31 · prototype

```
UE_API void FMeshMergeHelpers::ExtractSections(const UStaticMesh * StaticMesh,int32 LODIndex,TArray<FSectionInfo> & OutSections)
```

[Разбор связанной реализации](symbols-0958.md#sym-957366)

<a id="sym-957389"></a>

## FMeshMergeHelpers::ExpandInstances

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 34 · prototype

```
UE_API void FMeshMergeHelpers::ExpandInstances(const UInstancedStaticMeshComponent * InInstancedStaticMeshComponent,FMeshDescription & InOutRawMesh)
```

[Разбор связанной реализации](symbols-0958.md#sym-957367)

Комментарий исходника

```
Expanding instance data from instanced static mesh components
```

<a id="sym-957390"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 37 · prototype

```
UE_API void FMeshMergeHelpers::RetrieveMesh(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,FMeshDescription & OutMeshDescription,bool bPropagateVertexColours,bool bApplyComponentTransform=true)
```

[Разбор связанной реализации](symbols-0958.md#sym-957369)

Комментарий исходника

```
Extracting mesh data in FMeshDescription form from static, skeletal mesh (components)
```

<a id="sym-957391"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 38 · prototype

```
UE_API void FMeshMergeHelpers::RetrieveMesh(const USkeletalMeshComponent * SkeletalMeshComponent,int32 LODIndex,FMeshDescription & OutMeshDescription,bool bPropagateVertexColours,bool bApplyComponentTransform=false)
```

[Разбор связанной реализации](symbols-0958.md#sym-957371)

<a id="sym-957392"></a>

## FMeshMergeHelpers::RetrieveMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 39 · prototype

```
UE_API void FMeshMergeHelpers::RetrieveMesh(const UStaticMesh * StaticMesh,int32 LODIndex,FMeshDescription & OutMeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957370)

<a id="sym-957393"></a>

## FMeshMergeHelpers::CheckWrappingUVs

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 42 · prototype

```
UE_API bool FMeshMergeHelpers::CheckWrappingUVs(const TArray<FVector2D> & UVs)
```

[Разбор связанной реализации](symbols-0958.md#sym-957372)

Комментарий исходника

```
Checks whether or not the texture coordinates are outside of 0-1 UV ranges
```

<a id="sym-957394"></a>

## FMeshMergeHelpers::CheckWrappingUVs

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 43 · prototype

```
UE_API bool FMeshMergeHelpers::CheckWrappingUVs(const FMeshDescription & MeshDescription,int32 UVChannelIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957373)

<a id="sym-957395"></a>

## FMeshMergeHelpers::CullTrianglesFromVolumesAndUnderLandscapes

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 46 · prototype

```
UE_API void FMeshMergeHelpers::CullTrianglesFromVolumesAndUnderLandscapes(const UWorld * World,const FBoxSphereBounds & Bounds,FMeshDescription & InOutRawMesh)
```

[Разбор связанной реализации](symbols-0958.md#sym-957374)

Комментарий исходника

```
Culls away triangles which are inside culling volumes or completely underneath the landscape
```

<a id="sym-957396"></a>

## FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 49 · prototype

```
UE_API void FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry(USplineMeshComponent * SplineMeshComponent,FKAggregateGeom & InOutPhysicsGeometry)
```

[Разбор связанной реализации](symbols-0958.md#sym-957375)

Комментарий исходника

```
Propagates deformation along spline to physics geometry data
```

<a id="sym-957397"></a>

## FMeshMergeHelpers::RetrieveCullingLandscapeAndVolumes

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 52 · prototype

```
UE_API void FMeshMergeHelpers::RetrieveCullingLandscapeAndVolumes(UWorld * InWorld,const FBoxSphereBounds & EstimatedMeshProxyBounds,const TEnumAsByte<ELandscapeCullingPrecision::Type> PrecisionType,TArray<FMeshDescription * > & OutCullingMeshes)
```

[Разбор связанной реализации](symbols-0958.md#sym-957376)

Комментарий исходника

```
Retrieves all culling landscapes and volumes as FMeshDescription structures. Note the caller is responsible for deleting the heap data managed by OutCullingMeshes
```

<a id="sym-957398"></a>

## FMeshMergeHelpers::TransformPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 55 · prototype

```
UE_API void FMeshMergeHelpers::TransformPhysicsGeometry(const FTransform & InTransform,const bool bBakeConvexTransform,struct FKAggregateGeom & AggGeom)
```

[Разбор связанной реализации](symbols-0958.md#sym-957377)

Комментарий исходника

```
Transforms physics geometry data using InTransform
```

<a id="sym-957399"></a>

## FMeshMergeHelpers::ExtractPhysicsGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 58 · prototype

```
UE_API void FMeshMergeHelpers::ExtractPhysicsGeometry(UBodySetup * InBodySetup,const FTransform & ComponentToWorld,const bool bBakeConvexTransform,struct FKAggregateGeom & OutAggGeom)
```

[Разбор связанной реализации](symbols-0958.md#sym-957378)

Комментарий исходника

```
Extract physics geometry data from a body setup
```

<a id="sym-957400"></a>

## FMeshMergeHelpers::GetValidUV

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 61 · prototype

```
UE_API FVector2D FMeshMergeHelpers::GetValidUV(const FVector2D & UV)
```

[Разбор связанной реализации](symbols-0958.md#sym-957379)

Комментарий исходника

```
Ensure that UV is in valid 0-1 UV ranges
```

<a id="sym-957401"></a>

## FMeshMergeHelpers::CalculateTextureCoordinateBoundsForMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 64 · prototype

```
UE_API void FMeshMergeHelpers::CalculateTextureCoordinateBoundsForMesh(const FMeshDescription & InMeshDescription,TArray<FBox2D> & OutBounds)
```

[Разбор связанной реализации](symbols-0958.md#sym-957380)

Комментарий исходника

```
Calculates UV coordinates bounds for the given MeshDescription
```

<a id="sym-957402"></a>

## FMeshMergeHelpers::PropagatePaintedColorsToMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 67 · prototype

```
UE_API bool FMeshMergeHelpers::PropagatePaintedColorsToMesh(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription)
```

[Разбор связанной реализации](symbols-0958.md#sym-957381)

Комментарий исходника

```
Propagates vertex painted colors from the StaticMeshComponent instance to MeshDescription
```

<a id="sym-957403"></a>

## FMeshMergeHelpers::IsLandscapeHit

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 70 · prototype

```
UE_API bool FMeshMergeHelpers::IsLandscapeHit(const FVector & RayOrigin,const FVector & RayEndPoint,const UWorld * World,const TArray<ALandscapeProxy * > & LandscapeProxies,FVector & OutHitLocation)
```

[Разбор связанной реализации](symbols-0958.md#sym-957382)

Комментарий исходника

```
Checks whether or not the landscape proxy is hit given a ray start and end
```

<a id="sym-957404"></a>

## FMeshMergeHelpers::MergeImpostersToMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 73 · prototype

```
UE_API void FMeshMergeHelpers::MergeImpostersToMesh(TArray<const UStaticMeshComponent * > ImposterComponents,FMeshDescription & InOutMeshDescription,const FVector & InPivot,int32 BaseMaterialIndex,TArray<UMaterialInterface * > & OutImposterMaterials)
```

[Разбор связанной реализации](symbols-0958.md#sym-957383)

Комментарий исходника

```
Merges imposter meshes into the given MeshDescription.
```

<a id="sym-957405"></a>

## FMeshMergeHelpers::FixupNonStandaloneMaterialReferences

Source/Developer/MeshMergeUtilities/Private/MeshMergeHelpers.h, строка 76 · prototype

```
UE_API void FMeshMergeHelpers::FixupNonStandaloneMaterialReferences(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0958.md#sym-957385)

Комментарий исходника

```
Ensure a generated HLOD mesh is not referencing non standalone materials.
```

<a id="sym-957406"></a>

## FMeshMergeModule::GetUtilities

Source/Developer/MeshMergeUtilities/Private/MeshMergeModule.cpp, строка 11 · function

```
const IMeshMergeUtilities & FMeshMergeModule::GetUtilities() const
```

Границы Ctags · строки 11–14

```
13 Возвращает *dynamic_cast<const IMeshMergeUtilities*>(&Utilities)
```

<a id="sym-957407"></a>

## FMeshMergeModule::GetUtilities

Source/Developer/MeshMergeUtilities/Private/MeshMergeModule.cpp, строка 16 · function

```
IMeshMergeUtilities & FMeshMergeModule::GetUtilities()
```

Границы Ctags · строки 16–19

```
18 Возвращает Utilities
```

<a id="sym-957408"></a>

## FMeshMergeModule::StartupModule

Source/Developer/MeshMergeUtilities/Private/MeshMergeModule.cpp, строка 21 · function

```
void FMeshMergeModule::StartupModule()
```

AST · строки 21–24

```
23 Вызывает FModuleManager::Get().LoadModuleChecked("StaticMeshDescription")
```

<a id="sym-957409"></a>

## FMeshMergeModule::ShutdownModule

Source/Developer/MeshMergeUtilities/Private/MeshMergeModule.cpp, строка 26 · function

```
void FMeshMergeModule::ShutdownModule()
```

Передаёт управление UToolMenus::UnregisterOwner с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает UToolMenus::UnregisterOwner(this)
```

<a id="sym-957410"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshMergeUtilities/Private/MeshMergeModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(FMeshMergeModule,MeshMergeUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-957411"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 96 · prototype

```
DEFINE_LOG_CATEGORY(LogMeshMerging)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-957412"></a>

## GetUVGenerationMethodToUse

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 108 · function

```
FStaticMeshOperations::EGenerateUVMethod GetUVGenerationMethodToUse()
```

AST · строки 108–118

```
110 Выбор ветви — switch (CVarMeshMergeUtilitiesUVGenerationMethod.GetValueOnAnyThread())
112   Ветка 1
112     Возвращает FStaticMeshOperations::EGenerateUVMethod::Legacy
113   Ветка 2
113     Возвращает FStaticMeshOperations::EGenerateUVMethod::UVAtlas
114   Ветка 3
114     Возвращает FStaticMeshOperations::EGenerateUVMethod::XAtlas
115   Ветка 4
115     Возвращает FStaticMeshOperations::EGenerateUVMethod::PatchBuilder
116   Ветка default
116     Возвращает FStaticMeshOperations::EGenerateUVMethod::Default
```

<a id="sym-957413"></a>

## FMeshMergeUtilities::FMeshMergeUtilities

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 120 · function

```
FMeshMergeUtilities::FMeshMergeUtilities()
```

AST · строки 120–123

```
122 Записывает в Processor значение new FProxyGenerationProcessor(this)
```

<a id="sym-957414"></a>

## FMeshMergeUtilities::~FMeshMergeUtilities

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 125 · function

```
FMeshMergeUtilities::~FMeshMergeUtilities()
```

AST · строки 125–128

```
127 Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModuleLoadedDelegateHandle)
```

<a id="sym-957415"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 130 · function

```
void FMeshMergeUtilities::BakeMaterialsForComponent(TArray<TWeakObjectPtr<UObject>> & OptionObjects,IMaterialBakingAdapter * Adapter) const
```

AST · строки 130–468

```
133 Объявляет — TWeakObjectPtr<UObject>* MaterialOptionsObject = OptionObjects.FindByPredicate([](TWeakObjectPtr<UObject> Object) { return Cast<UMaterialOptions>(Object.Get()) != nullptr; });
138 Объявляет — TWeakObjectPtr<UObject>* MaterialMergeOptionsObject = OptionObjects.FindByPredicate([](TWeakObjectPtr<UObject> Object) { return Cast<UMaterialMergeOptions>(Object.Get()) != nullptr; });
143 Объявляет — UMaterialOptions* MaterialOptions = MaterialOptionsObject ? Cast<UMaterialOptions>(MaterialOptionsObject->Get()) : nullptr;
144 Вызывает checkf(MaterialOptions, TEXT("No valid material options found"))
147 Объявляет — UMaterialMergeOptions* MaterialMergeOptions = MaterialMergeOptionsObject ? Cast<UMaterialMergeOptions>(MaterialMergeOptionsObject->Get()) : nullptr;
150 Объявляет — TMap<uint32, FMeshDescription> RawMeshLODs;
153 Объявляет — TArray<FSectionInfo> UniqueSections;
155 Объявляет — TArray<FSectionInfo> Sections;
157 Объявляет — int32 NumLODs = Adapter->GetNumberOfLODs();
160 Объявляет — TArray<TMap<int32, int32>> UniqueSectionIndexPerLOD;
161 Вызывает UniqueSectionIndexPerLOD.AddDefaulted(NumLODs)
164 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
167   Вызывает Sections.SetNum(0, EAllowShrinking::No)
170   Объявляет — const bool bProcessedLOD = MaterialOptions->LODIndices.Contains(LODIndex);
171   Если (bProcessedLOD)
173     Объявляет — FMeshDescription& RawMesh = RawMeshLODs.Add(LODIndex);
174     Вызывает FStaticMeshAttributes(RawMesh).Register()
175     Вызывает Adapter->RetrieveRawMeshData(LODIndex, RawMesh, MaterialOptions->bUseMeshData)
179   Вызывает Adapter->RetrieveMeshSections(LODIndex, Sections)
181   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
183     Объявляет — FSectionInfo& Section = Sections[SectionIndex];
184     Записывает в Section.bProcessed значение bProcessedLOD
185     Объявляет — const int32 UniqueIndex = UniqueSections.AddUnique(Section);
186     Вызывает UniqueSectionIndexPerLOD[LODIndex].Emplace(SectionIndex, UniqueIndex)
190 Объявляет — TArray<UMaterialInterface*> UniqueMaterials;
191 Объявляет — TMultiMap<uint32, uint32> UniqueMaterialToUniqueSectionMap;
193 Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueSections.Num(); ++SectionIndex)
195   Объявляет — FSectionInfo& Section = UniqueSections[SectionIndex];
196   Объявляет — const int32 UniqueIndex = UniqueMaterials.AddUnique(Section.Material);
197   Вызывает UniqueMaterialToUniqueSectionMap.Add(UniqueIndex, SectionIndex)
200 Объявляет — TArray<FMeshData> GlobalMeshSettings;
201 Объявляет — TArray<FMaterialData> GlobalMaterialSettings;
202 Объявляет — TArray<TMap<uint32, uint32>> OutputMaterialsMap;
203 Вызывает OutputMaterialsMap.AddDefaulted(NumLODs)
205 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < UniqueMaterials.Num(); ++MaterialIndex)
207   Объявляет — UMaterialInterface* Material = UniqueMaterials[MaterialIndex];
210   Объявляет — TArray<uint32> SectionIndices;
211   Вызывает UniqueMaterialToUniqueSectionMap.MultiFind(MaterialIndex, SectionIndices)
213   Если (MaterialOptions->bUseMeshData)
215     Перебор — for (const int32 LODIndex : MaterialOptions->LODIndices)
217       Объявляет — FMeshData MeshSettings;
218       Записывает в MeshSettings.MeshDescription значение nullptr
221       Перебор — for (const auto& Pair : UniqueSectionIndexPerLOD[LODIndex])
223         Если (SectionIndices.Contains(Pair.Value))
225           Вызывает MeshSettings.MaterialIndices.Add(Pair.Key)
229       Если (MeshSettings.MaterialIndices.Num())
232         Записывает в MeshSettings.MeshDescription значение RawMeshLODs.Find(LODIndex)
235         Вызывает check(MeshSettings.MeshDescription)
237         Записывает в MeshSettings.TextureCoordinateBox значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
238         Объявляет — const bool bUseVertexColor = FStaticMeshOperations::HasVertexColor(*(MeshSettings.MeshDescription));
239         Если (MaterialOptions->bUseSpecificUVIndex)
241           Записывает в MeshSettings.TextureCoordinateIndex значение MaterialOptions->TextureCoordinateIndex
244         Иначе
244           Если (bUseVertexColor)
246             Записывает в MeshSettings.TextureCoordinateIndex значение Adapter->LightmapUVIndex()
248           Иначе
250             Записывает в MeshSettings.TextureCoordinateIndex значение 0
253         Вызывает Adapter->ApplySettings(LODIndex, MeshSettings)
256         Объявляет — const bool bNeedsUniqueUVs = FMeshMergeHelpers::CheckWrappingUVs(*(MeshSettings.MeshDescription), MeshSettings.TextureCoordinateIndex);
257         Объявляет — const int32 LightMapUVIndex = Adapter->LightmapUVIndex();
259         Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(*MeshSettings.MeshDescription).GetVertexInstanceUVs();
260         Если (bNeedsUniqueUVs && MeshSettings.TextureCoordinateIndex != LightMapUVIndex && VertexInstanceUVs.GetNumElements() > 0 && VertexInstanceUVs.GetNumChannels() > LightMapUVIndex)
262           Записывает в MeshSettings.TextureCoordinateIndex значение LightMapUVIndex
265         Объявляет — FMaterialData MaterialSettings;
266         Записывает в MaterialSettings.Material значение Material
269         Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
271           Если (!Entry.bUseConstantValue && Entry.Property != MP_MAX)
273             Объявляет — int32 NumTextureCoordinates;
274             Объявляет — bool bUsesVertexData;
275             Вызывает Material->AnalyzeMaterialProperty(Entry.Property, NumTextureCoordinates, bUsesVertexData)
277             Вызывает MaterialSettings.PropertySizes.Add(Entry.Property, Entry.bUseCustomSize ? Entry.CustomSize : MaterialOptions->TextureSize)
282         Перебор — for (int32 Index : MeshSettings.MaterialIndices)
284           Вызывает OutputMaterialsMap[LODIndex].Emplace(Index, GlobalMeshSettings.Num())
287         Вызывает GlobalMeshSettings.Add(MeshSettings)
288         Вызывает GlobalMaterialSettings.Add(MaterialSettings)
292   Иначе
295     Объявляет — FMeshData MeshSettings;
296     Перебор — for (int32 LODIndex : MaterialOptions->LODIndices)
298       Перебор — for (const auto& Pair : UniqueSectionIndexPerLOD[LODIndex])
300         Если (SectionIndices.Contains(Pair.Value))
302           Вызывает MeshSettings.MaterialIndices.Add(Pair.Key)
307     Если (MeshSettings.MaterialIndices.Num())
309       Записывает в MeshSettings.MeshDescription значение nullptr
310       Записывает в MeshSettings.TextureCoordinateBox значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
311       Записывает в MeshSettings.TextureCoordinateIndex значение 0
313       Объявляет — FMaterialData MaterialSettings;
314       Записывает в MaterialSettings.Material значение Material
317       Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
321         Объявляет — const float bIsSubstrateEnabled = Substrate::IsSubstrateEnabled();
323         Если ((bIsSubstrateEnabled || (!Entry.bUseConstantValue && Material->IsPropertyActive(Entry.Property))) && Entry.Property != MP_MAX)
325           Вызывает MaterialSettings.PropertySizes.Add(Entry.Property, Entry.bUseCustomSize ? Entry.CustomSize : MaterialOptions->TextureSize)
329       Перебор — for (int32 LODIndex : MaterialOptions->LODIndices)
331         Перебор — for (const auto& Pair : UniqueSectionIndexPerLOD[LODIndex])
333           Если (SectionIndices.Contains(Pair.Value))
336             Вызывает OutputMaterialsMap[LODIndex].Emplace(Pair.Key, GlobalMeshSettings.Num())
341       Вызывает GlobalMeshSettings.Add(MeshSettings)
342       Вызывает GlobalMaterialSettings.Add(MaterialSettings)
347 Объявляет — TArray<FMeshData*> MeshSettingPtrs;
348 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMeshSettings.Num(); ++SettingsIndex)
350   Вызывает MeshSettingPtrs.Add(&GlobalMeshSettings[SettingsIndex])
353 Объявляет — TArray<FMaterialData*> MaterialSettingPtrs;
354 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMaterialSettings.Num(); ++SettingsIndex)
356   Вызывает MaterialSettingPtrs.Add(&GlobalMaterialSettings[SettingsIndex])
359 Объявляет — TArray<FBakeOutput> BakeOutputs;
360 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
361 Вызывает Module.BakeMaterials(MaterialSettingPtrs, MeshSettingPtrs, BakeOutputs)
364 Объявляет — TArray<FColor> ConstantData;
365 Объявляет — FIntPoint ConstantSize(1, 1);
366 Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
368   Если (Entry.bUseConstantValue && Entry.Property != MP_MAX)
370     Вызывает ConstantData.SetNum(1, EAllowShrinking::No)
371     Записывает в ConstantData[0] значение FColor(Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f)
372     Перебор — for (FBakeOutput& Ouput : BakeOutputs)
374       Вызывает Ouput.PropertyData.Add(Entry.Property, ConstantData)
375       Вызывает Ouput.PropertySizes.Add(Entry.Property, ConstantSize)
380 Объявляет — TArray<UMaterialInterface*> NewMaterials;
382 Объявляет — FString PackageName = Adapter->GetBaseName();
384 Объявляет — const FGuid NameGuid = FGuid::NewGuid();
385 Цикл — for (int32 OutputIndex = 0; OutputIndex < BakeOutputs.Num(); ++OutputIndex)
388   Объявляет — FString MaterialAssetName = TEXT("M_") + FPackageName::GetShortName(PackageName) + TEXT("_") + MaterialSettingPtrs[OutputIndex]->Material->GetName() + TEXT("_") + NameGuid.ToString();
389   Объявляет — FString MaterialPackageName = FPackageName::GetLongPackagePath(PackageName) + TEXT("/") + MaterialAssetName;
391   Объявляет — FBakeOutput& Output = BakeOutputs[OutputIndex];
393   Перебор — for (auto DataPair : Output.PropertyData)
395     Вызывает FMaterialUtilities::OptimizeSampleArray(DataPair.Value, Output.PropertySizes[DataPair.Key])
398   Объявляет — UMaterialInterface* Material = nullptr;
400   Если (Adapter->GetOuter())
402     Записывает в Material значение FMaterialUtilities::CreateProxyMaterialAndTextures(Adapter->GetOuter(), MaterialAssetName, Output, *MeshSettingPtrs[OutputIndex], *MaterialSettingPtrs[OutputIndex], MaterialOptions)
404   Иначе
406     Записывает в Material значение FMaterialUtilities::CreateProxyMaterialAndTextures(MaterialPackageName, MaterialAssetName, Output, *MeshSettingPtrs[OutputIndex], *MaterialSettingPtrs[OutputIndex], MaterialOptions)
410   Вызывает NewMaterials.Add(Material)
414 Объявляет — TArray<int32> NonReplaceMaterialIndices;
415 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
417   Объявляет — const bool bProcessedLOD = MaterialOptions->LODIndices.Contains(LODIndex);
418   Если (!bProcessedLOD)
420     Перебор — for (const auto& Pair : UniqueSectionIndexPerLOD[LODIndex])
422       Вызывает NonReplaceMaterialIndices.AddUnique(Adapter->GetMaterialIndex(LODIndex, Pair.Key))
428 Объявляет — TMap<uint32, uint32> NewMaterialRemap;
429 Перебор — for (int32 LODIndex : MaterialOptions->LODIndices)
432   Перебор — for (const auto& Pair : OutputMaterialsMap[LODIndex])
434     Объявляет — int32 SetIndex = Adapter->GetMaterialIndex(LODIndex, Pair.Key);
435     Если (!NonReplaceMaterialIndices.Contains(SetIndex))
437       Вызывает Adapter->SetMaterial(SetIndex, NewMaterials[Pair.Value])
439     Иначе
442       Если (uint32* ExistingIndex = NewMaterialRemap.Find(Pair.Value))
444         Вызывает Adapter->RemapMaterialIndex(LODIndex, Pair.Key, *ExistingIndex)
446       Иначе
449         Объявляет — int32 NewMaterialIndex = INDEX_NONE;
450         Если (Adapter->GetMaterialSlotName(Pair.Key).IsNone() || Adapter->GetImportedMaterialSlotName(Pair.Key).IsNone())
452           Записывает в NewMaterialIndex значение Adapter->AddMaterial(NewMaterials[Pair.Value])
454         Иначе
456           Записывает в NewMaterialIndex значение Adapter->AddMaterial(NewMaterials[Pair.Value], Adapter->GetMaterialSlotName(Pair.Key), Adapter->GetImportedMaterialSlotName(Pair.Key))
459         Вызывает NewMaterialRemap.Add(Pair.Value, NewMaterialIndex)
460         Вызывает Adapter->RemapMaterialIndex(LODIndex, Pair.Key, NewMaterialIndex)
466 Вызывает Adapter->UpdateUVChannelData()
467 Вызывает GlobalMeshSettings.Empty()
```

<a id="sym-957416"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent::__anon522e44360102

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 134 · function

```
FMeshMergeUtilities::BakeMaterialsForComponent::__anon522e44360102(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — []
135 Возвращает Cast<UMaterialOptions>(Object.Get()) != nullptr
```

<a id="sym-957417"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent::__anon522e44360202

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 139 · function

```
FMeshMergeUtilities::BakeMaterialsForComponent::__anon522e44360202(TWeakObjectPtr<UObject> Object)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — []
140 Возвращает Cast<UMaterialMergeOptions>(Object.Get()) != nullptr
```

<a id="sym-957418"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 470 · function

```
void FMeshMergeUtilities::BakeMaterialsForComponent(USkeletalMeshComponent * SkeletalMeshComponent) const
```

AST · строки 470–495

```
472 Если (!SkeletalMeshComponent || !SkeletalMeshComponent->GetSkeletalMeshAsset())
474   Завершает вызов без значения
478 Объявляет — UMaterialOptions* MaterialOptions = DuplicateObject(GetMutableDefault<UMaterialOptions>(), GetTransientPackage());
479 Объявляет — UAssetBakeOptions* AssetOptions = GetMutableDefault<UAssetBakeOptions>();
480 Объявляет — UMaterialMergeOptions* MergeOptions = GetMutableDefault<UMaterialMergeOptions>();
481 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects{ MergeOptions, AssetOptions, MaterialOptions };
483 Объявляет — const int32 NumLODs = SkeletalMeshComponent->GetSkeletalMeshAsset()->GetLODNum();
484 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
485 Если (!Module.SetupMaterialBakeSettings(Objects, NumLODs))
487   Завершает вызов без значения
491 Вызывает SkeletalMeshComponent->GetSkeletalMeshAsset()->Modify()
492 Объявляет — FSkeletalMeshComponentAdapter Adapter(SkeletalMeshComponent);
493 Вызывает BakeMaterialsForComponent(Objects, &Adapter)
494 Вызывает SkeletalMeshComponent->MarkRenderStateDirty()
```

<a id="sym-957419"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 497 · function

```
void FMeshMergeUtilities::BakeMaterialsForComponent(UStaticMeshComponent * StaticMeshComponent) const
```

AST · строки 497–521

```
499 Если (!StaticMeshComponent || !StaticMeshComponent->GetStaticMesh())
501   Завершает вызов без значения
505 Объявляет — UMaterialOptions* MaterialOptions = DuplicateObject(GetMutableDefault<UMaterialOptions>(), GetTransientPackage());
506 Объявляет — UAssetBakeOptions* AssetOptions = GetMutableDefault<UAssetBakeOptions>();
507 Объявляет — UMaterialMergeOptions* MergeOptions = GetMutableDefault<UMaterialMergeOptions>();
508 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects{ MergeOptions, AssetOptions, MaterialOptions };
510 Объявляет — const int32 NumLODs = StaticMeshComponent->GetStaticMesh()->GetNumLODs();
511 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
512 Если (!Module.SetupMaterialBakeSettings(Objects, NumLODs))
514   Завершает вызов без значения
518 Объявляет — FStaticMeshComponentAdapter Adapter(StaticMeshComponent);
519 Вызывает BakeMaterialsForComponent(Objects, &Adapter)
520 Вызывает StaticMeshComponent->MarkRenderStateDirty()
```

<a id="sym-957420"></a>

## FMeshMergeUtilities::BakeMaterialsForMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 523 · function

```
void FMeshMergeUtilities::BakeMaterialsForMesh(UStaticMesh * StaticMesh) const
```

AST · строки 523–547

```
525 Если (!StaticMesh)
527   Завершает вызов без значения
531 Объявляет — UMaterialOptions* MaterialOptions = DuplicateObject(GetMutableDefault<UMaterialOptions>(), GetTransientPackage());
532 Объявляет — UAssetBakeOptions* AssetOptions = GetMutableDefault<UAssetBakeOptions>();
533 Объявляет — UMaterialMergeOptions* MergeOptions = GetMutableDefault<UMaterialMergeOptions>();
534 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects{ MergeOptions, AssetOptions, MaterialOptions };
536 Объявляет — const int32 NumLODs = StaticMesh->GetNumLODs();
537 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
538 Если (!Module.SetupMaterialBakeSettings(Objects, NumLODs))
540   Завершает вызов без значения
544 Вызывает StaticMesh->Modify()
545 Объявляет — FStaticMeshAdapter Adapter(StaticMesh);
546 Вызывает BakeMaterialsForComponent(Objects, &Adapter)
```

<a id="sym-957421"></a>

## DetermineMaterialDataUsage

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 556 · function

```
FMaterialDataUsage DetermineMaterialDataUsage(UMaterialInterface * Material,const UMaterialOptions * MaterialOptions)
```

AST · строки 556–583

```
558 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DetermineMaterialDataUsage)
560 Объявляет — FMaterialDataUsage Usage;
562 Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
565   Если (!Entry.bUseConstantValue && Entry.Property != MP_MAX)
567     Объявляет — FMaterialAnalysisResult Result;
568     Вызывает Material->AnalyzeMaterialPropertyEx(Entry.Property, Result)
570     Объявляет — int32 NumTextureCoordinates = Result.TextureCoordinates.FindLast(true) + 1;
572     Обновляет Usage.bUsesVertexData операцией |= с Result.bRequiresVertexData || NumTextureCoordinates > 1
573     Обновляет Usage.bUsesWorldPosition операцией |= с Result.bRequiresWorldPosition
575     Если (Usage.bUsesVertexData && Usage.bUsesWorldPosition)
577       Выходит из ближайшего цикла или switch — break;
582 Возвращает Usage
```

<a id="sym-957422"></a>

## FMeshMergeUtilities::ConvertOutputToFlatMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 585 · function

```
void FMeshMergeUtilities::ConvertOutputToFlatMaterials(const TArray<FBakeOutput> & BakeOutputs,const TArray<FMaterialData> & MaterialData,TArray<FFlattenMaterial> & FlattenedMaterials) const
```

AST · строки 585–611

```
587 Цикл — for (int32 OutputIndex = 0; OutputIndex < BakeOutputs.Num(); ++OutputIndex)
589   Объявляет — const FBakeOutput& Output = BakeOutputs[OutputIndex];
590   Объявляет — const FMaterialData& MaterialInfo = MaterialData[OutputIndex];
592   Объявляет — FFlattenMaterial Material;
594   Перебор — for (TPair<EMaterialProperty, FIntPoint> SizePair : Output.PropertySizes)
596     Объявляет — EFlattenMaterialProperties OldProperty = ToFlattenProperty(SizePair.Key);
597     Если (ensure(OldProperty != EFlattenMaterialProperties::NumFlattenMaterialProperties))
599       Вызывает Material.SetPropertySize(OldProperty, SizePair.Value)
600       Вызывает Material.GetPropertySamples(OldProperty).Append(Output.PropertyData[SizePair.Key])
604   Записывает в Material.bDitheredLODTransition значение MaterialInfo.Material->IsDitheredLODTransition()
605   Записывает в Material.BlendMode значение BLEND_Opaque
606   Записывает в Material.bTwoSided значение MaterialInfo.Material->IsTwoSided()
607   Записывает в Material.EmissiveScale значение Output.EmissiveScale
609   Вызывает FlattenedMaterials.Add(Material)
```

<a id="sym-957423"></a>

## FMeshMergeUtilities::TransferOutputToFlatMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 613 · function

```
void FMeshMergeUtilities::TransferOutputToFlatMaterials(const TArray<FMaterialData> & InMaterialData,TArray<FBakeOutput> & InOutBakeOutputs,TArray<FFlattenMaterial> & OutFlattenedMaterials) const
```

AST с фрагментами · строки 613–641

```
615 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::TransferOutputToFlatMaterials)
617 Вызывает OutFlattenedMaterials.SetNum(InOutBakeOutputs.Num())
619 Цикл — for (int32 OutputIndex = 0; OutputIndex < InOutBakeOutputs.Num(); ++OutputIndex)
621   Объявляет — FBakeOutput& Output = InOutBakeOutputs[OutputIndex];
622   Объявляет — const FMaterialData& MaterialInfo = InMaterialData[OutputIndex];
624   Объявляет — FFlattenMaterial& Material = OutFlattenedMaterials[OutputIndex];
626   Перебор — for (TPair<EMaterialProperty, FIntPoint> SizePair : Output.PropertySizes)
628     Объявляет — EFlattenMaterialProperties OldProperty = ToFlattenProperty(SizePair.Key);
629     Если (ensure(OldProperty != EFlattenMaterialProperties::NumFlattenMaterialProperties))
631       Вызывает Material.SetPropertySize(OldProperty, SizePair.Value)
632       Записывает в Material.GetPropertySamples(OldProperty) значение MoveTemp(Output.PropertyData[SizePair.Key])
636   Записывает в Material.bDitheredLODTransition значение MaterialInfo.Material->IsDitheredLODTransition()
637   Записывает в Material.BlendMode значение BLEND_Opaque
638   Записывает в Material.bTwoSided значение MaterialInfo.Material->IsTwoSided()
639   Записывает в Material.EmissiveScale значение Output.EmissiveScale
```

<a id="sym-957424"></a>

## FMeshMergeUtilities::ToFlattenProperty

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 643 · function

```
EFlattenMaterialProperties FMeshMergeUtilities::ToFlattenProperty(EMaterialProperty MaterialProperty) const
```

AST · строки 643–660

```
645 Выбор ветви — switch (MaterialProperty)
647   Ветка EMaterialProperty::MP_BaseColor
647     Возвращает EFlattenMaterialProperties::Diffuse
648   Ветка EMaterialProperty::MP_Metallic
648     Возвращает EFlattenMaterialProperties::Metallic
649   Ветка EMaterialProperty::MP_Specular
649     Возвращает EFlattenMaterialProperties::Specular
650   Ветка EMaterialProperty::MP_Roughness
650     Возвращает EFlattenMaterialProperties::Roughness
651   Ветка EMaterialProperty::MP_Anisotropy
651     Возвращает EFlattenMaterialProperties::Anisotropy
652   Ветка EMaterialProperty::MP_Normal
652     Возвращает EFlattenMaterialProperties::Normal
653   Ветка EMaterialProperty::MP_Tangent
653     Возвращает EFlattenMaterialProperties::Tangent
654   Ветка EMaterialProperty::MP_Opacity
654     Возвращает EFlattenMaterialProperties::Opacity
655   Ветка EMaterialProperty::MP_EmissiveColor
655     Возвращает EFlattenMaterialProperties::Emissive
656   Ветка EMaterialProperty::MP_OpacityMask
656     Возвращает EFlattenMaterialProperties::OpacityMask
657   Ветка EMaterialProperty::MP_AmbientOcclusion
657     Возвращает EFlattenMaterialProperties::AmbientOcclusion
658   Ветка default
658     Возвращает EFlattenMaterialProperties::NumFlattenMaterialProperties
```

<a id="sym-957425"></a>

## FMeshMergeUtilities::PopulateMaterialOptions

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 662 · function

```
UMaterialOptions * FMeshMergeUtilities::PopulateMaterialOptions(const FMaterialProxySettings & MaterialSettings) const
```

AST · строки 662–717

```
664 Объявляет — UMaterialOptions* MaterialOptions = DuplicateObject(GetMutableDefault<UMaterialOptions>(), GetTransientPackage());
665 Вызывает MaterialOptions->Properties.Empty()
666 Записывает в MaterialOptions->TextureSize значение MaterialSettings.TextureSize
668 Объявляет — FPropertyEntry Property;
669 Вызывает PopulatePropertyEntry(MaterialSettings, MP_BaseColor, Property)
670 Вызывает MaterialOptions->Properties.Add(Property)
672 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Specular, Property)
673 Если (MaterialSettings.bSpecularMap)
674   Вызывает MaterialOptions->Properties.Add(Property)
676 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Roughness, Property)
677 Если (MaterialSettings.bRoughnessMap)
678   Вызывает MaterialOptions->Properties.Add(Property)
680 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Anisotropy, Property)
681 Если (MaterialSettings.bAnisotropyMap)
683   Вызывает MaterialOptions->Properties.Add(Property)
686 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Metallic, Property)
687 Если (MaterialSettings.bMetallicMap)
688   Вызывает MaterialOptions->Properties.Add(Property)
690 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Normal, Property)
691 Если (MaterialSettings.bNormalMap)
692   Вызывает MaterialOptions->Properties.Add(Property)
694 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Tangent, Property)
695 Если (MaterialSettings.bTangentMap)
697   Вызывает MaterialOptions->Properties.Add(Property)
700 Вызывает PopulatePropertyEntry(MaterialSettings, MP_Opacity, Property)
701 Если (MaterialSettings.bOpacityMap)
702   Вызывает MaterialOptions->Properties.Add(Property)
704 Вызывает PopulatePropertyEntry(MaterialSettings, MP_OpacityMask, Property)
705 Если (MaterialSettings.bOpacityMaskMap)
706   Вызывает MaterialOptions->Properties.Add(Property)
708 Вызывает PopulatePropertyEntry(MaterialSettings, MP_EmissiveColor, Property)
709 Если (MaterialSettings.bEmissiveMap)
710   Вызывает MaterialOptions->Properties.Add(Property)
712 Вызывает PopulatePropertyEntry(MaterialSettings, MP_AmbientOcclusion, Property)
713 Если (MaterialSettings.bAmbientOcclusionMap)
714   Вызывает MaterialOptions->Properties.Add(Property)
716 Возвращает MaterialOptions
```

<a id="sym-957426"></a>

## FMeshMergeUtilities::PopulatePropertyEntry

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 719 · function

```
void FMeshMergeUtilities::PopulatePropertyEntry(const FMaterialProxySettings & MaterialSettings,EMaterialProperty MaterialProperty,FPropertyEntry & InOutPropertyEntry) const
```

AST · строки 719–845

```
721 Записывает в InOutPropertyEntry.Property значение MaterialProperty
722 Выбор ветви — switch (MaterialSettings.TextureSizingType)
725   Ветка TextureSizingType_UseManualOverrideTextureSize
727     Записывает в InOutPropertyEntry.bUseCustomSize значение true
728     Записывает в InOutPropertyEntry.CustomSize значение [MaterialSettings, MaterialProperty]() -> FIntPoint { switch (MaterialProperty) { case MP_BaseColor: return MaterialSettings.DiffuseTextureSize; case MP_Specular: return MaterialSettings.SpecularTextureSize; case MP_Roughness: return MaterialSettings.RoughnessTextureSize; case MP_Anisotropy: return MaterialSettings.AnisotropyTextureSize; case MP_Metallic: return MaterialSettings.MetallicTextureSize; case MP_Normal: return MaterialSettings.NormalTextureSize; case MP_Tangent: return MaterialSettings.TangentTextureSize; case MP_Opacity: return MaterialSettings.OpacityTextureSize; case MP_OpacityMask: return MaterialSettings.OpacityMaskTextureSize; case MP_EmissiveColor: return MaterialSettings.EmissiveTextureSize; case MP_AmbientOcclusion: return MaterialSettings.AmbientOcclusionTextureSize; default: { checkf(false, TEXT("Invalid Material Property")); return FIntPoint(); } } }()
751     Выходит из ближайшего цикла или switch — break;
754   Ветка TextureSizingType_UseAutomaticBiasedSizes
756     Объявляет — const FIntPoint FullRes = MaterialSettings.TextureSize;
757     Объявляет — const FIntPoint HalfRes = FIntPoint(FMath::Max(8, FullRes.X >> 1), FMath::Max(8, FullRes.Y >> 1));
758     Объявляет — const FIntPoint QuarterRes = FIntPoint(FMath::Max(4, FullRes.X >> 2), FMath::Max(4, FullRes.Y >> 2));
760     Записывает в InOutPropertyEntry.bUseCustomSize значение true
761     Записывает в InOutPropertyEntry.CustomSize значение [FullRes, HalfRes, QuarterRes, MaterialSettings, MaterialProperty]() -> FIntPoint { switch (MaterialProperty) { case MP_Normal: return FullRes; case MP_Tangent: return HalfRes; case MP_BaseColor: return HalfRes; case MP_Specular: return QuarterRes; case MP_Roughness: return QuarterRes; case MP_Anisotropy: return QuarterRes; case MP_Metallic: return QuarterRes; case MP_Opacity: return QuarterRes; case MP_OpacityMask: return QuarterRes; case MP_EmissiveColor: return QuarterRes; case MP_AmbientOcclusion: return QuarterRes; default: { checkf(false, TEXT("Invalid Material Property")); return FIntPoint(); } } }()
784     Выходит из ближайшего цикла или switch — break;
787   Ветка TextureSizingType_UseSingleTextureSize
788   Ветка TextureSizingType_UseSimplygonAutomaticSizing
790     Записывает в InOutPropertyEntry.bUseCustomSize значение false
791     Записывает в InOutPropertyEntry.CustomSize значение MaterialSettings.TextureSize
792     Выходит из ближайшего цикла или switch — break;
795   Ветка default
796     Вызывает UE_LOGF(LogMeshMerging, Error, "Unsupported TextureSizingType value. You should resolve the material texture size first with ResolveTextureSize()")
800 Записывает в InOutPropertyEntry.bUseConstantValue значение [MaterialSettings, MaterialProperty]() -> bool { switch (MaterialProperty) { case MP_BaseColor: return false; case MP_Normal: return !MaterialSettings.bNormalMap; case MP_Tangent: return !MaterialSettings.bTangentMap; case MP_Specular: return !MaterialSettings.bSpecularMap; case MP_Roughness: return !MaterialSettings.bRoughnessMap; case MP_Anisotropy: return !MaterialSettings.bAnisotropyMap; case MP_Metallic: return !MaterialSettings.bMetallicMap; case MP_Opacity: return !MaterialSettings.bOpacityMap; case MP_OpacityMask: return !MaterialSettings.bOpacityMaskMap; case MP_EmissiveColor: return !MaterialSettings.bEmissiveMap; case MP_AmbientOcclusion: return !MaterialSettings.bAmbientOcclusionMap; default: { checkf(false, TEXT("Invalid Material Property")); return false; } } }()
823 Записывает в InOutPropertyEntry.ConstantValue значение [MaterialSettings, MaterialProperty]() -> float { switch (MaterialProperty) { case MP_BaseColor: return 1.0f; case MP_Normal: return 1.0f; case MP_Tangent: return 1.0f; case MP_Specular: return MaterialSettings.SpecularConstant; case MP_Roughness: return MaterialSettings.RoughnessConstant; case MP_Anisotropy: return MaterialSettings.AnisotropyConstant; case MP_Metallic: return MaterialSettings.MetallicConstant; case MP_Opacity: return MaterialSettings.OpacityConstant; case MP_OpacityMask: return MaterialSettings.OpacityMaskConstant; case MP_EmissiveColor: return 0.0f; case MP_AmbientOcclusion: return MaterialSettings.AmbientOcclusionConstant; default: { checkf(false, TEXT("Invalid Material Property")); return 1.0f; } } }()
```

<a id="sym-957427"></a>

## FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360302

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 729 · function

```
FIntPoint FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360302()
```

Лямбда AST · строки 729–749

```
728 Захват лямбды — [MaterialSettings, MaterialProperty]
730 Выбор ветви — switch (MaterialProperty)
732   Ветка MP_BaseColor
732     Возвращает MaterialSettings.DiffuseTextureSize
733   Ветка MP_Specular
733     Возвращает MaterialSettings.SpecularTextureSize
734   Ветка MP_Roughness
734     Возвращает MaterialSettings.RoughnessTextureSize
735   Ветка MP_Anisotropy
735     Возвращает MaterialSettings.AnisotropyTextureSize
736   Ветка MP_Metallic
736     Возвращает MaterialSettings.MetallicTextureSize
737   Ветка MP_Normal
737     Возвращает MaterialSettings.NormalTextureSize
738   Ветка MP_Tangent
738     Возвращает MaterialSettings.TangentTextureSize
739   Ветка MP_Opacity
739     Возвращает MaterialSettings.OpacityTextureSize
740   Ветка MP_OpacityMask
740     Возвращает MaterialSettings.OpacityMaskTextureSize
741   Ветка MP_EmissiveColor
741     Возвращает MaterialSettings.EmissiveTextureSize
742   Ветка MP_AmbientOcclusion
742     Возвращает MaterialSettings.AmbientOcclusionTextureSize
743   Ветка default
745     Вызывает checkf(false, TEXT("Invalid Material Property"))
746     Возвращает FIntPoint()
```

<a id="sym-957428"></a>

## FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360402

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 762 · function

```
FIntPoint FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360402()
```

Лямбда AST · строки 762–782

```
761 Захват лямбды — [FullRes, HalfRes, QuarterRes, MaterialSettings, MaterialProperty]
763 Выбор ветви — switch (MaterialProperty)
765   Ветка MP_Normal
765     Возвращает FullRes
766   Ветка MP_Tangent
766     Возвращает HalfRes
767   Ветка MP_BaseColor
767     Возвращает HalfRes
768   Ветка MP_Specular
768     Возвращает QuarterRes
769   Ветка MP_Roughness
769     Возвращает QuarterRes
770   Ветка MP_Anisotropy
770     Возвращает QuarterRes
771   Ветка MP_Metallic
771     Возвращает QuarterRes
772   Ветка MP_Opacity
772     Возвращает QuarterRes
773   Ветка MP_OpacityMask
773     Возвращает QuarterRes
774   Ветка MP_EmissiveColor
774     Возвращает QuarterRes
775   Ветка MP_AmbientOcclusion
775     Возвращает QuarterRes
776   Ветка default
778     Вызывает checkf(false, TEXT("Invalid Material Property"))
779     Возвращает FIntPoint()
```

<a id="sym-957429"></a>

## FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360502

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 801 · function

```
bool FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360502()
```

Лямбда AST · строки 801–821

```
800 Захват лямбды — [MaterialSettings, MaterialProperty]
802 Выбор ветви — switch (MaterialProperty)
804   Ветка MP_BaseColor
804     Возвращает false
805   Ветка MP_Normal
805     Возвращает !MaterialSettings.bNormalMap
806   Ветка MP_Tangent
806     Возвращает !MaterialSettings.bTangentMap
807   Ветка MP_Specular
807     Возвращает !MaterialSettings.bSpecularMap
808   Ветка MP_Roughness
808     Возвращает !MaterialSettings.bRoughnessMap
809   Ветка MP_Anisotropy
809     Возвращает !MaterialSettings.bAnisotropyMap
810   Ветка MP_Metallic
810     Возвращает !MaterialSettings.bMetallicMap
811   Ветка MP_Opacity
811     Возвращает !MaterialSettings.bOpacityMap
812   Ветка MP_OpacityMask
812     Возвращает !MaterialSettings.bOpacityMaskMap
813   Ветка MP_EmissiveColor
813     Возвращает !MaterialSettings.bEmissiveMap
814   Ветка MP_AmbientOcclusion
814     Возвращает !MaterialSettings.bAmbientOcclusionMap
815   Ветка default
817     Вызывает checkf(false, TEXT("Invalid Material Property"))
818     Возвращает false
```

<a id="sym-957430"></a>

## FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360602

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 824 · function

```
float FMeshMergeUtilities::PopulatePropertyEntry::__anon522e44360602()
```

Лямбда AST · строки 824–844

```
823 Захват лямбды — [MaterialSettings, MaterialProperty]
825 Выбор ветви — switch (MaterialProperty)
827   Ветка MP_BaseColor
827     Возвращает 1.0f
828   Ветка MP_Normal
828     Возвращает 1.0f
829   Ветка MP_Tangent
829     Возвращает 1.0f
830   Ветка MP_Specular
830     Возвращает MaterialSettings.SpecularConstant
831   Ветка MP_Roughness
831     Возвращает MaterialSettings.RoughnessConstant
832   Ветка MP_Anisotropy
832     Возвращает MaterialSettings.AnisotropyConstant
833   Ветка MP_Metallic
833     Возвращает MaterialSettings.MetallicConstant
834   Ветка MP_Opacity
834     Возвращает MaterialSettings.OpacityConstant
835   Ветка MP_OpacityMask
835     Возвращает MaterialSettings.OpacityMaskConstant
836   Ветка MP_EmissiveColor
836     Возвращает 0.0f
837   Ветка MP_AmbientOcclusion
837     Возвращает MaterialSettings.AmbientOcclusionConstant
838   Ветка default
840     Вызывает checkf(false, TEXT("Invalid Material Property"))
841     Возвращает 1.0f
```

<a id="sym-957431"></a>

## FMeshMergeUtilities::CopyTextureRect

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 847 · function

```
void FMeshMergeUtilities::CopyTextureRect(const FColor * Src,const FIntPoint & SrcSize,FColor * Dst,const FIntPoint & DstSize,const FIntPoint & DstPos,bool bCopyOnlyMaskedPixels) const
```

AST · строки 847–877

```
849 Объявляет — const int32 RowLength = SrcSize.X * sizeof(FColor);
850 Объявляет — FColor* RowDst = Dst + DstSize.X*DstPos.Y;
851 Объявляет — const FColor* RowSrc = Src;
852 Если (bCopyOnlyMaskedPixels)
854   Цикл — for (int32 RowIdx = 0; RowIdx < SrcSize.Y; ++RowIdx)
856     Цикл — for (int32 ColIdx = 0; ColIdx < SrcSize.X; ++ColIdx)
858       Если (RowSrc[ColIdx] != FColor::Magenta)
860         Записывает в RowDst[DstPos.X + ColIdx] значение RowSrc[ColIdx]
864     Обновляет RowDst операцией += с DstSize.X
865     Обновляет RowSrc операцией += с SrcSize.X
868 Иначе
870   Цикл — for (int32 RowIdx = 0; RowIdx < SrcSize.Y; ++RowIdx)
872     Вызывает FMemory::Memcpy(RowDst + DstPos.X, RowSrc, RowLength)
873     Обновляет RowDst операцией += с DstSize.X
874     Обновляет RowSrc операцией += с SrcSize.X
```

<a id="sym-957432"></a>

## FMeshMergeUtilities::SetTextureRect

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 879 · function

```
void FMeshMergeUtilities::SetTextureRect(const FColor & ColorValue,const FIntPoint & SrcSize,FColor * Dst,const FIntPoint & DstSize,const FIntPoint & DstPos) const
```

AST · строки 879–892

```
881 Объявляет — FColor* RowDst = Dst + DstSize.X*DstPos.Y;
883 Цикл — for (int32 RowIdx = 0; RowIdx < SrcSize.Y; ++RowIdx)
885   Цикл — for (int32 ColIdx = 0; ColIdx < SrcSize.X; ++ColIdx)
887     Записывает в RowDst[DstPos.X + ColIdx] значение ColorValue
890   Обновляет RowDst операцией += с DstSize.X
```

<a id="sym-957433"></a>

## FMeshMergeUtilities::ConditionalImageResize

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 894 · function

```
FIntPoint FMeshMergeUtilities::ConditionalImageResize(const FIntPoint & SrcSize,const FIntPoint & DesiredSize,TArray<FColor> & InOutImage,bool bLinearSpace) const
```

AST · строки 894–911

```
896 Объявляет — const int32 NumDesiredSamples = DesiredSize.X*DesiredSize.Y;
897 Если (InOutImage.Num() && InOutImage.Num() != NumDesiredSamples)
899   Вызывает check(InOutImage.Num() == SrcSize.X*SrcSize.Y)
900   Объявляет — TArray<FColor> OutImage;
901   Если (NumDesiredSamples > 0)
903     Объявляет — const bool bOpaqueAlpha = true;
904     Вызывает FImageUtils::ImageResize(SrcSize.X, SrcSize.Y, InOutImage, DesiredSize.X, DesiredSize.Y, OutImage, bLinearSpace, bOpaqueAlpha)
906   Вызывает Exchange(InOutImage, OutImage)
907   Возвращает DesiredSize
910 Возвращает SrcSize
```

<a id="sym-957434"></a>

## FMeshMergeUtilities::MergeFlattenedMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 913 · function

```
void FMeshMergeUtilities::MergeFlattenedMaterials(TArray<struct FFlattenMaterial> & InMaterialList,int32 InGutter,FFlattenMaterial & OutMergedMaterial,TArray<FUVOffsetScalePair> & OutUVTransforms) const
```

AST · строки 913–1031

```
916 Вызывает OutUVTransforms.SetNumZeroed(InMaterialList.Num())
918 Объявляет — const int32 AtlasGridSize = FMath::CeilToInt(FMath::Sqrt(static_cast<float>(InMaterialList.Num())));
919 Записывает в OutMergedMaterial.EmissiveScale значение FlattenEmissivescale(InMaterialList)
921 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++PropertyIndex)
923   Объявляет — const EFlattenMaterialProperties Property = (EFlattenMaterialProperties)PropertyIndex;
924   Если (OutMergedMaterial.ShouldGenerateDataForProperty(Property))
926     Объявляет — const FIntPoint AtlasTextureSize = OutMergedMaterial.GetPropertySize(Property);
927     Объявляет — const FIntPoint ExportTextureSize = AtlasTextureSize / AtlasGridSize;
928     Объявляет — const int32 AtlasNumSamples = AtlasTextureSize.X*AtlasTextureSize.Y;
929     Вызывает check(OutMergedMaterial.GetPropertySize(Property) == AtlasTextureSize)
930     Объявляет — TArray<FColor>& Samples = OutMergedMaterial.GetPropertySamples(Property);
931     Вызывает Samples.SetNumUninitialized(AtlasNumSamples)
934     Перебор — for(FColor& SampleColor : Samples)
936       Записывает в SampleColor значение FColor(255, 0, 255)
941 Объявляет — int32 AtlasRowIdx = 0;
942 Объявляет — int32 AtlasColIdx = 0;
943 Объявляет — FIntPoint Gutter(InGutter, InGutter);
944 Объявляет — FIntPoint DoubleGutter(InGutter * 2, InGutter * 2);
945 Объявляет — FIntPoint GlobalAtlasTargetPos = Gutter;
947 Объявляет — bool bSamplesWritten[(uint32)EFlattenMaterialProperties::NumFlattenMaterialProperties];
948 Вызывает FMemory::Memset(bSamplesWritten, 0)
951 Объявляет — const FIntPoint GlobalAtlasTextureSize = OutMergedMaterial.GetPropertySize(EFlattenMaterialProperties::Diffuse);
952 Объявляет — const FIntPoint GlobalExportTextureSize = (GlobalAtlasTextureSize / AtlasGridSize) - DoubleGutter;
953 Объявляет — const FIntPoint GlobalExportEntrySize = (GlobalAtlasTextureSize / AtlasGridSize);
956 Цикл — for (int32 MatIdx = 0; MatIdx < InMaterialList.Num(); ++MatIdx)
958   Объявляет — FFlattenMaterial& FlatMaterial = InMaterialList[MatIdx];
959   Обновляет OutMergedMaterial.bTwoSided операцией |= с FlatMaterial.bTwoSided
960   Записывает в OutMergedMaterial.bDitheredLODTransition значение FlatMaterial.bDitheredLODTransition
962   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++PropertyIndex)
964     Объявляет — const EFlattenMaterialProperties Property = (EFlattenMaterialProperties)PropertyIndex;
965     Объявляет — const FIntPoint PropertyTextureSize = OutMergedMaterial.GetPropertySize(Property);
966     Объявляет — const int32 NumPropertySamples = PropertyTextureSize.X*PropertyTextureSize.Y;
968     Объявляет — const FIntPoint PropertyAtlasTextureSize = (PropertyTextureSize / AtlasGridSize) - DoubleGutter;
969     Объявляет — const FIntPoint PropertyAtlasEntrySize = (PropertyTextureSize / AtlasGridSize);
970     Объявляет — const FIntPoint AtlasTargetPos((AtlasColIdx * PropertyAtlasEntrySize.X) + InGutter, (AtlasRowIdx * PropertyAtlasEntrySize.Y) + InGutter);
972     Если (OutMergedMaterial.ShouldGenerateDataForProperty(Property) && FlatMaterial.DoesPropertyContainData(Property))
974       Объявляет — TArray<FColor>& SourceSamples = FlatMaterial.GetPropertySamples(Property);
975       Объявляет — TArray<FColor>& TargetSamples = OutMergedMaterial.GetPropertySamples(Property);
976       Если (FlatMaterial.IsPropertyConstant(Property))
978         Вызывает SetTextureRect(SourceSamples[0], PropertyAtlasTextureSize, TargetSamples.GetData(), PropertyTextureSize, AtlasTargetPos)
980       Иначе
982         Объявляет — FIntPoint PropertySize = FlatMaterial.GetPropertySize(Property);
983         Записывает в PropertySize значение ConditionalImageResize(PropertySize, PropertyAtlasTextureSize, SourceSamples, false)
984         Вызывает CopyTextureRect(SourceSamples.GetData(), PropertyAtlasTextureSize, TargetSamples.GetData(), PropertyTextureSize, AtlasTargetPos)
985         Вызывает FlatMaterial.SetPropertySize(Property, PropertySize)
988       Обновляет bSamplesWritten[PropertyIndex] операцией |= с true
992   Вызывает check(OutUVTransforms.IsValidIndex(MatIdx))
995   Записывает в OutUVTransforms[MatIdx].Key значение FVector2D( (float)GlobalAtlasTargetPos.X / GlobalAtlasTextureSize.X, (float)GlobalAtlasTargetPos.Y / GlobalAtlasTextureSize.Y)
1000   Записывает в OutUVTransforms[MatIdx].Value значение FVector2D( (float)GlobalExportTextureSize.X / GlobalAtlasTextureSize.X, (float)GlobalExportTextureSize.Y / GlobalAtlasTextureSize.Y)
1004   Операция — AtlasColIdx++
1005   Если (AtlasColIdx >= AtlasGridSize)
1007     Записывает в AtlasColIdx значение 0
1008     Операция — AtlasRowIdx++
1011   Записывает в GlobalAtlasTargetPos значение FIntPoint((AtlasColIdx * GlobalExportEntrySize.X) + InGutter, (AtlasRowIdx * GlobalExportEntrySize.Y) + InGutter)
1015 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++PropertyIndex)
1017   Объявляет — EFlattenMaterialProperties Property = (EFlattenMaterialProperties)PropertyIndex;
1018   Если (!bSamplesWritten[PropertyIndex])
1020     Вызывает OutMergedMaterial.GetPropertySamples(Property).Empty()
1021     Вызывает OutMergedMaterial.SetPropertySize(Property, FIntPoint(0, 0))
1023   Иначе
1026     Объявляет — const FIntPoint PropertySize = OutMergedMaterial.GetPropertySize(Property);
1027     Вызывает FMaterialBakingHelpers::PerformUVBorderSmear(OutMergedMaterial.GetPropertySamples(Property), PropertySize.X, PropertySize.Y)
```

<a id="sym-957435"></a>

## FMeshMergeUtilities::FlattenBinnedMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1033 · function

```
void FMeshMergeUtilities::FlattenBinnedMaterials(TArray<struct FFlattenMaterial> & InMaterialList,const TArray<FBox2D> & InMaterialBoxes,int32 InGutter,bool bCopyOnlyMaskedPixels,FFlattenMaterial & OutMergedMaterial,TArray<FUVOffsetScalePair> & OutUVTransforms) const
```

AST · строки 1033–1106

```
1036 Вызывает OutUVTransforms.SetNumZeroed(InMaterialList.Num())
1039 Записывает в OutMergedMaterial.EmissiveScale значение FlattenEmissivescale(InMaterialList)
1042 Цикл — for (int32 Index = 0; Index < (int32)EFlattenMaterialProperties::NumFlattenMaterialProperties; ++Index)
1044   Объявляет — const EFlattenMaterialProperties Property = (EFlattenMaterialProperties)Index;
1045   Объявляет — const FIntPoint& OutTextureSize = OutMergedMaterial.GetPropertySize(Property);
1046   Если (OutTextureSize != FIntPoint::ZeroValue)
1048     Объявляет — TArray<FColor>& OutSamples = OutMergedMaterial.GetPropertySamples(Property);
1049     Вызывает OutSamples.Reserve(OutTextureSize.X * OutTextureSize.Y)
1050     Вызывает OutSamples.SetNumUninitialized(OutTextureSize.X * OutTextureSize.Y)
1053     Перебор — for(FColor& SampleColor : OutSamples)
1055       Записывает в SampleColor значение FColor(255, 0, 255)
1058     Объявляет — FVector2D Gutter2D((float)InGutter, (float)InGutter);
1059     Объявляет — bool bMaterialsWritten = false;
1060     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < InMaterialList.Num(); ++MaterialIndex)
1063       Объявляет — FFlattenMaterial& FlatMaterial = InMaterialList[MaterialIndex];
1064       Обновляет OutMergedMaterial.bDitheredLODTransition операцией |= с FlatMaterial.bDitheredLODTransition
1065       Обновляет OutMergedMaterial.bTwoSided операцией |= с FlatMaterial.bTwoSided
1067       Если (FlatMaterial.DoesPropertyContainData(Property))
1069         Объявляет — const FBox2D MaterialBox = InMaterialBoxes[MaterialIndex];
1070         Объявляет — const FIntPoint& InputSize = FlatMaterial.GetPropertySize(Property);
1071         Объявляет — TArray<FColor>& InputSamples = FlatMaterial.GetPropertySamples(Property);
1074         Объявляет — FIntPoint OutputSize = FIntPoint((OutTextureSize.X * MaterialBox.GetSize().X) - (InGutter * 2), (OutTextureSize.Y * MaterialBox.GetSize().Y) - (InGutter * 2));
1075         Вызывает ConditionalImageResize(InputSize, OutputSize, InputSamples, false)
1078         Объявляет — FIntPoint OutputPosition = FIntPoint((OutTextureSize.X * MaterialBox.Min.X) + InGutter, (OutTextureSize.Y * MaterialBox.Min.Y) + InGutter);
1079         Вызывает CopyTextureRect(InputSamples.GetData(), OutputSize, OutSamples.GetData(), OutTextureSize, OutputPosition, bCopyOnlyMaskedPixels)
1082         Если (Index == 0)
1084           Объявляет — FUVOffsetScalePair& UVTransform = OutUVTransforms[MaterialIndex];
1085           Записывает в UVTransform.Key значение MaterialBox.Min + (Gutter2D / FVector2D(OutTextureSize))
1086           Записывает в UVTransform.Value значение MaterialBox.GetSize() - ((Gutter2D * 2.0f) / FVector2D(OutTextureSize))
1089         Записывает в bMaterialsWritten значение true
1093     Если (!bMaterialsWritten)
1095       Вызывает OutSamples.Empty()
1096       Вызывает OutMergedMaterial.SetPropertySize(Property, FIntPoint(0, 0))
1098     Иначе
1101       Объявляет — const FIntPoint PropertySize = OutMergedMaterial.GetPropertySize(Property);
1102       Вызывает FMaterialBakingHelpers::PerformUVBorderSmear(OutSamples, PropertySize.X, PropertySize.Y)
```

<a id="sym-957436"></a>

## FMeshMergeUtilities::FlattenEmissivescale

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1109 · function

```
float FMeshMergeUtilities::FlattenEmissivescale(TArray<struct FFlattenMaterial> & InMaterialList) const
```

AST · строки 1109–1152

```
1112 Объявляет — float MaxScale = 0.0f;
1113 Перебор — for (const FFlattenMaterial& Material : InMaterialList)
1115   Записывает в MaxScale значение FMath::Max(MaxScale, Material.EmissiveScale)
1119 Объявляет — const float Multiplier = 1.0f / MaxScale;
1120 Объявляет — const int32 NumThreads = [&]() { return FPlatformProcess::SupportsMultithreading() ? FPlatformMisc::NumberOfCores() : 1; }();
1125 Объявляет — const int32 MaterialsPerThread = FMath::CeilToInt((float)InMaterialList.Num() / (float)NumThreads);
1126 Вызывает ParallelFor(NumThreads, [&InMaterialList, MaterialsPerThread, Multiplier, MaxScale] (int32 Index) { int32 StartIndex = FMath::CeilToInt((float)Index * (float)MaterialsPerThread); const int32 EndIndex = FMath::Min(FMath::CeilToInt((float)(Index + 1) * (float)MaterialsPerThread), InMaterialList.Num()); for (; StartIndex < EndIndex; ++StartIndex) { FFlattenMaterial& Material = InMaterialList[StartIndex]; if (Material.EmissiveScale != MaxScale) { for (FColor& Sample : Material.GetPropertySamples(EFlattenMaterialProperties::Emissive)) { if (Sample != FColor::Magenta) { Sample.R = Sample.R * Multiplier; Sample.G = Sample.G * Multiplier; Sample.B = Sample.B * Multiplier; Sample.A = Sample.A * Multiplier; } } } } }, NumThreads == 1)
1151 Возвращает MaxScale
```

<a id="sym-957437"></a>

## FMeshMergeUtilities::FlattenEmissivescale::__anon522e44360702

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1121 · function

```
FMeshMergeUtilities::FlattenEmissivescale::__anon522e44360702()
```

Лямбда AST · строки 1121–1123

```
1120 Захват лямбды — [&]
1122 Возвращает FPlatformProcess::SupportsMultithreading() ? FPlatformMisc::NumberOfCores() : 1
```

<a id="sym-957438"></a>

## FMeshMergeUtilities::FlattenEmissivescale::__anon522e44360802

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1128 · function

```
FMeshMergeUtilities::FlattenEmissivescale::__anon522e44360802(int32 Index)
```

Лямбда AST · строки 1128–1149

```
1126 Захват лямбды — [&InMaterialList, MaterialsPerThread, Multiplier, MaxScale]
1129 Объявляет — int32 StartIndex = FMath::CeilToInt((float)Index * (float)MaterialsPerThread);
1130 Объявляет — const int32 EndIndex = FMath::Min(FMath::CeilToInt((float)(Index + 1) * (float)MaterialsPerThread), InMaterialList.Num());
1132 Цикл — for (; StartIndex < EndIndex; ++StartIndex)
1134   Объявляет — FFlattenMaterial& Material = InMaterialList[StartIndex];
1135   Если (Material.EmissiveScale != MaxScale)
1137     Перебор — for (FColor& Sample : Material.GetPropertySamples(EFlattenMaterialProperties::Emissive))
1139       Если (Sample != FColor::Magenta)
1141         Записывает в Sample.R значение Sample.R * Multiplier
1142         Записывает в Sample.G значение Sample.G * Multiplier
1143         Записывает в Sample.B значение Sample.B * Multiplier
1144         Записывает в Sample.A значение Sample.A * Multiplier
```

<a id="sym-957439"></a>

## GetCustomTextureCoordinates

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1154 · function

```
TArray<FVector2D> GetCustomTextureCoordinates(const FMeshDescription & InMeshDescription,const UStaticMesh * InStaticMesh,const FMeshProxySettings & InMeshProxySettings)
```

AST · строки 1154–1188

```
1156 Объявляет — TArray<FVector2D> CustomTextureCoordinates;
1158 Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(InMeshDescription).GetVertexInstanceUVs();
1161 Объявляет — const int32 LightMapCoordinateIndex = InStaticMesh->GetLightMapCoordinateIndex();
1162 Если (InMeshProxySettings.bReuseMeshLightmapUVs && LightMapCoordinateIndex > 0 && VertexInstanceUVs.GetNumElements() > 0 && VertexInstanceUVs.GetNumChannels() > LightMapCoordinateIndex)
1167   Перебор — for (const FVertexInstanceID VertexInstanceID : InMeshDescription.VertexInstances().GetElementIDs())
1169     Вызывает CustomTextureCoordinates.Add(FVector2D(VertexInstanceUVs.Get(VertexInstanceID, LightMapCoordinateIndex)))
1172 Иначе
1174   Объявляет — FStaticMeshOperations::FGenerateUVOptions GenerateUVOptions;
1175   Записывает в GenerateUVOptions.TextureResolution значение InMeshProxySettings.MaterialSettings.TextureSize.GetMax()
1176   Записывает в GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes значение false
1177   Записывает в GenerateUVOptions.UVMethod значение GetUVGenerationMethodToUse()
1179   Объявляет — bool bSuccess = FStaticMeshOperations::GenerateUV(InMeshDescription, GenerateUVOptions, CustomTextureCoordinates);
1180   Если (!bSuccess)
1182     Вызывает UE_LOGF(LogMeshMerging, Warning, "GenerateUV: Failed to pack UVs for static mesh \"%ls\" (num triangles = %d, texture resolution = %d).", *InStaticMesh->GetName(), InMeshDescription.Triangles().Num(), InMeshProxySettings.MaterialSettings.TextureSize.GetMax())
1183     Вызывает CustomTextureCoordinates.Empty()
1187 Возвращает CustomTextureCoordinates
```

<a id="sym-957440"></a>

## FProxyMeshDescriptor::FProxyMeshDescriptor

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1193 · function

```
FProxyMeshDescriptor::FProxyMeshDescriptor(const UStaticMeshComponent * StaticMeshComponent,int32 LODIndex)
```

AST · строки 1193–1219

```
1194 Инициализирует — : LODIndex(LODIndex) , LightMapIndex(INDEX_NONE)
1197 Вызывает ISMDescriptor.InitFrom(StaticMeshComponent, false)
1200 Если (StaticMeshComponent->LODData.IsValidIndex(0))
1202   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[0];
1203   Объявляет — const FMeshMapBuildData* MeshMapBuildData = StaticMeshComponent->GetMeshMapBuildData(ComponentLODInfo);
1204   Если (MeshMapBuildData)
1206     Записывает в LightMap значение MeshMapBuildData->LightMap
1207     Записывает в LightMapIndex значение StaticMeshComponent->GetStaticMesh()->GetLightMapCoordinateIndex()
1211 Записывает в Hash значение ISMDescriptor.ComputeHash()
1212 Записывает в Hash значение FCrc::TypeCrc32(LODIndex, Hash)
1214 Если (LightMapIndex != INDEX_NONE)
1216   Записывает в Hash значение FCrc::TypeCrc32(LightMap.GetReference(), Hash)
1217   Записывает в Hash значение FCrc::TypeCrc32(LightMapIndex, Hash)
```

<a id="sym-957441"></a>

## FProxyMeshDescriptor::operator ==

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1221 · function

```
bool FProxyMeshDescriptor::operator ==(const FProxyMeshDescriptor & InOther) const
```

AST · строки 1221–1228

```
1223 Возвращает Hash == InOther.Hash && LODIndex == InOther.LODIndex && LightMap == InOther.LightMap && LightMapIndex == InOther.LightMapIndex && ISMDescriptor == InOther.ISMDescriptor
```

<a id="sym-957442"></a>

## FProxyMeshDescriptor::GetLODIndex

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1230 · function

```
int32 FProxyMeshDescriptor::GetLODIndex() const
```

AST · строки 1230–1230

```
1230 Возвращает LODIndex
```

<a id="sym-957443"></a>

## FProxyMeshDescriptor::GetLightMap

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1231 · function

```
FLightMapRef FProxyMeshDescriptor::GetLightMap() const
```

AST · строки 1231–1231

```
1231 Возвращает LightMap
```

<a id="sym-957444"></a>

## FProxyMeshDescriptor::GetLightMapIndex

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1232 · function

```
int32 FProxyMeshDescriptor::GetLightMapIndex() const
```

AST · строки 1232–1232

```
1232 Возвращает LightMapIndex
```

<a id="sym-957445"></a>

## FProxyMeshDescriptor::GetStaticMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1234 · function

```
UStaticMesh * FProxyMeshDescriptor::GetStaticMesh() const
```

AST · строки 1234–1234

```
1234 Возвращает ISMDescriptor.StaticMesh
```

<a id="sym-957446"></a>

## FProxyMeshDescriptor::IsValid

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1236 · function

```
bool FProxyMeshDescriptor::IsValid() const
```

AST · строки 1236–1236

```
1236 Возвращает !MeshDescription.IsEmpty()
```

<a id="sym-957447"></a>

## FProxyMeshDescriptor::GetMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1238 · function

```
const FMeshDescription & FProxyMeshDescriptor::GetMeshDescription() const
```

Границы Ctags · строки 1238–1241

```
1240 Возвращает MeshDescription
```

<a id="sym-957448"></a>

## FProxyMeshDescriptor::GetCustomTextureCoordinates

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1243 · function

```
const TArray<FVector2D> & FProxyMeshDescriptor::GetCustomTextureCoordinates() const
```

Границы Ctags · строки 1243–1246

```
1245 Возвращает CustomTextureCoordinates
```

<a id="sym-957449"></a>

## FProxyMeshDescriptor::PrepareMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1248 · function

```
void FProxyMeshDescriptor::PrepareMeshDescription(const FMeshProxySettings & InMeshProxySettings)
```

AST · строки 1248–1262

```
1250 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareMeshDescription)
1253 Вызывает FStaticMeshAttributes(MeshDescription).Register()
1254 Вызывает FMeshMergeHelpers::RetrieveMesh(ISMDescriptor.StaticMesh, LODIndex, MeshDescription)
1256 Записывает в CustomTextureCoordinates значение ::GetCustomTextureCoordinates(MeshDescription, ISMDescriptor.StaticMesh, InMeshProxySettings)
1257 Если (CustomTextureCoordinates.IsEmpty())
1260   Вызывает MeshDescription.Empty()
```

<a id="sym-957450"></a>

## ScaleTextureCoordinatesToBox

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1277 · function

```
void ScaleTextureCoordinatesToBox(const FBox2D & Box,TArray<FVector2D> & InOutTextureCoordinates)
```

AST · строки 1277–1287

```
1279 Объявляет — const FBox2D CoordinateBox(InOutTextureCoordinates);
1280 Объявляет — const FVector2D CoordinateRange = CoordinateBox.GetSize();
1281 Объявляет — const FVector2D Offset = CoordinateBox.Min + Box.Min;
1282 Объявляет — const FVector2D Scale = Box.GetSize() / CoordinateRange;
1283 Перебор — for (FVector2D& Coordinate : InOutTextureCoordinates)
1285   Записывает в Coordinate значение (Coordinate - Offset) * Scale
```

<a id="sym-957451"></a>

## GatherGeometry

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1297 · function

```
TArray<FInstancedMeshDescriptionData> GatherGeometry(const TArray<UStaticMeshComponent * > & InStaticMeshComponents,const FMeshProxySettings & InMeshProxySettings,TArray<FProxyMeshDescriptor> & InDescriptors,const TArray<TArray<int32>> & InMeshesToMergePerDescriptor,const TArray<int32> & InMeshesToMeshDescriptor,FGetMeshLODFunc InGetMeshLODFunc,int32 & OutSummedLightmapPixels)
```

AST · строки 1297–1438

```
1299 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::GatherGeometry)
1301 Объявляет — TArray<FMeshDescription> TempDescriptionData;
1302 Вызывает TempDescriptionData.SetNum(InStaticMeshComponents.Num())
1304 Объявляет — TAtomic<int32> SummedLightmapPixels(0);
1306 Объявляет — TArray<FInstancedMeshDescriptionData> MeshesDescriptions;
1307 Вызывает MeshesDescriptions.SetNum(InDescriptors.Num())
1312 Если (InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1314   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UniqueUVs)
1315   Вызывает ParallelFor(InDescriptors.Num(), [&InDescriptors, &InMeshProxySettings](uint32 Index) { InDescriptors[Index].PrepareMeshDescription(InMeshProxySettings); })
1323 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherGeometryFromComponents)
1324 Вызывает ParallelFor(InStaticMeshComponents.Num(), [InStaticMeshComponents, &InGetMeshLODFunc, InDescriptors, InMeshesToMeshDescriptor, InMeshProxySettings, &TempDescriptionData, &SummedLightmapPixels](uint32 Index) { TRACE_CPUPROFILER_EVENT_SCOPE(GatherGeometryFromComponent); const UStaticMeshComponent* StaticMeshComponent = InStaticMeshComponents[Index]; FMeshDescription& MeshDescription = TempDescriptionData[Index]; // Retrieve meshes if (!InMeshProxySettings.bGroupIdenticalMeshesForBaking || !InDescriptors[InMeshesToMeshDescriptor[Index]].IsValid()) { const int32 LODIndex = InGetMeshLODFunc(StaticMeshComponent); static const bool bPropagateVertexColours = true; // Retrieve mesh data in FMeshDescription form FStaticMeshAttributes(MeshDescription).Register(); FMeshMergeHelpers::RetrieveMesh(StaticMeshComponent, LODIndex, MeshDescription, bPropagateVertexColours); } else { MeshDescription = InDescriptors[InMeshesToMeshDescriptor[Index]].GetMeshDescription(); if (!InMeshProxySettings.bGroupIdenticalMeshesForBaking) { FStaticMeshOperations::ApplyTransform(MeshDescription, StaticMeshComponent->GetComponentTransform()); } } // If the component is an ISMC then we need to duplicate the vertex data int32 NumInstances = 1; if (const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent)) { if (!InMeshProxySettings.bGroupIdenticalMeshesForBaking) { FMeshMergeHelpers::ExpandInstances(InstancedStaticMeshComponent, MeshDescription); } NumInstances = InstancedStaticMeshComponent->PerInstanceSMData.Num(); } int32 LightMapWidth, LightMapHeight; StaticMeshComponent->GetLightMapResolution(LightMapWidth, LightMapHeight); // Make sure we at least have some lightmap space allocated in case the static mesh is set up with invalid input SummedLightmapPixels += FMath::Max(16, LightMapHeight * LightMapWidth * NumInstances); }, EParallelForFlags::Unbalanced)
1372 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AppendMeshes)
1373 Объявляет — FStaticMeshOperations::FAppendSettings AppendSettings;
1374 Цикл — for (int32 ChannelIdx = 0; ChannelIdx < FStaticMeshOperations::FAppendSettings::MAX_NUM_UV_CHANNELS; ++ChannelIdx)
1376   Записывает в AppendSettings.bMergeUVChannels[ChannelIdx] значение true
1379 Вызывает ParallelFor(InDescriptors.Num(), [&MeshesDescriptions, &InMeshesToMergePerDescriptor, &InStaticMeshComponents, &TempDescriptionData, &AppendSettings, &InMeshProxySettings](uint32 Index) { TRACE_CPUPROFILER_EVENT_SCOPE(AppendMeshes); FMeshDescription* TargetMeshDescription = new FMeshDescription(); FStaticMeshAttributes(*TargetMeshDescription).Register(); // When using this option, do not expand the instances, but rather send their transforms to the ProxyLOD tool if (InMeshProxySettings.bGroupIdenticalMeshesForBaking) { TArray<FTransform> InstancesTransforms; for (int32 Idx : InMeshesToMergePerDescriptor[Index]) { UStaticMeshComponent* StaticMeshComponent = InStaticMeshComponents[Idx]; if (InMeshProxySettings.bGroupIdenticalMeshesForBaking) { FTransform ComponentTransform = StaticMeshComponent->GetComponentTransform(); if (const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent)) { for (const FInstancedStaticMeshInstanceData& InstanceData : InstancedStaticMeshComponent->PerInstanceSMData) { InstancesTransforms.Add(FTransform(InstanceData.Transform) * ComponentTransform); } } else { InstancesTransforms.Add(ComponentTransform); } } } if (!InMeshesToMergePerDescriptor[Index].IsEmpty()) { *TargetMeshDescription = TempDescriptionData[InMeshesToMergePerDescriptor[Index][0]]; } MeshesDescriptions[Index].InstancesTransforms = MoveTemp(InstancesTransforms); } else { TArray<const FMeshDescription*> SourceMeshDescriptions; SourceMeshDescriptions.Reserve(InMeshesToMergePerDescriptor[Index].Num()); for (int32 TempIdx : InMeshesToMergePerDescriptor[Index]) { SourceMeshDescriptions.Add(&TempDescriptionData[TempIdx]); } FStaticMeshOperations::AppendMeshDescriptions(SourceMeshDescriptions, *TargetMeshDescription, AppendSettings); } MeshesDescriptions[Index].MeshDescription = TargetMeshDescription; }, EParallelForFlags::Unbalanced)
1435 Записывает в OutSummedLightmapPixels значение SummedLightmapPixels
1437 Возвращает MeshesDescriptions
```

<a id="sym-957452"></a>

## GatherGeometry::__anon522e44360902

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1316 · function

```
GatherGeometry::__anon522e44360902(uint32 Index)
```

Лямбда AST · строки 1316–1318

```
1315 Захват лямбды — [&InDescriptors, &InMeshProxySettings]
1317 Вызывает InDescriptors[Index].PrepareMeshDescription(InMeshProxySettings)
```

<a id="sym-957453"></a>

## GatherGeometry::__anon522e44360a02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1325 · function

```
GatherGeometry::__anon522e44360a02(uint32 Index)
```

Лямбда AST · строки 1325–1367

```
1324 Захват лямбды — [InStaticMeshComponents, &InGetMeshLODFunc, InDescriptors, InMeshesToMeshDescriptor, InMeshProxySettings, &TempDescriptionData, &SummedLightmapPixels]
1326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GatherGeometryFromComponent)
1327 Объявляет — const UStaticMeshComponent* StaticMeshComponent = InStaticMeshComponents[Index];
1329 Объявляет — FMeshDescription& MeshDescription = TempDescriptionData[Index];
1332 Если (!InMeshProxySettings.bGroupIdenticalMeshesForBaking || !InDescriptors[InMeshesToMeshDescriptor[Index]].IsValid())
1334   Объявляет — const int32 LODIndex = InGetMeshLODFunc(StaticMeshComponent);
1335   Объявляет — static const bool bPropagateVertexColours = true;
1338   Вызывает FStaticMeshAttributes(MeshDescription).Register()
1339   Вызывает FMeshMergeHelpers::RetrieveMesh(StaticMeshComponent, LODIndex, MeshDescription, bPropagateVertexColours)
1341 Иначе
1343   Записывает в MeshDescription значение InDescriptors[InMeshesToMeshDescriptor[Index]].GetMeshDescription()
1345   Если (!InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1347     Вызывает FStaticMeshOperations::ApplyTransform(MeshDescription, StaticMeshComponent->GetComponentTransform())
1352 Объявляет — int32 NumInstances = 1;
1353 Если (const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent))
1355   Если (!InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1357     Вызывает FMeshMergeHelpers::ExpandInstances(InstancedStaticMeshComponent, MeshDescription)
1360   Записывает в NumInstances значение InstancedStaticMeshComponent->PerInstanceSMData.Num()
1363 Объявляет — int32 LightMapWidth, LightMapHeight;
1364 Вызывает StaticMeshComponent->GetLightMapResolution(LightMapWidth, LightMapHeight)
1366 Обновляет SummedLightmapPixels операцией += с FMath::Max(16, LightMapHeight * LightMapWidth * NumInstances)
```

<a id="sym-957454"></a>

## GatherGeometry::__anon522e44360b02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1380 · function

```
GatherGeometry::__anon522e44360b02(uint32 Index)
```

Лямбда AST · строки 1380–1432

```
1379 Захват лямбды — [&MeshesDescriptions, &InMeshesToMergePerDescriptor, &InStaticMeshComponents, &TempDescriptionData, &AppendSettings, &InMeshProxySettings]
1381 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AppendMeshes)
1382 Объявляет — FMeshDescription* TargetMeshDescription = new FMeshDescription();
1383 Вызывает FStaticMeshAttributes(*TargetMeshDescription).Register()
1386 Если (InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1388   Объявляет — TArray<FTransform> InstancesTransforms;
1390   Перебор — for (int32 Idx : InMeshesToMergePerDescriptor[Index])
1392     Объявляет — UStaticMeshComponent* StaticMeshComponent = InStaticMeshComponents[Idx];
1394     Если (InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1396       Объявляет — FTransform ComponentTransform = StaticMeshComponent->GetComponentTransform();
1398       Если (const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(StaticMeshComponent))
1400         Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : InstancedStaticMeshComponent->PerInstanceSMData)
1402           Вызывает InstancesTransforms.Add(FTransform(InstanceData.Transform) * ComponentTransform)
1405       Иначе
1407         Вызывает InstancesTransforms.Add(ComponentTransform)
1412   Если (!InMeshesToMergePerDescriptor[Index].IsEmpty())
1414     Записывает в *TargetMeshDescription значение TempDescriptionData[InMeshesToMergePerDescriptor[Index][0]]
1417   Записывает в MeshesDescriptions[Index].InstancesTransforms значение MoveTemp(InstancesTransforms)
1419 Иначе
1421   Объявляет — TArray<const FMeshDescription*> SourceMeshDescriptions;
1422   Вызывает SourceMeshDescriptions.Reserve(InMeshesToMergePerDescriptor[Index].Num())
1423   Перебор — for (int32 TempIdx : InMeshesToMergePerDescriptor[Index])
1425     Вызывает SourceMeshDescriptions.Add(&TempDescriptionData[TempIdx])
1428   Вызывает FStaticMeshOperations::AppendMeshDescriptions(SourceMeshDescriptions, *TargetMeshDescription, AppendSettings)
1431 Записывает в MeshesDescriptions[Index].MeshDescription значение TargetMeshDescription
```

<a id="sym-957455"></a>

## PrepareBakingMeshes

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1440 · function

```
TArray<FMeshData> PrepareBakingMeshes(const struct FMeshProxySettings & InMeshProxySettings,const TArray<FProxyMeshDescriptor> & InDescriptors,TArray<FInstancedMeshDescriptionData> InMeshDescriptionData)
```

AST с фрагментами · строки 1440–1489

```
1442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PrepareBakingMeshes)
1444 Вызывает check(InDescriptors.Num() == InMeshDescriptionData.Num())
1446 Объявляет — TArray<FMeshData> MeshData;
1447 Вызывает MeshData.SetNum(InDescriptors.Num())
1450 Вызывает check(IsInGameThread())
1451 Цикл — for (int32 MeshIndex = 0; MeshIndex < InDescriptors.Num(); ++MeshIndex)
1453   Если (InDescriptors[MeshIndex].GetLightMapIndex() != INDEX_NONE)
1455     Записывает в MeshData[MeshIndex].LightMap значение InDescriptors[MeshIndex].GetLightMap()
1456     Записывает в MeshData[MeshIndex].LightMapIndex значение InDescriptors[MeshIndex].GetLightMapIndex()
1461 Вызывает ParallelFor(InDescriptors.Num(), [&MeshData, &InDescriptors, &InMeshDescriptionData, &InMeshProxySettings](uint32 MeshIndex) { const FProxyMeshDescriptor& MeshDescriptor = InDescriptors[MeshIndex]; FMeshData& MeshSettings = MeshData[MeshIndex]; MeshSettings.TextureCoordinateBox = FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f)); if (InMeshProxySettings.bGroupIdenticalMeshesForBaking) { // Grouping by identical meshes, the UVs should have already been setup MeshSettings.MeshDescription = &MeshDescriptor.GetMeshDescription(); MeshSettings.CustomTextureCoordinates = MeshDescriptor.GetCustomTextureCoordinates(); } else { FMeshDescription& MeshDescription = *InMeshDescriptionData[MeshIndex].MeshDescription; MeshSettings.MeshDescription = &MeshDescription; MeshSettings.CustomTextureCoordinates = GetCustomTextureCoordinates(MeshDescription, MeshDescriptor.GetStaticMesh(), InMeshProxySettings); } if (MeshSettings.CustomTextureCoordinates.IsEmpty()) { MeshSettings.MeshDescription = nullptr; MeshSettings.TextureCoordinateIndex = 0; } })
1488 Возвращает MeshData
```

<a id="sym-957456"></a>

## PrepareBakingMeshes::__anon522e44360c02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1462 · function

```
PrepareBakingMeshes::__anon522e44360c02(uint32 MeshIndex)
```

Лямбда AST · строки 1462–1486

```
1461 Захват лямбды — [&MeshData, &InDescriptors, &InMeshDescriptionData, &InMeshProxySettings]
1463 Объявляет — const FProxyMeshDescriptor& MeshDescriptor = InDescriptors[MeshIndex];
1465 Объявляет — FMeshData& MeshSettings = MeshData[MeshIndex];
1466 Записывает в MeshSettings.TextureCoordinateBox значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
1468 Если (InMeshProxySettings.bGroupIdenticalMeshesForBaking)
1471   Записывает в MeshSettings.MeshDescription значение &MeshDescriptor.GetMeshDescription()
1472   Записывает в MeshSettings.CustomTextureCoordinates значение MeshDescriptor.GetCustomTextureCoordinates()
1474 Иначе
1476   Объявляет — FMeshDescription& MeshDescription = *InMeshDescriptionData[MeshIndex].MeshDescription;
1477   Записывает в MeshSettings.MeshDescription значение &MeshDescription
1478   Записывает в MeshSettings.CustomTextureCoordinates значение GetCustomTextureCoordinates(MeshDescription, MeshDescriptor.GetStaticMesh(), InMeshProxySettings)
1481 Если (MeshSettings.CustomTextureCoordinates.IsEmpty())
1483   Записывает в MeshSettings.MeshDescription значение nullptr
1484   Записывает в MeshSettings.TextureCoordinateIndex значение 0
```

<a id="sym-957457"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1491 · function

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync,const float ScreenSize) const
```

Передаёт управление CreateProxyMesh с аргументами InActors, InMeshProxySettings, GEngine->DefaultFlattenMaterial, InOuter, InProxyBasePackageName, InGuid, InProxyCreatedDelegate, bAllowAsync, ScreenSize. Сам вызов записан как отдельная инструкция.

AST · строки 1491–1494

```
1493 Вызывает CreateProxyMesh(InActors, InMeshProxySettings, GEngine->DefaultFlattenMaterial, InOuter, InProxyBasePackageName, InGuid, InProxyCreatedDelegate, bAllowAsync, ScreenSize)
```

<a id="sym-957458"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1496 · function

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InStaticMeshComps,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync,const float ScreenSize) const
```

Передаёт управление CreateProxyMesh с аргументами InStaticMeshComps, InMeshProxySettings, GEngine->DefaultFlattenMaterial, InOuter, InProxyBasePackageName, InGuid, InProxyCreatedDelegate, bAllowAsync, ScreenSize. Сам вызов записан как отдельная инструкция.

AST · строки 1496–1499

```
1498 Вызывает CreateProxyMesh(InStaticMeshComps, InMeshProxySettings, GEngine->DefaultFlattenMaterial, InOuter, InProxyBasePackageName, InGuid, InProxyCreatedDelegate, bAllowAsync, ScreenSize)
```

<a id="sym-957459"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1501 · function

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync,const float ScreenSize) const
```

AST · строки 1501–1520

```
1504 Если (InActors.Num() == 0)
1506   Вызывает UE_LOGF(LogMeshMerging, Log, "No actors specified to generate a proxy mesh for")
1507   Завершает вызов без значения
1511 Объявляет — TArray<UStaticMeshComponent*> ComponentsToMerge;
1512 Перебор — for (AActor* Actor : InActors)
1514   Объявляет — TInlineComponentArray<UStaticMeshComponent*> Components;
1515   Вызывает Actor->GetComponents(Components)
1516   Вызывает ComponentsToMerge.Append(Components)
1519 Вызывает CreateProxyMesh(ComponentsToMerge, InMeshProxySettings, InBaseMaterial, InOuter, InProxyBasePackageName, InGuid, InProxyCreatedDelegate, bAllowAsync, ScreenSize)
```

<a id="sym-957460"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1522 · function

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InComponentsToMerge,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync,const float ScreenSize) const
```

AST с фрагментами · строки 1522–2050

```
1525 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::CreateProxyMesh)
1528 Объявляет — IMeshReductionModule& ReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionModule>("MeshReductionInterface");
1531 Если (ReductionModule.GetMeshMergingInterface() == nullptr)
1533   Вызывает UE_LOGF(LogMeshMerging, Error, "No mesh reduction module available. You must enable a plugin that provides that functionality (ex: ProxyLODPlugin)")
1534   Завершает вызов без значения
1538 Если (!InProxyCreatedDelegate.IsBound())
1540   Вызывает UE_LOGF(LogMeshMerging, Warning, "Invalid (unbound) delegate for returning generated proxy mesh")
1541   Завершает вызов без значения
1544 Объявляет — TArray<UStaticMeshComponent*> ComponentsToMerge = InComponentsToMerge;
1547 Вызывает ComponentsToMerge.RemoveAll([](UStaticMeshComponent* Val) { return Val->GetStaticMesh() == nullptr; })
1550 Если (ComponentsToMerge.Num() == 0)
1552   Вызывает UE_LOGF(LogMeshMerging, Log, "No static mesh specified to generate a proxy mesh for")
1554   Объявляет — TArray<UObject*> OutAssetsToSync;
1555   Вызывает InProxyCreatedDelegate.ExecuteIfBound(InGuid, OutAssetsToSync)
1557   Завершает вызов без значения
1562 Если (InOuter == nullptr && FPackageName::IsShortPackageName(InProxyBasePackageName))
1564   Вызывает UE_LOGF(LogMeshMerging, Warning, "Invalid long package name: '%ls'.", *InProxyBasePackageName)
1565   Завершает вызов без значения
1568 Объявляет — FScopedSlowTask SlowTask(100.f, (LOCTEXT("CreateProxyMesh_CreateMesh", "Creating Mesh Proxy")));
1569 Вызывает SlowTask.MakeDialog()
1571 Объявляет — TArray<FRawMeshExt> SourceMeshes;
1572 Объявляет — TMap<FMeshIdAndLOD, TArray<int32>> GlobalMaterialMap;
1574 Объявляет — FBoxSphereBounds::Builder EstimatedBoundsBuilder;
1575 Перебор — for (const UStaticMeshComponent* StaticMeshComponent : ComponentsToMerge)
1577   Обновляет EstimatedBoundsBuilder операцией += с StaticMeshComponent->Bounds
1579 Объявляет — FBoxSphereBounds EstimatedBounds = EstimatedBoundsBuilder;
1581 Объявляет — static const float FOVRad = FMath::DegreesToRadians(45.0f);
1582 Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(FOVRad, 1920, 1080, 0.01f);
1583 Объявляет — FHierarchicalLODUtilitiesModule& HLODModule = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
1584 Объявляет — IHierarchicalLODUtilities* Utilities = HLODModule.GetUtilities();
1585 Объявляет — float EstimatedDistance = Utilities->CalculateDrawDistanceFromScreenSize(EstimatedBounds.SphereRadius, ScreenSize, ProjectionMatrix);
1587 Объявляет — auto SelectLODFunc = [&InMeshProxySettings, &Utilities, EstimatedDistance] (const UStaticMeshComponent* Component) { int32 LODIndex = 0; if (InMeshProxySettings.bCalculateCorrectLODModel) { LODIndex = Utilities->GetLODLevelForScreenSize(Component, Utilities->CalculateScreenSizeFromDrawDistance(Component->Bounds.SphereRadius, ProjectionMatrix, EstimatedDistance)); } return LODIndex; };
1597 Вызывает SlowTask.EnterProgressFrame(5.0f, LOCTEXT("CreateProxyMesh_CollectingMeshes", "Collecting Input Static Meshes"))
1600 Объявляет — TMap<uint32, FMeshDescription*> RawMeshLODs;
1603 Объявляет — TMultiMap<uint32, TPair<uint32, uint32>> MeshSectionToUniqueSection;
1606 Объявляет — TArray<FSectionInfo> UniqueSections;
1607 Объявляет — TMultiMap<uint32, uint32> SectionToMesh;
1609 Объявляет — TArray<const UStaticMeshComponent*> ImposterMeshComponents;
1610 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
1611 Перебор — for (UStaticMeshComponent* StaticMeshComponent : ComponentsToMerge)
1613   Если (StaticMeshComponent->HLODBatchingPolicy != EHLODBatchingPolicy::None)
1615     Вызывает ImposterMeshComponents.Add(StaticMeshComponent)
1617   Иначе
1619     Вызывает StaticMeshComponents.Add(StaticMeshComponent)
1623 Объявляет — TArray<FProxyMeshDescriptor> MeshDescriptors;
1624 Объявляет — TArray<TArray<int32>> MeshesToMergePerDescriptor;
1625 Объявляет — TArray<int32> MeshToMeshDescriptor;
1627 Объявляет — TArray<TArray<FSectionInfo>> GlobalSections;
1629 Вызывает MeshToMeshDescriptor.Reserve(StaticMeshComponents.Num())
1631 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < StaticMeshComponents.Num(); ++ComponentIndex)
1633   Объявляет — const UStaticMeshComponent* StaticMeshComponent = StaticMeshComponents[ComponentIndex];
1635   Объявляет — FProxyMeshDescriptor MeshDescriptor(StaticMeshComponent, SelectLODFunc(StaticMeshComponent));
1637   Объявляет — int32 Index;
1638   Если (!InMeshProxySettings.bGroupIdenticalMeshesForBaking || !MeshDescriptors.Find(MeshDescriptor, Index))
1640     Записывает в Index значение MeshDescriptors.Num()
1641     Вызывает MeshDescriptors.Add(MeshDescriptor)
1642     Вызывает MeshesToMergePerDescriptor.AddDefaulted()
1644     Объявляет — TArray<FSectionInfo>& Sections = GlobalSections.AddDefaulted_GetRef();
1647     Вызывает FMeshMergeHelpers::ExtractSections(StaticMeshComponent, MeshDescriptor.GetLODIndex(), Sections)
1650   Вызывает MeshesToMergePerDescriptor[Index].Add(ComponentIndex)
1651   Вызывает MeshToMeshDescriptor.Add(Index)
1654 Цикл — for (int32 MeshIndex = 0; MeshIndex < GlobalSections.Num(); ++MeshIndex)
1656   Объявляет — TArray<FSectionInfo>& Sections = GlobalSections[MeshIndex];
1658   Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
1660     Объявляет — FSectionInfo& Section = Sections[SectionIndex];
1662     Объявляет — const int32 UniqueIndex = UniqueSections.AddUnique(Section);
1663     Вызывает MeshSectionToUniqueSection.Add(MeshIndex, TPair<uint32, uint32>(SectionIndex, UniqueIndex))
1664     Вызывает SectionToMesh.Add(UniqueIndex, MeshIndex)
1668 Объявляет — int32 SummedLightmapPixels;
1670 Объявляет — TArray<FInstancedMeshDescriptionData> MeshDescriptionData = GatherGeometry(StaticMeshComponents, InMeshProxySettings, MeshDescriptors, MeshesToMergePerDescriptor, MeshToMeshDescriptor, SelectLODFunc, SummedLightmapPixels);
1671 Объявляет — TArray<FMeshData> MeshBakingData = PrepareBakingMeshes(InMeshProxySettings, MeshDescriptors, MeshDescriptionData);
1673 Объявляет — TArray<UMaterialInterface*> UniqueMaterials;
1675 Объявляет — TMultiMap<uint32, uint32> MaterialToSectionMap;
1676 Цикл — for (int32 SectionIndex = 0; SectionIndex < UniqueSections.Num(); ++SectionIndex)
1678   Объявляет — FSectionInfo& Section = UniqueSections[SectionIndex];
1679   Объявляет — const int32 UniqueIndex = UniqueMaterials.AddUnique(Section.Material);
1680   Вызывает MaterialToSectionMap.Add(UniqueIndex, SectionIndex)
1683 Объявляет — TArray<FMeshData> GlobalMeshSettings;
1684 Объявляет — TArray<FMaterialData> GlobalMaterialSettings;
1686 Объявляет — FMaterialProxySettings MaterialProxySettings = InMeshProxySettings.MaterialSettings;
1687 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
1688 Вызывает Algo::Transform(StaticMeshComponents, PrimitiveComponents, [](UStaticMeshComponent* SMComponent) { return SMComponent; })
1689 Если (MaterialProxySettings.ResolveTexelDensity(PrimitiveComponents))
1691   Объявляет — double Total3DArea = 0;
1693   Перебор — for (const FInstancedMeshDescriptionData& InstancedMeshDescriptionData : MeshDescriptionData)
1695     Объявляет — double Mesh3DArea = 0;
1697     Объявляет — const FMeshDescription& MeshDescription = *InstancedMeshDescriptionData.MeshDescription;
1699     Объявляет — FStaticMeshConstAttributes Attributes(MeshDescription);
1700     Объявляет — TVertexAttributesConstRef<FVector3f> Positions = Attributes.GetVertexPositions();
1702     Перебор — for (const FTriangleID TriangleID : MeshDescription.Triangles().GetElementIDs())
1705       Объявляет — TArrayView<const FVertexID> TriVertices = MeshDescription.GetTriangleVertices(TriangleID);
1706       Обновляет Mesh3DArea операцией += с UE::Geometry::VectorUtil::Area(Positions[TriVertices[0]], Positions[TriVertices[1]], Positions[TriVertices[2]])
1710     Объявляет — uint32 NumInstances = FMath::Max(1, InstancedMeshDescriptionData.InstancesTransforms.Num());
1711     Обновляет Total3DArea операцией += с Mesh3DArea * NumInstances
1714   Записывает в MaterialProxySettings.TextureSize значение FMaterialUtilities::GetTextureSizeFromTargetTexelDensity(Total3DArea, 1.0f, MaterialProxySettings.TargetTexelDensityPerMeter)
1715   Записывает в MaterialProxySettings.TextureSizingType значение ETextureSizingType::TextureSizingType_UseSingleTextureSize
1718 Объявляет — UMaterialOptions* Options = PopulateMaterialOptions(MaterialProxySettings);
1719 Объявляет — TGCObjectScopeGuard<UMaterialOptions> MaterialOptionsGCScopeGuard(Options);
1721 Объявляет — TArray<EMaterialProperty> MaterialProperties;
1722 Перебор — for (const FPropertyEntry& Entry : Options->Properties)
1724   Если (Entry.Property != MP_MAX)
1726     Вызывает MaterialProperties.Add(Entry.Property)
1731 Объявляет — TMultiMap<uint32, TPair<uint32, uint32>> OutputMaterialsMap;
1733 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::MaterialAnalysisAndUVGathering)
1735 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < UniqueMaterials.Num(); ++MaterialIndex)
1737   Объявляет — UMaterialInterface* Material = UniqueMaterials[MaterialIndex];
1740   Объявляет — TArray<uint32> SectionIndices;
1741   Вызывает MaterialToSectionMap.MultiFind(MaterialIndex, SectionIndices)
1744   Объявляет — int32 NumTexCoords = 0;
1745   Объявляет — bool bUseVertexData = false;
1746   Вызывает FMaterialUtilities::AnalyzeMaterial(Material, MaterialProperties, NumTexCoords, bUseVertexData)
1748   Объявляет — FMaterialData MaterialSettings;
1749   Записывает в MaterialSettings.Material значение Material
1751   Перебор — for (const FPropertyEntry& Entry : Options->Properties)
1755     Объявляет — const float bIsSubstrateEnabled = Substrate::IsSubstrateEnabled();
1757     Если ((bIsSubstrateEnabled || (!Entry.bUseConstantValue && Material->IsPropertyActive(Entry.Property))) && Entry.Property != MP_MAX)
1759       Вызывает MaterialSettings.PropertySizes.Add(Entry.Property, Entry.bUseCustomSize ? Entry.CustomSize : Options->TextureSize)
1763   Если (bUseVertexData || NumTexCoords != 0)
1765     Перебор — for (uint32 SectionIndex : SectionIndices)
1767       Объявляет — TArray<uint32> MeshIndices;
1768       Вызывает SectionToMesh.MultiFind(SectionIndex, MeshIndices)
1770       Перебор — for (const uint32 MeshIndex : MeshIndices)
1772         Объявляет — FMeshData MeshSettings = MeshBakingData[MeshIndex];
1775         Объявляет — TArray<TPair<uint32, uint32>> SectionToUniqueSectionIndices;
1776         Вызывает MeshSectionToUniqueSection.MultiFind(MeshIndex, SectionToUniqueSectionIndices)
1777         Перебор — for (const TPair<uint32, uint32>& IndexPair : SectionToUniqueSectionIndices)
1779           Если (IndexPair.Value == SectionIndex)
1781             Вызывает MeshSettings.MaterialIndices.Add(IndexPair.Key)
1782             Вызывает OutputMaterialsMap.Add(MeshIndex, TPair<uint32, uint32>(IndexPair.Key, GlobalMeshSettings.Num()))
1786         Вызывает GlobalMeshSettings.Add(MoveTemp(MeshSettings))
1787         Вызывает GlobalMaterialSettings.Add(MaterialSettings)
1791   Иначе
1794     Объявляет — FMeshData MeshSettings;
1795     Записывает в MeshSettings.MeshDescription значение nullptr
1796     Записывает в MeshSettings.TextureCoordinateBox значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
1797     Записывает в MeshSettings.TextureCoordinateIndex значение 0
1800     Перебор — for (uint32 SectionIndex : SectionIndices)
1802       Объявляет — TArray<uint32> MeshIndices;
1803       Вызывает SectionToMesh.MultiFind(SectionIndex, MeshIndices)
1805       Перебор — for (uint32 MeshIndex : MeshIndices)
1807         Объявляет — TArray<TPair<uint32, uint32>> SectionToUniqueSectionIndices;
1808         Вызывает MeshSectionToUniqueSection.MultiFind(MeshIndex, SectionToUniqueSectionIndices)
1809         Перебор — for (const TPair<uint32, uint32>& IndexPair : SectionToUniqueSectionIndices)
1811           Если (IndexPair.Value == SectionIndex)
1813             Вызывает OutputMaterialsMap.Add(MeshIndex, TPair<uint32, uint32>(IndexPair.Key, GlobalMeshSettings.Num()))
1819     Вызывает GlobalMeshSettings.Add(MeshSettings)
1820     Вызывает GlobalMaterialSettings.Add(MaterialSettings)
1825 Объявляет — TArray<FFlattenMaterial> FlattenedMaterials;
1826 Объявляет — IMaterialBakingModule& MaterialBakingModule = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
1828 Объявляет — auto MaterialFlattenLambda = [this, &Options, &GlobalMeshSettings, &GlobalMaterialSettings, &MeshDescriptionData, &OutputMaterialsMap, &MaterialBakingModule](TArray<FFlattenMaterial>& FlattenedMaterialArray) { TRACE_CPUPROFILER_EVENT_SCOPE(MaterialFlatten) TArray<FMeshData*> MeshSettingPtrs; for (int32 SettingsIndex = 0; SettingsIndex < GlobalMeshSettings.Num(); ++SettingsIndex) { MeshSettingPtrs.Add(&GlobalMeshSettings[SettingsIndex]); } TArray<FMaterialData*> MaterialSettingPtrs; for (int32 SettingsIndex = 0; SettingsIndex < GlobalMaterialSettings.Num(); ++SettingsIndex) { MaterialSettingPtrs.Add(&GlobalMaterialSettings[SettingsIndex]); } // This scope ensures BakeOutputs is never used after TransferOutputToFlatMaterials { TArray<FBakeOutput> BakeOutputs; MaterialBakingModule.BakeMaterials(MaterialSettingPtrs, MeshSettingPtrs, BakeOutputs); // Append constant properties ? TArray<FColor> ConstantData; FIntPoint ConstantSize(1, 1); for (const FPropertyEntry& Entry : Options->Properties) { if (Entry.bUseConstantValue && Entry.Property != MP_MAX) { ConstantData.SetNum(1, EAllowShrinking::No); ConstantData[0] = FColor(Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f); for (FBakeOutput& Output : BakeOutputs) { Output.PropertyData.Add(Entry.Property, ConstantData); Output.PropertySizes.Add(Entry.Property, ConstantSize); } } } TransferOutputToFlatMaterials(GlobalMaterialSettings, BakeOutputs, FlattenedMaterialArray); } { TRACE_CPUPROFILER_EVENT_SCOPE(RemapBakedMaterials) // Now have the baked out material data, need to have a map or actually remap the raw mesh data to baked material indices for (int32 MeshIndex = 0; MeshIndex < MeshDescriptionData.Num(); ++MeshIndex) { FMeshDescription& MeshDescription = *MeshDescriptionData[MeshIndex].MeshDescription; TArray<TPair<uint32, uint32>> SectionAndOutputIndices; OutputMaterialsMap.MultiFind(MeshIndex, SectionAndOutputIndices); TArray<int32> Remap; // Reorder loops for (const TPair<uint32, uint32>& IndexPair : SectionAndOutputIndices) { const int32 SectionIndex = IndexPair.Key; const int32 NewIndex = IndexPair.Value; if (Remap.Num() < (SectionIndex + 1)) { Remap.SetNum(SectionIndex + 1); } Remap[SectionIndex] = NewIndex; } TMap<FPolygonGroupID, FPolygonGroupID> RemapPolygonGroup; for (const FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs()) { checkf(Remap.IsValidIndex(PolygonGroupID.GetValue()), TEXT("Missing material bake output index entry for mesh(section)")); int32 RemapID = Remap[PolygonGroupID.GetValue()]; RemapPolygonGroup.Add(PolygonGroupID, FPolygonGroupID(RemapID)); } MeshDescription.RemapPolygonGroups(RemapPolygonGroup); } } };
1908 Объявляет — TArray<FMeshDescription*> CullingRawMeshes;
1909 Если (InMeshProxySettings.bUseLandscapeCulling)
1911   Вызывает SlowTask.EnterProgressFrame(5.0f, LOCTEXT("CreateProxyMesh_LandscapeCulling", "Applying Landscape Culling"))
1912   Объявляет — UWorld* InWorld = ComponentsToMerge[0]->GetWorld();
1913   Вызывает FMeshMergeHelpers::RetrieveCullingLandscapeAndVolumes(InWorld, EstimatedBounds, InMeshProxySettings.LandscapeCullingPrecision, CullingRawMeshes)
1917 Объявляет — FMergeCompleteData* Data = new FMergeCompleteData();
1918 Записывает в Data->InOuter значение InOuter
1919 Записывает в Data->InProxySettings значение InMeshProxySettings
1920 Записывает в Data->ProxyBasePackageName значение InProxyBasePackageName
1921 Записывает в Data->CallbackDelegate значение InProxyCreatedDelegate
1922 Записывает в Data->ImposterComponents значение ImposterMeshComponents
1923 Записывает в Data->StaticMeshComponents значение StaticMeshComponents
1924 Записывает в Data->BaseMaterial значение InBaseMaterial
1927 Если (InMeshProxySettings.bComputeLightMapResolution)
1929   Записывает в Data->InProxySettings.LightMapResolution значение FMath::CeilToInt(FMath::Sqrt(static_cast<float>(SummedLightmapPixels)))
1933 Вызывает Processor->AddProxyJob(InGuid, Data)
1935 Объявляет — TArray<FInstancedMeshMergeData> MergeDataEntries;
1937 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MergeDataPreparation)
1939 Цикл — for (int32 Index = 0; Index < MeshDescriptionData.Num(); ++Index)
1941   Объявляет — FInstancedMeshMergeData MergeData;
1942   Записывает в MergeData.SourceStaticMesh значение MeshDescriptors[Index].GetStaticMesh()
1943   Записывает в MergeData.RawMesh значение MeshDescriptionData[Index].MeshDescription
1944   Записывает в MergeData.NewUVs значение MeshDescriptors[Index].GetCustomTextureCoordinates()
1945   Записывает в MergeData.bIsClippingMesh значение false
1946   Записывает в MergeData.InstanceTransforms значение MeshDescriptionData[Index].InstancesTransforms
1948   Вызывает FMeshMergeHelpers::CalculateTextureCoordinateBoundsForMesh(*MergeData.RawMesh, MergeData.TexCoordBounds)
1950   Если (MergeData.NewUVs.IsEmpty())
1952     Объявляет — FMeshData* MeshData = GlobalMeshSettings.FindByPredicate([&](const FMeshData& Entry) { return Entry.MeshDescription == MergeData.RawMesh && (Entry.CustomTextureCoordinates.Num() || Entry.TextureCoordinateIndex != 0); });
1957     Если (MeshData)
1959       Если (MeshData->CustomTextureCoordinates.Num())
1961         Записывает в MergeData.NewUVs значение MeshData->CustomTextureCoordinates
1963       Иначе
1965         Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(*MeshData->MeshDescription).GetVertexInstanceUVs();
1966         Вызывает MergeData.NewUVs.Reset(MeshData->MeshDescription->VertexInstances().Num())
1967         Перебор — for (const FVertexInstanceID VertexInstanceID : MeshData->MeshDescription->VertexInstances().GetElementIDs())
1969           Вызывает MergeData.NewUVs.Add(FVector2D(VertexInstanceUVs.Get(VertexInstanceID, MeshData->TextureCoordinateIndex)))
1972       Записывает в MergeData.TexCoordBounds[0] значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
1975   Вызывает MergeDataEntries.Add(MergeData)
1979 Если (MergeDataEntries.Num() != 0)
1982   Перебор — for (FMeshDescription* RawMesh : CullingRawMeshes)
1984     Объявляет — FInstancedMeshMergeData ClipData;
1985     Записывает в ClipData.bIsClippingMesh значение true
1986     Записывает в ClipData.RawMesh значение RawMesh
1987     Вызывает MergeDataEntries.Add(ClipData)
1990   Вызывает SlowTask.EnterProgressFrame(50.0f, LOCTEXT("CreateProxyMesh_GenerateProxy", "Generating Proxy Mesh"))
1993   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProxyGeneration)
1996   Если (ReductionModule.GetDistributedMeshMergingInterface() != nullptr && GetDefault<UEditorPerProjectUserSettings>()->bUseSimplygonSwarm && bAllowAsync)
1998     Вызывает MaterialFlattenLambda(FlattenedMaterials)
2000     Вызывает ReductionModule.GetDistributedMeshMergingInterface()->ProxyLOD(MergeDataEntries, Data->InProxySettings, FlattenedMaterials, InGuid)
2002   Иначе
2004     Объявляет — IMeshMerging* MeshMerging = ReductionModule.GetMeshMergingInterface();
2008     Если (MeshMerging->bSupportsParallelMaterialBake())
2010       Вызывает MeshMerging->BakeMaterialsDelegate.BindLambda(MaterialFlattenLambda)
2012     Иначе
2014       Вызывает MaterialFlattenLambda(FlattenedMaterials)
2017     Вызывает MeshMerging->ProxyLOD(MergeDataEntries, Data->InProxySettings, FlattenedMaterials, InGuid)
2020     Вызывает Processor->Tick(0)
2024 Иначе
2026   Объявляет — FMeshDescription MeshDescription;
2027   Вызывает FStaticMeshAttributes(MeshDescription).Register()
2028   Объявляет — FFlattenMaterial FlattenMaterial;
2029   Вызывает Processor->ProxyGenerationComplete(MeshDescription, FlattenMaterial, InGuid)
2032 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Cleanup)
2035 Вызывает ParallelFor(CullingRawMeshes.Num(), [&CullingRawMeshes](int32 Index) { delete CullingRawMeshes[Index]; } )
2043 Вызывает ParallelFor( MeshDescriptionData.Num(), [&MeshDescriptionData](int32 Index) { delete MeshDescriptionData[Index].MeshDescription; } )
```

<a id="sym-957461"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44360d02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1547 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44360d02(UStaticMeshComponent* Val)
```

Лямбда AST · строки 1547–1547

```
1547 Захват лямбды — []
1547 Возвращает Val->GetStaticMesh() == nullptr
```

<a id="sym-957462"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44360e02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1588 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44360e02(const UStaticMeshComponent* Component)
```

Лямбда AST · строки 1588–1595

```
1587 Захват лямбды — [&InMeshProxySettings, &Utilities, EstimatedDistance]
1589 Объявляет — int32 LODIndex = 0;
1590 Если (InMeshProxySettings.bCalculateCorrectLODModel)
1592   Записывает в LODIndex значение Utilities->GetLODLevelForScreenSize(Component, Utilities->CalculateScreenSizeFromDrawDistance(Component->Bounds.SphereRadius, ProjectionMatrix, EstimatedDistance))
1594 Возвращает LODIndex
```

<a id="sym-957463"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44360f02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1688 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44360f02(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 1688–1688

```
1688 Захват лямбды — []
1688 Возвращает SMComponent
```

<a id="sym-957464"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44361002

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1830 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44361002(TArray<FFlattenMaterial>& FlattenedMaterialArray)
```

Лямбда AST с фрагментами · строки 1830–1905

```
1829 Захват лямбды — [this, &Options, &GlobalMeshSettings, &GlobalMaterialSettings, &MeshDescriptionData, &OutputMaterialsMap, &MaterialBakingModule]
1831 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MaterialFlatten)
1833 Объявляет — TArray<FMeshData*> MeshSettingPtrs;
1834 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMeshSettings.Num(); ++SettingsIndex)
1836   Вызывает MeshSettingPtrs.Add(&GlobalMeshSettings[SettingsIndex])
1839 Объявляет — TArray<FMaterialData*> MaterialSettingPtrs;
1840 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMaterialSettings.Num(); ++SettingsIndex)
1842   Вызывает MaterialSettingPtrs.Add(&GlobalMaterialSettings[SettingsIndex])
1847 Объявляет — TArray<FBakeOutput> BakeOutputs;
1848 Вызывает MaterialBakingModule.BakeMaterials(MaterialSettingPtrs, MeshSettingPtrs, BakeOutputs)
1851 Объявляет — TArray<FColor> ConstantData;
1852 Объявляет — FIntPoint ConstantSize(1, 1);
1853 Перебор — for (const FPropertyEntry& Entry : Options->Properties)
1855   Если (Entry.bUseConstantValue && Entry.Property != MP_MAX)
1857     Вызывает ConstantData.SetNum(1, EAllowShrinking::No)
1858     Записывает в ConstantData[0] значение FColor(Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f, Entry.ConstantValue * 255.0f)
1859     Перебор — for (FBakeOutput& Output : BakeOutputs)
1861       Вызывает Output.PropertyData.Add(Entry.Property, ConstantData)
1862       Вызывает Output.PropertySizes.Add(Entry.Property, ConstantSize)
1867 Вызывает TransferOutputToFlatMaterials(GlobalMaterialSettings, BakeOutputs, FlattenedMaterialArray)
1871 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RemapBakedMaterials)
1874 Цикл — for (int32 MeshIndex = 0; MeshIndex < MeshDescriptionData.Num(); ++MeshIndex)
1876   Объявляет — FMeshDescription& MeshDescription = *MeshDescriptionData[MeshIndex].MeshDescription;
1878   Объявляет — TArray<TPair<uint32, uint32>> SectionAndOutputIndices;
1879   Вызывает OutputMaterialsMap.MultiFind(MeshIndex, SectionAndOutputIndices)
1880   Объявляет — TArray<int32> Remap;
1882   Перебор — for (const TPair<uint32, uint32>& IndexPair : SectionAndOutputIndices)
1884     Объявляет — const int32 SectionIndex = IndexPair.Key;
1885     Объявляет — const int32 NewIndex = IndexPair.Value;
1887     Если (Remap.Num() < (SectionIndex + 1))
1889       Вызывает Remap.SetNum(SectionIndex + 1)
1892     Записывает в Remap[SectionIndex] значение NewIndex
1895   Объявляет — TMap<FPolygonGroupID, FPolygonGroupID> RemapPolygonGroup;
1896   Перебор — for (const FPolygonGroupID PolygonGroupID : MeshDescription.PolygonGroups().GetElementIDs())
1898     Вызывает checkf(Remap.IsValidIndex(PolygonGroupID.GetValue()), TEXT("Missing material bake output index entry for mesh(section)"))
1899     Объявляет — int32 RemapID = Remap[PolygonGroupID.GetValue()];
1900     Вызывает RemapPolygonGroup.Add(PolygonGroupID, FPolygonGroupID(RemapID))
1902   Вызывает MeshDescription.RemapPolygonGroups(RemapPolygonGroup)
```

<a id="sym-957465"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44361102

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 1953 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44361102(const FMeshData& Entry)
```

Лямбда AST · строки 1953–1955

```
1952 Захват лямбды — [&]
1954 Возвращает Entry.MeshDescription == MergeData.RawMesh && (Entry.CustomTextureCoordinates.Num() || Entry.TextureCoordinateIndex != 0)
```

<a id="sym-957466"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44361202

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2037 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44361202(int32 Index)
```

Лямбда AST · строки 2037–2039

```
2036 Захват лямбды — [&CullingRawMeshes]
2038 Операция — delete CullingRawMeshes[Index]
```

<a id="sym-957467"></a>

## FMeshMergeUtilities::CreateProxyMesh::__anon522e44361302

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2046 · function

```
FMeshMergeUtilities::CreateProxyMesh::__anon522e44361302(int32 Index)
```

Лямбда AST · строки 2046–2048

```
2045 Захват лямбды — [&MeshDescriptionData]
2047 Операция — delete MeshDescriptionData[Index].MeshDescription
```

<a id="sym-957468"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2052 · function

```
void FMeshMergeUtilities::RetrieveMeshDescription(const UStaticMeshComponent * InStaticMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateMeshData) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами InStaticMeshComponent, LODIndex, InOutMeshDescription, bPropagateMeshData. Сам вызов записан как отдельная инструкция.

AST · строки 2052–2055

```
2054 Вызывает FMeshMergeHelpers::RetrieveMesh(InStaticMeshComponent, LODIndex, InOutMeshDescription, bPropagateMeshData)
```

<a id="sym-957469"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2057 · function

```
void FMeshMergeUtilities::RetrieveMeshDescription(const USkeletalMeshComponent * InSkeletalMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateMeshData) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами InSkeletalMeshComponent, LODIndex, InOutMeshDescription, bPropagateMeshData. Сам вызов записан как отдельная инструкция.

AST · строки 2057–2060

```
2059 Вызывает FMeshMergeHelpers::RetrieveMesh(InSkeletalMeshComponent, LODIndex, InOutMeshDescription, bPropagateMeshData)
```

<a id="sym-957470"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2062 · function

```
void FMeshMergeUtilities::RetrieveMeshDescription(const UStaticMesh * InStaticMesh,int32 LODIndex,FMeshDescription & InOutMeshDescription) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами InStaticMesh, LODIndex, InOutMeshDescription. Сам вызов записан как отдельная инструкция.

AST · строки 2062–2065

```
2064 Вызывает FMeshMergeHelpers::RetrieveMesh(InStaticMesh, LODIndex, InOutMeshDescription)
```

<a id="sym-957471"></a>

## FMeshMergeUtilities::RegisterExtension

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2067 · function

```
void FMeshMergeUtilities::RegisterExtension(IMeshMergeExtension * InExtension)
```

Передаёт управление MeshMergeExtensions.Add с аргументами InExtension. Сам вызов записан как отдельная инструкция.

AST · строки 2067–2070

```
2069 Вызывает MeshMergeExtensions.Add(InExtension)
```

<a id="sym-957472"></a>

## FMeshMergeUtilities::UnregisterExtension

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2072 · function

```
void FMeshMergeUtilities::UnregisterExtension(IMeshMergeExtension * InExtension)
```

Передаёт управление MeshMergeExtensions.Remove с аргументами InExtension. Сам вызов записан как отдельная инструкция.

AST · строки 2072–2075

```
2074 Вызывает MeshMergeExtensions.Remove(InExtension)
```

<a id="sym-957473"></a>

## RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2077 · function

```
bool RetrieveRawMeshData(FMeshMergeDataTracker & DataTracker,const int32 ComponentIndex,const int32 LODIndex,UStaticMeshComponent * Component,const bool bPropagateMeshData,TArray<FSectionInfo> & Sections,FStaticMeshComponentAdapter & Adapter,const bool bMergeMaterialData,const FMeshMergingSettings & InSettings)
```

AST · строки 2077–2141

```
2088 Объявляет — FMeshDescription& RawMesh = DataTracker.AddAndRetrieveRawMesh(ComponentIndex, LODIndex, Component->GetStaticMesh());
2089 Вызывает Adapter.RetrieveRawMeshData(LODIndex, RawMesh, bPropagateMeshData)
2092 Вызывает Sections.SetNum(0, EAllowShrinking::No)
2095 Вызывает Adapter.RetrieveMeshSections(LODIndex, Sections)
2097 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
2099   Объявляет — const FSectionInfo& Section = Sections[SectionIndex];
2101   Объявляет — const int32 UniqueIndex = DataTracker.AddSection(Section);
2104   Вызывает DataTracker.AddSectionRemapping(ComponentIndex, LODIndex, SectionIndex, UniqueIndex)
2105   Вызывает DataTracker.AddMaterialSlotName(Section.Material, Section.MaterialSlotName)
2107   Если (!bMergeMaterialData)
2109     Вызывает FStaticMeshOperations::SwapPolygonPolygonGroup(RawMesh, UniqueIndex, Section.StartIndex, Section.EndIndex, false)
2114 Объявляет — FElementIDRemappings RemapInformation;
2115 Вызывает RawMesh.Compact(RemapInformation)
2118 Если (Component->IsA<UInstancedStaticMeshComponent>())
2120   Объявляет — const UInstancedStaticMeshComponent* InstancedStaticMeshComponent = Cast<UInstancedStaticMeshComponent>(Component);
2121   Вызывает FMeshMergeHelpers::ExpandInstances(InstancedStaticMeshComponent, RawMesh)
2124 Если (InSettings.bUseLandscapeCulling)
2126   Вызывает FMeshMergeHelpers::CullTrianglesFromVolumesAndUnderLandscapes(Component->GetWorld(), Adapter.GetBounds(), RawMesh)
2130 Объявляет — const bool bValidMesh = RawMesh.VertexInstances().Num() > 0;
2131 Если (!bValidMesh)
2133   Вызывает DataTracker.RemoveRawMesh(ComponentIndex, LODIndex)
2135 Иначе
2135   Если (Component->GetStaticMesh() != nullptr)
2138     Вызывает DataTracker.AddLightmapChannelRecord(ComponentIndex, LODIndex, Component->GetStaticMesh()->GetLightMapCoordinateIndex())
2140 Возвращает bValidMesh
```

<a id="sym-957474"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2143 · function

```
void FMeshMergeUtilities::MergeComponentsToStaticMesh(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,const FMeshMergingSettings & InSettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InBasePackageName,TArray<UObject * > & OutAssetsToSync,FVector & OutMergedActorLocation,const float ScreenSize,bool bSilent) const
```

AST с фрагментами · строки 2143–2786

```
2145 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::MergeComponentsToStaticMesh)
2148 Объявляет — bool bFirstMesh = true;
2149 Объявляет — FString MergedAssetPackageName;
2150 Объявляет — FVector MergedAssetPivot;
2152 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponentsToMerge;
2153 Объявляет — TArray<const UStaticMeshComponent*> ImposterComponents;
2155 Цикл — for (int32 MeshId = 0; MeshId < ComponentsToMerge.Num(); ++MeshId)
2157   Объявляет — UStaticMeshComponent* MeshComponent = Cast<UStaticMeshComponent>(ComponentsToMerge[MeshId]);
2158   Если (MeshComponent && MeshComponent->GetStaticMesh())
2161     Если (MeshComponent->LODData.IsValidIndex(0))
2163       Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = MeshComponent->LODData[0];
2164       Объявляет — const FMeshMapBuildData* MeshMapBuildData = MeshComponent->GetMeshMapBuildData(ComponentLODInfo);
2165       Если (MeshMapBuildData)
2167         Объявляет — TArray<UTexture2D*> ReferencedTextures;
2169         Объявляет — FLightMap2D* Lightmap = MeshMapBuildData && MeshMapBuildData->LightMap ? MeshMapBuildData->LightMap->GetLightMap2D() : nullptr;
2170         Если (Lightmap)
2172           Вызывает Lightmap->GetReferencedTextures(ReferencedTextures)
2175         Объявляет — FShadowMap2D* Shadowmap = MeshMapBuildData && MeshMapBuildData->ShadowMap ? MeshMapBuildData->ShadowMap->GetShadowMap2D() : nullptr;
2176         Если (Shadowmap && Shadowmap->IsValid())
2178           Вызывает ReferencedTextures.Add(Shadowmap->GetTexture())
2181         Вызывает FTextureCompilingManager::Get().FinishCompilation(TArray<UTexture*>(MoveTemp(ReferencedTextures)))
2185     Если ((MeshComponent->HLODBatchingPolicy != EHLODBatchingPolicy::None) && InSettings.bIncludeImposters)
2187       Вызывает ImposterComponents.Add(MeshComponent)
2189     Иначе
2191       Вызывает StaticMeshComponentsToMerge.Add(MeshComponent)
2195     Если (bFirstMesh)
2198       Выбор ветви — switch (InSettings.PivotType)
2200         Ветка EMeshMergePivotType::WorldOrigin
2201           Записывает в MergedAssetPivot значение FVector::ZeroVector
2202           Выходит из ближайшего цикла или switch — break;
2204         Ветка EMeshMergePivotType::Automatic
2205           Записывает в MergedAssetPivot значение MeshComponent->GetComponentTransform().GetLocation()
2206           Выходит из ближайшего цикла или switch — break;
2208         Ветка EMeshMergePivotType::Custom
2209           Записывает в MergedAssetPivot значение InSettings.CustomPivotLocation
2210           Выходит из ближайшего цикла или switch — break;
2212         Ветка default
2213           Вызывает checkNoEntry()
2217       Записывает в MergedAssetPackageName значение MeshComponent->GetStaticMesh()->GetOutermost()->GetName()
2219       Записывает в bFirstMesh значение false
2225 Если (StaticMeshComponentsToMerge.Num() == 0 && ImposterComponents.Num() == 0)
2227   Завершает вызов без значения
2230 Объявляет — FMeshMergeDataTracker DataTracker;
2232 Объявляет — const bool bMergeAllLODs = InSettings.LODSelectionType == EMeshLODSelectionType::AllLODs;
2233 Объявляет — const bool bMergeMaterialData = InSettings.bMergeMaterials && InSettings.LODSelectionType != EMeshLODSelectionType::AllLODs;
2234 Объявляет — const bool bPropagateMeshData = InSettings.bBakeVertexDataToMesh || (bMergeMaterialData && InSettings.bUseVertexDataForBakingMaterial);
2236 Объявляет — TArray<FStaticMeshComponentAdapter> Adapters;
2238 Объявляет — TArray<FSectionInfo> Sections;
2239 Если (bMergeAllLODs)
2241   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RetrieveRawMeshData)
2242   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < StaticMeshComponentsToMerge.Num(); ++ComponentIndex)
2244     Объявляет — UStaticMeshComponent* Component = StaticMeshComponentsToMerge[ComponentIndex];
2245     Вызывает Adapters.Add(FStaticMeshComponentAdapter(Component))
2246     Объявляет — FStaticMeshComponentAdapter& Adapter = Adapters.Last();
2248     Если (InSettings.bComputedLightMapResolution)
2250       Объявляет — int32 LightMapHeight, LightMapWidth;
2251       Если (Component->GetLightMapResolution(LightMapWidth, LightMapHeight))
2253         Вызывает DataTracker.AddLightMapPixels(LightMapWidth * LightMapHeight)
2257     Объявляет — const int32 NumLODs = [&]() { const int32 NumberOfLODsAvailable = Adapter.GetNumberOfLODs(); if (Component->HLODBatchingPolicy != EHLODBatchingPolicy::None) { return InSettings.bIncludeImposters ? NumberOfLODsAvailable : NumberOfLODsAvailable - 1; } return NumberOfLODsAvailable; }();
2268     Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
2270       Если (!RetrieveRawMeshData(DataTracker , ComponentIndex , LODIndex , Component , bPropagateMeshData , Sections , Adapter , false , InSettings))
2281         Выходит из ближайшего цикла или switch — break;
2283       Вызывает DataTracker.AddLODIndex(LODIndex)
2287 Иначе
2289   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RetrieveRawMeshData)
2292   Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
2293   Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
2296   Вызывает DataTracker.AddLODIndex(0)
2299   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < StaticMeshComponentsToMerge.Num(); ++ComponentIndex)
2302     Объявляет — UStaticMeshComponent* Component = StaticMeshComponentsToMerge[ComponentIndex];
2303     Вызывает Adapters.Add(FStaticMeshComponentAdapter(Component))
2304     Объявляет — FStaticMeshComponentAdapter& Adapter = Adapters.Last();
2307     Объявляет — const int32 LODIndex = [&]() { int32 LowestDetailLOD = Adapter.GetNumberOfLODs() - 1; if (Component->HLODBatchingPolicy != EHLODBatchingPolicy::None && !InSettings.bIncludeImposters) { LowestDetailLOD = FMath::Max(0, LowestDetailLOD - 1); } switch (InSettings.LODSelectionType) { case EMeshLODSelectionType::SpecificLOD: return FMath::Min(LowestDetailLOD, InSettings.SpecificLOD); case EMeshLODSelectionType::CalculateLOD: return FMath::Min(LowestDetailLOD, Utilities->GetLODLevelForScreenSize(Component, FMath::Clamp(ScreenSize, 0.0f, 1.0f))); case EMeshLODSelectionType::LowestDetailLOD: default: return LowestDetailLOD; } }();
2329     Вызывает RetrieveRawMeshData(DataTracker , ComponentIndex , LODIndex , Component , bPropagateMeshData , Sections , Adapter , bMergeMaterialData , InSettings)
2342 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ProcessRawMeshes)
2343 Вызывает DataTracker.ProcessRawMeshes()
2347 Объявляет — TMap<FName, UStaticMeshSocket*> MergedSockets;
2348 Если (InSettings.bMergeMeshSockets)
2350   Объявляет — const FTransform PivotTransform = FTransform(MergedAssetPivot);
2351   Перебор — for (UPrimitiveComponent* PrimitiveComponent : ComponentsToMerge)
2353     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(PrimitiveComponent))
2355       Если (UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh())
2357         Перебор — for (UStaticMeshSocket* Socket : StaticMesh->Sockets)
2359           Если (Socket)
2361             Объявляет — UStaticMeshSocket* SocketCopy = DuplicateObject<UStaticMeshSocket>(Socket, nullptr);
2364             Объявляет — FString PlainName = SocketCopy->SocketName.GetPlainNameString();
2365             Объявляет — int32 CurrentNumber = SocketCopy->SocketName.GetNumber();
2366             Цикл с условием — while (MergedSockets.Contains(SocketCopy->SocketName))
2368               Записывает в SocketCopy->SocketName значение FName(PlainName, CurrentNumber++)
2372             Объявляет — FTransform SocketTransformWorldSpace = StaticMeshComponent->GetSocketTransform(Socket->SocketName, RTS_World);
2373             Объявляет — FTransform SocketTransformPivotSpace = SocketTransformWorldSpace.GetRelativeTransform(PivotTransform);
2374             Записывает в SocketCopy->RelativeLocation значение SocketTransformPivotSpace.GetLocation()
2375             Записывает в SocketCopy->RelativeRotation значение FRotator(SocketTransformPivotSpace.GetRotation())
2376             Записывает в SocketCopy->RelativeScale значение SocketTransformPivotSpace.GetScale3D()
2378             Вызывает MergedSockets.Add(SocketCopy->SocketName, SocketCopy)
2387 Объявляет — TArray<UMaterialInterface*> UniqueMaterials;
2388 Объявляет — TMap<UMaterialInterface*, UMaterialInterface*> CollapsedMaterialMap;
2390 Цикл — for (int32 SectionIndex = 0; SectionIndex < DataTracker.NumberOfUniqueSections(); ++SectionIndex)
2393   Объявляет — UMaterialInterface* MaterialInterface = DataTracker.GetMaterialForSectionIndex(SectionIndex);
2394   Объявляет — int32 UniqueIndex = UniqueMaterials.IndexOfByPredicate([&InSettings, MaterialInterface](const UMaterialInterface* InMaterialInterface) { // Perform an optional custom comparison if we are trying to collapse material instances if (InSettings.bMergeEquivalentMaterials) { return FMaterialKey(MaterialInterface) == FMaterialKey(InMaterialInterface); } return MaterialInterface == InMaterialInterface; });
2404   Если (UniqueIndex == INDEX_NONE)
2406     Записывает в UniqueIndex значение UniqueMaterials.Add(MaterialInterface)
2410   Вызывает CollapsedMaterialMap.Add(MaterialInterface, UniqueMaterials[UniqueIndex])
2414 Объявляет — UBodySetup* BodySetupSource = nullptr;
2415 Объявляет — TArray<FKAggregateGeom> PhysicsGeometry;
2416 Если (InSettings.bMergePhysicsData)
2418   Вызывает RetrievePhysicsData(ComponentsToMerge, PhysicsGeometry, BodySetupSource)
2421 Объявляет — TMultiMap< FMeshLODKey, MaterialRemapPair > OutputMaterialsMap;
2424 Если (bMergeMaterialData && UniqueMaterials.Num() != 0)
2427   Объявляет — FFlattenMaterial FlattenMaterial;
2428   Вызывает CreateMergedMaterial(DataTracker, InSettings, StaticMeshComponentsToMerge, Adapters, UniqueMaterials, CollapsedMaterialMap, OutputMaterialsMap, bMergeAllLODs, bMergeMaterialData, MergedAssetPivot, FlattenMaterial)
2429   Если (FlattenMaterial.HasData())
2433     Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default & ~FMaterialUpdateContext::EOptions::RecreateRenderStates);
2435     Объявляет — UMaterialInterface* MergedMaterial = CreateProxyMaterial(InBasePackageName, MergedAssetPackageName, InBaseMaterial, InOuter, InSettings, FlattenMaterial, OutAssetsToSync, &MaterialUpdateContext);
2437     Вызывает UniqueMaterials.Empty(1)
2438     Вызывает UniqueMaterials.Add(MergedMaterial)
2440     Объявляет — FSectionInfo NewSection;
2441     Записывает в NewSection.Material значение MergedMaterial
2442     Вызывает NewSection.EnabledProperties.Add(GET_MEMBER_NAME_CHECKED(FStaticMeshSection, bCastShadow))
2443     Вызывает DataTracker.AddBakedMaterialSection(NewSection)
2445     Перебор — for (IMeshMergeExtension* Extension : MeshMergeExtensions)
2447       Вызывает Extension->OnCreatedProxyMaterial(StaticMeshComponentsToMerge, MergedMaterial)
2453 Объявляет — TArray<FMeshDescription> MergedRawMeshes;
2454 Вызывает CreateMergedRawMeshes(DataTracker, InSettings, StaticMeshComponentsToMerge, UniqueMaterials, CollapsedMaterialMap, OutputMaterialsMap, bMergeAllLODs, bMergeMaterialData, MergedAssetPivot, MergedRawMeshes)
2457 Перебор — for (IMeshMergeExtension* Extension : MeshMergeExtensions)
2459   Вызывает Extension->OnCreatedMergedRawMeshes(StaticMeshComponentsToMerge, DataTracker, MergedRawMeshes)
2463 Объявляет — FMeshSectionInfoMap SectionInfoMap;
2464 Цикл — for (TConstLODIndexIterator Iterator = DataTracker.GetLODIndexIterator(); Iterator; ++Iterator)
2466   Объявляет — const int32 LODIndex = *Iterator;
2467   Объявляет — TArray<uint32> UniqueMaterialIndices;
2468   Объявляет — const FMeshDescription& TargetRawMesh = MergedRawMeshes[LODIndex];
2469   Объявляет — uint32 MaterialIndex = 0;
2470   Перебор — for (FPolygonGroupID PolygonGroupID : TargetRawMesh.PolygonGroups().GetElementIDs())
2473     Если (TargetRawMesh.GetPolygonGroupPolygonIDs(PolygonGroupID).Num() > 0)
2475       Если (PolygonGroupID.GetValue() < DataTracker.NumberOfUniqueSections())
2477         Вызывает UniqueMaterialIndices.AddUnique(PolygonGroupID.GetValue())
2479       Иначе
2481         Вызывает UniqueMaterialIndices.AddUnique(MaterialIndex)
2483       Операция — MaterialIndex++
2486   Вызывает UniqueMaterialIndices.Sort()
2487   Цикл — for (int32 Index = 0; Index < UniqueMaterialIndices.Num(); ++Index)
2489     Объявляет — const int32 SectionIndex = UniqueMaterialIndices[Index];
2491     Если (SectionIndex < DataTracker.NumberOfUniqueSections())
2493       Объявляет — const FSectionInfo& StoredSectionInfo = DataTracker.GetSection(SectionIndex);
2494       Объявляет — FMeshSectionInfo SectionInfo;
2495       Записывает в SectionInfo.bCastShadow значение StoredSectionInfo.EnabledProperties.Contains(GET_MEMBER_NAME_CHECKED(FMeshSectionInfo, bCastShadow))
2496       Записывает в SectionInfo.bEnableCollision значение StoredSectionInfo.EnabledProperties.Contains(GET_MEMBER_NAME_CHECKED(FMeshSectionInfo, bEnableCollision))
2497       Записывает в SectionInfo.MaterialIndex значение UniqueMaterials.Num() == 1 ? 0 : UniqueMaterials.IndexOfByKey(CollapsedMaterialMap[StoredSectionInfo.Material])
2498       Вызывает SectionInfoMap.Set(LODIndex, Index, SectionInfo)
2504 Если (InSettings.bMergePhysicsData && !MergedAssetPivot.IsZero())
2506   Объявляет — FTransform PivotTM(-MergedAssetPivot);
2507   Перебор — for (FKAggregateGeom& Geometry : PhysicsGeometry)
2509     Вызывает FMeshMergeHelpers::TransformPhysicsGeometry(PivotTM, false, Geometry)
2514 Объявляет — const int32 LightMapUVChannel = [&]() { if (InSettings.bGenerateLightMapUV) { const int32 TempChannel = DataTracker.GetAvailableLightMapUVChannel(); if (TempChannel == INDEX_NONE) { // Output warning message UE_LOGF(LogMeshMerging, Warning, "Failed to find an available channel for Lightmap UVs. Lightmap UVs will not be generated."); } return TempChannel; } return (int32)INDEX_NONE; }();
2534 Вызывает MergedRawMeshes.SetNum(Algo::RemoveIf(MergedRawMeshes, [](const FMeshDescription& MeshDescription) { return MeshDescription.IsEmpty(); }))
2536 Объявляет — const bool bContainsImposters = !ImposterComponents.IsEmpty();
2537 Объявляет — const bool bContainsMergedMeshes = !MergedRawMeshes.IsEmpty();
2539 Если (bContainsMergedMeshes || bContainsImposters)
2541   Объявляет — FString AssetName;
2542   Объявляет — FString PackageName;
2543   Если (InBasePackageName.IsEmpty())
2545     Записывает в AssetName значение TEXT("SM_MERGED_") + FPackageName::GetShortName(MergedAssetPackageName)
2546     Записывает в PackageName значение FPackageName::GetLongPackagePath(MergedAssetPackageName) / AssetName
2548   Иначе
2550     Записывает в AssetName значение TEXT("SM_") + FPackageName::GetShortName(InBasePackageName)
2551     Записывает в PackageName значение FPackageName::GetLongPackagePath(InBasePackageName) / AssetName
2554   Объявляет — UPackage* Package = InOuter;
2555   Если (Package == nullptr)
2557     Записывает в Package значение CreatePackage( *PackageName)
2558     Вызывает check(Package)
2559     Вызывает Package->FullyLoad()
2560     Вызывает Package->Modify()
2565   Объявляет — UObject* ExistingObject = StaticFindObject( nullptr, Package, *AssetName);
2566   Если (ExistingObject && !ExistingObject->GetClass()->IsChildOf(UStaticMesh::StaticClass()))
2569     Объявляет — UPackage* ParentPackage = CreatePackage( *FPaths::GetPath(Package->GetPathName()));
2570     Вызывает ParentPackage->FullyLoad()
2572     Записывает в AssetName значение MakeUniqueObjectName( ParentPackage, UStaticMesh::StaticClass(), *AssetName).ToString()
2573     Записывает в Package значение CreatePackage( *(ParentPackage->GetPathName() / AssetName ))
2574     Вызывает check(Package)
2575     Вызывает Package->FullyLoad()
2576     Вызывает Package->Modify()
2579     Вызывает UE_LOGF(LogMeshMerging, Warning, "Cannot create %ls %ls.%ls\n" "An object with the same fully qualified name but a different class already exists.\n" "\tExisting Object: %ls\n" "The merged mesh will be named %ls.%ls", *UStaticMesh::StaticClass()->GetName(), *ExistingObject->GetOutermost()->GetPathName(), *ExistingObject->GetName(), *ExistingObject->GetFullName(), *Package->GetPathName(), *AssetName)
2586   Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateRenderStateContext(FindObject<UStaticMesh>(Package, *AssetName));
2588   Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(Package, *AssetName, RF_Public | RF_Standalone);
2589   Вызывает StaticMesh->InitResources()
2591   Объявляет — FString OutputPath = StaticMesh->GetPathName();
2594   Вызывает StaticMesh->SetLightingGuid()
2595   Если (LightMapUVChannel != INDEX_NONE)
2597     Вызывает StaticMesh->SetLightMapResolution(InSettings.TargetLightMapResolution)
2598     Вызывает StaticMesh->SetLightMapCoordinateIndex(LightMapUVChannel)
2602   Записывает в StaticMesh->bSupportRayTracing значение InSettings.bSupportRayTracing
2604   Объявляет — TArray<UMaterialInterface*> ImposterMaterials;
2605   Объявляет — FBox ImposterBounds(EForceInit::ForceInit);
2606   Цикл — for (int32 LODIndex = 0; LODIndex < MergedRawMeshes.Num(); ++LODIndex)
2608     Объявляет — FMeshDescription& MergedMeshLOD = MergedRawMeshes[LODIndex];
2609     Если (MergedMeshLOD.Vertices().Num() > 0 || bContainsImposters)
2611       Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
2614       Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
2615       Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
2616       Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение false
2617       Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
2618       Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
2619       Записывает в SrcModel.BuildSettings.bBuildReversedIndexBuffer значение false
2620       Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение LightMapUVChannel != INDEX_NONE
2621       Записывает в SrcModel.BuildSettings.MinLightmapResolution значение InSettings.bComputedLightMapResolution ? DataTracker.GetLightMapDimension() : InSettings.TargetLightMapResolution
2622       Записывает в SrcModel.BuildSettings.SrcLightmapIndex значение 0
2623       Записывает в SrcModel.BuildSettings.DstLightmapIndex значение LightMapUVChannel != INDEX_NONE ? LightMapUVChannel : 0
2624       Если (!InSettings.bAllowDistanceField)
2626         Записывает в SrcModel.BuildSettings.DistanceFieldResolutionScale значение 0.0f
2629       Если (bContainsImposters)
2632         Вызывает FMeshMergeHelpers::MergeImpostersToMesh(ImposterComponents, MergedMeshLOD, MergedAssetPivot, UniqueMaterials.Num(), ImposterMaterials)
2634         Объявляет — const FTransform PivotTransform = FTransform(MergedAssetPivot);
2635         Перебор — for (const UStaticMeshComponent* Component : ImposterComponents)
2637           Если (Component->GetStaticMesh())
2639             Обновляет ImposterBounds операцией += с Component->GetStaticMesh()->GetBoundingBox().TransformBy(Component->GetComponentToWorld().GetRelativeTransform(PivotTransform))
2644       Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(LODIndex, MergedMeshLOD);
2646       Объявляет — UStaticMesh::FCommitMeshDescriptionParams CommitParams;
2647       Записывает в CommitParams.bUseHashAsGuid значение true
2648       Вызывает StaticMesh->CommitMeshDescription(LODIndex, CommitParams)
2652   Объявляет — auto IsMaterialImportedNameUnique = [&StaticMesh](FName ImportedMaterialSlotName) { for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials()) { #if WITH_EDITOR if (StaticMaterial.ImportedMaterialSlotName == ImportedMaterialSlotName) #else if (StaticMaterial.MaterialSlotName == ImportedMaterialSlotName) #endif { return false; } } return true; };
2669   Перебор — for (UMaterialInterface* Material : UniqueMaterials)
2671     Если (Material && (!Material->IsAsset() && InOuter != GetTransientPackage()))
2674       Если (Material->IsA<UMaterialInstanceDynamic>() || Material->IsA<UMaterialInstanceConstant>())
2677         Записывает в Material значение DuplicateObject<UMaterialInterface>(Material, StaticMesh)
2679       Иначе
2681         Вызывает UE_LOGF(LogMeshMerging, Error, "Merged mesh is referencing a non-asset material (\"%ls\"). This material can't be referenced outside it's package as it is not public. Clearing out material entry in the final mesh.", *Material->GetPathName())
2682         Записывает в Material значение nullptr
2687     Объявляет — FName MaterialSlotName = DataTracker.GetMaterialSlotName(Material);
2688     Объявляет — int32 Counter = 1;
2689     Цикл с условием — while (!IsMaterialImportedNameUnique(MaterialSlotName))
2691       Записывает в MaterialSlotName значение *(DataTracker.GetMaterialSlotName(Material).ToString() + TEXT("_") + FString::FromInt(Counter++))
2694     Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(Material, MaterialSlotName))
2697   Перебор — for(UMaterialInterface* ImposterMaterial : ImposterMaterials)
2700     Объявляет — FName MaterialSlotName = ImposterMaterial->GetFName();
2701     Объявляет — int32 Counter = 1;
2702     Цикл с условием — while (!IsMaterialImportedNameUnique(MaterialSlotName))
2704       Записывает в MaterialSlotName значение *(ImposterMaterial->GetName() + TEXT("_") + FString::FromInt(Counter++))
2706     Вызывает StaticMesh->GetStaticMaterials().Add(FStaticMaterial(ImposterMaterial, MaterialSlotName))
2709   Если (InSettings.bMergePhysicsData)
2711     Вызывает StaticMesh->CreateBodySetup()
2712     Если (BodySetupSource)
2714       Вызывает StaticMesh->GetBodySetup()->CopyBodyPropertiesFrom(BodySetupSource)
2717     Записывает в StaticMesh->GetBodySetup()->AggGeom значение FKAggregateGeom()
2719     Перебор — for (const FKAggregateGeom& Geom : PhysicsGeometry)
2721       Вызывает StaticMesh->GetBodySetup()->AddCollisionFrom(Geom)
2725     Перебор — for (FKConvexElem& ConvexElem : StaticMesh->GetBodySetup()->AggGeom.ConvexElems)
2727       Вызывает ConvexElem.BakeTransformToVerts()
2732   Если (InSettings.bMergeMeshSockets)
2734     Перебор — for (auto& [SocketName, Socket] : MergedSockets)
2736       Вызывает Socket->Rename(nullptr, StaticMesh)
2737       Вызывает StaticMesh->AddSocket(Socket)
2741   Вызывает StaticMesh->GetSectionInfoMap().CopyFrom(SectionInfoMap)
2742   Вызывает StaticMesh->GetOriginalSectionInfoMap().CopyFrom(SectionInfoMap)
2745   Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
2746   Вызывает StaticMesh->SetLightMapResolution(InSettings.bComputedLightMapResolution ? DataTracker.GetLightMapDimension() : InSettings.TargetLightMapResolution)
2749   Вызывает StaticMesh->SetNaniteSettings(InSettings.NaniteSettings)
2751   Ветка препроцессора — #if WITH_EDITOR
2753     Если (GIsAutomationTesting)
2755       Записывает в StaticMesh->BuildCacheAutomationTestGuid значение FGuid::NewGuid()
2760   Вызывает FMeshMergeHelpers::FixupNonStandaloneMaterialReferences(StaticMesh)
2763   Если (ImposterBounds.IsValid)
2765     Объявляет — const FBox StaticMeshBox = StaticMesh->GetBoundingBox();
2766     Объявляет — const FBox CombinedBox = StaticMeshBox + ImposterBounds;
2767     Вызывает StaticMesh->SetPositiveBoundsExtension((CombinedBox.Max - StaticMeshBox.Max))
2768     Вызывает StaticMesh->SetNegativeBoundsExtension((StaticMeshBox.Min - CombinedBox.Min))
2769     Вызывает StaticMesh->CalculateExtendedBounds()
2772   Объявляет — UStaticMesh::FBuildParameters BuildParameters;
2773   Записывает в BuildParameters.bInSilent значение true
2774   Записывает в BuildParameters.bInRebuildUVChannelData значение true
2775   Записывает в BuildParameters.bInEnforceLightmapRestrictions значение true
2777   Вызывает StaticMesh->Build(BuildParameters)
2779   Вызывает OutAssetsToSync.Add(StaticMesh)
2780   Записывает в OutMergedActorLocation значение MergedAssetPivot
2782 Иначе
2784   Вызывает UE_LOGF(LogMeshMerging, Display, "MergeComponentsToStaticMesh: Skipped creation of a static mesh asset as no input meshes were provided")
```

<a id="sym-957475"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361402

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2258 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361402()
```

Лямбда AST · строки 2258–2266

```
2257 Захват лямбды — [&]
2259 Объявляет — const int32 NumberOfLODsAvailable = Adapter.GetNumberOfLODs();
2260 Если (Component->HLODBatchingPolicy != EHLODBatchingPolicy::None)
2262   Возвращает InSettings.bIncludeImposters ? NumberOfLODsAvailable : NumberOfLODsAvailable - 1
2265 Возвращает NumberOfLODsAvailable
```

<a id="sym-957476"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361502

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2308 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361502()
```

Лямбда AST · строки 2308–2327

```
2307 Захват лямбды — [&]
2309 Объявляет — int32 LowestDetailLOD = Adapter.GetNumberOfLODs() - 1;
2310 Если (Component->HLODBatchingPolicy != EHLODBatchingPolicy::None && !InSettings.bIncludeImposters)
2312   Записывает в LowestDetailLOD значение FMath::Max(0, LowestDetailLOD - 1)
2315 Выбор ветви — switch (InSettings.LODSelectionType)
2317   Ветка EMeshLODSelectionType::SpecificLOD
2318     Возвращает FMath::Min(LowestDetailLOD, InSettings.SpecificLOD)
2320   Ветка EMeshLODSelectionType::CalculateLOD
2321     Возвращает FMath::Min(LowestDetailLOD, Utilities->GetLODLevelForScreenSize(Component, FMath::Clamp(ScreenSize, 0.0f, 1.0f)))
2323   Ветка EMeshLODSelectionType::LowestDetailLOD
2324   Ветка default
2325     Возвращает LowestDetailLOD
```

<a id="sym-957477"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361602

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2395 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361602(const UMaterialInterface* InMaterialInterface)
```

Лямбда AST · строки 2395–2402

```
2394 Захват лямбды — [&InSettings, MaterialInterface]
2397 Если (InSettings.bMergeEquivalentMaterials)
2399   Возвращает FMaterialKey(MaterialInterface) == FMaterialKey(InMaterialInterface)
2401 Возвращает MaterialInterface == InMaterialInterface
```

<a id="sym-957478"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361702

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2515 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361702()
```

Лямбда AST · строки 2515–2528

```
2514 Захват лямбды — [&]
2516 Если (InSettings.bGenerateLightMapUV)
2518   Объявляет — const int32 TempChannel = DataTracker.GetAvailableLightMapUVChannel();
2519   Если (TempChannel == INDEX_NONE)
2522     Вызывает UE_LOGF(LogMeshMerging, Warning, "Failed to find an available channel for Lightmap UVs. Lightmap UVs will not be generated.")
2524   Возвращает TempChannel
2527 Возвращает (int32)INDEX_NONE
```

<a id="sym-957479"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361802

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2534 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361802(const FMeshDescription& MeshDescription)
```

Лямбда AST · строки 2534–2534

```
2534 Захват лямбды — []
2534 Возвращает MeshDescription.IsEmpty()
```

<a id="sym-957480"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361902

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2653 · function

```
FMeshMergeUtilities::MergeComponentsToStaticMesh::__anon522e44361902(FName ImportedMaterialSlotName)
```

Лямбда AST с фрагментами · строки 2653–2666

```
2652 Захват лямбды — [&StaticMesh]
2654 Перебор — for (const FStaticMaterial& StaticMaterial : StaticMesh->GetStaticMaterials())
2656   Ветка препроцессора — #if WITH_EDITOR
2657     Если (StaticMaterial.ImportedMaterialSlotName == ImportedMaterialSlotName)
2659       Если (StaticMaterial.MaterialSlotName == ImportedMaterialSlotName)
2659         Операция — 
2662   Возвращает false
2665 Возвращает true
```

<a id="sym-957481"></a>

## FMeshMergeUtilities::CreateMergedMaterial

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2788 · function

```
void FMeshMergeUtilities::CreateMergedMaterial(FMeshMergeDataTracker & InDataTracker,const FMeshMergingSettings & InSettings,const TArray<UStaticMeshComponent * > & InStaticMeshComponentsToMerge,TArray<FStaticMeshComponentAdapter> & InAdapters,const TArray<UMaterialInterface * > & InUniqueMaterials,const TMap<UMaterialInterface *,UMaterialInterface * > & InCollapsedMaterialMap,TMultiMap<FMeshLODKey,MaterialRemapPair> & InOutputMaterialsMap,bool bInMergeAllLODs,bool bInMergeMaterialData,const FVector & InMergedAssetPivot,FFlattenMaterial & OutFlattenMaterial) const
```

AST · строки 2788–3289

```
2790 Вызывает OutFlattenMaterial.ReleaseData()
2792 Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
2793 Вызывает Algo::Transform(InStaticMeshComponentsToMerge, PrimitiveComponents, [](UStaticMeshComponent* SMComponent) { return SMComponent; })
2795 Объявляет — FMaterialProxySettings MaterialProxySettings = InSettings.MaterialSettings;
2796 Если (MaterialProxySettings.ResolveTexelDensity(PrimitiveComponents))
2798   Записывает в MaterialProxySettings.TextureSize значение InDataTracker.GetTextureSizeFromTargetTexelDensity(MaterialProxySettings.TargetTexelDensityPerMeter)
2799   Записывает в MaterialProxySettings.TextureSizingType значение ETextureSizingType::TextureSizingType_UseSingleTextureSize
2802 Объявляет — UMaterialOptions* MaterialOptions = PopulateMaterialOptions(MaterialProxySettings);
2803 Объявляет — TGCObjectScopeGuard<UMaterialOptions> MaterialOptionsGCScopeGuard(MaterialOptions);
2807 Объявляет — TArray<TOptional<FMaterialDataUsage>> CachedMaterialDataUsage;
2808 Вызывает CachedMaterialDataUsage.SetNum(InUniqueMaterials.Num())
2810 Объявляет — auto GetMaterialDataUsage = [&](const int32 InMaterialIndex) { if (!CachedMaterialDataUsage[InMaterialIndex].IsSet()) { CachedMaterialDataUsage[InMaterialIndex] = DetermineMaterialDataUsage(InUniqueMaterials[InMaterialIndex], MaterialOptions); } return CachedMaterialDataUsage[InMaterialIndex].GetValue(); };
2820 Объявляет — auto DoesMaterialUsesVertexData = [&](const int32 InMaterialIndex) { return GetMaterialDataUsage(InMaterialIndex).bUsesVertexData; };
2825 Объявляет — auto DoesMaterialUseWorldPosition = [&](const int32 InMaterialIndex) { return GetMaterialDataUsage(InMaterialIndex).bUsesWorldPosition; };
2831 Объявляет — TArray<float> MaterialImportanceValues;
2832 Вызывает FMaterialUtilities::DetermineMaterialImportance(InUniqueMaterials, MaterialImportanceValues)
2834 Объявляет — TArray<FMeshData> GlobalMeshSettings;
2835 Объявляет — TArray<FMaterialData> GlobalMaterialSettings;
2836 Объявляет — TArray<float> SectionMaterialImportanceValues;
2838 Объявляет — TMap<EMaterialProperty, FIntPoint> PropertySizes;
2839 Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
2841   Если (!Entry.bUseConstantValue && Entry.Property != MP_MAX)
2843     Вызывает PropertySizes.Add(Entry.Property, Entry.bUseCustomSize ? Entry.CustomSize : MaterialOptions->TextureSize)
2849 Объявляет — const bool bGloballyRemapUVs = !bInMergeAllLODs && !InSettings.bReuseMeshLightmapUVs;
2851 Операция — typedef TTuple<UStaticMesh*, int32> FMeshLODTuple;
2852 Операция — typedef TFuture<TArray<FVector2D>> FUVComputeFuture;
2853 Объявляет — TMap<FMeshLODTuple, FUVComputeFuture> MeshLODsTextureCoordinates;
2854 Объявляет — TMap<int32, FMeshLODTuple> MeshDataAwaitingResults;
2856 Цикл — for (TConstRawMeshIterator RawMeshIterator = InDataTracker.GetConstRawMeshIterator(); RawMeshIterator; ++RawMeshIterator)
2858   Объявляет — const FMeshLODKey& Key = RawMeshIterator.Key();
2859   Объявляет — const FMeshDescription& RawMesh = RawMeshIterator.Value();
2860   Объявляет — const bool bRequiresUniqueUVs = InDataTracker.DoesMeshLODRequireUniqueUVs(Key);
2862   Объявляет — const FMeshDescription* MeshDescription = InDataTracker.GetRawMeshPtr(Key);
2863   Объявляет — UStaticMeshComponent* Component = InStaticMeshComponentsToMerge[Key.GetMeshIndex()];
2864   Объявляет — UStaticMesh* StaticMesh = Component->GetStaticMesh();
2867   Объявляет — TArray<SectionRemapPair> SectionRemapPairs;
2868   Вызывает InDataTracker.GetMappingsForMeshLOD(Key, SectionRemapPairs)
2871   Объявляет — TMap<UMaterialInterface*, TArray<int32>> MaterialAndSectionIndices;
2873   Перебор — for (const SectionRemapPair& RemapPair : SectionRemapPairs)
2875     Объявляет — const int32 UniqueIndex = RemapPair.Value;
2876     Объявляет — const int32 SectionIndex = RemapPair.Key;
2877     Объявляет — TArray<int32>& SectionIndices = MaterialAndSectionIndices.FindOrAdd(InCollapsedMaterialMap.FindChecked(InDataTracker.GetMaterialForSectionIndex(UniqueIndex)));
2878     Вызывает SectionIndices.Add(SectionIndex)
2881   Перебор — for (TPair<UMaterialInterface*, TArray<int32>>& MaterialSectionIndexPair : MaterialAndSectionIndices)
2883     Объявляет — UMaterialInterface* Material = MaterialSectionIndexPair.Key;
2884     Объявляет — const int32 MaterialIndex = InUniqueMaterials.IndexOfByKey(Material);
2885     Объявляет — const TArray<int32>& SectionIndices = MaterialSectionIndexPair.Value;
2887     Объявляет — FMaterialData MaterialData;
2888     Записывает в MaterialData.Material значение InCollapsedMaterialMap.FindChecked(Material)
2889     Записывает в MaterialData.PropertySizes значение PropertySizes
2891     Объявляет — FMeshData NewMeshData;
2892     Объявляет — const bool bUseMeshData = bGloballyRemapUVs || (InSettings.bUseVertexDataForBakingMaterial && (bRequiresUniqueUVs || DoesMaterialUsesVertexData(MaterialIndex)));
2893     Если (bUseMeshData)
2895       Записывает в NewMeshData.Mesh значение Key.GetMesh()
2896       Записывает в NewMeshData.MeshDescription значение MeshDescription
2897       Записывает в NewMeshData.VertexColorHash значение Key.GetVertexColorHash()
2898       Записывает в NewMeshData.bMirrored значение Component->GetComponentTransform().GetDeterminant() < 0.0f
2899       Записывает в NewMeshData.MaterialIndices значение SectionIndices
2900       Если (!Component->GetCustomPrimitiveData().Data.IsEmpty())
2902         Записывает в NewMeshData.PrimitiveData значение FPrimitiveData()
2903         Записывает в NewMeshData.PrimitiveData->CustomPrimitiveData значение &Component->GetCustomPrimitiveData()
2907     Объявляет — auto CompareMaterialData = [&InSettings](const FMaterialData& LHS, const FMaterialData& RHS) { return InSettings.bMergeEquivalentMaterials ? FMaterialKey(LHS.Material) == FMaterialKey(RHS.Material) : LHS.Material == RHS.Material; };
2912     Объявляет — auto CompareCustomPrimitiveData = [](const FCustomPrimitiveData* LHS, const FCustomPrimitiveData* RHS) { // Return true if both are null, false if one of them is null - otherwise, compare content return (!LHS && !RHS) ? true : (!LHS || !RHS) ? false : (*LHS == *RHS); };
2918     Объявляет — auto ComparePrimitiveData = [&CompareCustomPrimitiveData](const TOptional<FPrimitiveData>& LHS, const TOptional<FPrimitiveData>& RHS) { // Return true if both are null, false if one of them is null - otherwise, compare content return (!LHS && !RHS) ? true : (!LHS || !RHS) ? false : CompareCustomPrimitiveData(LHS->CustomPrimitiveData, RHS->CustomPrimitiveData); };
2925     Объявляет — const bool bMaterialNeedsUniqueInstances = DoesMaterialUseWorldPosition(MaterialIndex);
2927     Объявляет — auto CompareMeshData = [&ComparePrimitiveData, bMaterialNeedsUniqueInstances](const FMeshData& LHS, const FMeshData& RHS) { return (LHS.Mesh == RHS.Mesh) && (!bMaterialNeedsUniqueInstances || LHS.MeshDescription == RHS.MeshDescription) && (LHS.MaterialIndices == RHS.MaterialIndices) && (LHS.bMirrored == RHS.bMirrored) && (LHS.VertexColorHash == RHS.VertexColorHash) && ComparePrimitiveData(LHS.PrimitiveData, RHS.PrimitiveData); };
2933     Объявляет — int32 MeshDataIndex = INDEX_NONE;
2934     Цикл — for (int32 GlobalMaterialSettingsIndex = 0; GlobalMaterialSettingsIndex < GlobalMaterialSettings.Num(); ++GlobalMaterialSettingsIndex)
2936       Если (CompareMaterialData(GlobalMaterialSettings[GlobalMaterialSettingsIndex], MaterialData) && CompareMeshData(GlobalMeshSettings[GlobalMaterialSettingsIndex], NewMeshData))
2939         Записывает в MeshDataIndex значение GlobalMaterialSettingsIndex
2940         Выходит из ближайшего цикла или switch — break;
2945     Если (MeshDataIndex == INDEX_NONE)
2948       Записывает в MeshDataIndex значение GlobalMeshSettings.Num()
2950       Объявляет — FMeshData& MeshData = GlobalMeshSettings.Emplace_GetRef(NewMeshData);
2951       Вызывает GlobalMaterialSettings.Add(MaterialData)
2952       Вызывает SectionMaterialImportanceValues.Add(MaterialImportanceValues[MaterialIndex])
2954       Если (bUseMeshData)
2958         Если (bRequiresUniqueUVs || MeshData.MeshDescription->VertexInstances().Num() > 0)
2961           Объявляет — const int32 LightMapUVIndex = StaticMesh->GetLightMapCoordinateIndex();
2963           Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = FStaticMeshConstAttributes(*MeshData.MeshDescription).GetVertexInstanceUVs();
2964           Если (InSettings.bReuseMeshLightmapUVs && VertexInstanceUVs.GetNumElements() > 0 && VertexInstanceUVs.GetNumChannels() > LightMapUVIndex)
2966             Записывает в MeshData.TextureCoordinateIndex значение LightMapUVIndex
2968           Иначе
2971             Объявляет — FMeshLODTuple Tuple(Key.GetMesh(), Key.GetLODIndex());
2972             Если (!MeshLODsTextureCoordinates.Find(Tuple))
2975               Вызывает MeshLODsTextureCoordinates.Add(Tuple, Async(EAsyncExecution::Thread, [MeshDescription, MaterialOptions, this]() { FStaticMeshOperations::FGenerateUVOptions GenerateUVOptions; GenerateUVOptions.TextureResolution = MaterialOptions->TextureSize.GetMax(); GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes = false; GenerateUVOptions.UVMethod = GetUVGenerationMethodToUse(); TArray<FVector2D> UniqueTextureCoordinates; FStaticMeshOperations::GenerateUV(*MeshDescription, GenerateUVOptions, UniqueTextureCoordinates); if (GenerateUVOptions.UVMethod == FStaticMeshOperations::EGenerateUVMethod::Legacy) { ScaleTextureCoordinatesToBox(FBox2D(FVector2D::ZeroVector, FVector2D(1, 1)), UniqueTextureCoordinates); } return UniqueTextureCoordinates; }))
2994             Вызывает MeshDataAwaitingResults.Add(MeshDataIndex, Tuple)
2998         Вызывает InAdapters[Key.GetMeshIndex()].ApplySettings(Key.GetLODIndex(), MeshData)
3002     Перебор — for (const auto& OriginalSectionIndex : SectionIndices)
3004       Вызывает InOutputMaterialsMap.Add(Key, MaterialRemapPair(OriginalSectionIndex, MeshDataIndex))
3010 Перебор — for (auto MeshData : MeshDataAwaitingResults)
3012   Записывает в GlobalMeshSettings[MeshData.Key].CustomTextureCoordinates значение MeshLODsTextureCoordinates[MeshData.Value].Get()
3015 Объявляет — TArray<FMeshData*> MeshSettingPtrs;
3016 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMeshSettings.Num(); ++SettingsIndex)
3018   Вызывает MeshSettingPtrs.Add(&GlobalMeshSettings[SettingsIndex])
3021 Объявляет — TArray<FMaterialData*> MaterialSettingPtrs;
3022 Цикл — for (int32 SettingsIndex = 0; SettingsIndex < GlobalMaterialSettings.Num(); ++SettingsIndex)
3024   Вызывает MaterialSettingPtrs.Add(&GlobalMaterialSettings[SettingsIndex])
3027 Если (bGloballyRemapUVs)
3031   Объявляет — FMeshMergingSettings RemapUVMergeSettings = InSettings;
3034   Записывает в RemapUVMergeSettings.bBakeVertexDataToMesh значение true
3037   Перебор — for (EUVOutput& OutputUV : RemapUVMergeSettings.OutputUVs)
3039     Записывает в OutputUV значение EUVOutput::OutputChannel
3042   Объявляет — TArray<FMeshDescription> MergedRawMeshes;
3043   Вызывает CreateMergedRawMeshes(InDataTracker, RemapUVMergeSettings, InStaticMeshComponentsToMerge, InUniqueMaterials, InCollapsedMaterialMap, InOutputMaterialsMap, false, false, InMergedAssetPivot, MergedRawMeshes)
3049   Объявляет — bool bAnyMaterialUsesWorldPosition = false;
3050   Цикл — for (int32 MaterialIndex = 0; MaterialIndex < InUniqueMaterials.Num(); ++MaterialIndex)
3052     Если (DoesMaterialUseWorldPosition(MaterialIndex))
3054       Записывает в bAnyMaterialUsesWorldPosition значение true
3055       Выходит из ближайшего цикла или switch — break;
3059   Объявляет — FStaticMeshOperations::FGenerateUVOptions GenerateUVOptions;
3060   Записывает в GenerateUVOptions.TextureResolution значение MaterialOptions->TextureSize.GetMax()
3061   Записывает в GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes значение !bAnyMaterialUsesWorldPosition
3062   Записывает в GenerateUVOptions.UVMethod значение GetUVGenerationMethodToUse()
3064   Объявляет — TArray<FVector2D> GlobalTextureCoordinates;
3065   Объявляет — bool bSuccess = FStaticMeshOperations::GenerateUV(MergedRawMeshes[0], GenerateUVOptions, GlobalTextureCoordinates);
3066   Если (bSuccess)
3068     Если (GenerateUVOptions.UVMethod == FStaticMeshOperations::EGenerateUVMethod::Legacy)
3070       Вызывает ScaleTextureCoordinatesToBox(FBox2D(FVector2D::ZeroVector, FVector2D(1, 1)), GlobalTextureCoordinates)
3075     Объявляет — int32 GlobalUVIndex = 0;
3076     Цикл — for (TConstRawMeshIterator RawMeshIterator = InDataTracker.GetConstRawMeshIterator(); RawMeshIterator; ++RawMeshIterator)
3078       Объявляет — const FMeshLODKey& Key = RawMeshIterator.Key();
3079       Объявляет — const FMeshDescription& RawMesh = RawMeshIterator.Value();
3082       Объявляет — TArray<FVector2D> UniqueTextureCoordinates;
3083       Вызывает UniqueTextureCoordinates.SetNumUninitialized(RawMesh.VertexInstances().Num())
3084       Перебор — for (FVector2D& UniqueTextureCoordinate : UniqueTextureCoordinates)
3086         Записывает в UniqueTextureCoordinate значение GlobalTextureCoordinates[GlobalUVIndex++]
3090       Перебор — for (FMeshData& MeshData : GlobalMeshSettings)
3092         Если (MeshData.MeshDescription == &RawMesh)
3094           Записывает в MeshData.CustomTextureCoordinates значение UniqueTextureCoordinates
3100     Перебор — for (FMaterialData& MaterialData : GlobalMaterialSettings)
3102       Записывает в MaterialData.bPerformBorderSmear значение false
3105   Иначе
3107     Вызывает UE_LOGF(LogMeshMerging, Warning, "GenerateUV: Failed to pack UVs for static mesh")
3111 Объявляет — TArray<FFlattenMaterial> FlattenedMaterials;
3114 Объявляет — TArray<FBakeOutput> BakeOutputs;
3115 Объявляет — IMaterialBakingModule& Module = FModuleManager::Get().LoadModuleChecked<IMaterialBakingModule>("MaterialBaking");
3119 Если (bGloballyRemapUVs)
3121   Объявляет — FBakeOutput& BakeOutput = BakeOutputs.Emplace_GetRef();
3122   Вызывает Module.BakeMaterials(MaterialSettingPtrs, MeshSettingPtrs, BakeOutput)
3124 Иначе
3126   Вызывает Module.BakeMaterials(MaterialSettingPtrs, MeshSettingPtrs, BakeOutputs)
3130 Объявляет — TArray<FColor> ConstantData;
3131 Объявляет — FIntPoint ConstantSize(1, 1);
3132 Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
3134   Если (Entry.bUseConstantValue && Entry.Property != MP_MAX)
3136     Вызывает ConstantData.SetNum(1, EAllowShrinking::No)
3137     Записывает в ConstantData[0] значение FLinearColor(Entry.ConstantValue, Entry.ConstantValue, Entry.ConstantValue).ToFColor(true)
3138     Перебор — for (FBakeOutput& Output : BakeOutputs)
3140       Вызывает Output.PropertyData.Add(Entry.Property, ConstantData)
3141       Вызывает Output.PropertySizes.Add(Entry.Property, ConstantSize)
3146 Вызывает TransferOutputToFlatMaterials(GlobalMaterialSettings, BakeOutputs, FlattenedMaterials)
3149 Если (!bGloballyRemapUVs)
3152   Перебор — for (FFlattenMaterial& InMaterial : FlattenedMaterials)
3154     Вызывает FMaterialUtilities::OptimizeFlattenMaterial(InMaterial)
3158 Перебор — for (const FPropertyEntry& Entry : MaterialOptions->Properties)
3160   Если (Entry.Property != MP_MAX)
3162     Объявляет — EFlattenMaterialProperties OldProperty = ToFlattenProperty(Entry.Property);
3163     Если (ensure(OldProperty != EFlattenMaterialProperties::NumFlattenMaterialProperties))
3165       Вызывает OutFlattenMaterial.SetPropertySize(OldProperty, Entry.bUseCustomSize ? Entry.CustomSize : MaterialOptions->TextureSize)
3170 Объявляет — TArray<FUVOffsetScalePair> UVTransforms;
3171 Если (bGloballyRemapUVs)
3175   Объявляет — TArray<FBox2D> MaterialBoxes;
3176   Вызывает MaterialBoxes.SetNumUninitialized(GlobalMaterialSettings.Num())
3177   Перебор — for (FBox2D& Box2D : MaterialBoxes)
3179     Записывает в Box2D значение FBox2D(FVector2D(0.0f, 0.0f), FVector2D(1.0f, 1.0f))
3182   Вызывает FlattenBinnedMaterials(FlattenedMaterials, MaterialBoxes, 0, true, OutFlattenMaterial, UVTransforms)
3184   Объявляет — static const FUVOffsetScalePair NoUVTransform = { FVector2D::Zero(), FVector2D::One() };
3185   Вызывает UVTransforms.Init(NoUVTransform, GlobalMaterialSettings.Num())
3187 Иначе
3190   Объявляет — float TotalValue = 0.0f;
3191   Перебор — for (const float& Value : SectionMaterialImportanceValues)
3193     Обновляет TotalValue операцией += с Value
3196   Объявляет — float Multiplier = 1.0f / TotalValue;
3198   Перебор — for (float& Value : SectionMaterialImportanceValues)
3200     Обновляет Value операцией *= с Multiplier
3204   Если (InSettings.bUseTextureBinning)
3206     Объявляет — TArray<FBox2D> MaterialBoxes;
3207     Вызывает FMaterialUtilities::GeneratedBinnedTextureSquares(FVector2D(1.0f, 1.0f), SectionMaterialImportanceValues, MaterialBoxes)
3208     Вызывает FlattenBinnedMaterials(FlattenedMaterials, MaterialBoxes, InSettings.GutterSize, false, OutFlattenMaterial, UVTransforms)
3210   Иначе
3212     Вызывает MergeFlattenedMaterials(FlattenedMaterials, InSettings.GutterSize, OutFlattenMaterial, UVTransforms)
3217 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < InStaticMeshComponentsToMerge.Num(); ++ComponentIndex)
3219   Объявляет — TArray<uint32> ProcessedMaterials;
3220   Перебор — for (TPair<FMeshLODKey, MaterialRemapPair>& MappingPair : InOutputMaterialsMap)
3222     Если (MappingPair.Key.GetMeshIndex() == ComponentIndex && !ProcessedMaterials.Contains(MappingPair.Value.Key))
3225       Объявляет — FMeshDescription* RawMesh = InDataTracker.GetRawMeshPtr(MappingPair.Key);
3227       Объявляет — FMeshData& MeshData = GlobalMeshSettings[MappingPair.Value.Value];
3228       Объявляет — const FUVOffsetScalePair& UVTransform = UVTransforms[MappingPair.Value.Value];
3230       Объявляет — const uint32 MaterialIndex = MappingPair.Value.Key;
3231       Вызывает ProcessedMaterials.Add(MaterialIndex)
3232       Если (RawMesh->Vertices().Num())
3234         Объявляет — TVertexInstanceAttributesRef<FVector2f> VertexInstanceUVs = FStaticMeshAttributes(*RawMesh).GetVertexInstanceUVs();
3235         Объявляет — int32 NumUVChannel = FMath::Min(VertexInstanceUVs.GetNumChannels(), (int32)MAX_MESH_TEXTURE_COORDS);
3236         Цикл — for (int32 UVChannelIdx = 0; UVChannelIdx < NumUVChannel; ++UVChannelIdx)
3238           Объявляет — int32 VertexIndex = 0;
3239           Перебор — for (FVertexInstanceID VertexInstanceID : RawMesh->VertexInstances().GetElementIDs())
3241             Объявляет — FVector2D UV = FVector2D(VertexInstanceUVs.Get(VertexInstanceID, UVChannelIdx));
3242             Если (UVChannelIdx == 0)
3244               Если (MeshData.CustomTextureCoordinates.Num())
3246                 Записывает в UV значение MeshData.CustomTextureCoordinates[VertexIndex]
3248               Иначе
3248                 Если (MeshData.TextureCoordinateIndex != 0)
3250                   Вызывает check(MeshData.TextureCoordinateIndex < NumUVChannel)
3251                   Записывает в UV значение FVector2D(VertexInstanceUVs.Get(VertexInstanceID, MeshData.TextureCoordinateIndex))
3255             Объявляет — const TArray<FPolygonID>& Polygons = RawMesh->GetVertexInstanceConnectedPolygons(VertexInstanceID);
3256             Перебор — for (FPolygonID PolygonID : Polygons)
3258               Объявляет — FPolygonGroupID PolygonGroupID = RawMesh->GetPolygonPolygonGroup(PolygonID);
3259               Если (PolygonGroupID.GetValue() == MaterialIndex)
3261                 Если (UVTransform.Value != FVector2D::ZeroVector)
3263                   Вызывает VertexInstanceUVs.Set(VertexInstanceID, UVChannelIdx, FVector2f(UV * UVTransform.Value + UVTransform.Key))
3264                   Выходит из ближайшего цикла или switch — break;
3268             Операция — VertexIndex++
3276 Цикл — for (TRawMeshIterator Iterator = InDataTracker.GetRawMeshIterator(); Iterator; ++Iterator)
3278   Объявляет — FMeshDescription& RawMesh = Iterator.Value();
3280   Объявляет — TMap<FPolygonGroupID, FPolygonGroupID> RemapPolygonGroups;
3281   Перебор — for (FPolygonGroupID PolygonGroupID : RawMesh.PolygonGroups().GetElementIDs())
3283     Вызывает RemapPolygonGroups.Add(PolygonGroupID, FPolygonGroupID(0))
3285   Вызывает RawMesh.RemapPolygonGroups(RemapPolygonGroups)
3288 Записывает в OutFlattenMaterial.UVChannel значение INDEX_NONE
```

<a id="sym-957482"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361a02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2793 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361a02(UStaticMeshComponent* SMComponent)
```

Лямбда AST · строки 2793–2793

```
2793 Захват лямбды — []
2793 Возвращает SMComponent
```

<a id="sym-957483"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361b02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2811 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361b02(const int32 InMaterialIndex)
```

Лямбда AST · строки 2811–2818

```
2810 Захват лямбды — [&]
2812 Если (!CachedMaterialDataUsage[InMaterialIndex].IsSet())
2814   Записывает в CachedMaterialDataUsage[InMaterialIndex] значение DetermineMaterialDataUsage(InUniqueMaterials[InMaterialIndex], MaterialOptions)
2817 Возвращает CachedMaterialDataUsage[InMaterialIndex].GetValue()
```

<a id="sym-957484"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361c02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2821 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361c02(const int32 InMaterialIndex)
```

Лямбда AST · строки 2821–2823

```
2820 Захват лямбды — [&]
2822 Возвращает GetMaterialDataUsage(InMaterialIndex).bUsesVertexData
```

<a id="sym-957485"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361d02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2826 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361d02(const int32 InMaterialIndex)
```

Лямбда AST · строки 2826–2828

```
2825 Захват лямбды — [&]
2827 Возвращает GetMaterialDataUsage(InMaterialIndex).bUsesWorldPosition
```

<a id="sym-957486"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361e02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2908 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361e02(const FMaterialData& LHS, const FMaterialData& RHS)
```

Лямбда AST · строки 2908–2910

```
2907 Захват лямбды — [&InSettings]
2909 Возвращает InSettings.bMergeEquivalentMaterials ? FMaterialKey(LHS.Material) == FMaterialKey(RHS.Material) : LHS.Material == RHS.Material
```

<a id="sym-957487"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361f02

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2913 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44361f02(const FCustomPrimitiveData* LHS, const FCustomPrimitiveData* RHS)
```

Лямбда AST · строки 2913–2916

```
2912 Захват лямбды — []
2915 Возвращает (!LHS && !RHS) ? true : (!LHS || !RHS) ? false : (*LHS == *RHS)
```

<a id="sym-957488"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362002

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2919 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362002(const TOptional<FPrimitiveData>& LHS, const TOptional<FPrimitiveData>& RHS)
```

Лямбда AST · строки 2919–2922

```
2918 Захват лямбды — [&CompareCustomPrimitiveData]
2921 Возвращает (!LHS && !RHS) ? true : (!LHS || !RHS) ? false : CompareCustomPrimitiveData(LHS->CustomPrimitiveData, RHS->CustomPrimitiveData)
```

<a id="sym-957489"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362102

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2928 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362102(const FMeshData& LHS, const FMeshData& RHS)
```

Лямбда AST · строки 2928–2930

```
2927 Захват лямбды — [&ComparePrimitiveData, bMaterialNeedsUniqueInstances]
2929 Возвращает (LHS.Mesh == RHS.Mesh) && (!bMaterialNeedsUniqueInstances || LHS.MeshDescription == RHS.MeshDescription) && (LHS.MaterialIndices == RHS.MaterialIndices) && (LHS.bMirrored == RHS.bMirrored) && (LHS.VertexColorHash == RHS.VertexColorHash) && ComparePrimitiveData(LHS.PrimitiveData, RHS.PrimitiveData)
```

<a id="sym-957490"></a>

## FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362202

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 2976 · function

```
FMeshMergeUtilities::CreateMergedMaterial::__anon522e44362202()
```

Лямбда AST · строки 2976–2991

```
2975 Захват лямбды — [MeshDescription, MaterialOptions, this]
2977 Объявляет — FStaticMeshOperations::FGenerateUVOptions GenerateUVOptions;
2978 Записывает в GenerateUVOptions.TextureResolution значение MaterialOptions->TextureSize.GetMax()
2979 Записывает в GenerateUVOptions.bMergeTrianglesWithIdenticalAttributes значение false
2980 Записывает в GenerateUVOptions.UVMethod значение GetUVGenerationMethodToUse()
2982 Объявляет — TArray<FVector2D> UniqueTextureCoordinates;
2983 Вызывает FStaticMeshOperations::GenerateUV(*MeshDescription, GenerateUVOptions, UniqueTextureCoordinates)
2985 Если (GenerateUVOptions.UVMethod == FStaticMeshOperations::EGenerateUVMethod::Legacy)
2987   Вызывает ScaleTextureCoordinatesToBox(FBox2D(FVector2D::ZeroVector, FVector2D(1, 1)), UniqueTextureCoordinates)
2990 Возвращает UniqueTextureCoordinates
```

<a id="sym-957491"></a>

## FMeshMergeUtilities::CreateMergedRawMeshes

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3291 · function

```
void FMeshMergeUtilities::CreateMergedRawMeshes(FMeshMergeDataTracker & InDataTracker,const FMeshMergingSettings & InSettings,const TArray<UStaticMeshComponent * > & InStaticMeshComponentsToMerge,const TArray<UMaterialInterface * > & InUniqueMaterials,const TMap<UMaterialInterface *,UMaterialInterface * > & InCollapsedMaterialMap,const TMultiMap<FMeshLODKey,MaterialRemapPair> & InOutputMaterialsMap,bool bInMergeAllLODs,bool bInMergeMaterialData,const FVector & InMergedAssetPivot,TArray<FMeshDescription> & OutMergedRawMeshes) const
```

AST с фрагментами · строки 3291–3496

```
3293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMeshMergeUtilities::CreateMergedRawMeshes)
3295 Если (bInMergeAllLODs)
3297   Вызывает OutMergedRawMeshes.AddDefaulted(InDataTracker.GetNumLODsForMergedMesh())
3298   Цикл — for (TConstLODIndexIterator Iterator = InDataTracker.GetLODIndexIterator(); Iterator; ++Iterator)
3301     Объявляет — const int32 LODIndex = *Iterator;
3302     Объявляет — FMeshDescription& MergedMesh = OutMergedRawMeshes[LODIndex];
3303     Вызывает FStaticMeshAttributes(MergedMesh).Register()
3305     Цикл — for (int32 ComponentIndex = 0; ComponentIndex < InStaticMeshComponentsToMerge.Num(); ++ComponentIndex)
3307       Объявляет — int32 RetrievedLODIndex = LODIndex;
3308       Объявляет — FMeshDescription* RawMeshPtr = InDataTracker.TryFindRawMeshForLOD(ComponentIndex, RetrievedLODIndex);
3310       Если (RawMeshPtr != nullptr)
3312         Вызывает InDataTracker.AddComponentToWedgeMapping(ComponentIndex, LODIndex, MergedMesh.VertexInstances().Num())
3314         Объявляет — FStaticMeshOperations::FAppendSettings AppendSettings;
3316         Записывает в AppendSettings.PolygonGroupsDelegate значение FAppendPolygonGroupsDelegate::CreateLambda([&bInMergeMaterialData, &InDataTracker, &InOutputMaterialsMap, &ComponentIndex, &LODIndex](const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups) { TPolygonGroupAttributesConstRef<FName> SourceImportedMaterialSlotNames = SourceMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName); TPolygonGroupAttributesRef<FName> TargetImportedMaterialSlotNames = TargetMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName); //Copy the polygon group if (bInMergeMaterialData) { FPolygonGroupID PolygonGroupID(0); if (!TargetMesh.PolygonGroups().IsValid(PolygonGroupID)) { TargetMesh.CreatePolygonGroupWithID(PolygonGroupID); TargetImportedMaterialSlotNames[PolygonGroupID] = SourceMesh.PolygonGroups().IsValid(PolygonGroupID) ? SourceImportedMaterialSlotNames[PolygonGroupID] : FName(TEXT("DefaultMaterialName")); } for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs()) { RemapPolygonGroups.Add(SourcePolygonGroupID, PolygonGroupID); } } else { TArray<SectionRemapPair> SectionMappings; InDataTracker.GetMappingsForMeshLOD(FMeshLODKey(ComponentIndex, LODIndex), SectionMappings); for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs()) { // First map from original section index to unique material index int32 UniqueIndex = INDEX_NONE; // then map to the output material map, if any if (InOutputMaterialsMap.Num() > 0) { TArray<MaterialRemapPair> MaterialMappings; InOutputMaterialsMap.MultiFind(FMeshLODKey(ComponentIndex, LODIndex), MaterialMappings); for (MaterialRemapPair& Pair : MaterialMappings) { if (Pair.Key == SourcePolygonGroupID.GetValue()) { UniqueIndex = Pair.Value; break; } } // Note that at this point UniqueIndex is NOT a material index, but a unique section index! } if(UniqueIndex == INDEX_NONE) { UniqueIndex = SourcePolygonGroupID.GetValue(); } FPolygonGroupID TargetPolygonGroupID(UniqueIndex); if (!TargetMesh.PolygonGroups().IsValid(TargetPolygonGroupID)) { while (TargetMesh.PolygonGroups().Num() <= UniqueIndex) { TargetPolygonGroupID = TargetMesh.CreatePolygonGroup(); } check(TargetPolygonGroupID.GetValue() == UniqueIndex); TargetImportedMaterialSlotNames[TargetPolygonGroupID] = SourceImportedMaterialSlotNames[SourcePolygonGroupID]; } RemapPolygonGroups.Add(SourcePolygonGroupID, TargetPolygonGroupID); } } })
3377         Записывает в AppendSettings.bMergeVertexColor значение InSettings.bBakeVertexDataToMesh
3378         Записывает в AppendSettings.MergedAssetPivot значение InMergedAssetPivot
3379         Цикл — for (int32 ChannelIdx = 0; ChannelIdx < FStaticMeshOperations::FAppendSettings::MAX_NUM_UV_CHANNELS; ++ChannelIdx)
3381           Записывает в AppendSettings.bMergeUVChannels[ChannelIdx] значение InDataTracker.DoesUVChannelContainData(ChannelIdx, LODIndex) && InSettings.OutputUVs[ChannelIdx] == EUVOutput::OutputChannel
3383         Вызывает FStaticMeshOperations::AppendMeshDescription(*RawMeshPtr, MergedMesh, AppendSettings)
3388     Объявляет — TArray<FPolygonGroupID> PolygonGroupToRemove;
3389     Перебор — for (FPolygonGroupID PolygonGroupID : MergedMesh.PolygonGroups().GetElementIDs())
3391       Если (MergedMesh.GetPolygonGroupPolygonIDs(PolygonGroupID).Num() < 1)
3393         Вызывает PolygonGroupToRemove.Add(PolygonGroupID)
3397     Перебор — for (FPolygonGroupID PolygonGroupID : PolygonGroupToRemove)
3399       Вызывает MergedMesh.DeletePolygonGroup(PolygonGroupID)
3403 Иначе
3405   Объявляет — FMeshDescription& MergedMesh = OutMergedRawMeshes.AddDefaulted_GetRef();
3406   Вызывает FStaticMeshAttributes(MergedMesh).Register()
3408   Цикл — for (int32 ComponentIndex = 0; ComponentIndex < InStaticMeshComponentsToMerge.Num(); ++ComponentIndex)
3410     Объявляет — int32 LODIndex = 0;
3412     Объявляет — FMeshDescription* RawMeshPtr = InDataTracker.FindRawMeshAndLODIndex(ComponentIndex, LODIndex);
3414     Если (RawMeshPtr != nullptr)
3416       Объявляет — FMeshDescription& RawMesh = *RawMeshPtr;
3418       Объявляет — const int32 TargetLODIndex = 0;
3419       Вызывает InDataTracker.AddComponentToWedgeMapping(ComponentIndex, TargetLODIndex, MergedMesh.VertexInstances().Num())
3421       Объявляет — FStaticMeshOperations::FAppendSettings AppendSettings;
3423       Записывает в AppendSettings.PolygonGroupsDelegate значение FAppendPolygonGroupsDelegate::CreateLambda([&bInMergeMaterialData, &InDataTracker, &InOutputMaterialsMap, &ComponentIndex, &LODIndex](const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups) { TPolygonGroupAttributesConstRef<FName> SourceImportedMaterialSlotNames = SourceMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName); TPolygonGroupAttributesRef<FName> TargetImportedMaterialSlotNames = TargetMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName); //Copy the polygon group if (bInMergeMaterialData) { FPolygonGroupID PolygonGroupID(0); if (!TargetMesh.PolygonGroups().IsValid(PolygonGroupID)) { TargetMesh.CreatePolygonGroupWithID(PolygonGroupID); TargetImportedMaterialSlotNames[PolygonGroupID] = SourceMesh.PolygonGroups().IsValid(PolygonGroupID) ? SourceImportedMaterialSlotNames[PolygonGroupID] : FName(TEXT("DefaultMaterialName")); } for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs()) { RemapPolygonGroups.Add(SourcePolygonGroupID, PolygonGroupID); } } else { TArray<SectionRemapPair> SectionMappings; InDataTracker.GetMappingsForMeshLOD(FMeshLODKey(ComponentIndex, LODIndex), SectionMappings); for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs()) { // First map from original section index to unique material index int32 UniqueIndex = INDEX_NONE; // then map to the output material map, if any if (InOutputMaterialsMap.Num() > 0) { TArray<MaterialRemapPair> MaterialMappings; InOutputMaterialsMap.MultiFind(FMeshLODKey(ComponentIndex, LODIndex), MaterialMappings); for (MaterialRemapPair& Pair : MaterialMappings) { if (Pair.Key == SourcePolygonGroupID.GetValue()) { UniqueIndex = Pair.Value; break; } } // Note that at this point UniqueIndex is NOT a material index, but a unique section index! } //Fallback if(UniqueIndex == INDEX_NONE) { UniqueIndex = SourcePolygonGroupID.GetValue(); } FPolygonGroupID TargetPolygonGroupID(UniqueIndex); if (!TargetMesh.PolygonGroups().IsValid(TargetPolygonGroupID)) { while (TargetMesh.PolygonGroups().Num() <= UniqueIndex) { TargetPolygonGroupID = TargetMesh.CreatePolygonGroup(); } check(TargetPolygonGroupID.GetValue() == UniqueIndex); TargetImportedMaterialSlotNames[TargetPolygonGroupID] = SourceImportedMaterialSlotNames[SourcePolygonGroupID]; } RemapPolygonGroups.Add(SourcePolygonGroupID, TargetPolygonGroupID); } } })
3486       Записывает в AppendSettings.bMergeVertexColor значение InSettings.bBakeVertexDataToMesh
3487       Записывает в AppendSettings.MergedAssetPivot значение InMergedAssetPivot
3488       Цикл — for (int32 ChannelIdx = 0; ChannelIdx < FStaticMeshOperations::FAppendSettings::MAX_NUM_UV_CHANNELS; ++ChannelIdx)
3490         Записывает в AppendSettings.bMergeUVChannels[ChannelIdx] значение InDataTracker.DoesUVChannelContainData(ChannelIdx, LODIndex) && InSettings.OutputUVs[ChannelIdx] == EUVOutput::OutputChannel
3492       Вызывает FStaticMeshOperations::AppendMeshDescription(*RawMeshPtr, MergedMesh, AppendSettings)
```

<a id="sym-957492"></a>

## FMeshMergeUtilities::CreateMergedRawMeshes::__anon522e44362302

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3317 · function

```
FMeshMergeUtilities::CreateMergedRawMeshes::__anon522e44362302(const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups)
```

Лямбда AST · строки 3317–3376

```
3316 Захват лямбды — [&bInMergeMaterialData, &InDataTracker, &InOutputMaterialsMap, &ComponentIndex, &LODIndex]
3318 Объявляет — TPolygonGroupAttributesConstRef<FName> SourceImportedMaterialSlotNames = SourceMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
3319 Объявляет — TPolygonGroupAttributesRef<FName> TargetImportedMaterialSlotNames = TargetMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
3321 Если (bInMergeMaterialData)
3323   Объявляет — FPolygonGroupID PolygonGroupID(0);
3324   Если (!TargetMesh.PolygonGroups().IsValid(PolygonGroupID))
3326     Вызывает TargetMesh.CreatePolygonGroupWithID(PolygonGroupID)
3327     Записывает в TargetImportedMaterialSlotNames[PolygonGroupID] значение SourceMesh.PolygonGroups().IsValid(PolygonGroupID) ? SourceImportedMaterialSlotNames[PolygonGroupID] : FName(TEXT("DefaultMaterialName"))
3329   Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
3331     Вызывает RemapPolygonGroups.Add(SourcePolygonGroupID, PolygonGroupID)
3334 Иначе
3336   Объявляет — TArray<SectionRemapPair> SectionMappings;
3337   Вызывает InDataTracker.GetMappingsForMeshLOD(FMeshLODKey(ComponentIndex, LODIndex), SectionMappings)
3338   Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
3341     Объявляет — int32 UniqueIndex = INDEX_NONE;
3343     Если (InOutputMaterialsMap.Num() > 0)
3345       Объявляет — TArray<MaterialRemapPair> MaterialMappings;
3346       Вызывает InOutputMaterialsMap.MultiFind(FMeshLODKey(ComponentIndex, LODIndex), MaterialMappings)
3347       Перебор — for (MaterialRemapPair& Pair : MaterialMappings)
3349         Если (Pair.Key == SourcePolygonGroupID.GetValue())
3351           Записывает в UniqueIndex значение Pair.Value
3352           Выходит из ближайшего цикла или switch — break;
3359     Если (UniqueIndex == INDEX_NONE)
3361       Записывает в UniqueIndex значение SourcePolygonGroupID.GetValue()
3363     Объявляет — FPolygonGroupID TargetPolygonGroupID(UniqueIndex);
3364     Если (!TargetMesh.PolygonGroups().IsValid(TargetPolygonGroupID))
3366       Цикл с условием — while (TargetMesh.PolygonGroups().Num() <= UniqueIndex)
3368         Записывает в TargetPolygonGroupID значение TargetMesh.CreatePolygonGroup()
3370       Вызывает check(TargetPolygonGroupID.GetValue() == UniqueIndex)
3371       Записывает в TargetImportedMaterialSlotNames[TargetPolygonGroupID] значение SourceImportedMaterialSlotNames[SourcePolygonGroupID]
3373     Вызывает RemapPolygonGroups.Add(SourcePolygonGroupID, TargetPolygonGroupID)
```

<a id="sym-957493"></a>

## FMeshMergeUtilities::CreateMergedRawMeshes::__anon522e44362402

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3424 · function

```
FMeshMergeUtilities::CreateMergedRawMeshes::__anon522e44362402(const FMeshDescription& SourceMesh, FMeshDescription& TargetMesh, PolygonGroupMap& RemapPolygonGroups)
```

Лямбда AST · строки 3424–3485

```
3423 Захват лямбды — [&bInMergeMaterialData, &InDataTracker, &InOutputMaterialsMap, &ComponentIndex, &LODIndex]
3425 Объявляет — TPolygonGroupAttributesConstRef<FName> SourceImportedMaterialSlotNames = SourceMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
3426 Объявляет — TPolygonGroupAttributesRef<FName> TargetImportedMaterialSlotNames = TargetMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
3428 Если (bInMergeMaterialData)
3430   Объявляет — FPolygonGroupID PolygonGroupID(0);
3431   Если (!TargetMesh.PolygonGroups().IsValid(PolygonGroupID))
3433     Вызывает TargetMesh.CreatePolygonGroupWithID(PolygonGroupID)
3434     Записывает в TargetImportedMaterialSlotNames[PolygonGroupID] значение SourceMesh.PolygonGroups().IsValid(PolygonGroupID) ? SourceImportedMaterialSlotNames[PolygonGroupID] : FName(TEXT("DefaultMaterialName"))
3436   Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
3438     Вызывает RemapPolygonGroups.Add(SourcePolygonGroupID, PolygonGroupID)
3441 Иначе
3443   Объявляет — TArray<SectionRemapPair> SectionMappings;
3444   Вызывает InDataTracker.GetMappingsForMeshLOD(FMeshLODKey(ComponentIndex, LODIndex), SectionMappings)
3445   Перебор — for (FPolygonGroupID SourcePolygonGroupID : SourceMesh.PolygonGroups().GetElementIDs())
3448     Объявляет — int32 UniqueIndex = INDEX_NONE;
3450     Если (InOutputMaterialsMap.Num() > 0)
3452       Объявляет — TArray<MaterialRemapPair> MaterialMappings;
3453       Вызывает InOutputMaterialsMap.MultiFind(FMeshLODKey(ComponentIndex, LODIndex), MaterialMappings)
3454       Перебор — for (MaterialRemapPair& Pair : MaterialMappings)
3456         Если (Pair.Key == SourcePolygonGroupID.GetValue())
3458           Записывает в UniqueIndex значение Pair.Value
3459           Выходит из ближайшего цикла или switch — break;
3467     Если (UniqueIndex == INDEX_NONE)
3469       Записывает в UniqueIndex значение SourcePolygonGroupID.GetValue()
3472     Объявляет — FPolygonGroupID TargetPolygonGroupID(UniqueIndex);
3473     Если (!TargetMesh.PolygonGroups().IsValid(TargetPolygonGroupID))
3475       Цикл с условием — while (TargetMesh.PolygonGroups().Num() <= UniqueIndex)
3477         Записывает в TargetPolygonGroupID значение TargetMesh.CreatePolygonGroup()
3479       Вызывает check(TargetPolygonGroupID.GetValue() == UniqueIndex)
3480       Записывает в TargetImportedMaterialSlotNames[TargetPolygonGroupID] значение SourceImportedMaterialSlotNames[SourcePolygonGroupID]
3482     Вызывает RemapPolygonGroups.Add(SourcePolygonGroupID, TargetPolygonGroupID)
```

<a id="sym-957494"></a>

## FMeshMergeUtilities::MergeComponentsToInstances

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3498 · function

```
void FMeshMergeUtilities::MergeComponentsToInstances(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,ULevel * Level,const FMeshInstancingSettings & InSettings,bool bActuallyMerge,bool bReplaceSourceActors,FText * OutResultsText) const
```

AST · строки 3498–3782

```
3500 Объявляет — auto HasInstanceVertexColors = [](UStaticMeshComponent* StaticMeshComponent) { for (const FStaticMeshComponentLODInfo& CurrentLODInfo : StaticMeshComponent->LODData) { if(CurrentLODInfo.OverrideVertexColors != nullptr || CurrentLODInfo.PaintedVertices.Num() > 0) { return true; } } return false; };
3514 Объявляет — TArray<UStaticMeshComponent*> ValidComponents;
3515 Перебор — for(UPrimitiveComponent* ComponentToMerge : ComponentsToMerge)
3517   Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(ComponentToMerge))
3520     Если (StaticMeshComponent->GetOwner()->GetClass() != InSettings.ActorClassToUse.Get())
3522       Если ( !InSettings.bSkipMeshesWithVertexColors || !HasInstanceVertexColors(StaticMeshComponent))
3524         Вызывает ValidComponents.Add(StaticMeshComponent)
3530 Если (OutResultsText != nullptr)
3532   Записывает в *OutResultsText значение LOCTEXT("InstanceMergePredictedResultsNone", "The current settings will not result in any instanced meshes being created")
3535 Если (ValidComponents.Num() > 0)
3538   Операция — struct FComponentEntry { FComponentEntry(UStaticMeshComponent* InComponent) { StaticMesh = InComponent->GetStaticMesh(); InComponent->GetUsedMaterials(Materials); bReverseCulling = InComponent->GetComponentTransform().ToMatrixWithScale().Determinant() < 0.0f; CollisionProfileName = InComponent->GetCollisionProfileName(); CollisionEnabled = InComponent->GetCollisionEnabled(); OriginalComponents.Add(InComponent); } bool operator==(const FComponentEntry& InOther) const { return StaticMesh == InOther.StaticMesh && Materials == InOther.Materials && bReverseCulling == InOther.bReverseCulling && CollisionProfileName == InOther.CollisionProfileName && CollisionEnabled == InOther.CollisionEnabled; } UStaticMesh* StaticMesh; TArray<UMaterialInterface*> Materials; TArray<UStaticMeshComponent*> OriginalComponents; FName CollisionProfileName; bool bReverseCulling; ECollisionEnabled::Type CollisionEnabled; }
3574   Операция — struct FActorEntry { FActorEntry(UStaticMeshComponent* InComponent, ULevel* InLevel) : MergedActor(nullptr) { // intersect with HLOD volumes if we have a level if(InLevel) { for (AActor* Actor : InLevel->Actors) { if (AHierarchicalLODVolume* HierarchicalLODVolume = Cast<AHierarchicalLODVolume>(Actor)) { FBox BoundingBox = InComponent->Bounds.GetBox(); FBox VolumeBox = HierarchicalLODVolume->GetComponentsBoundingBox(true); if (VolumeBox.IsInside(BoundingBox) || (HierarchicalLODVolume->bIncludeOverlappingActors && VolumeBox.Intersect(BoundingBox))) { HLODVolume = HierarchicalLODVolume; break; } } } } } bool operator==(const FActorEntry& InOther) const { return HLODVolume == InOther.HLODVolume; } AActor* MergedActor; AHierarchicalLODVolume* HLODVolume; TArray<FComponentEntry> ComponentEntries; }
3610   Объявляет — TArray<FActorEntry> ActorEntries;
3611   Перебор — for(UStaticMeshComponent* StaticMeshComponent : ValidComponents)
3613     Объявляет — int32 ActorEntryIndex = ActorEntries.AddUnique(FActorEntry(StaticMeshComponent, InSettings.bUseHLODVolumes ? Level : nullptr));
3614     Объявляет — FActorEntry& ActorEntry = ActorEntries[ActorEntryIndex];
3616     Объявляет — FComponentEntry ComponentEntry(StaticMeshComponent);
3618     Если (FComponentEntry* ExistingComponentEntry = ActorEntry.ComponentEntries.FindByKey(ComponentEntry))
3620       Вызывает ExistingComponentEntry->OriginalComponents.Add(StaticMeshComponent)
3622     Иначе
3624       Вызывает ActorEntry.ComponentEntries.Add(ComponentEntry)
3629   Перебор — for(FActorEntry& ActorEntry : ActorEntries)
3631     Записывает в ActorEntry.ComponentEntries значение ActorEntry.ComponentEntries.FilterByPredicate([&InSettings](const FComponentEntry& InEntry) { return InEntry.OriginalComponents.Num() >= InSettings.InstanceReplacementThreshold; })
3638   Вызывает ActorEntries.RemoveAll([](const FActorEntry& ActorEntry){ return ActorEntry.ComponentEntries.Num() == 0; })
3640   Объявляет — int32 TotalComponentCount = 0;
3641   Объявляет — TArray<AActor*> ActorsToCleanUp;
3642   Перебор — for(FActorEntry& ActorEntry : ActorEntries)
3644     Перебор — for(const FComponentEntry& ComponentEntry : ActorEntry.ComponentEntries)
3646       Операция — TotalComponentCount++
3647       Перебор — for(UStaticMeshComponent* OriginalComponent : ComponentEntry.OriginalComponents)
3649         Если (AActor* OriginalActor = OriginalComponent->GetOwner())
3651           Вызывает ActorsToCleanUp.AddUnique(OriginalActor)
3657   Если (ActorEntries.Num() > 0)
3659     Если (OutResultsText != nullptr)
3661       Записывает в *OutResultsText значение FText::Format(LOCTEXT("InstanceMergePredictedResults", "The current settings will result in {0} instanced static mesh components ({1} actors will be replaced)"), FText::AsNumber(TotalComponentCount), FText::AsNumber(ActorsToCleanUp.Num()))
3664     Если (bActuallyMerge)
3667       Объявляет — const FScopedTransaction Transaction(LOCTEXT("PlaceInstancedActors", "Place Instanced Actor(s)"));
3668       Вызывает Level->Modify(false)
3670       Объявляет — FActorSpawnParameters Params;
3671       Записывает в Params.OverrideLevel значение Level
3674       Перебор — for(FActorEntry& ActorEntry : ActorEntries)
3676         Записывает в ActorEntry.MergedActor значение World->SpawnActor<AActor>(InSettings.ActorClassToUse.Get(), Params)
3678         Перебор — for(const FComponentEntry& ComponentEntry : ActorEntry.ComponentEntries)
3680           Объявляет — UInstancedStaticMeshComponent* NewComponent = nullptr;
3682           Записывает в NewComponent значение (UInstancedStaticMeshComponent*)ActorEntry.MergedActor->FindComponentByClass(InSettings.ISMComponentToUse.Get())
3684           Если (NewComponent && NewComponent->PerInstanceSMData.Num() > 0)
3686             Записывает в NewComponent значение nullptr
3689           Если (NewComponent == nullptr)
3691             Записывает в NewComponent значение NewObject<UInstancedStaticMeshComponent>(ActorEntry.MergedActor, InSettings.ISMComponentToUse.Get(), NAME_None, RF_Transactional)
3692             Записывает в NewComponent->bHasPerInstanceHitProxies значение true
3694             Если (ActorEntry.MergedActor->GetRootComponent())
3697               Вызывает NewComponent->AttachToComponent(ActorEntry.MergedActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
3699             Иначе
3702               Вызывает ActorEntry.MergedActor->SetRootComponent(NewComponent)
3706             Вызывает ActorEntry.MergedActor->RemoveOwnedComponent(NewComponent)
3707             Записывает в NewComponent->CreationMethod значение EComponentCreationMethod::Instance
3708             Вызывает ActorEntry.MergedActor->AddOwnedComponent(NewComponent)
3712           Вызывает NewComponent->SetStaticMesh(ComponentEntry.StaticMesh)
3713           Цикл — for(int32 MaterialIndex = 0; MaterialIndex < ComponentEntry.Materials.Num(); ++MaterialIndex)
3715             Вызывает NewComponent->SetMaterial(MaterialIndex, ComponentEntry.Materials[MaterialIndex])
3717           Вызывает NewComponent->SetReverseCulling(ComponentEntry.bReverseCulling)
3718           Вызывает NewComponent->SetCollisionProfileName(ComponentEntry.CollisionProfileName)
3719           Вызывает NewComponent->SetCollisionEnabled(ComponentEntry.CollisionEnabled)
3720           Вызывает NewComponent->SetMobility(EComponentMobility::Static)
3722           Объявляет — FISMComponentBatcher ISMComponentBatcher;
3723           Вызывает ISMComponentBatcher.Append(ComponentEntry.OriginalComponents)
3724           Вызывает ISMComponentBatcher.InitComponent(NewComponent)
3726           Вызывает NewComponent->RegisterComponent()
3729         Вызывает World->UpdateCullDistanceVolumes(ActorEntry.MergedActor)
3733       Перебор — for(AActor* ActorToCleanUp : ActorsToCleanUp)
3735         Если (bReplaceSourceActors)
3737           Вызывает ActorToCleanUp->Destroy()
3739         Иначе
3741           Вызывает ActorToCleanUp->Modify()
3742           Записывает в ActorToCleanUp->bIsEditorOnlyActor значение true
3743           Вызывает ActorToCleanUp->SetHidden(true)
3744           Записывает в ActorToCleanUp->bHiddenEd значение true
3745           Вызывает ActorToCleanUp->SetIsTemporarilyHiddenInEditor(true)
3750       Объявляет — auto SelectActorsLambda = [ActorEntries]() { GEditor->GetSelectedActors()->Modify(); GEditor->GetSelectedActors()->BeginBatchSelectOperation(); GEditor->SelectNone(false, true, false); for(const FActorEntry& ActorEntry : ActorEntries) { GEditor->SelectActor(ActorEntry.MergedActor, true, false, true); } GEditor->GetSelectedActors()->EndBatchSelectOperation(); };
3766       Если (bReplaceSourceActors)
3768         Вызывает SelectActorsLambda()
3770       Иначе
3772         Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("CreatedInstancedActorsMessage", "Created {0} Instanced Actor(s)"), FText::AsNumber(ActorEntries.Num())));
3773         Записывает в NotificationInfo.Hyperlink значение FSimpleDelegate::CreateLambda(SelectActorsLambda)
3774         Записывает в NotificationInfo.HyperlinkText значение LOCTEXT("SelectActorsHyperlink", "Select Actors")
3775         Записывает в NotificationInfo.ExpireDuration значение 5.0f
3777         Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-957495"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362502

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3501 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362502(UStaticMeshComponent* StaticMeshComponent)
```

Лямбда AST · строки 3501–3511

```
3500 Захват лямбды — []
3502 Перебор — for (const FStaticMeshComponentLODInfo& CurrentLODInfo : StaticMeshComponent->LODData)
3504   Если (CurrentLODInfo.OverrideVertexColors != nullptr || CurrentLODInfo.PaintedVertices.Num() > 0)
3506     Возвращает true
3510 Возвращает false
```

<a id="sym-957496"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::FComponentEntry::FComponentEntry

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3540 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::FComponentEntry::FComponentEntry(UStaticMeshComponent * InComponent)
```

AST · строки 3540–3548

```
3542 Записывает в StaticMesh значение InComponent->GetStaticMesh()
3543 Вызывает InComponent->GetUsedMaterials(Materials)
3544 Записывает в bReverseCulling значение InComponent->GetComponentTransform().ToMatrixWithScale().Determinant() < 0.0f
3545 Записывает в CollisionProfileName значение InComponent->GetCollisionProfileName()
3546 Записывает в CollisionEnabled значение InComponent->GetCollisionEnabled()
3547 Вызывает OriginalComponents.Add(InComponent)
```

<a id="sym-957497"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::FComponentEntry::operator ==

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3550 · function

```
bool FMeshMergeUtilities::MergeComponentsToInstances::FComponentEntry::operator ==(const FComponentEntry & InOther) const
```

AST · строки 3550–3558

```
3552 Возвращает StaticMesh == InOther.StaticMesh && Materials == InOther.Materials && bReverseCulling == InOther.bReverseCulling && CollisionProfileName == InOther.CollisionProfileName && CollisionEnabled == InOther.CollisionEnabled
```

<a id="sym-957498"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::FActorEntry::FActorEntry

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3576 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::FActorEntry::FActorEntry(UStaticMeshComponent * InComponent,ULevel * InLevel)
```

AST · строки 3576–3597

```
3577 Инициализирует — : MergedActor(nullptr)
3580 Если (InLevel)
3582   Перебор — for (AActor* Actor : InLevel->Actors)
3584     Если (AHierarchicalLODVolume* HierarchicalLODVolume = Cast<AHierarchicalLODVolume>(Actor))
3586       Объявляет — FBox BoundingBox = InComponent->Bounds.GetBox();
3587       Объявляет — FBox VolumeBox = HierarchicalLODVolume->GetComponentsBoundingBox(true);
3589       Если (VolumeBox.IsInside(BoundingBox) || (HierarchicalLODVolume->bIncludeOverlappingActors && VolumeBox.Intersect(BoundingBox)))
3591         Записывает в HLODVolume значение HierarchicalLODVolume
3592         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-957499"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::FActorEntry::operator ==

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3599 · function

```
bool FMeshMergeUtilities::MergeComponentsToInstances::FActorEntry::operator ==(const FActorEntry & InOther) const
```

Результат определяет оператор == для левого операнда HLODVolume и правого операнда InOther.HLODVolume.

AST · строки 3599–3602

```
3601 Возвращает HLODVolume == InOther.HLODVolume
```

<a id="sym-957500"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362602

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3632 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362602(const FComponentEntry& InEntry)
```

Лямбда AST · строки 3632–3634

```
3631 Захват лямбды — [&InSettings]
3633 Возвращает InEntry.OriginalComponents.Num() >= InSettings.InstanceReplacementThreshold
```

<a id="sym-957501"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362702

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3638 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362702(const FActorEntry& ActorEntry)
```

Лямбда AST · строки 3638–3638

```
3638 Захват лямбды — []
3638 Возвращает ActorEntry.ComponentEntries.Num() == 0
```

<a id="sym-957502"></a>

## FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362802

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3751 · function

```
FMeshMergeUtilities::MergeComponentsToInstances::__anon522e44362802()
```

Лямбда AST · строки 3751–3762

```
3750 Захват лямбды — [ActorEntries]
3752 Вызывает GEditor->GetSelectedActors()->Modify()
3753 Вызывает GEditor->GetSelectedActors()->BeginBatchSelectOperation()
3754 Вызывает GEditor->SelectNone(false, true, false)
3756 Перебор — for(const FActorEntry& ActorEntry : ActorEntries)
3758   Вызывает GEditor->SelectActor(ActorEntry.MergedActor, true, false, true)
3761 Вызывает GEditor->GetSelectedActors()->EndBatchSelectOperation()
```

<a id="sym-957503"></a>

## FMeshMergeUtilities::CreateProxyMaterial

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3784 · function

```
UMaterialInterface * FMeshMergeUtilities::CreateProxyMaterial(const FString & InBasePackageName,FString MergedAssetPackageName,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FMeshMergingSettings & InSettings,const FFlattenMaterial & OutMaterial,TArray<UObject * > & OutAssetsToSync,FMaterialUpdateContext * InMaterialUpdateContext) const
```

AST · строки 3784–3817

```
3787 Объявляет — FString MaterialAssetName;
3788 Объявляет — FString MaterialPackageName;
3789 Если (InBasePackageName.IsEmpty())
3791   Записывает в MaterialAssetName значение FPackageName::GetShortName(MergedAssetPackageName)
3792   Записывает в MaterialPackageName значение FPackageName::GetLongPackagePath(MergedAssetPackageName) + TEXT("/")
3794 Иначе
3796   Записывает в MaterialAssetName значение FPackageName::GetShortName(InBasePackageName)
3797   Записывает в MaterialPackageName значение FPackageName::GetLongPackagePath(InBasePackageName) + TEXT("/")
3800 Объявляет — UPackage* MaterialPackage = InOuter;
3801 Если (MaterialPackage == nullptr)
3803   Записывает в MaterialPackage значение CreatePackage( *(MaterialPackageName + MaterialAssetName))
3804   Вызывает check(MaterialPackage)
3805   Вызывает MaterialPackage->FullyLoad()
3806   Вызывает MaterialPackage->Modify()
3809 Объявляет — UMaterialInstanceConstant* MergedMaterial = FMaterialUtilities::CreateFlattenMaterialInstance(MaterialPackage, InSettings.MaterialSettings, InBaseMaterial, OutMaterial, MaterialPackageName, MaterialAssetName, OutAssetsToSync, InMaterialUpdateContext);
3811 Если (IsStaticLightingAllowed())
3813   Вызывает MergedMaterial->CheckMaterialUsage(MATUSAGE_StaticLighting)
3816 Возвращает MergedMaterial
```

<a id="sym-957504"></a>

## FMeshMergeUtilities::RetrievePhysicsData

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3819 · function

```
void FMeshMergeUtilities::RetrievePhysicsData(const TArray<UPrimitiveComponent * > & ComponentsToMerge,TArray<FKAggregateGeom> & InOutPhysicsGeometry,UBodySetup * & OutBodySetupSource) const
```

AST · строки 3819–3882

```
3821 Вызывает InOutPhysicsGeometry.AddDefaulted(ComponentsToMerge.Num())
3822 Цикл — for (int32 ComponentIndex = 0, PhysicsGeometryIndex = 0; ComponentIndex < ComponentsToMerge.Num(); ++ComponentIndex)
3824   Объявляет — UPrimitiveComponent* PrimComp = ComponentsToMerge[ComponentIndex];
3825   Объявляет — UBodySetup* BodySetup = nullptr;
3826   Объявляет — FTransform ComponentToWorld = FTransform::Identity;
3828   Объявляет — auto ExtractPhysicGeometry = [&BodySetup, &ComponentToWorld, &OutBodySetupSource, &InOutPhysicsGeometry, PrimComp](int32 PhysicsIndex) { USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(PrimComp); FMeshMergeHelpers::ExtractPhysicsGeometry(BodySetup, ComponentToWorld, SplineMeshComponent != nullptr, InOutPhysicsGeometry[PhysicsIndex]); if (SplineMeshComponent) { FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry(SplineMeshComponent, InOutPhysicsGeometry[PhysicsIndex]); } // We will use first valid BodySetup as a source of physics settings if (OutBodySetupSource == nullptr) { OutBodySetupSource = BodySetup; } };
3843   Если (UInstancedStaticMeshComponent* ISMComp = Cast<UInstancedStaticMeshComponent>(PrimComp))
3845     Объявляет — const int32 NumberOfInstances = ISMComp->PerInstanceSMData.Num();
3846     Объявляет — const UStaticMesh* SrcMesh = ISMComp->GetStaticMesh();
3848     Если (NumberOfInstances > 1)
3850       Вызывает InOutPhysicsGeometry.AddDefaulted(NumberOfInstances - 1)
3853     Если (SrcMesh)
3855       Записывает в BodySetup значение SrcMesh->GetBodySetup()
3858     Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : ISMComp->PerInstanceSMData)
3860       Записывает в ComponentToWorld значение FTransform(InstanceData.Transform) * ISMComp->GetComponentToWorld()
3861       Вызывает ExtractPhysicGeometry(PhysicsGeometryIndex++)
3864   Иначе
3864     Если (UStaticMeshComponent* StaticMeshComp = Cast<UStaticMeshComponent>(PrimComp))
3866       Объявляет — UStaticMesh* SrcMesh = StaticMeshComp->GetStaticMesh();
3867       Если (SrcMesh)
3869         Записывает в BodySetup значение SrcMesh->GetBodySetup()
3871       Записывает в ComponentToWorld значение StaticMeshComp->GetComponentToWorld()
3872       Вызывает ExtractPhysicGeometry(PhysicsGeometryIndex++)
3874     Иначе
3874       Если (UShapeComponent* ShapeComp = Cast<UShapeComponent>(PrimComp))
3876         Записывает в BodySetup значение ShapeComp->GetBodySetup()
3877         Записывает в ComponentToWorld значение ShapeComp->GetComponentToWorld()
3878         Вызывает ExtractPhysicGeometry(PhysicsGeometryIndex++)
```

<a id="sym-957505"></a>

## FMeshMergeUtilities::RetrievePhysicsData::__anon522e44362902

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.cpp, строка 3828 · function

```
FMeshMergeUtilities::RetrievePhysicsData::__anon522e44362902(int32 PhysicsIndex)
```

Лямбда AST · строки 3828–3841

```
3828 Захват лямбды — [&BodySetup, &ComponentToWorld, &OutBodySetupSource, &InOutPhysicsGeometry, PrimComp]
3829 Объявляет — USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(PrimComp);
3830 Вызывает FMeshMergeHelpers::ExtractPhysicsGeometry(BodySetup, ComponentToWorld, SplineMeshComponent != nullptr, InOutPhysicsGeometry[PhysicsIndex])
3831 Если (SplineMeshComponent)
3833   Вызывает FMeshMergeHelpers::PropagateSplineDeformationToPhysicsGeometry(SplineMeshComponent, InOutPhysicsGeometry[PhysicsIndex])
3837 Если (OutBodySetupSource == nullptr)
3839   Записывает в OutBodySetupSource значение BodySetup
```

<a id="sym-957506"></a>

## FMeshMergeUtilities::FMeshMergeUtilities

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 23 · prototype

```
FMeshMergeUtilities::FMeshMergeUtilities()
```

[Разбор связанной реализации](symbols-0958.md#sym-957413)

<a id="sym-957507"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 25 · prototype

```
void FMeshMergeUtilities::BakeMaterialsForComponent(TArray<TWeakObjectPtr<UObject>> & OptionObjects,IMaterialBakingAdapter * Adapter) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957415)

<a id="sym-957508"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 26 · prototype

```
void FMeshMergeUtilities::BakeMaterialsForComponent(UStaticMeshComponent * StaticMeshComponent) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957419)

<a id="sym-957509"></a>

## FMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 27 · prototype

```
void FMeshMergeUtilities::BakeMaterialsForComponent(USkeletalMeshComponent * SkeletalMeshComponent) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957418)

<a id="sym-957510"></a>

## FMeshMergeUtilities::BakeMaterialsForMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 28 · prototype

```
void FMeshMergeUtilities::BakeMaterialsForMesh(UStaticMesh * Mesh) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957420)

<a id="sym-957511"></a>

## FMeshMergeUtilities::MergeComponentsToStaticMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 29 · prototype

```
void FMeshMergeUtilities::MergeComponentsToStaticMesh(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,const FMeshMergingSettings & InSettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InBasePackageName,TArray<UObject * > & OutAssetsToSync,FVector & OutMergedActorLocation,const float ScreenSize,bool bSilent) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957474)

<a id="sym-957512"></a>

## FMeshMergeUtilities::MergeComponentsToInstances

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 30 · prototype

```
void FMeshMergeUtilities::MergeComponentsToInstances(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,ULevel * Level,const FMeshInstancingSettings & InSettings,bool bActuallyMerge=true,bool bReplaceSourceActors=false,FText * OutResultsText=nullptr) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957494)

<a id="sym-957513"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 32 · prototype

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957459)

<a id="sym-957514"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 33 · prototype

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InStaticMeshComps,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957460)

<a id="sym-957515"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 34 · prototype

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957457)

<a id="sym-957516"></a>

## FMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 35 · prototype

```
void FMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InStaticMeshComps,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957458)

<a id="sym-957517"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 37 · prototype

```
void FMeshMergeUtilities::RetrieveMeshDescription(const UStaticMeshComponent * InStaticMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateVertexColours) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957468)

<a id="sym-957518"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 38 · prototype

```
void FMeshMergeUtilities::RetrieveMeshDescription(const USkeletalMeshComponent * InSkeletalMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateVertexColours) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957469)

<a id="sym-957519"></a>

## FMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 39 · prototype

```
void FMeshMergeUtilities::RetrieveMeshDescription(const UStaticMesh * InStaticMesh,int32 LODIndex,FMeshDescription & InOutMeshDescription) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957470)

<a id="sym-957520"></a>

## FMeshMergeUtilities::RetrievePhysicsData

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 41 · prototype

```
void FMeshMergeUtilities::RetrievePhysicsData(const TArray<UPrimitiveComponent * > & InComponents,TArray<FKAggregateGeom> & InOutPhysicsGeometry,UBodySetup * & OutBodySetupSource) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957504)

<a id="sym-957521"></a>

## FMeshMergeUtilities::RegisterExtension

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 43 · prototype

```
void FMeshMergeUtilities::RegisterExtension(IMeshMergeExtension * InExtension)
```

[Разбор связанной реализации](symbols-0958.md#sym-957471)

<a id="sym-957522"></a>

## FMeshMergeUtilities::UnregisterExtension

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 44 · prototype

```
void FMeshMergeUtilities::UnregisterExtension(IMeshMergeExtension * InExtension)
```

[Разбор связанной реализации](symbols-0958.md#sym-957472)

<a id="sym-957523"></a>

## FMeshMergeUtilities::CreateProxyMaterial

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 47 · prototype

```
UMaterialInterface * FMeshMergeUtilities::CreateProxyMaterial(const FString & InBasePackageName,FString MergedAssetPackageName,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FMeshMergingSettings & InSettings,const FFlattenMaterial & OutMaterial,TArray<UObject * > & OutAssetsToSync,FMaterialUpdateContext * InMaterialUpdateContext=nullptr) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957503)

Комментарий исходника

```
Creates a proxy material instance at givne path and name
```

<a id="sym-957524"></a>

## FMeshMergeUtilities::MergeFlattenedMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 49 · prototype

```
void FMeshMergeUtilities::MergeFlattenedMaterials(TArray<struct FFlattenMaterial> & InMaterialList,int32 InGutter,FFlattenMaterial & OutMergedMaterial,TArray<FUVOffsetScalePair> & OutUVTransforms) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957434)

Комментарий исходника

```
Merges flattened material into atlas textures
```

<a id="sym-957525"></a>

## FMeshMergeUtilities::FlattenBinnedMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 51 · prototype

```
void FMeshMergeUtilities::FlattenBinnedMaterials(TArray<struct FFlattenMaterial> & InMaterialList,const TArray<FBox2D> & InMaterialBoxes,int32 InGutter,bool bCopyOnlyMaskedPixels,FFlattenMaterial & OutMergedMaterial,TArray<FUVOffsetScalePair> & OutUVTransforms) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957435)

Комментарий исходника

```
Merges flattened material into binned textures
```

<a id="sym-957526"></a>

## FMeshMergeUtilities::CreateMergedMaterial

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 53 · prototype

```
void FMeshMergeUtilities::CreateMergedMaterial(FMeshMergeDataTracker & InDataTracker,const FMeshMergingSettings & InSettings,const TArray<UStaticMeshComponent * > & InStaticMeshComponentsToMerge,TArray<FStaticMeshComponentAdapter> & InAdapters,const TArray<UMaterialInterface * > & InUniqueMaterials,const TMap<UMaterialInterface *,UMaterialInterface * > & InCollapsedMaterialMap,TMultiMap<FMeshLODKey,MaterialRemapPair> & InOutputMaterialsMap,bool bInMergeAllLODs,bool bInMergeMaterialData,const FVector & InMergedAssetPivot,FFlattenMaterial & OutFlattenMaterial) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957481)

<a id="sym-957527"></a>

## FMeshMergeUtilities::CreateMergedRawMeshes

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 56 · prototype

```
void FMeshMergeUtilities::CreateMergedRawMeshes(FMeshMergeDataTracker & InDataTracker,const FMeshMergingSettings & InSettings,const TArray<UStaticMeshComponent * > & InStaticMeshComponentsToMerge,const TArray<UMaterialInterface * > & InUniqueMaterials,const TMap<UMaterialInterface *,UMaterialInterface * > & InCollapsedMaterialMap,const TMultiMap<FMeshLODKey,MaterialRemapPair> & InOutputMaterialsMap,bool bInMergeAllLODs,bool bInMergeMaterialData,const FVector & InMergedAssetPivot,TArray<FMeshDescription> & OutMergedRawMeshes) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957491)

Комментарий исходника

```
Helper function to create the final merged raw meshes
```

<a id="sym-957528"></a>

## FMeshMergeUtilities::FlattenEmissivescale

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 59 · prototype

```
float FMeshMergeUtilities::FlattenEmissivescale(TArray<struct FFlattenMaterial> & InMaterialList) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957436)

Комментарий исходника

```
Flattens out emissive scale across all flatten material instances
```

<a id="sym-957529"></a>

## FMeshMergeUtilities::PopulateMaterialOptions

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 61 · prototype

```
UMaterialOptions * FMeshMergeUtilities::PopulateMaterialOptions(const FMaterialProxySettings & MaterialSettings) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957425)

Комментарий исходника

```
Populates material options object from legacy material proxy settings
```

<a id="sym-957530"></a>

## FMeshMergeUtilities::PopulatePropertyEntry

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 63 · prototype

```
void FMeshMergeUtilities::PopulatePropertyEntry(const FMaterialProxySettings & MaterialSettings,EMaterialProperty MaterialProperty,struct FPropertyEntry & InOutPropertyEntry) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957426)

Комментарий исходника

```
Populates a single property entry with correct material baking settings
```

<a id="sym-957531"></a>

## FMeshMergeUtilities::CopyTextureRect

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 65 · prototype

```
void FMeshMergeUtilities::CopyTextureRect(const FColor * Src,const FIntPoint & SrcSize,FColor * Dst,const FIntPoint & DstSize,const FIntPoint & DstPos,bool bCopyOnlyMaskedPixels=false) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957431)

Комментарий исходника

```
Copies part (box) from a texture to another texture
```

<a id="sym-957532"></a>

## FMeshMergeUtilities::SetTextureRect

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 67 · prototype

```
void FMeshMergeUtilities::SetTextureRect(const FColor & ColorValue,const FIntPoint & SrcSize,FColor * Dst,const FIntPoint & DstSize,const FIntPoint & DstPos) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957432)

Комментарий исходника

```
Sets a part (box) on a texture to ColorValue
```

<a id="sym-957533"></a>

## FMeshMergeUtilities::ConditionalImageResize

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 69 · prototype

```
FIntPoint FMeshMergeUtilities::ConditionalImageResize(const FIntPoint & SrcSize,const FIntPoint & DesiredSize,TArray<FColor> & InOutImage,bool bLinearSpace) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957433)

Комментарий исходника

```
Conditionally resizes the source data into OutImage
```

<a id="sym-957534"></a>

## FMeshMergeUtilities::ConvertOutputToFlatMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 71 · prototype

```
void FMeshMergeUtilities::ConvertOutputToFlatMaterials(const TArray<FBakeOutput> & BakeOutputs,const TArray<FMaterialData> & MaterialData,TArray<FFlattenMaterial> & FlattenedMaterials) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957422)

Комментарий исходника

```
Converts bake output structure data to flatten material format
```

<a id="sym-957535"></a>

## FMeshMergeUtilities::TransferOutputToFlatMaterials

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 75 · prototype

```
void FMeshMergeUtilities::TransferOutputToFlatMaterials(const TArray<FMaterialData> & InMaterialData,TArray<FBakeOutput> & InOutBakeOutputs,TArray<FFlattenMaterial> & OutFlattenedMaterials) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957423)

Комментарий исходника

```
Transfer bake output structure data to flatten material format.
@warning This is a destructive operation for InOutBakeOutputs
```

<a id="sym-957536"></a>

## FMeshMergeUtilities::ToFlattenProperty

Source/Developer/MeshMergeUtilities/Private/MeshMergeUtilities.h, строка 78 · prototype

```
EFlattenMaterialProperties FMeshMergeUtilities::ToFlattenProperty(EMaterialProperty MaterialProperty) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957424)

Комментарий исходника

```
Converts material property enum value to flatten material property
```

<a id="sym-957537"></a>

## FProxyGenerationProcessor::FProxyGenerationProcessor

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 24 · function

```
FProxyGenerationProcessor::FProxyGenerationProcessor(const FMeshMergeUtilities * InOwner)
```

AST · строки 24–34

```
25 Инициализирует — : Owner(InOwner)
27 Ветка препроцессора — #if WITH_EDITOR
28   Вызывает FEditorDelegates::MapChange.AddRaw(this, &FProxyGenerationProcessor::OnMapChange)
29   Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FProxyGenerationProcessor::OnNewCurrentLevel)
31   Объявляет — IMeshReductionManagerModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
32   Вызывает Module.OnModuleConfigurationCompleted(FSimpleDelegate::CreateRaw(this, &FProxyGenerationProcessor::OnModuleConfigurationCompleted))
```

<a id="sym-957538"></a>

## FProxyGenerationProcessor::~FProxyGenerationProcessor

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 36 · function

```
FProxyGenerationProcessor::~FProxyGenerationProcessor()
```

AST · строки 36–42

```
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает FEditorDelegates::MapChange.RemoveAll(this)
40   Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-957539"></a>

## FProxyGenerationProcessor::OnModuleConfigurationCompleted

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 44 · function

```
void FProxyGenerationProcessor::OnModuleConfigurationCompleted()
```

AST · строки 44–70

```
46 Ветка препроцессора — #if WITH_EDITOR
47   Объявляет — IMeshReductionManagerModule& Module = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
48   Объявляет — IMeshMerging* MeshMerging = Module.GetMeshMergingInterface();
49   Если (!MeshMerging)
51     Вызывает UE_LOGF(LogMeshMerging, Log, "No automatic mesh merging module available")
53   Иначе
55     Вызывает MeshMerging->CompleteDelegate.BindRaw(this, &FProxyGenerationProcessor::ProxyGenerationComplete)
56     Вызывает MeshMerging->FailedDelegate.BindRaw(this, &FProxyGenerationProcessor::ProxyGenerationFailed)
59   Объявляет — IMeshMerging* DistributedMeshMerging = Module.GetDistributedMeshMergingInterface();
60   Если (!DistributedMeshMerging)
62     Вызывает UE_LOGF(LogMeshMerging, Log, "No distributed automatic mesh merging module available")
64   Иначе
66     Вызывает DistributedMeshMerging->CompleteDelegate.BindRaw(this, &FProxyGenerationProcessor::ProxyGenerationComplete)
67     Вызывает DistributedMeshMerging->FailedDelegate.BindRaw(this, &FProxyGenerationProcessor::ProxyGenerationFailed)
```

<a id="sym-957540"></a>

## FProxyGenerationProcessor::AddProxyJob

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 72 · function

```
void FProxyGenerationProcessor::AddProxyJob(FGuid InJobGuid,FMergeCompleteData * InCompleteData)
```

AST · строки 72–76

```
74 Объявляет — FScopeLock Lock(&StateLock);
75 Вызывает ProxyMeshJobs.Add(InJobGuid, InCompleteData)
```

<a id="sym-957541"></a>

## FProxyGenerationProcessor::Tick

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 78 · function

```
bool FProxyGenerationProcessor::Tick(float DeltaTime)
```

AST · строки 78–100

```
80 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FProxyGenerationProcessor_Tick)
82 Объявляет — FScopeLock Lock(&StateLock);
83 Перебор — for (const auto& Entry : ToProcessJobDataMap)
85   Объявляет — FGuid JobGuid = Entry.Key;
86   Объявляет — FProxyGenerationData* Data = Entry.Value;
89   Вызывает ProcessJob(JobGuid, Data)
92   Вызывает ProxyMeshJobs.Remove(JobGuid)
93   Операция — delete Data->MergeData
94   Операция — delete Data
97 Вызывает ToProcessJobDataMap.Reset()
99 Возвращает true
```

<a id="sym-957542"></a>

## FProxyGenerationProcessor::ProxyGenerationComplete

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 102 · function

```
void FProxyGenerationProcessor::ProxyGenerationComplete(FMeshDescription & OutProxyMesh,struct FFlattenMaterial & OutMaterial,const FGuid OutJobGUID)
```

AST · строки 102–117

```
104 Объявляет — FScopeLock Lock(&StateLock);
105 Объявляет — FMergeCompleteData** FindData = ProxyMeshJobs.Find(OutJobGUID);
106 Если (FindData && *FindData)
108   Объявляет — FMergeCompleteData* Data = *FindData;
110   Объявляет — FProxyGenerationData* GenerationData = new FProxyGenerationData();
111   Записывает в GenerationData->Material значение OutMaterial
112   Записывает в GenerationData->RawMesh значение OutProxyMesh
113   Записывает в GenerationData->MergeData значение Data
115   Вызывает ToProcessJobDataMap.Add(OutJobGUID, GenerationData)
```

<a id="sym-957543"></a>

## FProxyGenerationProcessor::ProxyGenerationFailed

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 119 · function

```
void FProxyGenerationProcessor::ProxyGenerationFailed(const FGuid OutJobGUID,const FString & ErrorMessage)
```

AST · строки 119–131

```
121 Объявляет — FScopeLock Lock(&StateLock);
122 Объявляет — FMergeCompleteData** FindData = ProxyMeshJobs.Find(OutJobGUID);
123 Если (FindData && *FindData)
125   Вызывает UE_LOGF(LogMeshMerging, Log, "Failed to generate proxy mesh for cluster %ls, %ls", *(*FindData)->ProxyBasePackageName, *ErrorMessage)
126   Вызывает ProxyMeshJobs.Remove(OutJobGUID)
128   Объявляет — TArray<UObject*> OutAssetsToSync;
129   Вызывает (*FindData)->CallbackDelegate.ExecuteIfBound(OutJobGUID, OutAssetsToSync)
```

<a id="sym-957544"></a>

## FProxyGenerationProcessor::OnMapChange

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 133 · function

```
void FProxyGenerationProcessor::OnMapChange(uint32 MapFlags)
```

Передаёт управление ClearProcessingData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ClearProcessingData()
```

<a id="sym-957545"></a>

## FProxyGenerationProcessor::OnNewCurrentLevel

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 138 · function

```
void FProxyGenerationProcessor::OnNewCurrentLevel()
```

Передаёт управление ClearProcessingData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает ClearProcessingData()
```

<a id="sym-957546"></a>

## FProxyGenerationProcessor::ClearProcessingData

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 143 · function

```
void FProxyGenerationProcessor::ClearProcessingData()
```

AST · строки 143–148

```
145 Объявляет — FScopeLock Lock(&StateLock);
146 Вызывает ProxyMeshJobs.Empty()
147 Вызывает ToProcessJobDataMap.Empty()
```

<a id="sym-957547"></a>

## FProxyGenerationProcessor::ProcessJob

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 150 · function

```
void FProxyGenerationProcessor::ProcessJob(const FGuid & JobGuid,FProxyGenerationData * Data)
```

AST · строки 150–382

```
152 Объявляет — TArray<UObject*> OutAssetsToSync;
153 Объявляет — const FString AssetBaseName = FPackageName::GetShortName(Data->MergeData->ProxyBasePackageName);
154 Объявляет — const FString AssetBasePath = Data->MergeData->InOuter ? TEXT("") : FPackageName::GetLongPackagePath(Data->MergeData->ProxyBasePackageName) + TEXT("/");
156 Объявляет — UMaterialInstanceConstant* ProxyMaterial = nullptr;
158 Если (!Data->RawMesh.IsEmpty())
160   Вызывает Data->MergeData->InProxySettings.MaterialSettings.ResolveTextureSize(Data->RawMesh)
164   Объявляет — FMaterialUpdateContext MaterialUpdateContext(FMaterialUpdateContext::EOptions::Default & ~FMaterialUpdateContext::EOptions::RecreateRenderStates);
167   Объявляет — FFlattenMaterial& FlattenMaterial = Data->Material;
170   Вызывает FMaterialUtilities::ResizeFlattenMaterial(FlattenMaterial, Data->MergeData->InProxySettings)
173   Вызывает FMaterialUtilities::OptimizeFlattenMaterial(FlattenMaterial)
176   Записывает в ProxyMaterial значение FMaterialUtilities::CreateFlattenMaterialInstance(Data->MergeData->InOuter, Data->MergeData->InProxySettings.MaterialSettings, Data->MergeData->BaseMaterial, FlattenMaterial, AssetBasePath, AssetBaseName, OutAssetsToSync, &MaterialUpdateContext)
178   Перебор — for (IMeshMergeExtension* Extension : Owner->MeshMergeExtensions)
180     Вызывает Extension->OnCreatedProxyMaterial(Data->MergeData->StaticMeshComponents, ProxyMaterial)
184   Если (IsStaticLightingAllowed())
186     Вызывает ProxyMaterial->CheckMaterialUsage(MATUSAGE_StaticLighting)
191 Объявляет — UPackage* MeshPackage = Data->MergeData->InOuter;
192 Объявляет — FString MeshAssetName = TEXT("SM_") + AssetBaseName;
193 Если (MeshPackage == nullptr)
195   Записывает в MeshPackage значение CreatePackage( *(AssetBasePath + MeshAssetName))
196   Вызывает MeshPackage->FullyLoad()
197   Вызывает MeshPackage->Modify()
200 Объявляет — UStaticMesh* OldStaticMesh = FindObject<UStaticMesh>(MeshPackage, *MeshAssetName);
202 Объявляет — FStaticMeshComponentRecreateRenderStateContext RecreateRenderStateContext(OldStaticMesh);
204 Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(MeshPackage, FName(*MeshAssetName), RF_Public | RF_Standalone);
205 Вызывает StaticMesh->InitResources()
207 Объявляет — FString OutputPath = StaticMesh->GetPathName();
210 Вызывает StaticMesh->SetLightingGuid()
213 Вызывает StaticMesh->SetLightMapResolution(Data->MergeData->InProxySettings.LightMapResolution)
214 Вызывает StaticMesh->SetLightMapCoordinateIndex(1)
217 Записывает в StaticMesh->bSupportRayTracing значение Data->MergeData->InProxySettings.bSupportRayTracing
219 Объявляет — FStaticMeshSourceModel& SrcModel = StaticMesh->AddSourceModel();
221 Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
222 Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
223 Записывает в SrcModel.BuildSettings.bComputeWeightedNormals значение true
224 Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение true
225 Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
226 Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
227 Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение Data->MergeData->InProxySettings.bGenerateLightmapUVs
228 Записывает в SrcModel.BuildSettings.bBuildReversedIndexBuffer значение false
229 Если (!Data->MergeData->InProxySettings.bAllowDistanceField)
231   Записывает в SrcModel.BuildSettings.DistanceFieldResolutionScale значение 0.0f
234 Объявляет — const bool bContainsImposters = Data->MergeData->ImposterComponents.Num() > 0;
235 Объявляет — FBox ImposterBounds(EForceInit::ForceInit);
237 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupMaterialSlotName = FStaticMeshAttributes(Data->RawMesh).GetPolygonGroupMaterialSlotNames();
239 Объявляет — auto RemoveVertexColorAndCommitMeshDescription = [&StaticMesh, &Data, &ProxyMaterial, &PolygonGroupMaterialSlotName]() { if (!Data->MergeData->InProxySettings.bAllowVertexColors) { //We cannot remove the vertex color with the mesh description so we assign a white value to all color TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = FStaticMeshAttributes(Data->RawMesh).GetVertexInstanceColors(); //set all value to white for (const FVertexInstanceID VertexInstanceID : Data->RawMesh.VertexInstances().GetElementIDs()) { VertexInstanceColors[VertexInstanceID] = FVector4f(1.0f, 1.0f, 1.0f); } } //Commit the FMeshDescription to the source model we just created int32 SourceModelIndex = StaticMesh->GetNumSourceModels() - 1; FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(SourceModelIndex, Data->RawMesh); if (ensure(MeshDescription)) { if (ProxyMaterial) { // Make sure the Proxy material have a valid ImportedMaterialSlotName //The proxy material must be add only once and is always the first slot of the HLOD mesh FStaticMaterial NewMaterial(ProxyMaterial); if (MeshDescription->PolygonGroups().Num() > 0) { NewMaterial.ImportedMaterialSlotName = PolygonGroupMaterialSlotName[MeshDescription->PolygonGroups().GetFirstValidID()]; } StaticMesh->GetStaticMaterials().Add(NewMaterial); } UStaticMesh::FCommitMeshDescriptionParams CommitParams; CommitParams.bUseHashAsGuid = true; StaticMesh->CommitMeshDescription(SourceModelIndex, CommitParams); } };
275 Если (bContainsImposters)
277   Объявляет — TArray<UMaterialInterface*> ImposterMaterials;
281   Вызывает FMeshMergeHelpers::MergeImpostersToMesh(Data->MergeData->ImposterComponents, Data->RawMesh, FVector::ZeroVector, 1, ImposterMaterials)
283   Перебор — for (const UStaticMeshComponent* Component : Data->MergeData->ImposterComponents)
285     Если (Component->GetStaticMesh())
287       Обновляет ImposterBounds операцией += с Component->GetStaticMesh()->GetBoundingBox().TransformBy(Component->GetComponentToWorld())
290   Вызывает RemoveVertexColorAndCommitMeshDescription()
292   Перебор — for (UMaterialInterface* Material : ImposterMaterials)
295     Объявляет — FStaticMaterial NewMaterial(Material);
296     Если (Data->RawMesh.PolygonGroups().Num() > 0)
298       Записывает в NewMaterial.ImportedMaterialSlotName значение PolygonGroupMaterialSlotName[Data->RawMesh.PolygonGroups().GetFirstValidID()]
300     Вызывает StaticMesh->GetStaticMaterials().Add(NewMaterial)
304   Вызывает FMeshMergeHelpers::FixupNonStandaloneMaterialReferences(StaticMesh)
306 Иначе
308   Вызывает RemoveVertexColorAndCommitMeshDescription()
312 Вызывает StaticMesh->SetNaniteSettings(Data->MergeData->InProxySettings.NaniteSettings)
315 Вызывает StaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
318 Объявляет — TPolygonGroupAttributesConstRef<FName> PolygonGroupImportedMaterialSlotNames = Data->RawMesh.PolygonGroupAttributes().GetAttributesRef<FName>(MeshAttribute::PolygonGroup::ImportedMaterialSlotName);
319 Объявляет — TArray<int32> UniqueMaterialIndices;
320 Перебор — for (const FPolygonGroupID PolygonGroupID : Data->RawMesh.PolygonGroups().GetElementIDs())
322   Объявляет — int32 PolygonGroupMaterialIndex = PolygonGroupID.GetValue();
323   Объявляет — FName PolygonGroupName = PolygonGroupImportedMaterialSlotNames[PolygonGroupID];
324   Если (PolygonGroupName != NAME_None)
326     Цикл — for (int32 MaterialIndex = 0; MaterialIndex < StaticMesh->GetStaticMaterials().Num(); ++MaterialIndex)
328       Если (StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName == PolygonGroupName)
330         Записывает в PolygonGroupMaterialIndex значение MaterialIndex
331         Выходит из ближайшего цикла или switch — break;
335   Если (!StaticMesh->GetStaticMaterials().IsValidIndex(PolygonGroupMaterialIndex))
337     Записывает в PolygonGroupMaterialIndex значение 0
339   Вызывает UniqueMaterialIndices.AddUnique(PolygonGroupMaterialIndex)
342 Объявляет — int32 SectionIndex = 0;
343 Перебор — for (int32 UniqueMaterialIndex : UniqueMaterialIndices)
345   Объявляет — FMeshSectionInfo MeshSectionInfo(UniqueMaterialIndex);
348   Записывает в MeshSectionInfo.bEnableCollision значение Data->MergeData->InProxySettings.bCreateCollision
350   Вызывает StaticMesh->GetSectionInfoMap().Set(0, SectionIndex, MeshSectionInfo)
351   Операция — SectionIndex++
354 Если (ImposterBounds.IsValid)
356   Объявляет — const FBox StaticMeshBox = StaticMesh->GetBoundingBox();
357   Объявляет — const FBox CombinedBox = StaticMeshBox + ImposterBounds;
358   Вызывает StaticMesh->SetPositiveBoundsExtension((CombinedBox.Max - StaticMeshBox.Max))
359   Вызывает StaticMesh->SetNegativeBoundsExtension((StaticMeshBox.Min - CombinedBox.Min))
360   Вызывает StaticMesh->CalculateExtendedBounds()
363 Объявляет — UStaticMesh::FBuildParameters BuildParameters;
364 Записывает в BuildParameters.bInSilent значение true
365 Записывает в BuildParameters.bInRebuildUVChannelData значение true
366 Записывает в BuildParameters.bInEnforceLightmapRestrictions значение true
368 Вызывает StaticMesh->Build(BuildParameters)
370 Вызывает OutAssetsToSync.Add(StaticMesh)
372 Если (OldStaticMesh != nullptr)
374   Вызывает Algo::ForEach(RecreateRenderStateContext.GetComponentsUsingMesh(OldStaticMesh), [](UStaticMeshComponent* Component) { FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(Component->GetStaticMeshComponentInterface()); })
381 Вызывает Data->MergeData->CallbackDelegate.ExecuteIfBound(JobGuid, OutAssetsToSync)
```

<a id="sym-957548"></a>

## FProxyGenerationProcessor::ProcessJob::__anon8e97a4eb0102

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 240 · function

```
FProxyGenerationProcessor::ProcessJob::__anon8e97a4eb0102()
```

Лямбда AST · строки 240–273

```
239 Захват лямбды — [&StaticMesh, &Data, &ProxyMaterial, &PolygonGroupMaterialSlotName]
241 Если (!Data->MergeData->InProxySettings.bAllowVertexColors)
244   Объявляет — TVertexInstanceAttributesRef<FVector4f> VertexInstanceColors = FStaticMeshAttributes(Data->RawMesh).GetVertexInstanceColors();
246   Перебор — for (const FVertexInstanceID VertexInstanceID : Data->RawMesh.VertexInstances().GetElementIDs())
248     Записывает в VertexInstanceColors[VertexInstanceID] значение FVector4f(1.0f, 1.0f, 1.0f)
253 Объявляет — int32 SourceModelIndex = StaticMesh->GetNumSourceModels() - 1;
254 Объявляет — FMeshDescription* MeshDescription = StaticMesh->CreateMeshDescription(SourceModelIndex, Data->RawMesh);
255 Если (ensure(MeshDescription))
257   Если (ProxyMaterial)
261     Объявляет — FStaticMaterial NewMaterial(ProxyMaterial);
262     Если (MeshDescription->PolygonGroups().Num() > 0)
264       Записывает в NewMaterial.ImportedMaterialSlotName значение PolygonGroupMaterialSlotName[MeshDescription->PolygonGroups().GetFirstValidID()]
266     Вызывает StaticMesh->GetStaticMaterials().Add(NewMaterial)
269   Объявляет — UStaticMesh::FCommitMeshDescriptionParams CommitParams;
270   Записывает в CommitParams.bUseHashAsGuid значение true
271   Вызывает StaticMesh->CommitMeshDescription(SourceModelIndex, CommitParams)
```

<a id="sym-957549"></a>

## FProxyGenerationProcessor::ProcessJob::__anon8e97a4eb0202

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.cpp, строка 375 · function

```
FProxyGenerationProcessor::ProcessJob::__anon8e97a4eb0202(UStaticMeshComponent* Component)
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — []
376 Вызывает FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(Component->GetStaticMeshComponentInterface())
```

<a id="sym-957550"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMeshMerging,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-957551"></a>

## FProxyGenerationProcessor::FProxyGenerationProcessor

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 18 · prototype

```
FProxyGenerationProcessor::FProxyGenerationProcessor(const FMeshMergeUtilities * InOwner)
```

[Разбор связанной реализации](symbols-0958.md#sym-957537)

<a id="sym-957552"></a>

## FProxyGenerationProcessor::~FProxyGenerationProcessor

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 19 · prototype

```
FProxyGenerationProcessor::~FProxyGenerationProcessor()
```

[Разбор связанной реализации](symbols-0958.md#sym-957538)

<a id="sym-957553"></a>

## FProxyGenerationProcessor::AddProxyJob

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 21 · prototype

```
void FProxyGenerationProcessor::AddProxyJob(FGuid InJobGuid,FMergeCompleteData * InCompleteData)
```

[Разбор связанной реализации](symbols-0958.md#sym-957540)

<a id="sym-957554"></a>

## FProxyGenerationProcessor::Tick

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 22 · prototype

```
bool FProxyGenerationProcessor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0958.md#sym-957541)

<a id="sym-957555"></a>

## FProxyGenerationProcessor::ProxyGenerationComplete

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 23 · prototype

```
void FProxyGenerationProcessor::ProxyGenerationComplete(FMeshDescription & OutProxyMesh,struct FFlattenMaterial & OutMaterial,const FGuid OutJobGUID)
```

[Разбор связанной реализации](symbols-0958.md#sym-957542)

<a id="sym-957556"></a>

## FProxyGenerationProcessor::ProxyGenerationFailed

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 26 · prototype

```
void FProxyGenerationProcessor::ProxyGenerationFailed(const FGuid OutJobGUID,const FString & ErrorMessage)
```

[Разбор связанной реализации](symbols-0958.md#sym-957543)

Комментарий исходника

```
@third party BEGIN SIMPLYGON
```

<a id="sym-957557"></a>

## FProxyGenerationProcessor::OnMapChange

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 31 · prototype

```
void FProxyGenerationProcessor::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0958.md#sym-957544)

Комментарий исходника

```
Called when the map has changed
```

<a id="sym-957558"></a>

## FProxyGenerationProcessor::OnNewCurrentLevel

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 34 · prototype

```
void FProxyGenerationProcessor::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-0958.md#sym-957545)

Комментарий исходника

```
Called when the current level has changed
```

<a id="sym-957559"></a>

## FProxyGenerationProcessor::ClearProcessingData

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 37 · prototype

```
void FProxyGenerationProcessor::ClearProcessingData()
```

[Разбор связанной реализации](symbols-0958.md#sym-957546)

Комментарий исходника

```
Clears the processing data array/map
```

<a id="sym-957560"></a>

## FProxyGenerationProcessor::ProcessJob

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 48 · prototype

```
void FProxyGenerationProcessor::ProcessJob(const FGuid & JobGuid,FProxyGenerationData * Data)
```

[Разбор связанной реализации](symbols-0958.md#sym-957547)

<a id="sym-957561"></a>

## FProxyGenerationProcessor::OnModuleConfigurationCompleted

Source/Developer/MeshMergeUtilities/Private/ProxyGenerationProcessor.h, строка 49 · prototype

```
void FProxyGenerationProcessor::OnModuleConfigurationCompleted()
```

[Разбор связанной реализации](symbols-0958.md#sym-957539)

<a id="sym-957562"></a>

## FSkeletalMeshComponentAdapter::FSkeletalMeshComponentAdapter

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 14 · function

```
FSkeletalMeshComponentAdapter::FSkeletalMeshComponentAdapter(USkeletalMeshComponent * InSkeletalMeshComponent)
```

AST · строки 14–19

```
15 Инициализирует — : SkeletalMeshComponent(InSkeletalMeshComponent), SkeletalMesh(InSkeletalMeshComponent->GetSkeletalMeshAsset())
17 Вызывает checkf(SkeletalMesh != nullptr, TEXT("Invalid skeletal mesh in adapter"))
18 Записывает в NumLODs значение SkeletalMesh->GetLODNum()
```

<a id="sym-957563"></a>

## FSkeletalMeshComponentAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 21 · function

```
int32 FSkeletalMeshComponentAdapter::GetNumberOfLODs() const
```

AST · строки 21–24

```
23 Возвращает NumLODs
```

<a id="sym-957564"></a>

## FSkeletalMeshComponentAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 26 · function

```
void FSkeletalMeshComponentAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами SkeletalMeshComponent, LODIndex, InOutRawMesh, bPropogateMeshData. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FMeshMergeHelpers::RetrieveMesh(SkeletalMeshComponent, LODIndex, InOutRawMesh, bPropogateMeshData)
```

<a id="sym-957565"></a>

## FSkeletalMeshComponentAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 31 · function

```
void FSkeletalMeshComponentAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

Передаёт управление FMeshMergeHelpers::ExtractSections с аргументами SkeletalMeshComponent, LODIndex, InOutSectionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FMeshMergeHelpers::ExtractSections(SkeletalMeshComponent, LODIndex, InOutSectionInfo)
```

<a id="sym-957566"></a>

## FSkeletalMeshComponentAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 36 · function

```
int32 FSkeletalMeshComponentAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 36–44

```
38 Объявляет — const FSkeletalMeshLODInfo* LODInfoPtr = SkeletalMesh->GetLODInfo(LODIndex);
39 Если (LODInfoPtr && LODInfoPtr->LODMaterialMap.IsValidIndex(SectionIndex) && LODInfoPtr->LODMaterialMap[SectionIndex] != INDEX_NONE)
41   Возвращает LODInfoPtr->LODMaterialMap[SectionIndex]
43 Возвращает SkeletalMesh->GetImportedModel()->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex
```

<a id="sym-957567"></a>

## FSkeletalMeshComponentAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 46 · function

```
UPackage * FSkeletalMeshComponentAdapter::GetOuter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 46–49

```
48 Возвращает nullptr
```

<a id="sym-957568"></a>

## FSkeletalMeshComponentAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 51 · function

```
FString FSkeletalMeshComponentAdapter::GetBaseName() const
```

AST · строки 51–54

```
53 Возвращает SkeletalMesh->GetOutermost()->GetName()
```

<a id="sym-957569"></a>

## FSkeletalMeshComponentAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 56 · function

```
FName FSkeletalMeshComponentAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

AST · строки 56–59

```
58 Возвращает SkeletalMesh->GetMaterials()[MaterialIndex].MaterialSlotName
```

<a id="sym-957570"></a>

## FSkeletalMeshComponentAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 61 · function

```
FName FSkeletalMeshComponentAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

AST · строки 61–64

```
63 Возвращает SkeletalMesh->GetMaterials()[MaterialIndex].ImportedMaterialSlotName
```

<a id="sym-957571"></a>

## FSkeletalMeshComponentAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 66 · function

```
void FSkeletalMeshComponentAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

AST · строки 66–71

```
69 Объявляет — const FSkeletalMaterial& OriginalMaterialSlot = SkeletalMesh->GetMaterials()[MaterialIndex];
70 Записывает в SkeletalMesh->GetMaterials()[MaterialIndex] значение FSkeletalMaterial(Material, true, false, OriginalMaterialSlot.MaterialSlotName, OriginalMaterialSlot.ImportedMaterialSlotName)
```

<a id="sym-957572"></a>

## FSkeletalMeshComponentAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 73 · function

```
void FSkeletalMeshComponentAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

AST · строки 73–90

```
75 Объявляет — FSkeletalMeshLODInfo* LODInfoPtr = SkeletalMesh->GetLODInfo(LODIndex);
76 Вызывает check(LODInfoPtr)
77 Если (SkeletalMesh->GetImportedModel()->LODModels[LODIndex].Sections[SectionIndex].MaterialIndex == NewMaterialIndex)
79   Если (LODInfoPtr->LODMaterialMap.IsValidIndex(SectionIndex))
81     Записывает в LODInfoPtr->LODMaterialMap[SectionIndex] значение INDEX_NONE
85 Цикл с условием — while (!LODInfoPtr->LODMaterialMap.IsValidIndex(SectionIndex))
87   Вызывает LODInfoPtr->LODMaterialMap.Add(INDEX_NONE)
89 Записывает в LODInfoPtr->LODMaterialMap[SectionIndex] значение NewMaterialIndex
```

<a id="sym-957573"></a>

## FSkeletalMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 92 · function

```
int32 FSkeletalMeshComponentAdapter::AddMaterial(UMaterialInterface * Material)
```

AST · строки 92–98

```
94 Объявляет — const int32 Index = SkeletalMesh->GetMaterials().Emplace(Material);
95 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
96 Вызывает MeshUtilities.FixupMaterialSlotNames(SkeletalMesh)
97 Возвращает Index
```

<a id="sym-957574"></a>

## FSkeletalMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 100 · function

```
int32 FSkeletalMeshComponentAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

AST · строки 100–106

```
102 Объявляет — const int32 Index = SkeletalMesh->GetMaterials().Emplace(Material, true, false, SlotName, ImportedSlotName);
103 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
104 Вызывает MeshUtilities.FixupMaterialSlotNames(SkeletalMesh)
105 Возвращает Index
```

<a id="sym-957575"></a>

## FSkeletalMeshComponentAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 108 · function

```
void FSkeletalMeshComponentAdapter::UpdateUVChannelData()
```

Передаёт управление SkeletalMesh->UpdateUVChannelData с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает SkeletalMesh->UpdateUVChannelData(false)
```

<a id="sym-957576"></a>

## FSkeletalMeshComponentAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 113 · function

```
bool FSkeletalMeshComponentAdapter::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-957577"></a>

## FSkeletalMeshComponentAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 118 · function

```
int32 FSkeletalMeshComponentAdapter::LightmapUVIndex() const
```

AST · строки 118–121

```
120 Возвращает INDEX_NONE
```

<a id="sym-957578"></a>

## FSkeletalMeshComponentAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Private/SkeletalMeshAdapter.cpp, строка 123 · function

```
FBoxSphereBounds FSkeletalMeshComponentAdapter::GetBounds() const
```

Возвращает результат SkeletalMesh->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает SkeletalMesh->GetBounds()
```

<a id="sym-957579"></a>

## FStaticMeshAdapter::FStaticMeshAdapter

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 12 · function

```
FStaticMeshAdapter::FStaticMeshAdapter(UStaticMesh * InStaticMesh)
```

AST · строки 12–17

```
13 Инициализирует — : StaticMesh(InStaticMesh)
15 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh in adapter"))
16 Записывает в NumLODs значение StaticMesh->GetNumLODs()
```

<a id="sym-957580"></a>

## FStaticMeshAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 19 · function

```
int32 FStaticMeshAdapter::GetNumberOfLODs() const
```

AST · строки 19–22

```
21 Возвращает NumLODs
```

<a id="sym-957581"></a>

## FStaticMeshAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 24 · function

```
void FStaticMeshAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами StaticMesh, LODIndex, InOutRawMesh. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FMeshMergeHelpers::RetrieveMesh(StaticMesh, LODIndex, InOutRawMesh)
```

<a id="sym-957582"></a>

## FStaticMeshAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 29 · function

```
void FStaticMeshAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

Передаёт управление FMeshMergeHelpers::ExtractSections с аргументами StaticMesh, LODIndex, InOutSectionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает FMeshMergeHelpers::ExtractSections(StaticMesh, LODIndex, InOutSectionInfo)
```

<a id="sym-957583"></a>

## FStaticMeshAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 34 · function

```
int32 FStaticMeshAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 34–37

```
36 Возвращает StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex).MaterialIndex
```

<a id="sym-957584"></a>

## FStaticMeshAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 39 · function

```
void FStaticMeshAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

AST · строки 39–42

```
41 Записывает в InOutMeshData.LightMapIndex значение StaticMesh->GetLightMapCoordinateIndex()
```

<a id="sym-957585"></a>

## FStaticMeshAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 44 · function

```
UPackage * FStaticMeshAdapter::GetOuter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-957586"></a>

## FStaticMeshAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 49 · function

```
FString FStaticMeshAdapter::GetBaseName() const
```

AST · строки 49–52

```
51 Возвращает StaticMesh->GetOutermost()->GetName()
```

<a id="sym-957587"></a>

## FStaticMeshAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 54 · function

```
FName FStaticMeshAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

AST · строки 54–57

```
56 Возвращает StaticMesh->GetStaticMaterials()[MaterialIndex].MaterialSlotName
```

<a id="sym-957588"></a>

## FStaticMeshAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 59 · function

```
FName FStaticMeshAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

AST · строки 59–62

```
61 Возвращает StaticMesh->GetStaticMaterials()[MaterialIndex].ImportedMaterialSlotName
```

<a id="sym-957589"></a>

## FStaticMeshAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 64 · function

```
void FStaticMeshAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

AST · строки 64–68

```
66 Объявляет — const FStaticMaterial& OriginalMaterialSlot = StaticMesh->GetStaticMaterials()[MaterialIndex];
67 Записывает в StaticMesh->GetStaticMaterials()[MaterialIndex] значение FStaticMaterial(Material, OriginalMaterialSlot.MaterialSlotName, OriginalMaterialSlot.ImportedMaterialSlotName)
```

<a id="sym-957590"></a>

## FStaticMeshAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 70 · function

```
void FStaticMeshAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

AST · строки 70–75

```
72 Объявляет — FMeshSectionInfo SectionInfo = StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex);
73 Записывает в SectionInfo.MaterialIndex значение NewMaterialIndex
74 Вызывает StaticMesh->GetSectionInfoMap().Set(LODIndex, SectionIndex, SectionInfo)
```

<a id="sym-957591"></a>

## FStaticMeshAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 77 · function

```
int32 FStaticMeshAdapter::AddMaterial(UMaterialInterface * Material)
```

AST · строки 77–83

```
79 Объявляет — int32 Index = StaticMesh->GetStaticMaterials().Emplace(Material);
80 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
81 Вызывает MeshUtilities.FixupMaterialSlotNames(StaticMesh)
82 Возвращает Index
```

<a id="sym-957592"></a>

## FStaticMeshAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 85 · function

```
int32 FStaticMeshAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

AST · строки 85–91

```
87 Объявляет — int32 Index = StaticMesh->GetStaticMaterials().Emplace(Material, SlotName, ImportedSlotName);
88 Объявляет — IMeshUtilities& MeshUtilities = FModuleManager::Get().LoadModuleChecked<IMeshUtilities>("MeshUtilities");
89 Вызывает MeshUtilities.FixupMaterialSlotNames(StaticMesh)
90 Возвращает Index
```

<a id="sym-957593"></a>

## FStaticMeshAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 93 · function

```
void FStaticMeshAdapter::UpdateUVChannelData()
```

Передаёт управление StaticMesh->UpdateUVChannelData с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает StaticMesh->UpdateUVChannelData(false)
```

<a id="sym-957594"></a>

## FStaticMeshAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 98 · function

```
bool FStaticMeshAdapter::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-957595"></a>

## FStaticMeshAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 103 · function

```
int32 FStaticMeshAdapter::LightmapUVIndex() const
```

Возвращает результат StaticMesh->GetLightMapCoordinateIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает StaticMesh->GetLightMapCoordinateIndex()
```

<a id="sym-957596"></a>

## FStaticMeshAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Private/StaticMeshAdapter.cpp, строка 108 · function

```
FBoxSphereBounds FStaticMeshAdapter::GetBounds() const
```

Возвращает результат StaticMesh->GetBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает StaticMesh->GetBounds()
```

<a id="sym-957597"></a>

## FStaticMeshComponentAdapter::FStaticMeshComponentAdapter

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 14 · function

```
FStaticMeshComponentAdapter::FStaticMeshComponentAdapter(UStaticMeshComponent * InStaticMeshComponent)
```

AST · строки 14–19

```
15 Инициализирует — : StaticMeshComponent(InStaticMeshComponent), StaticMesh(InStaticMeshComponent->GetStaticMesh())
17 Вызывает checkf(StaticMesh != nullptr, TEXT("Invalid static mesh in adapter"))
18 Записывает в NumLODs значение StaticMesh->GetNumLODs()
```

<a id="sym-957598"></a>

## FStaticMeshComponentAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 21 · function

```
int32 FStaticMeshComponentAdapter::GetNumberOfLODs() const
```

AST · строки 21–24

```
23 Возвращает NumLODs
```

<a id="sym-957599"></a>

## FStaticMeshComponentAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 26 · function

```
void FStaticMeshComponentAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

Передаёт управление FMeshMergeHelpers::RetrieveMesh с аргументами StaticMeshComponent, LODIndex, InOutRawMesh, bPropogateMeshData. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FMeshMergeHelpers::RetrieveMesh(StaticMeshComponent, LODIndex, InOutRawMesh, bPropogateMeshData)
```

<a id="sym-957600"></a>

## FStaticMeshComponentAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 31 · function

```
void FStaticMeshComponentAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

Передаёт управление FMeshMergeHelpers::ExtractSections с аргументами StaticMeshComponent, LODIndex, InOutSectionInfo. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FMeshMergeHelpers::ExtractSections(StaticMeshComponent, LODIndex, InOutSectionInfo)
```

<a id="sym-957601"></a>

## FStaticMeshComponentAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 36 · function

```
int32 FStaticMeshComponentAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

AST · строки 36–39

```
38 Возвращает StaticMesh->GetSectionInfoMap().Get(LODIndex, SectionIndex).MaterialIndex
```

<a id="sym-957602"></a>

## FStaticMeshComponentAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 41 · function

```
void FStaticMeshComponentAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

AST · строки 41–65

```
43 Если (StaticMeshComponent->LODData.IsValidIndex(LODIndex))
46   Объявляет — const FStaticMeshComponentLODInfo& ComponentLODInfo = StaticMeshComponent->LODData[LODIndex];
47   Объявляет — const FMeshMapBuildData* MeshMapBuildData = StaticMeshComponent->GetMeshMapBuildData(ComponentLODInfo);
48   Если (MeshMapBuildData)
50     Записывает в InOutMeshData.LightMap значение MeshMapBuildData->LightMap
51     Записывает в InOutMeshData.LightMapIndex значение StaticMeshComponent->GetStaticMesh()->GetLightMapCoordinateIndex()
52     Записывает в InOutMeshData.LightmapResourceCluster значение MeshMapBuildData->ResourceCluster
56 Если (!StaticMeshComponent->GetCustomPrimitiveData().Data.IsEmpty())
58   Если (!InOutMeshData.PrimitiveData.IsSet())
60     Записывает в InOutMeshData.PrimitiveData значение FPrimitiveData()
63   Записывает в InOutMeshData.PrimitiveData->CustomPrimitiveData значение &StaticMeshComponent->GetCustomPrimitiveData()
```

<a id="sym-957603"></a>

## FStaticMeshComponentAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 67 · function

```
UPackage * FStaticMeshComponentAdapter::GetOuter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–70

```
69 Возвращает nullptr
```

<a id="sym-957604"></a>

## FStaticMeshComponentAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 72 · function

```
FString FStaticMeshComponentAdapter::GetBaseName() const
```

AST · строки 72–75

```
74 Возвращает StaticMesh->GetOutermost()->GetName()
```

<a id="sym-957605"></a>

## FStaticMeshComponentAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 77 · function

```
FName FStaticMeshComponentAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

AST · строки 77–80

```
79 Возвращает StaticMeshComponent->GetMaterialSlotNames()[MaterialIndex]
```

<a id="sym-957606"></a>

## FStaticMeshComponentAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 82 · function

```
FName FStaticMeshComponentAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FName()
```

<a id="sym-957607"></a>

## FStaticMeshComponentAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 87 · function

```
void FStaticMeshComponentAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

Передаёт управление StaticMeshComponent->SetMaterial с аргументами MaterialIndex, Material. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает StaticMeshComponent->SetMaterial(MaterialIndex, Material)
```

<a id="sym-957608"></a>

## FStaticMeshComponentAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 92 · function

```
void FStaticMeshComponentAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-957609"></a>

## FStaticMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 96 · function

```
int32 FStaticMeshComponentAdapter::AddMaterial(UMaterialInterface * Material)
```

AST · строки 96–99

```
98 Возвращает INDEX_NONE
```

<a id="sym-957610"></a>

## FStaticMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 101 · function

```
int32 FStaticMeshComponentAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

AST · строки 101–104

```
103 Возвращает INDEX_NONE
```

<a id="sym-957611"></a>

## FStaticMeshComponentAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 106 · function

```
void FStaticMeshComponentAdapter::UpdateUVChannelData()
```

Передаёт управление StaticMesh->UpdateUVChannelData с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает StaticMesh->UpdateUVChannelData(false)
```

<a id="sym-957612"></a>

## FStaticMeshComponentAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 111 · function

```
bool FStaticMeshComponentAdapter::IsAsset() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-957613"></a>

## FStaticMeshComponentAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 116 · function

```
int32 FStaticMeshComponentAdapter::LightmapUVIndex() const
```

Возвращает результат StaticMesh->GetLightMapCoordinateIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает StaticMesh->GetLightMapCoordinateIndex()
```

<a id="sym-957614"></a>

## FStaticMeshComponentAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Private/StaticMeshComponentAdapter.cpp, строка 121 · function

```
FBoxSphereBounds FStaticMeshComponentAdapter::GetBounds() const
```

AST · строки 121–124

```
123 Возвращает StaticMeshComponent->Bounds
```

<a id="sym-957615"></a>

## IMaterialBakingAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 17 · prototype

```
int32 IMaterialBakingAdapter::GetNumberOfLODs() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957616"></a>

## IMaterialBakingAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 19 · prototype

```
void IMaterialBakingAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropagateMeshData) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957617"></a>

## IMaterialBakingAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 21 · prototype

```
void IMaterialBakingAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957618"></a>

## IMaterialBakingAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 23 · prototype

```
int32 IMaterialBakingAdapter::LightmapUVIndex() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957619"></a>

## IMaterialBakingAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 26 · prototype

```
void IMaterialBakingAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957620"></a>

## IMaterialBakingAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 28 · prototype

```
int32 IMaterialBakingAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957621"></a>

## IMaterialBakingAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 30 · prototype

```
void IMaterialBakingAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957622"></a>

## IMaterialBakingAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 32 · prototype

```
FName IMaterialBakingAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957623"></a>

## IMaterialBakingAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 34 · prototype

```
FName IMaterialBakingAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957624"></a>

## IMaterialBakingAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 36 · prototype

```
int32 IMaterialBakingAdapter::AddMaterial(UMaterialInterface * Material)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957625"></a>

## IMaterialBakingAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 38 · prototype

```
int32 IMaterialBakingAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957626"></a>

## IMaterialBakingAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 41 · prototype

```
void IMaterialBakingAdapter::UpdateUVChannelData()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957627"></a>

## IMaterialBakingAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 44 · prototype

```
void IMaterialBakingAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957628"></a>

## IMaterialBakingAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 47 · prototype

```
FBoxSphereBounds IMaterialBakingAdapter::GetBounds() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957629"></a>

## IMaterialBakingAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 49 · prototype

```
UPackage * IMaterialBakingAdapter::GetOuter() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957630"></a>

## IMaterialBakingAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 51 · prototype

```
FString IMaterialBakingAdapter::GetBaseName() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957631"></a>

## IMaterialBakingAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Public/IMaterialBakingAdapter.h, строка 53 · prototype

```
bool IMaterialBakingAdapter::IsAsset() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957632"></a>

## IMeshMergeExtension::OnCreatedMergedRawMeshes

Source/Developer/MeshMergeUtilities/Public/IMeshMergeExtension.h, строка 14 · prototype

```
void IMeshMergeExtension::OnCreatedMergedRawMeshes(const TArray<UStaticMeshComponent * > & MergedComponents,const class FMeshMergeDataTracker & DataTracker,TArray<FMeshDescription> & MergedMeshLODs)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957633"></a>

## IMeshMergeExtension::OnCreatedProxyMaterial

Source/Developer/MeshMergeUtilities/Public/IMeshMergeExtension.h, строка 16 · prototype

```
void IMeshMergeExtension::OnCreatedProxyMaterial(const TArray<UStaticMeshComponent * > & MergedComponents,UMaterialInterface * ProxyMaterial)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957634"></a>

## IMeshMergeUtilities::~IMeshMergeUtilities

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 41 · prototype

```
IMeshMergeUtilities::~IMeshMergeUtilities()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957635"></a>

## IMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 44 · prototype

```
void IMeshMergeUtilities::BakeMaterialsForComponent(TArray<TWeakObjectPtr<UObject>> & OptionObjects,IMaterialBakingAdapter * Adapter) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957636"></a>

## IMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 46 · prototype

```
void IMeshMergeUtilities::BakeMaterialsForComponent(UStaticMeshComponent * StaticMeshComponent) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957637"></a>

## IMeshMergeUtilities::BakeMaterialsForComponent

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 48 · prototype

```
void IMeshMergeUtilities::BakeMaterialsForComponent(USkeletalMeshComponent * SkeletalMeshComponent) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957638"></a>

## IMeshMergeUtilities::BakeMaterialsForMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 50 · prototype

```
void IMeshMergeUtilities::BakeMaterialsForMesh(UStaticMesh * Mesh) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957639"></a>

## IMeshMergeUtilities::MergeComponentsToStaticMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 67 · prototype

```
void IMeshMergeUtilities::MergeComponentsToStaticMesh(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,const FMeshMergingSettings & InSettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InBasePackageName,TArray<UObject * > & OutAssetsToSync,FVector & OutMergedActorLocation,const float ScreenSize,bool bSilent) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957640"></a>

## IMeshMergeUtilities::MergeComponentsToInstances

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 80 · prototype

```
void IMeshMergeUtilities::MergeComponentsToInstances(const TArray<UPrimitiveComponent * > & ComponentsToMerge,UWorld * World,ULevel * Level,const FMeshInstancingSettings & InSettings,bool bActuallyMerge=true,bool bReplaceSourceActors=false,FText * OutResultsText=nullptr) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957641"></a>

## IMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 91 · prototype

```
void IMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957642"></a>

## IMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 103 · prototype

```
void IMeshMergeUtilities::CreateProxyMesh(const TArray<AActor * > & InActors,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957643"></a>

## IMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 114 · prototype

```
void IMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InComponents,const struct FMeshProxySettings & InMeshProxySettings,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957644"></a>

## IMeshMergeUtilities::CreateProxyMesh

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 126 · prototype

```
void IMeshMergeUtilities::CreateProxyMesh(const TArray<UStaticMeshComponent * > & InComponents,const struct FMeshProxySettings & InMeshProxySettings,UMaterialInterface * InBaseMaterial,UPackage * InOuter,const FString & InProxyBasePackageName,const FGuid InGuid,const FCreateProxyDelegate & InProxyCreatedDelegate,const bool bAllowAsync=false,const float ScreenSize=1.0f) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957645"></a>

## IMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 129 · prototype

```
void IMeshMergeUtilities::RetrieveMeshDescription(const UStaticMeshComponent * InStaticMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateVertexColours) const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957646"></a>

## IMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 131 · prototype

```
void IMeshMergeUtilities::RetrieveMeshDescription(const USkeletalMeshComponent * InSkeletalMeshComponent,int32 LODIndex,FMeshDescription & InOutMeshDescription,bool bPropagateVertexColours) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957647"></a>

## IMeshMergeUtilities::RetrieveMeshDescription

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 133 · prototype

```
void IMeshMergeUtilities::RetrieveMeshDescription(const UStaticMesh * InStaticMesh,int32 LODIndex,FMeshDescription & InOutMeshDescription) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957648"></a>

## IMeshMergeUtilities::RetrievePhysicsData

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 142 · prototype

```
void IMeshMergeUtilities::RetrievePhysicsData(const TArray<UPrimitiveComponent * > & InComponents,TArray<FKAggregateGeom> & InOutPhysicsGeometry,UBodySetup * & OutBodySetupSource) const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957649"></a>

## IMeshMergeUtilities::RegisterExtension

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 144 · prototype

```
void IMeshMergeUtilities::RegisterExtension(IMeshMergeExtension * InExtension)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957650"></a>

## IMeshMergeUtilities::UnregisterExtension

Source/Developer/MeshMergeUtilities/Public/IMeshMergeUtilities.h, строка 145 · prototype

```
void IMeshMergeUtilities::UnregisterExtension(IMeshMergeExtension * InExtension)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957651"></a>

## FMeshMergeData::FMeshMergeData

Source/Developer/MeshMergeUtilities/Public/MeshMergeData.h, строка 18 · function

```
FMeshMergeData::FMeshMergeData()
```

AST · строки 18–22

```
19 Инициализирует — : RawMesh(nullptr) , SourceStaticMesh(nullptr) , bIsClippingMesh(false)
22 Пустое тело функции.
```

<a id="sym-957652"></a>

## FMeshMergeData::ReleaseData

Source/Developer/MeshMergeUtilities/Public/MeshMergeData.h, строка 24 · function

```
void FMeshMergeData::ReleaseData()
```

AST · строки 24–31

```
26 Если (RawMesh != nullptr)
28   Операция — delete RawMesh
29   Записывает в RawMesh значение nullptr
```

<a id="sym-957653"></a>

## FRawMeshExt::FRawMeshExt

Source/Developer/MeshMergeUtilities/Public/MeshMergeData.h, строка 55 · function

```
FRawMeshExt::FRawMeshExt()
```

AST · строки 55–59

```
56 Инициализирует — : SourceStaticMesh(nullptr)
58 Вызывает FMemory::Memzero(bShouldExportLOD)
```

<a id="sym-957654"></a>

## FMeshLODKey::FMeshLODKey

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 22 · function

```
FMeshLODKey::FMeshLODKey(int32 MeshIndex,int32 LODIndex,UStaticMesh * InMesh=nullptr)
```

AST · строки 22–27

```
24 Записывает в CombinedKey значение ((LODIndex & 0xffff) << 16) | (MeshIndex & 0xffff)
25 Записывает в Mesh значение InMesh
26 Записывает в VertexColorHash значение 0
```

<a id="sym-957655"></a>

## FMeshLODKey::FMeshLODKey

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 29 · function

```
FMeshLODKey::FMeshLODKey(uint32 InCombinedKey)
```

AST · строки 29–34

```
31 Записывает в CombinedKey значение InCombinedKey
32 Записывает в Mesh значение nullptr
33 Записывает в VertexColorHash значение 0
```

<a id="sym-957656"></a>

## FMeshLODKey::GetMesh

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 36 · function

```
UStaticMesh * FMeshLODKey::GetMesh() const
```

AST · строки 36–39

```
38 Возвращает Mesh
```

<a id="sym-957657"></a>

## FMeshLODKey::GetMeshIndex

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 41 · function

```
int32 FMeshLODKey::GetMeshIndex() const
```

AST · строки 41–44

```
43 Возвращает (CombinedKey & 0x0000ffff)
```

<a id="sym-957658"></a>

## FMeshLODKey::GetLODIndex

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 46 · function

```
int32 FMeshLODKey::GetLODIndex() const
```

AST · строки 46–49

```
48 Возвращает (CombinedKey & 0xffff0000) >> 16
```

<a id="sym-957659"></a>

## FMeshLODKey::GetVertexColorHash

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 51 · function

```
uint32 FMeshLODKey::GetVertexColorHash() const
```

AST · строки 51–54

```
53 Возвращает VertexColorHash
```

<a id="sym-957660"></a>

## FMeshLODKey::SetVertexColorHash

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 56 · function

```
void FMeshLODKey::SetVertexColorHash(uint32 InVertexColorHash)
```

Выполняет присваивание VertexColorHash из InVertexColorHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в VertexColorHash значение InVertexColorHash
```

<a id="sym-957661"></a>

## FMeshLODKey::operator ==

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 61 · function

```
bool FMeshLODKey::operator ==(const FMeshLODKey & Other) const
```

Результат определяет оператор == для левого операнда CombinedKey и правого операнда Other.CombinedKey.

AST · строки 61–64

```
63 Возвращает CombinedKey == Other.CombinedKey
```

<a id="sym-957662"></a>

## GetTypeHash

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 66 · function

```
uint32 GetTypeHash(const FMeshLODKey & Item)
```

AST · строки 66–69

```
68 Возвращает Item.CombinedKey
```

<a id="sym-957663"></a>

## FMaterialKey::FMaterialKey

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 80 · function

```
FMaterialKey::FMaterialKey(const UMaterialInterface * InMaterial)
```

AST · строки 80–83

```
81 Инициализирует — : Material(InMaterial)
82 Пустое тело функции.
```

<a id="sym-957664"></a>

## FMaterialKey::operator ==

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 85 · function

```
bool FMaterialKey::operator ==(const FMaterialKey & Other) const
```

AST · строки 85–98

```
88 Объявляет — const UMaterialInstance* MaterialInstance0 = Cast<UMaterialInstance>(Material);
89 Объявляет — const UMaterialInstance* MaterialInstance1 = Cast<UMaterialInstance>(Other.Material);
90 Если (MaterialInstance0 && MaterialInstance1)
92   Возвращает MaterialInstance0->Equivalent(MaterialInstance1)
94 Иначе
96   Возвращает Material == Other.Material
```

<a id="sym-957665"></a>

## FMeshMergeDataTracker::FMeshMergeDataTracker

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 113 · prototype

```
UE_API FMeshMergeDataTracker::FMeshMergeDataTracker()
```

[Разбор связанной реализации](symbols-0958.md#sym-957329)

<a id="sym-957666"></a>

## FMeshMergeDataTracker::ProcessRawMeshes

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 116 · prototype

```
UE_API void FMeshMergeDataTracker::ProcessRawMeshes()
```

[Разбор связанной реализации](symbols-0958.md#sym-957362)

Комментарий исходника

```
Looks at all available raw mesh data and processes it to populate some flags
```

<a id="sym-957667"></a>

## FMeshMergeDataTracker::AddSectionRemapping

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 119 · prototype

```
UE_API void FMeshMergeDataTracker::AddSectionRemapping(int32 MeshIndex,int32 LODIndex,int32 OriginalIndex,int32 UniqueIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957359)

Комментарий исходника

```
Adding a mapping between the index for an original mesh section index and the mesh section it will be indexed to in the final mesh
```

<a id="sym-957668"></a>

## FMeshMergeDataTracker::GetMeshLODsMappedToUniqueSection

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 121 · prototype

```
UE_API void FMeshMergeDataTracker::GetMeshLODsMappedToUniqueSection(int32 UniqueIndex,TArray<FMeshLODKey> & InOutMeshLODs)
```

[Разбор связанной реализации](symbols-0958.md#sym-957360)

Комментарий исходника

```
Retrieves the MeshLOD keys from which the original sections are mapped to the unique section index
```

<a id="sym-957669"></a>

## FMeshMergeDataTracker::GetMappingsForMeshLOD

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 123 · prototype

```
UE_API void FMeshMergeDataTracker::GetMappingsForMeshLOD(FMeshLODKey Key,TArray<SectionRemapPair> & InOutMappings)
```

[Разбор связанной реализации](symbols-0958.md#sym-957361)

Комментарий исходника

```
Retrieves all section mappings for the MeshLOD key
```

<a id="sym-957670"></a>

## FMeshMergeDataTracker::AddAndRetrieveRawMesh

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 126 · prototype

```
UE_API FMeshDescription & FMeshMergeDataTracker::AddAndRetrieveRawMesh(int32 MeshIndex,int32 LODIndex,UStaticMesh * InMesh)
```

[Разбор связанной реализации](symbols-0958.md#sym-957330)

Комментарий исходника

```
Adds or retrieves raw mesh data for the mesh and LOD index
```

<a id="sym-957671"></a>

## FMeshMergeDataTracker::RemoveRawMesh

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 128 · prototype

```
UE_API void FMeshMergeDataTracker::RemoveRawMesh(int32 MeshIndex,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957331)

Комментарий исходника

```
Removes raw mesh entry for the given mesh and LOD index
```

<a id="sym-957672"></a>

## FMeshMergeDataTracker::GetRawMeshPtr

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 130 · prototype

```
UE_API FMeshDescription * FMeshMergeDataTracker::GetRawMeshPtr(int32 MeshIndex,int32 LODIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957355)

Комментарий исходника

```
Retrieves Raw Mesh ptr for the given mesh and LOD index
```

<a id="sym-957673"></a>

## FMeshMergeDataTracker::GetRawMeshPtr

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 132 · prototype

```
UE_API FMeshDescription * FMeshMergeDataTracker::GetRawMeshPtr(FMeshLODKey Key)
```

[Разбор связанной реализации](symbols-0958.md#sym-957356)

Комментарий исходника

```
Retrieves Raw Mesh ptr for the given MeshLOD key
```

<a id="sym-957674"></a>

## FMeshMergeDataTracker::FindRawMeshAndLODIndex

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 134 · prototype

```
UE_API FMeshDescription * FMeshMergeDataTracker::FindRawMeshAndLODIndex(int32 MeshIndex,int32 & OutLODIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957357)

Комментарий исходника

```
Tries to retrieve a FMeshDescription and returns the LOD index it found an entry for
```

<a id="sym-957675"></a>

## FMeshMergeDataTracker::TryFindRawMeshForLOD

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 136 · prototype

```
UE_API FMeshDescription * FMeshMergeDataTracker::TryFindRawMeshForLOD(int32 MeshIndex,int32 & InOutDesiredLODIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957358)

Комментарий исходника

```
Tries to retrieve a FMeshDescription for the given mesh and LOD index, if it can't it will try to find an entry for each LOD levle below InOutDesiredLODIndex
```

<a id="sym-957676"></a>

## FMeshMergeDataTracker::GetConstRawMeshIterator

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 139 · prototype

```
UE_API TConstRawMeshIterator FMeshMergeDataTracker::GetConstRawMeshIterator() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957332)

Комментарий исходника

```
Returns a const key/value iterator for the FMeshDescription entries
```

<a id="sym-957677"></a>

## FMeshMergeDataTracker::GetRawMeshIterator

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 141 · prototype

```
UE_API TRawMeshIterator FMeshMergeDataTracker::GetRawMeshIterator()
```

[Разбор связанной реализации](symbols-0958.md#sym-957333)

Комментарий исходника

```
Returns a non-const key/value iterator for the FMeshDescription entries
```

<a id="sym-957678"></a>

## FMeshMergeDataTracker::AddLightmapChannelRecord

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 144 · prototype

```
UE_API void FMeshMergeDataTracker::AddLightmapChannelRecord(int32 MeshIndex,int32 LODIndex,int32 LightmapChannelIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957334)

Комментарий исходника

```
Adds a record of what channel lightmap data is stored at
```

<a id="sym-957679"></a>

## FMeshMergeDataTracker::AddSection

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 147 · prototype

```
UE_API int32 FMeshMergeDataTracker::AddSection(const FSectionInfo & SectionInfo)
```

[Разбор связанной реализации](symbols-0958.md#sym-957335)

Комментарий исходника

```
Adds (unique) section to stored data
```

<a id="sym-957680"></a>

## FMeshMergeDataTracker::NumberOfUniqueSections

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 149 · prototype

```
UE_API int32 FMeshMergeDataTracker::NumberOfUniqueSections() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957336)

Комментарий исходника

```
Returns the number of unique sections
```

<a id="sym-957681"></a>

## FMeshMergeDataTracker::GetMaterialForSectionIndex

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 151 · prototype

```
UE_API UMaterialInterface * FMeshMergeDataTracker::GetMaterialForSectionIndex(int32 SectionIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957337)

Комментарий исходника

```
Returns the material used by the unique section
```

<a id="sym-957682"></a>

## FMeshMergeDataTracker::GetSection

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 153 · prototype

```
UE_API const FSectionInfo & FMeshMergeDataTracker::GetSection(int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957338)

Комментарий исходника

```
Returns the unique section instance
```

<a id="sym-957683"></a>

## FMeshMergeDataTracker::AddBakedMaterialSection

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 155 · prototype

```
UE_API void FMeshMergeDataTracker::AddBakedMaterialSection(const FSectionInfo & SectionInfo)
```

[Разбор связанной реализации](symbols-0958.md#sym-957339)

Комментарий исходника

```
Clears out unique section to be replaced with the baked material one
```

<a id="sym-957684"></a>

## FMeshMergeDataTracker::AddMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 158 · prototype

```
UE_API void FMeshMergeDataTracker::AddMaterialSlotName(UMaterialInterface * MaterialInterface,FName MaterialSlotName)
```

[Разбор связанной реализации](symbols-0958.md#sym-957340)

Комментарий исходника

```
Add a material slot name for a unique material instance.
```

<a id="sym-957685"></a>

## FMeshMergeDataTracker::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 160 · prototype

```
UE_API FName FMeshMergeDataTracker::GetMaterialSlotName(UMaterialInterface * MaterialInterface) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957341)

Комментарий исходника

```
Get the material slot name from a unique material instance.
```

<a id="sym-957686"></a>

## FMeshMergeDataTracker::AddLODIndex

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 163 · prototype

```
UE_API void FMeshMergeDataTracker::AddLODIndex(int32 LODIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957342)

Комментарий исходника

```
Adds a LOD index which will be part of the final merged mesh
```

<a id="sym-957687"></a>

## FMeshMergeDataTracker::GetNumLODsForMergedMesh

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 165 · prototype

```
UE_API int32 FMeshMergeDataTracker::GetNumLODsForMergedMesh() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957343)

Комментарий исходника

```
Retrieves number of LODs part of the final merged mesh
```

<a id="sym-957688"></a>

## FMeshMergeDataTracker::GetLODIndexIterator

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 167 · prototype

```
UE_API TConstLODIndexIterator FMeshMergeDataTracker::GetLODIndexIterator() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957344)

Комментарий исходника

```
Iterates over LOD indices for mesh
```

<a id="sym-957689"></a>

## FMeshMergeDataTracker::AddLightMapPixels

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 170 · prototype

```
UE_API void FMeshMergeDataTracker::AddLightMapPixels(int32 Pixels)
```

[Разбор связанной реализации](symbols-0958.md#sym-957345)

Комментарий исходника

```
Add number of lightmap pixels used for one of the Meshes
```

<a id="sym-957690"></a>

## FMeshMergeDataTracker::GetLightMapDimension

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 172 · prototype

```
UE_API int32 FMeshMergeDataTracker::GetLightMapDimension() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957346)

Комментарий исходника

```
Returns the texture dimension required to distribute all of the lightmap pixels
```

<a id="sym-957691"></a>

## FMeshMergeDataTracker::DoesLODContainVertexColors

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 175 · prototype

```
UE_API bool FMeshMergeDataTracker::DoesLODContainVertexColors(int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957347)

Комментарий исходника

```
Returns whether or not any raw mesh entry contains vertex colors for the specified LOD index
```

<a id="sym-957692"></a>

## FMeshMergeDataTracker::DoesAnyLODContainVertexColors

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 177 · prototype

```
UE_API bool FMeshMergeDataTracker::DoesAnyLODContainVertexColors() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957348)

Комментарий исходника

```
Returns whether or not any raw mesh entry contains vertex colors for any LOD index
```

<a id="sym-957693"></a>

## FMeshMergeDataTracker::DoesUVChannelContainData

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 179 · prototype

```
UE_API bool FMeshMergeDataTracker::DoesUVChannelContainData(int32 UVChannel,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957349)

Комментарий исходника

```
Returns whether or not any raw mesh entry contains texture coordinates for the specified UV channel and LOD index
```

<a id="sym-957694"></a>

## FMeshMergeDataTracker::DoesUVChannelContainData

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 181 · prototype

```
UE_API bool FMeshMergeDataTracker::DoesUVChannelContainData(int32 UVChannel) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957350)

Комментарий исходника

```
Returns whether or not any raw mesh entry contains texture coordinates for the specified UV channel and any LOD index
```

<a id="sym-957695"></a>

## FMeshMergeDataTracker::DoesMeshLODRequireUniqueUVs

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 183 · prototype

```
UE_API bool FMeshMergeDataTracker::DoesMeshLODRequireUniqueUVs(FMeshLODKey Key)
```

[Разбор связанной реализации](symbols-0958.md#sym-957351)

Комментарий исходника

```
Returns whether or not the raw mesh entry for the given MeshLOD key requires unique UVs for baking out its material(s)
```

<a id="sym-957696"></a>

## FMeshMergeDataTracker::GetAvailableLightMapUVChannel

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 185 · prototype

```
UE_API int32 FMeshMergeDataTracker::GetAvailableLightMapUVChannel() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957352)

Комментарий исходника

```
Returns the first available UV channel across all raw mesh entries, which will be a good fit for the lightmap UV index in the final mesh
```

<a id="sym-957697"></a>

## FMeshMergeDataTracker::AddComponentToWedgeMapping

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 187 · prototype

```
UE_API void FMeshMergeDataTracker::AddComponentToWedgeMapping(int32 MeshIndex,int32 LODIndex,uint32 WedgeIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957353)

<a id="sym-957698"></a>

## FMeshMergeDataTracker::GetComponentToWedgeMappng

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 188 · prototype

```
UE_API uint32 FMeshMergeDataTracker::GetComponentToWedgeMappng(int32 MeshIndex,int32 LODIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957354)

<a id="sym-957699"></a>

## FMeshMergeDataTracker::GetTextureSizeFromTargetTexelDensity

Source/Developer/MeshMergeUtilities/Public/MeshMergeDataTracker.h, строка 190 · prototype

```
UE_API double FMeshMergeDataTracker::GetTextureSizeFromTargetTexelDensity(float InTargetTexelDensity) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957363)

<a id="sym-957700"></a>

## IMeshMergeModule::GetUtilities

Source/Developer/MeshMergeUtilities/Public/MeshMergeModule.h, строка 12 · prototype

```
const IMeshMergeUtilities & IMeshMergeModule::GetUtilities() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957701"></a>

## IMeshMergeModule::GetUtilities

Source/Developer/MeshMergeUtilities/Public/MeshMergeModule.h, строка 13 · prototype

```
IMeshMergeUtilities & IMeshMergeModule::GetUtilities()
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957702"></a>

## FSkeletalMeshComponentAdapter::FSkeletalMeshComponentAdapter

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 14 · prototype

```
FSkeletalMeshComponentAdapter::FSkeletalMeshComponentAdapter(USkeletalMeshComponent * InSkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0958.md#sym-957562)

<a id="sym-957703"></a>

## FSkeletalMeshComponentAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 17 · prototype

```
int32 FSkeletalMeshComponentAdapter::GetNumberOfLODs() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957563)

Комментарий исходника

```
Begin IMaterialBakingAdapter overrides
```

<a id="sym-957704"></a>

## FSkeletalMeshComponentAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 18 · prototype

```
void FSkeletalMeshComponentAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957564)

<a id="sym-957705"></a>

## FSkeletalMeshComponentAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 19 · prototype

```
void FSkeletalMeshComponentAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957565)

<a id="sym-957706"></a>

## FSkeletalMeshComponentAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 20 · prototype

```
int32 FSkeletalMeshComponentAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957566)

<a id="sym-957707"></a>

## FSkeletalMeshComponentAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 21 · function

```
void FSkeletalMeshComponentAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-957708"></a>

## FSkeletalMeshComponentAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 22 · prototype

```
UPackage * FSkeletalMeshComponentAdapter::GetOuter() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957567)

<a id="sym-957709"></a>

## FSkeletalMeshComponentAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 23 · prototype

```
FString FSkeletalMeshComponentAdapter::GetBaseName() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957568)

<a id="sym-957710"></a>

## FSkeletalMeshComponentAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 24 · prototype

```
FName FSkeletalMeshComponentAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957569)

<a id="sym-957711"></a>

## FSkeletalMeshComponentAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 25 · prototype

```
FName FSkeletalMeshComponentAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957570)

<a id="sym-957712"></a>

## FSkeletalMeshComponentAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 26 · prototype

```
void FSkeletalMeshComponentAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957571)

<a id="sym-957713"></a>

## FSkeletalMeshComponentAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 27 · prototype

```
void FSkeletalMeshComponentAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957572)

<a id="sym-957714"></a>

## FSkeletalMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 28 · prototype

```
int32 FSkeletalMeshComponentAdapter::AddMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957573)

<a id="sym-957715"></a>

## FSkeletalMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 29 · prototype

```
int32 FSkeletalMeshComponentAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

[Разбор связанной реализации](symbols-0958.md#sym-957574)

<a id="sym-957716"></a>

## FSkeletalMeshComponentAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 30 · prototype

```
void FSkeletalMeshComponentAdapter::UpdateUVChannelData()
```

[Разбор связанной реализации](symbols-0958.md#sym-957575)

<a id="sym-957717"></a>

## FSkeletalMeshComponentAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 31 · prototype

```
bool FSkeletalMeshComponentAdapter::IsAsset() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957576)

<a id="sym-957718"></a>

## FSkeletalMeshComponentAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 32 · prototype

```
int32 FSkeletalMeshComponentAdapter::LightmapUVIndex() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957577)

<a id="sym-957719"></a>

## FSkeletalMeshComponentAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Public/SkeletalMeshAdapter.h, строка 33 · prototype

```
FBoxSphereBounds FSkeletalMeshComponentAdapter::GetBounds() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957578)

<a id="sym-957720"></a>

## FStaticMeshAdapter::FStaticMeshAdapter

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 13 · prototype

```
FStaticMeshAdapter::FStaticMeshAdapter(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-0958.md#sym-957579)

<a id="sym-957721"></a>

## FStaticMeshAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 16 · prototype

```
int32 FStaticMeshAdapter::GetNumberOfLODs() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957580)

Комментарий исходника

```
Begin IMaterialBakingAdapter overrides
```

<a id="sym-957722"></a>

## FStaticMeshAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 17 · prototype

```
void FStaticMeshAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957581)

<a id="sym-957723"></a>

## FStaticMeshAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 18 · prototype

```
void FStaticMeshAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957582)

<a id="sym-957724"></a>

## FStaticMeshAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 19 · prototype

```
int32 FStaticMeshAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957583)

<a id="sym-957725"></a>

## FStaticMeshAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 20 · prototype

```
void FStaticMeshAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957584)

<a id="sym-957726"></a>

## FStaticMeshAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 21 · prototype

```
UPackage * FStaticMeshAdapter::GetOuter() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957585)

<a id="sym-957727"></a>

## FStaticMeshAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 22 · prototype

```
FString FStaticMeshAdapter::GetBaseName() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957586)

<a id="sym-957728"></a>

## FStaticMeshAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 23 · prototype

```
FName FStaticMeshAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957587)

<a id="sym-957729"></a>

## FStaticMeshAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 24 · prototype

```
FName FStaticMeshAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957588)

<a id="sym-957730"></a>

## FStaticMeshAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 25 · prototype

```
void FStaticMeshAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957589)

<a id="sym-957731"></a>

## FStaticMeshAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 26 · prototype

```
void FStaticMeshAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957590)

<a id="sym-957732"></a>

## FStaticMeshAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 27 · prototype

```
int32 FStaticMeshAdapter::AddMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957591)

<a id="sym-957733"></a>

## FStaticMeshAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 28 · prototype

```
int32 FStaticMeshAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

[Разбор связанной реализации](symbols-0958.md#sym-957592)

<a id="sym-957734"></a>

## FStaticMeshAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 29 · prototype

```
void FStaticMeshAdapter::UpdateUVChannelData()
```

[Разбор связанной реализации](symbols-0958.md#sym-957593)

<a id="sym-957735"></a>

## FStaticMeshAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 30 · prototype

```
bool FStaticMeshAdapter::IsAsset() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957594)

<a id="sym-957736"></a>

## FStaticMeshAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 31 · prototype

```
int32 FStaticMeshAdapter::LightmapUVIndex() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957595)

<a id="sym-957737"></a>

## FStaticMeshAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Public/StaticMeshAdapter.h, строка 32 · prototype

```
FBoxSphereBounds FStaticMeshAdapter::GetBounds() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957596)

<a id="sym-957738"></a>

## FStaticMeshComponentAdapter::FStaticMeshComponentAdapter

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 16 · prototype

```
UE_API FStaticMeshComponentAdapter::FStaticMeshComponentAdapter(UStaticMeshComponent * InStaticMeshComponent)
```

[Разбор связанной реализации](symbols-0958.md#sym-957597)

<a id="sym-957739"></a>

## FStaticMeshComponentAdapter::GetNumberOfLODs

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 19 · prototype

```
UE_API int32 FStaticMeshComponentAdapter::GetNumberOfLODs() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957598)

Комментарий исходника

```
Begin IMaterialBakingAdapter overrides
```

<a id="sym-957740"></a>

## FStaticMeshComponentAdapter::RetrieveRawMeshData

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 20 · prototype

```
UE_API void FStaticMeshComponentAdapter::RetrieveRawMeshData(int32 LODIndex,FMeshDescription & InOutRawMesh,bool bPropogateMeshData) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957599)

<a id="sym-957741"></a>

## FStaticMeshComponentAdapter::RetrieveMeshSections

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 21 · prototype

```
UE_API void FStaticMeshComponentAdapter::RetrieveMeshSections(int32 LODIndex,TArray<FSectionInfo> & InOutSectionInfo) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957600)

<a id="sym-957742"></a>

## FStaticMeshComponentAdapter::GetMaterialIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 22 · prototype

```
UE_API int32 FStaticMeshComponentAdapter::GetMaterialIndex(int32 LODIndex,int32 SectionIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957601)

<a id="sym-957743"></a>

## FStaticMeshComponentAdapter::ApplySettings

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 23 · prototype

```
UE_API void FStaticMeshComponentAdapter::ApplySettings(int32 LODIndex,FMeshData & InOutMeshData) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957602)

<a id="sym-957744"></a>

## FStaticMeshComponentAdapter::GetOuter

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 24 · prototype

```
UE_API UPackage * FStaticMeshComponentAdapter::GetOuter() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957603)

<a id="sym-957745"></a>

## FStaticMeshComponentAdapter::GetBaseName

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 25 · prototype

```
UE_API FString FStaticMeshComponentAdapter::GetBaseName() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957604)

<a id="sym-957746"></a>

## FStaticMeshComponentAdapter::GetMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 26 · prototype

```
UE_API FName FStaticMeshComponentAdapter::GetMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957605)

<a id="sym-957747"></a>

## FStaticMeshComponentAdapter::GetImportedMaterialSlotName

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 27 · prototype

```
UE_API FName FStaticMeshComponentAdapter::GetImportedMaterialSlotName(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957606)

<a id="sym-957748"></a>

## FStaticMeshComponentAdapter::SetMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 28 · prototype

```
UE_API void FStaticMeshComponentAdapter::SetMaterial(int32 MaterialIndex,UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957607)

<a id="sym-957749"></a>

## FStaticMeshComponentAdapter::RemapMaterialIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 29 · prototype

```
UE_API void FStaticMeshComponentAdapter::RemapMaterialIndex(int32 LODIndex,int32 SectionIndex,int32 NewMaterialIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957608)

<a id="sym-957750"></a>

## FStaticMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 30 · prototype

```
UE_API int32 FStaticMeshComponentAdapter::AddMaterial(UMaterialInterface * Material)
```

[Разбор связанной реализации](symbols-0958.md#sym-957609)

<a id="sym-957751"></a>

## FStaticMeshComponentAdapter::AddMaterial

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 31 · prototype

```
UE_API int32 FStaticMeshComponentAdapter::AddMaterial(UMaterialInterface * Material,const FName & SlotName,const FName & ImportedSlotName)
```

[Разбор связанной реализации](symbols-0958.md#sym-957610)

<a id="sym-957752"></a>

## FStaticMeshComponentAdapter::UpdateUVChannelData

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 32 · prototype

```
UE_API void FStaticMeshComponentAdapter::UpdateUVChannelData()
```

[Разбор связанной реализации](symbols-0958.md#sym-957611)

<a id="sym-957753"></a>

## FStaticMeshComponentAdapter::IsAsset

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 33 · prototype

```
UE_API bool FStaticMeshComponentAdapter::IsAsset() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957612)

<a id="sym-957754"></a>

## FStaticMeshComponentAdapter::LightmapUVIndex

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 34 · prototype

```
UE_API int32 FStaticMeshComponentAdapter::LightmapUVIndex() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957613)

<a id="sym-957755"></a>

## FStaticMeshComponentAdapter::GetBounds

Source/Developer/MeshMergeUtilities/Public/StaticMeshComponentAdapter.h, строка 35 · prototype

```
UE_API FBoxSphereBounds FStaticMeshComponentAdapter::GetBounds() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957614)

<a id="sym-957756"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMeshReduction,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-957757"></a>

## IMPLEMENT_MODULE

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FMeshReductionManagerModule,MeshReductionInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-957758"></a>

## FMeshReductionManagerModule::FMeshReductionManagerModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 18 · function

```
FMeshReductionManagerModule::FMeshReductionManagerModule()
```

AST · строки 18–24

```
19 Инициализирует — : StaticMeshReduction(nullptr) , SkeletalMeshReduction(nullptr) , MeshMerging(nullptr) , DistributedMeshMerging(nullptr)
23 Пустое тело функции.
```

<a id="sym-957759"></a>

## FMeshReductionManagerModule::StartupModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 26 · function

```
void FMeshReductionManagerModule::StartupModule()
```

AST · строки 26–194

```
28 Вызывает checkf(StaticMeshReduction == nullptr, TEXT("Static Reduction instance should be null during startup"))
29 Вызывает checkf(SkeletalMeshReduction == nullptr, TEXT("Skeletal Reduction instance should be null during startup"))
30 Вызывает checkf(MeshMerging == nullptr, TEXT("Mesh Merging instance should be null during startup"))
33 Объявляет — UMeshSimplificationSettings* MeshSimplificationSettings_CDO = UMeshSimplificationSettings::StaticClass()->GetDefaultObject<UMeshSimplificationSettings>();
34 Объявляет — USkeletalMeshSimplificationSettings* SkeletalMeshSimplificationSettings_CDO = USkeletalMeshSimplificationSettings::StaticClass()->GetDefaultObject<USkeletalMeshSimplificationSettings>();
35 Объявляет — UProxyLODMeshSimplificationSettings* ProxyLODMeshSimplificationSettings_CDO = UProxyLODMeshSimplificationSettings::StaticClass()->GetDefaultObject<UProxyLODMeshSimplificationSettings>();
39 Объявляет — FString MeshReductionModuleName;
40 Если (GConfig->GetString(TEXT("/Script/Engine.MeshSimplificationSettings"), TEXT("r.MeshReductionModule"), MeshReductionModuleName, GEngineIni))
42   Вызывает MeshSimplificationSettings_CDO->SetMeshReductionModuleName(*MeshReductionModuleName)
44 Объявляет — FString SkeletalMeshReductionModuleName;
45 Если (GConfig->GetString(TEXT("/Script/Engine.SkeletalMeshSimplificationSettings"), TEXT("r.SkeletalMeshReductionModule"), SkeletalMeshReductionModuleName, GEngineIni))
47   Вызывает SkeletalMeshSimplificationSettings_CDO->SetSkeletalMeshReductionModuleName(*SkeletalMeshReductionModuleName)
49 Объявляет — FString HLODMeshReductionModuleName;
50 Если (GConfig->GetString(TEXT("/Script/Engine.ProxyLODMeshSimplificationSettings"), TEXT("r.ProxyLODMeshReductionModule"), HLODMeshReductionModuleName, GEngineIni))
52   Вызывает ProxyLODMeshSimplificationSettings_CDO->SetProxyLODMeshReductionModuleName(*HLODMeshReductionModuleName)
57 Объявляет — FName MeshReductionModuleName = MeshSimplificationSettings_CDO->MeshReductionModuleName;
58 Если (!FModuleManager::Get().ModuleExists(*MeshReductionModuleName.ToString()))
60   Вызывает UE_LOGF(LogMeshReduction, Display, "Mesh reduction module (r.MeshReductionModule) set to \"%ls\" which doesn't exist.", *MeshReductionModuleName.ToString())
63 Объявляет — FName SkeletalMeshReductionModuleName = SkeletalMeshSimplificationSettings_CDO->SkeletalMeshReductionModuleName;
64 Если (!FModuleManager::Get().ModuleExists(*SkeletalMeshReductionModuleName.ToString()))
66   Вызывает UE_LOGF(LogMeshReduction, Display, "Skeletal mesh reduction module (r.SkeletalMeshReductionModule) set to \"%ls\" which doesn't exist.", *SkeletalMeshReductionModuleName.ToString())
69 Объявляет — FName HLODMeshReductionModuleName = ProxyLODMeshSimplificationSettings_CDO->ProxyLODMeshReductionModuleName;
70 Если (!FModuleManager::Get().ModuleExists(*HLODMeshReductionModuleName.ToString()))
72   Вызывает UE_LOGF(LogMeshReduction, Display, "HLOD mesh reduction module (r.ProxyLODMeshReductionModule) set to \"%ls\" which doesn't exist.", *HLODMeshReductionModuleName.ToString())
76 Объявляет — TArray<FName> ModuleNames;
77 Вызывает FModuleManager::Get().FindModules(TEXT("*MeshReduction"), ModuleNames)
78 Перебор — for (FName ModuleName : ModuleNames)
80   Вызывает FModuleManager::Get().LoadModule(ModuleName)
83 Если (FModuleManager::Get().ModuleExists(TEXT("SimplygonSwarm")))
85   Вызывает FModuleManager::Get().LoadModule("SimplygonSwarm")
88 Объявляет — TArray<IMeshReductionModule*> MeshReductionModules = IModularFeatures::Get().GetModularFeatureImplementations<IMeshReductionModule>(IMeshReductionModule::GetModularFeatureName());
91 Объявляет — FName StaticMeshModuleName;
92 Объявляет — FName SkeletalMeshModuleName;
93 Объявляет — FName MeshMergingModuleName;
94 Объявляет — FName DistributedMeshMergingModuleName;
96 Перебор — for (IMeshReductionModule* Module : MeshReductionModules)
99   Объявляет — const FName ModuleName(Module->GetName());
100   Объявляет — const bool bIsRequestedMeshReductionModule = ModuleName == MeshReductionModuleName;
101   Объявляет — const bool bIsRequestedSkeletalMeshReductionModule = ModuleName == SkeletalMeshReductionModuleName;
102   Объявляет — const bool bIsRequestedProxyLODReductionModule = ModuleName == HLODMeshReductionModuleName;
106   Объявляет — IMeshReduction* StaticMeshReductionInterface = Module->GetStaticMeshReductionInterface();
107   Если (StaticMeshReductionInterface)
109     Если ( bIsRequestedMeshReductionModule || StaticMeshReduction == nullptr )
111       Записывает в StaticMeshReduction значение StaticMeshReductionInterface
112       Записывает в StaticMeshModuleName значение ModuleName
117   Объявляет — IMeshReduction* SkeletalMeshReductionInterface = Module->GetSkeletalMeshReductionInterface();
118   Если (SkeletalMeshReductionInterface)
120     Если ( bIsRequestedSkeletalMeshReductionModule || SkeletalMeshReduction == nullptr )
122       Записывает в SkeletalMeshReduction значение SkeletalMeshReductionInterface
123       Записывает в SkeletalMeshModuleName значение ModuleName
128   Объявляет — IMeshMerging* MeshMergingInterface = Module->GetMeshMergingInterface();
129   Если (MeshMergingInterface)
131     Если ( bIsRequestedProxyLODReductionModule || MeshMerging == nullptr )
133       Записывает в MeshMerging значение MeshMergingInterface
134       Записывает в MeshMergingModuleName значение ModuleName
139   Объявляет — IMeshMerging* DistributedMeshMergingInterface = Module->GetDistributedMeshMergingInterface();
140   Если (DistributedMeshMergingInterface)
142     Если ( bIsRequestedMeshReductionModule || DistributedMeshMerging == nullptr )
144       Записывает в DistributedMeshMerging значение DistributedMeshMergingInterface
145       Записывает в DistributedMeshMergingModuleName значение ModuleName
150 Вызывает MeshSimplificationSettings_CDO->SetMeshReductionModuleName(StaticMeshModuleName)
151 Вызывает SkeletalMeshSimplificationSettings_CDO->SetSkeletalMeshReductionModuleName(SkeletalMeshModuleName)
152 Вызывает ProxyLODMeshSimplificationSettings_CDO->SetProxyLODMeshReductionModuleName(MeshMergingModuleName)
154 Если (!StaticMeshReduction)
156   Вызывает UE_LOGF(LogMeshReduction, Display, "No automatic static mesh reduction module available")
158 Иначе
160   Вызывает UE_LOGF(LogMeshReduction, Display, "Using %ls for automatic static mesh reduction", *StaticMeshModuleName.ToString())
163 Если (!SkeletalMeshReduction)
165   Вызывает UE_LOGF(LogMeshReduction, Display, "No automatic skeletal mesh reduction module available")
167 Иначе
169   Вызывает UE_LOGF(LogMeshReduction, Display, "Using %ls for automatic skeletal mesh reduction", *SkeletalMeshReductionModuleName.ToString())
172 Если (!MeshMerging)
174   Вызывает UE_LOGF(LogMeshReduction, Display, "No automatic mesh merging module available")
176 Иначе
178   Вызывает UE_LOGF(LogMeshReduction, Display, "Using %ls for automatic mesh merging", *MeshMergingModuleName.ToString())
182 Если (!DistributedMeshMerging)
184   Вызывает UE_LOGF(LogMeshReduction, Display, "No distributed automatic mesh merging module available")
186 Иначе
188   Вызывает UE_LOGF(LogMeshReduction, Display, "Using %ls for distributed automatic mesh merging", *DistributedMeshMergingModuleName.ToString())
191 Записывает в bConfigurationCompleted значение true
192 Вызывает ConfigurationCompletedDelegate.Broadcast()
193 Вызывает ConfigurationCompletedDelegate.Clear()
```

<a id="sym-957760"></a>

## FMeshReductionManagerModule::ShutdownModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 196 · function

```
void FMeshReductionManagerModule::ShutdownModule()
```

AST · строки 196–200

```
198 Записывает в StaticMeshReduction значение SkeletalMeshReduction = nullptr
199 Записывает в MeshMerging значение DistributedMeshMerging = nullptr
```

<a id="sym-957761"></a>

## FMeshReductionManagerModule::GetStaticMeshReductionInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 202 · function

```
IMeshReduction * FMeshReductionManagerModule::GetStaticMeshReductionInterface() const
```

AST · строки 202–205

```
204 Возвращает StaticMeshReduction
```

<a id="sym-957762"></a>

## FMeshReductionManagerModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 207 · function

```
IMeshReduction * FMeshReductionManagerModule::GetSkeletalMeshReductionInterface() const
```

AST · строки 207–210

```
209 Возвращает SkeletalMeshReduction
```

<a id="sym-957763"></a>

## FMeshReductionManagerModule::GetMeshMergingInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 212 · function

```
IMeshMerging * FMeshReductionManagerModule::GetMeshMergingInterface() const
```

AST · строки 212–215

```
214 Возвращает MeshMerging
```

<a id="sym-957764"></a>

## FMeshReductionManagerModule::GetDistributedMeshMergingInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 217 · function

```
IMeshMerging * FMeshReductionManagerModule::GetDistributedMeshMergingInterface() const
```

AST · строки 217–220

```
219 Возвращает DistributedMeshMerging
```

<a id="sym-957765"></a>

## FMeshReductionManagerModule::OnModuleConfigurationCompleted

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.cpp, строка 222 · function

```
void FMeshReductionManagerModule::OnModuleConfigurationCompleted(FSimpleDelegate Delegate)
```

AST · строки 222–233

```
225 Если (bConfigurationCompleted)
227   Вызывает Delegate.ExecuteIfBound()
229 Иначе
231   Вызывает ConfigurationCompletedDelegate.Add(Delegate)
```

<a id="sym-957766"></a>

## FMeshReductionManagerModule::FMeshReductionManagerModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 13 · prototype

```
FMeshReductionManagerModule::FMeshReductionManagerModule()
```

[Разбор связанной реализации](symbols-0958.md#sym-957758)

<a id="sym-957767"></a>

## FMeshReductionManagerModule::StartupModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 15 · prototype

```
void FMeshReductionManagerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0958.md#sym-957759)

<a id="sym-957768"></a>

## FMeshReductionManagerModule::ShutdownModule

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 16 · prototype

```
void FMeshReductionManagerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0958.md#sym-957760)

<a id="sym-957769"></a>

## FMeshReductionManagerModule::GetStaticMeshReductionInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 19 · prototype

```
IMeshReduction * FMeshReductionManagerModule::GetStaticMeshReductionInterface() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957761)

Комментарий исходника

```
Returns the mesh reduction plugin if available.
```

<a id="sym-957770"></a>

## FMeshReductionManagerModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 22 · prototype

```
IMeshReduction * FMeshReductionManagerModule::GetSkeletalMeshReductionInterface() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957762)

Комментарий исходника

```
Returns the mesh reduction plugin if available.
```

<a id="sym-957771"></a>

## FMeshReductionManagerModule::GetMeshMergingInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 25 · prototype

```
IMeshMerging * FMeshReductionManagerModule::GetMeshMergingInterface() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957763)

Комментарий исходника

```
Returns the mesh merging plugin if available.
```

<a id="sym-957772"></a>

## FMeshReductionManagerModule::GetDistributedMeshMergingInterface

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 27 · prototype

```
IMeshMerging * FMeshReductionManagerModule::GetDistributedMeshMergingInterface() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957764)

<a id="sym-957773"></a>

## FMeshReductionManagerModule::OnModuleConfigurationCompleted

Source/Developer/MeshReductionInterface/Private/MeshReductionManagerModule.h, строка 29 · prototype

```
void FMeshReductionManagerModule::OnModuleConfigurationCompleted(FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0958.md#sym-957765)

<a id="sym-957774"></a>

## IMeshReduction::~IMeshReduction

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 19 · prototype

```
IMeshReduction::~IMeshReduction()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957775"></a>

## IMeshReduction::ReduceMeshDescription

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 28 · prototype

```
void IMeshReduction::ReduceMeshDescription(FMeshDescription & OutReducedMesh,float & OutMaxDeviation,const FMeshDescription & InMesh,const FOverlappingCorners & InOverlappingCorners,const struct FMeshReductionSettings & ReductionSettings)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957776"></a>

## IMeshReduction::ReduceSkeletalMesh

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 40 · prototype

```
bool IMeshReduction::ReduceSkeletalMesh(class USkeletalMesh * SkeletalMesh,int32 LODIndex,const class ITargetPlatform * TargetPlatform)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957777"></a>

## IMeshReduction::GetVersionString

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 48 · prototype

```
const FString & IMeshReduction::GetVersionString() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957778"></a>

## IMeshReduction::IsSupported

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 53 · prototype

```
bool IMeshReduction::IsSupported() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957779"></a>

## IMeshReduction::IsReductionActive

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 58 · prototype

```
bool IMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957780"></a>

## IMeshReduction::IsReductionActive

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 59 · prototype

```
bool IMeshReduction::IsReductionActive(const struct FMeshReductionSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957781"></a>

## IMeshReduction::IsReductionActive

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 61 · prototype

```
bool IMeshReduction::IsReductionActive(const struct FSkeletalMeshOptimizationSettings & ReductionSettings) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957782"></a>

## IMeshReduction::IsReductionActive

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 62 · prototype

```
bool IMeshReduction::IsReductionActive(const struct FSkeletalMeshOptimizationSettings & ReductionSettings,uint32 NumVertices,uint32 NumTriangles) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957783"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 65 · prototype

```
DECLARE_DELEGATE_ThreeParams(FProxyCompleteDelegate,struct FMeshDescription &,struct FFlattenMaterial &,const FGuid)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (FProxyCompleteDelegate,struct FMeshDescription &,struct FFlattenMaterial &,const FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-957784"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 66 · prototype

```
DECLARE_DELEGATE_TwoParams(FProxyFailedDelegate,const FGuid,const FString &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FProxyFailedDelegate,const FGuid,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-957785"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 67 · prototype

```
DECLARE_DELEGATE_TwoParams(FCreateProxyDelegate,const FGuid,TArray<UObject * > &)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FCreateProxyDelegate,const FGuid,TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-957786"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 90 · prototype

```
DECLARE_DELEGATE_OneParam(FBakeMaterialsDelegate,TArray<FFlattenMaterial> &)
```

Явное объявление · строки 90–90

```
Объявляет одноадресный делегат. Аргументы объявления — (FBakeMaterialsDelegate,TArray<FFlattenMaterial> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-957787"></a>

## IMeshMerging::~IMeshMerging

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 97 · prototype

```
IMeshMerging::~IMeshMerging()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957788"></a>

## IMeshMerging::ProxyLOD

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 99 · function

```
void IMeshMerging::ProxyLOD(const TArray<struct FMeshMergeData> & InData,const struct FMeshProxySettings & InProxySettings,const TArray<struct FFlattenMaterial> & InputMaterials,const FGuid InJobGUID)
```

AST · строки 99–102

```
102 Пустое тело функции.
```

<a id="sym-957789"></a>

## IMeshMerging::ProxyLOD

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 104 · function

```
void IMeshMerging::ProxyLOD(const TArray<struct FInstancedMeshMergeData> & InData,const struct FMeshProxySettings & InProxySettings,const TArray<struct FFlattenMaterial> & InputMaterials,const FGuid InJobGUID)
```

AST · строки 104–107

```
107 Пустое тело функции.
```

<a id="sym-957790"></a>

## IMeshMerging::AggregateLOD

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 109 · function

```
void IMeshMerging::AggregateLOD()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-957791"></a>

## IMeshMerging::GetName

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 111 · prototype

```
FString IMeshMerging::GetName()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957792"></a>

## IMeshMerging::bSupportsParallelMaterialBake

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 116 · function

```
bool IMeshMerging::bSupportsParallelMaterialBake()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-957793"></a>

## IMeshReductionModule::GetStaticMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 132 · prototype

```
class:IMeshReduction * IMeshReductionModule::GetStaticMeshReductionInterface()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957794"></a>

## IMeshReductionModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 137 · prototype

```
class:IMeshReduction * IMeshReductionModule::GetSkeletalMeshReductionInterface()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957795"></a>

## IMeshReductionModule::GetMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 142 · prototype

```
class:IMeshMerging * IMeshReductionModule::GetMeshMergingInterface()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957796"></a>

## IMeshReductionModule::GetDistributedMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 147 · prototype

```
class:IMeshMerging * IMeshReductionModule::GetDistributedMeshMergingInterface()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957797"></a>

## IMeshReductionModule::GetName

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 149 · prototype

```
FString IMeshReductionModule::GetName()
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957798"></a>

## IMeshReductionModule::GetModularFeatureName

Source/Developer/MeshReductionInterface/Public/IMeshReductionInterfaces.h, строка 152 · function

```
const FName IMeshReductionModule::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "MeshReduction". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("MeshReduction")
```

<a id="sym-957799"></a>

## IMeshReductionManagerModule::GetStaticMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionManagerModule.h, строка 15 · prototype

```
IMeshReduction * IMeshReductionManagerModule::GetStaticMeshReductionInterface() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957800"></a>

## IMeshReductionManagerModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionManagerModule.h, строка 18 · prototype

```
IMeshReduction * IMeshReductionManagerModule::GetSkeletalMeshReductionInterface() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957801"></a>

## IMeshReductionManagerModule::GetMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionManagerModule.h, строка 21 · prototype

```
IMeshMerging * IMeshReductionManagerModule::GetMeshMergingInterface() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957802"></a>

## IMeshReductionManagerModule::GetDistributedMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/IMeshReductionManagerModule.h, строка 24 · prototype

```
IMeshMerging * IMeshReductionManagerModule::GetDistributedMeshMergingInterface() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957803"></a>

## IMeshReductionManagerModule::OnModuleConfigurationCompleted

Source/Developer/MeshReductionInterface/Public/IMeshReductionManagerModule.h, строка 27 · prototype

```
void IMeshReductionManagerModule::OnModuleConfigurationCompleted(FSimpleDelegate Delegate)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-957804"></a>

## FMeshReductionModule::FMeshReductionModule

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 13 · prototype

```
FMeshReductionModule::FMeshReductionModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-957805"></a>

## FMeshReductionModule::StartupModule

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 15 · prototype

```
void FMeshReductionModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-957806"></a>

## FMeshReductionModule::ShutdownModule

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 16 · prototype

```
void FMeshReductionModule::ShutdownModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-957807"></a>

## FMeshReductionModule::GetStaticMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 19 · prototype

```
IMeshReduction * FMeshReductionModule::GetStaticMeshReductionInterface()
```

Комментарий исходника

```
Returns the mesh reduction plugin if available.
```

<a id="sym-957808"></a>

## FMeshReductionModule::GetSkeletalMeshReductionInterface

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 22 · prototype

```
IMeshReduction * FMeshReductionModule::GetSkeletalMeshReductionInterface()
```

Комментарий исходника

```
Returns the mesh reduction plugin if available.
```

<a id="sym-957809"></a>

## FMeshReductionModule::GetMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 25 · prototype

```
IMeshMerging * FMeshReductionModule::GetMeshMergingInterface()
```

Комментарий исходника

```
Returns the mesh merging plugin if available.
```

<a id="sym-957810"></a>

## FMeshReductionModule::GetDistributedMeshMergingInterface

Source/Developer/MeshReductionInterface/Public/MeshReductionModule.h, строка 27 · prototype

```
IMeshMerging * FMeshReductionModule::GetDistributedMeshMergingInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-957811"></a>

## FMeshSimplifier::FMeshSimplifier

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 6 · function

```
FMeshSimplifier::FMeshSimplifier(float * InVerts,uint32 InNumVerts,uint32 * InIndexes,uint32 InNumIndexes,int32 * InMaterialIndexes,uint32 InNumAttributes)
```

AST · строки 6–57

```
7 Инициализирует — : NumVerts( InNumVerts ) , NumIndexes( InNumIndexes ) , NumAttributes( InNumAttributes ) , NumTris( NumIndexes / 3 ) , RemainingNumVerts( NumVerts ) , RemainingNumTris( NumTris ) , Verts( InVerts ) , Indexes( InIndexes ) , MaterialIndexes( InMaterialIndexes ) , VertHash( 1 << FMath::Min( 16u, FMath::FloorLog2( NumVerts ) ) ) , CornerHash( 1 << FMath::Min( 16u, FMath::FloorLog2( NumIndexes ) ) ) , TriRemoved( false, NumTris )
20 Цикл — for( uint32 VertIndex = 0; VertIndex < NumVerts; VertIndex++ )
22   Вызывает VertHash.Add( HashPosition( GetPosition( VertIndex ) ), VertIndex )
25 Вызывает VertRefCount.AddZeroed( NumVerts )
26 Вызывает CornerFlags.AddZeroed( NumIndexes )
28 Вызывает EdgeQuadrics.AddUninitialized( NumIndexes )
29 Вызывает EdgeQuadricsValid.Init( false, NumIndexes )
32 Объявляет — uint32 NumEdges = FMath::Min3( NumIndexes, 3 * NumVerts - 6, NumTris + NumVerts );
33 Вызывает Pairs.Reserve( NumEdges )
34 Вызывает PairHash0.Clear( 1 << FMath::Min( 16u, FMath::FloorLog2( NumEdges ) ), NumEdges )
35 Вызывает PairHash1.Clear( 1 << FMath::Min( 16u, FMath::FloorLog2( NumEdges ) ), NumEdges )
37 Цикл — for( uint32 Corner = 0; Corner < NumIndexes; Corner++ )
39   Объявляет — uint32 VertIndex = Indexes[ Corner ];
41   Операция — VertRefCount[ VertIndex ]++
43   Объявляет — const FVector3f& Position = GetPosition( VertIndex );
44   Вызывает CornerHash.Add( HashPosition( Position ), Corner )
46   Объявляет — uint32 OtherCorner = Cycle3( Corner );
48   Объявляет — FPair Pair;
49   Записывает в Pair.Position0 значение Position
50   Записывает в Pair.Position1 значение GetPosition( Indexes[ Cycle3( Corner ) ] )
52   Если ( AddUniquePair( Pair, Pairs.Num() ) )
54     Вызывает Pairs.Add( Pair )
```

<a id="sym-957812"></a>

## FMeshSimplifier::LockPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 59 · function

```
void FMeshSimplifier::LockPosition(const FVector3f & Position)
```

AST · строки 59–66

```
61 Вызывает ForAllCorners( Position, [ this ]( uint32 Corner ) { CornerFlags[ Corner ] |= LockedVertMask; } )
```

<a id="sym-957813"></a>

## FMeshSimplifier::LockPosition::__anon514a029f0102

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 63 · function

```
FMeshSimplifier::LockPosition::__anon514a029f0102( uint32 Corner )
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [ this ]
64 Обновляет CornerFlags[ Corner ] операцией |= с LockedVertMask
```

<a id="sym-957814"></a>

## FMeshSimplifier::AddUniquePair

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 68 · function

```
bool FMeshSimplifier::AddUniquePair(FPair & Pair,uint32 PairIndex)
```

AST · строки 68–98

```
70 Объявляет — uint32 Hash0 = HashPosition( Pair.Position0 );
71 Объявляет — uint32 Hash1 = HashPosition( Pair.Position1 );
73 Если ( Hash0 > Hash1 )
75   Вызывает Swap( Hash0, Hash1 )
76   Вызывает Swap( Pair.Position0, Pair.Position1 )
79 Объявляет — uint32 OtherPairIndex;
80 Цикл — for( OtherPairIndex = PairHash0.First( Hash0 ); PairHash0.IsValid( OtherPairIndex ); OtherPairIndex = PairHash0.Next( OtherPairIndex ) )
82   Вызывает check( PairIndex != OtherPairIndex )
84   Объявляет — FPair& OtherPair = Pairs[ OtherPairIndex ];
86   Если ( Pair.Position0 == OtherPair.Position0 && Pair.Position1 == OtherPair.Position1 )
90     Возвращает false
94 Вызывает PairHash0.Add( Hash0, PairIndex )
95 Вызывает PairHash1.Add( Hash1, PairIndex )
97 Возвращает true
```

<a id="sym-957815"></a>

## FMeshSimplifier::CalcTriQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 100 · function

```
void FMeshSimplifier::CalcTriQuadric(uint32 TriIndex)
```

AST · строки 100–115

```
102 Объявляет — uint32 i0 = Indexes[ TriIndex * 3 + 0 ];
103 Объявляет — uint32 i1 = Indexes[ TriIndex * 3 + 1 ];
104 Объявляет — uint32 i2 = Indexes[ TriIndex * 3 + 2 ];
106 Операция — new( &GetTriQuadric( TriIndex ) ) FQuadricAttr( GetPosition( i0 ), GetPosition( i1 ), GetPosition( i2 ), GetAttributes( i0 ), GetAttributes( i1 ), GetAttributes( i2 ), AttributeWeights, NumAttributes )
```

<a id="sym-957816"></a>

## FMeshSimplifier::CalcEdgeQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 117 · function

```
void FMeshSimplifier::CalcEdgeQuadric(uint32 EdgeIndex)
```

AST · строки 117–181

```
119 Объявляет — uint32 TriIndex = EdgeIndex / 3;
120 Если ( TriRemoved[ TriIndex ] )
122   Записывает в EdgeQuadricsValid[ EdgeIndex ] значение false
123   Завершает вызов без значения
126 Объявляет — int32 MaterialIndex = MaterialIndexes[ TriIndex ];
128 Объявляет — uint32 VertIndex0 = Indexes[ EdgeIndex ];
129 Объявляет — uint32 VertIndex1 = Indexes[ Cycle3( EdgeIndex ) ];
131 Объявляет — const FVector3f& Position0 = GetPosition( VertIndex0 );
132 Объявляет — const FVector3f& Position1 = GetPosition( VertIndex1 );
144 Объявляет — uint32 Hash = HashPosition( Position1 );
145 Объявляет — uint32 Corner;
146 Цикл — for( Corner = CornerHash.First( Hash ); CornerHash.IsValid( Corner ); Corner = CornerHash.Next( Corner ) )
148   Объявляет — uint32 OtherVertIndex0 = Indexes[ Corner ];
149   Объявляет — uint32 OtherVertIndex1 = Indexes[ Cycle3( Corner ) ];
151   Если ( VertIndex0 == OtherVertIndex1 && VertIndex1 == OtherVertIndex0 && MaterialIndex == MaterialIndexes[ Corner / 3 ] )
157     Записывает в EdgeQuadricsValid[ EdgeIndex ] значение false
158     Завершает вызов без значения
163 Объявляет — float Weight = EdgeWeight;
164 Цикл — for( Corner = CornerHash.First( Hash ); CornerHash.IsValid( Corner ); Corner = CornerHash.Next( Corner ) )
166   Объявляет — uint32 OtherVertIndex0 = Indexes[ Corner ];
167   Объявляет — uint32 OtherVertIndex1 = Indexes[ Cycle3( Corner ) ];
169   Если ( Position0 == GetPosition( OtherVertIndex1 ) && Position1 == GetPosition( OtherVertIndex0 ) )
173     Обновляет Weight операцией *= с 0.5f
174     Выходит из ближайшего цикла или switch — break;
179 Записывает в EdgeQuadrics[ EdgeIndex ] значение FEdgeQuadric( GetPosition( VertIndex0 ), GetPosition( VertIndex1 ), Weight )
180 Записывает в EdgeQuadricsValid[ EdgeIndex ] значение true
```

<a id="sym-957817"></a>

## FMeshSimplifier::EvaluateMerge

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 183 · function

```
float FMeshSimplifier::EvaluateMerge(const FVector3f & Position0,const FVector3f & Position1,bool bMoveVerts)
```

AST с фрагментами · строки 183–701

```
186 Если ( Position0 == Position1 )
187   Возвращает 0.0f
189 Вызывает WedgeDisjointSet.Reset()
192 Объявляет — TArray< uint32, TInlineAllocator<16> > AdjTris;
194 Операция — struct FWedgeVert { uint32 VertIndex; uint32 AdjTriIndex; }
199 Объявляет — TArray< FWedgeVert, TInlineAllocator<16> > WedgeVerts[2];
201 Объявляет — int32 VertDegree = 0;
203 Объявляет — auto GatherAdjTris = [ this, &AdjTris, &WedgeVerts, &VertDegree ]( const FVector3f& Position, uint32 Index, uint32& FlagsUnion ) { ForAllCorners( Position, [ this, &AdjTris, &WedgeVerts, &VertDegree, Index, &FlagsUnion ]( uint32 Corner ) { VertDegree++; { uint8& RESTRICT CornerFlag = CornerFlags[ Corner ]; FlagsUnion |= CornerFlag; CornerFlag |= 1 << Index; } uint32 TriIndex = Corner / 3; uint32 AdjTriIndex; bool bNewTri = true; uint8& RESTRICT FirstCornerFlag = CornerFlags[ TriIndex * 3 ]; if( ( FirstCornerFlag & AdjTriMask ) == 0 ) { FirstCornerFlag |= AdjTriMask; AdjTriIndex = AdjTris.Add( TriIndex ); WedgeDisjointSet.AddDefaulted(); } else { // Should only happen 2 times per collapse on average AdjTriIndex = AdjTris.Find( TriIndex ); bNewTri = false; } uint32 VertIndex = Indexes[ Corner ]; uint32 OtherAdjTriIndex = ~0u; for( FWedgeVert& WedgeVert : WedgeVerts[ Index ] ) { if( VertIndex == WedgeVert.VertIndex ) { OtherAdjTriIndex = WedgeVert.AdjTriIndex; break; } } if( OtherAdjTriIndex == ~0u ) { WedgeVerts[ Index ].Add( { VertIndex, AdjTriIndex } ); } else { if( bNewTri ) WedgeDisjointSet.UnionSequential( AdjTriIndex, OtherAdjTriIndex ); else WedgeDisjointSet.Union( AdjTriIndex, OtherAdjTriIndex ); } } ); };
258 Объявляет — uint32 FlagsUnion0 = 0;
259 Объявляет — uint32 FlagsUnion1 = 0;
261 Вызывает GatherAdjTris( Position0, 0, FlagsUnion0 )
262 Вызывает GatherAdjTris( Position1, 1, FlagsUnion1 )
264 Если ( VertDegree == 0 )
266   Возвращает 0.0f
270 Если ( VertDegree == RemainingNumTris * 2 )
273   Вызывает check( AdjTris.Num() > 0 )
274   Перебор — for( uint32 TriIndex : AdjTris )
276     Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
278       Обновляет CornerFlags[ TriIndex * 3 + CornerIndex ] операцией &= с ~( MergeMask | AdjTriMask )
281   Возвращает 0.0f
284 Объявляет — bool bLocked0 = FlagsUnion0 & LockedVertMask;
285 Объявляет — bool bLocked1 = FlagsUnion1 & LockedVertMask;
287 Объявляет — float Penalty = 0.0f;
289 Если ( VertDegree > DegreeLimit )
290   Обновляет Penalty операцией += с DegreePenalty * ( VertDegree - DegreeLimit )
292 Объявляет — TArray< uint32, TInlineAllocator<8> > WedgeIDs;
293 Объявляет — TArray< uint8, TInlineAllocator<1024> > WedgeQuadrics;
295 Объявляет — const SIZE_T QuadricSize = sizeof( FQuadricAttr ) + NumAttributes * 4 * sizeof( QScalar );
297 Объявляет — auto GetWedgeQuadric = [ &WedgeQuadrics, QuadricSize ]( int32 WedgeIndex ) -> FQuadricAttr& { return *reinterpret_cast< FQuadricAttr* >( &WedgeQuadrics[ WedgeIndex * QuadricSize ] ); };
303 Цикл — for( uint32 AdjTriIndex = 0, Num = AdjTris.Num(); AdjTriIndex < Num; AdjTriIndex++ )
305   Объявляет — uint32 TriIndex = AdjTris[ AdjTriIndex ];
307   Операция — FQuadricAttr& RESTRICT TriQuadric = GetTriQuadric( TriIndex )
309   Объявляет — uint32 WedgeID = WedgeDisjointSet.Find( AdjTriIndex );
310   Объявляет — int32 WedgeIndex = WedgeIDs.Find( WedgeID );
311   Если ( WedgeIndex != INDEX_NONE )
313     Операция — FQuadricAttr& RESTRICT WedgeQuadric = GetWedgeQuadric( WedgeIndex )
315     Ветка препроцессора — #if SIMP_REBASE
316       Объявляет — uint32 VertIndex0 = Indexes[ TriIndex * 3 ];
317       Вызывает WedgeQuadric.Add( TriQuadric, GetPosition( VertIndex0 ) - Position0, GetAttributes( VertIndex0 ), AttributeWeights, NumAttributes )
318       Ветка препроцессора — #else
319         Вызывает WedgeQuadric.Add( TriQuadric, NumAttributes )
322   Иначе
324     Записывает в WedgeIndex значение WedgeIDs.Add( WedgeID )
325     Вызывает WedgeQuadrics.AddUninitialized( QuadricSize )
327     Операция — FQuadricAttr& RESTRICT WedgeQuadric = GetWedgeQuadric( WedgeIndex )
329     Вызывает FMemory::Memcpy( &WedgeQuadric, &TriQuadric, QuadricSize )
330     Ветка препроцессора — #if SIMP_REBASE
331       Объявляет — uint32 VertIndex0 = Indexes[ TriIndex * 3 ];
332       Вызывает WedgeQuadric.Rebase( GetPosition( VertIndex0 ) - Position0, GetAttributes( VertIndex0 ), AttributeWeights, NumAttributes )
337 Объявляет — FQuadricAttrOptimizer QuadricOptimizer;
338 Цикл — for( int32 WedgeIndex = 0, Num = WedgeIDs.Num(); WedgeIndex < Num; WedgeIndex++ )
340   Вызывает QuadricOptimizer.AddQuadric( GetWedgeQuadric( WedgeIndex ), NumAttributes )
343 Объявляет — FVector3f BoundsMin = { MAX_flt, MAX_flt, MAX_flt };
344 Объявляет — FVector3f BoundsMax = { -MAX_flt, -MAX_flt, -MAX_flt };
346 Объявляет — FQuadric EdgeQuadric;
347 Вызывает EdgeQuadric.Zero()
349 Перебор — for( uint32 TriIndex : AdjTris )
351   Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
353     Объявляет — uint32 Corner = TriIndex * 3 + CornerIndex;
355     Объявляет — const FVector3f& Position = GetPosition( Indexes[ Corner ] );
357     Записывает в BoundsMin значение FVector3f::Min( BoundsMin, Position )
358     Записывает в BoundsMax значение FVector3f::Max( BoundsMax, Position )
360     Если ( EdgeQuadricsValid[ Corner ] )
363       Объявляет — uint32 EdgeFlags;
364       Записывает в EdgeFlags значение CornerFlags[ Corner ]
365       Обновляет EdgeFlags операцией |= с CornerFlags[ TriIndex * 3 + ( ( 1 << CornerIndex ) & 3 ) ]
366       Если ( EdgeFlags & MergeMask )
368         Ветка препроцессора — #if SIMP_REBASE
369           Вызывает EdgeQuadric.Add( EdgeQuadrics[ Corner ], GetPosition( Indexes[ Corner ] ) - Position0 )
370           Ветка препроцессора — #else
371             Объявляет — uint32 VertIndex0 = Indexes[ Corner ];
372             Объявляет — uint32 VertIndex1 = Indexes[ Cycle3( Corner ) ];
374             Вызывает EdgeQuadric.Add( EdgeQuadrics[ Corner ], GetPosition( Indexes[ Corner ] ) - QuadricOrigin )
381 Вызывает QuadricOptimizer.AddQuadric( EdgeQuadric )
383 Объявляет — auto IsValidPosition = [ this, &AdjTris, &BoundsMin, &BoundsMax ]( const FVector3f& Position ) -> bool { // Limit position to be near the neighborhood bounds if( ComputeSquaredDistanceFromBoxToPoint( BoundsMin, BoundsMax, Position ) > ( BoundsMax - BoundsMin ).SizeSquared() * 4.0f ) return false; for( uint32 TriIndex : AdjTris ) { if( TriWillInvert( TriIndex, Position ) ) return false; } return true; };
399 Объявляет — FVector3f NewPosition;
401 Если ( bLocked0 && bLocked1 )
402   Обновляет Penalty операцией += с LockPenalty
405 Если ( bLocked0 && !bLocked1 )
407   Записывает в NewPosition значение Position0
409   Если ( !IsValidPosition( NewPosition ) )
410     Обновляет Penalty операцией += с InversionPenalty
412 Иначе
412   Если ( bLocked1 && !bLocked0 )
414     Записывает в NewPosition значение Position1
416     Если ( !IsValidPosition( NewPosition ) )
417       Обновляет Penalty операцией += с InversionPenalty
419   Иначе
421     Объявляет — bool bIsValid = QuadricOptimizer.OptimizeVolume( NewPosition );
422     Ветка препроцессора — #if SIMP_REBASE
423       Обновляет NewPosition операцией += с Position0
425     Если ( bIsValid )
426       Записывает в bIsValid значение IsValidPosition( NewPosition )
428     Если ( !bIsValid )
430       Записывает в bIsValid значение QuadricOptimizer.Optimize( NewPosition )
431       Ветка препроцессора — #if SIMP_REBASE
432         Обновляет NewPosition операцией += с Position0
434       Если ( bIsValid )
435         Записывает в bIsValid значение IsValidPosition( NewPosition )
438     Если ( !bIsValid )
441       Ветка препроцессора — #if SIMP_REBASE
442         Записывает в bIsValid значение QuadricOptimizer.OptimizeLinear( FVector3f::ZeroVector, Position1 - Position0, NewPosition )
443         Обновляет NewPosition операцией += с Position0
444         Ветка препроцессора — #else
445           Записывает в bIsValid значение QuadricOptimizer.OptimizeLinear( Position0, Position1, NewPosition )
447       Если ( bIsValid )
448         Записывает в bIsValid значение IsValidPosition( NewPosition )
451     Если ( !bIsValid )
454       Записывает в NewPosition значение ( Position0 + Position1 ) * 0.5f
456       Если ( !IsValidPosition( NewPosition ) )
457         Обновляет Penalty операцией += с InversionPenalty
462 Объявляет — int32 NumWedges = WedgeIDs.Num();
463 Вызывает WedgeAttributes.Reset()
464 Вызывает WedgeAttributes.AddUninitialized( NumWedges * NumAttributes )
466 Ветка препроцессора — #if SIMP_REBASE
467   Объявляет — FVector3f NewPositionRebase = NewPosition - Position0;
468   Ветка препроцессора — #else
469     Объявляет — FVector3f& NewPositionRebase = NewPosition;
472 Объявляет — float Error = 0.0f;
473 Объявляет — float EdgeError = EdgeQuadric.Evaluate( NewPositionRebase );
474 Объявляет — float SurfaceArea = 0.0f;
476 Если ( bLocked0 != bLocked1 || bZeroWeights )
478   Объявляет — const float DistSqr0 = FVector3f::DistSquared( NewPosition, Position0 );
479   Объявляет — const float DistSqr1 = FVector3f::DistSquared( NewPosition, Position1 );
483   Объявляет — uint32 Farthest = DistSqr0 > DistSqr1 ? 0 : 1;
485   Цикл — for( uint32 j = 0; j < 2; j++ )
487     Перебор — for( FWedgeVert& WedgeVert : WedgeVerts[ ( Farthest + j ) & 1 ] )
489       Объявляет — int32 WedgeIndex = WedgeIDs.Find( WedgeDisjointSet[ WedgeVert.AdjTriIndex ] );
491       Объявляет — float* RESTRICT NewAttributes = &WedgeAttributes[ WedgeIndex * NumAttributes ];
492       Объявляет — float* RESTRICT OldAttributes = GetAttributes( WedgeVert.VertIndex );
494       Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
495         Записывает в NewAttributes[i] значение OldAttributes[i]
500 Цикл — for( int32 WedgeIndex = 0; WedgeIndex < NumWedges; WedgeIndex++ )
502   Объявляет — float* RESTRICT NewAttributes = &WedgeAttributes[ WedgeIndex * NumAttributes ];
504   Операция — FQuadricAttr& RESTRICT WedgeQuadric = GetWedgeQuadric( WedgeIndex )
505   Если ( WedgeQuadric.a > 1e-8 )
507     Объявляет — float WedgeError;
508     Если ( bLocked0 != bLocked1 )
510       Записывает в WedgeError значение WedgeQuadric.Evaluate( NewPositionRebase, NewAttributes, AttributeWeights, NumAttributes )
512     Иначе
515       Записывает в WedgeError значение WedgeQuadric.CalcAttributesAndEvaluate( NewPositionRebase, NewAttributes, AttributeWeights, NumAttributes )
518       Если ( CorrectAttributes != nullptr )
519         Вызывает CorrectAttributes( NewAttributes )
522     Если ( bLimitErrorToSurfaceArea )
523       Записывает в WedgeError значение FMath::Min( WedgeError, WedgeQuadric.a )
525     Обновляет Error операцией += с WedgeError
527   Иначе
529     Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
531       Записывает в NewAttributes[i] значение 0.0f
535   Обновляет SurfaceArea операцией += с WedgeQuadric.a
538 Обновляет Error операцией += с EdgeError
540 Объявляет — bool bIsDisjoint = AdjTris.Num() == 1 || ( AdjTris.Num() == 2 && VertDegree == 4 );
542 Если ( bLimitErrorToSurfaceArea )
545   Записывает в Error значение FMath::Min( Error, SurfaceArea )
548   Если ( bIsDisjoint )
549     Записывает в Error значение SurfaceArea
553 Если ( MaxEdgeLengthFactor > 0.0f )
555   Перебор — for( uint32 TriIndex : AdjTris )
557     Объявляет — uint32 IndexMoved = CornerIndexMoved( TriIndex );
559     Если ( IndexMoved < 3 )
561       Объявляет — uint32 Corner = TriIndex * 3 + IndexMoved;
563       Объявляет — const FVector3f& p1 = GetPosition( Indexes[ Cycle3( Corner ) ] );
564       Объявляет — const FVector3f& p2 = GetPosition( Indexes[ Cycle3( Corner, 2 ) ] );
566       Записывает в Error значение FMath::Max( Error, ( NewPosition - p1 ).SizeSquared() / ( MaxEdgeLengthFactor * MaxEdgeLengthFactor ) )
567       Записывает в Error значение FMath::Max( Error, ( NewPosition - p2 ).SizeSquared() / ( MaxEdgeLengthFactor * MaxEdgeLengthFactor ) )
572 Если ( bMoveVerts )
574   Вызывает BeginMovePosition( Position0 )
575   Вызывает BeginMovePosition( Position1 )
577   Цикл — for( uint32 AdjTriIndex = 0, Num = AdjTris.Num(); AdjTriIndex < Num; AdjTriIndex++ )
579     Объявляет — int32 WedgeIndex = WedgeIDs.Find( WedgeDisjointSet[ AdjTriIndex ] );
581     Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
583       Объявляет — uint32 Corner = AdjTris[ AdjTriIndex ] * 3 + CornerIndex;
584       Объявляет — uint32 VertIndex = Indexes[ Corner ];
586       Объявляет — FVector3f& OldPosition = GetPosition( VertIndex );
587       Если ( OldPosition == Position0 || OldPosition == Position1 )
590         Записывает в OldPosition значение NewPosition
593         Если ( GetWedgeQuadric( WedgeIndex ).a > 1e-8 )
595           Объявляет — float* RESTRICT NewAttributes = &WedgeAttributes[ WedgeIndex * NumAttributes ];
596           Объявляет — float* RESTRICT OldAttributes = GetAttributes( VertIndex );
598           Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
600             Записывает в OldAttributes[i] значение NewAttributes[i]
605         Если ( bLocked0 || bLocked1 )
606           Обновляет CornerFlags[ Corner ] операцией |= с LockedVertMask
611   Перебор — for( uint32 PairIndex : MovedPairs )
613     Объявляет — FPair& Pair = Pairs[ PairIndex ];
615     Вызывает checkSlow( Pair.Position0 != Position0 || Pair.Position1 != Position1 )
617     Если ( Pair.Position0 == Position0 || Pair.Position0 == Position1 )
620       Записывает в Pair.Position0 значение NewPosition
623     Если ( Pair.Position1 == Position0 || Pair.Position1 == Position1 )
626       Записывает в Pair.Position1 значение NewPosition
630   Вызывает EndMovePositions()
632   Объявляет — TArray< uint32, TInlineAllocator<16> > AdjVerts;
633   Перебор — for( uint32 TriIndex : AdjTris )
635     Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
637       Вызывает AdjVerts.AddUnique( Indexes[ TriIndex * 3 + CornerIndex ] )
643   Перебор — for( uint32 VertIndex : AdjVerts )
645     Объявляет — const FVector3f& Position = GetPosition( VertIndex );
647     Вызывает ForAllPairs( Position, [ this ]( uint32 PairIndex ) { // IsPresent used to mark Pairs we have already added to the list. if( PairHeap.IsPresent( PairIndex ) ) { PairHeap.Remove( PairIndex ); ReevaluatePairs.Add( PairIndex ); } } )
659   Перебор — for( uint32 TriIndex : AdjTris )
661     Объявляет — int32 MaterialIndex = MaterialIndexes[ TriIndex ] & 0xffffff;
662     Если ( !PerMaterialDeltas.IsValidIndex( MaterialIndex ) )
663       Вызывает PerMaterialDeltas.SetNumZeroed( MaterialIndex + 1 )
665     Объявляет — auto& Delta = PerMaterialDeltas[ MaterialIndex ];
667     Обновляет Delta.SurfaceArea операцией -= с GetTriQuadric( TriIndex ).a
668     Операция — Delta.NumTris--
669     Обновляет Delta.NumDisjoint операцией -= с bIsDisjoint ? 1 : 0
671     Вызывает FixUpTri( TriIndex )
673     Если ( !TriRemoved[ TriIndex ] )
675       Обновляет Delta.SurfaceArea операцией += с GetTriQuadric( TriIndex ).a
676       Операция — Delta.NumTris++
680 Иначе
682   Обновляет Error операцией += с Penalty
685 Перебор — for( uint32 TriIndex : AdjTris )
687   Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
689     Объявляет — uint32 Corner = TriIndex * 3 + CornerIndex;
692     Если ( bMoveVerts )
693       Вызывает CalcEdgeQuadric( Corner )
696     Обновляет CornerFlags[ Corner ] операцией &= с ~( MergeMask | AdjTriMask )
700 Возвращает Error
```

<a id="sym-957818"></a>

## FMeshSimplifier::EvaluateMerge::__anon514a029f0202

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 204 · function

```
FMeshSimplifier::EvaluateMerge::__anon514a029f0202( const FVector3f& Position, uint32 Index, uint32& FlagsUnion )
```

Лямбда AST с фрагментами · строки 204–256

```
203 Захват лямбды — [ this, &AdjTris, &WedgeVerts, &VertDegree ]
205 Вызывает ForAllCorners( Position, [ this, &AdjTris, &WedgeVerts, &VertDegree, Index, &FlagsUnion ]( uint32 Corner ) { VertDegree++; { uint8& RESTRICT CornerFlag = CornerFlags[ Corner ]; FlagsUnion |= CornerFlag; CornerFlag |= 1 << Index; } uint32 TriIndex = Corner / 3; uint32 AdjTriIndex; bool bNewTri = true; uint8& RESTRICT FirstCornerFlag = CornerFlags[ TriIndex * 3 ]; if( ( FirstCornerFlag & AdjTriMask ) == 0 ) { FirstCornerFlag |= AdjTriMask; AdjTriIndex = AdjTris.Add( TriIndex ); WedgeDisjointSet.AddDefaulted(); } else { // Should only happen 2 times per collapse on average AdjTriIndex = AdjTris.Find( TriIndex ); bNewTri = false; } uint32 VertIndex = Indexes[ Corner ]; uint32 OtherAdjTriIndex = ~0u; for( FWedgeVert& WedgeVert : WedgeVerts[ Index ] ) { if( VertIndex == WedgeVert.VertIndex ) { OtherAdjTriIndex = WedgeVert.AdjTriIndex; break; } } if( OtherAdjTriIndex == ~0u ) { WedgeVerts[ Index ].Add( { VertIndex, AdjTriIndex } ); } else { if( bNewTri ) WedgeDisjointSet.UnionSequential( AdjTriIndex, OtherAdjTriIndex ); else WedgeDisjointSet.Union( AdjTriIndex, OtherAdjTriIndex ); } } )
```

<a id="sym-957819"></a>

## FMeshSimplifier::EvaluateMerge::__anon514a029f0202::__anon514a029f0302

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 207 · function

```
FMeshSimplifier::EvaluateMerge::__anon514a029f0202::__anon514a029f0302( uint32 Corner )
```

Лямбда AST с фрагментами · строки 207–255

```
206 Захват лямбды — [ this, &AdjTris, &WedgeVerts, &VertDegree, Index, &FlagsUnion ]
208 Операция — VertDegree++
211 Операция — uint8& RESTRICT CornerFlag = CornerFlags[ Corner ]
212 Обновляет FlagsUnion операцией |= с CornerFlag
213 Обновляет CornerFlag операцией |= с 1 << Index
216 Объявляет — uint32 TriIndex = Corner / 3;
217 Объявляет — uint32 AdjTriIndex;
218 Объявляет — bool bNewTri = true;
220 Операция — uint8& RESTRICT FirstCornerFlag = CornerFlags[ TriIndex * 3 ]
221 Если ( ( FirstCornerFlag & AdjTriMask ) == 0 )
223   Обновляет FirstCornerFlag операцией |= с AdjTriMask
224   Записывает в AdjTriIndex значение AdjTris.Add( TriIndex )
225   Вызывает WedgeDisjointSet.AddDefaulted()
227 Иначе
230   Записывает в AdjTriIndex значение AdjTris.Find( TriIndex )
231   Записывает в bNewTri значение false
234 Объявляет — uint32 VertIndex = Indexes[ Corner ];
235 Объявляет — uint32 OtherAdjTriIndex = ~0u;
236 Перебор — for( FWedgeVert& WedgeVert : WedgeVerts[ Index ] )
238   Если ( VertIndex == WedgeVert.VertIndex )
240     Записывает в OtherAdjTriIndex значение WedgeVert.AdjTriIndex
241     Выходит из ближайшего цикла или switch — break;
244 Если ( OtherAdjTriIndex == ~0u )
246   Вызывает WedgeVerts[ Index ].Add( { VertIndex, AdjTriIndex } )
248 Иначе
250   Если ( bNewTri )
251     Вызывает WedgeDisjointSet.UnionSequential( AdjTriIndex, OtherAdjTriIndex )
252   Иначе
253     Вызывает WedgeDisjointSet.Union( AdjTriIndex, OtherAdjTriIndex )
```

<a id="sym-957820"></a>

## FMeshSimplifier::EvaluateMerge::__anon514a029f0402

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 299 · function

```
FQuadricAttr & FMeshSimplifier::EvaluateMerge::__anon514a029f0402( int32 WedgeIndex )
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [ &WedgeQuadrics, QuadricSize ]
300 Возвращает *reinterpret_cast< FQuadricAttr* >( &WedgeQuadrics[ WedgeIndex * QuadricSize ] )
```

<a id="sym-957821"></a>

## FMeshSimplifier::EvaluateMerge::__anon514a029f0502

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 385 · function

```
bool FMeshSimplifier::EvaluateMerge::__anon514a029f0502( const FVector3f& Position )
```

Лямбда AST · строки 385–397

```
384 Захват лямбды — [ this, &AdjTris, &BoundsMin, &BoundsMax ]
387 Если ( ComputeSquaredDistanceFromBoxToPoint( BoundsMin, BoundsMax, Position ) > ( BoundsMax - BoundsMin ).SizeSquared() * 4.0f )
388   Возвращает false
390 Перебор — for( uint32 TriIndex : AdjTris )
392   Если ( TriWillInvert( TriIndex, Position ) )
393     Возвращает false
396 Возвращает true
```

<a id="sym-957822"></a>

## FMeshSimplifier::EvaluateMerge::__anon514a029f0602

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 649 · function

```
FMeshSimplifier::EvaluateMerge::__anon514a029f0602( uint32 PairIndex )
```

Лямбда AST · строки 649–656

```
648 Захват лямбды — [ this ]
651 Если ( PairHeap.IsPresent( PairIndex ) )
653   Вызывает PairHeap.Remove( PairIndex )
654   Вызывает ReevaluatePairs.Add( PairIndex )
```

<a id="sym-957823"></a>

## FMeshSimplifier::BeginMovePosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 703 · function

```
void FMeshSimplifier::BeginMovePosition(const FVector3f & Position)
```

AST · строки 703–731

```
705 Объявляет — uint32 Hash = HashPosition( Position );
707 Вызывает ForAllVerts( Position, [ this, Hash ]( uint32 VertIndex ) { // Safe to remove while iterating. VertHash.Remove( Hash, VertIndex ); MovedVerts.Add( VertIndex ); } )
715 Вызывает ForAllCorners( Position, [ this, Hash ]( uint32 Corner ) { // Safe to remove while iterating. CornerHash.Remove( Hash, Corner ); MovedCorners.Add( Corner ); } )
723 Вызывает ForAllPairs( Position, [ this ]( uint32 PairIndex ) { // Safe to remove while iterating. PairHash0.Remove( HashPosition( Pairs[ PairIndex ].Position0 ), PairIndex ); PairHash1.Remove( HashPosition( Pairs[ PairIndex ].Position1 ), PairIndex ); MovedPairs.Add( PairIndex ); } )
```

<a id="sym-957824"></a>

## FMeshSimplifier::BeginMovePosition::__anon514a029f0702

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 709 · function

```
FMeshSimplifier::BeginMovePosition::__anon514a029f0702( uint32 VertIndex )
```

Лямбда AST · строки 709–713

```
708 Захват лямбды — [ this, Hash ]
711 Вызывает VertHash.Remove( Hash, VertIndex )
712 Вызывает MovedVerts.Add( VertIndex )
```

<a id="sym-957825"></a>

## FMeshSimplifier::BeginMovePosition::__anon514a029f0802

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 717 · function

```
FMeshSimplifier::BeginMovePosition::__anon514a029f0802( uint32 Corner )
```

Лямбда AST · строки 717–721

```
716 Захват лямбды — [ this, Hash ]
719 Вызывает CornerHash.Remove( Hash, Corner )
720 Вызывает MovedCorners.Add( Corner )
```

<a id="sym-957826"></a>

## FMeshSimplifier::BeginMovePosition::__anon514a029f0902

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 725 · function

```
FMeshSimplifier::BeginMovePosition::__anon514a029f0902( uint32 PairIndex )
```

Лямбда AST · строки 725–730

```
724 Захват лямбды — [ this ]
727 Вызывает PairHash0.Remove( HashPosition( Pairs[ PairIndex ].Position0 ), PairIndex )
728 Вызывает PairHash1.Remove( HashPosition( Pairs[ PairIndex ].Position1 ), PairIndex )
729 Вызывает MovedPairs.Add( PairIndex )
```

<a id="sym-957827"></a>

## FMeshSimplifier::EndMovePositions

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 733 · function

```
void FMeshSimplifier::EndMovePositions()
```

AST · строки 733–759

```
735 Перебор — for( uint32 VertIndex : MovedVerts )
737   Вызывает VertHash.Add( HashPosition( GetPosition( VertIndex ) ), VertIndex )
740 Перебор — for( uint32 Corner : MovedCorners )
742   Вызывает CornerHash.Add( HashPosition( GetPosition( Indexes[ Corner ] ) ), Corner )
745 Перебор — for( uint32 PairIndex : MovedPairs )
747   Объявляет — FPair& Pair = Pairs[ PairIndex ];
749   Если ( Pair.Position0 == Pair.Position1 || !AddUniquePair( Pair, PairIndex ) )
752     Вызывает PairHeap.Remove( PairIndex )
756 Вызывает MovedVerts.Reset()
757 Вызывает MovedCorners.Reset()
758 Вызывает MovedPairs.Reset()
```

<a id="sym-957828"></a>

## FMeshSimplifier::CornerIndexMoved

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 761 · function

```
uint32 FMeshSimplifier::CornerIndexMoved(uint32 TriIndex) const
```

AST · строки 761–777

```
763 Объявляет — uint32 IndexMoved = 3;
764 Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
766   Объявляет — uint32 Corner = TriIndex * 3 + CornerIndex;
768   Если ( CornerFlags[ Corner ] & MergeMask )
770     Если ( IndexMoved == 3 )
771       Записывает в IndexMoved значение CornerIndex
772     Иначе
773       Записывает в IndexMoved значение 4
776 Возвращает IndexMoved
```

<a id="sym-957829"></a>

## FMeshSimplifier::TriWillInvert

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 779 · function

```
bool FMeshSimplifier::TriWillInvert(uint32 TriIndex,const FVector3f & NewPosition) const
```

AST · строки 779–810

```
781 Объявляет — uint32 IndexMoved = CornerIndexMoved( TriIndex );
783 Если ( IndexMoved < 3 )
785   Объявляет — uint32 Corner = TriIndex * 3 + IndexMoved;
787   Объявляет — const FVector3f& p0 = GetPosition( Indexes[ Corner ] );
788   Объявляет — const FVector3f& p1 = GetPosition( Indexes[ Cycle3( Corner ) ] );
789   Объявляет — const FVector3f& p2 = GetPosition( Indexes[ Cycle3( Corner, 2 ) ] );
791   Объявляет — const FVector3f d21 = p2 - p1;
792   Объявляет — const FVector3f d01 = p0 - p1;
793   Объявляет — const FVector3f dp1 = NewPosition - p1;
795   Ветка препроцессора — #if 1
796     Объявляет — FVector3f n0 = d01 ^ d21;
797     Объявляет — FVector3f n1 = dp1 ^ d21;
799     Возвращает (n0 | n1) < 0.0f
800     Ветка препроцессора — #else
801       Объявляет — FVector3f n = d21 ^ d01 ^ d21;
804       Объявляет — float InversionThreshold = 0.0f;
805       Возвращает (dp1 | n) < InversionThreshold * (d01 | n)
809 Возвращает false
```

<a id="sym-957830"></a>

## FMeshSimplifier::RemoveTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 812 · function

```
void FMeshSimplifier::RemoveTri(uint32 TriIndex)
```

AST · строки 812–831

```
814 Вызывает check( !TriRemoved[ TriIndex ] )
816 Записывает в TriRemoved[ TriIndex ] значение true
817 Операция — RemainingNumTris--
820 Цикл — for( uint32 k = 0; k < 3; k++ )
822   Объявляет — uint32 Corner = TriIndex * 3 + k;
823   Объявляет — uint32 VertIndex = Indexes[ Corner ];
824   Объявляет — uint32 Hash = HashPosition( GetPosition( VertIndex ) );
826   Вызывает CornerHash.Remove( Hash, Corner )
827   Записывает в EdgeQuadricsValid[ Corner ] значение false
829   Вызывает SetVertIndex( Corner, ~0u )
```

<a id="sym-957831"></a>

## FMeshSimplifier::FixUpTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 833 · function

```
void FMeshSimplifier::FixUpTri(uint32 TriIndex)
```

AST · строки 833–866

```
835 Вызывает check( !TriRemoved[ TriIndex ] )
837 Объявляет — const FVector3f& p0 = GetPosition( Indexes[ TriIndex * 3 + 0 ] );
838 Объявляет — const FVector3f& p1 = GetPosition( Indexes[ TriIndex * 3 + 1 ] );
839 Объявляет — const FVector3f& p2 = GetPosition( Indexes[ TriIndex * 3 + 2 ] );
841 Объявляет — bool bRemoveTri = CornerFlags[ TriIndex * 3 ] & RemoveTriMask;
843 Если ( !bRemoveTri )
846   Записывает в bRemoveTri значение p0 == p1 || p1 == p2 || p2 == p0
852 Если ( !bRemoveTri )
854   Цикл — for( uint32 k = 0; k < 3; k++ )
856     Вызывает RemoveDuplicateVerts( TriIndex * 3 + k )
859   Записывает в bRemoveTri значение IsDuplicateTri( TriIndex )
862 Если ( bRemoveTri )
863   Вызывает RemoveTri( TriIndex )
864 Иначе
865   Вызывает CalcTriQuadric( TriIndex )
```

<a id="sym-957832"></a>

## FMeshSimplifier::IsDuplicateTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 868 · function

```
bool FMeshSimplifier::IsDuplicateTri(uint32 TriIndex) const
```

AST · строки 868–887

```
870 Объявляет — uint32 i0 = Indexes[ TriIndex * 3 + 0 ];
871 Объявляет — uint32 i1 = Indexes[ TriIndex * 3 + 1 ];
872 Объявляет — uint32 i2 = Indexes[ TriIndex * 3 + 2 ];
874 Объявляет — uint32 Hash = HashPosition( GetPosition( i0 ) );
875 Цикл — for( uint32 Corner = CornerHash.First( Hash ); CornerHash.IsValid( Corner ); Corner = CornerHash.Next( Corner ) )
877   Если ( Corner != TriIndex * 3 && i0 == Indexes[ Corner ] && i1 == Indexes[ Cycle3( Corner ) ] && i2 == Indexes[ Cycle3( Corner, 2 ) ] )
882     Возвращает true
886 Возвращает false
```

<a id="sym-957833"></a>

## FMeshSimplifier::SetVertIndex

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 889 · function

```
void FMeshSimplifier::SetVertIndex(uint32 Corner,uint32 NewVertIndex)
```

AST · строки 889–910

```
891 Объявляет — uint32& VertIndex = Indexes[ Corner ];
892 Вызывает checkSlow( VertIndex != ~0u )
893 Вызывает checkSlow( VertRefCount[ VertIndex ] > 0 )
895 Если ( VertIndex == NewVertIndex )
896   Завершает вызов без значения
898 Объявляет — uint32 RefCount = --VertRefCount[ VertIndex ];
899 Если ( RefCount == 0 )
901   Вызывает VertHash.Remove( HashPosition( GetPosition( VertIndex ) ), VertIndex )
902   Операция — RemainingNumVerts--
905 Записывает в VertIndex значение NewVertIndex
906 Если ( VertIndex != ~0u )
908   Операция — VertRefCount[ VertIndex ]++
```

<a id="sym-957834"></a>

## FMeshSimplifier::RemoveDuplicateVerts

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 913 · function

```
void FMeshSimplifier::RemoveDuplicateVerts(uint32 Corner)
```

AST · строки 913–941

```
915 Объявляет — uint32& VertIndex = Indexes[ Corner ];
916 Объявляет — float* VertData = &Verts[ ( 3 + NumAttributes ) * VertIndex ];
918 Объявляет — uint32 Hash = HashPosition( GetPosition( VertIndex ) );
919 Цикл — for( uint32 OtherVertIndex = VertHash.First( Hash ); VertHash.IsValid( OtherVertIndex ); OtherVertIndex = VertHash.Next( OtherVertIndex ) )
921   Если ( VertIndex == OtherVertIndex )
922     Выходит из ближайшего цикла или switch — break;
924   Объявляет — const uint32 NumFloats = 3 + NumAttributes;
925   Объявляет — float* OtherVertData = &Verts[ NumFloats * OtherVertIndex ];
927   Объявляет — uint32 i;
928   Цикл — for( i = 0; i < NumFloats; i++ )
930     Если ( VertData[ i ] != OtherVertData[ i ] )
931       Выходит из ближайшего цикла или switch — break;
934   Если ( i == NumFloats )
937     Вызывает SetVertIndex( Corner, OtherVertIndex )
938     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-957835"></a>

## FMeshSimplifier::CaptureBackupTriangle

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 943 · function

```
void FMeshSimplifier::CaptureBackupTriangle(uint32 TriIndex,float Area)
```

AST · строки 943–963

```
945 Объявляет — const uint32 NumFloats = 3 + NumAttributes;
947 Если ( BackupVertData.Num() != static_cast< int32 >( 3 * NumFloats ) )
949   Вызывает BackupVertData.SetNumUninitialized( 3 * NumFloats )
952 Цикл — for( uint32 k = 0; k < 3; k++ )
954   Объявляет — const uint32 VertIndex = Indexes[ TriIndex * 3 + k ];
955   Объявляет — const float* SrcVertData = &Verts[ NumFloats * VertIndex ];
956   Объявляет — float* DstVertData = &BackupVertData[ NumFloats * k ];
957   Вызывает FMemory::Memcpy( DstVertData, SrcVertData, NumFloats * sizeof( float ) )
960 Записывает в BackupMaterialIndex значение MaterialIndexes[ TriIndex ]
961 Записывает в BackupArea значение Area
962 Записывает в bBackupValid значение true
```

<a id="sym-957836"></a>

## FMeshSimplifier::RestoreBackupTriangle

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 965 · function

```
void FMeshSimplifier::RestoreBackupTriangle(float & InOutMaxError)
```

AST · строки 965–994

```
967 Если ( !bBackupValid )
969   Завершает вызов без значения
972 Объявляет — const uint32 NumFloats = 3 + NumAttributes;
974 Цикл — for( uint32 k = 0; k < 3; k++ )
976   Объявляет — float* DstVertData = &Verts[ NumFloats * k ];
977   Объявляет — const float* SrcVertData = &BackupVertData[ NumFloats * k ];
978   Вызывает FMemory::Memcpy( DstVertData, SrcVertData, NumFloats * sizeof( float ) )
980   Записывает в VertRefCount[ k ] значение 1
981   Записывает в Indexes[ k ] значение k
984 Записывает в MaterialIndexes[ 0 ] значение BackupMaterialIndex
985 Записывает в TriRemoved[ 0 ] значение false
987 Записывает в RemainingNumVerts значение 3
988 Записывает в RemainingNumTris значение 1
990 Вызывает CalcTriQuadric( 0 )
992 Объявляет — const float LostArea = FMath::Max( 0.0f, TotalInputArea - BackupArea );
993 Записывает в InOutMaxError значение FMath::Max( InOutMaxError, LostArea )
```

<a id="sym-957837"></a>

## FMeshSimplifier::Simplify

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 996 · function

```
float FMeshSimplifier::Simplify(uint32 TargetNumVerts,uint32 TargetNumTris,float TargetError,uint32 LimitNumVerts,uint32 LimitNumTris,float LimitError)
```

AST · строки 996–1127

```
1000 Вызывает check( TargetNumVerts < NumVerts || TargetNumTris < NumTris || TargetError > 0.0f )
1001 Вызывает check( TargetNumVerts >= LimitNumVerts )
1002 Вызывает check( TargetNumTris >= LimitNumTris )
1003 Вызывает check( TargetError <= LimitError )
1005 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
1007   Если ( AttributeWeights[i] == 0.0f )
1009     Записывает в bZeroWeights значение true
1010     Выходит из ближайшего цикла или switch — break;
1014 Объявляет — const SIZE_T QuadricSize = sizeof( FQuadricAttr ) + NumAttributes * 4 * sizeof( QScalar );
1016 Вызывает TriQuadrics.AddUninitialized( NumTris * QuadricSize )
1017 Цикл — for( uint32 TriIndex = 0; TriIndex < NumTris; TriIndex++ )
1019   Вызывает FixUpTri( TriIndex )
1021   Если ( !TriRemoved[ TriIndex ] )
1023     Объявляет — const float Area = GetTriQuadric( TriIndex ).a;
1024     Обновляет TotalInputArea операцией += с Area
1025     Если ( !bBackupValid || Area > BackupArea )
1027       Вызывает CaptureBackupTriangle( TriIndex, Area )
1032 Цикл — for( uint32 i = 0; i < NumIndexes; i++ )
1034   Вызывает CalcEdgeQuadric(i)
1038 Вызывает PairHeap.Resize( Pairs.Num(), Pairs.Num() )
1040 Цикл — for( uint32 PairIndex = 0, Num = Pairs.Num(); PairIndex < Num; PairIndex++ )
1042   Объявляет — FPair& Pair = Pairs[ PairIndex ];
1044   Объявляет — float MergeError = EvaluateMerge( Pair.Position0, Pair.Position1, false );
1045   Вызывает PairHeap.Add( MergeError, PairIndex )
1048 Объявляет — float MaxError = 0.0f;
1050 Цикл с условием — while( PairHeap.Num() > 0 )
1052   Объявляет — uint32 PrevNumVerts = RemainingNumVerts;
1053   Объявляет — uint32 PrevNumTris = RemainingNumTris;
1055   Если ( PairHeap.GetKey( PairHeap.Top() ) > LimitError )
1056     Выходит из ближайшего цикла или switch — break;
1059   Объявляет — uint32 PairIndex = PairHeap.Top();
1060   Вызывает PairHeap.Pop()
1062   Объявляет — FPair& Pair = Pairs[ PairIndex ];
1064   Вызывает PairHash0.Remove( HashPosition( Pair.Position0 ), PairIndex )
1065   Вызывает PairHash1.Remove( HashPosition( Pair.Position1 ), PairIndex )
1067   Объявляет — float MergeError = EvaluateMerge( Pair.Position0, Pair.Position1, true );
1068   Записывает в MaxError значение FMath::Max( MaxError, MergeError )
1071   Если ( RemainingNumVerts <= TargetNumVerts && RemainingNumTris <= TargetNumTris && MaxError >= TargetError )
1075     Выходит из ближайшего цикла или switch — break;
1078   Если ( RemainingNumVerts <= LimitNumVerts || RemainingNumTris <= LimitNumTris || MaxError >= LimitError )
1082     Выходит из ближайшего цикла или switch — break;
1085   Перебор — for( uint32 PairIndex : ReevaluatePairs )
1087     Объявляет — FPair& Pair = Pairs[ PairIndex ];
1089     Объявляет — float MergeError = EvaluateMerge( Pair.Position0, Pair.Position1, false );
1090     Вызывает PairHeap.Add( MergeError, PairIndex )
1092   Вызывает ReevaluatePairs.Reset()
1097 Объявляет — uint32 TriIndex = 0;
1098 Цикл с условием — while(1)
1100   Если ( RemainingNumVerts <= TargetNumVerts && RemainingNumTris <= TargetNumTris && MaxError >= TargetError )
1104     Выходит из ближайшего цикла или switch — break;
1107   Если ( RemainingNumVerts <= LimitNumVerts || RemainingNumTris <= LimitNumTris || MaxError >= LimitError )
1111     Выходит из ближайшего цикла или switch — break;
1114   Цикл с условием — while( TriRemoved[ TriIndex ] )
1115     Операция — TriIndex++
1117   Вызывает RemoveTri( TriIndex )
1121 Если ( bBackupValid && ( RemainingNumTris == 0 || RemainingNumVerts < 3 ) )
1123   Вызывает RestoreBackupTriangle( MaxError )
1126 Возвращает MaxError
```

<a id="sym-957838"></a>

## FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1129 · function

```
void FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss(float ShrinkAmount)
```

AST · строки 1129–1253

```
1131 Объявляет — int32 ShrinkMaterialIndex = INDEX_NONE;
1132 Объявляет — float ShrinkSurfaceArea = 0.0f;
1133 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < PerMaterialDeltas.Num(); ++MaterialIndex)
1135   Если (PerMaterialDeltas[MaterialIndex].SurfaceArea < ShrinkSurfaceArea)
1137     Записывает в ShrinkMaterialIndex значение MaterialIndex
1138     Записывает в ShrinkSurfaceArea значение PerMaterialDeltas[MaterialIndex].SurfaceArea
1142 Если (ShrinkMaterialIndex == INDEX_NONE)
1143   Завершает вызов без значения
1145 Объявляет — constexpr uint32 NoCenterId = 0;
1146 Объявляет — constexpr uint32 CenterIdMask = 0x7fffffff;
1147 Объявляет — constexpr uint32 VertexLockedMask = 0x80000000;
1149 Объявляет — TArray<FVector4f> IslandCenters;
1150 Объявляет — TArray<uint32> VertToCenter;
1151 Объявляет — TArray<uint32> PendingTris;
1152 Объявляет — TBitArray<> TriVisited;
1154 Вызывает VertToCenter.SetNumZeroed(NumVerts)
1155 Вызывает TriVisited.Init(false, NumTris)
1157 Объявляет — auto ShouldVisitTri = [&](uint32 TriIndex) { return !TriVisited[TriIndex] && !TriRemoved[TriIndex] && (MaterialIndexes[TriIndex] & 0xffffff) == ShrinkMaterialIndex; };
1163 Цикл — for (uint32 TriIndex = 0; TriIndex < NumTris; ++TriIndex)
1165   Если (!ShouldVisitTri(TriIndex))
1167     Переходит к следующей итерации — continue;
1171   Объявляет — const uint32 CenterId = IslandCenters.AddZeroed() + 1;
1172   Объявляет — FVector4f& CurCenter = IslandCenters.Last();
1174   Вызывает PendingTris.Add(TriIndex)
1175   Записывает в TriVisited[TriIndex] значение true
1177   Цикл с условием — while (PendingTris.Num() > 0)
1179     Объявляет — const uint32 CurTriIndex = PendingTris.Pop(EAllowShrinking::No);
1181     Цикл — for (uint32 CornerIndex = 0; CornerIndex < 3; ++CornerIndex)
1183       Объявляет — const uint32 EdgeIndex = CurTriIndex * 3 + CornerIndex;
1185       Объявляет — const uint32 VertIndex0 = Indexes[EdgeIndex];
1186       Объявляет — const uint32 VertIndex1 = Indexes[Cycle3(EdgeIndex)];
1188       Объявляет — const FVector3f& Position0 = GetPosition(VertIndex0);
1189       Объявляет — const FVector3f& Position1 = GetPosition(VertIndex1);
1191       Объявляет — const uint32 Hash = HashPosition(Position1);
1193       Если (VertToCenter[VertIndex0] == NoCenterId)
1196         Записывает в VertToCenter[VertIndex0] значение CenterId
1197         Обновляет CurCenter операцией += с FVector4f(Position0, 1.f)
1199       Иначе
1199         Если ((VertToCenter[VertIndex0] & CenterIdMask) != CenterId)
1202           Записывает в VertToCenter[VertIndex0] значение MAX_uint32
1205       Если (CornerFlags[EdgeIndex] & LockedVertMask)
1207         Обновляет VertToCenter[VertIndex0] операцией |= с VertexLockedMask
1211       Цикл — for (uint32 Corner = CornerHash.First(Hash); CornerHash.IsValid(Corner); Corner = CornerHash.Next(Corner))
1213         Объявляет — const uint32 OtherVertIndex0 = Indexes[Corner];
1214         Объявляет — const uint32 OtherVertIndex1 = Indexes[Cycle3(Corner)];
1216         Если (Position0 == GetPosition(OtherVertIndex1) && Position1 == GetPosition(OtherVertIndex0))
1219           Объявляет — const uint32 OtherTriIndex = Corner / 3;
1221           Если (ShouldVisitTri(OtherTriIndex))
1223             Вызывает PendingTris.Add(OtherTriIndex)
1224             Записывает в TriVisited[OtherTriIndex] значение true
1233 Перебор — for (FVector4f& Center : IslandCenters)
1235   Обновляет Center.X операцией /= с Center.W
1236   Обновляет Center.Y операцией /= с Center.W
1237   Обновляет Center.Z операцией /= с Center.W
1241 Цикл — for (uint32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
1243   Объявляет — const uint32 CenterId = VertToCenter[VertIndex];
1245   Если (CenterId != NoCenterId && (CenterId & VertexLockedMask) == 0)
1247     Объявляет — FVector3f& Position = GetPosition(VertIndex);
1248     Объявляет — const FVector3f Center(IslandCenters[CenterId - 1]);
1250     Записывает в Position значение FMath::Lerp(Position, Center, ShrinkAmount)
```

<a id="sym-957839"></a>

## FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss::__anon514a029f0a02

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1158 · function

```
FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss::__anon514a029f0a02(uint32 TriIndex)
```

Лямбда AST · строки 1158–1160

```
1157 Захват лямбды — [&]
1159 Возвращает !TriVisited[TriIndex] && !TriRemoved[TriIndex] && (MaterialIndexes[TriIndex] & 0xffffff) == ShrinkMaterialIndex
```

<a id="sym-957840"></a>

## FMeshSimplifier::ShrinkVoxelTriangles

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1255 · function

```
void FMeshSimplifier::ShrinkVoxelTriangles(float ShrinkAmount,TBitArray<> & InVoxelTriangles)
```

AST · строки 1255–1283

```
1257 Цикл — for (TConstSetBitIterator<> BitIt( InVoxelTriangles ); BitIt; ++BitIt)
1259   Объявляет — const uint32 TriIndex = BitIt.GetIndex();
1261   Если (TriRemoved[ TriIndex ])
1263     Переходит к следующей итерации — continue;
1266   Объявляет — FVector3f Center = FVector3f::ZeroVector;
1268   Цикл — for (uint32 k = 0; k < 3; k++)
1270     Объявляет — const uint32 VertIndex = Indexes[ TriIndex * 3 + k ];
1271     Обновляет Center операцией += с GetPosition( VertIndex )
1274   Обновляет Center операцией /= с 3
1276   Цикл — for (uint32 k = 0; k < 3; k++)
1278     Объявляет — const uint32 VertIndex = Indexes[ TriIndex * 3 + k ];
1279     Объявляет — FVector3f& Position = GetPosition( VertIndex );
1280     Записывает в Position значение FMath::Lerp( Position, Center, ShrinkAmount )
```

<a id="sym-957841"></a>

## FMeshSimplifier::PreserveSurfaceArea

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1285 · function

```
void FMeshSimplifier::PreserveSurfaceArea()
```

AST · строки 1285–1418

```
1287 Объявляет — int32 DilateMaterialIndex = INDEX_NONE;
1288 Объявляет — float DilateSurfaceArea = 0.0f;
1289 Цикл — for( int32 MaterialIndex = 0; MaterialIndex < PerMaterialDeltas.Num(); MaterialIndex++ )
1291   Если ( PerMaterialDeltas[ MaterialIndex ].SurfaceArea < DilateSurfaceArea )
1293     Записывает в DilateMaterialIndex значение MaterialIndex
1294     Записывает в DilateSurfaceArea значение PerMaterialDeltas[ MaterialIndex ].SurfaceArea
1298 Если ( DilateMaterialIndex == INDEX_NONE )
1299   Завершает вызов без значения
1301 Объявляет — TArray< FVector4f > EdgeNormals;
1302 Вызывает EdgeNormals.AddZeroed( NumVerts )
1304 Объявляет — float Perimeter = 0.0f;
1305 Объявляет — float TotalArea = 0.0f;
1306 Объявляет — float ThisArea = 0.0f;
1308 Объявляет — uint32 NumEdges = 0;
1309 Объявляет — uint32 NumFaces = 0;
1311 Цикл — for( uint32 TriIndex = 0; TriIndex < NumTris; TriIndex++ )
1313   Если ( TriRemoved[ TriIndex ] )
1314     Переходит к следующей итерации — continue;
1316   Объявляет — float SurfaceArea = GetTriQuadric( TriIndex ).a;
1317   Обновляет TotalArea операцией += с SurfaceArea
1319   Если ( ( MaterialIndexes[ TriIndex ] & 0xffffff ) != DilateMaterialIndex )
1320     Переходит к следующей итерации — continue;
1322   Обновляет ThisArea операцией += с SurfaceArea
1323   Операция — NumFaces++
1325   Цикл — for( uint32 CornerIndex = 0; CornerIndex < 3; CornerIndex++ )
1327     Объявляет — uint32 EdgeIndex = TriIndex * 3 + CornerIndex;
1329     Если ( EdgeQuadricsValid[ EdgeIndex ] )
1331       Объявляет — uint32 VertIndex0 = Indexes[ EdgeIndex ];
1332       Объявляет — uint32 VertIndex1 = Indexes[ Cycle3( EdgeIndex ) ];
1334       Объявляет — const FVector3f& Position0 = GetPosition( VertIndex0 );
1335       Объявляет — const FVector3f& Position1 = GetPosition( VertIndex1 );
1346       Объявляет — uint32 Hash = HashPosition( Position1 );
1347       Объявляет — uint32 Corner;
1348       Цикл — for( Corner = CornerHash.First( Hash ); CornerHash.IsValid( Corner ); Corner = CornerHash.Next( Corner ) )
1350         Объявляет — uint32 OtherVertIndex0 = Indexes[ Corner ];
1351         Объявляет — uint32 OtherVertIndex1 = Indexes[ Cycle3( Corner ) ];
1353         Если ( Position0 == GetPosition( OtherVertIndex1 ) && Position1 == GetPosition( OtherVertIndex0 ) )
1357           Выходит из ближайшего цикла или switch — break;
1360       Если ( !CornerHash.IsValid( Corner ) )
1362         Операция — NumEdges++
1364         Объявляет — const FVector3f& p0 = GetPosition( Indexes[ TriIndex * 3 + 0 ] );
1365         Объявляет — const FVector3f& p1 = GetPosition( Indexes[ TriIndex * 3 + 1 ] );
1366         Объявляет — const FVector3f& p2 = GetPosition( Indexes[ TriIndex * 3 + 2 ] );
1368         Объявляет — FVector3f Edge = Position1 - Position0;
1369         Объявляет — FVector3f FaceNormal = ( p2 - p0 ) ^ ( p1 - p0 );
1370         Объявляет — FVector3f EdgeNormal = FaceNormal ^ Edge;
1371         Вызывает EdgeNormal.Normalize()
1373         Объявляет — float EdgeLength = Edge.Length();
1374         Обновляет Perimeter операцией += с EdgeLength
1375         Обновляет EdgeNormal операцией *= с EdgeLength
1377         Объявляет — auto AddEdgeNormal = [&]( uint32 VertIndex ) { EdgeNormals[ VertIndex ] += FVector4f( EdgeNormal, EdgeLength ); };
1382         Объявляет — bool bLocked0 = CornerFlags[ EdgeIndex ] & LockedVertMask;
1383         Объявляет — bool bLocked1 = CornerFlags[ Cycle3( EdgeIndex ) ] & LockedVertMask;
1385         Если ( !bLocked0 )
1385           Вызывает ForAllVerts( Position0, AddEdgeNormal )
1386         Если ( !bLocked1 )
1386           Вызывает ForAllVerts( Position1, AddEdgeNormal )
1393 Если ( -DilateSurfaceArea > 4.0f * ThisArea )
1394   Завершает вызов без значения
1397 Объявляет — float DilateDistance = -DilateSurfaceArea / Perimeter;
1399 Объявляет — FRandomStream Random( NumEdges );
1401 Цикл — for( uint32 VertIndex = 0; VertIndex < NumVerts; VertIndex++ )
1403   Объявляет — FVector3f EdgeNormal = EdgeNormals[ VertIndex ];
1404   Объявляет — float Weight = EdgeNormals[ VertIndex ].W;
1405   Если ( Weight > 1e-6f )
1409     Объявляет — float Scale = Random.GetFraction() * 0.5f + 0.75f;
1410     Обновляет EdgeNormal операцией /= с Weight
1411     Объявляет — float LengthSqr = EdgeNormal.SizeSquared();
1412     Если ( LengthSqr > 0.1f )
1414       Обновляет GetPosition( VertIndex ) операцией += с EdgeNormal * ( Scale * DilateDistance / LengthSqr )
```

<a id="sym-957842"></a>

## FMeshSimplifier::PreserveSurfaceArea::__anon514a029f0b02

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1378 · function

```
FMeshSimplifier::PreserveSurfaceArea::__anon514a029f0b02( uint32 VertIndex )
```

Лямбда AST · строки 1378–1380

```
1377 Захват лямбды — [&]
1379 Обновляет EdgeNormals[ VertIndex ] операцией += с FVector4f( EdgeNormal, EdgeLength )
```

<a id="sym-957843"></a>

## FMeshSimplifier::DumpOBJ

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1420 · function

```
void FMeshSimplifier::DumpOBJ(const char * Filename)
```

AST · строки 1420–1452

```
1422 Ветка препроцессора — #if PLATFORM_WINDOWS
1423   Объявляет — FILE* File = nullptr;
1424   Вызывает fopen_s(&File, Filename, "wb")
1425   Ветка препроцессора — #else
1426     Объявляет — FILE* File = fopen(Filename, "wb");
1429 Если ( File )
1431   Цикл — for( uint32 i = 0; PairHeap.Num() > 0; i++ )
1433     Объявляет — uint32 PairIndex = PairHeap.Top();
1435     Объявляет — float Error = PairHeap.GetKey( PairIndex );
1436     Вызывает PairHeap.Pop()
1438     Объявляет — const FPair& Pair = Pairs[ PairIndex ];
1440     Объявляет — const FVector3f& p0 = Pair.Position0;
1441     Объявляет — const FVector3f& p1 = Pair.Position1;
1443     Вызывает fprintf( File, "v %f %f %f\n", p0.X, p0.Y, p0.Z )
1444     Вызывает fprintf( File, "v %f %f %f\n", p1.X, p1.Y, p1.Z )
1447     Вызывает fprintf( File, "l %u %u # %u %f\n", i*2 + 1, i*2 + 2, i + 1, Error )
1450   Вызывает fclose( File )
```

<a id="sym-957844"></a>

## FMeshSimplifier::Compact

Source/Developer/MeshSimplifier/Private/MeshSimplify.cpp, строка 1454 · function

```
void FMeshSimplifier::Compact()
```

AST · строки 1454–1491

```
1456 Объявляет — uint32 OutputVertIndex = 0;
1457 Цикл — for( uint32 VertIndex = 0; VertIndex < NumVerts; VertIndex++ )
1459   Если ( VertRefCount[ VertIndex ] > 0 )
1461     Если ( VertIndex != OutputVertIndex )
1463       Объявляет — float* SrcData = &Verts[ ( 3 + NumAttributes ) * VertIndex ];
1464       Объявляет — float* DstData = &Verts[ ( 3 + NumAttributes ) * OutputVertIndex ];
1465       Вызывает FMemory::Memcpy( DstData, SrcData, ( 3 + NumAttributes ) * sizeof( float ) )
1469     Записывает в VertRefCount[ VertIndex ] значение OutputVertIndex++
1472 Вызывает check( OutputVertIndex == RemainingNumVerts )
1474 Объявляет — uint32 OutputTriIndex = 0;
1475 Цикл — for( uint32 TriIndex = 0; TriIndex < NumTris; TriIndex++ )
1477   Если ( !TriRemoved[ TriIndex ] )
1479     Цикл — for( uint32 k = 0; k < 3; k++ )
1482       Объявляет — uint32 VertIndex = Indexes[ TriIndex * 3 + k ];
1483       Объявляет — uint32 OutVertIndex = VertRefCount[ VertIndex ];
1484       Записывает в Indexes[ OutputTriIndex * 3 + k ] значение OutVertIndex
1487     Записывает в MaterialIndexes[ OutputTriIndex++ ] значение MaterialIndexes[ TriIndex ]
1490 Вызывает check( OutputTriIndex == RemainingNumTris )
```

<a id="sym-957845"></a>

## HashPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 15 · function

```
uint32 HashPosition(const FVector3f & Position)
```

AST · строки 15–30

```
17 Объявляет — union { float f; uint32 i; } x;
18 Объявляет — union { float f; uint32 i; } y;
19 Объявляет — union { float f; uint32 i; } z;
21 Записывает в x.f значение Position.X
22 Записывает в y.f значение Position.Y
23 Записывает в z.f значение Position.Z
25 Возвращает Murmur32( { Position.X == 0.0f ? 0u : x.i, Position.Y == 0.0f ? 0u : y.i, Position.Z == 0.0f ? 0u : z.i } )
```

<a id="sym-957846"></a>

## Cycle3

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 32 · function

```
uint32 Cycle3(uint32 Value)
```

AST · строки 32–37

```
34 Объявляет — uint32 ValueMod3 = Value % 3;
35 Объявляет — uint32 Value1Mod3 = ( 1 << ValueMod3 ) & 3;
36 Возвращает Value - ValueMod3 + Value1Mod3
```

<a id="sym-957847"></a>

## Cycle3

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 39 · function

```
uint32 Cycle3(uint32 Value,uint32 Offset)
```

AST · строки 39–42

```
41 Возвращает Value - Value % 3 + ( Value + Offset ) % 3
```

<a id="sym-957848"></a>

## FMeshSimplifier::FMeshSimplifier

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 48 · prototype

```
FMeshSimplifier::FMeshSimplifier(float * Verts,uint32 NumVerts,uint32 * Indexes,uint32 NumIndexes,int32 * MaterialIndexes,uint32 NumAttributes)
```

[Разбор связанной реализации](symbols-0958.md#sym-957811)

<a id="sym-957849"></a>

## FMeshSimplifier::~FMeshSimplifier

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 49 · prototype

```
FMeshSimplifier::~FMeshSimplifier()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957850"></a>

## FMeshSimplifier::SetAttributeWeights

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 51 · function

```
void FMeshSimplifier::SetAttributeWeights(const float * Weights)
```

Выполняет присваивание AttributeWeights из Weights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в AttributeWeights значение Weights
```

<a id="sym-957851"></a>

## FMeshSimplifier::SetEdgeWeight

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 52 · function

```
void FMeshSimplifier::SetEdgeWeight(float Weight)
```

Выполняет присваивание EdgeWeight из Weight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в EdgeWeight значение Weight
```

<a id="sym-957852"></a>

## FMeshSimplifier::SetMaxEdgeLengthFactor

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 53 · function

```
void FMeshSimplifier::SetMaxEdgeLengthFactor(float Factor)
```

Выполняет присваивание MaxEdgeLengthFactor из Factor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в MaxEdgeLengthFactor значение Factor
```

<a id="sym-957853"></a>

## FMeshSimplifier::SetCorrectAttributes

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 54 · function

```
void FMeshSimplifier::SetCorrectAttributes(void (* Function)(float *))
```

Выполняет присваивание CorrectAttributes из Function. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–54

```
54 Записывает в CorrectAttributes значение Function
```

<a id="sym-957854"></a>

## FMeshSimplifier::SetLimitErrorToSurfaceArea

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 55 · function

```
void FMeshSimplifier::SetLimitErrorToSurfaceArea(bool Value)
```

Выполняет присваивание bLimitErrorToSurfaceArea из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в bLimitErrorToSurfaceArea значение Value
```

<a id="sym-957855"></a>

## FMeshSimplifier::LockPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 57 · prototype

```
void FMeshSimplifier::LockPosition(const FVector3f & Position)
```

[Разбор связанной реализации](symbols-0958.md#sym-957812)

<a id="sym-957856"></a>

## FMeshSimplifier::Simplify

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 59 · prototype

```
float FMeshSimplifier::Simplify(uint32 TargetNumVerts,uint32 TargetNumTris,float TargetError,uint32 LimitNumVerts,uint32 LimitNumTris,float LimitError)
```

[Разбор связанной реализации](symbols-0958.md#sym-957837)

<a id="sym-957857"></a>

## FMeshSimplifier::PreserveSurfaceArea

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 62 · prototype

```
void FMeshSimplifier::PreserveSurfaceArea()
```

[Разбор связанной реализации](symbols-0958.md#sym-957841)

<a id="sym-957858"></a>

## FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 63 · prototype

```
void FMeshSimplifier::ShrinkTriGroupWithMostSurfaceAreaLoss(float ShrinkAmount)
```

[Разбор связанной реализации](symbols-0958.md#sym-957838)

<a id="sym-957859"></a>

## FMeshSimplifier::ShrinkVoxelTriangles

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 64 · prototype

```
void FMeshSimplifier::ShrinkVoxelTriangles(float ShrinkAmount,TBitArray<> & InVoxelTriangles)
```

[Разбор связанной реализации](symbols-0958.md#sym-957840)

<a id="sym-957860"></a>

## FMeshSimplifier::DumpOBJ

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 65 · prototype

```
void FMeshSimplifier::DumpOBJ(const char * Filename)
```

[Разбор связанной реализации](symbols-0958.md#sym-957843)

<a id="sym-957861"></a>

## FMeshSimplifier::Compact

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 66 · prototype

```
void FMeshSimplifier::Compact()
```

[Разбор связанной реализации](symbols-0958.md#sym-957844)

<a id="sym-957862"></a>

## FMeshSimplifier::GetRemainingNumVerts

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 68 · function

```
uint32 FMeshSimplifier::GetRemainingNumVerts() const
```

AST · строки 68–68

```
68 Возвращает RemainingNumVerts
```

<a id="sym-957863"></a>

## FMeshSimplifier::GetRemainingNumTris

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 69 · function

```
uint32 FMeshSimplifier::GetRemainingNumTris() const
```

AST · строки 69–69

```
69 Возвращает RemainingNumTris
```

<a id="sym-957864"></a>

## FMeshSimplifier::GetPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 148 · prototype

```
FVector3f & FMeshSimplifier::GetPosition(uint32 VertIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957886)

<a id="sym-957865"></a>

## FMeshSimplifier::GetPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 149 · prototype

```
const FVector3f & FMeshSimplifier::GetPosition(uint32 VertIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957887)

<a id="sym-957866"></a>

## FMeshSimplifier::GetAttributes

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 150 · prototype

```
float * FMeshSimplifier::GetAttributes(uint32 VertIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957888)

<a id="sym-957867"></a>

## FMeshSimplifier::GetTriQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 151 · prototype

```
FQuadricAttr & FMeshSimplifier::GetTriQuadric(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957889)

<a id="sym-957868"></a>

## FMeshSimplifier::ForAllVerts

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 154 · prototype

```
void FMeshSimplifier::ForAllVerts(const FVector3f & Position,FuncType && Function) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957890)

<a id="sym-957869"></a>

## FMeshSimplifier::ForAllCorners

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 157 · prototype

```
void FMeshSimplifier::ForAllCorners(const FVector3f & Position,FuncType && Function) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957891)

<a id="sym-957870"></a>

## FMeshSimplifier::ForAllPairs

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 160 · prototype

```
void FMeshSimplifier::ForAllPairs(const FVector3f & Position,FuncType && Function) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957892)

<a id="sym-957871"></a>

## FMeshSimplifier::AddUniquePair

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 162 · prototype

```
bool FMeshSimplifier::AddUniquePair(FPair & Pair,uint32 PairIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957814)

<a id="sym-957872"></a>

## FMeshSimplifier::CalcTriQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 164 · prototype

```
void FMeshSimplifier::CalcTriQuadric(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957815)

<a id="sym-957873"></a>

## FMeshSimplifier::CalcEdgeQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 165 · prototype

```
void FMeshSimplifier::CalcEdgeQuadric(uint32 EdgeIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957816)

<a id="sym-957874"></a>

## FMeshSimplifier::EvaluateMerge

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 167 · prototype

```
float FMeshSimplifier::EvaluateMerge(const FVector3f & Position0,const FVector3f & Position1,bool bMoveVerts)
```

[Разбор связанной реализации](symbols-0958.md#sym-957817)

<a id="sym-957875"></a>

## FMeshSimplifier::BeginMovePosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 169 · prototype

```
void FMeshSimplifier::BeginMovePosition(const FVector3f & Position)
```

[Разбор связанной реализации](symbols-0958.md#sym-957823)

<a id="sym-957876"></a>

## FMeshSimplifier::EndMovePositions

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 170 · prototype

```
void FMeshSimplifier::EndMovePositions()
```

[Разбор связанной реализации](symbols-0958.md#sym-957827)

<a id="sym-957877"></a>

## FMeshSimplifier::CornerIndexMoved

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 172 · prototype

```
uint32 FMeshSimplifier::CornerIndexMoved(uint32 TriIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957828)

<a id="sym-957878"></a>

## FMeshSimplifier::TriWillInvert

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 173 · prototype

```
bool FMeshSimplifier::TriWillInvert(uint32 TriIndex,const FVector3f & NewPosition) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957829)

<a id="sym-957879"></a>

## FMeshSimplifier::RemoveTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 175 · prototype

```
void FMeshSimplifier::RemoveTri(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957830)

<a id="sym-957880"></a>

## FMeshSimplifier::FixUpTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 176 · prototype

```
void FMeshSimplifier::FixUpTri(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957831)

<a id="sym-957881"></a>

## FMeshSimplifier::IsDuplicateTri

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 177 · prototype

```
bool FMeshSimplifier::IsDuplicateTri(uint32 TriIndex) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957832)

<a id="sym-957882"></a>

## FMeshSimplifier::SetVertIndex

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 178 · prototype

```
void FMeshSimplifier::SetVertIndex(uint32 Corner,uint32 NewVertIndex)
```

[Разбор связанной реализации](symbols-0958.md#sym-957833)

<a id="sym-957883"></a>

## FMeshSimplifier::RemoveDuplicateVerts

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 179 · prototype

```
void FMeshSimplifier::RemoveDuplicateVerts(uint32 Corner)
```

[Разбор связанной реализации](symbols-0958.md#sym-957834)

<a id="sym-957884"></a>

## FMeshSimplifier::CaptureBackupTriangle

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 181 · prototype

```
void FMeshSimplifier::CaptureBackupTriangle(uint32 TriIndex,float Area)
```

[Разбор связанной реализации](symbols-0958.md#sym-957835)

<a id="sym-957885"></a>

## FMeshSimplifier::RestoreBackupTriangle

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 182 · prototype

```
void FMeshSimplifier::RestoreBackupTriangle(float & InOutMaxError)
```

[Разбор связанной реализации](symbols-0958.md#sym-957836)

<a id="sym-957886"></a>

## FMeshSimplifier::GetPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 186 · function

```
FVector3f & FMeshSimplifier::GetPosition(uint32 VertIndex)
```

Границы Ctags · строки 186–189

```
188 Возвращает *reinterpret_cast< FVector3f* >( &Verts[ ( 3 + NumAttributes ) * VertIndex ] )
```

<a id="sym-957887"></a>

## FMeshSimplifier::GetPosition

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 191 · function

```
const FVector3f & FMeshSimplifier::GetPosition(uint32 VertIndex) const
```

Границы Ctags · строки 191–194

```
193 Возвращает *reinterpret_cast< const FVector3f* >( &Verts[ ( 3 + NumAttributes ) * VertIndex ] )
```

<a id="sym-957888"></a>

## FMeshSimplifier::GetAttributes

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 196 · function

```
float * FMeshSimplifier::GetAttributes(uint32 VertIndex)
```

AST · строки 196–199

```
198 Возвращает &Verts[ ( 3 + NumAttributes ) * VertIndex + 3 ]
```

<a id="sym-957889"></a>

## FMeshSimplifier::GetTriQuadric

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 201 · function

```
FQuadricAttr & FMeshSimplifier::GetTriQuadric(uint32 TriIndex)
```

Границы Ctags · строки 201–205

```
203 Объявляет — const SIZE_T QuadricSize = sizeof( FQuadricAttr ) + NumAttributes * 4 * sizeof( QScalar );
204 Возвращает *reinterpret_cast< FQuadricAttr* >( &TriQuadrics[ TriIndex * QuadricSize ] )
```

<a id="sym-957890"></a>

## FMeshSimplifier::ForAllVerts

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 208 · function

```
void FMeshSimplifier::ForAllVerts(const FVector3f & Position,FuncType && Function) const
```

AST · строки 208–218

```
210 Объявляет — uint32 Hash = HashPosition( Position );
211 Цикл — for( uint32 VertIndex = VertHash.First( Hash ); VertHash.IsValid( VertIndex ); VertIndex = VertHash.Next( VertIndex ) )
213   Если ( GetPosition( VertIndex ) == Position )
215     Вызывает Function( VertIndex )
```

<a id="sym-957891"></a>

## FMeshSimplifier::ForAllCorners

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 221 · function

```
void FMeshSimplifier::ForAllCorners(const FVector3f & Position,FuncType && Function) const
```

AST · строки 221–231

```
223 Объявляет — uint32 Hash = HashPosition( Position );
224 Цикл — for( uint32 Corner = CornerHash.First( Hash ); CornerHash.IsValid( Corner ); Corner = CornerHash.Next( Corner ) )
226   Если ( GetPosition( Indexes[ Corner ] ) == Position )
228     Вызывает Function( Corner )
```

<a id="sym-957892"></a>

## FMeshSimplifier::ForAllPairs

Source/Developer/MeshSimplifier/Private/MeshSimplify.h, строка 234 · function

```
void FMeshSimplifier::ForAllPairs(const FVector3f & Position,FuncType && Function) const
```

AST · строки 234–252

```
236 Объявляет — uint32 Hash = HashPosition( Position );
237 Цикл — for( uint32 PairIndex = PairHash0.First( Hash ); PairHash0.IsValid( PairIndex ); PairIndex = PairHash0.Next( PairIndex ) )
239   Если ( Pairs[ PairIndex ].Position0 == Position )
241     Вызывает Function( PairIndex )
245 Цикл — for( uint32 PairIndex = PairHash1.First( Hash ); PairHash1.IsValid( PairIndex ); PairIndex = PairHash1.Next( PairIndex ) )
247   Если ( Pairs[ PairIndex ].Position1 == Position )
249     Вызывает Function( PairIndex )
```

<a id="sym-957893"></a>

## TSimpVert::TSimpVert

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 27 · prototype

```
TSimpVert::TSimpVert()
```

[Разбор связанной реализации](symbols-0958.md#sym-957925)

<a id="sym-957894"></a>

## TSimpVert::GetPos

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 29 · function

```
FVector3f & TSimpVert::GetPos()
```

Возвращает результат vert.GetPos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 29–29

```
29 Возвращает vert.GetPos()
```

<a id="sym-957895"></a>

## TSimpVert::GetPos

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 30 · function

```
const FVector3f & TSimpVert::GetPos() const
```

Возвращает результат vert.GetPos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 30–30

```
30 Возвращает vert.GetPos()
```

<a id="sym-957896"></a>

## TSimpVert::GetAttributes

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 31 · function

```
float * TSimpVert::GetAttributes()
```

Возвращает результат vert.GetAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает vert.GetAttributes()
```

<a id="sym-957897"></a>

## TSimpVert::GetAttributes

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 32 · function

```
const float * TSimpVert::GetAttributes() const
```

Возвращает результат vert.GetAttributes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает vert.GetAttributes()
```

<a id="sym-957898"></a>

## TSimpVert::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 35 · prototype

```
void TSimpVert::EnableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957926)

Комментарий исходника

```
this vert
```

<a id="sym-957899"></a>

## TSimpVert::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 36 · prototype

```
void TSimpVert::DisableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957927)

<a id="sym-957900"></a>

## TSimpVert::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 37 · prototype

```
bool TSimpVert::TestFlags(uint32 f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957928)

<a id="sym-957901"></a>

## TSimpVert::EnableAdjVertFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 39 · prototype

```
void TSimpVert::EnableAdjVertFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957929)

<a id="sym-957902"></a>

## TSimpVert::DisableAdjVertFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 40 · prototype

```
void TSimpVert::DisableAdjVertFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957930)

<a id="sym-957903"></a>

## TSimpVert::EnableAdjTriFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 42 · prototype

```
void TSimpVert::EnableAdjTriFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957931)

<a id="sym-957904"></a>

## TSimpVert::DisableAdjTriFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 43 · prototype

```
void TSimpVert::DisableAdjTriFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957932)

<a id="sym-957905"></a>

## TSimpVert::FindAdjacentVerts

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 46 · prototype

```
void TSimpVert::FindAdjacentVerts(TArray<TSimpVert<T> *,Allocator> & adjVerts)
```

[Разбор связанной реализации](symbols-0958.md#sym-957933)

<a id="sym-957906"></a>

## TSimpVert::EnableFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 49 · prototype

```
void TSimpVert::EnableFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957934)

Комментарий исходника

```
all verts in group
```

<a id="sym-957907"></a>

## TSimpVert::DisableFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 50 · prototype

```
void TSimpVert::DisableFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957935)

<a id="sym-957908"></a>

## TSimpVert::EnableAdjVertFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 53 · prototype

```
void TSimpVert::EnableAdjVertFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957936)

<a id="sym-957909"></a>

## TSimpVert::DisableAdjVertFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 54 · prototype

```
void TSimpVert::DisableAdjVertFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957937)

<a id="sym-957910"></a>

## TSimpVert::EnableAdjTriFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 56 · prototype

```
void TSimpVert::EnableAdjTriFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957938)

<a id="sym-957911"></a>

## TSimpVert::DisableAdjTriFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 57 · prototype

```
void TSimpVert::DisableAdjTriFlagsGroup(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957939)

<a id="sym-957912"></a>

## TSimpVert::FindAdjacentVertsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 60 · prototype

```
void TSimpVert::FindAdjacentVertsGroup(TArray<TSimpVert<T> *,Allocator> & adjVerts)
```

[Разбор связанной реализации](symbols-0958.md#sym-957940)

<a id="sym-957913"></a>

## TSimpTri::TSimpTri

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 84 · function

```
TSimpTri::TSimpTri()
```

AST · строки 84–86

```
85 Инициализирует — : flags( SIMP_DEFAULT )
86 Пустое тело функции.
```

<a id="sym-957914"></a>

## TSimpTri::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 88 · prototype

```
void TSimpTri::EnableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957941)

<a id="sym-957915"></a>

## TSimpTri::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 89 · prototype

```
void TSimpTri::DisableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957942)

<a id="sym-957916"></a>

## TSimpTri::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 90 · prototype

```
bool TSimpTri::TestFlags(uint32 f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957943)

<a id="sym-957917"></a>

## TSimpTri::HasVertex

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 92 · prototype

```
bool TSimpTri::HasVertex(const TSimpVert<T> * v) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957944)

<a id="sym-957918"></a>

## TSimpTri::GetNormal

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 93 · prototype

```
FVector3f TSimpTri::GetNormal() const
```

[Разбор связанной реализации](symbols-0958.md#sym-957945)

<a id="sym-957919"></a>

## TSimpTri::ReplaceVertexIsValid

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 95 · prototype

```
bool TSimpTri::ReplaceVertexIsValid(const TSimpVert<T> * oldV,const FVector3f & pos) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957946)

<a id="sym-957920"></a>

## TSimpTri::ReplaceVertex

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 96 · prototype

```
void TSimpTri::ReplaceVertex(TSimpVert<T> * oldV,TSimpVert<T> * newV)
```

[Разбор связанной реализации](symbols-0958.md#sym-957947)

<a id="sym-957921"></a>

## TSimpEdge::TSimpEdge

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 108 · prototype

```
TSimpEdge::TSimpEdge()
```

[Разбор связанной реализации](symbols-0958.md#sym-957948)

<a id="sym-957922"></a>

## TSimpEdge::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 110 · prototype

```
void TSimpEdge::EnableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957949)

<a id="sym-957923"></a>

## TSimpEdge::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 111 · prototype

```
void TSimpEdge::DisableFlags(uint32 f)
```

[Разбор связанной реализации](symbols-0958.md#sym-957950)

<a id="sym-957924"></a>

## TSimpEdge::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 112 · prototype

```
bool TSimpEdge::TestFlags(uint32 f) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957951)

<a id="sym-957925"></a>

## TSimpVert::TSimpVert

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 132 · function

```
TSimpVert::TSimpVert()
```

Границы Ctags · строки 132–137

```
135 Записывает в next значение this
136 Записывает в prev значение this
```

<a id="sym-957926"></a>

## TSimpVert::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 140 · function

```
void TSimpVert::EnableFlags(uint32 f)
```

AST · строки 140–143

```
142 Обновляет flags операцией |= с f
```

<a id="sym-957927"></a>

## TSimpVert::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 146 · function

```
void TSimpVert::DisableFlags(uint32 f)
```

AST · строки 146–149

```
148 Обновляет flags операцией &= с ~f
```

<a id="sym-957928"></a>

## TSimpVert::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 152 · function

```
bool TSimpVert::TestFlags(uint32 f) const
```

AST · строки 152–155

```
154 Возвращает ( flags & f ) == f
```

<a id="sym-957929"></a>

## TSimpVert::EnableAdjVertFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 158 · function

```
void TSimpVert::EnableAdjVertFlags(uint32 f)
```

AST · строки 158–167

```
160 Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
162   Цикл — for( int j = 0; j < 3; j++ )
164     Вызывает (*i)->verts[j]->EnableFlags(f)
```

<a id="sym-957930"></a>

## TSimpVert::DisableAdjVertFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 170 · function

```
void TSimpVert::DisableAdjVertFlags(uint32 f)
```

AST · строки 170–179

```
172 Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
174   Цикл — for( int j = 0; j < 3; j++ )
176     Вызывает (*i)->verts[j]->DisableFlags(f)
```

<a id="sym-957931"></a>

## TSimpVert::EnableAdjTriFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 182 · function

```
void TSimpVert::EnableAdjTriFlags(uint32 f)
```

AST · строки 182–188

```
184 Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
186   Вызывает (*i)->EnableFlags(f)
```

<a id="sym-957932"></a>

## TSimpVert::DisableAdjTriFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 191 · function

```
void TSimpVert::DisableAdjTriFlags(uint32 f)
```

AST · строки 191–197

```
193 Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
195   Вызывает (*i)->DisableFlags(f)
```

<a id="sym-957933"></a>

## TSimpVert::FindAdjacentVerts

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 201 · function

```
void TSimpVert::FindAdjacentVerts(TArray<TSimpVert<T> *,Allocator> & adjVerts)
```

AST · строки 201–215

```
204 Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
206   Цикл — for( int j = 0; j < 3; j++ )
208     Объявляет — TSimpVert* v = (*i)->verts[j];
209     Если ( v != this )
211       Вызывает adjVerts.AddUnique(v)
```

<a id="sym-957934"></a>

## TSimpVert::EnableFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 218 · function

```
void TSimpVert::EnableFlagsGroup(uint32 f)
```

AST · строки 218–225

```
220 Объявляет — TSimpVert<T>* v = this;
221 Тело цикла — do
222   Вызывает v->EnableFlags( f )
223   Записывает в v значение v->next
221 Условие продолжения — ( v != this )
```

<a id="sym-957935"></a>

## TSimpVert::DisableFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 228 · function

```
void TSimpVert::DisableFlagsGroup(uint32 f)
```

AST · строки 228–235

```
230 Объявляет — TSimpVert<T>* v = this;
231 Тело цикла — do
232   Вызывает v->DisableFlags( f )
233   Записывает в v значение v->next
231 Условие продолжения — ( v != this )
```

<a id="sym-957936"></a>

## TSimpVert::EnableAdjVertFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 238 · function

```
void TSimpVert::EnableAdjVertFlagsGroup(uint32 f)
```

AST · строки 238–245

```
240 Объявляет — TSimpVert<T>* v = this;
241 Тело цикла — do
242   Вызывает v->EnableAdjVertFlags( f )
243   Записывает в v значение v->next
241 Условие продолжения — ( v != this )
```

<a id="sym-957937"></a>

## TSimpVert::DisableAdjVertFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 248 · function

```
void TSimpVert::DisableAdjVertFlagsGroup(uint32 f)
```

AST · строки 248–255

```
250 Объявляет — TSimpVert<T>* v = this;
251 Тело цикла — do
252   Вызывает v->DisableAdjVertFlags( f )
253   Записывает в v значение v->next
251 Условие продолжения — ( v != this )
```

<a id="sym-957938"></a>

## TSimpVert::EnableAdjTriFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 258 · function

```
void TSimpVert::EnableAdjTriFlagsGroup(uint32 f)
```

AST · строки 258–265

```
260 Объявляет — TSimpVert<T>* v = this;
261 Тело цикла — do
262   Вызывает v->EnableAdjTriFlags( f )
263   Записывает в v значение v->next
261 Условие продолжения — ( v != this )
```

<a id="sym-957939"></a>

## TSimpVert::DisableAdjTriFlagsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 268 · function

```
void TSimpVert::DisableAdjTriFlagsGroup(uint32 f)
```

AST · строки 268–275

```
270 Объявляет — TSimpVert<T>* v = this;
271 Тело цикла — do
272   Вызывает v->DisableAdjTriFlags( f )
273   Записывает в v значение v->next
271 Условие продолжения — ( v != this )
```

<a id="sym-957940"></a>

## TSimpVert::FindAdjacentVertsGroup

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 279 · function

```
void TSimpVert::FindAdjacentVertsGroup(TArray<TSimpVert<T> *,Allocator> & adjVerts)
```

AST · строки 279–297

```
282 Объявляет — TSimpVert<T>* v = this;
283 Тело цикла — do
284   Цикл — for( TriIterator i = adjTris.Begin(); i != adjTris.End(); ++i )
286     Цикл — for( int j = 0; j < 3; j++ )
288       Объявляет — TSimpVert* TriVert = (*i)->verts[j];
289       Если ( TriVert != v )
291         Вызывает adjVerts.AddUnique( TriVert )
295   Записывает в v значение v->next
283 Условие продолжения — ( v != this )
```

<a id="sym-957941"></a>

## TSimpTri::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 304 · function

```
void TSimpTri::EnableFlags(uint32 f)
```

AST · строки 304–307

```
306 Обновляет flags операцией |= с f
```

<a id="sym-957942"></a>

## TSimpTri::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 310 · function

```
void TSimpTri::DisableFlags(uint32 f)
```

AST · строки 310–313

```
312 Обновляет flags операцией &= с ~f
```

<a id="sym-957943"></a>

## TSimpTri::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 316 · function

```
bool TSimpTri::TestFlags(uint32 f) const
```

AST · строки 316–319

```
318 Возвращает ( flags & f ) == f
```

<a id="sym-957944"></a>

## TSimpTri::HasVertex

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 322 · function

```
bool TSimpTri::HasVertex(const TSimpVert<T> * v) const
```

AST · строки 322–325

```
324 Возвращает ( v == verts[0] || v == verts[1] || v == verts[2] )
```

<a id="sym-957945"></a>

## TSimpTri::GetNormal

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 328 · function

```
FVector3f TSimpTri::GetNormal() const
```

AST · строки 328–333

```
330 Объявляет — FVector3f n = ( verts[2]->GetPos() - verts[0]->GetPos() ) ^ ( verts[1]->GetPos() - verts[0]->GetPos() );
331 Вызывает n.Normalize()
332 Возвращает n
```

<a id="sym-957946"></a>

## TSimpTri::ReplaceVertexIsValid

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 336 · function

```
bool TSimpTri::ReplaceVertexIsValid(const TSimpVert<T> * oldV,const FVector3f & pos) const
```

AST · строки 336–361

```
338 Вызывает checkSlow( oldV )
339 Вызывает checkSlow( oldV == verts[0] || oldV == verts[1] || oldV == verts[2] )
341 Объявляет — uint32 k;
342 Если ( oldV == verts[0] )
343   Записывает в k значение 0
344 Иначе
344   Если ( oldV == verts[1] )
345     Записывает в k значение 1
346   Иначе
347     Записывает в k значение 2
349 Объявляет — const FVector3f& v0 = verts[k]->GetPos();
350 Объявляет — const FVector3f& v1 = verts[ k = (1 << k) & 3 ]->GetPos();
351 Объявляет — const FVector3f& v2 = verts[ k = (1 << k) & 3 ]->GetPos();
353 Объявляет — const FVector3f d21 = v2 - v1;
354 Объявляет — const FVector3f d01 = v0 - v1;
355 Объявляет — const FVector3f dp1 = pos - v1;
357 Объявляет — FVector3f n0 = d01 ^ d21;
358 Объявляет — FVector3f n1 = dp1 ^ d21;
360 Возвращает (n0 | n1) > 0.0f
```

<a id="sym-957947"></a>

## TSimpTri::ReplaceVertex

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 364 · function

```
void TSimpTri::ReplaceVertex(TSimpVert<T> * oldV,TSimpVert<T> * newV)
```

AST · строки 364–378

```
366 Вызывает checkSlow( oldV && newV )
367 Вызывает checkSlow( oldV == verts[0] || oldV == verts[1] || oldV == verts[2] )
368 Вызывает checkSlow( newV != verts[0] && newV != verts[1] && newV != verts[2] )
370 Если ( oldV == verts[0] )
371   Записывает в verts[0] значение newV
372 Иначе
372   Если ( oldV == verts[1] )
373     Записывает в verts[1] значение newV
374   Иначе
375     Записывает в verts[2] значение newV
377 Вызывает checkSlow( !HasVertex( oldV ) )
```

<a id="sym-957948"></a>

## TSimpEdge::TSimpEdge

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 385 · function

```
TSimpEdge::TSimpEdge()
```

Границы Ctags · строки 385–390

```
388 Записывает в next значение this
389 Записывает в prev значение this
```

<a id="sym-957949"></a>

## TSimpEdge::EnableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 393 · function

```
void TSimpEdge::EnableFlags(uint32 f)
```

AST · строки 393–396

```
395 Обновляет flags операцией |= с f
```

<a id="sym-957950"></a>

## TSimpEdge::DisableFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 399 · function

```
void TSimpEdge::DisableFlags(uint32 f)
```

AST · строки 399–402

```
401 Обновляет flags операцией &= с ~f
```

<a id="sym-957951"></a>

## TSimpEdge::TestFlags

Source/Developer/MeshSimplifier/Private/MeshSimplifyElements.h, строка 405 · function

```
bool TSimpEdge::TestFlags(uint32 f) const
```

AST · строки 405–408

```
407 Возвращает ( flags & f ) == f
```

<a id="sym-957952"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogQuadric,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-957953"></a>

## FEdgeQuadric::FEdgeQuadric

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 13 · function

```
FEdgeQuadric::FEdgeQuadric(const QVec3 p0,const QVec3 p1,const float Weight)
```

AST · строки 13–39

```
15 Записывает в n значение p1 - p0
17 Объявляет — const QScalar Length = sqrt( n | n );
18 Если ( Length < (QScalar)SMALL_NUMBER )
20   Вызывает Zero()
21   Завершает вызов без значения
23 Иначе
25   Обновляет n.x операцией /= с Length
26   Обновляет n.y операцией /= с Length
27   Обновляет n.z операцией /= с Length
30 Записывает в a значение Weight * Length
32 Записывает в nxx значение a - a * n.x * n.x
33 Записывает в nyy значение a - a * n.y * n.y
34 Записывает в nzz значение a - a * n.z * n.z
36 Записывает в nxy значение -a * n.x * n.y
37 Записывает в nxz значение -a * n.x * n.z
38 Записывает в nyz значение -a * n.y * n.z
```

<a id="sym-957954"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 41 · function

```
FQuadric::FQuadric(const QVec3 p0,const QVec3 p1,const QVec3 p2)
```

AST · строки 41–96

```
43 Объявляет — const QVec3 p01 = p1 - p0;
44 Объявляет — const QVec3 p02 = p2 - p0;
48 Объявляет — QVec3 n = p02 ^ p01;
50 Объявляет — const QScalar Length = sqrt( n | n );
51 Объявляет — const QScalar area = 0.5 * Length;
52 Если ( Length < (QScalar)SMALL_NUMBER )
54   Вызывает Zero()
55   Завершает вызов без значения
57 Иначе
59   Обновляет n.x операцией /= с Length
60   Обновляет n.y операцией /= с Length
61   Обновляет n.z операцией /= с Length
64 Записывает в nxx значение n.x * n.x
65 Записывает в nyy значение n.y * n.y
66 Записывает в nzz значение n.z * n.z
68 Записывает в nxy значение n.x * n.y
69 Записывает в nxz значение n.x * n.z
70 Записывает в nyz значение n.y * n.z
72 Объявляет — const QScalar dist = -( n | p0 );
74 Записывает в dn значение dist * n
75 Записывает в d2 значение dist * dist
77 Ветка препроцессора — #if WEIGHT_BY_AREA
78   Обновляет nxx операцией *= с area
79   Обновляет nyy операцией *= с area
80   Обновляет nzz операцией *= с area
82   Обновляет nxy операцией *= с area
83   Обновляет nxz операцией *= с area
84   Обновляет nyz операцией *= с area
86   Обновляет dn.x операцией *= с area
87   Обновляет dn.y операцией *= с area
88   Обновляет dn.z операцией *= с area
90   Обновляет d2 операцией *= с area
92   Записывает в a значение area
93   Ветка препроцессора — #else
94     Записывает в a значение 1.0
```

<a id="sym-957955"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 98 · function

```
FQuadric::FQuadric(const QVec3 p)
```

AST · строки 98–114

```
102 Записывает в nxx значение 1.0
103 Записывает в nyy значение 1.0
104 Записывает в nzz значение 1.0
106 Записывает в nxy значение 0.0
107 Записывает в nxz значение 0.0
108 Записывает в nyz значение 0.0
110 Записывает в dn значение -p
111 Записывает в d2 значение p | p
113 Записывает в a значение 0.0
```

<a id="sym-957956"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 116 · function

```
FQuadric::FQuadric(const QVec3 n,const QVec3 p)
```

AST · строки 116–135

```
121 Записывает в nxx значение 1.0 - n.x * n.x
122 Записывает в nyy значение 1.0 - n.y * n.y
123 Записывает в nzz значение 1.0 - n.z * n.z
125 Записывает в nxy значение -n.x * n.y
126 Записывает в nxz значение -n.x * n.z
127 Записывает в nyz значение -n.y * n.z
129 Объявляет — const QScalar dist = -( n | p );
131 Записывает в dn значение -p - dist * n
132 Записывает в d2 значение (p | p) - dist * dist
134 Записывает в a значение 0.0
```

<a id="sym-957957"></a>

## FQuadric::Evaluate

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 137 · function

```
float FQuadric::Evaluate(const FVector3f & Point) const
```

AST · строки 137–182

```
155 Объявляет — QVec3 p = Point;
161 Объявляет — QScalar x = p | QVec3( nxx, nxy, nxz );
162 Объявляет — QScalar y = p | QVec3( nxy, nyy, nyz );
163 Объявляет — QScalar z = p | QVec3( nxz, nyz, nzz );
168 Объявляет — QScalar vAv = p | QVec3( x, y, z );
171 Объявляет — QScalar btv = p | dn;
174 Объявляет — QScalar Q = vAv + 2.0 * btv + d2;
176 Если ( Q < 0.0 || !FMath::IsFinite( Q ) )
178   Записывает в Q значение 0.0
181 Возвращает Q
```

<a id="sym-957958"></a>

## FQuadricAttr::FQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 185 · function

```
FQuadricAttr::FQuadricAttr(const QVec3 p0,const QVec3 p1,const QVec3 p2,const float * attr0,const float * attr1,const float * attr2,const float * AttributeWeights,uint32 NumAttributes)
```

AST с фрагментами · строки 185–342

```
190 Объявляет — const QVec3 p01 = p1 - p0;
191 Объявляет — const QVec3 p02 = p2 - p0;
195 Объявляет — QVec3 n = p02 ^ p01;
197 Ветка препроцессора — #if VOLUME_CONSTRAINT
199   Записывает в nv значение n
200   Записывает в dv значение -( n | p0 )
203 Объявляет — const QScalar Length = sqrt( n | n );
204 Объявляет — const QScalar area = 0.5 * Length;
206 Если ( area < 1e-12 )
208   Вызывает Zero( NumAttributes )
209   Завершает вызов без значения
211 Иначе
213   Обновляет n.x операцией /= с Length
214   Обновляет n.y операцией /= с Length
215   Обновляет n.z операцией /= с Length
218 Записывает в nxx значение n.x * n.x
219 Записывает в nyy значение n.y * n.y
220 Записывает в nzz значение n.z * n.z
222 Записывает в nxy значение n.x * n.y
223 Записывает в nxz значение n.x * n.z
224 Записывает в nyz значение n.y * n.z
226 Объявляет — const QScalar dist = -( n | p0 );
228 Записывает в dn значение dist * n
229 Записывает в d2 значение dist * dist
236 Объявляет — QScalar A[] = { p01.x, p01.y, p01.z, p02.x, p02.y, p02.z, n.x, n.y, n.z };
242 Объявляет — uint32 Pivot[3];
243 Объявляет — bool bInvertable = LUPFactorize( A, Pivot, 3, (QScalar)1e-12 );
245 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
246 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
248 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
250   Если ( AttributeWeights[i] == 0.0f )
252     Записывает в g[i].x значение 0.0
253     Записывает в g[i].y значение 0.0
254     Записывает в g[i].z значение 0.0
255     Записывает в d[i] значение 0.0
256     Переходит к следующей итерации — continue;
259   Объявляет — float a0 = AttributeWeights[i] * attr0[i];
260   Объявляет — float a1 = AttributeWeights[i] * attr1[i];
261   Объявляет — float a2 = AttributeWeights[i] * attr2[i];
263   Записывает в a0 значение FMath::IsFinite( a0 ) ? a0 : 0.0f
264   Записывает в a1 значение FMath::IsFinite( a1 ) ? a1 : 0.0f
265   Записывает в a2 значение FMath::IsFinite( a2 ) ? a2 : 0.0f
267   Объявляет — QVec3 Grad;
268   Если ( !bInvertable )
270     Записывает в Grad.x значение 0.0
271     Записывает в Grad.y значение 0.0
272     Записывает в Grad.z значение 0.0
274   Иначе
276     Объявляет — QScalar b[] = { a1 - a0, a2 - a0, 0.0 };
282     Вызывает LUPSolve( A, Pivot, 3, b, (QScalar*)&Grad )
286     Объявляет — QScalar Residual[] = { b[0] - ( Grad | p01 ), b[1] - ( Grad | p02 ), b[2] - ( Grad | n ) };
292     Объявляет — TVec3< QScalar > Error;
293     Вызывает LUPSolve( A, Pivot, 3, Residual, (QScalar*)&Error )
294     Записывает в Grad значение Grad + Error
298   Записывает в g[i] значение Grad
301   Записывает в d[i] значение a0 - ( g[i] | p0 )
303   Обновляет nxx операцией += с g[i].x * g[i].x
304   Обновляет nyy операцией += с g[i].y * g[i].y
305   Обновляет nzz операцией += с g[i].z * g[i].z
307   Обновляет nxy операцией += с g[i].x * g[i].y
308   Обновляет nxz операцией += с g[i].x * g[i].z
309   Обновляет nyz операцией += с g[i].y * g[i].z
311   Обновляет dn операцией += с d[i] * g[i]
312   Обновляет d2 операцией += с d[i] * d[i]
315 Ветка препроцессора — #if WEIGHT_BY_AREA
316   Обновляет nxx операцией *= с area
317   Обновляет nyy операцией *= с area
318   Обновляет nzz операцией *= с area
320   Обновляет nxy операцией *= с area
321   Обновляет nxz операцией *= с area
322   Обновляет nyz операцией *= с area
324   Обновляет dn.x операцией *= с area
325   Обновляет dn.y операцией *= с area
326   Обновляет dn.z операцией *= с area
328   Обновляет d2 операцией *= с area
330   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
332     Обновляет g[i].x операцией *= с area
333     Обновляет g[i].y операцией *= с area
334     Обновляет g[i].z операцией *= с area
335     Обновляет d[i] операцией *= с area
338   Записывает в a значение area
339   Ветка препроцессора — #else
340     Записывает в a значение 1.0
```

<a id="sym-957959"></a>

## FQuadricAttr::Rebase

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 344 · function

```
void FQuadricAttr::Rebase(const FVector3f & RESTRICT Point,const float * RESTRICT Attribute,const float * RESTRICT AttributeWeights,uint32 NumAttributes)
```

AST с фрагментами · строки 344–384

```
351 Если ( a < 1e-12 )
352   Завершает вызов без значения
354 Объявляет — const QVec3 p0( Point );
357 Объявляет — const QScalar InvA = 1.0 / a;
358 Объявляет — const QScalar Dist2A = -( nv | p0 );
359 Объявляет — const QScalar DistHalf = 0.25 * Dist2A * InvA;
361 Записывает в dn значение DistHalf * nv
362 Записывает в d2 значение DistHalf * Dist2A
363 Записывает в dv значение Dist2A
365 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
366 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
368 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
370   Если ( AttributeWeights[i] == 0.0f )
371     Переходит к следующей итерации — continue;
373   Объявляет — float a0 = AttributeWeights[i] * Attribute[i];
375   Вызывает checkSlow( FMath::IsFinite( a0 ) )
378   Объявляет — const QScalar qd = a0 - ( g[i] | p0 ) * InvA;
380   Записывает в d[i] значение qd * a
381   Обновляет dn операцией += с qd * g[i]
382   Обновляет d2 операцией += с qd * d[i]
```

<a id="sym-957960"></a>

## FQuadricAttr::Add

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 386 · function

```
void FQuadricAttr::Add(const FQuadricAttr & RESTRICT q,const FVector3f & RESTRICT Point,const float * RESTRICT Attribute,const float * RESTRICT AttributeWeights,uint32 NumAttributes)
```

AST с фрагментами · строки 386–444

```
394 Если ( q.a < 1e-12 )
395   Завершает вызов без значения
397 Обновляет nxx операцией += с q.nxx
398 Обновляет nyy операцией += с q.nyy
399 Обновляет nzz операцией += с q.nzz
401 Обновляет nxy операцией += с q.nxy
402 Обновляет nxz операцией += с q.nxz
403 Обновляет nyz операцией += с q.nyz
405 Объявляет — const QVec3 p0( Point );
408 Объявляет — const QScalar InvA = 1.0 / q.a;
409 Объявляет — const QScalar Dist2A = -( q.nv | p0 );
410 Объявляет — const QScalar DistHalf = 0.25 * Dist2A * InvA;
412 Обновляет dn операцией += с DistHalf * q.nv
413 Обновляет d2 операцией += с DistHalf * Dist2A
415 Обновляет nv операцией += с q.nv
416 Обновляет dv операцией += с Dist2A
418 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
419 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
421 Операция — QVec3* RESTRICT qg = (QVec3*)( &q + 1 )
423 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
425   Если ( AttributeWeights[i] == 0.0f )
426     Переходит к следующей итерации — continue;
428   Объявляет — float a0 = AttributeWeights[i] * Attribute[i];
430   Вызывает checkSlow( FMath::IsFinite( a0 ) )
433   Объявляет — const QScalar qd = a0 - ( qg[i] | p0 ) * InvA;
434   Объявляет — const QScalar qda = qd * q.a;
436   Обновляет g[i] операцией += с qg[i]
437   Обновляет d[i] операцией += с qda
439   Обновляет dn операцией += с qd * qg[i]
440   Обновляет d2 операцией += с qd * qda
443 Обновляет a операцией += с q.a
```

<a id="sym-957961"></a>

## FQuadricAttr::Add

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 446 · function

```
void FQuadricAttr::Add(const FQuadricAttr & RESTRICT q,uint32 NumAttributes)
```

AST с фрагментами · строки 446–477

```
450 Обновляет nxx операцией += с q.nxx
451 Обновляет nyy операцией += с q.nyy
452 Обновляет nzz операцией += с q.nzz
454 Обновляет nxy операцией += с q.nxy
455 Обновляет nxz операцией += с q.nxz
456 Обновляет nyz операцией += с q.nyz
458 Обновляет dn операцией += с q.dn
459 Обновляет d2 операцией += с q.d2
461 Обновляет nv операцией += с q.nv
462 Обновляет dv операцией += с q.dv
464 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
465 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
467 Операция — QVec3* RESTRICT qg = (QVec3*)( &q + 1 )
468 Операция — QScalar* RESTRICT qd = (QScalar*)( qg + NumAttributes )
470 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
472   Обновляет g[i] операцией += с qg[i]
473   Обновляет d[i] операцией += с qd[i]
476 Обновляет a операцией += с q.a
```

<a id="sym-957962"></a>

## FQuadricAttr::Zero

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 479 · function

```
void FQuadricAttr::Zero(uint32 NumAttributes)
```

AST с фрагментами · строки 479–507

```
481 Записывает в nxx значение 0.0
482 Записывает в nyy значение 0.0
483 Записывает в nzz значение 0.0
485 Записывает в nxy значение 0.0
486 Записывает в nxz значение 0.0
487 Записывает в nyz значение 0.0
489 Записывает в dn значение 0.0
490 Записывает в d2 значение 0.0
492 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
493 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
495 Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
497   Записывает в g[i] значение 0.0
498   Записывает в d[i] значение 0.0
501 Записывает в a значение 0.0
503 Ветка препроцессора — #if VOLUME_CONSTRAINT
504   Записывает в nv значение 0.0
505   Записывает в dv значение 0.0
```

<a id="sym-957963"></a>

## FQuadricAttr::Evaluate

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 509 · function

```
float FQuadricAttr::Evaluate(const FVector3f & RESTRICT Point,const float * RESTRICT Attributes,const float * RESTRICT AttributeWeights,uint32 NumAttributes) const
```

AST с фрагментами · строки 509–596

```
527 Объявляет — QVec3 p = Point;
529 Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
530 Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
536 Объявляет — QScalar x = p | QVec3( nxx, nxy, nxz );
537 Объявляет — QScalar y = p | QVec3( nxy, nyy, nyz );
538 Объявляет — QScalar z = p | QVec3( nxz, nyz, nzz );
540 Ветка препроцессора — #if 0
541   Операция — QScalar* RESTRICT s = (QScalar*)FMemory_Alloca( NumAttributes * sizeof( QScalar ) )
543   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
545     Записывает в s[i] значение AttributeWeights[i] * Attributes[i]
549   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
551     Обновляет x операцией -= с g[i].x * s[i]
552     Обновляет y операцией -= с g[i].y * s[i]
553     Обновляет z операцией -= с g[i].z * s[i]
559   Объявляет — QScalar vAv = p | QVec3( x, y, z );
562   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
564     Обновляет vAv операцией += с s[i] * ( a * s[i] - ( p | g[i] ) )
568   Объявляет — QScalar btv = p | dn;
569   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
571     Обновляет btv операцией -= с d[i] * s[i]
575   Объявляет — QScalar Q = vAv + 2.0 * btv + d2;
576   Ветка препроцессора — #else
578     Объявляет — QScalar Q = ( p | QVec3( x, y, z ) ) + 2.0 * ( p | dn ) + d2;
580     Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
582       Объявляет — QScalar pgd = (p | g[i]) + d[i];
583       Объявляет — QScalar s = AttributeWeights[i] * Attributes[i];
586       Обновляет Q операцией += с s * ( a * s - 2.0 * pgd )
590 Если ( Q < 0.0 || !FMath::IsFinite( Q ) )
592   Записывает в Q значение 0.0
595 Возвращает Q
```

<a id="sym-957964"></a>

## FQuadricAttr::CalcAttributesAndEvaluate

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 598 · function

```
float FQuadricAttr::CalcAttributesAndEvaluate(const FVector3f & RESTRICT Point,float * RESTRICT Attributes,const float * RESTRICT AttributeWeights,uint32 NumAttributes) const
```

AST с фрагментами · строки 598–690

```
616 Объявляет — QVec3 p = Point;
621 Ветка препроцессора — #if 0
623   Объявляет — QScalar x = ( p | QVec3( nxx, nxy, nxz ) ) + 2.0 * dn.x;
624   Объявляет — QScalar y = ( p | QVec3( nxy, nyy, nyz ) ) + 2.0 * dn.y;
625   Объявляет — QScalar z = ( p | QVec3( nxz, nyz, nzz ) ) + 2.0 * dn.z;
626   Объявляет — QScalar w = 0.0;
628   Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
629   Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
631   Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
633     Если ( AttributeWeights[i] != 0.0f )
635       Объявляет — QScalar s = ( (p | g[i]) + d[i] ) / a;
636       Записывает в Attributes[i] значение s / AttributeWeights[i]
642       Обновляет x операцией -= с g[i].x * s
643       Обновляет y операцией -= с g[i].y * s
644       Обновляет z операцией -= с g[i].z * s
645       Обновляет w операцией -= с d[i] * s
650   Объявляет — QScalar vAv_2btv = ( p | QVec3( x, y, z ) ) + w;
653   Объявляет — QScalar Q = vAv_2btv + d2;
654   Ветка препроцессора — #else
656     Объявляет — QScalar x = p | QVec3( nxx, nxy, nxz );
657     Объявляет — QScalar y = p | QVec3( nxy, nyy, nyz );
658     Объявляет — QScalar z = p | QVec3( nxz, nyz, nzz );
661     Объявляет — QScalar Q = ( p | QVec3( x, y, z ) ) + 2.0 * ( p | dn ) + d2;
663     Операция — QVec3* RESTRICT g = (QVec3*)( this + 1 )
664     Операция — QScalar* RESTRICT d = (QScalar*)( g + NumAttributes )
666     Цикл — for( uint32 i = 0; i < NumAttributes; i++ )
668       Если ( AttributeWeights[i] != 0.0f )
670         Объявляет — QScalar pgd = (p | g[i]) + d[i];
671         Объявляет — QScalar s = pgd / a;
673         Записывает в Attributes[i] значение s / AttributeWeights[i]
679         Обновляет Q операцией -= с pgd * s
684 Если ( Q < 0.0 || !FMath::IsFinite( Q ) )
686   Записывает в Q значение 0.0
689 Возвращает Q
```

<a id="sym-957965"></a>

## FQuadricAttrOptimizer::Optimize

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 694 · function

```
bool FQuadricAttrOptimizer::Optimize(FVector3f & Position) const
```

AST · строки 694–789

```
711 Если ( a < 1e-12 )
713   Возвращает false
715 Объявляет — QScalar InvA = 1.0 / a;
718 Объявляет — QScalar Mxx = nxx - BBtxx * InvA;
719 Объявляет — QScalar Myy = nyy - BBtyy * InvA;
720 Объявляет — QScalar Mzz = nzz - BBtzz * InvA;
722 Объявляет — QScalar Mxy = nxy - BBtxy * InvA;
723 Объявляет — QScalar Mxz = nxz - BBtxz * InvA;
724 Объявляет — QScalar Myz = nyz - BBtyz * InvA;
727 Объявляет — QVec3 aBddn = Bd * InvA - dn;
740 Объявляет — QScalar M[] = { Mxx, Mxy, Mxz, Mxy, Myy, Myz, Mxz, Myz, Mzz };
746 Объявляет — QScalar b[] = { aBddn.x, aBddn.y, aBddn.z };
748 Ветка препроцессора — #if PSEUDO_INVERSE
749   Объявляет — QScalar A[9];
750   Объявляет — QScalar V[9];
751   Объявляет — QScalar S[3];
752   Вызывает FMemory::Memcpy( A, M )
754   Вызывает JacobiSVD::EigenSolver3( A, S, V, (QScalar)SMALL_NUMBER )
755   Вызывает PseudoInverse( S, 3, 1e-6 )
758   Цикл — for( int i = 0; i < 3; i++ )
759     Цикл — for( int j = 0; j < 3; j++ )
760       Обновляет b[i] операцией -= с M[ 3*i + j ] * Position[j]
762   Объявляет — QScalar x[3];
763   Вызывает PseudoSolve( V, S, 3, b, x )
766   Обновляет Position.X операцией += с x[0]
767   Обновляет Position.Y операцией += с x[1]
768   Обновляет Position.Z операцией += с x[2]
769   Возвращает true
771   Ветка препроцессора — #else
772     Объявляет — uint32 Pivot[3];
773     Объявляет — QScalar LU[9];
774     Вызывает FMemory::Memcpy( LU, M )
775     Если ( LUPFactorize( LU, Pivot, 3, (QScalar)1e-12 ) )
777       Объявляет — QScalar p[3];
778       Если ( LUPSolveIterate( M, LU, Pivot, 3, b, p ) )
780         Записывает в Position.X значение p[0]
781         Записывает в Position.Y значение p[1]
782         Записывает в Position.Z значение p[2]
783         Возвращает true
788 Возвращает false
```

<a id="sym-957966"></a>

## FQuadricAttrOptimizer::OptimizeVolume

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 791 · function

```
bool FQuadricAttrOptimizer::OptimizeVolume(FVector3f & Position) const
```

AST · строки 791–915

```
808 Если ( a < 1e-12 )
810   Возвращает false
812 Объявляет — QScalar InvA = 1.0 / a;
815 Объявляет — QScalar Mxx = nxx - BBtxx * InvA;
816 Объявляет — QScalar Myy = nyy - BBtyy * InvA;
817 Объявляет — QScalar Mzz = nzz - BBtzz * InvA;
819 Объявляет — QScalar Mxy = nxy - BBtxy * InvA;
820 Объявляет — QScalar Mxz = nxz - BBtxz * InvA;
821 Объявляет — QScalar Myz = nyz - BBtyz * InvA;
824 Объявляет — QVec3 aBddn = Bd * InvA - dn;
826 Ветка препроцессора — #if VOLUME_CONSTRAINT
828   Если ( (nv | nv) > 1e-12 )
830     Объявляет — const QScalar M[] = { Mxx, Mxy, Mxz, nv.x, Mxy, Myy, Myz, nv.y, Mxz, Myz, Mzz, nv.z, nv.x, nv.y, nv.z, 0.0 };
837     Объявляет — QScalar b[] = { aBddn.x, aBddn.y, aBddn.z, -dv };
839     Ветка препроцессора — #if PSEUDO_INVERSE
840       Объявляет — QScalar A[16];
841       Объявляет — QScalar V[16];
842       Объявляет — QScalar S[4];
843       Вызывает FMemory::Memcpy( A, M )
845       Вызывает JacobiSVD::EigenSolver4( A, S, V, (QScalar)SMALL_NUMBER )
846       Вызывает PseudoInverse( S, 4, 1e-6 )
849       Цикл — for( int i = 0; i < 4; i++ )
850         Цикл — for( int j = 0; j < 3; j++ )
851           Обновляет b[i] операцией -= с M[ 4*i + j ] * Position[j]
854       Ветка препроцессора — #if 1
855         Если ( (nv | nv) > 1e-4 )
869           Объявляет — QScalar lm = ( nv.x * b[0] + nv.y * b[1] + nv.z * b[2] ) / ( nv | nv );
871           Цикл — for( int i = 0; i < 4; i++ )
872             Обновляет b[i] операцией -= с M[ 4*i + 3 ] * lm
877       Объявляет — QScalar x[4];
878       Цикл — for( uint32 k = 0; k < 4; k++ )
880         Вызывает PseudoSolve( V, S, 4, b, x )
883         Цикл — for( int i = 0; i < 4; i++ )
884           Обновляет b[i] операцией -= с M[ 4*i + 3 ] * x[3]
887       Вызывает PseudoSolve( V, S, 4, b, x )
890       Обновляет Position.X операцией += с x[0]
891       Обновляет Position.Y операцией += с x[1]
892       Обновляет Position.Z операцией += с x[2]
893       Возвращает true
895       Ветка препроцессора — #else
896         Объявляет — uint32 Pivot[4];
897         Объявляет — QScalar LU[16];
898         Вызывает FMemory::Memcpy( LU, M )
899         Если ( LUPFactorize( LU, Pivot, 4, (QScalar)1e-12 ) )
901           Объявляет — QScalar p[4];
902           Если ( LUPSolveIterate( M, LU, Pivot, 4, b, p ) )
904             Записывает в Position.X значение p[0]
905             Записывает в Position.Y значение p[1]
906             Записывает в Position.Z значение p[2]
907             Возвращает true
914 Возвращает false
```

<a id="sym-957967"></a>

## FQuadricAttrOptimizer::OptimizeLinear

Source/Developer/MeshSimplifier/Private/Quadric.cpp, строка 917 · function

```
bool FQuadricAttrOptimizer::OptimizeLinear(const FVector3f & Position0,const FVector3f & Position1,FVector3f & Position) const
```

AST · строки 917–1080

```
936 Если ( a < 1e-12 )
938   Возвращает false
940 Объявляет — QScalar InvA = 1.0 / a;
943 Объявляет — QScalar Mxx = nxx - BBtxx * InvA;
944 Объявляет — QScalar Myy = nyy - BBtyy * InvA;
945 Объявляет — QScalar Mzz = nzz - BBtzz * InvA;
947 Объявляет — QScalar Mxy = nxy - BBtxy * InvA;
948 Объявляет — QScalar Mxz = nxz - BBtxz * InvA;
949 Объявляет — QScalar Myz = nyz - BBtyz * InvA;
952 Объявляет — QVec3 aBddn = Bd * InvA - dn;
954 Объявляет — QVec3 p0( Position0 );
955 Объявляет — QVec3 p1( Position1 );
958 Объявляет — QVec3 m0( p0.x * Mxx + p0.y * Mxy + p0.z * Mxz, p0.x * Mxy + p0.y * Myy + p0.z * Myz, p0.x * Mxz + p0.y * Myz + p0.z * Mzz );
965 Объявляет — QVec3 m1( p1.x * Mxx + p1.y * Mxy + p1.z * Mxz, p1.x * Mxy + p1.y * Myy + p1.z * Myz, p1.x * Mxz + p1.y * Myz + p1.z * Mzz );
972 Объявляет — QVec3 m01 = m1 - m0;
997 Объявляет — QScalar m01Sqr = m01 | m01;
998 Если ( m01Sqr < 1e-16 )
1000   Возвращает false
1003 Объявляет — QVec3 bm0 = aBddn - m0;
1005 Объявляет — QScalar t = (m01 | bm0) / m01Sqr;
1007 Ветка препроцессора — #if VOLUME_CONSTRAINT
1008   Объявляет — QScalar nvSqr = nv | nv;
1011   Если ( nvSqr > 1e-12 )
1038     Объявляет — QScalar nv0 = nv | p0;
1039     Объявляет — QScalar nv01 = (nv | p1) - nv0;
1044     Объявляет — QScalar ATAxx = m01Sqr + nv01 * nv01;
1045     Объявляет — QScalar ATAxy = m01 | nv;
1046     Объявляет — QScalar ATAyy = nvSqr;
1048     Объявляет — QScalar det = ATAxx * ATAyy - ATAxy * ATAxy;
1050     Если ( FMath::Abs( det ) > 1e-16 )
1053       Объявляет — QScalar iATAxx = ATAyy;
1054       Объявляет — QScalar iATAxy = -ATAxy;
1055       Объявляет — QScalar iATAyy = ATAxx;
1060       Объявляет — QScalar ATb[] = { (m01 | bm0) - (dv + nv0) * nv01, (nv | bm0) };
1066       Записывает в t значение ( iATAxx * ATb[0] + iATAxy * ATb[1] ) / det
1071 Записывает в t значение FMath::Clamp< QScalar >( t, 0.0, 1.0 )
1073 Объявляет — QVec3 p = p0 * (1.0 - t) + p1 * t;
1075 Записывает в Position.X значение p.x
1076 Записывает в Position.Y значение p.y
1077 Записывает в Position.Z значение p.z
1079 Возвращает true
```

<a id="sym-957968"></a>

## DifferenceOfProducts

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 25 · function

```
T DifferenceOfProducts(T a,T b,T c,T d)
```

AST · строки 25–31

```
27 Объявляет — T cd = c * d;
28 Объявляет — T Error = std::fma( -c, d, cd );
29 Объявляет — T ab_cd = std::fma( a, b, -cd );
30 Возвращает ab_cd + Error
```

<a id="sym-957969"></a>

## TwoSumError

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 35 · function

```
T TwoSumError(T a,T b)
```

AST · строки 35–40

```
37 Объявляет — T x = a + b;
38 Объявляет — T z = x - b;
39 Возвращает ( a - (x - z) ) + (b - z)
```

<a id="sym-957970"></a>

## TwoProdError

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 43 · function

```
T TwoProdError(T a,T b)
```

AST · строки 43–47

```
45 Объявляет — T x = a * b;
46 Возвращает std::fma( a, b, -x )
```

<a id="sym-957971"></a>

## TVec3::TVec3

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 57 · prototype

```
TVec3::TVec3()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-957972"></a>

## TVec3::TVec3

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 58 · function

```
TVec3::TVec3(T Scalar)
```

AST · строки 58–60

```
59 Инициализирует — : x( Scalar ), y( Scalar ), z( Scalar )
60 Пустое тело функции.
```

<a id="sym-957973"></a>

## TVec3::TVec3

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 62 · function

```
TVec3::TVec3(T InX,T InY,T InZ)
```

AST · строки 62–64

```
63 Инициализирует — : x( InX ), y( InY ), z( InZ )
64 Пустое тело функции.
```

<a id="sym-957974"></a>

## TVec3::TVec3

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 66 · function

```
TVec3::TVec3(const FVector3f & v)
```

AST · строки 66–68

```
67 Инициализирует — : x( v.X ), y( v.Y ), z( v.Z )
68 Пустое тело функции.
```

<a id="sym-957975"></a>

## TVec3::operator -

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 70 · function

```
TVec3 TVec3::operator -() const
```

AST · строки 70–73

```
72 Возвращает TVec3<T>( -x, -y, -z )
```

<a id="sym-957976"></a>

## TVec3::operator *

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 75 · function

```
TVec3 TVec3::operator *(T Scalar) const
```

AST · строки 75–81

```
77 Возвращает TVec3<T>( x * Scalar, y * Scalar, z * Scalar )
```

<a id="sym-957977"></a>

## TVec3::operator +

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 83 · function

```
TVec3 TVec3::operator +(const TVec3 & v) const
```

AST · строки 83–89

```
85 Возвращает TVec3<T>( x + v.x, y + v.y, z + v.z )
```

<a id="sym-957978"></a>

## TVec3::operator -

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 91 · function

```
TVec3 TVec3::operator -(const TVec3 & v) const
```

AST · строки 91–97

```
93 Возвращает TVec3<T>( x - v.x, y - v.y, z - v.z )
```

<a id="sym-957979"></a>

## TVec3::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 99 · function

```
TVec3 & TVec3::operator +=(const TVec3 & v)
```

Границы Ctags · строки 99–105

```
101 Обновляет x операцией += с v.x
102 Обновляет y операцией += с v.y
103 Обновляет z операцией += с v.z
104 Возвращает *this
```

<a id="sym-957980"></a>

## TVec3::operator |

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 107 · function

```
T TVec3::operator |(const TVec3 & v) const
```

AST · строки 107–134

```
109 Ветка препроцессора — #if USE_FMA
118   Объявляет — T xx = x * v.x;
119   Объявляет — T yy = y * v.y;
120   Объявляет — T zz = z * v.z;
122   Объявляет — T Dot, DotError;
123   Записывает в DotError значение TwoProdError( x, v.x )
124   Записывает в Dot значение xx
125   Обновляет DotError операцией += с TwoProdError( y, v.y ) + TwoSumError( Dot, yy )
126   Обновляет Dot операцией += с yy
127   Обновляет DotError операцией += с TwoProdError( z, v.z ) + TwoSumError( Dot, zz )
128   Обновляет Dot операцией += с zz
130   Возвращает Dot + DotError
131   Ветка препроцессора — #else
132     Возвращает x * v.x + y * v.y + z * v.z
```

<a id="sym-957981"></a>

## TVec3::operator ^

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 136 · function

```
TVec3 TVec3::operator ^(const TVec3 & v) const
```

AST · строки 136–150

```
138 Объявляет — TVec3 Result;
139 Ветка препроцессора — #if USE_FMA
140   Записывает в Result.x значение DifferenceOfProducts( y, v.z, z, v.y )
141   Записывает в Result.y значение DifferenceOfProducts( z, v.x, x, v.z )
142   Записывает в Result.z значение DifferenceOfProducts( x, v.y, y, v.x )
143   Ветка препроцессора — #else
144     Записывает в Result.x значение y * v.z - z * v.y
145     Записывает в Result.y значение z * v.x - x * v.z
146     Записывает в Result.z значение x * v.y - y * v.x
149 Возвращает Result
```

<a id="sym-957982"></a>

## operator *

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 154 · function

```
TVec3<T> operator *(T Scalar,const TVec3<T> & v)
```

AST с фрагментами · строки 154–157

```
156 Возвращает v.operator*( Scalar )
```

<a id="sym-957983"></a>

## FEdgeQuadric::FEdgeQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 166 · function

```
FEdgeQuadric::FEdgeQuadric()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-957984"></a>

## FEdgeQuadric::FEdgeQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 167 · prototype

```
FEdgeQuadric::FEdgeQuadric(const QVec3 p0,const QVec3 p1,const float Weight)
```

[Разбор связанной реализации](symbols-0958.md#sym-957953)

<a id="sym-957985"></a>

## FEdgeQuadric::FEdgeQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 168 · prototype

```
FEdgeQuadric::FEdgeQuadric(const QVec3 p0,const QVec3 p1,const QVec3 FaceNormal,const float Weight)
```

[Разбор связанной реализации](symbols-0958.md#sym-957987)

<a id="sym-957986"></a>

## FEdgeQuadric::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 170 · prototype

```
void FEdgeQuadric::Zero()
```

[Разбор связанной реализации](symbols-0958.md#sym-957988)

<a id="sym-957987"></a>

## FEdgeQuadric::FEdgeQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 185 · function

```
FEdgeQuadric::FEdgeQuadric(const QVec3 p0,const QVec3 p1,const QVec3 FaceNormal,const float Weight)
```

AST · строки 185–213

```
187 Объявляет — const QVec3 p01 = p1 - p0;
189 Записывает в n значение p01 ^ FaceNormal
191 Объявляет — const QScalar Length = sqrt( n | n );
192 Если ( Length < (QScalar)SMALL_NUMBER )
194   Вызывает Zero()
195   Завершает вызов без значения
197 Иначе
199   Обновляет n.x операцией /= с Length
200   Обновляет n.y операцией /= с Length
201   Обновляет n.z операцией /= с Length
204 Записывает в a значение Weight * sqrt( p01 | p01 )
206 Записывает в nxx значение a * n.x * n.x
207 Записывает в nyy значение a * n.y * n.y
208 Записывает в nzz значение a * n.z * n.z
210 Записывает в nxy значение a * n.x * n.y
211 Записывает в nxz значение a * n.x * n.z
212 Записывает в nyz значение a * n.y * n.z
```

<a id="sym-957988"></a>

## FEdgeQuadric::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 215 · function

```
void FEdgeQuadric::Zero()
```

AST · строки 215–228

```
217 Записывает в nxx значение 0.0
218 Записывает в nyy значение 0.0
219 Записывает в nzz значение 0.0
221 Записывает в nxy значение 0.0
222 Записывает в nxz значение 0.0
223 Записывает в nyz значение 0.0
225 Записывает в n значение 0.0
227 Записывает в a значение 0.0
```

<a id="sym-957989"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 235 · function

```
FQuadric::FQuadric()
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-957990"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 237 · prototype

```
FQuadric::FQuadric(const QVec3 p)
```

[Разбор связанной реализации](symbols-0958.md#sym-957955)

Комментарий исходника

```
Distance from point
```

<a id="sym-957991"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 239 · prototype

```
FQuadric::FQuadric(const QVec3 n,const QVec3 p)
```

[Разбор связанной реализации](symbols-0958.md#sym-957956)

Комментарий исходника

```
Distance from line, n must be normalized
```

<a id="sym-957992"></a>

## FQuadric::FQuadric

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 241 · prototype

```
FQuadric::FQuadric(const QVec3 p0,const QVec3 p1,const QVec3 p2)
```

[Разбор связанной реализации](symbols-0958.md#sym-957954)

Комментарий исходника

```
Distance from triangle
```

<a id="sym-957993"></a>

## FQuadric::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 243 · prototype

```
void FQuadric::Zero()
```

[Разбор связанной реализации](symbols-0958.md#sym-957997)

<a id="sym-957994"></a>

## FQuadric::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 245 · prototype

```
FQuadric & FQuadric::operator +=(const FQuadric & q)
```

[Разбор связанной реализации](symbols-0958.md#sym-957998)

<a id="sym-957995"></a>

## FQuadric::Add

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 247 · prototype

```
void FQuadric::Add(const FEdgeQuadric & q,const FVector3f & Point)
```

Реализация для этой записи пока не установлена.

<a id="sym-957996"></a>

## FQuadric::Evaluate

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 250 · prototype

```
float FQuadric::Evaluate(const FVector3f & p) const
```

[Разбор связанной реализации](symbols-0958.md#sym-957957)

Комментарий исходника

```
Evaluate error at point
```

<a id="sym-957997"></a>

## FQuadric::Zero

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 266 · function

```
void FQuadric::Zero()
```

AST · строки 266–280

```
268 Записывает в nxx значение 0.0
269 Записывает в nyy значение 0.0
270 Записывает в nzz значение 0.0
272 Записывает в nxy значение 0.0
273 Записывает в nxz значение 0.0
274 Записывает в nyz значение 0.0
276 Записывает в dn значение 0.0
277 Записывает в d2 значение 0.0
279 Записывает в a значение 0.0
```

<a id="sym-957998"></a>

## FQuadric::operator +=

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 282 · function

```
FQuadric & FQuadric::operator +=(const FQuadric & q)
```

Границы Ctags · строки 282–298

```
284 Обновляет nxx операцией += с q.nxx
285 Обновляет nyy операцией += с q.nyy
286 Обновляет nzz операцией += с q.nzz
288 Обновляет nxy операцией += с q.nxy
289 Обновляет nxz операцией += с q.nxz
290 Обновляет nyz операцией += с q.nyz
292 Обновляет dn операцией += с q.dn
293 Обновляет d2 операцией += с q.d2
295 Обновляет a операцией += с q.a
297 Возвращает *this
```

<a id="sym-957999"></a>

## FQuadric::Add

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 300 · function

```
void FQuadric::Add(const FEdgeQuadric & RESTRICT EdgeQuadric,const FVector3f & Point)
```

AST · строки 300–320

```
302 Объявляет — const QVec3 p0( Point );
304 Объявляет — const QScalar Dist = -( EdgeQuadric.n | p0 );
306 Обновляет nxx операцией += с EdgeQuadric.nxx
307 Обновляет nyy операцией += с EdgeQuadric.nyy
308 Обновляет nzz операцией += с EdgeQuadric.nzz
310 Обновляет nxy операцией += с EdgeQuadric.nxy
311 Обновляет nxz операцией += с EdgeQuadric.nxz
312 Обновляет nyz операцией += с EdgeQuadric.nyz
314 Объявляет — QScalar aDist = EdgeQuadric.a * Dist;
318 Обновляет dn операцией += с EdgeQuadric.a * -p0 - aDist * EdgeQuadric.n
319 Обновляет d2 операцией += с EdgeQuadric.a * (p0 | p0) - aDist * Dist
```

<a id="sym-958000"></a>

## FQuadricAttr::FQuadricAttr

Source/Developer/MeshSimplifier/Private/Quadric.h, строка 329 · function

```
FQuadricAttr::FQuadricAttr()
```

AST · строки 329–329

```
329 Пустое тело функции.
```

