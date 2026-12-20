# Записи 217001–218000

[По модулям](README.md) · [Предыдущий том](symbols-0217.md) · [Следующий том](symbols-0219.md)

<a id="sym-217001"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnDeactivate

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 164 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnDeactivate()
```

AST · строки 164–171

```
166 Вызывает RemoveToolToolBarExtension()
167 Вызывает RemoveToolItemContextMenuExtension()
169 Вызывает UE::SequenceNavigator::FNavigationToolExtender::OnItemDragDropOpInitialized() .Remove(DragDropInitializedDelegate)
```

<a id="sym-217002"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumns

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 173 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumns(UE::SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

AST · строки 173–203

```
175 Объявляет — using namespace UE::SequenceNavigator;
178 Вызывает OutExtender.AddColumn<FNavigationToolPlayheadColumn>()
179 Вызывает OutExtender.AddColumn<FNavigationToolDeactiveStateColumn>()
180 Вызывает OutExtender.AddColumn<FNavigationToolMarkerVisibilityColumn>()
181 Вызывает OutExtender.AddColumn<FNavigationToolLockColumn>()
182 Вызывает OutExtender.AddColumn<FNavigationToolColorColumn>()
183 Вызывает OutExtender.AddColumn<FNavigationToolLabelColumn>()
184 Вызывает OutExtender.AddColumn<FNavigationToolItemsColumn>()
185 Вызывает OutExtender.AddColumn<FNavigationToolInTimeColumn>()
186 Вызывает OutExtender.AddColumn<FNavigationToolOutTimeColumn>()
187 Вызывает OutExtender.AddColumn<FNavigationToolLengthColumn>()
188 Вызывает OutExtender.AddColumn<FNavigationToolHBiasColumn>()
189 Вызывает OutExtender.AddColumn<FNavigationToolStartFrameOffsetColumn>()
190 Вызывает OutExtender.AddColumn<FNavigationToolTakeColumn>()
191 Вызывает OutExtender.AddColumn<FNavigationToolCommentColumn>()
193 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
194 Если (SourceControlModule.IsEnabled())
196   Вызывает OutExtender.AddColumn<FNavigationToolRevisionControlColumn>()
200 Вызывает OutExtender.AddColumn<FAvaNavigationToolStatusColumn>()
202 Вызывает FNavigationToolProvider::OnExtendColumns(OutExtender)
```

<a id="sym-217003"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 205 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

AST · строки 205–221

```
207 Объявляет — using namespace UE::SequenceNavigator;
209 Объявляет — FNavigationToolColumnView& MotionDesignColumnView = OutColumnViews .FindOrAdd(FNavigationToolColumnView(MotionDesignColumnViewName));
212 Записывает в MotionDesignColumnView.VisibleColumns значение { FNavigationToolColorColumn::StaticColumnId(), FNavigationToolLabelColumn::StaticColumnId(), FNavigationToolItemsColumn::StaticColumnId(), FAvaNavigationToolStatusColumn::StaticColumnId() }
220 Вызывает FNavigationToolProvider::OnExtendColumnViews(OutColumnViews)
```

<a id="sym-217004"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 223 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren(SequenceNavigator::INavigationTool & InTool,const SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 223–273

```
228 Объявляет — using namespace SequenceNavigator;
230 Вызывает FNavigationToolProvider::OnExtendItemChildren(InTool, InParentItem, OutWeakChildren, bInRecursive)
233 Если (InParentItem->GetItemId() != FNavigationToolItemId::RootId)
235   Завершает вызов без значения
238 Объявляет — IAvaSequenceProvider* const SequenceProvider = GetSequenceProvider(InTool);
239 Если (!SequenceProvider)
241   Завершает вызов без значения
244 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> RootWeakSequences = SequenceProvider->GetRootSequences();
247 Вызывает RootWeakSequences.RemoveAll([](const TWeakObjectPtr<UAvaSequence>& InRoot) { return !InRoot.IsValid(); })
251 Вызывает RootWeakSequences.Sort([](const TWeakObjectPtr<UAvaSequence>& InA, const TWeakObjectPtr<UAvaSequence>& InB) { return InA->GetDisplayName().CompareTo(InB->GetDisplayName()) > 0; })
256 Объявляет — const TSharedRef<FAvaNavigationToolProvider> ProviderRef = SharedThis(this);
259 Перебор — for (const TWeakObjectPtr<UAvaSequence>& RootSequenceWeak : RootWeakSequences)
261   Если (UAvaSequence* const RootSequence = RootSequenceWeak.Get())
263     Объявляет — const FNavigationToolViewModelPtr NewItem = InTool.FindOrAdd<FNavigationToolAvaSequence>(ProviderRef , InParentItem, RootSequence);
265     Объявляет — const FNavigationToolItemFlagGuard Guard(NewItem, ENavigationToolItemFlags::IgnorePendingKill);
266     Вызывает OutWeakChildren.Add(NewItem)
267     Если (bInRecursive)
269       Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-217005"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren::__anon38b15e2b0102

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 248 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren::__anon38b15e2b0102(const TWeakObjectPtr<UAvaSequence>& InRoot)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — []
249 Возвращает !InRoot.IsValid()
```

<a id="sym-217006"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren::__anon38b15e2b0202

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 252 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren::__anon38b15e2b0202(const TWeakObjectPtr<UAvaSequence>& InA, const TWeakObjectPtr<UAvaSequence>& InB)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Возвращает InA->GetDisplayName().CompareTo(InB->GetDisplayName()) > 0
```

<a id="sym-217007"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 275 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

AST · строки 275–283

```
277 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateSequenceFilter())
278 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateTrackFilter())
279 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateBindingFilter())
280 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateMarkerFilter())
282 Вызывает FNavigationToolProvider::OnExtendBuiltInFilters(OutFilterParams)
```

<a id="sym-217008"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetNavigationTool

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 285 · function

```
TSharedPtr<SequenceNavigator::INavigationTool> UE::AvaSequencer::FAvaNavigationToolProvider::GetNavigationTool() const
```

AST · строки 285–295

```
287 Если (const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin())
289   Если (TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr())
291     Возвращает SequenceNavigator::FNavigationToolExtender::FindNavigationTool(Sequencer.ToSharedRef())
294 Возвращает nullptr
```

<a id="sym-217009"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSceneInterface

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 297 · function

```
IAvaSceneInterface * UE::AvaSequencer::FAvaNavigationToolProvider::GetSceneInterface(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 297–304

```
299 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
301   Возвращает FAvaSequencerUtils::GetSceneInterface(Sequencer.ToSharedRef())
303 Возвращает nullptr
```

<a id="sym-217010"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequenceProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 306 · function

```
IAvaSequenceProvider * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequenceProvider(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 306–313

```
308 Если (const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer())
310   Возвращает FAvaSequencerUtils::GetSequenceProvider(Sequencer.ToSharedRef())
312 Возвращает nullptr
```

<a id="sym-217011"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 315 · function

```
const IAvaSequencerProvider * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerProvider() const
```

AST · строки 315–322

```
317 Если (const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin())
319   Возвращает &AvaSequencer->GetProvider()
321 Возвращает nullptr
```

<a id="sym-217012"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerPlaybackObject

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 324 · function

```
IAvaSequencePlaybackObject * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerPlaybackObject() const
```

AST · строки 324–331

```
326 Если (const IAvaSequencerProvider* const SequencerProvider = GetSequencerProvider())
328   Возвращает SequencerProvider->GetPlaybackObject()
330 Возвращает nullptr
```

<a id="sym-217013"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanEditOrPlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 333 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanEditOrPlaySelection(const int32 InMinNumSelected,const int32 InMaxNumSelected) const
```

AST · строки 333–345

```
335 Если (const IAvaSequencerProvider* const SequencerProvider = GetSequencerProvider())
337   Если (SequencerProvider->CanEditOrPlaySequences())
339     Объявляет — const int32 NumSelected = GetSelectedSequenceItems().Num();
340     Возвращает NumSelected >= InMinNumSelected && (InMaxNumSelected == INDEX_NONE || NumSelected <= InMaxNumSelected)
344 Возвращает false
```

<a id="sym-217014"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolToolBar

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 347 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolToolBar()
```

AST · строки 347–390

```
349 Объявляет — UToolMenu* const ToolMenu = UToolMenus::Get()->ExtendMenu(UE::SequenceNavigator::GetToolBarMenuName());
350 Если (!ToolMenu)
352   Завершает вызов без значения
355 Объявляет — FToolMenuSection& MotionDesignSection = ToolMenu->FindOrAddSection(ToolbarSectionName);
357 Объявляет — const FAvaSequenceNavigatorCommands& AvaSequenceNavigatorCommands = FAvaSequenceNavigatorCommands::Get();
358 Объявляет — const FName SequencerToolbarStyleName = TEXT("SequencerToolbar");
360 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(ToolCommands, FMultiBoxCustomization::None, nullptr, true);
361 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
363 Объявляет — FToolMenuEntry SequenceAddNewEntry = FToolMenuEntry::InitToolBarButton(AvaSequenceNavigatorCommands.AddNew , TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("AnimationEditor.SetKey")));
366 Записывает в SequenceAddNewEntry.StyleNameOverride значение SequencerToolbarStyleName
367 Вызывает SequenceAddNewEntry.SetCommandList(ToolCommands)
368 Вызывает MotionDesignSection.AddEntry(SequenceAddNewEntry)
370 Объявляет — FToolMenuEntry SequencePlaySelectedEntry = FToolMenuEntry::InitToolBarButton(AvaSequenceNavigatorCommands.PlaySelected , TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Play")));
373 Записывает в SequencePlaySelectedEntry.StyleNameOverride значение SequencerToolbarStyleName
374 Вызывает SequencePlaySelectedEntry.SetCommandList(ToolCommands)
375 Вызывает MotionDesignSection.AddEntry(SequencePlaySelectedEntry)
377 Объявляет — FToolMenuEntry SequenceContinueSelectedEntry = FToolMenuEntry::InitToolBarButton(AvaSequenceNavigatorCommands.ContinueSelected , TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.JumpToEvent")));
380 Записывает в SequenceContinueSelectedEntry.StyleNameOverride значение SequencerToolbarStyleName
381 Вызывает SequenceContinueSelectedEntry.SetCommandList(ToolCommands)
382 Вызывает MotionDesignSection.AddEntry(SequenceContinueSelectedEntry)
384 Объявляет — FToolMenuEntry SequenceStopSelectedEntry = FToolMenuEntry::InitToolBarButton(AvaSequenceNavigatorCommands.StopSelected , TAttribute<FText>(), TAttribute<FText>() , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Toolbar.Stop")));
387 Записывает в SequenceStopSelectedEntry.StyleNameOverride значение SequencerToolbarStyleName
388 Вызывает SequenceStopSelectedEntry.SetCommandList(ToolCommands)
389 Вызывает MotionDesignSection.AddEntry(SequenceStopSelectedEntry)
```

<a id="sym-217015"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemContextMenu

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 392 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemContextMenu()
```

AST · строки 392–425

```
394 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
395 Если (!ToolMenus)
397   Завершает вызов без значения
400 Объявляет — UToolMenu* const ExtendedMenu = ToolMenus->ExtendMenu(UE::SequenceNavigator::GetItemContextMenuName());
401 Если (!ExtendedMenu)
403   Завершает вызов без значения
406 Объявляет — const FAvaSequenceNavigatorCommands& AvaSequenceNavigatorCommands = FAvaSequenceNavigatorCommands::Get();
408 Объявляет — FToolMenuSection& MotionDesignSection = ExtendedMenu->FindOrAddSection(ContextMenuSectionName , LOCTEXT("MotionDesign", "Motion Design Actions") , FToolMenuInsert(TEXT("ToolActions"), EToolMenuInsertType::Before));
412 Вызывает MotionDesignSection.AddSubMenu(TEXT("ApplyPreset") , LOCTEXT("ApplyPresetLabel", "Apply Preset") , LOCTEXT("ApplyPresetTooltip", "Apply a Preset to the Selected Sequences") , FNewToolMenuDelegate::CreateSP(this, &FAvaNavigationToolProvider::GeneratePresetMenu))
416 Вызывает MotionDesignSection.AddMenuEntry(AvaSequenceNavigatorCommands.SpawnSequencePlayer)
417 Вызывает MotionDesignSection.AddMenuEntry(AvaSequenceNavigatorCommands.ExportSequence)
419 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
420 Объявляет — FToolMenuSection& GenericSection = ExtendedMenu->FindOrAddSection(TEXT("GenericActions"), LOCTEXT("GenericActionsHeader", "Generic Actions"));
422 Вызывает GenericSection.AddMenuEntry(GenericCommands.Duplicate)
423 Вызывает GenericSection.AddMenuEntry(GenericCommands.Delete)
424 Вызывает GenericSection.AddMenuEntry(GenericCommands.Rename)
```

<a id="sym-217016"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolToolBarExtension

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 427 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolToolBarExtension()
```

AST · строки 427–433

```
429 Если (UToolMenu* const Menu = UToolMenus::Get()->FindMenu(UE::SequenceNavigator::GetToolBarMenuName()))
431   Вызывает Menu->RemoveSection(ToolbarSectionName)
```

<a id="sym-217017"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolItemContextMenuExtension

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 435 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolItemContextMenuExtension()
```

AST · строки 435–441

```
437 Если (UToolMenu* const Menu = UToolMenus::Get()->FindMenu(UE::SequenceNavigator::GetItemContextMenuName()))
439   Вызывает Menu->RemoveSection(ContextMenuSectionName)
```

<a id="sym-217018"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemDragDropOp

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 443 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemDragDropOp(SequenceNavigator::FNavigationToolItemDragDropOp & InDragDropOp)
```

AST · строки 443–446

```
445 Вызывает InDragDropOp.AddDropHandler<SequenceNavigator::FNavigationToolAvaSequenceDropHandler>(WeakAvaSequencer)
```

<a id="sym-217019"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnSequenceAdded

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 448 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnSequenceAdded(UAvaSequence * const InAvaSequence)
```

AST · строки 448–471

```
450 Объявляет — using namespace SequenceNavigator;
452 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
453 Если (!AvaSequencer.IsValid())
455   Завершает вызов без значения
458 Объявляет — const TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr();
459 Если (!Sequencer.IsValid())
461   Завершает вызов без значения
464 Объявляет — const TSharedPtr<INavigationTool> NavigationTool = FNavigationToolExtender::FindNavigationTool(Sequencer.ToSharedRef());
465 Если (!NavigationTool.IsValid())
467   Завершает вызов без значения
470 Вызывает NavigationTool->RequestRefresh()
```

<a id="sym-217020"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 473 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu(UToolMenu * const InToolMenu)
```

AST · строки 473–534

```
475 Объявляет — const UAvaSequencerSettings* const SequencerSettings = GetDefault<UAvaSequencerSettings>();
476 Если (!SequencerSettings)
478   Завершает вызов без значения
481 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
482 Если (!AvaSequencer.IsValid())
484   Завершает вызов без значения
487 Объявляет — const TSharedRef<IAvaSequencer> AvaSequencerRef = AvaSequencer.ToSharedRef();
490 Объявляет — const TConstArrayView<FAvaSequencePreset> DefaultPresets = SequencerSettings->GetDefaultSequencePresets();
491 Если (!DefaultPresets.IsEmpty())
493   Объявляет — FToolMenuSection& DefaultPresetSection = InToolMenu->FindOrAddSection(TEXT("DefaultPresets"), LOCTEXT("DefaultPresetsLabel", "Default Presets"));
494   Перебор — for (const FAvaSequencePreset& Preset : DefaultPresets)
496     Вызывает DefaultPresetSection.AddMenuEntry(Preset.PresetName , FText::FromName(Preset.PresetName) , FText::FromName(Preset.PresetName) , FSlateIcon() , FToolUIActionChoice(FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::ApplyDefaultPresetToSelection, Preset.PresetName)))
505 Объявляет — const TSet<FAvaSequencePreset>& CustomPresets = SequencerSettings->GetCustomSequencePresets();
506 Если (!CustomPresets.IsEmpty())
508   Объявляет — FToolMenuSection& CustomPresetSection = InToolMenu->FindOrAddSection(TEXT("CustomPresets"), LOCTEXT("CustomPresetsLabel", "Custom Presets"));
509   Перебор — for (const FAvaSequencePreset& Preset : CustomPresets)
511     Вызывает CustomPresetSection.AddMenuEntry(Preset.PresetName , FText::FromName(Preset.PresetName) , FText::FromName(Preset.PresetName) , FSlateIcon() , FToolUIActionChoice(FExecuteAction::CreateSP(this, &FAvaNavigationToolProvider::ApplyCustomPresetToSelection, Preset.PresetName)))
520 Объявляет — FToolMenuSection& SettingsSection = InToolMenu->FindOrAddSection(TEXT("Settings"));
521 Вызывает SettingsSection.AddSeparator(NAME_None)
522 Вызывает SettingsSection.AddMenuEntry(TEXT("OpenSettings") , LOCTEXT("OpenSettingsLabel", "Open Settings") , LOCTEXT("OpenSettingsTooltip", "Opens the Settings to customize the sequence presets") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings") , FExecuteAction::CreateLambda([] { if (const UAvaSequencerSettings* const AvaSequencerSettings = GetDefault<UAvaSequencerSettings>()) { ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings")); SettingsModule.ShowViewer(AvaSequencerSettings->GetContainerName(), AvaSequencerSettings->GetCategoryName(), AvaSequencerSettings->GetSectionName()); } }))
```

<a id="sym-217021"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu::__anon38b15e2b0302

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 527 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu::__anon38b15e2b0302
```

Лямбда AST · строки 527–533

```
526 Захват лямбды — []
528 Если (const UAvaSequencerSettings* const AvaSequencerSettings = GetDefault<UAvaSequencerSettings>())
530   Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
531   Вызывает SettingsModule.ShowViewer(AvaSequencerSettings->GetContainerName(), AvaSequencerSettings->GetCategoryName(), AvaSequencerSettings->GetSectionName())
```

<a id="sym-217022"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequenceItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 536 · function

```
TArray<Sequencer::TViewModelPtr<SequenceNavigator::FNavigationToolAvaSequence>> UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequenceItems() const
```

AST · строки 536–565

```
538 Объявляет — using namespace SequenceNavigator;
539 Объявляет — using namespace Sequencer;
541 Объявляет — const TSharedPtr<INavigationTool> Tool = GetNavigationTool();
542 Если (!Tool.IsValid())
544   Возвращает {}
547 Объявляет — const TArray<FNavigationToolViewModelWeakPtr> WeakSelectedItems = Tool->GetSelectedItems();
548 Если (WeakSelectedItems.IsEmpty())
550   Возвращает {}
553 Объявляет — TArray<TViewModelPtr<FNavigationToolAvaSequence>> SelectedSequenceItems;
554 Вызывает SelectedSequenceItems.Reserve(WeakSelectedItems.Num())
556 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakSelectedItems)
558   Если (const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItem = WeakItem.ImplicitPin())
560     Вызывает SelectedSequenceItems.Add(AvaSequenceItem)
564 Возвращает SelectedSequenceItems
```

<a id="sym-217023"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequences

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 567 · function

```
TArray<UAvaSequence * > UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequences() const
```

AST · строки 567–590

```
569 Объявляет — using namespace UE::SequenceNavigator;
570 Объявляет — using namespace UE::Sequencer;
572 Объявляет — const TArray<TViewModelPtr<FNavigationToolAvaSequence>> SelectedItems = GetSelectedSequenceItems();
573 Если (SelectedItems.IsEmpty())
575   Возвращает {}
578 Объявляет — TArray<UAvaSequence*> SelectedAvaSequences;
579 Вызывает SelectedAvaSequences.Reserve(SelectedItems.Num())
581 Перебор — for (const TViewModelPtr<FNavigationToolAvaSequence>& SequenceItem : SelectedItems)
583   Если (UAvaSequence* const AvaSequence = SequenceItem->GetAvaSequence())
585     Вызывает SelectedAvaSequences.Add(AvaSequence)
589 Возвращает SelectedAvaSequences
```

<a id="sym-217024"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanRelabelSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 592 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanRelabelSelection() const
```

Возвращает результат CanEditOrPlaySelection с аргументами /*InMinNumSelected=*/1, /*InMaxNumSelected=*/1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает CanEditOrPlaySelection(/*InMinNumSelected=*/1, /*InMaxNumSelected=*/1)
```

<a id="sym-217025"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RelabelSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 597 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RelabelSelection()
```

AST · строки 597–640

```
599 Объявляет — using namespace UE::SequenceNavigator;
600 Объявляет — using namespace UE::Sequencer;
602 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
603 Если (!AvaSequencer.IsValid())
605   Завершает вызов без значения
608 Объявляет — const TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr();
609 Если (!Sequencer.IsValid())
611   Завершает вызов без значения
614 Объявляет — const TSharedPtr<INavigationTool> NavigationTool = FNavigationToolExtender::FindNavigationTool(Sequencer.ToSharedRef());
615 Если (!NavigationTool.IsValid())
617   Завершает вызов без значения
620 Объявляет — const TArray<FNavigationToolViewModelWeakPtr> WeakSelectedItems = NavigationTool->GetSelectedItems();
621 Если (WeakSelectedItems.Num() != 1)
623   Завершает вызов без значения
626 Объявляет — const FNavigationToolViewModelPtr FirstSelectedItem = WeakSelectedItems[0].Pin();
627 Если (!FirstSelectedItem.IsValid())
629   Завершает вызов без значения
632 Объявляет — const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItem = FirstSelectedItem.ImplicitCast();
633 Если (!AvaSequenceItem)
635   Завершает вызов без значения
```

<a id="sym-217026"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanAddSequenceToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 642 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanAddSequenceToSelection() const
```

Возвращает результат CanEditOrPlaySelection с аргументами /*InMinNumSelected=*/0, /*InMaxNumSelected=*/1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–645

```
644 Возвращает CanEditOrPlaySelection(/*InMinNumSelected=*/0, /*InMaxNumSelected=*/1)
```

<a id="sym-217027"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::AddSequenceToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 647 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::AddSequenceToSelection()
```

AST · строки 647–701

```
649 Объявляет — using namespace UE::SequenceNavigator;
650 Объявляет — using namespace UE::Sequencer;
652 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
653 Если (!AvaSequencer.IsValid())
655   Завершает вызов без значения
658 Объявляет — const TSharedPtr<ISequencer> Sequencer = AvaSequencer->GetSequencerPtr();
659 Если (!Sequencer.IsValid())
661   Завершает вызов без значения
664 Объявляет — const TSharedPtr<INavigationTool> NavigationTool = FNavigationToolExtender::FindNavigationTool(Sequencer.ToSharedRef());
665 Если (!NavigationTool.IsValid())
667   Завершает вызов без значения
670 Объявляет — TViewModelPtr<FNavigationToolAvaSequence> ParentSequenceItem;
671 Объявляет — UAvaSequence* ParentSequence = nullptr;
673 Объявляет — const TArray<TViewModelPtr<FNavigationToolAvaSequence>> SelectedSequences = GetSelectedSequenceItems();
674 Если (SelectedSequences.Num() == 1)
676   Записывает в ParentSequenceItem значение SelectedSequences[0]
677   Записывает в ParentSequence значение ParentSequenceItem->GetAvaSequence()
680 Объявляет — UAvaSequence* const NewSequence = AvaSequencer->AddSequence(ParentSequence);
681 Если (!NewSequence)
683   Завершает вызов без значения
686 Объявляет — const FNavigationToolViewModelPtr ActualParentItem = ParentSequenceItem.IsValid() ? ParentSequenceItem : NavigationTool->GetTreeRoot().ImplicitPin();
689 Объявляет — const FNavigationToolViewModelPtr NewItem = NavigationTool->FindOrAdd<FNavigationToolAvaSequence>(SharedThis(this) , ActualParentItem, NewSequence);
692 Объявляет — FNavigationToolAddItemParams AddChildItemParams;
693 Записывает в AddChildItemParams.WeakItem значение NewItem
694 Записывает в AddChildItemParams.WeakRelativeItem значение ActualParentItem.AsWeak()
695 Записывает в AddChildItemParams.RelativeDropZone значение EItemDropZone::OntoItem
696 Записывает в AddChildItemParams.Flags значение ENavigationToolAddItemFlags::Select | ENavigationToolAddItemFlags::Transact
697 Записывает в AddChildItemParams.SelectionFlags значение ENavigationToolItemSelectionFlags::SignalSelectionChange | ENavigationToolItemSelectionFlags::ScrollIntoView
700 Вызывает NavigationTool->EnqueueItemAction<FNavigationToolAddItem>(AddChildItemParams)
```

<a id="sym-217028"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanDuplicateSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 703 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanDuplicateSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–706

```
705 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217029"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::DuplicateSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 708 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::DuplicateSelection()
```

AST · строки 708–746

```
710 Объявляет — const IAvaSequencerProvider* const SequencerProvider = GetSequencerProvider();
711 Если (!SequencerProvider)
713   Завершает вызов без значения
716 Объявляет — IAvaSequenceProvider* const SequenceProvider = SequencerProvider->GetSequenceProvider();
717 Если (!SequenceProvider)
719   Завершает вызов без значения
722 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
723 Если (SelectedSequences.IsEmpty())
725   Завершает вызов без значения
728 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
729 Если (!Outer)
731   Завершает вызов без значения
734 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateSequenceTransaction", "Duplicate Sequence"));
736 Вызывает Outer->Modify()
738 Перебор — for (UAvaSequence* const TemplateSequence : SelectedSequences)
740   Если (TemplateSequence)
742     Объявляет — UAvaSequence* const DupedSequence = DuplicateObject<UAvaSequence>(TemplateSequence, Outer);
743     Вызывает SequenceProvider->AddSequence(DupedSequence)
```

<a id="sym-217030"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanDeleteSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 748 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanDeleteSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 748–751

```
750 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217031"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::DeleteSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 753 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::DeleteSelection()
```

AST · строки 753–762

```
755 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
756 Если (!AvaSequencer.IsValid())
758   Завершает вызов без значения
761 Вызывает AvaSequencer->DeleteSequences(TSet<UAvaSequence*> { GetSelectedSequences() })
```

<a id="sym-217032"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanPlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 764 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanPlaySelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217033"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::PlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 769 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::PlaySelection()
```

AST · строки 769–788

```
771 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetSequencerPlaybackObject();
772 Если (!PlaybackObject)
774   Завершает вызов без значения
777 Объявляет — FAvaSequencePlayParams PlaySettings;
778 Записывает в PlaySettings.AdvancedSettings.bRestoreState значение true
780 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
781 Перебор — for (UAvaSequence* const Sequence : SelectedSequences)
783   Если (Sequence)
785     Вызывает PlaybackObject->PlaySequence(Sequence, PlaySettings)
```

<a id="sym-217034"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanContinueSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 790 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanContinueSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 790–793

```
792 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217035"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ContinueSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 795 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ContinueSelection()
```

AST · строки 795–811

```
797 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetSequencerPlaybackObject();
798 Если (!PlaybackObject)
800   Завершает вызов без значения
803 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
804 Перебор — for (UAvaSequence* const Sequence : SelectedSequences)
806   Если (Sequence)
808     Вызывает PlaybackObject->ContinueSequence(Sequence)
```

<a id="sym-217036"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanStopSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 813 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanStopSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217037"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::StopSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 818 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::StopSelection()
```

AST · строки 818–834

```
820 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetSequencerPlaybackObject();
821 Если (!PlaybackObject)
823   Завершает вызов без значения
826 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
827 Перебор — for (UAvaSequence* const Sequence : SelectedSequences)
829   Если (Sequence)
831     Вызывает PlaybackObject->StopSequence(Sequence)
```

<a id="sym-217038"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanExportSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 836 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanExportSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–839

```
838 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217039"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 841 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection()
```

AST · строки 841–886

```
843 Объявляет — IAvaSequencerProvider* const SequencerProvider = const_cast<IAvaSequencerProvider*>(GetSequencerProvider());
844 Если (!SequencerProvider)
846   Завершает вызов без значения
849 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
850 Если (SelectedSequences.IsEmpty())
852   Завершает вызов без значения
855 Объявляет — TArray<TWeakObjectPtr<>> WeakSelectedObjects;
856 Вызывает Algo::Transform(SelectedSequences, WeakSelectedObjects, [](UAvaSequence* const InSequence) { return InSequence; })
861 Вызывает SequencerProvider->ExportSequences(SelectedSequences)
863 Объявляет — FNotificationInfo Info(LOCTEXT("ExportSuccess", "Sequence Exported Successfully!"));
864 Записывает в Info.bUseLargeFont значение false
865 Записывает в Info.bUseSuccessFailIcons значение false
866 Записывает в Info.ExpireDuration значение 5.0f
867 Записывает в Info.HyperlinkText значение LOCTEXT("ShowNewAssetsInContentBrowser", "Show in content browser")
868 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([WeakSelectedObjects]() { TArray<UObject*> SyncObjects; SyncObjects.Reserve(WeakSelectedObjects.Num()); for (const TWeakObjectPtr<> WeakObject : WeakSelectedObjects) { if (UObject* const SyncObject = WeakObject.Get()) { SyncObjects.Add(SyncObject); } } FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); ContentBrowserModule.Get().SyncBrowserToAssets(SyncObjects); })
885 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-217040"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection::__anon38b15e2b0402

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 857 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection::__anon38b15e2b0402(UAvaSequence* const InSequence)
```

Лямбда AST · строки 857–859

```
856 Захват лямбды — []
858 Возвращает InSequence
```

<a id="sym-217041"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection::__anon38b15e2b0502

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 869 · function

```
UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection::__anon38b15e2b0502()
```

Лямбда AST · строки 869–883

```
868 Захват лямбды — [WeakSelectedObjects]
870 Объявляет — TArray<UObject*> SyncObjects;
871 Вызывает SyncObjects.Reserve(WeakSelectedObjects.Num())
873 Перебор — for (const TWeakObjectPtr<> WeakObject : WeakSelectedObjects)
875   Если (UObject* const SyncObject = WeakObject.Get())
877     Вызывает SyncObjects.Add(SyncObject)
881 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
882 Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(SyncObjects)
```

<a id="sym-217042"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanSpawnPlayersForSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 888 · function

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanSpawnPlayersForSelection() const
```

Возвращает результат CanEditOrPlaySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает CanEditOrPlaySelection()
```

<a id="sym-217043"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::SpawnPlayersForSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 893 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::SpawnPlayersForSelection()
```

AST · строки 893–947

```
895 Если (!GEditor)
897   Завершает вызов без значения
900 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = GetSequencerPlaybackObject();
901 Если (!PlaybackObject)
903   Завершает вызов без значения
906 Объявляет — const UObject* const PlaybackContext = PlaybackObject->GetPlaybackContext();
907 Если (!PlaybackContext)
909   Завершает вызов без значения
912 Объявляет — UWorld* const World = PlaybackContext->GetWorld();
913 Если (!World)
915   Завершает вызов без значения
918 Объявляет — UActorFactory* const ActorFactory = GEditor->FindActorFactoryForActorClass(AAvaSequenceActor::StaticClass());
919 Если (!ActorFactory)
921   Завершает вызов без значения
924 Объявляет — const TArray<UAvaSequence*> Sequences = GetSelectedSequences();
925 Если (Sequences.IsEmpty())
927   Завершает вызов без значения
930 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SpawnSequencePlayers", "Spawn Sequence Players"));
932 Перебор — for (UAvaSequence* const Sequence : Sequences)
934   Если (Sequence)
936     Вызывает GEditor->UseActorFactory(ActorFactory, FAssetData(Sequence), &FTransform::Identity)
940 Объявляет — const FText NotifyText = FText::Format(LOCTEXT("SpawnPlayerSuccess", "{0} Sequence Players Spawned Successfully!") , FText::AsNumber(Sequences.Num()));
943 Объявляет — FNotificationInfo Info(NotifyText);
944 Записывает в Info.bUseLargeFont значение false
945 Записывает в Info.bUseSuccessFailIcons значение false
946 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-217044"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyDefaultPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 949 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyDefaultPresetToSelection(FName InPresetName)
```

AST · строки 949–966

```
951 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
952 Если (!SequencerSettings)
954   Завершает вызов без значения
957 Объявляет — const TConstArrayView<FAvaSequencePreset> DefaultSequencePresets = SequencerSettings->GetDefaultSequencePresets();
959 Объявляет — const int32 PresetIndex = DefaultSequencePresets.Find(FAvaSequencePreset(InPresetName));
960 Если (PresetIndex == INDEX_NONE)
962   Завершает вызов без значения
965 Вызывает ApplyPresetToSelection(DefaultSequencePresets[PresetIndex])
```

<a id="sym-217045"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyCustomPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 968 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyCustomPresetToSelection(FName InPresetName)
```

AST · строки 968–983

```
970 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
971 Если (!SequencerSettings)
973   Завершает вызов без значения
976 Объявляет — const FAvaSequencePreset* SequencePreset = SequencerSettings->GetCustomSequencePresets().Find(FAvaSequencePreset(InPresetName));
977 Если (!SequencePreset)
979   Завершает вызов без значения
982 Вызывает ApplyPresetToSelection(*SequencePreset)
```

<a id="sym-217046"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.cpp, строка 985 · function

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyPresetToSelection(const FAvaSequencePreset & InPreset)
```

AST · строки 985–1002

```
987 Объявляет — const TArray<UAvaSequence*> SelectedSequences = GetSelectedSequences();
988 Если (SelectedSequences.IsEmpty())
990   Завершает вызов без значения
993 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplySequencePreset", "Apply Sequence Preset"));
995 Перебор — for (UAvaSequence* const AvaSequence : SelectedSequences)
997   Если (AvaSequence)
999     Вызывает InPreset.ApplyPreset(AvaSequence)
```

<a id="sym-217047"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::FAvaNavigationToolProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 41 · prototype

```
UE::AvaSequencer::FAvaNavigationToolProvider::FAvaNavigationToolProvider(const TSharedRef<IAvaSequencer> & InAvaSequencer)
```

[Разбор связанной реализации](symbols-0217.md#sym-216993)

<a id="sym-217048"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::~FAvaNavigationToolProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 42 · prototype

```
UE::AvaSequencer::FAvaNavigationToolProvider::~FAvaNavigationToolProvider()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217049"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetIdentifier

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 46 · prototype

```
FName UE::AvaSequencer::FAvaNavigationToolProvider::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216994)

<a id="sym-217050"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 48 · prototype

```
TSet<TSubclassOf<UMovieSceneSequence>> UE::AvaSequencer::FAvaNavigationToolProvider::GetSupportedSequenceClasses() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216995)

<a id="sym-217051"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 50 · prototype

```
FText UE::AvaSequencer::FAvaNavigationToolProvider::GetDefaultColumnView() const
```

[Разбор связанной реализации](symbols-0217.md#sym-216996)

<a id="sym-217052"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSaveState

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 52 · prototype

```
FNavigationToolSaveState * UE::AvaSequencer::FAvaNavigationToolProvider::GetSaveState(const SequenceNavigator::INavigationTool & InTool) const
```

Реализация для этой записи пока не установлена.

<a id="sym-217053"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::SetSaveState

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 53 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::SetSaveState(const SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-217054"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::BindCommands

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 55 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0217.md#sym-216999)

<a id="sym-217055"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnActivate

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 57 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnActivate()
```

[Разбор связанной реализации](symbols-0217.md#sym-217000)

<a id="sym-217056"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnDeactivate

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 58 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnDeactivate()
```

[Разбор связанной реализации](symbols-0218.md#sym-217001)

<a id="sym-217057"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumns

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 60 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumns(SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

Реализация для этой записи пока не установлена.

<a id="sym-217058"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 61 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

[Разбор связанной реализации](symbols-0218.md#sym-217003)

<a id="sym-217059"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 62 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendItemChildren(SequenceNavigator::INavigationTool & InTool,const SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0218.md#sym-217004)

<a id="sym-217060"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 66 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

[Разбор связанной реализации](symbols-0218.md#sym-217007)

<a id="sym-217061"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetNavigationTool

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 74 · prototype

```
TSharedPtr<SequenceNavigator::INavigationTool> UE::AvaSequencer::FAvaNavigationToolProvider::GetNavigationTool() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217008)

<a id="sym-217062"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSceneInterface

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 75 · prototype

```
IAvaSceneInterface * UE::AvaSequencer::FAvaNavigationToolProvider::GetSceneInterface(const SequenceNavigator::INavigationTool & InTool) const
```

Реализация для этой записи пока не установлена.

<a id="sym-217063"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequenceProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 76 · prototype

```
IAvaSequenceProvider * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequenceProvider(const SequenceNavigator::INavigationTool & InTool) const
```

Реализация для этой записи пока не установлена.

<a id="sym-217064"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerProvider

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 77 · prototype

```
const IAvaSequencerProvider * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerProvider() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217011)

<a id="sym-217065"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerPlaybackObject

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 78 · prototype

```
IAvaSequencePlaybackObject * UE::AvaSequencer::FAvaNavigationToolProvider::GetSequencerPlaybackObject() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217012)

<a id="sym-217066"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanEditOrPlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 80 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanEditOrPlaySelection(const int32 InMinNumSelected=1,const int32 InMaxNumSelected=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217013)

<a id="sym-217067"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolToolBar

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 82 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolToolBar()
```

[Разбор связанной реализации](symbols-0218.md#sym-217014)

<a id="sym-217068"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemContextMenu

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 83 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemContextMenu()
```

[Разбор связанной реализации](symbols-0218.md#sym-217015)

<a id="sym-217069"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolToolBarExtension

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 85 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolToolBarExtension()
```

[Разбор связанной реализации](symbols-0218.md#sym-217016)

<a id="sym-217070"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolItemContextMenuExtension

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 86 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RemoveToolItemContextMenuExtension()
```

[Разбор связанной реализации](symbols-0218.md#sym-217017)

<a id="sym-217071"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemDragDropOp

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 88 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExtendToolItemDragDropOp(SequenceNavigator::FNavigationToolItemDragDropOp & InDragDropOp)
```

[Разбор связанной реализации](symbols-0218.md#sym-217018)

<a id="sym-217072"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::OnSequenceAdded

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 90 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::OnSequenceAdded(UAvaSequence * const InAvaSequence)
```

[Разбор связанной реализации](symbols-0218.md#sym-217019)

<a id="sym-217073"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 92 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::GeneratePresetMenu(UToolMenu * const InToolMenu)
```

[Разбор связанной реализации](symbols-0218.md#sym-217020)

<a id="sym-217074"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequenceItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 94 · prototype

```
TArray<Sequencer::TViewModelPtr<SequenceNavigator::FNavigationToolAvaSequence>> UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequenceItems() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217022)

<a id="sym-217075"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequences

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 95 · prototype

```
TArray<UAvaSequence * > UE::AvaSequencer::FAvaNavigationToolProvider::GetSelectedSequences() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217023)

<a id="sym-217076"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanRelabelSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 97 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanRelabelSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217024)

<a id="sym-217077"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::RelabelSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 98 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::RelabelSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217025)

<a id="sym-217078"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanAddSequenceToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 100 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanAddSequenceToSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217026)

<a id="sym-217079"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::AddSequenceToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 101 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::AddSequenceToSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217027)

<a id="sym-217080"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanDuplicateSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 103 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanDuplicateSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217028)

<a id="sym-217081"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::DuplicateSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 104 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::DuplicateSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217029)

<a id="sym-217082"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanDeleteSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 106 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanDeleteSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217030)

<a id="sym-217083"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::DeleteSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 107 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::DeleteSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217031)

<a id="sym-217084"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanPlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 109 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanPlaySelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217032)

<a id="sym-217085"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::PlaySelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 110 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::PlaySelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217033)

<a id="sym-217086"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanContinueSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 112 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanContinueSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217034)

<a id="sym-217087"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ContinueSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 113 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ContinueSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217035)

<a id="sym-217088"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanStopSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 115 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanStopSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217036)

<a id="sym-217089"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::StopSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 116 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::StopSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217037)

<a id="sym-217090"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanExportSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 118 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanExportSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217038)

<a id="sym-217091"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 119 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ExportSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217039)

<a id="sym-217092"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::CanSpawnPlayersForSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 121 · prototype

```
bool UE::AvaSequencer::FAvaNavigationToolProvider::CanSpawnPlayersForSelection() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217042)

<a id="sym-217093"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::SpawnPlayersForSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 122 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::SpawnPlayersForSelection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217043)

<a id="sym-217094"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyDefaultPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 124 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyDefaultPresetToSelection(const FName InPresetName)
```

[Разбор связанной реализации](symbols-0218.md#sym-217044)

<a id="sym-217095"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyCustomPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 125 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyCustomPresetToSelection(const FName InPresetName)
```

[Разбор связанной реализации](symbols-0218.md#sym-217045)

<a id="sym-217096"></a>

## UE::AvaSequencer::FAvaNavigationToolProvider::ApplyPresetToSelection

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaNavigationToolProvider.h, строка 126 · prototype

```
void UE::AvaSequencer::FAvaNavigationToolProvider::ApplyPresetToSelection(const FAvaSequencePreset & InPreset)
```

[Разбор связанной реализации](symbols-0218.md#sym-217046)

<a id="sym-217097"></a>

## FAvaSequenceNavigatorCommands::RegisterCommands

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaSequenceNavigatorCommands.cpp, строка 7 · function

```
void FAvaSequenceNavigatorCommands::RegisterCommands()
```

AST · строки 7–44

```
9 Вызывает UI_COMMAND(AddNew , "Add New" , "Adds a new embedded Sequence to the level" , EUserInterfaceActionType::Button , FInputChord())
15 Вызывает UI_COMMAND(PlaySelected , "Play" , "Plays all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
21 Вызывает UI_COMMAND(ContinueSelected , "Continue" , "Continues all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
27 Вызывает UI_COMMAND(StopSelected , "Stop" , "Stops all selected Sequences" , EUserInterfaceActionType::Button , FInputChord())
33 Вызывает UI_COMMAND(ExportSequence , "Export" , "Exports the Sequence into its own Asset" , EUserInterfaceActionType::Button , FInputChord())
39 Вызывает UI_COMMAND(SpawnSequencePlayer , "Spawn Sequence Player" , "Spawns a Sequence Player for the selected Sequence" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-217098"></a>

## FAvaSequenceNavigatorCommands::FAvaSequenceNavigatorCommands

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaSequenceNavigatorCommands.h, строка 11 · function

```
FAvaSequenceNavigatorCommands::FAvaSequenceNavigatorCommands()
```

AST · строки 11–17

```
12 Инициализирует — : TCommands<FAvaSequenceNavigatorCommands>(TEXT("AvaSequenceNavigatorCommands") , NSLOCTEXT("MotionDesignSequenceNavigatorCommands", "MotionDesignSequenceNavigatorCommands", "Motion Design Sequence Navigator Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-217099"></a>

## FAvaSequenceNavigatorCommands::RegisterCommands

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvaSequenceNavigatorCommands.h, строка 19 · prototype

```
void FAvaSequenceNavigatorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0218.md#sym-217097)

<a id="sym-217100"></a>

## FAvalancheSequenceNavigatorModule::StartupModule

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.cpp, строка 18 · function

```
void FAvalancheSequenceNavigatorModule::StartupModule()
```

AST · строки 18–27

```
20 Вызывает FAvaSequenceNavigatorCommands::Register()
22 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
24   Записывает в SequencerCreatedHandle значение SequencerModule->RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FAvalancheSequenceNavigatorModule::OnSequencerCreated))
```

<a id="sym-217101"></a>

## FAvalancheSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.cpp, строка 29 · function

```
void FAvalancheSequenceNavigatorModule::ShutdownModule()
```

AST · строки 29–38

```
31 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
33   Вызывает SequencerModule->UnregisterOnSequencerCreated(SequencerCreatedHandle)
34   Вызывает SequencerCreatedHandle.Reset()
37 Вызывает FAvaSequenceNavigatorCommands::Unregister()
```

<a id="sym-217102"></a>

## FAvalancheSequenceNavigatorModule::OnSequencerCreated

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.cpp, строка 40 · function

```
void FAvalancheSequenceNavigatorModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 40–54

```
42 Записывает в SequencerClosedHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FAvalancheSequenceNavigatorModule::OnSequencerClosed)
44 Если (UObject* const PlaybackContextObject = InSequencer->GetPlaybackContext())
46   Если (UWorld* const World = PlaybackContextObject->GetWorld())
48     Если (UAvaSequencerSubsystem* const SequencerSubsystem = World->GetSubsystem<UAvaSequencerSubsystem>())
50       Записывает в AvaSequencerCreatedHandle значение SequencerSubsystem->OnSequencerCreated().AddRaw(this, &FAvalancheSequenceNavigatorModule::OnAvaSequencerCreated)
```

<a id="sym-217103"></a>

## FAvalancheSequenceNavigatorModule::OnSequencerClosed

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.cpp, строка 56 · function

```
void FAvalancheSequenceNavigatorModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 56–70

```
58 Если (!NavigationToolProvider.IsValid())
60   Завершает вызов без значения
63 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*InSequencer);
65 Если (FNavigationToolExtender::UnregisterToolProvider(ToolId, NavigationToolProvider->GetIdentifier()))
67   Вызывает NavigationToolProvider.Reset()
68   Вызывает SequencerClosedHandle.Reset()
```

<a id="sym-217104"></a>

## FAvalancheSequenceNavigatorModule::OnAvaSequencerCreated

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.cpp, строка 72 · function

```
void FAvalancheSequenceNavigatorModule::OnAvaSequencerCreated(const TSharedRef<IAvaSequencer> InAvaSequencer)
```

AST · строки 72–96

```
74 Объявляет — const TSharedPtr<ISequencer> Sequencer = InAvaSequencer->GetSequencerPtr();
75 Если (!Sequencer.IsValid())
77   Завершает вызов без значения
80 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*Sequencer);
82 Объявляет — const TSharedPtr<FNavigationToolProvider> FoundProvider = FNavigationToolExtender::FindToolProvider(ToolId , FAvaNavigationToolProvider::Identifier);
84 Если (!FoundProvider.IsValid())
86   Записывает в NavigationToolProvider значение MakeShared<FAvaNavigationToolProvider>(InAvaSequencer)
87   Если (NavigationToolProvider->IsSequenceSupported(Sequencer->GetRootMovieSceneSequence()))
89     Вызывает FNavigationToolExtender::RegisterToolProvider(Sequencer.ToSharedRef(), NavigationToolProvider.ToSharedRef())
91   Иначе
93     Вызывает NavigationToolProvider.Reset()
```

<a id="sym-217105"></a>

## FAvalancheSequenceNavigatorModule::StartupModule

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.h, строка 21 · prototype

```
void FAvalancheSequenceNavigatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0218.md#sym-217100)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-217106"></a>

## FAvalancheSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.h, строка 22 · prototype

```
void FAvalancheSequenceNavigatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0218.md#sym-217101)

<a id="sym-217107"></a>

## FAvalancheSequenceNavigatorModule::OnSequencerCreated

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.h, строка 26 · prototype

```
void FAvalancheSequenceNavigatorModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0218.md#sym-217102)

<a id="sym-217108"></a>

## FAvalancheSequenceNavigatorModule::OnSequencerClosed

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.h, строка 27 · prototype

```
void FAvalancheSequenceNavigatorModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0218.md#sym-217103)

<a id="sym-217109"></a>

## FAvalancheSequenceNavigatorModule::OnAvaSequencerCreated

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/AvalancheSequenceNavigatorModule.h, строка 29 · prototype

```
void FAvalancheSequenceNavigatorModule::OnAvaSequencerCreated(const TSharedRef<IAvaSequencer> InAvaSequencer)
```

[Разбор связанной реализации](symbols-0218.md#sym-217104)

<a id="sym-217110"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.cpp, строка 16 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FAvaNavigationToolStatusColumn)
```

Возвращает результат LOCTEXT с аргументами "StatusColumn", "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–21

```
20 Возвращает LOCTEXT("StatusColumn", "Status")
```

<a id="sym-217111"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetIconBrush

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.cpp, строка 23 · function

```
const FSlateBrush * UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetIconBrush() const
```

AST · строки 23–26

```
25 Возвращает FAppStyle::GetBrush(TEXT("FoliageEditMode.BubbleBorder"))
```

<a id="sym-217112"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructHeaderRowColumn

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InToolView,const float InFillSize)
```

AST · строки 28–40

```
30 Объявляет — const FName ColumnId = GetColumnId();
32 Возвращает SHeaderRow::Column(ColumnId) .FillWidth(InFillSize) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Center) .DefaultLabel(GetColumnDisplayNameText()) .OnGetMenuContent(InToolView, &INavigationToolView::GetColumnMenuContent, ColumnId)
```

<a id="sym-217113"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructRowWidget

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.cpp, строка 42 · function

```
TSharedRef<SWidget> UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

AST · строки 42–64

```
46 Если (!InItem.AsModel()->IsA<FNavigationToolAvaSequence>())
48   Возвращает SNullWidget::NullWidget
51 Объявляет — const TSharedPtr<INavigationTool> OwnerTool = InView->GetOwnerTool();
52 Если (!OwnerTool.IsValid())
54   Возвращает SNullWidget::NullWidget
57 Объявляет — const TSharedPtr<ISequencer> Sequencer = OwnerTool->GetSequencer();
58 Если (!Sequencer.IsValid())
60   Возвращает SNullWidget::NullWidget
63 Возвращает SNew(SAvaNavigationToolStatus, InItem, InView, InRow, Sequencer.ToSharedRef())
```

<a id="sym-217114"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 17 · prototype

```
UE::SequenceNavigator::FAvaNavigationToolStatusColumn::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FAvaNavigationToolStatusColumn,FNavigationToolColumn)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-217115"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::StaticColumnId

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 20 · function

```
FName UE::SequenceNavigator::FAvaNavigationToolStatusColumn::StaticColumnId()
```

Возвращает результат TEXT с аргументами "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("Status")
```

<a id="sym-217116"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetColumnId

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 24 · function

```
FName UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetColumnId() const
```

Возвращает результат StaticColumnId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает StaticColumnId()
```

<a id="sym-217117"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetColumnDisplayNameText

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 25 · prototype

```
FText UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetColumnDisplayNameText() const
```

Реализация для этой записи пока не установлена.

<a id="sym-217118"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetIconBrush

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 26 · prototype

```
const FSlateBrush * UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217111)

<a id="sym-217119"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ShouldShowColumnByDefault

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 27 · function

```
bool UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ShouldShowColumnByDefault() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-217120"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetFillWidth

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 28 · function

```
float UE::SequenceNavigator::FAvaNavigationToolStatusColumn::GetFillWidth() const
```

AST · строки 28–28

```
28 Возвращает 10.f
```

<a id="sym-217121"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructHeaderRowColumn

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 29 · prototype

```
SHeaderRow::FColumn::FArguments UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructHeaderRowColumn(const TSharedRef<INavigationToolView> & InToolView,const float InFillSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217112)

<a id="sym-217122"></a>

## UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructRowWidget

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/AvaNavigationToolStatusColumn.h, строка 30 · prototype

```
TSharedRef<SWidget> UE::SequenceNavigator::FAvaNavigationToolStatusColumn::ConstructRowWidget(const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRow)
```

[Разбор связанной реализации](symbols-0218.md#sym-217113)

<a id="sym-217123"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::Construct

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.cpp, строка 23 · function

```
void UE::SequenceNavigator::SAvaNavigationToolStatus::Construct(const FArguments & InArgs,const FNavigationToolViewModelPtr & InItem,const TSharedRef<INavigationToolView> & InView,const TSharedRef<SNavigationToolTreeRow> & InRowWidget,const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 23–64

```
29 Записывает в WeakItem значение InItem
30 Записывает в WeakView значение InView
31 Записывает в WeakRowWidget значение InRowWidget
32 Записывает в WeakSequencer значение InSequencer
34 Объявляет — const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItem = InItem.ImplicitCast();
35 Если (!AvaSequenceItem.IsValid())
37   Завершает вызов без значения
40 Операция — ChildSlot [ SNew(SBox) .Padding(5.f, 2.f) [ SNew(SOverlay) + SOverlay::Slot() .Padding(1.f, 1.f) [ SNew(SProgressBar) .Percent(this, &SAvaNavigationToolStatus::GetProgressPercent) .Visibility(EVisibility::Visible) ] + SOverlay::Slot() .Padding(1.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaNavigationToolStatus::GetProgressText) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>(TEXT("SmallText"))) .Justification(ETextJustify::Type::Center) ] ] ]
```

<a id="sym-217124"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::Tick

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.cpp, строка 66 · function

```
void UE::SequenceNavigator::SAvaNavigationToolStatus::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 66–135

```
68 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
69 Если (!Sequencer.IsValid())
71   Завершает вызов без значения
74 Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
75 Если (!Item.IsValid())
77   Завершает вызов без значения
80 Объявляет — const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItem = Item.ImplicitCast();
81 Если (!AvaSequenceItem.IsValid())
83   Завершает вызов без значения
86 Объявляет — UAvaSequence* const Sequence = AvaSequenceItem->GetAvaSequence();
87 Если (!Sequence)
89   Завершает вызов без значения
92 Объявляет — IAvaSceneInterface* const SceneInterface = FAvaSequencerUtils::GetSceneInterface(Sequencer.ToSharedRef());
93 Если (!SceneInterface)
95   Завершает вызов без значения
98 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = SceneInterface->GetPlaybackObject();
99 Если (!PlaybackObject)
101   Завершает вызов без значения
104 Объявляет — UAvaSequencePlayer* const Player = PlaybackObject->GetSequencePlayer(Sequence);
106 Записывает в bSequenceInProgress значение Player != nullptr
107 Если (bSequenceInProgress)
109   Объявляет — const EMovieScenePlayerStatus::Type Status = Player->GetPlaybackStatus();
110   Записывает в CurrentFrame значение Player->GetCurrentTime().ConvertTo(Player->GetDisplayRate())
111   Записывает в TotalFrames значение Player->GetDuration().ConvertTo(Player->GetDisplayRate())
113   Объявляет — FFormatNamedArguments Args;
114   Если (Status == EMovieScenePlayerStatus::Playing)
116     Вызывает Args.Add("Status", LOCTEXT("SequenceStatus_Playing", "Playing"))
118   Иначе
120     Вызывает Args.Add("Status", LOCTEXT("SequenceStatus_Stopped" , "Stopped"))
122   Вызывает Args.Add("Current", FText::AsNumber(CurrentFrame.GetFrame().Value))
123   Вызывает Args.Add("Total", FText::AsNumber(TotalFrames.GetFrame().Value))
125   Записывает в StatusText значение FText::Format(LOCTEXT("SequenceStatus_Text", "{Status} ({Current} / {Total})"), Args)
127   Записывает в Progress значение FMath::IsNearlyZero(TotalFrames.AsDecimal()) ? 0.f : (CurrentFrame.AsDecimal() / TotalFrames.AsDecimal())
130 Иначе
132   Записывает в StatusText значение LOCTEXT("SequenceStatus_Unknown", "Not Playing")
133   Записывает в Progress значение 0.f
```

<a id="sym-217125"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressText

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.cpp, строка 137 · function

```
FText UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressText() const
```

AST · строки 137–140

```
139 Возвращает StatusText
```

<a id="sym-217126"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressPercent

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.cpp, строка 142 · function

```
TOptional<float> UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressPercent() const
```

AST · строки 142–145

```
144 Возвращает Progress
```

<a id="sym-217127"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::SLATE_BEGIN_ARGS

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.h, строка 21 · function

```
UE::SequenceNavigator::SAvaNavigationToolStatus::SLATE_BEGIN_ARGS(SAvaNavigationToolStatus)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-217128"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::SLATE_END_ARGS

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.h, строка 22 · prototype

```
UE::SequenceNavigator::SAvaNavigationToolStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-217129"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::Tick

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.h, строка 32 · prototype

```
void UE::SequenceNavigator::SAvaNavigationToolStatus::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217124)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-217130"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressText

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.h, строка 35 · prototype

```
FText UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressText() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217125)

<a id="sym-217131"></a>

## UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressPercent

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Columns/SAvaNavigationToolStatus.h, строка 37 · prototype

```
TOptional<float> UE::SequenceNavigator::SAvaNavigationToolStatus::GetProgressPercent() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217126)

<a id="sym-217132"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 22 · prototype

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolAvaSequenceDropHandler)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-217133"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::FNavigationToolAvaSequenceDropHandler

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 24 · function

```
UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::FNavigationToolAvaSequenceDropHandler(const TWeakPtr<IAvaSequencer> & InWeakAvaSequencer)
```

AST · строки 24–27

```
25 Инициализирует — : WeakAvaSequencer(InWeakAvaSequencer)
26 Пустое тело функции.
```

<a id="sym-217134"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::IsDraggedItemSupported

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 29 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::IsDraggedItemSupported(const FNavigationToolViewModelPtr & InDraggedItem) const
```

AST · строки 29–32

```
31 Возвращает InDraggedItem.AsModel()->IsA<FNavigationToolAvaSequence>()
```

<a id="sym-217135"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::CanDrop

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 34 · function

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::CanDrop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

AST · строки 34–99

```
37 Объявляет — const bool bTargetIsRoot = (InTargetItem->GetItemId() == FNavigationToolItemId::RootId);
39 Объявляет — UAvaSequence* TargetAvaSequence = nullptr;
41 Если (!bTargetIsRoot)
43   Если (FNavigationToolAvaSequence* const TargetAvaSequenceItem = InTargetItem.AsModel()->CastThis<FNavigationToolAvaSequence>())
45     Записывает в TargetAvaSequence значение TargetAvaSequenceItem->GetAvaSequence()
47   Если (!TargetAvaSequence)
49     Возвращает TOptional<EItemDropZone>()
53 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
55   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
56   Если (!Item.IsValid())
58     Переходит к следующей итерации — continue;
62   Объявляет — const FNavigationToolAvaSequence* const AvaSequenceItemToMove = Item.AsModel()->CastThis<FNavigationToolAvaSequence>();
63   Если (!AvaSequenceItemToMove)
65     Возвращает TOptional<EItemDropZone>()
69   Объявляет — UAvaSequence* const AvaSequenceToMove = AvaSequenceItemToMove->GetAvaSequence();
70   Если (!AvaSequenceToMove || AvaSequenceToMove == TargetAvaSequence)
72     Возвращает TOptional<EItemDropZone>()
75   Если (!bTargetIsRoot && TargetAvaSequence)
77     Если (TargetAvaSequence->GetChildren().Contains(AvaSequenceToMove))
79       Возвращает TOptional<EItemDropZone>()
84 Выбор ветви — switch (ActionType)
86   Ветка ENavigationToolDragDropActionType::Move
88     Если (!WeakItems.Contains(InTargetItem))
90       Возвращает InDropZone
92     Выходит из ближайшего цикла или switch — break;
94   Ветка ENavigationToolDragDropActionType::Copy
95     Возвращает InDropZone
98 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-217136"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::Drop

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 101 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::Drop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

AST · строки 101–118

```
103 Выбор ветви — switch (ActionType)
105   Ветка ENavigationToolDragDropActionType::Move
106     Вызывает MoveItems(InDropZone, InTargetItem)
107     Выходит из ближайшего цикла или switch — break;
109   Ветка ENavigationToolDragDropActionType::Copy
110     Вызывает DuplicateItems(WeakItems, InTargetItem, InDropZone)
111     Выходит из ближайшего цикла или switch — break;
113   Ветка default
114     Возвращает false
117 Возвращает true
```

<a id="sym-217137"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 120 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

AST · строки 120–166

```
122 Объявляет — using namespace UE::Sequencer;
124 Объявляет — TArray<TSharedPtr<INavigationToolItemAction>> ItemActions;
126 Объявляет — FNavigationToolAddItemParams AddParams;
127 Записывает в AddParams.WeakRelativeItem значение InTargetItem
128 Записывает в AddParams.RelativeDropZone значение InDropZone
129 Записывает в AddParams.Flags значение ENavigationToolAddItemFlags::Select | ENavigationToolAddItemFlags::Transact
130 Записывает в AddParams.SelectionFlags значение ENavigationToolItemSelectionFlags::AppendToCurrentSelection
132 Объявляет — const TSet<FNavigationToolViewModelWeakPtr> WeakDraggedItemSet(WeakItems);
135 Вызывает WeakItems.RemoveAll([&WeakDraggedItemSet](const FNavigationToolViewModelWeakPtr& InWeakItem) { if (const FNavigationToolViewModelPtr Item = InWeakItem.Pin()) { const FNavigationToolViewModelPtr ItemParent = Item->GetParent(); return !ItemParent.IsValid() || WeakDraggedItemSet.Contains(ItemParent); } return false; })
147 Если (InDropZone == EItemDropZone::OntoItem)
149   Вызывает Algo::Reverse(WeakItems)
152 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : WeakItems)
154   Если (const FNavigationToolViewModelPtr Item = WeakItem.Pin())
157     Если (const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItemToMove = Item.ImplicitCast())
159       Записывает в AddParams.WeakItem значение AvaSequenceItemToMove
160       Вызывает ItemActions.Add(MakeShared<FNavigationToolAddItem>(AddParams))
165 Вызывает InTargetItem->GetOwnerTool().EnqueueItemActions(MoveTemp(ItemActions))
```

<a id="sym-217138"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems::__anonac85674e0102

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 136 · function

```
UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems::__anonac85674e0102(const FNavigationToolViewModelWeakPtr& InWeakItem)
```

Лямбда AST · строки 136–144

```
135 Захват лямбды — [&WeakDraggedItemSet]
137 Если (const FNavigationToolViewModelPtr Item = InWeakItem.Pin())
139   Объявляет — const FNavigationToolViewModelPtr ItemParent = Item->GetParent();
140   Возвращает !ItemParent.IsValid() || WeakDraggedItemSet.Contains(ItemParent)
143 Возвращает false
```

<a id="sym-217139"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::DuplicateItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.cpp, строка 168 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::DuplicateItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const FNavigationToolViewModelWeakPtr & InWeakRelativeItem,const TOptional<EItemDropZone> & InRelativeDropZone)
```

AST · строки 168–237

```
172 Объявляет — using namespace UE::Sequencer;
174 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = WeakAvaSequencer.Pin();
175 Если (!AvaSequencer.IsValid())
177   Завершает вызов без значения
180 Объявляет — const IAvaSequencerProvider& SequencerProvider = AvaSequencer->GetProvider();
182 Объявляет — IAvaSequenceProvider* const SequenceProvider = SequencerProvider.GetSequenceProvider();
183 Если (!SequenceProvider)
185   Завершает вызов без значения
188 Объявляет — UObject* const Outer = SequenceProvider->ToUObject();
189 Если (!Outer)
191   Завершает вызов без значения
195 Объявляет — TSet<UAvaSequence*> SequencesToDuplicate;
197 Перебор — for (const FNavigationToolViewModelWeakPtr& WeakItem : InWeakItems)
199   Объявляет — const FNavigationToolViewModelPtr Item = WeakItem.Pin();
200   Если (!Item.IsValid())
202     Переходит к следующей итерации — continue;
205   Объявляет — const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItem = Item.ImplicitCast();
206   Если (!AvaSequenceItem.IsValid())
208     Переходит к следующей итерации — continue;
211   Объявляет — UAvaSequence* const TemplateSequence = AvaSequenceItem->GetAvaSequence();
212   Если (!TemplateSequence)
214     Переходит к следующей итерации — continue;
217   Вызывает SequencesToDuplicate.Add(TemplateSequence)
220 Если (SequencesToDuplicate.IsEmpty())
222   Завершает вызов без значения
226 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DuplicateSequencesTransaction", "Duplicate Sequence(s)"));
228 Вызывает Outer->Modify()
230 Перебор — for (const UAvaSequence* const TemplateSequence : SequencesToDuplicate)
232   Если (UAvaSequence* const DupedSequence = DuplicateObject<UAvaSequence>(TemplateSequence, Outer))
234     Вызывает SequenceProvider->AddSequence(DupedSequence)
```

<a id="sym-217140"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::UE_SEQUENCER_DECLARE_CASTABLE_API

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 21 · prototype

```
UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FNavigationToolAvaSequenceDropHandler,FNavigationToolItemDropHandler)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-217141"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::FNavigationToolAvaSequenceDropHandler

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 24 · prototype

```
UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::FNavigationToolAvaSequenceDropHandler(const TWeakPtr<IAvaSequencer> & InWeakAvaSequencer)
```

[Разбор связанной реализации](symbols-0218.md#sym-217133)

<a id="sym-217142"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::IsDraggedItemSupported

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 28 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::IsDraggedItemSupported(const FNavigationToolViewModelPtr & InDraggedItem) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217134)

Комментарий исходника

```
~ Begin FNavigationToolItemDropHandler
```

<a id="sym-217143"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::CanDrop

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 29 · prototype

```
TOptional<EItemDropZone> UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::CanDrop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217135)

<a id="sym-217144"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::Drop

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 31 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::Drop(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0218.md#sym-217136)

<a id="sym-217145"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 34 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::MoveItems(const EItemDropZone InDropZone,const FNavigationToolViewModelPtr & InTargetItem)
```

[Разбор связанной реализации](symbols-0218.md#sym-217137)

<a id="sym-217146"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::DuplicateItems

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/DragDrop/NavigationToolAvaSequenceDropHandler.h, строка 36 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequenceDropHandler::DuplicateItems(const TArray<FNavigationToolViewModelWeakPtr> & InWeakItems,const FNavigationToolViewModelWeakPtr & InWeakRelativeItem,const TOptional<EItemDropZone> & InRelativeDropZone)
```

[Разбор связанной реализации](symbols-0218.md#sym-217139)

<a id="sym-217147"></a>

## UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 22 · function

```
UE::SequenceNavigator::UE_SEQUENCER_DEFINE_CASTABLE(FNavigationToolAvaSequence)
```

Границы Ctags · строки 22–33

```
32 Пустое тело функции.
```

<a id="sym-217148"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::AddChild

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 35 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

AST · строки 35–96

```
37 Объявляет — const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItemToAdd = InAddItemParams.WeakItem.ImplicitPin();
38 Если (!AvaSequenceItemToAdd.IsValid())
40   Возвращает false
43 Если (!CanAddChild(AvaSequenceItemToAdd))
45   Возвращает false
48 Вызывает AddChildChecked(InAddItemParams)
50 Объявляет — UAvaSequence* const ParentAvaSequence = GetAvaSequence();
51 Объявляет — UAvaSequence* const AvaSequenceToAdd = AvaSequenceItemToAdd->GetAvaSequence();
53 Объявляет — const TArray<TWeakObjectPtr<UAvaSequence>> TargetChildren = ParentAvaSequence->GetChildren();
54 Если (TargetChildren.Contains(AvaSequenceToAdd))
56   Возвращает false
60 Если (UAvaSequence* const AvaSequenceToMoveParent = AvaSequenceToAdd->GetParent())
62   Вызывает AvaSequenceToMoveParent->RemoveChild(AvaSequenceToAdd)
66 Если (ParentAvaSequence == AvaSequenceToAdd->GetParent())
68   Вызывает ParentAvaSequence->RemoveChild(AvaSequenceToAdd)
70   Если (UAvaSequence* const TargetParent = ParentAvaSequence->GetParent())
72     Вызывает TargetParent->AddChild(AvaSequenceToAdd)
75   Возвращает true
79 Объявляет — UAvaSequence* CurrentItem = ParentAvaSequence;
80 Цикл с условием — while (CurrentItem)
82   Если (CurrentItem->GetParent() == AvaSequenceToAdd)
84     Вызывает AvaSequenceToAdd->RemoveChild(CurrentItem)
85     Вызывает CurrentItem->SetParent(AvaSequenceToAdd->GetParent())
87     Выходит из ближайшего цикла или switch — break;
90   Записывает в CurrentItem значение CurrentItem->GetParent()
93 Вызывает ParentAvaSequence->AddChild(AvaSequenceToAdd)
95 Возвращает true
```

<a id="sym-217149"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::RemoveChild

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 98 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

AST · строки 98–125

```
100 Объявляет — const FNavigationToolViewModelPtr ItemToRemove = InRemoveItemParams.WeakItem.Pin();
101 Если (!ItemToRemove.IsValid())
103   Возвращает false
107 Если (!WeakChildren.Contains(InRemoveItemParams.WeakItem))
109   Возвращает false
112 Если (const TViewModelPtr<FNavigationToolAvaSequence> AvaSequenceItemToRemove = ItemToRemove.ImplicitCast())
114   Если (UAvaSequence* const AvaSequenceToRemove = AvaSequenceItemToRemove->GetAvaSequence())
117     Если (UAvaSequence* const AvaSequenceToRemoveParent = AvaSequenceToRemove->GetParent())
119       Вызывает AvaSequenceToRemoveParent->RemoveChild(AvaSequenceToRemove)
124 Возвращает RemoveChildChecked(ItemToRemove)
```

<a id="sym-217150"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 127 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 127–172

```
129 Вызывает FNavigationToolSequence::FindChildren(OutWeakChildren, bInRecursive)
131 Объявляет — UAvaSequence* const AvaSequence = GetAvaSequence();
132 Если (!AvaSequence)
134   Завершает вызов без значения
137 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
138 Если (!Sequencer.IsValid())
140   Завершает вызов без значения
143 Объявляет — const TSharedPtr<FNavigationToolProvider> Provider = GetProvider();
144 Если (!Provider.IsValid())
146   Завершает вызов без значения
149 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> ChildSequences = AvaSequence->GetChildren();
150 Вызывает ChildSequences.RemoveAll([](const TWeakObjectPtr<UAvaSequence>& InChild) { return !InChild.IsValid(); })
154 Вызывает ChildSequences.Sort([](const TWeakObjectPtr<UAvaSequence>& InA, const TWeakObjectPtr<UAvaSequence>& InB) { return InA->GetDisplayName().CompareTo(InB->GetDisplayName()) > 0; })
159 Объявляет — const TSharedRef<FNavigationToolProvider> ProviderRef = Provider.ToSharedRef();
160 Объявляет — const FNavigationToolViewModelPtr ParentItem = AsItemViewModel();
162 Перебор — for (const TWeakObjectPtr<UAvaSequence>& SequenceWeak : ChildSequences)
164   Объявляет — const FNavigationToolViewModelPtr NewItem = Tool.FindOrAdd<FNavigationToolAvaSequence>(ProviderRef , ParentItem, SequenceWeak.Get());
166   Вызывает OutWeakChildren.Add(NewItem)
167   Если (bInRecursive)
169     Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-217151"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren::__anon546e8c6a0102

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 151 · function

```
UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren::__anon546e8c6a0102(const TWeakObjectPtr<UAvaSequence>& InChild)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — []
152 Возвращает !InChild.IsValid()
```

<a id="sym-217152"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren::__anon546e8c6a0202

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 155 · function

```
UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren::__anon546e8c6a0202(const TWeakObjectPtr<UAvaSequence>& InA, const TWeakObjectPtr<UAvaSequence>& InB)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — []
156 Возвращает InA->GetDisplayName().CompareTo(InB->GetDisplayName()) > 0
```

<a id="sym-217153"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetItemProxies

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 174 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

Передаёт управление FNavigationToolSequence::GetItemProxies с аргументами OutItemProxies. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает FNavigationToolSequence::GetItemProxies(OutItemProxies)
```

<a id="sym-217154"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CanRename

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 179 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::CanRename() const
```

AST · строки 179–182

```
181 Возвращает GetAvaSequence() != nullptr
```

<a id="sym-217155"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::Rename

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 184 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::Rename(const FText & InNewName)
```

AST · строки 184–205

```
186 Объявляет — UAvaSequence* const UnderlyingSequence = GetAvaSequence();
187 Если (!UnderlyingSequence)
189   Завершает вызов без значения
192 Объявляет — const FString NewNameString = InNewName.ToString();
194 Если (NewNameString.Equals(UnderlyingSequence->GetLabel().ToString(), ESearchCase::CaseSensitive))
196   Завершает вызов без значения
199 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AvaSequenceRename", "Rename Sequence"));
201 Вызывает UnderlyingSequence->Modify()
202 Вызывает UnderlyingSequence->SetLabel(FName(NewNameString))
204 Вызывает Tool.NotifyToolItemRenamed(SharedThis(this))
```

<a id="sym-217156"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CanDelete

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 207 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::CanDelete() const
```

AST · строки 207–210

```
209 Возвращает GetAvaSequence() != nullptr
```

<a id="sym-217157"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::Delete

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 212 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::Delete()
```

AST · строки 212–235

```
214 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
215 Если (!Sequencer.IsValid())
217   Возвращает false
220 Объявляет — UAvaSequence* const AvaSequence = GetAvaSequence();
221 Если (!AvaSequence)
223   Возвращает false
226 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = FAvaSequencerUtils::GetAvaSequencer(Sequencer.ToSharedRef());
227 Если (!AvaSequencer.IsValid())
229   Возвращает false
232 Вызывает AvaSequencer->DeleteSequences({ AvaSequence })
234 Возвращает true
```

<a id="sym-217158"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetDisplayName

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 237 · function

```
FText UE::SequenceNavigator::FNavigationToolAvaSequence::GetDisplayName() const
```

AST · строки 237–244

```
239 Если (const UAvaSequence* const AvaSequence = GetAvaSequence())
241   Возвращает AvaSequence->GetDisplayName()
243 Возвращает FText::GetEmpty()
```

<a id="sym-217159"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetIcon

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 246 · function

```
FSlateIcon UE::SequenceNavigator::FNavigationToolAvaSequence::GetIcon() const
```

AST · строки 246–249

```
248 Возвращает FSlateIcon(FAvaEditorCoreStyle::Get().GetStyleSetName(), TEXT("Icons.MotionDesign"))
```

<a id="sym-217160"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetIconColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 251 · function

```
FSlateColor UE::SequenceNavigator::FNavigationToolAvaSequence::GetIconColor() const
```

AST · строки 251–271

```
253 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
254 Если (!Sequencer.IsValid())
256   Возвращает FStyleColors::Foreground
259 Объявляет — const UMovieSceneSequence* const RootSequence = Sequencer->GetRootMovieSceneSequence();
260 Если (!RootSequence)
262   Возвращает FStyleColors::Foreground
265 Если (GetAvaSequence() == RootSequence)
267   Возвращает FStyleColors::AccentGreen
270 Возвращает FStyleColors::Foreground
```

<a id="sym-217161"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::OnSelect

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 273 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::OnSelect()
```

Передаёт управление FNavigationToolSequence::OnSelect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает FNavigationToolSequence::OnSelect()
```

<a id="sym-217162"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::OnDoubleClick

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 278 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::OnDoubleClick()
```

AST · строки 278–299

```
280 Объявляет — UAvaSequence* const AvaSequence = GetAvaSequence();
281 Если (!AvaSequence)
283   Завершает вызов без значения
286 Объявляет — const TSharedPtr<ISequencer> Sequencer = Tool.GetSequencer();
287 Если (!Sequencer.IsValid())
289   Завершает вызов без значения
292 Объявляет — const TSharedPtr<IAvaSequencer> AvaSequencer = FAvaSequencerUtils::GetAvaSequencer(Sequencer.ToSharedRef());
293 Если (!AvaSequencer.IsValid())
295   Завершает вызов без значения
298 Вызывает AvaSequencer->SetViewedSequence(AvaSequence)
```

<a id="sym-217163"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetAvaSequence

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 301 · function

```
UAvaSequence * UE::SequenceNavigator::FNavigationToolAvaSequence::GetAvaSequence() const
```

AST · строки 301–304

```
303 Возвращает Cast<UAvaSequence>(GetSequence())
```

<a id="sym-217164"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CalculateItemId

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 306 · function

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolAvaSequence::CalculateItemId() const
```

AST · строки 306–309

```
308 Возвращает FNavigationToolItemId(GetParent(), GetAvaSequence())
```

<a id="sym-217165"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 311 · function

```
TOptional<FColor> UE::SequenceNavigator::FNavigationToolAvaSequence::GetColor() const
```

AST · строки 311–314

```
313 Возвращает Tool.FindItemColor(SharedThis(const_cast<FNavigationToolAvaSequence*>(this)))
```

<a id="sym-217166"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::SetColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.cpp, строка 316 · function

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::SetColor(const TOptional<FColor> & InColor)
```

AST · строки 316–319

```
318 Вызывает Tool.SetItemColor(SharedThis(this), InColor.Get(FColor()))
```

<a id="sym-217167"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::UE_SEQUENCER_DECLARE_CASTABLE

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 19 · prototype

```
UE::SequenceNavigator::FNavigationToolAvaSequence::UE_SEQUENCER_DECLARE_CASTABLE(FNavigationToolAvaSequence,FNavigationToolSequence)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-217168"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::AddChild

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 28 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::AddChild(const FNavigationToolAddItemParams & InAddItemParams)
```

[Разбор связанной реализации](symbols-0218.md#sym-217148)

<a id="sym-217169"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::RemoveChild

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 29 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::RemoveChild(const FNavigationToolRemoveItemParams & InRemoveItemParams)
```

[Разбор связанной реализации](symbols-0218.md#sym-217149)

<a id="sym-217170"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 30 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::FindChildren(TArray<FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0218.md#sym-217150)

<a id="sym-217171"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetItemProxies

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 31 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::GetItemProxies(TArray<TSharedPtr<FNavigationToolItemProxy>> & OutItemProxies)
```

[Разбор связанной реализации](symbols-0218.md#sym-217153)

<a id="sym-217172"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::ShouldSort

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 33 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::ShouldSort() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-217173"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CanBeTopLevel

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 34 · function

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::CanBeTopLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-217174"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CanRename

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 36 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::CanRename() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217154)

<a id="sym-217175"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::Rename

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 37 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0218.md#sym-217155)

<a id="sym-217176"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CanDelete

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 39 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::CanDelete() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217156)

<a id="sym-217177"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::Delete

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 40 · prototype

```
bool UE::SequenceNavigator::FNavigationToolAvaSequence::Delete()
```

[Разбор связанной реализации](symbols-0218.md#sym-217157)

<a id="sym-217178"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetDisplayName

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 42 · prototype

```
FText UE::SequenceNavigator::FNavigationToolAvaSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217158)

<a id="sym-217179"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetIcon

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 43 · prototype

```
FSlateIcon UE::SequenceNavigator::FNavigationToolAvaSequence::GetIcon() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217159)

<a id="sym-217180"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetIconColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 44 · prototype

```
FSlateColor UE::SequenceNavigator::FNavigationToolAvaSequence::GetIconColor() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217160)

<a id="sym-217181"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::OnSelect

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 46 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::OnSelect()
```

[Разбор связанной реализации](symbols-0218.md#sym-217161)

<a id="sym-217182"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::OnDoubleClick

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 47 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::OnDoubleClick()
```

[Разбор связанной реализации](symbols-0218.md#sym-217162)

<a id="sym-217183"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 52 · prototype

```
TOptional<FColor> UE::SequenceNavigator::FNavigationToolAvaSequence::GetColor() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217165)

Комментарий исходника

```
~ Begin IColorExtension
```

<a id="sym-217184"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::SetColor

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 53 · prototype

```
void UE::SequenceNavigator::FNavigationToolAvaSequence::SetColor(const TOptional<FColor> & InColor)
```

[Разбор связанной реализации](symbols-0218.md#sym-217166)

<a id="sym-217185"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::GetAvaSequence

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 56 · prototype

```
UAvaSequence * UE::SequenceNavigator::FNavigationToolAvaSequence::GetAvaSequence() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217163)

<a id="sym-217186"></a>

## UE::SequenceNavigator::FNavigationToolAvaSequence::CalculateItemId

Plugins/Experimental/AvalancheSequenceNavigator/Source/AvalancheSequenceNavigator/Private/Items/NavigationToolAvaSequence.h, строка 60 · prototype

```
FNavigationToolItemId UE::SequenceNavigator::FNavigationToolAvaSequence::CalculateItemId() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217164)

Комментарий исходника

```
~Begin FNavigationToolItem
```

<a id="sym-217187"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/BackChannel/Source/BackChannel/Private/BackChannelCommon.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBackChannel,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-217188"></a>

## FBackChannelOSCBundle::FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 9 · function

```
FBackChannelOSCBundle::FBackChannelOSCBundle(OSCPacketMode InMode)
```

Выполняет присваивание Mode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в Mode значение InMode
```

<a id="sym-217189"></a>

## FBackChannelOSCBundle::~FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 14 · function

```
FBackChannelOSCBundle::~FBackChannelOSCBundle()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-217190"></a>

## FBackChannelOSCBundle::FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 18 · function

```
FBackChannelOSCBundle::FBackChannelOSCBundle(FBackChannelOSCBundle && RHS)
```

AST · строки 18–21

```
20 Записывает в *this значение MoveTemp(RHS)
```

<a id="sym-217191"></a>

## FBackChannelOSCBundle::operator =

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 23 · function

```
FBackChannelOSCBundle & FBackChannelOSCBundle::operator =(FBackChannelOSCBundle && RHS)
```

Границы Ctags · строки 23–29

```
25 Записывает в Mode значение RHS.Mode
26 Записывает в TimeTag значение RHS.TimeTag
28 Возвращает *this
```

<a id="sym-217192"></a>

## FBackChannelOSCBundle::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 31 · function

```
int32 FBackChannelOSCBundle::GetSize() const
```

AST · строки 31–43

```
33 Объявляет — int32 Size = FCStringAnsi::Strlen(BundleHeader) + 1;
34 Обновляет Size операцией += с 8
36 Перебор — for (const auto& Element : Elements)
38   Обновляет Size операцией += с 4
39   Обновляет Size операцией += с Element.Num()
42 Возвращает Size
```

<a id="sym-217193"></a>

## FBackChannelOSCBundle::AddElement

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 45 · function

```
void FBackChannelOSCBundle::AddElement(const void * InData,const int32 InSize)
```

AST · строки 45–52

```
47 Вызывает Elements.AddDefaulted(1)
48 Объявляет — TArray<uint8>& NewElement = Elements.Last();
50 Вызывает NewElement.AddUninitialized(InSize)
51 Вызывает FMemory::Memcpy(NewElement.GetData(), InData, InSize)
```

<a id="sym-217194"></a>

## FBackChannelOSCBundle::GetElementCount

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 54 · function

```
int32 FBackChannelOSCBundle::GetElementCount() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Elements.Num()
```

<a id="sym-217195"></a>

## FBackChannelOSCBundle::GetElement

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 59 · function

```
const TArray<uint8> & FBackChannelOSCBundle::GetElement(const int32 Index) const
```

Границы Ctags · строки 59–70

```
61 Объявляет — static TArray<uint8> Dummy;
63 Если (Index >= Elements.Num())
65   Вызывает UE_LOGF(LogBackChannel, Error, "Index %d is greater than element count of %d", Index, GetElementCount())
66   Возвращает Dummy
69 Возвращает Elements[Index]
```

<a id="sym-217196"></a>

## FBackChannelOSCBundle::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 72 · function

```
TArray<uint8> FBackChannelOSCBundle::WriteToBuffer() const
```

AST · строки 72–77

```
74 Объявляет — TArray<uint8> Buffer;
75 Вызывает WriteToBuffer(Buffer)
76 Возвращает Buffer
```

<a id="sym-217197"></a>

## FBackChannelOSCBundle::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 79 · function

```
void FBackChannelOSCBundle::WriteToBuffer(TArray<uint8> & OutBuffer) const
```

AST · строки 79–112

```
81 Объявляет — const int32 Size = GetSize();
82 Объявляет — const int32 BufferSize = OutBuffer.Num();
85 Вызывает OutBuffer.AddUninitialized(Size)
88 Объявляет — uint8* DataPtr = (OutBuffer.GetData() + BufferSize);
91 Вызывает FCStringAnsi::Strncpy((ANSICHAR*)DataPtr, BundleHeader, Size)
92 Записывает в DataPtr[7] значение 0
93 Обновляет DataPtr операцией += с 8
96 Записывает в DataPtr[0] значение DataPtr[1] = 0
97 Обновляет DataPtr операцией += с 8
100 Перебор — for (const ElementData& Element : Elements)
102   Объявляет — int32 ElementSize = Element.Num();
103   Вызывает FMemory::Memcpy(DataPtr, &ElementSize, sizeof(ElementSize))
104   Обновляет DataPtr операцией += с 4
106   Вызывает FMemory::Memcpy(DataPtr, Element.GetData(), ElementSize)
107   Обновляет DataPtr операцией += с ElementSize
110 Объявляет — int32 BytesWritten = DataPtr - (OutBuffer.GetData() + BufferSize);
111 Вызывает check(BytesWritten == Size)
```

<a id="sym-217198"></a>

## FBackChannelOSCBundle::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCBundle.cpp, строка 114 · function

```
TSharedPtr<FBackChannelOSCBundle> FBackChannelOSCBundle::CreateFromBuffer(const void * Data,int32 DataLength)
```

AST · строки 114–145

```
116 Объявляет — const uint8* pData = (const uint8*)Data;
117 Объявляет — const uint8* pDataEnd = pData + DataLength;
119 Объявляет — TSharedPtr<FBackChannelOSCBundle> NewBundle = MakeShareable(new FBackChannelOSCBundle(OSCPacketMode::Read));
121 Объявляет — const ANSICHAR* Header = (const ANSICHAR*)Data;
122 Вызывает check(FCStringAnsi::Strcmp(Header, BundleHeader) == 0)
125 Обновляет pData операцией += с FCStringAnsi::Strlen(BundleHeader) + 1
128 Записывает в NewBundle->TimeTag значение 0
129 Обновляет pData операцией += с 8
131 Цикл с условием — while (pData < pDataEnd)
133   Объявляет — int32 ElementSize(0);
134   Вызывает FMemory::Memcpy(&ElementSize, pData, sizeof(ElementSize))
135   Обновляет pData операцией += с sizeof(ElementSize)
137   Вызывает NewBundle->AddElement(pData, ElementSize)
139   Обновляет pData операцией += с ElementSize
141   Вызывает check(pData <= pDataEnd)
144 Возвращает NewBundle
```

<a id="sym-217199"></a>

## FBackChannelOSCConnection::FBackChannelOSCConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 11 · function

```
FBackChannelOSCConnection::FBackChannelOSCConnection(TSharedRef<IBackChannelSocketConnection> InConnection)
```

AST · строки 11–16

```
12 Инициализирует — : Connection(InConnection)
14 Объявляет — const int32 kDefaultBufferSize = 4096;
15 Вызывает ReceiveBuffer.AddUninitialized(kDefaultBufferSize)
```

<a id="sym-217200"></a>

## FBackChannelOSCConnection::~FBackChannelOSCConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 18 · function

```
FBackChannelOSCConnection::~FBackChannelOSCConnection()
```

AST · строки 18–25

```
20 Вызывает UE_LOGF(LogBackChannel, Verbose, "Destroying OSC Connection to %ls", *GetDescription())
21 Если (IsRunning)
23   Вызывает Stop()
```

<a id="sym-217201"></a>

## FBackChannelOSCConnection::GetProtocolName

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 27 · function

```
FString FBackChannelOSCConnection::GetProtocolName() const
```

Возвращает результат TEXT с аргументами "BOSC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает TEXT("BOSC")
```

<a id="sym-217202"></a>

## FBackChannelOSCConnection::CreatePacket

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 32 · function

```
TBackChannelSharedPtr<IBackChannelPacket> FBackChannelOSCConnection::CreatePacket()
```

AST · строки 32–35

```
34 Возвращает MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(OSCPacketMode::Write)
```

<a id="sym-217203"></a>

## FBackChannelOSCConnection::SendPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 37 · function

```
int FBackChannelOSCConnection::SendPacket(const TBackChannelSharedPtr<IBackChannelPacket> & Packet)
```

AST · строки 37–47

```
39 Объявляет — FBackChannelOSCMessage* Message = static_cast<FBackChannelOSCMessage*>(Packet.Get());
41 Если (!SendPacket(*Message))
43   Возвращает -1
46 Возвращает 0
```

<a id="sym-217204"></a>

## FBackChannelOSCConnection::AddRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 51 · function

```
FDelegateHandle FBackChannelOSCConnection::AddRouteDelegate(FStringView Path,FBackChannelRouteDelegate::FDelegate Delegate)
```

AST · строки 51–55

```
53 Объявляет — FScopeLock Lock(&PacketMutex);
54 Возвращает DispatchMap.AddRoute(Path, Delegate)
```

<a id="sym-217205"></a>

## FBackChannelOSCConnection::RemoveRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 58 · function

```
void FBackChannelOSCConnection::RemoveRouteDelegate(FStringView Path,FDelegateHandle & InHandle)
```

AST · строки 58–62

```
60 Объявляет — FScopeLock Lock(&PacketMutex);
61 Вызывает DispatchMap.RemoveRoute(Path, InHandle)
```

<a id="sym-217206"></a>

## FBackChannelOSCConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 64 · function

```
void FBackChannelOSCConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

AST · строки 64–70

```
66 Если (Connection.IsValid())
68   Вызывает Connection->SetBufferSizes(DesiredSendSize, DesiredReceiveSize)
```

<a id="sym-217207"></a>

## FBackChannelOSCConnection::ReceiveAndDispatchMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 87 · function

```
void FBackChannelOSCConnection::ReceiveAndDispatchMessages(const float MaxTime)
```

AST · строки 87–91

```
89 Вызывает ReceiveMessages(MaxTime)
90 Вызывает DispatchMessages()
```

<a id="sym-217208"></a>

## FBackChannelOSCConnection::ReceiveMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 93 · function

```
void FBackChannelOSCConnection::ReceiveMessages(const float MaxTime)
```

AST · строки 93–204

```
96 Объявляет — const int kMaxPacketSize = 128 * 1024 * 1024;
98 Объявляет — const double StartTime = FPlatformTime::Seconds();
102 Объявляет — bool KeepReceiving = false;
104 Объявляет — int PacketsReceived = 0;
106 Тело цикла — do
108   Объявляет — FScopeLock Lock(&ReceiveMutex);
110   Вызывает Connection->GetSocket()->Wait(ESocketWaitConditions::WaitForRead, FTimespan(0, 0, MaxTime))
112   Объявляет — int32 Received = Connection->ReceiveData(ReceiveBuffer.GetData() + ReceivedDataSize, ExpectedSizeOfNextPacket - ReceivedDataSize);
114   Если (Received > 0)
116     Обновляет ReceivedDataSize операцией += с Received
118     Если (ReceivedDataSize == ExpectedSizeOfNextPacket)
121       Записывает в ReceivedDataSize значение 0
123       Если (ExpectedSizeOfNextPacket == 4)
125         Объявляет — int32 Size(0);
126         Вызывает FMemory::Memcpy(&Size, ReceiveBuffer.GetData(), sizeof(int32))
128         Если (Size >= 0 && Size <= kMaxPacketSize)
130           Если (Size > ReceiveBuffer.Num())
132             Вызывает ReceiveBuffer.AddUninitialized(Size - ReceiveBuffer.Num())
134           Записывает в ExpectedSizeOfNextPacket значение Size
136         Иначе
140           Вызывает UE_LOGF(LogBackChannel, Error, "Received packet of %d bytes that was out of the range [0,%d]. Assuming data is malformed and disconnecring", Size, kMaxPacketSize)
143           Записывает в HasErrorState значение true
144           Записывает в ExpectedSizeOfNextPacket значение 4
147       Иначе
150         Объявляет — TSharedPtr<FBackChannelOSCPacket> Packet = FBackChannelOSCPacket::CreateFromBuffer(ReceiveBuffer.GetData(), ExpectedSizeOfNextPacket);
152         Если (Packet.IsValid())
154           Объявляет — FScopeLock PacketLock(&PacketMutex);
156           Объявляет — bool bAddPacket = true;
158           Если (Packet->GetType() == OSCPacketType::Message)
160             Объявляет — auto MsgPacket = StaticCastSharedPtr<FBackChannelOSCMessage>(Packet);
162             Объявляет — const FString NewAddress = MsgPacket->GetPath();
164             Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Received message to %ls (tags:%ls, size:%d)", *NewAddress, *MsgPacket->GetTags(), ExpectedSizeOfNextPacket)
166             Объявляет — int32 CurrentCount = GetMessageCountForPath(*NewAddress);
168             Объявляет — int32 MaxMessages = GetMessageLimitForPath(*NewAddress);
170             Если (CurrentCount > 0)
172               Вызывает UE_CLOGF(GBackChannelLogPackets, LogBackChannel, Log, "%ls has %d unprocessed messages", *NewAddress, CurrentCount + 1)
174               Если (MaxMessages > 0 && CurrentCount >= MaxMessages)
176                 Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Discarding old messages due to limit of %d", MaxMessages)
177                 Вызывает RemoveMessagesWithPath(*NewAddress, 1)
181           Иначе
183             Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Received #bundle of %d bytes", ExpectedSizeOfNextPacket)
186           Вызывает ReceivedPackets.Add(Packet)
189         Записывает в ExpectedSizeOfNextPacket значение 4
190         Операция — PacketsReceived++
195   Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
198   Записывает в KeepReceiving значение ElapsedTime < MaxTime && PacketsReceived == 0 && HasErrorState == false
106 Условие продолжения — (KeepReceiving)
202 Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
203 Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Received %d packets in %.03f secs at %.03f", PacketsReceived, ElapsedTime, FPlatformTime::Seconds())
```

<a id="sym-217209"></a>

## FBackChannelOSCConnection::DispatchMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 206 · function

```
void FBackChannelOSCConnection::DispatchMessages()
```

AST · строки 206–227

```
208 Объявляет — FScopeLock Lock(&PacketMutex);
210 Перебор — for (auto& Packet : ReceivedPackets)
212   Если (Packet->GetType() == OSCPacketType::Message)
214     Объявляет — TSharedPtr<FBackChannelOSCMessage> Msg = StaticCastSharedPtr<FBackChannelOSCMessage>(Packet);
216     Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Dispatching %ls to handlers", *Msg->GetPath())
218     Если (!DispatchMap.DispatchMessage(*Msg.Get()))
220       Вызывает UE_LOGF(LogBackChannel, Log, "Failed to displatch message to %ls. No handler?", *Msg->GetPath())
222     Вызывает Msg->ResetRead()
226 Вызывает ReceivedPackets.Empty()
```

<a id="sym-217210"></a>

## FBackChannelOSCConnection::StartReceiveThread

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 229 · function

```
bool FBackChannelOSCConnection::StartReceiveThread()
```

AST · строки 229–246

```
231 Вызывает check(IsRunning == false)
233 Записывает в ExitRequested значение false
236 Объявляет — FRunnableThread* Thread = FRunnableThread::Create(this, TEXT("OSCHostConnection"), 1024 * 1024, TPri_AboveNormal);
238 Если (Thread)
240   Записывает в IsRunning значение true
243 Вызывает UE_LOGF(LogBackChannel, Verbose, "Started OSC Connection to %ls", *GetDescription())
245 Возвращает Thread != nullptr
```

<a id="sym-217211"></a>

## FBackChannelOSCConnection::IsThreaded

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 249 · function

```
bool FBackChannelOSCConnection::IsThreaded() const
```

AST · строки 249–252

```
251 Возвращает IsRunning
```

<a id="sym-217212"></a>

## FBackChannelOSCConnection::Run

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 254 · function

```
uint32 FBackChannelOSCConnection::Run()
```

AST · строки 254–274

```
256 Объявляет — const float kMaxReceiveTime = 1;
257 Объявляет — const int32 kDefaultBufferSize = 4096;
259 Объявляет — TArray<uint8> Buffer;
260 Вызывает Buffer.AddUninitialized(kDefaultBufferSize)
262 Вызывает UE_LOGF(LogBackChannel, Verbose, "OSC Connection to %ls is Running", *Connection->GetDescription())
264 Цикл с условием — while (ExitRequested == false)
268   Вызывает ReceiveAndDispatchMessages(kMaxReceiveTime)
271 Вызывает UE_LOGF(LogBackChannel, Verbose, "OSC Connection to %ls is exiting.", *Connection->GetDescription())
272 Записывает в IsRunning значение false
273 Возвращает 0
```

<a id="sym-217213"></a>

## FBackChannelOSCConnection::Stop

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 276 · function

```
void FBackChannelOSCConnection::Stop()
```

AST · строки 276–292

```
278 Если (IsRunning)
280   Вызывает UE_LOGF(LogBackChannel, Verbose, "Requesting OSC Connection to stop..")
282   Записывает в ExitRequested значение true
284   Цикл с условием — while (IsRunning)
286     Вызывает FPlatformProcess::SleepNoStats(0.01f)
290 Вызывает UE_LOGF(LogBackChannel, Verbose, "OSC Connection is stopped")
291 Записывает в Connection значение nullptr
```

<a id="sym-217214"></a>

## FBackChannelOSCConnection::IsConnected

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 294 · function

```
bool FBackChannelOSCConnection::IsConnected() const
```

AST · строки 294–297

```
296 Возвращает Connection->IsConnected() && (HasErrorState == false)
```

<a id="sym-217215"></a>

## FBackChannelOSCConnection::SendPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 299 · function

```
bool FBackChannelOSCConnection::SendPacket(FBackChannelOSCPacket & Packet)
```

AST · строки 299–322

```
301 Объявляет — FBackChannelOSCMessage* MsgPacket = (FBackChannelOSCMessage*)&Packet;
306 Объявляет — TArray<uint8> Data;
309 Вызывает Data.AddUninitialized(sizeof(int32))
311 Вызывает Packet.WriteToBuffer(Data)
314 Объявляет — const int32 BufferSize = Data.Num() - sizeof(int32);
317 Вызывает FMemory::Memcpy(Data.GetData(), (void*)&BufferSize, sizeof(int32))
319 Вызывает UE_LOGF(LogBackChannel, VeryVerbose, "Sent message to %ls (tags:%ls, size:%d)", *MsgPacket->GetPath(), *MsgPacket->GetTags(), Data.Num())
321 Возвращает SendPacketData(Data.GetData(), Data.Num())
```

<a id="sym-217216"></a>

## FBackChannelOSCConnection::SendPacketData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 325 · function

```
bool FBackChannelOSCConnection::SendPacketData(const void * Data,const int32 DataLen)
```

AST · строки 325–344

```
327 Объявляет — FScopeLock Lock(&SendMutex);
329 Если (!IsConnected())
331   Возвращает false
334 Объявляет — int32 Sent = 0;
336 Если (DataLen > 0)
338   Объявляет — ANSICHAR* RawData = (ANSICHAR*)Data;
339   Вызывает check(FCStringAnsi::Strlen(RawData) < 64)
340   Записывает в Sent значение Connection->SendData(Data, DataLen)
343 Возвращает Sent > 0
```

<a id="sym-217217"></a>

## FBackChannelOSCConnection::GetDescription

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 346 · function

```
FString FBackChannelOSCConnection::GetDescription()
```

AST · строки 346–349

```
348 Возвращает FString::Printf(TEXT("OSCConnection to %s"), *Connection->GetDescription())
```

<a id="sym-217218"></a>

## FBackChannelOSCConnection::SetMessageOptions

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 351 · function

```
void FBackChannelOSCConnection::SetMessageOptions(const TCHAR * Path,int32 MaxQueuedMessages)
```

AST · строки 351–355

```
353 Объявляет — FScopeLock Lock(&PacketMutex);
354 Записывает в MessageLimits.FindOrAdd(Path) значение MaxQueuedMessages
```

<a id="sym-217219"></a>

## FBackChannelOSCConnection::GetMessageCountForPath

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 357 · function

```
int32 FBackChannelOSCConnection::GetMessageCountForPath(const TCHAR * Path)
```

AST · строки 357–377

```
359 Объявляет — FScopeLock Lock(&PacketMutex);
361 Объявляет — int32 Count = 0;
363 Перебор — for (auto& Packet : ReceivedPackets)
365   Если (Packet->GetType() == OSCPacketType::Message)
367     Объявляет — auto Msg = StaticCastSharedPtr<FBackChannelOSCMessage>(Packet);
369     Если (Msg->GetPath() == Path)
371       Операция — Count++
376 Возвращает Count
```

<a id="sym-217220"></a>

## FBackChannelOSCConnection::GetMessageLimitForPath

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 380 · function

```
int32 FBackChannelOSCConnection::GetMessageLimitForPath(const TCHAR * InPath)
```

AST · строки 380–402

```
382 Объявляет — FScopeLock Lock(&PacketMutex);
384 Объявляет — FString Path = InPath;
386 Если (Path.EndsWith(TEXT("*")))
388   Вызывает Path.LeftChopInline(1)
392 Перебор — for (auto KV : MessageLimits)
394   Объявляет — const FString& Key = KV.Key;
395   Если (Path.StartsWith(Key))
397     Возвращает KV.Value
401 Возвращает -1
```

<a id="sym-217221"></a>

## FBackChannelOSCConnection::RemoveMessagesWithPath

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCConnection.cpp, строка 404 · function

```
void FBackChannelOSCConnection::RemoveMessagesWithPath(const TCHAR * Path,const int32 Num)
```

AST · строки 404–442

```
406 Объявляет — FScopeLock Lock(&PacketMutex);
408 Объявляет — auto It = ReceivedPackets.CreateIterator();
410 Объявляет — int32 RemovedCount = 0;
412 Цикл с условием — while (It)
414   Объявляет — auto Packet = *It;
415   Объявляет — bool bRemove = false;
417   Если (Packet->GetType() == OSCPacketType::Message)
419     Объявляет — TSharedPtr<FBackChannelOSCMessage> Msg = StaticCastSharedPtr<FBackChannelOSCMessage>(Packet);
421     Если (Msg->GetPath() == Path)
423       Записывает в bRemove значение true
427   Если (bRemove)
429     Вызывает It.RemoveCurrent()
430     Операция — RemovedCount++
432     Если (Num > 0 && RemovedCount == Num)
434       Выходит из ближайшего цикла или switch — break;
437   Иначе
439     Операция — It++
```

<a id="sym-217222"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 8 · function

```
FBackChannelOSCMessage::FBackChannelOSCMessage(OSCPacketMode InMode)
```

AST · строки 8–13

```
10 Записывает в Mode значение InMode
11 Записывает в TagIndex значение 0
12 Записывает в BufferIndex значение 0
```

<a id="sym-217223"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 16 · function

```
FBackChannelOSCMessage::FBackChannelOSCMessage(const TCHAR * InAddress)
```

AST · строки 16–20

```
17 Инициализирует — : FBackChannelOSCMessage(OSCPacketMode::Write)
19 Вызывает SetPath(InAddress)
```

<a id="sym-217224"></a>

## FBackChannelOSCMessage::~FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 22 · function

```
FBackChannelOSCMessage::~FBackChannelOSCMessage()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-217225"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 27 · function

```
FBackChannelOSCMessage::FBackChannelOSCMessage(FBackChannelOSCMessage && RHS)
```

AST · строки 27–30

```
29 Записывает в *this значение MoveTemp(RHS)
```

<a id="sym-217226"></a>

## FBackChannelOSCMessage::operator =

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 32 · function

```
FBackChannelOSCMessage & FBackChannelOSCMessage::operator =(FBackChannelOSCMessage && RHS)
```

Границы Ctags · строки 32–42

```
34 Записывает в Mode значение RHS.Mode
35 Записывает в Address значение MoveTemp(RHS.Address)
36 Записывает в TagString значение MoveTemp(RHS.TagString)
37 Записывает в TagIndex значение RHS.TagIndex
38 Записывает в Buffer значение MoveTemp(RHS.Buffer)
39 Записывает в BufferIndex значение RHS.BufferIndex
41 Возвращает *this
```

<a id="sym-217227"></a>

## FBackChannelOSCMessage::SetPath

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 45 · function

```
int FBackChannelOSCMessage::SetPath(const TCHAR * InAddress)
```

AST · строки 45–49

```
47 Записывает в Address значение InAddress
48 Возвращает 0
```

<a id="sym-217228"></a>

## FBackChannelOSCMessage::ResetRead

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 51 · function

```
void FBackChannelOSCMessage::ResetRead()
```

AST · строки 51–56

```
53 Вызывает check(IsReading())
54 Записывает в TagIndex значение 0
55 Записывает в BufferIndex значение 0
```

<a id="sym-217229"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 58 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,FString & Value)
```

AST · строки 58–98

```
60 Вызывает check(IsReading())
73 Если (TagIndex == TagString.Len())
75   Вызывает UE_LOGF(LogBackChannel, Warning, "OSCMessage(%ls): no more tags to read (expected 's', have %d tags). This can happen when the sender uses an older protocol version.", *Address, TagString.Len())
76   Возвращает 1
79 Объявляет — TCHAR CurrentTag = TagString[TagIndex];
81 Если (CurrentTag != 's')
83   Вызывает UE_LOGF(LogBackChannel, Error, "OSCMessage: Requested tag 's' but next tag was %c", CurrentTag)
84   Возвращает 1
88 Объявляет — ANSICHAR* pString = (ANSICHAR*)(Buffer.GetData() + BufferIndex);
89 Записывает в Value значение ANSI_TO_TCHAR(pString)
92 Обновляет BufferIndex операцией += с RoundedArgumentSize(Value.Len() + 1)
94 Операция — TagIndex++
97 Возвращает 0
```

<a id="sym-217230"></a>

## FBackChannelOSCMessage::Serialize

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 100 · function

```
int FBackChannelOSCMessage::Serialize(const TCHAR Code,void * InData,int32 InSize)
```

AST · строки 100–110

```
102 Если (Mode == OSCPacketMode::Read)
104   Возвращает ReadTagAndData(Code, InData, InSize)
106 Иначе
108   Возвращает WriteTagAndData(Code, InData, InSize)
```

<a id="sym-217231"></a>

## FBackChannelOSCMessage::WriteTag

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 112 · function

```
int FBackChannelOSCMessage::WriteTag(const TCHAR Code)
```

AST · строки 112–117

```
114 Обновляет TagString операцией += с Code
115 Операция — TagIndex++
116 Возвращает 0
```

<a id="sym-217232"></a>

## FBackChannelOSCMessage::WriteTagAndData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 119 · function

```
int FBackChannelOSCMessage::WriteTagAndData(const TCHAR Code,const void * InData,int32 InSize)
```

AST · строки 119–124

```
121 Вызывает WriteTag(Code)
122 Вызывает WriteData(InData, InSize)
123 Возвращает 0
```

<a id="sym-217233"></a>

## FBackChannelOSCMessage::WriteData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 126 · function

```
int FBackChannelOSCMessage::WriteData(const void * InData,int32 InSize)
```

AST · строки 126–137

```
129 Объявляет — const int32 RoundedSize = RoundedArgumentSize(InSize);
132 Вызывает Buffer.AddUninitialized(RoundedSize)
133 Вызывает FMemory::Memcpy(Buffer.GetData() + BufferIndex, InData, InSize)
134 Обновляет BufferIndex операцией += с RoundedSize
136 Возвращает 0
```

<a id="sym-217234"></a>

## FBackChannelOSCMessage::ReadTag

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 139 · function

```
TCHAR FBackChannelOSCMessage::ReadTag(const TCHAR ExpectedTag,bool SuppressWarning)
```

AST · строки 139–157

```
141 Если (TagIndex == TagString.Len())
143   Вызывает UE_CLOGF(!SuppressWarning, LogBackChannel, Error, "OSCMessage: Cannot read tag %c, no more tags!", ExpectedTag)
144   Возвращает 0
147 Объявляет — TCHAR CurrentTag = TagString[TagIndex];
149 Если (CurrentTag != ExpectedTag)
151   Вызывает UE_CLOGF(!SuppressWarning, LogBackChannel, Error, "OSCMessage: Requested tag %c but next tag was %c", ExpectedTag, CurrentTag)
152   Возвращает 0
155 Операция — TagIndex++
156 Возвращает CurrentTag
```

<a id="sym-217235"></a>

## FBackChannelOSCMessage::ReadTagAndData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 159 · function

```
int FBackChannelOSCMessage::ReadTagAndData(const TCHAR ExpectedTag,void * InData,int32 InSize)
```

AST · строки 159–170

```
161 Объявляет — TCHAR CurrentTag = ReadTag(ExpectedTag);
163 Если (CurrentTag == 0)
166   Возвращает 1
168 Вызывает ReadData(InData, InSize)
169 Возвращает 0
```

<a id="sym-217236"></a>

## FBackChannelOSCMessage::ReadData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 172 · function

```
int FBackChannelOSCMessage::ReadData(void * InData,int32 InSize)
```

AST · строки 172–178

```
174 Вызывает FMemory::Memcpy(InData, Buffer.GetData() + BufferIndex, InSize)
176 Обновляет BufferIndex операцией += с RoundedArgumentSize(InSize)
177 Возвращает 0
```

<a id="sym-217237"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 181 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,void * OutBlob,int32 MaxBlobSize,int32 & OutBlobSize)
```

AST · строки 181–220

```
183 Вызывает check(IsReading())
185 Объявляет — bool ReadWasSuccess = false;
187 Если (ReadTag(TEXT('b')))
190   Объявляет — int PassedMaxSize = MaxBlobSize;
193   Вызывает ReadData(&OutBlobSize, sizeof(int32))
195   Если (PassedMaxSize == 0)
198     Операция — TagIndex--
199     Обновляет BufferIndex операцией -= с sizeof(int32)
200     Записывает в ReadWasSuccess значение true
202   Иначе
204     Если (ensure(OutBlob) && PassedMaxSize >= OutBlobSize)
206       Вызывает ReadData(OutBlob, OutBlobSize)
208     Иначе
211       Обновляет BufferIndex операцией += с RoundedArgumentSize(OutBlobSize)
212       Вызывает UE_LOGF(LogBackChannel, Error, "OSCMessage: buffer for reading blob was too small. Blob: %d bytes, buffer: %d", OutBlobSize, MaxBlobSize)
216   Записывает в ReadWasSuccess значение (MaxBlobSize >= OutBlobSize || MaxBlobSize == 0)
219 Возвращает ReadWasSuccess ? 0 : 1
```

<a id="sym-217238"></a>

## FBackChannelOSCMessage::GetComponentSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 222 · function

```
void FBackChannelOSCMessage::GetComponentSizes(int32 & OutAddressSize,int32 & OutTagSize,int32 & OutBufferSize) const
```

AST · строки 222–231

```
224 Записывает в OutAddressSize значение RoundedArgumentSize(GetPath().Len()+1)
226 Объявляет — const FString FinalTagString = FString::Printf(TEXT(",%s"), *GetTags());
228 Записывает в OutTagSize значение RoundedArgumentSize(FinalTagString.Len()+1)
230 Записывает в OutBufferSize значение BufferIndex
```

<a id="sym-217239"></a>

## FBackChannelOSCMessage::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 233 · function

```
int32 FBackChannelOSCMessage::GetSize() const
```

AST · строки 233–239

```
235 Объявляет — int32 AddressSize, TagSize, BufferSize;
236 Вызывает GetComponentSizes(AddressSize, TagSize, BufferSize)
238 Возвращает AddressSize + TagSize + BufferSize
```

<a id="sym-217240"></a>

## FBackChannelOSCMessage::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 241 · function

```
TArray<uint8> FBackChannelOSCMessage::WriteToBuffer() const
```

AST · строки 241–246

```
243 Объявляет — TArray<uint8> OutBuffer;
244 Вызывает WriteToBuffer(OutBuffer)
245 Возвращает OutBuffer
```

<a id="sym-217241"></a>

## FBackChannelOSCMessage::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 248 · function

```
void FBackChannelOSCMessage::WriteToBuffer(TArray<uint8> & OutBuffer) const
```

AST · строки 248–275

```
250 Объявляет — int32 AddressSize(0);
251 Объявляет — int32 TagSize(0);
252 Объявляет — int32 BufferSize(0);
253 Вызывает GetComponentSizes(AddressSize, TagSize, BufferSize)
255 Объявляет — const int32 kBufferOffset = OutBuffer.Num();
256 Объявляет — const int32 kRequiredSize = AddressSize + TagSize + BufferSize;
258 Вызывает OutBuffer.AddUninitialized(kRequiredSize)
260 Объявляет — ANSICHAR* pOutBuffer = (ANSICHAR*)OutBuffer.GetData() + kBufferOffset;
262 Объявляет — const int32 kAddressLength = GetPath().Len()+1;
263 Объявляет — const FString FinalTagString = FString::Printf(TEXT(",%s"), *GetTags());
264 Объявляет — const int32 kTagLength = FinalTagString.Len() + 1;
266 Вызывает FCStringAnsi::Strncpy(pOutBuffer, TCHAR_TO_ANSI(*GetPath()), kAddressLength)
267 Записывает в pOutBuffer[kAddressLength] значение 0
268 Обновляет pOutBuffer операцией += с AddressSize
270 Вызывает FCStringAnsi::Strncpy(pOutBuffer, TCHAR_TO_ANSI(*FinalTagString), kTagLength)
271 Записывает в pOutBuffer[kTagLength] значение 0
272 Обновляет pOutBuffer операцией += с TagSize
274 Вызывает FMemory::Memcpy(pOutBuffer, Buffer.GetData(), BufferIndex)
```

<a id="sym-217242"></a>

## FBackChannelOSCMessage::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCMessage.cpp, строка 277 · function

```
TSharedPtr<FBackChannelOSCMessage> FBackChannelOSCMessage::CreateFromBuffer(const void * Data,int32 DataLength)
```

AST · строки 277–302

```
279 Объявляет — const uint8* pParsedData = (const uint8*)Data;
281 Объявляет — TSharedPtr<FBackChannelOSCMessage> NewMessage = MakeShareable(new FBackChannelOSCMessage(OSCPacketMode::Read));
284 Записывает в NewMessage->Address значение ANSI_TO_TCHAR((ANSICHAR*)pParsedData)
285 Обновляет pParsedData операцией += с RoundedArgumentSize(NewMessage->Address.Len() + 1)
288 Объявляет — FString TagString = ANSI_TO_TCHAR((ANSICHAR*)pParsedData);
291 Записывает в NewMessage->TagString значение TagString.RightChop(TagString.Find(TEXT(","), ESearchCase::CaseSensitive)+1)
293 Обновляет pParsedData операцией += с RoundedArgumentSize(TagString.Len() + 1)
296 Объявляет — const int kArgLength = DataLength - (pParsedData - (const uint8*)Data);
298 Вызывает NewMessage->Buffer.AddUninitialized(kArgLength)
299 Вызывает FMemory::Memcpy(NewMessage->Buffer.GetData(), pParsedData, kArgLength)
301 Возвращает NewMessage
```

<a id="sym-217243"></a>

## FBackChannelOSCPacket::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCPacket.cpp, строка 9 · function

```
OSCPacketType FBackChannelOSCPacket::GetType(const void * Data,int32 DataLength)
```

AST · строки 9–40

```
11 Объявляет — const ANSICHAR* CharData = (const ANSICHAR*)Data;
13 Если (CharData == nullptr)
15   Возвращает OSCPacketType::Invalid
18 Объявляет — const ANSICHAR* BundleIdentifier = "#bundle";
19 Объявляет — const ANSICHAR* MessageIdentifier = "";
21 Объявляет — const int32 MessageIdentifierLen = FCStringAnsi::Strlen(MessageIdentifier);
23 Если (DataLength >= FCStringAnsi::Strlen(BundleIdentifier))
25   Если (FCStringAnsi::Stricmp(CharData, BundleIdentifier) == 0)
27     Возвращает OSCPacketType::Bundle
31 Если (DataLength >= MessageIdentifierLen)
33   Если (FCStringAnsi::Strnicmp(CharData, MessageIdentifier, MessageIdentifierLen) == 0)
35     Возвращает OSCPacketType::Message
39 Возвращает OSCPacketType::Invalid
```

<a id="sym-217244"></a>

## FBackChannelOSCPacket::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/BackChannelOSCPacket.cpp, строка 42 · function

```
TSharedPtr<FBackChannelOSCPacket> FBackChannelOSCPacket::CreateFromBuffer(const void * Data,int32 DataLength)
```

AST · строки 42–56

```
44 Объявляет — OSCPacketType Type = GetType(Data, DataLength);
46 Если (Type == OSCPacketType::Bundle)
48   Возвращает FBackChannelOSCBundle::CreateFromBuffer(Data, DataLength)
50 Иначе
50   Если (Type == OSCPacketType::Message)
52     Возвращает FBackChannelOSCMessage::CreateFromBuffer(Data, DataLength)
55 Возвращает nullptr
```

<a id="sym-217245"></a>

## FBackChannelTestOSCBase::FBackChannelTestOSCBase

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/TestBackChannelOSC.cpp, строка 15 · function

```
FBackChannelTestOSCBase::FBackChannelTestOSCBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 15–16

```
16 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
16 Пустое тело функции.
```

<a id="sym-217246"></a>

## FBackChannelTestOSCMessage::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/TestBackChannelOSC.cpp, строка 27 · function

```
FBackChannelTestOSCMessage::RunTest(const FString & Parameters)
```

AST · строки 27–107

```
29 Объявляет — FBackChannelOSCMessage Message(OSCPacketMode::Write);
31 Вызывает Message.SetPath(TEXT("/foo"))
33 Объявляет — int32 IntValue = 1;
34 Объявляет — float FloatValue = 2.5;
35 Объявляет — FString StringValue = TEXT("Hello!");
36 Объявляет — TArray<uint8> AnswerArray;
38 Объявляет — const int kArraySize = 33;
39 Объявляет — const int kArrayValue = 42;
41 Цикл — for (int i = 0; i < kArraySize; i++)
43   Вызывает AnswerArray.Add(kArrayValue)
48 Вызывает Message.Write(TEXT("Int"), IntValue)
49 Вызывает Message.Write(TEXT("true"), true)
50 Вызывает Message.Write(TEXT("false"), false)
51 Вызывает Message.Write(TEXT("Float"), FloatValue)
52 Вызывает Message.Write(TEXT("String"), StringValue)
53 Вызывает Message.Write(TEXT("Array"), AnswerArray)
55 Объявляет — FString Address = Message.GetPath();
56 Объявляет — FString Tags = Message.GetTags();
57 Объявляет — const int32 ArgSize = Message.GetArgumentSize();
59 Объявляет — const int RoundedStringSize = FBackChannelOSCMessage::RoundedArgumentSize(StringValue.Len() + 1);
60 Объявляет — const int RoundedArraySize = FBackChannelOSCMessage::RoundedArgumentSize(kArraySize);
62 Объявляет — const int ExpectedArgSize = 4 + 4 + RoundedStringSize + 4 + RoundedArraySize;
63 Объявляет — const int ExpectedBufferSize = ExpectedArgSize + FBackChannelOSCMessage::RoundedArgumentSize(Address.Len() + 1) + FBackChannelOSCMessage::RoundedArgumentSize(Tags.Len() + 1);
66 Вызывает check(Address == TEXT("/foo"))
67 Вызывает check(Tags == TEXT("iTFfsb"))
68 Вызывает check(ArgSize == ExpectedArgSize)
70 Объявляет — TArray<uint8> Buffer;
72 Вызывает Message.WriteToBuffer(Buffer)
74 Вызывает check(Buffer.Num() == ExpectedBufferSize)
75 Вызывает check(FBackChannelOSCPacket::GetType(Buffer.GetData(), Buffer.Num()) == OSCPacketType::Message)
77 Объявляет — TSharedPtr<FBackChannelOSCMessage> NewMessage = FBackChannelOSCMessage::CreateFromBuffer(Buffer.GetData(), Buffer.Num());
80 Объявляет — int32 OutIntValue(0);
81 Объявляет — float OutFloatValue(0);
82 Объявляет — bool OutTrueValue(false);
83 Объявляет — bool OutFalseValue(true);
84 Объявляет — FString OutStringValue;
85 Объявляет — TArray<uint8> OutArray;
87 Вызывает NewMessage->Read(TEXT("Int"), OutIntValue)
88 Вызывает NewMessage->Read(TEXT("true"), OutTrueValue)
89 Вызывает NewMessage->Read(TEXT("false"), OutFalseValue)
90 Вызывает NewMessage->Read(TEXT("Float"), OutFloatValue)
91 Вызывает NewMessage->Read(TEXT("String"), OutStringValue)
92 Вызывает NewMessage->Read(TEXT("Array"), OutArray)
94 Вызывает check(OutIntValue == IntValue)
95 Вызывает check(OutFloatValue == OutFloatValue)
96 Вызывает check(OutStringValue == OutStringValue)
97 Вызывает check(OutTrueValue == true)
98 Вызывает check(OutFalseValue == false)
99 Вызывает check(OutArray.Num() == AnswerArray.Num())
101 Цикл — for (int i = 0; i < OutArray.Num(); i++)
103   Вызывает check(OutArray[i] == AnswerArray[i])
106 Возвращает true
```

<a id="sym-217247"></a>

## FBackChannelTestOSCBundle::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/TestBackChannelOSC.cpp, строка 110 · function

```
bool FBackChannelTestOSCBundle::RunTest(const FString & Parameters)
```

AST · строки 110–149

```
112 Объявляет — TSharedPtr<FBackChannelOSCBundle> Bundle = MakeShareable(new FBackChannelOSCBundle(OSCPacketMode::Write));
114 Объявляет — FString TestString1 = TEXT("Hello World!");
115 Объявляет — FString TestString2 = TEXT("Hello World Again!");
117 Вызывает Bundle->AddElement(*TestString1, (TestString1.Len() + 1) * sizeof(TCHAR))
118 Вызывает Bundle->AddElement(*TestString2, (TestString2.Len() + 1) * sizeof(TCHAR))
122 Цикл — for (int i = 0; i < 2; i++)
124   Вызывает check(Bundle->GetElementCount() == 2)
126   Объявляет — TArray<uint8> Data1, Data2;
127   Записывает в Data1 значение Bundle->GetElement(0)
128   Записывает в Data2 значение Bundle->GetElement(1)
130   Объявляет — const TCHAR* pString1 = (const TCHAR*)Data1.GetData();
131   Объявляет — const TCHAR* pString2 = (const TCHAR*)Data2.GetData();
133   Вызывает check(TestString1 == pString1)
134   Вызывает check(TestString2 == pString2)
136   Объявляет — TArray<uint8> BundleData;
139   Вызывает Bundle->WriteToBuffer(BundleData)
141   Объявляет — TSharedPtr<FBackChannelOSCPacket> Packet = FBackChannelOSCPacket::CreateFromBuffer(BundleData.GetData(), BundleData.Num());
143   Вызывает check(Packet->GetType() == OSCPacketType::Bundle)
145   Записывает в Bundle значение StaticCastSharedPtr<FBackChannelOSCBundle>(Packet)
148 Возвращает true
```

<a id="sym-217248"></a>

## FBackChannelTestOSCBundleWithMessages::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Protocol/TestBackChannelOSC.cpp, строка 151 · function

```
bool FBackChannelTestOSCBundleWithMessages::RunTest(const FString & Parameters)
```

AST · строки 151–210

```
153 Объявляет — TSharedPtr<FBackChannelOSCMessage> Msg1 = MakeShareable(new FBackChannelOSCMessage(OSCPacketMode::Write));
154 Объявляет — TSharedPtr<FBackChannelOSCMessage> Msg2 = MakeShareable(new FBackChannelOSCMessage(OSCPacketMode::Write));
156 Объявляет — FString Msg1Test = TEXT("This is Message 1");
157 Объявляет — FString Msg2Test = TEXT("This is Message 2");
163 Вызывает Msg1->Write(TEXT("String"), *Msg1Test)
164 Вызывает Msg2->Write(TEXT("String"), *Msg2Test)
166 Объявляет — TSharedPtr<FBackChannelOSCBundle> Bundle = MakeShareable(new FBackChannelOSCBundle(OSCPacketMode::Write));
168 Объявляет — TArray<uint8> Msg1Buffer, Msg2Buffer;
169 Вызывает Msg1->WriteToBuffer(Msg1Buffer)
170 Вызывает Msg2->WriteToBuffer(Msg2Buffer)
172 Вызывает Bundle->AddElement(Msg1Buffer.GetData(), Msg1Buffer.Num())
173 Вызывает Bundle->AddElement(Msg2Buffer.GetData(), Msg2Buffer.Num())
175 Объявляет — TArray<uint8> BundleBuffer;
176 Вызывает Bundle->WriteToBuffer(BundleBuffer)
178 Объявляет — TSharedPtr<FBackChannelOSCPacket> RecreatedPacket = FBackChannelOSCPacket::CreateFromBuffer(BundleBuffer.GetData(), BundleBuffer.Num());
180 Вызывает check(RecreatedPacket->GetType() == OSCPacketType::Bundle)
182 Объявляет — TSharedPtr<FBackChannelOSCBundle> RecreatedBuffer = StaticCastSharedPtr<FBackChannelOSCBundle>(RecreatedPacket);
184 Вызывает check(RecreatedBuffer->GetElementCount() == 2)
186 Объявляет — const TArray<uint8>& Element1 = RecreatedBuffer->GetElement(0);
187 Объявляет — const TArray<uint8>& Element2 = RecreatedBuffer->GetElement(1);
189 Вызывает check(FBackChannelOSCPacket::GetType(Element1.GetData(), Element1.Num()) == OSCPacketType::Message)
190 Вызывает check(FBackChannelOSCPacket::GetType(Element2.GetData(), Element2.Num()) == OSCPacketType::Message)
192 Объявляет — TSharedPtr<FBackChannelOSCMessage> RecreatedMsg1 = FBackChannelOSCMessage::CreateFromBuffer(Element1.GetData(), Element1.Num());
193 Объявляет — TSharedPtr<FBackChannelOSCMessage> RecreatedMsg2 = FBackChannelOSCMessage::CreateFromBuffer(Element2.GetData(), Element2.Num());
195 Вызывает check(RecreatedMsg1.IsValid())
196 Вызывает check(RecreatedMsg2.IsValid())
198 Объявляет — FString OutMsg1Text, OutMsg2Text;
203 Вызывает RecreatedMsg1->Read(TEXT("String"), OutMsg1Text)
204 Вызывает RecreatedMsg2->Read(TEXT("String"), OutMsg2Text)
206 Вызывает check(OutMsg1Text == Msg1Test)
207 Вызывает check(OutMsg2Text == Msg2Test)
209 Возвращает true
```

<a id="sym-217249"></a>

## FBackChannelConnection::FBackChannelConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 40 · function

```
FBackChannelConnection::FBackChannelConnection()
```

AST · строки 40–48

```
42 Записывает в Socket значение nullptr
43 Записывает в IsListener значение false
44 Записывает в TimeSinceStatsSet значение 0
46 Вызывает GConfig->GetInt(TEXT("BackChannel"), TEXT("SendBufferSize"), SendBufferSize, GEngineIni)
47 Вызывает GConfig->GetInt(TEXT("BackChannel"), TEXT("RecvBufferSize"), ReceiveBufferSize, GEngineIni)
```

<a id="sym-217250"></a>

## FBackChannelConnection::~FBackChannelConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 50 · function

```
FBackChannelConnection::~FBackChannelConnection()
```

AST · строки 50–56

```
52 Если (Socket)
54   Вызывает Close()
```

<a id="sym-217251"></a>

## FBackChannelConnection::GetPacketsReceived

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 59 · function

```
uint32 FBackChannelConnection::GetPacketsReceived() const
```

AST · строки 59–62

```
61 Возвращает ConnectionStats.PacketsReceived
```

<a id="sym-217252"></a>

## FBackChannelConnection::IsConnected

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 64 · function

```
bool FBackChannelConnection::IsConnected() const
```

AST · строки 64–69

```
66 Объявляет — FBackChannelConnection* NonConstThis = const_cast<FBackChannelConnection*>(this);
67 Объявляет — FScopeLock Lock(&NonConstThis->SocketMutex);
68 Возвращает Socket != nullptr && Socket->GetConnectionState() == ESocketConnectionState::SCS_Connected
```

<a id="sym-217253"></a>

## FBackChannelConnection::IsListening

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 71 · function

```
bool FBackChannelConnection::IsListening() const
```

AST · строки 71–74

```
73 Возвращает IsListener
```

<a id="sym-217254"></a>

## FBackChannelConnection::GetDescription

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 76 · function

```
FString FBackChannelConnection::GetDescription() const
```

AST · строки 76–82

```
78 Объявляет — FBackChannelConnection* NonConstThis = const_cast<FBackChannelConnection*>(this);
79 Объявляет — FScopeLock Lock(&NonConstThis->SocketMutex);
81 Возвращает Socket ? Socket->GetDescription() : TEXT("No Socket")
```

<a id="sym-217255"></a>

## FBackChannelConnection::Close

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 84 · function

```
void FBackChannelConnection::Close()
```

AST · строки 84–94

```
86 Объявляет — FScopeLock Lock(&SocketMutex);
87 Если (Socket)
89   Вызывает UE_LOGF(LogBackChannel, Log, "Closing connection %ls", *Socket->GetDescription())
90   Вызывает Socket->Close()
91   Вызывает ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->DestroySocket(Socket)
92   Записывает в Socket значение nullptr
```

<a id="sym-217256"></a>

## FBackChannelConnection::CloseWithError

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 96 · function

```
void FBackChannelConnection::CloseWithError(const TCHAR * Error,FSocket * InSocket)
```

AST · строки 96–110

```
98 Объявляет — const TCHAR* SocketErr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError(SE_GET_LAST_ERROR_CODE);
100 Если (InSocket == nullptr)
102   Записывает в InSocket значение Socket
105 Объявляет — FString SockDesc = InSocket != nullptr ? InSocket->GetDescription() : TEXT("(No Socket)");
107 Вызывает UE_LOGF(LogBackChannel, Error, "%ls, Err: %ls, Socket:%ls", Error, SocketErr, *SockDesc)
109 Вызывает Close()
```

<a id="sym-217257"></a>

## FBackChannelConnection::Connect

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 112 · function

```
bool FBackChannelConnection::Connect(const TCHAR * InEndPoint)
```

AST · строки 112–214

```
114 Объявляет — FScopeLock Lock(&SocketMutex);
116 Если (IsConnected())
118   Вызывает Close()
121 Записывает в IsAttemptingConnection значение true
123 Объявляет — FString LocalEndPoint = InEndPoint;
124 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
127 Объявляет — TSharedPtr<FInternetAddr> TargetAddr;
128 Объявляет — FIPv4Endpoint EndPointv4;
129 Если (FIPv4Endpoint::Parse(LocalEndPoint, EndPointv4))
131   Записывает в TargetAddr значение EndPointv4.ToInternetAddr()
133 Иначе
136   Объявляет — FString AddressPart;
137   Объявляет — int32 Port = 0;
138   Если (LocalEndPoint.StartsWith(TEXT("[")))
141     Объявляет — int32 CloseBracket;
142     Если (LocalEndPoint.FindChar(TEXT(']'), CloseBracket))
144       Записывает в AddressPart значение LocalEndPoint.Mid(1, CloseBracket - 1)
145       Объявляет — FString PortStr = LocalEndPoint.Mid(CloseBracket + 1);
146       Если (PortStr.StartsWith(TEXT(":")))
148         Вызывает LexFromString(Port, *PortStr.Mid(1))
153   Если (!AddressPart.IsEmpty())
155     Если (Port <= 0 || Port > 65535)
157       Вызывает UE_LOGF(LogBackChannel, Error, "Invalid or missing port in endpoint '%ls'", InEndPoint)
158       Возвращает false
161     Записывает в TargetAddr значение SocketSubsystem->GetAddressFromString(AddressPart)
162     Если (TargetAddr.IsValid())
164       Вызывает TargetAddr->SetPort(Port)
169 Если (!TargetAddr.IsValid())
171   Вызывает UE_LOGF(LogBackChannel, Error, "Failed to parse endpoint '%ls'", InEndPoint)
172   Возвращает false
176 Объявляет — FName ProtocolType = TargetAddr->GetProtocolType();
177 Объявляет — FSocket* NewSocket = SocketSubsystem->CreateSocket(NAME_Stream, TEXT("FBackChannelConnection Client Socket"), ProtocolType);
178 Если (NewSocket)
180   Вызывает NewSocket->SetNonBlocking()
183   Вызывает SetSocketBufferSizes(NewSocket, SendBufferSize, ReceiveBufferSize)
185   Объявляет — bool Success = NewSocket->Connect(*TargetAddr);
187   Если (!Success)
189     Объявляет — ESocketErrors LastErr = SocketSubsystem->GetLastErrorCode();
191     Если (LastErr == SE_EINPROGRESS || LastErr == SE_EWOULDBLOCK)
193       Записывает в Success значение true
195     Иначе
197       Вызывает UE_LOGF(LogBackChannel, Warning, "Connect failed with error code (%d) error (%ls)", LastErr, SocketSubsystem->GetSocketError(LastErr))
201   Если (Success)
203     Вызывает UE_LOGF(LogBackChannel, Log, "Opening connection to %ls (localport: %d)", *NewSocket->GetDescription(), NewSocket->GetPortNo())
204     Вызывает Attach(NewSocket)
206   Иначе
208     Вызывает CloseWithError(*FString::Printf(TEXT("Failed to open connection to %s."), InEndPoint), NewSocket)
209     Вызывает SocketSubsystem->DestroySocket(NewSocket)
213 Возвращает Socket != nullptr
```

<a id="sym-217258"></a>

## FBackChannelConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 217 · function

```
void FBackChannelConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

AST · строки 217–228

```
220 Записывает в SendBufferSize значение FMath::Max(DesiredSendSize, SendBufferSize)
221 Записывает в ReceiveBufferSize значение FMath::Max(DesiredReceiveSize, ReceiveBufferSize)
224 Если (Socket != nullptr)
226   Вызывает SetSocketBufferSizes(Socket, SendBufferSize, SendBufferSize)
```

<a id="sym-217259"></a>

## FBackChannelConnection::SetSocketBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 230 · function

```
void FBackChannelConnection::SetSocketBufferSizes(FSocket * NewSocket,int32 DesiredSendSize,int32 DesiredReceiveSize)
```

AST · строки 230–288

```
232 Объявляет — int32 AllocatedSendSize = 0;
233 Объявляет — int32 AllocatedReceiveSize = 0;
235 Объявляет — int32 RequestedSendSize = DesiredSendSize;
236 Объявляет — int32 RequestedReceiveSize = DesiredReceiveSize;
237 Объявляет — bool bWasSet = false;
240 Цикл с условием — while (AllocatedSendSize < RequestedSendSize && !bWasSet)
244   Записывает в bWasSet значение NewSocket->SetSendBufferSize(RequestedSendSize, AllocatedSendSize)
249   Если (!bWasSet && AllocatedSendSize < RequestedSendSize)
251     Записывает в RequestedSendSize значение RequestedSendSize / 2
255 Если (AllocatedSendSize != DesiredSendSize)
257   Вызывает UE_LOGF(LogBackChannel, Warning, "Wanted send buffer of %d for %ls but OS only allowed %d", DesiredSendSize, *NewSocket->GetDescription(), AllocatedSendSize)
259 Иначе
261   Вызывает UE_LOGF(LogBackChannel, Log, "Set send buffer to %d bytes for %ls", AllocatedSendSize, *NewSocket->GetDescription())
264 Записывает в bWasSet значение false
267 Цикл с условием — while (AllocatedReceiveSize < RequestedReceiveSize && !bWasSet)
269   Записывает в bWasSet значение NewSocket->SetReceiveBufferSize(RequestedReceiveSize, AllocatedReceiveSize)
274   Если (!bWasSet && AllocatedReceiveSize < RequestedReceiveSize)
276     Записывает в RequestedReceiveSize значение RequestedReceiveSize / 2
280 Если (AllocatedReceiveSize != DesiredReceiveSize)
282   Вызывает UE_LOGF(LogBackChannel, Warning, "Wanted receive buffer of %d for %ls but OS only allowed %d", DesiredReceiveSize, *NewSocket->GetDescription(), AllocatedReceiveSize)
284 Иначе
286   Вызывает UE_LOGF(LogBackChannel, Log, "Set receive buffer to %d bytes for %ls", AllocatedSendSize, *NewSocket->GetDescription())
```

<a id="sym-217260"></a>

## FBackChannelConnection::Listen

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 290 · function

```
bool FBackChannelConnection::Listen(const int16 Port)
```

AST · строки 290–375

```
292 Объявляет — FScopeLock Lock(&SocketMutex);
294 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
297 Объявляет — FSocket* NewSocket = nullptr;
298 Объявляет — TSharedRef<FInternetAddr> BindAddr = SocketSubsystem->CreateInternetAddr();
300 Ветка препроцессора — #if PLATFORM_HAS_BSD_IPV6_SOCKETS
301   Записывает в NewSocket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("FBackChannelConnection Listener"), FNetworkProtocolTypes::IPv6)
302   Если (NewSocket)
308     Записывает в BindAddr значение SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv6)
309     Вызывает BindAddr->SetAnyAddress()
310     Вызывает BindAddr->SetPort(Port)
314 Если (!NewSocket)
317   Записывает в NewSocket значение SocketSubsystem->CreateSocket(NAME_Stream, TEXT("FBackChannelConnection Listener"), FNetworkProtocolTypes::IPv4)
318   Если (NewSocket)
320     Объявляет — FIPv4Endpoint Endpoint(FIPv4Address::Any, Port);
321     Записывает в BindAddr значение Endpoint.ToInternetAddr()
325 Если (NewSocket != nullptr)
327   Объявляет — bool Error = !NewSocket->SetReuseAddr(true);
329   Если (!Error)
331     Записывает в Error значение !NewSocket->SetRecvErr()
334   Если (!Error)
336     Записывает в Error значение !NewSocket->SetNonBlocking()
339   Если (!Error)
341     Записывает в Error значение !NewSocket->Bind(*BindAddr)
344   Если (!Error)
346     Записывает в Error значение !NewSocket->Listen(8)
349   Если (Error)
351     Объявляет — const TCHAR* SocketErr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError(SE_GET_LAST_ERROR_CODE);
352     Вызывает GLog->Logf(TEXT("Failed to create the listen socket as configured. %s"), SocketErr)
354     Вызывает SocketSubsystem->DestroySocket(NewSocket)
356     Записывает в NewSocket значение nullptr
360 Если (NewSocket == nullptr)
362   Объявляет — const TCHAR* SocketErr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError(SE_GET_LAST_ERROR_CODE);
364   Вызывает UE_LOGF(LogBackChannel, Error, "Failed to open socket on port %d. Err: %ls", Port, SocketErr)
365   Вызывает CloseWithError(*FString::Printf(TEXT("Failed to start listening on port %d"), Port))
367 Иначе
369   Вызывает UE_LOGF(LogBackChannel, Log, "Listening on %ls (localport: %d)", *NewSocket->GetDescription(), NewSocket->GetPortNo())
370   Вызывает Attach(NewSocket)
371   Записывает в IsListener значение true
374 Возвращает NewSocket != nullptr
```

<a id="sym-217261"></a>

## FBackChannelConnection::WaitForConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 377 · function

```
bool FBackChannelConnection::WaitForConnection(double InTimeout,TFunction<bool (TSharedRef<IBackChannelSocketConnection>)> InDelegate)
```

AST · строки 377–471

```
379 Объявляет — FScopeLock Lock(&SocketMutex);
381 Если (!Socket)
383   Вызывает UE_LOGF(LogBackChannel, Error, "Connection has no socket. Call Listen/Connect before WaitForConnection")
384   Возвращает false
387 Объявляет — FTimespan SleepTime = FTimespan(0, 0, InTimeout);
391 Объявляет — bool CheckSucceeded = false;
392 Объявляет — bool HasConnection = false;
394 Если (IsListener)
396   Записывает в CheckSucceeded значение Socket->WaitForPendingConnection(HasConnection, SleepTime)
398 Иначе
400   Объявляет — ESocketConnectionState State = Socket->GetConnectionState();
402   Если (State == ESocketConnectionState::SCS_ConnectionError)
404     Объявляет — ESocketErrors Err = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode();
406     Если (Err == ESocketErrors::SE_NO_ERROR)
408       Записывает в CheckSucceeded значение true
410     Иначе
412       Объявляет — const TCHAR* SocketErr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError(Err);
413       Вызывает UE_LOGF(LogBackChannel, Warning, "Socket has error %ls", SocketErr)
416   Иначе
418     Записывает в CheckSucceeded значение true
419     Записывает в HasConnection значение Socket->Wait(ESocketWaitConditions::WaitForWrite, SleepTime)
423 Если (CheckSucceeded)
425   Если (HasConnection)
427     Вызывает UE_LOGF(LogBackChannel, Log, "Found connection on %ls", *Socket->GetDescription())
429     Если (IsListener == false)
431       Вызывает InDelegate(AsShared())
433     Иначе
435       Объявляет — TSharedRef<FInternetAddr> RemoteAddress = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr();
437       Объявляет — FSocket* ConnectionSocket = Socket->Accept(*RemoteAddress, TEXT("RemoteConnection"));
439       Если (ConnectionSocket != nullptr)
443         Вызывает ConnectionSocket->SetNonBlocking()
446         Вызывает SetSocketBufferSizes(ConnectionSocket, SendBufferSize, ReceiveBufferSize)
449         Объявляет — TSharedRef<FBackChannelConnection> BCConnection = MakeShareable(new FBackChannelConnection);
450         Вызывает BCConnection->Attach(ConnectionSocket)
452         Если (InDelegate(BCConnection) == false)
454           Вызывает UE_LOGF(LogBackChannel, Warning, "Calling code rejected connection on %ls", *Socket->GetDescription())
455           Вызывает BCConnection->Close()
457         Иначе
459           Вызывает UE_LOGF(LogBackChannel, Log, "Accepted connection from %ls on %ls", *RemoteAddress->ToString(true), *Socket->GetDescription())
465 Иначе
467   Вызывает CloseWithError(TEXT("Connection Check Failed"))
470 Возвращает CheckSucceeded
```

<a id="sym-217262"></a>

## FBackChannelConnection::Attach

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 473 · function

```
bool FBackChannelConnection::Attach(FSocket * InSocket)
```

AST · строки 473–481

```
475 Объявляет — FScopeLock Lock(&SocketMutex);
477 Вызывает check(Socket == nullptr)
479 Записывает в Socket значение InSocket
480 Возвращает true
```

<a id="sym-217263"></a>

## FBackChannelConnection::SendData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 484 · function

```
int32 FBackChannelConnection::SendData(const void * InData,const int32 InSize)
```

AST · строки 484–519

```
486 Объявляет — FScopeLock Lock(&SocketMutex);
487 Если (!Socket)
489   Возвращает -1
492 Объявляет — int32 BytesSent(0);
493 Вызывает Socket->Send((const uint8*)InData, InSize, BytesSent)
495 Вызывает ResetStatsIfTime()
497 Если (BytesSent == -1)
499   Если (GBackChannelLogErrors)
501     Объявляет — ESocketErrors LastError = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode();
502     Объявляет — const TCHAR* SocketErr = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError(LastError);
503     Вызывает UE_CLOGF(GBackChannelLogErrors, LogBackChannel, Error, "Failed to send %d bytes of data to %ls. Err: %ls", InSize, *GetDescription(), SocketErr)
506   Операция — ConnectionStats.Errors++
507   Записывает в ConnectionStats.LastErrorTime значение FPlatformTime::Seconds()
509 Иначе
511   Операция — ConnectionStats.PacketsSent++
512   Обновляет ConnectionStats.BytesSent операцией += с BytesSent
513   Записывает в ConnectionStats.LastSuccessTime значение FPlatformTime::Seconds()
514   Записывает в ConnectionStats.LastSendTime значение ConnectionStats.LastSuccessTime
516   Вызывает UE_CLOGF(GBackChannelLogPackets, LogBackChannel, Log, "Sent %d bytes of data", BytesSent)
518 Возвращает BytesSent
```

<a id="sym-217264"></a>

## FBackChannelConnection::ReceiveData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 521 · function

```
int32 FBackChannelConnection::ReceiveData(void * OutBuffer,const int32 BufferSize)
```

AST · строки 521–549

```
523 Объявляет — FScopeLock Lock(&SocketMutex);
524 Если (!Socket)
526   Возвращает 0
529 Объявляет — int32 BytesRead(0);
530 Вызывает Socket->Recv((uint8*)OutBuffer, BufferSize, BytesRead, ESocketReceiveFlags::None)
532 Вызывает ResetStatsIfTime()
535 Если (BytesRead > 0)
537   Операция — ConnectionStats.PacketsReceived++
538   Обновляет ConnectionStats.BytesReceived операцией += с BytesRead
539   Записывает в ConnectionStats.LastSuccessTime значение FPlatformTime::Seconds()
540   Записывает в ConnectionStats.LastReceiveTime значение ConnectionStats.LastSuccessTime
541   Вызывает UE_CLOGF(GBackChannelLogPackets, LogBackChannel, Log, "Received %d bytes of data", BytesRead)
543 Иначе
543   Если (BytesRead < 0)
548 Возвращает BytesRead
```

<a id="sym-217265"></a>

## FBackChannelConnection::ResetStatsIfTime

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.cpp, строка 551 · function

```
void FBackChannelConnection::ResetStatsIfTime()
```

AST · строки 551–572

```
553 Объявляет — const double TimeNow = FPlatformTime::Seconds();
555 Если (TimeNow - TimeSinceStatsSet >= 1.0)
558   Объявляет — int PacketsReceived = ConnectionStats.PacketsReceived - LastStats.PacketsReceived;
559   Объявляет — int BytesReceived = ConnectionStats.BytesReceived - LastStats.BytesReceived;
560   Объявляет — int PacketsSent = ConnectionStats.PacketsSent - LastStats.PacketsSent;
561   Объявляет — int BytesSent = ConnectionStats.BytesSent - LastStats.BytesSent;
562   Объявляет — int Errors = ConnectionStats.Errors - LastStats.Errors;
564   Вызывает SET_DWORD_STAT(STAT_BackChannelPacketsRecv, PacketsReceived)
565   Вызывает SET_DWORD_STAT(STAT_BackChannelBytesRecv, BytesReceived)
566   Вызывает SET_DWORD_STAT(STAT_BackChannelPacketsSent, PacketsSent)
567   Вызывает SET_DWORD_STAT(STAT_BackChannelBytesSent, BytesSent)
568   Вызывает SET_DWORD_STAT(STAT_BackChannelErrors, Errors)
570   Записывает в LastStats значение ConnectionStats
```

<a id="sym-217266"></a>

## FBackChannelConnection::FBackChannelConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 20 · prototype

```
UE_API FBackChannelConnection::FBackChannelConnection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217249)

<a id="sym-217267"></a>

## FBackChannelConnection::~FBackChannelConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 21 · prototype

```
UE_API FBackChannelConnection::~FBackChannelConnection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217250)

<a id="sym-217268"></a>

## FBackChannelConnection::Connect

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 24 · prototype

```
UE_API bool FBackChannelConnection::Connect(const TCHAR * InEndPoint)
```

[Разбор связанной реализации](symbols-0218.md#sym-217257)

Комментарий исходника

```
Start connecting to the specified port for incoming connections. Use WaitForConnection to check status.
```

<a id="sym-217269"></a>

## FBackChannelConnection::Listen

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 27 · prototype

```
UE_API bool FBackChannelConnection::Listen(const int16 Port)
```

[Разбор связанной реализации](symbols-0218.md#sym-217260)

Комментарий исходника

```
Start listening on the specified port for incoming connections. Use WaitForConnection to accept one.
```

<a id="sym-217270"></a>

## FBackChannelConnection::Close

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 30 · prototype

```
UE_API void FBackChannelConnection::Close()
```

[Разбор связанной реализации](symbols-0218.md#sym-217255)

Комментарий исходника

```
Close the connection
```

<a id="sym-217271"></a>

## FBackChannelConnection::WaitForConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 33 · prototype

```
UE_API bool FBackChannelConnection::WaitForConnection(double InTimeout,TFunction<bool (TSharedRef<IBackChannelSocketConnection>)> InDelegate)
```

[Разбор связанной реализации](symbols-0218.md#sym-217261)

Комментарий исходника

```
Waits for an icoming or outgoing connection to be made
```

<a id="sym-217272"></a>

## FBackChannelConnection::Attach

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 36 · prototype

```
UE_API bool FBackChannelConnection::Attach(FSocket * InSocket)
```

[Разбор связанной реализации](symbols-0218.md#sym-217262)

Комментарий исходника

```
Attach this connection to the provided socket
```

<a id="sym-217273"></a>

## FBackChannelConnection::SendData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 39 · prototype

```
UE_API int32 FBackChannelConnection::SendData(const void * InData,const int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217263)

Комментарий исходника

```
Send data over our connection. The number of bytes sent is returned
```

<a id="sym-217274"></a>

## FBackChannelConnection::ReceiveData

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 42 · prototype

```
UE_API int32 FBackChannelConnection::ReceiveData(void * OutBuffer,const int32 BufferSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217264)

Комментарий исходника

```
Read data from our remote connection. The number of bytes received is returned
```

<a id="sym-217275"></a>

## FBackChannelConnection::IsConnected

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 45 · prototype

```
UE_API bool FBackChannelConnection::IsConnected() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217252)

Комментарий исходника

```
Return our current connection state
```

<a id="sym-217276"></a>

## FBackChannelConnection::IsListening

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 48 · prototype

```
UE_API bool FBackChannelConnection::IsListening() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217253)

Комментарий исходника

```
Returns true if this connection is currently listening for incoming connections
```

<a id="sym-217277"></a>

## FBackChannelConnection::GetDescription

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 51 · prototype

```
UE_API FString FBackChannelConnection::GetDescription() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217254)

Комментарий исходника

```
Return a string describing this connection
```

<a id="sym-217278"></a>

## FBackChannelConnection::GetSocket

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 54 · function

```
FSocket * FBackChannelConnection::GetSocket()
```

AST · строки 54–54

```
54 Возвращает Socket
```

<a id="sym-217279"></a>

## FBackChannelConnection::GetPacketsReceived

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 57 · prototype

```
UE_API uint32 FBackChannelConnection::GetPacketsReceived() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217251)

Комментарий исходника

```
Todo - Proper stats
```

<a id="sym-217280"></a>

## FBackChannelConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 60 · prototype

```
UE_API void FBackChannelConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217258)

Комментарий исходника

```
Set the specified send and receive buffer sizes, if supported
```

<a id="sym-217281"></a>

## FBackChannelConnection::GetConnectionStats

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 62 · function

```
const FConnectionStats & FBackChannelConnection::GetConnectionStats() const
```

Границы Ctags · строки 62–62

```
62 Возвращает ConnectionStats
```

<a id="sym-217282"></a>

## FBackChannelConnection::CloseWithError

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 68 · prototype

```
UE_API void FBackChannelConnection::CloseWithError(const TCHAR * Error,FSocket * InSocket=nullptr)
```

[Разбор связанной реализации](symbols-0218.md#sym-217256)

<a id="sym-217283"></a>

## FBackChannelConnection::ResetStatsIfTime

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 69 · prototype

```
UE_API void FBackChannelConnection::ResetStatsIfTime()
```

[Разбор связанной реализации](symbols-0218.md#sym-217265)

<a id="sym-217284"></a>

## FBackChannelConnection::SetSocketBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelConnection.h, строка 72 · prototype

```
UE_API void FBackChannelConnection::SetSocketBufferSizes(FSocket * NewSocket,int32 DesiredSendSize,int32 DesiredReceiveSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217259)

Комментарий исходника

```
Attempts to set the specified buffer size on our socket, will drop by 50% each time until success
```

<a id="sym-217285"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelTransport.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogBackChannel)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-217286"></a>

## FBackChannelTransport::CreateConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/BackChannelTransport.cpp, строка 18 · function

```
TSharedPtr<IBackChannelSocketConnection> FBackChannelTransport::CreateConnection(const int32 Type)
```

AST · строки 18–23

```
20 Вызывает check(Type == IBackChannelTransport::TCP)
21 Объявляет — TSharedPtr<FBackChannelConnection> Connection = MakeShareable(new FBackChannelConnection());
22 Возвращает Connection
```

<a id="sym-217287"></a>

## FBackChannelTestTransport::FBackChannelTestTransport

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 15 · function

```
FBackChannelTestTransport::FBackChannelTestTransport(const FString & InName,const bool bInComplexTask)
```

AST · строки 15–16

```
16 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
16 Пустое тело функции.
```

<a id="sym-217288"></a>

## FBackChannelTestTransport::CreateListener

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 18 · function

```
void FBackChannelTestTransport::CreateListener()
```

AST · строки 18–24

```
20 Если (IBackChannelTransport* BC = IBackChannelTransport::Get())
22   Записывает в ListenerConnection значение BC->CreateConnection(IBackChannelTransport::TCP)
```

<a id="sym-217289"></a>

## FBackChannelTestTransport::CreateConnection1

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 26 · function

```
void FBackChannelTestTransport::CreateConnection1()
```

AST · строки 26–32

```
28 Если (IBackChannelTransport* BC = IBackChannelTransport::Get())
30   Записывает в ClientConnection значение BC->CreateConnection(IBackChannelTransport::TCP)
```

<a id="sym-217290"></a>

## FBackChannelTestTransport::ConnectListenerAndConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 34 · function

```
bool FBackChannelTestTransport::ConnectListenerAndConnection()
```

AST · строки 34–70

```
36 Объявляет — FThreadSafeBool WaitingForConnect;
37 Объявляет — FThreadSafeBool ServerIsConnected;
39 Вызывает ListenerConnection->Listen(DefaultPort)
40 Вызывает ClientConnection->Connect(*FString::Printf(TEXT("127.0.0.1:%d"), (int)DefaultPort))
42 Объявляет — bool ClientConnected = false;
43 Объявляет — bool AcceptConnected = false;
45 Объявляет — FBackChannelThreadedListener ThreadedConnection;
47 Вызывает ThreadedConnection.Start(ListenerConnection.ToSharedRef(), FBackChannelListenerDelegate::CreateLambda([this, &AcceptConnected](TSharedPtr<IBackChannelSocketConnection> NewConnection) { AcceptConnected = true; AcceptedConnection = NewConnection; return true; }))
55 Тело цикла — do
57   Если (ClientConnected == false)
59     Вызывает ClientConnection->WaitForConnection(0, [&ClientConnected](TSharedPtr<IBackChannelSocketConnection> NewConnection) { ClientConnected = true; return true; })
65   Вызывает FPlatformProcess::SleepNoStats(0.5)
55 Условие продолжения — (!ClientConnected || !AcceptConnected)
69 Возвращает AcceptedConnection.IsValid()
```

<a id="sym-217291"></a>

## FBackChannelTestTransport::ConnectListenerAndConnection::__anon625124930202

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 49 · function

```
FBackChannelTestTransport::ConnectListenerAndConnection::__anon625124930202(TSharedPtr<IBackChannelSocketConnection> NewConnection)
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this, &AcceptConnected]
50 Записывает в AcceptConnected значение true
51 Записывает в AcceptedConnection значение NewConnection
52 Возвращает true
```

<a id="sym-217292"></a>

## FBackChannelTestTransport::ConnectListenerAndConnection::__anon625124930302

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 59 · function

```
FBackChannelTestTransport::ConnectListenerAndConnection::__anon625124930302(TSharedPtr<IBackChannelSocketConnection> NewConnection)
```

Лямбда AST · строки 59–62

```
59 Захват лямбды — [&ClientConnected]
60 Записывает в ClientConnected значение true
61 Возвращает true
```

<a id="sym-217293"></a>

## FBackChannelTestCreate::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 80 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FBackChannelTestCreate,FBackChannelTestTransport,"BackChannel.TestTransport",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FBackChannelTestCreate::RunTest(const FString & Parameters)
```

AST · строки 80–86

```
82 Вызывает CreateListener()
83 Вызывает CreateConnection1()
85 Возвращает ListenerConnection.IsValid() && ClientConnection.IsValid()
```

<a id="sym-217294"></a>

## FBackChannelTestConnect::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 91 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FBackChannelTestConnect,FBackChannelTestTransport,"Project.BackChannel.TestConnect",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FBackChannelTestConnect::RunTest(const FString & Parameters)
```

AST · строки 91–99

```
93 Вызывает CreateListener()
94 Вызывает CreateConnection1()
96 Вызывает ConnectListenerAndConnection()
98 Возвращает ListenerConnection.IsValid() && ClientConnection.IsValid() && AcceptedConnection.IsValid()
```

<a id="sym-217295"></a>

## FBackChannelTestSendReceive::RunTest

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Transport/TestBackChannelTransport.cpp, строка 103 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FBackChannelTestSendReceive,FBackChannelTestTransport,"Project.BackChannel.TestConnect",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FBackChannelTestSendReceive::RunTest(const FString & Parameters)
```

AST · строки 103–126

```
105 Вызывает CreateListener()
106 Вызывает CreateConnection1()
107 Вызывает ConnectListenerAndConnection()
109 Объявляет — FString Msg = TEXT("Hello!");
110 Объявляет — TCHAR MsgReceived[256] = { 0 };
113 Объявляет — int32 MsgSize = Msg.Len() * sizeof(TCHAR);
115 Объявляет — int32 Sent = ClientConnection->SendData(*Msg, MsgSize);
117 Вызывает check(Sent == MsgSize)
119 Объявляет — int32 Received = AcceptedConnection->ReceiveData(MsgReceived, 256);
121 Вызывает check(Received == Sent)
123 Вызывает check(Msg == MsgReceived)
125 Возвращает true
```

<a id="sym-217296"></a>

## FBackChannelThreadedListener::FBackChannelThreadedListener

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 8 · function

```
FBackChannelThreadedListener::FBackChannelThreadedListener()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-217297"></a>

## FBackChannelThreadedListener::~FBackChannelThreadedListener

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 12 · function

```
FBackChannelThreadedListener::~FBackChannelThreadedListener()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Stop()
```

<a id="sym-217298"></a>

## FBackChannelThreadedListener::IsRunning

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 17 · function

```
bool FBackChannelThreadedListener::IsRunning() const
```

AST · строки 17–20

```
19 Возвращает bIsRunning
```

<a id="sym-217299"></a>

## FBackChannelThreadedListener::Start

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 22 · function

```
void FBackChannelThreadedListener::Start(TSharedRef<IBackChannelSocketConnection> InConnection,FBackChannelListenerDelegate InDelegate)
```

AST · строки 22–31

```
24 Записывает в Connection значение InConnection
25 Записывает в Delegate значение InDelegate
27 Записывает в bIsRunning значение true
28 Записывает в bExitRequested значение false
30 Вызывает FRunnableThread::Create(this, TEXT("FBackChannelSocketThread"), 32 * 1024)
```

<a id="sym-217300"></a>

## FBackChannelThreadedListener::Run

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 33 · function

```
uint32 FBackChannelThreadedListener::Run()
```

AST · строки 33–46

```
35 Цикл с условием — while (bExitRequested == false)
37   Объявляет — FScopeLock RunningLock(&RunningCS);
39   Вызывает Connection->WaitForConnection(1, [this](TSharedRef<IBackChannelSocketConnection> NewConnection) { return Delegate.Execute(NewConnection); })
44 Записывает в bIsRunning значение false
45 Возвращает 0
```

<a id="sym-217301"></a>

## FBackChannelThreadedListener::Run::__anonc8e0d53b0102

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 39 · function

```
FBackChannelThreadedListener::Run::__anonc8e0d53b0102(TSharedRef<IBackChannelSocketConnection> NewConnection)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — [this]
40 Возвращает Delegate.Execute(NewConnection)
```

<a id="sym-217302"></a>

## FBackChannelThreadedListener::Stop

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/BackChannelThreadedConnection.cpp, строка 48 · function

```
void FBackChannelThreadedListener::Stop()
```

AST · строки 48–58

```
50 Записывает в bExitRequested значение true
52 Если (IsRunning())
54   Объявляет — FScopeLock RunLock(&RunningCS);
57 Записывает в bExitRequested значение false
```

<a id="sym-217303"></a>

## FBackChannelDispatchMap::FBackChannelDispatchMap

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/DispatchMap.cpp, строка 7 · function

```
FBackChannelDispatchMap::FBackChannelDispatchMap()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-217304"></a>

## FBackChannelDispatchMap::AddRoute

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/DispatchMap.cpp, строка 12 · function

```
FDelegateHandle FBackChannelDispatchMap::AddRoute(FStringView InPath,FBackChannelRouteDelegate::FDelegate Delegate)
```

AST · строки 12–22

```
14 Объявляет — FString LowerPath = FString::ConstructFromPtrSize(InPath.GetData(), InPath.Len()).ToLower();
16 Если (DispatchMap.Contains(LowerPath) == false)
18   Вызывает DispatchMap.Add(LowerPath)
21 Возвращает DispatchMap.FindChecked(LowerPath).Add(Delegate)
```

<a id="sym-217305"></a>

## FBackChannelDispatchMap::RemoveRoute

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/DispatchMap.cpp, строка 24 · function

```
void FBackChannelDispatchMap::RemoveRoute(FStringView InPath,FDelegateHandle DelegateHandle)
```

AST · строки 24–34

```
26 Объявляет — FString LowerPath = FString::ConstructFromPtrSize(InPath.GetData(), InPath.Len()).ToLower();
28 Объявляет — auto DelegateList = DispatchMap.Find(LowerPath);
30 Если (DelegateList != nullptr)
32   Вызывает DelegateList->Remove(DelegateHandle)
```

<a id="sym-217306"></a>

## FBackChannelDispatchMap::DispatchMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Private/Utils/DispatchMap.cpp, строка 50 · function

```
bool FBackChannelDispatchMap::DispatchMessage(IBackChannelPacket & Message)
```

AST · строки 50–68

```
52 Объявляет — FString LowerAddress = Message.GetPath().ToLower();
54 Объявляет — bool DidDispatch = true;
56 Перебор — for (const auto& KV : DispatchMap)
58   Объявляет — FString LowerPath = KV.Key.ToLower();
60   Если (LowerAddress.StartsWith(LowerPath))
62     Вызывает KV.Value.Broadcast(Message)
63     Записывает в DidDispatch значение true
67 Возвращает DidDispatch
```

<a id="sym-217307"></a>

## IBackChannelConnection::~IBackChannelConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 14 · prototype

```
IBackChannelConnection::~IBackChannelConnection()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217308"></a>

## IBackChannelConnection::GetProtocolName

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 16 · prototype

```
FString IBackChannelConnection::GetProtocolName() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217309"></a>

## IBackChannelConnection::CreatePacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 18 · prototype

```
TBackChannelSharedPtr<IBackChannelPacket> IBackChannelConnection::CreatePacket()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217310"></a>

## IBackChannelConnection::SendPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 20 · prototype

```
int IBackChannelConnection::SendPacket(const TBackChannelSharedPtr<IBackChannelPacket> & Packet)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217311"></a>

## IBackChannelConnection::AddRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 23 · prototype

```
FDelegateHandle IBackChannelConnection::AddRouteDelegate(FStringView Path,FBackChannelRouteDelegate::FDelegate Delegate)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217312"></a>

## IBackChannelConnection::RemoveRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 26 · prototype

```
void IBackChannelConnection::RemoveRouteDelegate(FStringView Path,FDelegateHandle & InHandle)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217313"></a>

## IBackChannelConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelConnection.h, строка 29 · prototype

```
void IBackChannelConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217314"></a>

## IBackChannelPacket::~IBackChannelPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 17 · prototype

```
IBackChannelPacket::~IBackChannelPacket()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217315"></a>

## IBackChannelPacket::GetProtocolID

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 19 · prototype

```
FBackChannelPacketType IBackChannelPacket::GetProtocolID() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217316"></a>

## IBackChannelPacket::GetProtocolName

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 21 · prototype

```
FString IBackChannelPacket::GetProtocolName() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217317"></a>

## IBackChannelPacket::IsWritable

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 23 · prototype

```
bool IBackChannelPacket::IsWritable() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217318"></a>

## IBackChannelPacket::IsReadable

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 25 · prototype

```
bool IBackChannelPacket::IsReadable() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217319"></a>

## IBackChannelPacket::SetPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 30 · prototype

```
int IBackChannelPacket::SetPath(const TCHAR * InPath)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217320"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 33 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const int32 Value)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217321"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 36 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const float Value)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217322"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 39 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const bool Value)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217323"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 42 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const TCHAR * Value)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217324"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 45 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const FString & Value)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217325"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 48 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const TArrayView<const uint8> Value)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217326"></a>

## IBackChannelPacket::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 51 · prototype

```
int IBackChannelPacket::Write(const TCHAR * Name,const void * InBlob,int32 BlobSize)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217327"></a>

## IBackChannelPacket::GetPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 56 · prototype

```
FString IBackChannelPacket::GetPath() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217328"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 59 · prototype

```
int IBackChannelPacket::Read(const TCHAR * Name,int32 & Value)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217329"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 62 · prototype

```
int IBackChannelPacket::Read(const TCHAR * Name,float & Value)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217330"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 65 · prototype

```
int IBackChannelPacket::Read(const TCHAR * Name,bool & Value)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217331"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 68 · prototype

```
int IBackChannelPacket::Read(const TCHAR * Name,FString & Value)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217332"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 71 · prototype

```
int IBackChannelPacket::Read(const TCHAR * Name,TArray<uint8> & Data)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217333"></a>

## IBackChannelPacket::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 74 · prototype

```
int IBackChannelPacket::Read(const TCHAR * InName,void * OutBlob,int32 MaxBlobSize,int32 & OutBlobSize)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217334"></a>

## IBackChannelPacket::ResetReading

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/IBackChannelPacket.h, строка 77 · prototype

```
void IBackChannelPacket::ResetReading()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217335"></a>

## FBackChannelOSCBundle::FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 12 · prototype

```
FBackChannelOSCBundle::FBackChannelOSCBundle(OSCPacketMode InMode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217188)

<a id="sym-217336"></a>

## FBackChannelOSCBundle::~FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 13 · prototype

```
FBackChannelOSCBundle::~FBackChannelOSCBundle()
```

[Разбор связанной реализации](symbols-0218.md#sym-217189)

<a id="sym-217337"></a>

## FBackChannelOSCBundle::FBackChannelOSCBundle

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 15 · prototype

```
FBackChannelOSCBundle::FBackChannelOSCBundle(FBackChannelOSCBundle && RHS)
```

[Разбор связанной реализации](symbols-0218.md#sym-217190)

<a id="sym-217338"></a>

## FBackChannelOSCBundle::operator =

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 17 · prototype

```
FBackChannelOSCBundle & FBackChannelOSCBundle::operator =(FBackChannelOSCBundle && RHS)
```

[Разбор связанной реализации](symbols-0218.md#sym-217191)

<a id="sym-217339"></a>

## FBackChannelOSCBundle::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 19 · function

```
OSCPacketType FBackChannelOSCBundle::GetType() const
```

AST · строки 19–19

```
19 Возвращает OSCPacketType::Bundle
```

<a id="sym-217340"></a>

## FBackChannelOSCBundle::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 21 · prototype

```
int32 FBackChannelOSCBundle::GetSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217192)

<a id="sym-217341"></a>

## FBackChannelOSCBundle::AddElement

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 23 · prototype

```
void FBackChannelOSCBundle::AddElement(const void * InData,const int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217193)

<a id="sym-217342"></a>

## FBackChannelOSCBundle::GetElementCount

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 25 · prototype

```
int32 FBackChannelOSCBundle::GetElementCount() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217194)

<a id="sym-217343"></a>

## FBackChannelOSCBundle::GetElement

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 27 · prototype

```
const TArray<uint8> & FBackChannelOSCBundle::GetElement(const int32 Index) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217195)

<a id="sym-217344"></a>

## FBackChannelOSCBundle::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 29 · prototype

```
TArray<uint8> FBackChannelOSCBundle::WriteToBuffer() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217196)

<a id="sym-217345"></a>

## FBackChannelOSCBundle::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 31 · prototype

```
void FBackChannelOSCBundle::WriteToBuffer(TArray<uint8> & Buffer) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217197)

<a id="sym-217346"></a>

## FBackChannelOSCBundle::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCBundle.h, строка 33 · prototype

```
TSharedPtr<FBackChannelOSCBundle> FBackChannelOSCBundle::CreateFromBuffer(const void * Data,int32 DataLength)
```

[Разбор связанной реализации](symbols-0218.md#sym-217198)

<a id="sym-217347"></a>

## FBackChannelOSCConnection::FBackChannelOSCConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 24 · prototype

```
UE_API FBackChannelOSCConnection::FBackChannelOSCConnection(TSharedRef<IBackChannelSocketConnection> InConnection)
```

[Разбор связанной реализации](symbols-0218.md#sym-217199)

<a id="sym-217348"></a>

## FBackChannelOSCConnection::~FBackChannelOSCConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 26 · prototype

```
UE_API FBackChannelOSCConnection::~FBackChannelOSCConnection()
```

[Разбор связанной реализации](symbols-0218.md#sym-217200)

<a id="sym-217349"></a>

## FBackChannelOSCConnection::GetProtocolName

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 32 · prototype

```
UE_API FString FBackChannelOSCConnection::GetProtocolName() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217201)

<a id="sym-217350"></a>

## FBackChannelOSCConnection::CreatePacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 34 · prototype

```
UE_API TBackChannelSharedPtr<IBackChannelPacket> FBackChannelOSCConnection::CreatePacket()
```

[Разбор связанной реализации](symbols-0218.md#sym-217202)

<a id="sym-217351"></a>

## FBackChannelOSCConnection::SendPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 36 · prototype

```
UE_API int FBackChannelOSCConnection::SendPacket(const TBackChannelSharedPtr<IBackChannelPacket> & Packet)
```

[Разбор связанной реализации](symbols-0218.md#sym-217203)

<a id="sym-217352"></a>

## FBackChannelOSCConnection::AddRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 39 · prototype

```
UE_API FDelegateHandle FBackChannelOSCConnection::AddRouteDelegate(FStringView Path,FBackChannelRouteDelegate::FDelegate Delegate)
```

[Разбор связанной реализации](symbols-0218.md#sym-217204)

Комментарий исходника

```
Bind a delegate to a message address
```

<a id="sym-217353"></a>

## FBackChannelOSCConnection::RemoveRouteDelegate

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 42 · prototype

```
UE_API void FBackChannelOSCConnection::RemoveRouteDelegate(FStringView Path,FDelegateHandle & InHandle)
```

[Разбор связанной реализации](symbols-0218.md#sym-217205)

Комментарий исходника

```
Remove a delegate handle
```

<a id="sym-217354"></a>

## FBackChannelOSCConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 45 · prototype

```
UE_API void FBackChannelOSCConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217206)

Комментарий исходника

```
Sets the send and receive buffer sizes
```

<a id="sym-217355"></a>

## FBackChannelOSCConnection::StartReceiveThread

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 49 · prototype

```
UE_API bool FBackChannelOSCConnection::StartReceiveThread()
```

[Разбор связанной реализации](symbols-0218.md#sym-217210)

<a id="sym-217356"></a>

## FBackChannelOSCConnection::Stop

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 52 · prototype

```
UE_API void FBackChannelOSCConnection::Stop()
```

[Разбор связанной реализации](symbols-0218.md#sym-217213)

Комментарий исходника

```
Begin public FRunnable overrides
```

<a id="sym-217357"></a>

## FBackChannelOSCConnection::IsConnected

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 56 · prototype

```
UE_API bool FBackChannelOSCConnection::IsConnected() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217214)

Комментарий исходника

```
Returns our connection state as determined by the underlying BackChannel connection
```

<a id="sym-217358"></a>

## FBackChannelOSCConnection::IsThreaded

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 59 · prototype

```
UE_API bool FBackChannelOSCConnection::IsThreaded() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217211)

Комментарий исходника

```
Returns true if running in the background
```

<a id="sym-217359"></a>

## FBackChannelOSCConnection::ReceiveAndDispatchMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 65 · prototype

```
UE_API void FBackChannelOSCConnection::ReceiveAndDispatchMessages(const float MaxTime=0)
```

[Разбор связанной реализации](symbols-0218.md#sym-217207)

Комментарий исходника

```
Checks for and dispatches any incoming messages. MaxTime is how long to wait if no data is ready to be read.
This function is thread-safe and be called from a backfround thread manually or by calling StartReceiveThread()
```

<a id="sym-217360"></a>

## FBackChannelOSCConnection::SendPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 68 · prototype

```
UE_API bool FBackChannelOSCConnection::SendPacket(FBackChannelOSCPacket & Packet)
```

[Разбор связанной реализации](symbols-0218.md#sym-217215)

Комментарий исходника

```
Send the provided OSC packet
```

<a id="sym-217361"></a>

## FBackChannelOSCConnection::SetMessageOptions

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 71 · prototype

```
UE_API void FBackChannelOSCConnection::SetMessageOptions(const TCHAR * Path,int32 MaxQueuedMessages)
```

[Разбор связанной реализации](symbols-0218.md#sym-217218)

Комментарий исходника

```
Set options for the specified message path
```

<a id="sym-217362"></a>

## FBackChannelOSCConnection::GetDescription

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 73 · prototype

```
UE_API FString FBackChannelOSCConnection::GetDescription()
```

[Разбор связанной реализации](symbols-0218.md#sym-217217)

<a id="sym-217363"></a>

## FBackChannelOSCConnection::Run

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 77 · prototype

```
UE_API uint32 FBackChannelOSCConnection::Run()
```

[Разбор связанной реализации](symbols-0218.md#sym-217212)

Комментарий исходника

```
Begin protected FRunnable overrides
```

<a id="sym-217364"></a>

## FBackChannelOSCConnection::SendPacketData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 80 · prototype

```
UE_API bool FBackChannelOSCConnection::SendPacketData(const void * Data,const int32 DataLen)
```

[Разбор связанной реализации](symbols-0218.md#sym-217216)

<a id="sym-217365"></a>

## FBackChannelOSCConnection::GetMessageLimitForPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 82 · prototype

```
UE_API int32 FBackChannelOSCConnection::GetMessageLimitForPath(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0218.md#sym-217220)

<a id="sym-217366"></a>

## FBackChannelOSCConnection::GetMessageCountForPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 84 · prototype

```
UE_API int32 FBackChannelOSCConnection::GetMessageCountForPath(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-0218.md#sym-217219)

<a id="sym-217367"></a>

## FBackChannelOSCConnection::RemoveMessagesWithPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 86 · prototype

```
UE_API void FBackChannelOSCConnection::RemoveMessagesWithPath(const TCHAR * Path,const int32 Num=0)
```

[Разбор связанной реализации](symbols-0218.md#sym-217221)

<a id="sym-217368"></a>

## FBackChannelOSCConnection::ReceiveMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 88 · prototype

```
UE_API void FBackChannelOSCConnection::ReceiveMessages(const float MaxTime=0)
```

[Разбор связанной реализации](symbols-0218.md#sym-217208)

<a id="sym-217369"></a>

## FBackChannelOSCConnection::DispatchMessages

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCConnection.h, строка 91 · prototype

```
UE_API void FBackChannelOSCConnection::DispatchMessages()
```

[Разбор связанной реализации](symbols-0218.md#sym-217209)

Комментарий исходника

```
Dispatch all queued messages
```

<a id="sym-217370"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 25 · prototype

```
UE_API FBackChannelOSCMessage::FBackChannelOSCMessage(OSCPacketMode InMode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217222)

<a id="sym-217371"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 27 · prototype

```
UE_API FBackChannelOSCMessage::FBackChannelOSCMessage(const TCHAR * Address)
```

[Разбор связанной реализации](symbols-0218.md#sym-217223)

<a id="sym-217372"></a>

## FBackChannelOSCMessage::~FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 29 · prototype

```
UE_API FBackChannelOSCMessage::~FBackChannelOSCMessage()
```

[Разбор связанной реализации](symbols-0218.md#sym-217224)

<a id="sym-217373"></a>

## FBackChannelOSCMessage::FBackChannelOSCMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 32 · prototype

```
UE_API FBackChannelOSCMessage::FBackChannelOSCMessage(FBackChannelOSCMessage && RHS)
```

[Разбор связанной реализации](symbols-0218.md#sym-217225)

Комментарий исходника

```
Move constructor
```

<a id="sym-217374"></a>

## FBackChannelOSCMessage::operator =

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 35 · prototype

```
UE_API FBackChannelOSCMessage & FBackChannelOSCMessage::operator =(FBackChannelOSCMessage && RHS)
```

[Разбор связанной реализации](symbols-0218.md#sym-217226)

Комментарий исходника

```
Move operator
```

<a id="sym-217375"></a>

## FBackChannelOSCMessage::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 38 · function

```
OSCPacketType FBackChannelOSCMessage::GetType() const
```

AST · строки 38–38

```
38 Возвращает OSCPacketType::Message
```

<a id="sym-217376"></a>

## FBackChannelOSCMessage::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 41 · prototype

```
UE_API int32 FBackChannelOSCMessage::GetSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217239)

Комментарий исходника

```
Return our size (plus any necessary padding)
```

<a id="sym-217377"></a>

## FBackChannelOSCMessage::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 44 · prototype

```
UE_API TArray<uint8> FBackChannelOSCMessage::WriteToBuffer() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217240)

Комментарий исходника

```
Returns a buffer with the contents of this message. Data is padded per OSC requirements
```

<a id="sym-217378"></a>

## FBackChannelOSCMessage::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 47 · prototype

```
UE_API void FBackChannelOSCMessage::WriteToBuffer(TArray<uint8> & Buffer) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217241)

Комментарий исходника

```
Writes this message into the provided buffer at an offset of Buffer.Num()
```

<a id="sym-217379"></a>

## FBackChannelOSCMessage::IsWriting

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 50 · function

```
bool FBackChannelOSCMessage::IsWriting() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда OSCPacketMode::Write.

AST · строки 50–50

```
50 Возвращает Mode == OSCPacketMode::Write
```

<a id="sym-217380"></a>

## FBackChannelOSCMessage::IsReading

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 53 · function

```
bool FBackChannelOSCMessage::IsReading() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда OSCPacketMode::Read.

AST · строки 53–53

```
53 Возвращает Mode == OSCPacketMode::Read
```

<a id="sym-217381"></a>

## FBackChannelOSCMessage::GetPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 56 · function

```
FString FBackChannelOSCMessage::GetPath() const
```

AST · строки 56–59

```
58 Возвращает Address
```

<a id="sym-217382"></a>

## FBackChannelOSCMessage::GetTags

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 62 · function

```
const FString & FBackChannelOSCMessage::GetTags() const
```

Границы Ctags · строки 62–65

```
64 Возвращает TagString
```

<a id="sym-217383"></a>

## FBackChannelOSCMessage::GetArgumentCount

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 68 · function

```
int32 FBackChannelOSCMessage::GetArgumentCount() const
```

Возвращает результат TagString.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TagString.Len()
```

<a id="sym-217384"></a>

## FBackChannelOSCMessage::GetNextArgumentType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 74 · function

```
TCHAR FBackChannelOSCMessage::GetNextArgumentType() const
```

Возвращает результат индексирования TagString значением TagIndex. Проверка допустимости индекса внутри оператора [] зависит от типа TagString.

AST · строки 74–77

```
76 Возвращает TagString[TagIndex]
```

<a id="sym-217385"></a>

## FBackChannelOSCMessage::GetArgumentSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 80 · function

```
const int32 FBackChannelOSCMessage::GetArgumentSize() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Buffer.Num()
```

<a id="sym-217386"></a>

## FBackChannelOSCMessage::SetPath

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 86 · prototype

```
UE_API int FBackChannelOSCMessage::SetPath(const TCHAR * Address)
```

[Разбор связанной реализации](symbols-0218.md#sym-217227)

Комментарий исходника

```
Set our destination address
```

<a id="sym-217387"></a>

## FBackChannelOSCMessage::ResetRead

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 89 · prototype

```
UE_API void FBackChannelOSCMessage::ResetRead()
```

[Разбор связанной реализации](symbols-0218.md#sym-217228)

Комментарий исходника

```
Reset us for reading. The next argument read will be our first argument
```

<a id="sym-217388"></a>

## FBackChannelOSCMessage::GetProtocolID

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 91 · function

```
FBackChannelPacketType FBackChannelOSCMessage::GetProtocolID() const
```

Возвращает результат FBackChannelPacketType с аргументами 'B','O','S','C'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает FBackChannelPacketType('B','O','S','C')
```

<a id="sym-217389"></a>

## FBackChannelOSCMessage::GetProtocolName

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 93 · function

```
FString FBackChannelOSCMessage::GetProtocolName() const
```

Возвращает результат TEXT с аргументами "BackChannelOSC". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает TEXT("BackChannelOSC")
```

<a id="sym-217390"></a>

## FBackChannelOSCMessage::IsWritable

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 95 · function

```
bool FBackChannelOSCMessage::IsWritable() const
```

Возвращает результат IsWriting без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает IsWriting()
```

<a id="sym-217391"></a>

## FBackChannelOSCMessage::IsReadable

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 97 · function

```
bool FBackChannelOSCMessage::IsReadable() const
```

Возвращает результат IsReading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает IsReading()
```

<a id="sym-217392"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 102 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const int32 Value)
```

AST · строки 102–108

```
104 Вызывает check(IsWriting())
105 Объявляет — int32 SwappedValue = !IsLegacyConnection() ? ByteSwap(Value) : Value;
106 Вызывает WriteTagAndData(TEXT('i'), &SwappedValue, sizeof(SwappedValue))
107 Возвращает 0
```

<a id="sym-217393"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 111 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const float Value)
```

AST · строки 111–116

```
113 Вызывает check(IsWriting())
114 Объявляет — float SwappedValue = !IsLegacyConnection() ? ByteSwap(Value) : Value;
115 Возвращает WriteTagAndData(TEXT('f'), &SwappedValue, sizeof(SwappedValue))
```

<a id="sym-217394"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 119 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const bool Value)
```

AST · строки 119–131

```
121 Если (Value == true)
123   Вызывает WriteTag(TEXT('T'))
125 Иначе
127   Вызывает WriteTag(TEXT('F'))
130 Возвращает 0
```

<a id="sym-217395"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 134 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const TCHAR * Value)
```

AST · строки 134–137

```
136 Возвращает WriteTagAndData(TEXT('s'), TCHAR_TO_ANSI(Value), FCString::Strlen(Value) + 1)
```

<a id="sym-217396"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 140 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const FString & Value)
```

Возвращает результат Write с аргументами InName, *Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Write(InName, *Value)
```

<a id="sym-217397"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 146 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const void * InBlob,int32 BlobSize)
```

AST · строки 146–161

```
148 Вызывает check(IsWriting())
149 Если (IsLegacyConnection())
152   Возвращает WriteTagAndData(TEXT('b'), InBlob, BlobSize)
154 Иначе
157   Вызывает WriteTag(TEXT('b'))
158   Вызывает WriteData(&BlobSize, sizeof(int32))
159   Возвращает WriteData(InBlob, BlobSize)
```

<a id="sym-217398"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 167 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const TArrayView<const uint8> InValues)
```

AST · строки 167–170

```
169 Возвращает Write<uint8>(InName, InValues)
```

<a id="sym-217399"></a>

## FBackChannelOSCMessage::Write

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 174 · function

```
int FBackChannelOSCMessage::Write(const TCHAR * InName,const TArrayView<const T> InValues)
```

AST · строки 174–188

```
176 Если (IsLegacyConnection())
180   Вызывает Write(TEXT("Size"), InValues.Num())
181   Объявляет — int32 BlobSize = InValues.Num() * sizeof(T);
182   Возвращает WriteTagAndData(TEXT('b'), InValues.GetData(), BlobSize)
184 Иначе
186   Возвращает Write(InName, InValues.GetData(), InValues.Num())
```

<a id="sym-217400"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 191 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,int32 & Value)
```

AST · строки 191–202

```
193 Вызывает check(IsReading())
194 Объявляет — int Err = ReadTagAndData(TEXT('i'), &Value, sizeof(Value));
196 Если (!Err && !IsLegacyConnection())
198   Записывает в Value значение ByteSwap(Value)
201 Возвращает Err
```

<a id="sym-217401"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 205 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,float & OutValue)
```

AST · строки 205–216

```
207 Вызывает check(IsReading())
208 Объявляет — int Err = ReadTagAndData(TEXT('f'), &OutValue, sizeof(OutValue));
210 Если (!Err && !IsLegacyConnection())
212   Записывает в OutValue значение ByteSwap(OutValue)
215 Возвращает Err
```

<a id="sym-217402"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 219 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,bool & Value)
```

AST · строки 219–239

```
222 Объявляет — TCHAR TrueTag = ReadTag(TEXT('T'), true);
224 Если (TrueTag != 0)
226   Записывает в Value значение true
227   Возвращает 0
230 Объявляет — TCHAR FalseTag = ReadTag(TEXT('F'), true);
232 Если (FalseTag != 0)
234   Записывает в Value значение false
235   Возвращает 0
238 Возвращает 1
```

<a id="sym-217403"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 242 · prototype

```
UE_API int FBackChannelOSCMessage::Read(const TCHAR * InName,FString & OutValue)
```

[Разбор связанной реализации](symbols-0218.md#sym-217229)

Комментарий исходника

```
Read a string from our arguments.
```

<a id="sym-217404"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 247 · prototype

```
UE_API int FBackChannelOSCMessage::Read(const TCHAR * InName,void * InBlob,int32 MaxBlobSize,int32 & OutBlobSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217237)

Комментарий исходника

```
Read a blob of data from our arguments
```

<a id="sym-217405"></a>

## FBackChannelOSCMessage::ResetReading

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 250 · function

```
void FBackChannelOSCMessage::ResetReading()
```

Передаёт управление ResetRead без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает ResetRead()
```

<a id="sym-217406"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 259 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,TArray<uint8> & DataArray)
```

AST · строки 259–262

```
261 Возвращает Read<uint8>(InName, DataArray)
```

<a id="sym-217407"></a>

## FBackChannelOSCMessage::Read

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 269 · function

```
int FBackChannelOSCMessage::Read(const TCHAR * InName,TArray<T> & DataArray)
```

AST · строки 269–300

```
271 Объявляет — int32 BlobSize = 0;
272 Объявляет — int32 NumNewElements = 0;
274 Если (IsLegacyConnection())
278   Вызывает Read(TEXT("Size"), NumNewElements)
279   Записывает в BlobSize значение NumNewElements * sizeof(T)
282   Объявляет — int NumCurrentElements = DataArray.Num();
283   Вызывает DataArray.AddUninitialized(NumNewElements)
286   Возвращает ReadTagAndData(TEXT('b'), DataArray.GetData() + NumCurrentElements, BlobSize)
288 Иначе
291   Вызывает Read(InName, nullptr, 0, BlobSize)
292   Записывает в NumNewElements значение BlobSize / sizeof(T)
295   Объявляет — int NumCurrentElements = DataArray.Num();
296   Вызывает DataArray.AddUninitialized(NumNewElements)
298   Возвращает Read(InName, DataArray.GetData() + NumCurrentElements, BlobSize, BlobSize)
```

<a id="sym-217408"></a>

## FBackChannelOSCMessage::Serialize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 305 · function

```
void FBackChannelOSCMessage::Serialize(const TCHAR * Name,T & Value)
```

AST · строки 305–315

```
307 Если (IsWriting())
309   Вызывает Write(Name, Value)
311 Иначе
313   Вызывает Read(Name, Value)
```

<a id="sym-217409"></a>

## FBackChannelOSCMessage::Serialize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 318 · function

```
void FBackChannelOSCMessage::Serialize(const TCHAR * Name,void * InBlob,int32 BlobSize)
```

AST · строки 318–329

```
320 Если (IsReading())
322   Объявляет — int32 OutSize(0);
323   Вызывает Read(Name, InBlob, BlobSize, OutSize)
325 Иначе
327   Вызывает Write(Name, InBlob, BlobSize)
```

<a id="sym-217410"></a>

## FBackChannelOSCMessage::RoundedArgumentSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 331 · function

```
int32 FBackChannelOSCMessage::RoundedArgumentSize(int32 ArgSize)
```

AST · строки 331–334

```
333 Возвращает ((ArgSize + 3) / 4) * 4
```

<a id="sym-217411"></a>

## FBackChannelOSCMessage::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 336 · prototype

```
UE_API TSharedPtr<FBackChannelOSCMessage> FBackChannelOSCMessage::CreateFromBuffer(const void * Data,int32 DataLength)
```

[Разбор связанной реализации](symbols-0218.md#sym-217242)

<a id="sym-217412"></a>

## FBackChannelOSCMessage::SetLegacyMode

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 338 · function

```
void FBackChannelOSCMessage::SetLegacyMode(const bool bEnable)
```

Выполняет присваивание bIsLegacyConnection из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 338–338

```
338 Записывает в bIsLegacyConnection значение bEnable
```

<a id="sym-217413"></a>

## FBackChannelOSCMessage::IsLegacyConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 339 · function

```
bool FBackChannelOSCMessage::IsLegacyConnection()
```

AST · строки 339–339

```
339 Возвращает bIsLegacyConnection
```

<a id="sym-217414"></a>

## FBackChannelOSCMessage::GetComponentSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 344 · prototype

```
UE_API void FBackChannelOSCMessage::GetComponentSizes(int32 & OutAddressSize,int32 & OutTagSize,int32 & OutBufferSize) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217238)

Комментарий исходника

```
Return our sizes for each item (plus any necessary padding)
```

<a id="sym-217415"></a>

## FBackChannelOSCMessage::Serialize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 346 · prototype

```
UE_API int FBackChannelOSCMessage::Serialize(const TCHAR Code,void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217230)

<a id="sym-217416"></a>

## FBackChannelOSCMessage::ReadTag

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 348 · prototype

```
UE_API TCHAR FBackChannelOSCMessage::ReadTag(const TCHAR ExpectedTag,bool SuppressWarning=false)
```

[Разбор связанной реализации](symbols-0218.md#sym-217234)

<a id="sym-217417"></a>

## FBackChannelOSCMessage::ReadData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 349 · prototype

```
UE_API int FBackChannelOSCMessage::ReadData(void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217236)

<a id="sym-217418"></a>

## FBackChannelOSCMessage::ReadTagAndData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 350 · prototype

```
UE_API int FBackChannelOSCMessage::ReadTagAndData(const TCHAR ExpectedTag,void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217235)

<a id="sym-217419"></a>

## FBackChannelOSCMessage::WriteTag

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 352 · prototype

```
UE_API int FBackChannelOSCMessage::WriteTag(const TCHAR Code)
```

[Разбор связанной реализации](symbols-0218.md#sym-217231)

<a id="sym-217420"></a>

## FBackChannelOSCMessage::WriteTagAndData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 353 · prototype

```
UE_API int FBackChannelOSCMessage::WriteTagAndData(const TCHAR Code,const void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217232)

<a id="sym-217421"></a>

## FBackChannelOSCMessage::WriteData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCMessage.h, строка 354 · prototype

```
UE_API int FBackChannelOSCMessage::WriteData(const void * InData,int32 InSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217233)

<a id="sym-217422"></a>

## FBackChannelOSCPacket::~FBackChannelOSCPacket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 29 · prototype

```
FBackChannelOSCPacket::~FBackChannelOSCPacket()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217423"></a>

## FBackChannelOSCPacket::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 32 · prototype

```
int32 FBackChannelOSCPacket::GetSize() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217424"></a>

## FBackChannelOSCPacket::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 35 · prototype

```
OSCPacketType FBackChannelOSCPacket::GetType() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217425"></a>

## FBackChannelOSCPacket::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 38 · prototype

```
TArray<uint8> FBackChannelOSCPacket::WriteToBuffer() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217426"></a>

## FBackChannelOSCPacket::WriteToBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 41 · prototype

```
void FBackChannelOSCPacket::WriteToBuffer(TArray<uint8> & Buffer) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217427"></a>

## FBackChannelOSCPacket::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 44 · prototype

```
UE_API OSCPacketType FBackChannelOSCPacket::GetType(const void * Data,int32 DataLength)
```

[Разбор связанной реализации](symbols-0218.md#sym-217243)

Комментарий исходника

```
Static helper to determine the type of packet (if any) at the specified address
```

<a id="sym-217428"></a>

## FBackChannelOSCPacket::CreateFromBuffer

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 47 · prototype

```
UE_API TSharedPtr<FBackChannelOSCPacket> FBackChannelOSCPacket::CreateFromBuffer(const void * Data,int32 DataLength)
```

[Разбор связанной реализации](symbols-0218.md#sym-217244)

Комментарий исходника

```
Helper to construct a packet (and in the case of a bundle, any sub-packets) from the specified buffer
```

<a id="sym-217429"></a>

## FBackChannelOSCNullPacket::GetSize

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 53 · function

```
int32 FBackChannelOSCNullPacket::GetSize() const
```

AST · строки 53–53

```
53 Возвращает 0
```

<a id="sym-217430"></a>

## FBackChannelOSCNullPacket::GetType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Protocol/OSC/BackChannelOSCPacket.h, строка 55 · function

```
OSCPacketType FBackChannelOSCNullPacket::GetType() const
```

AST · строки 55–55

```
55 Возвращает OSCPacketType::Invalid
```

<a id="sym-217431"></a>

## IBackChannelSocketConnection::Connect

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 41 · prototype

```
bool IBackChannelSocketConnection::Connect(const TCHAR * InEndPoint)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217432"></a>

## IBackChannelSocketConnection::Listen

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 44 · prototype

```
bool IBackChannelSocketConnection::Listen(const int16 Port)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217433"></a>

## IBackChannelSocketConnection::Close

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 47 · prototype

```
void IBackChannelSocketConnection::Close()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217434"></a>

## IBackChannelSocketConnection::WaitForConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 50 · prototype

```
bool IBackChannelSocketConnection::WaitForConnection(double InTimeout,TFunction<bool (TSharedRef<IBackChannelSocketConnection>)> InDelegate)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217435"></a>

## IBackChannelSocketConnection::IsListening

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 53 · prototype

```
bool IBackChannelSocketConnection::IsListening() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217436"></a>

## IBackChannelSocketConnection::IsConnected

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 56 · prototype

```
bool IBackChannelSocketConnection::IsConnected() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217437"></a>

## IBackChannelSocketConnection::SendData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 59 · prototype

```
int32 IBackChannelSocketConnection::SendData(const void * InData,const int32 InSize)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217438"></a>

## IBackChannelSocketConnection::ReceiveData

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 62 · prototype

```
int32 IBackChannelSocketConnection::ReceiveData(void * OutBuffer,const int32 BufferSize)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217439"></a>

## IBackChannelSocketConnection::GetDescription

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 65 · prototype

```
FString IBackChannelSocketConnection::GetDescription() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217440"></a>

## IBackChannelSocketConnection::GetSocket

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 68 · prototype

```
FSocket * IBackChannelSocketConnection::GetSocket()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217441"></a>

## IBackChannelSocketConnection::GetPacketsReceived

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 71 · prototype

```
uint32 IBackChannelSocketConnection::GetPacketsReceived() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217442"></a>

## IBackChannelSocketConnection::SetBufferSizes

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 74 · prototype

```
void IBackChannelSocketConnection::SetBufferSizes(int32 DesiredSendSize,int32 DesiredReceiveSize)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217443"></a>

## IBackChannelSocketConnection::GetConnectionStats

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 77 · prototype

```
const FConnectionStats & IBackChannelSocketConnection::GetConnectionStats() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217444"></a>

## IBackChannelSocketConnection::IBackChannelSocketConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 81 · function

```
IBackChannelSocketConnection::IBackChannelSocketConnection()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-217445"></a>

## IBackChannelSocketConnection::~IBackChannelSocketConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelSocketConnection.h, строка 82 · prototype

```
IBackChannelSocketConnection::~IBackChannelSocketConnection()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217446"></a>

## IBackChannelTransport::IsAvailable

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelTransport.h, строка 18 · function

```
bool IBackChannelTransport::IsAvailable(void)
```

AST · строки 18–21

```
20 Возвращает Get() != nullptr
```

<a id="sym-217447"></a>

## IBackChannelTransport::Get

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelTransport.h, строка 23 · function

```
IBackChannelTransport * IBackChannelTransport::Get(void)
```

AST · строки 23–26

```
25 Возвращает FModuleManager::LoadModulePtr<IBackChannelTransport>("BackChannel")
```

<a id="sym-217448"></a>

## IBackChannelTransport::CreateConnection

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelTransport.h, строка 28 · prototype

```
TSharedPtr<IBackChannelSocketConnection> IBackChannelTransport::CreateConnection(const int32 Type)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217449"></a>

## IBackChannelTransport::IBackChannelTransport

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelTransport.h, строка 36 · function

```
IBackChannelTransport::IBackChannelTransport()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-217450"></a>

## IBackChannelTransport::~IBackChannelTransport

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Transport/IBackChannelTransport.h, строка 37 · prototype

```
IBackChannelTransport::~IBackChannelTransport()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217451"></a>

## FBackChannelPacketType::FBackChannelPacketType

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Types.h, строка 12 · function

```
FBackChannelPacketType::FBackChannelPacketType(char A,char B,char C,char D)
```

AST · строки 12–16

```
13 Инициализирует — : ID{ A,B,C,D }
15 Вызывает FMemory::Memzero(ID)
```

<a id="sym-217452"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 15 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FBackChannelListenerDelegate,TSharedRef<IBackChannelSocketConnection>)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FBackChannelListenerDelegate,TSharedRef<IBackChannelSocketConnection>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-217453"></a>

## FBackChannelThreadedListener::FBackChannelThreadedListener

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 24 · prototype

```
UE_API FBackChannelThreadedListener::FBackChannelThreadedListener()
```

[Разбор связанной реализации](symbols-0218.md#sym-217296)

<a id="sym-217454"></a>

## FBackChannelThreadedListener::~FBackChannelThreadedListener

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 25 · prototype

```
UE_API FBackChannelThreadedListener::~FBackChannelThreadedListener()
```

[Разбор связанной реализации](symbols-0218.md#sym-217297)

<a id="sym-217455"></a>

## FBackChannelThreadedListener::Start

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 27 · prototype

```
UE_API void FBackChannelThreadedListener::Start(TSharedRef<IBackChannelSocketConnection> InConnection,FBackChannelListenerDelegate InDelegate)
```

[Разбор связанной реализации](symbols-0218.md#sym-217299)

<a id="sym-217456"></a>

## FBackChannelThreadedListener::Stop

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 29 · prototype

```
UE_API void FBackChannelThreadedListener::Stop()
```

[Разбор связанной реализации](symbols-0218.md#sym-217302)

<a id="sym-217457"></a>

## FBackChannelThreadedListener::IsRunning

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 31 · prototype

```
UE_API bool FBackChannelThreadedListener::IsRunning() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217298)

<a id="sym-217458"></a>

## FBackChannelThreadedListener::Run

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/BackChannelThreadedConnection.h, строка 35 · prototype

```
UE_API uint32 FBackChannelThreadedListener::Run()
```

[Разбор связанной реализации](symbols-0218.md#sym-217300)

<a id="sym-217459"></a>

## FBackChannelDispatchMap::FBackChannelDispatchMap

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/DispatchMap.h, строка 16 · prototype

```
UE_API FBackChannelDispatchMap::FBackChannelDispatchMap()
```

[Разбор связанной реализации](symbols-0218.md#sym-217303)

<a id="sym-217460"></a>

## FBackChannelDispatchMap::~FBackChannelDispatchMap

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/DispatchMap.h, строка 18 · prototype

```
FBackChannelDispatchMap::~FBackChannelDispatchMap()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217461"></a>

## FBackChannelDispatchMap::AddRoute

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/DispatchMap.h, строка 20 · prototype

```
UE_API FDelegateHandle FBackChannelDispatchMap::AddRoute(FStringView Path,FBackChannelRouteDelegate::FDelegate Delegate)
```

[Разбор связанной реализации](symbols-0218.md#sym-217304)

<a id="sym-217462"></a>

## FBackChannelDispatchMap::RemoveRoute

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/DispatchMap.h, строка 22 · prototype

```
UE_API void FBackChannelDispatchMap::RemoveRoute(FStringView Path,FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0218.md#sym-217305)

<a id="sym-217463"></a>

## FBackChannelDispatchMap::DispatchMessage

Plugins/Experimental/BackChannel/Source/BackChannel/Public/BackChannel/Utils/DispatchMap.h, строка 24 · prototype

```
UE_API bool FBackChannelDispatchMap::DispatchMessage(IBackChannelPacket & Message)
```

[Разбор связанной реализации](symbols-0218.md#sym-217306)

<a id="sym-217464"></a>

## FBlueprintSnapNodeWidgetFactory::CreateNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/BlueprintSnapNodes.cpp, строка 13 · function

```
TSharedPtr<SGraphNode> FBlueprintSnapNodeWidgetFactory::CreateNode(class UEdGraphNode * InNode) const
```

AST · строки 13–20

```
15 Если (UK2Node_SnapContainer* SnapContainer = Cast<UK2Node_SnapContainer>(InNode))
17   Возвращает SNew(SGraphNodeSnapContainer, SnapContainer)
19 Возвращает nullptr
```

<a id="sym-217465"></a>

## FBlueprintSnapNodesModule::StartupModule

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/BlueprintSnapNodes.cpp, строка 27 · function

```
void FBlueprintSnapNodesModule::StartupModule()
```

AST · строки 27–34

```
32 Записывает в NodeWidgetFactory значение MakeShareable(new FBlueprintSnapNodeWidgetFactory())
33 Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(NodeWidgetFactory)
```

<a id="sym-217466"></a>

## FBlueprintSnapNodesModule::ShutdownModule

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/BlueprintSnapNodes.cpp, строка 36 · function

```
void FBlueprintSnapNodesModule::ShutdownModule()
```

AST · строки 36–43

```
38 Если (UObjectInitialized())
40   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(NodeWidgetFactory)
42 Вызывает NodeWidgetFactory.Reset()
```

<a id="sym-217467"></a>

## SpawnNewNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 15 · function

```
NodeClass * SpawnNewNode(UEdGraph * ParentGraph,const FVector2D Location)
```

AST · строки 15–34

```
17 Объявляет — NodeClass* NewNode = NewObject<NodeClass>(ParentGraph, NodeClass::StaticClass());
18 Вызывает check(NewNode != nullptr)
19 Вызывает NewNode->CreateNewGuid()
22 Записывает в NewNode->NodePosX значение Location.X
23 Записывает в NewNode->NodePosY значение Location.Y
25 Вызывает NewNode->SetFlags(RF_Transactional)
26 Вызывает NewNode->AllocateDefaultPins()
27 Вызывает NewNode->PostPlacedNewNode()
29 Вызывает ParentGraph->Modify()
31 Вызывает ParentGraph->AddNode(NewNode, /*bFromUI =*/true, /*bSelectNewNode =*/false)
33 Возвращает NewNode
```

<a id="sym-217468"></a>

## DeleteGeneratedNodesInGraph

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 47 · function

```
void DeleteGeneratedNodesInGraph(UEdGraph * Graph)
```

AST · строки 47–62

```
49 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(Graph);
50 Цикл — for (int32 NodeIndex = 0; NodeIndex < Graph->Nodes.Num(); )
52   Объявляет — UEdGraphNode* Node = Graph->Nodes[NodeIndex];
53   Если (ExactCast<UK2Node_Tunnel>(Node) != NULL)
55     Операция — ++NodeIndex
57   Иначе
59     Вызывает FBlueprintEditorUtils::RemoveNode(Blueprint, Node, true)
```

<a id="sym-217469"></a>

## SetNodeError

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 72 · function

```
void SetNodeError(UEdGraphNode * Node,FText const & ErrorText)
```

AST · строки 72–91

```
74 Если (ErrorText.IsEmpty())
76   Вызывает Node->ErrorMsg.Empty()
77   Записывает в Node->ErrorType значение EMessageSeverity::Info
78   Записывает в Node->bHasCompilerMessage значение false
80 Иначе
80   Если (Node->bHasCompilerMessage)
82     Обновляет Node->ErrorMsg операцией += с TEXT("\n") + ErrorText.ToString()
83     Записывает в Node->ErrorType значение EMessageSeverity::Error
85   Иначе
87     Записывает в Node->ErrorMsg значение ErrorText.ToString()
88     Записывает в Node->ErrorType значение EMessageSeverity::Error
89     Записывает в Node->bHasCompilerMessage значение true
```

<a id="sym-217470"></a>

## UK2Node_SnapContainer::UK2Node_SnapContainer

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 201 · function

```
UK2Node_SnapContainer::UK2Node_SnapContainer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 201–204

```
202 Инициализирует — : Super(ObjectInitializer)
203 Пустое тело функции.
```

<a id="sym-217471"></a>

## UK2Node_SnapContainer::PostEditChangeProperty

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 206 · function

```
void UK2Node_SnapContainer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-217472"></a>

## UK2Node_SnapContainer::GetMenuActions

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 211 · function

```
void UK2Node_SnapContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 211–221

```
213 Объявляет — UClass* ActionKey = GetClass();
214 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
216   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
217   Вызывает check(NodeSpawner != nullptr)
219   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-217473"></a>

## UK2Node_SnapContainer::MakeNameValidator

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 223 · function

```
TSharedPtr<class INameValidatorInterface> UK2Node_SnapContainer::MakeNameValidator() const
```

AST · строки 223–228

```
227 Возвращает MakeShareable(new FDummyNameValidator(EValidatorResult::Ok))
```

<a id="sym-217474"></a>

## UK2Node_SnapContainer::GetNodeTitle

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 230 · function

```
FText UK2Node_SnapContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 230–238

```
232 Если (TitleType == ENodeTitleType::MenuTitle)
234   Возвращает LOCTEXT("AddSnapContainer", "Add Snap Container...")
237 Возвращает LOCTEXT("PlacedSnapContainerNodeTitle", "Snap Container")
```

<a id="sym-217475"></a>

## UK2Node_SnapContainer::ReconstructNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 240 · function

```
void UK2Node_SnapContainer::ReconstructNode()
```

AST · строки 240–266

```
242 Если (!HasAnyFlags(RF_NeedLoad))
244   Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
246   Если (UK2Node_ExecutionSequence* Sequence = Cast<UK2Node_ExecutionSequence>(RootNode))
250     Объявляет — UEdGraphPin* LastExecPin = nullptr;
251     Перебор — for (UEdGraphPin* Pin : Sequence->Pins)
253       Если (K2Schema->IsExecPin(*Pin) && (Pin->Direction == EGPD_Output))
255         Записывает в LastExecPin значение Pin
259     Если ((LastExecPin == nullptr) || (LastExecPin->LinkedTo.Num() > 0))
261       Вызывает Sequence->AddInputPin()
265 Вызывает Super::ReconstructNode()
```

<a id="sym-217476"></a>

## UK2Node_SnapContainer::AllocateDefaultPins

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 268 · function

```
void UK2Node_SnapContainer::AllocateDefaultPins()
```

Передаёт управление Super::AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 268–280

```
270 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-217477"></a>

## UK2Node_SnapContainer::PostPlacedNewNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 282 · function

```
void UK2Node_SnapContainer::PostPlacedNewNode()
```

AST · строки 282–310

```
284 Вызывает Super::PostPlacedNewNode()
286 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
289 Объявляет — UK2Node_ExecutionSequence* TopLevelSequence = SpawnNewNode<UK2Node_ExecutionSequence>(BoundGraph, FVector2D::ZeroVector);
290 Записывает в RootNode значение TopLevelSequence
293 Объявляет — UK2Node_Tunnel* EntryNode = GetEntryNode();
294 Объявляет — FEdGraphPinType ExecPinType;
295 Записывает в ExecPinType.PinCategory значение UEdGraphSchema_K2::PC_Exec
296 Объявляет — UEdGraphPin* TunnelExecIn = EntryNode->CreateUserDefinedPin(UEdGraphSchema_K2::PN_Execute, ExecPinType, EGPD_Input, /*bUseUniqueName=*/ false);
299 Записывает в EntryNode->NodePosX значение -200
300 Объявляет — UEdGraphPin* SequenceExec = TopLevelSequence->FindPinChecked(UEdGraphSchema_K2::PN_Execute);
301 Вызывает K2Schema->TryCreateConnection(TunnelExecIn, SequenceExec)
304 Объявляет — UK2Node_Tunnel* ExitNode = GetExitNode();
305 Записывает в ExitNode->NodePosX значение 1024
```

<a id="sym-217478"></a>

## UK2Node_SnapContainer::GetKeywords

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 312 · function

```
FText UK2Node_SnapContainer::GetKeywords() const
```

Возвращает результат LOCTEXT с аргументами "SnapContainerKeywords", "Block Node". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает LOCTEXT("SnapContainerKeywords", "Block Node")
```

<a id="sym-217479"></a>

## UK2Node_SnapContainer::FindDiffs

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.cpp, строка 317 · function

```
void UK2Node_SnapContainer::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

AST · строки 317–343

```
319 Объявляет — UK2Node_SnapContainer* MathExpression1 = this;
320 Объявляет — UK2Node_SnapContainer* MathExpression2 = Cast<UK2Node_SnapContainer>(OtherNode);
323 Объявляет — FText Expression1 = MathExpression1->GetNodeTitle(ENodeTitleType::EditableTitle);
324 Объявляет — FText Expression2 = MathExpression2->GetNodeTitle(ENodeTitleType::EditableTitle);
325 Если (Expression1.CompareTo(Expression2) != 0)
327   Объявляет — FDiffSingleResult Diff;
328   Записывает в Diff.Node1 значение MathExpression2
329   Записывает в Diff.Node2 значение MathExpression1
331   Записывает в Diff.Diff значение EDiffType::NODE_PROPERTY
332   Объявляет — FText NodeName = GetNodeTitle(ENodeTitleType::ListView);
334   Объявляет — FFormatNamedArguments Args;
335   Вызывает Args.Add(TEXT("Expression1"), Expression1)
336   Вызывает Args.Add(TEXT("Expression2"), Expression2)
338   Записывает в Diff.ToolTip значение FText::Format(LOCTEXT("DIF_MathExpressionToolTip", "Math Expression '{Expression1}' changed to '{Expression2}'"), Args)
339   Записывает в Diff.Category значение EDiffType::MODIFICATION
340   Записывает в Diff.DisplayString значение FText::Format(LOCTEXT("DIF_MathExpression", "Math Expression '{Expression1}' changed to '{Expression2}'"), Args)
341   Вызывает Results.Add(Diff)
```

<a id="sym-217480"></a>

## UK2Node_SnapContainer::UK2Node_SnapContainer

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 22 · prototype

```
UK2Node_SnapContainer::UK2Node_SnapContainer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0218.md#sym-217470)

<a id="sym-217481"></a>

## UK2Node_SnapContainer::PostEditChangeProperty

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 25 · prototype

```
void UK2Node_SnapContainer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217471)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-217482"></a>

## UK2Node_SnapContainer::MakeNameValidator

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 29 · prototype

```
TSharedPtr<class INameValidatorInterface> UK2Node_SnapContainer::MakeNameValidator() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217473)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-217483"></a>

## UK2Node_SnapContainer::GetNodeTitle

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 30 · prototype

```
FText UK2Node_SnapContainer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217474)

<a id="sym-217484"></a>

## UK2Node_SnapContainer::ReconstructNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 31 · prototype

```
void UK2Node_SnapContainer::ReconstructNode()
```

[Разбор связанной реализации](symbols-0218.md#sym-217475)

<a id="sym-217485"></a>

## UK2Node_SnapContainer::FindDiffs

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 32 · prototype

```
void UK2Node_SnapContainer::FindDiffs(class UEdGraphNode * OtherNode,struct FDiffResults & Results)
```

[Разбор связанной реализации](symbols-0218.md#sym-217479)

<a id="sym-217486"></a>

## UK2Node_SnapContainer::ShouldMergeChildGraphs

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 33 · function

```
bool UK2Node_SnapContainer::ShouldMergeChildGraphs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-217487"></a>

## UK2Node_SnapContainer::AllocateDefaultPins

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 34 · prototype

```
void UK2Node_SnapContainer::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0218.md#sym-217476)

<a id="sym-217488"></a>

## UK2Node_SnapContainer::PostPlacedNewNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 35 · prototype

```
void UK2Node_SnapContainer::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0218.md#sym-217477)

<a id="sym-217489"></a>

## UK2Node_SnapContainer::GetKeywords

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 36 · prototype

```
FText UK2Node_SnapContainer::GetKeywords() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217478)

<a id="sym-217490"></a>

## UK2Node_SnapContainer::GetMenuActions

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 40 · prototype

```
void UK2Node_SnapContainer::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217472)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-217491"></a>

## UK2Node_SnapContainer::IsNodePure

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 41 · function

```
bool UK2Node_SnapContainer::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-217492"></a>

## UK2Node_SnapContainer::CanCreateUserDefinedPin

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/K2Node_SnapContainer.h, строка 45 · function

```
bool UK2Node_SnapContainer::CanCreateUserDefinedPin(const FEdGraphPinType & InPinType,EEdGraphPinDirection InDesiredDirection,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-217493"></a>

## SGraphNodeSnapContainer::Construct

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 28 · function

```
void SGraphNodeSnapContainer::Construct(const FArguments & InArgs,UK2Node_SnapContainer * InNode)
```

AST · строки 28–35

```
30 Записывает в GraphNode значение InNode
32 Вызывает SetCursor(EMouseCursor::CardinalCross)
34 Вызывает UpdateGraphNode()
```

<a id="sym-217494"></a>

## SGraphNodeSnapContainer::UpdateGraphNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 37 · function

```
void SGraphNodeSnapContainer::UpdateGraphNode()
```

AST · строки 37–171

```
39 Вызывает InputPins.Empty()
40 Вызывает OutputPins.Empty()
43 Вызывает RightNodeBox.Reset()
44 Вызывает LeftNodeBox.Reset()
46 Вызывает SetupErrorReporting()
47 Объявляет — TSharedPtr<SNodeTitle> NodeTitle = SNew(SNodeTitle, GraphNode);
50 Объявляет — UK2Node_SnapContainer* SnapContainer = CastChecked<UK2Node_SnapContainer>(GraphNode);
51 Объявляет — TSharedRef<SWidget> SnapRegionWidget = FGraphSnapContainerBuilder::CreateSnapContainerWidgets(SnapContainer->BoundGraph, SnapContainer->RootNode);
64 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "Graph.CollapsedNode.Body" ) ) .Padding(0) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("Graph.CollapsedNode.BodyColorSpill") ) .ColorAndOpacity( this, &SGraphNode::GetNodeTitleColor ) ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) // Graph.CollapsedNode.ColorSpill .Padding( FMargin(10,5,30,3) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style( FAppStyle::Get(), "Graph.Node.NodeTitleInlineEditableText" ) .Text( NodeTitle.Get(), &SNodeTitle::GetHeadTitle ) .OnVerifyTextChanged(this, &SGraphNodeSnapContainer::OnVerifyNameTextChanged) .OnTextCommitted(this, &SGraphNodeSnapContainer::OnNameTextCommited) .IsReadOnly( this, &SGraphNodeSnapContainer::IsNameReadOnly ) .IsSelected(this, &SGraphNodeSnapContainer::IsSelectedExclusively) ] +SVerticalBox::Slot() .AutoHeight() [ NodeTitle.ToSharedRef() ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(1.0f) [ ErrorReporting->AsWidget() ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ CreateNodeBody() ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SnapRegionWidget ] ] ] ]
147 Объявляет — TSharedPtr<SCommentBubble> CommentBubble;
148 Объявляет — const FSlateColor CommentColor = GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor;
150 Вызывает SAssignNew( CommentBubble, SCommentBubble ) .GraphNode( GraphNode ) .Text( this, &SGraphNode::GetNodeComment ) .OnTextCommitted( this, &SGraphNode::OnCommentTextCommitted ) .ColorAndOpacity( CommentColor ) .AllowPinning( true ) .EnableTitleBarBubble( true ) .EnableBubbleCtrls( true ) .GraphLOD( this, &SGraphNode::GetCurrentLOD ) .IsGraphNodeHovered( this, &SGraphNode::IsHovered )
161 Операция — GetOrAddSlot( ENodeZone::TopCenter ) .SlotOffset2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetOffset2f )) .SlotSize2f( TAttribute<FVector2f>( CommentBubble.Get(), &SCommentBubble::GetSize2f )) .AllowScaling( TAttribute<bool>( CommentBubble.Get(), &SCommentBubble::IsScalingAllowed )) .VAlign( VAlign_Top ) [ CommentBubble.ToSharedRef() ]
170 Вызывает CreatePinWidgets()
```

<a id="sym-217495"></a>

## SGraphNodeSnapContainer::GetInnerGraph

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 173 · function

```
UEdGraph * SGraphNodeSnapContainer::GetInnerGraph() const
```

AST · строки 173–177

```
175 Объявляет — UK2Node_Composite* CompositeNode = CastChecked<UK2Node_Composite>(GraphNode);
176 Возвращает CompositeNode->BoundGraph
```

<a id="sym-217496"></a>

## SGraphNodeSnapContainer::GetComplexTooltip

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 179 · function

```
TSharedPtr<SToolTip> SGraphNodeSnapContainer::GetComplexTooltip()
```

AST · строки 179–247

```
181 Если (UEdGraph* BoundGraph = GetInnerGraph())
183   Операция — struct LocalUtils { static bool IsInteractive() { const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys(); return ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() ); } }
192   Объявляет — TSharedPtr<SToolTip> FinalToolTip = NULL;
193   Объявляет — TSharedPtr<SVerticalBox> Container = NULL;
194   Операция — SAssignNew(FinalToolTip, SToolTip) .IsInteractive_Static(&LocalUtils::IsInteractive) [ SAssignNew(Container, SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(this, &SGraphNodeSnapContainer::GetTooltipTextForNode) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] +SVerticalBox::Slot() .AutoHeight() [ // Create preview for the tooltip, make sure to disable state overlays to prevent // PIE and read-only borders obscuring the graph SNew(SGraphPreviewer, BoundGraph) .CornerOverlayText(this, &SGraphNodeSnapContainer::GetPreviewCornerText) .ShowGraphStateOverlay(false) ] ]
218   Объявляет — TSharedRef<IDocumentationPage> DocPage = IDocumentation::Get()->GetPage(GraphNode->GetDocumentationLink(), NULL);
219   Если (DocPage->HasExcerpt(GraphNode->GetDocumentationExcerptName()))
221     Операция — Container->AddSlot() .AutoHeight() .Padding(FMargin( 0.0f, 5.0f )) [ IDocumentation::Get()->CreateToolTip(FText::FromString("Documentation"), NULL, GraphNode->GetDocumentationLink(), GraphNode->GetDocumentationExcerptName()) ]
229   Возвращает FinalToolTip
231 Иначе
233   Возвращает SNew(SToolTip) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew( STextBlock ) .Text(NSLOCTEXT("CompositeNode", "CompositeNodeInvalidGraphMessage", "ERROR: Invalid Graph")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 8)) .WrapTextAt(160.0f) ] ]
```

<a id="sym-217497"></a>

## SGraphNodeSnapContainer::GetComplexTooltip::LocalUtils::IsInteractive

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 185 · function

```
bool SGraphNodeSnapContainer::GetComplexTooltip::LocalUtils::IsInteractive()
```

AST · строки 185–189

```
187 Объявляет — const FModifierKeysState ModifierKeys = FSlateApplication::Get().GetModifierKeys();
188 Возвращает ( ModifierKeys.IsAltDown() && ModifierKeys.IsControlDown() )
```

<a id="sym-217498"></a>

## SGraphNodeSnapContainer::GetPreviewCornerText

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 249 · function

```
FText SGraphNodeSnapContainer::GetPreviewCornerText() const
```

Возвращает результат LOCTEXT с аргументами "SnapGraphCornerText", "Snap Magic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает LOCTEXT("SnapGraphCornerText", "Snap Magic")
```

<a id="sym-217499"></a>

## SGraphNodeSnapContainer::GetTooltipTextForNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 254 · function

```
FText SGraphNodeSnapContainer::GetTooltipTextForNode() const
```

Возвращает результат GraphNode->GetTooltipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает GraphNode->GetTooltipText()
```

<a id="sym-217500"></a>

## SGraphNodeSnapContainer::CreateNodeBody

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.cpp, строка 259 · function

```
TSharedRef<SWidget> SGraphNodeSnapContainer::CreateNodeBody()
```

AST · строки 259–293

```
261 Если ( GraphNode && GraphNode->Pins.Num() > 0 )
264   Возвращает SNew(SBorder) .BorderImage( FAppStyle::GetBrush("NoBorder") ) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding( FMargin(0,3) ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
287 Иначе
290   Возвращает SNew(SSpacer) .Size(FVector2D(100.f, 50.f))
```

<a id="sym-217501"></a>

## SGraphNodeSnapContainer::SLATE_BEGIN_ARGS

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 14 · function

```
SGraphNodeSnapContainer::SLATE_BEGIN_ARGS(SGraphNodeSnapContainer)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-217502"></a>

## SGraphNodeSnapContainer::Construct

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 18 · prototype

```
void SGraphNodeSnapContainer::Construct(const FArguments & InArgs,UK2Node_SnapContainer * InNode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217493)

<a id="sym-217503"></a>

## SGraphNodeSnapContainer::UpdateGraphNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 21 · prototype

```
void SGraphNodeSnapContainer::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0218.md#sym-217494)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-217504"></a>

## SGraphNodeSnapContainer::GetComplexTooltip

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 22 · prototype

```
TSharedPtr<SToolTip> SGraphNodeSnapContainer::GetComplexTooltip()
```

[Разбор связанной реализации](symbols-0218.md#sym-217496)

<a id="sym-217505"></a>

## SGraphNodeSnapContainer::GetInnerGraph

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 25 · prototype

```
UEdGraph * SGraphNodeSnapContainer::GetInnerGraph() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217495)

<a id="sym-217506"></a>

## SGraphNodeSnapContainer::GetPreviewCornerText

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 28 · prototype

```
FText SGraphNodeSnapContainer::GetPreviewCornerText() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217498)

<a id="sym-217507"></a>

## SGraphNodeSnapContainer::GetTooltipTextForNode

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 29 · prototype

```
FText SGraphNodeSnapContainer::GetTooltipTextForNode() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217499)

<a id="sym-217508"></a>

## SGraphNodeSnapContainer::CreateNodeBody

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphNodeSnapContainer.h, строка 31 · prototype

```
TSharedRef<SWidget> SGraphNodeSnapContainer::CreateNodeBody()
```

[Разбор связанной реализации](symbols-0218.md#sym-217500)

<a id="sym-217509"></a>

## GetTypeDescription

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 37 · function

```
FText GetTypeDescription(const FEdGraphPinType & PinType)
```

AST · строки 37–85

```
39 Объявляет — const FName PinSubCategory = PinType.PinSubCategory;
40 Объявляет — const UObject* PinSubCategoryObject = PinType.PinSubCategoryObject.Get();
42 Объявляет — FText BasicText;
43 Если ((PinSubCategory != UEdGraphSchema_K2::PSC_Bitmask) && (PinSubCategoryObject != nullptr))
45   Если (const UField* Field = Cast<const UField>(PinSubCategoryObject))
47     Записывает в BasicText значение Field->GetDisplayNameText()
49   Иначе
51     Записывает в BasicText значение FText::AsCultureInvariant(PinSubCategoryObject->GetName())
54 Иначе
56   Записывает в BasicText значение UEdGraphSchema_K2::GetCategoryText(PinType.PinCategory, true)
59 Выбор ветви — switch (PinType.ContainerType)
61   Ветка default
62     Выходит из ближайшего цикла или switch — break;
63   Ветка EPinContainerType::Array
64     Записывает в BasicText значение FText::Format(LOCTEXT("PinTypeIsArray", "TArray<{0}>"), BasicText)
65     Выходит из ближайшего цикла или switch — break;
66   Ветка EPinContainerType::Set
67     Записывает в BasicText значение FText::Format(LOCTEXT("PinTypeIsSet", "TSet<{0}>"), BasicText)
68     Выходит из ближайшего цикла или switch — break;
69   Ветка EPinContainerType::Map
70     Записывает в BasicText значение FText::Format(LOCTEXT("PinTypeIsMap", "TMap<{0}, TODO>"), BasicText)
71     Выходит из ближайшего цикла или switch — break;
74 Если (PinType.bIsConst)
76   Записывает в BasicText значение FText::Format(LOCTEXT("PinTypeIsConst", "const {0}"), BasicText)
79 Если (PinType.bIsReference)
81   Записывает в BasicText значение FText::Format(LOCTEXT("PinTypeIsReference", "{0}&"), BasicText)
84 Возвращает BasicText
```

<a id="sym-217510"></a>

## FGraphSnapContainerBuilder::CreateSnapContainerWidgets

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 91 · function

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::CreateSnapContainerWidgets(UEdGraph * ModelGraph,UEdGraphNode * RootNode)
```

AST · строки 91–99

```
93 Объявляет — FGraphSnapContainerBuilder Builder(ModelGraph);
95 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
96 Объявляет — UEdGraphPin* RootPin = Schema->FindExecutionPin(*RootNode, EGPD_Input);
98 Возвращает Builder.MakeNodeWidget(RootNode, RootPin)
```

<a id="sym-217511"></a>

## FGraphSnapContainerBuilder::FGraphSnapContainerBuilder

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 101 · function

```
FGraphSnapContainerBuilder::FGraphSnapContainerBuilder(UEdGraph * InGraph)
```

AST · строки 101–104

```
102 Инициализирует — : Graph(InGraph)
103 Пустое тело функции.
```

<a id="sym-217512"></a>

## FGraphSnapContainerBuilder::MakeNodeWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 106 · function

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakeNodeWidget(UEdGraphNode * Node,UEdGraphPin * FromPin)
```

AST · строки 106–289

```
109 Объявляет — bool bAlreadyInSet = false;
110 Вызывает VisitedNodes.Add(Node, &bAlreadyInSet)
111 Если (bAlreadyInSet)
113   Возвращает SNullWidget::NullWidget
118 Объявляет — const UEdGraphSchema* Schema = Node->GetSchema();
119 Объявляет — TArray<UEdGraphPin*> InputPins;
120 Объявляет — TArray<UEdGraphPin*> OutputPins;
121 Объявляет — int32 InputPinCount = 0;
122 Объявляет — int32 OutputPinCount = 0;
123 Цикл — for (auto PinIt = Node->Pins.CreateConstIterator(); PinIt; ++PinIt)
125   Объявляет — UEdGraphPin* Pin = *PinIt;
126   Если (!Pin->bHidden)
128     Если (Pin->Direction == EGPD_Input)
130       Вызывает InputPins.Add(Pin)
131       Операция — ++InputPinCount
133     Иначе
135       Вызывает OutputPins.Add(Pin)
136       Операция — ++OutputPinCount
142 Объявляет — UK2Node* K2Node = Cast<UK2Node>(Node);
143 Объявляет — const bool bIsPure = (K2Node != nullptr) && K2Node->IsNodePure();
145 Если (UK2Node_ExecutionSequence* Sequence = Cast<UK2Node_ExecutionSequence>(Node))
147   Объявляет — TSharedRef<SVerticalBox> VerticalPinBox = SNew(SVerticalBox);
149   Перебор — for (UEdGraphPin* OutputExecPin : OutputPins)
151     Операция — VerticalPinBox->AddSlot() .Padding(FMargin(12.0f, 0.0f, 12.0f, 4.0f)) .AutoHeight() [ SNew(SBox) .Padding(FMargin(8.0f, 3.0f)) [ MakePinWidget(OutputExecPin) ] ]
163   Возвращает VerticalPinBox
165 Иначе
165   Если ((OutputPinCount != 1) || !bIsPure)
168     Вызывает check(K2Node)
169     Возвращает MakeFunctionCallWidget(K2Node)
171     Ветка препроцессора — #if 0
174       Объявляет — FFormatNamedArguments Args;
175       Вызывает Args.Add(TEXT("NodeTitle"), Node->GetNodeTitle(ENodeTitleType::ListView))
176       Вызывает Args.Add(TEXT("PinName"), FromPin->GetDisplayName())
177       Объявляет — const FText EffectiveVariableName = FText::Format(LOCTEXT("NodeTitleWithPinNameImpure", "{NodeTitle}_{PinName} impure"), Args );
179       Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("KismetExpression.ReadAutogeneratedVariable.Body") ) .ColorAndOpacity( Schema->GetPinTypeColor(FromPin->PinType) ) ] + SOverlay::Slot() .Padding( FMargin(6,4) ) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), TEXT("KismetExpression.ReadAutogeneratedVariable") ) .Text( EffectiveVariableName ) ]
195   Иначе
195     Если (auto VarGetNode = Cast<const UK2Node_VariableGet>(Node))
198       Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image( FAppStyle::GetBrush("KismetExpression.ReadVariable.Body") ) .ColorAndOpacity( Schema->GetPinTypeColor(OutputPins[0]->PinType) ) ] + SOverlay::Slot() .Padding( FMargin(6,4) ) [ SNew(STextBlock) .TextStyle( FAppStyle::Get(), TEXT("KismetExpression.ReadVariable") ) .Text( FText::FromString( VarGetNode->GetVarNameString() ) ) ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image( FAppStyle::GetBrush("KismetExpression.ReadVariable.Gloss") ) ]
228     Иначе
228       Если (UK2Node* AnyNode = Cast<UK2Node>(Node))
230         Объявляет — const bool bIsCompact = AnyNode->ShouldDrawCompact() && (InputPinCount <= 2);
232         Объявляет — TSharedRef<SWidget> OperationWidget = SNew(STextBlock) .TextStyle( FAppStyle::Get(), bIsCompact ? TEXT("KismetExpression.OperatorNode") : TEXT("KismetExpression.FunctionNode") ) .Text(AnyNode->GetCompactNodeTitle());
237         Если ((InputPinCount == 1) && bIsCompact)
240           Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0) [ OperationWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ MakePinWidget(InputPins[0]) ]
255         Иначе
255           Если ((InputPinCount == 2) && bIsCompact)
258             Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ MakePinWidget(InputPins[0]) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0) [ OperationWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ MakePinWidget(InputPins[1]) ]
279           Иначе
282             Возвращает MakeFunctionCallWidget(AnyNode)
285       Иначе
287         Возвращает SNew(STextBlock).Text(LOCTEXT("UnknownNodeMessage", "UNKNOWN_NODE"))
```

<a id="sym-217513"></a>

## FGraphSnapContainerBuilder::MakeFunctionCallWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 291 · function

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakeFunctionCallWidget(UK2Node * AnyNode)
```

AST · строки 291–443

```
293 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
295 Объявляет — TSharedRef<SHorizontalBox> WidgetContainer = SNew(SHorizontalBox);
298 Объявляет — UEdGraphPin* ReturnValuePin = AnyNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue);
299 Объявляет — UEdGraphPin* SelfPin = Schema->FindSelfPin(*AnyNode, EGPD_Input);
301 Если (ReturnValuePin != nullptr)
303   Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ MakePinWidget(ReturnValuePin) ]
311   Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock) .Text(LOCTEXT("AssignmentExpression", "=")) ]
322 Если ((SelfPin != nullptr) && !SelfPin->bHidden)
324   Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ MakePinWidget(SelfPin) ]
331   Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(2.0f, 0.0f)) [ SNew(STextBlock).Text(LOCTEXT("ScopingOperator", ".")) ]
341 Объявляет — TSharedRef<SWidget> OperationWidget = SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("KismetExpression.FunctionNode")) .Text(AnyNode->GetCompactNodeTitle());
345 Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ OperationWidget ]
353 Объявляет — TSharedRef<SHorizontalBox> InnerBox = SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock) .Text(LOCTEXT("BeginExpression", "(")) ];
364 Объявляет — bool bFirstPin = true;
365 Перебор — for (UEdGraphPin* Pin : AnyNode->Pins)
367   Если (Schema->IsExecPin(*Pin) || (Pin == ReturnValuePin) || (Pin->bHidden) || (Pin == SelfPin))
369     Переходит к следующей итерации — continue;
374   Если (Cast<UK2Node_VariableSet>(AnyNode) != nullptr)
376     Если ((Pin->Direction == EGPD_Output) && (Pin->LinkedTo.Num() == 0))
378       Переходит к следующей итерации — continue;
383   Если (!bFirstPin)
385     Операция — InnerBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(4.0f,0.0f)) [ SNew(STextBlock).Text(LOCTEXT("NextExpression", ",")) ]
393   Записывает в bFirstPin значение false
396   Если (Pin->Direction == EGPD_Output)
398     Операция — InnerBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("OutPin", "out")) ]
407   Иначе
407     Если (Pin->PinType.bIsReference)
409       Операция — InnerBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.0f, 0.0f, 4.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("RefPin", "ref ")) ]
420   Операция — InnerBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ MakePinWidget(Pin) ]
428 Операция — InnerBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4) [ SNew(STextBlock).Text(LOCTEXT("EndExpression", ")")) ]
435 Операция — WidgetContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) [ InnerBox ]
442 Возвращает WidgetContainer
```

<a id="sym-217514"></a>

## FGraphSnapContainerBuilder::MakePinWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 445 · function

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakePinWidget(UEdGraphPin * Pin)
```

AST · строки 445–457

```
447 Вызывает check(Pin)
449 Объявляет — TSharedPtr<SWidget> ChildWidget = nullptr;
450 Если (Pin->LinkedTo.Num() > 0)
452   Объявляет — UEdGraphPin* ChildPin = Pin->LinkedTo[0];
453   Записывает в ChildWidget значение MakeNodeWidget(ChildPin->GetOwningNode(), ChildPin->LinkedTo[0])
456 Возвращает SNew(SGraphSnapContainerEntry, Pin->GetOwningNode(), Pin, ChildWidget)
```

<a id="sym-217515"></a>

## SGraphSnapContainerEntry::Construct

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 462 · function

```
void SGraphSnapContainerEntry::Construct(const FArguments & InArgs,UEdGraphNode * InNode,UEdGraphPin * InPin,TSharedPtr<SWidget> InChildWidget)
```

AST · строки 462–532

```
464 Записывает в TargetNode значение InNode
465 Вызывает check(TargetNode)
466 Записывает в TargetPin значение InPin
467 Вызывает check(TargetPin)
469 Объявляет — FLinearColor BackgroundColor = FLinearColor::Red;
470 Объявляет — TSharedRef<SWidget> ContentToShow = InChildWidget.IsValid() ? InChildWidget.ToSharedRef() : SNullWidget::NullWidget;
472 Записывает в BackgroundColor значение TargetPin->GetSchema()->GetPinTypeColor(TargetPin->PinType)
474 Если (!InChildWidget.IsValid())
477   Вызывает check(TargetPin->LinkedTo.Num() == 0)
479   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
480   Если (Schema->IsExecPin(*TargetPin))
482     Записывает в ContentToShow значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("KismetExpression.LiteralValue")) .Text(LOCTEXT("SnapContainerExecutionPinDesc", "Drag nodes here"))
487   Иначе
490     Если (TargetPin->Direction == EGPD_Input)
492       Записывает в DefaultValuePinWidget значение FNodeFactory::CreatePinWidget(TargetPin)
493       Вызывает DefaultValuePinWidget->SetOnlyShowDefaultValue(true)
495       Записывает в ContentToShow значение DefaultValuePinWidget->GetDefaultValueWidget()
496       Если (TargetPin->PinType.bIsReference)
498         Вызывает DefaultValuePinWidget.Reset()
499         Записывает в ContentToShow значение SNullWidget::NullWidget
504     Если (ContentToShow == SNullWidget::NullWidget)
506       Записывает в ContentToShow значение SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("KismetExpression.LiteralValue")) .Text(GetTypeDescription(TargetPin->PinType))
513 Вызывает SetVisibility(EVisibility::Visible)
515 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("PlainBorder")) .BorderBackgroundColor(FSlateColor(BackgroundColor)) [ SNew(SBox) .MinDesiredWidth(40.0f) .MinDesiredHeight(20.0f) .Padding(FMargin(0.0f, 0.0f)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ ContentToShow ] ] ]
```

<a id="sym-217516"></a>

## SGraphSnapContainerEntry::OnDrop

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 535 · function

```
FReply SGraphSnapContainerEntry::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 535–581

```
539 Объявляет — const bool bReadOnly = false;
541 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
542 Если (!Operation.IsValid() || bReadOnly)
544   Возвращает FReply::Unhandled()
548 Если (Operation->IsOfType<FGraphEditorDragDropAction>())
550   Объявляет — TSharedPtr<FGraphEditorDragDropAction> DragConnectionOp = StaticCastSharedPtr<FGraphEditorDragDropAction>(Operation);
552   Вызывает check(TargetNode)
553   Вызывает check(TargetPin)
554   Вызывает DragConnectionOp->SetHoveredGraph(nullptr)
555   Вызывает DragConnectionOp->SetHoveredNode(TargetNode)
556   Вызывает DragConnectionOp->SetHoveredPin(TargetPin)
559   Объявляет — const FVector2f NodeAddPosition = FVector2f(TargetNode->NodePosX, TargetNode->NodePosY) + FVector2f(0.0f, 64.0f) * TargetNode->Pins.Find(TargetPin) + FVector2f((TargetPin->Direction == EGPD_Output) ? 200.0f : -180.0f, 0.0f);
563   Объявляет — FReply Result = DragConnectionOp->DroppedOnPin(DragDropEvent.GetScreenSpacePosition(), NodeAddPosition);
565   Если (Result.IsEventHandled())
567     Вызывает TargetNode->GetGraph()->NotifyGraphChanged()
571     Если (UK2Node* CompositeNode = Cast<UK2Node>(TargetNode->GetGraph()->GetOuter()))
573       Вызывает CompositeNode->ReconstructNode()
574       Вызывает CompositeNode->GetGraph()->NotifyGraphChanged()
577   Возвращает Result
580 Возвращает FReply::Unhandled()
```

<a id="sym-217517"></a>

## SGraphSnapContainerEntry::GetToolTip

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 583 · function

```
TSharedPtr<IToolTip> SGraphSnapContainerEntry::GetToolTip()
```

AST · строки 583–592

```
586 Если (DefaultValuePinWidget.IsValid())
588   Возвращает DefaultValuePinWidget->GetToolTip()
591 Возвращает SWidget::GetToolTip()
```

<a id="sym-217518"></a>

## SGraphSnapContainerEntry::OnDragDetected

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.cpp, строка 594 · function

```
FReply SGraphSnapContainerEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 594–614

```
596 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
613 Возвращает FReply::Unhandled()
```

<a id="sym-217519"></a>

## FGraphSnapContainerBuilder::CreateSnapContainerWidgets

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 20 · prototype

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::CreateSnapContainerWidgets(UEdGraph * ModelGraph,UEdGraphNode * RootNode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217510)

<a id="sym-217520"></a>

## FGraphSnapContainerBuilder::FGraphSnapContainerBuilder

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 23 · prototype

```
FGraphSnapContainerBuilder::FGraphSnapContainerBuilder(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0218.md#sym-217511)

<a id="sym-217521"></a>

## FGraphSnapContainerBuilder::MakeNodeWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 25 · prototype

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakeNodeWidget(UEdGraphNode * Node,UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0218.md#sym-217512)

<a id="sym-217522"></a>

## FGraphSnapContainerBuilder::MakePinWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 26 · prototype

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakePinWidget(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0218.md#sym-217514)

<a id="sym-217523"></a>

## FGraphSnapContainerBuilder::MakeFunctionCallWidget

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 27 · prototype

```
TSharedRef<SWidget> FGraphSnapContainerBuilder::MakeFunctionCallWidget(UK2Node * AnyNode)
```

[Разбор связанной реализации](symbols-0218.md#sym-217513)

<a id="sym-217524"></a>

## SGraphSnapContainerEntry::SLATE_BEGIN_ARGS

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 39 · function

```
SGraphSnapContainerEntry::SLATE_BEGIN_ARGS(SGraphSnapContainerEntry)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-217525"></a>

## SGraphSnapContainerEntry::SLATE_END_ARGS

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 40 · prototype

```
SGraphSnapContainerEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-217526"></a>

## SGraphSnapContainerEntry::OnDragDetected

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 45 · prototype

```
FReply SGraphSnapContainerEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217518)

Комментарий исходника

```
SWidget interface
```

<a id="sym-217527"></a>

## SGraphSnapContainerEntry::OnDrop

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 46 · prototype

```
FReply SGraphSnapContainerEntry::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217516)

<a id="sym-217528"></a>

## SGraphSnapContainerEntry::GetToolTip

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Private/SGraphSnapContainerRow.h, строка 47 · prototype

```
TSharedPtr<IToolTip> SGraphSnapContainerEntry::GetToolTip()
```

[Разбор связанной реализации](symbols-0218.md#sym-217517)

<a id="sym-217529"></a>

## FBlueprintSnapNodesModule::StartupModule

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Public/BlueprintSnapNodes.h, строка 15 · prototype

```
void FBlueprintSnapNodesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0218.md#sym-217465)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-217530"></a>

## FBlueprintSnapNodesModule::ShutdownModule

Plugins/Experimental/BlueprintSnapNodes/Source/BlueprintSnapNodes/Public/BlueprintSnapNodes.h, строка 16 · prototype

```
void FBlueprintSnapNodesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0218.md#sym-217466)

<a id="sym-217531"></a>

## GetSupererestFunction

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.cpp, строка 10 · function

```
UFunction * GetSupererestFunction(UFunction * TestFunction)
```

AST · строки 10–20

```
12 Объявляет — UFunction* MostAncestral = NULL;
13 Цикл с условием — while (TestFunction != NULL)
15   Записывает в MostAncestral значение TestFunction
16   Записывает в TestFunction значение TestFunction->GetSuperFunction()
19 Возвращает MostAncestral
```

<a id="sym-217532"></a>

## FBlueprintStatRecord::ReadStatsFromBlueprint

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.cpp, строка 22 · function

```
void FBlueprintStatRecord::ReadStatsFromBlueprint()
```

AST · строки 22–145

```
24 Вызывает check(SourceBlueprint != NULL)
26 Операция — ++NumBlueprints
27 Если (FBlueprintEditorUtils::IsDataOnlyBlueprint(SourceBlueprint))
29   Операция — ++NumDataOnlyBlueprints
32 Обновляет NumUserMacros операцией += с SourceBlueprint->MacroGraphs.Num()
33 Перебор — for (const UEdGraph* FunctionGraph : SourceBlueprint->FunctionGraphs)
35   Если (UFunction* Function = FindUField<UFunction>(SourceBlueprint->GeneratedClass, FunctionGraph->GetFName()))
38     Записывает в Function значение GetSupererestFunction(Function)
40     Если (Function->GetOwnerClass() == SourceBlueprint->GeneratedClass)
43       Операция — ++NumUserFunctions
45       Если (Function->HasAnyFunctionFlags(FUNC_BlueprintPure))
47         Операция — ++NumUserPureFunctions
50     Иначе
57 Объявляет — TArray<UEdGraphNode*> Nodes;
58 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass(SourceBlueprint, Nodes)
60 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
62 Перебор — for (const UEdGraphNode* Node : Nodes)
64   Операция — ++NumNodes
67   Объявляет — int32 DataInputs = 0;
68   Объявляет — int32 DataOutputs = 0;
69   Объявляет — int32 ExecInputs = 0;
70   Объявляет — int32 ExecOutputs = 0;
71   Объявляет — int32 NumSelfPins = 0;
72   Перебор — for (const UEdGraphPin* Pin : Node->Pins)
74     Если (Pin->bHidden)
76       Переходит к следующей итерации — continue;
79     Если (K2Schema->IsExecPin(*Pin))
81       Обновляет ExecInputs операцией += с (Pin->Direction == EGPD_Input) ? 1 : 0
82       Обновляет ExecOutputs операцией += с (Pin->Direction == EGPD_Output) ? 1 : 0
84     Иначе
86       Если (K2Schema->IsSelfPin(*Pin))
88         Операция — ++NumSelfPins
91       Обновляет DataInputs операцией += с (Pin->Direction == EGPD_Input) ? 1 : 0
92       Обновляет DataOutputs операцией += с (Pin->Direction == EGPD_Output) ? 1 : 0
97   Обновляет NodeCount.FindOrAdd(Node->GetClass()) операцией += с 1
100   Если (const UK2Node_CallFunction* FunctionNode = Cast<const UK2Node_CallFunction>(Node))
102     Если (UFunction* TargetFunction = FunctionNode->GetTargetFunction())
104       Обновляет FunctionCount.FindOrAdd(TargetFunction) операцией += с 1
105       Обновляет FunctionOwnerCount.FindOrAdd(TargetFunction->GetOwnerClass()) операцией += с 1
108     Если (FunctionNode->IsNodePure())
110       Операция — ++PureFunctionNodes
112     Иначе
114       Операция — ++ImpureFunctionNodes
115       Если (DataInputs > 0)
117         Операция — ++ImpureNodesWithInputs
120       Если (DataOutputs > 0)
122         Операция — ++ImpureNodesWithOutputs
125       Если ((DataInputs > NumSelfPins) && (DataOutputs > 0))
127         Операция — ++ImpureNodesWithInputsAndOutputs
131   Иначе
131     Если (const UK2Node_MacroInstance* MacroNode = Cast<const UK2Node_MacroInstance>(Node))
133       Если (UEdGraph* MacroGraph = MacroNode->GetMacroGraph())
135         Если (MacroGraph != NULL)
137           Если (FBlueprintEditorUtils::FindBlueprintForGraph(MacroGraph) != SourceBlueprint)
139             Обновляет RemoteMacroCount.FindOrAdd(MacroGraph) операцией += с 1
```

<a id="sym-217533"></a>

## FBlueprintStatRecord::MergeAnotherRecordIn

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.cpp, строка 147 · function

```
void FBlueprintStatRecord::MergeAnotherRecordIn(const FBlueprintStatRecord & OtherRecord)
```

AST · строки 147–182

```
149 Записывает в SourceBlueprint значение NULL
151 Перебор — for (const auto& NodeCountPair : OtherRecord.NodeCount)
153   Обновляет NodeCount.FindOrAdd(NodeCountPair.Key) операцией += с NodeCountPair.Value
156 Перебор — for (const auto& FunctionCountPair : OtherRecord.FunctionCount)
158   Обновляет FunctionCount.FindOrAdd(FunctionCountPair.Key) операцией += с FunctionCountPair.Value
161 Перебор — for (const auto& FunctionOwnerCountPair : OtherRecord.FunctionOwnerCount)
163   Обновляет FunctionOwnerCount.FindOrAdd(FunctionOwnerCountPair.Key) операцией += с FunctionOwnerCountPair.Value
166 Перебор — for (const auto& RemoteMacroCountPair : OtherRecord.RemoteMacroCount)
168   Обновляет RemoteMacroCount.FindOrAdd(RemoteMacroCountPair.Key) операцией += с RemoteMacroCountPair.Value
171 Обновляет ImpureNodesWithInputs операцией += с OtherRecord.ImpureNodesWithInputs
172 Обновляет ImpureNodesWithOutputs операцией += с OtherRecord.ImpureNodesWithOutputs
173 Обновляет ImpureNodesWithInputsAndOutputs операцией += с OtherRecord.ImpureNodesWithInputsAndOutputs
174 Обновляет ImpureFunctionNodes операцией += с OtherRecord.ImpureFunctionNodes
175 Обновляет PureFunctionNodes операцией += с OtherRecord.PureFunctionNodes
176 Обновляет NumUserFunctions операцией += с OtherRecord.NumUserFunctions
177 Обновляет NumUserPureFunctions операцией += с OtherRecord.NumUserPureFunctions
178 Обновляет NumUserMacros операцией += с OtherRecord.NumUserMacros
179 Обновляет NumBlueprints операцией += с OtherRecord.NumBlueprints
180 Обновляет NumDataOnlyBlueprints операцией += с OtherRecord.NumDataOnlyBlueprints
181 Обновляет NumNodes операцией += с OtherRecord.NumNodes
```

<a id="sym-217534"></a>

## FBlueprintStatRecord::ToString

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.cpp, строка 184 · function

```
FString FBlueprintStatRecord::ToString(bool bHeader) const
```

AST · строки 184–206

```
186 Если (bHeader)
188   Возвращает TEXT("Total,DOBP,NumNodes,ImpureWI,ImpureWO,ImpureWIO,ImpureTotal,PureTotal,UserFnCount,UserPureCount,UserMacroCount")
190 Иначе
192   Возвращает FString::Printf(TEXT("%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d"), NumBlueprints, NumDataOnlyBlueprints, NumNodes, ImpureNodesWithInputs, ImpureNodesWithOutputs, ImpureNodesWithInputsAndOutputs, ImpureFunctionNodes, PureFunctionNodes, NumUserFunctions, NumUserPureFunctions, NumUserMacros )
```

<a id="sym-217535"></a>

## FBlueprintStatRecord::FBlueprintStatRecord

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.h, строка 34 · function

```
FBlueprintStatRecord::FBlueprintStatRecord(UBlueprint * InBlueprint=NULL)
```

AST · строки 34–52

```
35 Инициализирует — : SourceBlueprint(InBlueprint) , ImpureNodesWithInputs(0) , ImpureNodesWithOutputs(0) , ImpureNodesWithInputsAndOutputs(0) , ImpureFunctionNodes(0) , PureFunctionNodes(0) , NumUserFunctions(0) , NumUserPureFunctions(0) , NumUserMacros(0) , NumBlueprints(0) , NumDataOnlyBlueprints(0) , NumNodes(0)
48 Если (SourceBlueprint != NULL)
50   Вызывает ReadStatsFromBlueprint()
```

<a id="sym-217536"></a>

## FBlueprintStatRecord::MergeAnotherRecordIn

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.h, строка 54 · prototype

```
void FBlueprintStatRecord::MergeAnotherRecordIn(const FBlueprintStatRecord & OtherRecord)
```

[Разбор связанной реализации](symbols-0218.md#sym-217533)

<a id="sym-217537"></a>

## FBlueprintStatRecord::ToString

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.h, строка 56 · prototype

```
FString FBlueprintStatRecord::ToString(bool bHeader=false) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217534)

<a id="sym-217538"></a>

## FBlueprintStatRecord::ReadStatsFromBlueprint

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStats.h, строка 58 · prototype

```
void FBlueprintStatRecord::ReadStatsFromBlueprint()
```

[Разбор связанной реализации](symbols-0218.md#sym-217532)

<a id="sym-217539"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogBlueprintStats,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-217540"></a>

## FBlueprintStatsModule::FBlueprintStatsModule

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 17 · function

```
FBlueprintStatsModule::FBlueprintStatsModule()
```

AST · строки 17–20

```
18 Инициализирует — : DumpBlueprintStatsCmd(NULL)
19 Пустое тело функции.
```

<a id="sym-217541"></a>

## FBlueprintStatsModule::StartupModule

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 23 · prototype

```
void FBlueprintStatsModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-217542"></a>

## FBlueprintStatsModule::ShutdownModule

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 24 · prototype

```
void FBlueprintStatsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0218.md#sym-217545)

<a id="sym-217543"></a>

## FBlueprintStatsModule::DumpBlueprintStats

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 31 · prototype

```
void FBlueprintStatsModule::DumpBlueprintStats()
```

[Разбор связанной реализации](symbols-0218.md#sym-217546)

<a id="sym-217544"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 34 · function

```
IMPLEMENT_MODULE(FBlueprintStatsModule,BlueprintStats)
```

Границы Ctags · строки 34–48

```
39 Если (!IsRunningCommandlet())
41   Записывает в DumpBlueprintStatsCmd значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("DumpBlueprintStats"), TEXT("Dumps statistics about blueprint node usage to the log."), FConsoleCommandDelegate::CreateStatic(DumpBlueprintStats), ECVF_Default )
```

<a id="sym-217545"></a>

## FBlueprintStatsModule::ShutdownModule

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 50 · function

```
void FBlueprintStatsModule::ShutdownModule()
```

AST · строки 50–56

```
52 Если (DumpBlueprintStatsCmd != NULL)
54   Вызывает IConsoleManager::Get().UnregisterConsoleObject(DumpBlueprintStatsCmd)
```

<a id="sym-217546"></a>

## FBlueprintStatsModule::DumpBlueprintStats

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Private/BlueprintStatsModule.cpp, строка 58 · function

```
void FBlueprintStatsModule::DumpBlueprintStats()
```

AST · строки 58–113

```
60 Объявляет — TArray<FBlueprintStatRecord> Records;
61 Цикл — for (TObjectIterator<UBlueprint> BlueprintIt; BlueprintIt; ++BlueprintIt)
63   Объявляет — UBlueprint* Blueprint = *BlueprintIt;
65   Операция — new (Records) FBlueprintStatRecord(Blueprint)
70 Объявляет — FBlueprintStatRecord Aggregate(NULL);
71 Перебор — for (const FBlueprintStatRecord& SourceRecord : Records) //-V1078
73   Вызывает Aggregate.MergeAnotherRecordIn(SourceRecord)
77 Вызывает Aggregate.NodeCount.ValueSort(TGreater<int32>())
78 Вызывает Aggregate.FunctionCount.ValueSort(TGreater<int32>())
79 Вызывает Aggregate.FunctionOwnerCount.ValueSort(TGreater<int32>())
80 Вызывает Aggregate.RemoteMacroCount.ValueSort(TGreater<int32>())
83 Вызывает UE_LOGF(LogBlueprintStats, Log, "Blueprint stats for %d blueprints in %ls", Records.Num(), FApp::GetProjectName())
84 Вызывает UE_LOGF(LogBlueprintStats, Log, "%ls", *Aggregate.ToString(true))
85 Вызывает UE_LOGF(LogBlueprintStats, Log, "%ls", *Aggregate.ToString(false))
86 Вызывает UE_LOGF(LogBlueprintStats, Log, "\n")
89 Вызывает UE_LOGF(LogBlueprintStats, Log, "NodeClass,NumInstances")
90 Перебор — for (const auto& NodePair : Aggregate.NodeCount)
92   Вызывает UE_LOGF(LogBlueprintStats, Log, "%ls,%d", *(NodePair.Key->GetName()), NodePair.Value)
94 Вызывает UE_LOGF(LogBlueprintStats, Log, "\n")
97 Вызывает UE_LOGF(LogBlueprintStats, Log, "FunctionPath,ClassName,FunctionName,NumInstances")
98 Перебор — for (const auto& FunctionPair : Aggregate.FunctionCount)
100   Объявляет — UFunction* Function = FunctionPair.Key;
101   Вызывает UE_LOGF(LogBlueprintStats, Log, "%ls,%ls,%ls,%d", *(Function->GetPathName()), *(Function->GetOuterUClass()->GetName()), *(Function->GetName()), FunctionPair.Value)
103 Вызывает UE_LOGF(LogBlueprintStats, Log, "\n")
106 Вызывает UE_LOGF(LogBlueprintStats, Log, "MacroPath,MacroName,NumInstances")
107 Перебор — for (const auto& MacroPair : Aggregate.RemoteMacroCount)
109   Объявляет — UEdGraph* MacroGraph = MacroPair.Key;
110   Вызывает UE_LOGF(LogBlueprintStats, Log, "%ls,%ls,%d", *(MacroGraph->GetPathName()), *(MacroGraph->GetName()), MacroPair.Value)
112 Вызывает UE_LOGF(LogBlueprintStats, Log, "\n")
```

<a id="sym-217547"></a>

## IBlueprintStatsModule::Get

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Public/IBlueprintStatsModule.h, строка 21 · function

```
IBlueprintStatsModule & IBlueprintStatsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IBlueprintStatsModule>("BlueprintStats")
```

<a id="sym-217548"></a>

## IBlueprintStatsModule::IsAvailable

Plugins/Experimental/BlueprintStats/Source/BlueprintStats/Public/IBlueprintStatsModule.h, строка 31 · function

```
bool IBlueprintStatsModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("BlueprintStats")
```

<a id="sym-217549"></a>

## __anon600606de0111::IsShapeSubmerged_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 49 · function

```
bool __anon600606de0111::IsShapeSubmerged_Internal(const TSparseArray<TBitArray<>> & SubmergedShapes,const int32 ParticleIndex,const int32 ShapeIndex)
```

AST · строки 49–55

```
51 Возвращает SubmergedShapes.IsValidIndex(ParticleIndex) && SubmergedShapes[ParticleIndex].IsValidIndex(ShapeIndex) && SubmergedShapes[ParticleIndex][ShapeIndex]
```

<a id="sym-217550"></a>

## __anon600606de0111::SubmergeShape_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 58 · function

```
void __anon600606de0111::SubmergeShape_Internal(TSparseArray<TBitArray<>> & SubmergedShapes,const int32 ParticleIndex,const int32 ShapeIndex)
```

AST с фрагментами · строки 58–76

```
60 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_SubmergeShapeInternal)
63 Если (SubmergedShapes.IsValidIndex(ParticleIndex) == false)
65   Вызывает SubmergedShapes.Insert(ParticleIndex, TBitArray<>(false, ShapeIndex + 1))
69 Иначе
69   Если (SubmergedShapes[ParticleIndex].IsValidIndex(ShapeIndex) == false)
71     Вызывает SubmergedShapes[ParticleIndex].SetNum(ShapeIndex + 1, false)
75 Записывает в SubmergedShapes[ParticleIndex][ShapeIndex] значение true
```

<a id="sym-217551"></a>

## __anon600606de0111::SubdivideBounds_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 83 · function

```
void __anon600606de0111::SubdivideBounds_Internal(const FAABB3 & Bounds,int32 NumSubdivisions,FAABB3 ** BoundsPtrPtr)
```

AST · строки 83–122

```
86 Объявляет — const FVec3 Min = Bounds.Min();
87 Объявляет — const FVec3 Max = Bounds.Max();
88 Объявляет — const FVec3 Cen = Bounds.GetCenter();
91 Объявляет — const bool bSubdivide = --NumSubdivisions > 0;
96 Объявляет — FAABB3 BoundsSwap[8];
97 Объявляет — FAABB3* BoundsPtr = bSubdivide ? BoundsSwap : *BoundsPtrPtr;
100 Записывает в BoundsPtr[0] значение FAABB3(Min, Cen)
101 Записывает в BoundsPtr[1] значение FAABB3(FVec3(Cen.X, Min.Y, Min.Z), FVec3(Max.X, Cen.Y, Cen.Z))
102 Записывает в BoundsPtr[2] значение FAABB3(FVec3(Min.X, Cen.Y, Min.Z), FVec3(Cen.X, Max.Y, Cen.Z))
103 Записывает в BoundsPtr[3] значение FAABB3(FVec3(Min.X, Min.Y, Cen.Z), FVec3(Cen.X, Cen.Y, Max.Z))
104 Записывает в BoundsPtr[4] значение FAABB3(Cen, Max)
105 Записывает в BoundsPtr[5] значение FAABB3(FVec3(Min.X, Cen.Y, Cen.Z), FVec3(Cen.X, Max.Y, Max.Z))
106 Записывает в BoundsPtr[6] значение FAABB3(FVec3(Cen.X, Min.Y, Cen.Z), FVec3(Max.X, Cen.Y, Max.Z))
107 Записывает в BoundsPtr[7] значение FAABB3(FVec3(Cen.X, Cen.Y, Min.Z), FVec3(Max.X, Max.Y, Cen.Z))
109 Если (bSubdivide)
112   Цикл — for (int32 Index = 0; Index < 8; ++Index)
114     Вызывает SubdivideBounds_Internal(BoundsPtr[Index], NumSubdivisions, BoundsPtrPtr)
117 Иначе
120   Обновляет (*BoundsPtrPtr) операцией += с 8
```

<a id="sym-217552"></a>

## BuoyancyAlgorithms::ComputeParticleVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 152 · function

```
FRealSingle BuoyancyAlgorithms::ComputeParticleVolume(const FPBDRigidsEvolutionGBF & Evolution,const FGeometryParticleHandle * Particle)
```

AST · строки 152–186

```
154 Объявляет — const FPBDRigidParticleHandle* Rigid = Particle->CastToRigidParticle();
155 Если (Rigid == nullptr)
157   Возвращает -1.f
160 Объявляет — const FChaosPhysicsMaterial* ParticleMaterial = Evolution.GetFirstClusteredPhysicsMaterial(Particle);
161 Если (ParticleMaterial == nullptr)
163   Возвращает -1.f
179 Объявляет — const FRealSingle ParticleDensity = Chaos::GCm3ToKgCm3(ParticleMaterial->Density);
180 Объявляет — const FRealSingle ParticleMass = Rigid->M();
181 Объявляет — const FRealSingle ParticleVol = ParticleDensity > UE_SMALL_NUMBER ? ParticleMass / ParticleDensity : 0.f;
185 Возвращает ParticleVol
```

<a id="sym-217553"></a>

## BuoyancyAlgorithms::ComputeShapeVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 188 · function

```
FRealSingle BuoyancyAlgorithms::ComputeShapeVolume(const FGeometryParticleHandle * Particle,const bool UseBoundingBoxVolume)
```

AST · строки 188–250

```
190 Если (Particle == nullptr)
192   Возвращает -1.f
195 Объявляет — const FImplicitObject* ImplicitObject = Particle->GetGeometry();
196 Если (ImplicitObject == nullptr)
198   Возвращает -1.f
201 Объявляет — const FShapeInstanceArray& ShapeInstances = Particle->ShapeInstances();
202 Если (ShapeInstances.Num() == 0)
204   Возвращает -1.f
210 Объявляет — FRealSingle ShapeVol = 0.f;
211 Вызывает ImplicitObject->VisitLeafObjects( [Particle, UseBoundingBoxVolume , &ShapeInstances, &ShapeVol] (const FImplicitObject* InnerImplicitObject, const FRigidTransform3&, const int32 RootObjectIndex, const int32, const int32) { const int32 ShapeIndex = ShapeInstances.IsValidIndex(RootObjectIndex) ? RootObjectIndex : 0; const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(Particle, InnerImplicitObject); if (DoCollide(ShapeType, ShapeInstances[ShapeIndex].Get())) { Chaos::Utilities::CastHelper(*InnerImplicitObject, [UseBoundingBoxVolume , &ShapeVol](const auto& Geom) { if (UseBoundingBoxVolume) { ShapeVol += Geom.BoundingBox().GetVolume(); } else { ShapeVol += Geom.GetVolume(); } }); } })
249 Возвращает ShapeVol
```

<a id="sym-217554"></a>

## BuoyancyAlgorithms::ComputeShapeVolume::__anon600606de0202

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 214 · function

```
BuoyancyAlgorithms::ComputeShapeVolume::__anon600606de0202(const FImplicitObject* InnerImplicitObject, const FRigidTransform3&, const int32 RootObjectIndex, const int32, const int32)
```

Лямбда AST · строки 214–231

```
212 Захват лямбды — [Particle, UseBoundingBoxVolume , &ShapeInstances, &ShapeVol]
215 Объявляет — const int32 ShapeIndex = ShapeInstances.IsValidIndex(RootObjectIndex) ? RootObjectIndex : 0;
216 Объявляет — const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(Particle, InnerImplicitObject);
217 Если (DoCollide(ShapeType, ShapeInstances[ShapeIndex].Get()))
219   Вызывает Chaos::Utilities::CastHelper(*InnerImplicitObject, [UseBoundingBoxVolume , &ShapeVol](const auto& Geom) { if (UseBoundingBoxVolume) { ShapeVol += Geom.BoundingBox().GetVolume(); } else { ShapeVol += Geom.GetVolume(); } })
```

<a id="sym-217555"></a>

## BuoyancyAlgorithms::ComputeShapeVolume::__anon600606de0202::__anon600606de0302

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 220 · function

```
BuoyancyAlgorithms::ComputeShapeVolume::__anon600606de0202::__anon600606de0302(const auto& Geom)
```

Лямбда AST · строки 220–229

```
219 Захват лямбды — [UseBoundingBoxVolume , &ShapeVol]
221 Если (UseBoundingBoxVolume)
223   Обновляет ShapeVol операцией += с Geom.BoundingBox().GetVolume()
225 Иначе
227   Обновляет ShapeVol операцией += с Geom.GetVolume()
```

<a id="sym-217556"></a>

## BuoyancyAlgorithms::ComputeShapeVolumes

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 252 · function

```
void BuoyancyAlgorithms::ComputeShapeVolumes(const FGeometryParticleHandle * Particle,FRealSingle & OutBBoxVol,FRealSingle & OutGeomVol)
```

AST · строки 252–292

```
254 Записывает в OutBBoxVol значение 0.f
255 Записывает в OutGeomVol значение 0.f
257 Если (Particle == nullptr)
259   Завершает вызов без значения
262 Объявляет — const FImplicitObject* ImplicitObject = Particle->GetGeometry();
263 Если (ImplicitObject == nullptr)
265   Завершает вызов без значения
268 Объявляет — const FShapeInstanceArray& ShapeInstances = Particle->ShapeInstances();
269 Если (ShapeInstances.Num() == 0)
271   Завершает вызов без значения
274 Вызывает ImplicitObject->VisitLeafObjects( [Particle, &ShapeInstances, &OutBBoxVol, &OutGeomVol] (const FImplicitObject* InnerImplicitObject, const FRigidTransform3&, const int32 RootObjectIndex, const int32, const int32) { const int32 ShapeIndex = ShapeInstances.IsValidIndex(RootObjectIndex) ? RootObjectIndex : 0; const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(Particle, InnerImplicitObject); if (DoCollide(ShapeType, ShapeInstances[ShapeIndex].Get())) { Chaos::Utilities::CastHelper(*InnerImplicitObject, [&OutBBoxVol, &OutGeomVol](const auto& Geom) { const FRealSingle BBoxVol = Geom.BoundingBox().GetVolume(); const FRealSingle GeomVol = Geom.GetVolume(); OutBBoxVol += BBoxVol; // Some implicit types return 0 from GetVolume(); fall back to BBox volume OutGeomVol += (GeomVol > UE_SMALL_NUMBER) ? GeomVol : BBoxVol; }); } })
```

<a id="sym-217557"></a>

## BuoyancyAlgorithms::ComputeShapeVolumes::__anon600606de0402

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 277 · function

```
BuoyancyAlgorithms::ComputeShapeVolumes::__anon600606de0402(const FImplicitObject* InnerImplicitObject, const FRigidTransform3&, const int32 RootObjectIndex, const int32, const int32)
```

Лямбда AST · строки 277–291

```
275 Захват лямбды — [Particle, &ShapeInstances, &OutBBoxVol, &OutGeomVol]
278 Объявляет — const int32 ShapeIndex = ShapeInstances.IsValidIndex(RootObjectIndex) ? RootObjectIndex : 0;
279 Объявляет — const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(Particle, InnerImplicitObject);
280 Если (DoCollide(ShapeType, ShapeInstances[ShapeIndex].Get()))
282   Вызывает Chaos::Utilities::CastHelper(*InnerImplicitObject, [&OutBBoxVol, &OutGeomVol](const auto& Geom) { const FRealSingle BBoxVol = Geom.BoundingBox().GetVolume(); const FRealSingle GeomVol = Geom.GetVolume(); OutBBoxVol += BBoxVol; // Some implicit types return 0 from GetVolume(); fall back to BBox volume OutGeomVol += (GeomVol > UE_SMALL_NUMBER) ? GeomVol : BBoxVol; })
```

<a id="sym-217558"></a>

## BuoyancyAlgorithms::ComputeShapeVolumes::__anon600606de0402::__anon600606de0502

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 283 · function

```
BuoyancyAlgorithms::ComputeShapeVolumes::__anon600606de0402::__anon600606de0502(const auto& Geom)
```

Лямбда AST · строки 283–289

```
282 Захват лямбды — [&OutBBoxVol, &OutGeomVol]
284 Объявляет — const FRealSingle BBoxVol = Geom.BoundingBox().GetVolume();
285 Объявляет — const FRealSingle GeomVol = Geom.GetVolume();
286 Обновляет OutBBoxVol операцией += с BBoxVol
288 Обновляет OutGeomVol операцией += с (GeomVol > UE_SMALL_NUMBER) ? GeomVol : BBoxVol
```

<a id="sym-217559"></a>

## BuoyancyAlgorithms::ScaleSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 294 · function

```
void BuoyancyAlgorithms::ScaleSubmergedVolume(const FPBDRigidsEvolutionGBF & Evolution,const FGeometryParticleHandle * Particle,const bool UseBoundingBoxVolume,FRealSingle & SubmergedVol,FRealSingle & TotalVol)
```

AST с фрагментами · строки 294–329

```
296 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ScaleSubmergedVolume) // Get submerged object's "particle" volume and "shape" volume. // // The particle volume is the theoretical volume of the particle, // derived from its mass and density. // // The shape volume is the volume of all shape bounds which can // possibly count as submerged volumes. const FRealSingle ParticleVol =
305 Вызывает ComputeParticleVolume(Evolution, Particle)
306 Объявляет — const FRealSingle ShapeVol = ComputeShapeVolume(Particle, UseBoundingBoxVolume);
307 Записывает в TotalVol значение ParticleVol
310 Если (SubmergedVol - ShapeVol > UE_SMALL_NUMBER)
312   Записывает в SubmergedVol значение ShapeVol
322 Если (ParticleVol > UE_SMALL_NUMBER && ShapeVol > UE_SMALL_NUMBER && (bBuoyancyAlgorithmsAllowVolRatioOverOne || ParticleVol < ShapeVol))
326   Объявляет — const float VolRatio = ParticleVol / ShapeVol;
327   Обновляет SubmergedVol операцией *= с VolRatio
```

<a id="sym-217560"></a>

## BuoyancyAlgorithms::ScaleSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 333 · function

```
void BuoyancyAlgorithms::ScaleSubmergedVolume(const FRealSingle ParticleVol,const FRealSingle ShapeVol,FRealSingle & SubmergedVol,FRealSingle & TotalVol)
```

AST · строки 333–350

```
336 Записывает в TotalVol значение ParticleVol
338 Если (SubmergedVol - ShapeVol > UE_SMALL_NUMBER)
340   Записывает в SubmergedVol значение ShapeVol
343 Если (ParticleVol > UE_SMALL_NUMBER && ShapeVol > UE_SMALL_NUMBER && (bBuoyancyAlgorithmsAllowVolRatioOverOne || ParticleVol < ShapeVol))
347   Объявляет — const float VolRatio = ParticleVol / ShapeVol;
348   Обновляет SubmergedVol операцией *= с VolRatio
```

<a id="sym-217561"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 353 · function

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const FPBDRigidsEvolutionGBF & Evolution,const FGeometryParticleHandle * SubmergedParticle,const FGeometryParticleHandle * WaterParticle,const FVector & WaterX,const FVector & WaterN,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,FVec3 & SubmergedCoM,float & TotalVol)
```

AST с фрагментами · строки 353–374

```
355 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolume)
357 Если (ComputeSubmergedVolume(ParticleData, SubmergedParticle, WaterParticle, WaterX, WaterN, NumSubdivisions, MinVolume, SubmergedVol, SubmergedCoM))
359   Вызывает ScaleSubmergedVolume(Evolution, SubmergedParticle, true, SubmergedVol, TotalVol)
362   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
363     Если (bBuoyancyDebugDraw)
365       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugPoint(SubmergedCoM, FColor::Yellow, false, -1.f, -1, 15.f)
370   Возвращает true
373 Возвращает false
```

<a id="sym-217562"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 377 · function

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const FGeometryParticleHandle * SubmergedParticle,const FGeometryParticleHandle * WaterParticle,const FVector & WaterX,const FVector & WaterN,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,FVec3 & SubmergedCoM)
```

AST · строки 377–513

```
380 Объявляет — const FImplicitObject* RootImplicit = SubmergedParticle->GetGeometry();
381 Объявляет — const FShapeInstanceArray& ShapeInstances = SubmergedParticle->ShapeInstances();
382 Объявляет — const FConstGenericParticleHandle SubmergedGeneric = SubmergedParticle;
383 Объявляет — const FRigidTransform3 ParticleWorldTransform = SubmergedGeneric->GetTransformPQ();
384 Объявляет — const int32 ParticleIndex = ParticleData.GetIndex(*SubmergedParticle);
385 Объявляет — TSparseArray<TBitArray<>>& SubmergedShapes = ParticleData.SubmergedShapes;
388 Объявляет — const FImplicitObject* WaterRootImplicit = WaterParticle->GetGeometry();
389 Объявляет — const EImplicitObjectType WaterShapeType = Chaos::Private::GetImplicitCollisionType(WaterParticle, WaterRootImplicit);
390 Объявляет — const FShapeInstanceArray& WaterShapeInstances = WaterParticle->ShapeInstances();
391 Объявляет — const FShapeInstance* WaterShapeInstance = WaterShapeInstances[0].Get();
394 Записывает в SubmergedVol значение 0.f
395 Записывает в SubmergedCoM значение FVec3::ZeroVector
398 Вызывает RootImplicit->VisitLeafObjects( [SubmergedParticle, ParticleIndex, &ShapeInstances, WaterShapeType, WaterShapeInstance, &ParticleWorldTransform, &WaterX, &WaterN, &NumSubdivisions, &MinVolume, &SubmergedShapes, &SubmergedVol, &SubmergedCoM] (const FImplicitObject* Implicit, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex) { const FAABB3 RelativeBounds = Implicit->CalculateTransformedBounds(RelativeTransform); const int32 ShapeIndex = (ShapeInstances.IsValidIndex(RootObjectIndex)) ? RootObjectIndex : 0; const FShapeInstance* ShapeInstance = ShapeInstances[ShapeIndex].Get(); const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(SubmergedParticle, Implicit); // If this shape pair doesn't pass a narrow phase test then skip it
			if (!ShapePairNarrowPhaseFilter(ShapeType, ShapeInstance, WaterShapeType, WaterShapeInstance))
			{
				return;
			}

			// If this shape has already been submerged, skip it to avoid double-counting
			// any buoyancy contributions.
			if (IsShapeSubmerged_Internal(SubmergedShapes, ParticleIndex, ObjectIndex))
			{
				return;
			}

			// Get the world-space bounds of shape A
			FRigidTransform3 ShapeWorldTransform = RelativeTransform * ParticleWorldTransform;
			FAABB3 LocalBox = Implicit->BoundingBox();
			if (const FImplicitSphere3* Sphere = Implicit->AsA<FImplicitSphere3>())
			{
				// If we have a sphere, ignore rotation because submerged volume is independent of rotation
				// and also we don't want to apply any torques on the wheel. // @todo(chaos): ComputeSubmergedBounds special case for spheres const FVec3 SphereCenter = ShapeWorldTransform.TransformPosition(FVec3(Sphere->GetCenterf())); const FVec3 SphereExtent = FVec3(Sphere->GetRadiusf()); LocalBox = FAABB3(-SphereExtent, SphereExtent); ShapeWorldTransform.SetTranslation(SphereCenter); ShapeWorldTransform.SetRotation(FRotationMatrix::MakeFromZ(WaterN).ToQuat()); } const FAABB3 WorldBox = LocalBox.TransformedAABB(ShapeWorldTransform); #if CHAOS_DEBUG_DRAW //if (bBuoyancyDebugDraw) //{ // Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox( // ShapeWorldTransform.TransformPosition(LocalBox.GetCenter()), // LocalBox.Extents() * .5f, // ShapeWorldTransform.GetRotation(), // FColor::Green, false, -1.f, SDPG_Foreground, 1.f); //} #endif // Get the world space position of the shape const FVec3 ShapePos = ShapeWorldTransform.GetTranslation(); // Get the projection of the shape position onto the water const FVec3 ShapeDiff = ShapePos - WaterX; const FVec3 ShapeSurfacePos = WaterX + ShapeDiff - (WaterN * FVec3::DotProduct(WaterN, ShapeDiff)); // Get the position and normal on the surface relative to the box const FVec3 ShapeSurfacePosLocal = ShapeWorldTransform.InverseTransformPosition(ShapeSurfacePos); const FVec3 SurfaceNormalLocal = ShapeWorldTransform.InverseTransformVector(WaterN); // Generate subdivided bounds list TArray<FAABB3> SubmergedBoxes; SubdivideBounds(LocalBox, NumSubdivisions, MinVolume, SubmergedBoxes); // Loop over every subdivision of the shape bounds, counting up submerged portions bool bSubmerged = false; for (const FAABB3& Box : SubmergedBoxes) { // Compute the portion of the object bounds that are submerged FAABB3 SubmergedBox; if (ComputeSubmergedBounds(ShapeSurfacePosLocal, SurfaceNormalLocal, Box, SubmergedBox)) { // At this point we know that the shape is submerged bSubmerged = true; // This bounds box is submerged. Compute it's volume and center of mass // in world space, and add those contributions to the submerged quantity. const FVec3 LeafSubmergedCoM = ShapeWorldTransform.TransformPosition(SubmergedBox.GetCenter()); const float LeafSubmergedVol = SubmergedBox.GetVolume(); SubmergedVol += LeafSubmergedVol; SubmergedCoM += LeafSubmergedCoM * LeafSubmergedVol; // Make sure the volume of the submerged portion never exceeds the total // volume of the leaf bounds const float LeafMaxVol = LocalBox.GetVolume() + UE_SMALL_NUMBER; ensureAlwaysMsgf(LeafSubmergedVol <= LeafMaxVol, TEXT("BuoyancyAlgorithms::ComputeSubmergedVolume: The volume of the submerged portion of the leaf bounds has somehow exceeded the volume of the overall leaf bounds.")); #if CHAOS_DEBUG_DRAW if (bBuoyancyDebugDraw) { //Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox( // ShapeWorldTransform.TransformPosition(SubmergedBox.GetCenter()), //SubmergedBox.Extents() * .5f, //ShapeWorldTransform.GetRotation(), //FColor::Red, false, -1.f, SDPG_Foreground, 1.f); } #endif } } if (bSubmerged) { SubmergeShape_Internal(SubmergedShapes, ParticleIndex, ObjectIndex); } })
506 Если (SubmergedVol > SMALL_NUMBER)
508   Обновляет SubmergedCoM операцией /= с SubmergedVol
509   Возвращает true
512 Возвращает false
```

<a id="sym-217563"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume::__anon600606de0602

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 401 · function

```
BuoyancyAlgorithms::ComputeSubmergedVolume::__anon600606de0602(const FImplicitObject* Implicit, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 401–504

```
399 Захват лямбды — [SubmergedParticle, ParticleIndex, &ShapeInstances, WaterShapeType, WaterShapeInstance, &ParticleWorldTransform, &WaterX, &WaterN, &NumSubdivisions, &MinVolume, &SubmergedShapes, &SubmergedVol, &SubmergedCoM]
402 Объявляет — const FAABB3 RelativeBounds = Implicit->CalculateTransformedBounds(RelativeTransform);
403 Объявляет — const int32 ShapeIndex = (ShapeInstances.IsValidIndex(RootObjectIndex)) ? RootObjectIndex : 0;
404 Объявляет — const FShapeInstance* ShapeInstance = ShapeInstances[ShapeIndex].Get();
405 Объявляет — const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(SubmergedParticle, Implicit);
408 Если (!ShapePairNarrowPhaseFilter(ShapeType, ShapeInstance, WaterShapeType, WaterShapeInstance))
410   Завершает вызов без значения
415 Если (IsShapeSubmerged_Internal(SubmergedShapes, ParticleIndex, ObjectIndex))
417   Завершает вызов без значения
421 Объявляет — FRigidTransform3 ShapeWorldTransform = RelativeTransform * ParticleWorldTransform;
422 Объявляет — FAABB3 LocalBox = Implicit->BoundingBox();
423 Если (const FImplicitSphere3* Sphere = Implicit->AsA<FImplicitSphere3>())
428   Объявляет — const FVec3 SphereCenter = ShapeWorldTransform.TransformPosition(FVec3(Sphere->GetCenterf()));
429   Объявляет — const FVec3 SphereExtent = FVec3(Sphere->GetRadiusf());
430   Записывает в LocalBox значение FAABB3(-SphereExtent, SphereExtent)
431   Вызывает ShapeWorldTransform.SetTranslation(SphereCenter)
432   Вызывает ShapeWorldTransform.SetRotation(FRotationMatrix::MakeFromZ(WaterN).ToQuat())
434 Объявляет — const FAABB3 WorldBox = LocalBox.TransformedAABB(ShapeWorldTransform);
436 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
448 Объявляет — const FVec3 ShapePos = ShapeWorldTransform.GetTranslation();
451 Объявляет — const FVec3 ShapeDiff = ShapePos - WaterX;
452 Объявляет — const FVec3 ShapeSurfacePos = WaterX + ShapeDiff - (WaterN * FVec3::DotProduct(WaterN, ShapeDiff));
455 Объявляет — const FVec3 ShapeSurfacePosLocal = ShapeWorldTransform.InverseTransformPosition(ShapeSurfacePos);
456 Объявляет — const FVec3 SurfaceNormalLocal = ShapeWorldTransform.InverseTransformVector(WaterN);
459 Объявляет — TArray<FAABB3> SubmergedBoxes;
460 Вызывает SubdivideBounds(LocalBox, NumSubdivisions, MinVolume, SubmergedBoxes)
463 Объявляет — bool bSubmerged = false;
464 Перебор — for (const FAABB3& Box : SubmergedBoxes)
467   Объявляет — FAABB3 SubmergedBox;
468   Если (ComputeSubmergedBounds(ShapeSurfacePosLocal, SurfaceNormalLocal, Box, SubmergedBox))
471     Записывает в bSubmerged значение true
475     Объявляет — const FVec3 LeafSubmergedCoM = ShapeWorldTransform.TransformPosition(SubmergedBox.GetCenter());
476     Объявляет — const float LeafSubmergedVol = SubmergedBox.GetVolume();
477     Обновляет SubmergedVol операцией += с LeafSubmergedVol
478     Обновляет SubmergedCoM операцией += с LeafSubmergedCoM * LeafSubmergedVol
482     Объявляет — const float LeafMaxVol = LocalBox.GetVolume() + UE_SMALL_NUMBER;
483     Вызывает ensureAlwaysMsgf(LeafSubmergedVol <= LeafMaxVol, TEXT("BuoyancyAlgorithms::ComputeSubmergedVolume: The volume of the submerged portion of the leaf bounds has somehow exceeded the volume of the overall leaf bounds."))
487     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
488       Если (bBuoyancyDebugDraw)
500 Если (bSubmerged)
502   Вызывает SubmergeShape_Internal(SubmergedShapes, ParticleIndex, ObjectIndex)
```

<a id="sym-217564"></a>

## BuoyancyAlgorithms::ComputeSubmergedBounds

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 515 · function

```
bool BuoyancyAlgorithms::ComputeSubmergedBounds(const FVector & SurfacePoint,const FVector & SurfaceNormal,const FAABB3 & RigidBox,FAABB3 & OutSubmergedBounds)
```

AST с фрагментами · строки 515–586

```
517 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedBounds)
521 Объявляет — static constexpr uint8 SubmergedVerticesMax = 10;
522 Объявляет — FVec3 SubmergedVertices[SubmergedVerticesMax];
523 Объявляет — uint8 SubmergedVerticesNum = 0;
527 Объявляет — FVec3 Vertices[8];
528 Цикл — for (int32 VertexIndex = 0; VertexIndex < 8; ++VertexIndex)
530   Объявляет — FVec3& Vertex = Vertices[VertexIndex];
531   Записывает в Vertex значение RigidBox.GetVertex(VertexIndex)
532   Объявляет — const float Depth = SurfaceNormal.Dot(SurfacePoint - Vertex);
533   Если (Depth > SMALL_NUMBER)
535     Записывает в SubmergedVertices[SubmergedVerticesNum++] значение Vertex
540 Если (SubmergedVerticesNum == 0)
542   Возвращает false
546 Если (SubmergedVerticesNum == 8)
548   Записывает в OutSubmergedBounds значение RigidBox
549   Возвращает true
554 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < 12; ++EdgeIndex)
556   Объявляет — const FAABBEdge Edge = RigidBox.GetEdge(EdgeIndex);
557   Объявляет — const FVec3 Vert0 = Vertices[Edge.VertexIndex0];
558   Объявляет — const FVec3 Vert1 = Vertices[Edge.VertexIndex1];
559   Объявляет — const float Depth0 = SurfaceNormal.Dot(SurfacePoint - Vert0);
560   Объявляет — const float Depth1 = SurfaceNormal.Dot(SurfacePoint - Vert1);
561   Объявляет — const bool bSubmerged0 = (Depth0 > SMALL_NUMBER);
562   Объявляет — const bool bSubmerged1 = (Depth1 > SMALL_NUMBER);
563   Если (bSubmerged0 ^ bSubmerged1)
565     Объявляет — const float DepthDiff = Depth0 - Depth1;
566     Объявляет — const float DepthAlpha = Depth0 / DepthDiff;
567     Объявляет — const FVec3 SurfaceVertex = FMath::Lerp(Vert0, Vert1, DepthAlpha);
568     Записывает в SubmergedVertices[SubmergedVerticesNum++] значение SurfaceVertex
572     Если (SubmergedVerticesNum == SubmergedVerticesMax)
574       Выходит из ближайшего цикла или switch — break;
580 Записывает в OutSubmergedBounds значение FAABB3(SubmergedVertices[0], SubmergedVertices[0])
581 Цикл — for (uint8 VertexIndex = 1; VertexIndex < SubmergedVerticesNum; ++VertexIndex)
583   Вызывает OutSubmergedBounds.GrowToInclude(SubmergedVertices[VertexIndex])
585 Возвращает true
```

<a id="sym-217565"></a>

## BuoyancyAlgorithms::SubdivideBounds

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 589 · function

```
bool BuoyancyAlgorithms::SubdivideBounds(const FAABB3 & Bounds,int32 NumSubdivisions,const float MinVolume,TArray<FAABB3> & OutBounds)
```

AST с фрагментами · строки 589–636

```
591 Обновляет SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_SubdivideBounds) операцией // Initialize bounds to an array of just the original bounds; OutBounds = с TArray<FAABB3>{ Bounds }
597 Объявляет — const float Volume = Bounds.GetVolume();
598 Если (Volume < SMALL_NUMBER || Volume <= MinVolume)
600   Возвращает false
612 Объявляет — const int32 MaxNumSubdivisions = int32(-(1.f/3.f) * FMath::Log2(MinVolume / Volume));
613 Записывает в NumSubdivisions значение FMath::Min(MaxNumSubdivisions, NumSubdivisions)
616 Если (NumSubdivisions > 0)
620   Объявляет — const int32 NumBounds = (int32)FMath::Pow(8.f, NumSubdivisions);
621   Вызывает OutBounds.SetNum(NumBounds)
622   Объявляет — FAABB3* BoundsPtr = OutBounds.GetData();
625   Вызывает SubdivideBounds_Internal(Bounds, NumSubdivisions, &BoundsPtr)
628   Объявляет — const FAABB3* BoundsPtrMax = OutBounds.GetData() + NumBounds;
629   Вызывает ensureAlways(BoundsPtr == BoundsPtrMax)
632   Возвращает true
635 Возвращает false
```

<a id="sym-217566"></a>

## BuoyancyAlgorithms::ComputeBuoyantForce

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 638 · function

```
bool BuoyancyAlgorithms::ComputeBuoyantForce(const FPBDRigidParticleHandle * RigidParticle,const float DeltaSeconds,const float WaterDensity,const float WaterDrag,const FVec3 & GravityAccelVec,const FVec3 & SubmergedCoM,const float SubmergedVol,const FVec3 & WaterVel,const FVec3 & WaterN,FVec3 & OutDeltaV,FVec3 & OutDeltaW)
```

AST с фрагментами · строки 638–704

```
640 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeBuoyantForces) // NOTE: We assume gravity is -Z for perf... If we want to support buoyancy for // weird gravity setups, this is where we'd have to fix it up. const
644 Объявляет — FVec3 GravityDir = FVec3::DownVector;
645 Объявляет — const float GravityAccel = FVec3::DotProduct(GravityDir, GravityAccelVec);
652 Объявляет — const float BuoyantForce = WaterDensity * SubmergedVol * GravityAccel;
658 Если (BuoyantForce < SMALL_NUMBER)
660   Возвращает false
664 Объявляет — FConstGenericParticleHandle RigidGeneric(RigidParticle);
667 Объявляет — const FVec3 WorldCoM = RigidGeneric->PCom();
668 Объявляет — const FVec3 CoMDiff = SubmergedCoM - WorldCoM;
669 Объявляет — const FMatrix33 WorldInvI = Chaos::Utilities::ComputeWorldSpaceInertia(RigidGeneric->RCom(), RigidGeneric->ConditionedInvI());
672 Объявляет — FVec3 WorldForce;
673 Записывает в WorldForce значение WaterN * BuoyantForce
675 Объявляет — const FVec3 WorldTorque = Chaos::FVec3::CrossProduct(CoMDiff, WorldForce);
678 Объявляет — const FVec3 LinearAccel = RigidGeneric->InvM() * WorldForce;
679 Объявляет — const FVec3 AngularAccel = WorldInvI * WorldTorque;
682 Записывает в OutDeltaV значение LinearAccel * DeltaSeconds
683 Записывает в OutDeltaW значение AngularAccel * DeltaSeconds
687 Объявляет — const FVec3 SubmergedV = RigidParticle->GetV() + FVec3::CrossProduct(RigidParticle->GetW(), CoMDiff);
688 Объявляет — const FVec3 RelativeV = SubmergedV - WaterVel;
696 Объявляет — const float DragFactor = FMath::Max(0.f, 1.f - (WaterDrag * DeltaSeconds));
699 Записывает в OutDeltaV значение (DragFactor * OutDeltaV) + (DragFactor - 1.f) * RelativeV
700 Записывает в OutDeltaW значение (DragFactor * OutDeltaW) + (DragFactor - 1.f) * RigidParticle->GetW()
703 Возвращает true
```

<a id="sym-217567"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 707 · function

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(FBuoyancyParticleData & ParticleData,const Chaos::FGeometryParticleHandle * SubmergedParticle,const FGeometryParticleHandle * WaterParticle,TSharedPtr<SamplerType> WaterSampler,const Chaos::FPBDRigidsEvolution & Evolution,const float DeltaSeconds,const float WaterDensity,const float WaterDrag,const float WaterLift,float & OutTotalParticleVol,float & OutTotalSubmergedVol,Chaos::FVec3 & OutTotalSubmergedCoM,Chaos::FVec3 & OutTotalDragForce,Chaos::FVec3 & OutTotalDragTorque,Chaos::FVec3 & OutTotalBuoyancyForce,Chaos::FVec3 & OutTotalBuoyancyTorque)
```

AST с фрагментами · строки 707–883

```
715 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForParticle)
718 Записывает в OutTotalParticleVol значение 0.f
719 Записывает в OutTotalSubmergedVol значение 0.f
720 Записывает в OutTotalSubmergedCoM значение FVec3::ZeroVector
721 Записывает в OutTotalDragForce значение FVec3::ZeroVector
722 Записывает в OutTotalDragTorque значение FVec3::ZeroVector
723 Записывает в OutTotalBuoyancyForce значение FVec3::ZeroVector
724 Записывает в OutTotalBuoyancyTorque значение FVec3::ZeroVector
727 Объявляет — const FImplicitObject* RootImplicit = SubmergedParticle->GetGeometry();
728 Объявляет — const FShapeInstanceArray& ShapeInstances = SubmergedParticle->ShapeInstances();
729 Объявляет — const FConstGenericParticleHandle SubmergedGeneric = SubmergedParticle;
730 Объявляет — const FRigidTransform3 ParticleWorldTransform = SubmergedGeneric->GetTransformPQ();
731 Объявляет — const int32 ParticleIndex = ParticleData.GetIndex(*SubmergedParticle);
732 Объявляет — TSparseArray<TBitArray<>>& SubmergedShapes = ParticleData.SubmergedShapes;
735 Объявляет — const FImplicitObject* WaterRootImplicit = WaterParticle->GetGeometry();
736 Объявляет — const EImplicitObjectType WaterShapeType = Chaos::Private::GetImplicitCollisionType(WaterParticle, WaterRootImplicit);
737 Объявляет — const FShapeInstanceArray& WaterShapeInstances = WaterParticle->ShapeInstances();
738 Объявляет — const FShapeInstance* WaterShapeInstance = WaterShapeInstances[0].Get();
740 Вызывает WaterSampler->InitializeForSubmersion()
744 Объявляет — const FRealSingle ParticleVol = ComputeParticleVolume(Evolution, SubmergedParticle);
745 Объявляет — FRealSingle ShapeVolBBox, ShapeVolGeom;
746 Вызывает ComputeShapeVolumes(SubmergedParticle, ShapeVolBBox, ShapeVolGeom)
749 Вызывает RootImplicit->VisitLeafObjects( [&Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, SubmergedParticle, &WaterSampler, ParticleVol, ShapeVolBBox, ShapeVolGeom, ParticleIndex, &ShapeInstances, WaterShapeType, WaterShapeInstance, &ParticleWorldTransform, &SubmergedShapes, &OutTotalSubmergedVol, &OutTotalSubmergedCoM, &OutTotalDragForce, &OutTotalDragTorque, &OutTotalBuoyancyForce, &OutTotalBuoyancyTorque] (const FImplicitObject* Implicit, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex) { const int32 ShapeIndex = (ShapeInstances.IsValidIndex(RootObjectIndex)) ? RootObjectIndex : 0; const FShapeInstance* ShapeInstance = ShapeInstances[ShapeIndex].Get(); const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(SubmergedParticle, Implicit); // If this shape pair doesn't pass a narrow phase test then skip it
				if (!ShapePairNarrowPhaseFilter(ShapeType, ShapeInstance, WaterShapeType, WaterShapeInstance))
				{
					return;
				}

				// If this shape has already been submerged, skip it to avoid double-counting
				// any buoyancy contributions.
				if (IsShapeSubmerged_Internal(SubmergedShapes, ParticleIndex, ObjectIndex))
				{
					return;
				}
				
				float OutSubmergedVol;
				FVec3 OutSubmergedCoM;
				FVec3 OutForce, OutTorque;
				FVec3 OutBuoyancyForce, OutBuoyancyTorque;				

				// Get the world-space bounds of shape A
				FRigidTransform3 ShapeWorldTransform = RelativeTransform * ParticleWorldTransform;
				FRigidTransform3 ShapeWorldTransformScaled = ShapeWorldTransform;

				const FConvex* Convex = nullptr;
				
				FAABB3 LocalBox = Implicit->BoundingBox();

				// Get the world-space bounds of shape A					
				if (const FImplicitSphere3* Sphere = Implicit->AsA<FImplicitSphere3>())
				{
					// If we have a sphere, ignore rotation because submerged volume is independent of rotation
					// and also we don't want to apply any torques on the wheel. const FVec3 SphereCenter = ShapeWorldTransform.TransformPosition(FVec3(Sphere->GetCenterf())); const FVec3 SphereExtent = FVec3(Sphere->GetRadiusf()); LocalBox = FAABB3(-SphereExtent, SphereExtent); ShapeWorldTransform.SetTranslation(SphereCenter); // #todo(dmp): at this point, we haven't figured out the water normal so we use up vector for now FVec3 TmpWaterN = { 0.f, 0.f, 1.f }; ShapeWorldTransform.SetRotation(FRotationMatrix::MakeFromZ(TmpWaterN).ToQuat()); } else if (const FConvex* TheConvex = Implicit->AsA<FConvex>()) { Convex = TheConvex; } else if (const TImplicitObjectScaled<FConvex>* ScaledObject = TImplicitObjectScaled<FConvex>::AsScaled(*Implicit)) { Convex = ScaledObject->GetUnscaledObject(); if (Convex != nullptr) { FRigidTransform3 RelativeTransformTmp = RelativeTransform; RelativeTransformTmp.SetScale3D(RelativeTransform.GetScale3D() * ScaledObject->GetScale()); ShapeWorldTransformScaled = RelativeTransformTmp * ParticleWorldTransform; } } else if (const TImplicitObjectInstanced<FConvex>* InstancedObject = TImplicitObjectInstanced<FConvex>::AsInstanced(*Implicit)) { Convex = InstancedObject->Object(); } // We support convex and boxes separately with the same buoyancy algorithm. // Convex uses geometric volume for scaling (submerged vol computed against real geometry). // Box uses bounding box volume (spheres/other shapes are boxified for submersion). if (Convex && !bBuoyancyAlgorithmsUseConvexAsBox) { FBuoyancyConvexShape ConvexShapeQuery(Convex); ConvexShapeQuery.Initialize(); ComputeSubmergedVolumeAndForcesForShape<FBuoyancyConvexShape, SamplerType>(SubmergedParticle, ConvexShapeQuery, Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, ParticleVol, ShapeVolGeom, ShapeWorldTransformScaled, WaterSampler, OutSubmergedVol, OutSubmergedCoM, OutForce, OutTorque, OutBuoyancyForce, OutBuoyancyTorque); } else { FBuoyancyBoxShape BoxShapeQuery(LocalBox); BoxShapeQuery.Initialize(); ComputeSubmergedVolumeAndForcesForShape<FBuoyancyBoxShape, SamplerType>(SubmergedParticle, BoxShapeQuery, Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, ParticleVol, ShapeVolBBox, ShapeWorldTransform, WaterSampler, OutSubmergedVol, OutSubmergedCoM, OutForce, OutTorque, OutBuoyancyForce, OutBuoyancyTorque); } #if CHAOS_DEBUG_DRAW if (bBuoyancyDebugDraw) { Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox( ShapeWorldTransform.TransformPosition(LocalBox.GetCenter()), LocalBox.Extents() * .5f, ShapeWorldTransform.GetRotation(), FColor::Red, false, -1.f, SDPG_Foreground, 3.f); } #endif // mark the shape as submerged if (OutSubmergedVol > SMALL_NUMBER) { OutTotalDragForce += OutForce; OutTotalDragTorque += OutTorque; OutTotalSubmergedCoM += OutSubmergedCoM * OutSubmergedVol; OutTotalSubmergedVol += OutSubmergedVol; OutTotalBuoyancyForce += OutBuoyancyForce; OutTotalBuoyancyTorque += OutBuoyancyTorque; SubmergeShape_Internal(SubmergedShapes, ParticleIndex, ObjectIndex); } })
877 Если (OutTotalSubmergedVol > UE_SMALL_NUMBER)
879   Обновляет OutTotalSubmergedCoM операцией /= с OutTotalSubmergedVol
882 Записывает в OutTotalParticleVol значение ParticleVol
```

<a id="sym-217568"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle::__anon600606de0702

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 756 · function

```
BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle::__anon600606de0702(const FImplicitObject* Implicit, const FRigidTransform3& RelativeTransform, const int32 RootObjectIndex, const int32 ObjectIndex, const int32 LeafObjectIndex)
```

Лямбда AST · строки 756–874

```
750 Захват лямбды — [&Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, SubmergedParticle, &WaterSampler, ParticleVol, ShapeVolBBox, ShapeVolGeom, ParticleIndex, &ShapeInstances, WaterShapeType, WaterShapeInstance, &ParticleWorldTransform, &SubmergedShapes, &OutTotalSubmergedVol, &OutTotalSubmergedCoM, &OutTotalDragForce, &OutTotalDragTorque, &OutTotalBuoyancyForce, &OutTotalBuoyancyTorque]
757 Объявляет — const int32 ShapeIndex = (ShapeInstances.IsValidIndex(RootObjectIndex)) ? RootObjectIndex : 0;
758 Объявляет — const FShapeInstance* ShapeInstance = ShapeInstances[ShapeIndex].Get();
759 Объявляет — const EImplicitObjectType ShapeType = Chaos::Private::GetImplicitCollisionType(SubmergedParticle, Implicit);
762 Если (!ShapePairNarrowPhaseFilter(ShapeType, ShapeInstance, WaterShapeType, WaterShapeInstance))
764   Завершает вызов без значения
769 Если (IsShapeSubmerged_Internal(SubmergedShapes, ParticleIndex, ObjectIndex))
771   Завершает вызов без значения
774 Объявляет — float OutSubmergedVol;
775 Объявляет — FVec3 OutSubmergedCoM;
776 Объявляет — FVec3 OutForce, OutTorque;
777 Объявляет — FVec3 OutBuoyancyForce, OutBuoyancyTorque;
780 Объявляет — FRigidTransform3 ShapeWorldTransform = RelativeTransform * ParticleWorldTransform;
781 Объявляет — FRigidTransform3 ShapeWorldTransformScaled = ShapeWorldTransform;
783 Объявляет — const FConvex* Convex = nullptr;
785 Объявляет — FAABB3 LocalBox = Implicit->BoundingBox();
788 Если (const FImplicitSphere3* Sphere = Implicit->AsA<FImplicitSphere3>())
792   Объявляет — const FVec3 SphereCenter = ShapeWorldTransform.TransformPosition(FVec3(Sphere->GetCenterf()));
793   Объявляет — const FVec3 SphereExtent = FVec3(Sphere->GetRadiusf());
795   Записывает в LocalBox значение FAABB3(-SphereExtent, SphereExtent)
796   Вызывает ShapeWorldTransform.SetTranslation(SphereCenter)
799   Объявляет — FVec3 TmpWaterN = { 0.f, 0.f, 1.f };
800   Вызывает ShapeWorldTransform.SetRotation(FRotationMatrix::MakeFromZ(TmpWaterN).ToQuat())
802 Иначе
802   Если (const FConvex* TheConvex = Implicit->AsA<FConvex>())
804     Записывает в Convex значение TheConvex
806   Иначе
806     Если (const TImplicitObjectScaled<FConvex>* ScaledObject = TImplicitObjectScaled<FConvex>::AsScaled(*Implicit))
808       Записывает в Convex значение ScaledObject->GetUnscaledObject()
810       Если (Convex != nullptr)
812         Объявляет — FRigidTransform3 RelativeTransformTmp = RelativeTransform;
813         Вызывает RelativeTransformTmp.SetScale3D(RelativeTransform.GetScale3D() * ScaledObject->GetScale())
815         Записывает в ShapeWorldTransformScaled значение RelativeTransformTmp * ParticleWorldTransform
818     Иначе
818       Если (const TImplicitObjectInstanced<FConvex>* InstancedObject = TImplicitObjectInstanced<FConvex>::AsInstanced(*Implicit))
820         Записывает в Convex значение InstancedObject->Object()
826 Если (Convex && !bBuoyancyAlgorithmsUseConvexAsBox)
828   Объявляет — FBuoyancyConvexShape ConvexShapeQuery(Convex);
829   Вызывает ConvexShapeQuery.Initialize()
831   Вызывает ComputeSubmergedVolumeAndForcesForShape<FBuoyancyConvexShape, SamplerType>(SubmergedParticle, ConvexShapeQuery, Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, ParticleVol, ShapeVolGeom, ShapeWorldTransformScaled, WaterSampler, OutSubmergedVol, OutSubmergedCoM, OutForce, OutTorque, OutBuoyancyForce, OutBuoyancyTorque)
837 Иначе
839   Объявляет — FBuoyancyBoxShape BoxShapeQuery(LocalBox);
840   Вызывает BoxShapeQuery.Initialize()
842   Вызывает ComputeSubmergedVolumeAndForcesForShape<FBuoyancyBoxShape, SamplerType>(SubmergedParticle, BoxShapeQuery, Evolution, DeltaSeconds, WaterDensity, WaterDrag, WaterLift, ParticleVol, ShapeVolBBox, ShapeWorldTransform, WaterSampler, OutSubmergedVol, OutSubmergedCoM, OutForce, OutTorque, OutBuoyancyForce, OutBuoyancyTorque)
849 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
850   Если (bBuoyancyDebugDraw)
852     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox( ShapeWorldTransform.TransformPosition(LocalBox.GetCenter()), LocalBox.Extents() * .5f, ShapeWorldTransform.GetRotation(), FColor::Red, false, -1.f, SDPG_Foreground, 3.f)
861 Если (OutSubmergedVol > SMALL_NUMBER)
863   Обновляет OutTotalDragForce операцией += с OutForce
864   Обновляет OutTotalDragTorque операцией += с OutTorque
865   Обновляет OutTotalSubmergedCoM операцией += с OutSubmergedCoM * OutSubmergedVol
867   Обновляет OutTotalSubmergedVol операцией += с OutSubmergedVol
869   Обновляет OutTotalBuoyancyForce операцией += с OutBuoyancyForce
870   Обновляет OutTotalBuoyancyTorque операцией += с OutBuoyancyTorque
872   Вызывает SubmergeShape_Internal(SubmergedShapes, ParticleIndex, ObjectIndex)
```

<a id="sym-217569"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 886 · prototype

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(FBuoyancyParticleData &,const Chaos::FGeometryParticleHandle *,const Chaos::FGeometryParticleHandle *,TSharedPtr<FBuoyancyConstantSplineSampler>,const Chaos::FPBDRigidsEvolution &,const float,const float,const float,const float,float &,float &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &)
```

Употребления имени в той же области · [строка 1325](symbols-0218.md#sym-217632)

Комментарий исходника

```
forward declaration of usage
```

<a id="sym-217570"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 892 · prototype

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(FBuoyancyParticleData &,const Chaos::FGeometryParticleHandle *,const Chaos::FGeometryParticleHandle *,TSharedPtr<FBuoyancyShallowWaterSampler>,const Chaos::FPBDRigidsEvolution &,const float,const float,const float,const float,float &,float &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1325](symbols-0218.md#sym-217632)

<a id="sym-217571"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 898 · prototype

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(FBuoyancyParticleData &,const Chaos::FGeometryParticleHandle *,const Chaos::FGeometryParticleHandle *,TSharedPtr<FBuoyancyConstantSplineWithWavesSampler>,const Chaos::FPBDRigidsEvolution &,const float,const float,const float,const float,float &,float &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &,Chaos::FVec3 &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1325](symbols-0218.md#sym-217632)

<a id="sym-217572"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForShape

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 905 · function

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForShape(const Chaos::FGeometryParticleHandle * SubmergedParticle,const ShapeType & ShapeQuery,const Chaos::FPBDRigidsEvolution & Evolution,float DeltaSeconds,const float WaterDensity,const float WaterDrag,const float WaterLift,const float ParticleVol,const float ShapeVol,const Chaos::FRigidTransform3 & ShapeWorldTransform,TSharedPtr<SamplerType> WaterSampler,float & OutSubmergedVol,Chaos::FVec3 & OutSubmergedCoM,Chaos::FVec3 & OutForce,Chaos::FVec3 & OutTorque,Chaos::FVec3 & OutBuoyancyForce,Chaos::FVec3 & OutBuoyancyTorque)
```

AST с фрагментами · строки 905–1245

```
913 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForShape) const
915 Объявляет — FConstGenericParticleHandle SubmergedGeneric = SubmergedParticle;
916 Объявляет — const FPBDRigidParticleHandle* RigidParticle = SubmergedParticle->CastToRigidParticle();
919 Объявляет — Chaos::FVec3 ShapeWaterP = FVec3::ZeroVector;
920 Объявляет — Chaos::FVec3 ShapeWaterN = FVec3(0.f, 0.f, 1.f);
923 Записывает в OutSubmergedVol значение 0.f
924 Записывает в OutSubmergedCoM значение FVec3::ZeroVector
927 Записывает в OutForce значение FVec3::ZeroVector
928 Записывает в OutTorque значение FVec3::ZeroVector
930 Объявляет — float SubmergedCOMTotalWeight = 0.f;
933 Если (WaterSampler->UsePerShapeWaterPlane())
935   Объявляет — const FVector WorldBoxCenter = ShapeWorldTransform.TransformPosition(ShapeQuery.GetCenter());
938   Объявляет — FVector CenterVelocity;
939   Объявляет — float CenterHeight;
940   Объявляет — float CenterDepth;
941   Вызывает WaterSampler->SampleWaterAtPosition(WorldBoxCenter, CenterVelocity, CenterHeight, CenterDepth)
944   Если (CenterDepth < SMALL_NUMBER)
946     Завершает вызов без значения
949   Записывает в ShapeWaterP значение WorldBoxCenter
950   Записывает в ShapeWaterP.Z значение CenterHeight
952 Иначе
954   Записывает в ShapeWaterP значение WaterSampler->GetClosestWaterPointToParticle()
959 Записывает в ShapeWaterN значение WaterSampler->SampleNormalAtPosition(ShapeWaterP)
961 Объявляет — TArray<FVector, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> WorldVertexPosition;
962 Объявляет — TArray<bool, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> VertexIsUnderwater;
964 Объявляет — const int32 TotalNumVertices = ShapeQuery.NumVertices();
966 Вызывает WorldVertexPosition.AddUninitialized(TotalNumVertices)
967 Вызывает VertexIsUnderwater.AddUninitialized(TotalNumVertices)
972 Объявляет — FVector InteriorRefPoint = FVector::ZeroVector;
973 Объявляет — int32 InteriorRefPointCount = 0;
977 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForShape_ComputeWorld)
978 Цикл — for (int32 i = 0; i < TotalNumVertices; ++i)
981   Объявляет — const FVector CurrWorldVertexPosition = ShapeWorldTransform.TransformPosition(ShapeQuery.GetVertex(i));
982   Записывает в WorldVertexPosition[i] значение CurrWorldVertexPosition
984   Если ((CurrWorldVertexPosition - ShapeWaterP).Dot(ShapeWaterN) < SMALL_NUMBER)
986     Записывает в VertexIsUnderwater[i] значение true
987     Обновляет InteriorRefPoint операцией += с WorldVertexPosition[i]
988     Операция — InteriorRefPointCount++
990   Иначе
992     Записывает в VertexIsUnderwater[i] значение false
998 Если (InteriorRefPointCount == 0)
1000   Завершает вызов без значения
1004 Объявляет — FVector IntersectionCenter;
1007 Объявляет — TArray<FVector, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> OrderedIntersectionPoints;
1009 Объявляет — const int32 NumEdges = ShapeQuery.NumEdges();
1010 Объявляет — const int32 MaxBoxPlaneIntersectionsPoints = ShapeQuery.NumMaxIntersectionsPoints();
1012 Объявляет — TArray<FVector, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxEdgesPerShape>> EdgeIntersectionPoints;
1013 Вызывает EdgeIntersectionPoints.AddUninitialized(NumEdges)
1015 Вызывает OrderedIntersectionPoints.AddUninitialized(MaxBoxPlaneIntersectionsPoints)
1017 Объявляет — int32 NumIntersectionPoints;
1018 Вызывает BuoyancyAlgorithms::FindAllIntersectionPoints<ShapeType>(ShapeWaterP, ShapeWaterN, ShapeQuery, WorldVertexPosition, VertexIsUnderwater, EdgeIntersectionPoints, NumIntersectionPoints, OrderedIntersectionPoints, IntersectionCenter)
1023 Обновляет InteriorRefPoint операцией += с IntersectionCenter * NumIntersectionPoints
1024 Обновляет InteriorRefPointCount операцией += с NumIntersectionPoints
1025 Обновляет InteriorRefPoint операцией /= с InteriorRefPointCount
1027 Объявляет — const FVec3 WorldCoM = SubmergedGeneric->PCom();
1030 Объявляет — const FVec3 ParticleV = RigidParticle->GetV();
1031 Объявляет — const FVec3 ParticleW = RigidParticle->GetW();
1034 Объявляет — TArray<FVector, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxSubmergedFaceVertices>> SubmergedFaceVertices;
1037 Объявляет — const int32 NumFaces = ShapeQuery.NumFaces();
1038 Цикл — for (int32 FaceIdx = 0; FaceIdx < NumFaces; ++FaceIdx)
1040   Ветка препроцессора — #if BUOYANCY_INNER_LOOP_STATS
1041     Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForShape_FindFaceVerticesBelowWater)
1047   Объявляет — const int32 NumVerticesForFace = ShapeQuery.NumFaceVertices(FaceIdx);
1049   Объявляет — bool bFaceHasUnderwaterVertex = false;
1050   Цикл — for (int32 i = 0; i < NumVerticesForFace; ++i)
1052     Если (VertexIsUnderwater[ShapeQuery.GetFaceVertex(FaceIdx, i)])
1054       Записывает в bFaceHasUnderwaterVertex значение true
1055       Выходит из ближайшего цикла или switch — break;
1058   Если (!bFaceHasUnderwaterVertex)
1060     Переходит к следующей итерации — continue;
1064   Объявляет — FVector SubmergedFaceCenter = FVector::ZeroVector;
1065   Вызывает SubmergedFaceVertices.Reset()
1067   Цикл — for (int32 i = 0; i < NumVerticesForFace; ++i)
1072     Объявляет — const int32 CurrEdgeIdx = ShapeQuery.GetFaceEdge(FaceIdx, i);
1075     Если (CurrEdgeIdx >= 0 && CurrEdgeIdx < EdgeIntersectionPoints.Num())
1077       Объявляет — const FVector& EdgeIntersection = EdgeIntersectionPoints[CurrEdgeIdx];
1078       Если (EdgeIntersection.X != TNumericLimits<float>::Max())
1080         Вызывает SubmergedFaceVertices.Add(EdgeIntersection)
1081         Обновляет SubmergedFaceCenter операцией += с EdgeIntersection
1086     Объявляет — const int32 Edge1Idx = ShapeQuery.GetFaceVertex(FaceIdx, (i + 1) % NumVerticesForFace);
1089     Если (VertexIsUnderwater[Edge1Idx])
1091       Объявляет — const FVector& V1 = WorldVertexPosition[Edge1Idx];
1093       Вызывает SubmergedFaceVertices.Add(V1)
1094       Обновляет SubmergedFaceCenter операцией += с V1
1098   Объявляет — const int32 NumSubmergedFaceVertices = SubmergedFaceVertices.Num();
1101   Если (NumSubmergedFaceVertices > 0)
1103     Ветка препроцессора — #if BUOYANCY_INNER_LOOP_STATS
1104       Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForShape_ComputeFaceForces)
1107     Обновляет SubmergedFaceCenter операцией /= с NumSubmergedFaceVertices
1111     Цикл — for (int32 i = 0; i < NumSubmergedFaceVertices; i++)
1113       Объявляет — const FVector &V0 = SubmergedFaceVertices[i];
1114       Объявляет — const FVector &V1 = SubmergedFaceVertices[(i + 1) % NumSubmergedFaceVertices];
1115       Объявляет — const FVector &V2 = SubmergedFaceCenter;
1117       Объявляет — FVector TriBaryCenter;
1118       Объявляет — float TriArea;
1119       Объявляет — float TetVolume;
1120       Объявляет — FVector TriNormal;
1121       Вызывает BuoyancyAlgorithms::ComputeTriangleAreaAndVolume(V0, V1, V2, InteriorRefPoint, TriBaryCenter, TriNormal, TriArea, TetVolume)
1123       Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1124         Если (bBuoyancyDebugDraw)
1126           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V0, V1, FColor::Orange, false, -1.f, 0, 1.f)
1127           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V1, V2, FColor::Orange, false, -1.f, 0, 1.f)
1128           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V2, V0, FColor::Orange, false, -1.f, 0, 1.f)
1133       Если (TriArea < SMALL_NUMBER)
1135         Переходит к следующей итерации — continue;
1138       Обновляет OutSubmergedCoM операцией += с TriBaryCenter * TriArea
1139       Обновляет SubmergedCOMTotalWeight операцией += с TriArea
1140       Обновляет OutSubmergedVol операцией += с TetVolume
1149       Объявляет — FVector CurrWaterVelocity;
1151       Ветка препроцессора — #if BUOYANCY_INNER_LOOP_STATS
1152         Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeSubmergedVolumeAndForcesForShape_SampleVelocity)
1154       Записывает в CurrWaterVelocity значение WaterSampler->SampleVelocityAtPosition(TriBaryCenter)
1157       Объявляет — FVector TotalWorldForce;
1158       Объявляет — FVector TotalWorldTorque;
1160       Вызывает BuoyancyAlgorithms::ComputeFluidForceForTriangle( WaterDrag, WaterLift, WaterDensity, DeltaSeconds, ParticleV, ParticleW, WorldCoM, TriBaryCenter, TriNormal, TriArea, TetVolume, CurrWaterVelocity, ShapeWaterP, ShapeWaterN, TotalWorldForce, TotalWorldTorque)
1164       Обновляет OutForce операцией += с TotalWorldForce
1165       Обновляет OutTorque операцией += с TotalWorldTorque
1167       Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1168         Если (bBuoyancyDebugDraw)
1170           Объявляет — FVector CurrWaterVelocityViz = CurrWaterVelocity;
1171           Вызывает CurrWaterVelocityViz.Normalize()
1172           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(TriBaryCenter, TriBaryCenter + CurrWaterVelocityViz * 20, 20, FColor::Red, false, -1.f, -1, 2.f)
1173           Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(TriBaryCenter, TriBaryCenter + TotalWorldForce * .000025, 20, FColor::Green, false, -1.f, -1, 2.f)
1183 Объявляет — int32 NumUniqueIntersectionPoints = OrderedIntersectionPoints.Num();
1184 Цикл — for (int32 i = 0; i < NumUniqueIntersectionPoints; i++)
1186   Объявляет — const FVector &V0 = OrderedIntersectionPoints[i];
1187   Объявляет — const FVector &V1 = OrderedIntersectionPoints[(i + 1) % NumUniqueIntersectionPoints];
1188   Объявляет — const FVector &V2 = IntersectionCenter;
1190   Объявляет — FVector TriBaryCenter;
1191   Объявляет — float TriArea;
1192   Объявляет — float TetVolume;
1193   Объявляет — FVector TriNormal;
1194   Вызывает BuoyancyAlgorithms::ComputeTriangleAreaAndVolume(V0, V1, V2, InteriorRefPoint, TriBaryCenter, TriNormal, TriArea, TetVolume)
1196   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1197     Если (bBuoyancyDebugDraw)
1199       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V0, V1, FColor::Orange, false, -1.f, 0, 1.f)
1200       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V1, V2, FColor::Orange, false, -1.f, 0, 1.f)
1201       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(V2, V0, FColor::Orange, false, -1.f, 0, 1.f)
1205   Обновляет OutSubmergedCoM операцией += с TriBaryCenter * TriArea
1206   Обновляет SubmergedCOMTotalWeight операцией += с TriArea
1207   Обновляет OutSubmergedVol операцией += с TetVolume
1212 Если (SubmergedCOMTotalWeight < SMALL_NUMBER)
1214   Завершает вызов без значения
1217 Обновляет OutSubmergedCoM операцией /= с SubmergedCOMTotalWeight
1220 Объявляет — Chaos::FVec3 WorldBuoyantForce = Chaos::FVec3(0.0, 0.0, 0.0);
1221 Объявляет — Chaos::FVec3 WorldBuoyantTorque = Chaos::FVec3(0.0, 0.0, 0.0);
1222 Вызывает BuoyancyAlgorithms::ComputeBuoyantForceForShape(Evolution, RigidParticle, DeltaSeconds, WaterDensity, ParticleVol, ShapeVol, OutSubmergedCoM, OutSubmergedVol, ShapeWaterN, WorldBuoyantForce, WorldBuoyantTorque)
1227 Записывает в OutBuoyancyForce значение WorldBuoyantForce
1228 Записывает в OutBuoyancyTorque значение WorldBuoyantTorque
1230 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1231   Если (bBuoyancyDebugDraw)
1233     Объявляет — FVector WorldBoxCenter = ShapeWorldTransform.TransformPosition(ShapeQuery.GetCenter());
1235     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(OutSubmergedCoM, OutSubmergedCoM + OutForce * .00005, 20, FColor::Black, false, -1.f, -1, 2.f)
1236     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(WorldBoxCenter, 10, 10, FColor::Green, false, -1.f, -1, 2.0f)
1237     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(InteriorRefPoint, 10, 10, FColor::Yellow, false, -1.f, -1, 2.0f)
1238     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(ShapeWaterP, 10, 10, FColor::Orange, false, -1.f, -1, 2.0f)
1239     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ShapeWaterP, ShapeWaterP + ShapeWaterN * 100, 20, FColor::Orange, false, -1.f, -1, 6.f)
1240     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(OutSubmergedCoM, 10, 10, FColor::Magenta, false, -1.f, -1, 2.0f)
1241     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(OutSubmergedCoM, OutSubmergedCoM + OutForce * .00005, 20, FColor::Magenta, false, -1.f, -1, 2.f)
1242     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(OutSubmergedCoM, OutSubmergedCoM + OutTorque * .00005, 20, FColor::Red, false, -1.f, -1, 2.f)
```

<a id="sym-217573"></a>

## BuoyancyAlgorithms::FindAllIntersectionPoints

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 1248 · function

```
void BuoyancyAlgorithms::FindAllIntersectionPoints(const Chaos::FVec3 & WaterP,const Chaos::FVec3 & WaterN,const ShapeType & ShapeQuery,const TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> & WorldVertexPosition,const TArray<bool,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> & VertexIsUnderwater,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxEdgesPerShape>> & EdgeIntersectionPoints,int32 & NumIntersections,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> & OutOrderedIntersectionPoints,FVector & OutIntersectionCenter)
```

AST с фрагментами · строки 1248–1302

```
1254 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_FindAllIntersectionPoints)
1256 Записывает в OutIntersectionCenter значение FVector::ZeroVector
1257 Записывает в NumIntersections значение 0
1260 Объявляет — const FVector SentinelValue(TNumericLimits<float>::Max());
1263 Объявляет — const int32 NumEdges = ShapeQuery.NumEdges();
1264 Цикл — for (int32 CurrEdgeIdx = 0; CurrEdgeIdx < NumEdges; ++CurrEdgeIdx)
1266   Объявляет — int32 Index0, Index1;
1267   Вызывает ShapeQuery.GetEdgeVertices(CurrEdgeIdx, Index0, Index1)
1271   Если (VertexIsUnderwater[Index0] == VertexIsUnderwater[Index1])
1273     Записывает в EdgeIntersectionPoints[CurrEdgeIdx] значение SentinelValue
1274     Переходит к следующей итерации — continue;
1278   Объявляет — Chaos::FVec3 IntersectionPoint;
1279   Если (EdgePlaneIntersection(WaterP, WaterN, WorldVertexPosition[Index0], WorldVertexPosition[Index1], IntersectionPoint))
1281     Записывает в EdgeIntersectionPoints[CurrEdgeIdx] значение FVector(IntersectionPoint)
1282     Обновляет OutIntersectionCenter операцией += с EdgeIntersectionPoints[CurrEdgeIdx]
1283     Операция — NumIntersections++
1285   Иначе
1287     Записывает в EdgeIntersectionPoints[CurrEdgeIdx] значение SentinelValue
1291 Если (NumIntersections > 0)
1293   Обновляет OutIntersectionCenter операцией /= с NumIntersections
1296   Вызывает BuoyancyAlgorithms::SortIntersectionPointsByAngle(WaterN, OutIntersectionCenter, EdgeIntersectionPoints, NumIntersections, OutOrderedIntersectionPoints)
1298 Иначе
1300   Вызывает OutOrderedIntersectionPoints.Reset(0)
```

<a id="sym-217574"></a>

## BuoyancyAlgorithms::SortIntersectionPointsByAngle

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 1304 · function

```
void BuoyancyAlgorithms::SortIntersectionPointsByAngle(const Chaos::FVec3 & WaterN,const Chaos::FVec3 & IntersectionCenter,const TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxEdgesPerShape>> & EdgeIntersectionPoints,int32 NumIntersections,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> & OutOrderedIntersectionPoints)
```

AST с фрагментами · строки 1304–1370

```
1309 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_SortIntersectionPointsByAngle)
1313 Объявляет — TArray<double, TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> Angles;
1314 Вызывает Angles.Reserve(NumIntersections)
1315 Вызывает OutOrderedIntersectionPoints.Reset()
1316 Вызывает OutOrderedIntersectionPoints.Reserve(NumIntersections)
1319 Объявляет — FVector AngleStart;
1320 Объявляет — bool FoundFirst = false;
1323 Объявляет — const int32 NumEdges = EdgeIntersectionPoints.Num();
1324 Цикл — for (int32 EdgeIdx = 0; EdgeIdx < NumEdges; ++EdgeIdx)
1326   Объявляет — const FVector& CurrPoint = EdgeIntersectionPoints[EdgeIdx];
1329   Если (CurrPoint.X == TNumericLimits<float>::Max())
1331     Переходит к следующей итерации — continue;
1334   Объявляет — double CurrAngle;
1336   Если (!FoundFirst)
1338     Записывает в AngleStart значение CurrPoint - IntersectionCenter
1339     Вызывает AngleStart.Normalize()
1341     Записывает в CurrAngle значение 0.0
1342     Записывает в FoundFirst значение true
1344   Иначе
1346     Объявляет — FVector CurrVector = CurrPoint - IntersectionCenter;
1347     Вызывает CurrVector.Normalize()
1349     Записывает в CurrAngle значение FMath::Acos(FMath::Clamp(AngleStart.Dot(CurrVector), -1.0, 1.0))
1351     Если (AngleStart.Cross(CurrVector).Dot(WaterN) < SMALL_NUMBER)
1353       Записывает в CurrAngle значение 2.0 * PI - CurrAngle
1358   Объявляет — int32 InsertIdx = Angles.Num();
1359   Цикл — for (int32 j = 0; j < Angles.Num(); ++j)
1361     Если (CurrAngle < Angles[j])
1363       Записывает в InsertIdx значение j
1364       Выходит из ближайшего цикла или switch — break;
1367   Вызывает Angles.Insert(CurrAngle, InsertIdx)
1368   Вызывает OutOrderedIntersectionPoints.Insert(CurrPoint, InsertIdx)
```

<a id="sym-217575"></a>

## BuoyancyAlgorithms::EdgePlaneIntersection

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 1372 · function

```
bool BuoyancyAlgorithms::EdgePlaneIntersection(const Chaos::FVec3 & WaterP,const Chaos::FVec3 & WaterN,const Chaos::FVec3 & V0,const Chaos::FVec3 & V1,Chaos::FVec3 & IntersectionPoint)
```

AST · строки 1372–1397

```
1376 Записывает в IntersectionPoint значение FVector(TNumericLimits<float>::Max())
1379 Объявляет — const FVector& RayOrigin = V0;
1380 Объявляет — const FVector RayDir = V1 - V0;
1383 Объявляет — const float DirDotN = RayDir.Dot(WaterN);
1385 Если (FMath::Abs(DirDotN) > SMALL_NUMBER)
1387   Объявляет — const float t = (WaterP - RayOrigin).Dot(WaterN) / DirDotN;
1388   Если (t >= 0 && t <= 1)
1390     Записывает в IntersectionPoint значение RayOrigin + RayDir * t
1392     Возвращает true
1396 Возвращает false
```

<a id="sym-217576"></a>

## BuoyancyAlgorithms::ComputeBuoyantForceForShape

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 1399 · function

```
void BuoyancyAlgorithms::ComputeBuoyantForceForShape(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FPBDRigidParticleHandle * RigidParticle,const float DeltaSeconds,const float WaterDensity,const float ParticleVol,const float ShapeVol,const Chaos::FVec3 & SubmergedCoM,const float SubmergedVol,const Chaos::FVec3 & WaterN,Chaos::FVec3 & OutWorldBuoyantForce,Chaos::FVec3 & OutWorldBuoyantTorque)
```

AST с фрагментами · строки 1399–1459

```
1403 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_ComputeBuoyantForceForShape) // Get perparticle gravity rule, for figuring out the effective gravity on buoyant objects const
1406 Объявляет — Chaos::FPerParticleGravity* PerParticleGravity = &Evolution.GetGravityForces();
1409 Объявляет — const int32 GravityGroupIndex = RigidParticle->GravityGroupIndex();
1410 Объявляет — const Chaos::FVec3 GravityAccelVec = PerParticleGravity != nullptr && GravityGroupIndex != INDEX_NONE ? (Chaos::FVec3) PerParticleGravity->GetAcceleration(GravityGroupIndex) : Chaos::FVec3::DownVector * 980.f;
1417 Объявляет — const FVec3 GravityDir = FVec3::DownVector;
1418 Объявляет — const float GravityAccel = FVec3::DotProduct(GravityDir, GravityAccelVec);
1421 Объявляет — float ScaledSubmergedVol = SubmergedVol;
1422 Объявляет — float TotalParticleVol;
1423 Вызывает ScaleSubmergedVolume(ParticleVol, ShapeVol, ScaledSubmergedVol, TotalParticleVol)
1430 Объявляет — const float BuoyantForceMagnitude = WaterDensity * ScaledSubmergedVol * GravityAccel;
1436 Если (BuoyantForceMagnitude < SMALL_NUMBER)
1438   Завершает вызов без значения
1442 Объявляет — FConstGenericParticleHandle RigidGeneric(RigidParticle);
1444 Объявляет — const FVec3 WorldCoM = RigidGeneric->PCom();
1445 Объявляет — const FVec3 CoMDiff = SubmergedCoM - WorldCoM;
1447 Если (bBuoyancyAlgorithmsAccurateBuoyancyAlongNormal)
1449   Записывает в OutWorldBuoyantForce значение WaterN * BuoyantForceMagnitude
1451 Иначе
1453   Записывает в OutWorldBuoyantForce значение -1.0 * GravityDir * BuoyantForceMagnitude
1458 Записывает в OutWorldBuoyantTorque значение Chaos::FVec3::CrossProduct(CoMDiff, OutWorldBuoyantForce)
```

<a id="sym-217577"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::Initialize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyAlgorithms.cpp, строка 1461 · function

```
void BuoyancyAlgorithms::FBuoyancyConvexShape::Initialize()
```

AST с фрагментами · строки 1461–1485

```
1463 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyAlgorithms_FBuoyancyConvexShape_Initialize) // #todo(dmp): ideally the convex would have a mapping between half edges and edges that is serialized, but instead for now we'll build it here const
1466 Объявляет — int32 NumEdges = Convex->NumEdges();
1467 Вызывает HalfEdgeToEdge.AddUninitialized(Convex->GetStructureData().NumHalfEdges())
1469 Цикл — for (int32 CurrEdgeIdx = 0; CurrEdgeIdx < NumEdges; ++CurrEdgeIdx)
1471   Объявляет — int32 HalfEdge0, HalfEdge1;
1472   Вызывает Convex->GetHalfEdges(CurrEdgeIdx, HalfEdge0, HalfEdge1)
1475   Если (HalfEdge0 != INDEX_NONE)
1477     Записывает в HalfEdgeToEdge[HalfEdge0] значение CurrEdgeIdx
1480   Если (HalfEdge1 != INDEX_NONE)
1482     Записывает в HalfEdgeToEdge[HalfEdge1] значение CurrEdgeIdx
```

<a id="sym-217578"></a>

## Buoyancy::FBuoyancyField::SetPropertiesAndBuoyancy

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyField.cpp, строка 34 · function

```
void Buoyancy::FBuoyancyField::SetPropertiesAndBuoyancy(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,FSolverReal WorldScale,bool bEnableAerodynamics,const FSolverVec3 & SolverWind,const FRotation3 & LocalSpaceRotation,const Chaos::Softs::FSolverReal InLocalSpaceScale,const Chaos::FSolverVec3 InLocalSpaceLocation,const FRotation3 & ReferenceSpaceRotation)
```

AST · строки 34–69

```
45 Вызывает SetPropertiesAndWind(PropertyCollection, WeightMaps, WorldScale, bEnableAerodynamics, SolverWind, LocalSpaceRotation, ReferenceSpaceRotation)
48 Записывает в bUseWaterBodies значение ClothDensityInWaterIndex != INDEX_NONE && WaterDensityIndex != INDEX_NONE && WaterTurbulenceRatioIndex != INDEX_NONE
53 Записывает в ClothDensityInWater значение ClothDensityInWaterIndex != INDEX_NONE ? float(GetClothDensityInWater(PropertyCollection)) : 0.1f
56 Записывает в WaterDensity значение WaterDensityIndex != INDEX_NONE ? float(GetWaterDensity(PropertyCollection)) : 1000.f
58 Записывает в WaterTurbulenceRatio значение WaterTurbulenceRatioIndex != INDEX_NONE ? float(GetWaterTurbulenceRatio(PropertyCollection)) : 0.f
61 Записывает в ClothRho значение FMath::Max(ClothDensityInWater / FMath::Cube(WorldScale), (FSolverReal)0.)
62 Записывает в WaterRho значение FMath::Max(WaterDensity / FMath::Cube(WorldScale), (FSolverReal)0.)
64 Объявляет — constexpr FSolverReal OneQuarter = (FSolverReal)0.25;
65 Записывает в QuarterWaterRho значение WaterRho * OneQuarter
67 Записывает в LocalSpaceScale значение InLocalSpaceScale
68 Записывает в LocalSpaceLocation значение InLocalSpaceLocation
```

<a id="sym-217579"></a>

## Buoyancy::FBuoyancyField::PreSimulate_GameThread

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyField.cpp, строка 71 · function

```
void Buoyancy::FBuoyancyField::PreSimulate_GameThread(float DeltaTime,const UWorld * World,const FBox BoundingBox)
```

AST · строки 71–102

```
73 Вызывает check(IsInGameThread())
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_PreSimulate_GameThread)
77 Объявляет — UBuoyancySubsystem* BuoyancySubsystem = World->GetSubsystem<UBuoyancySubsystem>();
78 Если (bUseWaterBodies && BuoyancySubsystem)
81   Объявляет — TArray<const TSharedPtr<FBuoyancyWaterSplineData>> WaterBodyCollisionData;
83   Объявляет — FVector WaterPlaneLocation = {0,0,0};
84   Объявляет — FVector WaterPlaneNormal = {0,0,0};
85   Объявляет — FVector WaterPlaneVelocity = {0,0,0};
87   Объявляет — bool ComputePlane = !Private::bComputeWaterPerTri;
89   Объявляет — bool HasCollision = BuoyancySubsystem->FindOverlappingWaterBodies(BoundingBox, ComputePlane, WaterPlaneLocation, WaterPlaneNormal, WaterPlaneVelocity, WaterBodyCollisionData);
95   Записывает в WaterBodyCollisions значение FBuoyancyCollisionData(BuoyancySubsystem, WaterBodyCollisionData, BoundingBox, HasCollision, ComputePlane, WaterPlaneLocation, WaterPlaneNormal, WaterPlaneVelocity)
```

<a id="sym-217580"></a>

## Buoyancy::FBuoyancyField::Apply

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyField.cpp, строка 104 · function

```
void Buoyancy::FBuoyancyField::Apply(FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

AST · строки 104–367

```
106 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_Apply)
108 Если (!bUseWaterBodies || WaterBodyCollisions.TheBuoyancySubsystem == nullptr || !WaterBodyCollisions.HasCollision)
110   Вызывает FVelocityAndPressureField::Apply(InParticles, Dt)
111   Завершает вызов без значения
113 Иначе
115   Объявляет — const FSolverReal MaxVelocitySquared = (Private::VelocityFieldMaxVelocity > 0.f) ? FMath::Square((FSolverReal)Private::VelocityFieldMaxVelocity) : TNumericLimits<FSolverReal>::Max();
118   Объявляет — const TConstArrayView<FSolverVec3>& Xs = InParticles.XArray();
119   Объявляет — const TConstArrayView<FSolverVec3>& Vs = InParticles.GetV();
122   Объявляет — FVector WaterVelocity;
123   Объявляет — FVector WaterN;
124   Объявляет — FVector WaterPlanePos;
126   Объявляет — TSharedPtr<FBuoyancyWaterSplineData> WaterBodySplineData = nullptr;
128   Если (!Private::bComputeWaterPerTri)
130     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_Apply_ComputeWaterPerCloth)
131     Объявляет — const FVector WorldAvgX = WaterBodyCollisions.WorldBounds.GetCenter();
133     Записывает в WaterVelocity значение WaterBodyCollisions.WaterPlaneVelocity
134     Записывает в WaterN значение WaterBodyCollisions.WaterPlaneNormal
135     Записывает в WaterPlanePos значение WaterBodyCollisions.WaterPlaneLocation
137   Иначе
137     Если (WaterBodyCollisions.WaterBodyCollisionData.Num() > 0)
140       Записывает в WaterBodySplineData значение WaterBodyCollisions.WaterBodyCollisionData[0]
142     Иначе
144       Вызывает FVelocityAndPressureField::Apply(InParticles, Dt)
145       Завершает вызов без значения
149   Цикл — for (int32 Index = 0; Index < InParticles.GetRangeSize(); ++Index)
151     Если (InParticles.InvM(Index) != (FSolverReal) 0. && ClothRho > (FSolverReal) 0.)
153       Объявляет — const FSolverVec3 WorldPosition = InParticles.GetP(Index) * LocalSpaceScale + LocalSpaceLocation;
156       Если (Private::bComputeWaterPerTri)
158         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_Apply_ComputeWaterPerTri)
160         Объявляет — const FVector WorldPositionFVector = FVector(WorldPosition);
161         Вызывает WaterBodyCollisions.TheBuoyancySubsystem->QueryWaterBody(WorldPositionFVector, WaterBodySplineData, WaterVelocity, WaterN, WaterPlanePos)
164       Объявляет — const FSolverVec3 WaterNSolverVec = FSolverVec3(WaterN);
166       Если ((WorldPosition - WaterPlanePos).Dot(WaterNSolverVec) < SMALL_NUMBER)
168         Объявляет — const FSolverVec3 TriGravity = ExternalForces->GetScaledGravity(Index) * LocalSpaceScale;
173         Объявляет — const FSolverReal SubmersionFraction = 1.;
177         Объявляет — const FSolverReal SubmergedTriVolume = (InParticles.M(Index) * SubmersionFraction) / ClothRho;
180         Объявляет — const FSolverVec3 Force = ((FSolverReal) -1.0) * TriGravity * WaterRho * SubmergedTriVolume;
183         Обновляет InParticles.Acceleration(Index) операцией += с InParticles.InvM(Index) * Force
189   Цикл — for (int32 ElementIndex = 0; ElementIndex < Elements.Num(); ++ElementIndex)
191     Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
194     Объявляет — const FSolverReal CdI = Drag.GetValue(ElementIndex);
195     Объявляет — const FSolverReal CdO = OuterDrag.GetValue(ElementIndex);
196     Объявляет — const FSolverReal ClI = Lift.GetValue(ElementIndex);
197     Объявляет — const FSolverReal ClO = OuterLift.GetValue(ElementIndex);
198     Объявляет — const FSolverReal Cp = Pressure.GetValue(ElementIndex);
201     Объявляет — const FSolverVec3 WorldTriPositions[3] = { Xs[Element[0]] * LocalSpaceScale + LocalSpaceLocation, Xs[Element[1]] * LocalSpaceScale + LocalSpaceLocation, Xs[Element[2]] * LocalSpaceScale + LocalSpaceLocation };
208     Объявляет — const FVector WorldTriCenter = FVector((WorldTriPositions[0] + WorldTriPositions[1] + WorldTriPositions[2]) / 3.f);
211     Если (Private::bComputeWaterPerTri)
213       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_Apply_ComputeWaterPerTri)
215       Вызывает WaterBodyCollisions.TheBuoyancySubsystem->QueryWaterBody(WorldTriCenter, WaterBodySplineData, WaterVelocity, WaterN, WaterPlanePos)
218     Объявляет — const FSolverVec3 WaterNSolverVec = FSolverVec3(WaterN);
219     Объявляет — const FSolverReal TriVertDotWaterPlane[3] = { (WorldTriPositions[0] - WaterPlanePos).Dot(WaterNSolverVec), (WorldTriPositions[1] - WaterPlanePos).Dot(WaterNSolverVec), (WorldTriPositions[2] - WaterPlanePos).Dot(WaterNSolverVec) };
227     Объявляет — const bool TriVertSubmerged[3] = { TriVertDotWaterPlane[0] < SMALL_NUMBER, TriVertDotWaterPlane[1] < SMALL_NUMBER, TriVertDotWaterPlane[2] < SMALL_NUMBER };
236     Если (!TriVertSubmerged[0] && !TriVertSubmerged[1] && !TriVertSubmerged[2])
238       Объявляет — const FSolverVec3 Force = FVelocityAndPressureField::CalculateForce(Xs, Vs, ElementIndex);
239       Обновляет InParticles.Acceleration(Elements[ElementIndex][0]) операцией += с InParticles.InvM(Elements[ElementIndex][0]) * Force
240       Обновляет InParticles.Acceleration(Elements[ElementIndex][1]) операцией += с InParticles.InvM(Elements[ElementIndex][1]) * Force
241       Обновляет InParticles.Acceleration(Elements[ElementIndex][2]) операцией += с InParticles.InvM(Elements[ElementIndex][2]) * Force
243       Переходит к следующей итерации — continue;
247     Объявляет — FSolverVec3 Force = FSolverVec3::ZeroVector;
251     Объявляет — const bool TriIsFullySubmerged = TriVertSubmerged[0] && TriVertSubmerged[1] && TriVertSubmerged[2];
254     Объявляет — FSolverVec3 TriNormal = FSolverVec3::CrossProduct( Xs[Element[2]] - Xs[Element[0]], Xs[Element[1]] - Xs[Element[0]]);
258     Объявляет — const FSolverReal NormalLength = TriNormal.SafeNormalize();
259     Объявляет — const FSolverReal TriArea = (FSolverReal) .5 * NormalLength;
260     Объявляет — FSolverReal SubmergedTriArea;
263     Если (NormalLength < SMALL_NUMBER)
265       Переходит к следующей итерации — continue;
267     Иначе
267       Если (!Private::bUseAccurateSubmersion || TriIsFullySubmerged)
278         Записывает в SubmergedTriArea значение TriArea
280       Иначе
282         Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FBuoyancyField_Apply_Accurate_Submersion)
284         Объявляет — const bool TriVertOnWaterPlane[3] = { TriVertSubmerged[0] && TriVertDotWaterPlane[0] > -SMALL_NUMBER, TriVertSubmerged[1] && TriVertDotWaterPlane[1] > -SMALL_NUMBER, TriVertSubmerged[2] && TriVertDotWaterPlane[2] > -SMALL_NUMBER };
294         Объявляет — Chaos::FVec3 SubmergedVerts[4];
295         Объявляет — int NumSubmergedVerts = 0;
298         Цикл — for (int i = 0; i < 3; ++i)
300           Если (TriVertSubmerged[i])
302             Записывает в SubmergedVerts[NumSubmergedVerts++] значение WorldTriPositions[i]
306           Объявляет — Chaos::FVec3 EdgeIntersection;
307           Если (!TriVertOnWaterPlane[(i+1) % 3] && BuoyancyAlgorithms::EdgePlaneIntersection(WaterPlanePos, WaterN, WorldTriPositions[i], WorldTriPositions[(i+1) % 3], EdgeIntersection))
309             Записывает в SubmergedVerts[NumSubmergedVerts++] значение EdgeIntersection
316         Если (NumSubmergedVerts < 3)
318           Переходит к следующей итерации — continue;
322         Записывает в SubmergedTriArea значение (FSolverReal) .5 * (SubmergedVerts[2] - SubmergedVerts[0]).Cross( SubmergedVerts[1] - SubmergedVerts[0]).Length()
327         Если (NumSubmergedVerts == 4)
329           Обновляет SubmergedTriArea операцией += с (FSolverReal) .5 * (SubmergedVerts[2] - SubmergedVerts[0]).Cross( SubmergedVerts[3] - SubmergedVerts[0]).Length()
336     Объявляет — const FSolverVec3 WaterVelocityOnPlane = WaterVelocity - WaterVelocity.Dot(WaterN) * WaterN;
339     Объявляет — const FSolverVec3& TriSurfaceVelocity = (FSolverReal)(1. / 3.) * ( Vs[Element[0]] + Vs[Element[1]] + Vs[Element[2]]);
344     Записывает в Force значение CalculateForce(TriNormal, TriSurfaceVelocity, SubmergedTriArea, WaterVelocityOnPlane, CdI, CdO, ClI, ClO, Cp, MaxVelocitySquared)
348     Обновляет InParticles.Acceleration(Element[0]) операцией += с InParticles.InvM(Element[0]) * Force
349     Обновляет InParticles.Acceleration(Element[1]) операцией += с InParticles.InvM(Element[1]) * Force
350     Обновляет InParticles.Acceleration(Element[2]) операцией += с InParticles.InvM(Element[2]) * Force
352     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
353       Если (bBuoyancyDebugDraw)
355         Объявляет — const FVector WorldAvgX = WaterBodyCollisions.WorldBounds.GetCenter();
357         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldTriCenter, WorldTriCenter + FVector(TriNormal)*10, 1, FColor::Black, false, -1.f, -1, .25f)
358         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(WaterPlanePos, 3, 10, FColor::Orange, false, -1.f, -1, 2.0f)
359         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(WorldAvgX, 3, 10, FColor::Blue, false, -1.f, -1, 2.0f)
360         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WaterPlanePos, WaterPlanePos + WaterN * 100, 20, FColor::Orange, false, -1.f, -1, 6.f)
361         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WaterPlanePos, WaterPlanePos + WaterVelocity * 2, 1, FColor::Green, false, -1.f, -1, 6.f)
362         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldTriCenter, WorldTriCenter + FVector(Force), 1, FColor::Blue, false, -1.f, -1, 1.f)
```

<a id="sym-217581"></a>

## FBuoyancyParticleData::FBuoyancyParticleData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 18 · function

```
FBuoyancyParticleData::FBuoyancyParticleData()
```

AST · строки 18–20

```
19 Инициализирует — : IndexMap(BuoyancyParticleDataMinHashSize)
20 Пустое тело функции.
```

<a id="sym-217582"></a>

## FBuoyancyParticleData::~FBuoyancyParticleData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 22 · function

```
FBuoyancyParticleData::~FBuoyancyParticleData()
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-217583"></a>

## FBuoyancyParticleData::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 25 · function

```
void FBuoyancyParticleData::Reset()
```

AST с фрагментами · строки 25–38

```
27 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyParticleData_Reset)
28 Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
30 Вызывает IndexMap.Clear()
31 Вызывает ReverseIndexMap.Reset()
32 Вызывает Interactions.Reset()
33 Вызывает Submersions.Reset()
34 Вызывает PrevSubmersions.Reset()
35 Вызывает SubmersionMetaData.Reset()
36 Вызывает PrevSubmersionMetaData.Reset()
37 Вызывает SubmergedShapes.Reset()
```

<a id="sym-217584"></a>

## FBuoyancyParticleData::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 40 · function

```
SIZE_T FBuoyancyParticleData::GetAllocatedSize() const
```

AST · строки 40–51

```
42 Возвращает IndexMap.GetAllocatedSize() + ReverseIndexMap.GetAllocatedSize() + Interactions.GetAllocatedSize() + Submersions.GetAllocatedSize() + PrevSubmersions.GetAllocatedSize() + SubmersionMetaData.GetAllocatedSize() + PrevSubmersionMetaData.GetAllocatedSize() + SubmergedShapes.GetAllocatedSize()
```

<a id="sym-217585"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 53 · function

```
int32 FBuoyancyParticleData::GetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

AST · строки 53–57

```
55 Объявляет — int32 ParticleIndex, ParticleKey;
56 Возвращает GetIndex(ParticleHandle, ParticleIndex, ParticleKey)
```

<a id="sym-217586"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 59 · function

```
int32 FBuoyancyParticleData::GetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle,int32 & OutParticleIndex,int32 & OutParticleKey)
```

AST · строки 59–72

```
61 Записывает в OutParticleIndex значение ParticleHandle.UniqueIdx().Idx
64 Если (bBuoyancyParticleDataHashIndex == false)
66   Записывает в OutParticleKey значение INDEX_NONE
67   Возвращает OutParticleIndex
70 Записывает в OutParticleKey значение MurmurFinalize32(OutParticleIndex)
71 Возвращает GetIndex(OutParticleIndex, OutParticleKey)
```

<a id="sym-217587"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 74 · function

```
int32 FBuoyancyParticleData::GetIndex(const int32 ParticleIndex,const int32 ParticleKey)
```

AST · строки 74–85

```
76 Цикл — for (uint32 DataIndex = IndexMap.First(ParticleKey); IndexMap.IsValid(DataIndex); DataIndex = IndexMap.Next(DataIndex))
78   Если (ReverseIndexMap[DataIndex] == ParticleIndex)
80     Возвращает DataIndex
84 Возвращает INDEX_NONE
```

<a id="sym-217588"></a>

## FBuoyancyParticleData::AddOrGetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 87 · function

```
int32 FBuoyancyParticleData::AddOrGetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

AST · строки 87–109

```
89 Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
91 Объявляет — const int32 ParticleIndex = ParticleHandle.UniqueIdx().Idx;
94 Если (bBuoyancyParticleDataHashIndex == false)
96   Возвращает ParticleIndex
99 Объявляет — const int32 ParticleKey = MurmurFinalize32(ParticleIndex);
100 Объявляет — int32 DataIndex = GetIndex(ParticleIndex, ParticleKey);
101 Если (DataIndex == INDEX_NONE)
103   Записывает в DataIndex значение ReverseIndexMap.Add(ParticleIndex)
104   Вызывает IndexMap.Add(ParticleKey, DataIndex)
105   Вызывает OptimizeMemory()
108 Возвращает DataIndex
```

<a id="sym-217589"></a>

## FBuoyancyParticleData::RemoveIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 111 · function

```
bool FBuoyancyParticleData::RemoveIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

AST · строки 111–133

```
113 Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
115 Объявляет — int32 ParticleIndex, ParticleKey;
116 Объявляет — const int32 DataIndex = GetIndex(ParticleHandle, ParticleIndex, ParticleKey);
119 Вызывает IndexMap.Remove(ParticleKey, DataIndex)
122 Вызывает ReverseIndexMap.RemoveAt(DataIndex)
123 Вызывает Interactions.RemoveAt(DataIndex)
124 Вызывает Submersions.RemoveAt(DataIndex)
125 Вызывает PrevSubmersions.RemoveAt(DataIndex)
126 Вызывает SubmersionMetaData.RemoveAt(DataIndex)
127 Вызывает PrevSubmersionMetaData.RemoveAt(DataIndex)
128 Вызывает SubmergedShapes.RemoveAt(DataIndex)
130 Вызывает OptimizeMemory()
132 Возвращает true
```

<a id="sym-217590"></a>

## FBuoyancyParticleData::OptimizeMemory

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyParticleData.cpp, строка 135 · function

```
void FBuoyancyParticleData::OptimizeMemory()
```

AST с фрагментами · строки 135–191

```
137 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancyParticleData_OptimizeMemory)
138 Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
141 Вызывает ReverseIndexMap.Shrink()
142 Вызывает Interactions.Shrink()
143 Вызывает Submersions.Shrink()
144 Вызывает PrevSubmersions.Shrink()
145 Вызывает SubmersionMetaData.Shrink()
146 Вызывает PrevSubmersionMetaData.Shrink()
147 Вызывает SubmergedShapes.Shrink()
149 Если (bBuoyancyParticleDataHashIndex == false)
151   Завершает вызов без значения
154 Объявляет — const float HashSizeRatioThreshold = BuoyancyParticleDataHashSizeRatioGrowThreshold;
155 Если (HashSizeRatioThreshold <= 0.f)
157   Завершает вызов без значения
162 Объявляет — const float IndexSize = IndexMap.GetIndexSize();
163 Объявляет — const float HashSize = IndexMap.GetHashSize();
164 Объявляет — const float HashSizeRatio = IndexSize / FMath::Max(1.f, HashSize);
165 Если (HashSizeRatio <= HashSizeRatioThreshold)
167   Завершает вызов без значения
172 Объявляет — const int32 MinHashSize = BuoyancyParticleDataMinHashSize;
173 Объявляет — const int32 MaxHashSize = BuoyancyParticleDataMaxHashSize;
174 Объявляет — const int32 NewRawHashSize = FMath::Pow(2, FMath::CeilToFloat(FMath::Log2(IndexSize)));
175 Объявляет — const int32 NewHashSize = FMath::Clamp(NewRawHashSize, MinHashSize, MaxHashSize);
176 Если (HashSize == NewHashSize)
178   Завершает вызов без значения
183 Вызывает IndexMap.Clear(NewHashSize, IndexSize)
184 Цикл — for (auto It = ReverseIndexMap.CreateConstIterator(); It; ++It)
186   Объявляет — const int32 DataIndex = It.GetIndex();
187   Объявляет — const int32 ParticleIndex = *It;
188   Объявляет — const int32 ParticleKey = MurmurFinalize32(ParticleIndex);
189   Вызывает IndexMap.Add(ParticleKey, DataIndex)
```

<a id="sym-217591"></a>

## UBuoyancyRuntimeSettings::GetCategoryName

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyRuntimeSettings.cpp, строка 7 · function

```
FName UBuoyancyRuntimeSettings::GetCategoryName() const
```

AST · строки 7–10

```
9 Возвращает FName(TEXT("Plugins"))
```

<a id="sym-217592"></a>

## UBuoyancyRuntimeSettings::PostInitProperties

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyRuntimeSettings.cpp, строка 12 · function

```
void UBuoyancyRuntimeSettings::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Super::PostInitProperties()
```

<a id="sym-217593"></a>

## UBuoyancyRuntimeSettings::PostEditChangeProperty

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyRuntimeSettings.cpp, строка 21 · function

```
void UBuoyancyRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 21–26

```
23 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
25 Вызывает OnSettingsChange.Broadcast(this, PropertyChangedEvent.ChangeType)
```

<a id="sym-217594"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 102 · prototype

```
DEFINE_LOG_CATEGORY(LogBuoyancySubsystem)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-217595"></a>

## __anona47499530102

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 114 · function

```
__anona47499530102(UWorld* World)
```

Лямбда AST · строки 114–120

```
113 Захват лямбды — []
115 Если (UBuoyancySubsystem* BuoyancySubsystem = World != nullptr ? World->GetSubsystem<UBuoyancySubsystem>() : nullptr)
117   Объявляет — const int32 AllocatedSize = BuoyancySubsystem->GetAllocatedSize();
118   Вызывает UE_LOGF(LogBuoyancySubsystem, Warning, "Buoyancy Subsystem Allocated Bytes: %d", AllocatedSize)
```

<a id="sym-217596"></a>

## UBuoyancySubsystem::SetEnabled

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 127 · function

```
bool UBuoyancySubsystem::SetEnabled(const bool bEnabled)
```

AST · строки 127–145

```
129 Если (bEnabled != IsEnabled())
131   Если (bEnabled)
133     Вызывает CreateSimCallback()
135   Иначе
137     Вызывает DestroySimCallback()
140   Возвращает IsEnabled() == bEnabled
144 Возвращает true
```

<a id="sym-217597"></a>

## UBuoyancySubsystem::IsEnabled

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 147 · function

```
bool UBuoyancySubsystem::IsEnabled() const
```

Результат определяет оператор != для левого операнда SimCallback и правого операнда nullptr.

AST · строки 147–150

```
149 Возвращает SimCallback != nullptr
```

<a id="sym-217598"></a>

## UBuoyancySubsystem::SetEnabledWithUpdatedNetModeCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 152 · function

```
bool UBuoyancySubsystem::SetEnabledWithUpdatedNetModeCallback(const bool bEnabled)
```

AST · строки 152–168

```
154 Объявляет — bool bEnabledResult = SetEnabled(bEnabled);
156 Если (IsEnabled())
158   Если (SimCallback)
160     Если (FBuoyancySubsystemSimCallbackInput* AsyncInput = SimCallback->GetProducerInputData_External())
162       Записывает в AsyncInput->NetMode значение NetMode
167 Возвращает bEnabledResult
```

<a id="sym-217599"></a>

## UBuoyancySubsystem::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 171 · function

```
SIZE_T UBuoyancySubsystem::GetAllocatedSize() const
```

AST · строки 171–174

```
173 Возвращает SimCallback_AllocatedSize
```

<a id="sym-217600"></a>

## UBuoyancySubsystem::CreateSimCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 177 · function

```
void UBuoyancySubsystem::CreateSimCallback()
```

AST · строки 177–207

```
181 Вызывает DestroySimCallback()
184 Если (Chaos::FPhysicsSolver* Solver = GetSolver())
187   Вызывает ensureAlwaysMsgf(SplineData == nullptr, TEXT("UBuoyancySubsystem::CreateSimCallback: Creating new FBuoyancyWaterSplineDataManager before releasing previous SplineData"))
188   Записывает в SplineData значение Solver->CreateAndRegisterSimCallbackObject_External<FBuoyancyWaterSplineDataManager>()
191   Вызывает ensureAlwaysMsgf(SimCallback == nullptr, TEXT("UBuoyancySubsystem::CreateSimCallback: Creating new FBuoyancySubsystemSimCallback before releasing previous SimCallback"))
192   Записывает в SimCallback значение Solver->CreateAndRegisterSimCallbackObject_External<FBuoyancySubsystemSimCallback>()
196   Если (ensureAlwaysMsgf(SimCallback != nullptr && SplineData != nullptr, TEXT("Either SimCallback or SplineData were not properly initialized in UBuoyancySubsystem::CreateSimCallback!")))
198     Если (FBuoyancySubsystemSimCallbackInput* AsyncInput = SimCallback->GetProducerInputData_External())
200       Записывает в AsyncInput->SplineData значение SplineData
205   Вызывает UpdateAllAsyncInputs()
```

<a id="sym-217601"></a>

## UBuoyancySubsystem::DestroySimCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 209 · function

```
void UBuoyancySubsystem::DestroySimCallback()
```

AST · строки 209–230

```
212 Если (SimCallback)
214   Если (Chaos::FPhysicsSolverBase* Solver = SimCallback->GetSolver())
216     Вызывает Solver->UnregisterAndFreeSimCallbackObject_External(SimCallback)
217     Записывает в SimCallback значение nullptr
222 Если (SplineData)
224   Если (Chaos::FPhysicsSolverBase* Solver = SplineData->GetSolver())
226     Вызывает Solver->UnregisterAndFreeSimCallbackObject_External(SplineData)
227     Записывает в SplineData значение nullptr
```

<a id="sym-217602"></a>

## UBuoyancySubsystem::PostInitialize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 232 · function

```
void UBuoyancySubsystem::PostInitialize()
```

AST · строки 232–255

```
234 Вызывает Super::PostInitialize()
237 Записывает в OceanFallbackDepthCVar значение IConsoleManager::Get().FindConsoleVariable(TEXT("r.Water.OceanFallbackDepth"))
240 Вызывает ApplyRuntimeSettings(GetDefault<UBuoyancyRuntimeSettings>(), EPropertyChangeType::ValueSet)
244 Если (FWaterBodyManager* WaterBodyManager = UWaterSubsystem::GetWaterBodyManager(GetWorld()))
246   Вызывает WaterBodyManager->OnWaterBodyAdded.AddUObject(this, &UBuoyancySubsystem::OnWaterBodyAdded)
247   Вызывает WaterBodyManager->OnWaterBodyRemoved.AddUObject(this, &UBuoyancySubsystem::OnWaterBodyRemoved)
248   Записывает в bWaterObjectsChanged значение true
252 Ветка препроцессора — #if WITH_EDITOR
253   Вызывает GetDefault<UBuoyancyRuntimeSettings>()->OnSettingsChange.AddUObject(this, &UBuoyancySubsystem::ApplyRuntimeSettings)
```

<a id="sym-217603"></a>

## UBuoyancySubsystem::Deinitialize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 257 · function

```
void UBuoyancySubsystem::Deinitialize()
```

AST · строки 257–262

```
259 Вызывает DestroySimCallback()
261 Вызывает Super::Deinitialize()
```

<a id="sym-217604"></a>

## UBuoyancySubsystem::ApplyRuntimeSettings

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 264 · function

```
void UBuoyancySubsystem::ApplyRuntimeSettings(const UBuoyancyRuntimeSettings * InSettings,EPropertyChangeType::Type ChangeType)
```

AST · строки 264–297

```
266 Записывает в bBuoyancySettingsChanged значение true
270 Записывает в BuoyancySettings.WaterDensity значение Chaos::GCm3ToKgCm3(InSettings->WaterDensity)
271 Записывает в BuoyancySettings.WaterDrag значение InSettings->WaterDrag
272 Записывает в BuoyancySettings.WaterLift значение InSettings->WaterLift
273 Записывает в BuoyancySettings.WaterCollisionChannel значение InSettings->CollisionChannelForWaterObjects
274 Записывает в BuoyancySettings.bKeepAwake значение InSettings->bKeepFloatingObjectsAwake
275 Записывает в BuoyancySettings.MaxNumBoundsSubdivisions значение InSettings->MaxNumBoundsSubdivisions
276 Записывает в BuoyancySettings.MinBoundsSubdivisionVol значение InSettings->MinBoundsSubdivisionVol
277 Записывает в BuoyancySettings.MinVelocityForSurfaceTouchCallback значение InSettings->MinVelocityForSurfaceTouchCallback
278 Записывает в BuoyancySettings.bSplineKeyCacheGrid значение InSettings->bEnableSplineKeyCacheGrid
279 Записывает в BuoyancySettings.SplineKeyCacheGridSize значение InSettings->SplineKeyCacheGridSize
280 Записывает в BuoyancySettings.SplineKeyCacheLimit значение InSettings->SplineKeyCacheLimit
285 Ветка препроцессора — #if WITH_EDITOR
286   Записывает в BuoyancySettings.SurfaceTouchCallbackFlags значение InSettings->SurfaceTouchCallbackFlags
287   Ветка препроцессора — #else
288     Объявляет — UWorld* World = GetWorld();
289     Записывает в BuoyancySettings.SurfaceTouchCallbackFlags значение (World && World->IsNetMode(NM_Client)) ? InSettings->SurfaceTouchCallbackFlags : EBuoyancyEventFlags::None
296 Вызывает SetEnabled(InSettings->bBuoyancyEnabled)
```

<a id="sym-217605"></a>

## UBuoyancySubsystem::Tick

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 299 · function

```
void UBuoyancySubsystem::Tick(float DeltaTime)
```

AST с фрагментами · строки 299–349

```
301 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_Tick)
310 Вызывает Super::Tick(DeltaTime)
312 Объявляет — UWorld* World = GetWorld();
313 Если (World == nullptr)
315   Завершает вызов без значения
318 Если (SimCallback == nullptr)
320   Завершает вызов без значения
324 Если (bWaterObjectsChanged)
326   Вызывает UpdateSplineData()
330 Если (bBuoyancySettingsChanged)
332   Вызывает UpdateBuoyancySettings()
336 Вызывает UpdateWaveReferenceTime()
338 Если (NetMode != World->GetNetMode())
340   Записывает в NetMode значение World->GetNetMode()
341   Вызывает UpdateNetMode()
345 Если (BuoyancySettings.SurfaceTouchCallbackFlags != 0)
347   Вызывает ProcessSurfaceTouchCallbacks()
```

<a id="sym-217606"></a>

## UBuoyancySubsystem::UpdateAllAsyncInputs

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 351 · function

```
void UBuoyancySubsystem::UpdateAllAsyncInputs()
```

AST · строки 351–357

```
353 Вызывает UpdateNetMode()
354 Вызывает UpdateSplineData()
355 Вызывает UpdateBuoyancySettings()
356 Вызывает UpdateWaveReferenceTime()
```

<a id="sym-217607"></a>

## UBuoyancySubsystem::UpdateNetMode

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 359 · function

```
void UBuoyancySubsystem::UpdateNetMode()
```

AST · строки 359–369

```
362 Если (SimCallback)
364   Если (FBuoyancySubsystemSimCallbackInput* AsyncInput = SimCallback->GetProducerInputData_External())
366     Записывает в AsyncInput->NetMode значение NetMode
```

<a id="sym-217608"></a>

## UBuoyancySubsystem::QueryWaterBody

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 371 · function

```
bool UBuoyancySubsystem::QueryWaterBody(const FVector & InputPosition,const TSharedPtr<FBuoyancyWaterSplineData> WaterData,FVector & WaterVel,FVector & WaterPlaneN,FVector & WaterPlanePos)
```

AST · строки 371–421

```
374 Объявляет — float ClosestSplineKey = 0;
375 Записывает в WaterPlanePos значение FVector::ZeroVector
376 Записывает в WaterPlaneN значение FVector::ZeroVector
377 Записывает в WaterVel значение FVector::ZeroVector
379 Если (SplineData == nullptr || WaterData == nullptr)
381   Возвращает false
384 Если (WaterData->ShouldSampleFromShallowWaterSimulation())
387   Объявляет — float WaterHeight;
388   Объявляет — float WaterDepth;
389   Вызывает WaterData->ShallowWaterSimData->SampleShallowWaterSimulationAtPosition(InputPosition, WaterVel, WaterHeight, WaterDepth)
393   Если (WaterDepth > 1e-5)
395     Записывает в WaterPlanePos значение InputPosition
396     Записывает в WaterPlanePos.Z значение WaterHeight
399     Записывает в WaterPlaneN значение WaterData->ShallowWaterSimData->ComputeShallowWaterSimulationNormalAtPosition(InputPosition)
401     Возвращает true
404 Иначе
407   Объявляет — const FVector ParticlePos = InputPosition;
409   Объявляет — FVector ClosestPointDerivative = FVector::ZeroVector;
410   Объявляет — bool IsInsideSpline = SimCallback->QuerySpline(ParticlePos, *WaterData, ClosestSplineKey, WaterPlanePos, ClosestPointDerivative, WaterPlaneN);
412   Если (IsInsideSpline)
414     Записывает в WaterVel значение WaterData->Velocity->Eval(ClosestSplineKey) * ClosestPointDerivative.GetSafeNormal()
416     Возвращает true
420 Возвращает false
```

<a id="sym-217609"></a>

## UBuoyancySubsystem::FindOverlappingWaterBodies

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 423 · function

```
bool UBuoyancySubsystem::FindOverlappingWaterBodies(const FBox BoundingBox,bool ComputePlane,FVector & ClosestWaterPlaneLocation,FVector & ClosestWaterPlaneNormal,FVector & ClosestWaterPlaneVelocity,TArray<const TSharedPtr<FBuoyancyWaterSplineData>> & CollisionWaterBodySplineData)
```

AST · строки 423–541

```
430 Вызывает check(IsInGameThread())
432 Если (!SplineData && !ComputePlane)
434   Возвращает false
437 Объявляет — FCollisionShape BoxShape = FCollisionShape::MakeBox(BoundingBox.GetExtent());
439 Объявляет — FCollisionQueryParams QueryParams;
440 Записывает в QueryParams.bTraceComplex значение false
441 Записывает в QueryParams.bReturnPhysicalMaterial значение false
443 Объявляет — FCollisionObjectQueryParams ObjectQueryParams;
444 Вызывает ObjectQueryParams.AddObjectTypesToQuery(BuoyancySettings.WaterCollisionChannel)
446 Объявляет — TArray<FOverlapResult> Overlaps;
449 Объявляет — bool bHit = GetWorld()->OverlapMultiByObjectType( Overlaps, BoundingBox.GetCenter(), FQuat::Identity, ObjectQueryParams, BoxShape, QueryParams );
458 Вызывает CollisionWaterBodySplineData.Empty()
460 Объявляет — bool bFoundWaterBody = false;
463 Если (bHit)
465   Объявляет — float MinDistance = TNumericLimits <float>::Max();
467   Перебор — for (const FOverlapResult& Result : Overlaps)
469     Объявляет — UWaterBodyComponent* WaterBodyComponent = Cast<UWaterBodyComponent>(Result.Component->GetAttachParent());
470     Если (WaterBodyComponent)
472       Если (ComputePlane)
474         Объявляет — const TValueOrError<FWaterBodyQueryResult, EWaterBodyQueryError> QueryResult = WaterBodyComponent->TryQueryWaterInfoClosestToWorldLocation(BoundingBox.GetCenter(), EWaterBodyQueryFlags::ComputeLocation | EWaterBodyQueryFlags::ComputeNormal | EWaterBodyQueryFlags::ComputeVelocity | EWaterBodyQueryFlags::ComputeDepth);
481         Если (!QueryResult.HasValue())
483           Переходит к следующей итерации — continue;
486         Объявляет — const FWaterBodyQueryResult &WaterCollisionResult = QueryResult.GetValue();
488         Объявляет — const FVector WaterPlaneLocation = WaterCollisionResult.GetWaterPlaneLocation();
489         Объявляет — const FVector WaterPlaneNormal = WaterCollisionResult.GetWaterPlaneNormal();
490         Объявляет — const FVector WaterPlaneVelocity = WaterCollisionResult.GetVelocity();
492         Объявляет — const float DistanceToInput = FVector::Distance(WaterPlaneLocation, BoundingBox.GetCenter());
494         Если (DistanceToInput < MinDistance && WaterCollisionResult.GetWaterPlaneDepth() > SMALL_NUMBER)
496           Записывает в bFoundWaterBody значение true
498           Записывает в MinDistance значение DistanceToInput
500           Записывает в ClosestWaterPlaneLocation значение WaterPlaneLocation
501           Записывает в ClosestWaterPlaneNormal значение WaterPlaneNormal
502           Записывает в ClosestWaterPlaneVelocity значение WaterPlaneVelocity
505       Иначе
507         Перебор — for (UPrimitiveComponent* WaterPrimitiveComponent : WaterBodyComponent->GetCollisionComponents(true))
510           Если (WaterPrimitiveComponent)
512             Объявляет — FBodyInstance& BodyInstance = WaterPrimitiveComponent->BodyInstance;
513             Если (BodyInstance.IsValidBodyInstance())
515               Объявляет — Chaos::FSingleParticlePhysicsProxy* WaterProxy = BodyInstance.GetPhysicsActor();
520               Если (WaterProxy)
522                 Объявляет — Chaos::FRigidBodyHandle_External& Body_External = WaterProxy->GetGameThreadAPI();
524                 Объявляет — const TSharedPtr<FBuoyancyWaterSplineData> *TmpData = SplineData->GetData_PT(WaterProxy->GetGameThreadAPI());
525                 Если (TmpData)
527                   Записывает в bFoundWaterBody значение true
528                   Вызывает CollisionWaterBodySplineData.Add(*TmpData)
537   Возвращает bFoundWaterBody
540 Возвращает false
```

<a id="sym-217610"></a>

## UBuoyancySubsystem::UpdateSplineData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 543 · function

```
void UBuoyancySubsystem::UpdateSplineData()
```

AST с фрагментами · строки 543–636

```
545 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_UpdateWaterBodiesList)
547 Если (bWaterObjectsChanged == false)
549   Завершает вызов без значения
552 Если (SplineData == nullptr)
554   Завершает вызов без значения
557 Если (FWaterBodyManager* WaterBodyManager = UWaterSubsystem::GetWaterBodyManager(GetWorld()))
560   Записывает в bWaterObjectsChanged значение false
566   Вызывает SplineData->ClearData_GT(false)
569   Вызывает WaterBodyManager->ForEachWaterBodyComponent(GetWorld(), [this](UWaterBodyComponent* WaterBodyComponent) { // Get the metadata object if there is one, and the spline component UWaterSplineMetadata* SplineMetadata = WaterBodyComponent->GetWaterSplineMetadata(); UBakedShallowWaterSimulationComponent *BakedSim = WaterBodyComponent->GetBakedShallowWaterSimulation(); if (const UWaterSplineComponent* SplineComponent = WaterBodyComponent->GetWaterSpline()) { // Copy out water spline data into a shared ptr, to be associated with all // child particles and marshaled to PT. const Chaos::FRigidTransform3 WaterTransform = WaterBodyComponent->GetComponentTransform(); const TOptional<FInterpCurveFloat> EmptyOptionalFloat; // Build wave data if this water body has Gerstner waves TSharedPtr<FBuoyancyWaveData> WaveData; if (bBuoyancyUseWaves && WaterBodyComponent->HasWaves()) { if (UWaterWavesBase* WavesBase = WaterBodyComponent->GetWaterWaves()) { if (const UGerstnerWaterWaves* GerstnerWaves = Cast<UGerstnerWaterWaves>(WavesBase->GetWaterWaves())) { WaveData = MakeShared<FBuoyancyGerstnerWaveData>( GerstnerWaves->GetGerstnerWaves(), GerstnerWaves->GetMaxWaveHeight(), WaterBodyComponent->TargetWaveMaskDepth); } } } const float OceanFallbackDepth = OceanFallbackDepthCVar ? OceanFallbackDepthCVar->GetFloat() : 0.f; TSharedPtr<FBuoyancyWaterSplineData> WaterSplineData = MakeShared<FBuoyancyWaterSplineData>( WaterTransform, SplineComponent->GetSplinePointsPosition(), WaterBodyComponent->GetWaterBodyType(), SplineMetadata ? SplineMetadata->RiverWidth : EmptyOptionalFloat, SplineMetadata ? SplineMetadata->WaterVelocityScalar : EmptyOptionalFloat, bUseShallowWaterSimulation && WaterBodyComponent->UseBakedSimulationForQueriesAndPhysics() ? BakedSim->BakedSimulationData : nullptr, WaveData, SplineMetadata ? SplineMetadata->Depth : EmptyOptionalFloat, WaterBodyComponent->GetChannelDepth(), WaterBodyComponent->CurveSettings.CurveRampWidth, WaterBodyComponent->CurveSettings.ChannelEdgeOffset, OceanFallbackDepth ); // Go over each physics object in each primitive component which was generated // from this spline, and associate the spline with the particle. for (UPrimitiveComponent* WaterPrimitiveComponent : WaterBodyComponent->GetCollisionComponents(true)) { // Add each object (probably just one) to the objects list if (WaterPrimitiveComponent) { FBodyInstance& BodyInstance = WaterPrimitiveComponent->BodyInstance; if (BodyInstance.IsValidBodyInstance()) { if (Chaos::FSingleParticlePhysicsProxy* WaterProxy = BodyInstance.GetPhysicsActor()) { SplineData->SetData_GT(WaterProxy->GetGameThreadAPI(), WaterSplineData); } } } } } return true; })
```

<a id="sym-217611"></a>

## UBuoyancySubsystem::UpdateSplineData::__anona47499530202

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 570 · function

```
UBuoyancySubsystem::UpdateSplineData::__anona47499530202(UWaterBodyComponent* WaterBodyComponent)
```

Лямбда AST · строки 570–634

```
569 Захват лямбды — [this]
572 Объявляет — UWaterSplineMetadata* SplineMetadata = WaterBodyComponent->GetWaterSplineMetadata();
573 Объявляет — UBakedShallowWaterSimulationComponent *BakedSim = WaterBodyComponent->GetBakedShallowWaterSimulation();
575 Если (const UWaterSplineComponent* SplineComponent = WaterBodyComponent->GetWaterSpline())
579   Объявляет — const Chaos::FRigidTransform3 WaterTransform = WaterBodyComponent->GetComponentTransform();
580   Объявляет — const TOptional<FInterpCurveFloat> EmptyOptionalFloat;
583   Объявляет — TSharedPtr<FBuoyancyWaveData> WaveData;
584   Если (bBuoyancyUseWaves && WaterBodyComponent->HasWaves())
586     Если (UWaterWavesBase* WavesBase = WaterBodyComponent->GetWaterWaves())
588       Если (const UGerstnerWaterWaves* GerstnerWaves = Cast<UGerstnerWaterWaves>(WavesBase->GetWaterWaves()))
590         Записывает в WaveData значение MakeShared<FBuoyancyGerstnerWaveData>( GerstnerWaves->GetGerstnerWaves(), GerstnerWaves->GetMaxWaveHeight(), WaterBodyComponent->TargetWaveMaskDepth)
598   Объявляет — const float OceanFallbackDepth = OceanFallbackDepthCVar ? OceanFallbackDepthCVar->GetFloat() : 0.f;
600   Объявляет — TSharedPtr<FBuoyancyWaterSplineData> WaterSplineData = MakeShared<FBuoyancyWaterSplineData>( WaterTransform, SplineComponent->GetSplinePointsPosition(), WaterBodyComponent->GetWaterBodyType(), SplineMetadata ? SplineMetadata->RiverWidth : EmptyOptionalFloat, SplineMetadata ? SplineMetadata->WaterVelocityScalar : EmptyOptionalFloat, bUseShallowWaterSimulation && WaterBodyComponent->UseBakedSimulationForQueriesAndPhysics() ? BakedSim->BakedSimulationData : nullptr, WaveData, SplineMetadata ? SplineMetadata->Depth : EmptyOptionalFloat, WaterBodyComponent->GetChannelDepth(), WaterBodyComponent->CurveSettings.CurveRampWidth, WaterBodyComponent->CurveSettings.ChannelEdgeOffset, OceanFallbackDepth );
617   Перебор — for (UPrimitiveComponent* WaterPrimitiveComponent : WaterBodyComponent->GetCollisionComponents(true))
620     Если (WaterPrimitiveComponent)
622       Объявляет — FBodyInstance& BodyInstance = WaterPrimitiveComponent->BodyInstance;
623       Если (BodyInstance.IsValidBodyInstance())
625         Если (Chaos::FSingleParticlePhysicsProxy* WaterProxy = BodyInstance.GetPhysicsActor())
627           Вызывает SplineData->SetData_GT(WaterProxy->GetGameThreadAPI(), WaterSplineData)
633 Возвращает true
```

<a id="sym-217612"></a>

## UBuoyancySubsystem::UpdateBuoyancySettings

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 638 · function

```
void UBuoyancySubsystem::UpdateBuoyancySettings()
```

AST с фрагментами · строки 638–650

```
640 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_UpdateBuoyancySettings)
642 Если (SimCallback)
644   Если (FBuoyancySubsystemSimCallbackInput* AsyncInput = SimCallback->GetProducerInputData_External())
646     Записывает в bBuoyancySettingsChanged значение false
647     Записывает в AsyncInput->BuoyancySettings значение MakeUnique<FBuoyancySettings>(BuoyancySettings)
```

<a id="sym-217613"></a>

## UBuoyancySubsystem::UpdateWaveReferenceTime

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 652 · function

```
void UBuoyancySubsystem::UpdateWaveReferenceTime()
```

AST · строки 652–666

```
654 Если (SimCallback)
656   Если (FBuoyancySubsystemSimCallbackInput* AsyncInput = SimCallback->GetProducerInputData_External())
658     Объявляет — float Time = 0.f;
659     Если (UWaterSubsystem* WaterSubsystem = UWaterSubsystem::GetWaterSubsystem(GetWorld()))
661       Записывает в Time значение WaterSubsystem->GetWaterTimeSeconds()
663     Записывает в AsyncInput->WaveReferenceTime значение Time
```

<a id="sym-217614"></a>

## UBuoyancySubsystem::ProcessSurfaceTouchCallbacks

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 668 · function

```
void UBuoyancySubsystem::ProcessSurfaceTouchCallbacks()
```

AST с фрагментами · строки 668–760

```
670 Операция — SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_DispatchCallbacks) UWorld* World = GetWorld()
673 Если (World == nullptr)
675   Завершает вызов без значения
678 Объявляет — FPhysScene* PhysScene = World->GetPhysicsScene();
679 Если (PhysScene == nullptr)
681   Завершает вызов без значения
684 Цикл с условием — while (Chaos::TSimCallbackOutputHandle<FBuoyancySubsystemSimCallbackOutput> AsyncOutput = SimCallback->PopFutureOutputData_External())
687   Перебор — for (const FBuoyancySubsystemSimCallbackOutput::FSurfaceTouch& SurfaceTouch : AsyncOutput->SurfaceTouches)
690     Если ((SurfaceTouch.Flag & BuoyancySettings.SurfaceTouchCallbackFlags) == 0)
692       Переходит к следующей итерации — continue;
696     Объявляет — UPrimitiveComponent* WaterComponent = PhysScene->GetOwningComponent<UPrimitiveComponent>(SurfaceTouch.WaterProxy);
697     Объявляет — UPrimitiveComponent* RigidComponent = PhysScene->GetOwningComponent<UPrimitiveComponent>(SurfaceTouch.RigidProxy);
700     Если (WaterComponent == nullptr || RigidComponent == nullptr)
703       Переходит к следующей итерации — continue;
707     Объявляет — AWaterBody* WaterActor = WaterComponent->GetOwner<AWaterBody>();
709     Объявляет — const auto DispatchEvent = [&](AActor* Actor) { // TODO: Actor relevancy check? // If the actor implements the event interface, call the surface touched callback if (IBuoyancyEventInterface* InterfaceInstance = Cast<IBuoyancyEventInterface>(Actor)) { switch (SurfaceTouch.Flag) { case EBuoyancyEventFlags::Begin: InterfaceInstance->OnSurfaceTouchBegin_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); IBuoyancyEventInterface::Execute_OnSurfaceTouchBegin( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); break; case EBuoyancyEventFlags::Continue: InterfaceInstance->OnSurfaceTouching_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); IBuoyancyEventInterface::Execute_OnSurfaceTouching( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); break; case EBuoyancyEventFlags::End: InterfaceInstance->OnSurfaceTouchEnd_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); IBuoyancyEventInterface::Execute_OnSurfaceTouchEnd( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel); break; } } };
748     Вызывает DispatchEvent(WaterActor)
749     Вызывает DispatchEvent(RigidComponent->GetOwner())
752   Ветка препроцессора — #if WITH_BUOYANCY_MEMORY_TRACKING
754     Если (AsyncOutput->AllocatedSize.IsSet())
756       Записывает в SimCallback_AllocatedSize значение *AsyncOutput->AllocatedSize
```

<a id="sym-217615"></a>

## UBuoyancySubsystem::ProcessSurfaceTouchCallbacks::__anona47499530302

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 710 · function

```
UBuoyancySubsystem::ProcessSurfaceTouchCallbacks::__anona47499530302(AActor* Actor)
```

Лямбда AST · строки 710–746

```
709 Захват лямбды — [&]
714 Если (IBuoyancyEventInterface* InterfaceInstance = Cast<IBuoyancyEventInterface>(Actor))
716   Выбор ветви — switch (SurfaceTouch.Flag)
718     Ветка EBuoyancyEventFlags::Begin
719       Вызывает InterfaceInstance->OnSurfaceTouchBegin_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
722       Вызывает IBuoyancyEventInterface::Execute_OnSurfaceTouchBegin( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
725       Выходит из ближайшего цикла или switch — break;
727     Ветка EBuoyancyEventFlags::Continue
728       Вызывает InterfaceInstance->OnSurfaceTouching_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
731       Вызывает IBuoyancyEventInterface::Execute_OnSurfaceTouching( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
734       Выходит из ближайшего цикла или switch — break;
736     Ветка EBuoyancyEventFlags::End
737       Вызывает InterfaceInstance->OnSurfaceTouchEnd_Native( WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
740       Вызывает IBuoyancyEventInterface::Execute_OnSurfaceTouchEnd( Actor, WaterActor, WaterComponent, RigidComponent, SurfaceTouch.Vol, SurfaceTouch.CoM, SurfaceTouch.Vel)
743       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-217616"></a>

## UBuoyancySubsystem::GetStatId

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 762 · function

```
TStatId UBuoyancySubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UBuoyancySubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 762–765

```
764 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UBuoyancySubsystem, STATGROUP_Tickables)
```

<a id="sym-217617"></a>

## UBuoyancySubsystem::OnWaterBodyAdded

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 767 · function

```
void UBuoyancySubsystem::OnWaterBodyAdded(UWaterBodyComponent * WaterBodyComponent)
```

Выполняет присваивание bWaterObjectsChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–770

```
769 Записывает в bWaterObjectsChanged значение true
```

<a id="sym-217618"></a>

## UBuoyancySubsystem::OnWaterBodyRemoved

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 772 · function

```
void UBuoyancySubsystem::OnWaterBodyRemoved(UWaterBodyComponent * WaterBodyComponent)
```

Выполняет присваивание bWaterObjectsChanged из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 772–775

```
774 Записывает в bWaterObjectsChanged значение true
```

<a id="sym-217619"></a>

## UBuoyancySubsystem::GetSolver

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 777 · function

```
Chaos::FPhysicsSolver * UBuoyancySubsystem::GetSolver() const
```

AST · строки 777–791

```
779 Если (UWorld* World = GetWorld())
781   Если (FPhysScene* Scene = World->GetPhysicsScene())
783     Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
785       Возвращает Solver
790 Возвращает nullptr
```

<a id="sym-217620"></a>

## FBuoyancySubsystemSimCallbackInput::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 798 · function

```
void FBuoyancySubsystemSimCallbackInput::Reset()
```

AST · строки 798–804

```
800 Вызывает SplineData.Reset()
801 Вызывает BuoyancySettings.Reset()
802 Вызывает NetMode.Reset()
803 Вызывает WaveReferenceTime.Reset()
```

<a id="sym-217621"></a>

## FBuoyancySubsystemSimCallbackOutput::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 806 · function

```
void FBuoyancySubsystemSimCallbackOutput::Reset()
```

AST · строки 806–813

```
808 Вызывает SurfaceTouches.Reset()
810 Ветка препроцессора — #if WITH_BUOYANCY_MEMORY_TRACKING
811   Вызывает AllocatedSize.Reset()
```

<a id="sym-217622"></a>

## FBuoyancySubsystemSimCallback::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 815 · function

```
SIZE_T FBuoyancySubsystemSimCallback::GetAllocatedSize() const
```

AST · строки 815–820

```
817 Возвращает BuoyancyParticleData.GetAllocatedSize() + SplineKeyCache.GetAllocatedSize()
```

<a id="sym-217623"></a>

## FBuoyancySubsystemSimCallback::OnPreSimulate_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 822 · function

```
void FBuoyancySubsystemSimCallback::OnPreSimulate_Internal()
```

AST с фрагментами · строки 822–903

```
824 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_OnPreSimulate)
827 Если (const FBuoyancySubsystemSimCallbackInput* Input = GetConsumerInput_Internal())
829   Если (Input->NetMode.IsSet())
831     Записывает в NetMode значение *Input->NetMode
834   Если (Input->SplineData.IsSet())
836     Записывает в SplineData значение *Input->SplineData
839     Если (!bUseAccurateIntegrationForSplines)
841       Вызывает SplineKeyCache.Reset()
853     Вызывает BuoyancyParticleData.Interactions.Reset()
854     Вызывает BuoyancyParticleData.SubmersionMetaData.Reset()
855     Вызывает BuoyancyParticleData.PrevSubmersionMetaData.Reset()
858   Если (Input->BuoyancySettings.IsValid())
860     Записывает в BuoyancySettings значение MoveTemp(Input->BuoyancySettings)
863     Если (!bUseAccurateIntegrationForSplines)
865       Вызывает SplineKeyCache.SetGridSize(BuoyancySettings->SplineKeyCacheGridSize)
866       Вызывает SplineKeyCache.SetCacheLimit(BuoyancySettings->SplineKeyCacheLimit)
870   Если (Input->WaveReferenceTime.IsSet())
872     Записывает в WaveReferenceTime значение *Input->WaveReferenceTime
877 Если (BuoyancySettings.IsValid() == false)
879   Завершает вызов без значения
883 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
884   Если (bBuoyancyDebugDraw)
887     Если (BuoyancySettings->bSplineKeyCacheGrid && !bUseAccurateIntegrationForSplines)
889       Вызывает SplineKeyCache.ForEachSplineKey([this](const FBuoyancyWaterSplineData& WaterSpline, const FVector& LocalPos, float SplineKey) { // Draw a box representing this spline's grid cell const FVector WorldPos = WaterSpline.Transform.TransformPosition(LocalPos); Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(WorldPos, FVector(SplineKeyCache.GetGridSize() * .5f), FQuat::Identity, FColor::White, false, -1.f, -1, 1.f); // Draw an arrow from the center to the closest const FVector ClosestPointLocal = WaterSpline.Position.Eval(SplineKey); const FVector ClosestPoint = WaterSpline.Transform.TransformPosition(ClosestPointLocal); Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldPos, ClosestPoint, 20.f, FColor::Silver, false, -1.f, -1, 1.f); })
```

<a id="sym-217624"></a>

## FBuoyancySubsystemSimCallback::OnPreSimulate_Internal::__anona47499530402

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 890 · function

```
FBuoyancySubsystemSimCallback::OnPreSimulate_Internal::__anona47499530402(const FBuoyancyWaterSplineData& WaterSpline, const FVector& LocalPos, float SplineKey)
```

Лямбда AST · строки 890–899

```
889 Захват лямбды — [this]
892 Объявляет — const FVector WorldPos = WaterSpline.Transform.TransformPosition(LocalPos);
893 Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugBox(WorldPos, FVector(SplineKeyCache.GetGridSize() * .5f), FQuat::Identity, FColor::White, false, -1.f, -1, 1.f)
896 Объявляет — const FVector ClosestPointLocal = WaterSpline.Position.Eval(SplineKey);
897 Объявляет — const FVector ClosestPoint = WaterSpline.Transform.TransformPosition(ClosestPointLocal);
898 Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(WorldPos, ClosestPoint, 20.f, FColor::Silver, false, -1.f, -1, 1.f)
```

<a id="sym-217625"></a>

## FBuoyancySubsystemSimCallback::OnMidPhaseModification_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 905 · function

```
void FBuoyancySubsystemSimCallback::OnMidPhaseModification_Internal(Chaos::FMidPhaseModifierAccessor & MidPhaseAccessor)
```

AST с фрагментами · строки 905–972

```
907 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_OnMidPhaseModification)
910 Если (NetMode == ENetMode::NM_MAX)
912   Завершает вызов без значения
916 Если (SplineData == nullptr)
918   Завершает вызов без значения
922 Если (BuoyancySettings.IsValid() == false)
924   Завершает вызов без значения
928 Объявляет — Chaos::FPhysicsSolverBase* SolverBase = GetSolver();
929 Если (SolverBase == nullptr)
931   Завершает вызов без значения
935 Объявляет — Chaos::FPBDRigidsSolver& PBDSolver = SolverBase->CastChecked();
938 Объявляет — Chaos::FPBDRigidsEvolution* Evolution = PBDSolver.GetEvolution();
939 Если (Evolution == nullptr)
941   Завершает вызов без значения
947 Вызывает Swap(BuoyancyParticleData.Submersions, BuoyancyParticleData.PrevSubmersions)
948 Вызывает Swap(BuoyancyParticleData.SubmersionMetaData, BuoyancyParticleData.PrevSubmersionMetaData)
951 Вызывает BuoyancyParticleData.Interactions.Reset()
952 Вызывает BuoyancyParticleData.Submersions.Reset()
953 Вызывает BuoyancyParticleData.SubmergedShapes.Reset()
954 Вызывает BuoyancyParticleData.SubmersionMetaData.Reset()
957 Вызывает TrackInteractions(PBDSolver, *Evolution, MidPhaseAccessor)
960 Вызывает ProcessInteractions(*Evolution)
963 Вызывает ApplyBuoyantForces(*Evolution)
966 Вызывает GenerateCallbackData()
968 Ветка препроцессора — #if WITH_BUOYANCY_MEMORY_TRACKING
970   Вызывает GenerateAllocationData()
```

<a id="sym-217626"></a>

## FBuoyancySubsystemSimCallback::TrackInteractions

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 974 · function

```
void FBuoyancySubsystemSimCallback::TrackInteractions(Chaos::FPBDRigidsSolver & PBDSolver,Chaos::FPBDRigidsEvolution & Evolution,Chaos::FMidPhaseModifierAccessor & MidPhaseAccessor)
```

AST с фрагментами · строки 974–1031

```
979 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_VisitMidphases)
984 Вызывает SplineData->VisitData_PT([this, &PBDSolver, &Evolution, &MidPhaseAccessor](Chaos::FUniqueIdx ParticleIdx, const TSharedPtr<FBuoyancyWaterSplineData>& WaterData) { // If the WaterData shared ptr is invalid, skip this one if (WaterData.IsValid() == false) { return; } // Get water body particle proxy from index Chaos::FSingleParticlePhysicsProxy* ParticleProxy = PBDSolver.GetParticleProxy_PT(ParticleIdx); if (ParticleProxy == nullptr || ParticleProxy->GetMarkedDeleted()) { return; } // Get water body particle handle from proxy Chaos::FGeometryParticleHandle* WaterParticle = ParticleProxy->GetHandle_LowLevel(); if (WaterParticle == nullptr) { return; } // Get all midphases which involve this particle Chaos::FMidPhaseModifierParticleRange MidPhases = MidPhaseAccessor.GetMidPhases(WaterParticle); // Loop over all midphases for (auto& MidPhase : MidPhases) { // Make sure we have two valid particles Chaos::FGeometryParticleHandle* OtherParticle = MidPhase.GetOtherParticle(WaterParticle); if (WaterParticle == nullptr || OtherParticle == nullptr) { continue; } // Make sure the non-water particle is backed by a rigid Chaos::FPBDRigidParticleHandle* RigidParticle = OtherParticle->CastToRigidParticle(); if (RigidParticle == nullptr) { continue; } // Finally... we know for sure this is a midphase that we wanna process TrackInteraction(Evolution, WaterParticle, RigidParticle, *WaterData.Get(), MidPhase); } })
```

<a id="sym-217627"></a>

## FBuoyancySubsystemSimCallback::TrackInteractions::__anona47499530502

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 985 · function

```
FBuoyancySubsystemSimCallback::TrackInteractions::__anona47499530502(Chaos::FUniqueIdx ParticleIdx, const TSharedPtr<FBuoyancyWaterSplineData>& WaterData)
```

Лямбда AST · строки 985–1030

```
984 Захват лямбды — [this, &PBDSolver, &Evolution, &MidPhaseAccessor]
987 Если (WaterData.IsValid() == false)
989   Завершает вызов без значения
993 Объявляет — Chaos::FSingleParticlePhysicsProxy* ParticleProxy = PBDSolver.GetParticleProxy_PT(ParticleIdx);
994 Если (ParticleProxy == nullptr || ParticleProxy->GetMarkedDeleted())
996   Завершает вызов без значения
1000 Объявляет — Chaos::FGeometryParticleHandle* WaterParticle = ParticleProxy->GetHandle_LowLevel();
1001 Если (WaterParticle == nullptr)
1003   Завершает вызов без значения
1007 Объявляет — Chaos::FMidPhaseModifierParticleRange MidPhases = MidPhaseAccessor.GetMidPhases(WaterParticle);
1010 Перебор — for (auto& MidPhase : MidPhases)
1013   Объявляет — Chaos::FGeometryParticleHandle* OtherParticle = MidPhase.GetOtherParticle(WaterParticle);
1014   Если (WaterParticle == nullptr || OtherParticle == nullptr)
1017     Переходит к следующей итерации — continue;
1021   Объявляет — Chaos::FPBDRigidParticleHandle* RigidParticle = OtherParticle->CastToRigidParticle();
1022   Если (RigidParticle == nullptr)
1024     Переходит к следующей итерации — continue;
1028   Вызывает TrackInteraction(Evolution, WaterParticle, RigidParticle, *WaterData.Get(), MidPhase)
```

<a id="sym-217628"></a>

## FBuoyancySubsystemSimCallback::QuerySpline

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1033 · function

```
bool FBuoyancySubsystemSimCallback::QuerySpline(const FVector & QueryPos,const FBuoyancyWaterSplineData & WaterSpline,float & ClosestSplineKey,FVector & ClosestPoint,FVector & ClosestPointDerivative,FVector & WaterN)
```

AST с фрагментами · строки 1033–1172

```
1041 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_SplineEvaluation)
1043 Записывает в ClosestSplineKey значение 0
1044 Записывает в ClosestPoint значение FVector::ZeroVector
1045 Записывает в WaterN значение FVector::ZeroVector
1049 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_SplineEvaluation_FindNearest)
1051 Если (BuoyancySettings->bSplineKeyCacheGrid)
1053   Записывает в ClosestSplineKey значение SplineKeyCache.GetClosestSplineKey(WaterSpline, QueryPos)
1055 Иначе
1057   Объявляет — const FVector ParticleLocalPos = WaterSpline.Transform.InverseTransformPosition(QueryPos);
1058   Объявляет — float ParticleDistance;
1059   Записывает в ClosestSplineKey значение WaterSpline.Position.FindNearest(ParticleLocalPos, ParticleDistance)
1063 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_SplineEvaluation_Eval)
1064 Записывает в ClosestPoint значение WaterSpline.Transform.TransformPosition(WaterSpline.Position.Eval(ClosestSplineKey))
1071 Записывает в ClosestPointDerivative значение WaterSpline.Transform.TransformVector( WaterSpline.Position.EvalDerivative(ClosestSplineKey))
1075 Если (WaterSpline.BodyType == EWaterBodyType::River)
1082   Объявляет — const FVector SplineRight = FVector::CrossProduct(FVector::UpVector, ClosestPointDerivative);
1083   Объявляет — const FVector SplineUp = FVector::CrossProduct(ClosestPointDerivative, SplineRight);
1084   Записывает в WaterN значение SplineUp.GetSafeNormal()
1086 Иначе
1088   Записывает в WaterN значение FVector::UpVector
1092 Объявляет — const FVector Diff = ClosestPoint - QueryPos;
1093 Объявляет — const FVector LateralDiff = Diff - (WaterN * FVector::DotProduct(WaterN, Diff));
1097 Выбор ветви — switch (WaterSpline.BodyType)
1099   Ветка EWaterBodyType::River
1101     Если (WaterSpline.Width.IsSet())
1105       Объявляет — const float Width = WaterSpline.Width->Eval(ClosestSplineKey);
1106       Объявляет — const float DistSq = FVector::DotProduct(LateralDiff, LateralDiff);
1107       Объявляет — const float WidthSq = Width * Width * .25f;
1108       Если (DistSq > WidthSq)
1108         Возвращает false
1110     Выходит из ближайшего цикла или switch — break;
1113   Ветка EWaterBodyType::Lake
1118     Объявляет — const FVector RightVector = FVector::CrossProduct(ClosestPointDerivative, FVector::UpVector);
1119     Объявляет — const float DiffProj = FVector::DotProduct(RightVector, LateralDiff);
1120     Если (DiffProj < SMALL_NUMBER)
1120       Возвращает false
1121     Выходит из ближайшего цикла или switch — break;
1124   Ветка EWaterBodyType::Ocean
1130     Объявляет — const FVector RightVector = FVector::CrossProduct(ClosestPointDerivative, FVector::UpVector);
1131     Объявляет — const float DiffProj = FVector::DotProduct(RightVector, LateralDiff);
1132     Если (DiffProj > SMALL_NUMBER)
1132       Возвращает false
1133     Выходит из ближайшего цикла или switch — break;
1137 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1138   Если (bBuoyancyDebugDraw && !bUseAccurateIntegrationForSplines)
1141     Объявляет — const FColor SplineColor = FColor::Cyan;
1144     Объявляет — const FVector SurfacePoint = ClosestPoint - LateralDiff;
1145     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(QueryPos, SurfacePoint, SplineColor, false, -1.f, -1, 6.f)
1146     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(SurfacePoint, ClosestPoint, SplineColor, false, -1.f, -1, 3.f)
1149     Объявляет — Chaos::FVec3 PrevPoint;
1150     Объявляет — bool bFirst = true;
1151     Цикл — for (float SplineKey = ClosestSplineKey - .1f; SplineKey <= ClosestSplineKey + .1f; SplineKey += .05f)
1153       Объявляет — const FVector SplinePoint = WaterSpline.Transform.TransformPosition(WaterSpline.Position.Eval(SplineKey));
1154       Если (bFirst)
1156         Записывает в bFirst значение false
1158       Иначе
1160         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(PrevPoint, SplinePoint, 15.f, SplineColor, false, -1.f, -1, 3.f)
1162       Записывает в PrevPoint значение SplinePoint
1166     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(SurfacePoint, SurfacePoint + (WaterN * 100.f), 20.f, FColor::Green, false, -1.f, -1, 3.f)
1171 Возвращает true
```

<a id="sym-217629"></a>

## FBuoyancySubsystemSimCallback::TrackInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1174 · function

```
void FBuoyancySubsystemSimCallback::TrackInteraction(Chaos::FPBDRigidsEvolution & Evolution,Chaos::FGeometryParticleHandle * WaterParticle,Chaos::FPBDRigidParticleHandle * RigidParticle,const FBuoyancyWaterSplineData & WaterSpline,Chaos::FMidPhaseModifier & MidPhase)
```

AST с фрагментами · строки 1174–1270

```
1181 Вложенное определение — SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_TrackInteraction)
1190 Объявляет — TSharedPtr<FBuoyancyWaterSampler> WaterSampler = nullptr;
1192 Если (WaterSpline.ShouldSampleFromShallowWaterSimulation())
1195   Объявляет — const FVector ParticlePos = RigidParticle->XCom();
1196   Объявляет — FVector WaterVelocity;
1197   Объявляет — float WaterHeight;
1198   Объявляет — float WaterDepth;
1199   Вызывает WaterSpline.ShallowWaterSimData->SampleShallowWaterSimulationAtPosition(ParticlePos, WaterVelocity, WaterHeight, WaterDepth)
1203   Если (WaterDepth < 1e-5)
1205     Завершает вызов без значения
1208   Объявляет — FVector ClosestWaterPointToParticle = ParticlePos;
1209   Записывает в ClosestWaterPointToParticle.Z значение WaterHeight
1211   Объявляет — const TWeakObjectPtr<UShallowWaterSimulationDataBase> ShallowWaterSimData = WaterSpline.ShallowWaterSimData;
1213   Записывает в WaterSampler значение TSharedPtr<FBuoyancyWaterSampler>(new FBuoyancyShallowWaterSampler(ShallowWaterSimData, ClosestWaterPointToParticle, WaterVelocity))
1215 Иначе
1217   Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_SplineEvaluation)
1219   Объявляет — float ClosestSplineKey = 0;
1220   Объявляет — FVector ClosestPoint = FVector::ZeroVector;
1221   Объявляет — FVector ClosestPointDerivative = FVector::ZeroVector;
1222   Объявляет — FVector WaterN = FVector::ZeroVector;
1225   Объявляет — const FVector ParticlePos = RigidParticle->XCom();
1226   Объявляет — bool IsInslideSpline = QuerySpline(ParticlePos, WaterSpline, ClosestSplineKey, ClosestPoint, ClosestPointDerivative, WaterN);
1227   Если (!IsInslideSpline)
1229     Завершает вызов без значения
1232   Если (bBuoyancyUseWaves && WaterSpline.HasWaves())
1234     Записывает в WaterSampler значение TSharedPtr<FBuoyancyWaterSampler>(new FBuoyancyConstantSplineWithWavesSampler( WaterSpline, ParticlePos, ClosestPoint, ClosestPointDerivative, ClosestSplineKey, WaterN, WaveReferenceTime, bBuoyancyUseSimpleWaves))
1237     Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1238       Если (bBuoyancyDebugDraw)
1240         Объявляет — auto DerivedSampler = StaticCastSharedPtr<FBuoyancyConstantSplineWithWavesSampler>(WaterSampler);
1242         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ParticlePos, ClosestPoint, 20, FColor::Purple, false, -1.f, -1, 2.f)
1244         Объявляет — FVector BottomPoint = ParticlePos;
1245         Объявляет — FVector Vel;
1246         Объявляет — float H, D;
1247         Вызывает DerivedSampler->SampleWaterAtPosition(ParticlePos, Vel, H, D)
1248         Записывает в BottomPoint.Z значение ClosestPoint.Z - D
1249         Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(ParticlePos, BottomPoint, 20, FColor::Purple, false, -1.f, -1, 2.f)
1253   Иначе
1255     Записывает в WaterSampler значение TSharedPtr<FBuoyancyWaterSampler>(new FBuoyancyConstantSplineSampler(WaterSpline, ClosestPoint, ClosestPointDerivative, ClosestSplineKey, WaterN))
1260 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_AddInteraction)
1264 Вызывает BuoyancyParticleData.GetInteractions(*RigidParticle).Add({ RigidParticle, WaterParticle, WaterSampler })
```

<a id="sym-217630"></a>

## FBuoyancySubsystemSimCallback::ProcessInteractions

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1272 · function

```
void FBuoyancySubsystemSimCallback::ProcessInteractions(Chaos::FPBDRigidsEvolution & Evolution)
```

AST с фрагментами · строки 1272–1304

```
1274 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_ProcessInteractions)
1276 Перебор — for (FBuoyancyInteractionArray& ParticleInteractions : BuoyancyParticleData.Interactions)
1279   Вызывает ParticleInteractions.Sort([](const FBuoyancyInteraction& A, const FBuoyancyInteraction& B) { return A.WaterSampler->GetClosestWaterPointToParticle().Z > B.WaterSampler->GetClosestWaterPointToParticle().Z; })
1285   Перебор — for (FBuoyancyInteraction& Interaction : ParticleInteractions)
1287     Если (!Interaction.WaterSampler.IsValid())
1289       Вызывает UE_LOGF(LogBuoyancySubsystem, Warning, "Skipped invalid buoyancy interaction")
1290       Завершает вызов без значения
1292     Иначе
1292       Если (Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ShallowWater || Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ConstantSplineWithWaves || bUseAccurateIntegrationForSplines)
1296         Вызывает ProcessAccurateInteraction(Evolution, Interaction, Interaction.WaterSampler)
1298       Иначе
1300         Вызывает ProcessInteraction(Evolution, Interaction)
```

<a id="sym-217631"></a>

## FBuoyancySubsystemSimCallback::ProcessInteractions::__anona47499530602

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1280 · function

```
FBuoyancySubsystemSimCallback::ProcessInteractions::__anona47499530602(const FBuoyancyInteraction& A, const FBuoyancyInteraction& B)
```

Лямбда AST · строки 1280–1282

```
1279 Захват лямбды — []
1281 Возвращает A.WaterSampler->GetClosestWaterPointToParticle().Z > B.WaterSampler->GetClosestWaterPointToParticle().Z
```

<a id="sym-217632"></a>

## FBuoyancySubsystemSimCallback::ProcessAccurateInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1306 · function

```
void FBuoyancySubsystemSimCallback::ProcessAccurateInteraction(Chaos::FPBDRigidsEvolution & Evolution,FBuoyancyInteraction & Interaction,TSharedPtr<FBuoyancyWaterSampler> WaterSampler)
```

AST с фрагментами · строки 1306–1471

```
1308 Объявляет — const Chaos::FReal DeltaSeconds = GetDeltaTime_Internal();
1310 Объявляет — float SubmergedVol = 0;
1311 Объявляет — Chaos::FVec3 SubmergedCoM = Chaos::FVec3::ZeroVector;
1312 Объявляет — Chaos::FVec3 DragForce = Chaos::FVec3::ZeroVector;
1313 Объявляет — Chaos::FVec3 DragTorque = Chaos::FVec3::ZeroVector;
1314 Объявляет — Chaos::FVec3 BuoyancyForce = Chaos::FVec3::ZeroVector;
1315 Объявляет — Chaos::FVec3 BuoyancyTorque = Chaos::FVec3::ZeroVector;
1316 Объявляет — float TotalParticleVol = 0;
1318 Если (!Interaction.WaterSampler.IsValid())
1320   Вызывает UE_LOGF(LogBuoyancySubsystem, Warning, "Skipped invalid buoyancy interaction ")
1321   Завершает вызов без значения
1323 Иначе
1323   Если (Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ConstantSpline)
1325     Вызывает BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(BuoyancyParticleData, Interaction.RigidParticle, Interaction.WaterParticle, StaticCastSharedPtr<FBuoyancyConstantSplineSampler>(Interaction.WaterSampler), Evolution, DeltaSeconds, BuoyancySettings->WaterDensity, BuoyancySettings->WaterDrag, BuoyancySettings->WaterLift, TotalParticleVol, SubmergedVol, SubmergedCoM, DragForce, DragTorque, BuoyancyForce, BuoyancyTorque)
1331   Иначе
1331     Если (Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ConstantSplineWithWaves)
1333       Вызывает BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(BuoyancyParticleData, Interaction.RigidParticle, Interaction.WaterParticle, StaticCastSharedPtr<FBuoyancyConstantSplineWithWavesSampler>(Interaction.WaterSampler), Evolution, DeltaSeconds, BuoyancySettings->WaterDensity, BuoyancySettings->WaterDrag, BuoyancySettings->WaterLift, TotalParticleVol, SubmergedVol, SubmergedCoM, DragForce, DragTorque, BuoyancyForce, BuoyancyTorque)
1339     Иначе
1339       Если (Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ShallowWater)
1341         Вызывает BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(BuoyancyParticleData, Interaction.RigidParticle, Interaction.WaterParticle, StaticCastSharedPtr<FBuoyancyShallowWaterSampler>(Interaction.WaterSampler), Evolution, DeltaSeconds, BuoyancySettings->WaterDensity, BuoyancySettings->WaterDrag, BuoyancySettings->WaterLift, TotalParticleVol, SubmergedVol, SubmergedCoM, DragForce, DragTorque, BuoyancyForce, BuoyancyTorque)
1350 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_ShallowWaterIntegrateForces)
1352 Объявляет — Chaos::FConstGenericParticleHandle RigidGeneric(Interaction.RigidParticle);
1354 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
1355   Если (bBuoyancyDebugDraw)
1357     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(SubmergedCoM, 20, 10, FColor::Green, false, -1.f, -1, 2.0f)
1358     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(RigidGeneric->PCom(), 20, 10, FColor::Blue, false, -1.f, -1, 2.0f)
1360     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugDirectionalArrow(RigidGeneric->PCom(), RigidGeneric->PCom() + DragForce + BuoyancyForce, 20, FColor::Blue, false, -1.f, -1, 2.f)
1367 Объявляет — const Chaos::FReal InvM = RigidGeneric->InvM();
1368 Объявляет — const Chaos::FMatrix33 WorldInvI = Chaos::Utilities::ComputeWorldSpaceInertia(RigidGeneric->RCom(), RigidGeneric->ConditionedInvI());
1371 Объявляет — const Chaos::FVec3 WorldForce = DragForce + BuoyancyForce;
1372 Объявляет — const Chaos::FVec3 WorldTorque = DragTorque + BuoyancyTorque;
1374 Объявляет — Chaos::FVec3 DeltaV = InvM * BuoyancyForce * DeltaSeconds;
1375 Объявляет — Chaos::FVec3 DeltaW = (WorldInvI * BuoyancyTorque) * DeltaSeconds;
1377 Если (bBuoyancyUseImplicitDrag)
1386   Объявляет — Chaos::FVec3 DeltaVDrag = InvM * DragForce * DeltaSeconds;
1387   Объявляет — Chaos::FVec3 DeltaWDrag = (WorldInvI * DragTorque) * DeltaSeconds;
1390   Объявляет — const Chaos::FVec3 RelativeV = WaterSampler->GetAverageWaterVelocity() - Interaction.RigidParticle->GetV();
1391   Объявляет — const float RelVMag = RelativeV.Size();
1392   Если (RelVMag > UE_SMALL_NUMBER)
1394     Объявляет — const Chaos::FVec3 RelVDir = RelativeV / RelVMag;
1395     Объявляет — const float DragAlongRelV = Chaos::FVec3::DotProduct(DeltaVDrag, RelVDir);
1397     Если (DragAlongRelV > UE_SMALL_NUMBER)
1399       Объявляет — const float ImplicitScale = 1.f / (1.f + DragAlongRelV / RelVMag);
1400       Обновляет DeltaVDrag операцией *= с ImplicitScale
1406   Объявляет — const Chaos::FVec3 W = Interaction.RigidParticle->GetW();
1407   Объявляет — const float WMag = W.Size();
1408   Если (WMag > UE_SMALL_NUMBER)
1410     Объявляет — const Chaos::FVec3 WDir = W / WMag;
1413     Объявляет — const float DragAlongW = -Chaos::FVec3::DotProduct(DeltaWDrag, WDir);
1415     Если (DragAlongW > UE_SMALL_NUMBER)
1417       Объявляет — const float ImplicitScaleW = 1.f / (1.f + DragAlongW / WMag);
1418       Обновляет DeltaWDrag операцией *= с ImplicitScaleW
1422   Обновляет DeltaV операцией += с DeltaVDrag
1423   Обновляет DeltaW операцией += с DeltaWDrag
1425 Иначе
1428   Записывает в DeltaV значение InvM * WorldForce * DeltaSeconds
1429   Записывает в DeltaW значение (WorldInvI * WorldTorque) * DeltaSeconds
1432 Если (SubmergedVol > SMALL_NUMBER)
1436   Объявляет — FBuoyancySubmersion& Submersion = BuoyancyParticleData.GetSubmersion(*Interaction.RigidParticle);
1437   Если (Submersion.Particle != nullptr)
1439     Вызывает ensureMsgf(Submersion.Particle == Interaction.RigidParticle, TEXT("Something went wrong - there's a particle index mismatch in the Submersions sparse array"))
1442   Записывает в Submersion.Particle значение Interaction.RigidParticle
1444   Объявляет — Chaos::FSingleParticlePhysicsProxy* RigidProxy = static_cast<Chaos::FSingleParticlePhysicsProxy*>(Submersion.Particle->PhysicsProxy());
1445   Записывает в Submersion.SyncTimestamp значение RigidProxy->GetSyncTimestamp()
1450   Объявляет — const float TotalSubmergedVol = Submersion.Vol + SubmergedVol;
1451   Записывает в Submersion.CoM значение ((Submersion.CoM * Submersion.Vol) + (SubmergedCoM * SubmergedVol)) / TotalSubmergedVol
1454   Записывает в Submersion.Vol значение TotalSubmergedVol
1457   Объявляет — const float VolRatio = SubmergedVol / TotalSubmergedVol;
1461   Записывает в Submersion.Vel значение FMath::Lerp(Submersion.Vel, WaterSampler->GetAverageWaterVelocity(), VolRatio)
1463   Записывает в Submersion.HasIntegratedQuantities значение true
1464   Записывает в Submersion.DeltaV значение FMath::Lerp(Submersion.DeltaV, DeltaV, VolRatio)
1465   Записывает в Submersion.DeltaW значение FMath::Lerp(Submersion.DeltaW, DeltaW, VolRatio)
1468   Вызывает AddSurfaceTouchCallback(Interaction, Submersion, TotalParticleVol, SubmergedVol, SubmergedCoM)
```

<a id="sym-217633"></a>

## FBuoyancySubsystemSimCallback::ProcessInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1473 · function

```
void FBuoyancySubsystemSimCallback::ProcessInteraction(Chaos::FPBDRigidsEvolution & Evolution,FBuoyancyInteraction & Interaction)
```

AST с фрагментами · строки 1473–1542

```
1475 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_ProcessInteraction)
1477 Объявляет — TSharedPtr<FBuoyancyConstantSplineSampler> ConstantSplineSampler;
1478 Если (!Interaction.WaterSampler.IsValid())
1480   Вызывает UE_LOGF(LogBuoyancySubsystem, Warning, "Skipped invalid buoyancy interaction ")
1481   Завершает вызов без значения
1483 Иначе
1483   Если (Interaction.WaterSampler->GetSamplerType() == EWaterSamplerType::ConstantSpline)
1485     Записывает в ConstantSplineSampler значение StaticCastSharedPtr<FBuoyancyConstantSplineSampler>(Interaction.WaterSampler)
1487   Иначе
1489     Вызывает UE_LOGF(LogBuoyancySubsystem, Warning, "Skipped buoyancy interaction that isn't based on water splines")
1490     Завершает вызов без значения
1494 Объявляет — float SubmergedVol;
1495 Объявляет — Chaos::FVec3 SubmergedCoM;
1496 Объявляет — float TotalVol;
1497 Если (BuoyancyAlgorithms::ComputeSubmergedVolume(BuoyancyParticleData, Evolution, Interaction.RigidParticle, Interaction.WaterParticle, ConstantSplineSampler->GetClosestWaterPointToParticle(), ConstantSplineSampler->WaterN, BuoyancySettings->MaxNumBoundsSubdivisions, BuoyancySettings->MinBoundsSubdivisionVol, SubmergedVol, SubmergedCoM, TotalVol))
1499   Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_BuildSubmersions)
1503   Если (SubmergedVol > SMALL_NUMBER)
1506     Вызывает ConstantSplineSampler->InitializeForSubmersion()
1510     Объявляет — FBuoyancySubmersion& Submersion = BuoyancyParticleData.GetSubmersion(*Interaction.RigidParticle);
1511     Если (Submersion.Particle != nullptr)
1513       Вызывает ensureMsgf(Submersion.Particle == Interaction.RigidParticle, TEXT("Something went wrong - there's a particle index mismatch in the Submersions sparse array"))
1516     Записывает в Submersion.Particle значение Interaction.RigidParticle
1518     Объявляет — Chaos::FSingleParticlePhysicsProxy* RigidProxy = static_cast<Chaos::FSingleParticlePhysicsProxy*>(Submersion.Particle->PhysicsProxy());
1519     Записывает в Submersion.SyncTimestamp значение RigidProxy->GetSyncTimestamp()
1524     Объявляет — const float TotalSubmergedVol = Submersion.Vol + SubmergedVol;
1525     Записывает в Submersion.CoM значение ((Submersion.CoM * Submersion.Vol) + (SubmergedCoM * SubmergedVol)) / TotalSubmergedVol
1528     Записывает в Submersion.Vol значение TotalSubmergedVol
1531     Объявляет — const float VolRatio = SubmergedVol / TotalSubmergedVol;
1532     Объявляет — const FQuat NormRot = FQuat::FindBetweenNormals(Submersion.Norm, ConstantSplineSampler->WaterN);
1533     Записывает в Submersion.Norm значение NormRot.Slerp(FQuat::Identity, NormRot, VolRatio).GetUpVector()
1536     Записывает в Submersion.Vel значение FMath::Lerp(Submersion.Vel, ConstantSplineSampler->WaterVel, VolRatio)
1539     Вызывает AddSurfaceTouchCallback(Interaction, Submersion, TotalVol, SubmergedVol, SubmergedCoM)
```

<a id="sym-217634"></a>

## FBuoyancySubsystemSimCallback::AddSurfaceTouchCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1544 · function

```
void FBuoyancySubsystemSimCallback::AddSurfaceTouchCallback(FBuoyancyInteraction & Interaction,FBuoyancySubmersion & Submersion,float TotalVol,float SubmergedVol,FVector SubmergedCoM)
```

AST с фрагментами · строки 1544–1572

```
1547 Если (BuoyancySettings->SurfaceTouchCallbackFlags != 0 && TotalVol > SubmergedVol * (1.f + UE_KINDA_SMALL_NUMBER))
1550   Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_BuildSubmersionCallbackData) // Proceed only if this CoM is moving fast enough to generate events const
1553   Объявляет — Chaos::FVec3 CoMDiff = Submersion.CoM - Interaction.RigidParticle->XCom();
1554   Объявляет — const Chaos::FVec3 CoMVel = Interaction.RigidParticle->GetV() + Chaos::FVec3::CrossProduct(Interaction.RigidParticle->GetW(), CoMDiff);
1555   Объявляет — const float CoMVelSq = Chaos::FVec3::DotProduct(CoMVel, CoMVel);
1556   Объявляет — const float MinVel = BuoyancySettings->MinVelocityForSurfaceTouchCallback;
1557   Объявляет — const float MinVelSq = MinVel * MinVel;
1559   Если (CoMVelSq > MinVelSq)
1562     Объявляет — FBuoyancySubmersionMetaData& MetaData = BuoyancyParticleData.GetSubmersionMetaData(*Interaction.RigidParticle);
1565     Если (MetaData.WaterContacts.Num() < FBuoyancySubmersionMetaData::MaxNumWaterContacts)
1567       Объявляет — Chaos::FSingleParticlePhysicsProxy* WaterProxy = static_cast<Chaos::FSingleParticlePhysicsProxy*>(Interaction.WaterParticle->PhysicsProxy());
1568       Вызывает MetaData.WaterContacts.Add({ Interaction.WaterParticle, WaterProxy->GetSyncTimestamp(), SubmergedVol, SubmergedCoM, CoMVel })
```

<a id="sym-217635"></a>

## FBuoyancySubsystemSimCallback::ApplyBuoyantForces

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1574 · function

```
void FBuoyancySubsystemSimCallback::ApplyBuoyantForces(Chaos::FPBDRigidsEvolution & Evolution)
```

AST с фрагментами · строки 1574–1633

```
1576 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_ApplyBuoyantForces) // How much time has the sim ticked this frame const
1579 Объявляет — Chaos::FReal DeltaSeconds = GetDeltaTime_Internal();
1582 Объявляет — const Chaos::FPerParticleGravity* PerParticleGravity = &Evolution.GetGravityForces();
1585 Перебор — for (const FBuoyancySubmersion& Submersion : BuoyancyParticleData.Submersions)
1587   Объявляет — Chaos::FVec3 DeltaV;
1588   Объявляет — Chaos::FVec3 DeltaW;
1590   Объявляет — bool IsValidForce = true;
1593   Если (Submersion.HasIntegratedQuantities)
1595     Записывает в DeltaV значение Submersion.DeltaV
1596     Записывает в DeltaW значение Submersion.DeltaW
1598   Иначе
1601     Объявляет — const int32 GravityGroupIndex = Submersion.Particle->GravityGroupIndex();
1602     Объявляет — const Chaos::FVec3 GravityAccel = PerParticleGravity != nullptr && GravityGroupIndex != INDEX_NONE ? (Chaos::FVec3)PerParticleGravity->GetAcceleration(GravityGroupIndex) : Chaos::FVec3::DownVector * 980.f;
1609     Записывает в IsValidForce значение BuoyancyAlgorithms::ComputeBuoyantForce(Submersion.Particle, DeltaSeconds, BuoyancySettings->WaterDensity, BuoyancySettings->WaterDrag, GravityAccel, Submersion.CoM, Submersion.Vol, Submersion.Vel, Submersion.Norm, DeltaV, DeltaW)
1613   Если (IsValidForce)
1615     Записывает в DeltaV значение DeltaV.GetClampedToSize(0.f, BuoyancySettings->MaxDeltaV)
1616     Записывает в DeltaW значение DeltaW.GetClampedToSize(0.f, BuoyancySettings->MaxDeltaW)
1619     Объявляет — const Chaos::FVec3 NewV = Submersion.Particle->GetV() + DeltaV;
1620     Объявляет — const Chaos::FVec3 NewW = Submersion.Particle->GetW() + DeltaW;
1623     Вызывает Submersion.Particle->SetV(NewV)
1624     Вызывает Submersion.Particle->SetW(NewW)
1627     Если (BuoyancySettings->bKeepAwake)
1629       Вызывает Evolution.SetParticleObjectState(Submersion.Particle, Chaos::EObjectStateType::Dynamic)
```

<a id="sym-217636"></a>

## __anona47499530711::IsParticleValid

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1637 · function

```
bool __anona47499530711::IsParticleValid(Chaos::FGeometryParticleHandle * ParticleHandle,TSharedPtr<FProxyTimestampBase,ESPMode::ThreadSafe> SyncTimestamp)
```

AST · строки 1637–1671

```
1639 Если (bBuoyancyCallbackDataParticleValidation == false)
1641   Возвращает true
1644 Если (ParticleHandle == nullptr)
1646   Возвращает false
1649 Если (SyncTimestamp.IsValid() == false)
1651   Возвращает false
1654 Если (SyncTimestamp->bDeleted)
1656   Возвращает false
1659 Объявляет — IPhysicsProxyBase* Proxy = ParticleHandle->PhysicsProxy();
1660 Если (Proxy == nullptr)
1662   Возвращает false
1665 Если (!ensureMsgf(Proxy->GetSyncTimestamp() == SyncTimestamp, TEXT("particle's sync timestamp doesn't match the sync timestamp that was passed to the particle validity check!")))
1667   Возвращает false
1670 Возвращает true
```

<a id="sym-217637"></a>

## FBuoyancySubsystemSimCallback::GenerateCallbackData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1674 · function

```
void FBuoyancySubsystemSimCallback::GenerateCallbackData()
```

AST с фрагментами · строки 1674–1789

```
1676 Если (bBuoyancyCallbackDataEnabled == false)
1678   Завершает вызов без значения
1682 Объявляет — TSparseArray<FBuoyancySubmersion>& PrevSubmersions = BuoyancyParticleData.PrevSubmersions;
1683 Объявляет — TSparseArray<FBuoyancySubmersionMetaData>& MetaDatas = BuoyancyParticleData.SubmersionMetaData;
1684 Объявляет — TSparseArray<FBuoyancySubmersionMetaData>& PrevMetaDatas = BuoyancyParticleData.PrevSubmersionMetaData;
1687 Объявляет — const uint8 CallbackFlags = BuoyancySettings->SurfaceTouchCallbackFlags;
1688 Если (CallbackFlags != 0)
1690   Вызывает SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_ProduceSurfaceTouches)
1693   Объявляет — FBuoyancySubsystemSimCallbackOutput& Output = GetProducerOutputData_Internal();
1697   Вызывает Output.SurfaceTouches.Reserve(MetaDatas.Num() * FBuoyancySubmersionMetaData::MaxNumWaterContacts)
1698   Цикл — for (auto Iter = MetaDatas.CreateIterator(); Iter; ++Iter)
1700     Объявляет — const FBuoyancySubmersionMetaData& MetaData = *Iter;
1701     Объявляет — const int32 ObjectIndex = Iter.GetIndex();
1702     Объявляет — const FBuoyancySubmersion& Submersion = BuoyancyParticleData.Submersions[ObjectIndex];
1706     Объявляет — const bool bPrevSubmerged = PrevMetaDatas.IsValidIndex(ObjectIndex) && PrevMetaDatas.IsAllocated(ObjectIndex);
1709     Объявляет — const EBuoyancyEventFlags TouchFlag = bPrevSubmerged ? EBuoyancyEventFlags::Continue : EBuoyancyEventFlags::Begin;
1717     Если (bPrevSubmerged && (CallbackFlags & EBuoyancyEventFlags::End) != 0)
1719       Вызывает PrevMetaDatas.RemoveAt(ObjectIndex)
1723     Если ((TouchFlag & CallbackFlags) == 0)
1725       Переходит к следующей итерации — continue;
1728     Если (!ensureMsgf(IsParticleValid(Submersion.Particle, Submersion.SyncTimestamp.Pin()), TEXT("Submersion data for buoyancy callback includes invalid submerged particle handle")))
1730       Переходит к следующей итерации — continue;
1734     Перебор — for (const FBuoyancySubmersionMetaData::FWaterContact& WaterContact : MetaData.WaterContacts)
1736       Если (!ensureMsgf(IsParticleValid(WaterContact.Water, WaterContact.SyncTimestamp.Pin()), TEXT("Submersion data for buoyancy callback includes invalid water body particle handle")))
1738         Переходит к следующей итерации — continue;
1741       Вызывает Output.SurfaceTouches.Add({ TouchFlag, Submersion.Particle->PhysicsProxy(), WaterContact.Water->PhysicsProxy(), WaterContact.Vol, WaterContact.CoM, WaterContact.Vel })
1757   Если ((CallbackFlags & EBuoyancyEventFlags::End) != 0)
1759     Цикл — for (auto Iter = PrevMetaDatas.CreateIterator(); Iter; ++Iter)
1761       Объявляет — const FBuoyancySubmersionMetaData& MetaData = *Iter;
1762       Объявляет — const int32 ObjectIndex = Iter.GetIndex();
1763       Объявляет — const FBuoyancySubmersion& Submersion = PrevSubmersions[ObjectIndex];
1765       Если (!IsParticleValid(Submersion.Particle, Submersion.SyncTimestamp.Pin()))
1767         Переходит к следующей итерации — continue;
1770       Перебор — for (const FBuoyancySubmersionMetaData::FWaterContact& WaterContact : MetaData.WaterContacts)
1772         Если (!IsParticleValid(WaterContact.Water, WaterContact.SyncTimestamp.Pin()))
1774           Переходит к следующей итерации — continue;
1777         Вызывает Output.SurfaceTouches.Add({ EBuoyancyEventFlags::End, Submersion.Particle->PhysicsProxy(), WaterContact.Water->PhysicsProxy(), WaterContact.Vol, WaterContact.CoM, WaterContact.Vel })
```

<a id="sym-217638"></a>

## FBuoyancySubsystemSimCallback::GenerateAllocationData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancySubsystem.cpp, строка 1792 · function

```
void FBuoyancySubsystemSimCallback::GenerateAllocationData()
```

AST с фрагментами · строки 1792–1811

```
1794 Вложенное определение — SCOPE_CYCLE_COUNTER(STAT_BuoyancySubsystem_GenerateAllocationData)
```

<a id="sym-217639"></a>

## FSplineKeyCacheGrid::GetClosestSplineKey

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 7 · function

```
float FSplineKeyCacheGrid::GetClosestSplineKey(const FBuoyancyWaterSplineData & WaterSplineData,const Chaos::FVec3 & WorldPosition)
```

AST · строки 7–42

```
9 Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
12 Объявляет — const FVector LocalPosition = WaterSplineData.Transform.InverseTransformPosition(WorldPosition);
15 Объявляет — TMap<Chaos::TVec3<int32>, float>& CacheMap = SplineKeyCache.FindOrAdd(&WaterSplineData);
18 Объявляет — const Chaos::TVec3<int32> CacheKey = GetCacheKey(LocalPosition);
20 Если (const float* ValuePtr = CacheMap.Find(CacheKey))
23   Возвращает *ValuePtr
25 Иначе
29   Если (CacheLimit > 0 && (uint32)CacheMap.Num() >= CacheLimit)
31     Вызывает CacheMap.Reset()
36   Объявляет — const FVector LocalPos = GetLocalPos(CacheKey);
37   Объявляет — float DistanceSq;
38   Объявляет — const float SplineKey = WaterSplineData.Position.FindNearest(LocalPos, DistanceSq);
39   Записывает в CacheMap.Add(CacheKey) значение SplineKey
40   Возвращает SplineKey
```

<a id="sym-217640"></a>

## FSplineKeyCacheGrid::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 44 · function

```
void FSplineKeyCacheGrid::Reset()
```

Передаёт управление SplineKeyCache.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает SplineKeyCache.Reset()
```

<a id="sym-217641"></a>

## FSplineKeyCacheGrid::ForEachSplineKey

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 49 · function

```
void FSplineKeyCacheGrid::ForEachSplineKey(const TFunction<void (const FBuoyancyWaterSplineData &,const FVector &,float)> & Lambda)
```

AST · строки 49–61

```
51 Перебор — for (const TPair<const FBuoyancyWaterSplineData*, TMap<Chaos::TVec3<int32>, float>>& SplinePair : SplineKeyCache)
53   Если (const FBuoyancyWaterSplineData* SplineData = SplinePair.Key)
55     Перебор — for (const TPair<Chaos::TVec3<int32>, float> &KeyPair : SplinePair.Value)
57       Вызывает Lambda(*SplineData, GetLocalPos(KeyPair.Key), KeyPair.Value)
```

<a id="sym-217642"></a>

## FSplineKeyCacheGrid::SetGridSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 63 · function

```
void FSplineKeyCacheGrid::SetGridSize(const float InGridSize)
```

AST · строки 63–72

```
65 Если (InGridSize < 1.f)
67   Завершает вызов без значения
70 Записывает в GridSize значение InGridSize
71 Вызывает Reset()
```

<a id="sym-217643"></a>

## FSplineKeyCacheGrid::SetCacheLimit

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 74 · function

```
void FSplineKeyCacheGrid::SetCacheLimit(const uint32 InCacheLimit)
```

AST · строки 74–78

```
76 Записывает в CacheLimit значение InCacheLimit
77 Вызывает Reset()
```

<a id="sym-217644"></a>

## FSplineKeyCacheGrid::GetGridSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 80 · function

```
float FSplineKeyCacheGrid::GetGridSize() const
```

AST · строки 80–83

```
82 Возвращает GridSize
```

<a id="sym-217645"></a>

## FSplineKeyCacheGrid::GetCacheLimit

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 85 · function

```
uint32 FSplineKeyCacheGrid::GetCacheLimit() const
```

AST · строки 85–88

```
87 Возвращает CacheLimit
```

<a id="sym-217646"></a>

## FSplineKeyCacheGrid::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 90 · function

```
SIZE_T FSplineKeyCacheGrid::GetAllocatedSize() const
```

Возвращает результат SplineKeyCache.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает SplineKeyCache.GetAllocatedSize()
```

<a id="sym-217647"></a>

## FSplineKeyCacheGrid::GetCacheKey

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 95 · function

```
Chaos::TVec3<int32> FSplineKeyCacheGrid::GetCacheKey(const FVector & LocalPos) const
```

AST · строки 95–102

```
97 Объявляет — const float GridSizeInv = 1.f / GridSize;
98 Возвращает Chaos::TVec3<int32>( FMath::FloorToInt32(LocalPos.X * GridSizeInv), FMath::FloorToInt32(LocalPos.Y * GridSizeInv), FMath::FloorToInt32(LocalPos.Z * GridSizeInv))
```

<a id="sym-217648"></a>

## FSplineKeyCacheGrid::GetLocalPos

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaterSplineKeyCacheGrid.cpp, строка 104 · function

```
FVector FSplineKeyCacheGrid::GetLocalPos(const Chaos::TVec3<int32> & CacheKey) const
```

AST · строки 104–110

```
106 Возвращает FVector( ((float)CacheKey[0] + .5f) * GridSize, ((float)CacheKey[1] + .5f) * GridSize, ((float)CacheKey[2] + .5f) * GridSize)
```

<a id="sym-217649"></a>

## FBuoyancyGerstnerWaveData::FBuoyancyGerstnerWaveData

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaveData.cpp, строка 11 · function

```
FBuoyancyGerstnerWaveData::FBuoyancyGerstnerWaveData(const TArray<FGerstnerWave> & InWaveParams,float InMaxWaveHeight,float InTargetWaveMaskDepth)
```

AST · строки 11–19

```
15 Инициализирует — : WaveParams(InWaveParams) , MaxWaveHeightValue(InMaxWaveHeight) , TargetWaveMaskDepth(InTargetWaveMaskDepth)
18 Пустое тело функции.
```

<a id="sym-217650"></a>

## FBuoyancyGerstnerWaveData::GetMaxWaveHeight

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaveData.cpp, строка 21 · function

```
float FBuoyancyGerstnerWaveData::GetMaxWaveHeight() const
```

AST · строки 21–24

```
23 Возвращает MaxWaveHeightValue
```

<a id="sym-217651"></a>

## FBuoyancyGerstnerWaveData::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaveData.cpp, строка 26 · function

```
float FBuoyancyGerstnerWaveData::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InTime) const
```

AST · строки 26–31

```
29 Объявляет — FVector WorldPosition(FLargeWorldRenderPosition(InPosition).GetOffset());
30 Возвращает GerstnerWaveEvaluation::GetSimpleWaveHeightAtPosition(WaveParams, WorldPosition, InTime, /*bBlendLWCTiles=*/true)
```

<a id="sym-217652"></a>

## FBuoyancyGerstnerWaveData::GetWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaveData.cpp, строка 33 · function

```
float FBuoyancyGerstnerWaveData::GetWaveHeightAtPosition(const FVector & InPosition,float InTime,FVector & OutNormal) const
```

AST · строки 33–38

```
36 Объявляет — FVector WorldPosition(FLargeWorldRenderPosition(InPosition).GetOffset());
37 Возвращает GerstnerWaveEvaluation::GetWaveHeightAtPosition(WaveParams, WorldPosition, InTime, OutNormal, /*bBlendLWCTiles=*/true)
```

<a id="sym-217653"></a>

## FBuoyancyGerstnerWaveData::GetWaveAttenuationFactor

Plugins/Experimental/Buoyancy/Source/Runtime/Private/BuoyancyWaveData.cpp, строка 40 · function

```
float FBuoyancyGerstnerWaveData::GetWaveAttenuationFactor(const FVector & Position,float InWaterDepth) const
```

AST · строки 40–49

```
44 Если (TargetWaveMaskDepth <= UE_SMALL_NUMBER)
46   Возвращает 1.f
48 Возвращает GerstnerWaveEvaluation::GetWaveAttenuationFactor(InWaterDepth, TargetWaveMaskDepth)
```

<a id="sym-217654"></a>

## BuoyancyAlgorithms::FBuoyancyShape::FBuoyancyShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 55 · function

```
BuoyancyAlgorithms::FBuoyancyShape::FBuoyancyShape()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-217655"></a>

## BuoyancyAlgorithms::FBuoyancyShape::~FBuoyancyShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 57 · prototype

```
BuoyancyAlgorithms::FBuoyancyShape::~FBuoyancyShape()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217656"></a>

## BuoyancyAlgorithms::FBuoyancyShape::Initialize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 59 · prototype

```
void BuoyancyAlgorithms::FBuoyancyShape::Initialize()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217657"></a>

## BuoyancyAlgorithms::FBuoyancyShape::NumVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 61 · prototype

```
int32 BuoyancyAlgorithms::FBuoyancyShape::NumVertices() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217658"></a>

## BuoyancyAlgorithms::FBuoyancyShape::NumEdges

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 62 · prototype

```
int32 BuoyancyAlgorithms::FBuoyancyShape::NumEdges() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217659"></a>

## BuoyancyAlgorithms::FBuoyancyShape::NumFaces

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 63 · prototype

```
int32 BuoyancyAlgorithms::FBuoyancyShape::NumFaces() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217660"></a>

## BuoyancyAlgorithms::FBuoyancyShape::NumFaceVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 64 · prototype

```
int BuoyancyAlgorithms::FBuoyancyShape::NumFaceVertices(const int Index) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217661"></a>

## BuoyancyAlgorithms::FBuoyancyShape::NumMaxIntersectionsPoints

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 65 · prototype

```
int BuoyancyAlgorithms::FBuoyancyShape::NumMaxIntersectionsPoints() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217662"></a>

## BuoyancyAlgorithms::FBuoyancyShape::GetVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 67 · prototype

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyShape::GetVertex(int32 Index) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217663"></a>

## BuoyancyAlgorithms::FBuoyancyShape::GetEdgeVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 68 · prototype

```
void BuoyancyAlgorithms::FBuoyancyShape::GetEdgeVertices(int EdgeIndex,int32 & OutIndex0,int32 & OutIndex1) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217664"></a>

## BuoyancyAlgorithms::FBuoyancyShape::GetFaceVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 69 · prototype

```
int32 BuoyancyAlgorithms::FBuoyancyShape::GetFaceVertex(const int FaceIndex,const int FaceVertexIndex) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217665"></a>

## BuoyancyAlgorithms::FBuoyancyShape::GetFaceEdge

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 70 · prototype

```
int32 BuoyancyAlgorithms::FBuoyancyShape::GetFaceEdge(const int FaceIndex,const int FaceEdgeIndex) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217666"></a>

## BuoyancyAlgorithms::FBuoyancyShape::GetCenter

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 72 · prototype

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyShape::GetCenter() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217667"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::FBuoyancyBoxShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 78 · function

```
BuoyancyAlgorithms::FBuoyancyBoxShape::FBuoyancyBoxShape(const Chaos::FAABB3 & InLocalBox)
```

AST · строки 78–78

```
78 Инициализирует — : LocalBox(InLocalBox)
78 Пустое тело функции.
```

<a id="sym-217668"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::Initialize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 80 · function

```
void BuoyancyAlgorithms::FBuoyancyBoxShape::Initialize()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-217669"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::NumVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 82 · function

```
int32 BuoyancyAlgorithms::FBuoyancyBoxShape::NumVertices() const
```

AST · строки 82–82

```
82 Возвращает 8
```

<a id="sym-217670"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::NumEdges

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 83 · function

```
int32 BuoyancyAlgorithms::FBuoyancyBoxShape::NumEdges() const
```

AST · строки 83–83

```
83 Возвращает 12
```

<a id="sym-217671"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::NumFaces

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 84 · function

```
int32 BuoyancyAlgorithms::FBuoyancyBoxShape::NumFaces() const
```

AST · строки 84–84

```
84 Возвращает 6
```

<a id="sym-217672"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::NumFaceVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 85 · function

```
int BuoyancyAlgorithms::FBuoyancyBoxShape::NumFaceVertices(const int Index) const
```

AST · строки 85–85

```
85 Возвращает 4
```

<a id="sym-217673"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::NumMaxIntersectionsPoints

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 86 · function

```
int BuoyancyAlgorithms::FBuoyancyBoxShape::NumMaxIntersectionsPoints() const
```

AST · строки 86–86

```
86 Возвращает 6
```

<a id="sym-217674"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::GetVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 88 · function

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyBoxShape::GetVertex(int32 Index) const
```

Возвращает результат LocalBox.GetVertex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает LocalBox.GetVertex(Index)
```

<a id="sym-217675"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::GetEdgeVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 90 · function

```
void BuoyancyAlgorithms::FBuoyancyBoxShape::GetEdgeVertices(int EdgeIndex,int32 & OutIndex0,int32 & OutIndex1) const
```

AST · строки 90–95

```
92 Объявляет — const Chaos::FAABBEdge CurrEdge = LocalBox.GetEdge(EdgeIndex);
93 Записывает в OutIndex0 значение CurrEdge.VertexIndex0
94 Записывает в OutIndex1 значение CurrEdge.VertexIndex1
```

<a id="sym-217676"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::GetFaceVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 97 · function

```
int32 BuoyancyAlgorithms::FBuoyancyBoxShape::GetFaceVertex(const int FaceIndex,const int FaceVertexIndex) const
```

AST · строки 97–97

```
97 Возвращает LocalBox.GetFace(FaceIndex).VertexIndex[FaceVertexIndex]
```

<a id="sym-217677"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::GetFaceEdge

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 98 · function

```
int32 BuoyancyAlgorithms::FBuoyancyBoxShape::GetFaceEdge(const int FaceIndex,const int FaceEdgeIndex) const
```

AST · строки 98–98

```
98 Возвращает LocalBox.GetFace(FaceIndex).EdgeIndex[FaceEdgeIndex]
```

<a id="sym-217678"></a>

## BuoyancyAlgorithms::FBuoyancyBoxShape::GetCenter

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 99 · function

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyBoxShape::GetCenter() const
```

Возвращает результат LocalBox.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает LocalBox.GetCenter()
```

<a id="sym-217679"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::FBuoyancyConvexShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 108 · function

```
BuoyancyAlgorithms::FBuoyancyConvexShape::FBuoyancyConvexShape(const Chaos::FConvex * InConvex)
```

AST · строки 108–108

```
108 Инициализирует — : Convex(InConvex)
108 Пустое тело функции.
```

<a id="sym-217680"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::Initialize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 110 · prototype

```
void BuoyancyAlgorithms::FBuoyancyConvexShape::Initialize()
```

[Разбор связанной реализации](symbols-0218.md#sym-217577)

<a id="sym-217681"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::NumVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 112 · function

```
int32 BuoyancyAlgorithms::FBuoyancyConvexShape::NumVertices() const
```

Возвращает результат Convex->NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает Convex->NumVertices()
```

<a id="sym-217682"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::NumEdges

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 113 · function

```
int32 BuoyancyAlgorithms::FBuoyancyConvexShape::NumEdges() const
```

Возвращает результат Convex->NumEdges без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает Convex->NumEdges()
```

<a id="sym-217683"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::NumFaces

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 114 · function

```
int32 BuoyancyAlgorithms::FBuoyancyConvexShape::NumFaces() const
```

AST · строки 114–114

```
114 Возвращает Convex->GetFaces().Num()
```

<a id="sym-217684"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::NumFaceVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 115 · function

```
int BuoyancyAlgorithms::FBuoyancyConvexShape::NumFaceVertices(const int Index) const
```

Возвращает результат Convex->NumPlaneVertices с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает Convex->NumPlaneVertices(Index)
```

<a id="sym-217685"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::NumMaxIntersectionsPoints

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 118 · function

```
int BuoyancyAlgorithms::FBuoyancyConvexShape::NumMaxIntersectionsPoints() const
```

Возвращает результат Convex->NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает Convex->NumVertices()
```

<a id="sym-217686"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::GetVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 119 · function

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyConvexShape::GetVertex(int32 Index) const
```

Возвращает результат Convex->GetVertex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает Convex->GetVertex(Index)
```

<a id="sym-217687"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::GetEdgeVertices

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 121 · function

```
void BuoyancyAlgorithms::FBuoyancyConvexShape::GetEdgeVertices(int EdgeIndex,int32 & OutIndex0,int32 & OutIndex1) const
```

AST · строки 121–125

```
123 Записывает в OutIndex0 значение Convex->GetEdgeVertex(EdgeIndex, 0)
124 Записывает в OutIndex1 значение Convex->GetEdgeVertex(EdgeIndex, 1)
```

<a id="sym-217688"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::GetFaceVertex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 127 · function

```
int32 BuoyancyAlgorithms::FBuoyancyConvexShape::GetFaceVertex(const int FaceIndex,const int FaceVertexIndex) const
```

Возвращает результат Convex->GetPlaneVertex с аргументами FaceIndex, FaceVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает Convex->GetPlaneVertex(FaceIndex, FaceVertexIndex)
```

<a id="sym-217689"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::GetFaceEdge

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 128 · function

```
int32 BuoyancyAlgorithms::FBuoyancyConvexShape::GetFaceEdge(const int FaceIndex,const int FaceEdgeIndex) const
```

AST · строки 128–132

```
130 Объявляет — const int32 HalfEdgeIndex = Convex->GetPlaneHalfEdge(FaceIndex, FaceEdgeIndex);
131 Возвращает HalfEdgeToEdge[HalfEdgeIndex]
```

<a id="sym-217690"></a>

## BuoyancyAlgorithms::FBuoyancyConvexShape::GetCenter

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 134 · function

```
Chaos::FVec3 BuoyancyAlgorithms::FBuoyancyConvexShape::GetCenter() const
```

Возвращает результат Convex->GetCenterOfMass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает Convex->GetCenterOfMass()
```

<a id="sym-217691"></a>

## BuoyancyAlgorithms::ComputeParticleVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 144 · prototype

```
Chaos::FRealSingle BuoyancyAlgorithms::ComputeParticleVolume(const Chaos::FPBDRigidsEvolutionGBF & Evolution,const Chaos::FGeometryParticleHandle * Particle)
```

Комментарий исходника

```
Compute the effective volume of an entire particle based on its material
density and mass.
```

<a id="sym-217692"></a>

## BuoyancyAlgorithms::ComputeShapeVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 148 · prototype

```
Chaos::FRealSingle BuoyancyAlgorithms::ComputeShapeVolume(const Chaos::FGeometryParticleHandle * Particle,const bool UseBoundingBoxVolume=true)
```

Комментарий исходника

```
Compute the effective volume of a shape. This method must reflect the
maximum possible output value of the non-scaled ComputeSubmergedVolume.
```

<a id="sym-217693"></a>

## BuoyancyAlgorithms::ComputeShapeVolumes

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 151 · prototype

```
void BuoyancyAlgorithms::ComputeShapeVolumes(const Chaos::FGeometryParticleHandle * Particle,Chaos::FRealSingle & OutBBoxVol,Chaos::FRealSingle & OutGeomVol)
```

Комментарий исходника

```
Compute both bounding box and geometric shape volumes in a single traversal.
```

<a id="sym-217694"></a>

## BuoyancyAlgorithms::ScaleSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 154 · prototype

```
void BuoyancyAlgorithms::ScaleSubmergedVolume(const Chaos::FPBDRigidsEvolutionGBF & Evolution,const Chaos::FGeometryParticleHandle * Particle,const bool UseBoundingBoxVolume,Chaos::FRealSingle & SubmergedVol,Chaos::FRealSingle & TotalVol)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 359](symbols-0218.md#sym-217561) · [строка 1423](symbols-0218.md#sym-217576)

<a id="sym-217695"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 158 · prototype

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const Chaos::FPBDRigidsEvolutionGBF & Evolution,const Chaos::FGeometryParticleHandle * ParticleA,const Chaos::FGeometryParticleHandle * ParticleB,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,Chaos::FVec3 & SubmergedCoM,float & TotalVol)
```

Комментарий исходника

```
Compute an approximate volume and center of mass of particle B submerged in particle A,
adjusting for the volume of the object based on the material density and mass of the object
```

<a id="sym-217696"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 161 · prototype

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const Chaos::FGeometryParticleHandle * ParticleA,const Chaos::FGeometryParticleHandle * ParticleB,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,Chaos::FVec3 & SubmergedCoM)
```

Комментарий исходника

```
Compute an approximate volume and center of mass of particle B submerged in particle A
```

<a id="sym-217697"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 164 · prototype

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const Chaos::FPBDRigidsEvolutionGBF & Evolution,const Chaos::FGeometryParticleHandle * SubmergedParticle,const Chaos::FGeometryParticleHandle * WaterParticle,const FVector & WaterX,const FVector & WaterN,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,Chaos::FVec3 & SubmergedCoM,float & TotalVol)
```

Комментарий исходника

```
Compute submerged volume given a single waterlevel
```

<a id="sym-217698"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 166 · prototype

```
bool BuoyancyAlgorithms::ComputeSubmergedVolume(FBuoyancyParticleData & ParticleData,const Chaos::FGeometryParticleHandle * SubmergedParticle,const Chaos::FGeometryParticleHandle * WaterParticle,const FVector & WaterX,const FVector & WaterN,int32 NumSubdivisions,float MinVolume,float & SubmergedVol,Chaos::FVec3 & SubmergedCoM)
```

Реализация для этой записи пока не установлена.

<a id="sym-217699"></a>

## BuoyancyAlgorithms::ComputeSubmergedBounds

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 171 · prototype

```
bool BuoyancyAlgorithms::ComputeSubmergedBounds(const FVector & SurfacePointLocal,const FVector & SurfaceNormalLocal,const Chaos::FAABB3 & RigidBox,Chaos::FAABB3 & OutSubmergedBounds)
```

Комментарий исходника

```
Given an OOBB and a water level, generate another OOBB which is 1. entirely contained
within the input OOBB and 2. entirely contains the portion of the OOBB which is submerged
below the water level.
```

<a id="sym-217700"></a>

## BuoyancyAlgorithms::SubdivideBounds

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 175 · prototype

```
bool BuoyancyAlgorithms::SubdivideBounds(const Chaos::FAABB3 & Bounds,int32 NumSubdivisions,float MinVolume,TArray<Chaos::FAABB3> & OutBounds)
```

Комментарий исходника

```
Given a bounds object, recursively subdivide it in eighths to a fixed maximum depth and
a fixed minimum smallest subdivision volume.
```

<a id="sym-217701"></a>

## BuoyancyAlgorithms::ComputeBuoyantForce

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 179 · prototype

```
bool BuoyancyAlgorithms::ComputeBuoyantForce(const Chaos::FPBDRigidParticleHandle * RigidParticle,const float DeltaSeconds,const float WaterDensity,const float WaterDrag,const Chaos::FVec3 & GravityAccelVec,const Chaos::FVec3 & SubmergedCoM,const float SubmergedVol,const Chaos::FVec3 & WaterVel,const Chaos::FVec3 & WaterN,Chaos::FVec3 & OutDeltaV,Chaos::FVec3 & OutDeltaW)
```

Комментарий исходника

```
Given a rigid particle and it's submerged CoM and Volume, compute delta velocities for
integrated buoyancy forces on an object
```

<a id="sym-217702"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 186 · prototype

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForParticle(FBuoyancyParticleData & ParticleData,const Chaos::FGeometryParticleHandle * SubmergedParticle,const Chaos::FGeometryParticleHandle * WaterParticle,TSharedPtr<SamplerType> WaterSampler,const Chaos::FPBDRigidsEvolution & Evolution,const float DeltaSeconds,const float WaterDensity,const float WaterDrag,const float WaterLift,float & OutTotalParticleVol,float & OutTotalSubmergedVol,Chaos::FVec3 & OutTotalSubmergedCoM,Chaos::FVec3 & OutTotalDragForce,Chaos::FVec3 & OutTotalDragTorque,Chaos::FVec3 & OutTotalBuoyancyForce,Chaos::FVec3 & OutTotalBuoyancyTorque)
```

Употребления имени в той же области · [строка 1325](symbols-0218.md#sym-217632)

Комментарий исходника

```
given a particle, loop over the contained shapes and accumulate force/torque/submerged CoM values
Drag/lift and buoyancy forces are output separately to allow semi-implicit drag integration.
```

<a id="sym-217703"></a>

## BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 197 · prototype

```
void BuoyancyAlgorithms::ComputeSubmergedVolumeAndForcesForShape(const Chaos::FGeometryParticleHandle * SubmergedParticle,const ShapeType & BoxShape,const Chaos::FPBDRigidsEvolution & Evolution,float DeltaSeconds,const float WaterDensity,const float WaterDrag,const float WaterLift,const float ParticleVol,const float ShapeVol,const Chaos::FRigidTransform3 & ShapeWorldTransform,TSharedPtr<SamplerType> WaterSampler,float & OutSubmergedVol,Chaos::FVec3 & OutSubmergedCoM,Chaos::FVec3 & OutForce,Chaos::FVec3 & OutTorque,Chaos::FVec3 & OutBuoyancyForce,Chaos::FVec3 & OutBuoyancyTorque)
```

[Разбор связанной реализации](symbols-0218.md#sym-217572)

Комментарий исходника

```
given a shape, compute the submerged volume and accumulate forces
this is done in a single function call because of the iterative nature of the algorithm
```

<a id="sym-217704"></a>

## BuoyancyAlgorithms::FindAllIntersectionPoints

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 208 · prototype

```
void BuoyancyAlgorithms::FindAllIntersectionPoints(const Chaos::FVec3 & WaterP,const Chaos::FVec3 & WaterN,const ShapeType & BoxShape,const TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> & WorldVertexPosition,const TArray<bool,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxVerticesPerShape>> & VertexIsUnderwater,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxEdgesPerShape>> & EdgeIntersectionPoints,int32 & NumIntersections,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> & OutOrderedIntersectionPoints,FVector & OutIntersectionCenter)
```

[Разбор связанной реализации](symbols-0218.md#sym-217573)

Комментарий исходника

```
find intersection points between a plane and aabbox
```

<a id="sym-217705"></a>

## BuoyancyAlgorithms::SortIntersectionPointsByAngle

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 216 · prototype

```
void BuoyancyAlgorithms::SortIntersectionPointsByAngle(const Chaos::FVec3 & WaterN,const Chaos::FVec3 & IntersectionCenter,const TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxEdgesPerShape>> & EdgeIntersectionPoints,int32 NumIntersections,TArray<FVector,TInlineAllocator<FBuoyancyShapeTopologyLimits::MaxIntersectionPointsPerShape>> & OutOrderedIntersectionPoints)
```

[Разбор связанной реализации](symbols-0218.md#sym-217574)

Комментарий исходника

```
sort intersection points by angle
```

<a id="sym-217706"></a>

## BuoyancyAlgorithms::EdgePlaneIntersection

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 221 · prototype

```
bool BuoyancyAlgorithms::EdgePlaneIntersection(const Chaos::FVec3 & WaterP,const Chaos::FVec3 & WaterN,const Chaos::FVec3 & V0,const Chaos::FVec3 & V1,Chaos::FVec3 & IntersectionPoint)
```

[Разбор связанной реализации](symbols-0218.md#sym-217575)

<a id="sym-217707"></a>

## BuoyancyAlgorithms::ComputeTriangleAreaAndVolume

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 224 · function

```
void BuoyancyAlgorithms::ComputeTriangleAreaAndVolume(const FVector & V0,const FVector & V1,const FVector & V2,const FVector & MeshCenterPoint,FVector & OutTriangleBaryCenter,FVector & OutNormal,float & OutArea,float & OutVolume)
```

AST · строки 224–246

```
228 Записывает в OutTriangleBaryCenter значение (V0 + V1 + V2) / 3.
231 Объявляет — const FVector A = V0 - MeshCenterPoint;
232 Объявляет — const FVector B = V1 - MeshCenterPoint;
233 Объявляет — const FVector C = V2 - MeshCenterPoint;
234 Объявляет — const FVector N = A.Cross(B);
236 Записывает в OutVolume значение FMath::Abs((N.Dot(C)) / 6.f)
238 Записывает в OutNormal значение (V1 - V0).Cross(V2 - V0)
239 Объявляет — float NormalLength = OutNormal.Length();
242 Обновляет OutNormal операцией /= с NormalLength
245 Записывает в OutArea значение .5 * NormalLength
```

<a id="sym-217708"></a>

## BuoyancyAlgorithms::ComputeFluidForceForTriangle

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 249 · function

```
void BuoyancyAlgorithms::ComputeFluidForceForTriangle(const float WaterDrag,const float WaterLift,const float WaterDensity,const float DeltaSeconds,const Chaos::FVec3 & ParticleV,const Chaos::FVec3 & ParticleW,const FVector WorldCoM,const FVector & TriBaryCenter,const FVector & TriNormal,const float TriArea,const float TetVolume,const FVector & WaterVelocity,const FVector & WaterP,const FVector & WaterN,FVector & OutTotalWorldForce,FVector & OutTotalWorldTorque)
```

AST · строки 249–306

```
256 Записывает в OutTotalWorldForce значение FVector(0, 0, 0)
257 Записывает в OutTotalWorldTorque значение FVector(0, 0, 0)
259 Объявляет — const Chaos::FVec3 WorldForcePosition = TriBaryCenter;
260 Объявляет — const Chaos::FVec3 WorldCOMToForcePos = WorldForcePosition - WorldCoM;
263 Объявляет — const Chaos::FVec3 WaterVelocityOnPlane = WaterVelocity - WaterVelocity.Dot(WaterN) * WaterN;
267 Объявляет — const Chaos::FVec3 SubmergedParticleVelocity = ParticleV + Chaos::FVec3::CrossProduct(ParticleW, WorldCOMToForcePos);
270 Объявляет — const Chaos::FVec3 RelativeVelocity = WaterVelocityOnPlane - SubmergedParticleVelocity;
271 Объявляет — const float RelativeVelocityMag = RelativeVelocity.Length();
275 Объявляет — const float FacingTest = RelativeVelocity.Dot(TriNormal);
277 Если (RelativeVelocityMag < SMALL_NUMBER || FacingTest < 0.f)
279   Завершает вызов без значения
287 Объявляет — const float FluidA = TriArea * RelativeVelocity.Dot(TriNormal) / RelativeVelocityMag;
288 Объявляет — const Chaos::FVec3 DragForce = .5 * WaterDensity * RelativeVelocityMag * RelativeVelocity * FluidA * WaterDrag;
290 Объявляет — const Chaos::FVec3 LiftCrossProd = TriNormal.Cross(RelativeVelocity);
291 Объявляет — const float LiftCrossProdLength = LiftCrossProd.Length();
293 Объявляет — Chaos::FVec3 LiftForce = {0.0, 0.0, 0.0};
294 Если (LiftCrossProdLength > SMALL_NUMBER)
296   Записывает в LiftForce значение .5 * WaterDensity * RelativeVelocityMag * RelativeVelocity.Cross(LiftCrossProd / LiftCrossProdLength) * FluidA * WaterLift
299 Объявляет — const Chaos::FVec3 ForceFromWaterVelocity = DragForce + LiftForce;
302 Объявляет — const Chaos::FVec3 TorqueFromWaterVelocity = Chaos::FVec3::CrossProduct(WorldCOMToForcePos, ForceFromWaterVelocity);
304 Обновляет OutTotalWorldForce операцией += с ForceFromWaterVelocity
305 Обновляет OutTotalWorldTorque операцией += с TorqueFromWaterVelocity
```

<a id="sym-217709"></a>

## BuoyancyAlgorithms::ComputeBuoyantForceForShape

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyAlgorithms.h, строка 309 · prototype

```
void BuoyancyAlgorithms::ComputeBuoyantForceForShape(const Chaos::FPBDRigidsEvolution & Evolution,const Chaos::FPBDRigidParticleHandle * RigidParticle,const float DeltaSeconds,const float WaterDensity,const float ParticleVol,const float ShapeVol,const Chaos::FVec3 & SubmergedCoM,const float SubmergedVol,const Chaos::FVec3 & WaterN,Chaos::FVec3 & OutWorldBuoyantForce,Chaos::FVec3 & OutWorldBuoyantTorque)
```

[Разбор связанной реализации](symbols-0218.md#sym-217576)

Комментарий исходника

```
compute the force the buoyancy exerts on a shape
```

<a id="sym-217710"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventFlags.h, строка 16 · prototype

```
ENUM_CLASS_FLAGS(EBuoyancyEventFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-217711"></a>

## IBuoyancyEventInterface::OnSurfaceTouchBegin_Native

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 29 · prototype

```
void IBuoyancyEventInterface::OnSurfaceTouchBegin_Native(UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217712"></a>

## IBuoyancyEventInterface::OnSurfaceTouching_Native

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 40 · prototype

```
void IBuoyancyEventInterface::OnSurfaceTouching_Native(UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217713"></a>

## IBuoyancyEventInterface::OnSurfaceTouchEnd_Native

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 51 · prototype

```
void IBuoyancyEventInterface::OnSurfaceTouchEnd_Native(UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217714"></a>

## IBuoyancyEventInterface::OnSurfaceTouchBegin

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 64 · prototype

```
UE_API void IBuoyancyEventInterface::OnSurfaceTouchBegin(class AWaterBody * WaterBodyActor,UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 64–64

```
64 Объявляет событие IBuoyancyEventInterface::OnSurfaceTouchBegin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-217715"></a>

## IBuoyancyEventInterface::OnSurfaceTouching

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 77 · prototype

```
UE_API void IBuoyancyEventInterface::OnSurfaceTouching(class AWaterBody * WaterBodyActor,UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 77–77

```
77 Объявляет событие IBuoyancyEventInterface::OnSurfaceTouching для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-217716"></a>

## IBuoyancyEventInterface::OnSurfaceTouchEnd

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyEventInterface.h, строка 90 · prototype

```
UE_API void IBuoyancyEventInterface::OnSurfaceTouchEnd(class AWaterBody * WaterBodyActor,UPrimitiveComponent * WaterComponent,UPrimitiveComponent * SubmergedComponent,float SubmergedVolume,const FVector & SubmergedCenterOfMass,const FVector & SubmergedVelocity)
```

Явное объявление · строки 90–90

```
90 Объявляет событие IBuoyancyEventInterface::OnSurfaceTouchEnd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-217717"></a>

## Buoyancy::FBuoyancyField::FBuoyancyField

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 18 · function

```
Buoyancy::FBuoyancyField::FBuoyancyField(const Chaos::Softs::FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 18–24

```
18 Инициализирует — : Chaos::Softs::FVelocityAndPressureField(PropertyCollection), ClothDensityInWaterIndex(PropertyCollection), WaterDensityIndex(PropertyCollection), WaterTurbulenceRatioIndex(PropertyCollection)
23 Пустое тело функции.
```

<a id="sym-217718"></a>

## Buoyancy::FBuoyancyField::FBuoyancyField

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 26 · function

```
Buoyancy::FBuoyancyField::FBuoyancyField(const Chaos::Softs::FSolverParticlesRange & Particles,const Chaos::FTriangleMesh * TriangleMesh,const Chaos::Softs::FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<Chaos::FRealSingle>> & Weightmaps,Chaos::FSolverReal WorldScale,TSharedPtr<Chaos::Softs::FExternalForces> InExternalForces)
```

AST · строки 26–39

```
32 Инициализирует — : Chaos::Softs::FVelocityAndPressureField(Particles, TriangleMesh, PropertyCollection, Weightmaps, WorldScale), ClothDensityInWaterIndex(PropertyCollection), WaterDensityIndex(PropertyCollection), WaterTurbulenceRatioIndex(PropertyCollection), ExternalForces(InExternalForces)
38 Пустое тело функции.
```

<a id="sym-217719"></a>

## Buoyancy::FBuoyancyField::FBuoyancyField

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 42 · function

```
Buoyancy::FBuoyancyField::FBuoyancyField()
```

AST · строки 42–47

```
42 Инициализирует — : Chaos::Softs::FVelocityAndPressureField(), ClothDensityInWaterIndex(ForceInit), WaterDensityIndex(ForceInit), WaterTurbulenceRatioIndex(ForceInit)
46 Пустое тело функции.
```

<a id="sym-217720"></a>

## Buoyancy::FBuoyancyField::~FBuoyancyField

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 49 · function

```
Buoyancy::FBuoyancyField::~FBuoyancyField()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-217721"></a>

## Buoyancy::FBuoyancyField::Apply

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 51 · prototype

```
void Buoyancy::FBuoyancyField::Apply(Chaos::Softs::FSolverParticlesRange & InParticles,const Chaos::FSolverReal Dt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-217722"></a>

## Buoyancy::FBuoyancyField::SetPropertiesAndBuoyancy

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 53 · prototype

```
void Buoyancy::FBuoyancyField::SetPropertiesAndBuoyancy(const Chaos::Softs::FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<Chaos::FRealSingle>> & Weightmaps,FSolverReal WorldScale,bool bEnableAerodynamics,const FSolverVec3 & SolverWind,const Chaos::FRotation3 & LocalSpaceRotation=Chaos::FRotation3::Identity,const Chaos::Softs::FSolverReal LocalSpaceScale=(Chaos::Softs::FSolverReal)1.,const Chaos::FSolverVec3 LocalSpaceLocation=FSolverVec3::ZeroVector,const Chaos::FRotation3 & ReferenceSpaceRotation=Chaos::FRotation3::Identity)
```

Реализация для этой записи пока не установлена.

<a id="sym-217723"></a>

## Buoyancy::FBuoyancyField::PreSimulate_GameThread

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 65 · prototype

```
void Buoyancy::FBuoyancyField::PreSimulate_GameThread(float DeltaTime,const UWorld * World,const FBox BoundingBox)
```

[Разбор связанной реализации](symbols-0218.md#sym-217579)

<a id="sym-217724"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 67 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(ClothDensityInWater,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-217725"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 68 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(WaterDensity,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-217726"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 69 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(WaterTurbulenceRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-217727"></a>

## Buoyancy::FBuoyancyField::CalculateForce

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 73 · function

```
FSolverVec3 Buoyancy::FBuoyancyField::CalculateForce(FSolverVec3 N,const FSolverVec3 & SurfaceVelocity,const FSolverReal SubmergedTriArea,const FSolverVec3 & FluidVelocity,const FSolverReal CdI,const FSolverReal CdO,const FSolverReal ClI,const FSolverReal ClO,const FSolverReal Cp,const FSolverReal MaxVelocitySquared) const
```

AST · строки 73–89

```
75 Вызывает checkSlow(MaxVelocitySquared > (FSolverReal)0)
79 Объявляет — FSolverVec3 V = FluidVelocity - SurfaceVelocity;
82 Объявляет — const FSolverReal RelVelocitySquared = V.SquaredLength();
83 Если (RelVelocitySquared > MaxVelocitySquared)
85   Обновляет V операцией *= с FMath::Sqrt(MaxVelocitySquared / RelVelocitySquared)
88 Возвращает CalculateForceLowLevel(V, N, QuarterWaterRho, (FSolverReal) 2. * SubmergedTriArea, CdI, CdO, ClI, ClO, Cp, WaterTurbulenceRatio)
```

<a id="sym-217728"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 105 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(ClothDensityInWater,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-217729"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 106 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(WaterDensity,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-217730"></a>

## Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyField.h, строка 107 · prototype

```
Buoyancy::FBuoyancyField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(WaterTurbulenceRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-217731"></a>

## FBuoyancyWaterSampler::FBuoyancyWaterSampler

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 28 · function

```
FBuoyancyWaterSampler::FBuoyancyWaterSampler()
```

AST · строки 28–31

```
28 Инициализирует — : SamplerType(EWaterSamplerType::Invalid), bUsePerShapeWaterPlane(true), ClosestWaterPointToParticle(0,0,0), AverageVelocity(0,0,0)
30 Пустое тело функции.
```

<a id="sym-217732"></a>

## FBuoyancyWaterSampler::~FBuoyancyWaterSampler

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 33 · prototype

```
FBuoyancyWaterSampler::~FBuoyancyWaterSampler()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217733"></a>

## FBuoyancyWaterSampler::UsePerShapeWaterPlane

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 35 · function

```
bool FBuoyancyWaterSampler::UsePerShapeWaterPlane() const
```

AST · строки 35–35

```
35 Возвращает bUsePerShapeWaterPlane
```

<a id="sym-217734"></a>

## FBuoyancyWaterSampler::GetClosestWaterPointToParticle

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 36 · function

```
FVector FBuoyancyWaterSampler::GetClosestWaterPointToParticle() const
```

AST · строки 36–36

```
36 Возвращает ClosestWaterPointToParticle
```

<a id="sym-217735"></a>

## FBuoyancyWaterSampler::GetAverageWaterVelocity

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 39 · function

```
FVector FBuoyancyWaterSampler::GetAverageWaterVelocity() const
```

AST · строки 39–39

```
39 Возвращает AverageVelocity
```

<a id="sym-217736"></a>

## FBuoyancyWaterSampler::InitializeForSubmersion

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 40 · function

```
void FBuoyancyWaterSampler::InitializeForSubmersion()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-217737"></a>

## FBuoyancyWaterSampler::SampleWaterAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 41 · prototype

```
void FBuoyancyWaterSampler::SampleWaterAtPosition(const FVector & WorldPosition,FVector & OutVelocity,float & OutHeight,float & OutDepth) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217738"></a>

## FBuoyancyWaterSampler::SampleVelocityAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 42 · prototype

```
FVector FBuoyancyWaterSampler::SampleVelocityAtPosition(const FVector & WorldPosition) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217739"></a>

## FBuoyancyWaterSampler::SampleNormalAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 43 · prototype

```
FVector FBuoyancyWaterSampler::SampleNormalAtPosition(const FVector & WorldPosition) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217740"></a>

## FBuoyancyWaterSampler::GetSamplerType

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 45 · function

```
EWaterSamplerType FBuoyancyWaterSampler::GetSamplerType() const
```

AST · строки 45–45

```
45 Возвращает SamplerType
```

<a id="sym-217741"></a>

## FBuoyancyShallowWaterSampler::FBuoyancyShallowWaterSampler

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 57 · function

```
FBuoyancyShallowWaterSampler::FBuoyancyShallowWaterSampler(const TWeakObjectPtr<UShallowWaterSimulationDataBase> InWaterSampler,const FVector & InClosestWaterPointToParticle,const FVector & InAverageVelocity)
```

AST · строки 57–64

```
57 Инициализирует — : WaterSampler(InWaterSampler)
60 Записывает в SamplerType значение EWaterSamplerType::ShallowWater
61 Записывает в bUsePerShapeWaterPlane значение true
62 Записывает в ClosestWaterPointToParticle значение InClosestWaterPointToParticle
63 Записывает в AverageVelocity значение InAverageVelocity
```

<a id="sym-217742"></a>

## FBuoyancyShallowWaterSampler::SampleWaterAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 66 · function

```
void FBuoyancyShallowWaterSampler::SampleWaterAtPosition(const FVector & WorldPosition,FVector & OutVelocity,float & OutHeight,float & OutDepth) const
```

AST · строки 66–78

```
68 Если (WaterSampler.IsValid() && WaterSampler->HasValidData())
70   Вызывает WaterSampler->SampleShallowWaterSimulationAtPosition(WorldPosition, OutVelocity, OutHeight, OutDepth)
72 Иначе
74   Записывает в OutVelocity значение {0.f,0.f,0.f}
75   Записывает в OutHeight значение 0.f
76   Записывает в OutDepth значение 0.f
```

<a id="sym-217743"></a>

## FBuoyancyShallowWaterSampler::SampleVelocityAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 80 · function

```
FVector FBuoyancyShallowWaterSampler::SampleVelocityAtPosition(const FVector & WorldPosition) const
```

AST · строки 80–91

```
82 Объявляет — FVector WaterVelocity = {0,0,0};
84 Если (WaterSampler.IsValid() && WaterSampler->HasValidData())
86   Объявляет — float TmpWaterVal;
87   Вызывает WaterSampler->SampleShallowWaterSimulationAtPosition(WorldPosition, WaterVelocity, TmpWaterVal, TmpWaterVal)
90 Возвращает WaterVelocity
```

<a id="sym-217744"></a>

## FBuoyancyShallowWaterSampler::SampleNormalAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 93 · function

```
FVector FBuoyancyShallowWaterSampler::SampleNormalAtPosition(const FVector & WorldPosition) const
```

AST · строки 93–103

```
95 Если (WaterSampler.IsValid() && WaterSampler->HasValidData())
97   Возвращает WaterSampler->ComputeShallowWaterSimulationNormalAtPosition(WorldPosition)
99 Иначе
101   Возвращает FVector(0,0,1)
```

<a id="sym-217745"></a>

## FBuoyancyConstantSplineSampler::FBuoyancyConstantSplineSampler

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 115 · function

```
FBuoyancyConstantSplineSampler::FBuoyancyConstantSplineSampler(const FBuoyancyWaterSplineData & InWaterSpline,const FVector & InClosestPoint,const FVector & InClosestPointDerivative,const float InClosestSplineKey,const FVector & InWaterN)
```

AST · строки 115–124

```
117 Инициализирует — : WaterSpline(InWaterSpline), ClosestPointDerivative(InClosestPointDerivative), ClosestSplineKey(InClosestSplineKey), WaterN(InWaterN), WaterVel(FVector(0, 0, 0)), WaterVelSet(false)
120 Записывает в SamplerType значение EWaterSamplerType::ConstantSpline
121 Записывает в bUsePerShapeWaterPlane значение false
122 Записывает в ClosestWaterPointToParticle значение InClosestPoint
123 Записывает в AverageVelocity значение WaterVel
```

<a id="sym-217746"></a>

## FBuoyancyConstantSplineSampler::InitializeForSubmersion

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 126 · function

```
void FBuoyancyConstantSplineSampler::InitializeForSubmersion()
```

AST · строки 126–133

```
128 Записывает в WaterVel значение WaterSpline.Velocity.IsSet() ? WaterSpline.Velocity->Eval(ClosestSplineKey) * ClosestPointDerivative.GetSafeNormal() : Chaos::FVec3::ZeroVector
132 Записывает в AverageVelocity значение WaterVel
```

<a id="sym-217747"></a>

## FBuoyancyConstantSplineSampler::SampleWaterAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 135 · function

```
void FBuoyancyConstantSplineSampler::SampleWaterAtPosition(const FVector & WorldPosition,FVector & OutVelocity,float & OutHeight,float & OutDepth) const
```

AST · строки 135–143

```
137 Записывает в OutVelocity значение WaterVel
138 Записывает в OutHeight значение ClosestWaterPointToParticle.Z
142 Записывает в OutDepth значение 1
```

<a id="sym-217748"></a>

## FBuoyancyConstantSplineSampler::SampleVelocityAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 145 · function

```
FVector FBuoyancyConstantSplineSampler::SampleVelocityAtPosition(const FVector & WorldPosition) const
```

AST · строки 145–148

```
147 Возвращает WaterVel
```

<a id="sym-217749"></a>

## FBuoyancyConstantSplineSampler::SampleNormalAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 150 · function

```
FVector FBuoyancyConstantSplineSampler::SampleNormalAtPosition(const FVector & WorldPosition) const
```

AST · строки 150–153

```
152 Возвращает WaterN
```

<a id="sym-217750"></a>

## FBuoyancyConstantSplineWithWavesSampler::FBuoyancyConstantSplineWithWavesSampler

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 171 · function

```
FBuoyancyConstantSplineWithWavesSampler::FBuoyancyConstantSplineWithWavesSampler(const FBuoyancyWaterSplineData & InWaterSpline,const FVector & InParticlePosition,const FVector & InClosestPoint,const FVector & InClosestPointDerivative,const float InClosestSplineKey,const FVector & InWaterN,float InWaveReferenceTime,bool bInUseSimpleWaves=false)
```

AST · строки 171–202

```
180 Инициализирует — : WaterSpline(InWaterSpline) , SplineBaseHeight(InClosestPoint.Z) , ClosestPointDerivative(InClosestPointDerivative) , ClosestSplineKey(InClosestSplineKey) , BaseWaterN(InWaterN) , WaveReferenceTime(InWaveReferenceTime) , bUseSimpleWaves(bInUseSimpleWaves)
188 Записывает в SamplerType значение EWaterSamplerType::ConstantSplineWithWaves
189 Записывает в bUsePerShapeWaterPlane значение true
190 Записывает в ClosestWaterPointToParticle значение InClosestPoint
193 Записывает в AverageVelocity значение WaterSpline.Velocity.IsSet() ? WaterSpline.Velocity->Eval(ClosestSplineKey) * ClosestPointDerivative.GetSafeNormal() : FVector::ZeroVector
198 Записывает в EstimatedDepth значение InWaterSpline.EstimateWaterDepth(InParticlePosition, InClosestPoint, InClosestSplineKey)
199 Записывает в WaveAttenuationFactor значение InWaterSpline.WaveData.IsValid() ? InWaterSpline.WaveData->GetWaveAttenuationFactor(InParticlePosition, EstimatedDepth) : 1.f
```

<a id="sym-217751"></a>

## FBuoyancyConstantSplineWithWavesSampler::SampleWaterAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 204 · function

```
void FBuoyancyConstantSplineWithWavesSampler::SampleWaterAtPosition(const FVector & WorldPosition,FVector & OutVelocity,float & OutHeight,float & OutDepth) const
```

AST · строки 204–225

```
206 Записывает в OutVelocity значение AverageVelocity
209 Объявляет — float WaveHeight = 0.f;
210 Если (WaterSpline.WaveData.IsValid())
212   Если (bUseSimpleWaves)
214     Записывает в WaveHeight значение WaterSpline.WaveData->GetSimpleWaveHeightAtPosition(WorldPosition, WaveReferenceTime)
216   Иначе
218     Объявляет — FVector WaveNormal;
219     Записывает в WaveHeight значение WaterSpline.WaveData->GetWaveHeightAtPosition(WorldPosition, WaveReferenceTime, WaveNormal)
222 Записывает в OutHeight значение SplineBaseHeight + WaveHeight * WaveAttenuationFactor
224 Записывает в OutDepth значение EstimatedDepth
```

<a id="sym-217752"></a>

## FBuoyancyConstantSplineWithWavesSampler::SampleVelocityAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 227 · function

```
FVector FBuoyancyConstantSplineWithWavesSampler::SampleVelocityAtPosition(const FVector & WorldPosition) const
```

AST · строки 227–230

```
229 Возвращает AverageVelocity
```

<a id="sym-217753"></a>

## FBuoyancyConstantSplineWithWavesSampler::SampleNormalAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 232 · function

```
FVector FBuoyancyConstantSplineWithWavesSampler::SampleNormalAtPosition(const FVector & WorldPosition) const
```

AST · строки 232–242

```
234 Если (!bUseSimpleWaves && WaterSpline.WaveData.IsValid())
236   Объявляет — FVector WaveNormal;
237   Вызывает WaterSpline.WaveData->GetWaveHeightAtPosition(WorldPosition, WaveReferenceTime, WaveNormal)
238   Записывает в WaveNormal значение FMath::Lerp(BaseWaterN, WaveNormal, WaveAttenuationFactor)
239   Возвращает WaveNormal.IsZero() ? BaseWaterN : WaveNormal.GetSafeNormal()
241 Возвращает BaseWaterN
```

<a id="sym-217754"></a>

## FBuoyancyParticleData::GetData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 312 · function

```
TData & FBuoyancyParticleData::GetData(const Chaos::FGeometryParticleHandle & ParticleHandle,TSparseArray<TData> & DataArray)
```

Границы Ctags с фрагментами · строки 312–326

```
314 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_BuoyancyParticleData_GetData) const
316 Объявляет — int32 DataIndex = AddOrGetIndex(ParticleHandle);
318 Если (DataArray.IsValidIndex(DataIndex) == false)
320   Вызывает LLM_SCOPE_BYTAG(BuoyancyParticleDataTag)
322   Вызывает DataArray.Insert(DataIndex, TData())
325 Возвращает DataArray[DataIndex]
```

<a id="sym-217755"></a>

## FBuoyancyParticleData::FBuoyancyParticleData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 330 · prototype

```
FBuoyancyParticleData::FBuoyancyParticleData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217581)

<a id="sym-217756"></a>

## FBuoyancyParticleData::~FBuoyancyParticleData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 331 · prototype

```
FBuoyancyParticleData::~FBuoyancyParticleData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217582)

<a id="sym-217757"></a>

## FBuoyancyParticleData::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 334 · prototype

```
void FBuoyancyParticleData::Reset()
```

[Разбор связанной реализации](symbols-0218.md#sym-217583)

Комментарий исходника

```
Clear all data without freeing memory, for quick repopulation
```

<a id="sym-217758"></a>

## FBuoyancyParticleData::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 337 · prototype

```
SIZE_T FBuoyancyParticleData::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217584)

Комментарий исходника

```
For memory debugging, log the number of bytes that this class has allocated
```

<a id="sym-217759"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 340 · prototype

```
int32 FBuoyancyParticleData::GetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

[Разбор связанной реализации](symbols-0218.md#sym-217585)

Комментарий исходника

```
Internal index accessor
```

<a id="sym-217760"></a>

## FBuoyancyParticleData::AddOrGetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 342 · prototype

```
int32 FBuoyancyParticleData::AddOrGetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

[Разбор связанной реализации](symbols-0218.md#sym-217588)

<a id="sym-217761"></a>

## FBuoyancyParticleData::RemoveIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 344 · prototype

```
bool FBuoyancyParticleData::RemoveIndex(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

[Разбор связанной реализации](symbols-0218.md#sym-217589)

<a id="sym-217762"></a>

## FBuoyancyParticleData::GetInteractions

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 386 · function

```
FBuoyancyInteractionArray & FBuoyancyParticleData::GetInteractions(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, Interactions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 386–389

```
388 Возвращает GetData(ParticleHandle, Interactions)
```

<a id="sym-217763"></a>

## FBuoyancyParticleData::GetSubmersion

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 391 · function

```
FBuoyancySubmersion & FBuoyancyParticleData::GetSubmersion(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, Submersions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 391–394

```
393 Возвращает GetData(ParticleHandle, Submersions)
```

<a id="sym-217764"></a>

## FBuoyancyParticleData::GetPrevSubmersion

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 396 · function

```
FBuoyancySubmersion & FBuoyancyParticleData::GetPrevSubmersion(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, PrevSubmersions. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 396–399

```
398 Возвращает GetData(ParticleHandle, PrevSubmersions)
```

<a id="sym-217765"></a>

## FBuoyancyParticleData::GetSubmersionMetaData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 401 · function

```
FBuoyancySubmersionMetaData & FBuoyancyParticleData::GetSubmersionMetaData(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, SubmersionMetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 401–404

```
403 Возвращает GetData(ParticleHandle, SubmersionMetaData)
```

<a id="sym-217766"></a>

## FBuoyancyParticleData::GetPrevSubmersionMetaData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 406 · function

```
FBuoyancySubmersionMetaData & FBuoyancyParticleData::GetPrevSubmersionMetaData(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, PrevSubmersionMetaData. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 406–409

```
408 Возвращает GetData(ParticleHandle, PrevSubmersionMetaData)
```

<a id="sym-217767"></a>

## FBuoyancyParticleData::GetSubmergedShapes

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 411 · function

```
TBitArray<> & FBuoyancyParticleData::GetSubmergedShapes(const Chaos::FGeometryParticleHandle & ParticleHandle)
```

Возвращает результат GetData с аргументами ParticleHandle, SubmergedShapes. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 411–414

```
413 Возвращает GetData(ParticleHandle, SubmergedShapes)
```

<a id="sym-217768"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 418 · prototype

```
int32 FBuoyancyParticleData::GetIndex(const Chaos::FGeometryParticleHandle & ParticleHandle,int32 & OutParticleIndex,int32 & OutParticleKey)
```

[Разбор связанной реализации](symbols-0218.md#sym-217586)

<a id="sym-217769"></a>

## FBuoyancyParticleData::GetIndex

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 420 · prototype

```
int32 FBuoyancyParticleData::GetIndex(const int32 ParticleIndex,const int32 ParticleKey)
```

[Разбор связанной реализации](symbols-0218.md#sym-217587)

<a id="sym-217770"></a>

## FBuoyancyParticleData::OptimizeMemory

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyParticleData.h, строка 424 · prototype

```
void FBuoyancyParticleData::OptimizeMemory()
```

[Разбор связанной реализации](symbols-0218.md#sym-217590)

Комментарий исходника

```
Shrink or grow internal memory - this operation may be slow when a resize is performed,
but should result in more optimal storage and faster data accesses on average.
```

<a id="sym-217771"></a>

## UBuoyancyRuntimeSettings::GetCategoryName

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyRuntimeSettings.h, строка 21 · prototype

```
UE_API FName UBuoyancyRuntimeSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217591)

<a id="sym-217772"></a>

## UBuoyancyRuntimeSettings::PostInitProperties

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyRuntimeSettings.h, строка 87 · prototype

```
UE_API void UBuoyancyRuntimeSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0218.md#sym-217592)

<a id="sym-217773"></a>

## UBuoyancyRuntimeSettings::PostEditChangeProperty

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyRuntimeSettings.h, строка 90 · prototype

```
UE_API void UBuoyancyRuntimeSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217593)

<a id="sym-217774"></a>

## UBuoyancyRuntimeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyRuntimeSettings.h, строка 94 · prototype

```
UBuoyancyRuntimeSettings::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateSettings,const UBuoyancyRuntimeSettings *,EPropertyChangeType::Type)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSettings,const UBuoyancyRuntimeSettings *,EPropertyChangeType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-217775"></a>

## LLM_DECLARE_TAG

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyStats.h, строка 60 · prototype

```
LLM_DECLARE_TAG(BuoyancyParticleDataTag)
```

[Одноимённые определения макроса](macros.md#macro-1523)

Комментарий исходника

```
Memory tracking tags
```

<a id="sym-217776"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBuoyancySubsystem,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-217777"></a>

## FBuoyancyCollisionData::FBuoyancyCollisionData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 83 · function

```
FBuoyancyCollisionData::FBuoyancyCollisionData(UBuoyancySubsystem * InTheBuoyancySubsystem,TArray<const TSharedPtr<FBuoyancyWaterSplineData>> InWaterBodyCollisionData,FBox InWorldBounds,bool InHasCollision,bool InHasPlane,FVector InWaterPlaneLocation,FVector InWaterPlaneNormal,FVector InWaterPlaneVelocity)
```

AST · строки 83–98

```
90 Инициализирует — : TheBuoyancySubsystem(InTheBuoyancySubsystem) , WaterBodyCollisionData(InWaterBodyCollisionData) , WorldBounds(InWorldBounds) , HasCollision(InHasCollision) , HasPlane(InHasPlane) , WaterPlaneLocation(InWaterPlaneLocation) , WaterPlaneNormal(InWaterPlaneNormal) , WaterPlaneVelocity(InWaterPlaneVelocity)
98 Пустое тело функции.
```

<a id="sym-217778"></a>

## FBuoyancyCollisionData::FBuoyancyCollisionData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 100 · function

```
FBuoyancyCollisionData::FBuoyancyCollisionData()
```

AST · строки 100–109

```
101 Инициализирует — : TheBuoyancySubsystem(nullptr) , WaterBodyCollisionData(TArray<const TSharedPtr<FBuoyancyWaterSplineData>>()) , WorldBounds() , HasCollision(false) , HasPlane(false) , WaterPlaneLocation(0,0,0) , WaterPlaneNormal(0,0,1) , WaterPlaneVelocity(0,0,0)
109 Пустое тело функции.
```

<a id="sym-217779"></a>

## UBuoyancySubsystem::UBuoyancySubsystem

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 130 · function

```
UBuoyancySubsystem::UBuoyancySubsystem()
```

AST · строки 130–138

```
131 Инициализирует — : UTickableWorldSubsystem() , bWaterObjectsChanged(false) , bBuoyancySettingsChanged(false) , BuoyancySettings(FBuoyancySettings()) , SplineData(nullptr) , SimCallback(nullptr) , NetMode(ENetMode::NM_MAX)
138 Пустое тело функции.
```

<a id="sym-217780"></a>

## UBuoyancySubsystem::SetEnabled

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 144 · prototype

```
UE_API bool UBuoyancySubsystem::SetEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0218.md#sym-217596)

Комментарий исходника

```
Return true if enable/disable was successful, or if
we were already in the target state.
```

<a id="sym-217781"></a>

## UBuoyancySubsystem::IsEnabled

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 148 · prototype

```
UE_API bool UBuoyancySubsystem::IsEnabled() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217597)

Комментарий исходника

```
Return true if subsystem is enabled and running
```

<a id="sym-217782"></a>

## UBuoyancySubsystem::SetEnabledWithUpdatedNetModeCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 150 · prototype

```
UE_API bool UBuoyancySubsystem::SetEnabledWithUpdatedNetModeCallback(const bool bEnabled)
```

[Разбор связанной реализации](symbols-0218.md#sym-217598)

<a id="sym-217783"></a>

## UBuoyancySubsystem::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 153 · prototype

```
UE_API SIZE_T UBuoyancySubsystem::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217599)

<a id="sym-217784"></a>

## UBuoyancySubsystem::FindOverlappingWaterBodies

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 160 · prototype

```
UE_API bool UBuoyancySubsystem::FindOverlappingWaterBodies(const FBox BoundingBox,bool ComputePlane,FVector & ClosestWaterPlaneLocation,FVector & ClosestWaterPlaneNormal,FVector & ClosestWaterPlaneVelocity,TArray<const TSharedPtr<FBuoyancyWaterSplineData>> & CollisionWaterBodySplineData)
```

[Разбор связанной реализации](symbols-0218.md#sym-217609)

Комментарий исходника

```
Given a bounding box, perform an overlap test and filter for water bodies, returning the data needed for buoyancy.
There are threading issues here since we are storing pointers to FBuoyancyWaterSplineDataManager
physics thread data on the gt to use for tests later on (with FindOverlappingWaterBodies).
Ideally the Cloth solver would be able to make use of TUserDataManagerPT even if it doesn't run on the pt
```

<a id="sym-217785"></a>

## UBuoyancySubsystem::QueryWaterBody

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 172 · prototype

```
UE_API bool UBuoyancySubsystem::QueryWaterBody(const FVector & InputPosition,const TSharedPtr<FBuoyancyWaterSplineData> WaterData,FVector & WaterVel,FVector & WaterPlaneN,FVector & WaterPlanePos)
```

[Разбор связанной реализации](symbols-0218.md#sym-217608)

Комментарий исходника

```
Query a water body given a FBuoyancyWaterSplineData object representing a water body
#todo(dmp): This is designed to only work on the physics thread, needs to be more robust if used elsewhere
IE: Ideally the Cloth solver would be able to make use of TUserDataManagerPT even if it doesn't run on the pt
and it'd need to support the spline cache
```

<a id="sym-217786"></a>

## UBuoyancySubsystem::PostInitialize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 178 · prototype

```
UE_API void UBuoyancySubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0218.md#sym-217602)

Комментарий исходника

```
UTickableWorldSubsystem begin interface
```

<a id="sym-217787"></a>

## UBuoyancySubsystem::Deinitialize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 179 · prototype

```
UE_API void UBuoyancySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0218.md#sym-217603)

<a id="sym-217788"></a>

## UBuoyancySubsystem::Tick

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 180 · prototype

```
UE_API void UBuoyancySubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0218.md#sym-217605)

<a id="sym-217789"></a>

## UBuoyancySubsystem::GetStatId

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 181 · prototype

```
UE_API TStatId UBuoyancySubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217616)

<a id="sym-217790"></a>

## UBuoyancySubsystem::OnWaterBodyAdded

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 185 · prototype

```
UE_API void UBuoyancySubsystem::OnWaterBodyAdded(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217617)

Комментарий исходника

```
FWaterBodyManager delegate begin callbacks
```

<a id="sym-217791"></a>

## UBuoyancySubsystem::OnWaterBodyRemoved

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 186 · prototype

```
UE_API void UBuoyancySubsystem::OnWaterBodyRemoved(UWaterBodyComponent * WaterBodyComponent)
```

[Разбор связанной реализации](symbols-0218.md#sym-217618)

<a id="sym-217792"></a>

## UBuoyancySubsystem::CreateSimCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 191 · prototype

```
void UBuoyancySubsystem::CreateSimCallback()
```

[Разбор связанной реализации](symbols-0218.md#sym-217600)

<a id="sym-217793"></a>

## UBuoyancySubsystem::DestroySimCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 192 · prototype

```
void UBuoyancySubsystem::DestroySimCallback()
```

[Разбор связанной реализации](symbols-0218.md#sym-217601)

<a id="sym-217794"></a>

## UBuoyancySubsystem::UpdateAllAsyncInputs

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 195 · prototype

```
void UBuoyancySubsystem::UpdateAllAsyncInputs()
```

[Разбор связанной реализации](symbols-0218.md#sym-217606)

Комментарий исходника

```
Self explanatory function name :D
```

<a id="sym-217795"></a>

## UBuoyancySubsystem::UpdateNetMode

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 198 · prototype

```
void UBuoyancySubsystem::UpdateNetMode()
```

[Разбор связанной реализации](symbols-0218.md#sym-217607)

Комментарий исходника

```
Get netmode from world and send it to PT
```

<a id="sym-217796"></a>

## UBuoyancySubsystem::UpdateSplineData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 201 · prototype

```
void UBuoyancySubsystem::UpdateSplineData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217610)

Комментарий исходника

```
Update PT spline data structs for each waterbody in the map
```

<a id="sym-217797"></a>

## UBuoyancySubsystem::UpdateBuoyancySettings

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 204 · prototype

```
void UBuoyancySubsystem::UpdateBuoyancySettings()
```

[Разбор связанной реализации](symbols-0218.md#sym-217612)

Комментарий исходника

```
Put updated settings struct onto async input to be sent to sim callback
```

<a id="sym-217798"></a>

## UBuoyancySubsystem::UpdateWaveReferenceTime

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 207 · prototype

```
void UBuoyancySubsystem::UpdateWaveReferenceTime()
```

[Разбор связанной реализации](symbols-0218.md#sym-217613)

Комментарий исходника

```
Send wave reference time to physics thread each frame
```

<a id="sym-217799"></a>

## UBuoyancySubsystem::ProcessSurfaceTouchCallbacks

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 210 · prototype

```
void UBuoyancySubsystem::ProcessSurfaceTouchCallbacks()
```

[Разбор связанной реализации](symbols-0218.md#sym-217614)

Комментарий исходника

```
Process async outputs which hold data for triggering callbacks
```

<a id="sym-217800"></a>

## UBuoyancySubsystem::GetSolver

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 212 · prototype

```
Chaos::FPhysicsSolver * UBuoyancySubsystem::GetSolver() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217619)

<a id="sym-217801"></a>

## UBuoyancySubsystem::ApplyRuntimeSettings

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 215 · prototype

```
void UBuoyancySubsystem::ApplyRuntimeSettings(const class UBuoyancyRuntimeSettings * InSettings,EPropertyChangeType::Type ChangeType)
```

[Разбор связанной реализации](symbols-0218.md#sym-217604)

Комментарий исходника

```
When water plugin settings change, this callback will apply changes
```

<a id="sym-217802"></a>

## FBuoyancySubsystemSimCallbackInput::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 260 · prototype

```
void FBuoyancySubsystemSimCallbackInput::Reset()
```

[Разбор связанной реализации](symbols-0218.md#sym-217620)

<a id="sym-217803"></a>

## FBuoyancySubsystemSimCallbackOutput::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 282 · prototype

```
void FBuoyancySubsystemSimCallbackOutput::Reset()
```

[Разбор связанной реализации](symbols-0218.md#sym-217621)

<a id="sym-217804"></a>

## FBuoyancySubsystemSimCallback::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 294 · prototype

```
SIZE_T FBuoyancySubsystemSimCallback::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217622)

<a id="sym-217805"></a>

## FBuoyancySubsystemSimCallback::GetSplineKeyCache

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 295 · function

```
FSplineKeyCacheGrid & FBuoyancySubsystemSimCallback::GetSplineKeyCache()
```

Границы Ctags · строки 295–295

```
295 Возвращает SplineKeyCache
```

<a id="sym-217806"></a>

## FBuoyancySubsystemSimCallback::QuerySpline

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 297 · prototype

```
bool FBuoyancySubsystemSimCallback::QuerySpline(const FVector & QueryPos,const FBuoyancyWaterSplineData & WaterSpline,float & ClosestSplineKey,FVector & ClosestPoint,FVector & ClosestPointDerivative,FVector & WaterN)
```

[Разбор связанной реализации](symbols-0218.md#sym-217628)

<a id="sym-217807"></a>

## FBuoyancySubsystemSimCallback::OnPreSimulate_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 301 · prototype

```
void FBuoyancySubsystemSimCallback::OnPreSimulate_Internal()
```

[Разбор связанной реализации](symbols-0218.md#sym-217623)

<a id="sym-217808"></a>

## FBuoyancySubsystemSimCallback::OnMidPhaseModification_Internal

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 302 · prototype

```
void FBuoyancySubsystemSimCallback::OnMidPhaseModification_Internal(Chaos::FMidPhaseModifierAccessor & Modifier)
```

[Разбор связанной реализации](symbols-0218.md#sym-217625)

<a id="sym-217809"></a>

## FBuoyancySubsystemSimCallback::TrackInteractions

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 304 · prototype

```
void FBuoyancySubsystemSimCallback::TrackInteractions(Chaos::FPBDRigidsSolver & PBDSolver,Chaos::FPBDRigidsEvolution & Evolution,Chaos::FMidPhaseModifierAccessor & MidPhaseAccessor)
```

[Разбор связанной реализации](symbols-0218.md#sym-217626)

<a id="sym-217810"></a>

## FBuoyancySubsystemSimCallback::TrackInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 306 · prototype

```
void FBuoyancySubsystemSimCallback::TrackInteraction(Chaos::FPBDRigidsEvolution & Evolution,Chaos::FGeometryParticleHandle * WaterParticle,Chaos::FPBDRigidParticleHandle * RigidParticle,const FBuoyancyWaterSplineData & WaterSpline,Chaos::FMidPhaseModifier & MidPhase)
```

[Разбор связанной реализации](symbols-0218.md#sym-217629)

<a id="sym-217811"></a>

## FBuoyancySubsystemSimCallback::ProcessInteractions

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 307 · prototype

```
void FBuoyancySubsystemSimCallback::ProcessInteractions(Chaos::FPBDRigidsEvolution & Evolution)
```

[Разбор связанной реализации](symbols-0218.md#sym-217630)

<a id="sym-217812"></a>

## FBuoyancySubsystemSimCallback::ProcessAccurateInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 308 · prototype

```
void FBuoyancySubsystemSimCallback::ProcessAccurateInteraction(Chaos::FPBDRigidsEvolution & Evolution,FBuoyancyInteraction & Interaction,TSharedPtr<FBuoyancyWaterSampler> WaterSampler)
```

[Разбор связанной реализации](symbols-0218.md#sym-217632)

<a id="sym-217813"></a>

## FBuoyancySubsystemSimCallback::ProcessInteraction

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 309 · prototype

```
void FBuoyancySubsystemSimCallback::ProcessInteraction(Chaos::FPBDRigidsEvolution & Evolution,FBuoyancyInteraction & Interaction)
```

[Разбор связанной реализации](symbols-0218.md#sym-217633)

<a id="sym-217814"></a>

## FBuoyancySubsystemSimCallback::AddSurfaceTouchCallback

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 310 · prototype

```
void FBuoyancySubsystemSimCallback::AddSurfaceTouchCallback(FBuoyancyInteraction & Interaction,FBuoyancySubmersion & Submersion,float TotalVol,float SubmergedVol,FVector SubmergedCoM)
```

[Разбор связанной реализации](symbols-0218.md#sym-217634)

<a id="sym-217815"></a>

## FBuoyancySubsystemSimCallback::ApplyBuoyantForces

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 311 · prototype

```
void FBuoyancySubsystemSimCallback::ApplyBuoyantForces(Chaos::FPBDRigidsEvolution & Evolution)
```

[Разбор связанной реализации](symbols-0218.md#sym-217635)

<a id="sym-217816"></a>

## FBuoyancySubsystemSimCallback::GenerateCallbackData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 312 · prototype

```
void FBuoyancySubsystemSimCallback::GenerateCallbackData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217637)

<a id="sym-217817"></a>

## FBuoyancySubsystemSimCallback::GenerateAllocationData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancySubsystem.h, строка 315 · prototype

```
void FBuoyancySubsystemSimCallback::GenerateAllocationData()
```

[Разбор связанной реализации](symbols-0218.md#sym-217638)

<a id="sym-217818"></a>

## FBuoyancyWaterSplineData::FBuoyancyWaterSplineData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineData.h, строка 10 · function

```
FBuoyancyWaterSplineData::FBuoyancyWaterSplineData()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-217819"></a>

## FBuoyancyWaterSplineData::FBuoyancyWaterSplineData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineData.h, строка 11 · function

```
FBuoyancyWaterSplineData::FBuoyancyWaterSplineData(const Chaos::FRigidTransform3 & InTransform,const FInterpCurveVector & InPosition,const EWaterBodyType InBodyType,const TOptional<FInterpCurveFloat> & InWidth,const TOptional<FInterpCurveFloat> & InVelocity,const TWeakObjectPtr<UShallowWaterSimulationDataBase> InShallowWaterSimData,TSharedPtr<FBuoyancyWaveData> InWaveData=nullptr,const TOptional<FInterpCurveFloat> & InDepth=TOptional<FInterpCurveFloat> (),float InChannelDepth=0.f,float InCurveRampWidth=512.f,float InChannelEdgeOffset=0.f,float InOceanFallbackDepth=0.f)
```

AST · строки 11–37

```
25 Инициализирует — : Transform(InTransform) , Position(InPosition) , BodyType(InBodyType) , Width(InWidth) , Velocity(InVelocity) , ShallowWaterSimData(InShallowWaterSimData) , WaveData(InWaveData) , Depth(InDepth) , ChannelDepth(InChannelDepth) , CurveRampWidth(InCurveRampWidth) , ChannelEdgeOffset(InChannelEdgeOffset) , OceanFallbackDepth(InOceanFallbackDepth)
37 Пустое тело функции.
```

<a id="sym-217820"></a>

## FBuoyancyWaterSplineData::ShouldSampleFromShallowWaterSimulation

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineData.h, строка 40 · function

```
bool FBuoyancyWaterSplineData::ShouldSampleFromShallowWaterSimulation() const
```

AST · строки 40–43

```
42 Возвращает ShallowWaterSimData.IsValid() && ShallowWaterSimData->HasValidData()
```

<a id="sym-217821"></a>

## FBuoyancyWaterSplineData::HasWaves

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineData.h, строка 72 · function

```
bool FBuoyancyWaterSplineData::HasWaves() const
```

Возвращает результат WaveData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает WaveData.IsValid()
```

<a id="sym-217822"></a>

## FBuoyancyWaterSplineData::EstimateWaterDepth

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineData.h, строка 76 · function

```
float FBuoyancyWaterSplineData::EstimateWaterDepth(const FVector & WorldPosition,const FVector & ClosestSplinePoint,float SplineKey) const
```

AST · строки 76–121

```
78 Если (BodyType == EWaterBodyType::River && Depth.IsSet())
81   Возвращает FMath::Max(Depth->Eval(SplineKey, 0.f), 0.f)
87 Объявляет — const float DistToSpline = FVector::Dist2D(WorldPosition, ClosestSplinePoint);
88 Объявляет — const float EffectiveDist = FMath::Max(DistToSpline - ChannelEdgeOffset, 0.f);
89 Объявляет — const float SafeRampWidth = FMath::Max(CurveRampWidth, 1.f);
91 Если (BodyType == EWaterBodyType::Ocean)
95   Объявляет — const float FallbackDepth = FMath::Max(OceanFallbackDepth, ChannelDepth);
96   Если (FallbackDepth <= 0.f)
98     Возвращает MAX_FLT
100   Если (ChannelDepth > 0.f)
103     Если (EffectiveDist <= SafeRampWidth)
105       Возвращает ChannelDepth * (EffectiveDist / SafeRampWidth)
108     Объявляет — const float T = FMath::Clamp((EffectiveDist - SafeRampWidth) / SafeRampWidth, 0.f, 1.f);
109     Возвращает FMath::Lerp(ChannelDepth, FallbackDepth, T)
112   Возвращает FallbackDepth * FMath::Clamp(EffectiveDist / SafeRampWidth, 0.f, 1.f)
116 Если (ChannelDepth <= 0.f)
118   Возвращает MAX_FLT
120 Возвращает ChannelDepth * FMath::Clamp(EffectiveDist / SafeRampWidth, 0.f, 1.f)
```

<a id="sym-217823"></a>

## FSplineKeyCacheGrid::GetClosestSplineKey

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 12 · prototype

```
float FSplineKeyCacheGrid::GetClosestSplineKey(const FBuoyancyWaterSplineData & WaterSplineData,const Chaos::FVec3 & WorldPosition)
```

[Разбор связанной реализации](symbols-0218.md#sym-217639)

<a id="sym-217824"></a>

## FSplineKeyCacheGrid::Reset

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 14 · prototype

```
void FSplineKeyCacheGrid::Reset()
```

[Разбор связанной реализации](symbols-0218.md#sym-217640)

<a id="sym-217825"></a>

## FSplineKeyCacheGrid::ForEachSplineKey

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 16 · prototype

```
void FSplineKeyCacheGrid::ForEachSplineKey(const TFunction<void (const FBuoyancyWaterSplineData &,const FVector &,float)> & Lambda)
```

[Разбор связанной реализации](symbols-0218.md#sym-217641)

<a id="sym-217826"></a>

## FSplineKeyCacheGrid::SetGridSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 18 · prototype

```
void FSplineKeyCacheGrid::SetGridSize(const float InGridSize)
```

[Разбор связанной реализации](symbols-0218.md#sym-217642)

<a id="sym-217827"></a>

## FSplineKeyCacheGrid::SetCacheLimit

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 19 · prototype

```
void FSplineKeyCacheGrid::SetCacheLimit(const uint32 InCacheLimit)
```

[Разбор связанной реализации](symbols-0218.md#sym-217643)

<a id="sym-217828"></a>

## FSplineKeyCacheGrid::GetGridSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 21 · prototype

```
float FSplineKeyCacheGrid::GetGridSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217644)

<a id="sym-217829"></a>

## FSplineKeyCacheGrid::GetCacheLimit

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 22 · prototype

```
uint32 FSplineKeyCacheGrid::GetCacheLimit() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217645)

<a id="sym-217830"></a>

## FSplineKeyCacheGrid::GetAllocatedSize

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 24 · prototype

```
SIZE_T FSplineKeyCacheGrid::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217646)

<a id="sym-217831"></a>

## FSplineKeyCacheGrid::GetCacheKey

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 28 · prototype

```
Chaos::TVec3<int32> FSplineKeyCacheGrid::GetCacheKey(const FVector & LocalPos) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217647)

<a id="sym-217832"></a>

## FSplineKeyCacheGrid::GetLocalPos

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaterSplineKeyCacheGrid.h, строка 30 · prototype

```
FVector FSplineKeyCacheGrid::GetLocalPos(const Chaos::TVec3<int32> & CacheKey) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217648)

<a id="sym-217833"></a>

## FBuoyancyWaveData::~FBuoyancyWaveData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 13 · prototype

```
FBuoyancyWaveData::~FBuoyancyWaveData()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-217834"></a>

## FBuoyancyWaveData::GetMaxWaveHeight

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 15 · prototype

```
float FBuoyancyWaveData::GetMaxWaveHeight() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217835"></a>

## FBuoyancyWaveData::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 18 · prototype

```
float FBuoyancyWaveData::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InTime) const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217836"></a>

## FBuoyancyWaveData::GetWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 22 · prototype

```
float FBuoyancyWaveData::GetWaveHeightAtPosition(const FVector & InPosition,float InTime,FVector & OutNormal) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217837"></a>

## FBuoyancyWaveData::GetWaveAttenuationFactor

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 26 · prototype

```
float FBuoyancyWaveData::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-217838"></a>

## FBuoyancyGerstnerWaveData::FBuoyancyGerstnerWaveData

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 38 · prototype

```
FBuoyancyGerstnerWaveData::FBuoyancyGerstnerWaveData(const TArray<FGerstnerWave> & InWaveParams,float InMaxWaveHeight,float InTargetWaveMaskDepth)
```

[Разбор связанной реализации](symbols-0218.md#sym-217649)

<a id="sym-217839"></a>

## FBuoyancyGerstnerWaveData::GetMaxWaveHeight

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 43 · prototype

```
float FBuoyancyGerstnerWaveData::GetMaxWaveHeight() const
```

[Разбор связанной реализации](symbols-0218.md#sym-217650)

<a id="sym-217840"></a>

## FBuoyancyGerstnerWaveData::GetSimpleWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 44 · prototype

```
float FBuoyancyGerstnerWaveData::GetSimpleWaveHeightAtPosition(const FVector & InPosition,float InTime) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217651)

<a id="sym-217841"></a>

## FBuoyancyGerstnerWaveData::GetWaveHeightAtPosition

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 46 · prototype

```
float FBuoyancyGerstnerWaveData::GetWaveHeightAtPosition(const FVector & InPosition,float InTime,FVector & OutNormal) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217652)

<a id="sym-217842"></a>

## FBuoyancyGerstnerWaveData::GetWaveAttenuationFactor

Plugins/Experimental/Buoyancy/Source/Runtime/Public/BuoyancyWaveData.h, строка 48 · prototype

```
float FBuoyancyGerstnerWaveData::GetWaveAttenuationFactor(const FVector & InPosition,float InWaterDepth) const
```

[Разбор связанной реализации](symbols-0218.md#sym-217653)

<a id="sym-217843"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogCacheAdapter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-217844"></a>

## Chaos::FComponentCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 21 · function

```
bool Chaos::FComponentCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,FObservedComponent & InObserved)
```

Возвращает результат InitializeForRecord с аргументами InComponent, InObserved.Cache. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает InitializeForRecord(InComponent, InObserved.Cache)
```

<a id="sym-217845"></a>

## Chaos::FComponentCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 26 · function

```
bool Chaos::FComponentCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,FObservedComponent & InObserved,float InTime)
```

Возвращает результат InitializeForPlayback с аргументами InComponent, InObserved.Cache, InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает InitializeForPlayback(InComponent, InObserved.Cache, InTime)
```

<a id="sym-217846"></a>

## Chaos::RegisterAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 31 · function

```
void Chaos::RegisterAdapter(FComponentCacheAdapter * InAdapter)
```

AST · строки 31–71

```
33 Вызывает check(InAdapter)
35 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
37 Объявляет — TArray<FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<FComponentCacheAdapter>( FComponentCacheAdapter::FeatureName);
43 Объявляет — UClass* NewClass = InAdapter->GetDesiredClass();
44 Объявляет — FComponentCacheAdapter::SupportType NewSupportType = InAdapter->SupportsComponentClass(NewClass);
45 Объявляет — uint8 NewPriority = InAdapter->GetPriority();
46 Объявляет — bool bNewAdapterValid = true;
48 Перебор — for(FComponentCacheAdapter* Adapter : Adapters)
50   Если (NewClass == Adapter->GetDesiredClass() && NewSupportType == Adapter->SupportsComponentClass(NewClass) && NewPriority == Adapter->GetPriority())
53     Вызывает UE_LOGF(LogCacheAdapter, Error, "Attempted to register a cache adapter with GUID %ls however the desired class %ls is " "already registered at the requested priority (%u) by a cache adapter with GUID %ls", *InAdapter->GetGuid().ToString(), *NewClass->GetName(), NewPriority, *Adapter->GetGuid().ToString())
62     Записывает в bNewAdapterValid значение false
63     Выходит из ближайшего цикла или switch — break;
67 Если (bNewAdapterValid)
69   Вызывает ModularFeatures.RegisterModularFeature("ChaosCacheAdapter", InAdapter)
```

<a id="sym-217847"></a>

## Chaos::UnregisterAdapter

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 73 · function

```
void Chaos::UnregisterAdapter(FComponentCacheAdapter * InAdapter)
```

AST · строки 73–89

```
75 Вызывает check(InAdapter)
77 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
81 Объявляет — TArray<FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<FComponentCacheAdapter>( FComponentCacheAdapter::FeatureName);
85 Если (Adapters.Contains(InAdapter))
87   Вызывает ModularFeatures.UnregisterModularFeature(FComponentCacheAdapter::FeatureName, InAdapter)
```

<a id="sym-217848"></a>

## Chaos::FAdapterUtil::GetBestAdapterForClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 91 · function

```
FComponentCacheAdapter * Chaos::FAdapterUtil::GetBestAdapterForClass(TSubclassOf<UPrimitiveComponent> InComponentClass,bool bAllowDerived)
```

AST · строки 91–127

```
94 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
95 Объявляет — TArray<FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<FComponentCacheAdapter>(FComponentCacheAdapter::FeatureName);
97 Объявляет — auto ByPriority = [](const FComponentCacheAdapter* A, const FComponentCacheAdapter* B) { return A->GetPriority() < B->GetPriority(); };
102 Объявляет — UClass* ActualClass = InComponentClass.Get();
103 Объявляет — TArray<FComponentCacheAdapter*> DirectAdapters = Adapters.FilterByPredicate([ActualClass](const FComponentCacheAdapter* InTest) { return InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Direct; });
108 Объявляет — TArray<FComponentCacheAdapter*> DerivedAdapters = Adapters.FilterByPredicate([ActualClass](const FComponentCacheAdapter* InTest) { return InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Derived; });
113 Вызывает Algo::Sort(DirectAdapters, ByPriority)
114 Вызывает Algo::Sort(DerivedAdapters, ByPriority)
116 Если (DirectAdapters.Num() > 0)
118   Возвращает DirectAdapters[0]
121 Если (bAllowDerived && DerivedAdapters.Num() > 0)
123   Возвращает DerivedAdapters[0]
126 Возвращает nullptr
```

<a id="sym-217849"></a>

## Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970102

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 98 · function

```
Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970102(const FComponentCacheAdapter* A, const FComponentCacheAdapter* B)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает A->GetPriority() < B->GetPriority()
```

<a id="sym-217850"></a>

## Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970202

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 104 · function

```
Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970202(const FComponentCacheAdapter* InTest)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [ActualClass]
105 Возвращает InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Direct
```

<a id="sym-217851"></a>

## Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970302

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/CacheAdapter.cpp, строка 109 · function

```
Chaos::FAdapterUtil::GetBestAdapterForClass::__anon7f54a0970302(const FComponentCacheAdapter* InTest)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — [ActualClass]
110 Возвращает InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Derived
```

<a id="sym-217852"></a>

## Chaos::FGeometryCollectionCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 32 · function

```
FComponentCacheAdapter::SupportType Chaos::FGeometryCollectionCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 32–45

```
34 Объявляет — UClass* Desired = GetDesiredClass();
35 Если (InComponentClass == Desired)
37   Возвращает FComponentCacheAdapter::SupportType::Direct
39 Иначе
39   Если (InComponentClass->IsChildOf(Desired))
41     Возвращает FComponentCacheAdapter::SupportType::Derived
44 Возвращает FComponentCacheAdapter::SupportType::None
```

<a id="sym-217853"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 47 · function

```
UClass * Chaos::FGeometryCollectionCacheAdapter::GetDesiredClass() const
```

Возвращает результат UGeometryCollectionComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает UGeometryCollectionComponent::StaticClass()
```

<a id="sym-217854"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 52 · function

```
uint8 Chaos::FGeometryCollectionCacheAdapter::GetPriority() const
```

AST · строки 52–55

```
54 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-217855"></a>

## Chaos::FGeometryCollectionCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 57 · function

```
void Chaos::FGeometryCollectionCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComp,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

AST · строки 57–242

```
60 Вызывает EnsureIsInPhysicsThreadContext()
63 Операция — using FClusterParticle = Chaos::FPBDRigidClusteredParticleHandle;
64 Операция — using FRigidParticle = Chaos::FPBDRigidParticleHandle;
66 Объявляет — UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComp);
67 Объявляет — FGeometryCollectionPhysicsProxy* Proxy = Comp->GetPhysicsProxy();
69 Если (!Proxy)
71   Завершает вызов без значения
74 Если (!CachedData.Contains(Proxy))
76   Завершает вызов без значения
79 Объявляет — const FTransform WorldToComponent = Proxy->GetSimParameters().WorldTransform.Inverse();
81 Объявляет — const FCachedEventData& ProxyCachedEventData = CachedData[Proxy];
83 Объявляет — const Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>();
84 Объявляет — TSharedPtr<const FGeometryCollection> RestCollection = Proxy->GetSimParameters().RestCollectionShared;
86 Если (!RestCollection || !Solver)
88   Завершает вызов без значения
91 Объявляет — const FPhysScene* Scene = static_cast<FPhysScene*>(Solver->PhysSceneHack);
92 Если (!Scene)
94   Завершает вызов без значения
97 Объявляет — FGeometryDynamicCollection& Collection = Proxy->GetPhysicsCollection();
98 Объявляет — const TManagedArray<FTransform>& MassToLocal = RestCollection->GetAttribute<FTransform>("MassToLocal", FGeometryCollection::TransformGroup);
99 Объявляет — const TManagedArray<int32>& Parents = RestCollection->Parent;
100 Объявляет — const TManagedArray<TSet<int32>>& Children = RestCollection->Children;
101 Объявляет — const TArray<FBreakingData>& Breaks = Solver->GetEvolution()->GetRigidClustering().GetAllClusterBreakings();
102 Объявляет — const FTransform WorldToActor = InRootTransform.Inverse();
105 Объявляет — const int32 NumTransforms = Collection.NumElements(FGeometryCollection::TransformGroup);
108 Вызывает OutFrame.PendingParticleData.Reserve(NumTransforms)
112 Объявляет — TSet<int32> ReleasedClusters;
113 Вызывает ReleasedClusters.Reserve(Breaks.Num())
115 Объявляет — TArray<int32> RelatedBreaks;
116 Вызывает RelatedBreaks.Reserve(Breaks.Num())
118 Перебор — for(const FBreakingData& Break : Breaks)
121   Если (Scene->GetOwningComponent<UPrimitiveComponent>(Break.Proxy) == nullptr)
123     Переходит к следующей итерации — continue;
126   Если (Break.Proxy->GetType() == EPhysicsProxyType::GeometryCollectionType)
128     Объявляет — FGeometryCollectionPhysicsProxy* ConcreteProxy = static_cast<FGeometryCollectionPhysicsProxy*>(Break.Proxy);
130     Если (ConcreteProxy == Proxy)
133       Вызывает ReleasedClusters.Add(Parents[Break.TransformGroupIndex])
136       Перебор — for (int32 ChildToBreak : Children[Parents[Break.TransformGroupIndex]])
138         Вызывает RelatedBreaks.AddUnique(ChildToBreak)
144 Цикл — for(int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
146   Объявляет — FClusterParticle* Handle = Proxy->GetParticle_Internal(TransformIndex);
148   Если (Handle)
150     Объявляет — const FRigidParticle* Parent = Handle ? Handle->ClusterIds().Id : nullptr;
151     Объявляет — const FClusterParticle* ParentAsCluster = Parent ? Parent->CastToClustered() : nullptr;
152     Объявляет — const bool bParentIsInternalCluster = ParentAsCluster ? ParentAsCluster->InternalCluster() : false;
153     Объявляет — const bool bParentIsActiveInternalCluster = bParentIsInternalCluster && !Parent->Disabled();
155     Объявляет — const bool bParticleDisabled = Handle->Disabled();
156     Если (!bParticleDisabled || bParentIsActiveInternalCluster)
158       Вызывает OutFrame.PendingParticleData.AddDefaulted()
159       Объявляет — FPendingParticleWrite& Pending = OutFrame.PendingParticleData.Last();
161       Записывает в Pending.ParticleIndex значение TransformIndex
164       Объявляет — FTransform LocalTransform = MassToLocal[TransformIndex].Inverse() * FTransform(Handle->GetR(), Handle->GetX());
165       Объявляет — FTransform ActorSpaceTransform = LocalTransform * WorldToActor;
166       Записывает в Pending.PendingTransform значение ActorSpaceTransform
169     Если (RelatedBreaks.Contains(TransformIndex))
171       Вызывает OutFrame.PushEvent(FEnableStateEvent::EventName, InTime, FEnableStateEvent(TransformIndex, true))
177 Перебор — for (int32 TransformIndex : ReleasedClusters)
179   Если (TransformIndex > INDEX_NONE)
181     Объявляет — FClusterParticle* Handle = Proxy->GetParticle_Internal(TransformIndex);
182     Если (Handle)
184       Вызывает OutFrame.PendingParticleData.AddDefaulted()
185       Объявляет — FPendingParticleWrite& Pending = OutFrame.PendingParticleData.Last();
186       Записывает в Pending.ParticleIndex значение TransformIndex
187       Объявляет — FTransform LocalTransform = MassToLocal[TransformIndex].Inverse() * FTransform(Handle->GetR(), Handle->GetX());
188       Объявляет — FTransform ActorSpaceTransform = LocalTransform * WorldToActor;
189       Записывает в Pending.PendingTransform значение ActorSpaceTransform
190       Записывает в Pending.bPendingDeactivate значение true
195 Если ((Proxy->GetSimParameters().bGenerateBreakingData || Proxy->GetSimParameters().bGenerateGlobalBreakingData) && BreakingDataArray && ProxyCachedEventData.ProxyBreakingDataIndices)
197   Перебор — for (int32 Index : *ProxyCachedEventData.ProxyBreakingDataIndices)
199     Если (BreakingDataArray->IsValidIndex(Index))
201       Объявляет — const FBreakingData& BreakingData = (*BreakingDataArray)[Index];
202       Если (BreakingData.TransformGroupIndex > INDEX_NONE)
204         Вызывает OutFrame.PushEvent(FBreakingEvent::EventName, InTime, FBreakingEvent(BreakingData.TransformGroupIndex, BreakingData, WorldToComponent))
211 Если ((Proxy->GetSimParameters().bGenerateCollisionData || Proxy->GetSimParameters().bGenerateGlobalCollisionData) && CollisionDataArray && ProxyCachedEventData.ProxyCollisionDataIndices)
213   Перебор — for (int32 Index : *ProxyCachedEventData.ProxyCollisionDataIndices)
215     Если (CollisionDataArray->IsValidIndex(Index))
217       Объявляет — const FCollidingData& CollisionData = (*CollisionDataArray)[Index];
218       Вызывает OutFrame.PushEvent(FCollisionEvent::EventName, InTime, FCollisionEvent(CollisionData, WorldToComponent))
224 Если ((Proxy->GetSimParameters().bGenerateTrailingData || Proxy->GetSimParameters().bGenerateGlobalTrailingData) && TrailingDataArray && ProxyCachedEventData.ProxyTrailingDataIndices)
226   Перебор — for (int32 Index : *ProxyCachedEventData.ProxyTrailingDataIndices)
228     Если (TrailingDataArray->IsValidIndex(Index))
230       Объявляет — const FTrailingData& TrailingData = (*TrailingDataArray)[Index];
231       Если (TrailingData.TransformGroupIndex > INDEX_NONE)
233         Вызывает OutFrame.PushEvent(FTrailingEvent::EventName, InTime, FTrailingEvent(TrailingData.TransformGroupIndex, TrailingData, WorldToComponent))
241 Вызывает OutFrame.PendingParticleData.Shrink()
```

<a id="sym-217856"></a>

## Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 244 · function

```
void Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 244–566

```
250 Вызывает EnsureIsInPhysicsThreadContext()
252 Операция — using FClusterParticle = Chaos::FPBDRigidClusteredParticleHandle;
253 Операция — using FRigidParticle = Chaos::FPBDRigidParticleHandle;
255 Объявляет — UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent);
256 Объявляет — FGeometryCollectionPhysicsProxy* Proxy = Comp->GetPhysicsProxy();
258 Если (!Proxy)
260   Завершает вызов без значения
263 Объявляет — const FTransform ComponentToWorld = Proxy->GetSimParameters().WorldTransform;
264 Объявляет — TSharedPtr<const FGeometryCollection> RestCollection = Proxy->GetSimParameters().RestCollectionShared;
265 Объявляет — Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>();
267 Если (!RestCollection || !Solver)
269   Завершает вызов без значения
272 Объявляет — FGeometryDynamicCollection& Collection = Proxy->GetPhysicsCollection();
273 Объявляет — const TManagedArray<FTransform>& MassToLocal = RestCollection->GetAttribute<FTransform>("MassToLocal", FGeometryCollection::TransformGroup);
275 Объявляет — FCacheEvaluationContext Context(TickRecord);
276 Записывает в Context.bEvaluateTransform значение true
277 Записывает в Context.bEvaluateCurves значение false
278 Записывает в Context.bEvaluateEvents значение true
280 Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, &MassToLocal.GetConstArray());
282 Объявляет — const int32 NumEventTracks = EvaluatedResult.Events.Num();
283 Объявляет — const TArray<FCacheEventHandle>* EnableEvents = EvaluatedResult.Events.Find(FEnableStateEvent::EventName);
284 Объявляет — const TArray<FCacheEventHandle>* BreakingEvents = EvaluatedResult.Events.Find(FBreakingEvent::EventName);
285 Объявляет — const TArray<FCacheEventHandle>* CollisionEvents = EvaluatedResult.Events.Find(FCollisionEvent::EventName);
286 Объявляет — const TArray<FCacheEventHandle>* TrailingEvents = EvaluatedResult.Events.Find(FTrailingEvent::EventName);
288 Если (EnableEvents)
290   Объявляет — TMap<FClusterParticle*, TArray<FRigidParticle*>> NewClusters;
291   Перебор — for(const FCacheEventHandle& Handle : *EnableEvents)
293     Если ( const FEnableStateEvent* Event = Handle.GetConst<FEnableStateEvent>())
295       Если (Chaos::FPBDRigidClusteredParticleHandle* ChildParticle = Proxy->GetParticle_Internal(Event->Index))
297         Если (ChildParticle->ObjectState() != EObjectStateType::Kinematic)
300           Переходит к следующей итерации — continue;
303         Если (FRigidParticle* ClusterParent = ChildParticle->ClusterIds().Id)
305           Если (FClusterParticle* Parent = ClusterParent->CastToClustered())
307             Объявляет — TArray<FRigidParticle*>& Cluster = NewClusters.FindOrAdd(Parent);
308             Вызывает Cluster.Add(ChildParticle)
311         Иначе
314           Вызывает ChildParticle->SetDisabled(!Event->bEnable)
320   Перебор — for(TPair<FClusterParticle*, TArray<FRigidParticle*>> Cluster : NewClusters)
322     Объявляет — TArray<FRigidParticle*>& ChildrenParticles = Cluster.Value;
323     Если (ChildrenParticles.Num())
325       Объявляет — FRigidParticle* ClusterHandle = nullptr;
327       Перебор — for (FRigidParticle* ChildHandle : ChildrenParticles)
329         Если (FClusterParticle* ClusteredChildHandle = ChildHandle->CastToClustered())
331           Если (ClusteredChildHandle->Disabled() && ClusteredChildHandle->ClusterIds().Id != nullptr)
333             Если (ensure(!ClusterHandle || ClusteredChildHandle->ClusterIds().Id == ClusterHandle))
335               Записывает в ClusterHandle значение ClusteredChildHandle->ClusterIds().Id
337             Иначе
339               Выходит из ближайшего цикла или switch — break;
344       Если (ClusterHandle)
346         Вызывает Solver->GetEvolution()->GetRigidClustering().ReleaseClusterParticlesNoInternalCluster(ClusterHandle->CastToClustered(), true)
352 Если ((Proxy->GetSimParameters().bGenerateBreakingData || Proxy->GetSimParameters().bGenerateGlobalBreakingData) && BreakingEvents)
354   Объявляет — const FSolverBreakingEventFilter* SolverBreakingEventFilter = Solver->GetEventFilters()->GetBreakingFilter();
356   Перебор — for (const FCacheEventHandle& Handle : *BreakingEvents)
358     Если (const FBreakingEvent* Event = Handle.GetConst<FBreakingEvent>())
360       Если (Chaos::FPBDRigidClusteredParticleHandle* Particle = Proxy->GetParticle_Internal(Event->Index))
362         Если (Particle->ObjectState() != EObjectStateType::Kinematic)
365           Переходит к следующей итерации — continue;
368         Объявляет — FBreakingData CachedBreak;
369         Записывает в CachedBreak.Proxy значение Proxy
370         Записывает в CachedBreak.Location значение ComponentToWorld.TransformPosition(Event->Location)
371         Записывает в CachedBreak.Orientation значение ComponentToWorld.TransformRotation(Event->Orientation)
372         Записывает в CachedBreak.Velocity значение ComponentToWorld.TransformVector(Event->Velocity)
373         Записывает в CachedBreak.AngularVelocity значение Event->AngularVelocity
374         Записывает в CachedBreak.Mass значение Event->Mass
375         Записывает в CachedBreak.BoundingBox значение TAABB<FReal, 3>(Event->BoundingBoxMin, Event->BoundingBoxMax)
376         Записывает в CachedBreak.BoundingBox значение CachedBreak.BoundingBox.TransformedAABB(ComponentToWorld)
377         Вызывает CachedBreak.SetEmitterFlag(Proxy->GetSimParameters().bGenerateBreakingData, Proxy->GetSimParameters().bGenerateGlobalBreakingData)
379         Если (!SolverBreakingEventFilter->Enabled() || SolverBreakingEventFilter->Pass(CachedBreak))
381           Объявляет — float TimeStamp = Solver->GetSolverTime();
382           Вызывает Solver->GetEventManager()->AddEvent<FBreakingEventData>(EEventType::Breaking, [&CachedBreak, TimeStamp](FBreakingEventData& BreakingEventData) { if (BreakingEventData.BreakingData.TimeCreated != TimeStamp) { BreakingEventData.BreakingData.AllBreakingsArray.Reset(); BreakingEventData.BreakingData.TimeCreated = TimeStamp; } BreakingEventData.BreakingData.AllBreakingsArray.Add(CachedBreak); })
397 Если ((Proxy->GetSimParameters().bGenerateTrailingData || Proxy->GetSimParameters().bGenerateGlobalTrailingData) && TrailingEvents)
399   Объявляет — const FSolverTrailingEventFilter* SolverTrailingEventFilter = Solver->GetEventFilters()->GetTrailingFilter();
401   Перебор — for (const FCacheEventHandle& Handle : *TrailingEvents)
403     Если (const FTrailingEvent* Event = Handle.GetConst<FTrailingEvent>())
405       Если (Chaos::FPBDRigidClusteredParticleHandle* Particle = Proxy->GetParticle_Internal(Event->Index))
407         Если (Particle->ObjectState() != EObjectStateType::Kinematic)
410           Переходит к следующей итерации — continue;
413         Объявляет — FTrailingData CachedTrail;
414         Записывает в CachedTrail.Proxy значение Proxy
415         Записывает в CachedTrail.Location значение ComponentToWorld.TransformPosition(Event->Location)
416         Записывает в CachedTrail.Orientation значение ComponentToWorld.TransformRotation(Event->Orientation)
417         Записывает в CachedTrail.Velocity значение ComponentToWorld.TransformVector(Event->Velocity)
418         Записывает в CachedTrail.AngularVelocity значение Event->AngularVelocity
419         Записывает в CachedTrail.BoundingBox значение TAABB<FReal, 3>(Event->BoundingBoxMin, Event->BoundingBoxMax)
420         Записывает в CachedTrail.BoundingBox значение CachedTrail.BoundingBox.TransformedAABB(ComponentToWorld)
421         Записывает в CachedTrail.Mass значение Particle->M()
422         Записывает в CachedTrail.TransformGroupIndex значение INDEX_NONE
423         Вызывает CachedTrail.SetEmitterFlag(Proxy->GetSimParameters().bGenerateTrailingData, Proxy->GetSimParameters().bGenerateGlobalTrailingData)
425         Если (!SolverTrailingEventFilter->Enabled() || SolverTrailingEventFilter->Pass(CachedTrail))
427           Объявляет — float TimeStamp = Solver->GetSolverTime();
428           Вызывает Solver->GetEventManager()->AddEvent<FTrailingEventData>(EEventType::Trailing, [&CachedTrail , TimeStamp](FTrailingEventData& TrailingEventData) { if (TrailingEventData.TrailingData.TimeCreated != TimeStamp) { TrailingEventData.TrailingData.AllTrailingsArray.Reset(); TrailingEventData.TrailingData.TimeCreated = TimeStamp; } TrailingEventData.TrailingData.AllTrailingsArray.Add(CachedTrail); })
443 Если ((Proxy->GetSimParameters().bGenerateCollisionData || Proxy->GetSimParameters().bGenerateGlobalCollisionData) && CollisionEvents)
446   Объявляет — const FSolverCollisionEventFilter* SolverCollisionEventFilter = Solver->GetEventFilters()->GetCollisionFilter();
447   Перебор — for (const FCacheEventHandle& Handle : *CollisionEvents)
449     Если (const FCollisionEvent* Event = Handle.GetConst<FCollisionEvent>())
451       Объявляет — FCollidingData CachedCollision;
452       Записывает в CachedCollision.Location значение ComponentToWorld.TransformPosition(Event->Location)
453       Записывает в CachedCollision.AccumulatedImpulse значение ComponentToWorld.TransformVector(Event->AccumulatedImpulse)
454       Записывает в CachedCollision.Normal значение ComponentToWorld.TransformVector(Event->Normal)
455       Записывает в CachedCollision.Velocity1 значение ComponentToWorld.TransformVector(Event->Velocity1)
456       Записывает в CachedCollision.Velocity2 значение ComponentToWorld.TransformVector(Event->Velocity2)
457       Записывает в CachedCollision.DeltaVelocity1 значение ComponentToWorld.TransformVector(Event->DeltaVelocity1)
458       Записывает в CachedCollision.DeltaVelocity2 значение ComponentToWorld.TransformVector(Event->DeltaVelocity2)
459       Записывает в CachedCollision.AngularVelocity1 значение Event->AngularVelocity1
460       Записывает в CachedCollision.AngularVelocity2 значение Event->AngularVelocity2
461       Записывает в CachedCollision.Mass1 значение Event->Mass1
462       Записывает в CachedCollision.Mass2 значение Event->Mass2
463       Записывает в CachedCollision.PenetrationDepth значение Event->PenetrationDepth
465       Если (!SolverCollisionEventFilter->Enabled() || SolverCollisionEventFilter->Pass(CachedCollision))
467         Объявляет — float TimeStamp = Solver->GetSolverTime();
468         Вызывает Solver->GetEventManager()->AddEvent<FCollisionEventData>(EEventType::Collision, [&CachedCollision, TimeStamp, Proxy](FCollisionEventData& CollisionEventData) { if (CollisionEventData.CollisionData.TimeCreated != TimeStamp) { CollisionEventData.CollisionData.AllCollisionsArray.Reset(); CollisionEventData.PhysicsProxyToCollisionIndices.Reset(); CollisionEventData.CollisionData.TimeCreated = TimeStamp; } int32 NewIdx = CollisionEventData.CollisionData.AllCollisionsArray.Add(CachedCollision); CollisionEventData.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap.FindOrAdd(Proxy).Add(NewIdx); })
486 Объявляет — const int32 NumTransforms = EvaluatedResult.Transform.Num();
487 Цикл — for(int32 Index = 0; Index < NumTransforms; ++Index)
489   Объявляет — const int32 ParticleIndex = EvaluatedResult.ParticleIndices[Index];
490   Объявляет — const FTransform EvaluatedTransform = EvaluatedResult.Transform[Index];
492   Если (Chaos::FPBDRigidClusteredParticleHandle* Handle = Proxy->GetParticle_Internal(ParticleIndex))
494     Если (Handle->ObjectState() != EObjectStateType::Kinematic)
497       Переходит к следующей итерации — continue;
502     Объявляет — const FTransform WorldTransform{EvaluatedTransform};
504     Если (GeometryCollectionCacheAdapter::CVars::bUseKinematicTarget)
506       Объявляет — FKinematicTarget Target = FKinematicTarget::MakePositionTarget(WorldTransform);
507       Вызывает Solver->GetEvolution()->SetParticleKinematicTarget(Handle, Target)
509     Иначе
511       Вызывает Handle->SetP(WorldTransform.GetTranslation())
512       Вызывает Handle->SetQ(WorldTransform.GetRotation())
513       Вызывает Handle->SetX(Handle->GetP())
514       Вызывает Handle->SetRf(Handle->GetQf())
516       Вызывает Handle->UpdateWorldSpaceState(WorldTransform, FVec3(0))
518       Если (!Handle->Disabled())
520         Вызывает Solver->GetEvolution()->DirtyParticle(*Handle)
524     Если (FRigidParticle* ClusterParent = Handle->ClusterIds().Id)
526       Если (FClusterParticle* Parent = ClusterParent->CastToClustered())
528         Если (Parent->InternalCluster())
537           Объявляет — FTransform ChildTransform = Handle->ChildToParent();
538           Объявляет — FTransform Result = ChildTransform.Inverse() * WorldTransform;
540           Если (GeometryCollectionCacheAdapter::CVars::bUseKinematicTarget)
542             Объявляет — FKinematicTarget Target = FKinematicTarget::MakePositionTarget(Result);
543             Вызывает Solver->GetEvolution()->SetParticleKinematicTarget(Parent, Target)
545           Иначе
547             Вызывает Parent->SetP(Result.GetTranslation())
548             Вызывает Parent->SetX(Result.GetTranslation())
549             Вызывает Parent->SetQ(Result.GetRotation())
550             Вызывает Parent->SetR(Result.GetRotation())
552             Вызывает Parent->UpdateWorldSpaceState(Result, FVec3(0))
554             Если (!Parent->Disabled())
556               Вызывает Solver->GetEvolution()->DirtyParticle(*Parent)
563     Вызывает OutUpdatedRigids.Add(Handle)
```

<a id="sym-217857"></a>

## Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20102

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 383 · function

```
Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20102(FBreakingEventData& BreakingEventData)
```

Лямбда AST · строки 383–390

```
382 Захват лямбды — [&CachedBreak, TimeStamp]
384 Если (BreakingEventData.BreakingData.TimeCreated != TimeStamp)
386   Вызывает BreakingEventData.BreakingData.AllBreakingsArray.Reset()
387   Записывает в BreakingEventData.BreakingData.TimeCreated значение TimeStamp
389 Вызывает BreakingEventData.BreakingData.AllBreakingsArray.Add(CachedBreak)
```

<a id="sym-217858"></a>

## Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20202

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 429 · function

```
Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20202(FTrailingEventData& TrailingEventData)
```

Лямбда AST · строки 429–436

```
428 Захват лямбды — [&CachedTrail , TimeStamp]
430 Если (TrailingEventData.TrailingData.TimeCreated != TimeStamp)
432   Вызывает TrailingEventData.TrailingData.AllTrailingsArray.Reset()
433   Записывает в TrailingEventData.TrailingData.TimeCreated значение TimeStamp
435 Вызывает TrailingEventData.TrailingData.AllTrailingsArray.Add(CachedTrail)
```

<a id="sym-217859"></a>

## Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20302

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 469 · function

```
Chaos::FGeometryCollectionCacheAdapter::Playback_PreSolve::__anonf94d3da20302(FCollisionEventData& CollisionEventData)
```

Лямбда AST · строки 469–478

```
468 Захват лямбды — [&CachedCollision, TimeStamp, Proxy]
470 Если (CollisionEventData.CollisionData.TimeCreated != TimeStamp)
472   Вызывает CollisionEventData.CollisionData.AllCollisionsArray.Reset()
473   Вызывает CollisionEventData.PhysicsProxyToCollisionIndices.Reset()
474   Записывает в CollisionEventData.CollisionData.TimeCreated значение TimeStamp
476 Объявляет — int32 NewIdx = CollisionEventData.CollisionData.AllCollisionsArray.Add(CachedCollision);
477 Вызывает CollisionEventData.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap.FindOrAdd(Proxy).Add(NewIdx)
```

<a id="sym-217860"></a>

## Chaos::FGeometryCollectionCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 568 · function

```
bool Chaos::FGeometryCollectionCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 568–596

```
570 Объявляет — UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(InComponent);
572 Если (!GeomComponent)
574   Возвращает false
577 Объявляет — const UGeometryCollection* Collection = GeomComponent->RestCollection;
579 Если (!Collection || !Collection->GetGeometryCollection().IsValid())
581   Возвращает false
586 Объявляет — const int32 NumTransforms = Collection->GetGeometryCollection()->Transform.Num();
587 Перебор — for(const int32 ParticleIndex : InCache->TrackToParticle)
589   Если (ParticleIndex < 0 || ParticleIndex >= NumTransforms)
591     Возвращает false
595 Возвращает true
```

<a id="sym-217861"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 598 · function

```
FGuid Chaos::FGeometryCollectionCacheAdapter::GetGuid() const
```

AST · строки 598–603

```
600 Объявляет — FGuid NewGuid;
601 Вызывает checkSlow(FGuid::Parse(TEXT("A3147746B50C47C883B93DBF85CBB589"), NewGuid))
602 Возвращает NewGuid
```

<a id="sym-217862"></a>

## Chaos::FGeometryCollectionCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 605 · function

```
Chaos::FPhysicsSolver * Chaos::FGeometryCollectionCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 605–629

```
608 Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(InComponent))
610   Если (AChaosSolverActor* SolverActor = GeometryCollectionComponent->GetPhysicsSolverActor())
612     Возвращает SolverActor->GetSolver()
617 Если (InComponent && InComponent->GetWorld())
619   Объявляет — UWorld* ComponentWorld = InComponent->GetWorld();
621   Если (FPhysScene* WorldScene = ComponentWorld->GetPhysicsScene())
623     Возвращает WorldScene->GetSolver()
628 Возвращает nullptr
```

<a id="sym-217863"></a>

## Chaos::FGeometryCollectionCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 631 · function

```
Chaos::FPhysicsSolverEvents * Chaos::FGeometryCollectionCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

Возвращает результат GetComponentSolver с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает GetComponentSolver(InComponent)
```

<a id="sym-217864"></a>

## Chaos::FGeometryCollectionCacheAdapter::SetRestState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 636 · function

```
void Chaos::FGeometryCollectionCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

AST · строки 636–724

```
640 Вызывает EnsureIsInGameThreadContext()
643 Если (!InCache || InCache->GetDuration() == 0.0f)
645   Завершает вызов без значения
648 Если (UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent))
650   Объявляет — const FTransform ActorToWorld = InRootTransform;
651   Объявляет — FTransform WorldToComponent = Comp->GetComponentTransform().Inverse();
652   Объявляет — FTransform ActorToComponent = ActorToWorld * WorldToComponent;
653   Объявляет — const FTransform CompScaleTransform = FTransform(FQuat::Identity, FVector::ZeroVector, Comp->GetComponentTransform().GetScale3D());
654   Объявляет — const bool bIsScaledComponent = !CompScaleTransform.GetScale3D().Equals(FVector::OneVector);
656   Если (const UGeometryCollection* RestCollection = Comp->GetRestCollection())
658     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
659     Объявляет — const int32 NumTransforms = GeometryCollection->NumElements(FGeometryCollection::TransformGroup);
661     Объявляет — FPlaybackTickRecord TickRecord;
662     Вызывает TickRecord.SetLastTime(InTime)
663     Объявляет — FCacheEvaluationContext Context(TickRecord);
664     Записывает в Context.bEvaluateTransform значение true
665     Записывает в Context.bEvaluateCurves значение false
666     Записывает в Context.bEvaluateEvents значение false
669     Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
670     Объявляет — const int32 NumCacheTransforms = EvaluatedResult.Transform.Num();
673     Объявляет — TArray<FTransform> RestTransforms;
674     Вызывает RestTransforms.SetNum(NumTransforms)
675     Цикл — for (int32 Idx = 0; Idx < NumTransforms; ++Idx)
677       Записывает в RestTransforms[Idx] значение FTransform(GeometryCollection->Transform[Idx])
680     Цикл — for (int32 CacheIdx = 0; CacheIdx < NumCacheTransforms; ++CacheIdx)
682       Объявляет — const int32 TransformIdx = EvaluatedResult.ParticleIndices[CacheIdx];
683       Записывает в RestTransforms[TransformIdx] значение EvaluatedResult.Transform[CacheIdx] * ActorToComponent
686     Если (bIsScaledComponent)
688       Объявляет — const TManagedArray<FTransform>& MassToLocal = GeometryCollection->GetAttribute<FTransform>("MassToLocal", FGeometryCollection::TransformGroup);
689       Цикл — for (int32 CacheIdx = 0; CacheIdx < NumCacheTransforms; ++CacheIdx)
691         Объявляет — const int32 TransformIdx = EvaluatedResult.ParticleIndices[CacheIdx];
692         Объявляет — FTransform MassToLocalTransform = MassToLocal[TransformIdx];
693         Записывает в RestTransforms[TransformIdx] значение MassToLocalTransform.Inverse() * CompScaleTransform * MassToLocalTransform * RestTransforms[TransformIdx]
698     Объявляет — TArray<int32> ReleaseIndices = GatherAllBreaksUpToTime(InCache, InTime);
699     Объявляет — const TManagedArray<int32>& Parent = GeometryCollection->Parent;
700     Объявляет — const int32 RootIndex = Comp->GetRootIndex();
701     Объявляет — bool bIsRootBroken = false;
702     Перебор — for (int32 ReleaseIdx : ReleaseIndices)
704       Объявляет — const int32 ClusterIdx = Parent[ReleaseIdx];
705       Если (ClusterIdx == RootIndex)
707         Записывает в bIsRootBroken значение true
709       Если (ClusterIdx > INDEX_NONE)
711         Записывает в RestTransforms[ClusterIdx] значение FTransform::Identity
715     Если (bIsRootBroken != Comp->IsForceBrokenForCustomRenderer())
718       Вызывает Comp->ForceBrokenForCustomRenderer(bIsRootBroken)
721     Вызывает Comp->SetRestState(MoveTemp(RestTransforms))
```

<a id="sym-217865"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 726 · function

```
void Chaos::FGeometryCollectionCacheAdapter::EmitEvents(UPrimitiveComponent * InComponent,UChaosCache * InCache,FPlaybackTickRecord & TickRecord) const
```

AST · строки 726–747

```
728 Вызывает EnsureIsInGameThreadContext()
730 Если (!InCache || InCache->GetDuration() == 0.0f)
732   Завершает вызов без значения
735 Если (UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent))
737   Объявляет — FCacheEvaluationContext Context(TickRecord);
738   Записывает в Context.bEvaluateTransform значение false
739   Записывает в Context.bEvaluateCurves значение false
740   Записывает в Context.bEvaluateEvents значение true
742   Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
744   Вызывает EmitBreakingEvents_GameThread(*Comp, EvaluatedResult)
745   Вызывает EmitCollisionEvents_GameThread(*Comp, EvaluatedResult)
```

<a id="sym-217866"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitCollisionEvents_GameThread

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 749 · function

```
void Chaos::FGeometryCollectionCacheAdapter::EmitCollisionEvents_GameThread(UPrimitiveComponent & InComponent,const FCacheEvaluationResult & Results) const
```

AST · строки 749–801

```
751 Если (const TArray<FCacheEventHandle>* CollisionEvents = Results.Events.Find(FCollisionEvent::EventName))
753   Объявляет — UWorld* ComponentWorld = InComponent.GetWorld();
754   Если (FPhysScene* PhysicsScene = ComponentWorld ? ComponentWorld->GetPhysicsScene() : nullptr)
756     Объявляет — UChaosEventRelay* ChaosEventRelay = PhysicsScene->GetChaosEventRelay();
757     Если (ChaosEventRelay && ChaosEventRelay->OnCollisionEvent.IsBound())
759       Объявляет — const FTransform ComponentToWorld = InComponent.GetComponentToWorld();
761       Объявляет — TArray<FCollisionChaosEvent> CollisionsEventsToEmit;
762       Перебор — for (const FCacheEventHandle& Handle : *CollisionEvents)
764         Если (const FCollisionEvent* CachedEvent = Handle.GetConst<FCollisionEvent>())
766           Объявляет — FCollisionChaosEvent& CollisionEvent = CollisionsEventsToEmit.AddDefaulted_GetRef();
767           Записывает в CollisionEvent.Location значение ComponentToWorld.TransformPosition(CachedEvent->Location)
768           Записывает в CollisionEvent.AccumulatedImpulse значение ComponentToWorld.TransformVectorNoScale(CachedEvent->AccumulatedImpulse)
769           Записывает в CollisionEvent.Normal значение ComponentToWorld.TransformVectorNoScale(CachedEvent->Normal)
770           Записывает в CollisionEvent.PenetrationDepth значение CachedEvent->PenetrationDepth
774           Записывает в CollisionEvent.Body1.Component значение &InComponent
775           Записывает в CollisionEvent.Body2.Component значение &InComponent
777           Записывает в CollisionEvent.Body1.Velocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->Velocity1)
778           Записывает в CollisionEvent.Body1.DeltaVelocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->DeltaVelocity1)
779           Записывает в CollisionEvent.Body1.AngularVelocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->AngularVelocity1)
780           Записывает в CollisionEvent.Body1.Mass значение CachedEvent->Mass1
781           Записывает в CollisionEvent.Body1.PhysMaterial значение nullptr
782           Записывает в CollisionEvent.Body1.BodyIndex значение INDEX_NONE
783           Записывает в CollisionEvent.Body1.BoneName значение NAME_None
785           Записывает в CollisionEvent.Body2.Velocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->Velocity2)
786           Записывает в CollisionEvent.Body2.DeltaVelocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->DeltaVelocity2)
787           Записывает в CollisionEvent.Body2.AngularVelocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->AngularVelocity2)
788           Записывает в CollisionEvent.Body2.Mass значение CachedEvent->Mass2
789           Записывает в CollisionEvent.Body2.PhysMaterial значение nullptr
790           Записывает в CollisionEvent.Body2.BodyIndex значение INDEX_NONE
791           Записывает в CollisionEvent.Body2.BoneName значение NAME_None
794       Если (CollisionsEventsToEmit.Num() > 0)
796         Вызывает ChaosEventRelay->DispatchPhysicsCollisionEvents(CollisionsEventsToEmit)
```

<a id="sym-217867"></a>

## Chaos::FGeometryCollectionCacheAdapter::EmitBreakingEvents_GameThread

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 803 · function

```
void Chaos::FGeometryCollectionCacheAdapter::EmitBreakingEvents_GameThread(UPrimitiveComponent & InComponent,const FCacheEvaluationResult & Results) const
```

AST · строки 803–842

```
805 Если (const TArray<FCacheEventHandle>* BreakingEvents = Results.Events.Find(FBreakingEvent::EventName))
807   Объявляет — UWorld* ComponentWorld = InComponent.GetWorld();
808   Если (FPhysScene* PhysicsScene = ComponentWorld ? ComponentWorld->GetPhysicsScene() : nullptr)
810     Объявляет — UChaosEventRelay* ChaosEventRelay = PhysicsScene->GetChaosEventRelay();
811     Если (ChaosEventRelay && ChaosEventRelay->OnBreakEvent.IsBound())
813       Объявляет — const FTransform ComponentToWorld = InComponent.GetComponentToWorld();
815       Объявляет — TArray<FChaosBreakEvent> BreakEventsToEmit;
816       Перебор — for (const FCacheEventHandle& Handle : *BreakingEvents)
818         Если (const FBreakingEvent* CachedEvent = Handle.GetConst<FBreakingEvent>())
820           Объявляет — FChaosBreakEvent& BreakEvent = BreakEventsToEmit.AddDefaulted_GetRef();
821           Записывает в BreakEvent.Component значение &InComponent
822           Записывает в BreakEvent.Location значение ComponentToWorld.TransformPosition(CachedEvent->Location)
823           Записывает в BreakEvent.Orientation значение ComponentToWorld.TransformRotation(CachedEvent->Orientation)
824           Записывает в BreakEvent.Velocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->Velocity)
825           Записывает в BreakEvent.AngularVelocity значение ComponentToWorld.TransformVectorNoScale(CachedEvent->AngularVelocity)
826           Объявляет — const FVector Extents = (CachedEvent->BoundingBoxMax - CachedEvent->BoundingBoxMin) * 0.5;
827           Объявляет — const FBox Bounds(CachedEvent->Location - Extents, CachedEvent->Location + Extents);
828           Объявляет — const FBox TransformedBounds = Bounds.TransformBy(ComponentToWorld);
829           Записывает в BreakEvent.Extents значение TransformedBounds.GetExtent()
830           Записывает в BreakEvent.Mass значение CachedEvent->Mass
831           Записывает в BreakEvent.Index значение CachedEvent->Index
832           Записывает в BreakEvent.bFromCrumble значение false
835       Если (BreakEventsToEmit.Num() > 0)
837         Вызывает ChaosEventRelay->DispatchPhysicsBreakEvents(BreakEventsToEmit)
```

<a id="sym-217868"></a>

## Chaos::FGeometryCollectionCacheAdapter::RegisterEventHandler

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 844 · function

```
void Chaos::FGeometryCollectionCacheAdapter::RegisterEventHandler(FGeometryCollectionPhysicsProxy * Proxy)
```

AST · строки 844–887

```
846 Если (!Proxy)
848   Завершает вызов без значения
851 Если (Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>())
853   Объявляет — const FSimulationParameters& SimulationParameters = Proxy->GetSimParameters();
856   Если (Chaos::FEventManager* EventManager = Solver->GetEventManager())
858     Если (SimulationParameters.bGenerateCollisionData || SimulationParameters.bGenerateGlobalCollisionData)
860       Объявляет — const FSolverEventPair SolverCollisionEventPair{ Solver,Chaos::EEventType::Collision };
861       Если (!SolversListenedToForEvents.Contains(SolverCollisionEventPair))
863         Вызывает EventManager->RegisterHandler<Chaos::FCollisionEventData>(Chaos::EEventType::Collision, this, &FGeometryCollectionCacheAdapter::HandleCollisionEvents)
864         Вызывает SolversListenedToForEvents.Add(SolverCollisionEventPair)
867     Если (SimulationParameters.bGenerateBreakingData || SimulationParameters.bGenerateGlobalBreakingData)
869       Объявляет — const FSolverEventPair SolverBreakingEventPair{ Solver,Chaos::EEventType::Breaking };
870       Если (!SolversListenedToForEvents.Contains(SolverBreakingEventPair))
872         Вызывает EventManager->RegisterHandler<Chaos::FBreakingEventData>(Chaos::EEventType::Breaking, this, &FGeometryCollectionCacheAdapter::HandleBreakingEvents)
873         Вызывает SolversListenedToForEvents.Add(SolverBreakingEventPair)
876     Если (SimulationParameters.bGenerateTrailingData || SimulationParameters.bGenerateGlobalTrailingData)
878       Объявляет — const FSolverEventPair SolverTrailingEventPair{ Solver,Chaos::EEventType::Trailing};
879       Если (!SolversListenedToForEvents.Contains(SolverTrailingEventPair))
881         Вызывает EventManager->RegisterHandler<Chaos::FTrailingEventData>(Chaos::EEventType::Trailing, this, &FGeometryCollectionCacheAdapter::HandleTrailingEvents)
882         Вызывает SolversListenedToForEvents.Add(SolverTrailingEventPair)
```

<a id="sym-217869"></a>

## Chaos::FGeometryCollectionCacheAdapter::UnregisterEventHandler

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 889 · function

```
void Chaos::FGeometryCollectionCacheAdapter::UnregisterEventHandler(FGeometryCollectionPhysicsProxy * Proxy)
```

AST · строки 889–946

```
891 Если (!Proxy)
893   Завершает вызов без значения
896 Если (Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>())
899   Объявляет — bool bListenToCollisionEvents = false;
900   Объявляет — bool bListenToBreakingEvents = false;
901   Объявляет — bool bListenToTrailingEvents = false;
902   Перебор — for (const TPair<IPhysicsProxyBase*, FCachedEventData>& CacheDataPair : CachedData)
904     Объявляет — const IPhysicsProxyBase* OtherProxy = CacheDataPair.Key;
905     Объявляет — const FGeometryCollectionPhysicsProxy* OtherGCProxy = OtherProxy->GetType() == FGeometryCollectionPhysicsProxy::ConcreteType() ? static_cast<const FGeometryCollectionPhysicsProxy*>(OtherProxy) : nullptr;
911     Если (Proxy != OtherGCProxy && OtherGCProxy)
913       Объявляет — const FSimulationParameters& OtherSimParams = OtherGCProxy->GetSimParameters();
914       Если (OtherProxy->GetSolver<Chaos::FPhysicsSolver>() == Solver)
916         Обновляет bListenToCollisionEvents операцией |= с (OtherSimParams.bGenerateCollisionData || OtherSimParams.bGenerateGlobalCollisionData)
917         Обновляет bListenToBreakingEvents операцией |= с (OtherSimParams.bGenerateBreakingData || OtherSimParams.bGenerateGlobalBreakingData)
918         Обновляет bListenToTrailingEvents операцией |= с (OtherSimParams.bGenerateTrailingData || OtherSimParams.bGenerateGlobalTrailingData)
924   Если (Chaos::FEventManager* EventManager = Solver->GetEventManager())
926     Если (!bListenToCollisionEvents)
928       Объявляет — const FSolverEventPair SolverCollisionEventPair{ Solver,Chaos::EEventType::Collision };
929       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Collision, this)
930       Вызывает SolversListenedToForEvents.Remove(SolverCollisionEventPair)
932     Если (!bListenToBreakingEvents)
934       Объявляет — const FSolverEventPair SolverBreakingEventPair{ Solver,Chaos::EEventType::Breaking };
935       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Breaking, this)
936       Вызывает SolversListenedToForEvents.Remove(SolverBreakingEventPair)
938     Если (!bListenToTrailingEvents)
940       Объявляет — const FSolverEventPair SolverTrailingEventPair{ Solver,Chaos::EEventType::Trailing };
941       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Trailing, this)
942       Вызывает SolversListenedToForEvents.Remove(SolverTrailingEventPair)
```

<a id="sym-217870"></a>

## Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 948 · function

```
bool Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 948–1000

```
950 Вызывает EnsureIsInGameThreadContext()
952 Объявляет — UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent);
953 Объявляет — FGeometryCollectionPhysicsProxy* Proxy = Comp ? Comp->GetPhysicsProxy() : nullptr;
955 Если (!Proxy)
957   Возвращает false
959 Если (Comp)
962   Вызывает Comp->ForceBrokenForCustomRenderer(false)
965 Объявляет — Chaos::FPhysicsSolver* Solver = Proxy->GetSolver<Chaos::FPhysicsSolver>();
966 Если (!Solver)
968   Возвращает false
972 Вызывает Solver->AdvanceAndDispatch_External(0)
973 Вызывает Solver->WaitOnPendingTasks_External()
976 Вызывает Solver->EnqueueCommandImmediate([Solver]() { Solver->SetGenerateBreakingData(true); Solver->SetGenerateCollisionData(true); Solver->SetGenerateTrailingData(true); })
984 Вызывает RegisterEventHandler(Proxy)
987 Если (CachedData.Num() == 0)
989   Записывает в BreakingDataArray значение nullptr
990   Записывает в CollisionDataArray значение nullptr
991   Записывает в TrailingDataArray значение nullptr
994 Объявляет — FCachedEventData& CachedEventData = CachedData.FindOrAdd(Proxy);
995 Записывает в CachedEventData.ProxyBreakingDataIndices значение nullptr
996 Записывает в CachedEventData.ProxyCollisionDataIndices значение nullptr
997 Записывает в CachedEventData.ProxyTrailingDataIndices значение nullptr
999 Возвращает true
```

<a id="sym-217871"></a>

## Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord::__anonf94d3da20402

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 977 · function

```
Chaos::FGeometryCollectionCacheAdapter::InitializeForRecord::__anonf94d3da20402()
```

Лямбда AST · строки 977–981

```
976 Захват лямбды — [Solver]
978 Вызывает Solver->SetGenerateBreakingData(true)
979 Вызывает Solver->SetGenerateCollisionData(true)
980 Вызывает Solver->SetGenerateTrailingData(true)
```

<a id="sym-217872"></a>

## Chaos::FGeometryCollectionCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1002 · function

```
bool Chaos::FGeometryCollectionCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

AST · строки 1002–1060

```
1004 Вызывает EnsureIsInGameThreadContext()
1006 Если (UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent))
1008   Если (const UGeometryCollection* RestCollection = Comp->GetRestCollection())
1012     Объявляет — TArray<FTransform> InitialTransforms;
1014     Объявляет — FPlaybackTickRecord TickRecord;
1015     Вызывает TickRecord.SetLastTime(InTime)
1016     Объявляет — FCacheEvaluationContext Context(TickRecord);
1017     Записывает в Context.bEvaluateTransform значение true
1018     Записывает в Context.bEvaluateCurves значение false
1019     Записывает в Context.bEvaluateEvents значение false
1022     Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
1023     Объявляет — const int32 NumCacheTransforms = EvaluatedResult.Transform.Num();
1026     Объявляет — TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
1027     Объявляет — const int32 NumTransforms = GeometryCollection->NumElements(FGeometryCollection::TransformGroup);
1029     Вызывает InitialTransforms.SetNum(NumTransforms)
1030     Цикл — for (int32 Idx = 0; Idx < NumTransforms; ++Idx)
1032       Записывает в InitialTransforms[Idx] значение FTransform(GeometryCollection->Transform[Idx])
1035     Цикл — for (int32 CacheIdx = 0; CacheIdx < NumCacheTransforms; ++CacheIdx)
1037       Объявляет — const int32 TransformIdx = EvaluatedResult.ParticleIndices[CacheIdx];
1038       Записывает в InitialTransforms[TransformIdx] значение EvaluatedResult.Transform[CacheIdx]
1043     Вызывает Comp->ForceBrokenForCustomRenderer(false)
1045     Вызывает Comp->SetInitialTransforms(InitialTransforms)
1047     Объявляет — TArray<int32> ReleaseIndices = GatherAllBreaksUpToTime(InCache, InTime);
1048     Вызывает Comp->SetInitialClusterBreaks(ReleaseIndices)
1050     Вызывает Comp->SetDynamicState(Chaos::EObjectStateType::Kinematic)
1053     Вызывает Comp->SetSimulatePhysics(true)
1055     Возвращает true
1059 Возвращает false
```

<a id="sym-217873"></a>

## Chaos::FGeometryCollectionCacheAdapter::FinalizeComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1062 · function

```
void Chaos::FGeometryCollectionCacheAdapter::FinalizeComponent(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

AST · строки 1062–1075

```
1064 Вызывает EnsureIsInGameThreadContext()
1067 Если (UGeometryCollectionComponent* Comp = CastChecked<UGeometryCollectionComponent>(InComponent))
1069   Если (FGeometryCollectionPhysicsProxy* Proxy = Comp->GetPhysicsProxy())
1071     Вызывает UnregisterEventHandler(Proxy)
1072     Вызывает CachedData.Remove(Proxy)
```

<a id="sym-217874"></a>

## Chaos::FGeometryCollectionCacheAdapter::GatherAllBreaksUpToTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1077 · function

```
TArray<int32> Chaos::FGeometryCollectionCacheAdapter::GatherAllBreaksUpToTime(UChaosCache * InCache,float InTime) const
```

AST · строки 1077–1109

```
1080 Объявляет — TArray<int32> ReleaseIndices;
1082 Объявляет — FPlaybackTickRecord TickRecord;
1083 Вызывает TickRecord.SetLastTime(0.0)
1084 Вызывает TickRecord.SetDt(InTime)
1085 Объявляет — FCacheEvaluationContext Context(TickRecord);
1086 Записывает в Context.bEvaluateTransform значение false
1087 Записывает в Context.bEvaluateCurves значение false
1088 Записывает в Context.bEvaluateEvents значение true
1091 Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
1092 Объявляет — const TArray<FCacheEventHandle>* EnableEvents = EvaluatedResult.Events.Find(FEnableStateEvent::EventName);
1093 Если (EnableEvents)
1095   Вызывает ReleaseIndices.Reserve(EnableEvents->Num())
1096   Перебор — for (const FCacheEventHandle& Handle : *EnableEvents)
1098     Если (const FEnableStateEvent* Event = Handle.GetConst<FEnableStateEvent>())
1100       Если (Event->bEnable)
1102         Вызывает ReleaseIndices.Add(Event->Index)
1108 Возвращает ReleaseIndices
```

<a id="sym-217875"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleBreakingEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1111 · function

```
void Chaos::FGeometryCollectionCacheAdapter::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

AST · строки 1111–1128

```
1113 Вызывает EnsureIsInGameThreadContext()
1115 Записывает в BreakingDataArray значение &Event.BreakingData.AllBreakingsArray
1117 Перебор — for (TPair<IPhysicsProxyBase*, FCachedEventData>& Data : CachedData)
1119   Если (Event.PhysicsProxyToBreakingIndices.PhysicsProxyToIndicesMap.Contains(Data.Key))
1121     Записывает в Data.Value.ProxyBreakingDataIndices значение &Event.PhysicsProxyToBreakingIndices.PhysicsProxyToIndicesMap[Data.Key]
1123   Иначе
1125     Записывает в Data.Value.ProxyBreakingDataIndices значение nullptr
```

<a id="sym-217876"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleCollisionEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1130 · function

```
void Chaos::FGeometryCollectionCacheAdapter::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

AST · строки 1130–1147

```
1132 Вызывает EnsureIsInGameThreadContext()
1134 Записывает в CollisionDataArray значение &Event.CollisionData.AllCollisionsArray
1136 Перебор — for (TPair<IPhysicsProxyBase*, FCachedEventData>& Data : CachedData)
1138   Если (Event.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap.Contains(Data.Key))
1140     Записывает в Data.Value.ProxyCollisionDataIndices значение &Event.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap[Data.Key]
1142   Иначе
1144     Записывает в Data.Value.ProxyCollisionDataIndices значение nullptr
```

<a id="sym-217877"></a>

## Chaos::FGeometryCollectionCacheAdapter::HandleTrailingEvents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/GeometryCollectionComponentCacheAdapter.cpp, строка 1149 · function

```
void Chaos::FGeometryCollectionCacheAdapter::HandleTrailingEvents(const Chaos::FTrailingEventData & Event)
```

AST · строки 1149–1166

```
1151 Вызывает EnsureIsInGameThreadContext()
1153 Записывает в TrailingDataArray значение &Event.TrailingData.AllTrailingsArray
1155 Перебор — for (TPair<IPhysicsProxyBase*, FCachedEventData>& Data : CachedData)
1157   Если (Event.PhysicsProxyToTrailingIndices.PhysicsProxyToIndicesMap.Contains(Data.Key))
1159     Записывает в Data.Value.ProxyTrailingDataIndices значение &Event.PhysicsProxyToTrailingIndices.PhysicsProxyToIndicesMap[Data.Key]
1161   Иначе
1163     Записывает в Data.Value.ProxyTrailingDataIndices значение nullptr
```

<a id="sym-217878"></a>

## Chaos::FStaticMeshCacheAdapter::SupportsComponentClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 17 · function

```
FComponentCacheAdapter::SupportType Chaos::FStaticMeshCacheAdapter::SupportsComponentClass(UClass * InComponentClass) const
```

AST · строки 17–30

```
19 Объявляет — UClass* Desired = GetDesiredClass();
20 Если (InComponentClass == Desired)
22   Возвращает FComponentCacheAdapter::SupportType::Direct
24 Иначе
24   Если (InComponentClass->IsChildOf(Desired))
26     Возвращает FComponentCacheAdapter::SupportType::Derived
29 Возвращает FComponentCacheAdapter::SupportType::None
```

<a id="sym-217879"></a>

## Chaos::FStaticMeshCacheAdapter::GetDesiredClass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 32 · function

```
UClass * Chaos::FStaticMeshCacheAdapter::GetDesiredClass() const
```

Возвращает результат UStaticMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает UStaticMeshComponent::StaticClass()
```

<a id="sym-217880"></a>

## Chaos::FStaticMeshCacheAdapter::GetPriority

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 37 · function

```
uint8 Chaos::FStaticMeshCacheAdapter::GetPriority() const
```

AST · строки 37–40

```
39 Возвращает EngineAdapterPriorityBegin
```

<a id="sym-217881"></a>

## Chaos::RecordToCacheInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 42 · function

```
void Chaos::RecordToCacheInternal(FSingleParticlePhysicsProxy * InProxy,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime)
```

AST · строки 42–61

```
44 Если (!InProxy)
46   Завершает вызов без значения
49 Если (TGeometryParticleHandle<FReal,3>* Handle = InProxy->GetHandle_LowLevel())
51   Если (FPBDRigidParticleHandle* AsRigid = Handle->CastToRigidParticle())
53     Объявляет — FPendingParticleWrite NewData;
55     Записывает в NewData.ParticleIndex значение 0
56     Записывает в NewData.PendingTransform значение FTransform(AsRigid->GetR(), AsRigid->GetX()).GetRelativeTransform(InRootTransform)
58     Вызывает OutFrame.PendingParticleData.Add(MoveTemp(NewData))
```

<a id="sym-217882"></a>

## Chaos::FStaticMeshCacheAdapter::Record_PostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 63 · function

```
void Chaos::FStaticMeshCacheAdapter::Record_PostSolve(UPrimitiveComponent * InComponent,const FTransform & InRootTransform,FPendingFrameWrite & OutFrame,Chaos::FReal InTime) const
```

AST · строки 63–70

```
65 Объявляет — UStaticMeshComponent* MeshComp = CastChecked<UStaticMeshComponent>(InComponent);
67 Объявляет — FSingleParticlePhysicsProxy* PhysProxy = MeshComp->BodyInstance.GetPhysicsActor();
69 Вызывает RecordToCacheInternal(PhysProxy, InRootTransform, OutFrame, InTime)
```

<a id="sym-217883"></a>

## Chaos::PlayFromCacheInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 72 · function

```
void Chaos::PlayFromCacheInternal(FSingleParticlePhysicsProxy * InProxy,UChaosCache * InCache,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids)
```

AST · строки 72–103

```
74 Если (!InCache || InCache->GetDuration() == 0.0f || !InProxy)
76   Завершает вызов без значения
79 Объявляет — TGeometryParticleHandle<FReal,3>* Handle = InProxy->GetHandle_LowLevel();
81 Если (Handle && Handle->ObjectState() == EObjectStateType::Kinematic)
83   Если (FPBDRigidParticleHandle* AsRigid = Handle->CastToRigidParticle())
85     Объявляет — FCacheEvaluationContext Context(TickRecord);
86     Записывает в Context.bEvaluateTransform значение true
87     Записывает в Context.bEvaluateCurves значение false
88     Записывает в Context.bEvaluateEvents значение false
91     Объявляет — FCacheEvaluationResult EvaluatedResult = InCache->Evaluate(Context, nullptr);
94     Если (EvaluatedResult.Transform.Num() == 1)
96       Вызывает AsRigid->SetX(EvaluatedResult.Transform[0].GetTranslation())
97       Вызывает AsRigid->SetR(EvaluatedResult.Transform[0].GetRotation())
100     Вызывает OutUpdatedRigids.Add(AsRigid)
```

<a id="sym-217884"></a>

## Chaos::FStaticMeshCacheAdapter::Playback_PreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 105 · function

```
void Chaos::FStaticMeshCacheAdapter::Playback_PreSolve(UPrimitiveComponent * InComponent,UChaosCache * InCache,Chaos::FReal InTime,FPlaybackTickRecord & TickRecord,TArray<TPBDRigidParticleHandle<Chaos::FReal,3> * > & OutUpdatedRigids) const
```

AST · строки 105–112

```
107 Объявляет — UStaticMeshComponent* MeshComp = CastChecked<UStaticMeshComponent>(InComponent);
109 Объявляет — FSingleParticlePhysicsProxy* PhysProxy = MeshComp->BodyInstance.GetPhysicsActor();
111 Вызывает PlayFromCacheInternal(PhysProxy, InCache, TickRecord, OutUpdatedRigids)
```

<a id="sym-217885"></a>

## Chaos::FStaticMeshCacheAdapter::GetGuid

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 114 · function

```
FGuid Chaos::FStaticMeshCacheAdapter::GetGuid() const
```

AST · строки 114–119

```
116 Объявляет — FGuid NewGuid;
117 Вызывает checkSlow(FGuid::Parse(TEXT("82570E6C014B4D2FA7866A0EC99924C4"), NewGuid))
118 Возвращает NewGuid
```

<a id="sym-217886"></a>

## Chaos::FStaticMeshCacheAdapter::ValidForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 121 · function

```
bool Chaos::FStaticMeshCacheAdapter::ValidForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache) const
```

AST · строки 121–126

```
124 Объявляет — UStaticMeshComponent* Comp = Cast<UStaticMeshComponent>(InComponent);
125 Возвращает Comp && Comp->GetStaticMesh() && InCache->TrackToParticle.Num() > 0
```

<a id="sym-217887"></a>

## Chaos::FStaticMeshCacheAdapter::GetComponentSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 128 · function

```
Chaos::FPhysicsSolver * Chaos::FStaticMeshCacheAdapter::GetComponentSolver(UPrimitiveComponent * InComponent) const
```

AST · строки 128–141

```
130 Если (InComponent && InComponent->GetWorld())
132   Объявляет — UWorld* ComponentWorld = InComponent->GetWorld();
134   Если (FPhysScene* WorldScene = ComponentWorld->GetPhysicsScene())
136     Возвращает WorldScene->GetSolver()
140 Возвращает nullptr
```

<a id="sym-217888"></a>

## Chaos::FStaticMeshCacheAdapter::BuildEventsSolver

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 143 · function

```
Chaos::FPhysicsSolverEvents * Chaos::FStaticMeshCacheAdapter::BuildEventsSolver(UPrimitiveComponent * InComponent) const
```

Возвращает результат GetComponentSolver с аргументами InComponent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает GetComponentSolver(InComponent)
```

<a id="sym-217889"></a>

## Chaos::FStaticMeshCacheAdapter::SetRestState

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 148 · function

```
void Chaos::FStaticMeshCacheAdapter::SetRestState(UPrimitiveComponent * InComponent,UChaosCache * InCache,const FTransform & InRootTransform,Chaos::FReal InTime) const
```

AST · строки 148–171

```
150 Если (!InCache || InCache->GetDuration() == 0.0f)
152   Завершает вызов без значения
155 Если (InCache->ParticleTracks.Num() == 1)
158   Объявляет — FPlaybackTickRecord TickRecord;
159   Вызывает TickRecord.SetLastTime(InTime)
160   Объявляет — FCacheEvaluationContext Context(TickRecord);
161   Записывает в Context.bEvaluateTransform значение true
162   Записывает в Context.bEvaluateCurves значение false
163   Записывает в Context.bEvaluateEvents значение false
165   Объявляет — FTransform RestTransform;
166   Вызывает InCache->EvaluateSingle(0, TickRecord, nullptr, &RestTransform, nullptr)
169   Вызывает InComponent->SetWorldTransform(RestTransform * InRootTransform, false)
```

<a id="sym-217890"></a>

## Chaos::FStaticMeshCacheAdapter::InitializeForRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 173 · function

```
bool Chaos::FStaticMeshCacheAdapter::InitializeForRecord(UPrimitiveComponent * InComponent,UChaosCache * InCache)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–176

```
175 Возвращает true
```

<a id="sym-217891"></a>

## Chaos::FStaticMeshCacheAdapter::InitializeForPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/Adapters/StaticMeshComponentCacheAdapter.cpp, строка 178 · function

```
bool Chaos::FStaticMeshCacheAdapter::InitializeForPlayback(UPrimitiveComponent * InComponent,UChaosCache * InCache,float InTime)
```

AST · строки 178–188

```
180 Вызывает EnsureIsInGameThreadContext()
182 Если (Cast<UStaticMeshComponent>(InComponent) && InComponent->GetBodyInstance() && InComponent->GetBodyInstance()->GetPhysicsActor())
184   Вызывает FPhysInterface_Chaos::SetIsKinematic_AssumesLocked(InComponent->GetBodyInstance()->GetPhysicsActor(), true)
187 Возвращает true
```

<a id="sym-217892"></a>

## UChaosCacheCollection::GetAssetRegistryTags

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 11 · function

```
void UChaosCacheCollection::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 11–16

```
13 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
14 Вызывает Super::GetAssetRegistryTags(OutTags)
15 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-217893"></a>

## UChaosCacheCollection::GetAssetRegistryTags

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 18 · function

```
void UChaosCacheCollection::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 18–53

```
20 Ветка препроцессора — #if WITH_EDITOR
21   Объявляет — int32 NumCaches = Caches.Num();
23   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Number of Observed Components"), FString::FromInt(NumCaches), FAssetRegistryTag::TT_Numerical))
25   Объявляет — float MaxDuration = 0.0;
26   Объявляет — uint32 MaxRecordedFrames = 0;
27   Объявляет — int64 TotalTracks = 0;
28   Объявляет — int64 TotalTransformKeys = 0;
29   Цикл — for (int32 CacheIdx = 0; CacheIdx < NumCaches; ++CacheIdx)
31     Если (UChaosCache* Cache = Caches[CacheIdx])
33       Записывает в MaxDuration значение FMath::Max(MaxDuration, Cache->RecordedDuration)
34       Записывает в MaxRecordedFrames значение FMath::Max(MaxRecordedFrames, Cache->NumRecordedFrames)
35       Обновляет TotalTracks операцией += с Cache->ParticleTracks.Num()
36       Перебор — for (const FPerParticleCacheData& Track : Cache->ParticleTracks)
38         Обновляет TotalTransformKeys операцией += с Track.TransformData.GetNumKeys()
42   Объявляет — const int64 TransformStorageSizeInBytes = sizeof(FVector3f) + sizeof(FQuat4f) + sizeof(FVector3f) + sizeof(float);
43   Объявляет — const double EstimatedTransformMemoryInMegaBytes = double(TotalTransformKeys * TransformStorageSizeInBytes) / 1024.0 / 1024.0;
45   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Recorded Duration"), FString::Printf(TEXT("%.2f"), MaxDuration), FAssetRegistryTag::TT_Numerical))
46   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Recorded Frames"), FString::Printf(TEXT("%d"), MaxRecordedFrames), FAssetRegistryTag::TT_Numerical))
47   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Total Tracks"), FString::Printf(TEXT("%lld"), TotalTracks), FAssetRegistryTag::TT_Numerical))
48   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Total Transform Keys"), FString::Printf(TEXT("%lld"), TotalTransformKeys), FAssetRegistryTag::TT_Numerical))
49   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Estimated Transform Memory"), FString::Printf(TEXT("%.2f MB"), EstimatedTransformMemoryInMegaBytes), FAssetRegistryTag::TT_Numerical))
52 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-217894"></a>

## UChaosCacheCollection::FindCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 55 · function

```
UChaosCache * UChaosCacheCollection::FindCache(const FName & CacheName) const
```

AST · строки 55–67

```
57 Объявляет — TObjectPtr<UChaosCache> const* ExistingCache = Algo::FindByPredicate(Caches, [&CacheName](const UChaosCache* Test) { if (Test) { return Test->GetFName() == CacheName; } return false; });
66 Возвращает ExistingCache ? *ExistingCache : nullptr
```

<a id="sym-217895"></a>

## UChaosCacheCollection::FindCache::__anon9729cfbf0102

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 58 · function

```
UChaosCacheCollection::FindCache::__anon9729cfbf0102(const UChaosCache* Test)
```

Лямбда AST · строки 58–64

```
57 Захват лямбды — [&CacheName]
59 Если (Test)
61   Возвращает Test->GetFName() == CacheName
63 Возвращает false
```

<a id="sym-217896"></a>

## UChaosCacheCollection::FindOrAddCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 69 · function

```
UChaosCache * UChaosCacheCollection::FindOrAddCache(const FName & CacheName)
```

AST · строки 69–103

```
71 Объявляет — FName FinalName = CacheName;
72 Объявляет — UChaosCache* ResultCache = nullptr;
74 Если (FinalName != NAME_None)
76   Объявляет — TObjectPtr<UChaosCache>* ExistingCache = Algo::FindByPredicate(Caches, [&FinalName](const UChaosCache* Test) { if (Test) { return Test->GetFName() == FinalName; } return false; });
85   Записывает в ResultCache значение ExistingCache ? ExistingCache->Get() : nullptr
88 Если (!ResultCache)
92   Если (StaticFindObject(UChaosCache::StaticClass(), this, *FinalName.ToString()) || FinalName == NAME_None)
94     Записывает в FinalName значение MakeUniqueObjectName(this, UChaosCache::StaticClass(), *FinalName.GetPlainNameString())
97   Записывает в ResultCache значение NewObject<UChaosCache>(this, FinalName, RF_Transactional)
99   Вызывает Caches.Add(ResultCache)
102 Возвращает ResultCache
```

<a id="sym-217897"></a>

## UChaosCacheCollection::FindOrAddCache::__anon9729cfbf0202

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 77 · function

```
UChaosCacheCollection::FindOrAddCache::__anon9729cfbf0202(const UChaosCache* Test)
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [&FinalName]
78 Если (Test)
80   Возвращает Test->GetFName() == FinalName
82 Возвращает false
```

<a id="sym-217898"></a>

## UChaosCacheCollection::FlushAllCacheWrites

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 105 · function

```
void UChaosCacheCollection::FlushAllCacheWrites()
```

AST · строки 105–114

```
107 Вызывает ParallelFor(Caches.Num(), [this](int32 InIndex) { if (Caches[InIndex]) { Caches[InIndex]->FlushPendingFrames(); } })
```

<a id="sym-217899"></a>

## UChaosCacheCollection::FlushAllCacheWrites::__anon9729cfbf0302

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 108 · function

```
UChaosCacheCollection::FlushAllCacheWrites::__anon9729cfbf0302(int32 InIndex)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — [this]
109 Если (Caches[InIndex])
111   Вызывает Caches[InIndex]->FlushPendingFrames()
```

<a id="sym-217900"></a>

## UChaosCacheCollection::GetMaxDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 116 · function

```
float UChaosCacheCollection::GetMaxDuration() const
```

AST · строки 116–124

```
118 Объявляет — float MaxDuration = 0.0;
119 Перебор — for( UChaosCache* CacheInstance : Caches)
121   Записывает в MaxDuration значение FMath::Max(CacheInstance->GetDuration(), MaxDuration)
123 Возвращает MaxDuration
```

<a id="sym-217901"></a>

## UChaosCacheCollection::GetMaxNumFrames

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 126 · function

```
uint32 UChaosCacheCollection::GetMaxNumFrames() const
```

AST · строки 126–139

```
128 Объявляет — float MaxDuration = 0.0;
129 Объявляет — uint32 MaxFramesCount = 0;
130 Перебор — for(const UChaosCache* CacheInstance : Caches)
132   Если (CacheInstance->GetDuration() >= MaxDuration)
134     Записывает в MaxDuration значение CacheInstance->GetDuration()
135     Записывает в MaxFramesCount значение CacheInstance->NumRecordedFrames
138 Возвращает MaxFramesCount
```

<a id="sym-217902"></a>

## UChaosCacheCollection::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 142 · function

```
void UChaosCacheCollection::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 142–151

```
144 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
146 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
147 Если (PropertyName == GET_MEMBER_NAME_STRING_CHECKED(UChaosCacheCollection, InterpolationMode))
149   Вызывает SetInterpolationMode(InterpolationMode)
```

<a id="sym-217903"></a>

## UChaosCacheCollection::SetInterpolationMode

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheCollection.cpp, строка 154 · function

```
void UChaosCacheCollection::SetInterpolationMode(EChaosCacheInterpolationMode Mode)
```

AST · строки 154–164

```
156 Записывает в InterpolationMode значение Mode
157 Перебор — for (UChaosCache* CacheInstance : Caches)
159   Если (CacheInstance)
161     Записывает в CacheInstance->InterpolationMode значение Mode
```

<a id="sym-217904"></a>

## FCacheEventTrack::FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 8 · function

```
FCacheEventTrack::FCacheEventTrack()
```

AST · строки 8–13

```
9 Инициализирует — : Name(NAME_None) , Struct(nullptr)
11 Пустое тело функции.
```

<a id="sym-217905"></a>

## FCacheEventTrack::FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 15 · function

```
FCacheEventTrack::FCacheEventTrack(FName InName,UScriptStruct * InStruct)
```

AST · строки 15–20

```
16 Инициализирует — : Name(InName) , Struct(InStruct)
18 Пустое тело функции.
```

<a id="sym-217906"></a>

## FCacheEventTrack::~FCacheEventTrack

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 22 · function

```
FCacheEventTrack::~FCacheEventTrack()
```

Передаёт управление DestroyAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает DestroyAll()
```

<a id="sym-217907"></a>

## FCacheEventTrack::GetEventHandle

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 27 · function

```
FCacheEventTrack::FHandle FCacheEventTrack::GetEventHandle(int32 Index) const
```

AST · строки 27–38

```
29 Объявляет — FHandle NewHandle;
30 Если (EventData.IsValidIndex(Index))
32   Записывает в NewHandle.Track значение this
33   Записывает в NewHandle.Index значение Index
34   Записывает в NewHandle.Version значение TransientVersion
37 Возвращает NewHandle
```

<a id="sym-217908"></a>

## FCacheEventTrack::DestroyAll

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 40 · function

```
void FCacheEventTrack::DestroyAll()
```

AST · строки 40–60

```
42 Если (!Struct)
45   Вызывает check(EventData.Num() == 0)
46   Завершает вызов без значения
50 Операция — ++TransientVersion
52 Перебор — for(uint8* EventPtr : EventData)
54   Вызывает Struct->DestroyStruct(EventPtr)
55   Вызывает FMemory::Free(EventPtr)
58 Вызывает EventData.Reset()
59 Вызывает TimeStamps.Reset()
```

<a id="sym-217909"></a>

## FCacheEventTrack::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 62 · function

```
bool FCacheEventTrack::Serialize(FArchive & Ar)
```

AST · строки 62–81

```
65 Если (Ar.IsLoading() || Ar.IsSaving())
67   Объявляет — const UScriptStruct* ThisStruct = FCacheEventTrack::StaticStruct();
68   Вызывает ThisStruct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), Struct, nullptr)
71 Если (Ar.IsSaving())
73   Вызывает SaveEventsToArchive(Ar)
75 Иначе
75   Если (Ar.IsLoading())
77     Вызывает LoadEventsFromArchive(Ar)
80 Возвращает true
```

<a id="sym-217910"></a>

## FCacheEventTrack::Merge

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 83 · function

```
void FCacheEventTrack::Merge(FCacheEventTrack && Other)
```

AST · строки 83–113

```
85 Если (Other.TimeStamps.Num() == 0)
87   Завершает вызов без значения
91 Операция — ++Other.TransientVersion
92 Операция — ++TransientVersion
94 Объявляет — const int32 NumEntries = Other.TimeStamps.Num();
95 Цикл — for(int32 Index = 0; Index < NumEntries; ++Index)
97   Объявляет — int32 InsertIndex = Algo::LowerBound(TimeStamps, Other.TimeStamps[Index]);
99   Если (TimeStamps.IsValidIndex(InsertIndex))
101     Вызывает TimeStamps.Insert(Other.TimeStamps[Index], InsertIndex)
102     Вызывает EventData.Insert(Other.EventData[Index], InsertIndex)
104   Иначе
106     Вызывает TimeStamps.Add(Other.TimeStamps[Index])
107     Вызывает EventData.Add(Other.EventData[Index])
111 Вызывает Other.TimeStamps.Reset()
112 Вызывает Other.EventData.Reset()
```

<a id="sym-217911"></a>

## FCacheEventTrack::GetTransientVersion

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 115 · function

```
int32 FCacheEventTrack::GetTransientVersion() const
```

AST · строки 115–118

```
117 Возвращает TransientVersion
```

<a id="sym-217912"></a>

## FCacheEventTrack::PushEventInternal

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 120 · function

```
void FCacheEventTrack::PushEventInternal(float TimeStep,const void * Event)
```

AST · строки 120–134

```
123 Объявляет — uint8* NewData = reinterpret_cast<uint8*>(FMemory::Malloc(Struct->GetStructureSize()));
126 Вызывает Struct->InitializeStruct(NewData)
127 Вызывает Struct->CopyScriptStruct(NewData, Event)
129 Вызывает TimeStamps.Add(TimeStep)
130 Вызывает EventData.Add(NewData)
133 Операция — ++TransientVersion
```

<a id="sym-217913"></a>

## FCacheEventTrack::LoadEventsFromArchive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 136 · function

```
void FCacheEventTrack::LoadEventsFromArchive(FArchive & Ar)
```

AST · строки 136–159

```
138 Объявляет — UScriptStruct* StructToLoad = Struct;
139 Если (!StructToLoad)
142   Записывает в StructToLoad значение FCacheEventBase::StaticStruct()
144   Вызывает FMessageLog("LoadErrors").Error() ->AddToken(FTextToken::Create(NSLOCTEXT("ChaosCache", "StructLoadError", "Failed to load Chaos cache event track as the underlying struct was unavailable.")))
148 Объявляет — const int32 NumEvents = TimeStamps.Num();
150 Цикл — for(int32 Index = 0; Index < NumEvents; ++Index)
152   Объявляет — uint8* NewEvent = reinterpret_cast<uint8*>(FMemory::Malloc(StructToLoad->GetStructureSize()));
154   Вызывает StructToLoad->InitializeStruct(NewEvent)
155   Вызывает StructToLoad->SerializeItem(Ar, NewEvent, nullptr)
157   Вызывает EventData.Add(NewEvent)
```

<a id="sym-217914"></a>

## FCacheEventTrack::SaveEventsToArchive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 161 · function

```
void FCacheEventTrack::SaveEventsToArchive(FArchive & Ar)
```

AST · строки 161–179

```
163 Объявляет — UScriptStruct* StructToSave = Struct;
164 Если (!StructToSave)
167   Записывает в StructToSave значение FCacheEventBase::StaticStruct()
169   Вызывает FMessageLog("SaveErrors").Error() ->AddToken(FTextToken::Create(NSLOCTEXT("ChaosCache", "StructSaveError", "Failed to save Chaos cache event track as the underlying struct was unavailable.")))
173 Вызывает check(EventData.Num() == TimeStamps.Num())
175 Перебор — for(uint8* EventPtr : EventData)
177   Вызывает StructToSave->SerializeItem(Ar, EventPtr, nullptr)
```

<a id="sym-217915"></a>

## FCacheEventTrack::FHandle::IsAlive

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheEvents.cpp, строка 181 · function

```
bool FCacheEventTrack::FHandle::IsAlive() const
```

Границы Ctags · строки 181–184

```
183 Возвращает Index != INDEX_NONE && Track && Track->GetTransientVersion() == Version
```

<a id="sym-217916"></a>

## GetComponentCacheName

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 32 · function

```
FName GetComponentCacheName(UPrimitiveComponent * InComponent)
```

AST · строки 32–35

```
34 Возвращает FName(InComponent->GetPathName(InComponent->GetWorld()))
```

<a id="sym-217917"></a>

## FObservedComponent::ResetRuntimeData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 37 · function

```
void FObservedComponent::ResetRuntimeData(const EStartMode ManagerStartMode)
```

AST · строки 37–45

```
39 Записывает в bTriggered значение ManagerStartMode == EStartMode::Timed
40 Записывает в AbsoluteTime значение 0
41 Записывает в TimeSinceTrigger значение 0
42 Записывает в Cache значение nullptr
44 Вызывает TickRecord.Reset()
```

<a id="sym-217918"></a>

## FObservedComponent::IsEnabled

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 47 · function

```
bool FObservedComponent::IsEnabled(ECacheMode CacheMode) const
```

AST · строки 47–50

```
49 Возвращает (CacheMode == ECacheMode::Record) || bPlaybackEnabled
```

<a id="sym-217919"></a>

## FObservedComponent::PostSerialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 52 · function

```
void FObservedComponent::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 52–63

```
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.IsLoading() && ComponentRef.OtherActor.IsValid())
57 Записывает в SoftComponentRef.OtherActor значение ComponentRef.OtherActor.Get()
58 Записывает в SoftComponentRef.ComponentProperty значение ComponentRef.ComponentProperty
59 Записывает в SoftComponentRef.OverrideComponent значение ComponentRef.OverrideComponent
60 Записывает в SoftComponentRef.PathToComponent значение ComponentRef.PathToComponent
62 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-217920"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 64 · function

```
UPrimitiveComponent * FObservedComponent::GetComponent(AActor * OwningActor)
```

AST · строки 64–67

```
66 Возвращает Cast<UPrimitiveComponent>(SoftComponentRef.GetComponent(OwningActor))
```

<a id="sym-217921"></a>

## FObservedComponent::GetComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 69 · function

```
UPrimitiveComponent * FObservedComponent::GetComponent(AActor * OwningActor) const
```

AST · строки 69–72

```
71 Возвращает Cast<UPrimitiveComponent>(SoftComponentRef.GetComponent(OwningActor))
```

<a id="sym-217922"></a>

## AChaosCacheManager::AChaosCacheManager

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 74 · function

```
AChaosCacheManager::AChaosCacheManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 74–124

```
75 Инициализирует — : Super(ObjectInitializer) , CacheMode(ECacheMode::Record) , StartMode(EStartMode::Timed) , bStartOnBeginPlay(true) , bCanRecord(true) , bIsSimulating(false) , StartTimeAtBeginPlay(0) , PreviousStartTime(0)
86 Записывает в PrimaryActorTick.bCanEverTick значение true
89 Записывает в RootComponent значение ObjectInitializer.CreateDefaultSubobject<USceneComponent>(this, TEXT("Root"))
90 Вызывает RootComponent->SetMobility(EComponentMobility::Static)
93 Ветка препроцессора — #if WITH_EDITOR
94   Если (!IsRunningCommandlet())
96     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject; FName ID_CacheManager; FText NAME_CacheManager; FConstructorStatics() : SpriteTextureObject(TEXT("/Engine/EditorResources/S_Actor")) , ID_CacheManager(TEXT("Cache Manager")) , NAME_CacheManager(NSLOCTEXT("SpriteCategory", "CacheManager", "Chaos Cache Manager")) { } }
109     Объявляет — static FConstructorStatics ConstructorStatics;
111     Записывает в EditorIconComponent значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UBillboardComponent>(this, TEXT("Editor Icon"))
113     Если (EditorIconComponent)
115       Записывает в EditorIconComponent->Sprite значение ConstructorStatics.SpriteTextureObject.Get()
116       Записывает в EditorIconComponent->SpriteInfo.Category значение ConstructorStatics.ID_CacheManager
117       Записывает в EditorIconComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_CacheManager
118       Записывает в EditorIconComponent->Mobility значение EComponentMobility::Static
119       Вызывает EditorIconComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-217923"></a>

## AChaosCacheManager::AChaosCacheManager::FConstructorStatics::FConstructorStatics

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 102 · function

```
AChaosCacheManager::AChaosCacheManager::FConstructorStatics::FConstructorStatics()
```

AST · строки 102–107

```
103 Инициализирует — : SpriteTextureObject(TEXT("/Engine/EditorResources/S_Actor")) , ID_CacheManager(TEXT("Cache Manager")) , NAME_CacheManager(NSLOCTEXT("SpriteCategory", "CacheManager", "Chaos Cache Manager"))
106 Пустое тело функции.
```

<a id="sym-217924"></a>

## AChaosCacheManager::TickActor

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 126 · function

```
void AChaosCacheManager::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 126–134

```
128 Вызывает Super::TickActor(DeltaTime, TickType, ThisTickFunction)
130 Если (CacheCollection)
132   Вызывает CacheCollection->FlushAllCacheWrites()
```

<a id="sym-217925"></a>

## AChaosCacheManager::ContainsProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 138 · function

```
bool AChaosCacheManager::ContainsProperty(const UStruct * Struct,const void * InProperty) const
```

AST · строки 138–151

```
142 Цикл — for (FPropertyValueIterator PropIt(FProperty::StaticClass(), Struct, this); PropIt; ++PropIt)
144   Объявляет — const void* CurrProperty = PropIt.Key();
145   Если (InProperty == CurrProperty)
147     Возвращает true
150 Возвращает false
```

<a id="sym-217926"></a>

## AChaosCacheManager::CanEditChange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 153 · function

```
bool AChaosCacheManager::CanEditChange(const FProperty * InProperty) const
```

AST · строки 153–202

```
155 Объявляет — const bool bRetVal = Super::CanEditChange(InProperty);
156 Если (!bRetVal)
158   Возвращает false
161 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(FObservedComponent, USDCacheDirectory))
170   Объявляет — FName TetCompName(TEXT("DeformableTetrahedralComponent"));
171   Перебор — for (const FObservedComponent& Observed : ObservedComponents)
173     Объявляет — TUniquePtr<FStructOnScope> StructOnScope( new FStructOnScope(FObservedComponent::StaticStruct(), (uint8*)&Observed));
175     Если (StructOnScope)
177       Если (const UStruct* Struct = StructOnScope->GetStruct())
179         Если (ContainsProperty(Struct, InProperty))
181           Если (UPrimitiveComponent* Comp = Observed.GetComponent(const_cast<AChaosCacheManager*>(this)))
183             Объявляет — UClass* Class = Comp->GetClass();
184             Тело цикла — do
185               Объявляет — FName ClassFName = Class->GetFName();
186               Если (Class->GetFName() == TetCompName)
188                 Возвращает true
190               Записывает в Class значение Class->GetSuperClass()
184             Условие продолжения — (Class)
198   Возвращает false
201 Возвращает bRetVal
```

<a id="sym-217927"></a>

## AChaosCacheManager::PreEditChange

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 207 · function

```
void AChaosCacheManager::PreEditChange(class FProperty * PropertyAboutToChange)
```

AST · строки 207–222

```
209 Вызывает Super::PreEditChange(PropertyAboutToChange)
211 Если (PropertyAboutToChange)
213   Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, ObservedComponents))
215     Вызывает EnsureObservedComponentsNotifierRegistration()
217   Иначе
217     Если (PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, StartTime))
219       Записывает в PreviousStartTime значение StartTime
```

<a id="sym-217928"></a>

## AChaosCacheManager::PostEditChangeProperty

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 224 · function

```
void AChaosCacheManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 224–251

```
226 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
228 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
230 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, CacheMode))
232   Вызывает SetCacheMode(CacheMode)
234 Иначе
234   Если (PropertyName == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, StartTime))
237     Если (!IsRecording())
239       Вызывает OnStartFrameChanged(StartTime)
242   Иначе
242     Если (PropertyName == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, CacheCollection))
244       Вызывает SetCacheCollection(CacheCollection)
246     Иначе
246       Если (PropertyName == GET_MEMBER_NAME_CHECKED(AChaosCacheManager, ObservedComponents))
248         Вызывает EnsureObservedComponentsNotifierRegistration()
```

<a id="sym-217929"></a>

## AChaosCacheManager::Destroyed

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 255 · function

```
void AChaosCacheManager::Destroyed()
```

AST · строки 255–260

```
257 Вызывает Super::Destroyed()
259 Вызывает ClearObservedComponents(/*bDestroyCOmponents*/false)
```

<a id="sym-217930"></a>

## AChaosCacheManager::OnObservedComponentDestroyed

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 262 · function

```
void AChaosCacheManager::OnObservedComponentDestroyed(const FObservedComponent & ObservedComponent)
```

AST · строки 262–273

```
264 Если (UPrimitiveComponent* PrimComp = ObservedComponent.GetComponent(this))
266   Записывает в PrimComp->BodyInstance.bSimulatePhysics значение ObservedComponent.bIsSimulating
267   Если (UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(PrimComp))
270     Вызывает GeomComponent->SetNotifyBreaks(ObservedComponent.bHasNotifyBreaks)
```

<a id="sym-217931"></a>

## AChaosCacheManager::RegisterObservedComponentsNotifiers

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 275 · function

```
void AChaosCacheManager::RegisterObservedComponentsNotifiers()
```

AST · строки 275–282

```
277 Перебор — for (FObservedComponent& ObservedComponent : ObservedComponents)
279   Вызывает ObservedComponent.OnDestroying.BindUObject(this, &AChaosCacheManager::OnObservedComponentDestroyed)
```

<a id="sym-217932"></a>

## AChaosCacheManager::UnregisterObservedComponentsNotifiers

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 284 · function

```
void AChaosCacheManager::UnregisterObservedComponentsNotifiers()
```

AST · строки 284–290

```
286 Перебор — for (FObservedComponent& ObservedComponent : ObservedComponents)
288   Вызывает ObservedComponent.OnDestroying.Unbind()
```

<a id="sym-217933"></a>

## AChaosCacheManager::EnsureObservedComponentsNotifierRegistration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 292 · function

```
void AChaosCacheManager::EnsureObservedComponentsNotifierRegistration()
```

AST · строки 292–296

```
294 Вызывает UnregisterObservedComponentsNotifiers()
295 Вызывает RegisterObservedComponentsNotifiers()
```

<a id="sym-217934"></a>

## AChaosCacheManager::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 298 · function

```
void AChaosCacheManager::Serialize(FArchive & Ar)
```

AST · строки 298–313

```
300 Вызывает Super::Serialize(Ar)
302 Перебор — for(FObservedComponent& ObservedComponent : ObservedComponents)
304   Вызывает ObservedComponent.PostSerialize(Ar)
305   Если (Ar.IsLoading() && ObservedComponent.SoftComponentRef.OtherActor == this)
310     Записывает в ObservedComponent.SoftComponentRef.OtherActor значение nullptr
```

<a id="sym-217935"></a>

## AChaosCacheManager::SetCacheMode

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 315 · function

```
void AChaosCacheManager::SetCacheMode(ECacheMode NewCacheMode)
```

AST · строки 315–329

```
317 Записывает в CacheMode значение NewCacheMode
318 Если (IsRecording() && !CanRecord())
321   Записывает в CacheMode значение ECacheMode::None
324 Ветка препроцессора — #if WITH_EDITOR
325   Вызывает SetObservedComponentProperties(CacheMode)
328 Вызывает SetStartTime(IsRecording() ? 0 : StartTime)
```

<a id="sym-217936"></a>

## AChaosCacheManager::IsRecording

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 331 · function

```
bool AChaosCacheManager::IsRecording() const
```

AST · строки 331–334

```
333 Возвращает (CacheMode == ECacheMode::Record)
```

<a id="sym-217937"></a>

## AChaosCacheManager::SetStartTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 336 · function

```
void AChaosCacheManager::SetStartTime(float InStartTime)
```

AST · строки 336–344

```
338 Записывает в PreviousStartTime значение StartTime
339 Записывает в StartTime значение InStartTime
340 Если (!IsRecording())
342   Вызывает OnStartFrameChanged(InStartTime)
```

<a id="sym-217938"></a>

## AChaosCacheManager::SetCurrentTime

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 346 · function

```
void AChaosCacheManager::SetCurrentTime(float CurrentTime)
```

Передаёт управление SetStartTime с аргументами CurrentTime. Сам вызов записан как отдельная инструкция.

AST · строки 346–351

```
350 Вызывает SetStartTime(CurrentTime)
```

<a id="sym-217939"></a>

## AChaosCacheManager::ResetAllComponentTransforms

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 353 · function

```
void AChaosCacheManager::ResetAllComponentTransforms()
```

AST · строки 353–370

```
355 Если (!CacheCollection)
357   Завершает вызов без значения
360 Перебор — for(FObservedComponent& Observed : ObservedComponents)
362   Если (UPrimitiveComponent* Comp = Observed.GetComponent(this))
364     Если (UChaosCache* Cache = CacheCollection->FindCache(Observed.CacheName))
366       Вызывает Comp->SetWorldTransform(Cache->Spawnable.InitialTransform)
```

<a id="sym-217940"></a>

## AChaosCacheManager::ResetSingleTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 372 · function

```
void AChaosCacheManager::ResetSingleTransform(int32 InIndex)
```

AST · строки 372–393

```
374 Если (!CacheCollection)
376   Завершает вызов без значения
379 Если (!ObservedComponents.IsValidIndex(InIndex))
381   Завершает вызов без значения
384 Объявляет — FObservedComponent& Observed = ObservedComponents[InIndex];
386 Если (UPrimitiveComponent* Comp = Observed.GetComponent(this))
388   Если (UChaosCache* Cache = CacheCollection->FindCache(Observed.CacheName))
390     Вызывает Comp->SetWorldTransform(Cache->Spawnable.InitialTransform)
```

<a id="sym-217941"></a>

## AChaosCacheManager::SelectComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 396 · function

```
void AChaosCacheManager::SelectComponent(int32 InIndex)
```

AST · строки 396–411

```
398 Если (!ObservedComponents.IsValidIndex(InIndex))
400   Завершает вызов без значения
403 Объявляет — FObservedComponent& Observed = ObservedComponents[InIndex];
405 Если (UPrimitiveComponent* Comp = Observed.GetComponent(this))
407   Вызывает GEditor->SelectNone(true, true)
408   Вызывает GEditor->SelectActor(Comp->GetOwner(), true, true)
409   Вызывает GEditor->SelectComponent(Comp, true, true)
```

<a id="sym-217942"></a>

## AChaosCacheManager::Stop

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 415 · function

```
void AChaosCacheManager::Stop()
```

Передаёт управление EndEvaluate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 415–418

```
417 Вызывает EndEvaluate()
```

<a id="sym-217943"></a>

## AChaosCacheManager::Start

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 420 · function

```
void AChaosCacheManager::Start(float InStartTime)
```

AST · строки 420–436

```
422 Вызывает Stop()
424 Если (IsRecording() && bCreateNewCacheCollectionAssetOnRecord)
426   Вызывает CreateAndSetNewCacheAsset()
429 Если (!IsRecording())
431   Записывает в StartTime значение InStartTime
432   Записывает в PreviousStartTime значение InStartTime
433   Вызывает OnStartFrameChanged(InStartTime)
435 Вызывает BeginEvaluate()
```

<a id="sym-217944"></a>

## AChaosCacheManager::BeginPlay

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 438 · function

```
void AChaosCacheManager::BeginPlay()
```

AST · строки 438–449

```
440 Объявляет — using namespace Chaos;
442 Вызывает Super::BeginPlay()
444 Записывает в StartTimeAtBeginPlay значение StartTime
445 Если (bStartOnBeginPlay)
447   Вызывает Start(StartTime)
```

<a id="sym-217945"></a>

## AChaosCacheManager::BeginEvaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 451 · function

```
void AChaosCacheManager::BeginEvaluate()
```

AST · строки 451–662

```
453 Вызывает EndEvaluate()
455 Объявляет — using namespace Chaos;
456 Записывает в bIsSimulating значение !(CacheMode == ECacheMode::None)
458 Если (!CacheCollection)
460   Вызывает UE_LOGF(LogChaosCache, Warning, "%ls has no valid cache asset. Components will revert to dynamic simulation.", *GetName())
463   Вызывает SetActorTickEnabled(false)
464   Завершает вызов без значения
466 Иначе
468   Вызывает SetActorTickEnabled(true)
472 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
473 Объявляет — TArray<FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<FComponentCacheAdapter>(FComponentCacheAdapter::FeatureName);
475 Перебор — for (FComponentCacheAdapter* Adapter : Adapters)
477   Вызывает Adapter->Initialize()
479 Вызывает check(ActiveAdapters.IsEmpty())
481 Объявляет — int32 NumFailedPlaybackEntries = 0;
482 Объявляет — const int32 NumComponents = ObservedComponents.Num();
483 Цикл — for(int32 Index = 0; Index < NumComponents; ++Index)
485   Объявляет — FObservedComponent& Observed = ObservedComponents[Index];
487   Объявляет — auto ByPriority = [](const FComponentCacheAdapter* A, const FComponentCacheAdapter* B) { return A->GetPriority() < B->GetPriority(); };
490   Объявляет — UPrimitiveComponent* Comp = Observed.GetComponent(this);
492   Если (!Comp)
494     Вызывает UE_LOGF(LogChaosCache, Warning, "%ls has invalid observed component reference.", *GetName())
495     Вызывает ActiveAdapters.Add(nullptr)
496     Переходит к следующей итерации — continue;
499   Объявляет — UClass* ActualClass = Comp->GetClass();
501   Объявляет — TArray<FComponentCacheAdapter*> DirectAdapters = Adapters.FilterByPredicate([ActualClass](const FComponentCacheAdapter* InTest) { return InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Direct; });
505   Объявляет — TArray<FComponentCacheAdapter*> DerivedAdapters = Adapters.FilterByPredicate([ActualClass](const FComponentCacheAdapter* InTest) { return InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Derived; });
509   Вызывает Algo::Sort(DirectAdapters, ByPriority)
510   Вызывает Algo::Sort(DerivedAdapters, ByPriority)
512   Если (DirectAdapters.Num() == 0 && DerivedAdapters.Num() == 0)
514     Вызывает UE_LOGF(LogChaosCache, Warning, "%ls observing component with no appropriate adapter.", *GetName())
517     Вызывает ActiveAdapters.Add(nullptr)
519   Иначе
521     Если (DirectAdapters.Num() > 0)
523       Вызывает ActiveAdapters.Add(DirectAdapters[0])
525     Иначе
527       Вызывает ActiveAdapters.Add(DerivedAdapters[0])
532   Вызывает Observed.ResetRuntimeData(StartMode)
535   Если (!Observed.IsEnabled(CacheMode))
537     Переходит к следующей итерации — continue;
540   Объявляет — bool bRequiresRecord = false;
541   Объявляет — FComponentCacheAdapter* CurrAdapter = ActiveAdapters[Index];
542   Вызывает check(CurrAdapter)
543   Если (CurrAdapter->SupportsRestartSimulation())
545     Вызывает CurrAdapter->SetRestartSimulation(bRestartSimulation)
546     Вызывает CurrAdapter->SetRestartTimeRange(RestartTimeStart, RestartTimeEnd)
550   Если (CacheMode != ECacheMode::None)
552     Если (Chaos::FPhysicsSolverEvents* Solver = CurrAdapter->BuildEventsSolver(Comp))
554       Объявляет — FPerSolverData* SolverData = PerSolverData.Find(Solver);
556       Если (!SolverData)
558         Записывает в SolverData значение &PerSolverData.Add(Solver)
559         Записывает в SolverData->PreSolveHandle значение Solver->AddPreAdvanceCallback(FSolverPreAdvance::FDelegate::CreateUObject(this, &AChaosCacheManager::HandlePreSolve, Solver))
560         Записывает в SolverData->PreBufferHandle значение Solver->AddPreBufferCallback(FSolverPreAdvance::FDelegate::CreateUObject(this, &AChaosCacheManager::HandlePreBuffer, Solver))
561         Записывает в SolverData->PostSolveHandle значение Solver->AddPostAdvanceCallback(FSolverPostAdvance::FDelegate::CreateUObject(this, &AChaosCacheManager::HandlePostSolve, Solver))
562         Записывает в SolverData->TeardownHandle значение Solver->AddTeardownCallback(FSolverTeardown::FDelegate::CreateUObject(this, &AChaosCacheManager::HandleTeardown, Solver))
565       Если (CacheMode == ECacheMode::Play || !CanRecord())
567         Если (UChaosCache* PlayCache = CacheCollection->FindCache(Observed.CacheName))
569           Объявляет — FCacheUserToken Token = PlayCache->BeginPlayback();
570           Если (Token.IsOpen() && CurrAdapter->ValidForPlayback(Comp, PlayCache))
572             Если (CacheMode == ECacheMode::Play)
574               Вызывает SolverData->PlaybackIndices.Add(Index)
575               Вызывает SolverData->PlaybackTickRecords.AddDefaulted()
576               Вызывает SolverData->PlaybackTickRecords.Last().SetSpaceTransform(GetTransform())
577               Записывает в Observed.Cache значение PlayCache
578               Вызывает Observed.TickRecord.SetSpaceTransform(GetTransform())
579               Вызывает Observed.TickRecord.SetLastTime(StartTime)
580               Вызывает OpenPlaybackCaches.Add(TTuple<FCacheUserToken, UChaosCache*>(MoveTemp(Token), Observed.Cache))
581               Вызывает CurrAdapter->InitializeForPlayback(Comp, Observed, StartTime)
584           Иначе
586             Если (Token.IsOpen())
588               Вызывает UE_LOGF(LogChaosCache, Warning, "Failed playback for component %ls, Selected cache adapter unable to handle the cache (the cache is incompatible)", *Comp->GetPathName())
594               Вызывает PlayCache->EndPlayback(Token)
596             Иначе
598               Вызывает UE_LOGF(LogChaosCache, Warning, "Failed playback for component %ls using cache %ls, cache already open for record", *Comp->GetName(), *PlayCache->GetPathName())
605             Операция — ++NumFailedPlaybackEntries
608         Иначе
610           Вызывает UE_LOGF(LogChaosCache, Log, "Skipping playback for component %ls, no available cache.", *Comp->GetName())
613       Иначе
615         Объявляет — FName CacheName = (Observed.CacheName == NAME_None) ? MakeUniqueObjectName(CacheCollection, UChaosCache::StaticClass(), "Cache") : Observed.CacheName;
617         Объявляет — UChaosCache* RecordCache = CacheCollection->FindOrAddCache(CacheName);
618         Объявляет — FCacheUserToken Token = RecordCache->BeginRecord(Comp, CurrAdapter->GetGuid(), GetTransform());
620         Если (Token.IsOpen())
622           Вызывает SolverData->RecordIndices.Add(Index)
624           Записывает в Observed.Cache значение CacheCollection->FindOrAddCache(CacheName)
627           Вызывает Observed.TickRecord.SetSpaceTransform(GetTransform())
628           Вызывает OpenRecordCaches.Add(TTuple<FCacheUserToken, UChaosCache*>(MoveTemp(Token), Observed.Cache))
629           Вызывает CurrAdapter->InitializeForRecord(Comp, Observed)
632           Записывает в bRequiresRecord значение true
640   Вызывает SetActorTickEnabled(bRequiresRecord)
643 Если (NumFailedPlaybackEntries > 0)
645   Вызывает UE_LOGF(LogChaosCache, Warning, "Failed playback for %d components", NumFailedPlaybackEntries)
647   Ветка препроцессора — #if WITH_EDITOR
648     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("FailedPlaybackToast", "Failed Chaos cache playback for {0} components."), FText::AsNumber(NumFailedPlaybackEntries)));
649     Записывает в Info.ExpireDuration значение 5.0f
650     Записывает в Info.bFireAndForget значение true
651     Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
652     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
655 Иначе
657   Если (!IsRecording())
659     Вызывает OnStartFrameChanged(StartTime)
```

<a id="sym-217946"></a>

## AChaosCacheManager::BeginEvaluate::__anon26de74470102

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 487 · function

```
AChaosCacheManager::BeginEvaluate::__anon26de74470102(const FComponentCacheAdapter* A, const FComponentCacheAdapter* B)
```

Лямбда AST · строки 487–489

```
487 Захват лямбды — []
488 Возвращает A->GetPriority() < B->GetPriority()
```

<a id="sym-217947"></a>

## AChaosCacheManager::BeginEvaluate::__anon26de74470202

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 501 · function

```
AChaosCacheManager::BeginEvaluate::__anon26de74470202(const FComponentCacheAdapter* InTest)
```

Лямбда AST · строки 501–503

```
501 Захват лямбды — [ActualClass]
502 Возвращает InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Direct
```

<a id="sym-217948"></a>

## AChaosCacheManager::BeginEvaluate::__anon26de74470302

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 505 · function

```
AChaosCacheManager::BeginEvaluate::__anon26de74470302(const FComponentCacheAdapter* InTest)
```

Лямбда AST · строки 505–507

```
505 Захват лямбды — [ActualClass]
506 Возвращает InTest && InTest->SupportsComponentClass(ActualClass) == Chaos::FComponentCacheAdapter::SupportType::Derived
```

<a id="sym-217949"></a>

## AChaosCacheManager::EndPlay

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 664 · function

```
void AChaosCacheManager::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 664–689

```
666 Вызывает Super::EndPlay(EndPlayReason)
668 Вызывает EndEvaluate()
670 Если (StartTimeAtBeginPlay != StartTime)
672   Вызывает SetStartTime(StartTimeAtBeginPlay)
675 Ветка препроцессора — #if WITH_EDITOR
678   Если (AActor* EditorWorldActor = EditorUtilities::GetEditorWorldCounterpartActor(this))
680     Если (AChaosCacheManager* EditCachemanagerActor = Cast<AChaosCacheManager>(EditorWorldActor))
682       Если (EditCachemanagerActor->CacheCollection != CacheCollection)
684         Вызывает EditCachemanagerActor->SetCacheCollection(CacheCollection)
```

<a id="sym-217950"></a>

## AChaosCacheManager::EndEvaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 691 · function

```
void AChaosCacheManager::EndEvaluate()
```

AST · строки 691–752

```
693 Записывает в bIsSimulating значение false
695 Объявляет — FChaosSolversModule* Module = FChaosSolversModule::GetModule();
696 Вызывает check(Module)
698 Вызывает WaitForObservedComponentSolverTasks()
700 Вызывает check(ActiveAdapters.IsEmpty() || ObservedComponents.Num() == ActiveAdapters.Num())
703 Цикл — for (int32 CompIndex = 0; CompIndex < ActiveAdapters.Num(); ++CompIndex)
705   Если (Chaos::FComponentCacheAdapter* Adapter = ActiveAdapters[CompIndex])
707     Объявляет — FObservedComponent& Observed = ObservedComponents[CompIndex];
708     Вызывает Adapter->FinalizeComponent(Observed.GetComponent(this), Observed.GetChaosCache())
713 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
714 Объявляет — TArray<Chaos::FComponentCacheAdapter*> Adapters = ModularFeatures.GetModularFeatureImplementations<Chaos::FComponentCacheAdapter>(Chaos::FComponentCacheAdapter::FeatureName);
715 Перебор — for (Chaos::FComponentCacheAdapter* Adapter : Adapters)
717   Вызывает Adapter->Finalize()
720 Перебор — for(TPair<Chaos::FPhysicsSolverEvents*, FPerSolverData> PerSolver : PerSolverData)
722   Объявляет — Chaos::FPhysicsSolverEvents* CurrSolver = PerSolver.Key;
723   Объявляет — FPerSolverData& CurrData = PerSolver.Value;
724   Если (ensure(CurrSolver))
726     Вызывает ensure(CurrSolver->RemovePostAdvanceCallback(CurrData.PostSolveHandle))
727     Вызывает ensure(CurrSolver->RemovePreBufferCallback(CurrData.PreBufferHandle))
728     Вызывает ensure(CurrSolver->RemovePreAdvanceCallback(CurrData.PreSolveHandle))
729     Вызывает ensure(CurrSolver->RemoveTeardownCallback(CurrData.TeardownHandle))
731     Вызывает CurrData.PostSolveHandle.Reset()
732     Вызывает CurrData.PreSolveHandle.Reset()
733     Вызывает CurrData.PreBufferHandle.Reset()
734     Вызывает CurrData.TeardownHandle.Reset()
737 Вызывает PerSolverData.Reset()
738 Вызывает ActiveAdapters.Reset()
741 Перебор — for(TTuple<FCacheUserToken, UChaosCache*>& OpenCache : OpenRecordCaches)
743   Вызывает OpenCache.Get<1>()->EndRecord(OpenCache.Get<0>())
745 Вызывает OpenRecordCaches.Reset()
747 Перебор — for(TTuple<FCacheUserToken, UChaosCache*>& OpenCache : OpenPlaybackCaches)
749   Вызывает OpenCache.Get<1>()->EndPlayback(OpenCache.Get<0>())
751 Вызывает OpenPlaybackCaches.Reset()
```

<a id="sym-217951"></a>

## AChaosCacheManager::HandlePreSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 754 · function

```
void AChaosCacheManager::HandlePreSolve(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

AST · строки 754–776

```
756 Если (!CacheCollection)
758   Завершает вызов без значения
761 Объявляет — FPerSolverData* Data = PerSolverData.Find(InSolver);
763 Если (!Data)
765   Вызывает ensureMsgf(false, TEXT("AChaosCacheManager::HandlePreSolve couldn't find a solver entry - a solver binding has leaked."))
766   Завершает вызов без значения
769 Вызывает TickObservedComponents(Data->PlaybackIndices, InDt, [this, Data](UChaosCache* InCache, FObservedComponent& Observed, Chaos::FComponentCacheAdapter* InAdapter) { UPrimitiveComponent* Comp = Observed.GetComponent(this); if(ensure(Comp)) { InAdapter->Playback_PreSolve(Comp, InCache, Observed.TimeSinceTrigger, Observed.TickRecord, Data->PendingKinematicUpdates); } })
```

<a id="sym-217952"></a>

## AChaosCacheManager::HandlePreSolve::__anon26de74470402

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 769 · function

```
AChaosCacheManager::HandlePreSolve::__anon26de74470402(UChaosCache* InCache, FObservedComponent& Observed, Chaos::FComponentCacheAdapter* InAdapter)
```

Лямбда AST · строки 769–775

```
769 Захват лямбды — [this, Data]
770 Объявляет — UPrimitiveComponent* Comp = Observed.GetComponent(this);
771 Если (ensure(Comp))
773   Вызывает InAdapter->Playback_PreSolve(Comp, InCache, Observed.TimeSinceTrigger, Observed.TickRecord, Data->PendingKinematicUpdates)
```

<a id="sym-217953"></a>

## AChaosCacheManager::HandlePreBuffer

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 778 · function

```
void AChaosCacheManager::HandlePreBuffer(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

AST · строки 778–802

```
780 Если (!CacheCollection)
782   Завершает вызов без значения
785 Объявляет — FPerSolverData* Data = PerSolverData.Find(InSolver);
787 Если (!Data)
789   Вызывает ensureMsgf(false, TEXT("AChaosCacheManager::HandlePreBuffer couldn't find a solver entry - a solver binding has leaked."))
790   Завершает вызов без значения
792 Если (Data->PendingKinematicUpdates.Num() > 0)
795   Объявляет — Chaos::FPhysicsSolver* PhysicsSolver = StaticCast<Chaos::FPhysicsSolver*>(InSolver);
796   Перебор — for(Chaos::TPBDRigidParticleHandle<Chaos::FReal, 3>* PendingKinematic : Data->PendingKinematicUpdates)
798     Вызывает PhysicsSolver->GetParticles().MarkTransientDirtyParticle(PendingKinematic)
800   Вызывает Data->PendingKinematicUpdates.Reset()
```

<a id="sym-217954"></a>

## AChaosCacheManager::HandlePostSolve

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 804 · function

```
void AChaosCacheManager::HandlePostSolve(Chaos::FReal InDt,Chaos::FPhysicsSolverEvents * InSolver)
```

AST · строки 804–840

```
806 Если (!CacheCollection)
808   Завершает вызов без значения
811 Объявляет — FPerSolverData* Data = PerSolverData.Find(InSolver);
813 Если (!Data)
815   Вызывает ensureMsgf(false, TEXT("AChaosCacheManager::HandlePostSolve couldn't find a solver entry - a solver binding has leaked."))
816   Завершает вызов без значения
819 Вызывает TickObservedComponents(Data->RecordIndices, InDt, [this](UChaosCache* InCache, FObservedComponent& Observed, Chaos::FComponentCacheAdapter* InAdapter) { UPrimitiveComponent* Comp = Observed.GetComponent(this); if (ensure(Comp && InCache)) { // If we haven't advanced since the last record, don't push another frame if (Observed.TimeSinceTrigger > InCache->GetDuration()) { FPendingFrameWrite NewFrame; float ActualTime = Observed.TimeSinceTrigger; if (bRestartSimulation) { ActualTime += RestartTimeStart; } NewFrame.Time = ActualTime; InAdapter->Record_PostSolve(Comp, Observed.TickRecord.GetSpaceTransform(), NewFrame, ActualTime); InCache->AddFrame_Concurrent(MoveTemp(NewFrame)); } } })
```

<a id="sym-217955"></a>

## AChaosCacheManager::HandlePostSolve::__anon26de74470502

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 819 · function

```
AChaosCacheManager::HandlePostSolve::__anon26de74470502(UChaosCache* InCache, FObservedComponent& Observed, Chaos::FComponentCacheAdapter* InAdapter)
```

Лямбда AST · строки 819–839

```
819 Захват лямбды — [this]
820 Объявляет — UPrimitiveComponent* Comp = Observed.GetComponent(this);
821 Если (ensure(Comp && InCache))
825   Если (Observed.TimeSinceTrigger > InCache->GetDuration())
827     Объявляет — FPendingFrameWrite NewFrame;
828     Объявляет — float ActualTime = Observed.TimeSinceTrigger;
829     Если (bRestartSimulation)
831       Обновляет ActualTime операцией += с RestartTimeStart
833     Записывает в NewFrame.Time значение ActualTime
834     Вызывает InAdapter->Record_PostSolve(Comp, Observed.TickRecord.GetSpaceTransform(), NewFrame, ActualTime)
836     Вызывает InCache->AddFrame_Concurrent(MoveTemp(NewFrame))
```

<a id="sym-217956"></a>

## AChaosCacheManager::HandleTeardown

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 842 · function

```
void AChaosCacheManager::HandleTeardown(Chaos::FPhysicsSolverEvents * InSolver)
```

Передаёт управление PerSolverData.Remove с аргументами InSolver. Сам вызов записан как отдельная инструкция.

AST · строки 842–846

```
845 Вызывает PerSolverData.Remove(InSolver)
```

<a id="sym-217957"></a>

## AChaosCacheManager::OnStartFrameChanged

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 848 · function

```
void AChaosCacheManager::OnStartFrameChanged(Chaos::FReal InTime)
```

AST · строки 848–905

```
850 Если (bIsSimulating)
852   Завершает вызов без значения
855 Если (!CacheCollection)
857   Завершает вызов без значения
859 Цикл — for (int32 ObservedIdx = 0; ObservedIdx < ObservedComponents.Num(); ++ObservedIdx)
861   Объявляет — FObservedComponent& Observed = ObservedComponents[ObservedIdx];
862   Если (UPrimitiveComponent* Comp = Observed.GetComponent(this))
864     Если (!Observed.BestFitAdapter)
867       Записывает в Observed.BestFitAdapter значение Chaos::FAdapterUtil::GetBestAdapterForClass(Comp->GetClass(), false)
870     Если (!Observed.Cache)
872       Записывает в Observed.Cache значение CacheCollection->FindCache(Observed.CacheName)
875     Если (!Observed.Cache || !Observed.BestFitAdapter || !Observed.IsEnabled(CacheMode))
877       Переходит к следующей итерации — continue;
880     Объявляет — FCacheUserToken Token = Observed.Cache->BeginPlayback();
881     Если (Token.IsOpen() || Observed.BestFitAdapter->SupportsPlayWhileRecording())
883       Если (Observed.BestFitAdapter->ValidForPlayback(Comp, Observed.Cache))
887         Вызывает Observed.BestFitAdapter->InitializeForLoad(Comp, Observed)
888         Вызывает Observed.BestFitAdapter->SetRestState(Comp, Observed.Cache, GetTransform(), InTime)
890         Если (bReplayEventsInStaticPoseMode && CacheMode == ECacheMode::None)
892           Объявляет — FPlaybackTickRecord TickRecord;
893           Вызывает TickRecord.SetLastTime(InTime)
894           Вызывает TickRecord.SetDt(FMath::Max(0, InTime - PreviousStartTime))
895           Вызывает Observed.BestFitAdapter->EmitEvents(Comp, Observed.Cache, TickRecord)
898       Если (Token.IsOpen())
900         Вызывает Observed.Cache->EndPlayback(Token)
```

<a id="sym-217958"></a>

## AChaosCacheManager::ReadRestartData

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 907 · function

```
void AChaosCacheManager::ReadRestartData()
```

AST · строки 907–949

```
909 Если (!CacheCollection)
911   Завершает вызов без значения
913 Цикл — for (int32 ObservedIdx = 0; ObservedIdx < ObservedComponents.Num(); ++ObservedIdx)
915   Объявляет — FObservedComponent& Observed = ObservedComponents[ObservedIdx];
916   Если (UPrimitiveComponent* Comp = Observed.GetComponent(this))
918     Если (!Observed.BestFitAdapter)
921       Записывает в Observed.BestFitAdapter значение Chaos::FAdapterUtil::GetBestAdapterForClass(Comp->GetClass(), false)
924     Если (!Observed.Cache)
926       Записывает в Observed.Cache значение CacheCollection->FindCache(Observed.CacheName)
929     Если (!Observed.Cache || !Observed.BestFitAdapter)
931       Переходит к следующей итерации — continue;
934     Объявляет — FCacheUserToken Token = Observed.Cache->BeginPlayback();
935     Если (Token.IsOpen() || Observed.BestFitAdapter->SupportsPlayWhileRecording())
937       Если (Observed.BestFitAdapter->ValidForPlayback(Comp, Observed.Cache))
939         Вызывает Observed.BestFitAdapter->InitializeForLoad(Comp, Observed)
940         Вызывает Observed.BestFitAdapter->SetRestState(Comp, Observed.Cache, GetTransform(), RestartTimeStart)
942       Если (Token.IsOpen())
944         Вызывает Observed.Cache->EndPlayback(Token)
```

<a id="sym-217959"></a>

## AChaosCacheManager::SetCacheCollection

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 951 · function

```
void AChaosCacheManager::SetCacheCollection(UChaosCacheCollection * InCacheCollection)
```

AST · строки 951–976

```
954 Перебор — for (FObservedComponent& Observed : ObservedComponents)
956   Если (Observed.bTriggered)
958     Вызывает UE_LOGF(LogChaosCache, Warning, "Trying to change the cache collection while some observed component are already been triggered ( %ls )", *GetName())
959     Завершает вызов без значения
963 Записывает в CacheCollection значение InCacheCollection
966 Перебор — for (FObservedComponent& Observed : ObservedComponents)
968   Если (Observed.Cache && Observed.Cache->GetOuter() != CacheCollection)
970     Записывает в Observed.Cache значение nullptr
975 Вызывает SetStartTime(0)
```

<a id="sym-217960"></a>

## AChaosCacheManager::CreateAndSetNewCacheAsset

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 978 · function

```
void AChaosCacheManager::CreateAndSetNewCacheAsset()
```

AST · строки 978–1006

```
980 Ветка препроцессора — #if WITH_EDITOR
981   Если (CacheCollection)
983     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
985     Объявляет — FString NewPackageName;
986     Объявляет — FString NewAssetName;
988     Объявляет — static const FString EmptyDefaultSuffix;
989     Вызывает AssetToolsModule.Get().CreateUniqueAssetName(CacheCollection->GetOutermost()->GetName(), EmptyDefaultSuffix, /*out*/ NewPackageName, /*out*/ NewAssetName)
990     Объявляет — const FString NewPackagePath = FPackageName::GetLongPackagePath(NewPackageName);
992     Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
994     Объявляет — EObjectFlags Flags = EObjectFlags::RF_Public | EObjectFlags::RF_Standalone;
995     Объявляет — UChaosCacheCollection* NewCacheCollection = NewObject<UChaosCacheCollection>(NewPackage, *NewAssetName, Flags);
997     Вызывает NewCacheCollection->MarkPackageDirty()
998     Вызывает FAssetRegistryModule::AssetCreated(NewCacheCollection)
1001     Записывает в CacheCollection значение NewCacheCollection
1003   Ветка препроцессора — #else
1004     Вызывает UE_LOGF(LogChaosCache, Error, "Cache Manager [%ls] - Creating new asset upon recording is not supported in non-editor builds", *GetName())
```

<a id="sym-217961"></a>

## AChaosCacheManager::TriggerComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1008 · function

```
void AChaosCacheManager::TriggerComponent(UPrimitiveComponent * InComponent)
```

AST · строки 1008–1019

```
1011 Объявляет — FObservedComponent* Found = Algo::FindByPredicate(ObservedComponents, [this, InComponent](const FObservedComponent& Test) { return Test.GetComponent(this) == InComponent && Test.IsEnabled(CacheMode); });
1015 Если (Found && StartMode == EStartMode::Triggered)
1017   Записывает в Found->bTriggered значение true
```

<a id="sym-217962"></a>

## AChaosCacheManager::TriggerComponent::__anon26de74470602

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1011 · function

```
AChaosCacheManager::TriggerComponent::__anon26de74470602(const FObservedComponent& Test)
```

Лямбда AST · строки 1011–1013

```
1011 Захват лямбды — [this, InComponent]
1012 Возвращает Test.GetComponent(this) == InComponent && Test.IsEnabled(CacheMode)
```

<a id="sym-217963"></a>

## AChaosCacheManager::TriggerComponentByCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1021 · function

```
void AChaosCacheManager::TriggerComponentByCache(FName InCacheName)
```

AST · строки 1021–1031

```
1023 Объявляет — FObservedComponent* Found = Algo::FindByPredicate(ObservedComponents, [this, InCacheName](const FObservedComponent& Test) { return Test.CacheName == InCacheName && Test.GetComponent(this) && Test.IsEnabled(CacheMode); });
1027 Если (Found && StartMode == EStartMode::Triggered)
1029   Записывает в Found->bTriggered значение true
```

<a id="sym-217964"></a>

## AChaosCacheManager::TriggerComponentByCache::__anon26de74470702

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1023 · function

```
AChaosCacheManager::TriggerComponentByCache::__anon26de74470702(const FObservedComponent& Test)
```

Лямбда AST · строки 1023–1025

```
1023 Захват лямбды — [this, InCacheName]
1024 Возвращает Test.CacheName == InCacheName && Test.GetComponent(this) && Test.IsEnabled(CacheMode)
```

<a id="sym-217965"></a>

## AChaosCacheManager::TriggerAll

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1033 · function

```
void AChaosCacheManager::TriggerAll()
```

AST · строки 1033–1042

```
1035 Перебор — for(FObservedComponent& Observed : ObservedComponents)
1037   Если (StartMode == EStartMode::Triggered && Observed.GetComponent(this) && Observed.IsEnabled(CacheMode))
1039     Записывает в Observed.bTriggered значение true
```

<a id="sym-217966"></a>

## AChaosCacheManager::EnablePlaybackByCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1044 · function

```
void AChaosCacheManager::EnablePlaybackByCache(FName InCacheName,bool bEnable)
```

AST · строки 1044–1054

```
1046 Объявляет — FObservedComponent* Found = Algo::FindByPredicate(ObservedComponents, [this, InCacheName](const FObservedComponent& Test) { return Test.CacheName == InCacheName; });
1050 Если (Found)
1052   Записывает в Found->bPlaybackEnabled значение bEnable
```

<a id="sym-217967"></a>

## AChaosCacheManager::EnablePlaybackByCache::__anon26de74470802

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1046 · function

```
AChaosCacheManager::EnablePlaybackByCache::__anon26de74470802(const FObservedComponent& Test)
```

Лямбда AST · строки 1046–1048

```
1046 Захват лямбды — [this, InCacheName]
1047 Возвращает Test.CacheName == InCacheName
```

<a id="sym-217968"></a>

## AChaosCacheManager::EnablePlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1057 · function

```
void AChaosCacheManager::EnablePlayback(int32 Index,bool bEnable)
```

AST · строки 1057–1063

```
1059 Если (ObservedComponents.IsValidIndex(Index))
1061   Записывает в ObservedComponents[Index].bPlaybackEnabled значение bEnable
```

<a id="sym-217969"></a>

## AChaosCacheManager::FindObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1065 · function

```
FObservedComponent * AChaosCacheManager::FindObservedComponent(UPrimitiveComponent * InComponent)
```

AST · строки 1065–1070

```
1067 Возвращает Algo::FindByPredicate(ObservedComponents, [this, ToTest = InComponent](const FObservedComponent& Item) { return Item.GetComponent(this) == ToTest; })
```

<a id="sym-217970"></a>

## AChaosCacheManager::FindObservedComponent::__anon26de74470902

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1067 · function

```
AChaosCacheManager::FindObservedComponent::__anon26de74470902(const FObservedComponent& Item)
```

Лямбда AST · строки 1067–1069

```
1067 Захват лямбды — [this, ToTest = InComponent]
1068 Возвращает Item.GetComponent(this) == ToTest
```

<a id="sym-217971"></a>

## AChaosCacheManager::AddNewObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1072 · function

```
FObservedComponent & AChaosCacheManager::AddNewObservedComponent(UPrimitiveComponent * InComponent)
```

Границы Ctags · строки 1072–1101

```
1076 Вызывает ObservedComponents.AddDefaulted()
1077 Объявляет — FObservedComponent& NewEntry = ObservedComponents.Last();
1079 Объявляет — AActor* const ComponentOwner = InComponent->GetOwner();
1080 Записывает в NewEntry.SoftComponentRef.PathToComponent значение InComponent->GetPathName(ComponentOwner)
1081 Записывает в NewEntry.SoftComponentRef.OtherActor значение ComponentOwner == this ? nullptr : ComponentOwner
1083 Объявляет — FName CacheName = NAME_None;
1084 Ветка препроцессора — #if WITH_EDITOR
1085   Записывает в CacheName значение FName(InComponent->GetOwner()->GetActorLabel())
1088 Записывает в NewEntry.CacheName значение MakeUniqueObjectName(CacheCollection, UChaosCache::StaticClass(), CacheName)
1091 Записывает в NewEntry.bIsSimulating значение InComponent->IsSimulatingPhysics()
1092 Записывает в NewEntry.bHasNotifyBreaks значение false
1093 Если (UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(InComponent))
1095   Записывает в NewEntry.bHasNotifyBreaks значение GeomComponent->bNotifyBreaks
1098 Вызывает EnsureObservedComponentsNotifierRegistration()
1100 Возвращает NewEntry
```

<a id="sym-217972"></a>

## AChaosCacheManager::FindOrAddObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1103 · function

```
void AChaosCacheManager::FindOrAddObservedComponent(UPrimitiveComponent * InComponent,const FName & CacheName,const bool bTransferSimulation)
```

AST · строки 1103–1127

```
1105 Если (InComponent != nullptr)
1108   Если (InComponent->HasAnyFlags(RF_Transient))
1110     Завершает вызов без значения
1112   Объявляет — FObservedComponent* FoundComponent = FindObservedComponent(InComponent);
1113   Если (FObservedComponent* ObservedComponent = FoundComponent ? FoundComponent : &AddNewObservedComponent(InComponent))
1115     Записывает в ObservedComponent->bIsSimulating значение bTransferSimulation ? InComponent->BodyInstance.bSimulatePhysics : false
1116     Если (UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(InComponent))
1118       Записывает в ObservedComponent->bHasNotifyBreaks значение GeomComponent->bNotifyBreaks
1121     Если (CacheName != TEXT(""))
1123       Записывает в ObservedComponent->CacheName значение CacheName
```

<a id="sym-217973"></a>

## AChaosCacheManager::RemoveObservedComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1129 · function

```
void AChaosCacheManager::RemoveObservedComponent(UPrimitiveComponent * PrimitiveComponent)
```

AST · строки 1129–1137

```
1131 Вызывает EnsureObservedComponentsNotifierRegistration()
1133 Вызывает ObservedComponents.RemoveAll([this, ToTest = PrimitiveComponent](const FObservedComponent& Item) { return Item.GetComponent(this) == ToTest; })
```

<a id="sym-217974"></a>

## AChaosCacheManager::RemoveObservedComponent::__anon26de74470a02

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1134 · function

```
AChaosCacheManager::RemoveObservedComponent::__anon26de74470a02(const FObservedComponent& Item)
```

Лямбда AST · строки 1134–1136

```
1133 Захват лямбды — [this, ToTest = PrimitiveComponent]
1135 Возвращает Item.GetComponent(this) == ToTest
```

<a id="sym-217975"></a>

## AChaosCacheManager::ClearObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1139 · function

```
void AChaosCacheManager::ClearObservedComponents(bool bDestroyComponents)
```

AST · строки 1139–1153

```
1141 Если (bDestroyComponents)
1144   Вызывает UnregisterObservedComponentsNotifiers()
1145   Перебор — for (FObservedComponent& ObservedComponent : ObservedComponents)
1147     Объявляет — UPrimitiveComponent* Comp = ObservedComponent.GetComponent(this);
1148     Вызывает Comp->DestroyComponent()
1151 Вызывает EnsureObservedComponentsNotifierRegistration()
1152 Вызывает ObservedComponents.Empty()
```

<a id="sym-217976"></a>

## AChaosCacheManager::TickObservedComponents

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1155 · function

```
void AChaosCacheManager::TickObservedComponents(const TArray<int32> & InIndices,Chaos::FReal InDt,FTickObservedFunction InCallable)
```

AST · строки 1155–1186

```
1157 Перебор — for(int32 Index : InIndices)
1159   Вызывает check(ObservedComponents.IsValidIndex(Index) && ObservedComponents.Num() == ActiveAdapters.Num())
1161   Объявляет — FObservedComponent& Observed = ObservedComponents[Index];
1162   Объявляет — Chaos::FComponentCacheAdapter* Adapter = ActiveAdapters[Index];
1164   Если (!Observed.Cache || !Observed.IsEnabled(CacheMode))
1168     Переходит к следующей итерации — continue;
1171   Обновляет Observed.AbsoluteTime операцией += с InDt
1175   Если (Observed.bTriggered && Adapter)
1177     Если (CacheMode == ECacheMode::Play)
1179       Вызывает Observed.TickRecord.SetDt(InDt)
1182     Обновляет Observed.TimeSinceTrigger операцией += с InDt
1183     Вызывает InCallable(Observed.Cache, Observed, Adapter)
```

<a id="sym-217977"></a>

## AChaosCacheManager::WaitForObservedComponentSolverTasks

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1188 · function

```
void AChaosCacheManager::WaitForObservedComponentSolverTasks()
```

AST · строки 1188–1200

```
1190 Вызывает check(ActiveAdapters.IsEmpty() || ObservedComponents.Num() == ActiveAdapters.Num())
1192 Цикл — for (int32 CompIndex = 0; CompIndex < ActiveAdapters.Num(); ++CompIndex)
1194   Если (const Chaos::FComponentCacheAdapter* Adapter = ActiveAdapters[CompIndex])
1196     Объявляет — FObservedComponent& Observed = ObservedComponents[CompIndex];
1197     Вызывает Adapter->WaitForSolverTasks(Observed.GetComponent(this))
```

<a id="sym-217978"></a>

## AChaosCacheManager::SetObservedComponentProperties

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1203 · function

```
void AChaosCacheManager::SetObservedComponentProperties(const ECacheMode & NewCacheMode)
```

AST · строки 1203–1229

```
1205 Перебор — for (FObservedComponent& ObservedComponent : ObservedComponents)
1207   Если (UPrimitiveComponent* PrimComp = ObservedComponent.GetComponent(this))
1209     Если (NewCacheMode == ECacheMode::Record)
1211       Записывает в PrimComp->BodyInstance.bSimulatePhysics значение ObservedComponent.bIsSimulating
1212       Если (UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(PrimComp))
1215         Вызывает GeomComponent->SetNotifyBreaks(true)
1218     Иначе
1220       Записывает в PrimComp->BodyInstance.bSimulatePhysics значение false
1221       Если (UGeometryCollectionComponent* GeomComponent = Cast<UGeometryCollectionComponent>(PrimComp))
1224         Вызывает GeomComponent->SetNotifyBreaks(ObservedComponent.bHasNotifyBreaks)
```

<a id="sym-217979"></a>

## AChaosCacheManager::SetEditorIconVisibility

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1231 · function

```
void AChaosCacheManager::SetEditorIconVisibility(bool bVisibility)
```

AST · строки 1231–1237

```
1233 Если (EditorIconComponent)
1235   Вызывает EditorIconComponent->SetVisibility(bVisibility)
```

<a id="sym-217980"></a>

## AChaosCachePlayer::AChaosCachePlayer

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/CacheManagerActor.cpp, строка 1241 · function

```
AChaosCachePlayer::AChaosCachePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 1241–1245

```
1242 Инициализирует — : Super(ObjectInitializer)
1244 Записывает в bCanRecord значение false
```

<a id="sym-217981"></a>

## UChaosCache::UChaosCache

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 27 · function

```
UChaosCache::UChaosCache()
```

AST · строки 27–34

```
28 Инициализирует — : CurrentRecordCount(0) , CurrentPlaybackCount(0) , bStripMassToLocal(false)
33 Записывает в Version значение 0
```

<a id="sym-217982"></a>

## UChaosCache::Serialize

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 36 · function

```
void UChaosCache::Serialize(FArchive & Ar)
```

AST · строки 36–52

```
38 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
40 Вызывает Super::Serialize(Ar)
42 Если (Ar.IsLoading())
47   Если ((Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::GeometryCollectionCacheRemovesMassToLocal) && (Version == 0))
49     Записывает в bStripMassToLocal значение true
```

<a id="sym-217983"></a>

## UChaosCache::PostLoad

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 54 · function

```
void UChaosCache::PostLoad()
```

AST · строки 54–122

```
56 Если (bStripMassToLocal)
59   Объявляет — UObject* DuplicatedTemplate = Spawnable.DuplicatedTemplate;
60   Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(DuplicatedTemplate))
63     Если (const UGeometryCollection* RestCollection = GeometryCollectionComponent->GetRestCollection())
65       Объявляет — const TSharedPtr<FGeometryCollection, ESPMode::ThreadSafe> GeometryCollection = RestCollection->GetGeometryCollection();
68       Если (GeometryCollection->HasAttribute(TEXT("MassToLocal"), FTransformCollection::TransformGroup))
70         Объявляет — const TManagedArray<FTransform>& CollectionMassToLocal = GeometryCollection->GetAttribute<FTransform>(TEXT("MassToLocal"), FTransformCollection::TransformGroup);
73         Объявляет — int32 NumTracks = TrackToParticle.Num();
74         Объявляет — int32 NumParticles = CollectionMassToLocal.Num();
75         Цикл — for (int32 TrackIdx = 0; TrackIdx < NumTracks; ++TrackIdx)
77           Объявляет — int32 ParticleIdx = TrackToParticle[TrackIdx];
78           Если (ParticleIdx < NumParticles)
80             Объявляет — const FTransform& MassToLocal = CollectionMassToLocal[ParticleIdx];
81             Объявляет — FTransform MassToLocalInverse = MassToLocal.Inverse();
82             Объявляет — FTransform3f MassToLocalInversef(FQuat4f(MassToLocalInverse.GetRotation()), FVector3f(MassToLocalInverse.GetTranslation()), FVector3f(MassToLocalInverse.GetScale3D()));
84             Объявляет — FParticleTransformTrack& TransformData = ParticleTracks[TrackIdx].TransformData;
85             Объявляет — FRawAnimSequenceTrack& AnimTrack = TransformData.RawTransformTrack;
87             Если (ensure((AnimTrack.PosKeys.Num() == AnimTrack.RotKeys.Num()) && (AnimTrack.RotKeys.Num() == AnimTrack.ScaleKeys.Num())))
89               Объявляет — int32 NumKeys = AnimTrack.PosKeys.Num();
90               Цикл — for (int32 KeyIdx = 0; KeyIdx < NumKeys; ++KeyIdx)
92                 Объявляет — FTransform3f MassTransform(AnimTrack.RotKeys[KeyIdx], AnimTrack.PosKeys[KeyIdx], AnimTrack.ScaleKeys[KeyIdx]);
93                 Объявляет — FTransform3f LocalTransform = MassToLocalInversef * MassTransform;
94                 Объявляет — const FQuat4f& LocalRotation = LocalTransform.GetRotation();
95                 Объявляет — const FVector3f& LocalTranslation = LocalTransform.GetTranslation();
97                 Записывает в AnimTrack.RotKeys[KeyIdx] значение LocalRotation
98                 Записывает в AnimTrack.PosKeys[KeyIdx] значение LocalTranslation
104         Записывает в bStripMassToLocal значение false
112 Записывает в Version значение CurrentVersion
115 Вызывает ParticleToChannelCurve.Reserve(ChannelCurveToParticle.Num())
116 Цикл — for (int32 ChannelCurveIndex = 0; ChannelCurveIndex < ChannelCurveToParticle.Num(); ++ChannelCurveIndex)
118   Вызывает ParticleToChannelCurve.Add(ChannelCurveToParticle[ChannelCurveIndex], ChannelCurveIndex)
121 Вызывает Super::PostLoad()
```

<a id="sym-217984"></a>

## UChaosCache::FlushPendingFrames_ChannelOnlyReservePass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 124 · function

```
void UChaosCache::FlushPendingFrames_ChannelOnlyReservePass(TQueue<FPendingFrameWrite,EQueueMode::Spsc> & LocalPendingWrites,bool & bCanSimpleCopyChannelData)
```

AST · строки 124–184

```
127 Записывает в bCanSimpleCopyChannelData значение true
129 Объявляет — TMap<FName, int32> ChannelKeys;
130 Объявляет — FPendingFrameWrite NewData;
131 Цикл с условием — while (PendingWrites.Dequeue(NewData))
133   Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_CacheFlushSingleFrameReservePass)
135   Объявляет — const bool bContainsParticleData = NewData.PendingParticleData.Num() > 0;
136   Если (!bContainsParticleData)
138     Объявляет — const int32 NumParticles = NewData.PendingChannelsIndices.Num();
139     Перебор — for (const TPair<FName, TArray<float>>& ChannelData : NewData.PendingChannelsData)
141       Объявляет — int32* ChannelKeyCount = ChannelKeys.Find(ChannelData.Key);
142       Если (!ChannelKeyCount)
144         Записывает в ChannelKeyCount значение &ChannelKeys.Add(ChannelData.Key)
145         Записывает в *ChannelKeyCount значение 0
147       Операция — (*ChannelKeyCount)++
150     Цикл — for (int32 PendingIndex = 0; PendingIndex < NumParticles; ++PendingIndex)
152       Объявляет — const int32 ParticleIndex = NewData.PendingChannelsIndices[PendingIndex];
153       Если (bCanSimpleCopyChannelData && PendingIndex < ChannelCurveToParticle.Num())
155         Записывает в bCanSimpleCopyChannelData значение ChannelCurveToParticle[PendingIndex] == ParticleIndex
158       Если (!ParticleToChannelCurve.Contains(ParticleIndex))
160         Вызывает checkSlow(!ChannelCurveToParticle.Contains(ParticleIndex))
161         Объявляет — const int32 ChannelIndex = ChannelCurveToParticle.Add(ParticleIndex);
162         Вызывает ParticleToChannelCurve.Add(ParticleIndex, ChannelIndex)
167   Вызывает LocalPendingWrites.Enqueue(MoveTemp(NewData))
170 Объявляет — const int32 NumChannels = ChannelCurveToParticle.Num();
171 Перебор — for (const TPair<FName, int32>& KeyCount : ChannelKeys)
173   Объявляет — FRichCurves* TargetCurve = ChannelsTracks.Find(KeyCount.Key);
174   Если (TargetCurve == nullptr)
176     Записывает в TargetCurve значение &ChannelsTracks.Add(KeyCount.Key)
177     Вызывает TargetCurve->RichCurves.SetNum(NumChannels)
179   Перебор — for (FRichCurve& Curve : TargetCurve->RichCurves)
181     Вызывает Curve.ReserveKeys(Curve.GetNumKeys() + KeyCount.Value)
```

<a id="sym-217985"></a>

## UChaosCache::FlushPendingFrames_MainPass

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 187 · function

```
bool UChaosCache::FlushPendingFrames_MainPass(TQueue<FPendingFrameWrite,Mode> & InPendingWrites,bool bCanSimpleCopyChannelData)
```

AST · строки 187–343

```
189 Объявляет — bool bWroteParticleData = false;
190 Объявляет — FPendingFrameWrite NewData;
192 Объявляет — auto WriteDataToTransformTrack = [](FParticleTransformTrack& PTrack, const float Time, const bool bPendingDeactivate, const FTransform& PendingTransform) -> bool { if (PTrack.GetNumKeys() == 0) { // Initial write to this particle PTrack.BeginOffset = Time; // Particle will hold at end of recording. PTrack.bDeactivateOnEnd = false; } if (bPendingDeactivate) { // Signals that this is the final keyframe and that the particle then deactivates. PTrack.bDeactivateOnEnd = true; } if (ensure(PTrack.GetNumKeys() == 0 || Time > PTrack.KeyTimestamps.Last())) { PTrack.KeyTimestamps.Add(Time); // Append the transform (ignoring scale) FRawAnimSequenceTrack& RawTrack = PTrack.RawTransformTrack; RawTrack.ScaleKeys.Add(FVector3f(1.0f)); RawTrack.PosKeys.Add(FVector3f(PendingTransform.GetTranslation())); RawTrack.RotKeys.Add(FQuat4f(PendingTransform.GetRotation())); return true; } return false; };
223 Цикл с условием — while (InPendingWrites.Dequeue(NewData))
225   Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_CacheFlushSingleFramePass2)
227   Объявляет — const bool bContainsParticleData = NewData.PendingParticleData.Num() > 0;
228   Объявляет — const int32 NumParticles = bContainsParticleData ? NewData.PendingParticleData.Num() : NewData.PendingChannelsIndices.Num();
229   Обновляет bWroteParticleData операцией |= с NumParticles > 0
230   Перебор — for (auto& ChannelData : NewData.PendingChannelsData)
235     Объявляет — FRichCurves* TargetCurve = ChannelsTracks.Find(ChannelData.Key);
236     Если (TargetCurve == nullptr)
238       Записывает в TargetCurve значение &ChannelsTracks.Add(ChannelData.Key)
239       Вызывает TargetCurve->RichCurves.SetNum(NumParticles)
243     Вызывает check(ChannelData.Value.Num() <= NumParticles)
244     Если (bContainsParticleData)
246       Цикл — for (int32 PendingIndex = 0; PendingIndex < NumParticles; ++PendingIndex)
248         Объявляет — const FPendingParticleWrite& ParticleData = NewData.PendingParticleData[PendingIndex];
249         Объявляет — const int32 ParticleIndex = ParticleData.ParticleIndex;
251         Объявляет — int32 TrackIndex = INDEX_NONE;
252         Если (!TrackToParticle.Find(ParticleIndex, TrackIndex))
254           Вызывает TrackToParticle.Add(ParticleIndex)
255           Записывает в TrackIndex значение ParticleTracks.AddDefaulted()
257         Вызывает TargetCurve->RichCurves[TrackIndex].AddKey(NewData.Time, ChannelData.Value[PendingIndex])
260     Иначе
260       Если (bCanSimpleCopyChannelData)
262         Объявляет — int32 ParticleIndex = 0;
263         Перебор — for (auto& ChannelValue : ChannelData.Value)
265           Вызывает TargetCurve->RichCurves[ParticleIndex++].AddKey(NewData.Time, ChannelValue)
268       Иначе
270         Цикл — for (int32 PendingIndex = 0; PendingIndex < NumParticles; ++PendingIndex)
272           Объявляет — const int32 ParticleIndex = NewData.PendingChannelsIndices[PendingIndex];
273           Объявляет — int32* ChannelIndex = ParticleToChannelCurve.Find(ParticleIndex);
274           Если (!ChannelIndex)
276             Записывает в ChannelIndex значение &ParticleToChannelCurve.Add(ParticleIndex, ChannelCurveToParticle.Add(ParticleIndex))
278           Если (TargetCurve->RichCurves.IsValidIndex(*ChannelIndex))
280             Вызывает TargetCurve->RichCurves[*ChannelIndex].AddKey(NewData.Time, ChannelData.Value[PendingIndex])
286   Записывает в MinTime значение FMath::Min(MinTime,NewData.Time)
287   Записывает в MaxTime значение FMath::Max(MaxTime,NewData.Time)
289   Объявляет — const int32 ParticleCount = NewData.PendingParticleData.Num();
291   Обновляет bWroteParticleData операцией |= с ParticleCount > 0
293   Цикл — for (int32 Index = 0; Index < ParticleCount; ++Index)
295     Объявляет — const FPendingParticleWrite& ParticleData = NewData.PendingParticleData[Index];
296     Объявляет — const int32 ParticleIndex = ParticleData.ParticleIndex;
298     Объявляет — int32 TrackIndex = INDEX_NONE;
299     Если (!TrackToParticle.Find(ParticleIndex, TrackIndex))
301       Вызывает TrackToParticle.Add(ParticleIndex)
302       Записывает в TrackIndex значение ParticleTracks.AddDefaulted()
305     Объявляет — FPerParticleCacheData& TargetCacheData = ParticleTracks[TrackIndex];
306     Объявляет — FParticleTransformTrack& PTrack = TargetCacheData.TransformData;
308     Если (WriteDataToTransformTrack(PTrack, NewData.Time, ParticleData.bPendingDeactivate, ParticleData.PendingTransform))
310       Перебор — for (TPair<FName, float> CurveKeyPair : ParticleData.PendingCurveData)
312         Объявляет — FRichCurve& TargetCurve = TargetCacheData.CurveData.FindOrAdd(CurveKeyPair.Key);
313         Вызывает TargetCurve.AddKey(NewData.Time, CurveKeyPair.Value)
318   Перебор — for (TTuple<FName, FCacheEventTrack>& PendingTrack : NewData.PendingEvents)
320     Объявляет — FCacheEventTrack* CacheTrack = EventTracks.Find(PendingTrack.Key);
322     Если (!CacheTrack)
324       Записывает в CacheTrack значение &EventTracks.Add(PendingTrack.Key, FCacheEventTrack(PendingTrack.Key, PendingTrack.Value.Struct))
327     Вызывает CacheTrack->Merge(MoveTemp(PendingTrack.Value))
330   Перебор — for (const TTuple<FName, FTransform>& PendingNamedTransform : NewData.PendingNamedTransformData)
332     Объявляет — FNamedTransformTrack* TransformCacheTrack = NamedTransformTracks.Find(PendingNamedTransform.Key);
333     Если (!TransformCacheTrack)
335       Записывает в TransformCacheTrack значение &NamedTransformTracks.Add(PendingNamedTransform.Key, FNamedTransformTrack())
337     Вызывает WriteDataToTransformTrack(*TransformCacheTrack, NewData.Time, false, PendingNamedTransform.Value)
340   Операция — ++NumRecordedFrames
342 Возвращает bWroteParticleData
```

<a id="sym-217986"></a>

## UChaosCache::FlushPendingFrames_MainPass::__anond303ba210102

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 193 · function

```
bool UChaosCache::FlushPendingFrames_MainPass::__anond303ba210102(FParticleTransformTrack& PTrack, const float Time, const bool bPendingDeactivate, const FTransform& PendingTransform)
```

Лямбда AST · строки 193–221

```
192 Захват лямбды — []
194 Если (PTrack.GetNumKeys() == 0)
197   Записывает в PTrack.BeginOffset значение Time
200   Записывает в PTrack.bDeactivateOnEnd значение false
203 Если (bPendingDeactivate)
206   Записывает в PTrack.bDeactivateOnEnd значение true
209 Если (ensure(PTrack.GetNumKeys() == 0 || Time > PTrack.KeyTimestamps.Last()))
211   Вызывает PTrack.KeyTimestamps.Add(Time)
214   Объявляет — FRawAnimSequenceTrack& RawTrack = PTrack.RawTransformTrack;
215   Вызывает RawTrack.ScaleKeys.Add(FVector3f(1.0f))
216   Вызывает RawTrack.PosKeys.Add(FVector3f(PendingTransform.GetTranslation()))
217   Вызывает RawTrack.RotKeys.Add(FQuat4f(PendingTransform.GetRotation()))
218   Возвращает true
220 Возвращает false
```

<a id="sym-217987"></a>

## UChaosCache::FlushPendingFrames

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 345 · function

```
void UChaosCache::FlushPendingFrames()
```

AST · строки 345–398

```
347 Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_CacheFlushPendingFrames)
348 Объявляет — bool bWroteParticleData = false;
350 Объявляет — const bool bDoChannelOnlyTwoPass = PendingWrites.Peek() && PendingWrites.Peek()->PendingParticleData.Num() == 0 && PendingWrites.Peek()->PendingChannelsIndices.Num() > 0;
351 Если (bDoChannelOnlyTwoPass)
353   Объявляет — bool bCanSimpleCopyChannelData = false;
354   Объявляет — TQueue<FPendingFrameWrite, EQueueMode::Spsc> LocalPendingWrites;
355   Вызывает FlushPendingFrames_ChannelOnlyReservePass(LocalPendingWrites, bCanSimpleCopyChannelData)
356   Записывает в bWroteParticleData значение FlushPendingFrames_MainPass(LocalPendingWrites, bCanSimpleCopyChannelData)
358 Иначе
360   Объявляет — constexpr bool bCanSimpleCopyChannelData = false;
361   Записывает в bWroteParticleData значение FlushPendingFrames_MainPass(PendingWrites, bCanSimpleCopyChannelData)
364 Если (bWroteParticleData)
366   Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_CacheCalcDuration)
367   Объявляет — float Min = TNumericLimits<float>::Max();
368   Объявляет — float Max = -Min;
369   Перебор — for(const FPerParticleCacheData& ParticleData : ParticleTracks)
371     Записывает в Min значение FMath::Min(Min, ParticleData.TransformData.GetBeginTime())
372     Записывает в Max значение FMath::Max(Max, ParticleData.TransformData.GetEndTime())
375   Перебор — for(const TPair<FName, FRichCurves>& Pair : ChannelsTracks)
377     Объявляет — const FRichCurves& RichCurves = Pair.Value;
378     Если (RichCurves.RichCurves.Num() > 0)
381       Объявляет — const FRichCurve& Curve = RichCurves.RichCurves[0];
382       Объявляет — float CurveMin, CurveMax;
383       Вызывает Curve.GetTimeRange(CurveMin, CurveMax)
384       Записывает в Min значение FMath::Min(Min, CurveMin)
385       Записывает в Max значение FMath::Max(Max, CurveMax)
389   Записывает в RecordedDuration значение Max - Min
394 Если (ParticleTracks.IsEmpty() && ChannelsTracks.IsEmpty() && (MaxTime > MinTime))
396   Записывает в RecordedDuration значение MaxTime-MinTime
```

<a id="sym-217988"></a>

## UChaosCache::BeginRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 400 · function

```
FCacheUserToken UChaosCache::BeginRecord(const UPrimitiveComponent * InComponent,FGuid InAdapterId,const FTransform & SpaceTransform)
```

AST · строки 400–452

```
403 Объявляет — int32 OtherRecordersCount = CurrentRecordCount.fetch_add(1);
404 Если (OtherRecordersCount == 0)
407   Если (CurrentPlaybackCount.load() == 0)
411     Записывает в RecordedDuration значение 0.0f
412     Записывает в MinTime значение TNumericLimits<float>::Max()
413     Записывает в MaxTime значение TNumericLimits<float>::Lowest()
414     Записывает в NumRecordedFrames значение 0
415     Вызывает ParticleTracks.Reset()
416     Вызывает ChannelsTracks.Reset()
417     Вызывает TrackToParticle.Reset()
418     Вызывает ChannelCurveToParticle.Reset()
419     Вызывает CurveData.Reset()
420     Вызывает EventTracks.Reset()
421     Вызывает NamedTransformTracks.Reset()
422     Вызывает ParticleToChannelCurve.Reset()
424     Вызывает PendingWrites.Empty()
427     Вызывает BuildSpawnableFromComponent(InComponent, SpaceTransform)
430     Записывает в AdapterGuid значение InAdapterId
432     Если (UPackage* Package = GetOutermost())
434       Вызывает Package->SetDirtyFlag(true)
437     Возвращает FCacheUserToken(true, true, this)
439   Иначе
441     Вызывает UE_LOGF(LogChaosCache, Warning, "Failed to open cache %ls for record, it was the only recorder but the cache was open for playback.", *GetPathName())
442     Операция — CurrentRecordCount--
445 Иначе
447   Вызывает UE_LOGF(LogChaosCache, Warning, "Failed to open cache %ls for record, the cache was already open for record.", *GetPathName())
448   Операция — CurrentRecordCount--
451 Возвращает FCacheUserToken(false, true, this)
```

<a id="sym-217989"></a>

## UChaosCache::EndRecord

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 454 · function

```
void UChaosCache::EndRecord(FCacheUserToken & InOutToken)
```

AST · строки 454–490

```
456 Если (InOutToken.IsOpen() && InOutToken.Owner == this)
458   Вызывает FlushPendingFrames()
462   Записывает в InOutToken.bIsOpen значение false
463   Записывает в InOutToken.Owner значение nullptr
464   Операция — CurrentRecordCount--
467   Записывает в Version значение CurrentVersion
469 Иначе
471   Если (InOutToken.Owner)
473     Вызывает UE_LOGF(LogChaosCache, Warning, "Attempted to close a recording session with a token from an external cache.")
475   Иначе
477     Вызывает UE_LOGF(LogChaosCache, Warning, "Attempted to close a recording session with an invalid token")
481 Если (bCompressChannels)
483   Вызывает CompressChannelsData(ChannelsCompressionErrorThreshold, ChannelsCompressionSampleRate)
486 Если (bChaosCacheCompressTracksAfterRecording)
488   Вызывает CompressTracks()
```

<a id="sym-217990"></a>

## UChaosCache::CompressTracks

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 492 · function

```
void UChaosCache::CompressTracks()
```

AST · строки 492–498

```
494 Перебор — for (FPerParticleCacheData& Track : ParticleTracks)
496   Вызывает Track.TransformData.Compress()
```

<a id="sym-217991"></a>

## UChaosCache::BeginPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 500 · function

```
FCacheUserToken UChaosCache::BeginPlayback() const
```

AST · строки 500–514

```
502 Операция — CurrentPlaybackCount++
503 Если (CurrentRecordCount.load() == 0)
506   Возвращает FCacheUserToken(true, false, this)
508 Иначе
510   Операция — CurrentPlaybackCount--
513 Возвращает FCacheUserToken(false, false, this)
```

<a id="sym-217992"></a>

## UChaosCache::EndPlayback

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 516 · function

```
void UChaosCache::EndPlayback(FCacheUserToken & InOutToken) const
```

AST · строки 516–536

```
518 Если (InOutToken.IsOpen() && InOutToken.Owner == this)
521   Записывает в InOutToken.bIsOpen значение false
522   Записывает в InOutToken.Owner значение nullptr
523   Операция — CurrentPlaybackCount--
525 Иначе
527   Если (InOutToken.Owner)
529     Вызывает UE_LOGF(LogChaosCache, Warning, "Attempted to close a playback session with a token from an external cache.")
531   Иначе
533     Вызывает UE_LOGF(LogChaosCache, Warning, "Attempted to close a playback session with an invalid token")
```

<a id="sym-217993"></a>

## UChaosCache::AddFrame_Concurrent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 538 · function

```
void UChaosCache::AddFrame_Concurrent(FPendingFrameWrite && InFrame)
```

AST · строки 538–541

```
540 Вызывает PendingWrites.Enqueue(MoveTemp(InFrame))
```

<a id="sym-217994"></a>

## UChaosCache::GetDuration

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 543 · function

```
float UChaosCache::GetDuration() const
```

AST · строки 543–546

```
545 Возвращает RecordedDuration
```

<a id="sym-217995"></a>

## UChaosCache::Evaluate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 548 · function

```
FCacheEvaluationResult UChaosCache::Evaluate(const FCacheEvaluationContext & InContext,const TArray<FTransform> * MassToLocalTransforms) const
```

AST · строки 548–749

```
550 Вызывает QUICK_SCOPE_CYCLE_COUNTER(QSTAT_CacheEval)
552 Объявляет — FCacheEvaluationResult Result;
553 Объявляет — static const TMap<FName, float> EmptyMap;
555 Если (CurrentPlaybackCount.load() == 0)
558   Вызывает UE_LOGF(LogChaosCache, Warning, "Attempted to evaluate a cache that wasn't opened for playback")
559   Возвращает Result
562 Записывает в Result.EvaluatedTime значение InContext.TickRecord.GetTime()
564 Если (!InContext.bEvaluateTransform && !InContext.bEvaluateCurves && !InContext.bEvaluateEvents && !InContext.bEvaluateChannels && !InContext.bEvaluateNamedTransforms)
567   Возвращает Result
570 Объявляет — const int32 NumProvidedIndices = InContext.EvaluationIndices.Num();
572 Если (NumProvidedIndices > 0 && NumProvidedIndices < ParticleTracks.Num())
574   Если (InContext.bEvaluateTransform)
576     Вызывает Result.Transform.Init(FTransform::Identity, NumProvidedIndices)
579   Если (InContext.bEvaluateCurves)
581     Вызывает Result.Curves.Init(EmptyMap,NumProvidedIndices)
584   Если (InContext.bEvaluateChannels)
586     Перебор — for(auto& ChannelData : ChannelsTracks)
588       Объявляет — TArray<float>& ResultData = Result.Channels.FindOrAdd(ChannelData.Key);
589       Вызывает ResultData.Init(0.0, NumProvidedIndices)
591       Цикл — for(int32 EvalIndex = 0; EvalIndex < NumProvidedIndices; ++EvalIndex)
593         Объявляет — const int32 CacheIndex = InContext.EvaluationIndices[EvalIndex];
594         Записывает в ResultData[CacheIndex] значение ChannelData.Value.RichCurves[CacheIndex].Eval(InContext.TickRecord.GetTime(),0.0)
597     Перебор — for(const TPair<FName, FCompressedRichCurves>& CompressedChannelData : CompressedChannelsTracks)
599       Объявляет — TArray<float>& ResultData = Result.Channels.FindOrAdd(CompressedChannelData.Key);
600       Вызывает ResultData.Init(0.0, NumProvidedIndices)
602       Цикл — for(int32 EvalIndex = 0; EvalIndex < NumProvidedIndices; ++EvalIndex)
604         Записывает в ResultData[EvalIndex] значение CompressedChannelData.Value.CompressedRichCurves[EvalIndex].Eval(InContext.TickRecord.GetTime(),0.0)
607     Если (ChannelCurveToParticle.Num() > 0)
609       Вызывает ensure(ParticleTracks.Num() == 0)
610       Записывает в Result.ParticleIndices значение ChannelCurveToParticle
614   Цикл — for(int32 EvalIndex = 0; EvalIndex < NumProvidedIndices; ++EvalIndex)
616     Объявляет — const int32 CacheIndex = InContext.EvaluationIndices[EvalIndex];
617     Если (ensure(ParticleTracks.IsValidIndex(CacheIndex)))
619       Объявляет — FTransform* EvalTransform = nullptr;
620       Объявляет — TMap<FName, float>* EvalCurves = nullptr;
622       Если (InContext.bEvaluateTransform)
624         Записывает в EvalTransform значение &Result.Transform[EvalIndex]
627       Если (InContext.bEvaluateCurves)
629         Записывает в EvalCurves значение &Result.Curves[EvalIndex]
632       Объявляет — int32 ParticleIndex = INDEX_NONE;
633       Если (TrackToParticle.IsValidIndex(CacheIndex))
635         Записывает в ParticleIndex значение TrackToParticle[CacheIndex]
637       Вызывает Result.ParticleIndices.Add(ParticleIndex)
639       Объявляет — const FTransform* MassToLocal = (MassToLocalTransforms && ParticleIndex != INDEX_NONE)? &((*MassToLocalTransforms)[ParticleIndex]): nullptr;
640       Вызывает EvaluateSingle(CacheIndex, InContext.TickRecord, MassToLocal, EvalTransform, EvalCurves)
644 Иначе
646   Объявляет — const int32 NumParticles = ParticleTracks.Num();
648   Если (InContext.bEvaluateTransform)
650     Вызывает Result.Transform.Reserve(NumParticles)
653   Если (InContext.bEvaluateCurves)
655     Вызывает Result.Curves.Reserve(NumParticles)
657   Если (InContext.bEvaluateChannels)
659     Объявляет — const int32 NumCurves = NumParticles > 0 ? NumParticles : ChannelCurveToParticle.Num();
660     Перебор — for(auto& ChannelData : ChannelsTracks)
662       Объявляет — TArray<float>& ResultData = Result.Channels.FindOrAdd(ChannelData.Key);
663       Вызывает ResultData.Init(0.0, NumCurves)
665       Цикл — for(int32 EvalIndex = 0; EvalIndex < NumCurves; ++EvalIndex)
667         Записывает в ResultData[EvalIndex] значение ChannelData.Value.RichCurves[EvalIndex].Eval(InContext.TickRecord.GetTime(),0.0)
670     Перебор — for(const TPair<FName, FCompressedRichCurves>& CompressedChannelData : CompressedChannelsTracks)
672       Объявляет — TArray<float>& ResultData = Result.Channels.FindOrAdd(CompressedChannelData.Key);
673       Вызывает ResultData.Init(0.0, NumCurves)
675       Цикл — for(int32 EvalIndex = 0; EvalIndex < NumCurves; ++EvalIndex)
677         Записывает в ResultData[EvalIndex] значение CompressedChannelData.Value.CompressedRichCurves[EvalIndex].Eval(InContext.TickRecord.GetTime(),0.0)
681     Если (ChannelCurveToParticle.Num() > 0)
683       Вызывает ensure(ParticleTracks.Num() == 0)
684       Записывает в Result.ParticleIndices значение ChannelCurveToParticle
688   Цикл — for(int32 Index = 0; Index < NumParticles; ++Index)
690     Если (ParticleTracks[Index].TransformData.BeginOffset > InContext.TickRecord.GetTime())
693       Переходит к следующей итерации — continue;
696     Если (ParticleTracks[Index].TransformData.bDeactivateOnEnd && ParticleTracks[Index].TransformData.GetEndTime() < InContext.TickRecord.GetTime())
699       Переходит к следующей итерации — continue;
702     Объявляет — FTransform* EvalTransform = nullptr;
703     Объявляет — TMap<FName, float>* EvalCurves = nullptr;
705     Если (InContext.bEvaluateTransform)
707       Вызывает Result.Transform.Add(FTransform::Identity)
708       Записывает в EvalTransform значение &Result.Transform.Last()
711     Если (InContext.bEvaluateCurves)
713       Вызывает Result.Curves.Add(EmptyMap)
714       Записывает в EvalCurves значение &Result.Curves.Last()
717     Объявляет — int32 ParticleIndex = INDEX_NONE;
718     Если (TrackToParticle.IsValidIndex(Index))
720       Записывает в ParticleIndex значение TrackToParticle[Index]
722     Вызывает Result.ParticleIndices.Add(ParticleIndex)
724     Объявляет — const FTransform* MassToLocal = (MassToLocalTransforms && ParticleIndex != INDEX_NONE)? &((*MassToLocalTransforms)[ParticleIndex]): nullptr;
725     Вызывает EvaluateSingle(Index, InContext.TickRecord, MassToLocal, EvalTransform, EvalCurves)
729 Если (InContext.bEvaluateEvents)
731   Вызывает Result.Events.Reserve(EventTracks.Num())
732   Вызывает EvaluateEvents(InContext.TickRecord, Result.Events)
735 Если (InContext.bEvaluateNamedTransforms)
737   Вызывает Result.NamedTransforms.Reset()
738   Перебор — for (const TPair<FName, FNamedTransformTrack>& NamedTransform : NamedTransformTracks)
740     Вызывает Result.NamedTransforms.Add(NamedTransform.Key, NamedTransform.Value.Evaluate(InContext.TickRecord.GetTime(), nullptr, InterpolationMode))
745 Записывает в InContext.TickRecord.LastTime значение InContext.TickRecord.GetTime()
746 Записывает в InContext.TickRecord.CurrentDt значение 0.0f
748 Возвращает Result
```

<a id="sym-217996"></a>

## UChaosCache::BuildSpawnableFromComponent

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 751 · function

```
void UChaosCache::BuildSpawnableFromComponent(const UPrimitiveComponent * InComponent,const FTransform & SpaceTransform)
```

AST · строки 751–770

```
753 Записывает в Spawnable.DuplicatedTemplate значение StaticDuplicateObject(InComponent, this)
756 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(Spawnable.DuplicatedTemplate))
758   Если (SceneComponent->GetAttachParent())
760     Вызывает SceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
764 Если (UGeometryCollectionComponent* GeometryCollectionComponent = Cast<UGeometryCollectionComponent>(Spawnable.DuplicatedTemplate))
766   Вызывает GeometryCollectionComponent->InitializationFields.Empty()
768 Записывает в Spawnable.InitialTransform значение InComponent->GetComponentToWorld()
769 Записывает в Spawnable.ComponentTransform значение InComponent->GetComponentToWorld() * SpaceTransform.Inverse()
```

<a id="sym-217997"></a>

## UChaosCache::GetSpawnableTemplate

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 772 · function

```
const FCacheSpawnableTemplate & UChaosCache::GetSpawnableTemplate() const
```

Границы Ctags · строки 772–775

```
774 Возвращает Spawnable
```

<a id="sym-217998"></a>

## UChaosCache::EvaluateSingle

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 777 · function

```
void UChaosCache::EvaluateSingle(int32 InIndex,FPlaybackTickRecord & InTickRecord,const FTransform * MassToLocal,FTransform * OutOptTransform,TMap<FName,float> * OutOptCurves) const
```

AST · строки 777–795

```
780 Вызывает checkSlow(ParticleTracks.IsValidIndex(InIndex))
781 Объявляет — const FPerParticleCacheData& Data = ParticleTracks[InIndex];
784 Если (OutOptTransform)
786   Вызывает EvaluateTransform(Data, InTickRecord.GetTime(), MassToLocal, *OutOptTransform)
787   Записывает в (*OutOptTransform) значение (*OutOptTransform) *InTickRecord.SpaceTransform
791 Если (OutOptCurves)
793   Вызывает EvaluateCurves(Data, InTickRecord.GetTime(), *OutOptCurves)
```

<a id="sym-217999"></a>

## UChaosCache::EvaluateTransform

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 797 · function

```
void UChaosCache::EvaluateTransform(const FPerParticleCacheData & InData,float InTime,const FTransform * MassToLocal,FTransform & OutTransform) const
```

AST · строки 797–800

```
799 Записывает в OutTransform значение InData.TransformData.Evaluate(InTime, MassToLocal, InterpolationMode)
```

<a id="sym-218000"></a>

## UChaosCache::EvaluateCurves

Plugins/Experimental/ChaosCaching/Source/ChaosCaching/Private/Chaos/ChaosCache.cpp, строка 802 · function

```
void UChaosCache::EvaluateCurves(const FPerParticleCacheData & InData,float InTime,TMap<FName,float> & OutCurves) const
```

AST · строки 802–808

```
804 Перебор — for(const TPair<FName, FRichCurve>& Curve : InData.CurveData)
806   Записывает в OutCurves.FindOrAdd(Curve.Key) значение Curve.Value.Eval(InTime, 0.0f)
```

