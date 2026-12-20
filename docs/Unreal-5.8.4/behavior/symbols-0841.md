# Записи 840001–841000

[По модулям](README.md) · [Предыдущий том](symbols-0840.md) · [Следующий том](symbols-0842.md)

<a id="sym-840001"></a>

## SAvaRundownRCControllerItemRow::GetExecuteButtonVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.cpp, строка 88 · function

```
EVisibility SAvaRundownRCControllerItemRow::GetExecuteButtonVisibility() const
```

AST · строки 88–91

```
90 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-840002"></a>

## SAvaRundownRCControllerItemRow::OnExecuteController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.cpp, строка 93 · function

```
FReply SAvaRundownRCControllerItemRow::OnExecuteController()
```

AST · строки 93–100

```
95 Если (TSharedPtr<const FAvaRundownRCControllerItem> Item = ItemPtrWeak.Pin())
97   Вызывает Item->ExecuteController()
99 Возвращает FReply::Handled()
```

<a id="sym-840003"></a>

## SAvaRundownRCControllerItemRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.h, строка 14 · function

```
SAvaRundownRCControllerItemRow::SLATE_BEGIN_ARGS(SAvaRundownRCControllerItemRow)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-840004"></a>

## SAvaRundownRCControllerItemRow::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.h, строка 15 · prototype

```
SAvaRundownRCControllerItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840005"></a>

## SAvaRundownRCControllerItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.h, строка 20 · prototype

```
TSharedRef<SWidget> SAvaRundownRCControllerItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0840.md#sym-840000)

<a id="sym-840006"></a>

## SAvaRundownRCControllerItemRow::GetExecuteButtonVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.h, строка 23 · prototype

```
EVisibility SAvaRundownRCControllerItemRow::GetExecuteButtonVisibility() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840001)

<a id="sym-840007"></a>

## SAvaRundownRCControllerItemRow::OnExecuteController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.h, строка 24 · prototype

```
FReply SAvaRundownRCControllerItemRow::OnExecuteController()
```

[Разбор связанной реализации](symbols-0841.md#sym-840002)

<a id="sym-840008"></a>

## SAvaRundownRCControllerPanel::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 28 · function

```
void SAvaRundownRCControllerPanel::Construct(const FArguments & InArgs,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 28–83

```
30 Записывает в RundownEditorWeak значение InRundownEditor
31 Записывает в ActivePageId значение FAvaRundownPage::InvalidPageId
33 Записывает в CommandList значение MakeShared<FUICommandList>()
35 Записывает в ContextMenu значение MakeShared<FAvaRundownPageControllerContextMenu>(CommandList)
37 Операция — ChildSlot [ SNew(SBorder) .Padding(8.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ControllerContainer, SListView<FAvaRundownRCControllerItemPtr>) .ListItemsSource(&ControllerItems) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SAvaRundownRCControllerPanel::GetContextMenuContent) .OnGenerateRow(this, &SAvaRundownRCControllerPanel::OnGenerateControllerRow) .HeaderRow( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) + SHeaderRow::Column(ControllerColumnName) .DefaultLabel(LOCTEXT("Controller", "Controller")) .FillWidth(0.1f) + SHeaderRow::Column(DescriptionColumnName) .DefaultLabel(LOCTEXT("Description", "Description")) .FillWidth(0.2f) + SHeaderRow::Column(ValueColumnName) .DefaultLabel(LOCTEXT("Value", "Value")) .FillWidth(0.7f) + SHeaderRow::Column(ExecuteColumnName) .DefaultLabel(LOCTEXT("Execute", "Execute")) .ManualWidth(64) .HeaderContent() [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ExecuteController_Tooltip", "Executes all the controllers' behaviors in this list from top to bottom order, as if their values had been committed.")) .ContentPadding(FMargin(4, 0)) .OnClicked(this, &SAvaRundownRCControllerPanel::OnExecuteAllControllers) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Play")) ] ] ) ] ]
82 Вызывает Refresh({})
```

<a id="sym-840009"></a>

## SAvaRundownRCControllerPanel::HasRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 85 · function

```
bool SAvaRundownRCControllerPanel::HasRemoteControlPreset(const URemoteControlPreset * InPreset) const
```

AST · строки 85–95

```
87 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
89   Если (ManagedInstance && ManagedInstance->GetRemoteControlPreset() == InPreset)
91     Возвращает true
94 Возвращает false
```

<a id="sym-840010"></a>

## SAvaRundownRCControllerPanel::UpdatePropertyRowGenerators

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 97 · function

```
void SAvaRundownRCControllerPanel::UpdatePropertyRowGenerators(int32 InNumGenerators)
```

AST · строки 97–117

```
99 Если (PropertyRowGenerators.Num() != InNumGenerators)
101   Объявляет — TArray<TUniquePtr<FPropertyRowGeneratorWrapper>> GeneratorPool = MoveTemp(PropertyRowGenerators);
103   Вызывает PropertyRowGenerators.Empty(InNumGenerators)
105   Цикл — for (int32 Index = 0; Index < InNumGenerators; ++Index)
107     Если (Index < GeneratorPool.Num())
109       Вызывает PropertyRowGenerators.Add(MoveTemp(GeneratorPool[Index]))
111     Иначе
113       Вызывает PropertyRowGenerators.Add(MakeUnique<FPropertyRowGeneratorWrapper>(this))
```

<a id="sym-840011"></a>

## SAvaRundownRCControllerPanel::RefreshForManagedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 119 · function

```
void SAvaRundownRCControllerPanel::RefreshForManagedInstance(int32 InInstanceIndex,const FAvaRundownManagedInstance & InManagedInstance,const FAvaRundownPage & InPage)
```

AST · строки 119–238

```
121 Объявляет — URemoteControlPreset* const Preset = InManagedInstance.GetRemoteControlPreset();
123 Если (!Preset || !PropertyRowGenerators.IsValidIndex(InInstanceIndex) || !PropertyRowGenerators[InInstanceIndex] || !PropertyRowGenerators[InInstanceIndex]->PropertyRowGenerator)
126   Завершает вызов без значения
129 Вызывает BindRemoteControlDelegates(Preset)
131 Если (const TSharedPtr<FStructOnScope> StructOnScope = Preset->GetControllerContainerStructOnScope())
133   Объявляет — IPropertyRowGenerator& PropertyRowGenerator = *PropertyRowGenerators[InInstanceIndex]->PropertyRowGenerator;
136   Вызывает PropertyRowGenerator.SetStructure(StructOnScope)
137   Записывает в PropertyRowGenerators[InInstanceIndex]->PresetWeak значение Preset
139   Объявляет — const TArray<TSharedRef<IDetailTreeNode>>& RootTreeNodes = PropertyRowGenerator.GetRootTreeNodes();
140   Вызывает check(RootTreeNodes.Num() <= 1)
142   Перебор — for (const TSharedRef<IDetailTreeNode>& RootTreeNode : RootTreeNodes)
144     Объявляет — TArray<TSharedRef<IDetailTreeNode>> Children;
145     Вызывает RootTreeNode->GetChildren(Children)
147     Перебор — for (TSharedRef<IDetailTreeNode>& Child : Children)
149       Объявляет — FProperty* const Property = Child->CreatePropertyHandle()->GetProperty();
150       Вызывает check(Property)
152       Если (Property->IsA<FStrProperty>() || Property->IsA<FTextProperty>())
154         Вызывает Property->SetMetaData(TEXT("MultiLine"), TEXT("true"))
157       Объявляет — URCVirtualPropertyBase* const VirtualProperty = Preset->GetController(Property->GetFName());
159       Если (!VirtualProperty || FAvaPlayableRemoteControlValues::ShouldIgnoreController(VirtualProperty))
161         Переходит к следующей итерации — continue;
166       Объявляет — const FAvaPlayableRemoteControlValue* ControllerValueFromPage = InPage.GetRemoteControlControllerValue(VirtualProperty->Id);
167       Если (!ControllerValueFromPage)
170         Если (const FAvaPlayableRemoteControlValue* const DefaultControllerValue = InManagedInstance.GetDefaultRemoteControlValues().GetControllerValue(VirtualProperty->Id))
173           Вызывает ensure(DefaultControllerValue->bIsDefault == true)
178           Если (!SetSelectedPageControllerValue(VirtualProperty, *DefaultControllerValue))
180             Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Controller \"%ls\" (id:%ls): failed to set value in currently selected page.", *VirtualProperty->DisplayName.ToString(), *VirtualProperty->Id.ToString())
184           Записывает в ControllerValueFromPage значение DefaultControllerValue
186         Иначе
188           Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Controller \"%ls\" (id:%ls) doesn't have a template default value.", *VirtualProperty->DisplayName.ToString(), *VirtualProperty->Id.ToString())
193       Если (ControllerValueFromPage)
195         Объявляет — using namespace UE::AvaPlayableRemoteControl;
196         Объявляет — FAvaPlayableRemoteControlValue CurrentControllerValue;
197         Объявляет — EAvaPlayableRemoteControlResult RemoteControlResult = GetValueOfController(VirtualProperty, CurrentControllerValue.Value);
198         Если (!Failed(RemoteControlResult))
200           Если (!CurrentControllerValue.IsSameValueAs(*ControllerValueFromPage))
204             Если (Failed(RemoteControlResult = SetValueOfController(VirtualProperty, ControllerValueFromPage->Value, /*bInBehaviorsEnabled*/ false)))
206               Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Controller \"%ls\" (id:%ls): failed to set value in currently selected page: %ls.", *VirtualProperty->DisplayName.ToString(), *VirtualProperty->Id.ToString(), *EnumToString(RemoteControlResult))
212         Иначе
214           Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Controller \"%ls\" (id:%ls): failed to get value in currently selected page: %ls.", *VirtualProperty->DisplayName.ToString(), *VirtualProperty->Id.ToString(), *EnumToString(RemoteControlResult))
221       Если (URCController* const Controller = Cast<URCController>(VirtualProperty))
223         Перебор — for (URCBehaviour* const Behavior : Controller->GetBehaviors())
225           Если (URCSetAssetByPathBehaviour* const AssetByPathBehavior = Cast<URCSetAssetByPathBehaviour>(Behavior))
227             Вызывает AssetByPathBehavior->UpdateTargetEntity()
231         Объявляет — FName SourceAssetName = InManagedInstance.GetSourceAssetPath().GetAssetFName();
232         Объявляет — const FAvaPlayableRemoteControlPresetInfo& PresetInfo = InManagedInstance.GetRemoteControlPresetInfo();
233         Вызывает ControllerItems.Add(MakeShared<FAvaRundownRCControllerItem>(InInstanceIndex, SourceAssetName, Controller, Child, PresetInfo))
```

<a id="sym-840012"></a>

## SAvaRundownRCControllerPanel::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 241 · function

```
void SAvaRundownRCControllerPanel::Refresh(const TArray<int32> & InSelectedPageIds)
```

AST · строки 241–294

```
244 Вызывает ControllerContainer->RebuildList()
246 Записывает в ActivePageId значение InSelectedPageIds.IsEmpty() ? FAvaRundownPage::InvalidPageId : InSelectedPageIds[0]
248 Объявляет — UAvaRundown* Rundown = GetRundown();
249 Объявляет — const FAvaRundownPage& Page = GetActivePage(Rundown);
251 Если (!Page.IsValidPage())
253   Вызывает ControllerItems.Empty()
254   Вызывает ManagedHandles.Reset()
255   Завершает вызов без значения
258 Записывает в ManagedHandles значение IAvaMediaModule::Get().GetManagedInstanceCache().GetManagedHandlesForPage(Rundown, Page)
260 Объявляет — int32 NumItems = 0;
261 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
263   Если (const URemoteControlPreset* Preset = ManagedInstance ? ManagedInstance->GetRemoteControlPreset() : nullptr)
266     Перебор — for (const URCVirtualPropertyBase* PropertyBase : Preset->GetControllers())
268       Если (!FAvaPlayableRemoteControlValues::ShouldIgnoreController(PropertyBase))
270         Операция — NumItems++
276 Вызывает ControllerItems.Empty(NumItems)
278 Вызывает UpdatePropertyRowGenerators(ManagedHandles.Num())
279 Вызывает UpdatePageSummary(/*bInForceUpdate*/ false)
281 Цикл — for (int32 Index = 0; Index < ManagedHandles.Num(); ++Index)
283   Вызывает RefreshForManagedInstance(Index, *ManagedHandles.Instances[Index], Page)
286 Вызывает ControllerItems.Sort([](const FAvaRundownRCControllerItemPtr& A, const FAvaRundownRCControllerItemPtr& B) { if (A->GetInstanceIndex() == B->GetInstanceIndex()) { return A->GetDisplayIndex() < B->GetDisplayIndex(); } return A->GetInstanceIndex() < B->GetInstanceIndex(); })
```

<a id="sym-840013"></a>

## SAvaRundownRCControllerPanel::Refresh::__anon47a2c0e80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 287 · function

```
SAvaRundownRCControllerPanel::Refresh::__anon47a2c0e80102(const FAvaRundownRCControllerItemPtr& A, const FAvaRundownRCControllerItemPtr& B)
```

Лямбда AST · строки 287–293

```
286 Захват лямбды — []
288 Если (A->GetInstanceIndex() == B->GetInstanceIndex())
290   Возвращает A->GetDisplayIndex() < B->GetDisplayIndex()
292 Возвращает A->GetInstanceIndex() < B->GetInstanceIndex()
```

<a id="sym-840014"></a>

## SAvaRundownRCControllerPanel::OnGenerateControllerRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 296 · function

```
TSharedRef<ITableRow> SAvaRundownRCControllerPanel::OnGenerateControllerRow(FAvaRundownRCControllerItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 296–300

```
299 Возвращает InItem->CreateWidget(SharedThis(this), InOwnerTable)
```

<a id="sym-840015"></a>

## SAvaRundownRCControllerPanel::UpdateDefaultValuesAndRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 302 · function

```
void SAvaRundownRCControllerPanel::UpdateDefaultValuesAndRefresh(const TArray<int32> & InSelectedPageIds)
```

AST · строки 302–322

```
309 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
311   Если (UAvaRundown* Rundown = RundownEditor->GetRundown())
313     Объявляет — using namespace UE::AvaRundownEditor::Utils;
314     Если (UpdateDefaultRemoteControlValues(Rundown, InSelectedPageIds) != EAvaPlayableRemoteControlChanges::None)
316       Вызывает RundownEditor->MarkAsModified()
321 Вызывает Refresh(InSelectedPageIds)
```

<a id="sym-840016"></a>

## SAvaRundownRCControllerPanel::OnRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 324 · function

```
void SAvaRundownRCControllerPanel::OnRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

AST · строки 324–373

```
327 Если (!IsValid(InPreset) || !HasRemoteControlPreset(InPreset) || GIsTransacting)
329   Завершает вызов без значения
332 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
334   Объявляет — bool bModified = false;
336   Перебор — for (const FGuid& Id : InModifiedControllerIds)
338     Если (URCVirtualPropertyBase* Controller = InPreset->GetController(Id))
340       Объявляет — using namespace UE::AvaPlayableRemoteControl;
341       Объявляет — FAvaPlayableRemoteControlValue ControllerValue;
342       Объявляет — const EAvaPlayableRemoteControlResult Result = GetValueOfController(Controller, ControllerValue.Value);
344       Если (Failed(Result))
346         Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Unable to get value of controller \"%ls\" (id:%ls): %ls.", *Controller->DisplayName.ToString(), *Controller->Id.ToString(), *EnumToString(Result))
348         Переходит к следующей итерации — continue;
351       Объявляет — const FAvaPlayableRemoteControlValue* StoredControllerValue = GetSelectedPageControllerValue(Controller);
353       Если (StoredControllerValue && ControllerValue.IsSameValueAs(*StoredControllerValue))
355         Переходит к следующей итерации — continue;
358       Если (!SetSelectedPageControllerValue(Controller, ControllerValue))
360         Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Unable to set page controller value for: \"%ls\"", *Controller->DisplayName.ToString())
361         Переходит к следующей итерации — continue;
364       Записывает в bModified значение true
368   Если (bModified)
370     Вызывает RundownEditor->MarkAsModified()
```

<a id="sym-840017"></a>

## SAvaRundownRCControllerPanel::BindRemoteControlDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 376 · function

```
void SAvaRundownRCControllerPanel::BindRemoteControlDelegates(URemoteControlPreset * InPreset)
```

AST · строки 376–400

```
378 Если (IsValid(InPreset))
380   Если (!InPreset->OnControllerAdded().IsBoundToObject(this))
382     Вызывает InPreset->OnControllerAdded().AddSP(this, &SAvaRundownRCControllerPanel::OnRemoteControlControllerAdded)
385   Если (!InPreset->OnControllerRemoved().IsBoundToObject(this))
387     Вызывает InPreset->OnControllerRemoved().AddSP(this, &SAvaRundownRCControllerPanel::OnRemoteControlControllerRemoved)
390   Если (!InPreset->OnControllerRenamed().IsBoundToObject(this))
392     Вызывает InPreset->OnControllerRenamed().AddSP(this, &SAvaRundownRCControllerPanel::OnRemoteControlControllerRenamed)
395   Если (!InPreset->OnControllerModified().IsBoundToObject(this))
397     Вызывает InPreset->OnControllerModified().AddSP(this, &SAvaRundownRCControllerPanel::OnRemoteControlControllerModified)
```

<a id="sym-840018"></a>

## SAvaRundownRCControllerPanel::GetSelectedPageControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 402 · function

```
const FAvaPlayableRemoteControlValue * SAvaRundownRCControllerPanel::GetSelectedPageControllerValue(const URCVirtualPropertyBase * InController) const
```

AST · строки 402–410

```
404 Объявляет — const FAvaRundownPage& Page = GetActivePage();
405 Если (IsValid(InController) && Page.IsValidPage())
407   Возвращает Page.GetRemoteControlControllerValue(InController->Id)
409 Возвращает nullptr
```

<a id="sym-840019"></a>

## SAvaRundownRCControllerPanel::SetSelectedPageControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 412 · function

```
bool SAvaRundownRCControllerPanel::SetSelectedPageControllerValue(const URCVirtualPropertyBase * InController,const FAvaPlayableRemoteControlValue & InValue) const
```

AST · строки 412–421

```
414 Объявляет — UAvaRundown* Rundown = GetRundown();
415 Если (IsValid(InController) && Rundown)
418   Возвращает Rundown->SetRemoteControlControllerValue(ActivePageId, InController->Id, InValue)
420 Возвращает false
```

<a id="sym-840020"></a>

## SAvaRundownRCControllerPanel::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 423 · function

```
void SAvaRundownRCControllerPanel::UpdatePageSummary(bool bInForceUpdate)
```

AST · строки 423–439

```
425 Объявляет — FAvaRundownPage& Page = GetActivePageMutable();
426 Если (Page.IsValidPage())
428   Объявляет — TArray<const URemoteControlPreset*> Presets;
429   Вызывает Presets.Reserve(ManagedHandles.Num())
430   Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedHandles.Instances)
432     Если (ManagedInstance && ManagedInstance->GetRemoteControlPreset())
434       Вызывает Presets.Add(ManagedInstance->GetRemoteControlPreset())
437   Вызывает Page.UpdatePageSummary(GetRundown(), Presets, bInForceUpdate)
```

<a id="sym-840021"></a>

## SAvaRundownRCControllerPanel::OnExecuteAllControllers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 441 · function

```
FReply SAvaRundownRCControllerPanel::OnExecuteAllControllers()
```

AST · строки 441–451

```
443 Перебор — for (FAvaRundownRCControllerItemPtr& ControllerItem : ControllerItems)
445   Если (ControllerItem.IsValid())
447     Вызывает ControllerItem->ExecuteController()
450 Возвращает FReply::Handled()
```

<a id="sym-840022"></a>

## SAvaRundownRCControllerPanel::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 453 · function

```
UAvaRundown * SAvaRundownRCControllerPanel::GetRundown() const
```

AST · строки 453–460

```
455 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
457   Возвращает RundownEditor->GetRundown()
459 Возвращает nullptr
```

<a id="sym-840023"></a>

## SAvaRundownRCControllerPanel::GetActivePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 462 · function

```
const FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePage(const UAvaRundown * InRundown) const
```

Границы Ctags · строки 462–469

```
464 Если (IsValid(InRundown) && ActivePageId != FAvaRundownPage::InvalidPageId)
466   Возвращает InRundown->GetPage(ActivePageId)
468 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840024"></a>

## SAvaRundownRCControllerPanel::GetActivePageMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 471 · function

```
FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePageMutable(UAvaRundown * InRundown) const
```

Границы Ctags · строки 471–478

```
473 Если (IsValid(InRundown) && ActivePageId != FAvaRundownPage::InvalidPageId)
475   Возвращает InRundown->GetPage(ActivePageId)
477 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840025"></a>

## SAvaRundownRCControllerPanel::GetSelectedControllerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 480 · function

```
const TArray<FAvaRundownRCControllerItemPtr> SAvaRundownRCControllerPanel::GetSelectedControllerItems() const
```

Возвращает результат ControllerContainer->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает ControllerContainer->GetSelectedItems()
```

<a id="sym-840026"></a>

## SAvaRundownRCControllerPanel::GetContextMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 485 · function

```
TSharedPtr<SWidget> SAvaRundownRCControllerPanel::GetContextMenuContent()
```

AST · строки 485–493

```
487 Объявляет — const TArray<FAvaRundownRCControllerItemPtr> SelectedItems = GetSelectedControllerItems();
488 Если (SelectedItems.Num() > 0)
490   Возвращает ContextMenu->GeneratePageContextMenuWidget(RundownEditorWeak, GetActivePageMutable(), SharedThis(this))
492 Возвращает SNullWidget::NullWidget
```

<a id="sym-840027"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::FPropertyRowGeneratorWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 495 · function

```
SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::FPropertyRowGeneratorWrapper(SAvaRundownRCControllerPanel * InParentPanel)
```

Границы Ctags · строки 495–503

```
498 Объявляет — FPropertyRowGeneratorArgs Args;
499 Записывает в Args.bShouldShowHiddenProperties значение true
500 Записывает в Args.bAllowMultipleTopLevelObjects значение false
501 Записывает в Args.NotifyHook значение this
502 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
```

<a id="sym-840028"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::~FPropertyRowGeneratorWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 505 · function

```
SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::~FPropertyRowGeneratorWrapper()
```

Границы Ctags · строки 505–511

```
507 Если (PropertyRowGenerator)
509   Вызывает PropertyRowGenerator->OnFinishedChangingProperties().RemoveAll(this)
```

<a id="sym-840029"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::NotifyPostChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.cpp, строка 513 · function

```
void SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

Границы Ctags · строки 513–535

```
515 Вызывает FNotifyHook::NotifyPostChange(InPropertyChangedEvent, InPropertyThatChanged)
517 Если (URemoteControlPreset* Preset = PresetWeak.Get())
519   Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = ParentPanel ? ParentPanel->RundownEditorWeak.Pin() : nullptr;
522   Если (!OngoingPropertyChanges.Contains(InPropertyThatChanged) && RundownEditor)
524     Вызывает OngoingPropertyChanges.Add(InPropertyThatChanged)
525     Вызывает RundownEditor->BeginModify()
528   Вызывает Preset->OnModifyController(InPropertyChangedEvent)
529   Если (ParentPanel && InPropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
531     Вызывает ParentPanel->UpdatePageSummary(/*bInForceUpdate*/ true)
532     Вызывает OngoingPropertyChanges.Remove(InPropertyThatChanged)
```

<a id="sym-840030"></a>

## SAvaRundownRCControllerPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 38 · function

```
SAvaRundownRCControllerPanel::SLATE_BEGIN_ARGS(SAvaRundownRCControllerPanel)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-840031"></a>

## SAvaRundownRCControllerPanel::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 39 · prototype

```
SAvaRundownRCControllerPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840032"></a>

## SAvaRundownRCControllerPanel::HasRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 43 · prototype

```
bool SAvaRundownRCControllerPanel::HasRemoteControlPreset(const URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840009)

<a id="sym-840033"></a>

## SAvaRundownRCControllerPanel::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 45 · prototype

```
void SAvaRundownRCControllerPanel::Refresh(const TArray<int32> & InSelectedPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840012)

<a id="sym-840034"></a>

## SAvaRundownRCControllerPanel::OnGenerateControllerRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 47 · prototype

```
TSharedRef<ITableRow> SAvaRundownRCControllerPanel::OnGenerateControllerRow(FAvaRundownRCControllerItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0841.md#sym-840014)

<a id="sym-840035"></a>

## SAvaRundownRCControllerPanel::GetSelectedControllerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 49 · prototype

```
const TArray<FAvaRundownRCControllerItemPtr> SAvaRundownRCControllerPanel::GetSelectedControllerItems() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840025)

<a id="sym-840036"></a>

## SAvaRundownRCControllerPanel::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 51 · prototype

```
void SAvaRundownRCControllerPanel::UpdatePageSummary(bool bInForceUpdate)
```

[Разбор связанной реализации](symbols-0841.md#sym-840020)

<a id="sym-840037"></a>

## SAvaRundownRCControllerPanel::OnExecuteAllControllers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 55 · prototype

```
FReply SAvaRundownRCControllerPanel::OnExecuteAllControllers()
```

[Разбор связанной реализации](symbols-0841.md#sym-840021)

Комментарий исходника

```
Executes all the controllers from the items in this panel, in array order
```

<a id="sym-840038"></a>

## SAvaRundownRCControllerPanel::UpdatePropertyRowGenerators

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 57 · prototype

```
void SAvaRundownRCControllerPanel::UpdatePropertyRowGenerators(int32 InNumGenerators)
```

[Разбор связанной реализации](symbols-0841.md#sym-840010)

<a id="sym-840039"></a>

## SAvaRundownRCControllerPanel::RefreshForManagedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 59 · prototype

```
void SAvaRundownRCControllerPanel::RefreshForManagedInstance(int32 InInstanceIndex,const FAvaRundownManagedInstance & InManagedInstance,const FAvaRundownPage & InPage)
```

[Разбор связанной реализации](symbols-0841.md#sym-840011)

<a id="sym-840040"></a>

## SAvaRundownRCControllerPanel::UpdateDefaultValuesAndRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 62 · prototype

```
void SAvaRundownRCControllerPanel::UpdateDefaultValuesAndRefresh(const TArray<int32> & InSelectedPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840015)

Комментарий исходника

```
Update the given pages remote control values from the defaults then refresh the widget.
```

<a id="sym-840041"></a>

## SAvaRundownRCControllerPanel::OnRemoteControlControllerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 64 · function

```
void SAvaRundownRCControllerPanel::OnRemoteControlControllerAdded(URemoteControlPreset * InPreset,const FName NewControllerName,const FGuid & InControllerId)
```

Передаёт управление UpdateDefaultValuesAndRefresh с аргументами {ActivePageId}. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает UpdateDefaultValuesAndRefresh({ActivePageId})
```

<a id="sym-840042"></a>

## SAvaRundownRCControllerPanel::OnRemoteControlControllerRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 65 · function

```
void SAvaRundownRCControllerPanel::OnRemoteControlControllerRemoved(URemoteControlPreset * InPreset,const FGuid & InControllerId)
```

Передаёт управление UpdateDefaultValuesAndRefresh с аргументами {ActivePageId}. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает UpdateDefaultValuesAndRefresh({ActivePageId})
```

<a id="sym-840043"></a>

## SAvaRundownRCControllerPanel::OnRemoteControlControllerRenamed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 66 · function

```
void SAvaRundownRCControllerPanel::OnRemoteControlControllerRenamed(URemoteControlPreset * InPreset,const FName InOldLabel,const FName InNewLabel)
```

Передаёт управление UpdateDefaultValuesAndRefresh с аргументами {ActivePageId}. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает UpdateDefaultValuesAndRefresh({ActivePageId})
```

<a id="sym-840044"></a>

## SAvaRundownRCControllerPanel::OnRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 67 · prototype

```
void SAvaRundownRCControllerPanel::OnRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840016)

<a id="sym-840045"></a>

## SAvaRundownRCControllerPanel::BindRemoteControlDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 68 · prototype

```
void SAvaRundownRCControllerPanel::BindRemoteControlDelegates(URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0841.md#sym-840017)

<a id="sym-840046"></a>

## SAvaRundownRCControllerPanel::GetSelectedPageControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 70 · prototype

```
const FAvaPlayableRemoteControlValue * SAvaRundownRCControllerPanel::GetSelectedPageControllerValue(const URCVirtualPropertyBase * InController) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840018)

<a id="sym-840047"></a>

## SAvaRundownRCControllerPanel::SetSelectedPageControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 71 · prototype

```
bool SAvaRundownRCControllerPanel::SetSelectedPageControllerValue(const URCVirtualPropertyBase * InController,const FAvaPlayableRemoteControlValue & InValue) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840019)

<a id="sym-840048"></a>

## SAvaRundownRCControllerPanel::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 73 · prototype

```
UAvaRundown * SAvaRundownRCControllerPanel::GetRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840022)

<a id="sym-840049"></a>

## SAvaRundownRCControllerPanel::GetActivePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 74 · prototype

```
const FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePage(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840023)

<a id="sym-840050"></a>

## SAvaRundownRCControllerPanel::GetActivePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 75 · function

```
const FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePage() const
```

Границы Ctags · строки 75–75

```
75 Возвращает GetActivePage(GetRundown())
```

<a id="sym-840051"></a>

## SAvaRundownRCControllerPanel::GetActivePageMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 76 · prototype

```
FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePageMutable(UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840024)

<a id="sym-840052"></a>

## SAvaRundownRCControllerPanel::GetActivePageMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 77 · function

```
FAvaRundownPage & SAvaRundownRCControllerPanel::GetActivePageMutable() const
```

Границы Ctags · строки 77–77

```
77 Возвращает GetActivePageMutable(GetRundown())
```

<a id="sym-840053"></a>

## SAvaRundownRCControllerPanel::GetContextMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 79 · prototype

```
TSharedPtr<SWidget> SAvaRundownRCControllerPanel::GetContextMenuContent()
```

[Разбор связанной реализации](symbols-0841.md#sym-840026)

<a id="sym-840054"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::FPropertyRowGeneratorWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 91 · prototype

```
SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::FPropertyRowGeneratorWrapper(SAvaRundownRCControllerPanel * InParentPanel)
```

[Разбор связанной реализации](symbols-0841.md#sym-840027)

<a id="sym-840055"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::~FPropertyRowGeneratorWrapper

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 92 · prototype

```
SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::~FPropertyRowGeneratorWrapper()
```

[Разбор связанной реализации](symbols-0841.md#sym-840028)

<a id="sym-840056"></a>

## SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::NotifyPostChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerPanel.h, строка 95 · prototype

```
void SAvaRundownRCControllerPanel::FPropertyRowGeneratorWrapper::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0841.md#sym-840029)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-840057"></a>

## FAvaRundownPagePropertyContextMenu::FAvaRundownPagePropertyContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 19 · function

```
FAvaRundownPagePropertyContextMenu::FAvaRundownPagePropertyContextMenu(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

Передаёт управление BindCommands с аргументами InCommandListWeak. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает BindCommands(InCommandListWeak)
```

<a id="sym-840058"></a>

## FAvaRundownPagePropertyContextMenu::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 24 · function

```
void FAvaRundownPagePropertyContextMenu::BindCommands(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

AST · строки 24–43

```
26 Объявляет — TSharedPtr<FUICommandList> CommandList = InCommandListWeak.Pin();
27 Если (!CommandList.IsValid())
29   Завершает вызов без значения
32 Записывает в CommandListWeak значение InCommandListWeak
34 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
36 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToDefaults, FExecuteAction::CreateRaw(this, &FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults, false), FCanExecuteAction::CreateRaw(this, &FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults, false))
40 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToTemplate, FExecuteAction::CreateRaw(this, &FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults, true), FCanExecuteAction::CreateRaw(this, &FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults, true))
```

<a id="sym-840059"></a>

## FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 45 · function

```
TSharedRef<SWidget> FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPage & InRundownPage,const TWeakPtr<SAvaRundownPageRemoteControlProps> & InPropertyListWidgetWeak)
```

AST · строки 45–96

```
49 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
50 Вызывает check(ToolMenus)
52 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
54 Объявляет — static const FName ContextMenuName = TEXT("RundownPageRemoteControlProps");
56 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
58   Объявляет — UToolMenu* const ContextMenu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
59   Вызывает check(ContextMenu)
61   Вызывает ContextMenu->AddDynamicSection(TEXT("PopulateContextMenu"), FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* const InMenu) { if (IsValid(InMenu)) { PopulatePageContextMenu(*InMenu, InMenu->FindContext<UAvaRundownPagePropertyContext>()); } }))
71 Объявляет — UAvaRundownPagePropertyContext* const ContextObject = NewObject<UAvaRundownPagePropertyContext>();
72 Вызывает check(ContextObject)
73 Вызывает ContextObject->InitContext(InRundownEditorWeak, InRundownPage.GetPageId(), InPropertyListWidgetWeak)
75 Объявляет — TSharedPtr<FExtender> Extender;
78 Объявляет — TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
79 Если (CommandList.IsValid())
81   Объявляет — TSharedPtr<FExtensibilityManager> MenuExtensibility = IAvaMediaEditorModule::Get().GetRundownMenuExtensibilityManager();
82   Если (MenuExtensibility.IsValid())
84     Если (TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditorWeak.Pin())
86       Если (const TArray<UObject*>* EditingObjects = RundownEditor->GetObjectsCurrentlyBeingEdited())
88         Записывает в Extender значение MenuExtensibility->GetAllExtenders(CommandList.ToSharedRef(), *EditingObjects)
94 Объявляет — FToolMenuContext Context(CommandList, Extender, ContextObject);
95 Возвращает ToolMenus->GenerateWidget(ContextMenuName, Context)
```

<a id="sym-840060"></a>

## FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget::__anonb810ad9e0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 63 · function

```
FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget::__anonb810ad9e0102(UToolMenu* const InMenu)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [this]
64 Если (IsValid(InMenu))
66   Вызывает PopulatePageContextMenu(*InMenu, InMenu->FindContext<UAvaRundownPagePropertyContext>())
```

<a id="sym-840061"></a>

## FAvaRundownPagePropertyContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 98 · function

```
void FAvaRundownPagePropertyContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPagePropertyContext * const InContext)
```

AST · строки 98–143

```
100 Записывает в CurrentContext значение InContext
102 Если (!IsValid(InContext))
104   Завершает вызов без значения
107 Объявляет — const TSharedPtr<SAvaRundownPageRemoteControlProps> ListWidget = CurrentContext->GetPropertyListWidget();
108 Если (ListWidget.IsValid() && ListWidget->GetSelectedPropertyItems().Num() == 0)
110   Завершает вызов без значения
113 Объявляет — UAvaRundown* const Rundown = GetContextRundown();
114 Если (!IsValid(Rundown))
116   Завершает вызов без значения
119 Объявляет — const FAvaRundownPage& RundownPage = Rundown->GetPage(CurrentContext->GetRundownPageId());
120 Если (!RundownPage.IsValidPage())
122   Завершает вызов без значения
125 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
127 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("PropertyActions"), LOCTEXT("PropertyActions", "Property Actions"));
129 Вызывает Section.AddMenuEntry(TEXT("ResetPropertyToDefaults"), RundownCommands.ResetValuesToDefaults, LOCTEXT("ResetPropertyToDefaults", "Reset to Defaults"), LOCTEXT("ResetPropertyToDefaultsToolTip", "Reset selected entity property values to the defaults."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
135 Если (!RundownPage.IsTemplate())
137   Вызывает Section.AddMenuEntry(TEXT("ResetPropertyToTemplate"), RundownCommands.ResetValuesToTemplate, LOCTEXT("ResetPropertyToTemplate", "Reset to Template"), LOCTEXT("ResetPropertyToTemplateToolTip", "Reset selected entity property values to the defaults."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
```

<a id="sym-840062"></a>

## FAvaRundownPagePropertyContextMenu::GetSelectedPropertyItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 145 · function

```
TArray<TWeakPtr<FAvaRundownRCFieldItem>> FAvaRundownPagePropertyContextMenu::GetSelectedPropertyItems() const
```

AST · строки 145–164

```
147 Объявляет — TArray<TWeakPtr<FAvaRundownRCFieldItem>> OutItems;
149 Если (CurrentContext.IsValid())
151   Если (TSharedPtr<SAvaRundownPageRemoteControlProps> PropertyListWidget = CurrentContext->GetPropertyListWidget())
153     Перебор — for (const TSharedPtr<FAvaRundownRCFieldItem>& FieldItem : PropertyListWidget->GetSelectedPropertyItems())
155       Если (FieldItem.IsValid())
157         Вызывает OutItems.Add(FieldItem)
163 Возвращает OutItems
```

<a id="sym-840063"></a>

## FAvaRundownPagePropertyContextMenu::HasValidSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 166 · function

```
bool FAvaRundownPagePropertyContextMenu::HasValidSelectedItems() const
```

AST · строки 166–169

```
168 Возвращает GetSelectedPropertyItems().Num() > 0
```

<a id="sym-840064"></a>

## FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 171 · function

```
void FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults(const bool bInUseTemplateValues)
```

AST · строки 171–195

```
173 Объявляет — UAvaRundown* const Rundown = GetContextRundown();
174 Если (!IsValid(Rundown))
176   Завершает вызов без значения
179 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetPropertyValuesTransaction", "Reset RC Property Values"));
180 Вызывает Rundown->Modify()
182 Объявляет — const TArray<TWeakPtr<FAvaRundownRCFieldItem>> SelectedPropertyItems = GetSelectedPropertyItems();
183 Перебор — for (const TWeakPtr<FAvaRundownRCFieldItem>& PropertyItemWeak : SelectedPropertyItems)
185   Если (const TSharedPtr<FAvaRundownRCFieldItem> PropertyItem = PropertyItemWeak.Pin())
187     Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = PropertyItem->GetEntity();
188     Если (Entity.IsValid())
190       Вызывает Rundown->ResetRemoteControlEntityValue(CurrentContext->GetRundownPageId() , Entity->GetId(), bInUseTemplateValues, /*bInIsDefault=*/false)
```

<a id="sym-840065"></a>

## FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 197 · function

```
bool FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults(const bool bInUseTemplateValues) const
```

AST · строки 197–238

```
199 Объявляет — UAvaRundown* const Rundown = GetContextRundown();
200 Если (!IsValid(Rundown))
202   Возвращает false
205 Объявляет — const FAvaRundownPage& RundownPage = Rundown->GetPage(CurrentContext->GetRundownPageId());
206 Если (!RundownPage.IsValidPage())
208   Возвращает false
211 Объявляет — const TArray<TWeakPtr<FAvaRundownRCFieldItem>> SelectedItems = GetSelectedPropertyItems();
212 Если (SelectedItems.Num() == 0)
214   Возвращает false
217 Объявляет — bool bContainsDifferentValues = false;
219 Перебор — for (const TWeakPtr<FAvaRundownRCFieldItem>& PropertyItemWeak : SelectedItems)
221   Объявляет — const TSharedPtr<FAvaRundownRCFieldItem> PropertyItem = PropertyItemWeak.Pin();
222   Если (PropertyItem.IsValid())
224     Если (PropertyItem->IsEntityControlled())
226       Возвращает false
229     Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = PropertyItem->GetEntity();
230     Если (Entity.IsValid() && !RundownPage.IsDefaultEntityValue(Rundown, Entity->GetId(), bInUseTemplateValues))
232       Записывает в bContainsDifferentValues значение true
237 Возвращает bContainsDifferentValues
```

<a id="sym-840066"></a>

## FAvaRundownPagePropertyContextMenu::GetContextRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.cpp, строка 240 · function

```
UAvaRundown * FAvaRundownPagePropertyContextMenu::GetContextRundown() const
```

AST · строки 240–254

```
242 Если (!CurrentContext.IsValid())
244   Возвращает nullptr
247 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = CurrentContext->GetRundownEditor();
248 Если (!RundownEditor.IsValid())
250   Возвращает nullptr
253 Возвращает RundownEditor->GetRundown()
```

<a id="sym-840067"></a>

## FAvaRundownPagePropertyContextMenu::FAvaRundownPagePropertyContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 21 · prototype

```
FAvaRundownPagePropertyContextMenu::FAvaRundownPagePropertyContextMenu(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840057)

<a id="sym-840068"></a>

## FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 23 · prototype

```
TSharedRef<SWidget> FAvaRundownPagePropertyContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPage & InRundownPage,const TWeakPtr<SAvaRundownPageRemoteControlProps> & InPropertyListWidgetWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840059)

<a id="sym-840069"></a>

## FAvaRundownPagePropertyContextMenu::HasValidSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 27 · prototype

```
bool FAvaRundownPagePropertyContextMenu::HasValidSelectedItems() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840063)

<a id="sym-840070"></a>

## FAvaRundownPagePropertyContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 30 · prototype

```
void FAvaRundownPagePropertyContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPagePropertyContext * const InContext)
```

[Разбор связанной реализации](symbols-0841.md#sym-840061)

<a id="sym-840071"></a>

## FAvaRundownPagePropertyContextMenu::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 32 · prototype

```
void FAvaRundownPagePropertyContextMenu::BindCommands(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840058)

<a id="sym-840072"></a>

## FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 34 · prototype

```
void FAvaRundownPagePropertyContextMenu::ResetValuesToDefaults(const bool bInUseTemplateValues)
```

[Разбор связанной реализации](symbols-0841.md#sym-840064)

<a id="sym-840073"></a>

## FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 35 · prototype

```
bool FAvaRundownPagePropertyContextMenu::CanResetValuesToDefaults(const bool bInUseTemplateValues) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840065)

<a id="sym-840074"></a>

## FAvaRundownPagePropertyContextMenu::GetSelectedPropertyItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 37 · prototype

```
TArray<TWeakPtr<FAvaRundownRCFieldItem>> FAvaRundownPagePropertyContextMenu::GetSelectedPropertyItems() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840062)

<a id="sym-840075"></a>

## FAvaRundownPagePropertyContextMenu::GetContextRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPagePropertyContextMenu.h, строка 39 · prototype

```
UAvaRundown * FAvaRundownPagePropertyContextMenu::GetContextRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840066)

<a id="sym-840076"></a>

## FAvaRundownPageRCObject::FAvaRundownPageRCObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.cpp, строка 11 · function

```
FAvaRundownPageRCObject::FAvaRundownPageRCObject(UObject * InObject)
```

AST · строки 11–14

```
12 Инициализирует — : ObjectKey(InObject)
13 Пустое тело функции.
```

<a id="sym-840077"></a>

## FAvaRundownPageRCObject::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.cpp, строка 16 · function

```
void FAvaRundownPageRCObject::Initialize(FNotifyHook * InNotifyHook)
```

AST · строки 16–26

```
18 Объявляет — UObject* const ResolvedObject = ObjectKey.ResolveObjectPtr();
20 Объявляет — FPropertyRowGeneratorArgs Args;
21 Записывает в Args.NotifyHook значение InNotifyHook
22 Записывает в PropertyRowGenerator значение FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreatePropertyRowGenerator(Args)
23 Вызывает PropertyRowGenerator->SetObjects({ ResolvedObject })
25 Вызывает CacheTreeNodes()
```

<a id="sym-840078"></a>

## FAvaRundownPageRCObject::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.cpp, строка 28 · function

```
TSharedPtr<IDetailTreeNode> FAvaRundownPageRCObject::FindTreeNode(const FString & InPathInfo) const
```

AST · строки 28–35

```
30 Если (const TSharedRef<IDetailTreeNode>* FoundTreeNode = TreeNodeMap.Find(InPathInfo))
32   Возвращает *FoundTreeNode
34 Возвращает nullptr
```

<a id="sym-840079"></a>

## FAvaRundownPageRCObject::CacheTreeNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.cpp, строка 37 · function

```
void FAvaRundownPageRCObject::CacheTreeNodes()
```

AST · строки 37–64

```
39 Вызывает TreeNodeMap.Reset()
41 Если (!PropertyRowGenerator.IsValid())
43   Завершает вызов без значения
46 Объявляет — TArray<TSharedRef<IDetailTreeNode>> TreeNodes = PropertyRowGenerator->GetRootTreeNodes();
47 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildTreeNodes;
49 Цикл с условием — while (!TreeNodes.IsEmpty())
51   Объявляет — TSharedRef<IDetailTreeNode> TreeNode = TreeNodes.Pop(EAllowShrinking::No);
53   Если (TSharedPtr<IPropertyHandle> PropertyHandle = TreeNode->CreatePropertyHandle())
55     Объявляет — constexpr bool bCleanDuplicates = true;
56     Объявляет — const FRCFieldPathInfo FieldPathInfo(PropertyHandle->GeneratePathToProperty(), bCleanDuplicates);
57     Вызывает TreeNodeMap.Add(FieldPathInfo.ToString(), TreeNode)
60   Вызывает ChildTreeNodes.Reset()
61   Вызывает TreeNode->GetChildren(ChildTreeNodes)
62   Вызывает TreeNodes.Append(MoveTemp(ChildTreeNodes))
```

<a id="sym-840080"></a>

## FAvaRundownPageRCObject::FAvaRundownPageRCObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 21 · prototype

```
FAvaRundownPageRCObject::FAvaRundownPageRCObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0841.md#sym-840076)

<a id="sym-840081"></a>

## FAvaRundownPageRCObject::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 23 · prototype

```
void FAvaRundownPageRCObject::Initialize(FNotifyHook * InNotifyHook)
```

[Разбор связанной реализации](symbols-0841.md#sym-840077)

<a id="sym-840082"></a>

## FAvaRundownPageRCObject::FindTreeNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 25 · prototype

```
TSharedPtr<IDetailTreeNode> FAvaRundownPageRCObject::FindTreeNode(const FString & InPathInfo) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840078)

<a id="sym-840083"></a>

## FAvaRundownPageRCObject::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 27 · function

```
bool FAvaRundownPageRCObject::operator ==(const FAvaRundownPageRCObject & InOther) const
```

Результат определяет оператор == для левого операнда ObjectKey и правого операнда InOther.ObjectKey.

AST · строки 27–30

```
29 Возвращает ObjectKey == InOther.ObjectKey
```

<a id="sym-840084"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 32 · function

```
uint32 GetTypeHash(const FAvaRundownPageRCObject & InObject)
```

Возвращает результат GetTypeHash с аргументами InObject.ObjectKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetTypeHash(InObject.ObjectKey)
```

<a id="sym-840085"></a>

## FAvaRundownPageRCObject::CacheTreeNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/AvaRundownPageRCObject.h, строка 37 · prototype

```
void FAvaRundownPageRCObject::CacheTreeNodes()
```

[Разбор связанной реализации](symbols-0841.md#sym-840079)

<a id="sym-840086"></a>

## FAvaRundownRCDetailTreeNodeItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.cpp, строка 10 · function

```
TSharedPtr<FAvaRundownRCDetailTreeNodeItem> FAvaRundownRCDetailTreeNodeItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlProperty> & InPropertyEntity,bool bInControlled)
```

AST · строки 10–26

```
14 Объявляет — TSharedRef<FAvaRundownRCDetailTreeNodeItem> PropertyItem = MakeShared<FAvaRundownRCDetailTreeNodeItem>();
15 Записывает в PropertyItem->PropertyEntityWeak значение InPropertyEntity
16 Записывает в PropertyItem->EntityOwnerWeak значение InPropertyEntity
17 Записывает в PropertyItem->bEntityControlled значение bInControlled
18 Вызывает PropertyItem->Refresh(InPropertyPanel)
20 Записывает в PropertyItem->NodeWidgets.NameWidget значение SNew(STextBlock) .Margin(FMargin(8.f, 2.f, 0.f, 2.f)) .Text(FText::FromName(InPropertyEntity->GetLabel())) .Font(IDetailLayoutBuilder::GetDetailFont())
25 Возвращает PropertyItem
```

<a id="sym-840087"></a>

## FAvaRundownRCDetailTreeNodeItem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.cpp, строка 28 · function

```
void FAvaRundownRCDetailTreeNodeItem::Initialize(TSharedRef<IDetailTreeNode> InDetailTreeNode)
```

AST · строки 28–33

```
30 Записывает в DetailTreeNode значение InDetailTreeNode
31 Записывает в NodeWidgets значение InDetailTreeNode->CreateNodeWidgets()
32 Вызывает RefreshChildren()
```

<a id="sym-840088"></a>

## FAvaRundownRCDetailTreeNodeItem::GetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.cpp, строка 35 · function

```
FStringView FAvaRundownRCDetailTreeNodeItem::GetPath() const
```

AST · строки 35–38

```
37 Возвращает FieldPath
```

<a id="sym-840089"></a>

## FAvaRundownRCDetailTreeNodeItem::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.cpp, строка 40 · function

```
void FAvaRundownRCDetailTreeNodeItem::Refresh(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel)
```

AST · строки 40–66

```
42 Вызывает FieldPath.Reset()
44 Объявляет — TSharedPtr<FRemoteControlProperty> PropertyEntity = PropertyEntityWeak.Pin();
45 Если (!PropertyEntity.IsValid())
47   Завершает вызов без значения
50 Объявляет — TArray<UObject*> Objects = PropertyEntity->GetBoundObjects();
51 Если (Objects.IsEmpty())
53   Завершает вызов без значения
56 Объявляет — FAvaRundownPageRCObject& PageRCObject = InPropertyPanel->FindOrAddPageRCObject(Objects[0]);
57 Записывает в FieldPath значение PropertyEntity->FieldPathInfo.ToString()
59 Объявляет — TSharedPtr<IDetailTreeNode> PropertyNode = PageRCObject.FindTreeNode(FieldPath);
60 Если (!PropertyNode.IsValid())
62   Завершает вызов без значения
65 Вызывает Initialize(PropertyNode.ToSharedRef())
```

<a id="sym-840090"></a>

## FAvaRundownRCDetailTreeNodeItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.cpp, строка 68 · function

```
void FAvaRundownRCDetailTreeNodeItem::RefreshChildren()
```

AST · строки 68–90

```
70 Вызывает Children.Reset()
71 Если (!DetailTreeNode.IsValid())
73   Завершает вызов без значения
76 Объявляет — TArray<TSharedRef<IDetailTreeNode>> ChildNodes;
77 Вызывает DetailTreeNode->GetChildren(ChildNodes)
79 Вызывает Children.Reserve(ChildNodes.Num())
81 Перебор — for (const TSharedRef<IDetailTreeNode>& ChildNode : ChildNodes)
83   Объявляет — TSharedRef<FAvaRundownRCDetailTreeNodeItem> ChildPropertyItem = MakeShared<FAvaRundownRCDetailTreeNodeItem>();
84   Записывает в ChildPropertyItem->PropertyEntityWeak значение PropertyEntityWeak
85   Записывает в ChildPropertyItem->EntityOwnerWeak значение EntityOwnerWeak
86   Записывает в ChildPropertyItem->bEntityControlled значение bEntityControlled
87   Вызывает ChildPropertyItem->Initialize(ChildNode)
88   Вызывает Children.Add(MoveTemp(ChildPropertyItem))
```

<a id="sym-840091"></a>

## FAvaRundownRCDetailTreeNodeItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.h, строка 15 · prototype

```
TSharedPtr<FAvaRundownRCDetailTreeNodeItem> FAvaRundownRCDetailTreeNodeItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlProperty> & InPropertyEntity,bool bInControlled)
```

[Разбор связанной реализации](symbols-0841.md#sym-840086)

<a id="sym-840092"></a>

## FAvaRundownRCDetailTreeNodeItem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.h, строка 19 · prototype

```
void FAvaRundownRCDetailTreeNodeItem::Initialize(TSharedRef<IDetailTreeNode> InDetailTreeNode)
```

[Разбор связанной реализации](symbols-0841.md#sym-840087)

<a id="sym-840093"></a>

## FAvaRundownRCDetailTreeNodeItem::GetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.h, строка 22 · prototype

```
FStringView FAvaRundownRCDetailTreeNodeItem::GetPath() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840088)

Комментарий исходника

```
~ Begin FAvaRundownRCFieldItem
```

<a id="sym-840094"></a>

## FAvaRundownRCDetailTreeNodeItem::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.h, строка 23 · prototype

```
void FAvaRundownRCDetailTreeNodeItem::Refresh(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel)
```

[Разбор связанной реализации](symbols-0841.md#sym-840089)

<a id="sym-840095"></a>

## FAvaRundownRCDetailTreeNodeItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCDetailTreeNodeItem.h, строка 27 · prototype

```
void FAvaRundownRCDetailTreeNodeItem::RefreshChildren()
```

[Разбор связанной реализации](symbols-0841.md#sym-840090)

<a id="sym-840096"></a>

## FAvaRundownRCFieldItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.cpp, строка 10 · function

```
TSharedPtr<FAvaRundownRCFieldItem> FAvaRundownRCFieldItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlEntity> & InEntity,bool bInControlled)
```

AST · строки 10–35

```
12 Объявляет — const UScriptStruct* EntityStruct = InEntity->GetStruct();
13 Если (!EntityStruct || !EntityStruct->IsChildOf<FRemoteControlField>())
15   Возвращает nullptr
18 Объявляет — TSharedRef<FRemoteControlField> FieldEntity = StaticCastSharedRef<FRemoteControlField>(InEntity);
20 Если (FieldEntity->FieldType == EExposedFieldType::Function)
22   Возвращает FAvaRundownRCFunctionItem::CreateItem(InPropertyPanel , StaticCastSharedRef<FRemoteControlFunction>(InEntity) , bInControlled)
27 Если (FieldEntity->FieldType == EExposedFieldType::Property)
29   Возвращает FAvaRundownRCDetailTreeNodeItem::CreateItem(InPropertyPanel , StaticCastSharedRef<FRemoteControlProperty>(InEntity) , bInControlled)
34 Возвращает nullptr
```

<a id="sym-840097"></a>

## FAvaRundownRCFieldItem::FAvaRundownRCFieldItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.cpp, строка 37 · function

```
FAvaRundownRCFieldItem::FAvaRundownRCFieldItem()
```

AST · строки 37–43

```
39 Записывает в NodeWidgets.NameWidgetLayoutData.HorizontalAlignment значение HAlign_Fill
40 Записывает в NodeWidgets.NameWidgetLayoutData.VerticalAlignment значение VAlign_Fill
41 Записывает в NodeWidgets.ValueWidgetLayoutData.HorizontalAlignment значение HAlign_Fill
42 Записывает в NodeWidgets.ValueWidgetLayoutData.VerticalAlignment значение VAlign_Fill
```

<a id="sym-840098"></a>

## FAvaRundownRCFieldItem::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.cpp, строка 45 · function

```
TSharedRef<ITableRow> FAvaRundownRCFieldItem::CreateWidget(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 45–48

```
47 Возвращает SNew(SAvaRundownRCPropertyItemRow, InPropertyPanel, InOwnerTable, SharedThis(this))
```

<a id="sym-840099"></a>

## FAvaRundownRCFieldItem::GetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.cpp, строка 50 · function

```
FStringView FAvaRundownRCFieldItem::GetPath() const
```

Возвращает результат FStringView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает FStringView()
```

<a id="sym-840100"></a>

## FAvaRundownRCFieldItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 18 · prototype

```
TSharedPtr<FAvaRundownRCFieldItem> FAvaRundownRCFieldItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlEntity> & InEntity,bool bInControlled)
```

[Разбор связанной реализации](symbols-0841.md#sym-840096)

<a id="sym-840101"></a>

## FAvaRundownRCFieldItem::FAvaRundownRCFieldItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 22 · prototype

```
FAvaRundownRCFieldItem::FAvaRundownRCFieldItem()
```

[Разбор связанной реализации](symbols-0841.md#sym-840097)

<a id="sym-840102"></a>

## FAvaRundownRCFieldItem::~FAvaRundownRCFieldItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 24 · prototype

```
FAvaRundownRCFieldItem::~FAvaRundownRCFieldItem()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-840103"></a>

## FAvaRundownRCFieldItem::GetEntity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 26 · function

```
TSharedPtr<FRemoteControlEntity> FAvaRundownRCFieldItem::GetEntity() const
```

Возвращает результат EntityOwnerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает EntityOwnerWeak.Pin()
```

<a id="sym-840104"></a>

## FAvaRundownRCFieldItem::IsEntityControlled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 31 · function

```
bool FAvaRundownRCFieldItem::IsEntityControlled() const
```

AST · строки 31–34

```
33 Возвращает bEntityControlled
```

<a id="sym-840105"></a>

## FAvaRundownRCFieldItem::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 36 · function

```
void FAvaRundownRCFieldItem::Refresh(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-840106"></a>

## FAvaRundownRCFieldItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 38 · function

```
TConstArrayView<TSharedPtr<FAvaRundownRCFieldItem>> FAvaRundownRCFieldItem::GetChildren() const
```

AST · строки 38–41

```
40 Возвращает Children
```

<a id="sym-840107"></a>

## FAvaRundownRCFieldItem::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 43 · prototype

```
TSharedRef<ITableRow> FAvaRundownRCFieldItem::CreateWidget(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0841.md#sym-840098)

<a id="sym-840108"></a>

## FAvaRundownRCFieldItem::GetNodeWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 45 · function

```
const FNodeWidgets & FAvaRundownRCFieldItem::GetNodeWidgets() const
```

Границы Ctags · строки 45–48

```
47 Возвращает NodeWidgets
```

<a id="sym-840109"></a>

## FAvaRundownRCFieldItem::GetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFieldItem.h, строка 50 · prototype

```
FStringView FAvaRundownRCFieldItem::GetPath() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840099)

<a id="sym-840110"></a>

## FAvaRundownRCFunctionItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.cpp, строка 14 · function

```
TSharedPtr<FAvaRundownRCFunctionItem> FAvaRundownRCFunctionItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlFunction> & InFunctionEntity,bool bInControlled)
```

AST · строки 14–23

```
18 Объявляет — TSharedRef<FAvaRundownRCFunctionItem> FunctionItem = MakeShared<FAvaRundownRCFunctionItem>();
19 Записывает в FunctionItem->EntityOwnerWeak значение InFunctionEntity
20 Записывает в FunctionItem->bEntityControlled значение bInControlled
21 Вызывает FunctionItem->Initialize()
22 Возвращает FunctionItem
```

<a id="sym-840111"></a>

## FAvaRundownRCFunctionItem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.cpp, строка 25 · function

```
void FAvaRundownRCFunctionItem::Initialize()
```

AST · строки 25–46

```
27 Записывает в NodeWidgets.NameWidgetLayoutData.VerticalAlignment значение VAlign_Center
28 Записывает в NodeWidgets.ValueWidgetLayoutData.HorizontalAlignment значение HAlign_Left
30 Записывает в NodeWidgets.NameWidget значение SNew(STextBlock) .Margin(FMargin(8.f, 2.f, 0.f, 2.f)) .Text(GetLabel()) .Font(IDetailLayoutBuilder::GetDetailFont())
35 Записывает в NodeWidgets.ValueWidget значение SNew(SBox) .Padding(0.f, 3.f) [ SNew(SButton) .VAlign(VAlign_Center) .OnClicked(this, &FAvaRundownRCFunctionItem::OnFunctionButtonClicked) [ SNew(STextBlock) .Text(LOCTEXT("CallFunctionLabel", "Call Function")) ] ]
```

<a id="sym-840112"></a>

## FAvaRundownRCFunctionItem::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.cpp, строка 48 · function

```
FText FAvaRundownRCFunctionItem::GetLabel() const
```

AST · строки 48–55

```
50 Если (TSharedPtr<FRemoteControlEntity> Entity = EntityOwnerWeak.Pin())
52   Возвращает FText::FromName(Entity->GetLabel())
54 Возвращает FText::GetEmpty()
```

<a id="sym-840113"></a>

## FAvaRundownRCFunctionItem::OnFunctionButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.cpp, строка 57 · function

```
FReply FAvaRundownRCFunctionItem::OnFunctionButtonClicked() const
```

AST · строки 57–98

```
59 Объявляет — TSharedPtr<FRemoteControlEntity> Entity = GetEntity();
60 Если (!Entity.IsValid())
62   Возвращает FReply::Unhandled()
65 Объявляет — const UScriptStruct* EntityStruct = Entity->GetStruct();
66 Если (!EntityStruct || !EntityStruct->IsChildOf<FRemoteControlFunction>())
68   Возвращает FReply::Unhandled()
71 Объявляет — TSharedRef<FRemoteControlFunction> FunctionEntity = StaticCastSharedRef<FRemoteControlFunction>(Entity.ToSharedRef());
73 Объявляет — FScopedTransaction Transaction(LOCTEXT("CallExposedFunction", "Called a function through Rundown."));
74 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
76 Объявляет — bool bObjectsModified = false;
78 Перебор — for (UObject* Object : FunctionEntity->GetBoundObjects())
80   Если (FunctionEntity->FunctionArguments && FunctionEntity->FunctionArguments->IsValid())
82     Вызывает Object->Modify()
83     Вызывает Object->ProcessEvent(FunctionEntity->GetFunction(), FunctionEntity->FunctionArguments->GetStructMemory())
84     Записывает в bObjectsModified значение true
86   Иначе
88     Вызывает ensureAlwaysMsgf(false, TEXT("Function default arguments could not be resolved."))
92 Если (!bObjectsModified)
94   Вызывает Transaction.Cancel()
97 Возвращает FReply::Handled()
```

<a id="sym-840114"></a>

## FAvaRundownRCFunctionItem::CreateItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.h, строка 13 · prototype

```
TSharedPtr<FAvaRundownRCFunctionItem> FAvaRundownRCFunctionItem::CreateItem(const TSharedRef<SAvaRundownPageRemoteControlProps> & InPropertyPanel,const TSharedRef<FRemoteControlFunction> & InFunctionEntity,bool bInControlled)
```

[Разбор связанной реализации](symbols-0841.md#sym-840110)

<a id="sym-840115"></a>

## FAvaRundownRCFunctionItem::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.h, строка 18 · prototype

```
void FAvaRundownRCFunctionItem::Initialize()
```

[Разбор связанной реализации](symbols-0841.md#sym-840111)

<a id="sym-840116"></a>

## FAvaRundownRCFunctionItem::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.h, строка 20 · prototype

```
FText FAvaRundownRCFunctionItem::GetLabel() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840112)

<a id="sym-840117"></a>

## FAvaRundownRCFunctionItem::OnFunctionButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/Item/AvaRundownRCFunctionItem.h, строка 22 · prototype

```
FReply FAvaRundownRCFunctionItem::OnFunctionButtonClicked() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840113)

<a id="sym-840118"></a>

## SAvaRundownPageRemoteControlProps::GetTableRowExtensionDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 35 · function

```
TArray<FAvaRundownRCPropertyTableRowExtensionDelegate> & SAvaRundownPageRemoteControlProps::GetTableRowExtensionDelegates(FName InExtensionName)
```

Возвращает результат TableRowExtensionDelegates.FindOrAdd с аргументами InExtensionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 35–38

```
37 Возвращает TableRowExtensionDelegates.FindOrAdd(InExtensionName)
```

<a id="sym-840119"></a>

## FAvaRundownPageRCPropsNotifyHookImpl::FAvaRundownPageRCPropsNotifyHookImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 43 · function

```
FAvaRundownPageRCPropsNotifyHookImpl::FAvaRundownPageRCPropsNotifyHookImpl(const TWeakPtr<SAvaRundownPageRemoteControlProps> & InPanelWeak)
```

AST · строки 43–46

```
44 Инициализирует — : PanelWeak(InPanelWeak)
45 Пустое тело функции.
```

<a id="sym-840120"></a>

## FAvaRundownPageRCPropsNotifyHookImpl::~FAvaRundownPageRCPropsNotifyHookImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 48 · prototype

```
FAvaRundownPageRCPropsNotifyHookImpl::~FAvaRundownPageRCPropsNotifyHookImpl()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-840121"></a>

## FAvaRundownPageRCPropsNotifyHookImpl::NotifyPostChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 51 · function

```
void FAvaRundownPageRCPropsNotifyHookImpl::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 51–72

```
53 Если (const TSharedPtr<SAvaRundownPageRemoteControlProps> Panel = PanelWeak.Pin())
55   Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = Panel->RundownEditorWeak.Pin();
58   Если (!OngoingPropertyChanges.Contains(InPropertyThatChanged) && RundownEditor)
60     Вызывает OngoingPropertyChanges.Add(InPropertyThatChanged)
61     Вызывает RundownEditor->BeginModify()
65   Вызывает Panel->OnPostPropertyChanged(InPropertyThatChanged)
67   Если (InPropertyChangedEvent.ChangeType & EPropertyChangeType::ValueSet)
69     Вызывает OngoingPropertyChanges.Remove(InPropertyThatChanged)
```

<a id="sym-840122"></a>

## SAvaRundownPageRemoteControlProps::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 79 · function

```
void SAvaRundownPageRemoteControlProps::Construct(const FArguments & InArgs,const TSharedRef<SAvaRundownPageDetails> & InPageDetailPanel,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 79–129

```
81 Записывает в RundownEditorWeak значение InRundownEditor
82 Записывает в ActivePageId значение FAvaRundownPage::InvalidPageId
83 Записывает в AsyncAssetLoader значение MakeShared<UE::AvaPlayback::Utils::FAsyncAssetLoader>()
84 Вызывает AsyncAssetLoader->OnLoadingCompleted.AddSPLambda(&InPageDetailPanel.Get(), [PageDetailPanelWeak = InPageDetailPanel.ToWeakPtr()]() { if (const TSharedPtr<SAvaRundownPageDetails> PageDetailPanel = PageDetailPanelWeak.Pin()) { PageDetailPanel->RefreshSelectedPage(); // Refresh the detail panel when assets are loaded. } })
92 Записывает в CommandList значение MakeShared<FUICommandList>()
93 Записывает в NotifyHook значение MakeShared<FAvaRundownPageRCPropsNotifyHookImpl>(SharedThis<SAvaRundownPageRemoteControlProps>(this).ToWeakPtr())
95 Записывает в ContextMenu значение MakeShared<FAvaRundownPagePropertyContextMenu>(CommandList)
97 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
98 Записывает в bShowControlledProperties значение !RundownEditorSettings || RundownEditorSettings->bPageDetailsShowProperties
100 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(PropertyColumnName) .DefaultLabel(LOCTEXT("Property", "Property")) .FillWidth(0.2f) + SHeaderRow::Column(ValueColumnName) .DefaultLabel(LOCTEXT("Value", "Value")) .FillWidth(0.8f);
109 Вызывает HeaderRowExtensionDelegate.Broadcast(SharedThis(this), HeaderRow)
111 Операция — ChildSlot [ SNew(SBorder) .Padding(8.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(FieldContainer, STreeView<TSharedPtr<FAvaRundownRCFieldItem>>) .TreeItemsSource(&FieldItems) .SelectionMode(ESelectionMode::Multi) .OnContextMenuOpening(this, &SAvaRundownPageRemoteControlProps::GetContextMenuContent) .OnGenerateRow(this, &SAvaRundownPageRemoteControlProps::OnGenerateControllerRow) .OnGetChildren(this, &SAvaRundownPageRemoteControlProps::OnGetEntityChildren) .OnExpansionChanged(this, &SAvaRundownPageRemoteControlProps::OnExpansionChanged) .HeaderRow(HeaderRow) ] ]
128 Вызывает Refresh({})
```

<a id="sym-840123"></a>

## SAvaRundownPageRemoteControlProps::Construct::__anon0cadead30102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 85 · function

```
SAvaRundownPageRemoteControlProps::Construct::__anon0cadead30102()
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [PageDetailPanelWeak = InPageDetailPanel.ToWeakPtr()]
86 Если (const TSharedPtr<SAvaRundownPageDetails> PageDetailPanel = PageDetailPanelWeak.Pin())
88   Вызывает PageDetailPanel->RefreshSelectedPage()
```

<a id="sym-840124"></a>

## SAvaRundownPageRemoteControlProps::~SAvaRundownPageRemoteControlProps

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 131 · function

```
SAvaRundownPageRemoteControlProps::~SAvaRundownPageRemoteControlProps()
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-840125"></a>

## SAvaRundownPageRemoteControlProps::UpdateDefaultValuesAndRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 135 · function

```
void SAvaRundownPageRemoteControlProps::UpdateDefaultValuesAndRefresh(const TArray<int32> & InSelectedPageIds)
```

AST · строки 135–150

```
137 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
139   Если (UAvaRundown* Rundown = RundownEditor->GetRundown())
141     Объявляет — using namespace UE::AvaRundownEditor::Utils;
142     Если (UpdateDefaultRemoteControlValues(Rundown, InSelectedPageIds) != EAvaPlayableRemoteControlChanges::None)
144       Вызывает RundownEditor->MarkAsModified()
149 Вызывает Refresh(InSelectedPageIds)
```

<a id="sym-840126"></a>

## SAvaRundownPageRemoteControlProps::OnGenerateControllerRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 152 · function

```
TSharedRef<ITableRow> SAvaRundownPageRemoteControlProps::OnGenerateControllerRow(TSharedPtr<FAvaRundownRCFieldItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 152–155

```
154 Возвращает InItem->CreateWidget(SharedThis(this), InOwnerTable)
```

<a id="sym-840127"></a>

## SAvaRundownPageRemoteControlProps::OnGetEntityChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 157 · function

```
void SAvaRundownPageRemoteControlProps::OnGetEntityChildren(TSharedPtr<FAvaRundownRCFieldItem> InItem,TArray<TSharedPtr<FAvaRundownRCFieldItem>> & OutChildren)
```

AST · строки 157–163

```
159 Если (InItem.IsValid())
161   Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-840128"></a>

## SAvaRundownPageRemoteControlProps::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 165 · function

```
void SAvaRundownPageRemoteControlProps::OnExpansionChanged(TSharedPtr<FAvaRundownRCFieldItem> InItem,bool bInIsExpanded)
```

AST · строки 165–179

```
167 Если (InItem.IsValid())
169   Объявляет — const FStringView Path = InItem->GetPath();
170   Если (bInIsExpanded)
172     Вызывает ExpandedPaths.Emplace(Path)
174   Иначе
176     Вызывает ExpandedPaths.RemoveByHash(GetTypeHash(Path), Path)
```

<a id="sym-840129"></a>

## SAvaRundownPageRemoteControlProps::UpdateItemExpansionsRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 181 · function

```
void SAvaRundownPageRemoteControlProps::UpdateItemExpansionsRecursive(TConstArrayView<TSharedPtr<FAvaRundownRCFieldItem>> InItems)
```

AST · строки 181–193

```
183 Перебор — for (const TSharedPtr<FAvaRundownRCFieldItem>& Item : InItems)
185   Если (Item.IsValid())
187     Объявляет — const FStringView Path = Item->GetPath();
188     Объявляет — const bool bShouldExpand = ExpandedPaths.ContainsByHash(GetTypeHash(Path), Path);
189     Вызывает FieldContainer->SetItemExpansion(Item, bShouldExpand)
190     Вызывает UpdateItemExpansionsRecursive(Item->GetChildren())
```

<a id="sym-840130"></a>

## SAvaRundownPageRemoteControlProps::RefreshTable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 195 · function

```
void SAvaRundownPageRemoteControlProps::RefreshTable(const TSet<FGuid> & InEntityIds)
```

AST · строки 195–211

```
197 Перебор — for (const TSharedPtr<FAvaRundownRCFieldItem>& PropertyItem : FieldItems)
199   Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = PropertyItem->GetEntity();
200   Если (Entity && (InEntityIds.IsEmpty() || InEntityIds.Contains(Entity->GetId())))
202     Объявляет — TSharedPtr<ITableRow> TableRow = FieldContainer->WidgetFromItem(PropertyItem);
204     Если (TableRow.IsValid())
206       Объявляет — const TSharedRef<SAvaRundownRCPropertyItemRow> ItemRow = StaticCastSharedRef<SAvaRundownRCPropertyItemRow>(TableRow.ToSharedRef());
207       Вызывает ItemRow->UpdateValue()
```

<a id="sym-840131"></a>

## SAvaRundownPageRemoteControlProps::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 213 · function

```
void SAvaRundownPageRemoteControlProps::Refresh(const TArray<int32> & InSelectedPageIds)
```

AST · строки 213–443

```
215 Если (!FieldContainer.IsValid())
217   Завершает вызов без значения
220 Объявляет — int32 PreviousPageId = ActivePageId;
221 Записывает в ActivePageId значение InSelectedPageIds.IsEmpty() ? FAvaRundownPage::InvalidPageId : InSelectedPageIds[0]
223 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
225   Объявляет — const UAvaRundown* Rundown = RundownEditor->GetRundown();
227   Если (IsValid(Rundown))
229     Вызывает ManagedInstances.Reset()
231     Если (FAvaRundownPage* ActivePage = GetActivePage())
233       Объявляет — using namespace UE::AvaRundownEditor::Utils;
236       Записывает в ManagedInstances значение IAvaMediaModule::Get().GetManagedInstanceCache().GetManagedInstancesForPage(Rundown, *ActivePage)
238       Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedInstances)
240         Вызывает BindRemoteControlDelegates(ManagedInstance ? ManagedInstance->GetRemoteControlPreset() : nullptr)
243       Если (!ManagedInstances.IsEmpty())
245         Объявляет — FAvaPlayableRemoteControlValues MergedDefaultRCValues;
246         Вызывает MergeDefaultRemoteControlValues(ManagedInstances, MergedDefaultRCValues)
249         Если (ActivePage->PruneRemoteControlValues(MergedDefaultRCValues) != EAvaPlayableRemoteControlChanges::None)
251           Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Log, "Page %d had stale values that where pruned.", ActivePage->GetPageId())
252           Вызывает RundownEditor->MarkAsModified()
255         Если (PreviousPageId != ActivePageId)
257           Объявляет — TSet<FSoftObjectPath> Assets;
258           Объявляет — const FAvaPlayableRemoteControlValues& Values = ActivePage->GetRemoteControlValues();
259           Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values.ControllerValues, Assets)
260           Вызывает FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(Values.EntityValues, Assets)
264           Перебор — for (FSoftObjectPath& Asset : Assets)
266             Вызывает Asset.TryLoad()
273   Операция — struct FAvaPropertyDetails { TSharedRef<FRemoteControlEntity> Entity; bool bEntityControlled; }
279   Объявляет — TArray<FAvaPropertyDetails> NewItems;
281   Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedInstances)
283     Объявляет — URemoteControlPreset* RemoteControlPreset = ManagedInstance ? ManagedInstance->GetRemoteControlPreset() : nullptr;
284     Если (!RemoteControlPreset)
286       Переходит к следующей итерации — continue;
289     Объявляет — const TArray<TWeakPtr<FRemoteControlEntity>> ExposedEntities = RemoteControlPreset->GetExposedEntities<FRemoteControlEntity>();
291     Объявляет — TArray<FAvaPropertyDetails> ItemsToAdd;
292     Вызывает ItemsToAdd.Reserve(ExposedEntities.Num())
294     Перебор — for (const TWeakPtr<FRemoteControlEntity>& EntityWeakPtr : ExposedEntities)
296       Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = EntityWeakPtr.Pin();
297       Если (!Entity.IsValid())
299         Переходит к следующей итерации — continue;
302       Объявляет — const UScriptStruct* EntityStruct = Entity->GetStruct();
303       Если (!EntityStruct || !EntityStruct->IsChildOf<FRemoteControlField>())
305         Переходит к следующей итерации — continue;
308       Объявляет — TSharedRef<FRemoteControlField> FieldEntity = StaticCastSharedRef<FRemoteControlField>(Entity.ToSharedRef());
310       Если (FieldEntity->FieldType == EExposedFieldType::Function)
312         Вызывает ItemsToAdd.Add({ FieldEntity, false })
314       Иначе
314         Если (FieldEntity->FieldType == EExposedFieldType::Property)
316           Объявляет — const FAvaPlayableRemoteControlValue* EntityValue = GetSelectedPageEntityValue(FieldEntity);
318           Если (!EntityValue)
321             Объявляет — const FAvaPlayableRemoteControlValue* const DefaultEntityValue = ManagedInstance->GetDefaultRemoteControlValues().GetEntityValue(FieldEntity->GetId());
323             Если (!DefaultEntityValue)
325               Объявляет — FString AccessError;
327               Если (!UE::AvaPlayableRemoteControl::HasReadAccess(FieldEntity, AccessError))
329                 Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Entity \"%ls\" (id:%ls) doesn't have a template default value. Reason: %ls.", *FieldEntity->GetLabel().ToString(), *FieldEntity->GetId().ToString(), *AccessError)
332               Иначе
334                 Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Entity \"%ls\" (id:%ls) doesn't have a template default value.", *FieldEntity->GetLabel().ToString(), *FieldEntity->GetId().ToString())
338               Переходит к следующей итерации — continue;
342             Вызывает ensure(DefaultEntityValue->bIsDefault == true)
346             Если (!SetSelectedPageEntityValue(FieldEntity, *DefaultEntityValue))
348               Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Entity \"%ls\" (id:%ls): failed to set value in currently selected page.", *FieldEntity->GetLabel().ToString(), *FieldEntity->GetId().ToString())
352             Записывает в EntityValue значение DefaultEntityValue
356           Объявляет — using namespace UE::AvaPlayableRemoteControl;
357           Если (const EAvaPlayableRemoteControlResult Result = SetValueOfEntity(FieldEntity, EntityValue->Value); Failed(Result))
359             Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Entity \"%ls\" (id:%ls): failed to set entity value: %ls.", *FieldEntity->GetLabel().ToString(), *FieldEntity->GetId().ToString(), *EnumToString(Result))
362             Переходит к следующей итерации — continue;
365           Объявляет — const bool bEntityControlled = ManagedInstance->GetRemoteControlPresetInfo().EntitiesControlledByController.Contains(FieldEntity->GetId());
367           Если (!bEntityControlled || bShowControlledProperties)
369             Вызывает ItemsToAdd.Add({ FieldEntity, bEntityControlled })
374     Объявляет — const TArray<FGuid>& DefaultGroupOrder = RemoteControlPreset->Layout.GetDefaultGroupOrder();
377     Вызывает ItemsToAdd.Sort( [&DefaultGroupOrder](const FAvaPropertyDetails& InLeftItem, const FAvaPropertyDetails& InRightItem) { const int32 LeftIndex = DefaultGroupOrder.IndexOfByKey(InLeftItem.Entity->GetId()); const int32 RightIndex = DefaultGroupOrder.IndexOfByKey(InRightItem.Entity->GetId()); return LeftIndex < RightIndex; })
385     Вызывает NewItems.Append(MoveTemp(ItemsToAdd))
388   Вызывает FieldContainer->RebuildList()
390   Объявляет — bool bRecreateList = NewItems.Num() != FieldItems.Num();
392   Если (!bRecreateList)
394     Цикл — for (int32 PropertyIdx = 0; PropertyIdx < NewItems.Num(); ++PropertyIdx)
396       Объявляет — const TSharedPtr<FAvaRundownRCFieldItem>& FieldItem = FieldItems[PropertyIdx];
397       Объявляет — const FAvaPropertyDetails& NewItem = NewItems[PropertyIdx];
399       Если (!FieldItem.IsValid())
401         Записывает в bRecreateList значение true
402         Выходит из ближайшего цикла или switch — break;
405       Объявляет — TSharedPtr<FRemoteControlEntity> FieldEntity = FieldItem->GetEntity();
406       Если (!FieldEntity.IsValid())
408         Записывает в bRecreateList значение true
409         Выходит из ближайшего цикла или switch — break;
412       Если (FieldEntity.Get() != NewItem.Entity.ToSharedPtr().Get())
414         Записывает в bRecreateList значение true
415         Выходит из ближайшего цикла или switch — break;
420   Если (!bRecreateList)
422     Вызывает RefreshTable()
423     Завершает вызов без значения
426   Вызывает FieldItems.Empty(NewItems.Num())
428   Объявляет — TSharedRef<SAvaRundownPageRemoteControlProps> This = SharedThis(this);
429   Перебор — for (const FAvaPropertyDetails& NewItem : NewItems)
431     Если (TSharedPtr<FAvaRundownRCFieldItem> Item = FAvaRundownRCFieldItem::CreateItem(This, NewItem.Entity, NewItem.bEntityControlled))
433       Вызывает FieldItems.Add(MoveTemp(Item))
437   Вызывает FieldItems.StableSort( [](const TSharedPtr<FAvaRundownRCFieldItem>& InItemA, const TSharedPtr<FAvaRundownRCFieldItem>& InItemB) { return InItemA->IsEntityControlled() < InItemB->IsEntityControlled(); })
```

<a id="sym-840132"></a>

## SAvaRundownPageRemoteControlProps::Refresh::__anon0cadead30202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 379 · function

```
SAvaRundownPageRemoteControlProps::Refresh::__anon0cadead30202(const FAvaPropertyDetails& InLeftItem, const FAvaPropertyDetails& InRightItem)
```

Лямбда AST · строки 379–383

```
378 Захват лямбды — [&DefaultGroupOrder]
380 Объявляет — const int32 LeftIndex = DefaultGroupOrder.IndexOfByKey(InLeftItem.Entity->GetId());
381 Объявляет — const int32 RightIndex = DefaultGroupOrder.IndexOfByKey(InRightItem.Entity->GetId());
382 Возвращает LeftIndex < RightIndex
```

<a id="sym-840133"></a>

## SAvaRundownPageRemoteControlProps::Refresh::__anon0cadead30302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 439 · function

```
SAvaRundownPageRemoteControlProps::Refresh::__anon0cadead30302(const TSharedPtr<FAvaRundownRCFieldItem>& InItemA, const TSharedPtr<FAvaRundownRCFieldItem>& InItemB)
```

Лямбда AST · строки 439–441

```
438 Захват лямбды — []
440 Возвращает InItemA->IsEntityControlled() < InItemB->IsEntityControlled()
```

<a id="sym-840134"></a>

## SAvaRundownPageRemoteControlProps::SetShowControlledProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 445 · function

```
void SAvaRundownPageRemoteControlProps::SetShowControlledProperties(bool bInShowControlledProperties)
```

AST · строки 445–449

```
447 Записывает в bShowControlledProperties значение bInShowControlledProperties
448 Вызывает Refresh({ActivePageId})
```

<a id="sym-840135"></a>

## SAvaRundownPageRemoteControlProps::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 451 · function

```
void SAvaRundownPageRemoteControlProps::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 451–470

```
455 Если (bRefreshRequested)
457   Перебор — for (FAvaRundownPageRCObject& PageRCObject : PageRCObjects)
459     Вызывает PageRCObject.CacheTreeNodes()
462   Объявляет — TSharedRef<SAvaRundownPageRemoteControlProps> This = SharedThis(this);
463   Перебор — for (const TSharedPtr<FAvaRundownRCFieldItem>& FieldItem : FieldItems)
465     Вызывает FieldItem->Refresh(This)
467   Вызывает UpdateItemExpansionsRecursive(FieldItems)
468   Записывает в bRefreshRequested значение false
```

<a id="sym-840136"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlExposedPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 475 · function

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlExposedPropertiesModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedProperties)
```

AST · строки 475–492

```
478 Если (!IsValid(InPreset) || !HasRemoteControlPreset(InPreset) || GIsTransacting)
480   Завершает вызов без значения
483 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
485   Если (SaveRemoteControlEntitiesToPage(InPreset, InModifiedProperties, RundownEditor->GetRundown(), ActivePageId))
487     Вызывает RundownEditor->MarkAsModified()
491 Вызывает RequestRefresh()
```

<a id="sym-840137"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 494 · function

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

AST · строки 494–517

```
497 Если (!IsValid(InPreset) || !HasRemoteControlPreset(InPreset) || GIsTransacting)
499   Завершает вызов без значения
502 Объявляет — TSet<FGuid> EntityIds;
503 Перебор — for (const FGuid& ControllerId : InModifiedControllerIds)
505   Вызывает UE::RCCustomControllers::GetEntitiesControlledByController(InPreset, InPreset->GetController(ControllerId), EntityIds)
510 Вызывает RefreshTable(EntityIds)
514 Вызывает OnRemoteControlExposedPropertiesModified(InPreset, EntityIds)
516 Вызывает RequestRefresh()
```

<a id="sym-840138"></a>

## SAvaRundownPageRemoteControlProps::OnPostPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 519 · function

```
void SAvaRundownPageRemoteControlProps::OnPostPropertyChanged(FProperty * InPropertyThatChanged)
```

AST · строки 519–540

```
522 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedInstances)
524   Если (URemoteControlPreset* Preset = ManagedInstance ? ManagedInstance->GetRemoteControlPreset() : nullptr)
526     Перебор — for (const TWeakPtr<FRemoteControlProperty>& ExposedPropertyWeak : Preset->GetExposedEntities<FRemoteControlProperty>())
528       Если (const TSharedPtr<FRemoteControlProperty> ExposedProperty = ExposedPropertyWeak.Pin())
530         Если (ExposedProperty->GetProperty() == InPropertyThatChanged)
532           Вызывает OnRemoteControlExposedPropertiesModified(Preset, {ExposedProperty->GetId()})
539 Вызывает RequestRefresh()
```

<a id="sym-840139"></a>

## SAvaRundownPageRemoteControlProps::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 542 · function

```
void SAvaRundownPageRemoteControlProps::RequestRefresh()
```

AST · строки 542–549

```
544 Если (FieldContainer.IsValid())
546   Вызывает FieldContainer->RequestTreeRefresh()
548 Записывает в bRefreshRequested значение true
```

<a id="sym-840140"></a>

## SAvaRundownPageRemoteControlProps::BindRemoteControlDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 551 · function

```
void SAvaRundownPageRemoteControlProps::BindRemoteControlDelegates(URemoteControlPreset * InPreset)
```

AST · строки 551–580

```
553 Если (IsValid(InPreset))
555   Если (!InPreset->OnEntityExposed().IsBoundToObject(this))
557     Вызывает InPreset->OnEntityExposed().AddSP(this, &SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesExposed)
560   Если (!InPreset->OnEntityUnexposed().IsBoundToObject(this))
562     Вызывает InPreset->OnEntityUnexposed().AddSP(this, &SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUnexposed)
565   Если (!InPreset->OnEntitiesUpdated().IsBoundToObject(this))
567     Вызывает InPreset->OnEntitiesUpdated().AddSP(this, &SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUpdated)
570   Если (!InPreset->OnExposedPropertiesModified().IsBoundToObject(this))
572     Вызывает InPreset->OnExposedPropertiesModified().AddSP(this, &SAvaRundownPageRemoteControlProps::OnRemoteControlExposedPropertiesModified)
575   Если (!InPreset->OnControllerModified().IsBoundToObject(this))
577     Вызывает InPreset->OnControllerModified().AddSP(this, &SAvaRundownPageRemoteControlProps::OnRemoteControlControllerModified)
```

<a id="sym-840141"></a>

## SAvaRundownPageRemoteControlProps::HasRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 582 · function

```
bool SAvaRundownPageRemoteControlProps::HasRemoteControlPreset(const URemoteControlPreset * InPreset) const
```

AST · строки 582–592

```
584 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : ManagedInstances)
586   Если (ManagedInstance && ManagedInstance->GetRemoteControlPreset() == InPreset)
588     Возвращает true
591 Возвращает false
```

<a id="sym-840142"></a>

## SAvaRundownPageRemoteControlProps::GetActivePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 594 · function

```
FAvaRundownPage * SAvaRundownPageRemoteControlProps::GetActivePage() const
```

AST · строки 594–611

```
596 Если (ActivePageId == FAvaRundownPage::InvalidPageId)
598   Возвращает nullptr
601 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
603   Если (RundownEditor->IsRundownValid())
605     Объявляет — FAvaRundownPage& Page = RundownEditor->GetRundown()->GetPage(ActivePageId);
606     Возвращает Page.IsValidPage() ? &Page : nullptr
610 Возвращает nullptr
```

<a id="sym-840143"></a>

## SAvaRundownPageRemoteControlProps::GetSelectedPageEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 613 · function

```
const FAvaPlayableRemoteControlValue * SAvaRundownPageRemoteControlProps::GetSelectedPageEntityValue(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity) const
```

AST · строки 613–624

```
615 Если (InRemoteControlEntity.IsValid())
617   Если (const FAvaRundownPage* Page = GetActivePage())
619     Возвращает Page->GetRemoteControlEntityValue(InRemoteControlEntity->GetId())
623 Возвращает nullptr
```

<a id="sym-840144"></a>

## SAvaRundownPageRemoteControlProps::SetSelectedPageEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 626 · function

```
bool SAvaRundownPageRemoteControlProps::SetSelectedPageEntityValue(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const FAvaPlayableRemoteControlValue & InValue) const
```

AST · строки 626–642

```
628 Если (InRemoteControlEntity.IsValid())
630   Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
632     Если (RundownEditor->IsRundownValid())
635       Объявляет — UAvaRundown* Rundown = RundownEditor->GetRundown();
636       Возвращает Rundown->SetRemoteControlEntityValue(ActivePageId, InRemoteControlEntity->GetId(), InValue)
641 Возвращает false
```

<a id="sym-840145"></a>

## SAvaRundownPageRemoteControlProps::GetSelectedPropertyItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 644 · function

```
const TArray<TSharedPtr<FAvaRundownRCFieldItem>> SAvaRundownPageRemoteControlProps::GetSelectedPropertyItems() const
```

Возвращает результат FieldContainer->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает FieldContainer->GetSelectedItems()
```

<a id="sym-840146"></a>

## SAvaRundownPageRemoteControlProps::SaveRemoteControlEntitiesToPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 649 · function

```
bool SAvaRundownPageRemoteControlProps::SaveRemoteControlEntitiesToPage(const URemoteControlPreset * InPreset,const TSet<FGuid> & InPropertyIds,UAvaRundown * InRundown,int32 InPageId)
```

AST · строки 649–692

```
651 Объявляет — using namespace UE::AvaPlayableRemoteControl;
653 Если (!IsValid(InPreset) || InPageId == FAvaRundownPage::InvalidPageId || !InRundown)
655   Возвращает false
658 Объявляет — const FAvaRundownPage& Page = InRundown->GetPage(InPageId);
660 Объявляет — bool bModified = false;
662 Перебор — for (const FGuid& Id : InPropertyIds)
664   Если (const TSharedPtr<const FRemoteControlEntity> Entity = InPreset->GetExposedEntity<const FRemoteControlEntity>(Id).Pin())
666     Объявляет — FAvaPlayableRemoteControlValue EntityValue;
668     Если (const EAvaPlayableRemoteControlResult Result = GetValueOfEntity(Entity, EntityValue.Value); Failed(Result))
670       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Unable to get value of entity \"%ls\": %ls", *Entity->GetLabel().ToString(), *EnumToString(Result))
672       Переходит к следующей итерации — continue;
675     Объявляет — const FAvaPlayableRemoteControlValue* StoredEntityValue = Page.GetRemoteControlEntityValue(Entity->GetId());
677     Если (StoredEntityValue && StoredEntityValue->IsSameValueAs(EntityValue))
679       Переходит к следующей итерации — continue;
682     Если (!InRundown->SetRemoteControlEntityValue(InPageId, Entity->GetId(), EntityValue))
684       Вызывает UE_LOGF(LogAvaPlayableRemoteControl, Error, "Unable to set page entity value for: \"%ls\"", *Entity->GetLabel().ToString())
685       Переходит к следующей итерации — continue;
688     Записывает в bModified значение true
691 Возвращает bModified
```

<a id="sym-840147"></a>

## SAvaRundownPageRemoteControlProps::GetNotifyHook

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 694 · function

```
TSharedPtr<FAvaRundownPageRCPropsNotifyHook> SAvaRundownPageRemoteControlProps::GetNotifyHook() const
```

AST · строки 694–697

```
696 Возвращает NotifyHook
```

<a id="sym-840148"></a>

## SAvaRundownPageRemoteControlProps::FindOrAddPageRCObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 699 · function

```
FAvaRundownPageRCObject & SAvaRundownPageRemoteControlProps::FindOrAddPageRCObject(UObject * InObject)
```

Границы Ctags · строки 699–711

```
701 Объявляет — bool bIsAlreadyInSet;
702 Объявляет — FAvaRundownPageRCObject& PageRCObject = PageRCObjects.FindOrAdd(FAvaRundownPageRCObject(InObject), &bIsAlreadyInSet);
705 Если (!bIsAlreadyInSet)
707   Вызывает PageRCObject.Initialize(NotifyHook.Get())
710 Возвращает PageRCObject
```

<a id="sym-840149"></a>

## SAvaRundownPageRemoteControlProps::GetContextMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.cpp, строка 713 · function

```
TSharedPtr<SWidget> SAvaRundownPageRemoteControlProps::GetContextMenuContent()
```

AST · строки 713–721

```
715 Объявляет — TArray<TSharedPtr<FAvaRundownRCFieldItem>> SelectedItems = GetSelectedPropertyItems();
716 Если (SelectedItems.Num() > 0)
718   Возвращает ContextMenu->GeneratePageContextMenuWidget(RundownEditorWeak, *GetActivePage(), SharedThis(this))
720 Возвращает SNullWidget::NullWidget
```

<a id="sym-840150"></a>

## FAvaRundownPageRCPropsNotifyHook::~FAvaRundownPageRCPropsNotifyHook

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 57 · prototype

```
FAvaRundownPageRCPropsNotifyHook::~FAvaRundownPageRCPropsNotifyHook()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-840151"></a>

## SAvaRundownPageRemoteControlProps::GetHeaderRowExtensionDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 69 · function

```
FAvaRundownRCPropertyHeaderRowExtensionDelegate & SAvaRundownPageRemoteControlProps::GetHeaderRowExtensionDelegate()
```

Границы Ctags · строки 69–69

```
69 Возвращает HeaderRowExtensionDelegate
```

<a id="sym-840152"></a>

## SAvaRundownPageRemoteControlProps::GetTableRowExtensionDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 70 · prototype

```
TArray<FAvaRundownRCPropertyTableRowExtensionDelegate> & SAvaRundownPageRemoteControlProps::GetTableRowExtensionDelegates(FName InExtensionName)
```

[Разбор связанной реализации](symbols-0841.md#sym-840118)

<a id="sym-840153"></a>

## SAvaRundownPageRemoteControlProps::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 72 · function

```
SAvaRundownPageRemoteControlProps::SLATE_BEGIN_ARGS(SAvaRundownPageRemoteControlProps)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-840154"></a>

## SAvaRundownPageRemoteControlProps::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 73 · prototype

```
SAvaRundownPageRemoteControlProps::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840155"></a>

## SAvaRundownPageRemoteControlProps::UpdateDefaultValuesAndRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 79 · prototype

```
void SAvaRundownPageRemoteControlProps::UpdateDefaultValuesAndRefresh(const TArray<int32> & InSelectedPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840125)

Комментарий исходника

```
Update the current page's remote control values from the defaults then refresh the widget.
```

<a id="sym-840156"></a>

## SAvaRundownPageRemoteControlProps::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 82 · prototype

```
void SAvaRundownPageRemoteControlProps::Refresh(const TArray<int32> & InSelectedPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840131)

Комментарий исходника

```
Refreshes the content of this widget.
```

<a id="sym-840157"></a>

## SAvaRundownPageRemoteControlProps::SetShowControlledProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 85 · prototype

```
void SAvaRundownPageRemoteControlProps::SetShowControlledProperties(bool bInShowControlledProperties)
```

[Разбор связанной реализации](symbols-0841.md#sym-840134)

Комментарий исходника

```
Sets the visibility on the properties that are set by controllers
```

<a id="sym-840158"></a>

## SAvaRundownPageRemoteControlProps::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 88 · prototype

```
void SAvaRundownPageRemoteControlProps::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0841.md#sym-840135)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-840159"></a>

## SAvaRundownPageRemoteControlProps::GetSelectedPropertyItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 91 · prototype

```
const TArray<TSharedPtr<FAvaRundownRCFieldItem>> SAvaRundownPageRemoteControlProps::GetSelectedPropertyItems() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840145)

<a id="sym-840160"></a>

## SAvaRundownPageRemoteControlProps::GetNotifyHook

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 93 · prototype

```
TSharedPtr<FAvaRundownPageRCPropsNotifyHook> SAvaRundownPageRemoteControlProps::GetNotifyHook() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840147)

<a id="sym-840161"></a>

## SAvaRundownPageRemoteControlProps::FindOrAddPageRCObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 95 · prototype

```
FAvaRundownPageRCObject & SAvaRundownPageRemoteControlProps::FindOrAddPageRCObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0841.md#sym-840148)

<a id="sym-840162"></a>

## SAvaRundownPageRemoteControlProps::SaveRemoteControlEntitiesToPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 104 · prototype

```
bool SAvaRundownPageRemoteControlProps::SaveRemoteControlEntitiesToPage(const URemoteControlPreset * InPreset,const TSet<FGuid> & InEntityIds,UAvaRundown * InRundown,int32 InPageId)
```

[Разбор связанной реализации](symbols-0841.md#sym-840146)

Комментарий исходника

```
Utility to save the given Preset's Entities to the given page's property.
@param InPreset Source Preset the entity values are read from.
@param InEntityIds Set of entity ids to read from the given preset and save to the given page.
@param InRundown Rundown.
@param InPageId Page Id to save the value to.
```

<a id="sym-840163"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesExposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 110 · function

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesExposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 110–110

```
110 Вызывает UpdateDefaultValuesAndRefresh({GetActivePageId()})
```

<a id="sym-840164"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUnexposed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 111 · function

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUnexposed(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 111–111

```
111 Вызывает UpdateDefaultValuesAndRefresh({GetActivePageId()})
```

<a id="sym-840165"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 112 · function

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlEntitiesUpdated(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedEntities)
```

AST · строки 112–112

```
112 Вызывает UpdateDefaultValuesAndRefresh({GetActivePageId()})
```

<a id="sym-840166"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlExposedPropertiesModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 113 · prototype

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlExposedPropertiesModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedProperties)
```

[Разбор связанной реализации](symbols-0841.md#sym-840136)

<a id="sym-840167"></a>

## SAvaRundownPageRemoteControlProps::OnRemoteControlControllerModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 114 · prototype

```
void SAvaRundownPageRemoteControlProps::OnRemoteControlControllerModified(URemoteControlPreset * InPreset,const TSet<FGuid> & InModifiedControllerIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840137)

<a id="sym-840168"></a>

## SAvaRundownPageRemoteControlProps::OnPostPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 116 · prototype

```
void SAvaRundownPageRemoteControlProps::OnPostPropertyChanged(FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0841.md#sym-840138)

<a id="sym-840169"></a>

## SAvaRundownPageRemoteControlProps::RequestRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 118 · prototype

```
void SAvaRundownPageRemoteControlProps::RequestRefresh()
```

[Разбор связанной реализации](symbols-0841.md#sym-840139)

<a id="sym-840170"></a>

## SAvaRundownPageRemoteControlProps::BindRemoteControlDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 120 · prototype

```
void SAvaRundownPageRemoteControlProps::BindRemoteControlDelegates(URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0841.md#sym-840140)

<a id="sym-840171"></a>

## SAvaRundownPageRemoteControlProps::HasRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 122 · prototype

```
bool SAvaRundownPageRemoteControlProps::HasRemoteControlPreset(const URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840141)

<a id="sym-840172"></a>

## SAvaRundownPageRemoteControlProps::GetActivePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 125 · prototype

```
FAvaRundownPage * SAvaRundownPageRemoteControlProps::GetActivePage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840142)

Комментарий исходника

```
Returns the currently selected page if 1 page is currently selected, returns nullptr otherwise.
```

<a id="sym-840173"></a>

## SAvaRundownPageRemoteControlProps::GetActivePageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 128 · function

```
int32 SAvaRundownPageRemoteControlProps::GetActivePageId() const
```

AST · строки 128–128

```
128 Возвращает ActivePageId
```

<a id="sym-840174"></a>

## SAvaRundownPageRemoteControlProps::GetSelectedPageEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 134 · prototype

```
const FAvaPlayableRemoteControlValue * SAvaRundownPageRemoteControlProps::GetSelectedPageEntityValue(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840143)

Комментарий исходника

```
Get Selected Page's entity value corresponding to the given entity (using entity Id to match).
@return pointer to page's entity value, null if not found.
```

<a id="sym-840175"></a>

## SAvaRundownPageRemoteControlProps::SetSelectedPageEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 140 · prototype

```
bool SAvaRundownPageRemoteControlProps::SetSelectedPageEntityValue(const TSharedPtr<FRemoteControlEntity> & InRemoteControlEntity,const FAvaPlayableRemoteControlValue & InValue) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840144)

Комментарий исходника

```
Set (or add) Selected Page's entity value corresponding to the given entity (using entity Id to match).
@return true if it succeeded, false otherwise.
```

<a id="sym-840176"></a>

## SAvaRundownPageRemoteControlProps::OnGenerateControllerRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 142 · prototype

```
TSharedRef<ITableRow> SAvaRundownPageRemoteControlProps::OnGenerateControllerRow(TSharedPtr<FAvaRundownRCFieldItem> InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0841.md#sym-840126)

<a id="sym-840177"></a>

## SAvaRundownPageRemoteControlProps::OnGetEntityChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 144 · prototype

```
void SAvaRundownPageRemoteControlProps::OnGetEntityChildren(TSharedPtr<FAvaRundownRCFieldItem> InItem,TArray<TSharedPtr<FAvaRundownRCFieldItem>> & OutChildren)
```

[Разбор связанной реализации](symbols-0841.md#sym-840127)

<a id="sym-840178"></a>

## SAvaRundownPageRemoteControlProps::OnExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 146 · prototype

```
void SAvaRundownPageRemoteControlProps::OnExpansionChanged(TSharedPtr<FAvaRundownRCFieldItem> InItem,bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0841.md#sym-840128)

<a id="sym-840179"></a>

## SAvaRundownPageRemoteControlProps::UpdateItemExpansionsRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 148 · prototype

```
void SAvaRundownPageRemoteControlProps::UpdateItemExpansionsRecursive(TConstArrayView<TSharedPtr<FAvaRundownRCFieldItem>> InItems)
```

[Разбор связанной реализации](symbols-0841.md#sym-840129)

<a id="sym-840180"></a>

## SAvaRundownPageRemoteControlProps::RefreshTable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 150 · prototype

```
void SAvaRundownPageRemoteControlProps::RefreshTable(const TSet<FGuid> & InEntityIds=TSet<FGuid> ())
```

[Разбор связанной реализации](symbols-0841.md#sym-840130)

<a id="sym-840181"></a>

## SAvaRundownPageRemoteControlProps::GetContextMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownPageRemoteControlProps.h, строка 152 · prototype

```
TSharedPtr<SWidget> SAvaRundownPageRemoteControlProps::GetContextMenuContent()
```

[Разбор связанной реализации](symbols-0841.md#sym-840149)

<a id="sym-840182"></a>

## SAvaRundownRCPropertyItemRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 19 · function

```
void SAvaRundownRCPropertyItemRow::Construct(const FArguments & InArgs,TSharedRef<SAvaRundownPageRemoteControlProps> InPropertyPanel,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<const FAvaRundownRCFieldItem> & InRowItem)
```

AST · строки 19–27

```
21 Записывает в FieldItemWeak значение InRowItem
22 Записывает в PropertyPanelWeak значение InPropertyPanel
23 Записывает в NotifyHook значение InPropertyPanel->GetNotifyHook()
24 Записывает в ValueContainer значение nullptr
26 Вызывает SMultiColumnTableRow<TSharedPtr<FAvaRundownRCFieldItem>>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-840183"></a>

## SAvaRundownRCPropertyItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 29 · function

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 29–81

```
31 Объявляет — TSharedPtr<const FAvaRundownRCFieldItem> ItemPtr = FieldItemWeak.Pin();
33 Если (ItemPtr.IsValid())
35   Если (InColumnName == SAvaRundownPageRemoteControlProps::PropertyColumnName)
37     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) .ShouldDrawWires(true) ] + SHorizontalBox::Slot() [ CreateName() ]
50   Иначе
50     Если (InColumnName == SAvaRundownPageRemoteControlProps::ValueColumnName)
52       Возвращает SAssignNew(ValueContainer, SBox) .MinDesiredHeight(26.f) [ CreateValue() ]
58     Иначе
60       Объявляет — TSharedPtr<SAvaRundownPageRemoteControlProps> PropertyPanel = PropertyPanelWeak.Pin();
62       Если (PropertyPanel.IsValid())
64         Объявляет — TSharedPtr<SWidget> Cell = nullptr;
65         Объявляет — const TArray<FAvaRundownRCPropertyTableRowExtensionDelegate>& TableRowExtensionDelegates = PropertyPanel->GetTableRowExtensionDelegates(InColumnName);
67         Перебор — for (const FAvaRundownRCPropertyTableRowExtensionDelegate& TableRowExtensionDelegate : TableRowExtensionDelegates)
69           Вызывает TableRowExtensionDelegate.ExecuteIfBound(PropertyPanel.ToSharedRef(), ItemPtr.ToSharedRef(), Cell)
72         Если (Cell.IsValid())
74           Возвращает Cell.ToSharedRef()
80 Возвращает SNullWidget::NullWidget
```

<a id="sym-840184"></a>

## SAvaRundownRCPropertyItemRow::UpdateValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 83 · function

```
void SAvaRundownRCPropertyItemRow::UpdateValue()
```

AST · строки 83–89

```
85 Если (ValueContainer.IsValid())
87   Вызывает ValueContainer->SetContent(CreateValue())
```

<a id="sym-840185"></a>

## SAvaRundownRCPropertyItemRow::CreateName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 91 · function

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::CreateName()
```

AST · строки 91–115

```
93 Объявляет — TSharedPtr<const FAvaRundownRCFieldItem> FieldItem = FieldItemWeak.Pin();
94 Если (!FieldItem.IsValid())
96   Возвращает SNullWidget::NullWidget
99 Объявляет — const FNodeWidgets& NodeWidgets = FieldItem->GetNodeWidgets();
101 Объявляет — TSharedPtr<SWidget> NameWidget = NodeWidgets.NameWidget;
102 Если (!NameWidget.IsValid())
104   Возвращает SNullWidget::NullWidget
107 Вызывает NameWidget->SetToolTipText(TAttribute<FText>::CreateSP(this, &SAvaRundownRCPropertyItemRow::GetPropertyTooltipText))
109 Возвращает SNew(SBox) .HAlign(NodeWidgets.NameWidgetLayoutData.HorizontalAlignment) .VAlign(NodeWidgets.NameWidgetLayoutData.VerticalAlignment) [ NameWidget.ToSharedRef() ]
```

<a id="sym-840186"></a>

## SAvaRundownRCPropertyItemRow::CreateValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 117 · function

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::CreateValue()
```

AST · строки 117–153

```
119 Объявляет — TSharedPtr<const FAvaRundownRCFieldItem> FieldItem = FieldItemWeak.Pin();
120 Если (!FieldItem.IsValid())
122   Возвращает SNullWidget::NullWidget
125 Объявляет — const FNodeWidgets& NodeWidgets = FieldItem->GetNodeWidgets();
126 Если (!NodeWidgets.ValueWidget.IsValid())
128   Возвращает SNullWidget::NullWidget
131 Объявляет — TSharedRef<SHorizontalBox> ValueRow = SNew(SHorizontalBox);
133 Операция — ValueRow->AddSlot() .HAlign(NodeWidgets.ValueWidgetLayoutData.HorizontalAlignment) .VAlign(NodeWidgets.ValueWidgetLayoutData.VerticalAlignment) [ NodeWidgets.ValueWidget.ToSharedRef() ]
140 Если (FieldItem->IsEntityControlled())
142   Вызывает ValueRow->SetEnabled(false)
143   Операция — ValueRow->AddSlot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("Controlled", "(Controlled)")) ]
152 Возвращает ValueRow
```

<a id="sym-840187"></a>

## SAvaRundownRCPropertyItemRow::GetPropertyTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.cpp, строка 155 · function

```
FText SAvaRundownRCPropertyItemRow::GetPropertyTooltipText() const
```

AST · строки 155–205

```
157 Объявляет — TSharedPtr<const FAvaRundownRCFieldItem> ItemPtr = FieldItemWeak.Pin();
159 Объявляет — FText OwnerText = LOCTEXT("InvalidOwnerText", "(Invalid)");
160 Объявляет — FText SubobjectPathText = LOCTEXT("InvalidSubobjectPathText", "(Invalid)");
162 Объявляет — const TSharedPtr<FRemoteControlEntity> Entity = ItemPtr ? ItemPtr->GetEntity() : nullptr;
163 Если (Entity.IsValid())
165   Объявляет — const FString BindingPath = Entity->GetLastBindingPath().ToString();
167   Объявляет — FName OwnerName;
168   Если (UObject* Object = Entity->GetBoundObject())
170     Если (AActor* OwnerActor = Object->GetTypedOuter<AActor>())
172       Записывает в OwnerText значение FText::FromString(OwnerActor->GetActorLabel())
173       Записывает в OwnerName значение OwnerActor->GetFName()
175     Иначе
175       Если (AActor* Actor = Cast<AActor>(Object))
177         Записывает в OwnerText значение FText::FromString(Actor->GetActorLabel())
178         Записывает в OwnerName значение Object->GetFName()
180       Иначе
182         Записывает в OwnerText значение FText::FromString(Object->GetName())
183         Записывает в OwnerName значение Object->GetFName()
186   Иначе
188     Объявляет — static const FString PersistentLevelString = TEXT(":PersistentLevel.");
189     Объявляет — const int32 PersistentLevelIndex = BindingPath.Find(PersistentLevelString);
190     Если (PersistentLevelIndex != INDEX_NONE)
192       Записывает в OwnerText значение FText::FromName(OwnerName)
193       Записывает в OwnerName значение *BindingPath.RightChop(PersistentLevelIndex + PersistentLevelString.Len())
197   Объявляет — const int32 OwnerNameIndex = BindingPath.Find(OwnerName.ToString() + TEXT("."));
198   Если (OwnerNameIndex != INDEX_NONE)
200     Записывает в SubobjectPathText значение FText::FromString(*BindingPath.RightChop(OwnerNameIndex + OwnerName.GetStringLength() + 1))
204 Возвращает FText::Format(LOCTEXT("PropertyTooltipText", "Owner: {0}\nSubobjectPath: {1}"), OwnerText, SubobjectPathText)
```

<a id="sym-840188"></a>

## SAvaRundownRCPropertyItemRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 18 · function

```
SAvaRundownRCPropertyItemRow::SLATE_BEGIN_ARGS(SAvaRundownRCPropertyItemRow)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-840189"></a>

## SAvaRundownRCPropertyItemRow::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 19 · prototype

```
SAvaRundownRCPropertyItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840190"></a>

## SAvaRundownRCPropertyItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 24 · prototype

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0841.md#sym-840183)

<a id="sym-840191"></a>

## SAvaRundownRCPropertyItemRow::UpdateValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 26 · prototype

```
void SAvaRundownRCPropertyItemRow::UpdateValue()
```

[Разбор связанной реализации](symbols-0841.md#sym-840184)

<a id="sym-840192"></a>

## SAvaRundownRCPropertyItemRow::CreateName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 29 · prototype

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::CreateName()
```

[Разбор связанной реализации](symbols-0841.md#sym-840185)

<a id="sym-840193"></a>

## SAvaRundownRCPropertyItemRow::CreateValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 31 · prototype

```
TSharedRef<SWidget> SAvaRundownRCPropertyItemRow::CreateValue()
```

[Разбор связанной реализации](symbols-0841.md#sym-840186)

<a id="sym-840194"></a>

## SAvaRundownRCPropertyItemRow::GetPropertyTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Properties/SAvaRundownRCPropertyItemRow.h, строка 33 · prototype

```
FText SAvaRundownRCPropertyItemRow::GetPropertyTooltipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840187)

<a id="sym-840195"></a>

## UE::AvaMedia::RundownEditor::Private::ShouldPageDetailsShowProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 32 · function

```
bool UE::AvaMedia::RundownEditor::Private::ShouldPageDetailsShowProperties()
```

AST · строки 32–36

```
34 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
35 Возвращает RundownEditorSettings && RundownEditorSettings->bPageDetailsShowProperties
```

<a id="sym-840196"></a>

## SAvaRundownPageDetails::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 39 · function

```
void SAvaRundownPageDetails::Construct(const FArguments & InArgs,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 39–210

```
41 Записывает в RundownEditorWeak значение InRundownEditor
42 Записывает в ActivePageId значение FAvaRundownPage::InvalidPageId
44 Вызывает InRundownEditor->GetOnPageEvent().AddSP(this, &SAvaRundownPageDetails::OnPageEvent)
45 Вызывает IAvaMediaModule::Get().GetManagedInstanceCache().OnEntryInvalidated.AddSP(this, &SAvaRundownPageDetails::OnManagedInstanceCacheEntryInvalidated)
47 Объявляет — UAvaRundown* const Rundown = InRundownEditor->GetRundown();
48 Если (IsValid(Rundown))
50   Вызывает Rundown->GetOnPagesChanged().AddSP(this, &SAvaRundownPageDetails::OnPagesChanged)
51   Вызывает Rundown->GetOnPageListChanged().AddSP(this, &SAvaRundownPageDetails::OnPageListChanged)
54 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
56 Объявляет — FDetailsViewArgs DetailsViewArgs;
57 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
58 Записывает в DetailsViewArgs.bHideSelectionTip значение true
59 Записывает в DetailsViewArgs.bShowOptions значение false
60 Записывает в DetailsViewArgs.bAllowSearch значение false
61 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
63 Записывает в PageDetailView значение EditModule.CreateDetailView(DetailsViewArgs)
64 Вызывает PageDetailView->OnFinishedChangingProperties().AddSP(this, &SAvaRundownPageDetails::OnFinishedChangingPageDetailProperties)
66 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(10.f, 10.f, 10.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .MaxWidth(75.f) [ SNew(STextBlock) .Text(LOCTEXT("PageId", "Page Id")) .MinDesiredWidth(75.f) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) .MaxWidth(70.f) [ SNew(SEditableTextBox) .HintText(LOCTEXT("PageIdHint", "Page Id")) .OnTextCommitted(this, &SAvaRundownPageDetails::OnPageIdCommitted) .Text(this, &SAvaRundownPageDetails::GetPageId) .IsEnabled(this, &SAvaRundownPageDetails::HasSelectedPage) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DuplicatePageTooltip", "DuplicatePage")) .OnClicked(this, &SAvaRundownPageDetails::DuplicateSelectedPage) .IsEnabled(this, &SAvaRundownPageDetails::HasSelectedPage) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Duplicate")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(10.f, 3.f, 10.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .MaxWidth(75.f) [ SNew(STextBlock) .Text(LOCTEXT("PageName", "Page Name")) .MinDesiredWidth(75.f) ] + SHorizontalBox::Slot() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f, 0.f, 0.f) [ SNew(SEditableTextBox) .HintText(LOCTEXT("PageNameHint", "Page Name")) .OnTextChanged(this, &SAvaRundownPageDetails::OnPageNameChanged) .Text(this, &SAvaRundownPageDetails::GetPageDescription) .IsEnabled(this, &SAvaRundownPageDetails::HasSelectedPage) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(10.f, 10.f, 10.f, 0.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Info")) ] + SHorizontalBox::Slot() .Padding(10, 0, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("PerformanceTip_Desc", "Close Page Details during in-editor playback to improve performance.\n(Does not affect remote playback or playback in another process)")) .Font(FAppStyle::GetFontStyle("NormalFontItalic")) ] ] // Controllers + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) [ SAssignNew(RCControllerPanel, SAvaRundownRCControllerPanel, InRundownEditor) ] // Exposed Properties + SVerticalBox::Slot() .Padding(FMargin(0.f, 10.f, 0.f, 0.f)) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(5.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .OnClicked(this, &SAvaRundownPageDetails::ToggleExposedPropertiesVisibility) .ToolTipText(LOCTEXT("VisibilityButtonToolTip", "Toggle Exposed Properties Visibility")) .Content() [ SNew(SImage) .Image(this, &SAvaRundownPageDetails::GetExposedPropertiesVisibilityBrush) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(5.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("Properties", "Properties")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(RemoteControlProps, SAvaRundownPageRemoteControlProps, SharedThis(this), InRundownEditor) ] // Page Data View + SVerticalBox::Slot() .AutoHeight() [ PageDetailView.ToSharedRef() ] ] ]
```

<a id="sym-840197"></a>

## SAvaRundownPageDetails::~SAvaRundownPageDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 212 · function

```
SAvaRundownPageDetails::~SAvaRundownPageDetails()
```

AST · строки 212–229

```
214 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
216   Вызывает RundownEditor->GetOnPageEvent().RemoveAll(this)
217   Объявляет — UAvaRundown* const Rundown = RundownEditor->GetRundown();
218   Если (IsValid(Rundown))
220     Вызывает Rundown->GetOnPagesChanged().RemoveAll(this)
221     Вызывает Rundown->GetOnPageListChanged().RemoveAll(this)
225 Если (IAvaMediaModule::IsModuleLoaded() && IAvaMediaModule::Get().IsManagedInstanceCacheAvailable())
227   Вызывает IAvaMediaModule::Get().GetManagedInstanceCache().OnEntryInvalidated.RemoveAll(this)
```

<a id="sym-840198"></a>

## SAvaRundownPageDetails::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 231 · function

```
void SAvaRundownPageDetails::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

AST · строки 231–249

```
233 Объявляет — bool bRefreshPanels = false;
234 Если (InPageEvent == UE::AvaRundown::EPageEvent::SelectionChanged || InPageEvent == UE::AvaRundown::EPageEvent::ReimportRequest)
236   Объявляет — const int32 PreviousActivePageId = ActivePageId;
237   Записывает в ActivePageId значение InSelectedPageIds.IsEmpty() ? FAvaRundownPage::InvalidPageId : InSelectedPageIds[0]
240   Записывает в bRefreshPanels значение ActivePageId != PreviousActivePageId || InPageEvent == UE::AvaRundown::EPageEvent::ReimportRequest
243 Если (bRefreshPanels)
245   Вызывает RemoteControlProps->Refresh(InSelectedPageIds)
246   Вызывает RCControllerPanel->Refresh(InSelectedPageIds)
247   Вызывает RefreshPageDetailView()
```

<a id="sym-840199"></a>

## SAvaRundownPageDetails::RefreshPageDetailView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 251 · function

```
void SAvaRundownPageDetails::RefreshPageDetailView()
```

AST · строки 251–272

```
253 Объявляет — const FRundownContext RundownContext = GetRundownContext();
254 Если (RundownContext.IsValid())
256   Объявляет — const FAvaRundownPage& ActivePage = RundownContext.GetRundown()->GetPage(ActivePageId);
257   Если (ActivePage.IsValidPage())
259     Если (!CurrentPageDetailViewData.IsValid())
261       Вызывает CurrentPageDetailViewData.Reset(NewObject<UAvaRundownPageDetailView>())
263     Записывает в CurrentPageDetailViewData->Commands значение ActivePage.GetInstancedCommands()
264     Вызывает PageDetailView->SetObject(CurrentPageDetailViewData.Get())
265     Записывает в CurrentPageDetailViewPageId значение ActivePageId
266     Завершает вызов без значения
270 Объявляет — const TArray<UObject*> SelectedObjects;
271 Вызывает PageDetailView->SetObjects(SelectedObjects)
```

<a id="sym-840200"></a>

## SAvaRundownPageDetails::OnManagedInstanceCacheEntryInvalidated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 274 · function

```
void SAvaRundownPageDetails::OnManagedInstanceCacheEntryInvalidated(const FSoftObjectPath & InAssetPath)
```

AST · строки 274–291

```
276 Если (!bRefreshSelectedPageQueued)
278   Объявляет — const FRundownContext RundownContext = GetRundownContext();
279   Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
280   Если (SelectedPage.IsValidPage())
282     Если (SelectedPage.GetAssetPath(RundownContext.GetRundown()) == InAssetPath)
287       Вызывает QueueUpdateAndRefreshSelectedPage()
```

<a id="sym-840201"></a>

## SAvaRundownPageDetails::OnFinishedChangingPageDetailProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 293 · function

```
void SAvaRundownPageDetails::OnFinishedChangingPageDetailProperties(const FPropertyChangedEvent & InChangedProperty)
```

AST · строки 293–312

```
296 Объявляет — const FRundownContext RundownContext = GetRundownContext();
297 Если (RundownContext.IsValid() && CurrentPageDetailViewPageId != FAvaRundownPage::InvalidPageId && CurrentPageDetailViewData.IsValid())
299   Объявляет — FAvaRundownPage& Page = RundownContext.GetRundown()->GetPage(CurrentPageDetailViewPageId);
300   Если (Page.IsValidPage())
302     Вызывает RundownContext.GetRundown()->Modify()
303     Вызывает Page.SetInstancedCommands(CurrentPageDetailViewData->Commands)
304     Вызывает RundownContext.GetRundown()->GetOnPagesChanged().Broadcast(RundownContext.GetRundown(), Page, EAvaRundownPageChanges::Commands)
305     Если (RCControllerPanel)
308       Вызывает RCControllerPanel->UpdatePageSummary(/*bInForceUpdate*/ true)
```

<a id="sym-840202"></a>

## SAvaRundownPageDetails::ToggleExposedPropertiesVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 314 · function

```
FReply SAvaRundownPageDetails::ToggleExposedPropertiesVisibility()
```

AST · строки 314–323

```
316 Если (UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::GetMutable())
318   Записывает в RundownEditorSettings->bPageDetailsShowProperties значение !RundownEditorSettings->bPageDetailsShowProperties
319   Вызывает RundownEditorSettings->SaveConfig()
320   Вызывает RemoteControlProps->SetShowControlledProperties(RundownEditorSettings->bPageDetailsShowProperties)
322 Возвращает FReply::Handled()
```

<a id="sym-840203"></a>

## SAvaRundownPageDetails::GetExposedPropertiesVisibilityBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 325 · function

```
const FSlateBrush * SAvaRundownPageDetails::GetExposedPropertiesVisibilityBrush() const
```

AST · строки 325–335

```
327 Если (UE::AvaMedia::RundownEditor::Private::ShouldPageDetailsShowProperties())
329   Возвращает FAppStyle::GetBrush(TEXT("Level.VisibleHighlightIcon16x"))
331 Иначе
333   Возвращает FAppStyle::GetBrush(TEXT("Level.NotVisibleHighlightIcon16x"))
```

<a id="sym-840204"></a>

## SAvaRundownPageDetails::FRundownContext::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 337 · function

```
bool SAvaRundownPageDetails::FRundownContext::IsValid() const
```

Границы Ctags · строки 337–340

```
339 Возвращает RundownEditor && RundownEditor->IsRundownValid()
```

<a id="sym-840205"></a>

## SAvaRundownPageDetails::FRundownContext::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 342 · function

```
UAvaRundown * SAvaRundownPageDetails::FRundownContext::GetRundown() const
```

Границы Ctags · строки 342–345

```
344 Возвращает IsValid() ? RundownEditor->GetRundown() : nullptr
```

<a id="sym-840206"></a>

## SAvaRundownPageDetails::GetRundownContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 347 · function

```
SAvaRundownPageDetails::FRundownContext SAvaRundownPageDetails::GetRundownContext() const
```

AST · строки 347–352

```
349 Объявляет — FRundownContext RundownContext;
350 Записывает в RundownContext.RundownEditor значение RundownEditorWeak.Pin()
351 Возвращает RundownContext
```

<a id="sym-840207"></a>

## SAvaRundownPageDetails::GetSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 354 · function

```
const FAvaRundownPage & SAvaRundownPageDetails::GetSelectedPage(const FRundownContext & InRundownContext) const
```

Границы Ctags · строки 354–362

```
356 Если (HasSelectedPage() && InRundownContext.IsValid())
358   Возвращает InRundownContext.GetRundown()->GetPage(ActivePageId)
361 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840208"></a>

## SAvaRundownPageDetails::GetMutableSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 364 · function

```
FAvaRundownPage & SAvaRundownPageDetails::GetMutableSelectedPage(const FRundownContext & InRundownContext) const
```

Границы Ctags · строки 364–372

```
366 Если (HasSelectedPage() && InRundownContext.IsValid())
368   Возвращает InRundownContext.GetRundown()->GetPage(ActivePageId)
371 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840209"></a>

## SAvaRundownPageDetails::QueueRefreshSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 374 · function

```
void SAvaRundownPageDetails::QueueRefreshSelectedPage()
```

AST · строки 374–395

```
376 Если (bRefreshSelectedPageQueued)
378   Завершает вызов без значения
380 Записывает в bRefreshSelectedPageQueued значение true
382 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { const FRundownContext RundownContext = GetRundownContext(); const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext); if (SelectedPage.IsValidPage()) { RemoteControlProps->Refresh({SelectedPage.GetPageId()}); RCControllerPanel->Refresh({SelectedPage.GetPageId()}); RefreshPageDetailView(); } bRefreshSelectedPageQueued = false; return false; }))
```

<a id="sym-840210"></a>

## SAvaRundownPageDetails::QueueRefreshSelectedPage::__anonde6d63800102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 383 · function

```
SAvaRundownPageDetails::QueueRefreshSelectedPage::__anonde6d63800102(float)
```

Лямбда AST · строки 383–394

```
382 Захват лямбды — [this]
384 Объявляет — const FRundownContext RundownContext = GetRundownContext();
385 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
386 Если (SelectedPage.IsValidPage())
388   Вызывает RemoteControlProps->Refresh({SelectedPage.GetPageId()})
389   Вызывает RCControllerPanel->Refresh({SelectedPage.GetPageId()})
390   Вызывает RefreshPageDetailView()
392 Записывает в bRefreshSelectedPageQueued значение false
393 Возвращает false
```

<a id="sym-840211"></a>

## SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 397 · function

```
void SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage()
```

AST · строки 397–418

```
399 Если (bUpdateAndRefreshSelectedPageQueued)
401   Завершает вызов без значения
403 Записывает в bUpdateAndRefreshSelectedPageQueued значение true
405 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSPLambda(this, [this](float) { const FRundownContext RundownContext = GetRundownContext(); const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext); if (SelectedPage.IsValidPage()) { RemoteControlProps->UpdateDefaultValuesAndRefresh({SelectedPage.GetPageId()}); RCControllerPanel->Refresh({SelectedPage.GetPageId()}); RefreshPageDetailView(); } bUpdateAndRefreshSelectedPageQueued = true; return false; }))
```

<a id="sym-840212"></a>

## SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage::__anonde6d63800202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 406 · function

```
SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage::__anonde6d63800202(float)
```

Лямбда AST · строки 406–417

```
405 Захват лямбды — [this]
407 Объявляет — const FRundownContext RundownContext = GetRundownContext();
408 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
409 Если (SelectedPage.IsValidPage())
411   Вызывает RemoteControlProps->UpdateDefaultValuesAndRefresh({SelectedPage.GetPageId()})
412   Вызывает RCControllerPanel->Refresh({SelectedPage.GetPageId()})
413   Вызывает RefreshPageDetailView()
415 Записывает в bUpdateAndRefreshSelectedPageQueued значение true
416 Возвращает false
```

<a id="sym-840213"></a>

## SAvaRundownPageDetails::HasSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 420 · function

```
bool SAvaRundownPageDetails::HasSelectedPage() const
```

AST · строки 420–428

```
422 Если (ActivePageId == FAvaRundownPage::InvalidPageId)
424   Возвращает false
427 Возвращает RundownEditorWeak.IsValid()
```

<a id="sym-840214"></a>

## SAvaRundownPageDetails::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 430 · function

```
FText SAvaRundownPageDetails::GetPageId() const
```

AST · строки 430–441

```
432 Объявляет — const FRundownContext RundownContext = GetRundownContext();
433 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
435 Если (SelectedPage.IsValidPage())
437   Возвращает FText::AsNumber(SelectedPage.GetPageId(), &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions)
440 Возвращает FText::GetEmpty()
```

<a id="sym-840215"></a>

## SAvaRundownPageDetails::OnPageIdCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 443 · function

```
void SAvaRundownPageDetails::OnPageIdCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 443–492

```
445 Выбор ветви — switch (InCommitType)
447   Ветка ETextCommit::OnEnter
448   Ветка ETextCommit::OnUserMovedFocus
449     Выходит из ближайшего цикла или switch — break;
451   Ветка ETextCommit::Default
452   Ветка ETextCommit::OnCleared
453   Ветка default
454     Завершает вызов без значения
457 Если (!InNewText.IsNumeric())
459   Завершает вызов без значения
462 Объявляет — const FRundownContext RundownContext = GetRundownContext();
464 Если (!RundownContext.IsValid())
466   Завершает вызов без значения
469 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
471 Если (!SelectedPage.IsValidPage())
473   Завершает вызов без значения
476 Объявляет — const int32 NewId = FCString::Atoi(*InNewText.ToString());
478 Если (NewId == SelectedPage.GetPageId())
480   Завершает вызов без значения
483 Если (RundownContext.GetRundown()->RenumberPageId(SelectedPage.GetPageId(), NewId))
485   Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> PageList = RundownContext.RundownEditor->GetActiveListWidget();
487   Если (PageList.IsValid())
489     Вызывает PageList->SelectPage(NewId)
```

<a id="sym-840216"></a>

## SAvaRundownPageDetails::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 494 · function

```
FText SAvaRundownPageDetails::GetPageDescription() const
```

AST · строки 494–505

```
496 Объявляет — const FRundownContext RundownContext = GetRundownContext();
497 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
499 Если (SelectedPage.IsValidPage())
501   Возвращает SelectedPage.GetPageDescription()
504 Возвращает FText::GetEmpty()
```

<a id="sym-840217"></a>

## SAvaRundownPageDetails::OnPageNameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 507 · function

```
void SAvaRundownPageDetails::OnPageNameChanged(const FText & InNewText)
```

AST · строки 507–521

```
509 Объявляет — const FRundownContext RundownContext = GetRundownContext();
510 Объявляет — FAvaRundownPage& SelectedPage = GetMutableSelectedPage(RundownContext);
512 Если (SelectedPage.IsValidPage())
514   Вызывает SelectedPage.SetPageFriendlyName(InNewText)
516   Если (UAvaRundown* Rundown = RundownContext.GetRundown())
518     Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, SelectedPage, EAvaRundownPageChanges::FriendlyName)
```

<a id="sym-840218"></a>

## SAvaRundownPageDetails::DuplicateSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 523 · function

```
FReply SAvaRundownPageDetails::DuplicateSelectedPage()
```

AST · строки 523–551

```
525 Объявляет — const FRundownContext RundownContext = GetRundownContext();
526 Если (!RundownContext.IsValid())
528   Возвращает FReply::Unhandled()
531 Объявляет — const FAvaRundownPage& SelectedPage = GetSelectedPage(RundownContext);
533 Если (!SelectedPage.IsValidPage())
535   Возвращает FReply::Unhandled()
538 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> PageList = RundownContext.RundownEditor->GetActiveListWidget();
540 Если (!PageList.IsValid())
542   Возвращает FReply::Unhandled()
545 Объявляет — const TArray<int32> SelectedPages = PageList->GetSelectedPageIds();
546 Вызывает PageList->SelectPage(SelectedPage.GetPageId())
547 Вызывает PageList->DuplicateSelectedPages()
548 Вызывает PageList->SelectPages(SelectedPages)
550 Возвращает FReply::Handled()
```

<a id="sym-840219"></a>

## SAvaRundownPageDetails::OnPagesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 553 · function

```
void SAvaRundownPageDetails::OnPagesChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const EAvaRundownPageChanges InChanges)
```

AST · строки 553–562

```
557 Если (!FSlateApplication::Get().GetMouseCaptureWindow() && InPage.GetPageId() == ActivePageId)
560   Вызывает QueueRefreshSelectedPage()
```

<a id="sym-840220"></a>

## SAvaRundownPageDetails::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.cpp, строка 564 · function

```
void SAvaRundownPageDetails::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

AST · строки 564–571

```
567 Если (InParams.AffectedPages.Contains(ActivePageId) && EnumHasAnyFlags(InParams.ChangeType, EAvaRundownPageListChange::RemovedPages))
569   Вызывает OnPageEvent({}, UE::AvaRundown::EPageEvent::SelectionChanged)
```

<a id="sym-840221"></a>

## SAvaRundownPageDetails::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 28 · function

```
SAvaRundownPageDetails::SLATE_BEGIN_ARGS(SAvaRundownPageDetails)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-840222"></a>

## SAvaRundownPageDetails::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 29 · prototype

```
SAvaRundownPageDetails::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840223"></a>

## SAvaRundownPageDetails::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 36 · prototype

```
void SAvaRundownPageDetails::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840198)

<a id="sym-840224"></a>

## SAvaRundownPageDetails::OnManagedInstanceCacheEntryInvalidated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 37 · prototype

```
void SAvaRundownPageDetails::OnManagedInstanceCacheEntryInvalidated(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0841.md#sym-840200)

<a id="sym-840225"></a>

## SAvaRundownPageDetails::RefreshSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 39 · function

```
void SAvaRundownPageDetails::RefreshSelectedPage()
```

Передаёт управление QueueRefreshSelectedPage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает QueueRefreshSelectedPage()
```

<a id="sym-840226"></a>

## SAvaRundownPageDetails::OnFinishedChangingPageDetailProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 45 · prototype

```
void SAvaRundownPageDetails::OnFinishedChangingPageDetailProperties(const FPropertyChangedEvent & InChangedProperty)
```

[Разбор связанной реализации](symbols-0841.md#sym-840201)

<a id="sym-840227"></a>

## SAvaRundownPageDetails::ToggleExposedPropertiesVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 47 · prototype

```
FReply SAvaRundownPageDetails::ToggleExposedPropertiesVisibility()
```

[Разбор связанной реализации](symbols-0841.md#sym-840202)

<a id="sym-840228"></a>

## SAvaRundownPageDetails::GetExposedPropertiesVisibilityBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 49 · prototype

```
const FSlateBrush * SAvaRundownPageDetails::GetExposedPropertiesVisibilityBrush() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840203)

<a id="sym-840229"></a>

## SAvaRundownPageDetails::FRundownContext::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 54 · prototype

```
bool SAvaRundownPageDetails::FRundownContext::IsValid() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840204)

<a id="sym-840230"></a>

## SAvaRundownPageDetails::FRundownContext::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 55 · prototype

```
UAvaRundown * SAvaRundownPageDetails::FRundownContext::GetRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840205)

<a id="sym-840231"></a>

## SAvaRundownPageDetails::GetRundownContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 59 · prototype

```
FRundownContext SAvaRundownPageDetails::GetRundownContext() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840206)

<a id="sym-840232"></a>

## SAvaRundownPageDetails::GetSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 61 · prototype

```
const FAvaRundownPage & SAvaRundownPageDetails::GetSelectedPage(const FRundownContext & InRundownContext) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840207)

<a id="sym-840233"></a>

## SAvaRundownPageDetails::GetMutableSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 62 · prototype

```
FAvaRundownPage & SAvaRundownPageDetails::GetMutableSelectedPage(const FRundownContext & InRundownContext) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840208)

<a id="sym-840234"></a>

## SAvaRundownPageDetails::QueueRefreshSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 64 · prototype

```
void SAvaRundownPageDetails::QueueRefreshSelectedPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840209)

<a id="sym-840235"></a>

## SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 65 · prototype

```
void SAvaRundownPageDetails::QueueUpdateAndRefreshSelectedPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840211)

<a id="sym-840236"></a>

## SAvaRundownPageDetails::RefreshPageDetailView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 66 · prototype

```
void SAvaRundownPageDetails::RefreshPageDetailView()
```

[Разбор связанной реализации](symbols-0841.md#sym-840199)

<a id="sym-840237"></a>

## SAvaRundownPageDetails::HasSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 68 · prototype

```
bool SAvaRundownPageDetails::HasSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840213)

<a id="sym-840238"></a>

## SAvaRundownPageDetails::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 70 · prototype

```
FText SAvaRundownPageDetails::GetPageId() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840214)

<a id="sym-840239"></a>

## SAvaRundownPageDetails::OnPageIdCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 73 · prototype

```
void SAvaRundownPageDetails::OnPageIdCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840215)

Комментарий исходника

```
Only update page id on commit.
```

<a id="sym-840240"></a>

## SAvaRundownPageDetails::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 75 · prototype

```
FText SAvaRundownPageDetails::GetPageDescription() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840216)

<a id="sym-840241"></a>

## SAvaRundownPageDetails::OnPageNameChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 78 · prototype

```
void SAvaRundownPageDetails::OnPageNameChanged(const FText & InNewText)
```

[Разбор связанной реализации](symbols-0841.md#sym-840217)

Комментарий исходника

```
Update page name live.
```

<a id="sym-840242"></a>

## SAvaRundownPageDetails::DuplicateSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 80 · prototype

```
FReply SAvaRundownPageDetails::DuplicateSelectedPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840218)

<a id="sym-840243"></a>

## SAvaRundownPageDetails::OnPagesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 82 · prototype

```
void SAvaRundownPageDetails::OnPagesChanged(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,const EAvaRundownPageChanges InChanges)
```

[Разбор связанной реализации](symbols-0841.md#sym-840219)

<a id="sym-840244"></a>

## SAvaRundownPageDetails::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/SAvaRundownPageDetails.h, строка 83 · prototype

```
void SAvaRundownPageDetails::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

[Разбор связанной реализации](symbols-0841.md#sym-840220)

<a id="sym-840245"></a>

## FAvaRundownFilterChannelExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.cpp, строка 14 · function

```
FName FAvaRundownFilterChannelExpressionFactory::GetFilterIdentifier() const
```

AST · строки 14–18

```
16 Объявляет — using namespace UE::AvaMediaEditor::Expression::Channel::Private;
17 Возвращает KeyName
```

<a id="sym-840246"></a>

## FAvaRundownFilterChannelExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.cpp, строка 20 · function

```
bool FAvaRundownFilterChannelExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 20–23

```
22 Возвращает InArgs.ValueToCheck.CompareName(InItem.GetChannelName(), InArgs.ComparisonMode)
```

<a id="sym-840247"></a>

## FAvaRundownFilterChannelExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.cpp, строка 25 · function

```
bool FAvaRundownFilterChannelExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 25–32

```
27 Объявляет — const bool bIsEqualityOperation = InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual;
30 Возвращает bIsEqualityOperation && InRundownSearchListType == EAvaRundownSearchListType::Instanced
```

<a id="sym-840248"></a>

## FAvaRundownFilterChannelExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterChannelExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840245)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840249"></a>

## FAvaRundownFilterChannelExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterChannelExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840246)

<a id="sym-840250"></a>

## FAvaRundownFilterChannelExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterChannelExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterChannelExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840247)

<a id="sym-840251"></a>

## FAvaRundownFilterComboPageExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterComboPageExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::ComboPage::Private;
16 Возвращает KeyName
```

<a id="sym-840252"></a>

## FAvaRundownFilterComboPageExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterComboPageExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–30

```
21 Если (InArgs.ItemRundown)
23   Объявляет — const FAvaRundownPage& TemplatePage = InItem.ResolveTemplate(InArgs.ItemRundown);
24   Объявляет — const bool bIsPageComboTemplate = TemplatePage.IsComboTemplate();
25   Объявляет — const bool bDisplayComboTemplate = InArgs.ValueToCheck.CompareName(NAME_TRUE, InArgs.ComparisonMode);
26   Возвращает bDisplayComboTemplate ? bIsPageComboTemplate : !bIsPageComboTemplate
29 Возвращает true
```

<a id="sym-840253"></a>

## FAvaRundownFilterComboPageExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.cpp, строка 32 · function

```
bool FAvaRundownFilterComboPageExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InPlaylistSearchListType) const
```

AST · строки 32–35

```
34 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-840254"></a>

## FAvaRundownFilterComboPageExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterComboPageExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840251)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840255"></a>

## FAvaRundownFilterComboPageExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterComboPageExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840252)

<a id="sym-840256"></a>

## FAvaRundownFilterComboPageExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterComboPageExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterComboPageExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InPlaylistSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840253)

<a id="sym-840257"></a>

## FAvaRundownFilterIdExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterIdExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::Id::Private;
16 Возвращает KeyName
```

<a id="sym-840258"></a>

## FAvaRundownFilterIdExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterIdExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–27

```
21 Объявляет — const FTextFilterString FilterString = FString::FromInt(InItem.GetPageId());
22 Если (FilterString.CanCompareNumeric(InArgs.ValueToCheck))
24   Возвращает FilterString.CompareNumeric(InArgs.ValueToCheck, InArgs.ComparisonOperation)
26 Возвращает false
```

<a id="sym-840259"></a>

## FAvaRundownFilterIdExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.cpp, строка 29 · function

```
bool FAvaRundownFilterIdExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-840260"></a>

## FAvaRundownFilterIdExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterIdExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840257)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840261"></a>

## FAvaRundownFilterIdExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterIdExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840258)

<a id="sym-840262"></a>

## FAvaRundownFilterIdExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterIdExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterIdExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840259)

<a id="sym-840263"></a>

## FAvaRundownFilterNameExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterNameExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::Name::Private;
16 Возвращает KeyName
```

<a id="sym-840264"></a>

## FAvaRundownFilterNameExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterNameExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–23

```
21 Объявляет — const FName Name = FName(InItem.GetPageDescription().ToString());
22 Возвращает InArgs.ValueToCheck.CompareName(Name, InArgs.ComparisonMode)
```

<a id="sym-840265"></a>

## FAvaRundownFilterNameExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.cpp, строка 25 · function

```
bool FAvaRundownFilterNameExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 25–28

```
27 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-840266"></a>

## FAvaRundownFilterNameExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterNameExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840263)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840267"></a>

## FAvaRundownFilterNameExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterNameExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840264)

<a id="sym-840268"></a>

## FAvaRundownFilterNameExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterNameExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterNameExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840265)

<a id="sym-840269"></a>

## FAvaRundownFilterPathExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterPathExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::Path::Private;
16 Возвращает KeyName
```

<a id="sym-840270"></a>

## FAvaRundownFilterPathExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterPathExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–27

```
21 Если (!InArgs.ItemRundown)
23   Возвращает false
25 Объявляет — const FName AssetPath = FName(InItem.GetAssetPath(InArgs.ItemRundown).GetAssetPathString());
26 Возвращает InArgs.ValueToCheck.CompareName(AssetPath, InArgs.ComparisonMode)
```

<a id="sym-840271"></a>

## FAvaRundownFilterPathExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.cpp, строка 29 · function

```
bool FAvaRundownFilterPathExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 29–32

```
31 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-840272"></a>

## FAvaRundownFilterPathExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterPathExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840269)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840273"></a>

## FAvaRundownFilterPathExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterPathExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840270)

<a id="sym-840274"></a>

## FAvaRundownFilterPathExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterPathExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterPathExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840271)

<a id="sym-840275"></a>

## FAvaRundownFilterStatusExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterStatusExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::Status::Private;
16 Возвращает KeyName
```

<a id="sym-840276"></a>

## FAvaRundownFilterStatusExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterStatusExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–35

```
21 Если (!InArgs.ItemRundown)
23   Возвращает false
25 Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = InItem.GetPageContextualStatuses(InArgs.ItemRundown);
26 Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
28   Объявляет — const FName StatusName = StaticEnum<EAvaRundownPageStatus>()->GetNameByValue(static_cast<int32>(Status.Status));
29   Если (InArgs.ValueToCheck.CompareName(StatusName, InArgs.ComparisonMode))
31     Возвращает true
34 Возвращает false
```

<a id="sym-840277"></a>

## FAvaRundownFilterStatusExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.cpp, строка 37 · function

```
bool FAvaRundownFilterStatusExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 37–40

```
39 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-840278"></a>

## FAvaRundownFilterStatusExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterStatusExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840275)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840279"></a>

## FAvaRundownFilterStatusExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterStatusExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840276)

<a id="sym-840280"></a>

## FAvaRundownFilterStatusExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterStatusExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterStatusExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840277)

<a id="sym-840281"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.cpp, строка 13 · function

```
FName FAvaRundownFilterTransitionLayerExpressionFactory::GetFilterIdentifier() const
```

AST · строки 13–17

```
15 Объявляет — using namespace UE::AvaMediaEditor::Expression::Layer::Private;
16 Возвращает KeyName
```

<a id="sym-840282"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.cpp, строка 19 · function

```
bool FAvaRundownFilterTransitionLayerExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 19–26

```
21 Если (!InArgs.ItemRundown)
23   Возвращает false
25 Возвращает InArgs.ValueToCheck.CompareFString(InItem.GetTransitionLayer(InArgs.ItemRundown).ToString().ToUpper(), InArgs.ComparisonMode)
```

<a id="sym-840283"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.cpp, строка 28 · function

```
bool FAvaRundownFilterTransitionLayerExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 28–31

```
30 Возвращает InComparisonOperation == ETextFilterComparisonOperation::Equal || InComparisonOperation == ETextFilterComparisonOperation::NotEqual
```

<a id="sym-840284"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterTransitionLayerExpressionFactory::GetFilterIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840281)

Комментарий исходника

```
~ Begin IAvaFilterExpressionFactory interface
```

<a id="sym-840285"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.h, строка 12 · prototype

```
bool FAvaRundownFilterTransitionLayerExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840282)

<a id="sym-840286"></a>

## FAvaRundownFilterTransitionLayerExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/AvaRundownFilterTransitionLayerExpressionFactory.h, строка 13 · prototype

```
bool FAvaRundownFilterTransitionLayerExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840283)

<a id="sym-840287"></a>

## IAvaRundownFilterExpressionFactory::~IAvaRundownFilterExpressionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterExpressionFactory.h, строка 36 · function

```
IAvaRundownFilterExpressionFactory::~IAvaRundownFilterExpressionFactory()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-840288"></a>

## IAvaRundownFilterExpressionFactory::GetFilterIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterExpressionFactory.h, строка 39 · prototype

```
FName IAvaRundownFilterExpressionFactory::GetFilterIdentifier() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840289"></a>

## IAvaRundownFilterExpressionFactory::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterExpressionFactory.h, строка 52 · function

```
TSharedRef<InRundownFilterExpressionFactoryType> IAvaRundownFilterExpressionFactory::MakeInstance(InArgsType &&...InArgs)
```

AST · строки 52–55

```
54 Возвращает MakeShared<InRundownFilterExpressionFactoryType>(Forward<InArgsType>(InArgs)...)
```

<a id="sym-840290"></a>

## IAvaRundownFilterExpressionFactory::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterExpressionFactory.h, строка 63 · prototype

```
bool IAvaRundownFilterExpressionFactory::FilterExpression(const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840291"></a>

## IAvaRundownFilterExpressionFactory::SupportsComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterExpressionFactory.h, строка 71 · prototype

```
bool IAvaRundownFilterExpressionFactory::SupportsComparisonOperation(ETextFilterComparisonOperation InComparisonOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840292"></a>

## IAvaRundownFilterSuggestionFactory::~IAvaRundownFilterSuggestionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 39 · function

```
IAvaRundownFilterSuggestionFactory::~IAvaRundownFilterSuggestionFactory()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-840293"></a>

## IAvaRundownFilterSuggestionFactory::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 52 · function

```
TSharedRef<InRundownSuggestionFactoryType> IAvaRundownFilterSuggestionFactory::MakeInstance(InArgsType &&...InArgs)
```

AST · строки 52–55

```
54 Возвращает MakeShared<InRundownSuggestionFactoryType>(Forward<InArgsType>(InArgs)...)
```

<a id="sym-840294"></a>

## IAvaRundownFilterSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 58 · prototype

```
FName IAvaRundownFilterSuggestionFactory::GetSuggestionIdentifier() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840295"></a>

## IAvaRundownFilterSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 61 · prototype

```
bool IAvaRundownFilterSuggestionFactory::IsSimpleSuggestion() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840296"></a>

## IAvaRundownFilterSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 66 · prototype

```
void IAvaRundownFilterSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840297"></a>

## IAvaRundownFilterSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Filters/IAvaRundownFilterSuggestionFactory.h, строка 73 · prototype

```
bool IAvaRundownFilterSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840298"></a>

## FAvaRundownFilterChannelSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.cpp, строка 17 · function

```
FName FAvaRundownFilterChannelSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 17–21

```
19 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Channel::Private;
20 Возвращает KeyName
```

<a id="sym-840299"></a>

## FAvaRundownFilterChannelSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.cpp, строка 23 · function

```
void FAvaRundownFilterChannelSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 23–41

```
25 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Channel::Private;
27 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(InPayload->Rundown, InPayload->ItemPageId);
28 Если (PageItem.IsValidPage())
30   Объявляет — const FString ChannelName = PageItem.GetChannelName().ToString();
32   Объявляет — FString ChannelNameSuggestion = FString::Printf(TEXT("Channel=%s"), *ChannelName);
33   Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || ChannelNameSuggestion.Contains(InPayload->FilterValue);
35   Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(ChannelNameSuggestion))
37     Вызывает InPayload->FilterCache.Add(ChannelNameSuggestion)
38     Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(ChannelNameSuggestion), FText::FromString(ChannelName), CategoryLabel})
```

<a id="sym-840300"></a>

## FAvaRundownFilterChannelSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.cpp, строка 43 · function

```
bool FAvaRundownFilterChannelSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор == для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::Instanced.

AST · строки 43–46

```
45 Возвращает InSuggestionType == EAvaRundownSearchListType::Instanced
```

<a id="sym-840301"></a>

## FAvaRundownFilterChannelSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterChannelSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840298)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840302"></a>

## FAvaRundownFilterChannelSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterChannelSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-840303"></a>

## FAvaRundownFilterChannelSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterChannelSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840299)

<a id="sym-840304"></a>

## FAvaRundownFilterChannelSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterChannelSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterChannelSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840300)

<a id="sym-840305"></a>

## FAvaRundownFilterComboPageSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.cpp, строка 20 · function

```
FName FAvaRundownFilterComboPageSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 20–24

```
22 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::ComboPage::Private;
23 Возвращает KeyName
```

<a id="sym-840306"></a>

## FAvaRundownFilterComboPageSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.cpp, строка 26 · function

```
void FAvaRundownFilterComboPageSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 26–42

```
28 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::ComboPage::Private;
30 Объявляет — const bool bIsFilterValueValidTrue = InPayload->FilterValue.IsEmpty() || TrueSuggestion.Contains(InPayload->FilterValue);
31 Если (bIsFilterValueValidTrue && !InPayload->FilterCache.Contains(TrueSuggestion))
33   Вызывает InPayload->FilterCache.Add(TrueSuggestion)
34   Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{TrueSuggestion, TrueDisplayName, CategoryLabel})
36 Объявляет — const bool bIsFilterValueValidFalse = InPayload->FilterValue.IsEmpty() || FalseSuggestion.Contains(InPayload->FilterValue);
37 Если (bIsFilterValueValidFalse && !InPayload->FilterCache.Contains(FalseSuggestion))
39   Вызывает InPayload->FilterCache.Add(FalseSuggestion)
40   Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{FalseSuggestion, FalseDisplayName, CategoryLabel})
```

<a id="sym-840307"></a>

## FAvaRundownFilterComboPageSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.cpp, строка 44 · function

```
bool FAvaRundownFilterComboPageSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 44–47

```
46 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840308"></a>

## FAvaRundownFilterComboPageSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterComboPageSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840305)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840309"></a>

## FAvaRundownFilterComboPageSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterComboPageSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-840310"></a>

## FAvaRundownFilterComboPageSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterComboPageSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840306)

<a id="sym-840311"></a>

## FAvaRundownFilterComboPageSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterComboPageSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterComboPageSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840307)

<a id="sym-840312"></a>

## FAvaRundownFilterIdSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.cpp, строка 18 · function

```
FName FAvaRundownFilterIdSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 18–22

```
20 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Id::Private;
21 Возвращает KeyName
```

<a id="sym-840313"></a>

## FAvaRundownFilterIdSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.cpp, строка 24 · function

```
void FAvaRundownFilterIdSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 24–34

```
26 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Id::Private;
28 Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || Suggestion.Contains(InPayload->FilterValue);
29 Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(Suggestion))
31   Вызывает InPayload->FilterCache.Add(Suggestion)
32   Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{Suggestion, DisplayName, CategoryLabel})
```

<a id="sym-840314"></a>

## FAvaRundownFilterIdSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.cpp, строка 36 · function

```
bool FAvaRundownFilterIdSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 36–39

```
38 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840315"></a>

## FAvaRundownFilterIdSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterIdSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840312)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840316"></a>

## FAvaRundownFilterIdSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterIdSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–12

```
12 Возвращает true
```

<a id="sym-840317"></a>

## FAvaRundownFilterIdSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterIdSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840313)

<a id="sym-840318"></a>

## FAvaRundownFilterIdSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterIdSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterIdSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840314)

<a id="sym-840319"></a>

## FAvaRundownFilterNameSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.cpp, строка 17 · function

```
FName FAvaRundownFilterNameSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 17–21

```
19 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Name::Private;
20 Возвращает KeyName
```

<a id="sym-840320"></a>

## FAvaRundownFilterNameSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.cpp, строка 23 · function

```
void FAvaRundownFilterNameSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 23–45

```
25 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Name::Private;
27 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(InPayload->Rundown, InPayload->ItemPageId);
28 Если (PageItem.IsValidPage())
30   Объявляет — const FText PageText = PageItem.GetPageDescription();
32   Объявляет — FString PageName = TEXT("\"");
33   Обновляет PageName операцией += с PageItem.GetPageDescription().ToString()
34   Вызывает PageName.Append(TEXT("\""))
36   Объявляет — FString NameSuggestion = FString::Printf(TEXT("Name=%s"), *PageName);
37   Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || NameSuggestion.Contains(InPayload->FilterValue);
39   Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(NameSuggestion))
41     Вызывает InPayload->FilterCache.Add(NameSuggestion)
42     Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(NameSuggestion), PageText, CategoryLabel})
```

<a id="sym-840321"></a>

## FAvaRundownFilterNameSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.cpp, строка 47 · function

```
bool FAvaRundownFilterNameSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 47–50

```
49 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840322"></a>

## FAvaRundownFilterNameSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterNameSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840319)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840323"></a>

## FAvaRundownFilterNameSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterNameSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-840324"></a>

## FAvaRundownFilterNameSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterNameSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840320)

<a id="sym-840325"></a>

## FAvaRundownFilterNameSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterNameSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterNameSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840321)

<a id="sym-840326"></a>

## FAvaRundownFilterPathSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.cpp, строка 17 · function

```
FName FAvaRundownFilterPathSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 17–21

```
19 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Path::Private;
20 Возвращает KeyName
```

<a id="sym-840327"></a>

## FAvaRundownFilterPathSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.cpp, строка 23 · function

```
void FAvaRundownFilterPathSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 23–41

```
25 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Path::Private;
27 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(InPayload->Rundown, InPayload->ItemPageId);
28 Если (PageItem.IsValidPage())
30   Объявляет — const FString AssetName = PageItem.GetAssetPath(InPayload->Rundown).GetAssetName();
32   Объявляет — FString AssetNameSuggestion = FString::Printf(TEXT("Asset=%s"), *AssetName);
33   Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || AssetNameSuggestion.Contains(InPayload->FilterValue);
35   Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(AssetNameSuggestion))
37     Вызывает InPayload->FilterCache.Add(AssetNameSuggestion)
38     Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(AssetNameSuggestion), FText::FromString(AssetName), CategoryLabel})
```

<a id="sym-840328"></a>

## FAvaRundownFilterPathSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.cpp, строка 43 · function

```
bool FAvaRundownFilterPathSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 43–46

```
45 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840329"></a>

## FAvaRundownFilterPathSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterPathSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840326)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840330"></a>

## FAvaRundownFilterPathSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterPathSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-840331"></a>

## FAvaRundownFilterPathSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterPathSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840327)

<a id="sym-840332"></a>

## FAvaRundownFilterPathSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterPathSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterPathSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840328)

<a id="sym-840333"></a>

## FAvaRundownFilterStatusSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.cpp, строка 17 · function

```
FName FAvaRundownFilterStatusSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 17–21

```
19 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Status::Private;
20 Возвращает KeyName
```

<a id="sym-840334"></a>

## FAvaRundownFilterStatusSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.cpp, строка 23 · function

```
void FAvaRundownFilterStatusSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 23–45

```
25 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Status::Private;
27 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(InPayload->Rundown, InPayload->ItemPageId);
28 Если (PageItem.IsValidPage())
30   Объявляет — TArray<FAvaRundownChannelPageStatus> StatusPages = PageItem.GetPageContextualStatuses(InPayload->Rundown);
31   Перебор — for (FAvaRundownChannelPageStatus Status : StatusPages)
33     Объявляет — const FString StatusName = StaticEnum<EAvaRundownPageStatus>()->GetNameStringByValue(static_cast<int32>(Status.Status));
35     Объявляет — FString StatusNameSuggestion = FString::Printf(TEXT("Status=%s"), *StatusName);
36     Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || StatusNameSuggestion.Contains(InPayload->FilterValue);
38     Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(StatusNameSuggestion))
40       Вызывает InPayload->FilterCache.Add(StatusNameSuggestion)
41       Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(StatusNameSuggestion), FText::FromString(StatusName), CategoryLabel})
```

<a id="sym-840335"></a>

## FAvaRundownFilterStatusSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.cpp, строка 47 · function

```
bool FAvaRundownFilterStatusSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 47–50

```
49 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840336"></a>

## FAvaRundownFilterStatusSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterStatusSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840333)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840337"></a>

## FAvaRundownFilterStatusSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterStatusSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-840338"></a>

## FAvaRundownFilterStatusSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterStatusSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840334)

<a id="sym-840339"></a>

## FAvaRundownFilterStatusSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterStatusSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterStatusSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840335)

<a id="sym-840340"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.cpp, строка 17 · function

```
FName FAvaRundownFilterTransitionLayerSuggestionFactory::GetSuggestionIdentifier() const
```

AST · строки 17–21

```
19 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Layer::Private;
20 Возвращает KeyName
```

<a id="sym-840341"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.cpp, строка 23 · function

```
void FAvaRundownFilterTransitionLayerSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

AST · строки 23–41

```
25 Объявляет — using namespace UE::AvaMediaEditor::Suggestion::Layer::Private;
27 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(InPayload->Rundown, InPayload->ItemPageId);
28 Если (PageItem.IsValidPage())
30   Объявляет — const FString PageLayer = PageItem.GetTransitionLayer(InPayload->Rundown).ToString();
32   Объявляет — FString TransitionLayerSuggestion = FString::Printf(TEXT("TransitionLayer=%s"), *PageLayer);
33   Объявляет — const bool bIsFilterValueValid = InPayload->FilterValue.IsEmpty() || TransitionLayerSuggestion.Contains(InPayload->FilterValue);
35   Если (bIsFilterValueValid && !InPayload->FilterCache.Contains(TransitionLayerSuggestion))
37     Вызывает InPayload->FilterCache.Add(TransitionLayerSuggestion)
38     Вызывает InPayload->PossibleSuggestions.Add(FAssetSearchBoxSuggestion{MoveTemp(TransitionLayerSuggestion), FText::FromString(PageLayer), CategoryLabel})
```

<a id="sym-840342"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.cpp, строка 43 · function

```
bool FAvaRundownFilterTransitionLayerSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

Результат определяет оператор != для левого операнда InSuggestionType и правого операнда EAvaRundownSearchListType::None.

AST · строки 43–46

```
45 Возвращает InSuggestionType != EAvaRundownSearchListType::None
```

<a id="sym-840343"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::GetSuggestionIdentifier

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.h, строка 11 · prototype

```
FName FAvaRundownFilterTransitionLayerSuggestionFactory::GetSuggestionIdentifier() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840340)

Комментарий исходника

```
~ Begin IAvaFilterSuggestionFactory interface
```

<a id="sym-840344"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::IsSimpleSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.h, строка 12 · function

```
bool FAvaRundownFilterTransitionLayerSuggestionFactory::IsSimpleSuggestion() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–12

```
12 Возвращает false
```

<a id="sym-840345"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::AddSuggestion

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.h, строка 13 · prototype

```
void FAvaRundownFilterTransitionLayerSuggestionFactory::AddSuggestion(const TSharedRef<FAvaRundownFilterSuggestionPayload> & InPayload)
```

[Разбор связанной реализации](symbols-0841.md#sym-840341)

<a id="sym-840346"></a>

## FAvaRundownFilterTransitionLayerSuggestionFactory::SupportSuggestionType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Factories/Suggestions/AvaRundownFilterTransitionLayerSuggestionFactory.h, строка 14 · prototype

```
bool FAvaRundownFilterTransitionLayerSuggestionFactory::SupportSuggestionType(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840342)

<a id="sym-840347"></a>

## FAvaRundownPageFilterExpressionContext::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.cpp, строка 11 · function

```
void FAvaRundownPageFilterExpressionContext::SetItem(const FAvaRundownPage & InItem,const UAvaRundown * InRundown,EAvaRundownSearchListType InRundownSearchListType)
```

AST · строки 11–32

```
13 Записывает в ItemPageId значение InItem.GetPageId()
14 Записывает в ItemRundown значение InRundown
15 Записывает в RundownSearchListType значение InRundownSearchListType
17 Объявляет — FString NameInfo = InItem.GetPageName();
18 Записывает в ItemName значение *NameInfo
20 Объявляет — const FText IdInfo = FText::AsNumber(InItem.GetPageId(), &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions);
21 Записывает в ItemId значение *IdInfo.ToString()
23 Объявляет — const FString PathInfo = InItem.GetAssetPath(InRundown).GetAssetPathString();
24 Записывает в ItemPath значение *PathInfo
26 Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = InItem.GetPageProgramStatuses(InRundown);
27 Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
29   Объявляет — const FName StatusName = StaticEnum<EAvaRundownPageStatus>()->GetNameByValue(static_cast<int32>(Status.Status));
30   Вызывает ItemStatuses.Add(StatusName)
```

<a id="sym-840348"></a>

## FAvaRundownPageFilterExpressionContext::ClearItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.cpp, строка 34 · function

```
void FAvaRundownPageFilterExpressionContext::ClearItem()
```

AST · строки 34–42

```
36 Записывает в ItemPageId значение FAvaRundownPage::InvalidPageId
37 Записывает в ItemRundown значение nullptr
38 Записывает в ItemName значение NAME_None
39 Записывает в ItemId значение NAME_None
40 Записывает в ItemPath значение NAME_None
41 Вызывает ItemStatuses.Reset()
```

<a id="sym-840349"></a>

## FAvaRundownPageFilterExpressionContext::TestBasicStringExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.cpp, строка 44 · function

```
bool FAvaRundownPageFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 44–67

```
47 Если (InValue.CompareName(ItemName, InTextComparisonMode))
49   Возвращает true
51 Если (InValue.CompareName(ItemId, InTextComparisonMode))
53   Возвращает true
55 Если (InValue.CompareName(ItemPath, ETextFilterTextComparisonMode::Partial))
57   Возвращает true
59 Перебор — for (const FName& Status : ItemStatuses)
61   Если (InValue.CompareName(Status, InTextComparisonMode))
63     Возвращает true
66 Возвращает false
```

<a id="sym-840350"></a>

## FAvaRundownPageFilterExpressionContext::TestComplexExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.cpp, строка 69 · function

```
bool FAvaRundownPageFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 69–89

```
74 Объявляет — const IAvaMediaEditorModule& AvaMediaEditorModule = IAvaMediaEditorModule::Get();
76 Объявляет — const FAvaRundownPage& PageItem = UAvaRundown::GetPageSafe(ItemRundown, ItemPageId);
78 Если (PageItem.IsValidPage() && AvaMediaEditorModule.CanFilterSupportComparisonOperation(InKey, InComparisonOperation, RundownSearchListType))
80   Объявляет — FAvaRundownTextFilterArgs FilterArgs;
81   Записывает в FilterArgs.ValueToCheck значение InValue
82   Записывает в FilterArgs.ItemRundown значение ItemRundown
83   Записывает в FilterArgs.ComparisonMode значение InTextComparisonMode
84   Записывает в FilterArgs.ComparisonOperation значение InComparisonOperation
86   Возвращает AvaMediaEditorModule.FilterExpression(InKey, PageItem, FilterArgs)
88 Возвращает false
```

<a id="sym-840351"></a>

## FAvaRundownPageFilterExpressionContext::FAvaRundownPageFilterExpressionContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.h, строка 19 · function

```
FAvaRundownPageFilterExpressionContext::FAvaRundownPageFilterExpressionContext()
```

AST · строки 19–23

```
20 Инициализирует — : ItemPageId(UE::AvaMedia::Rundown::InvalidPageId) , ItemRundown(nullptr) , RundownSearchListType(EAvaRundownSearchListType::None)
23 Пустое тело функции.
```

<a id="sym-840352"></a>

## FAvaRundownPageFilterExpressionContext::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.h, строка 25 · prototype

```
void FAvaRundownPageFilterExpressionContext::SetItem(const FAvaRundownPage & InItem,const UAvaRundown * InRundown,EAvaRundownSearchListType InRundownSearchListType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840347)

<a id="sym-840353"></a>

## FAvaRundownPageFilterExpressionContext::ClearItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.h, строка 27 · prototype

```
void FAvaRundownPageFilterExpressionContext::ClearItem()
```

[Разбор связанной реализации](symbols-0841.md#sym-840348)

<a id="sym-840354"></a>

## FAvaRundownPageFilterExpressionContext::TestBasicStringExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.h, строка 29 · prototype

```
bool FAvaRundownPageFilterExpressionContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840349)

<a id="sym-840355"></a>

## FAvaRundownPageFilterExpressionContext::TestComplexExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageFilterExpressionContext.h, строка 32 · prototype

```
bool FAvaRundownPageFilterExpressionContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840350)

<a id="sym-840356"></a>

## FAvaRundownPageTextFilter::FAvaRundownPageTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.cpp, строка 8 · function

```
FAvaRundownPageTextFilter::FAvaRundownPageTextFilter()
```

AST · строки 8–12

```
9 Инициализирует — : TextFilterExpressionContext(MakeShared<FAvaRundownPageFilterExpressionContext>()) , TextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex)
11 Пустое тело функции.
```

<a id="sym-840357"></a>

## FAvaRundownPageTextFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.cpp, строка 14 · function

```
bool FAvaRundownPageTextFilter::PassesFilter(const FAvaRundownPage & InItem) const
```

AST · строки 14–19

```
16 Объявляет — const bool bMatched = TextFilterExpressionEvaluator.TestTextFilter(*TextFilterExpressionContext);
17 Вызывает TextFilterExpressionContext->ClearItem()
18 Возвращает bMatched
```

<a id="sym-840358"></a>

## FAvaRundownPageTextFilter::GetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.cpp, строка 21 · function

```
FText FAvaRundownPageTextFilter::GetFilterText() const
```

Возвращает результат TextFilterExpressionEvaluator.GetFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает TextFilterExpressionEvaluator.GetFilterText()
```

<a id="sym-840359"></a>

## FAvaRundownPageTextFilter::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.cpp, строка 26 · function

```
void FAvaRundownPageTextFilter::SetFilterText(const FText & InFilterText)
```

AST · строки 26–32

```
28 Если (TextFilterExpressionEvaluator.SetFilterText(InFilterText))
30   Вызывает OnChanged().Broadcast()
```

<a id="sym-840360"></a>

## FAvaRundownPageTextFilter::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.cpp, строка 34 · function

```
void FAvaRundownPageTextFilter::SetItem(const FAvaRundownPage & InItem,const UAvaRundown * InRundown,EAvaRundownSearchListType InRundownSearchListType) const
```

Передаёт управление TextFilterExpressionContext->SetItem с аргументами InItem, InRundown, InRundownSearchListType. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает TextFilterExpressionContext->SetItem(InItem, InRundown, InRundownSearchListType)
```

<a id="sym-840361"></a>

## FAvaRundownPageTextFilter::FAvaRundownPageTextFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 20 · prototype

```
FAvaRundownPageTextFilter::FAvaRundownPageTextFilter()
```

[Разбор связанной реализации](symbols-0841.md#sym-840356)

<a id="sym-840362"></a>

## FAvaRundownPageTextFilter::OnChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 23 · function

```
FChangedEvent & FAvaRundownPageTextFilter::OnChanged()
```

Границы Ctags · строки 23–23

```
23 Возвращает ChangedEvent
```

<a id="sym-840363"></a>

## FAvaRundownPageTextFilter::PassesFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 24 · prototype

```
bool FAvaRundownPageTextFilter::PassesFilter(const FAvaRundownPage & InItem) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840357)

<a id="sym-840364"></a>

## FAvaRundownPageTextFilter::GetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 27 · prototype

```
FText FAvaRundownPageTextFilter::GetFilterText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840358)

<a id="sym-840365"></a>

## FAvaRundownPageTextFilter::SetFilterText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 29 · prototype

```
void FAvaRundownPageTextFilter::SetFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0841.md#sym-840359)

<a id="sym-840366"></a>

## FAvaRundownPageTextFilter::SetItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Filters/AvaRundownPageTextFilter.h, строка 31 · prototype

```
void FAvaRundownPageTextFilter::SetItem(const FAvaRundownPage & InItem,const UAvaRundown * InRundown,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840360)

<a id="sym-840367"></a>

## FAvaRundownPageContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.cpp, строка 16 · function

```
TSharedRef<SWidget> FAvaRundownPageContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPageListReference & InPageListReference,const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 16–71

```
18 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
19 Вызывает check(ToolMenus)
21 Объявляет — const FName PageContextMenuName = IAvaMediaEditorModule::GetRundownPageMenuName();
23 Если (!ToolMenus->IsMenuRegistered(PageContextMenuName))
25   Объявляет — UToolMenu* const ContextMenu = ToolMenus->RegisterMenu(PageContextMenuName, NAME_None, EMultiBoxType::Menu);
26   Вызывает check(ContextMenu)
28   Вызывает ContextMenu->AddDynamicSection("PopulateContextMenu", FNewToolMenuDelegate::CreateStatic( [](UToolMenu* InMenu) { if (!InMenu) { return; } if (UAvaRundownPageContext* PageContext = InMenu->FindContext<UAvaRundownPageContext>()) { if (TSharedPtr<FAvaRundownPageContextMenu> SourceContextMenu = PageContext->ContextMenuWeak.Pin()) { SourceContextMenu->PopulatePageContextMenu(*InMenu, *PageContext); } } }))
45 Объявляет — UAvaRundownPageContext* const ContextObject = NewObject<UAvaRundownPageContext>();
46 Вызывает check(ContextObject)
47 Записывает в ContextObject->ContextMenuWeak значение SharedThis(this)
48 Записывает в ContextObject->RundownEditorWeak значение InRundownEditorWeak
49 Записывает в ContextObject->PageListReference значение InPageListReference
51 Объявляет — TSharedPtr<FExtender> Extender;
54 Если (InPageListReference.Type == EAvaRundownPageListType::Template && InCommandList.IsValid())
56   Объявляет — TSharedPtr<FExtensibilityManager> MenuExtensibility = IAvaMediaEditorModule::Get().GetRundownMenuExtensibilityManager();
58   Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditorWeak.Pin();
60   Если (MenuExtensibility.IsValid() && RundownEditor.IsValid())
62     Если (const TArray<UObject*>* EditingObjects = RundownEditor->GetObjectsCurrentlyBeingEdited())
64       Записывает в Extender значение MenuExtensibility->GetAllExtenders(InCommandList.ToSharedRef(), *EditingObjects)
69 Объявляет — FToolMenuContext Context(InCommandList, Extender, ContextObject);
70 Возвращает ToolMenus->GenerateWidget(PageContextMenuName, Context)
```

<a id="sym-840368"></a>

## FAvaRundownPageContextMenu::GeneratePageContextMenuWidget::__anon4d402bb00102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.cpp, строка 30 · function

```
FAvaRundownPageContextMenu::GeneratePageContextMenuWidget::__anon4d402bb00102(UToolMenu* InMenu)
```

Лямбда AST · строки 30–42

```
29 Захват лямбды — []
31 Если (!InMenu)
33   Завершает вызов без значения
35 Если (UAvaRundownPageContext* PageContext = InMenu->FindContext<UAvaRundownPageContext>())
37   Если (TSharedPtr<FAvaRundownPageContextMenu> SourceContextMenu = PageContext->ContextMenuWeak.Pin())
39     Вызывает SourceContextMenu->PopulatePageContextMenu(*InMenu, *PageContext)
```

<a id="sym-840369"></a>

## FAvaRundownPageContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.cpp, строка 73 · function

```
void FAvaRundownPageContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPageContext & InContext)
```

AST · строки 73–182

```
75 Объявляет — TSharedPtr<FExtensibilityManager> MenuExtensibility;
77 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
79 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
81 Объявляет — const FAvaRundownPageListReference& PageListReference = InContext.GetPageListReference();
85 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("PageListOperations"), LOCTEXT("PlayListOperationsHeader", "Page List Actions"));
87 Если (PageListReference.Type == EAvaRundownPageListType::Template)
89   Вызывает Section.AddMenuEntry(RundownCommands.AddTemplate)
90   Вызывает Section.AddMenuEntry(RundownCommands.CreatePageInstanceFromTemplate)
91   Вызывает Section.AddMenuEntry(RundownCommands.CreateComboTemplate)
94 Вызывает Section.AddMenuEntry(RundownCommands.RemovePage)
95 Вызывает Section.AddMenuEntry(RundownCommands.RenumberPage)
96 Вызывает Section.AddMenuEntry(GenericCommands.Rename)
97 Вызывает Section.AddMenuEntry(GenericCommands.Cut)
98 Вызывает Section.AddMenuEntry(GenericCommands.Copy)
99 Вызывает Section.AddMenuEntry(GenericCommands.Paste)
100 Вызывает Section.AddMenuEntry(GenericCommands.Duplicate)
101 Вызывает Section.AddMenuEntry(RundownCommands.ReimportPage)
102 Вызывает Section.AddMenuEntry(RundownCommands.EditPageSource)
104 Если (PageListReference.Type == EAvaRundownPageListType::Template || PageListReference.Type == EAvaRundownPageListType::Instance)
106   Вызывает Section.AddSubMenu(TEXT("ExportPages"), LOCTEXT("ExportPagesSubMenu", "Export Pages ..."), LOCTEXT("ExportPagesSubMenuTooltip", "Export selected pages to a separate resource."), FNewMenuDelegate::CreateLambda([&RundownCommands](FMenuBuilder& InMenuBuilder) { // When exporting instanced pages, corresponding templates follow along. InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToRundown); InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToJson); InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToXml); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveAll") )
121 Если (PageListReference.Type == EAvaRundownPageListType::Instance)
123   Вызывает Section.AddSubMenu(TEXT("ResetPages"), LOCTEXT("ResetPagesSubMenu", "Reset Pages ..."), LOCTEXT("ResetPagesSubMenuTooltip", "Reset selected pages to default values."), FNewMenuDelegate::CreateLambda([&RundownCommands](FMenuBuilder& InMenuBuilder) { InMenuBuilder.AddMenuEntry(RundownCommands.ResetValuesToDefaults, TEXT("InstanceResetPages"), LOCTEXT("InstanceResetPages", "Reset to Default"), LOCTEXT("InstanceResetPagesTooltip", "Reset all selected pages to default values."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault"))); InMenuBuilder.AddMenuEntry(RundownCommands.ResetValuesToTemplate, TEXT("TemplateResetPages"), LOCTEXT("TemplateResetPages", "Reset to Template"), LOCTEXT("TemplateResetPagesTooltip", "Reset all selected pages to template values."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault"))); }), false, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) )
144 Иначе
144   Если (PageListReference.Type == EAvaRundownPageListType::Template)
146     Вызывает Section.AddMenuEntry(RundownCommands.ResetValuesToDefaults, LOCTEXT("ResetPages", "Reset to Default"), LOCTEXT("ResetPagesTooltip", "Reset all selected template pages to default values."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")) )
155 Если (PageListReference.Type != EAvaRundownPageListType::Template)
157   Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("ShowControlOperations"), LOCTEXT("ShowControlOperationsHeader", "Show Control Actions"));
159   Вызывает Section.AddMenuEntry(RundownCommands.Play)
160   Вызывает Section.AddMenuEntry(RundownCommands.UpdateValues)
161   Вызывает Section.AddMenuEntry(RundownCommands.Continue)
162   Вызывает Section.AddMenuEntry(RundownCommands.Stop)
163   Вызывает Section.AddMenuEntry(RundownCommands.ForceStop)
164   Вызывает Section.AddMenuEntry(RundownCommands.PlayNext)
165   Вызывает Section.AddMenuEntry(RundownCommands.LoadAllPages)
166   Вызывает Section.AddMenuEntry(RundownCommands.LoadNextPages)
167   Вызывает Section.AddMenuEntry(RundownCommands.LoadSelectedPages)
172 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("PreviewOperations"), LOCTEXT("PreviewOperationsHeader", "Preview Actions"));
174 Вызывает Section.AddMenuEntry(RundownCommands.PreviewPlay)
175 Вызывает Section.AddMenuEntry(RundownCommands.PreviewFrame)
176 Вызывает Section.AddMenuEntry(RundownCommands.PreviewContinue)
177 Вызывает Section.AddMenuEntry(RundownCommands.PreviewStop)
178 Вызывает Section.AddMenuEntry(RundownCommands.PreviewForceStop)
179 Вызывает Section.AddMenuEntry(RundownCommands.PreviewPlayNext)
180 Вызывает Section.AddMenuEntry(RundownCommands.TakeToProgram)
```

<a id="sym-840370"></a>

## FAvaRundownPageContextMenu::PopulatePageContextMenu::__anon4d402bb00202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.cpp, строка 110 · function

```
FAvaRundownPageContextMenu::PopulatePageContextMenu::__anon4d402bb00202(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [&RundownCommands]
112 Вызывает InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToRundown)
113 Вызывает InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToJson)
114 Вызывает InMenuBuilder.AddMenuEntry(RundownCommands.ExportPagesToXml)
```

<a id="sym-840371"></a>

## FAvaRundownPageContextMenu::PopulatePageContextMenu::__anon4d402bb00302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.cpp, строка 127 · function

```
FAvaRundownPageContextMenu::PopulatePageContextMenu::__anon4d402bb00302(FMenuBuilder& InMenuBuilder)
```

Лямбда AST · строки 127–139

```
126 Захват лямбды — [&RundownCommands]
128 Вызывает InMenuBuilder.AddMenuEntry(RundownCommands.ResetValuesToDefaults, TEXT("InstanceResetPages"), LOCTEXT("InstanceResetPages", "Reset to Default"), LOCTEXT("InstanceResetPagesTooltip", "Reset all selected pages to default values."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
134 Вызывает InMenuBuilder.AddMenuEntry(RundownCommands.ResetValuesToTemplate, TEXT("TemplateResetPages"), LOCTEXT("TemplateResetPages", "Reset to Template"), LOCTEXT("TemplateResetPagesTooltip", "Reset all selected pages to template values."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
```

<a id="sym-840372"></a>

## FAvaRundownPageContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaRundownPageContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPageListReference & InPageListReference,const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0841.md#sym-840367)

<a id="sym-840373"></a>

## FAvaRundownPageContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/AvaRundownPageContextMenu.h, строка 20 · prototype

```
void FAvaRundownPageContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPageContext & InContext)
```

[Разбор связанной реализации](symbols-0841.md#sym-840369)

<a id="sym-840374"></a>

## FAvaRundownPageAssetNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.cpp, строка 11 · function

```
FText FAvaRundownPageAssetNameColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_AssetName", "Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("PageId_AssetName", "Asset")
```

<a id="sym-840375"></a>

## FAvaRundownPageAssetNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.cpp, строка 16 · function

```
FText FAvaRundownPageAssetNameColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_ToolTip", "Name and Id of the template used to create this page.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("PageId_ToolTip", "Name and Id of the template used to create this page.")
```

<a id="sym-840376"></a>

## FAvaRundownPageAssetNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.cpp, строка 21 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageAssetNameColumn::ConstructHeaderRowColumn()
```

AST · строки 21–30

```
23 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.1f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840377"></a>

## FAvaRundownPageAssetNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.cpp, строка 32 · function

```
TSharedRef<SWidget> FAvaRundownPageAssetNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 32–44

```
35 Объявляет — const TSharedRef<FAvaRundownPageViewImpl> InstancedPageView = StaticCastSharedRef<FAvaRundownPageViewImpl>(InPageView);
36 Объявляет — const UAvaRundown* Rundown = InPageView->GetRundown();
38 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(InstancedPageView, &FAvaRundownPageViewImpl::GetObjectNames, Rundown) ]
```

<a id="sym-840378"></a>

## FAvaRundownPageAssetNameColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.h, строка 10 · prototype

```
FAvaRundownPageAssetNameColumn::UE_AVA_INHERITS(FAvaRundownPageAssetNameColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840379"></a>

## FAvaRundownPageAssetNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.h, строка 13 · prototype

```
FText FAvaRundownPageAssetNameColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840374)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840380"></a>

## FAvaRundownPageAssetNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.h, строка 14 · prototype

```
FText FAvaRundownPageAssetNameColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840375)

<a id="sym-840381"></a>

## FAvaRundownPageAssetNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageAssetNameColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840376)

<a id="sym-840382"></a>

## FAvaRundownPageAssetNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetNameColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageAssetNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840377)

<a id="sym-840383"></a>

## FAvaRundownPageAssetSelectorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 16 · function

```
FText FAvaRundownPageAssetSelectorColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "AssetSelectorColumn_Name", "Motion Design Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("AssetSelectorColumn_Name", "Motion Design Asset")
```

<a id="sym-840384"></a>

## FAvaRundownPageAssetSelectorColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 21 · function

```
FText FAvaRundownPageAssetSelectorColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "AssetSelectorColumn_ToolTip", "Selects a given Motion Design Asset for the Page". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("AssetSelectorColumn_ToolTip", "Selects a given Motion Design Asset for the Page")
```

<a id="sym-840385"></a>

## FAvaRundownPageAssetSelectorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 26 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageAssetSelectorColumn::ConstructHeaderRowColumn()
```

AST · строки 26–35

```
28 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.25f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840386"></a>

## UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 39 · function

```
TSharedRef<SWidget> UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker(const FAvaRundownPageViewRef & InPageView)
```

AST · строки 39–57

```
41 Объявляет — const UAvaRundown* Rundown = InPageView->GetRundown();
43 Объявляет — constexpr bool bAllowClear = true;
44 Объявляет — TArray<const UClass*> AllowedClasses;
45 Вызывает AllowedClasses.Add(UWorld::StaticClass())
47 Объявляет — const FAssetData AssetData = IAssetRegistry::Get()->GetAssetByObjectPath(InPageView->GetObjectPath(Rundown));
49 Возвращает PropertyCustomizationHelpers::MakeAssetPickerWithMenu( AssetData, bAllowClear, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateSP(InPageView, &IAvaRundownPageView::OnObjectChanged), FSimpleDelegate::CreateLambda([]{FSlateApplication::Get().DismissAllMenus();}))
```

<a id="sym-840387"></a>

## UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker::__anon95ef1d350102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 56 · function

```
UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker::__anon95ef1d350102
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-840388"></a>

## FAvaRundownPageAssetSelectorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 60 · function

```
TSharedRef<SWidget> FAvaRundownPageAssetSelectorColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 60–93

```
63 Объявляет — const UAvaRundown* Rundown = InPageView->GetRundown();
65 Объявляет — const FAvaRundownPageViewWeak PageViewWeak = InPageView;
69 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ // Combo templates don't have an asset selector, use a text bock with asset names instead. SNew(STextBlock) .Visibility_Static(&FAvaRundownPageAssetSelectorColumn::GetAssetNameVisibility, PageViewWeak) .Text(InPageView, &IAvaRundownPageView::GetObjectNames, Rundown) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SComboButton) .Visibility_Static(&FAvaRundownPageAssetSelectorColumn::GetAssetSelectorVisibility, PageViewWeak) .OnGetMenuContent_Lambda([InPageView]{ return UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker(InPageView);}) .ContentPadding(FMargin(2.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(InPageView, &IAvaRundownPageView::GetObjectName, Rundown) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-840389"></a>

## FAvaRundownPageAssetSelectorColumn::ConstructRowWidget::__anon95ef1d350202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 84 · function

```
FAvaRundownPageAssetSelectorColumn::ConstructRowWidget::__anon95ef1d350202
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [InPageView]
84 Возвращает UE::AvaPageAssetSelectorColumn::Private::GetAssetPicker(InPageView)
```

<a id="sym-840390"></a>

## FAvaRundownPageAssetSelectorColumn::GetAssetSelectorVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 95 · function

```
EVisibility FAvaRundownPageAssetSelectorColumn::GetAssetSelectorVisibility(const FAvaRundownPageViewWeak InPageViewWeak)
```

AST · строки 95–99

```
97 Объявляет — const TSharedPtr<IAvaRundownPageView> PageView = InPageViewWeak.Pin();
98 Возвращает PageView->IsComboTemplate() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-840391"></a>

## FAvaRundownPageAssetSelectorColumn::GetAssetNameVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.cpp, строка 101 · function

```
EVisibility FAvaRundownPageAssetSelectorColumn::GetAssetNameVisibility(const FAvaRundownPageViewWeak InPageViewWeak)
```

AST · строки 101–105

```
103 Объявляет — const TSharedPtr<IAvaRundownPageView> PageView = InPageViewWeak.Pin();
104 Возвращает !PageView->IsComboTemplate() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-840392"></a>

## FAvaRundownPageAssetSelectorColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 10 · prototype

```
FAvaRundownPageAssetSelectorColumn::UE_AVA_INHERITS(FAvaRundownPageAssetSelectorColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840393"></a>

## FAvaRundownPageAssetSelectorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 13 · prototype

```
FText FAvaRundownPageAssetSelectorColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840383)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840394"></a>

## FAvaRundownPageAssetSelectorColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 14 · prototype

```
FText FAvaRundownPageAssetSelectorColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840384)

<a id="sym-840395"></a>

## FAvaRundownPageAssetSelectorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageAssetSelectorColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840385)

<a id="sym-840396"></a>

## FAvaRundownPageAssetSelectorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageAssetSelectorColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840388)

<a id="sym-840397"></a>

## FAvaRundownPageAssetSelectorColumn::GetAssetSelectorVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 19 · prototype

```
EVisibility FAvaRundownPageAssetSelectorColumn::GetAssetSelectorVisibility(const FAvaRundownPageViewWeak InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840390)

<a id="sym-840398"></a>

## FAvaRundownPageAssetSelectorColumn::GetAssetNameVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageAssetSelectorColumn.h, строка 20 · prototype

```
EVisibility FAvaRundownPageAssetSelectorColumn::GetAssetNameVisibility(const FAvaRundownPageViewWeak InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840391)

<a id="sym-840399"></a>

## FAvaRundownPageChannelSelectorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.cpp, строка 9 · function

```
FText FAvaRundownPageChannelSelectorColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "ChannelSelectorColumn_ChannelName", "Channel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("ChannelSelectorColumn_ChannelName", "Channel")
```

<a id="sym-840400"></a>

## FAvaRundownPageChannelSelectorColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.cpp, строка 14 · function

```
FText FAvaRundownPageChannelSelectorColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "ChannelSelectorColumn_ToolTip", "Selects a Broadcast Channel for the Page". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("ChannelSelectorColumn_ToolTip", "Selects a Broadcast Channel for the Page")
```

<a id="sym-840401"></a>

## FAvaRundownPageChannelSelectorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.cpp, строка 19 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageChannelSelectorColumn::ConstructHeaderRowColumn()
```

AST · строки 19–28

```
21 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.25f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840402"></a>

## FAvaRundownPageChannelSelectorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.cpp, строка 30 · function

```
TSharedRef<SWidget> FAvaRundownPageChannelSelectorColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 30–37

```
32 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SAvaRundownPageChannelSelector, InPageView, InRow) ]
```

<a id="sym-840403"></a>

## FAvaRundownPageChannelSelectorColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.h, строка 10 · prototype

```
FAvaRundownPageChannelSelectorColumn::UE_AVA_INHERITS(FAvaRundownPageChannelSelectorColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840404"></a>

## FAvaRundownPageChannelSelectorColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.h, строка 13 · prototype

```
FText FAvaRundownPageChannelSelectorColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840399)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840405"></a>

## FAvaRundownPageChannelSelectorColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.h, строка 14 · prototype

```
FText FAvaRundownPageChannelSelectorColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840400)

<a id="sym-840406"></a>

## FAvaRundownPageChannelSelectorColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageChannelSelectorColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840401)

<a id="sym-840407"></a>

## FAvaRundownPageChannelSelectorColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageChannelSelectorColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageChannelSelectorColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840402)

<a id="sym-840408"></a>

## FAvaRundownPageEnabledColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.cpp, строка 11 · function

```
FText FAvaRundownPageEnabledColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "EnabledColumn_Name", "Enabled". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("EnabledColumn_Name", "Enabled")
```

<a id="sym-840409"></a>

## FAvaRundownPageEnabledColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.cpp, строка 16 · function

```
FText FAvaRundownPageEnabledColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "EnabledColumn_ToolTip", "Determines whether this Page should be considered for Rundown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("EnabledColumn_ToolTip", "Determines whether this Page should be considered for Rundown")
```

<a id="sym-840410"></a>

## FAvaRundownPageEnabledColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.cpp, строка 21 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageEnabledColumn::ConstructHeaderRowColumn()
```

AST · строки 21–35

```
23 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FixedWidth(24.0f) .VAlignCell(EVerticalAlignment::VAlign_Center) .HAlignCell(EHorizontalAlignment::HAlign_Center) .ShouldGenerateWidget(true) [ SNew(SCheckBox) .IsChecked(true) .Visibility(EVisibility::Hidden) ]
```

<a id="sym-840411"></a>

## FAvaRundownPageEnabledColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.cpp, строка 37 · function

```
TSharedRef<SWidget> FAvaRundownPageEnabledColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 37–48

```
39 Объявляет — const TSharedRef<FAvaRundownInstancedPageViewImpl> InstancedPageView = StaticCastSharedRef<FAvaRundownInstancedPageViewImpl>(InPageView);
41 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SCheckBox) .IsChecked(InstancedPageView, &FAvaRundownInstancedPageViewImpl::IsEnabled) .OnCheckStateChanged(InstancedPageView, &FAvaRundownInstancedPageViewImpl::SetEnabled) ]
```

<a id="sym-840412"></a>

## FAvaRundownPageEnabledColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.h, строка 11 · prototype

```
FAvaRundownPageEnabledColumn::UE_AVA_INHERITS(FAvaRundownPageEnabledColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840413"></a>

## FAvaRundownPageEnabledColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.h, строка 14 · prototype

```
FText FAvaRundownPageEnabledColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840408)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840414"></a>

## FAvaRundownPageEnabledColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.h, строка 15 · prototype

```
FText FAvaRundownPageEnabledColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840409)

<a id="sym-840415"></a>

## FAvaRundownPageEnabledColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.h, строка 16 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageEnabledColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840410)

<a id="sym-840416"></a>

## FAvaRundownPageEnabledColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageEnabledColumn.h, строка 17 · prototype

```
TSharedRef<SWidget> FAvaRundownPageEnabledColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840411)

<a id="sym-840417"></a>

## FAvaRundownPageIdColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.cpp, строка 10 · function

```
FText FAvaRundownPageIdColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_Name", "Page #". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("PageId_Name", "Page #")
```

<a id="sym-840418"></a>

## FAvaRundownPageIdColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.cpp, строка 15 · function

```
FText FAvaRundownPageIdColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_ToolTip", "Page Id". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("PageId_ToolTip", "Page Id")
```

<a id="sym-840419"></a>

## FAvaRundownPageIdColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.cpp, строка 20 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageIdColumn::ConstructHeaderRowColumn()
```

AST · строки 20–29

```
22 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FixedWidth(50.f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840420"></a>

## FAvaRundownPageIdColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.cpp, строка 31 · function

```
TSharedRef<SWidget> FAvaRundownPageIdColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 31–39

```
34 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SAvaRundownPageId, InPageView) ]
```

<a id="sym-840421"></a>

## FAvaRundownPageIdColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.h, строка 10 · prototype

```
FAvaRundownPageIdColumn::UE_AVA_INHERITS(FAvaRundownPageIdColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840422"></a>

## FAvaRundownPageIdColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.h, строка 13 · prototype

```
FText FAvaRundownPageIdColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840417)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840423"></a>

## FAvaRundownPageIdColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.h, строка 14 · prototype

```
FText FAvaRundownPageIdColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840418)

<a id="sym-840424"></a>

## FAvaRundownPageIdColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageIdColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840419)

<a id="sym-840425"></a>

## FAvaRundownPageIdColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageIdColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageIdColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840420)

<a id="sym-840426"></a>

## FAvaRundownPageNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.cpp, строка 10 · function

```
FText FAvaRundownPageNameColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageName_Name", "Description". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("PageName_Name", "Description")
```

<a id="sym-840427"></a>

## FAvaRundownPageNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.cpp, строка 15 · function

```
FText FAvaRundownPageNameColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageName_ToolTip", "Description of the given Page. Can be null or repeated". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("PageName_ToolTip", "Description of the given Page. Can be null or repeated")
```

<a id="sym-840428"></a>

## FAvaRundownPageNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.cpp, строка 20 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageNameColumn::ConstructHeaderRowColumn()
```

AST · строки 20–29

```
22 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.25f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840429"></a>

## FAvaRundownPageNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.cpp, строка 31 · function

```
TSharedRef<SWidget> FAvaRundownPageNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 31–39

```
34 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SAvaRundownPageName, InPageView, InRow) ]
```

<a id="sym-840430"></a>

## FAvaRundownPageNameColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.h, строка 10 · prototype

```
FAvaRundownPageNameColumn::UE_AVA_INHERITS(FAvaRundownPageNameColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840431"></a>

## FAvaRundownPageNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.h, строка 13 · prototype

```
FText FAvaRundownPageNameColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840426)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840432"></a>

## FAvaRundownPageNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.h, строка 14 · prototype

```
FText FAvaRundownPageNameColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840427)

<a id="sym-840433"></a>

## FAvaRundownPageNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageNameColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840428)

<a id="sym-840434"></a>

## FAvaRundownPageNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageNameColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840429)

<a id="sym-840435"></a>

## FAvaRundownPageStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 19 · function

```
FText FAvaRundownPageStatusColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_Status", "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("PageId_Status", "Status")
```

<a id="sym-840436"></a>

## FAvaRundownPageStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 24 · function

```
FText FAvaRundownPageStatusColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_ToolTip", "Page Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает LOCTEXT("PageId_ToolTip", "Page Status")
```

<a id="sym-840437"></a>

## FAvaRundownPageStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 29 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageStatusColumn::ConstructHeaderRowColumn()
```

AST · строки 29–38

```
31 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FixedWidth(94.f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840438"></a>

## FAvaRundownPageStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 40 · function

```
TSharedRef<SWidget> FAvaRundownPageStatusColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 40–102

```
43 Объявляет — const TSharedRef<FAvaRundownInstancedPageViewImpl> InstancedPageView = StaticCastSharedRef<FAvaRundownInstancedPageViewImpl>( StaticCastSharedRef<FAvaRundownPageViewImpl>(InPageView) );
47 Объявляет — const TWeakPtr<FAvaRundownInstancedPageViewImpl> InstancedPageViewWeak = InstancedPageView;
49 Объявляет — TSharedRef<SHorizontalBox> ButtonList = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAvaMediaEditorStyle::Get(), "AvaMediaEditor.BorderlessButton") .OnClicked(InPageView, &IAvaRundownPageView::OnPreviewButtonClicked) .IsEnabled(InPageView, &IAvaRundownPageView::CanPreview) .ToolTipText(InPageView, &IAvaRundownPageView::GetPreviewInTooltip) [ SNew(SBorder) .Padding(FMargin(0.f, 0.f)) .BorderImage_Static(&FAvaRundownPageStatusColumn::GetPreviewBorderBackgroundImage, InstancedPageViewWeak) .BorderBackgroundColor(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageStatusColumn::GetIsPreviewingButtonColor, InstancedPageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaPreviewing")) ] ] ];
71 Операция — ButtonList->AddSlot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAvaMediaEditorStyle::Get(), "AvaMediaEditor.BorderlessButton") .OnClicked(InstancedPageView, &FAvaRundownInstancedPageViewImpl::OnAssetStatusButtonClicked) .IsEnabled(InstancedPageView, &FAvaRundownInstancedPageViewImpl::CanChangeAssetStatus) .ToolTipText_Static(&FAvaRundownPageStatusColumn::GetAssetStatusButtonTooltip, InstancedPageViewWeak) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageStatusColumn::GetAssetStatusButtonColor, InstancedPageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaAssetStatus")) ] ]
86 Операция — ButtonList->AddSlot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SBorder) .Padding(FMargin(5.f, 4.f)) .BorderImage_Static(&FAvaRundownPageStatusColumn::GetProgramBorderBackgroundImage, InstancedPageViewWeak) .BorderBackgroundColor(FLinearColor(1.0f, 0.0f, 0.0f, 1.0f)) .ToolTipText_Static(&FAvaRundownPageStatusColumn::GetTakeInTooltip, InstancedPageViewWeak) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageStatusColumn::GetIsPlayingButtonColor, InstancedPageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaPlaying")) ] ]
101 Возвращает ButtonList
```

<a id="sym-840439"></a>

## FAvaRundownPageStatusColumn::GetIsPreviewingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 104 · function

```
FSlateColor FAvaRundownPageStatusColumn::GetIsPreviewingButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 104–157

```
106 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
107 Объявляет — static const FSlateColor Syncing(FStyleColors::AccentOrange.GetSpecifiedColor());
108 Объявляет — static const FSlateColor Loading(FStyleColors::AccentBlue.GetSpecifiedColor());
109 Объявляет — static const FSlateColor NotPreviewing(FStyleColors::AccentGray.GetSpecifiedColor());
110 Объявляет — static const FSlateColor Previewing(FStyleColors::AccentGreen.GetSpecifiedColor());
112 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
114   Объявляет — UAvaRundown* Previewlist = PageView->GetRundown();
116   Если (IsValid(Previewlist))
118     Объявляет — FAvaRundownPage& Page = Previewlist->GetPage(PageView->GetPageId());
120     Если (Page.IsValidPage())
122       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Previewlist);
124       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Unknown, EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Missing}))
128         Возвращает Error
131       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Syncing}))
133         Возвращает Syncing
136       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loading}))
138         Возвращает Loading
141       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Previewing}))
143         Возвращает Previewing
146       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Available, EAvaRundownPageStatus::Loaded, EAvaRundownPageStatus::Playing}))
150         Возвращает NotPreviewing
156 Возвращает Error
```

<a id="sym-840440"></a>

## FAvaRundownPageStatusColumn::GetPreviewBorderBackgroundImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 159 · function

```
const FSlateBrush * FAvaRundownPageStatusColumn::GetPreviewBorderBackgroundImage(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 159–184

```
161 Объявляет — bool bIsPlayHead = false;
163 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
165   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
167   Если (IsValid(Rundown))
169     Если (const FAvaRundownPageListPlaybackContextCollection* ContextCollection = Rundown->GetPageListPlaybackContextCollection())
171       Если (const TSharedPtr<FAvaRundownPageListPlaybackContext> Context = ContextCollection->GetContext(/*bInIsPreview*/ true, Rundown->GetDefaultPreviewChannelName()))
173         Записывает в bIsPlayHead значение Context->PlayHeadPageId == PageView->GetPageId()
179 Если (bIsPlayHead)
181   Возвращает FAppStyle::GetBrush("Border")
183 Возвращает FAppStyle::GetBrush("NoBorder")
```

<a id="sym-840441"></a>

## FAvaRundownPageStatusColumn::GetIsPlayingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 186 · function

```
FSlateColor FAvaRundownPageStatusColumn::GetIsPlayingButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 186–221

```
188 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
189 Объявляет — static const FSlateColor NotPlaying(FStyleColors::AccentGray.GetSpecifiedColor());
190 Объявляет — static const FSlateColor Playing(FStyleColors::AccentGreen.GetSpecifiedColor());
192 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
194   Объявляет — UAvaRundown* Rundown = PageView->GetRundown();
196   Если (IsValid(Rundown))
198     Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
200     Если (Page.IsValidPage())
202       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageProgramStatuses(Rundown);
204       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Playing}))
206         Возвращает Playing
209       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Unknown, EAvaRundownPageStatus::Offline, EAvaRundownPageStatus::Missing, EAvaRundownPageStatus::Error}))
214         Возвращает Error
220 Возвращает NotPlaying
```

<a id="sym-840442"></a>

## FAvaRundownPageStatusColumn::GetProgramBorderBackgroundImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 223 · function

```
const FSlateBrush * FAvaRundownPageStatusColumn::GetProgramBorderBackgroundImage(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 223–248

```
225 Объявляет — bool bIsPlayHead = false;
227 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
229   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
231   Если (IsValid(Rundown))
233     Если (const FAvaRundownPageListPlaybackContextCollection* ContextCollection = Rundown->GetPageListPlaybackContextCollection())
235       Если (const TSharedPtr<FAvaRundownPageListPlaybackContext> Context = ContextCollection->GetContext(/*bInIsPreview*/ false, NAME_None))
237         Записывает в bIsPlayHead значение Context->PlayHeadPageId == PageView->GetPageId()
243 Если (bIsPlayHead)
245   Возвращает FAppStyle::GetBrush("Border")
247 Возвращает FAppStyle::GetBrush("NoBorder")
```

<a id="sym-840443"></a>

## FAvaRundownPageStatusColumn::GetTakeInTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 250 · function

```
FText FAvaRundownPageStatusColumn::GetTakeInTooltip(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 250–307

```
253 Объявляет — static const FText BaseTooltip = LOCTEXT("Program_Status", "Program Status: ");
254 Объявляет — static const FText PlayedTooltip = LOCTEXT("Program_Playing", "Playing");
255 Объявляет — static const FText NotPlayedTooltip = LOCTEXT("Program_Stopped", "Stopped");
256 Объявляет — static const FText ErrorTooltip = LOCTEXT("Program_CantPlay", "**Cannot Take In**");
257 Объявляет — static const FText NoOutputs = LOCTEXT("Program_NoOutputs", "No Outputs Selected");
258 Объявляет — static const FText NewLines = LOCTEXT("Program_NewLines", "\n\n");
260 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
262   Объявляет — UAvaRundown* Rundown = PageView->GetRundown();
264   Если (IsValid(Rundown))
266     Объявляет — TArray<FText> Texts;
267     Вызывает Texts.Add(BaseTooltip)
268     Объявляет — bool bAddedErrorTooltip = false;
271     Объявляет — FString FailureReason;
272     Если (!Rundown->CanPlayPage(PageView->GetPageId(), /*bInPreview*/ false, NAME_None, &FailureReason))
274       Вызывает Texts.Add(ErrorTooltip)
275       Вызывает Texts.Add(FText::Format(LOCTEXT("Program_CantPlayReason", "Reason: {0}"), FText::FromString(FailureReason)))
276       Записывает в bAddedErrorTooltip значение true
279     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
282     Если (Page.IsValidPage())
284       Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(Page.GetChannelName());
286       Если (Channel.GetMediaOutputs().IsEmpty())
288         Если (!bAddedErrorTooltip)
290           Вызывает Texts.Add(ErrorTooltip)
291           Записывает в bAddedErrorTooltip значение true
294         Вызывает Texts.Add(NoOutputs)
296       Иначе
298         Вызывает Texts.Add(Rundown->IsPagePlaying(Page) ? PlayedTooltip : NotPlayedTooltip)
302     Возвращает FText::Join(NewLines, Texts)
306 Возвращает BaseTooltip
```

<a id="sym-840444"></a>

## FAvaRundownPageStatusColumn::GetAssetStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 309 · function

```
FSlateColor FAvaRundownPageStatusColumn::GetAssetStatusButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 309–361

```
311 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
312 Объявляет — static const FSlateColor Loading(FStyleColors::AccentBlue.GetSpecifiedColor());
313 Объявляет — static const FSlateColor Available(FStyleColors::AccentYellow.GetSpecifiedColor());
314 Объявляет — static const FSlateColor Loaded(FStyleColors::AccentGreen.GetSpecifiedColor());
315 Объявляет — static const FSlateColor Playing(FStyleColors::AccentOrange.GetSpecifiedColor());
317 Если (const TSharedPtr<FAvaRundownInstancedPageViewImpl> PageView = InPageViewWeak.Pin())
319   Объявляет — UAvaRundown* Rundown = PageView->GetRundown();
321   Если (IsValid(Rundown))
323     Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
325     Если (Page.IsValidPage())
327       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageProgramStatuses(Rundown);
329       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Unknown, EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Missing}))
333         Возвращает Error
336       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loading}))
338         Возвращает Loading
341       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Previewing, EAvaRundownPageStatus::Playing}))
344         Возвращает Playing
347       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loaded}))
349         Возвращает Loaded
352       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Available}))
354         Возвращает Available
360 Возвращает Error
```

<a id="sym-840445"></a>

## FAvaRundownPageStatusColumn::GetAssetStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.cpp, строка 363 · function

```
FText FAvaRundownPageStatusColumn::GetAssetStatusButtonTooltip(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

AST · строки 363–402

```
365 Если (const TSharedPtr<FAvaRundownInstancedPageViewImpl> PageView = InPageViewWeak.Pin())
367   Объявляет — UAvaRundown* Rundown = PageView->GetRundown();
369   Если (IsValid(Rundown))
371     Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
373     Если (Page.IsValidPage())
375       Объявляет — const UEnum* PageStatusEnum = StaticEnum<EAvaRundownPageStatus>();
376       Объявляет — const UEnum* ChannelTypeEnum = StaticEnum<EAvaBroadcastChannelType>();
377       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageStatuses(Rundown);
378       Объявляет — TArray<FText> StatusTexts;
379       Вызывает StatusTexts.Reserve(Statuses.Num())
381       Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
383         Объявляет — FText StatusTypeText = FText::Format(LOCTEXT("StatusType", "{0}: {1}"), ChannelTypeEnum->GetDisplayNameTextByValue(static_cast<int64>(Status.Type)), PageStatusEnum->GetDisplayNameTextByValue(static_cast<int64>(Status.Status)));
387         Вызывает StatusTexts.Add(MoveTemp(StatusTypeText))
390       Если (!StatusTexts.IsEmpty())
392         Возвращает FText::Format( LOCTEXT("StatusInfo", "Status: {0}."), FText::Join(LOCTEXT("Separator", ", "), StatusTexts) )
401 Возвращает LOCTEXT("NoStatues", "Status Information Unavailable.")
```

<a id="sym-840446"></a>

## FAvaRundownPageStatusColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 12 · prototype

```
FAvaRundownPageStatusColumn::UE_AVA_INHERITS(FAvaRundownPageStatusColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840447"></a>

## FAvaRundownPageStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 15 · prototype

```
FText FAvaRundownPageStatusColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840435)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840448"></a>

## FAvaRundownPageStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 16 · prototype

```
FText FAvaRundownPageStatusColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840436)

<a id="sym-840449"></a>

## FAvaRundownPageStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 17 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageStatusColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840437)

<a id="sym-840450"></a>

## FAvaRundownPageStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 18 · prototype

```
TSharedRef<SWidget> FAvaRundownPageStatusColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840438)

<a id="sym-840451"></a>

## FAvaRundownPageStatusColumn::GetIsPreviewingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 21 · prototype

```
FSlateColor FAvaRundownPageStatusColumn::GetIsPreviewingButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840439)

<a id="sym-840452"></a>

## FAvaRundownPageStatusColumn::GetPreviewBorderBackgroundImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 23 · prototype

```
const FSlateBrush * FAvaRundownPageStatusColumn::GetPreviewBorderBackgroundImage(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840440)

<a id="sym-840453"></a>

## FAvaRundownPageStatusColumn::GetIsPlayingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 25 · prototype

```
FSlateColor FAvaRundownPageStatusColumn::GetIsPlayingButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840441)

<a id="sym-840454"></a>

## FAvaRundownPageStatusColumn::GetProgramBorderBackgroundImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 27 · prototype

```
const FSlateBrush * FAvaRundownPageStatusColumn::GetProgramBorderBackgroundImage(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840442)

<a id="sym-840455"></a>

## FAvaRundownPageStatusColumn::GetTakeInTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 29 · prototype

```
FText FAvaRundownPageStatusColumn::GetTakeInTooltip(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840443)

<a id="sym-840456"></a>

## FAvaRundownPageStatusColumn::GetAssetStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 31 · prototype

```
FSlateColor FAvaRundownPageStatusColumn::GetAssetStatusButtonColor(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840444)

<a id="sym-840457"></a>

## FAvaRundownPageStatusColumn::GetAssetStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageStatusColumn.h, строка 32 · prototype

```
FText FAvaRundownPageStatusColumn::GetAssetStatusButtonTooltip(const TWeakPtr<FAvaRundownInstancedPageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840445)

<a id="sym-840458"></a>

## FAvaRundownPageTemplateNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.cpp, строка 11 · function

```
FText FAvaRundownPageTemplateNameColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_TemplateName", "Template". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("PageId_TemplateName", "Template")
```

<a id="sym-840459"></a>

## FAvaRundownPageTemplateNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.cpp, строка 16 · function

```
FText FAvaRundownPageTemplateNameColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_ToolTip", "Name and Id of the template used to create this page.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("PageId_ToolTip", "Name and Id of the template used to create this page.")
```

<a id="sym-840460"></a>

## FAvaRundownPageTemplateNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.cpp, строка 21 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTemplateNameColumn::ConstructHeaderRowColumn()
```

AST · строки 21–30

```
23 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.1f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840461"></a>

## FAvaRundownPageTemplateNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.cpp, строка 32 · function

```
TSharedRef<SWidget> FAvaRundownPageTemplateNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 32–43

```
35 Объявляет — const TSharedRef<FAvaRundownInstancedPageViewImpl> InstancedPageView = StaticCastSharedRef<FAvaRundownInstancedPageViewImpl>(InPageView);
37 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(InstancedPageView, &FAvaRundownInstancedPageViewImpl::GetTemplateDescription) ]
```

<a id="sym-840462"></a>

## FAvaRundownPageTemplateNameColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.h, строка 10 · prototype

```
FAvaRundownPageTemplateNameColumn::UE_AVA_INHERITS(FAvaRundownPageTemplateNameColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840463"></a>

## FAvaRundownPageTemplateNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.h, строка 13 · prototype

```
FText FAvaRundownPageTemplateNameColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840458)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840464"></a>

## FAvaRundownPageTemplateNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.h, строка 14 · prototype

```
FText FAvaRundownPageTemplateNameColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840459)

<a id="sym-840465"></a>

## FAvaRundownPageTemplateNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTemplateNameColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840460)

<a id="sym-840466"></a>

## FAvaRundownPageTemplateNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateNameColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageTemplateNameColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840461)

<a id="sym-840467"></a>

## FAvaRundownPageTemplateStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 18 · function

```
FText FAvaRundownPageTemplateStatusColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_Status", "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает LOCTEXT("PageId_Status", "Status")
```

<a id="sym-840468"></a>

## FAvaRundownPageTemplateStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 23 · function

```
FText FAvaRundownPageTemplateStatusColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageId_ToolTip", "Page Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("PageId_ToolTip", "Page Status")
```

<a id="sym-840469"></a>

## FAvaRundownPageTemplateStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTemplateStatusColumn::ConstructHeaderRowColumn()
```

AST · строки 28–37

```
30 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FixedWidth(94.f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840470"></a>

## FAvaRundownPageTemplateStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 39 · function

```
TSharedRef<SWidget> FAvaRundownPageTemplateStatusColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 39–95

```
42 Объявляет — const TSharedRef<FAvaRundownTemplatePageViewImpl> TemplatePageView = StaticCastSharedRef<FAvaRundownTemplatePageViewImpl>( StaticCastSharedRef<FAvaRundownPageViewImpl>(InPageView) );
46 Объявляет — const TWeakPtr<FAvaRundownTemplatePageViewImpl> TemplatePageViewWeak = TemplatePageView;
48 Объявляет — TSharedRef<SHorizontalBox> ButtonList = SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAvaMediaEditorStyle::Get(), "AvaMediaEditor.BorderlessButton") .OnClicked(TemplatePageView, &FAvaRundownTemplatePageViewImpl::OnPreviewButtonClicked) .IsEnabled(TemplatePageView, &FAvaRundownTemplatePageViewImpl::CanPreview) .ToolTipText(InPageView, &IAvaRundownPageView::GetPreviewInTooltip) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageTemplateStatusColumn::GetIsPreviewingButtonColor, TemplatePageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaPreviewing")) ] ];
64 Операция — ButtonList->AddSlot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAvaMediaEditorStyle::Get(), "AvaMediaEditor.BorderlessButton") .OnClicked(TemplatePageView, &FAvaRundownTemplatePageViewImpl::OnAssetStatusButtonClicked) .IsEnabled(TemplatePageView, &FAvaRundownTemplatePageViewImpl::CanChangeAssetStatus) .ToolTipText_Static(&FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonTooltip, TemplatePageViewWeak) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonColor, TemplatePageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaAssetStatus")) ] ]
79 Операция — ButtonList->AddSlot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAvaMediaEditorStyle::Get(), "AvaMediaEditor.BorderlessButton") .OnClicked(TemplatePageView, &FAvaRundownTemplatePageViewImpl::OnSyncStatusButtonClicked) .IsEnabled(TemplatePageView, &FAvaRundownTemplatePageViewImpl::CanChangeSyncStatus) .ToolTipText_Static(&FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonTooltip, TemplatePageViewWeak) [ SNew(SImage) .ColorAndOpacity_Static(&FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonColor, TemplatePageViewWeak) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaSyncStatus")) ] ]
94 Возвращает ButtonList
```

<a id="sym-840471"></a>

## FAvaRundownPageTemplateStatusColumn::GetIsPreviewingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 97 · function

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetIsPreviewingButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

AST · строки 97–150

```
99 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
100 Объявляет — static const FSlateColor Syncing(FStyleColors::AccentOrange.GetSpecifiedColor());
101 Объявляет — static const FSlateColor Loading(FStyleColors::AccentBlue.GetSpecifiedColor());
102 Объявляет — static const FSlateColor NotPreviewing(FStyleColors::AccentGray.GetSpecifiedColor());
103 Объявляет — static const FSlateColor Previewing(FStyleColors::AccentGreen.GetSpecifiedColor());
105 Если (const TSharedPtr<FAvaRundownTemplatePageViewImpl> PageView = InPageViewWeak.Pin())
107   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
109   Если (IsValid(Rundown))
111     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
113     Если (Page.IsValidPage())
115       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
117       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Unknown, EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Missing}))
121         Возвращает Error
124       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Syncing}))
126         Возвращает Syncing
129       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loading}))
131         Возвращает Loading
134       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Previewing}))
136         Возвращает Previewing
139       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Available, EAvaRundownPageStatus::Loaded, EAvaRundownPageStatus::Playing}))
143         Возвращает NotPreviewing
149 Возвращает Error
```

<a id="sym-840472"></a>

## FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 152 · function

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

AST · строки 152–197

```
154 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
155 Объявляет — static const FSlateColor Loading(FStyleColors::AccentBlue.GetSpecifiedColor());
156 Объявляет — static const FSlateColor Available(FStyleColors::AccentYellow.GetSpecifiedColor());
157 Объявляет — static const FSlateColor Loaded(FStyleColors::AccentGreen.GetSpecifiedColor());
159 Если (const TSharedPtr<FAvaRundownTemplatePageViewImpl> PageView = InPageViewWeak.Pin())
161   Объявляет — UAvaRundown* Rundown = PageView->GetRundown();
163   Если (IsValid(Rundown))
165     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
167     Если (Page.IsValidPage())
169       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
171       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Unknown, EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Missing}))
175         Возвращает Error
178       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loading}))
180         Возвращает Loading
183       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Loaded}))
185         Возвращает Loaded
188       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Available}))
190         Возвращает Available
196 Возвращает Error
```

<a id="sym-840473"></a>

## FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 199 · function

```
FText FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonTooltip(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

AST · строки 199–232

```
201 Если (const TSharedPtr<FAvaRundownTemplatePageViewImpl> PageView = InPageViewWeak.Pin())
203   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
205   Если (IsValid(Rundown))
207     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
209     Если (Page.IsValidPage())
211       Объявляет — const UEnum* StatusEnum = StaticEnum<EAvaRundownPageStatus>();
212       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
213       Объявляет — TArray<FText> StatusTexts;
215       Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
217         Вызывает StatusTexts.Add(StatusEnum->GetDisplayNameTextByValue(static_cast<int64>(Status.Status)))
220       Если (!StatusTexts.IsEmpty())
222         Возвращает FText::Format( LOCTEXT("StatusInfo", "Status: {0}."), FText::Join(LOCTEXT("Separator", ", "), StatusTexts) )
231 Возвращает LOCTEXT("NoStatues", "Status Information Unavailable.")
```

<a id="sym-840474"></a>

## FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 234 · function

```
FText FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonTooltip(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

AST · строки 234–272

```
236 Объявляет — static FText Error = LOCTEXT("Error", "Storm Sync Error");
237 Объявляет — static FText NeedsSync = LOCTEXT("NeedsSync", "Storm Sync Required");
238 Объявляет — static FText Syncing = LOCTEXT("Syncing", "Storm Syncing");
239 Объявляет — static FText Synced = LOCTEXT("Synced", "Storm Synced");
241 Если (const TSharedPtr<FAvaRundownTemplatePageViewImpl> PageView = InPageViewWeak.Pin())
243   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
245   Если (IsValid(Rundown))
247     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
249     Если (Page.IsValidPage())
251       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
253       Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
255         Если (Status.bNeedsSync)
257           Возвращает NeedsSync
261       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Syncing}))
263         Возвращает Syncing
266       Возвращает Synced
271 Возвращает Error
```

<a id="sym-840475"></a>

## FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.cpp, строка 274 · function

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

AST · строки 274–313

```
277 Объявляет — static const FSlateColor Error(FStyleColors::AccentRed.GetSpecifiedColor());
278 Объявляет — static const FSlateColor NeedsSync(FStyleColors::AccentYellow.GetSpecifiedColor());
279 Объявляет — static const FSlateColor Syncing(FStyleColors::AccentBlue.GetSpecifiedColor());
280 Объявляет — static const FSlateColor Synced(FStyleColors::AccentGreen.GetSpecifiedColor());
282 Если (const TSharedPtr<FAvaRundownTemplatePageViewImpl> PageView = InPageViewWeak.Pin())
284   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
286   Если (IsValid(Rundown))
288     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
290     Если (Page.IsValidPage())
292       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
294       Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
296         Если (Status.bNeedsSync)
298           Возвращает NeedsSync
302       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Syncing}))
304         Возвращает Syncing
307       Возвращает Synced
312 Возвращает Error
```

<a id="sym-840476"></a>

## FAvaRundownPageTemplateStatusColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 12 · prototype

```
FAvaRundownPageTemplateStatusColumn::UE_AVA_INHERITS(FAvaRundownPageTemplateStatusColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840477"></a>

## FAvaRundownPageTemplateStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 15 · prototype

```
FText FAvaRundownPageTemplateStatusColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840467)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840478"></a>

## FAvaRundownPageTemplateStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 16 · prototype

```
FText FAvaRundownPageTemplateStatusColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840468)

<a id="sym-840479"></a>

## FAvaRundownPageTemplateStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 17 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTemplateStatusColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840469)

<a id="sym-840480"></a>

## FAvaRundownPageTemplateStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 18 · prototype

```
TSharedRef<SWidget> FAvaRundownPageTemplateStatusColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840470)

<a id="sym-840481"></a>

## FAvaRundownPageTemplateStatusColumn::GetIsPreviewingButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 21 · prototype

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetIsPreviewingButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840471)

<a id="sym-840482"></a>

## FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 23 · prototype

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840472)

<a id="sym-840483"></a>

## FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 24 · prototype

```
FText FAvaRundownPageTemplateStatusColumn::GetAssetStatusButtonTooltip(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840473)

<a id="sym-840484"></a>

## FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 26 · prototype

```
FText FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonTooltip(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840474)

<a id="sym-840485"></a>

## FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTemplateStatusColumn.h, строка 27 · prototype

```
FSlateColor FAvaRundownPageTemplateStatusColumn::GetSyncStatusButtonColor(const TWeakPtr<FAvaRundownTemplatePageViewImpl> InPageViewWeak)
```

[Разбор связанной реализации](symbols-0841.md#sym-840475)

<a id="sym-840486"></a>

## FAvaRundownPageThumbnailColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.cpp, строка 10 · function

```
FText FAvaRundownPageThumbnailColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "PageThumbnail_Name", "Thumbnail". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("PageThumbnail_Name", "Thumbnail")
```

<a id="sym-840487"></a>

## FAvaRundownPageThumbnailColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.cpp, строка 15 · function

```
FText FAvaRundownPageThumbnailColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "PageThumbnail_Tooltip", "Preview thumbnail of the page, if available". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает LOCTEXT("PageThumbnail_Tooltip", "Preview thumbnail of the page, if available")
```

<a id="sym-840488"></a>

## FAvaRundownPageThumbnailColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.cpp, строка 20 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageThumbnailColumn::ConstructHeaderRowColumn()
```

AST · строки 20–28

```
22 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FixedWidth(70.f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840489"></a>

## FAvaRundownPageThumbnailColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.cpp, строка 30 · function

```
TSharedRef<SWidget> FAvaRundownPageThumbnailColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 30–39

```
33 Возвращает SNew(SBox) .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SAvaRundownPageThumbnail, InPageView, InRow) .ThumbnailWidgetSize(64) ]
```

<a id="sym-840490"></a>

## FAvaRundownPageThumbnailColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.h, строка 10 · prototype

```
FAvaRundownPageThumbnailColumn::UE_AVA_INHERITS(FAvaRundownPageThumbnailColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840491"></a>

## FAvaRundownPageThumbnailColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.h, строка 13 · prototype

```
FText FAvaRundownPageThumbnailColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840486)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840492"></a>

## FAvaRundownPageThumbnailColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.h, строка 14 · prototype

```
FText FAvaRundownPageThumbnailColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840487)

<a id="sym-840493"></a>

## FAvaRundownPageThumbnailColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageThumbnailColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840488)

<a id="sym-840494"></a>

## FAvaRundownPageThumbnailColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageThumbnailColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageThumbnailColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840489)

<a id="sym-840495"></a>

## FAvaRundownPageTransitionLayerColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.cpp, строка 14 · function

```
FText FAvaRundownPageTransitionLayerColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "TransitionLayerColumn_LayerName", "Layer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("TransitionLayerColumn_LayerName", "Layer")
```

<a id="sym-840496"></a>

## FAvaRundownPageTransitionLayerColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.cpp, строка 19 · function

```
FText FAvaRundownPageTransitionLayerColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "TransitionLayerColumn_ToolTip", "Transition layer name for the page". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("TransitionLayerColumn_ToolTip", "Transition layer name for the page")
```

<a id="sym-840497"></a>

## FAvaRundownPageTransitionLayerColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.cpp, строка 24 · function

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTransitionLayerColumn::ConstructHeaderRowColumn()
```

AST · строки 24–33

```
26 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.25f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-840498"></a>

## UE::AvaMediaEditor::RundownPageTransitionLayerColumn::Private::GetTransitionModeVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.cpp, строка 37 · function

```
EVisibility UE::AvaMediaEditor::RundownPageTransitionLayerColumn::Private::GetTransitionModeVisibility(FAvaRundownPageViewWeak InPageViewWeak)
```

AST · строки 37–62

```
39 Объявляет — EVisibility Visibility = EVisibility::Hidden;
40 Если (const FAvaRundownPageViewPtr PageView = InPageViewWeak.Pin())
42   Объявляет — const UAvaRundown* Rundown = PageView->GetRundown();
43   Если (IsValid(Rundown))
45     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
46     Если (Page.IsValidPage())
49       Объявляет — const int32 NumTemplates = Page.GetNumTemplates(Rundown);
50       Цикл — for (int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
52         Если (Page.GetTransitionMode(Rundown, TemplateIndex) == EAvaTransitionInstancingMode::Reuse)
54           Записывает в Visibility значение EVisibility::Visible
55           Выходит из ближайшего цикла или switch — break;
61 Возвращает Visibility
```

<a id="sym-840499"></a>

## FAvaRundownPageTransitionLayerColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.cpp, строка 65 · function

```
TSharedRef<SWidget> FAvaRundownPageTransitionLayerColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 65–88

```
67 Объявляет — using namespace UE::AvaMediaEditor::RundownPageTransitionLayerColumn::Private;
68 Объявляет — const FAvaRundownPageViewWeak PageViewWeak = InPageView;
70 Объявляет — TSharedRef<SHorizontalBox> RowWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(SImage) .Image(FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.TransitionModeReuse")) .ToolTipText(LOCTEXT("TransitionModeReuseTooltip", "Transition Mode: Reuse - Consecutive pages on the same layer will reuse the same instance.")) .Visibility_Static(&GetTransitionModeVisibility, PageViewWeak) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .Padding(UE::AvaRundown::FEditorMetrics::ColumnLeftOffset, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(InPageView, &IAvaRundownPageView::GetPageTransitionLayerNameText) ];
87 Возвращает RowWidget
```

<a id="sym-840500"></a>

## FAvaRundownPageTransitionLayerColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.h, строка 10 · prototype

```
FAvaRundownPageTransitionLayerColumn::UE_AVA_INHERITS(FAvaRundownPageTransitionLayerColumn,IAvaRundownPageViewColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840501"></a>

## FAvaRundownPageTransitionLayerColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.h, строка 13 · prototype

```
FText FAvaRundownPageTransitionLayerColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840495)

Комментарий исходника

```
~ Begin IAvaRundownPageViewColumn
```

<a id="sym-840502"></a>

## FAvaRundownPageTransitionLayerColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.h, строка 14 · prototype

```
FText FAvaRundownPageTransitionLayerColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840496)

<a id="sym-840503"></a>

## FAvaRundownPageTransitionLayerColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaRundownPageTransitionLayerColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0841.md#sym-840497)

<a id="sym-840504"></a>

## FAvaRundownPageTransitionLayerColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/AvaRundownPageTransitionLayerColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaRundownPageTransitionLayerColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

[Разбор связанной реализации](symbols-0841.md#sym-840499)

<a id="sym-840505"></a>

## IAvaRundownPageViewColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 18 · prototype

```
IAvaRundownPageViewColumn::UE_AVA_INHERITS(IAvaRundownPageViewColumn,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840506"></a>

## IAvaRundownPageViewColumn::GetColumnId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 20 · function

```
FName IAvaRundownPageViewColumn::GetColumnId() const
```

AST · строки 20–20

```
20 Возвращает GetTypeId().ToName()
```

<a id="sym-840507"></a>

## IAvaRundownPageViewColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 22 · prototype

```
FText IAvaRundownPageViewColumn::GetColumnDisplayNameText() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840508"></a>

## IAvaRundownPageViewColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 23 · prototype

```
FText IAvaRundownPageViewColumn::GetColumnToolTipText() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840509"></a>

## IAvaRundownPageViewColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 25 · prototype

```
SHeaderRow::FColumn::FArguments IAvaRundownPageViewColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840510"></a>

## IAvaRundownPageViewColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/IAvaRundownPageViewColumn.h, строка 27 · prototype

```
TSharedRef<SWidget> IAvaRundownPageViewColumn::ConstructRowWidget(const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840511"></a>

## SAvaRundownPageChannelSelector::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 14 · function

```
void SAvaRundownPageChannelSelector::Construct(const FArguments & InArgs,const FAvaRundownPageViewRef & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 14–40

```
16 Вызывает UpdateChannelNames()
18 Объявляет — const TSharedRef<IAvaRundownInstancedPageView> InstancedPageView = StaticCastSharedRef<IAvaRundownInstancedPageView>( StaticCastSharedRef<FAvaRundownInstancedPageViewImpl>( StaticCastSharedRef<FAvaRundownPageViewImpl>(InPageView) ) );
24 Записывает в PageViewWeak значение InstancedPageView
25 Записывает в PageViewRowWeak значение InRow
27 Операция — ChildSlot [ SAssignNew(ChannelCombo, SComboBox<FName>) .InitiallySelectedItem(InstancedPageView->GetChannelName()) .OptionsSource(&ChannelNames) .OnGenerateWidget(this, &SAvaRundownPageChannelSelector::GenerateChannelWidget) .OnSelectionChanged(this, &SAvaRundownPageChannelSelector::OnChannelSelectionChanged) .OnComboBoxOpening(this, &SAvaRundownPageChannelSelector::OnComboBoxOpening) [ SNew(STextBlock) .Text(this, &SAvaRundownPageChannelSelector::GetCurrentChannelName) ] ]
```

<a id="sym-840512"></a>

## SAvaRundownPageChannelSelector::GenerateChannelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 42 · function

```
TSharedRef<SWidget> SAvaRundownPageChannelSelector::GenerateChannelWidget(FName InChannelName)
```

AST · строки 42–46

```
44 Возвращает SNew(STextBlock) .Text(FText::FromName(InChannelName))
```

<a id="sym-840513"></a>

## SAvaRundownPageChannelSelector::OnChannelSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 48 · function

```
void SAvaRundownPageChannelSelector::OnChannelSelectionChanged(SComboBox<FName>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 48–54

```
50 Если (const FAvaRundownInstancedPageViewPtr PageView = PageViewWeak.Pin())
52   Вызывает PageView->SetChannel(InProposedSelection)
```

<a id="sym-840514"></a>

## SAvaRundownPageChannelSelector::GetCurrentChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 56 · function

```
FText SAvaRundownPageChannelSelector::GetCurrentChannelName() const
```

AST · строки 56–63

```
58 Если (const FAvaRundownInstancedPageViewPtr PageView = PageViewWeak.Pin())
60   Возвращает FText::FromName(PageView->GetChannelName())
62 Возвращает FText::GetEmpty()
```

<a id="sym-840515"></a>

## SAvaRundownPageChannelSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 65 · function

```
void SAvaRundownPageChannelSelector::OnComboBoxOpening()
```

AST · строки 65–78

```
67 Вызывает UpdateChannelNames()
69 Объявляет — const FAvaRundownInstancedPageViewPtr PageView = PageViewWeak.Pin();
71 Если (!PageView.IsValid())
73   Завершает вызов без значения
76 Вызывает check(ChannelCombo.IsValid())
77 Вызывает ChannelCombo->SetSelectedItem(PageView->GetChannelName())
```

<a id="sym-840516"></a>

## SAvaRundownPageChannelSelector::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.cpp, строка 80 · function

```
void SAvaRundownPageChannelSelector::UpdateChannelNames()
```

AST · строки 80–93

```
82 Объявляет — const UAvaBroadcast& AvaBroadcast = UAvaBroadcast::Get();
83 Вызывает ChannelNames.Reset(AvaBroadcast.GetChannelNameCount())
85 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < AvaBroadcast.GetChannelNameCount(); ++ChannelIndex)
87   Объявляет — const FName ChannelName = AvaBroadcast.GetChannelName(ChannelIndex);
88   Если (AvaBroadcast.GetChannelType(ChannelName) == EAvaBroadcastChannelType::Program)
90     Вызывает ChannelNames.Add(ChannelName)
```

<a id="sym-840517"></a>

## SAvaRundownPageChannelSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 21 · function

```
SAvaRundownPageChannelSelector::SLATE_BEGIN_ARGS(SAvaRundownPageChannelSelector)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-840518"></a>

## SAvaRundownPageChannelSelector::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 22 · prototype

```
SAvaRundownPageChannelSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840519"></a>

## SAvaRundownPageChannelSelector::GenerateChannelWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 27 · prototype

```
TSharedRef<SWidget> SAvaRundownPageChannelSelector::GenerateChannelWidget(FName InChannelName)
```

[Разбор связанной реализации](symbols-0841.md#sym-840512)

<a id="sym-840520"></a>

## SAvaRundownPageChannelSelector::OnChannelSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 29 · prototype

```
void SAvaRundownPageChannelSelector::OnChannelSelectionChanged(SComboBox<FName>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0841.md#sym-840513)

<a id="sym-840521"></a>

## SAvaRundownPageChannelSelector::GetCurrentChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 31 · prototype

```
FText SAvaRundownPageChannelSelector::GetCurrentChannelName() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840514)

<a id="sym-840522"></a>

## SAvaRundownPageChannelSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 33 · prototype

```
void SAvaRundownPageChannelSelector::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0841.md#sym-840515)

<a id="sym-840523"></a>

## SAvaRundownPageChannelSelector::UpdateChannelNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageChannelSelector.h, строка 36 · prototype

```
void SAvaRundownPageChannelSelector::UpdateChannelNames()
```

[Разбор связанной реализации](symbols-0841.md#sym-840516)

<a id="sym-840524"></a>

## SAvaRundownPageId::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 11 · function

```
void SAvaRundownPageId::Construct(const FArguments & InArgs,const FAvaRundownPageViewPtr & InPageView)
```

AST · строки 11–26

```
13 Записывает в PageViewWeak значение InPageView
15 Вызывает InPageView->GetOnRenumber().AddSP(this, &SAvaRundownPageId::OnRenumberAction)
17 Операция — ChildSlot [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(InPageView.Get(), &IAvaRundownPageView::GetPageIdText) .OnTextCommitted(this, &SAvaRundownPageId::OnTextCommitted) .OnVerifyTextChanged(this, &SAvaRundownPageId::OnVerifyTextChanged) .OnEnterEditingMode(this, &SAvaRundownPageId::OnEnterEditingMode) .OnExitEditingMode(this, &SAvaRundownPageId::OnExitEditingMode) ]
```

<a id="sym-840525"></a>

## SAvaRundownPageId::~SAvaRundownPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 28 · function

```
SAvaRundownPageId::~SAvaRundownPageId()
```

AST · строки 28–34

```
30 Если (PageViewWeak.IsValid())
32   Вызывает PageViewWeak.Pin()->GetOnRenumber().RemoveAll(this)
```

<a id="sym-840526"></a>

## SAvaRundownPageId::OnRenumberAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 36 · function

```
void SAvaRundownPageId::OnRenumberAction(EAvaRundownPageActionState InRenumberAction)
```

AST · строки 36–43

```
38 Если (InRenumberAction == EAvaRundownPageActionState::Requested)
40   Вызывает check(InlineTextBlock.IsValid())
41   Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-840527"></a>

## SAvaRundownPageId::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 45 · function

```
void SAvaRundownPageId::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 45–74

```
47 Объявляет — const FAvaRundownPageViewPtr PageView = PageViewWeak.Pin();
49 Если (!PageView)
51   Завершает вызов без значения
54 Выбор ветви — switch (InCommitInfo)
56   Ветка ETextCommit::OnEnter
59   Ветка ETextCommit::OnUserMovedFocus
60     Вызывает RenumberPageId(InText, PageView)
61     Вызывает PageView->GetOnRenumber().Broadcast(EAvaRundownPageActionState::Completed)
62     Выходит из ближайшего цикла или switch — break;
64   Ветка ETextCommit::Default
67   Ветка ETextCommit::OnCleared
70   Ветка default
71     Вызывает PageView->GetOnRenumber().Broadcast(EAvaRundownPageActionState::Cancelled)
72     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-840528"></a>

## SAvaRundownPageId::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 76 · function

```
bool SAvaRundownPageId::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 76–105

```
78 Объявляет — const FString String = InText.ToString();
80 Если (!String.IsNumeric())
82   Записывает в OutErrorMessage значение LOCTEXT("NonNumericError", "Text is not Numeric")
83   Возвращает false
86 Объявляет — UAvaRundown* const Rundown = PageViewWeak.IsValid() ? PageViewWeak.Pin()->GetRundown() : nullptr;
90 Если (!Rundown)
92   Записывает в OutErrorMessage значение LOCTEXT("NoRundown", "No Rundown found for Item")
93   Возвращает false
96 Объявляет — const int32 Id = FCString::Atoi(*String);
98 Если (Rundown->GetPage(Id).IsValidPage())
100   Записывает в OutErrorMessage значение LOCTEXT("ExistingPageWithId", "A Page already exists with input Id")
101   Возвращает false
104 Возвращает true
```

<a id="sym-840529"></a>

## SAvaRundownPageId::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 107 · function

```
void SAvaRundownPageId::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в bInEditingMode значение true
```

<a id="sym-840530"></a>

## SAvaRundownPageId::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 112 · function

```
void SAvaRundownPageId::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в bInEditingMode значение false
```

<a id="sym-840531"></a>

## SAvaRundownPageId::RenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.cpp, строка 117 · function

```
void SAvaRundownPageId::RenumberPageId(const FText & InText,const FAvaRundownPageViewPtr & InPageView)
```

AST · строки 117–136

```
119 Объявляет — const FString String = InText.ToString();
120 Вызывает check(String.IsNumeric())
122 Объявляет — UAvaRundown* const Rundown = InPageView->GetRundown();
123 Вызывает check(Rundown)
125 Объявляет — const int32 Id = FCString::Atoi(*String);
127 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenumberPageId", "Renumber Page Id"));
128 Вызывает Rundown->Modify()
130 Объявляет — const bool bResult = Rundown->RenumberPageId(InPageView->GetPageId(), Id);
132 Если (!bResult)
134   Вызывает Transaction.Cancel()
```

<a id="sym-840532"></a>

## SAvaRundownPageId::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 17 · function

```
SAvaRundownPageId::SLATE_BEGIN_ARGS(SAvaRundownPageId)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-840533"></a>

## SAvaRundownPageId::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 18 · prototype

```
SAvaRundownPageId::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840534"></a>

## SAvaRundownPageId::OnRenumberAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 24 · prototype

```
void SAvaRundownPageId::OnRenumberAction(EAvaRundownPageActionState InRenumberAction)
```

[Разбор связанной реализации](symbols-0841.md#sym-840526)

<a id="sym-840535"></a>

## SAvaRundownPageId::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 26 · prototype

```
void SAvaRundownPageId::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0841.md#sym-840527)

<a id="sym-840536"></a>

## SAvaRundownPageId::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 28 · prototype

```
bool SAvaRundownPageId::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0841.md#sym-840528)

<a id="sym-840537"></a>

## SAvaRundownPageId::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 30 · prototype

```
void SAvaRundownPageId::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0841.md#sym-840529)

<a id="sym-840538"></a>

## SAvaRundownPageId::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 32 · prototype

```
void SAvaRundownPageId::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0841.md#sym-840530)

<a id="sym-840539"></a>

## SAvaRundownPageId::RenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageId.h, строка 34 · prototype

```
void SAvaRundownPageId::RenumberPageId(const FText & InText,const FAvaRundownPageViewPtr & InPageView)
```

[Разбор связанной реализации](symbols-0841.md#sym-840531)

<a id="sym-840540"></a>

## SAvaRundownPageName::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 10 · function

```
void SAvaRundownPageName::Construct(const FArguments & InArgs,const FAvaRundownPageViewPtr & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 10–28

```
12 Записывает в PageViewWeak значение InPageView
13 Записывает в PageViewRowWeak значение InRow
15 Вызывает InPageView->GetOnRename().AddSP(this, &SAvaRundownPageName::OnRenameAction)
17 Операция — ChildSlot [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Text(InPageView.Get(), &IAvaRundownPageView::GetPageDescription) .OnTextCommitted(this, &SAvaRundownPageName::OnTextCommitted) .OnVerifyTextChanged(this, &SAvaRundownPageName::OnVerifyTextChanged) .OnEnterEditingMode(this, &SAvaRundownPageName::OnEnterEditingMode) .OnExitEditingMode(this, &SAvaRundownPageName::OnExitEditingMode) .IsSelected(InRow.Get(), &SAvaRundownPageViewRow::IsSelectedExclusively) .IsReadOnly(this, &SAvaRundownPageName::IsReadOnly) ]
```

<a id="sym-840541"></a>

## SAvaRundownPageName::~SAvaRundownPageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 30 · function

```
SAvaRundownPageName::~SAvaRundownPageName()
```

AST · строки 30–36

```
32 Если (PageViewWeak.IsValid())
34   Вызывает PageViewWeak.Pin()->GetOnRename().RemoveAll(this)
```

<a id="sym-840542"></a>

## SAvaRundownPageName::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 38 · function

```
void SAvaRundownPageName::OnRenameAction(EAvaRundownPageActionState InRenameAction)
```

AST · строки 38–46

```
40 Если (InRenameAction == EAvaRundownPageActionState::Requested)
42   Вызывает check(InlineTextBlock.IsValid())
43   Записывает в bIsReadOnly значение false
44   Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-840543"></a>

## SAvaRundownPageName::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 48 · function

```
void SAvaRundownPageName::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 48–73

```
50 Если (const FAvaRundownPageViewPtr PageView = PageViewWeak.Pin())
52   Выбор ветви — switch (InCommitInfo)
54     Ветка ETextCommit::OnEnter
57     Ветка ETextCommit::OnUserMovedFocus
58       Вызывает RenamePage(InText, PageView)
59       Вызывает PageView->GetOnRename().Broadcast(EAvaRundownPageActionState::Completed)
60       Выходит из ближайшего цикла или switch — break;
62     Ветка ETextCommit::Default
65     Ветка ETextCommit::OnCleared
68     Ветка default
69       Вызывает PageView->GetOnRename().Broadcast(EAvaRundownPageActionState::Cancelled)
70       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-840544"></a>

## SAvaRundownPageName::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 75 · function

```
bool SAvaRundownPageName::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-840545"></a>

## SAvaRundownPageName::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 80 · function

```
void SAvaRundownPageName::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в bInEditingMode значение true
```

<a id="sym-840546"></a>

## SAvaRundownPageName::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 85 · function

```
void SAvaRundownPageName::OnExitEditingMode()
```

AST · строки 85–89

```
87 Записывает в bInEditingMode значение false
88 Записывает в bIsReadOnly значение true
```

<a id="sym-840547"></a>

## SAvaRundownPageName::RenamePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 91 · function

```
void SAvaRundownPageName::RenamePage(const FText & InText,const FAvaRundownPageViewPtr & InPageView)
```

AST · строки 91–100

```
93 Вызывает check(InPageView.IsValid())
95 Объявляет — const bool bRenameSuccessful = InPageView->RenameFriendlyName(InText);
96 Если (bRenameSuccessful)
98   Вызывает FSlateApplication::Get().ClearKeyboardFocus(EFocusCause::Mouse)
```

<a id="sym-840548"></a>

## SAvaRundownPageName::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.cpp, строка 102 · function

```
bool SAvaRundownPageName::IsReadOnly() const
```

AST · строки 102–105

```
104 Возвращает bIsReadOnly
```

<a id="sym-840549"></a>

## SAvaRundownPageName::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 19 · function

```
SAvaRundownPageName::SLATE_BEGIN_ARGS(SAvaRundownPageName)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-840550"></a>

## SAvaRundownPageName::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 20 · prototype

```
SAvaRundownPageName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840551"></a>

## SAvaRundownPageName::OnRenameAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 26 · prototype

```
void SAvaRundownPageName::OnRenameAction(EAvaRundownPageActionState InRenameAction)
```

[Разбор связанной реализации](symbols-0841.md#sym-840542)

<a id="sym-840552"></a>

## SAvaRundownPageName::OnTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 28 · prototype

```
void SAvaRundownPageName::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0841.md#sym-840543)

<a id="sym-840553"></a>

## SAvaRundownPageName::OnVerifyTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 29 · prototype

```
bool SAvaRundownPageName::OnVerifyTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0841.md#sym-840544)

<a id="sym-840554"></a>

## SAvaRundownPageName::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 31 · prototype

```
void SAvaRundownPageName::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0841.md#sym-840545)

<a id="sym-840555"></a>

## SAvaRundownPageName::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 32 · prototype

```
void SAvaRundownPageName::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0841.md#sym-840546)

<a id="sym-840556"></a>

## SAvaRundownPageName::RenamePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 34 · prototype

```
void SAvaRundownPageName::RenamePage(const FText & InText,const FAvaRundownPageViewPtr & InPageView)
```

[Разбор связанной реализации](symbols-0841.md#sym-840547)

<a id="sym-840557"></a>

## SAvaRundownPageName::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageName.h, строка 36 · prototype

```
bool SAvaRundownPageName::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840548)

<a id="sym-840558"></a>

## SAvaRundownPageThumbnail::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.cpp, строка 14 · function

```
void SAvaRundownPageThumbnail::Construct(const FArguments & InArgs,const FAvaRundownPageViewPtr & InPageView,const TSharedPtr<SAvaRundownPageViewRow> & InRow)
```

AST · строки 14–47

```
16 Записывает в PageViewWeak значение InPageView
17 Записывает в PageViewRowWeak значение InRow
18 Записывает в ThumbnailWidgetSize значение InArgs._ThumbnailWidgetSize
20 Вызывает InitThumbnailWidget()
22 Операция — ChildSlot [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.AssetTileItem.DropShadow")) [ SNew(SBox) .Padding(0.0f) .WidthOverride(ThumbnailWidgetSize) .HeightOverride(ThumbnailWidgetSize) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("ContentBrowser.AssetTileItem.ThumbnailAreaBackground")) [ ThumbnailWidget.ToSharedRef() ] ] ] ] ]
```

<a id="sym-840559"></a>

## SAvaRundownPageThumbnail::OnAssetUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.cpp, строка 49 · function

```
void SAvaRundownPageThumbnail::OnAssetUpdate(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,EAvaRundownPageChanges InPageChangeType)
```

AST · строки 49–81

```
51 Если (!EnumHasAnyFlags(InPageChangeType, EAvaRundownPageChanges::Blueprint|EAvaRundownPageChanges::Commands) || !InRundown)
53   Завершает вызов без значения
56 Если (const TSharedPtr<IAvaRundownPageView> PageView = PageViewWeak.Pin())
58   Объявляет — int32 PageIdToCheck = PageView->GetPageId();
59   Если (!PageView->IsTemplate())
61     Записывает в PageIdToCheck значение InRundown->GetPage(PageView->GetPageId()).GetTemplateId()
64   Если (AssetThumbnail.IsValid() && InPage.IsValidPage() && InPage.IsTemplate() && PageIdToCheck == InPage.GetPageId())
66     Объявляет — FSoftObjectPath AssetPath = InPage.GetAssetPath(InRundown);
68     Если (AssetPath.IsNull() && InPage.HasCommands(InRundown))
70       Записывает в AssetPath значение FSoftObjectPath(InRundown)
73     Объявляет — const FAssetData Data = IAssetRegistry::Get()->GetAssetByObjectPath(AssetPath);
75     Вызывает AssetThumbnail->SetAsset(Data)
76     Вызывает AssetThumbnail->RefreshThumbnail()
78     Записывает в bWasAssetLoaded значение false
```

<a id="sym-840560"></a>

## SAvaRundownPageThumbnail::InitThumbnailWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.cpp, строка 83 · function

```
void SAvaRundownPageThumbnail::InitThumbnailWidget()
```

AST · строки 83–133

```
85 Если (const TSharedPtr<IAvaRundownPageView> PageView = PageViewWeak.Pin())
87   Если (UAvaRundown* Rundown = PageView->GetRundown())
89     Вызывает Rundown->GetOnPagesChanged().AddSP(this, &SAvaRundownPageThumbnail::OnAssetUpdate)
91     Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageView->GetPageId());
92     Если (!PageView->IsTemplate())
94       Записывает в Page значение Rundown->GetPage(Page.GetTemplateId())
97     Объявляет — FSoftObjectPath AssetPath = Page.GetAssetPath(Rundown);
98     Если (AssetPath.IsNull() && Page.HasCommands(Rundown))
100       Записывает в AssetPath значение FSoftObjectPath(Rundown)
103     Объявляет — const FAssetData Data = IAssetRegistry::Get()->GetAssetByObjectPath(AssetPath);
106     Записывает в AssetThumbnail значение MakeShared<FAssetThumbnail>(Data, ThumbnailWidgetSize * 2, ThumbnailWidgetSize * 2, UThumbnailManager::Get().GetSharedThumbnailPool())
107     Вызывает AssetThumbnail->SetRealTime(false)
109     Записывает в ThumbnailWidget значение AssetThumbnail->MakeThumbnailWidget()
111     Записывает в Tooltip значение FSlateApplication::Get().MakeToolTip(NSLOCTEXT("SAvaRundownPageThumbnail", "SAvaRundownPageThumbnail_Tooltip", "Tooltip"))
112     Вызывает Tooltip->SetContentWidget(SNew(SBox) .Padding(0.0f) .WidthOverride(ThumbnailWidgetSize * 2) .HeightOverride(ThumbnailWidgetSize * 2) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .StretchDirection(EStretchDirection::Both) [ AssetThumbnail->MakeThumbnailWidget() ] ])
125     Вызывает ThumbnailWidget->SetToolTip(Tooltip)
129 Если (!ThumbnailWidget.IsValid())
131   Записывает в ThumbnailWidget значение SNullWidget::NullWidget
```

<a id="sym-840561"></a>

## SAvaRundownPageThumbnail::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.cpp, строка 135 · function

```
void SAvaRundownPageThumbnail::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 135–142

```
137 Если (!bWasAssetLoaded && AssetThumbnail->GetAsset())
139   Записывает в bWasAssetLoaded значение true
140   Вызывает AssetThumbnail->RefreshThumbnail()
```

<a id="sym-840562"></a>

## SAvaRundownPageThumbnail::~SAvaRundownPageThumbnail

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.cpp, строка 144 · function

```
SAvaRundownPageThumbnail::~SAvaRundownPageThumbnail()
```

AST · строки 144–153

```
146 Если (const TSharedPtr<IAvaRundownPageView> PageView = PageViewWeak.Pin())
148   Если (UAvaRundown* Rundown = PageView->GetRundown())
150     Вызывает Rundown->GetOnPagesChanged().RemoveAll(this)
```

<a id="sym-840563"></a>

## SAvaRundownPageThumbnail::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.h, строка 19 · function

```
SAvaRundownPageThumbnail::SLATE_BEGIN_ARGS(SAvaRundownPageThumbnail)
```

AST · строки 19–21

```
20 Инициализирует — : _ThumbnailWidgetSize(64)
21 Пустое тело функции.
```

<a id="sym-840564"></a>

## SAvaRundownPageThumbnail::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.h, строка 23 · prototype

```
SAvaRundownPageThumbnail::SLATE_ARGUMENT(int32,ThumbnailWidgetSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-840565"></a>

## SAvaRundownPageThumbnail::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.h, строка 29 · prototype

```
void SAvaRundownPageThumbnail::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0841.md#sym-840561)

<a id="sym-840566"></a>

## SAvaRundownPageThumbnail::OnAssetUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.h, строка 33 · prototype

```
void SAvaRundownPageThumbnail::OnAssetUpdate(const UAvaRundown * InRundown,const FAvaRundownPage & InPage,EAvaRundownPageChanges InPageChangeType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840559)

<a id="sym-840567"></a>

## SAvaRundownPageThumbnail::InitThumbnailWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Columns/Slate/SAvaRundownPageThumbnail.h, строка 35 · prototype

```
void SAvaRundownPageThumbnail::InitThumbnailWidget()
```

[Разбор связанной реализации](symbols-0841.md#sym-840560)

<a id="sym-840568"></a>

## FAvaRundownInstancedPageViewImpl::FAvaRundownInstancedPageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 14 · function

```
FAvaRundownInstancedPageViewImpl::FAvaRundownInstancedPageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

AST · строки 14–17

```
15 Инициализирует — : FAvaRundownPageViewImpl(InPageId, InRundown, InPageList)
16 Пустое тело функции.
```

<a id="sym-840569"></a>

## FAvaRundownInstancedPageViewImpl::OnPlayButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 19 · function

```
FReply FAvaRundownInstancedPageViewImpl::OnPlayButtonClicked()
```

AST · строки 19–52

```
21 Объявляет — UAvaRundown* Rundown = GetRundown();
23 Если (IsValid(Rundown))
25   Объявляет — const FAvaRundownPage& Page = GetPage();
27   Если (Page.IsValidPage())
29     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageProgramStatuses(Rundown);
30     Объявляет — FModifierKeysState KeyState = FSlateApplication::Get().GetModifierKeys();
32     Объявляет — const bool bContinue = KeyState.IsControlDown() || KeyState.IsCommandDown();
34     Если (bContinue)
36       Вызывает Rundown->ContinuePage(Page.GetPageId(), false)
38     Иначе
38       Если (FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Playing}))
40         Вызывает Rundown->PlayPage(Page.GetPageId(), EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
42       Иначе
44         Вызывает Rundown->PlayPage(Page.GetPageId(), EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
47     Возвращает FReply::Handled()
51 Возвращает FReply::Unhandled()
```

<a id="sym-840570"></a>

## FAvaRundownInstancedPageViewImpl::CanPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 54 · function

```
bool FAvaRundownInstancedPageViewImpl::CanPlay() const
```

AST · строки 54–92

```
56 Объявляет — UAvaRundown* Rundown = GetRundown();
58 Если (IsValid(Rundown))
60   Объявляет — const FAvaRundownPage& Page = GetPage();
62   Если (Page.IsValidPage())
64     Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(Page.GetChannelName());
66     Если (Channel.GetMediaOutputs().Num() == 0)
68       Возвращает false
71     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageProgramStatuses(Rundown);
73     Объявляет — const bool bHasError = FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Loading, EAvaRundownPageStatus::Missing, EAvaRundownPageStatus::Syncing, EAvaRundownPageStatus::Unknown});
76     Если (bHasError)
78       Возвращает false
81     Объявляет — const bool bCanPlay = FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Available, EAvaRundownPageStatus::Loaded, EAvaRundownPageStatus::Playing, EAvaRundownPageStatus::NeedsSync});
84     Если (bCanPlay)
86       Возвращает true
91 Возвращает false
```

<a id="sym-840571"></a>

## FAvaRundownInstancedPageViewImpl::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 94 · function

```
ECheckBoxState FAvaRundownInstancedPageViewImpl::IsEnabled() const
```

AST · строки 94–102

```
96 Объявляет — const FAvaRundownPage& Page = GetPage();
97 Если (Page.IsValidPage() && Page.IsEnabled())
99   Возвращает ECheckBoxState::Checked
101 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-840572"></a>

## FAvaRundownInstancedPageViewImpl::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 104 · function

```
void FAvaRundownInstancedPageViewImpl::SetEnabled(ECheckBoxState InState)
```

AST · строки 104–117

```
106 Если (!IsPageSelected())
108   Вызывает SetPageSelection(EAvaRundownPageViewSelectionChangeType::ReplaceSelection)
111 Вызывает PerformWorkOnPages(LOCTEXT("SetEnabled", "Set Enabled"), [InState](FAvaRundownPage& InPage)->bool { InPage.SetEnabled(InState == ECheckBoxState::Checked); return true; })
```

<a id="sym-840573"></a>

## FAvaRundownInstancedPageViewImpl::SetEnabled::__anon1ec41e960102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 113 · function

```
bool FAvaRundownInstancedPageViewImpl::SetEnabled::__anon1ec41e960102(FAvaRundownPage& InPage)
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [InState]
114 Вызывает InPage.SetEnabled(InState == ECheckBoxState::Checked)
115 Возвращает true
```

<a id="sym-840574"></a>

## FAvaRundownInstancedPageViewImpl::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 119 · function

```
FName FAvaRundownInstancedPageViewImpl::GetChannelName() const
```

AST · строки 119–123

```
121 Объявляет — const FAvaRundownPage& Page = GetPage();
122 Возвращает Page.IsValidPage() ? Page.GetChannelName() : FName()
```

<a id="sym-840575"></a>

## FAvaRundownInstancedPageViewImpl::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 125 · function

```
bool FAvaRundownInstancedPageViewImpl::SetChannel(FName InChannel)
```

AST · строки 125–139

```
127 Если (!IsPageSelected())
129   Вызывает SetPageSelection(EAvaRundownPageViewSelectionChangeType::ReplaceSelection)
132 Возвращает PerformWorkOnPages(LOCTEXT("SetChannel", "Set Channel"), [this, InChannel](FAvaRundownPage& InPage)->bool { InPage.SetChannelName(InChannel); GetRundown()->GetOnPagesChanged().Broadcast(GetRundown(), InPage, EAvaRundownPageChanges::Channel); return true; })
```

<a id="sym-840576"></a>

## FAvaRundownInstancedPageViewImpl::SetChannel::__anon1ec41e960202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 134 · function

```
bool FAvaRundownInstancedPageViewImpl::SetChannel::__anon1ec41e960202(FAvaRundownPage& InPage)
```

Лямбда AST · строки 134–138

```
133 Захват лямбды — [this, InChannel]
135 Вызывает InPage.SetChannelName(InChannel)
136 Вызывает GetRundown()->GetOnPagesChanged().Broadcast(GetRundown(), InPage, EAvaRundownPageChanges::Channel)
137 Возвращает true
```

<a id="sym-840577"></a>

## FAvaRundownInstancedPageViewImpl::GetTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 141 · function

```
const FAvaRundownPage & FAvaRundownInstancedPageViewImpl::GetTemplate() const
```

Границы Ctags · строки 141–166

```
143 Объявляет — UAvaRundown* Rundown = RundownWeak.Get();
145 Если (IsValid(Rundown))
147   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
149   Если (Page.IsValidPage())
151     Если (Page.IsTemplate())
153       Возвращает Page
156     Объявляет — const FAvaRundownPage& Template = Rundown->GetPage(Page.GetTemplateId());
158     Если (Template.IsValidPage())
160       Возвращает Template
165 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840578"></a>

## FAvaRundownInstancedPageViewImpl::GetTemplateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 168 · function

```
FText FAvaRundownInstancedPageViewImpl::GetTemplateDescription() const
```

AST · строки 168–182

```
170 Объявляет — const FAvaRundownPage& Template = GetTemplate();
172 Если (!Template.IsValidPage())
174   Возвращает FText::GetEmpty()
177 Возвращает FText::Format( LOCTEXT("TemplateFormat", "{0}: {1}"), FText::AsNumber(Template.GetPageId(), &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions), Template.GetPageDescription() )
```

<a id="sym-840579"></a>

## FAvaRundownInstancedPageViewImpl::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 184 · function

```
bool FAvaRundownInstancedPageViewImpl::IsTemplate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 184–187

```
186 Возвращает false
```

<a id="sym-840580"></a>

## FAvaRundownInstancedPageViewImpl::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.cpp, строка 189 · function

```
bool FAvaRundownInstancedPageViewImpl::IsComboTemplate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–192

```
191 Возвращает false
```

<a id="sym-840581"></a>

## FAvaRundownInstancedPageViewImpl::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 11 · prototype

```
FAvaRundownInstancedPageViewImpl::UE_AVA_INHERITS(FAvaRundownInstancedPageViewImpl,FAvaRundownPageViewImpl,IAvaRundownInstancedPageView)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840582"></a>

## FAvaRundownInstancedPageViewImpl::FAvaRundownInstancedPageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 13 · prototype

```
FAvaRundownInstancedPageViewImpl::FAvaRundownInstancedPageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

[Разбор связанной реализации](symbols-0841.md#sym-840568)

<a id="sym-840583"></a>

## FAvaRundownInstancedPageViewImpl::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 15 · prototype

```
bool FAvaRundownInstancedPageViewImpl::IsTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840579)

<a id="sym-840584"></a>

## FAvaRundownInstancedPageViewImpl::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 16 · prototype

```
bool FAvaRundownInstancedPageViewImpl::IsComboTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840580)

<a id="sym-840585"></a>

## FAvaRundownInstancedPageViewImpl::OnPlayButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 18 · prototype

```
FReply FAvaRundownInstancedPageViewImpl::OnPlayButtonClicked()
```

[Разбор связанной реализации](symbols-0841.md#sym-840569)

<a id="sym-840586"></a>

## FAvaRundownInstancedPageViewImpl::CanPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 19 · prototype

```
bool FAvaRundownInstancedPageViewImpl::CanPlay() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840570)

<a id="sym-840587"></a>

## FAvaRundownInstancedPageViewImpl::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 21 · prototype

```
ECheckBoxState FAvaRundownInstancedPageViewImpl::IsEnabled() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840571)

<a id="sym-840588"></a>

## FAvaRundownInstancedPageViewImpl::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 22 · prototype

```
void FAvaRundownInstancedPageViewImpl::SetEnabled(ECheckBoxState InState)
```

[Разбор связанной реализации](symbols-0841.md#sym-840572)

<a id="sym-840589"></a>

## FAvaRundownInstancedPageViewImpl::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 24 · prototype

```
FName FAvaRundownInstancedPageViewImpl::GetChannelName() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840574)

<a id="sym-840590"></a>

## FAvaRundownInstancedPageViewImpl::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 25 · prototype

```
bool FAvaRundownInstancedPageViewImpl::SetChannel(FName InChannel)
```

[Разбор связанной реализации](symbols-0841.md#sym-840575)

<a id="sym-840591"></a>

## FAvaRundownInstancedPageViewImpl::GetTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 27 · prototype

```
const FAvaRundownPage & FAvaRundownInstancedPageViewImpl::GetTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840577)

<a id="sym-840592"></a>

## FAvaRundownInstancedPageViewImpl::GetTemplateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownInstancedPageViewImpl.h, строка 28 · prototype

```
FText FAvaRundownInstancedPageViewImpl::GetTemplateDescription() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840578)

<a id="sym-840593"></a>

## UE::AvaMediaEditor::RundownPageViewImpl::AppendWithSeparator

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 20 · function

```
void UE::AvaMediaEditor::RundownPageViewImpl::AppendWithSeparator(FString & InDestinationString,const FString & InStringToAdd,const FString & InSeparator=ListSeparator)
```

AST · строки 20–27

```
22 Если (!InDestinationString.IsEmpty())
24   Обновляет InDestinationString операцией += с InSeparator
26 Обновляет InDestinationString операцией += с InStringToAdd
```

<a id="sym-840594"></a>

## FAvaRundownPageViewImpl::FAvaRundownPageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 30 · function

```
FAvaRundownPageViewImpl::FAvaRundownPageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

AST · строки 30–35

```
31 Инициализирует — : PageId(InPageId) , RundownWeak(InRundown) , PageListWeak(InPageList)
34 Пустое тело функции.
```

<a id="sym-840595"></a>

## FAvaRundownPageViewImpl::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 37 · function

```
UAvaRundown * FAvaRundownPageViewImpl::GetRundown() const
```

Возвращает результат RundownWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает RundownWeak.Get()
```

<a id="sym-840596"></a>

## FAvaRundownPageViewImpl::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 42 · function

```
int32 FAvaRundownPageViewImpl::GetPageId() const
```

AST · строки 42–48

```
44 Объявляет — const FAvaRundownPage& Page = GetPage();
45 Возвращает Page.IsValidPage() ? Page.GetPageId() : FAvaRundownPage::InvalidPageId
```

<a id="sym-840597"></a>

## FAvaRundownPageViewImpl::GetPageIdText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 50 · function

```
FText FAvaRundownPageViewImpl::GetPageIdText() const
```

AST · строки 50–56

```
52 Объявляет — const int32 Id = GetPageId();
53 Возвращает Id != FAvaRundownPage::InvalidPageId ? FText::AsNumber(Id, &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions) : LOCTEXT("InvalidIdText", "(invalid)")
```

<a id="sym-840598"></a>

## FAvaRundownPageViewImpl::GetPageNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 58 · function

```
FText FAvaRundownPageViewImpl::GetPageNameText() const
```

AST · строки 58–65

```
60 Объявляет — const FAvaRundownPage& Page = GetPage();
62 Возвращает Page.IsValidPage() ? FText::FromString(Page.GetPageName()) : FText()
```

<a id="sym-840599"></a>

## FAvaRundownPageViewImpl::GetPageTransitionLayerNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 67 · function

```
FText FAvaRundownPageViewImpl::GetPageTransitionLayerNameText() const
```

AST · строки 67–104

```
69 Объявляет — using namespace UE::AvaMediaEditor::RundownPageViewImpl;
71 Если (const UAvaRundown* Rundown = RundownWeak.Get())
73   Объявляет — const FAvaRundownPage& Page = GetPage();
74   Если (Page.IsValidPage())
76     Объявляет — FString TransitionLayers;
79     Если (Page.HasTransitionLogic(Rundown))
81       Объявляет — const int32 NumTemplates = Page.GetNumTemplates(Rundown);
82       Цикл — for (int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
84         Вызывает AppendWithSeparator(TransitionLayers, Page.GetTransitionLayer(Rundown, TemplateIndex).ToString())
89     Вызывает Page.ForEachInstancedCommands([&TransitionLayers](const FAvaRundownPageCommand& InCommand, const FAvaRundownPage&) { const FString CommandLayersString = InCommand.GetTransitionLayerString(ListSeparator); if (!CommandLayersString.IsEmpty()) { AppendWithSeparator(TransitionLayers, CommandLayersString); } }, Rundown, /*bInDirectOnly*/ false)
98     Возвращает !TransitionLayers.IsEmpty() ? FText::FromString(TransitionLayers) : LOCTEXT("PageTransitionLayerText_NA", "N/A")
103 Возвращает LOCTEXT("PageTransitionLayerText_Invalid", "(invalid)")
```

<a id="sym-840600"></a>

## FAvaRundownPageViewImpl::GetPageTransitionLayerNameText::__anon3d1b739d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 90 · function

```
FAvaRundownPageViewImpl::GetPageTransitionLayerNameText::__anon3d1b739d0102(const FAvaRundownPageCommand& InCommand, const FAvaRundownPage&)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — [&TransitionLayers]
91 Объявляет — const FString CommandLayersString = InCommand.GetTransitionLayerString(ListSeparator);
92 Если (!CommandLayersString.IsEmpty())
94   Вызывает AppendWithSeparator(TransitionLayers, CommandLayersString)
```

<a id="sym-840601"></a>

## FAvaRundownPageViewImpl::GetPageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 106 · function

```
FText FAvaRundownPageViewImpl::GetPageSummary() const
```

AST · строки 106–113

```
108 Объявляет — const FAvaRundownPage& Page = GetPage();
110 Возвращает Page.IsValidPage() ? Page.GetPageSummary() : FText()
```

<a id="sym-840602"></a>

## FAvaRundownPageViewImpl::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 115 · function

```
FText FAvaRundownPageViewImpl::GetPageDescription() const
```

AST · строки 115–122

```
117 Объявляет — const FAvaRundownPage& Page = GetPage();
119 Возвращает Page.IsValidPage() ? Page.GetPageDescription() : FText()
```

<a id="sym-840603"></a>

## FAvaRundownPageViewImpl::HasObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 124 · function

```
bool FAvaRundownPageViewImpl::HasObjectPath(const UAvaRundown * InRundown) const
```

AST · строки 124–128

```
126 Объявляет — const FAvaRundownPage& Page = GetPage();
127 Возвращает Page.IsValidPage() && !Page.IsComboTemplate()
```

<a id="sym-840604"></a>

## FAvaRundownPageViewImpl::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 130 · function

```
FSoftObjectPath FAvaRundownPageViewImpl::GetObjectPath(const UAvaRundown * InRundown) const
```

AST · строки 130–139

```
132 Объявляет — const FAvaRundownPage& Page = GetPage();
133 Если (Page.IsValidPage())
135   Возвращает Page.GetAssetPath(InRundown)
138 Возвращает FSoftObjectPath()
```

<a id="sym-840605"></a>

## FAvaRundownPageViewImpl::GetObjectName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 141 · function

```
FText FAvaRundownPageViewImpl::GetObjectName(const UAvaRundown * InRundown) const
```

AST · строки 141–154

```
143 Объявляет — const FAvaRundownPage& Page = GetPage();
144 Если (Page.IsValidPage())
146   Если (Page.ResolveTemplate(InRundown).IsComboTemplate())
149     Возвращает LOCTEXT("AssetName_ComboPage_NA", "N/A")
151   Возвращает FText::FromString(Page.GetAssetPath(InRundown).GetAssetName())
153 Возвращает FText::GetEmpty()
```

<a id="sym-840606"></a>

## FAvaRundownPageViewImpl::GetObjectNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 156 · function

```
FText FAvaRundownPageViewImpl::GetObjectNames(const UAvaRundown * InRundown) const
```

AST · строки 156–185

```
158 Объявляет — using namespace UE::AvaMediaEditor::RundownPageViewImpl;
160 Объявляет — const FAvaRundownPage& Page = GetPage();
161 Если (Page.IsValidPage())
163   Объявляет — FString AssetNames;
164   Объявляет — const int32 NumTemplates = Page.GetNumTemplates(InRundown);
165   Цикл — for (int32 TemplateIndex = 0; TemplateIndex < NumTemplates; ++TemplateIndex)
167     Объявляет — const FSoftObjectPath AssetPath = Page.GetAssetPath(InRundown);
168     Если (!AssetPath.IsNull())
170       Вызывает AppendWithSeparator(AssetNames, AssetPath.GetAssetName())
174   Если (!AssetNames.IsEmpty())
176     Возвращает FText::FromString(AssetNames)
179   Если (Page.HasCommands(InRundown))
181     Возвращает LOCTEXT("AssetName_CommandPage", "Commands")
184 Возвращает FText::GetEmpty()
```

<a id="sym-840607"></a>

## FAvaRundownPageViewImpl::OnObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 187 · function

```
void FAvaRundownPageViewImpl::OnObjectChanged(const FAssetData & InAssetData)
```

AST · строки 187–204

```
189 Если (!IsPageSelected())
191   Вызывает SetPageSelection(EAvaRundownPageViewSelectionChangeType::ReplaceSelection)
194 Вызывает PerformWorkOnPages(LOCTEXT("UpdateAsset", "Update Motion Design Asset"), [this, &InAssetData](FAvaRundownPage& InPage)->bool { if (!InPage.UpdateAsset(InAssetData.GetSoftObjectPath())) { return false; } GetRundown()->GetOnPagesChanged().Broadcast(GetRundown(), InPage, EAvaRundownPageChanges::Blueprint); return true; })
```

<a id="sym-840608"></a>

## FAvaRundownPageViewImpl::OnObjectChanged::__anon3d1b739d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 196 · function

```
bool FAvaRundownPageViewImpl::OnObjectChanged::__anon3d1b739d0202(FAvaRundownPage& InPage)
```

Лямбда AST · строки 196–203

```
195 Захват лямбды — [this, &InAssetData]
197 Если (!InPage.UpdateAsset(InAssetData.GetSoftObjectPath()))
199   Возвращает false
201 Вызывает GetRundown()->GetOnPagesChanged().Broadcast(GetRundown(), InPage, EAvaRundownPageChanges::Blueprint)
202 Возвращает true
```

<a id="sym-840609"></a>

## FAvaRundownPageViewImpl::HasCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 206 · function

```
bool FAvaRundownPageViewImpl::HasCommands(const UAvaRundown * InRundown) const
```

AST · строки 206–213

```
208 Если (const FAvaRundownPage& Page = GetPage(); Page.IsValidPage())
210   Возвращает Page.HasCommands(InRundown)
212 Возвращает false
```

<a id="sym-840610"></a>

## FAvaRundownPageViewImpl::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 215 · function

```
bool FAvaRundownPageViewImpl::Rename(const FText & InNewName)
```

AST · строки 215–234

```
217 Объявляет — UAvaRundown* const Rundown = RundownWeak.Get();
218 Если (!Rundown)
220   Возвращает false
223 Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageId);
224 Если (Page.IsValidPage())
226   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenamePage", "Rename Page"));
227   Вызывает Rundown->Modify()
229   Вызывает Page.Rename(InNewName.ToString())
230   Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::Name)
231   Возвращает true
233 Возвращает false
```

<a id="sym-840611"></a>

## FAvaRundownPageViewImpl::RenameFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 236 · function

```
bool FAvaRundownPageViewImpl::RenameFriendlyName(const FText & InNewName)
```

AST · строки 236–255

```
238 Объявляет — UAvaRundown* const Rundown = RundownWeak.Get();
239 Если (!Rundown)
241   Возвращает false
244 Объявляет — FAvaRundownPage& Page = Rundown->GetPage(PageId);
245 Если (Page.IsValidPage())
247   Объявляет — FScopedTransaction Transaction(LOCTEXT("RenamePage", "Rename Page"));
248   Вызывает Rundown->Modify()
250   Вызывает Page.RenameFriendlyName(InNewName.ToString())
251   Вызывает Rundown->GetOnPagesChanged().Broadcast(Rundown, Page, EAvaRundownPageChanges::FriendlyName)
252   Возвращает true
254 Возвращает false
```

<a id="sym-840612"></a>

## FAvaRundownPageViewImpl::OnAssetStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 257 · function

```
FReply FAvaRundownPageViewImpl::OnAssetStatusButtonClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FReply::Handled()
```

<a id="sym-840613"></a>

## FAvaRundownPageViewImpl::CanChangeAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 262 · function

```
bool FAvaRundownPageViewImpl::CanChangeAssetStatus() const
```

AST · строки 262–280

```
264 Объявляет — UAvaRundown* Rundown = RundownWeak.Get();
266 Если (IsValid(Rundown))
268   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
270   Если (Page.IsValidPage())
272     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPageContextualStatuses(Rundown);
274     Возвращает !FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Error, EAvaRundownPageStatus::Loaded, EAvaRundownPageStatus::Missing, EAvaRundownPageStatus::Playing, EAvaRundownPageStatus::Previewing, EAvaRundownPageStatus::Syncing, EAvaRundownPageStatus::Unknown})
279 Возвращает false
```

<a id="sym-840614"></a>

## FAvaRundownPageViewImpl::OnPreviewButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 282 · function

```
FReply FAvaRundownPageViewImpl::OnPreviewButtonClicked()
```

AST · строки 282–319

```
284 Объявляет — UAvaRundown* Rundown = GetRundown();
286 Если (IsValid(Rundown))
288   Объявляет — const FAvaRundownPage& Page = GetPage();
290   Если (Page.IsValidPage())
292     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
293     Объявляет — const bool bIsPreviewing = FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Previewing});
294     Объявляет — const int32 ThisPageId = Page.GetPageId();
299     Объявляет — const bool bFromFrame = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
300     Объявляет — const bool bContinue = FSlateApplication::Get().GetModifierKeys().IsControlDown() || FSlateApplication::Get().GetModifierKeys().IsCommandDown();
303     Объявляет — const EAvaRundownPagePlayType PreviewType = bFromFrame ? EAvaRundownPagePlayType::PreviewFromFrame : EAvaRundownPagePlayType::PreviewFromStart;
305     Если (bIsPreviewing && bContinue)
307       Вызывает Rundown->ContinuePage(ThisPageId, true)
309     Иначе
311       Вызывает Rundown->PlayPage(ThisPageId, PreviewType, EAvaRundownPagePlaySource::Editor)
314     Возвращает FReply::Handled()
318 Возвращает FReply::Unhandled()
```

<a id="sym-840615"></a>

## FAvaRundownPageViewImpl::CanPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 321 · function

```
bool FAvaRundownPageViewImpl::CanPreview() const
```

AST · строки 321–364

```
323 Объявляет — UAvaRundown* Rundown = GetRundown();
325 Если (IsValid(Rundown))
327   Объявляет — const FAvaRundownPage& Page = GetPage();
329   Если (Page.IsValidPage())
331     Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
332     Объявляет — const bool bIsPreviewing = FAvaRundownPage::StatusesContainsStatus(Statuses, {EAvaRundownPageStatus::Previewing});
333     Объявляет — const int32 ThisPageId = Page.GetPageId();
338     Объявляет — const bool bFromFrame = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
339     Объявляет — const bool bContinue = FSlateApplication::Get().GetModifierKeys().IsControlDown() || FSlateApplication::Get().GetModifierKeys().IsCommandDown();
341     Объявляет — const bool bRestartPreview = FSlateApplication::Get().GetModifierKeys().IsAltDown();
343     Если (bIsPreviewing)
345       Если (bContinue)
347         Возвращает Rundown->CanContinuePage(ThisPageId, true)
349       Иначе
351         Возвращает Rundown->CanStopPage(ThisPageId, EAvaRundownPageStopOptions::Default, true)
356     Иначе
358       Возвращает Rundown->CanPlayPage(ThisPageId, true)
363 Возвращает false
```

<a id="sym-840616"></a>

## FAvaRundownPageViewImpl::GetPreviewInTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 366 · function

```
FText FAvaRundownPageViewImpl::GetPreviewInTooltip() const
```

AST · строки 366–397

```
368 Объявляет — static const FText BaseTooltip = LOCTEXT("Preview_BaseTooltip", "Preview\n\n- Click: Preview from start\n- +Shift: Use Preview Frame\n- +Control: Continue");
369 Объявляет — static const FText StatusTooltip = LOCTEXT("Preview_Status", "Preview Status: ");
370 Объявляет — static const FText PlayedTooltip = LOCTEXT("Preview_Playing", "Playing");
371 Объявляет — static const FText NotPlayedTooltip = LOCTEXT("Preview_Stopped", "Stopped");
372 Объявляет — static const FText ErrorTooltip = LOCTEXT("Preview_CantPlay", "**Cannot Preview**");
373 Объявляет — static const FText NoOutputs = LOCTEXT("Preview_NoOutputs", "No Outputs Selected");
374 Объявляет — static const FText NewLines = LOCTEXT("Preview_NewLines", "\n\n");
375 Объявляет — static const FText ExtraTooltip = LOCTEXT("Preview_ExtraTooltip", "Click: Preview from start\n- +Shift: Use Preview Frame\n- +Control: Continue");
377 Если (const UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
379   Объявляет — TArray<FText> Texts;
380   Вызывает Texts.Add(StatusTooltip)
383   Объявляет — FString FailureReason;
384   Если (!Rundown->CanPlayPage(PageId, /*bInPreview*/ true, Rundown->GetDefaultPreviewChannelName(), &FailureReason))
386     Вызывает Texts.Add(ErrorTooltip)
387     Вызывает Texts.Add(FText::Format(LOCTEXT("Preview_CantPlayReason", "Reason: {0}"), FText::FromString(FailureReason)))
391   Вызывает Texts.Add(Rundown->IsPagePreviewing(PageId) ? PlayedTooltip : NotPlayedTooltip)
392   Вызывает Texts.Add(ExtraTooltip)
394   Возвращает FText::Join(NewLines, Texts)
396 Возвращает BaseTooltip
```

<a id="sym-840617"></a>

## FAvaRundownPageViewImpl::IsPageSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 399 · function

```
bool FAvaRundownPageViewImpl::IsPageSelected() const
```

AST · строки 399–403

```
401 Объявляет — const TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin();
402 Возвращает PageList.IsValid() ? PageList->GetSelectedPageIds().Contains(PageId) : false
402 Операция — ;
```

<a id="sym-840618"></a>

## FAvaRundownPageViewImpl::SetPageSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 405 · function

```
bool FAvaRundownPageViewImpl::SetPageSelection(EAvaRundownPageViewSelectionChangeType InSelectionChangeType)
```

AST · строки 405–440

```
407 Объявляет — TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin();
408 Если (!PageList.IsValid())
410   Возвращает false
413 Выбор ветви — switch (InSelectionChangeType)
415   Ветка EAvaRundownPageViewSelectionChangeType::Deselect
416     Если (PageList->GetSelectedPageIds().Contains(PageId))
418       Вызывает PageList->DeselectPage(PageId)
421     Возвращает true
423   Ветка EAvaRundownPageViewSelectionChangeType::AddToSelection
424     Если (!PageList->GetSelectedPageIds().Contains(PageId))
426       Вызывает PageList->SelectPage(PageId, false)
429     Возвращает true
431   Ветка EAvaRundownPageViewSelectionChangeType::ReplaceSelection
432     Вызывает PageList->DeselectPages()
433     Вызывает PageList->SelectPage(PageId, false)
434     Возвращает true
436   Ветка default
438     Возвращает false
```

<a id="sym-840619"></a>

## FAvaRundownPageViewImpl::PerformWorkOnPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 442 · function

```
bool FAvaRundownPageViewImpl::PerformWorkOnPages(const FText & InTransactionSessionName,TFunction<bool (FAvaRundownPage &)> && InWork)
```

AST · строки 442–500

```
444 Объявляет — UAvaRundown* const Rundown = RundownWeak.Get();
445 Если (!Rundown)
447   Возвращает false
450 Объявляет — FAvaRundownPage& UnderlyingPage = Rundown->GetPage(PageId);
451 Если (!UnderlyingPage.IsValidPage())
453   Возвращает false
456 Объявляет — TSet<FAvaRundownPage*> PagesToPerformWork;
457 Вызывает PagesToPerformWork.Add(&UnderlyingPage)
459 Если (TSharedPtr<SAvaRundownPageList> PageList = PageListWeak.Pin())
461   Объявляет — TConstArrayView<int32> SelectedPageIds = PageList->GetSelectedPageIds();
463   Если (SelectedPageIds.Contains(UnderlyingPage.GetPageId()))
465     Перебор — for (int32 SelectedPageId : SelectedPageIds)
467       Объявляет — FAvaRundownPage& CurrentPage = Rundown->GetPage(SelectedPageId);
469       Если (CurrentPage.IsValidPage())
471         Вызывает PagesToPerformWork.Add(&CurrentPage)
477 Если (!PagesToPerformWork.IsEmpty())
479   Объявляет — FScopedTransaction Transaction(InTransactionSessionName);
480   Вызывает Rundown->Modify()
482   Объявляет — int32 WorkDoneCount = 0;
484   Перебор — for (FAvaRundownPage* const PageToPerformWork : PagesToPerformWork)
486     Если (PageToPerformWork && InWork(*PageToPerformWork))
488       Операция — ++WorkDoneCount
492   Если (WorkDoneCount == 0)
494     Вызывает Transaction.Cancel()
496   Возвращает WorkDoneCount > 0
499 Возвращает false
```

<a id="sym-840620"></a>

## FAvaRundownPageViewImpl::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.cpp, строка 502 · function

```
const FAvaRundownPage & FAvaRundownPageViewImpl::GetPage() const
```

Границы Ctags · строки 502–509

```
504 Если (RundownWeak.IsValid())
506   Возвращает RundownWeak->GetPage(PageId)
508 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-840621"></a>

## FAvaRundownPageViewImpl::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 18 · prototype

```
FAvaRundownPageViewImpl::UE_AVA_INHERITS(FAvaRundownPageViewImpl,IAvaRundownPageView)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840622"></a>

## FAvaRundownPageViewImpl::FAvaRundownPageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 20 · prototype

```
FAvaRundownPageViewImpl::FAvaRundownPageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

[Разбор связанной реализации](symbols-0841.md#sym-840594)

<a id="sym-840623"></a>

## FAvaRundownPageViewImpl::RefreshPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 23 · function

```
void FAvaRundownPageViewImpl::RefreshPageId(int32 InPageId)
```

Выполняет присваивание PageId из InPageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в PageId значение InPageId
```

<a id="sym-840624"></a>

## FAvaRundownPageViewImpl::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 28 · prototype

```
UAvaRundown * FAvaRundownPageViewImpl::GetRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840595)

<a id="sym-840625"></a>

## FAvaRundownPageViewImpl::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 30 · prototype

```
int32 FAvaRundownPageViewImpl::GetPageId() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840596)

<a id="sym-840626"></a>

## FAvaRundownPageViewImpl::GetPageIdText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 31 · prototype

```
FText FAvaRundownPageViewImpl::GetPageIdText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840597)

<a id="sym-840627"></a>

## FAvaRundownPageViewImpl::GetPageNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 32 · prototype

```
FText FAvaRundownPageViewImpl::GetPageNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840598)

<a id="sym-840628"></a>

## FAvaRundownPageViewImpl::GetPageTransitionLayerNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 33 · prototype

```
FText FAvaRundownPageViewImpl::GetPageTransitionLayerNameText() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840599)

<a id="sym-840629"></a>

## FAvaRundownPageViewImpl::GetPageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 34 · prototype

```
FText FAvaRundownPageViewImpl::GetPageSummary() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840601)

<a id="sym-840630"></a>

## FAvaRundownPageViewImpl::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 35 · prototype

```
FText FAvaRundownPageViewImpl::GetPageDescription() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840602)

<a id="sym-840631"></a>

## FAvaRundownPageViewImpl::HasObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 37 · prototype

```
bool FAvaRundownPageViewImpl::HasObjectPath(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840603)

<a id="sym-840632"></a>

## FAvaRundownPageViewImpl::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 38 · prototype

```
FSoftObjectPath FAvaRundownPageViewImpl::GetObjectPath(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840604)

<a id="sym-840633"></a>

## FAvaRundownPageViewImpl::GetObjectName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 39 · prototype

```
FText FAvaRundownPageViewImpl::GetObjectName(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840605)

<a id="sym-840634"></a>

## FAvaRundownPageViewImpl::GetObjectNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 40 · prototype

```
FText FAvaRundownPageViewImpl::GetObjectNames(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840606)

<a id="sym-840635"></a>

## FAvaRundownPageViewImpl::OnObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 41 · prototype

```
void FAvaRundownPageViewImpl::OnObjectChanged(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0841.md#sym-840607)

<a id="sym-840636"></a>

## FAvaRundownPageViewImpl::HasCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 43 · prototype

```
bool FAvaRundownPageViewImpl::HasCommands(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840609)

<a id="sym-840637"></a>

## FAvaRundownPageViewImpl::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 45 · prototype

```
bool FAvaRundownPageViewImpl::Rename(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0841.md#sym-840610)

<a id="sym-840638"></a>

## FAvaRundownPageViewImpl::RenameFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 46 · prototype

```
bool FAvaRundownPageViewImpl::RenameFriendlyName(const FText & InNewName)
```

[Разбор связанной реализации](symbols-0841.md#sym-840611)

<a id="sym-840639"></a>

## FAvaRundownPageViewImpl::GetOnRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 47 · function

```
FOnPageAction & FAvaRundownPageViewImpl::GetOnRename()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnRename
```

<a id="sym-840640"></a>

## FAvaRundownPageViewImpl::GetOnRenumber

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 48 · function

```
FOnPageAction & FAvaRundownPageViewImpl::GetOnRenumber()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnRenumber
```

<a id="sym-840641"></a>

## FAvaRundownPageViewImpl::OnAssetStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 50 · prototype

```
FReply FAvaRundownPageViewImpl::OnAssetStatusButtonClicked()
```

[Разбор связанной реализации](symbols-0841.md#sym-840612)

<a id="sym-840642"></a>

## FAvaRundownPageViewImpl::CanChangeAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 51 · prototype

```
bool FAvaRundownPageViewImpl::CanChangeAssetStatus() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840613)

<a id="sym-840643"></a>

## FAvaRundownPageViewImpl::OnPreviewButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 53 · prototype

```
FReply FAvaRundownPageViewImpl::OnPreviewButtonClicked()
```

[Разбор связанной реализации](symbols-0841.md#sym-840614)

<a id="sym-840644"></a>

## FAvaRundownPageViewImpl::CanPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 54 · prototype

```
bool FAvaRundownPageViewImpl::CanPreview() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840615)

<a id="sym-840645"></a>

## FAvaRundownPageViewImpl::GetPreviewInTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 55 · prototype

```
FText FAvaRundownPageViewImpl::GetPreviewInTooltip() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840616)

<a id="sym-840646"></a>

## FAvaRundownPageViewImpl::IsPageSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 57 · prototype

```
bool FAvaRundownPageViewImpl::IsPageSelected() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840617)

<a id="sym-840647"></a>

## FAvaRundownPageViewImpl::SetPageSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 58 · prototype

```
bool FAvaRundownPageViewImpl::SetPageSelection(EAvaRundownPageViewSelectionChangeType InSelectionChangeType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840618)

<a id="sym-840648"></a>

## FAvaRundownPageViewImpl::PerformWorkOnPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 68 · prototype

```
bool FAvaRundownPageViewImpl::PerformWorkOnPages(const FText & InTransactionSessionName,TFunction<bool (FAvaRundownPage &)> && InWork)
```

[Разбор связанной реализации](symbols-0841.md#sym-840619)

Комментарий исходника

```
Performs the given work on the underlying Page of this Page View
and, if this page is selected, to do this work on the rest of the selected pages too
@param InTransactionSessionName the session name to use for the transaction
@param InWork the function to execute on each page. needs to return true for the work to be considered done
@return whether any work was performed and a transaction was completed
```

<a id="sym-840649"></a>

## FAvaRundownPageViewImpl::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownPageViewImpl.h, строка 70 · prototype

```
const FAvaRundownPage & FAvaRundownPageViewImpl::GetPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840620)

<a id="sym-840650"></a>

## FAvaRundownTemplatePageViewImpl::FAvaRundownTemplatePageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 9 · function

```
FAvaRundownTemplatePageViewImpl::FAvaRundownTemplatePageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

AST · строки 9–12

```
10 Инициализирует — : FAvaRundownPageViewImpl(InPageId, InRundown, InPageList)
11 Пустое тело функции.
```

<a id="sym-840651"></a>

## FAvaRundownTemplatePageViewImpl::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 14 · function

```
UAvaRundown * FAvaRundownTemplatePageViewImpl::GetRundown() const
```

Возвращает результат FAvaRundownPageViewImpl::GetRundown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FAvaRundownPageViewImpl::GetRundown()
```

<a id="sym-840652"></a>

## FAvaRundownTemplatePageViewImpl::OnPlayButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 19 · function

```
FReply FAvaRundownTemplatePageViewImpl::OnPlayButtonClicked()
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FReply::Handled()
```

<a id="sym-840653"></a>

## FAvaRundownTemplatePageViewImpl::CanPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 24 · function

```
bool FAvaRundownTemplatePageViewImpl::CanPlay() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-840654"></a>

## FAvaRundownTemplatePageViewImpl::OnSyncStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 29 · function

```
FReply FAvaRundownTemplatePageViewImpl::OnSyncStatusButtonClicked()
```

AST · строки 29–51

```
31 Если (!CanChangeSyncStatus())
33   Возвращает FReply::Unhandled()
36 Объявляет — UAvaRundown* Rundown = GetRundown();
38 Если (IsValid(Rundown))
40   Объявляет — const FAvaRundownPage& Page = GetPage();
42   Если (Page.IsValidPage())
46     Возвращает FReply::Handled()
50 Возвращает FReply::Unhandled()
```

<a id="sym-840655"></a>

## FAvaRundownTemplatePageViewImpl::CanChangeSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 53 · function

```
bool FAvaRundownTemplatePageViewImpl::CanChangeSyncStatus() const
```

AST · строки 53–80

```
55 Объявляет — UAvaRundown* Rundown = GetRundown();
57 Если (IsValid(Rundown))
59   Объявляет — const FAvaRundownPage& Page = GetPage();
61   Если (Page.IsValidPage())
63     Объявляет — TArray<FAvaRundownChannelPageStatus> Statuses = Page.GetPagePreviewStatuses(Rundown);
64     Объявляет — bool bNeedsSync = false;
66     Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
68       Если (Status.bNeedsSync)
70         Записывает в bNeedsSync значение true
71         Выходит из ближайшего цикла или switch — break;
75     Возвращает bNeedsSync
79 Возвращает false
```

<a id="sym-840656"></a>

## FAvaRundownTemplatePageViewImpl::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 82 · function

```
bool FAvaRundownTemplatePageViewImpl::IsTemplate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-840657"></a>

## FAvaRundownTemplatePageViewImpl::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.cpp, строка 87 · function

```
bool FAvaRundownTemplatePageViewImpl::IsComboTemplate() const
```

AST · строки 87–91

```
89 Объявляет — const FAvaRundownPage& Page = GetPage();
90 Возвращает Page.IsValidPage() && Page.IsComboTemplate()
```

<a id="sym-840658"></a>

## FAvaRundownTemplatePageViewImpl::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 14 · prototype

```
FAvaRundownTemplatePageViewImpl::UE_AVA_INHERITS(FAvaRundownTemplatePageViewImpl,FAvaRundownPageViewImpl,IAvaRundownTemplatePageView)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840659"></a>

## FAvaRundownTemplatePageViewImpl::FAvaRundownTemplatePageViewImpl

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 16 · prototype

```
FAvaRundownTemplatePageViewImpl::FAvaRundownTemplatePageViewImpl(int32 InPageId,UAvaRundown * InRundown,const TSharedPtr<SAvaRundownPageList> & InPageList)
```

[Разбор связанной реализации](symbols-0841.md#sym-840650)

<a id="sym-840660"></a>

## FAvaRundownTemplatePageViewImpl::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 18 · prototype

```
UAvaRundown * FAvaRundownTemplatePageViewImpl::GetRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840651)

<a id="sym-840661"></a>

## FAvaRundownTemplatePageViewImpl::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 20 · prototype

```
bool FAvaRundownTemplatePageViewImpl::IsTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840656)

<a id="sym-840662"></a>

## FAvaRundownTemplatePageViewImpl::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 21 · prototype

```
bool FAvaRundownTemplatePageViewImpl::IsComboTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840657)

<a id="sym-840663"></a>

## FAvaRundownTemplatePageViewImpl::OnPlayButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 22 · prototype

```
FReply FAvaRundownTemplatePageViewImpl::OnPlayButtonClicked()
```

[Разбор связанной реализации](symbols-0841.md#sym-840652)

<a id="sym-840664"></a>

## FAvaRundownTemplatePageViewImpl::CanPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 23 · prototype

```
bool FAvaRundownTemplatePageViewImpl::CanPlay() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840653)

<a id="sym-840665"></a>

## FAvaRundownTemplatePageViewImpl::OnSyncStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 25 · prototype

```
FReply FAvaRundownTemplatePageViewImpl::OnSyncStatusButtonClicked()
```

[Разбор связанной реализации](symbols-0841.md#sym-840654)

<a id="sym-840666"></a>

## FAvaRundownTemplatePageViewImpl::CanChangeSyncStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/AvaRundownTemplatePageViewImpl.h, строка 26 · prototype

```
bool FAvaRundownTemplatePageViewImpl::CanChangeSyncStatus() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840655)

<a id="sym-840667"></a>

## IAvaRundownInstancedPageView::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 13 · prototype

```
IAvaRundownInstancedPageView::UE_AVA_TYPE(IAvaRundownInstancedPageView)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-840668"></a>

## IAvaRundownInstancedPageView::~IAvaRundownInstancedPageView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 15 · prototype

```
IAvaRundownInstancedPageView::~IAvaRundownInstancedPageView()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-840669"></a>

## IAvaRundownInstancedPageView::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 17 · prototype

```
ECheckBoxState IAvaRundownInstancedPageView::IsEnabled() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840670"></a>

## IAvaRundownInstancedPageView::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 18 · prototype

```
void IAvaRundownInstancedPageView::SetEnabled(ECheckBoxState InState)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840671"></a>

## IAvaRundownInstancedPageView::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 20 · prototype

```
FName IAvaRundownInstancedPageView::GetChannelName() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840672"></a>

## IAvaRundownInstancedPageView::SetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 21 · prototype

```
bool IAvaRundownInstancedPageView::SetChannel(FName InChannel)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840673"></a>

## IAvaRundownInstancedPageView::GetTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 23 · prototype

```
const FAvaRundownPage & IAvaRundownInstancedPageView::GetTemplate() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840674"></a>

## IAvaRundownInstancedPageView::GetTemplateDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownInstancedPageView.h, строка 24 · prototype

```
FText IAvaRundownInstancedPageView::GetTemplateDescription() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840675"></a>

## IAvaRundownPageView::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 33 · prototype

```
IAvaRundownPageView::UE_AVA_INHERITS(IAvaRundownPageView,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-840676"></a>

## IAvaRundownPageView::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 35 · prototype

```
UAvaRundown * IAvaRundownPageView::GetRundown() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840677"></a>

## IAvaRundownPageView::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 37 · prototype

```
int32 IAvaRundownPageView::GetPageId() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840678"></a>

## IAvaRundownPageView::GetPageIdText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 38 · prototype

```
FText IAvaRundownPageView::GetPageIdText() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840679"></a>

## IAvaRundownPageView::GetPageNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 39 · prototype

```
FText IAvaRundownPageView::GetPageNameText() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840680"></a>

## IAvaRundownPageView::GetPageTransitionLayerNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 40 · prototype

```
FText IAvaRundownPageView::GetPageTransitionLayerNameText() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840681"></a>

## IAvaRundownPageView::GetPageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 42 · prototype

```
FText IAvaRundownPageView::GetPageSummary() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840682"></a>

## IAvaRundownPageView::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 43 · prototype

```
FText IAvaRundownPageView::GetPageDescription() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840683"></a>

## IAvaRundownPageView::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 45 · prototype

```
bool IAvaRundownPageView::IsTemplate() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840684"></a>

## IAvaRundownPageView::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 48 · prototype

```
bool IAvaRundownPageView::IsComboTemplate() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840685"></a>

## IAvaRundownPageView::HasObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 50 · prototype

```
bool IAvaRundownPageView::HasObjectPath(const UAvaRundown * InRundown) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840686"></a>

## IAvaRundownPageView::GetObjectPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 51 · prototype

```
FSoftObjectPath IAvaRundownPageView::GetObjectPath(const UAvaRundown * InRundown) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840687"></a>

## IAvaRundownPageView::GetObjectName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 53 · prototype

```
FText IAvaRundownPageView::GetObjectName(const UAvaRundown * InRundown) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840688"></a>

## IAvaRundownPageView::GetObjectNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 55 · prototype

```
FText IAvaRundownPageView::GetObjectNames(const UAvaRundown * InRundown) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840689"></a>

## IAvaRundownPageView::OnObjectChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 56 · prototype

```
void IAvaRundownPageView::OnObjectChanged(const FAssetData & InAssetData)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840690"></a>

## IAvaRundownPageView::HasCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 59 · prototype

```
bool IAvaRundownPageView::HasCommands(const UAvaRundown * InRundown) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840691"></a>

## IAvaRundownPageView::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 61 · prototype

```
bool IAvaRundownPageView::Rename(const FText & InNewName)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840692"></a>

## IAvaRundownPageView::RenameFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 62 · prototype

```
bool IAvaRundownPageView::RenameFriendlyName(const FText & InNewName)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840693"></a>

## IAvaRundownPageView::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 64 · prototype

```
IAvaRundownPageView::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPageAction,EAvaRundownPageActionState)
```

Явное объявление · строки 64–64

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPageAction,EAvaRundownPageActionState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-840694"></a>

## IAvaRundownPageView::GetOnRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 65 · prototype

```
FOnPageAction & IAvaRundownPageView::GetOnRename()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840695"></a>

## IAvaRundownPageView::GetOnRenumber

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 66 · prototype

```
FOnPageAction & IAvaRundownPageView::GetOnRenumber()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840696"></a>

## IAvaRundownPageView::OnAssetStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 68 · prototype

```
FReply IAvaRundownPageView::OnAssetStatusButtonClicked()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840697"></a>

## IAvaRundownPageView::CanChangeAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 69 · prototype

```
bool IAvaRundownPageView::CanChangeAssetStatus() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840698"></a>

## IAvaRundownPageView::OnPreviewButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 71 · prototype

```
FReply IAvaRundownPageView::OnPreviewButtonClicked()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840699"></a>

## IAvaRundownPageView::CanPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 72 · prototype

```
bool IAvaRundownPageView::CanPreview() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840700"></a>

## IAvaRundownPageView::GetPreviewInTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 73 · prototype

```
FText IAvaRundownPageView::GetPreviewInTooltip() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840701"></a>

## IAvaRundownPageView::OnPlayButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 75 · prototype

```
FReply IAvaRundownPageView::OnPlayButtonClicked()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840702"></a>

## IAvaRundownPageView::CanPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 76 · prototype

```
bool IAvaRundownPageView::CanPlay() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840703"></a>

## IAvaRundownPageView::IsPageSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 78 · prototype

```
bool IAvaRundownPageView::IsPageSelected() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840704"></a>

## IAvaRundownPageView::SetPageSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownPageView.h, строка 79 · prototype

```
bool IAvaRundownPageView::SetPageSelection(EAvaRundownPageViewSelectionChangeType InSelectionChangeType)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840705"></a>

## IAvaRundownTemplatePageView::UE_AVA_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownTemplatePageView.h, строка 10 · prototype

```
IAvaRundownTemplatePageView::UE_AVA_TYPE(IAvaRundownTemplatePageView)
```

[Одноимённые определения макроса](macros.md#macro-1900)

<a id="sym-840706"></a>

## IAvaRundownTemplatePageView::~IAvaRundownTemplatePageView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/PageViews/IAvaRundownTemplatePageView.h, строка 12 · prototype

```
IAvaRundownTemplatePageView::~IAvaRundownTemplatePageView()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-840707"></a>

## SAvaRundownInstancedPageList::PrivateRegisterAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 34 · function

```
void SAvaRundownInstancedPageList::PrivateRegisterAttributes(struct FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-840708"></a>

## SAvaRundownInstancedPageList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 39 · function

```
void SAvaRundownInstancedPageList::Construct(const FArguments & InArgs,TSharedPtr<FAvaRundownEditor> InRundownEditor,const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 39–122

```
41 Вызывает SAvaRundownPageList::Construct(SAvaRundownPageList::FArguments(), InRundownEditor, InPageListReference)
43 Объявляет — UAvaRundown* const Rundown = InRundownEditor->GetRundown();
44 Вызывает check(Rundown)
46 Вызывает check(InPageListReference.Type == EAvaRundownPageListType::Instance || Rundown->IsValidSubList(PageListReference))
48 Вызывает Rundown->GetOnPageListChanged().AddSP(this, &SAvaRundownInstancedPageList::OnPageListChanged)
49 Вызывает Rundown->GetOnActiveListChanged().AddSP(this, &SAvaRundownInstancedPageList::OnActiveListChanged)
51 Если (Rundown->IsValidSubList(PageListReference))
53   Операция — SearchBar->InsertSlot(0) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("Name", "Name:")) ]
62   Операция — SearchBar->InsertSlot(1) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) [ SNew(SEditableTextBox) .HintText(LOCTEXT("PageViewName", "Page View Name")) .OnTextCommitted(this, &SAvaRundownInstancedPageList::OnPageViewNameCommitted) .Text(this, &SAvaRundownInstancedPageList::GetPageViewName) .MinDesiredWidth(150.f) ]
74   Операция — SearchBar->InsertSlot(2) .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) [ SNew(SButton) .IsFocusable(false) .ToolTipText(LOCTEXT("PageViewDeleteToolTip", "Delete Current Page View")) .OnClicked(this, &SAvaRundownInstancedPageList::OnDeletePageView) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
92 Операция — SearchBar->AddSlot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) .Padding(5.f, 0.f) [ SNew(SButton) .ToolTipText(LOCTEXT("MakeActiveTooltip", "Page List used for Show Controls (Take In, etc.)")) .OnClicked(this, &SAvaRundownInstancedPageList::MakeActive) .IsEnabled(this, &SAvaRundownInstancedPageList::CanMakeActive) .Visibility_Lambda([this]() { if (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin()) { UAvaRundown* const Rundown = RundownEditor->GetRundown(); if (IsValid(Rundown)) { return Rundown->GetSubLists().IsEmpty()? EVisibility::Collapsed : EVisibility::Visible; } } return EVisibility::Collapsed; }) .ButtonColorAndOpacity(this, &SAvaRundownInstancedPageList::GetMakeActiveButtonColor) [ SNew(STextBlock) .Text(LOCTEXT("ActivePage", "Show-Control Pages")) ] ]
121 Вызывает Refresh()
```

<a id="sym-840709"></a>

## SAvaRundownInstancedPageList::Construct::__anonea2adda60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 102 · function

```
SAvaRundownInstancedPageList::Construct::__anonea2adda60102()
```

Лямбда AST · строки 102–113

```
101 Захват лямбды — [this]
103 Если (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
105   Объявляет — UAvaRundown* const Rundown = RundownEditor->GetRundown();
107   Если (IsValid(Rundown))
109     Возвращает Rundown->GetSubLists().IsEmpty()? EVisibility::Collapsed : EVisibility::Visible
112 Возвращает EVisibility::Collapsed
```

<a id="sym-840710"></a>

## SAvaRundownInstancedPageList::~SAvaRundownInstancedPageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 124 · function

```
SAvaRundownInstancedPageList::~SAvaRundownInstancedPageList()
```

AST · строки 124–131

```
126 Если (UAvaRundown* const Rundown = GetValidRundown())
128   Вызывает Rundown->GetOnPageListChanged().RemoveAll(this)
129   Вызывает Rundown->GetOnActiveListChanged().RemoveAll(this)
```

<a id="sym-840711"></a>

## SAvaRundownInstancedPageList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 133 · function

```
void SAvaRundownInstancedPageList::Refresh()
```

AST · строки 133–211

```
135 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
137   Объявляет — UAvaRundown* const Rundown = RundownEditor->GetRundown();
138   Вызывает check(Rundown)
140   Если (PageListReference.Type == EAvaRundownPageListType::Instance)
142     Объявляет — const TArray<FAvaRundownPage>& Pages = Rundown->GetInstancedPages().Pages;
143     Объявляет — const int32 VisiblePageCount = VisiblePageIds.IsEmpty() ? Pages.Num() : VisiblePageIds.Num();
145     Если (PageViews.Num() != VisiblePageCount)
147       Вызывает PageViews.Reset(Pages.Num())
149       Перебор — for (const FAvaRundownPage& Page : Pages)
151         Если (IsPageVisible(Page))
153           Вызывает PageViews.Emplace(MakeShared<FAvaRundownInstancedPageViewImpl>(Page.GetPageId(), Rundown, SharedThis(this)))
157     Иначе
160       Объявляет — int32 PageViewIndex = 0;
161       Перебор — for (const FAvaRundownPage& Page : Pages)
163         Если (IsPageVisible(Page))
165           Если (FAvaRundownPageViewImpl* PageView = PageViews[PageViewIndex]->CastTo<FAvaRundownPageViewImpl>())
167             Вызывает PageView->RefreshPageId(Page.GetPageId())
169           Операция — ++PageViewIndex
174   Иначе
174     Если (Rundown->IsValidSubList(PageListReference))
176       Объявляет — const FAvaRundownSubList& SubList = Rundown->GetSubList(PageListReference);
177       Объявляет — const int32 VisiblePageCount = VisiblePageIds.IsEmpty() ? SubList.PageIds.Num() : VisiblePageIds.Num();
179       Если (PageViews.Num() != VisiblePageCount)
181         Вызывает PageViews.Reset(SubList.PageIds.Num())
183         Перебор — for (const int32 PageId : SubList.PageIds)
185           Если (IsPageVisible(PageId))
187             Вызывает PageViews.Emplace(MakeShared<FAvaRundownInstancedPageViewImpl>(PageId, Rundown, SharedThis(this)))
191       Иначе
194         Объявляет — int32 PageViewIndex = 0;
195         Перебор — for (const int32 PageId : SubList.PageIds)
197           Если (IsPageVisible(PageId))
199             Если (FAvaRundownPageViewImpl* PageView = PageViews[PageViewIndex]->CastTo<FAvaRundownPageViewImpl>())
201               Вызывает PageView->RefreshPageId(PageId)
203             Операция — ++PageViewIndex
209   Вызывает PageListView->RequestListRefresh()
```

<a id="sym-840712"></a>

## SAvaRundownInstancedPageList::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 213 · function

```
void SAvaRundownInstancedPageList::CreateColumns()
```

AST · строки 213–239

```
215 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility(EVisibility::Visible) .CanSelectGeneratedColumn(true)
219 Вызывает Columns.Empty()
220 Вызывает HeaderRow->ClearColumns()
223 Объявляет — TArray<TSharedPtr<IAvaRundownPageViewColumn>> FoundColumns;
224 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageEnabledColumn>())
225 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageIdColumn>())
226 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageTemplateNameColumn>())
227 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageNameColumn>())
228 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageAssetNameColumn>())
229 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageChannelSelectorColumn>())
230 Вызывает FoundColumns.Add(MakeShared<FAvaRundownPageStatusColumn>())
232 Перебор — for (const TSharedPtr<IAvaRundownPageViewColumn>& Column : FoundColumns)
234   Объявляет — const FName ColumnId = Column->GetColumnId();
235   Вызывает Columns.Add(ColumnId, Column)
236   Вызывает HeaderRow->AddColumn(Column->ConstructHeaderRowColumn())
237   Вызывает HeaderRow->SetShowGeneratedColumn(ColumnId, false)
```

<a id="sym-840713"></a>

## SAvaRundownInstancedPageList::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 241 · function

```
TSharedPtr<SWidget> SAvaRundownInstancedPageList::OnContextMenuOpening()
```

AST · строки 241–249

```
243 Если (TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
245   Возвращает GetPageListContextMenu()
248 Возвращает SNullWidget::NullWidget
```

<a id="sym-840714"></a>

## SAvaRundownInstancedPageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 251 · function

```
void SAvaRundownInstancedPageList::BindCommands()
```

AST · строки 251–359

```
253 Вызывает SAvaRundownPageList::BindCommands()
257 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
259 Вызывает CommandList->MapAction(RundownCommands.RemovePage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RemoveSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRemoveSelectedPages))
263 Вызывает CommandList->MapAction(RundownCommands.RenumberPage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RenumberSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRenumberSelectedPages))
267 Вызывает CommandList->MapAction(RundownCommands.ReimportPage, FExecuteAction::CreateSP(this, &SAvaRundownPageList::ReimportSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanReimportSelectedPage))
271 Вызывает CommandList->MapAction(RundownCommands.EditPageSource, FExecuteAction::CreateSP(this, &SAvaRundownPageList::EditSelectedPageSource), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanEditSelectedPageSource))
275 Вызывает CommandList->MapAction(RundownCommands.ExportPagesToRundown, FExecuteAction::CreateSP(this, &SAvaRundownPageList::ExportSelectedPagesToRundown), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanExportSelectedPagesToRundown))
279 Вызывает CommandList->MapAction(RundownCommands.ExportPagesToJson, FExecuteAction::CreateSP(this, &SAvaRundownPageList::ExportSelectedPagesToExternalFile, TEXT("json")), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanExportSelectedPagesToExternalFile, TEXT("json")))
283 Вызывает CommandList->MapAction(RundownCommands.ExportPagesToXml, FExecuteAction::CreateSP(this, &SAvaRundownPageList::ExportSelectedPagesToExternalFile, TEXT("xml")), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanExportSelectedPagesToExternalFile, TEXT("xml")))
287 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToDefaults, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::ResetPagesToDefaults, false), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanResetPagesToDefaults, false))
291 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToTemplate, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::ResetPagesToDefaults, true), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanResetPagesToDefaults, true))
295 Вызывает CommandList->MapAction(RundownCommands.Play, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::PlaySelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanPlaySelectedPage))
299 Вызывает CommandList->MapAction(RundownCommands.LoadAllPages, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::LoadAllPages), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanLoadAllPages))
303 Вызывает CommandList->MapAction(RundownCommands.LoadNextPages, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::LoadNextPages), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanLoadNextPages))
307 Вызывает CommandList->MapAction(RundownCommands.LoadSelectedPages, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::LoadSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanLoadSelectedPages))
311 Вызывает CommandList->MapAction(RundownCommands.UpdateValues, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::UpdateValuesOnSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanUpdateValuesOnSelectedPage))
315 Вызывает CommandList->MapAction(RundownCommands.Stop, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::StopSelectedPage, false), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanStopSelectedPage, false))
319 Вызывает CommandList->MapAction(RundownCommands.ForceStop, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::StopSelectedPage, true), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanStopSelectedPage, true))
323 Вызывает CommandList->MapAction(RundownCommands.Continue, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::ContinueSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanContinueSelectedPage))
327 Вызывает CommandList->MapAction(RundownCommands.PlayNext, FExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::PlayNextPageNoReturn), FCanExecuteAction::CreateSP(this, &SAvaRundownInstancedPageList::CanPlayNextPage))
331 Вызывает CommandList->MapAction(RundownCommands.PreviewFrame, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlaySelectedPage, true), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlaySelectedPage))
335 Вызывает CommandList->MapAction(RundownCommands.PreviewPlay, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlaySelectedPage, false), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlaySelectedPage))
339 Вызывает CommandList->MapAction(RundownCommands.PreviewStop, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewStopSelectedPage, false), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewStopSelectedPage, false))
343 Вызывает CommandList->MapAction(RundownCommands.PreviewForceStop, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewStopSelectedPage, true), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewStopSelectedPage, true))
347 Вызывает CommandList->MapAction(RundownCommands.PreviewContinue, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewContinueSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewContinueSelectedPage))
351 Вызывает CommandList->MapAction(RundownCommands.PreviewPlayNext, FExecuteAction::CreateSP(this, &SAvaRundownPageList::PreviewPlayNextPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPreviewPlayNextPage))
355 Вызывает CommandList->MapAction(RundownCommands.TakeToProgram, FExecuteAction::CreateSP(this, &SAvaRundownPageList::TakeToProgram), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanTakeToProgram))
```

<a id="sym-840715"></a>

## SAvaRundownInstancedPageList::HandleDropAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 361 · function

```
bool SAvaRundownInstancedPageList::HandleDropAssets(const TArray<FSoftObjectPath> & InAvaAssets,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 361–441

```
363 Объявляет — UAvaRundown* Rundown = GetValidRundown();
365 Если (!Rundown)
367   Возвращает false
370 Если (PageListReference.Type == EAvaRundownPageListType::View && !Rundown->IsValidSubList(PageListReference))
372   Возвращает false
375 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
377 Объявляет — TArray<FSoftObjectPath> NewAvaAssets = InAvaAssets;
378 Объявляет — TArray<int32> NewPageIds;
382 Если (InsertAt.IsAddAbove())
384   Вызывает Algo::Reverse(NewAvaAssets)
387 Объявляет — bool bHasValidAssets = false;
388 Вызывает Rundown->Modify()
390 Перебор — for (const FSoftObjectPath& AvaAsset : NewAvaAssets)
392   Если (AvaAsset.IsNull())
394     Переходит к следующей итерации — continue;
398   Объявляет — const int32 NewTemplateId = Rundown->AddTemplate();
400   Если (NewTemplateId == FAvaRundownPage::InvalidPageId)
402     Переходит к следующей итерации — continue;
405   Вызывает Rundown->GetPage(NewTemplateId).UpdateAsset(AvaAsset)
407   Объявляет — int32 NewInstanceId = FAvaRundownPage::InvalidPageId;
409   Если (PageListReference.Type == EAvaRundownPageListType::Instance && InsertAt.IsValid())
411     Записывает в NewInstanceId значение Rundown->AddPageFromTemplate(NewTemplateId, FAvaRundownPageIdGeneratorParams::FromInsertPosition(InsertAt), InsertAt)
413   Иначе
415     Записывает в NewInstanceId значение Rundown->AddPageFromTemplate(NewTemplateId)
418   Если (NewInstanceId == FAvaRundownPage::InvalidPageId)
420     Переходит к следующей итерации — continue;
423   Если (PageListReference.Type == EAvaRundownPageListType::View)
425     Вызывает Rundown->AddPageToSubList(PageListReference, NewInstanceId, InsertAt)
428   Вызывает InsertAt.ConditionalUpdateAdjacentId(NewInstanceId)
429   Вызывает NewPageIds.Add(NewInstanceId)
430   Записывает в bHasValidAssets значение true
433 Если (bHasValidAssets)
435   Вызывает Refresh()
436   Вызывает DeselectPages()
437   Вызывает SelectPages(NewPageIds)
440 Возвращает bHasValidAssets
```

<a id="sym-840716"></a>

## SAvaRundownInstancedPageList::HandleDropRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 443 · function

```
bool SAvaRundownInstancedPageList::HandleDropRundowns(const TArray<FSoftObjectPath> & InRundownPaths,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 443–492

```
445 Объявляет — UAvaRundown* Rundown = GetValidRundown();
447 Если (!Rundown)
449   Возвращает false
452 Объявляет — FAvaRundownPageInsertPosition InsertPosition = MakeInsertPosition(InDropZone, InItem);
454 Объявляет — TArray<FSoftObjectPath> NewRundownPaths = InRundownPaths;
455 Объявляет — TArray<int32> NewPageIds;
459 Если (!InsertPosition.bAddBelow)
461   Вызывает Algo::Reverse(NewRundownPaths)
464 Вызывает Rundown->Modify()
466 Перебор — for (const FSoftObjectPath& RundownPath : NewRundownPaths)
468   Если (RundownPath.IsNull())
470     Переходит к следующей итерации — continue;
473   Если (const UAvaRundown* SourceRundown = Cast<UAvaRundown>(RundownPath.TryLoad()))
475     Объявляет — TArray<int32> ImportedPageIds = UE::AvaRundownEditor::Utils::ImportInstancedPagesFromRundown(Rundown, SourceRundown, InsertPosition);
476     Если (!ImportedPageIds.IsEmpty())
478       Вызывает NewPageIds.Append(ImportedPageIds)
479       Вызывает InsertPosition.ConditionalUpdateAdjacentId(NewPageIds.Last())
484 Если (!NewPageIds.IsEmpty())
486   Вызывает Refresh()
487   Вызывает DeselectPages()
488   Вызывает SelectPages(NewPageIds)
491 Возвращает !NewPageIds.IsEmpty()
```

<a id="sym-840717"></a>

## SAvaRundownInstancedPageList::HandleDropPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 494 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIds(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 494–565

```
497 Если (InPageIds.IsEmpty())
499   Возвращает true
502 Объявляет — UAvaRundown* Rundown = GetValidRundown();
504 Если (!Rundown)
506   Возвращает false
509 Объявляет — const bool bFromTemplates = InPageListReference.Type == EAvaRundownPageListType::Template;
510 Объявляет — const bool bFromMainList = InPageListReference.Type == EAvaRundownPageListType::Instance;
511 Объявляет — const bool bFromSubList = Rundown->IsValidSubList(InPageListReference);
513 Если (!bFromTemplates && !bFromMainList && !bFromSubList)
515   Возвращает false
518 Объявляет — const bool bToMainList = PageListReference.Type == EAvaRundownPageListType::Instance;
519 Объявляет — const bool bToSubList = Rundown->IsValidSubList(PageListReference);
521 Если (!bToMainList && !bToSubList)
523   Возвращает false
526 Объявляет — FScopedTransaction DropTransaction(LOCTEXT("DropTransaction", "Drop Pages"));
527 Вызывает Rundown->Modify()
528 Объявляет — bool bDidSomething = false;
530 Если (bToMainList)
532   Если (bFromTemplates)
534     Записывает в bDidSomething значение HandleDropPageIdsOnMainListFromTemplates(InPageIds, InDropZone, InItem)
536   Иначе
536     Если (bFromMainList)
538       Записывает в bDidSomething значение HandleDropPageIdsOnMainListFromMainList(InPageIds, InDropZone, InItem)
542 Иначе
542   Если (bToSubList)
544     Если (bFromTemplates)
546       Записывает в bDidSomething значение HandleDropPageIdsOnSubListFromTemplates(InPageIds, InDropZone, InItem)
548     Иначе
548       Если (bFromMainList)
550         Записывает в bDidSomething значение HandleDropPageIdsOnSubListFromMainList(InPageIds, InDropZone, InItem)
552       Иначе
552         Если (bFromSubList)
554           Записывает в bDidSomething значение HandleDropPageIdsOnSubListFromSubList(InPageListReference, InPageIds, InDropZone, InItem)
558 Если (!bDidSomething)
561   Вызывает DropTransaction.Cancel()
564 Возвращает bDidSomething
```

<a id="sym-840718"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 567 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromTemplates(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 567–627

```
569 Если (PageListReference.Type != EAvaRundownPageListType::Instance)
571   Возвращает false
575 Если (InPageIds.IsEmpty())
577   Возвращает true
580 Объявляет — UAvaRundown* Rundown = GetValidRundown();
582 Если (!Rundown || !Rundown->CanAddPage())
584   Возвращает false
587 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
589 Если (InsertAt.IsValid())
591   Объявляет — const int32 DroppedOnPageIndex = Rundown->GetInstancedPages().GetPageIndex(InsertAt.AdjacentId);
593   Если (DroppedOnPageIndex == INDEX_NONE)
595     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
599 Объявляет — TArray<int32> ActualPageIds = InPageIds;
600 Объявляет — TArray<int32> NewPageIds;
601 Вызывает NewPageIds.Reserve(InPageIds.Num())
603 Если (InsertAt.IsAddAbove())
605   Вызывает Algo::Reverse(ActualPageIds)
608 Перебор — for (const int32 PageId : ActualPageIds)
610   Объявляет — int32 NewInstanceId = Rundown->AddPageFromTemplate(PageId, FAvaRundownPageIdGeneratorParams::FromInsertPosition(InsertAt), InsertAt);
612   Если (NewInstanceId != FAvaRundownPage::InvalidPageId)
614     Вызывает NewPageIds.Add(NewInstanceId)
615     Вызывает InsertAt.ConditionalUpdateAdjacentId(NewInstanceId)
619 Если (NewPageIds.IsEmpty())
621   Возвращает false
624 Вызывает SelectPages(NewPageIds, true)
626 Возвращает true
```

<a id="sym-840719"></a>

## SAvaRundownInstancedPageList::HandleDropExternalFiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 629 · function

```
bool SAvaRundownInstancedPageList::HandleDropExternalFiles(const TArray<FString> & InFiles,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 629–700

```
631 Объявляет — UAvaRundown* Rundown = GetValidRundown();
633 Если (!Rundown)
635   Возвращает false
638 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
640 Объявляет — TArray<FString> NewFiles = InFiles;
641 Объявляет — TArray<int32> NewPageIds;
645 Если (InsertAt.IsAddAbove())
647   Вызывает Algo::Reverse(NewFiles)
650 Вызывает Rundown->Modify()
652 Перебор — for (const FString& File : InFiles)
654   Если (FPathViews::GetExtension(File).Equals(TEXT("json"), ESearchCase::IgnoreCase))
656     Объявляет — using namespace UE::AvaRundownEditor::Utils;
657     Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
658     Объявляет — const TStrongObjectPtr<UAvaRundown> TmpRundown(NewObject<UAvaRundown>());
659     Объявляет — FText ErrorMessage;
661     Если (LoadRundownFromJson(TmpRundown.Get(), *File, ErrorMessage))
663       Если (!TmpRundown->GetInstancedPages().Pages.IsEmpty())
665         Объявляет — TArray<int32> ImportedPageIds = ImportInstancedPagesFromRundown(GetRundown(), TmpRundown.Get(), InsertAt);
666         Если (!ImportedPageIds.IsEmpty())
668           Вызывает NewPageIds.Append(ImportedPageIds)
669           Вызывает InsertAt.ConditionalUpdateAdjacentId(NewPageIds.Last())
671         Иначе
673           Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to merge %ls in current rundown.", *File)
676       Иначе
678         Вызывает UE_LOGF(LogAvaRundown, Warning, "Merging %ls has no instanced pages to merge.", *File)
681     Иначе
683       Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to load rundown from file \"%ls\". Reason: %ls.", *File, *ErrorMessage.ToString())
686   Иначе
688     Вызывает UE_LOGF(LogAvaRundown, Error, "%ls is not a supported file type. Only rundowns in \"json\" format are supported.", *File)
692 Если (!NewPageIds.IsEmpty())
694   Вызывает Refresh()
695   Вызывает DeselectPages()
696   Вызывает SelectPages(NewPageIds)
699 Возвращает !NewPageIds.IsEmpty()
```

<a id="sym-840720"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromMainList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 702 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromMainList(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 702–799

```
704 Если (PageListReference.Type != EAvaRundownPageListType::Instance)
706   Возвращает false
710 Если (InPageIds.IsEmpty())
712   Возвращает true
715 Объявляет — UAvaRundown* Rundown = GetValidRundown();
717 Если (!Rundown || !Rundown->CanChangePageOrder())
719   Возвращает false
722 Объявляет — const FAvaRundownPageCollection& InstancedPageCollection = Rundown->GetInstancedPages();
723 Объявляет — int32 DroppedOnPageIndex = INDEX_NONE;
725 Если (InItem.IsValid() && InstancedPageCollection.PageIndices.Contains(InItem->GetPageId()))
727   Записывает в DroppedOnPageIndex значение InstancedPageCollection.PageIndices[InItem->GetPageId()]
730   Если (InPageIds.Num() == 1 && DroppedOnPageIndex == InPageIds[0])
732     Возвращает true
736 Объявляет — TArray<int32> MovedPageIdIndices;
737 Объявляет — TArray<int32> NewPageOrder;
738 Объявляет — TArray<int32> NewSelectedIds;
740 Вызывает MovedPageIdIndices.Reserve(InPageIds.Num())
741 Вызывает NewPageOrder.Reserve(PageViews.Num())
742 Вызывает NewSelectedIds.Reserve(InPageIds.Num())
745 Перебор — for (int32 PageId : InPageIds)
747   Если (const int32* PageIndexPtr = InstancedPageCollection.PageIndices.Find(PageId))
749     Вызывает MovedPageIdIndices.Add(*PageIndexPtr)
750     Вызывает NewSelectedIds.Add(PageId)
755 Если (MovedPageIdIndices.IsEmpty())
757   Возвращает true
760 Цикл — for (int32 PageViewIndex = 0; PageViewIndex < PageViews.Num(); ++PageViewIndex)
762   Объявляет — const bool bHasMovedThisPage = MovedPageIdIndices.Contains(PageViewIndex);
764   Если (PageViewIndex == DroppedOnPageIndex)
766     Объявляет — const bool bAddBefore = InDropZone == EItemDropZone::AboveItem;
768     Если (bAddBefore)
770       Вызывает NewPageOrder.Append(MovedPageIdIndices)
774     Если (!bHasMovedThisPage)
776       Вызывает NewPageOrder.Add(PageViewIndex)
779     Если (!bAddBefore)
781       Вызывает NewPageOrder.Append(MovedPageIdIndices)
784     Переходит к следующей итерации — continue;
787   Если (bHasMovedThisPage)
789     Переходит к следующей итерации — continue;
792   Вызывает NewPageOrder.Add(PageViewIndex)
795 Вызывает Rundown->ChangePageOrder(UAvaRundown::InstancePageList, NewPageOrder)
796 Вызывает SelectPages(NewSelectedIds, true)
798 Возвращает true
```

<a id="sym-840721"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 801 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromTemplates(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 801–868

```
803 Если (PageListReference.Type != EAvaRundownPageListType::View)
805   Возвращает false
809 Если (InPageIds.IsEmpty())
811   Возвращает true
814 Объявляет — UAvaRundown* Rundown = GetValidRundown();
816 Если (!Rundown || !Rundown->CanAddPage() || !Rundown->IsValidSubList(PageListReference))
818   Возвращает false
821 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
823 Если (InsertAt.IsValid())
826   Объявляет — const FAvaRundownSubList& ToSubList = Rundown->GetSubList(PageListReference);
827   Если (!ToSubList.PageIds.Contains(InsertAt.AdjacentId))
829     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
833 Объявляет — TArray<int32> ActualPageIds = InPageIds;
834 Объявляет — TArray<int32> NewPageIds;
835 Вызывает NewPageIds.Reserve(InPageIds.Num())
837 Если (InsertAt.IsAddAbove())
839   Вызывает Algo::Reverse(ActualPageIds)
842 Перебор — for (const int32 PageId : ActualPageIds)
844   Объявляет — const int32 NewInstanceId = Rundown->AddPageFromTemplate(PageId, FAvaRundownPageIdGeneratorParams::FromInsertPosition(InsertAt), InsertAt);
846   Если (NewInstanceId != FAvaRundownPage::InvalidPageId)
848     Вызывает NewPageIds.Add(NewInstanceId)
852 Если (NewPageIds.IsEmpty())
854   Возвращает false
857 Перебор — for (const int32 PageId : NewPageIds)
859   Если (Rundown->AddPageToSubList(PageListReference, PageId, InsertAt))
861     Вызывает InsertAt.ConditionalUpdateAdjacentId(PageId)
865 Вызывает SelectPages(NewPageIds, true)
867 Возвращает true
```

<a id="sym-840722"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromMainList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 870 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromMainList(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 870–979

```
872 Если (PageListReference.Type != EAvaRundownPageListType::View)
874   Возвращает false
878 Если (InPageIds.IsEmpty())
880   Возвращает true
883 Объявляет — UAvaRundown* Rundown = GetValidRundown();
885 Если (!Rundown || !Rundown->CanAddPage() || !Rundown->IsValidSubList(PageListReference))
887   Возвращает false
890 Объявляет — FAvaRundownSubList& ToSubList = Rundown->GetSubList(PageListReference);
892 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
894 Объявляет — int32 DroppedOnPageIndex = INDEX_NONE;
896 Если (InsertAt.IsValid())
898   Записывает в DroppedOnPageIndex значение ToSubList.PageIds.IndexOfByKey(InsertAt.AdjacentId)
899   Если (DroppedOnPageIndex == INDEX_NONE)
901     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
905 Объявляет — TArray<int32> ActualPageIds;
906 Вызывает ActualPageIds.Reserve(InPageIds.Num())
909 Перебор — for (int32 PageId : InPageIds)
911   Если (!ToSubList.PageIds.Contains(PageId))
913     Вызывает ActualPageIds.Add(PageId)
917 Если (InsertAt.IsAddAbove())
919   Вызывает Algo::Reverse(ActualPageIds)
922 Если (InsertAt.IsValid() && InPageIds.Contains(InsertAt.AdjacentId))
925   Если (DroppedOnPageIndex != INDEX_NONE && InsertAt.IsAddAbove())
927     Цикл — for (DroppedOnPageIndex = DroppedOnPageIndex - 1; DroppedOnPageIndex > INDEX_NONE; --DroppedOnPageIndex)
929       Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
931         Выходит из ближайшего цикла или switch — break;
937   Если (DroppedOnPageIndex == INDEX_NONE)
939     Цикл — for (DroppedOnPageIndex = ToSubList.PageIds.Num() - 1; DroppedOnPageIndex > INDEX_NONE; --DroppedOnPageIndex)
941       Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
943         Выходит из ближайшего цикла или switch — break;
947   Иначе
947     Если (InsertAt.IsAddBelow())
949       Цикл — for (DroppedOnPageIndex = DroppedOnPageIndex + 1; DroppedOnPageIndex < ToSubList.PageIds.Num(); ++DroppedOnPageIndex)
951         Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
953           Выходит из ближайшего цикла или switch — break;
959   Если (DroppedOnPageIndex == INDEX_NONE || !ToSubList.PageIds.IsValidIndex(DroppedOnPageIndex))
961     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
964   Иначе
966     Записывает в InsertAt.AdjacentId значение ToSubList.PageIds[DroppedOnPageIndex]
970 Перебор — for (const int32 PageId : ActualPageIds)
972   Вызывает Rundown->AddPageToSubList(PageListReference, PageId, InsertAt)
973   Вызывает InsertAt.ConditionalUpdateAdjacentId(PageId)
976 Вызывает SelectPages(ActualPageIds, true)
978 Возвращает true
```

<a id="sym-840723"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 981 · function

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromSubList(const FAvaRundownPageListReference & InFromList,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 981–1121

```
983 Если (PageListReference.Type != EAvaRundownPageListType::View)
985   Возвращает false
988 Объявляет — UAvaRundown* Rundown = GetValidRundown();
989 Если (!Rundown || !Rundown->IsValidSubList(PageListReference) || !Rundown->IsValidSubList(InFromList))
991   Возвращает false
994 Если (PageListReference == InFromList)
996   Если (!Rundown->CanChangePageOrder())
998     Возвращает false
1001 Иначе
1003   Если (!Rundown->CanAddPage())
1005     Возвращает false
1009 Объявляет — FAvaRundownSubList& ToSubList = Rundown->GetSubList(PageListReference);
1011 Объявляет — FAvaRundownPageInsertPosition InsertAt = MakeInsertPosition(InDropZone, InItem);
1013 Объявляет — int32 DroppedOnPageIndex = INDEX_NONE;
1015 Если (InsertAt.IsValid())
1017   Записывает в DroppedOnPageIndex значение ToSubList.PageIds.IndexOfByKey(InsertAt.AdjacentId)
1019   Если (DroppedOnPageIndex == INDEX_NONE)
1021     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
1025 Объявляет — TArray<int32> ActualPageIds;
1026 Вызывает ActualPageIds.Reserve(InPageIds.Num())
1029 Если (PageListReference == InFromList)
1031   Если (ToSubList.PageIds.Num() <= 1)
1033     Возвращает true
1037   Записывает в ActualPageIds значение InPageIds
1039 Иначе
1042   Перебор — for (int32 PageId : InPageIds)
1044     Если (!ToSubList.PageIds.Contains(PageId))
1046       Вызывает ActualPageIds.Add(PageId)
1052 Если (ActualPageIds.IsEmpty())
1054   Возвращает true
1057 Если (InsertAt.IsAddAbove())
1059   Вызывает Algo::Reverse(ActualPageIds)
1062 Если (InsertAt.IsValid() && InPageIds.Contains(InsertAt.AdjacentId))
1065   Если (DroppedOnPageIndex != INDEX_NONE && InsertAt.IsAddAbove())
1067     Цикл — for (DroppedOnPageIndex = DroppedOnPageIndex - 1; DroppedOnPageIndex > INDEX_NONE; --DroppedOnPageIndex)
1069       Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
1071         Выходит из ближайшего цикла или switch — break;
1077   Если (DroppedOnPageIndex == INDEX_NONE)
1079     Цикл — for (DroppedOnPageIndex = ToSubList.PageIds.Num() - 1; DroppedOnPageIndex > INDEX_NONE; --DroppedOnPageIndex)
1081       Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
1083         Выходит из ближайшего цикла или switch — break;
1087   Иначе
1087     Если (InsertAt.IsAddBelow())
1089       Цикл — for (DroppedOnPageIndex = DroppedOnPageIndex + 1; DroppedOnPageIndex < ToSubList.PageIds.Num(); ++DroppedOnPageIndex)
1091         Если (InPageIds.Contains(ToSubList.PageIds[DroppedOnPageIndex]) == false)
1093           Выходит из ближайшего цикла или switch — break;
1099   Если (DroppedOnPageIndex == INDEX_NONE || !ToSubList.PageIds.IsValidIndex(DroppedOnPageIndex))
1101     Записывает в InsertAt.AdjacentId значение FAvaRundownPage::InvalidPageId
1104   Иначе
1106     Записывает в InsertAt.AdjacentId значение ToSubList.PageIds[DroppedOnPageIndex]
1110 Вызывает Rundown->RemovePagesFromSubList(InFromList, InPageIds)
1112 Перебор — for (const int32 PageId : ActualPageIds)
1114   Вызывает Rundown->AddPageToSubList(PageListReference, PageId, InsertAt)
1115   Вызывает InsertAt.ConditionalUpdateAdjacentId(PageId)
1118 Вызывает SelectPages(ActualPageIds, true)
1120 Возвращает true
```

<a id="sym-840724"></a>

## SAvaRundownInstancedPageList::OnTabActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1123 · function

```
void SAvaRundownInstancedPageList::OnTabActivated(TSharedRef<SDockTab> InDockTab,ETabActivationCause InActivationCause)
```

Передаёт управление MakeActive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает MakeActive()
```

<a id="sym-840725"></a>

## SAvaRundownInstancedPageList::PlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1128 · function

```
void SAvaRundownInstancedPageList::PlaySelectedPage() const
```

AST · строки 1128–1135

```
1130 Если (UAvaRundown* Rundown = GetRundown())
1132   Объявляет — const TArray<int32> PageIds = GetPagesToTakeIn();
1133   Вызывает Rundown->PlayPages(PageIds, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-840726"></a>

## SAvaRundownInstancedPageList::CanPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1137 · function

```
bool SAvaRundownInstancedPageList::CanPlaySelectedPage() const
```

AST · строки 1137–1141

```
1139 Объявляет — const TArray<int32> PageIds = GetPagesToTakeIn();
1140 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840727"></a>

## SAvaRundownInstancedPageList::CanLoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1143 · function

```
bool SAvaRundownInstancedPageList::CanLoadAllPages() const
```

AST · строки 1143–1146

```
1145 Возвращает CanLoadPages(GetAllPageIds())
```

<a id="sym-840728"></a>

## SAvaRundownInstancedPageList::LoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1148 · function

```
void SAvaRundownInstancedPageList::LoadAllPages()
```

AST · строки 1148–1151

```
1150 Вызывает LoadPages(GetAllPageIds())
```

<a id="sym-840729"></a>

## SAvaRundownInstancedPageList::CanLoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1153 · function

```
bool SAvaRundownInstancedPageList::CanLoadNextPages() const
```

AST · строки 1153–1157

```
1155 Объявляет — const int32 NextPageId = GetNextPageIdToLoad();
1156 Возвращает CanLoadPages(MakeArrayView(&NextPageId, 1))
```

<a id="sym-840730"></a>

## SAvaRundownInstancedPageList::LoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1159 · function

```
void SAvaRundownInstancedPageList::LoadNextPages()
```

AST · строки 1159–1163

```
1161 Объявляет — const int32 NextPageId = GetNextPageIdToLoad();
1162 Вызывает LoadPages(MakeArrayView(&NextPageId, 1))
```

<a id="sym-840731"></a>

## SAvaRundownInstancedPageList::CanLoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1165 · function

```
bool SAvaRundownInstancedPageList::CanLoadSelectedPages() const
```

Возвращает результат CanLoadPages с аргументами SelectedPageIds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1165–1168

```
1167 Возвращает CanLoadPages(SelectedPageIds)
```

<a id="sym-840732"></a>

## SAvaRundownInstancedPageList::LoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1170 · function

```
void SAvaRundownInstancedPageList::LoadSelectedPages()
```

Передаёт управление LoadPages с аргументами SelectedPageIds. Сам вызов записан как отдельная инструкция.

AST · строки 1170–1173

```
1172 Вызывает LoadPages(SelectedPageIds)
```

<a id="sym-840733"></a>

## SAvaRundownInstancedPageList::CanLoadPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1175 · function

```
bool SAvaRundownInstancedPageList::CanLoadPages(TConstArrayView<int32> InPageIds) const
```

AST · строки 1175–1193

```
1177 Объявляет — const UAvaRundown* const Rundown = GetRundown();
1178 Если (!Rundown)
1180   Возвращает false
1183 Объявляет — constexpr bool bIsPreview = false;
1185 Перебор — for (int32 PageId : InPageIds)
1187   Если (Rundown->CanPlayPage(PageId, bIsPreview))
1189     Возвращает true
1192 Возвращает false
```

<a id="sym-840734"></a>

## SAvaRundownInstancedPageList::LoadPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1195 · function

```
void SAvaRundownInstancedPageList::LoadPages(TConstArrayView<int32> InPageIds)
```

AST · строки 1195–1214

```
1197 Объявляет — UAvaRundown* const Rundown = GetRundown();
1198 Если (!Rundown)
1200   Завершает вызов без значения
1203 Объявляет — constexpr bool bIsPreview = false;
1204 Объявляет — const FName PreviewChannel = NAME_None;
1206 Объявляет — IAvaRundownPageLoadingManager& PageLoadingManager = Rundown->GetPageLoadingManager();
1207 Перебор — for (int32 PageId : InPageIds)
1209   Если (Rundown->CanPlayPage(PageId, bIsPreview))
1211     Вызывает PageLoadingManager.RequestLoadPage(PageId, bIsPreview, PreviewChannel)
```

<a id="sym-840735"></a>

## SAvaRundownInstancedPageList::CanUpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1216 · function

```
bool SAvaRundownInstancedPageList::CanUpdateValuesOnSelectedPage() const
```

AST · строки 1216–1220

```
1218 Объявляет — const TArray<int32> PageIds = GetPagesToUpdate();
1219 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840736"></a>

## SAvaRundownInstancedPageList::UpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1222 · function

```
void SAvaRundownInstancedPageList::UpdateValuesOnSelectedPage()
```

AST · строки 1222–1232

```
1224 Если (const UAvaRundown* Rundown = GetRundown())
1226   Объявляет — const TArray<int32> PageIds = GetPagesToUpdate();
1227   Перебор — for (const int32 PageId : PageIds)
1229     Вызывает Rundown->PushRuntimeRemoteControlValues(PageId, false)
```

<a id="sym-840737"></a>

## SAvaRundownInstancedPageList::ContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1234 · function

```
void SAvaRundownInstancedPageList::ContinueSelectedPage() const
```

AST · строки 1234–1244

```
1236 Если (UAvaRundown* Rundown = GetRundown())
1238   Объявляет — const TArray<int32> PageIds = GetPagesToContinue();
1239   Перебор — for (const int32 PageId : PageIds)
1241     Вызывает Rundown->ContinuePage(PageId, false)
```

<a id="sym-840738"></a>

## SAvaRundownInstancedPageList::CanContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1246 · function

```
bool SAvaRundownInstancedPageList::CanContinueSelectedPage() const
```

AST · строки 1246–1250

```
1248 Объявляет — const TArray<int32> PageIds = GetPagesToContinue();
1249 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840739"></a>

## SAvaRundownInstancedPageList::StopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1252 · function

```
void SAvaRundownInstancedPageList::StopSelectedPage(bool bInForce) const
```

AST · строки 1252–1260

```
1254 Если (UAvaRundown* Rundown = GetRundown())
1256   Объявляет — const EAvaRundownPageStopOptions StopOptions = bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
1257   Объявляет — const TArray<int32> PageIds = GetPagesToTakeOut(bInForce);
1258   Вызывает Rundown->StopPages(PageIds, StopOptions, false)
```

<a id="sym-840740"></a>

## SAvaRundownInstancedPageList::CanStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1262 · function

```
bool SAvaRundownInstancedPageList::CanStopSelectedPage(bool bInForce) const
```

AST · строки 1262–1266

```
1264 Объявляет — const TArray<int32> PageIds = GetPagesToTakeOut(bInForce);
1265 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840741"></a>

## SAvaRundownInstancedPageList::PlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1268 · function

```
TArray<int32> SAvaRundownInstancedPageList::PlayNextPage() const
```

AST · строки 1268–1281

```
1270 Объявляет — TArray<int32> NextPageIds;
1271 Если (UAvaRundown* Rundown = GetRundown())
1273   Объявляет — const int32 PageIdToTakeNext = GetPageIdToTakeNext();
1274   Если (IsPageIdValid(PageIdToTakeNext))
1276     Вызывает Rundown->PlayPage(PageIdToTakeNext, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
1277     Вызывает NextPageIds.Add(PageIdToTakeNext)
1280 Возвращает NextPageIds
```

<a id="sym-840742"></a>

## SAvaRundownInstancedPageList::CanPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1283 · function

```
bool SAvaRundownInstancedPageList::CanPlayNextPage() const
```

AST · строки 1283–1287

```
1285 Объявляет — const int32 PageIdToTakeNext = GetPageIdToTakeNext();
1286 Возвращает IsPageIdValid(PageIdToTakeNext)
```

<a id="sym-840743"></a>

## SAvaRundownInstancedPageList::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1289 · function

```
void SAvaRundownInstancedPageList::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

AST · строки 1289–1311

```
1291 Если (PageListReference != InParams.PageListReference)
1293   Завершает вызов без значения
1296 Если (PageListReference.Type == EAvaRundownPageListType::View)
1298   Если (const UAvaRundown* Rundown = GetValidRundown())
1301     Если (!Rundown->IsValidSubList(PageListReference))
1303       Вызывает RequestCloseTab()
1304       Завершает вызов без значения
1309 Вызывает RefreshPagesVisibility()
1310 Вызывает Refresh()
```

<a id="sym-840744"></a>

## SAvaRundownInstancedPageList::OnActiveListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1313 · function

```
void SAvaRundownInstancedPageList::OnActiveListChanged()
```

AST · строки 1313–1326

```
1316 Если (PageListReference.Type == EAvaRundownPageListType::View)
1318   Если (const UAvaRundown* Rundown = GetValidRundown())
1320     Если (!Rundown->IsValidSubList(PageListReference))
1322       Вызывает RequestCloseTab()
```

<a id="sym-840745"></a>

## SAvaRundownInstancedPageList::RequestCloseTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1328 · function

```
void SAvaRundownInstancedPageList::RequestCloseTab()
```

AST · строки 1328–1336

```
1330 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = GetRundownEditor())
1332   Объявляет — const FName DocumentTabId = FAvaRundownSubListDocumentTabFactory::GetTabId(PageListReference);
1333   Вызывает RundownEditor->RequestCloseDocumentTab(DocumentTabId)
1334   Вызывает RundownEditor->UnregisterDocumentTabFactory(DocumentTabId)
```

<a id="sym-840746"></a>

## SAvaRundownInstancedPageList::MakeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1338 · function

```
FReply SAvaRundownInstancedPageList::MakeActive()
```

AST · строки 1338–1347

```
1340 Если (CanMakeActive())
1342   Вызывает GetRundown()->SetActivePageList(PageListReference)
1343   Возвращает FReply::Handled()
1346 Возвращает FReply::Unhandled()
```

<a id="sym-840747"></a>

## SAvaRundownInstancedPageList::CanMakeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1349 · function

```
bool SAvaRundownInstancedPageList::CanMakeActive() const
```

AST · строки 1349–1360

```
1351 Если (const UAvaRundown* const Rundown = GetValidRundown())
1353   Если (Rundown->IsPlaying())
1355     Возвращает false
1357   Возвращает (Rundown->GetActivePageListReference() != PageListReference)
1359 Возвращает false
```

<a id="sym-840748"></a>

## SAvaRundownInstancedPageList::GetMakeActiveButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1362 · function

```
FSlateColor SAvaRundownInstancedPageList::GetMakeActiveButtonColor() const
```

AST · строки 1362–1376

```
1364 Объявляет — static const FSlateColor Inactive(FStyleColors::AccentGray.GetSpecifiedColor());
1365 Объявляет — static const FSlateColor Active(FStyleColors::PrimaryHover.GetSpecifiedColor());
1367 Если (const UAvaRundown* const Rundown = GetValidRundown())
1369   Если (Rundown->GetActivePageListReference() == PageListReference)
1371     Возвращает Active
1375 Возвращает Inactive
```

<a id="sym-840749"></a>

## SAvaRundownInstancedPageList::GetPageViewName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1378 · function

```
FText SAvaRundownInstancedPageList::GetPageViewName() const
```

AST · строки 1378–1389

```
1380 Если (const UAvaRundown* const Rundown = GetValidRundown())
1382   Объявляет — const FAvaRundownSubList& SubList = Rundown->GetSubList(PageListReference);
1383   Если (SubList.IsValid())
1385     Возвращает SubList.Name
1388 Возвращает FText::GetEmpty()
```

<a id="sym-840750"></a>

## SAvaRundownInstancedPageList::OnPageViewNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1391 · function

```
void SAvaRundownInstancedPageList::OnPageViewNameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

AST · строки 1391–1407

```
1393 Если (InCommitType == ETextCommit::Default || InCommitType == ETextCommit::OnCleared)
1395   Завершает вызов без значения
1398 Если (UAvaRundown* const Rundown = GetValidRundown())
1400   Если (Rundown->IsValidSubList(PageListReference))
1402     Объявляет — FScopedTransaction Transaction(LOCTEXT("RenamePageView", "Rename Page View"));
1403     Вызывает Rundown->Modify()
1404     Вызывает Rundown->RenameSubList(PageListReference, InNewText)
```

<a id="sym-840751"></a>

## SAvaRundownInstancedPageList::OnDeletePageView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1409 · function

```
FReply SAvaRundownInstancedPageList::OnDeletePageView()
```

AST · строки 1409–1426

```
1411 Если (UAvaRundown* const Rundown = GetValidRundown())
1413   Если (Rundown->IsValidSubList(PageListReference))
1415     Объявляет — FScopedTransaction Transaction(LOCTEXT("DeletePageView", "Delete Page View"));
1416     Вызывает Rundown->Modify()
1417     Если (Rundown->RemoveSubList(PageListReference))
1419       Возвращает FReply::Handled()
1422     Вызывает Transaction.Cancel()
1425 Возвращает FReply::Unhandled()
```

<a id="sym-840752"></a>

## SAvaRundownInstancedPageList::AddPastedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1428 · function

```
TArray<int32> SAvaRundownInstancedPageList::AddPastedPages(const TArray<FAvaRundownPage> & InPages)
```

AST · строки 1428–1437

```
1430 Если (UAvaRundown* Rundown = GetValidRundown())
1432   Объявляет — using namespace UE::AvaRundownEditor::Utils;
1433   Объявляет — FImportTemplateMap ImportedTemplateIds;
1434   Возвращает ImportInstancedPages(Rundown, PageListReference, InPages, {}, ImportedTemplateIds)
1436 Возвращает {}
```

<a id="sym-840753"></a>

## SAvaRundownInstancedPageList::FilterPlayingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1439 · function

```
TArray<int32> SAvaRundownInstancedPageList::FilterPlayingPages(FFilterPageFunctionRef InFilterPageFunction) const
```

AST · строки 1439–1446

```
1441 Если (const UAvaRundown* Rundown = GetRundown())
1443   Возвращает InFilterPageFunction(Rundown, Rundown->GetPlayingPageIds())
1445 Возвращает {}
```

<a id="sym-840754"></a>

## SAvaRundownInstancedPageList::FilterSelectedOrPlayingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1448 · function

```
TArray<int32> SAvaRundownInstancedPageList::FilterSelectedOrPlayingPages(FFilterPageFunctionRef InFilterPageFunction,const bool bInAllowFallback) const
```

AST · строки 1448–1463

```
1450 Если (const UAvaRundown* Rundown = GetRundown())
1452   Если (!SelectedPageIds.IsEmpty())
1454     Объявляет — const TArray<int32> SelectedPages = InFilterPageFunction(Rundown, SelectedPageIds);
1455     Если (!bInAllowFallback || !SelectedPages.IsEmpty())
1457       Возвращает SelectedPages
1460   Возвращает InFilterPageFunction(Rundown, Rundown->GetPlayingPageIds())
1462 Возвращает {}
```

<a id="sym-840755"></a>

## SAvaRundownInstancedPageList::FilterPageSetForProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1465 · function

```
TArray<int32> SAvaRundownInstancedPageList::FilterPageSetForProgram(FFilterPageFunctionRef InFilterPageFunction,const EAvaRundownPageSet InPageSet) const
```

AST · строки 1465–1480

```
1467 Выбор ветви — switch (InPageSet)
1469   Ветка EAvaRundownPageSet::SelectedOrPlayingStrict
1470     Возвращает FilterSelectedOrPlayingPages(InFilterPageFunction, /*bAllowFallback*/ false)
1471   Ветка EAvaRundownPageSet::SelectedOrPlaying
1472     Возвращает FilterSelectedOrPlayingPages(InFilterPageFunction, /*bAllowFallback*/ true)
1473   Ветка EAvaRundownPageSet::Selected
1474     Возвращает FilterSelectedPages(InFilterPageFunction)
1475   Ветка EAvaRundownPageSet::Playing
1476     Возвращает FilterPlayingPages(InFilterPageFunction)
1477   Ветка default
1478     Возвращает FilterSelectedOrPlayingPages(InFilterPageFunction, /*bAllowFallback*/ true)
```

<a id="sym-840756"></a>

## SAvaRundownInstancedPageList::GetAllPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1482 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetAllPageIds() const
```

AST · строки 1482–1494

```
1484 Объявляет — TArray<int32> PageIds;
1485 Вызывает PageIds.Reserve(PageViews.Num())
1486 Перебор — for (const FAvaRundownPageViewPtr& PageView : PageViews)
1488   Если (PageView.IsValid())
1490     Вызывает PageIds.Add(PageView->GetPageId())
1493 Возвращает PageIds
```

<a id="sym-840757"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1496 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToTakeIn() const
```

AST · строки 1496–1512

```
1498 Объявляет — auto KeepPagesToPlay = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanPlayPage(PageId, false)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1511 Возвращает FilterSelectedPages(KeepPagesToPlay)
```

<a id="sym-840758"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeIn::__anonea2adda60202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1499 · function

```
SAvaRundownInstancedPageList::GetPagesToTakeIn::__anonea2adda60202(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1499–1510

```
1498 Захват лямбды — []
1500 Объявляет — TArray<int32> OutPageIds;
1501 Вызывает OutPageIds.Reserve(InPageIds.Num())
1502 Перебор — for (int32 PageId : InPageIds)
1504   Если (InRundown->CanPlayPage(PageId, false))
1506     Вызывает OutPageIds.Add(PageId)
1509 Возвращает OutPageIds
```

<a id="sym-840759"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1514 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToTakeOut(bool bInForce) const
```

AST · строки 1514–1534

```
1516 Объявляет — const EAvaRundownPageStopOptions StopOptions = bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
1517 Объявляет — auto KeepPagesToStop = [StopOptions](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanStopPage(PageId, StopOptions, false)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1531 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
1532 Объявляет — const EAvaRundownPageSet PageSet = RundownEditorSettings ? RundownEditorSettings->TakeOutActionPageSet : EAvaRundownPageSet::SelectedOrPlaying;
1533 Возвращает FilterPageSetForProgram(KeepPagesToStop, PageSet)
```

<a id="sym-840760"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeOut::__anonea2adda60302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1518 · function

```
SAvaRundownInstancedPageList::GetPagesToTakeOut::__anonea2adda60302(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1518–1529

```
1517 Захват лямбды — [StopOptions]
1519 Объявляет — TArray<int32> OutPageIds;
1520 Вызывает OutPageIds.Reserve(InPageIds.Num())
1521 Перебор — for (int32 PageId : InPageIds)
1523   Если (InRundown->CanStopPage(PageId, StopOptions, false))
1525     Вызывает OutPageIds.Add(PageId)
1528 Возвращает OutPageIds
```

<a id="sym-840761"></a>

## SAvaRundownInstancedPageList::GetPagesToContinue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1536 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToContinue() const
```

AST · строки 1536–1555

```
1538 Объявляет — auto KeepPagesToContinue = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanContinuePage(PageId, false)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1552 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
1553 Объявляет — const EAvaRundownPageSet PageSet = RundownEditorSettings ? RundownEditorSettings->ContinueActionPageSet : EAvaRundownPageSet::SelectedOrPlaying;
1554 Возвращает FilterPageSetForProgram(KeepPagesToContinue, PageSet)
```

<a id="sym-840762"></a>

## SAvaRundownInstancedPageList::GetPagesToContinue::__anonea2adda60402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1539 · function

```
SAvaRundownInstancedPageList::GetPagesToContinue::__anonea2adda60402(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1539–1550

```
1538 Захват лямбды — []
1540 Объявляет — TArray<int32> OutPageIds;
1541 Вызывает OutPageIds.Reserve(InPageIds.Num())
1542 Перебор — for (int32 PageId : InPageIds)
1544   Если (InRundown->CanContinuePage(PageId, false))
1546     Вызывает OutPageIds.Add(PageId)
1549 Возвращает OutPageIds
```

<a id="sym-840763"></a>

## SAvaRundownInstancedPageList::GetPagesToUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1557 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToUpdate() const
```

AST · строки 1557–1576

```
1559 Объявляет — auto KeepPagesToUpdate = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->IsPagePlaying(PageId)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1573 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
1574 Объявляет — const EAvaRundownPageSet PageSet = RundownEditorSettings ? RundownEditorSettings->UpdateValuesActionPageSet : EAvaRundownPageSet::SelectedOrPlaying;
1575 Возвращает FilterPageSetForProgram(KeepPagesToUpdate, PageSet)
```

<a id="sym-840764"></a>

## SAvaRundownInstancedPageList::GetPagesToUpdate::__anonea2adda60502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1560 · function

```
SAvaRundownInstancedPageList::GetPagesToUpdate::__anonea2adda60502(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1560–1571

```
1559 Захват лямбды — []
1561 Объявляет — TArray<int32> OutPageIds;
1562 Вызывает OutPageIds.Reserve(InPageIds.Num())
1563 Перебор — for (int32 PageId : InPageIds)
1565   Если (InRundown->IsPagePlaying(PageId))
1567     Вызывает OutPageIds.Add(PageId)
1570 Возвращает OutPageIds
```

<a id="sym-840765"></a>

## SAvaRundownInstancedPageList::GetNextPageIdToLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1578 · function

```
int32 SAvaRundownInstancedPageList::GetNextPageIdToLoad() const
```

AST · строки 1578–1591

```
1580 Объявляет — const UAvaRundown* const Rundown = GetRundown();
1581 Если (!Rundown)
1583   Возвращает FAvaRundownPage::InvalidPageId
1587 Объявляет — const FAvaRundownPageListPlaybackContextCollection* const ContextCollection = Rundown->GetPageListPlaybackContextCollection();
1588 Объявляет — const bool bUseProgramContext = ContextCollection && ContextCollection->GetContext(/*bPreview*/false, /*PreviewChannel*/NAME_None).IsValid();
1590 Возвращает bUseProgramContext ? GetPageIdToTakeNext() : GetPageIdToPreviewNext()
```

<a id="sym-840766"></a>

## SAvaRundownInstancedPageList::GetPageIdToTakeNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1593 · function

```
int32 SAvaRundownInstancedPageList::GetPageIdToTakeNext() const
```

AST · строки 1593–1596

```
1595 Возвращает FAvaRundownPlaybackUtils::GetPageIdToPlayNext(GetRundown(), GetPageListReference(), /*bInPreview*/ false, NAME_None)
```

<a id="sym-840767"></a>

## SAvaRundownInstancedPageList::ResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1598 · function

```
void SAvaRundownInstancedPageList::ResetPagesToDefaults(bool bInResetToTemplate)
```

AST · строки 1598–1616

```
1600 Если (UAvaRundown* Rundown = GetRundown())
1602   Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetPagesTransaction", "Reset Pages"));
1603   Вызывает Rundown->Modify()
1605   Перебор — for (int32 PageId : SelectedPageIds)
1607     Объявляет — const EAvaPlayableRemoteControlChanges Changes = Rundown->ResetRemoteControlValues(PageId, bInResetToTemplate, /*bInIsDefault=*/false);
1610     Если (EnumHasAnyFlags(Changes, EAvaPlayableRemoteControlChanges::ControllerValues))
1612       Вызывает UE::AvaRundownEditor::Utils::ForceUpdatePageSummary(PageId, Rundown)
```

<a id="sym-840768"></a>

## SAvaRundownInstancedPageList::CanResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.cpp, строка 1618 · function

```
bool SAvaRundownInstancedPageList::CanResetPagesToDefaults(bool bInResetToTemplate) const
```

AST · строки 1618–1646

```
1620 Объявляет — bool bContainsDifferentValues = false;
1622 Если (UAvaRundown* Rundown = GetRundown())
1624   Перебор — for (const int32 PageId : SelectedPageIds)
1626     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
1628     Если (!Page.IsValidPage() || !Page.IsEnabled() || Page.IsTemplate())
1630       Возвращает false
1633     Объявляет — FAvaPlayableRemoteControlValues DefaultValues;
1634     Если (Page.GetDefaultRemoteControlValues(Rundown, bInResetToTemplate, DefaultValues))
1636       Объявляет — const FAvaPlayableRemoteControlValues& PageValues = Page.GetRemoteControlValues();
1637       Если (!(PageValues.HasSameEntityValues(DefaultValues) && PageValues.HasSameControllerValues(DefaultValues)))
1639         Записывает в bContainsDifferentValues значение true
1645 Возвращает bContainsDifferentValues
```

<a id="sym-840769"></a>

## SAvaRundownInstancedPageList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 16 · function

```
SAvaRundownInstancedPageList::SLATE_BEGIN_ARGS(SAvaRundownInstancedPageList)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-840770"></a>

## SAvaRundownInstancedPageList::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 17 · prototype

```
SAvaRundownInstancedPageList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840771"></a>

## SAvaRundownInstancedPageList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 24 · prototype

```
void SAvaRundownInstancedPageList::Refresh()
```

[Разбор связанной реализации](symbols-0841.md#sym-840711)

Комментарий исходника

```
~ Begin SAvaRundownPageList
```

<a id="sym-840772"></a>

## SAvaRundownInstancedPageList::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 25 · prototype

```
void SAvaRundownInstancedPageList::CreateColumns()
```

[Разбор связанной реализации](symbols-0841.md#sym-840712)

<a id="sym-840773"></a>

## SAvaRundownInstancedPageList::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 26 · prototype

```
TSharedPtr<SWidget> SAvaRundownInstancedPageList::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0841.md#sym-840713)

<a id="sym-840774"></a>

## SAvaRundownInstancedPageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 27 · prototype

```
void SAvaRundownInstancedPageList::BindCommands()
```

[Разбор связанной реализации](symbols-0841.md#sym-840714)

<a id="sym-840775"></a>

## SAvaRundownInstancedPageList::HandleDropAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 28 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropAssets(const TArray<FSoftObjectPath> & InAvaAssets,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840715)

<a id="sym-840776"></a>

## SAvaRundownInstancedPageList::HandleDropRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 29 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropRundowns(const TArray<FSoftObjectPath> & InRundownPaths,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840716)

<a id="sym-840777"></a>

## SAvaRundownInstancedPageList::HandleDropPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 30 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIds(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840717)

<a id="sym-840778"></a>

## SAvaRundownInstancedPageList::HandleDropExternalFiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 31 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropExternalFiles(const TArray<FString> & InFiles,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840719)

<a id="sym-840779"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 34 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromTemplates(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840718)

<a id="sym-840780"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromMainList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 35 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnMainListFromMainList(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840720)

<a id="sym-840781"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 36 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromTemplates(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840721)

<a id="sym-840782"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromMainList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 37 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromMainList(const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840722)

<a id="sym-840783"></a>

## SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 38 · prototype

```
bool SAvaRundownInstancedPageList::HandleDropPageIdsOnSubListFromSubList(const FAvaRundownPageListReference & InFromList,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840723)

<a id="sym-840784"></a>

## SAvaRundownInstancedPageList::OnTabActivated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 40 · prototype

```
void SAvaRundownInstancedPageList::OnTabActivated(TSharedRef<SDockTab> InDockTab,ETabActivationCause InActivationCause)
```

[Разбор связанной реализации](symbols-0841.md#sym-840724)

<a id="sym-840785"></a>

## SAvaRundownInstancedPageList::PlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 43 · prototype

```
void SAvaRundownInstancedPageList::PlaySelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840725)

Комментарий исходника

```
Plays the currently selected page.
```

<a id="sym-840786"></a>

## SAvaRundownInstancedPageList::CanPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 44 · prototype

```
bool SAvaRundownInstancedPageList::CanPlaySelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840726)

<a id="sym-840787"></a>

## SAvaRundownInstancedPageList::CanLoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 47 · prototype

```
bool SAvaRundownInstancedPageList::CanLoadAllPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840727)

Комментарий исходника

```
Returns true if there's at least 1 page in this page list that can be loaded
```

<a id="sym-840788"></a>

## SAvaRundownInstancedPageList::LoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 49 · prototype

```
void SAvaRundownInstancedPageList::LoadAllPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840728)

Комментарий исходника

```
Requests load all the pages in this page list that can play
```

<a id="sym-840789"></a>

## SAvaRundownInstancedPageList::CanLoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 52 · prototype

```
bool SAvaRundownInstancedPageList::CanLoadNextPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840729)

Комментарий исходника

```
Returns true if there's at least 1 page in from the next pages that can be loaded
```

<a id="sym-840790"></a>

## SAvaRundownInstancedPageList::LoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 54 · prototype

```
void SAvaRundownInstancedPageList::LoadNextPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840730)

Комментарий исходника

```
Requests load the next pages that can play
```

<a id="sym-840791"></a>

## SAvaRundownInstancedPageList::CanLoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 57 · prototype

```
bool SAvaRundownInstancedPageList::CanLoadSelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840731)

Комментарий исходника

```
Returns true if there's at least 1 page from the list of selected pages that can be loaded
```

<a id="sym-840792"></a>

## SAvaRundownInstancedPageList::LoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 59 · prototype

```
void SAvaRundownInstancedPageList::LoadSelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840732)

Комментарий исходника

```
Requests load the selected pages that can play
```

<a id="sym-840793"></a>

## SAvaRundownInstancedPageList::CanLoadPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 62 · prototype

```
bool SAvaRundownInstancedPageList::CanLoadPages(TConstArrayView<int32> InPageIds) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840733)

Комментарий исходника

```
Returns true if there's at least 1 page from the given ids that can be loaded
```

<a id="sym-840794"></a>

## SAvaRundownInstancedPageList::LoadPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 64 · prototype

```
void SAvaRundownInstancedPageList::LoadPages(TConstArrayView<int32> InPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840734)

Комментарий исходника

```
Requests load the given page ids that can play
```

<a id="sym-840795"></a>

## SAvaRundownInstancedPageList::CanUpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 66 · prototype

```
bool SAvaRundownInstancedPageList::CanUpdateValuesOnSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840735)

<a id="sym-840796"></a>

## SAvaRundownInstancedPageList::UpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 67 · prototype

```
void SAvaRundownInstancedPageList::UpdateValuesOnSelectedPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840736)

<a id="sym-840797"></a>

## SAvaRundownInstancedPageList::ContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 69 · prototype

```
void SAvaRundownInstancedPageList::ContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840737)

<a id="sym-840798"></a>

## SAvaRundownInstancedPageList::CanContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 70 · prototype

```
bool SAvaRundownInstancedPageList::CanContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840738)

<a id="sym-840799"></a>

## SAvaRundownInstancedPageList::StopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 72 · prototype

```
void SAvaRundownInstancedPageList::StopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840739)

<a id="sym-840800"></a>

## SAvaRundownInstancedPageList::CanStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 73 · prototype

```
bool SAvaRundownInstancedPageList::CanStopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840740)

<a id="sym-840801"></a>

## SAvaRundownInstancedPageList::PlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 75 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::PlayNextPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840741)

<a id="sym-840802"></a>

## SAvaRundownInstancedPageList::CanPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 76 · prototype

```
bool SAvaRundownInstancedPageList::CanPlayNextPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840742)

<a id="sym-840803"></a>

## SAvaRundownInstancedPageList::GetPageIdsToTakeNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 78 · function

```
TArray<int32> SAvaRundownInstancedPageList::GetPageIdsToTakeNext() const
```

AST · строки 78–86

```
80 Объявляет — const int32 NextPageId = GetPageIdToTakeNext();
81 Если (IsPageIdValid(NextPageId))
83   Возвращает { NextPageId }
85 Возвращает {}
```

<a id="sym-840804"></a>

## SAvaRundownInstancedPageList::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 89 · prototype

```
void SAvaRundownInstancedPageList::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

[Разбор связанной реализации](symbols-0841.md#sym-840743)

<a id="sym-840805"></a>

## SAvaRundownInstancedPageList::OnActiveListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 90 · prototype

```
void SAvaRundownInstancedPageList::OnActiveListChanged()
```

[Разбор связанной реализации](symbols-0841.md#sym-840744)

<a id="sym-840806"></a>

## SAvaRundownInstancedPageList::FilterPlayingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 92 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::FilterPlayingPages(FFilterPageFunctionRef InFilterPageFunction) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840753)

<a id="sym-840807"></a>

## SAvaRundownInstancedPageList::FilterSelectedOrPlayingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 93 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::FilterSelectedOrPlayingPages(FFilterPageFunctionRef InFilterPageFunction,const bool bInAllowFallback) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840754)

<a id="sym-840808"></a>

## SAvaRundownInstancedPageList::FilterPageSetForProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 94 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::FilterPageSetForProgram(FFilterPageFunctionRef InFilterPageFunction,const EAvaRundownPageSet InPageSet) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840755)

<a id="sym-840809"></a>

## SAvaRundownInstancedPageList::GetAllPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 97 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::GetAllPageIds() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840756)

Комментарий исходника

```
Retrieves all the page ids available in this page list
```

<a id="sym-840810"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 98 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToTakeIn() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840757)

<a id="sym-840811"></a>

## SAvaRundownInstancedPageList::GetPagesToTakeOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 99 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToTakeOut(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840759)

<a id="sym-840812"></a>

## SAvaRundownInstancedPageList::GetPagesToContinue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 100 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToContinue() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840761)

<a id="sym-840813"></a>

## SAvaRundownInstancedPageList::GetPagesToUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 101 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::GetPagesToUpdate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840763)

<a id="sym-840814"></a>

## SAvaRundownInstancedPageList::GetNextPageIdToLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 102 · prototype

```
int32 SAvaRundownInstancedPageList::GetNextPageIdToLoad() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840765)

<a id="sym-840815"></a>

## SAvaRundownInstancedPageList::GetPageIdToTakeNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 103 · prototype

```
int32 SAvaRundownInstancedPageList::GetPageIdToTakeNext() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840766)

<a id="sym-840816"></a>

## SAvaRundownInstancedPageList::RequestCloseTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 106 · prototype

```
void SAvaRundownInstancedPageList::RequestCloseTab()
```

[Разбор связанной реализации](symbols-0841.md#sym-840745)

<a id="sym-840817"></a>

## SAvaRundownInstancedPageList::MakeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 108 · prototype

```
FReply SAvaRundownInstancedPageList::MakeActive()
```

[Разбор связанной реализации](symbols-0841.md#sym-840746)

<a id="sym-840818"></a>

## SAvaRundownInstancedPageList::CanMakeActive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 109 · prototype

```
bool SAvaRundownInstancedPageList::CanMakeActive() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840747)

<a id="sym-840819"></a>

## SAvaRundownInstancedPageList::GetMakeActiveButtonColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 110 · prototype

```
FSlateColor SAvaRundownInstancedPageList::GetMakeActiveButtonColor() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840748)

<a id="sym-840820"></a>

## SAvaRundownInstancedPageList::GetPageViewName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 112 · prototype

```
FText SAvaRundownInstancedPageList::GetPageViewName() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840749)

<a id="sym-840821"></a>

## SAvaRundownInstancedPageList::OnPageViewNameCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 113 · prototype

```
void SAvaRundownInstancedPageList::OnPageViewNameCommitted(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840750)

<a id="sym-840822"></a>

## SAvaRundownInstancedPageList::OnDeletePageView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 114 · prototype

```
FReply SAvaRundownInstancedPageList::OnDeletePageView()
```

[Разбор связанной реализации](symbols-0841.md#sym-840751)

<a id="sym-840823"></a>

## SAvaRundownInstancedPageList::PlayNextPageNoReturn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 116 · function

```
void SAvaRundownInstancedPageList::PlayNextPageNoReturn() const
```

Передаёт управление PlayNextPage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает PlayNextPage()
```

<a id="sym-840824"></a>

## SAvaRundownInstancedPageList::AddPastedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 118 · prototype

```
TArray<int32> SAvaRundownInstancedPageList::AddPastedPages(const TArray<FAvaRundownPage> & InPages)
```

[Разбор связанной реализации](symbols-0841.md#sym-840752)

<a id="sym-840825"></a>

## SAvaRundownInstancedPageList::ResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 120 · prototype

```
void SAvaRundownInstancedPageList::ResetPagesToDefaults(bool bInResetToTemplate)
```

[Разбор связанной реализации](symbols-0841.md#sym-840767)

<a id="sym-840826"></a>

## SAvaRundownInstancedPageList::CanResetPagesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownInstancedPageList.h, строка 121 · prototype

```
bool SAvaRundownInstancedPageList::CanResetPagesToDefaults(bool bInResetToTemplate) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840768)

<a id="sym-840827"></a>

## UE::AvaRundown::Private::ExtractAssetSearchFilterTerms

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 42 · function

```
void UE::AvaRundown::Private::ExtractAssetSearchFilterTerms(const FText & SearchText,FString * OutFilterKey,FString * OutFilterValue,int32 * OutSuggestionInsertionIndex)
```

AST · строки 42–124

```
44 Объявляет — const FString SearchString = SearchText.ToString();
46 Если (OutFilterKey)
48   Вызывает OutFilterKey->Reset()
50 Если (OutFilterValue)
52   Вызывает OutFilterValue->Reset()
54 Если (OutSuggestionInsertionIndex)
56   Записывает в *OutSuggestionInsertionIndex значение SearchString.Len()
60 Объявляет — FTextFilterExpressionEvaluator LocalFilter(ETextFilterExpressionEvaluatorMode::Complex);
61 Вызывает LocalFilter.SetFilterText(SearchText)
66 Объявляет — const TArray<FExpressionToken>& FilterTokens = LocalFilter.GetFilterExpressionTokens();
67 Если (FilterTokens.Num() > 0)
69   Объявляет — const FExpressionToken& LastToken = FilterTokens.Last();
71   Если (LastToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
73     Если (OutFilterValue)
75       Записывает в *OutFilterValue значение LastToken.Context.GetString()
77     Если (OutSuggestionInsertionIndex)
79       Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, LastToken.Context.GetCharacterIndex())
81     Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
83       Объявляет — const FExpressionToken& ComparisonToken = FilterTokens[FilterTokens.Num() - 2];
84       Если (ComparisonToken.Node.Cast<TextFilterExpressionParser::FEqual>())
86         Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 3))
88           Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 3];
89           Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
91             Если (OutFilterKey)
93               Записывает в *OutFilterKey значение KeyToken.Context.GetString()
95             Если (OutSuggestionInsertionIndex)
97               Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
105   Иначе
105     Если (LastToken.Node.Cast<TextFilterExpressionParser::FEqual>())
107       Если (FilterTokens.IsValidIndex(FilterTokens.Num() - 2))
109         Объявляет — const FExpressionToken& KeyToken = FilterTokens[FilterTokens.Num() - 2];
110         Если (KeyToken.Node.Cast<TextFilterExpressionParser::FTextToken>())
112           Если (OutFilterKey)
114             Записывает в *OutFilterKey значение KeyToken.Context.GetString()
116           Если (OutSuggestionInsertionIndex)
118             Записывает в *OutSuggestionInsertionIndex значение FMath::Min(*OutSuggestionInsertionIndex, KeyToken.Context.GetCharacterIndex())
```

<a id="sym-840828"></a>

## UE::AvaRundown::Private::GetPageCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 126 · function

```
const FAvaRundownPageCollection & UE::AvaRundown::Private::GetPageCollection(const UAvaRundown * InRundown,EAvaRundownPageListType InPageListType)
```

Границы Ctags · строки 126–130

```
128 Вызывает check(InRundown)
129 Возвращает InPageListType == EAvaRundownPageListType::Template ? InRundown->GetTemplatePages() : InRundown->GetInstancedPages()
```

<a id="sym-840829"></a>

## UE::AvaRundown::Private::GetPageSearchListType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 132 · function

```
EAvaRundownSearchListType UE::AvaRundown::Private::GetPageSearchListType(EAvaRundownPageListType InPageListType)
```

AST · строки 132–146

```
134 Выбор ветви — switch(InPageListType)
136   Ветка EAvaRundownPageListType::Instance
137   Ветка EAvaRundownPageListType::View
138     Возвращает EAvaRundownSearchListType::Instanced
140   Ветка EAvaRundownPageListType::Template
141     Возвращает EAvaRundownSearchListType::Template
143   Ветка default
144     Возвращает EAvaRundownSearchListType::None
```

<a id="sym-840830"></a>

## SAvaRundownPageList::PrivateRegisterAttributes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 149 · function

```
void SAvaRundownPageList::PrivateRegisterAttributes(struct FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 149–152

```
150 Пустое тело функции.
```

<a id="sym-840831"></a>

## SAvaRundownPageList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 154 · function

```
void SAvaRundownPageList::Construct(const FArguments & InArgs,TSharedPtr<FAvaRundownEditor> InRundownEditor,const FAvaRundownPageListReference & InPageListReference)
```

AST · строки 154–225

```
156 Записывает в RundownEditorWeak значение InRundownEditor
157 Вызывает check(InRundownEditor.IsValid())
159 Записывает в OnActiveTabChangedDelegateHandle значение FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SAvaRundownPageList::OnActiveTabChanged))
161 Записывает в PageContextMenu значение MakeShared<FAvaRundownPageContextMenu>()
163 Записывает в PageListReference значение InPageListReference
164 Записывает в CommandList значение MakeShared<FUICommandList>()
165 Вызывает BindCommands()
167 Записывает в PageTextFilter значение MakeShared<FAvaRundownPageTextFilter>()
168 Вызывает PageTextFilter->OnChanged().AddSP(this, &SAvaRundownPageList::OnPageTextFilterChanged)
169 Вызывает RefreshPagesVisibility()
171 Объявляет — const UAvaRundown* const Rundown = InRundownEditor->GetRundown();
172 Вызывает check(Rundown)
174 Вызывает InRundownEditor->GetOnPageEvent().AddSP(this, &SAvaRundownPageList::OnPageEvent)
176 Вызывает CreateColumns()
178 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(SearchBar, SHorizontalBox) // Search Box + SHorizontalBox::Slot() .Padding(4.f, 2.f) [ SAssignNew(AssetSearchBoxPtr, SAssetSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearchHint", "Type here to search...")) .ShowSearchHistory(true) .OnTextChanged(this, &SAvaRundownPageList::OnSearchTextChanged) .OnTextCommitted(this, &SAvaRundownPageList::OnSearchTextCommitted) .OnAssetSearchBoxSuggestionFilter(this, &SAvaRundownPageList::OnSearchBoxSuggestionFilter) .OnAssetSearchBoxSuggestionChosen(this, &SAvaRundownPageList::OnAssetSearchBoxSuggestionChosen) .DelayChangeNotificationsWhileTyping(true) .Visibility(EVisibility::Visible) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("SAvaRundownPageListSearchBox"))) ] ] // Pages Collection + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(0.f) [ SAssignNew(PageListView, SListView<FAvaRundownPageViewPtr>) .HeaderRow(HeaderRow) .ListItemsSource(&PageViews) .HandleSpacebarSelection(true) .SelectionMode(ESelectionMode::Multi) .ClearSelectionOnClick(true) .OnGenerateRow(this, &SAvaRundownPageList::GeneratePageTableRow) .OnSelectionChanged(this, &SAvaRundownPageList::OnPageSelected) .OnContextMenuOpening(this, &SAvaRundownPageList::OnContextMenuOpening) ] ] ]
224 Вызывает Refresh()
```

<a id="sym-840832"></a>

## SAvaRundownPageList::~SAvaRundownPageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 227 · function

```
SAvaRundownPageList::~SAvaRundownPageList()
```

AST · строки 227–236

```
229 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Unsubscribe(OnActiveTabChangedDelegateHandle)
230 Вызывает OnActiveTabChangedDelegateHandle.Reset()
232 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
234   Вызывает RundownEditor->GetOnPageEvent().RemoveAll(this)
```

<a id="sym-840833"></a>

## SAvaRundownPageList::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 238 · function

```
void SAvaRundownPageList::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

AST · строки 238–258

```
240 Объявляет — using namespace UE::AvaRundown;
242 Выбор ветви — switch (InPageEvent)
244   Ветка EPageEvent::SelectionRequest
245     Вызывает OnPageSelectionRequested(InSelectedPageIds)
246     Выходит из ближайшего цикла или switch — break;
248   Ветка EPageEvent::RenameRequest
249     Вызывает OnPageItemActionRequested(InSelectedPageIds, &IAvaRundownPageView::GetOnRename)
250     Выходит из ближайшего цикла или switch — break;
252   Ветка EPageEvent::RenumberRequest
253     Вызывает OnPageItemActionRequested(InSelectedPageIds, &IAvaRundownPageView::GetOnRenumber)
254     Выходит из ближайшего цикла или switch — break;
255   Ветка default
256     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-840834"></a>

## SAvaRundownPageList::OnPageItemActionRequested

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 260 · function

```
void SAvaRundownPageList::OnPageItemActionRequested(const TArray<int32> & InPageIds,IAvaRundownPageView::FOnPageAction & (IAvaRundownPageView::* InFunc)())
```

AST · строки 260–270

```
262 Объявляет — const TSet<int32> PageIdSet(InPageIds);
263 Перебор — for (const FAvaRundownPageViewPtr& PageView : PageViews)
265   Если (PageIdSet.Contains(PageView->GetPageId()))
267     Вызывает (*PageView.*InFunc)().Broadcast(EAvaRundownPageActionState::Requested)
```

<a id="sym-840835"></a>

## SAvaRundownPageList::OnPageSelectionRequested

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 272 · function

```
void SAvaRundownPageList::OnPageSelectionRequested(const TArray<int32> & InPageIds)
```

AST · строки 272–282

```
274 Объявляет — TArray<FAvaRundownPageViewPtr> DesiredSelectedItems;
275 Вызывает DesiredSelectedItems.Empty(InPageIds.Num())
276 Перебор — for (int32 PageId : InPageIds)
278   Вызывает DesiredSelectedItems.Add(GetPageViewPtr(PageId))
280 Вызывает PageListView->ClearSelection()
281 Вызывает PageListView->SetItemSelection(DesiredSelectedItems, true)
```

<a id="sym-840836"></a>

## SAvaRundownPageList::GeneratePageTableRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 284 · function

```
TSharedRef<ITableRow> SAvaRundownPageList::GeneratePageTableRow(FAvaRundownPageViewPtr InPageView,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 284–288

```
286 Вызывает check(InPageView.IsValid())
287 Возвращает SNew(SAvaRundownPageViewRow, InPageView, SharedThis(this))
```

<a id="sym-840837"></a>

## SAvaRundownPageList::OnPageSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 290 · function

```
void SAvaRundownPageList::OnPageSelected(FAvaRundownPageViewPtr InPageView,ESelectInfo::Type InSelectInfo)
```

AST · строки 290–314

```
292 Если (PageListView.IsValid())
294   Объявляет — TArray<FAvaRundownPageViewPtr> SelectedItems;
295   Вызывает PageListView->GetSelectedItems(SelectedItems)
296   Вызывает SelectedPageIds.Empty(SelectedItems.Num())
298   Перебор — for (const FAvaRundownPageViewPtr& PageView : SelectedItems)
300     Если (PageView.IsValid())
302       Объявляет — const int32 SelectedPage = PageView->GetPageId();
303       Вызывает SelectedPageIds.Add(SelectedPage)
307   Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = GetRundownEditor();
309   Если (RundownEditor.IsValid())
311     Вызывает RundownEditor->GetOnPageEvent().Broadcast(SelectedPageIds, UE::AvaRundown::EPageEvent::SelectionChanged)
```

<a id="sym-840838"></a>

## SAvaRundownPageList::FindColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 316 · function

```
TSharedPtr<IAvaRundownPageViewColumn> SAvaRundownPageList::FindColumn(FName InColumnName) const
```

AST · строки 316–323

```
318 Если (const TSharedPtr<IAvaRundownPageViewColumn>* const FoundColumn = Columns.Find(InColumnName))
320   Возвращает *FoundColumn
322 Возвращает nullptr
```

<a id="sym-840839"></a>

## SAvaRundownPageList::GetPageViewPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 325 · function

```
FAvaRundownPageViewPtr SAvaRundownPageList::GetPageViewPtr(int32 InPageId) const
```

AST · строки 325–335

```
327 Перебор — for (const FAvaRundownPageViewPtr& PageView : PageViews)
329   Если (PageView->GetPageId() == InPageId)
331     Возвращает PageView
334 Возвращает nullptr
```

<a id="sym-840840"></a>

## SAvaRundownPageList::SelectPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 337 · function

```
void SAvaRundownPageList::SelectPage(int32 InPageId,bool bInScrollIntoView)
```

AST · строки 337–356

```
339 Если (PageListView.IsValid())
341   Перебор — for (const FAvaRundownPageViewPtr& PageView : PageViews)
343     Если (PageView->GetPageId() == InPageId)
345       Вызывает PageListView->SetItemSelection(PageView, true, ESelectInfo::Direct)
347       Если (bInScrollIntoView)
349         Вызывает PageListView->RequestScrollIntoView(PageView)
352       Завершает вызов без значения
```

<a id="sym-840841"></a>

## SAvaRundownPageList::SelectPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 358 · function

```
void SAvaRundownPageList::SelectPages(const TArray<int32> & InPageIds,bool bInScrollIntoView)
```

AST · строки 358–367

```
360 Если (PageListView.IsValid())
362   Перебор — for (int32 PageId : InPageIds)
364     Вызывает SelectPage(PageId, bInScrollIntoView)
```

<a id="sym-840842"></a>

## SAvaRundownPageList::DeselectPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 369 · function

```
void SAvaRundownPageList::DeselectPage(int32 InPageId)
```

AST · строки 369–382

```
371 Если (PageListView.IsValid())
373   Перебор — for (const FAvaRundownPageViewPtr& PageView : PageViews)
375     Если (PageView->GetPageId() == InPageId)
377       Вызывает PageListView->SetItemSelection(PageView, false, ESelectInfo::Direct)
378       Завершает вызов без значения
```

<a id="sym-840843"></a>

## SAvaRundownPageList::DeselectPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 384 · function

```
void SAvaRundownPageList::DeselectPages()
```

AST · строки 384–390

```
386 Если (PageListView.IsValid())
388   Вызывает PageListView->ClearSelection()
```

<a id="sym-840844"></a>

## SAvaRundownPageList::GetPlayingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 392 · function

```
TArray<int32> SAvaRundownPageList::GetPlayingPageIds() const
```

AST · строки 392–399

```
394 Если (const UAvaRundown* Rundown = GetRundown())
396   Возвращает Rundown->GetPlayingPageIds()
398 Возвращает TArray<int32>()
```

<a id="sym-840845"></a>

## SAvaRundownPageList::GetRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 401 · function

```
TSharedPtr<FAvaRundownEditor> SAvaRundownPageList::GetRundownEditor() const
```

Возвращает результат RundownEditorWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает RundownEditorWeak.Pin()
```

<a id="sym-840846"></a>

## SAvaRundownPageList::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 406 · function

```
UAvaRundown * SAvaRundownPageList::GetRundown() const
```

AST · строки 406–410

```
408 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = GetRundownEditor();
409 Возвращает RundownEditor.IsValid() ? RundownEditor->GetRundown() : nullptr
```

<a id="sym-840847"></a>

## SAvaRundownPageList::GetValidRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 412 · function

```
UAvaRundown * SAvaRundownPageList::GetValidRundown() const
```

AST · строки 412–416

```
414 Объявляет — UAvaRundown* Rundown = GetRundown();
415 Возвращает IsValid(Rundown) ? Rundown : nullptr
```

<a id="sym-840848"></a>

## SAvaRundownPageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 418 · function

```
void SAvaRundownPageList::BindCommands()
```

AST · строки 418–448

```
422 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
424 Вызывает CommandList->MapAction(GenericCommands.Rename, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RenameSelectedPage), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRenameSelectedPage))
428 Вызывает CommandList->MapAction(GenericCommands.Delete, FExecuteAction::CreateSP(this, &SAvaRundownPageList::RemoveSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanRemoveSelectedPages))
432 Вызывает CommandList->MapAction(GenericCommands.Cut, FExecuteAction::CreateSP(this, &SAvaRundownPageList::CutSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanCutSelectedPages))
436 Вызывает CommandList->MapAction(GenericCommands.Copy, FExecuteAction::CreateSP(this, &SAvaRundownPageList::CopySelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanCopySelectedPages))
440 Вызывает CommandList->MapAction(GenericCommands.Paste, FExecuteAction::CreateSP(this, &SAvaRundownPageList::Paste), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanPaste))
444 Вызывает CommandList->MapAction(GenericCommands.Duplicate, FExecuteAction::CreateSP(this, &SAvaRundownPageList::DuplicateSelectedPages), FCanExecuteAction::CreateSP(this, &SAvaRundownPageList::CanDuplicateSelectedPages))
```

<a id="sym-840849"></a>

## SAvaRundownPageList::GetFirstSelectedPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 450 · function

```
int32 SAvaRundownPageList::GetFirstSelectedPageId() const
```

AST · строки 450–453

```
452 Возвращает SelectedPageIds.Num() > 0 ? SelectedPageIds[0] : FAvaRundownPage::InvalidPageId
```

<a id="sym-840850"></a>

## SAvaRundownPageList::GetPageListContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 455 · function

```
TSharedRef<SWidget> SAvaRundownPageList::GetPageListContextMenu()
```

Возвращает результат PageContextMenu->GeneratePageContextMenuWidget с аргументами RundownEditorWeak, PageListReference, CommandList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает PageContextMenu->GeneratePageContextMenuWidget(RundownEditorWeak, PageListReference, CommandList)
```

<a id="sym-840851"></a>

## SAvaRundownPageList::CanAddPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 460 · function

```
bool SAvaRundownPageList::CanAddPage() const
```

AST · строки 460–467

```
462 Если (const UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
464   Возвращает Rundown->CanAddPage()
466 Возвращает false
```

<a id="sym-840852"></a>

## SAvaRundownPageList::CanAddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 469 · function

```
bool SAvaRundownPageList::CanAddTemplate() const
```

Возвращает результат CanAddPage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает CanAddPage()
```

<a id="sym-840853"></a>

## SAvaRundownPageList::CanCreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 474 · function

```
bool SAvaRundownPageList::CanCreateInstance() const
```

Возвращает результат CanAddPage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает CanAddPage()
```

<a id="sym-840854"></a>

## SAvaRundownPageList::CanCopySelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 479 · function

```
bool SAvaRundownPageList::CanCopySelectedPages() const
```

AST · строки 479–482

```
481 Возвращает !SelectedPageIds.IsEmpty() && IsValid(GetRundown())
```

<a id="sym-840855"></a>

## SAvaRundownPageList::CopySelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 484 · function

```
void SAvaRundownPageList::CopySelectedPages()
```

AST · строки 484–504

```
486 Если (!CanCopySelectedPages())
488   Завершает вызов без значения
491 Объявляет — UAvaRundown* Rundown = GetRundown();
492 Если (!IsValid(Rundown))
494   Вызывает UE_LOGF(LogAvaRundown, Error, "Can't copy from invalid rundown.")
495   Завершает вызов без значения
498 Объявляет — FString SerializedString = UE::AvaRundownEditor::Utils::SerializePagesToJson(Rundown, SelectedPageIds);
501 Записывает в SerializedString значение *FString::Printf(TEXT("%s%s"), *UE::AvaRundown::Private::PageClipboardPrefix, *SerializedString)
503 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SerializedString)
```

<a id="sym-840856"></a>

## SAvaRundownPageList::CanCutSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 506 · function

```
bool SAvaRundownPageList::CanCutSelectedPages() const
```

AST · строки 506–509

```
508 Возвращает CanCopySelectedPages() && CanRemoveSelectedPages()
```

<a id="sym-840857"></a>

## SAvaRundownPageList::CutSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 511 · function

```
void SAvaRundownPageList::CutSelectedPages()
```

AST · строки 511–518

```
513 Если (CanCutSelectedPages())
515   Вызывает CopySelectedPages()
516   Вызывает RemoveSelectedPages()
```

<a id="sym-840858"></a>

## SAvaRundownPageList::CanPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 520 · function

```
bool SAvaRundownPageList::CanPaste() const
```

AST · строки 520–530

```
522 Если (!CanAddPage())
524   Возвращает false
527 Объявляет — FString PastedText;
528 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
529 Возвращает PastedText.StartsWith(UE::AvaRundown::Private::PageClipboardPrefix)
```

<a id="sym-840859"></a>

## SAvaRundownPageList::Paste

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 532 · function

```
void SAvaRundownPageList::Paste()
```

AST · строки 532–568

```
534 Если (!CanPaste())
536   Завершает вызов без значения
539 Объявляет — UAvaRundown* Rundown = GetRundown();
540 Если (!IsValid(Rundown))
542   Завершает вызов без значения
545 Объявляет — FString PastedText;
546 Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
547 Вызывает PastedText.RightChopInline(UE::AvaRundown::Private::PageClipboardPrefix.Len())
549 Объявляет — const TArray<FAvaRundownPage> Pages = UE::AvaRundownEditor::Utils::DeserializePagesFromJson(PastedText);
551 Если (Pages.Num() > 0)
553   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddPages", "Add Pages"));
554   Вызывает Rundown->Modify()
556   Объявляет — const TArray<int32> PageIds = AddPastedPages(Pages);
558   Если (PageIds.IsEmpty())
560     Вызывает Transaction.Cancel()
562   Иначе
564     Вызывает DeselectPages()
565     Вызывает SelectPages(PageIds)
```

<a id="sym-840860"></a>

## SAvaRundownPageList::CanDuplicateSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 570 · function

```
bool SAvaRundownPageList::CanDuplicateSelectedPages() const
```

AST · строки 570–573

```
572 Возвращает CanCopySelectedPages() && CanAddPage()
```

<a id="sym-840861"></a>

## SAvaRundownPageList::DuplicateSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 575 · function

```
void SAvaRundownPageList::DuplicateSelectedPages()
```

AST · строки 575–582

```
577 Если (CanDuplicateSelectedPages())
579   Вызывает CopySelectedPages()
580   Вызывает Paste()
```

<a id="sym-840862"></a>

## SAvaRundownPageList::CanRemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 584 · function

```
bool SAvaRundownPageList::CanRemoveSelectedPages() const
```

AST · строки 584–594

```
586 Если (!SelectedPageIds.IsEmpty())
588   Если (const UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
590     Возвращает Rundown->CanRemovePages(SelectedPageIds)
593 Возвращает false
```

<a id="sym-840863"></a>

## SAvaRundownPageList::RemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 596 · function

```
void SAvaRundownPageList::RemoveSelectedPages()
```

AST · строки 596–622

```
598 Если (CanRemoveSelectedPages())
600   Если (UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
602     Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSelectedPages", "Remove Selected Pages"));
603     Вызывает Rundown->Modify()
605     Объявляет — int32 RemovedCount = 0;
607     Если (PageListReference.Type != EAvaRundownPageListType::View)
609       Записывает в RemovedCount значение Rundown->RemovePages(SelectedPageIds)
611     Иначе
611       Если (Rundown->IsValidSubList(PageListReference))
613         Записывает в RemovedCount значение Rundown->RemovePagesFromSubList(PageListReference, SelectedPageIds)
616     Если (RemovedCount == 0)
618       Вызывает Transaction.Cancel()
```

<a id="sym-840864"></a>

## SAvaRundownPageList::CanRenameSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 624 · function

```
bool SAvaRundownPageList::CanRenameSelectedPage() const
```

AST · строки 624–634

```
626 Если (SelectedPageIds.Num() == 1)
628   Если (const UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
630     Возвращает Rundown->GetPage(SelectedPageIds[0]).IsValidPage()
633 Возвращает false
```

<a id="sym-840865"></a>

## SAvaRundownPageList::RenameSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 636 · function

```
void SAvaRundownPageList::RenameSelectedPage()
```

AST · строки 636–642

```
638 Если (CanRenameSelectedPage())
640   Вызывает OnPageEvent(SelectedPageIds, UE::AvaRundown::EPageEvent::RenameRequest)
```

<a id="sym-840866"></a>

## SAvaRundownPageList::CanRenumberSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 644 · function

```
bool SAvaRundownPageList::CanRenumberSelectedPages() const
```

AST · строки 644–667

```
646 Объявляет — const int32 SelectedPageCount = SelectedPageIds.Num();
647 Если (SelectedPageCount == 0)
649   Возвращает false
652 Объявляет — const UAvaRundown* const Rundown = GetRundown();
653 Если (!IsValid(Rundown))
655   Возвращает false
658 Перебор — for (const int32 PageId : SelectedPageIds)
660   Если (Rundown->CanRenumberPageId(PageId))
662     Возвращает true
666 Возвращает false
```

<a id="sym-840867"></a>

## SAvaRundownPageList::RenumberSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 669 · function

```
void SAvaRundownPageList::RenumberSelectedPages()
```

AST · строки 669–695

```
671 Объявляет — const int32 SelectedCount = SelectedPageIds.Num();
672 Если (SelectedCount == 0)
674   Завершает вызов без значения
677 Если (SelectedCount == 1)
680   Вызывает OnPageEvent(SelectedPageIds, UE::AvaRundown::EPageEvent::RenumberRequest)
682 Иначе
685   Объявляет — const TSharedPtr<SAvaRundownRenumberPages> RenumberPagesDialog = SNew(SAvaRundownRenumberPages) .OnAccept_Lambda([this](const int32 InBaseNumber, const int32 InIncrement) { if (UAvaRundown* const Rundown = GetRundown()) { Rundown->RenumberPageIds(SelectedPageIds, FAvaRundownPageIdGeneratorParams(InBaseNumber, InIncrement)); } });
693   Вызывает FSlateApplication::Get().AddModalWindow(RenumberPagesDialog.ToSharedRef(), SharedThis(this))
```

<a id="sym-840868"></a>

## SAvaRundownPageList::RenumberSelectedPages::__anon623e920d0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 687 · function

```
SAvaRundownPageList::RenumberSelectedPages::__anon623e920d0102(const int32 InBaseNumber, const int32 InIncrement)
```

Лямбда AST · строки 687–692

```
686 Захват лямбды — [this]
688 Если (UAvaRundown* const Rundown = GetRundown())
690   Вызывает Rundown->RenumberPageIds(SelectedPageIds, FAvaRundownPageIdGeneratorParams(InBaseNumber, InIncrement))
```

<a id="sym-840869"></a>

## SAvaRundownPageList::CanReimportSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 697 · function

```
bool SAvaRundownPageList::CanReimportSelectedPage() const
```

AST · строки 697–700

```
699 Возвращает SelectedPageIds.Num() > 0 && GetRundownEditor().IsValid()
```

<a id="sym-840870"></a>

## SAvaRundownPageList::ReimportSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 702 · function

```
void SAvaRundownPageList::ReimportSelectedPage() const
```

AST · строки 702–724

```
704 Если (CanReimportSelectedPage())
706   Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = GetRundownEditor())
708     Если (UAvaRundown* Rundown = RundownEditor->GetRundown(); IsValid(Rundown))
711       Вызывает Rundown->InvalidateManagedInstanceCacheForPages(SelectedPageIds)
712       Вызывает Rundown->UpdateAssetForPages(SelectedPageIds, true)
714       Объявляет — using namespace UE::AvaRundownEditor::Utils;
715       Если (UpdateDefaultRemoteControlValues(Rundown, SelectedPageIds) != EAvaPlayableRemoteControlChanges::None)
717         Вызывает RundownEditor->MarkAsModified()
721     Вызывает RundownEditor->GetOnPageEvent().Broadcast(SelectedPageIds, UE::AvaRundown::EPageEvent::ReimportRequest)
```

<a id="sym-840871"></a>

## SAvaRundownPageList::CanEditSelectedPageSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 726 · function

```
bool SAvaRundownPageList::CanEditSelectedPageSource() const
```

AST · строки 726–737

```
728 Если (SelectedPageIds.Num() == 1)
730   Если (UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
732     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(SelectedPageIds[0]);
733     Возвращает Page.IsValidPage()
736 Возвращает false
```

<a id="sym-840872"></a>

## SAvaRundownPageList::EditSelectedPageSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 739 · function

```
void SAvaRundownPageList::EditSelectedPageSource()
```

AST · строки 739–752

```
741 Если (SelectedPageIds.Num() == 1)
743   Если (UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
745     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(SelectedPageIds[0]);
746     Если (Page.IsValidPage())
748       Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(Page.GetAssetPath(Rundown))
```

<a id="sym-840873"></a>

## SAvaRundownPageList::CanExportSelectedPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 754 · function

```
bool SAvaRundownPageList::CanExportSelectedPagesToRundown()
```

AST · строки 754–757

```
756 Возвращает SelectedPageIds.Num() > 0
```

<a id="sym-840874"></a>

## SAvaRundownPageList::ExportSelectedPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 759 · function

```
void SAvaRundownPageList::ExportSelectedPagesToRundown()
```

AST · строки 759–783

```
761 Объявляет — const UAvaRundown* SourceRundown = GetRundown();
762 Если (!SourceRundown || SelectedPageIds.IsEmpty())
764   Завершает вызов без значения
767 Объявляет — using namespace UE::AvaRundownEditor::Utils;
768 Если (const TStrongObjectPtr<UAvaRundown> NewRundown = ExportPagesToRundown(SourceRundown, SelectedPageIds))
770   Объявляет — const UPackage* const RundownPackage = SourceRundown->GetPackage();
771   Объявляет — const FString DefaultPackagePath = FPackageName::GetLongPackagePath(RundownPackage->GetName());
772   Объявляет — const FString DefaultAssetName = SourceRundown->GetName() + TEXT("_Exported");
773   Объявляет — const FString SaveObjectPath = GetSaveAssetAsPath(DefaultPackagePath, DefaultAssetName);
775   Если (!SaveObjectPath.IsEmpty())
777     Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
778     Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
779     Объявляет — const FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
780     Вызывает SaveDuplicateRundown(NewRundown.Get(), AssetName, PackagePath)
```

<a id="sym-840875"></a>

## SAvaRundownPageList::CanExportSelectedPagesToExternalFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 785 · function

```
bool SAvaRundownPageList::CanExportSelectedPagesToExternalFile(const TCHAR * InType)
```

AST · строки 785–788

```
787 Возвращает SelectedPageIds.Num() > 0
```

<a id="sym-840876"></a>

## SAvaRundownPageList::ExportSelectedPagesToExternalFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 790 · function

```
void SAvaRundownPageList::ExportSelectedPagesToExternalFile(const TCHAR * InType)
```

AST · строки 790–829

```
792 Объявляет — const UAvaRundown* SourceRundown = GetRundown();
793 Если (!SourceRundown || SelectedPageIds.IsEmpty())
795   Завершает вызов без значения
798 Объявляет — using namespace UE::AvaRundownEditor::Utils;
799 Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
800 Если (const TStrongObjectPtr<UAvaRundown> NewRundown = ExportPagesToRundown(SourceRundown, SelectedPageIds))
802   Если (FCString::Stricmp(InType, TEXT("json")) == 0)
804     Объявляет — const FString ExportFilename = GetExportFilepath(SourceRundown, TEXT("json file"), TEXT("json"));
805     Если (!ExportFilename.IsEmpty())
807       Объявляет — FText ErrorMessage;
808       Если (!SaveRundownToJson(NewRundown.Get(), *ExportFilename, ErrorMessage))
810         Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to export rundown \"%ls\" to file \"%ls\". Reason: %ls", *NewRundown->GetFullName(), *ExportFilename, *ErrorMessage.ToString())
816   Иначе
816     Если (FCString::Stricmp(InType, TEXT("xml")) == 0)
818       Объявляет — const FString ExportFilename = GetExportFilepath(SourceRundown, TEXT("xml file"), TEXT("xml"));
819       Если (!ExportFilename.IsEmpty())
821         Вызывает SaveRundownToXml(NewRundown.Get(), *ExportFilename, EXmlSerializationEncoding::Utf8)
824     Иначе
826       Вызывает UE_LOGF(LogAvaRundown, Error, "Export Pages to external file doesn't support type \"%ls\".", InType)
```

<a id="sym-840877"></a>

## SAvaRundownPageList::CanPreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 831 · function

```
bool SAvaRundownPageList::CanPreviewPlaySelectedPage() const
```

AST · строки 831–835

```
833 Объявляет — const TArray<int32> PageIds = GetPagesToPreviewIn();
834 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840878"></a>

## SAvaRundownPageList::PreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 837 · function

```
void SAvaRundownPageList::PreviewPlaySelectedPage(bool bInToMark) const
```

AST · строки 837–844

```
839 Если (UAvaRundown* Rundown = GetRundown())
841   Объявляет — const TArray<int32> PageIds = GetPagesToPreviewIn();
842   Вызывает Rundown->PlayPages(PageIds, bInToMark ? EAvaRundownPagePlayType::PreviewFromFrame : EAvaRundownPagePlayType::PreviewFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-840879"></a>

## SAvaRundownPageList::CanPreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 846 · function

```
bool SAvaRundownPageList::CanPreviewStopSelectedPage(bool bInForce) const
```

AST · строки 846–850

```
848 Объявляет — const TArray<int32> PageIds = GetPagesToPreviewOut(bInForce);
849 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840880"></a>

## SAvaRundownPageList::PreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 852 · function

```
void SAvaRundownPageList::PreviewStopSelectedPage(bool bInForce) const
```

AST · строки 852–860

```
854 Если (UAvaRundown* Rundown = GetRundown())
856   Объявляет — const EAvaRundownPageStopOptions StopOptions = bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
857   Объявляет — const TArray<int32> PageIds = GetPagesToPreviewOut(bInForce);
858   Вызывает Rundown->StopPages(PageIds, StopOptions, true)
```

<a id="sym-840881"></a>

## SAvaRundownPageList::CanPreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 862 · function

```
bool SAvaRundownPageList::CanPreviewContinueSelectedPage() const
```

AST · строки 862–866

```
864 Объявляет — const TArray<int32> PageIds = GetPagesToPreviewContinue();
865 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840882"></a>

## SAvaRundownPageList::PreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 868 · function

```
void SAvaRundownPageList::PreviewContinueSelectedPage() const
```

AST · строки 868–878

```
870 Если (UAvaRundown* Rundown = GetRundown())
872   Объявляет — const TArray<int32> PageIds = GetPagesToPreviewContinue();
873   Перебор — for (const int32 PageId : PageIds)
875     Вызывает Rundown->ContinuePage(PageId, true)
```

<a id="sym-840883"></a>

## SAvaRundownPageList::CanPreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 880 · function

```
bool SAvaRundownPageList::CanPreviewPlayNextPage() const
```

AST · строки 880–884

```
882 Объявляет — const int32 PageIdToPreviewNext = GetPageIdToPreviewNext();
883 Возвращает IsPageIdValid(PageIdToPreviewNext)
```

<a id="sym-840884"></a>

## SAvaRundownPageList::PreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 886 · function

```
void SAvaRundownPageList::PreviewPlayNextPage()
```

AST · строки 886–898

```
888 Если (UAvaRundown* Rundown = GetRundown())
890   Объявляет — const int32 PageIdToPreviewNext = GetPageIdToPreviewNext();
891   Если (IsPageIdValid(PageIdToPreviewNext))
893     Вызывает Rundown->PlayPage(PageIdToPreviewNext, EAvaRundownPagePlayType::PreviewFromStart, EAvaRundownPagePlaySource::Editor)
894     Вызывает DeselectPages()
895     Вызывает SelectPages({PageIdToPreviewNext})
```

<a id="sym-840885"></a>

## SAvaRundownPageList::CanTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 900 · function

```
bool SAvaRundownPageList::CanTakeToProgram() const
```

AST · строки 900–904

```
902 Объявляет — const TArray<int32> PageIds = GetPagesToTakeToProgram();
903 Возвращает !PageIds.IsEmpty()
```

<a id="sym-840886"></a>

## SAvaRundownPageList::TakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 906 · function

```
void SAvaRundownPageList::TakeToProgram() const
```

AST · строки 906–913

```
908 Если (UAvaRundown* Rundown = GetRundown(); IsValid(Rundown))
910   Объявляет — const TArray<int32> PageIds = GetPagesToTakeToProgram();
911   Вызывает Rundown->PlayPages(PageIds, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-840887"></a>

## UE::AvaPageList::Private::IsAvaAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 917 · function

```
bool UE::AvaPageList::Private::IsAvaAsset(const FAssetData & InAssetData,bool bInLogInfo)
```

AST · строки 917–962

```
919 Объявляет — static const FName& SceneAssetTagName = UE::Ava::AssetTags::MotionDesignScene;
920 Объявляет — static const FString& AssetTagValueEnabled = UE::Ava::AssetTags::Values::Enabled;
922 Объявляет — const UClass* AssetClass = InAssetData.GetClass(EResolveClass::Yes);
923 Если (!IsValid(AssetClass))
925   Возвращает false
928 Объявляет — const EMotionDesignAssetType AssetType = FAvaSoftAssetPath::GetAssetTypeFromClass(AssetClass, true);
929 Если (AssetType == EMotionDesignAssetType::Unknown)
931   Возвращает false
935 Если (AssetType == EMotionDesignAssetType::World)
937   Объявляет — const FAssetTagValueRef SceneTag = InAssetData.TagsAndValues.FindTag(SceneAssetTagName);
939   Если (!SceneTag.IsSet())
941     Если (bInLogInfo)
943       Вызывает UE_LOGF(LogAvaRundown, Display, "Level Asset \"%ls\" is not an Motion Design Scene (Asset Tag not found).", *InAssetData.GetSoftObjectPath().ToString())
947     Возвращает false
950   Если (!SceneTag.Equals(AssetTagValueEnabled))
952     Если (bInLogInfo)
954       Вызывает UE_LOGF(LogAvaRundown, Display, "Level Asset \"%ls\" is an Motion Design Scene but not enabled.", *InAssetData.GetSoftObjectPath().ToString())
958     Возвращает false
961 Возвращает true
```

<a id="sym-840888"></a>

## SAvaRundownPageList::IsAssetDropSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 965 · function

```
bool SAvaRundownPageList::IsAssetDropSupported(const FAssetData & InAsset,const FSoftObjectPath & InDestinationRundownPath)
```

AST · строки 965–981

```
967 Объявляет — using namespace UE::AvaPageList::Private;
968 Если (IsAvaAsset(InAsset, false))
970   Возвращает true
972 Если (InAsset.IsInstanceOf<UAvaRundown>(EResolveClass::Yes))
975   Если (InAsset.GetSoftObjectPath() != InDestinationRundownPath)
977     Возвращает true
980 Возвращает false
```

<a id="sym-840889"></a>

## SAvaRundownPageList::FilterAvaAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 983 · function

```
TArray<FSoftObjectPath> SAvaRundownPageList::FilterAvaAssetPaths(const TArray<FAssetData> & InAssets)
```

AST · строки 983–997

```
985 Объявляет — using namespace UE::AvaPageList::Private;
986 Объявляет — TArray<FSoftObjectPath> AvaAssets;
987 Вызывает AvaAssets.Reserve(InAssets.Num())
989 Перебор — for (const FAssetData& AssetData : InAssets)
991   Если (IsAvaAsset(AssetData, true))
993     Вызывает AvaAssets.Add(AssetData.GetSoftObjectPath())
996 Возвращает AvaAssets
```

<a id="sym-840890"></a>

## SAvaRundownPageList::FilterRundownPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 999 · function

```
TArray<FSoftObjectPath> SAvaRundownPageList::FilterRundownPaths(const TArray<FAssetData> & InAssets,const FSoftObjectPath & InDestinationRundownPath)
```

AST · строки 999–1018

```
1001 Объявляет — TArray<FSoftObjectPath> Rundowns;
1002 Вызывает Rundowns.Reserve(InAssets.Num())
1004 Перебор — for (const FAssetData& AssetData : InAssets)
1006   Если (AssetData.IsInstanceOf<UAvaRundown>(EResolveClass::Yes))
1008     Объявляет — FSoftObjectPath RundownPath = AssetData.GetSoftObjectPath();
1010     Если (RundownPath != InDestinationRundownPath)
1012       Вызывает Rundowns.Add(MoveTemp(RundownPath))
1017 Возвращает Rundowns
```

<a id="sym-840891"></a>

## SAvaRundownPageList::MakeInsertPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1020 · function

```
FAvaRundownPageInsertPosition SAvaRundownPageList::MakeInsertPosition(EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 1020–1026

```
1022 Объявляет — FAvaRundownPageInsertPosition InsertPosition;
1023 Записывает в InsertPosition.AdjacentId значение InItem.IsValid() ? InItem->GetPageId() : FAvaRundownPage::InvalidPageId
1024 Записывает в InsertPosition.bAddBelow значение InDropZone != EItemDropZone::AboveItem
1025 Возвращает InsertPosition
```

<a id="sym-840892"></a>

## SAvaRundownPageList::CanHandleDragObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1028 · function

```
bool SAvaRundownPageList::CanHandleDragObjects(const FDragDropEvent & InDragDropEvent) const
```

AST · строки 1028–1063

```
1030 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
1032   Объявляет — const FSoftObjectPath DestinationRundownPath(GetRundown());
1033   Перебор — for (const FAssetData& AssetData : AssetDragDropOp->GetAssets())
1035     Если (IsAssetDropSupported(AssetData, DestinationRundownPath))
1037       Возвращает true
1040   Возвращает false
1043 Если (const TSharedPtr<FAvaRundownPageViewRowDragDropOp> PageDragDropOp = InDragDropEvent.GetOperationAs<FAvaRundownPageViewRowDragDropOp>())
1045   Возвращает true
1048 Если (const TSharedPtr<FExternalDragOperation> ExternalDragDropOp = InDragDropEvent.GetOperationAs<FExternalDragOperation>())
1050   Если (ExternalDragDropOp->HasFiles())
1052     Перебор — for (const FString& File : ExternalDragDropOp->GetFiles())
1054       Если (UE::AvaRundownEditor::Utils::CanLoadRundownFromFile(*File))
1056         Возвращает true
1062 Возвращает false
```

<a id="sym-840893"></a>

## SAvaRundownPageList::HandleDropEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1065 · function

```
bool SAvaRundownPageList::HandleDropEvent(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

AST · строки 1065–1103

```
1067 Если (const TSharedPtr<FAssetDragDropOp> AssetDragDropOp = InDragDropEvent.GetOperationAs<FAssetDragDropOp>())
1069   Объявляет — const TArray<FSoftObjectPath> AvaAssets = FilterAvaAssetPaths(AssetDragDropOp->GetAssets());
1070   Объявляет — const TArray<FSoftObjectPath> Rundowns = FilterRundownPaths(AssetDragDropOp->GetAssets(), FSoftObjectPath(GetRundown()));
1072   Объявляет — FScopedTransaction DropTransaction(LOCTEXT("AssetDropTransaction", "Drop Motion Design Assets onto Page List"));
1074   Объявляет — bool bIsHandled = false;
1075   Если (!Rundowns.IsEmpty())
1077     Обновляет bIsHandled операцией |= с HandleDropRundowns(Rundowns, InDropZone, InItem)
1079   Если (!AvaAssets.IsEmpty())
1081     Обновляет bIsHandled операцией |= с HandleDropAssets(AvaAssets, InDropZone, InItem)
1083   Возвращает bIsHandled
1086 Если (const TSharedPtr<FAvaRundownPageViewRowDragDropOp> PageDragDropOp = InDragDropEvent.GetOperationAs<FAvaRundownPageViewRowDragDropOp>())
1088   Если (const TSharedPtr<SAvaRundownPageList> FromPageList = PageDragDropOp->GetPageList())
1090     Возвращает HandleDropPageIds(FromPageList->GetPageListReference(), PageDragDropOp->GetDraggedIds(), InDropZone, InItem)
1092   Возвращает false
1095 Если (const TSharedPtr<FExternalDragOperation> ExternalDragDropOp = InDragDropEvent.GetOperationAs<FExternalDragOperation>())
1097   Объявляет — FScopedTransaction DropTransaction(LOCTEXT("ExternalDropTransaction", "Drop External Asset onto Page List"));
1099   Возвращает ExternalDragDropOp->HasFiles() && HandleDropExternalFiles(ExternalDragDropOp->GetFiles(), InDropZone, InItem)
1102 Возвращает false
```

<a id="sym-840894"></a>

## SAvaRundownPageList::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1105 · function

```
FReply SAvaRundownPageList::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1108

```
1107 Возвращает FReply::Handled()
```

<a id="sym-840895"></a>

## SAvaRundownPageList::OnDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1110 · function

```
FReply SAvaRundownPageList::OnDragOver(const FGeometry & InMyGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1110–1118

```
1112 Если (CanHandleDragObjects(InDragDropEvent))
1114   Возвращает FReply::Handled()
1117 Возвращает FReply::Unhandled()
```

<a id="sym-840896"></a>

## SAvaRundownPageList::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1120 · function

```
FReply SAvaRundownPageList::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InDragDropEvent)
```

AST · строки 1120–1128

```
1122 Если (HandleDropEvent(InDragDropEvent, EItemDropZone::OntoItem, nullptr))
1124   Возвращает FReply::Handled()
1127 Возвращает FReply::Unhandled()
```

<a id="sym-840897"></a>

## SAvaRundownPageList::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1130 · function

```
FReply SAvaRundownPageList::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 1130–1138

```
1132 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
1134   Возвращает FReply::Handled()
1137 Возвращает FReply::Unhandled()
```

<a id="sym-840898"></a>

## SAvaRundownPageList::RefreshPagesVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1140 · function

```
void SAvaRundownPageList::RefreshPagesVisibility()
```

AST · строки 1140–1188

```
1142 Вызывает VisiblePageIds.Reset()
1144 Объявляет — const UAvaRundown* Rundown = GetValidRundown();
1145 Если (!Rundown)
1147   Завершает вызов без значения
1150 Объявляет — const EAvaRundownSearchListType PageSearchListType = UE::AvaRundown::Private::GetPageSearchListType(PageListReference.Type);
1152 Объявляет — auto FilterPage = [this, Rundown, PageSearchListType](const FAvaRundownPage& InPage) { if (PageTextFilter) { PageTextFilter->SetItem(InPage, Rundown, PageSearchListType); if (PageTextFilter->PassesFilter(InPage)) { VisiblePageIds.Add(InPage.GetPageId()); } } else { VisiblePageIds.Add(InPage.GetPageId()); } };
1168 Если (Rundown->IsValidSubList(PageListReference))
1170   Объявляет — const FAvaRundownSubList& SubList = Rundown->GetSubList(PageListReference);
1171   Перебор — for (const int32 PageId : SubList.PageIds)
1173     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
1174     Если (Page.IsValidPage())
1176       Вызывает FilterPage(Page)
1180 Иначе
1182   Объявляет — const FAvaRundownPageCollection& Collection = UE::AvaRundown::Private::GetPageCollection(Rundown, PageListReference.Type);
1183   Перебор — for (const FAvaRundownPage& Page : Collection.Pages)
1185     Вызывает FilterPage(Page)
```

<a id="sym-840899"></a>

## SAvaRundownPageList::RefreshPagesVisibility::__anon623e920d0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1153 · function

```
SAvaRundownPageList::RefreshPagesVisibility::__anon623e920d0202(const FAvaRundownPage& InPage)
```

Лямбда AST · строки 1153–1166

```
1152 Захват лямбды — [this, Rundown, PageSearchListType]
1154 Если (PageTextFilter)
1156   Вызывает PageTextFilter->SetItem(InPage, Rundown, PageSearchListType)
1157   Если (PageTextFilter->PassesFilter(InPage))
1159     Вызывает VisiblePageIds.Add(InPage.GetPageId())
1162 Иначе
1164   Вызывает VisiblePageIds.Add(InPage.GetPageId())
```

<a id="sym-840900"></a>

## SAvaRundownPageList::OnAssetSearchBoxSuggestionChosen

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1190 · function

```
FText SAvaRundownPageList::OnAssetSearchBoxSuggestionChosen(const FText & InSearchText,const FString & InSuggestion)
```

AST · строки 1190–1199

```
1192 Объявляет — int32 SuggestionInsertionIndex = 0;
1193 Вызывает UE::AvaRundown::Private::ExtractAssetSearchFilterTerms(InSearchText, nullptr, nullptr, &SuggestionInsertionIndex)
1195 Объявляет — FString SearchString = InSearchText.ToString();
1196 Вызывает SearchString.RemoveAt(SuggestionInsertionIndex, SearchString.Len() - SuggestionInsertionIndex, EAllowShrinking::No)
1197 Вызывает SearchString.Append(InSuggestion)
1198 Возвращает FText::FromString(SearchString)
```

<a id="sym-840901"></a>

## SAvaRundownPageList::OnSearchTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1201 · function

```
void SAvaRundownPageList::OnSearchTextChanged(const FText & FilterText)
```

AST · строки 1201–1207

```
1203 Если (PageTextFilter)
1205   Вызывает PageTextFilter->SetFilterText(FilterText)
```

<a id="sym-840902"></a>

## SAvaRundownPageList::OnSearchTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1209 · function

```
void SAvaRundownPageList::OnSearchTextCommitted(const FText & FilterText,ETextCommit::Type CommitType)
```

AST · строки 1209–1215

```
1211 Если (PageTextFilter)
1213   Вызывает PageTextFilter->SetFilterText(FilterText)
```

<a id="sym-840903"></a>

## SAvaRundownPageList::OnSearchBoxSuggestionFilter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1217 · function

```
void SAvaRundownPageList::OnSearchBoxSuggestionFilter(const FText & InSearchText,TArray<FAssetSearchBoxSuggestion> & OutPossibleSuggestions,FText & OutSuggestionHighlightText)
```

AST · строки 1217–1270

```
1220 Вызывает check(OutPossibleSuggestions.IsEmpty())
1222 Объявляет — FString FilterKey;
1223 Объявляет — FString FilterValue;
1224 Вызывает UE::AvaRundown::Private::ExtractAssetSearchFilterTerms(InSearchText, &FilterKey, &FilterValue, nullptr)
1226 Объявляет — const IAvaMediaEditorModule& AvaMediaEditorModule = IAvaMediaEditorModule::Get();
1227 Объявляет — const EAvaRundownSearchListType PageListType = UE::AvaRundown::Private::GetPageSearchListType(PageListReference.Type);
1229 Объявляет — TSet<FString> FilterCache;
1230 Объявляет — const TSharedRef<FAvaRundownFilterSuggestionPayload> SimplePayload = MakeShared<FAvaRundownFilterSuggestionPayload>(FAvaRundownFilterSuggestionPayload{ OutPossibleSuggestions, FilterValue, FAvaRundownPage::InvalidPageId, nullptr, FilterCache });
1232 Перебор — for (const TSharedPtr<IAvaRundownFilterSuggestionFactory>& SimpleSuggestion : AvaMediaEditorModule.GetSimpleSuggestions(PageListType))
1234   Вызывает SimpleSuggestion->AddSuggestion(SimplePayload)
1237 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
1239   Если (const UAvaRundown* Rundown = RundownEditor->GetRundown())
1241     Объявляет — const TSharedRef<FAvaRundownFilterSuggestionPayload> ComplexPayload = MakeShared<FAvaRundownFilterSuggestionPayload>(FAvaRundownFilterSuggestionPayload{ OutPossibleSuggestions, FilterValue, FAvaRundownPage::InvalidPageId, Rundown, FilterCache });
1244     Если (Rundown->IsValidSubList(PageListReference))
1246       Перебор — for (const int32 PageId : Rundown->GetSubList(PageListReference).PageIds)
1248         Перебор — for (const TSharedPtr<IAvaRundownFilterSuggestionFactory>& ComplexSuggestion : AvaMediaEditorModule.GetComplexSuggestions(PageListType))
1250           Записывает в ComplexPayload->ItemPageId значение PageId
1251           Вызывает ComplexSuggestion->AddSuggestion(ComplexPayload)
1255     Иначе
1257       Объявляет — using namespace UE::AvaRundown::Private;
1258       Перебор — for (const FAvaRundownPage& Page : GetPageCollection(Rundown, PageListReference.Type).Pages)
1260         Перебор — for (const TSharedPtr<IAvaRundownFilterSuggestionFactory>& ComplexSuggestion : AvaMediaEditorModule.GetComplexSuggestions(PageListType))
1262           Записывает в ComplexPayload->ItemPageId значение Page.GetPageId()
1263           Вызывает ComplexSuggestion->AddSuggestion(ComplexPayload)
1269 Записывает в OutSuggestionHighlightText значение FText::FromString(FilterValue)
```

<a id="sym-840904"></a>

## SAvaRundownPageList::OnPageTextFilterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1272 · function

```
void SAvaRundownPageList::OnPageTextFilterChanged()
```

AST · строки 1272–1276

```
1274 Вызывает RefreshPagesVisibility()
1275 Вызывает Refresh()
```

<a id="sym-840905"></a>

## SAvaRundownPageList::OnActiveTabChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1278 · function

```
void SAvaRundownPageList::OnActiveTabChanged(TSharedPtr<SDockTab> InPreviouslyActive,TSharedPtr<SDockTab> InNewlyActivated)
```

AST · строки 1278–1292

```
1280 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
1282   Если (InNewlyActivated && RundownEditor->GetAssociatedTabManager() == InNewlyActivated->GetTabManagerPtr())
1284     Объявляет — const TSharedPtr<SWidget> Content = InNewlyActivated->GetContent();
1285     Если (Content.Get() == this)
1288       Вызывает RundownEditor->GetOnPageEvent().Broadcast(SelectedPageIds, UE::AvaRundown::EPageEvent::SelectionChanged)
```

<a id="sym-840906"></a>

## SAvaRundownPageList::FilterSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1294 · function

```
TArray<int32> SAvaRundownPageList::FilterSelectedPages(FFilterPageFunctionRef InFilterPageFunction) const
```

AST · строки 1294–1304

```
1296 Если (const UAvaRundown* Rundown = GetRundown())
1298   Если (!SelectedPageIds.IsEmpty())
1300     Возвращает InFilterPageFunction(Rundown, SelectedPageIds)
1303 Возвращает {}
```

<a id="sym-840907"></a>

## SAvaRundownPageList::FilterPreviewingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1306 · function

```
TArray<int32> SAvaRundownPageList::FilterPreviewingPages(FFilterPageFunctionRef InFilterPageFunction) const
```

AST · строки 1306–1313

```
1308 Если (const UAvaRundown* Rundown = GetRundown())
1310   Возвращает InFilterPageFunction(Rundown, Rundown->GetPreviewingPageIds())
1312 Возвращает {}
```

<a id="sym-840908"></a>

## SAvaRundownPageList::FilterSelectedOrPreviewingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1315 · function

```
TArray<int32> SAvaRundownPageList::FilterSelectedOrPreviewingPages(FFilterPageFunctionRef InFilterPageFunction,const bool bInAllowFallback) const
```

AST · строки 1315–1330

```
1317 Если (const UAvaRundown* Rundown = GetRundown())
1319   Если (!SelectedPageIds.IsEmpty())
1321     Объявляет — const TArray<int32> SelectedPages = InFilterPageFunction(Rundown, SelectedPageIds);
1322     Если (!bInAllowFallback || !SelectedPages.IsEmpty())
1324       Возвращает SelectedPages
1327   Возвращает InFilterPageFunction(Rundown, Rundown->GetPreviewingPageIds())
1329 Возвращает {}
```

<a id="sym-840909"></a>

## SAvaRundownPageList::FilterPageSetForPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1332 · function

```
TArray<int32> SAvaRundownPageList::FilterPageSetForPreview(FFilterPageFunctionRef InFilterPageFunction,const EAvaRundownPageSet InPageSet) const
```

AST · строки 1332–1347

```
1334 Выбор ветви — switch (InPageSet)
1336   Ветка EAvaRundownPageSet::SelectedOrPlayingStrict
1337     Возвращает FilterSelectedOrPreviewingPages(InFilterPageFunction, /*bAllowFallback*/ false)
1338   Ветка EAvaRundownPageSet::SelectedOrPlaying
1339     Возвращает FilterSelectedOrPreviewingPages(InFilterPageFunction, /*bAllowFallback*/ true)
1340   Ветка EAvaRundownPageSet::Selected
1341     Возвращает FilterSelectedPages(InFilterPageFunction)
1342   Ветка EAvaRundownPageSet::Playing
1343     Возвращает FilterPreviewingPages(InFilterPageFunction)
1344   Ветка default
1345     Возвращает FilterSelectedOrPreviewingPages(InFilterPageFunction, /*bAllowFallback*/ true)
```

<a id="sym-840910"></a>

## SAvaRundownPageList::GetPagesToPreviewIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1349 · function

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewIn() const
```

AST · строки 1349–1365

```
1351 Объявляет — auto KeepPagesToPreviewIn = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanPlayPage(PageId, true)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1364 Возвращает FilterSelectedPages(KeepPagesToPreviewIn)
```

<a id="sym-840911"></a>

## SAvaRundownPageList::GetPagesToPreviewIn::__anon623e920d0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1352 · function

```
SAvaRundownPageList::GetPagesToPreviewIn::__anon623e920d0302(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1352–1363

```
1351 Захват лямбды — []
1353 Объявляет — TArray<int32> OutPageIds;
1354 Вызывает OutPageIds.Reserve(InPageIds.Num())
1355 Перебор — for (int32 PageId : InPageIds)
1357   Если (InRundown->CanPlayPage(PageId, true))
1359     Вызывает OutPageIds.Add(PageId)
1362 Возвращает OutPageIds
```

<a id="sym-840912"></a>

## SAvaRundownPageList::GetPagesToPreviewOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1367 · function

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewOut(bool bInForce) const
```

AST · строки 1367–1387

```
1369 Объявляет — EAvaRundownPageStopOptions StopOptions = bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
1370 Объявляет — auto KeepPagesToPreviewStop = [StopOptions](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanStopPage(PageId, StopOptions, true)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1384 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
1385 Объявляет — const EAvaRundownPageSet PageSet = RundownEditorSettings ? RundownEditorSettings->PreviewOutActionPageSet : EAvaRundownPageSet::SelectedOrPlaying;
1386 Возвращает FilterPageSetForPreview(KeepPagesToPreviewStop, PageSet)
```

<a id="sym-840913"></a>

## SAvaRundownPageList::GetPagesToPreviewOut::__anon623e920d0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1371 · function

```
SAvaRundownPageList::GetPagesToPreviewOut::__anon623e920d0402(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1371–1382

```
1370 Захват лямбды — [StopOptions]
1372 Объявляет — TArray<int32> OutPageIds;
1373 Вызывает OutPageIds.Reserve(InPageIds.Num())
1374 Перебор — for (int32 PageId : InPageIds)
1376   Если (InRundown->CanStopPage(PageId, StopOptions, true))
1378     Вызывает OutPageIds.Add(PageId)
1381 Возвращает OutPageIds
```

<a id="sym-840914"></a>

## SAvaRundownPageList::GetPagesToPreviewContinue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1389 · function

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewContinue() const
```

AST · строки 1389–1408

```
1391 Объявляет — auto KeepPagesToPreviewContinue = [](const UAvaRundown* InRundown, const TArray<int32>& InPageIds) { TArray<int32> OutPageIds; OutPageIds.Reserve(InPageIds.Num()); for (int32 PageId : InPageIds) { if (InRundown->CanContinuePage(PageId, true)) { OutPageIds.Add(PageId); } } return OutPageIds; };
1405 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
1406 Объявляет — const EAvaRundownPageSet PageSet = RundownEditorSettings ? RundownEditorSettings->PreviewContinueActionPageSet : EAvaRundownPageSet::SelectedOrPlaying;
1407 Возвращает FilterPageSetForPreview(KeepPagesToPreviewContinue, PageSet)
```

<a id="sym-840915"></a>

## SAvaRundownPageList::GetPagesToPreviewContinue::__anon623e920d0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1392 · function

```
SAvaRundownPageList::GetPagesToPreviewContinue::__anon623e920d0502(const UAvaRundown* InRundown, const TArray<int32>& InPageIds)
```

Лямбда AST · строки 1392–1403

```
1391 Захват лямбды — []
1393 Объявляет — TArray<int32> OutPageIds;
1394 Вызывает OutPageIds.Reserve(InPageIds.Num())
1395 Перебор — for (int32 PageId : InPageIds)
1397   Если (InRundown->CanContinuePage(PageId, true))
1399     Вызывает OutPageIds.Add(PageId)
1402 Возвращает OutPageIds
```

<a id="sym-840916"></a>

## SAvaRundownPageList::GetPagesToTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1410 · function

```
TArray<int32> SAvaRundownPageList::GetPagesToTakeToProgram() const
```

AST · строки 1410–1415

```
1414 Возвращает FAvaRundownPlaybackUtils::GetPagesToTakeToProgram(GetRundown(), {})
```

<a id="sym-840917"></a>

## SAvaRundownPageList::GetPageIdToPreviewNext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.cpp, строка 1417 · function

```
int32 SAvaRundownPageList::GetPageIdToPreviewNext() const
```

AST · строки 1417–1421

```
1419 Возвращает FAvaRundownPlaybackUtils::GetPageIdToPlayNext( GetRundown(), GetPageListReference(), /*bInPreview*/ true, UAvaRundown::GetDefaultPreviewChannelName())
```

<a id="sym-840918"></a>

## SAvaRundownPageList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 32 · function

```
SAvaRundownPageList::SLATE_BEGIN_ARGS(SAvaRundownPageList)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-840919"></a>

## SAvaRundownPageList::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 33 · prototype

```
SAvaRundownPageList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-840920"></a>

## SAvaRundownPageList::GetPageListReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 39 · function

```
const FAvaRundownPageListReference & SAvaRundownPageList::GetPageListReference() const
```

Границы Ctags · строки 39–39

```
39 Возвращает PageListReference
```

<a id="sym-840921"></a>

## SAvaRundownPageList::OnPageEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 41 · prototype

```
void SAvaRundownPageList::OnPageEvent(const TArray<int32> & InSelectedPageIds,UE::AvaRundown::EPageEvent InPageEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840833)

<a id="sym-840922"></a>

## SAvaRundownPageList::OnPageItemActionRequested

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 43 · prototype

```
void SAvaRundownPageList::OnPageItemActionRequested(const TArray<int32> & InPageIds,IAvaRundownPageView::FOnPageAction & (IAvaRundownPageView::* InFunc)())
```

[Разбор связанной реализации](symbols-0841.md#sym-840834)

<a id="sym-840923"></a>

## SAvaRundownPageList::OnPageSelectionRequested

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 45 · prototype

```
void SAvaRundownPageList::OnPageSelectionRequested(const TArray<int32> & InPageIds)
```

[Разбор связанной реализации](symbols-0841.md#sym-840835)

<a id="sym-840924"></a>

## SAvaRundownPageList::GeneratePageTableRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 47 · prototype

```
TSharedRef<ITableRow> SAvaRundownPageList::GeneratePageTableRow(FAvaRundownPageViewPtr InPageView,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0841.md#sym-840836)

<a id="sym-840925"></a>

## SAvaRundownPageList::OnPageSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 49 · prototype

```
void SAvaRundownPageList::OnPageSelected(FAvaRundownPageViewPtr InPageView,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0841.md#sym-840837)

<a id="sym-840926"></a>

## SAvaRundownPageList::GetPageListView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 51 · function

```
TSharedPtr<SListView<FAvaRundownPageViewPtr>> SAvaRundownPageList::GetPageListView()
```

AST · строки 51–51

```
51 Возвращает PageListView
```

<a id="sym-840927"></a>

## SAvaRundownPageList::FindColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 53 · prototype

```
TSharedPtr<IAvaRundownPageViewColumn> SAvaRundownPageList::FindColumn(FName InColumnName) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840838)

<a id="sym-840928"></a>

## SAvaRundownPageList::GetPageViewPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 55 · prototype

```
FAvaRundownPageViewPtr SAvaRundownPageList::GetPageViewPtr(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840839)

<a id="sym-840929"></a>

## SAvaRundownPageList::SelectPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 57 · prototype

```
void SAvaRundownPageList::SelectPage(int32 InPageId,bool bInScrollIntoView=true)
```

[Разбор связанной реализации](symbols-0841.md#sym-840840)

<a id="sym-840930"></a>

## SAvaRundownPageList::SelectPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 58 · prototype

```
void SAvaRundownPageList::SelectPages(const TArray<int32> & InPageIds,bool bInScrollIntoView=true)
```

[Разбор связанной реализации](symbols-0841.md#sym-840841)

<a id="sym-840931"></a>

## SAvaRundownPageList::DeselectPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 59 · prototype

```
void SAvaRundownPageList::DeselectPage(int32 InPageId)
```

[Разбор связанной реализации](symbols-0841.md#sym-840842)

<a id="sym-840932"></a>

## SAvaRundownPageList::DeselectPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 60 · prototype

```
void SAvaRundownPageList::DeselectPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840843)

<a id="sym-840933"></a>

## SAvaRundownPageList::GetSelectedPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 62 · function

```
const TArray<int32> & SAvaRundownPageList::GetSelectedPageIds() const
```

Границы Ctags · строки 62–62

```
62 Возвращает SelectedPageIds
```

<a id="sym-840934"></a>

## SAvaRundownPageList::GetPlayingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 63 · prototype

```
TArray<int32> SAvaRundownPageList::GetPlayingPageIds() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840844)

<a id="sym-840935"></a>

## SAvaRundownPageList::GetPageViews

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 64 · function

```
const TArray<FAvaRundownPageViewPtr> & SAvaRundownPageList::GetPageViews() const
```

Границы Ctags · строки 64–64

```
64 Возвращает PageViews
```

<a id="sym-840936"></a>

## SAvaRundownPageList::GetRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 66 · prototype

```
TSharedPtr<FAvaRundownEditor> SAvaRundownPageList::GetRundownEditor() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840845)

<a id="sym-840937"></a>

## SAvaRundownPageList::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 68 · prototype

```
UAvaRundown * SAvaRundownPageList::GetRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840846)

<a id="sym-840938"></a>

## SAvaRundownPageList::GetValidRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 69 · prototype

```
UAvaRundown * SAvaRundownPageList::GetValidRundown() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840847)

<a id="sym-840939"></a>

## SAvaRundownPageList::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 71 · prototype

```
void SAvaRundownPageList::BindCommands()
```

[Разбор связанной реализации](symbols-0841.md#sym-840848)

<a id="sym-840940"></a>

## SAvaRundownPageList::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 73 · prototype

```
void SAvaRundownPageList::Refresh()
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840941"></a>

## SAvaRundownPageList::CreateColumns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 75 · prototype

```
void SAvaRundownPageList::CreateColumns()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840942"></a>

## SAvaRundownPageList::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 77 · prototype

```
TSharedPtr<SWidget> SAvaRundownPageList::OnContextMenuOpening()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840943"></a>

## SAvaRundownPageList::GetFirstSelectedPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 79 · prototype

```
int32 SAvaRundownPageList::GetFirstSelectedPageId() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840849)

<a id="sym-840944"></a>

## SAvaRundownPageList::GetPageListContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 81 · prototype

```
TSharedRef<SWidget> SAvaRundownPageList::GetPageListContextMenu()
```

[Разбор связанной реализации](symbols-0841.md#sym-840850)

<a id="sym-840945"></a>

## SAvaRundownPageList::CanCopySelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 83 · prototype

```
bool SAvaRundownPageList::CanCopySelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840854)

<a id="sym-840946"></a>

## SAvaRundownPageList::CopySelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 84 · prototype

```
void SAvaRundownPageList::CopySelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840855)

<a id="sym-840947"></a>

## SAvaRundownPageList::CanCutSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 86 · prototype

```
bool SAvaRundownPageList::CanCutSelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840856)

<a id="sym-840948"></a>

## SAvaRundownPageList::CutSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 87 · prototype

```
void SAvaRundownPageList::CutSelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840857)

<a id="sym-840949"></a>

## SAvaRundownPageList::CanPaste

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 89 · prototype

```
bool SAvaRundownPageList::CanPaste() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840858)

<a id="sym-840950"></a>

## SAvaRundownPageList::Paste

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 90 · prototype

```
void SAvaRundownPageList::Paste()
```

[Разбор связанной реализации](symbols-0841.md#sym-840859)

<a id="sym-840951"></a>

## SAvaRundownPageList::CanDuplicateSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 92 · prototype

```
bool SAvaRundownPageList::CanDuplicateSelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840860)

<a id="sym-840952"></a>

## SAvaRundownPageList::DuplicateSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 93 · prototype

```
void SAvaRundownPageList::DuplicateSelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840861)

<a id="sym-840953"></a>

## SAvaRundownPageList::CanAddPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 95 · prototype

```
bool SAvaRundownPageList::CanAddPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840851)

<a id="sym-840954"></a>

## SAvaRundownPageList::CanAddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 96 · prototype

```
bool SAvaRundownPageList::CanAddTemplate() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840852)

<a id="sym-840955"></a>

## SAvaRundownPageList::CanCreateInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 97 · prototype

```
bool SAvaRundownPageList::CanCreateInstance() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840853)

<a id="sym-840956"></a>

## SAvaRundownPageList::CanRemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 99 · prototype

```
bool SAvaRundownPageList::CanRemoveSelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840862)

<a id="sym-840957"></a>

## SAvaRundownPageList::RemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 100 · prototype

```
void SAvaRundownPageList::RemoveSelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840863)

<a id="sym-840958"></a>

## SAvaRundownPageList::CanRenameSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 102 · prototype

```
bool SAvaRundownPageList::CanRenameSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840864)

<a id="sym-840959"></a>

## SAvaRundownPageList::RenameSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 103 · prototype

```
void SAvaRundownPageList::RenameSelectedPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840865)

<a id="sym-840960"></a>

## SAvaRundownPageList::CanRenumberSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 105 · prototype

```
bool SAvaRundownPageList::CanRenumberSelectedPages() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840866)

<a id="sym-840961"></a>

## SAvaRundownPageList::RenumberSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 106 · prototype

```
void SAvaRundownPageList::RenumberSelectedPages()
```

[Разбор связанной реализации](symbols-0841.md#sym-840867)

<a id="sym-840962"></a>

## SAvaRundownPageList::CanReimportSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 108 · prototype

```
bool SAvaRundownPageList::CanReimportSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840869)

<a id="sym-840963"></a>

## SAvaRundownPageList::ReimportSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 109 · prototype

```
void SAvaRundownPageList::ReimportSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840870)

<a id="sym-840964"></a>

## SAvaRundownPageList::CanEditSelectedPageSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 111 · prototype

```
bool SAvaRundownPageList::CanEditSelectedPageSource() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840871)

<a id="sym-840965"></a>

## SAvaRundownPageList::EditSelectedPageSource

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 112 · prototype

```
void SAvaRundownPageList::EditSelectedPageSource()
```

[Разбор связанной реализации](symbols-0841.md#sym-840872)

<a id="sym-840966"></a>

## SAvaRundownPageList::CanExportSelectedPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 114 · prototype

```
bool SAvaRundownPageList::CanExportSelectedPagesToRundown()
```

[Разбор связанной реализации](symbols-0841.md#sym-840873)

<a id="sym-840967"></a>

## SAvaRundownPageList::ExportSelectedPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 115 · prototype

```
void SAvaRundownPageList::ExportSelectedPagesToRundown()
```

[Разбор связанной реализации](symbols-0841.md#sym-840874)

<a id="sym-840968"></a>

## SAvaRundownPageList::CanExportSelectedPagesToExternalFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 117 · prototype

```
bool SAvaRundownPageList::CanExportSelectedPagesToExternalFile(const TCHAR * InType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840875)

<a id="sym-840969"></a>

## SAvaRundownPageList::ExportSelectedPagesToExternalFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 118 · prototype

```
void SAvaRundownPageList::ExportSelectedPagesToExternalFile(const TCHAR * InType)
```

[Разбор связанной реализации](symbols-0841.md#sym-840876)

<a id="sym-840970"></a>

## SAvaRundownPageList::CanPreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 120 · prototype

```
bool SAvaRundownPageList::CanPreviewPlaySelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840877)

<a id="sym-840971"></a>

## SAvaRundownPageList::PreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 121 · prototype

```
void SAvaRundownPageList::PreviewPlaySelectedPage(bool bInToMark) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840878)

<a id="sym-840972"></a>

## SAvaRundownPageList::CanPreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 123 · prototype

```
bool SAvaRundownPageList::CanPreviewStopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840879)

<a id="sym-840973"></a>

## SAvaRundownPageList::PreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 124 · prototype

```
void SAvaRundownPageList::PreviewStopSelectedPage(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840880)

<a id="sym-840974"></a>

## SAvaRundownPageList::CanPreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 126 · prototype

```
bool SAvaRundownPageList::CanPreviewContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840881)

<a id="sym-840975"></a>

## SAvaRundownPageList::PreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 127 · prototype

```
void SAvaRundownPageList::PreviewContinueSelectedPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840882)

<a id="sym-840976"></a>

## SAvaRundownPageList::CanPreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 129 · prototype

```
bool SAvaRundownPageList::CanPreviewPlayNextPage() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840883)

<a id="sym-840977"></a>

## SAvaRundownPageList::PreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 130 · prototype

```
void SAvaRundownPageList::PreviewPlayNextPage()
```

[Разбор связанной реализации](symbols-0841.md#sym-840884)

<a id="sym-840978"></a>

## SAvaRundownPageList::CanTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 132 · prototype

```
bool SAvaRundownPageList::CanTakeToProgram() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840885)

<a id="sym-840979"></a>

## SAvaRundownPageList::TakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 133 · prototype

```
void SAvaRundownPageList::TakeToProgram() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840886)

<a id="sym-840980"></a>

## SAvaRundownPageList::IsAssetDropSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 136 · prototype

```
bool SAvaRundownPageList::IsAssetDropSupported(const FAssetData & InAsset,const FSoftObjectPath & InDestinationRundownPath)
```

[Разбор связанной реализации](symbols-0841.md#sym-840888)

Комментарий исходника

```
For the given asset, check if it supported for drop operation.
```

<a id="sym-840981"></a>

## SAvaRundownPageList::FilterAvaAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 139 · prototype

```
TArray<FSoftObjectPath> SAvaRundownPageList::FilterAvaAssetPaths(const TArray<FAssetData> & InAssets)
```

[Разбор связанной реализации](symbols-0841.md#sym-840889)

Комментарий исходника

```
From the given array of asset data, filter only ava assets.
```

<a id="sym-840982"></a>

## SAvaRundownPageList::FilterRundownPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 142 · prototype

```
TArray<FSoftObjectPath> SAvaRundownPageList::FilterRundownPaths(const TArray<FAssetData> & InAssets,const FSoftObjectPath & InDestinationRundownPath)
```

[Разбор связанной реализации](symbols-0841.md#sym-840890)

Комментарий исходника

```
From the given array of asset data, keep only the rundowns.
```

<a id="sym-840983"></a>

## SAvaRundownPageList::MakeInsertPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 145 · prototype

```
FAvaRundownPageInsertPosition SAvaRundownPageList::MakeInsertPosition(EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840891)

Комментарий исходника

```
Helper to convert drop parameters to insert position.
```

<a id="sym-840984"></a>

## SAvaRundownPageList::CanHandleDragObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 147 · prototype

```
bool SAvaRundownPageList::CanHandleDragObjects(const FDragDropEvent & InDragDropEvent) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840892)

<a id="sym-840985"></a>

## SAvaRundownPageList::HandleDropEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 148 · prototype

```
bool SAvaRundownPageList::HandleDropEvent(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

[Разбор связанной реализации](symbols-0841.md#sym-840893)

<a id="sym-840986"></a>

## SAvaRundownPageList::HandleDropAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 150 · prototype

```
bool SAvaRundownPageList::HandleDropAssets(const TArray<FSoftObjectPath> & InAvaAssets,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840987"></a>

## SAvaRundownPageList::HandleDropRundowns

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 151 · prototype

```
bool SAvaRundownPageList::HandleDropRundowns(const TArray<FSoftObjectPath> & InRundownPaths,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840988"></a>

## SAvaRundownPageList::HandleDropPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 152 · prototype

```
bool SAvaRundownPageList::HandleDropPageIds(const FAvaRundownPageListReference & PageListReference,const TArray<int32> & InPageIds,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840989"></a>

## SAvaRundownPageList::HandleDropExternalFiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 153 · prototype

```
bool SAvaRundownPageList::HandleDropExternalFiles(const TArray<FString> & InFiles,EItemDropZone InDropZone,const FAvaRundownPageViewPtr & InItem)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-840990"></a>

## SAvaRundownPageList::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 156 · prototype

```
FReply SAvaRundownPageList::OnDragDetected(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840894)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-840991"></a>

## SAvaRundownPageList::OnDragOver

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 157 · prototype

```
FReply SAvaRundownPageList::OnDragOver(const FGeometry & InMyGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840895)

<a id="sym-840992"></a>

## SAvaRundownPageList::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 158 · prototype

```
FReply SAvaRundownPageList::OnDrop(const FGeometry & InMyGeometry,const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840896)

<a id="sym-840993"></a>

## SAvaRundownPageList::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 159 · prototype

```
FReply SAvaRundownPageList::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0841.md#sym-840897)

<a id="sym-840994"></a>

## SAvaRundownPageList::IsPageIdValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 163 · function

```
bool SAvaRundownPageList::IsPageIdValid(int32 InPageId)
```

Результат определяет оператор != для левого операнда InPageId и правого операнда FAvaRundownPage::InvalidPageId.

AST · строки 163–166

```
165 Возвращает InPageId != FAvaRundownPage::InvalidPageId
```

<a id="sym-840995"></a>

## SAvaRundownPageList::FilterSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 170 · prototype

```
TArray<int32> SAvaRundownPageList::FilterSelectedPages(FFilterPageFunctionRef InFilterPageFunction) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840906)

<a id="sym-840996"></a>

## SAvaRundownPageList::FilterPreviewingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 171 · prototype

```
TArray<int32> SAvaRundownPageList::FilterPreviewingPages(FFilterPageFunctionRef InFilterPageFunction) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840907)

<a id="sym-840997"></a>

## SAvaRundownPageList::FilterSelectedOrPreviewingPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 172 · prototype

```
TArray<int32> SAvaRundownPageList::FilterSelectedOrPreviewingPages(FFilterPageFunctionRef InFilterPageFunction,const bool bInAllowFallback) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840908)

<a id="sym-840998"></a>

## SAvaRundownPageList::FilterPageSetForPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 173 · prototype

```
TArray<int32> SAvaRundownPageList::FilterPageSetForPreview(FFilterPageFunctionRef InFilterPageFunction,const EAvaRundownPageSet InPageSet) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840909)

<a id="sym-840999"></a>

## SAvaRundownPageList::GetPagesToPreviewIn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 175 · prototype

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewIn() const
```

[Разбор связанной реализации](symbols-0841.md#sym-840910)

<a id="sym-841000"></a>

## SAvaRundownPageList::GetPagesToPreviewOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Pages/Slate/SAvaRundownPageList.h, строка 176 · prototype

```
TArray<int32> SAvaRundownPageList::GetPagesToPreviewOut(bool bInForce) const
```

[Разбор связанной реализации](symbols-0841.md#sym-840912)

