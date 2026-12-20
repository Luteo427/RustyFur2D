# Записи 401001–402000

[По модулям](README.md) · [Предыдущий том](symbols-0401.md) · [Следующий том](symbols-0403.md)

<a id="sym-401001"></a>

## FNiagaraEditorWidgetsStyle::InitSizes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 32 · prototype

```
void FNiagaraEditorWidgetsStyle::InitSizes()
```

[Разбор связанной реализации](symbols-0401.md#sym-400984)

<a id="sym-401002"></a>

## FNiagaraEditorWidgetsStyle::InitStackDropTarget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 33 · prototype

```
void FNiagaraEditorWidgetsStyle::InitStackDropTarget()
```

[Разбор связанной реализации](symbols-0401.md#sym-400985)

<a id="sym-401003"></a>

## FNiagaraEditorWidgetsStyle::InitMisc

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 34 · prototype

```
void FNiagaraEditorWidgetsStyle::InitMisc()
```

[Разбор связанной реализации](symbols-0401.md#sym-400986)

<a id="sym-401004"></a>

## FNiagaraEditorWidgetsStyle::InitSystemOverviewColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 36 · prototype

```
void FNiagaraEditorWidgetsStyle::InitSystemOverviewColors()
```

[Разбор связанной реализации](symbols-0401.md#sym-400979)

<a id="sym-401005"></a>

## FNiagaraEditorWidgetsStyle::InitScopeColors

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 37 · prototype

```
void FNiagaraEditorWidgetsStyle::InitScopeColors()
```

[Разбор связанной реализации](symbols-0401.md#sym-400980)

<a id="sym-401006"></a>

## FNiagaraEditorWidgetsStyle::InitStackTextStyles

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsStyle.h, строка 38 · prototype

```
void FNiagaraEditorWidgetsStyle::InitStackTextStyles()
```

[Разбор связанной реализации](symbols-0401.md#sym-400981)

<a id="sym-401007"></a>

## FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 36 · function

```
FName FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(FName ExecutionCategoryName)
```

AST · строки 36–58

```
38 Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::System)
40   Возвращает "NiagaraEditor.Stack.AccentColor.System"
42 Иначе
42   Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Emitter)
44     Возвращает "NiagaraEditor.Stack.AccentColor.Emitter"
46   Иначе
46     Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Particle)
48       Возвращает "NiagaraEditor.Stack.AccentColor.Particle"
50     Иначе
50       Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Render)
52         Возвращает "NiagaraEditor.Stack.AccentColor.Render"
54       Иначе
56         Возвращает "NiagaraEditor.Stack.AccentColor.None"
```

<a id="sym-401008"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 60 · function

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(FName ExecutionSubcategoryName,bool bIsHighlighted)
```

AST · строки 60–118

```
62 Если (bIsHighlighted)
64   Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Settings)
66     Возвращает "NiagaraEditor.Stack.ParametersIconHighlighted"
68   Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn)
70     Возвращает "NiagaraEditor.Stack.SpawnIconHighlighted"
72   Иначе
72     Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Update)
74       Возвращает "NiagaraEditor.Stack.UpdateIconHighlighted"
76     Иначе
76       Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Event)
78         Возвращает "NiagaraEditor.Stack.EventIconHighlighted"
80       Иначе
80         Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::SimulationStage)
82           Возвращает "NiagaraEditor.Stack.SimulationStageIconHighlighted"
84         Иначе
84           Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Render)
86             Возвращает "NiagaraEditor.Stack.RenderIconHighlighted"
89 Иначе
91   Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Settings)
93     Возвращает "NiagaraEditor.Stack.ParametersIcon"
95   Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Spawn)
97     Возвращает "NiagaraEditor.Stack.SpawnIcon"
99   Иначе
99     Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Update)
101       Возвращает "NiagaraEditor.Stack.UpdateIcon"
103     Иначе
103       Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Event)
105         Возвращает "NiagaraEditor.Stack.EventIcon"
107       Иначе
107         Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::SimulationStage)
109           Возвращает "NiagaraEditor.Stack.SimulationStageIcon"
111         Иначе
111           Если (ExecutionSubcategoryName == UNiagaraStackEntry::FExecutionSubcategoryNames::Render)
113             Возвращает "NiagaraEditor.Stack.RenderIcon"
117 Возвращает NAME_None
```

<a id="sym-401009"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 120 · function

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(FName ExecutionCategoryName)
```

AST · строки 120–146

```
122 Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::System)
124   Возвращает "NiagaraEditor.Stack.IconColor.System"
126 Иначе
126   Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Emitter)
128     Возвращает "NiagaraEditor.Stack.IconColor.Emitter"
130   Иначе
130     Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::StatelessEmitter)
132       Возвращает "NiagaraEditor.Stack.IconColor.StatelessEmitter"
134     Иначе
134       Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Particle)
136         Возвращает "NiagaraEditor.Stack.IconColor.Particle"
138       Иначе
138         Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Render)
140           Возвращает "NiagaraEditor.Stack.IconColor.Render"
142         Иначе
144           Возвращает NAME_None
```

<a id="sym-401010"></a>

## FNiagaraStackEditorWidgetsUtilities::GetAddItemButtonStyleNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 148 · function

```
FName FNiagaraStackEditorWidgetsUtilities::GetAddItemButtonStyleNameForExecutionCategory(FName ExecutionCategoryName)
```

AST · строки 148–170

```
150 Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::System)
152   Возвращает "NiagaraEditor.Stack.AddItemButton.System"
154 Иначе
154   Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Emitter)
156     Возвращает "NiagaraEditor.Stack.AddItemButton.Emitter"
158   Иначе
158     Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Particle)
160       Возвращает "NiagaraEditor.Stack.AddItemButton.Particle"
162     Иначе
162       Если (ExecutionCategoryName == UNiagaraStackEntry::FExecutionCategoryNames::Render)
164         Возвращает "NiagaraEditor.Stack.AddItemButton.Render"
166       Иначе
168         Возвращает NAME_None
```

<a id="sym-401011"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 172 · function

```
FText FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

AST · строки 172–196

```
174 Выбор ветви — switch (InputValueMode)
176   Ветка UNiagaraStackFunctionInput::EValueMode::Linked
177   Ветка UNiagaraStackFunctionInput::EValueMode::LinkedShared
178     Возвращает FEditorFontGlyphs::Link
179   Ветка UNiagaraStackFunctionInput::EValueMode::Data
180     Возвращает FEditorFontGlyphs::Database
181   Ветка UNiagaraStackFunctionInput::EValueMode::ObjectAsset
182     Возвращает FEditorFontGlyphs::Database
183   Ветка UNiagaraStackFunctionInput::EValueMode::Dynamic
184     Возвращает FEditorFontGlyphs::Line_Chart
185   Ветка UNiagaraStackFunctionInput::EValueMode::Expression
186     Возвращает FEditorFontGlyphs::Terminal
187   Ветка UNiagaraStackFunctionInput::EValueMode::DefaultFunction
188     Возвращает FEditorFontGlyphs::Plug
189   Ветка UNiagaraStackFunctionInput::EValueMode::InvalidOverride
190     Возвращает FEditorFontGlyphs::Question
191   Ветка UNiagaraStackFunctionInput::EValueMode::UnsupportedDefault
192     Возвращает FEditorFontGlyphs::Star
193   Ветка default
194     Возвращает FEditorFontGlyphs::Question
```

<a id="sym-401012"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 198 · function

```
FText FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

AST · строки 198–224

```
200 Объявляет — static const FText InvalidText = LOCTEXT("InvalidInputIconToolTip", "Unsupported value.  Check the graph for issues.");
201 Выбор ветви — switch (InputValueMode)
203   Ветка UNiagaraStackFunctionInput::EValueMode::Linked
204     Возвращает LOCTEXT("LinkInputIconToolTip", "Linked Value")
205   Ветка UNiagaraStackFunctionInput::EValueMode::LinkedShared
206     Возвращает LOCTEXT("LinkSharedInputIconToolTip", "Linked Shared Value")
207   Ветка UNiagaraStackFunctionInput::EValueMode::Data
208     Возвращает LOCTEXT("DataInterfaceInputIconToolTip", "Data Value")
209   Ветка UNiagaraStackFunctionInput::EValueMode::ObjectAsset
210     Возвращает LOCTEXT("ObjectReferenceIconToolTip", "Object Asset")
211   Ветка UNiagaraStackFunctionInput::EValueMode::Dynamic
212     Возвращает LOCTEXT("DynamicInputIconToolTip", "Dynamic Value")
213   Ветка UNiagaraStackFunctionInput::EValueMode::Expression
214     Возвращает LOCTEXT("ExpressionInputIconToolTip", "Custom Expression")
215   Ветка UNiagaraStackFunctionInput::EValueMode::DefaultFunction
216     Возвращает LOCTEXT("DefaultFunctionIconToolTip", "Script Defined Default Function")
217   Ветка UNiagaraStackFunctionInput::EValueMode::InvalidOverride
218     Возвращает LOCTEXT("InvalidOverrideIconToolTip", "Invalid Script State")
219   Ветка UNiagaraStackFunctionInput::EValueMode::UnsupportedDefault
220     Возвращает LOCTEXT("UnsupportedDefaultIconToolTip", "Script Defined Custom Default")
221   Ветка default
222     Возвращает InvalidText
```

<a id="sym-401013"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 226 · function

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

AST · строки 226–247

```
228 Выбор ветви — switch (InputValueMode)
230   Ветка UNiagaraStackFunctionInput::EValueMode::Linked
231   Ветка UNiagaraStackFunctionInput::EValueMode::LinkedShared
232     Возвращает "NiagaraEditor.Stack.InputValueIconColor.Linked"
233   Ветка UNiagaraStackFunctionInput::EValueMode::Data
234     Возвращает "NiagaraEditor.Stack.InputValueIconColor.Data"
235   Ветка UNiagaraStackFunctionInput::EValueMode::ObjectAsset
236     Возвращает "NiagaraEditor.Stack.InputValueIconColor.ObjectAsset"
237   Ветка UNiagaraStackFunctionInput::EValueMode::Dynamic
238     Возвращает "NiagaraEditor.Stack.InputValueIconColor.Dynamic"
239   Ветка UNiagaraStackFunctionInput::EValueMode::Expression
240     Возвращает "NiagaraEditor.Stack.InputValueIconColor.Expression"
241   Ветка UNiagaraStackFunctionInput::EValueMode::InvalidOverride
242   Ветка UNiagaraStackFunctionInput::EValueMode::UnsupportedDefault
243   Ветка UNiagaraStackFunctionInput::EValueMode::DefaultFunction
244   Ветка default
245     Возвращает "NiagaraEditor.Stack.InputValueIconColor.Default"
```

<a id="sym-401014"></a>

## OpenSourceAsset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 249 · function

```
void OpenSourceAsset(TWeakObjectPtr<UNiagaraStackEntry> StackEntryWeak)
```

AST · строки 249–256

```
251 Объявляет — UNiagaraStackEntry* StackEntry = StackEntryWeak.Get();
252 Если (StackEntry != nullptr)
254   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(StackEntry->GetExternalAsset())
```

<a id="sym-401015"></a>

## ShowAssetInContentBrowser

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 258 · function

```
void ShowAssetInContentBrowser(TWeakObjectPtr<UNiagaraStackEntry> StackEntryWeak)
```

AST · строки 258–268

```
260 Объявляет — UNiagaraStackEntry* StackEntry = StackEntryWeak.Get();
261 Если (StackEntry != nullptr)
263   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
264   Объявляет — TArray<FAssetData> Assets;
265   Вызывает Assets.Add(FAssetData(StackEntry->GetExternalAsset()))
266   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-401016"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 270 · function

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackEntry & StackEntry)
```

AST · строки 270–291

```
272 Если (StackEntry.GetExternalAsset() != nullptr)
274   Вызывает MenuBuilder.BeginSection("AssetActions", LOCTEXT("AssetActions", "Asset Actions"))
276   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenAndFocusAsset", "Open and Focus Asset"), FText::Format(LOCTEXT("OpenAndFocusAssetTooltip", "Open {0} in separate editor"), StackEntry.GetDisplayName()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateStatic(&OpenSourceAsset, TWeakObjectPtr<UNiagaraStackEntry>(&StackEntry))))
281   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowAssetInContentBrowser", "Show in Content Browser"), FText::Format(LOCTEXT("ShowAssetInContentBrowserToolTip", "Navigate to {0} in the Content Browser window"), StackEntry.GetDisplayName()), FSlateIcon(FAppStyle::GetAppStyleSetName(), "SystemWideCommands.FindInContentBrowser.Small"), FUIAction(FExecuteAction::CreateStatic(&ShowAssetInContentBrowser, TWeakObjectPtr<UNiagaraStackEntry>(&StackEntry))))
287   Вызывает MenuBuilder.EndSection()
288   Возвращает true
290 Возвращает false
```

<a id="sym-401017"></a>

## DeleteItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 293 · function

```
void DeleteItem(TWeakObjectPtr<UNiagaraStackItem> StackItemWeak)
```

AST · строки 293–301

```
295 Объявляет — UNiagaraStackItem* StackItem = StackItemWeak.Get();
296 Объявляет — FText Unused;
297 Если (StackItem != nullptr && StackItem->TestCanDeleteWithMessage(Unused))
299   Вызывает StackItem->Delete()
```

<a id="sym-401018"></a>

## ToggleEnabledState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 303 · function

```
void ToggleEnabledState(TWeakObjectPtr<UNiagaraStackItem> StackItemWeak)
```

AST · строки 303–333

```
305 Объявляет — TSet<UNiagaraStackItem*> ItemsToToggle;
307 Объявляет — UNiagaraStackItem* StackItem = StackItemWeak.Get();
308 Если (StackItem != nullptr)
310   Вызывает ItemsToToggle.Add(StackItem)
311   Объявляет — bool bShouldBeEnabled = !StackItem->GetIsEnabled();
313   Объявляет — TArray<UNiagaraStackEntry*> StackEntries;
314   Вызывает StackItem->GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEntries(StackEntries)
316   Перебор — for(UNiagaraStackEntry* StackEntry : StackEntries)
318     Объявляет — UNiagaraStackItem* AdditionalStackItem = Cast<UNiagaraStackItem>(StackEntry);
320     Если (AdditionalStackItem != nullptr)
322       Вызывает ItemsToToggle.Add(AdditionalStackItem)
327   Перебор — for(UNiagaraStackItem* CurrentStackItem : ItemsToToggle)
329     Вызывает CurrentStackItem->SetIsEnabled(bShouldBeEnabled)
```

<a id="sym-401019"></a>

## ToggleShouldDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 335 · function

```
void ToggleShouldDebugDraw(TWeakObjectPtr<UNiagaraStackItem> StackItemWeak)
```

AST · строки 335–364

```
337 Объявляет — TSet<UNiagaraStackModuleItem*> ItemsToToggle;
339 Объявляет — UNiagaraStackModuleItem* ModuleItem = Cast<UNiagaraStackModuleItem>(StackItemWeak.Get());
340 Если (ModuleItem != nullptr)
342   Вызывает ItemsToToggle.Add(ModuleItem)
343   Объявляет — bool bShouldBeEnabled = !ModuleItem->IsDebugDrawEnabled();
345   Объявляет — TArray<UNiagaraStackEntry*> StackEntries;
346   Вызывает ModuleItem->GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEntries(StackEntries)
348   Перебор — for(UNiagaraStackEntry* StackEntry : StackEntries)
350     Объявляет — UNiagaraStackModuleItem* AdditionalStackModuleItem = Cast<UNiagaraStackModuleItem>(StackEntry);
352     Если (AdditionalStackModuleItem != nullptr)
354       Вызывает ItemsToToggle.Add(AdditionalStackModuleItem)
359   Перебор — for(UNiagaraStackModuleItem* CurrentStackItem : ItemsToToggle)
361     Вызывает CurrentStackItem->SetDebugDrawEnabled(bShouldBeEnabled)
```

<a id="sym-401020"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 366 · function

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackItem & StackItem)
```

AST · строки 366–441

```
368 Если (StackItem.SupportsChangeEnabled())
370   Вызывает MenuBuilder.BeginSection("ItemActions", LOCTEXT("ItemActions", "Item Actions"))
372   Если (StackItem.SupportsChangeEnabled())
374     Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ToggleEnabledState, TWeakObjectPtr<UNiagaraStackItem>(&StackItem)), FCanExecuteAction(), FIsActionChecked::CreateUObject(&StackItem, &UNiagaraStackItem::GetIsEnabled));
377     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("IsEnabled", "Is Enabled"), LOCTEXT("ToggleEnabledToolTip", "Toggle enabled/disabled state"), FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check)
386   Если (UNiagaraStackModuleItem* ModuleItem = Cast<UNiagaraStackModuleItem>(&StackItem))
388     Если (ModuleItem->GetIsEnabled() == false)
390       Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().HideDisabledModules)
393     Если (ModuleItem->GetModuleNode().ContainsDebugSwitch())
395       Объявляет — FText TooltipText = FNiagaraEditorSharedTexts::DebugDrawUIActionBaseText;
397       Если (FVersionedNiagaraScriptData* ScriptData = ModuleItem->GetModuleNode().GetScriptData())
399         Если (ScriptData->DebugDrawMessage.IsEmpty() == false)
401           Записывает в TooltipText значение ScriptData->DebugDrawMessage
405       Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ToggleShouldDebugDraw, TWeakObjectPtr<UNiagaraStackItem>(&StackItem)), FCanExecuteAction(), FIsActionChecked::CreateUObject(ModuleItem, &UNiagaraStackModuleItem::IsDebugDrawEnabled));
408       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShouldDebugDraw", "Enable Debug Draw"), TooltipText, FSlateIcon(), Action, NAME_None, EUserInterfaceActionType::Check)
418   Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(&StackItem))
420     Объявляет — FUIAction UpAction(FExecuteAction::CreateUObject(RendererItem, &UNiagaraStackRendererItem::MoveRendererUp), FCanExecuteAction::CreateUObject(RendererItem, &UNiagaraStackRendererItem::CanMoveRendererUp));
422     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveRendererUp", "Move up"), LOCTEXT("MoveRendererUpToolTip", "Moves the renderer up, so it renders before other renderers with the same render order hint"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowUp"), UpAction)
428     Объявляет — FUIAction DownAction(FExecuteAction::CreateUObject(RendererItem, &UNiagaraStackRendererItem::MoveRendererDown), FCanExecuteAction::CreateUObject(RendererItem, &UNiagaraStackRendererItem::CanMoveRendererDown));
430     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveRendererDown", "Move down"), LOCTEXT("MoveRendererDownToolTip", "Moves the renderer down, so it renders after other renderers with the same render order hint"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.ArrowDown"), DownAction)
437   Вызывает MenuBuilder.EndSection()
438   Возвращает true
440 Возвращает false
```

<a id="sym-401021"></a>

## ShowInsertModuleMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 443 · function

```
void ShowInsertModuleMenu(TWeakObjectPtr<UNiagaraStackModuleItem> StackModuleItemWeak,int32 InsertOffset,TWeakPtr<SWidget> TargetWidgetWeak)
```

AST · строки 443–456

```
445 Объявляет — UNiagaraStackModuleItem* StackModuleItem = StackModuleItemWeak.Get();
446 Объявляет — TSharedPtr<SWidget> TargetWidget = TargetWidgetWeak.Pin();
447 Если (StackModuleItem != nullptr && TargetWidget.IsValid())
449   Объявляет — TSharedRef<SNiagaraStackItemGroupAddMenu> MenuContent = SNew(SNiagaraStackItemGroupAddMenu, nullptr, StackModuleItem->GetGroupAddUtilities(), StackModuleItem->GetModuleIndex() + InsertOffset);
450   Объявляет — FGeometry ThisGeometry = TargetWidget->GetCachedGeometry();
451   Объявляет — bool bAutoAdjustForDpiScale = false;
452   Объявляет — FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition(ThisGeometry.GetLayoutBoundingRect(), MenuContent->GetDesiredSize(), bAutoAdjustForDpiScale);
453   Вызывает FSlateApplication::Get().PushMenu(TargetWidget.ToSharedRef(), FWidgetPath(), MenuContent, MenuPosition, FPopupTransitionEffect::ContextMenu)
454   Вызывает FSlateApplication::Get().SetKeyboardFocus(MenuContent->GetFilterTextBox())
```

<a id="sym-401022"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 458 · function

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackModuleItem & StackModuleItem,TSharedRef<SWidget> TargetWidget)
```

AST · строки 458–481

```
460 Вызывает MenuBuilder.BeginSection("ModuleActions", LOCTEXT("ModuleActions", "Module Actions"))
464 Если (StackModuleItem.GetGroupAddUtilities() != nullptr)
466   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertModuleAbove", "Insert Above"), LOCTEXT("InsertModuleAboveToolTip", "Insert a new module above this module in the stack."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&ShowInsertModuleMenu, TWeakObjectPtr<UNiagaraStackModuleItem>(&StackModuleItem), 0, TWeakPtr<SWidget>(TargetWidget))))
472   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertModuleBelow", "Insert Below"), LOCTEXT("InsertModuleBelowToolTip", "Insert a new module below this module in the stack."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&ShowInsertModuleMenu, TWeakObjectPtr<UNiagaraStackModuleItem>(&StackModuleItem), 1, TWeakPtr<SWidget>(TargetWidget))))
479 Вызывает MenuBuilder.EndSection()
480 Возвращает true
```

<a id="sym-401023"></a>

## ShowInsertSimulationStageMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 483 · function

```
void ShowInsertSimulationStageMenu(TWeakObjectPtr<UNiagaraStackSimulationStageGroup> StackSimulationStageGroupWeak,int32 InsertOffset,TWeakPtr<SWidget> TargetWidgetWeak)
```

AST · строки 483–496

```
485 Объявляет — UNiagaraStackSimulationStageGroup* StackSimulationStageGroup = StackSimulationStageGroupWeak.Get();
486 Объявляет — TSharedPtr<SWidget> TargetWidget = TargetWidgetWeak.Pin();
487 Если (StackSimulationStageGroup != nullptr && TargetWidget.IsValid())
489   Объявляет — TSharedRef<SNiagaraStackItemGroupAddMenu> MenuContent = SNew(SNiagaraStackItemGroupAddMenu, nullptr, StackSimulationStageGroup->GetEmitterStageAddUtilities(), StackSimulationStageGroup->GetStageIndex() + InsertOffset);
490   Объявляет — FGeometry ThisGeometry = TargetWidget->GetCachedGeometry();
491   Объявляет — bool bAutoAdjustForDpiScale = false;
492   Объявляет — FVector2D MenuPosition = FSlateApplication::Get().CalculatePopupWindowPosition(ThisGeometry.GetLayoutBoundingRect(), MenuContent->GetDesiredSize(), bAutoAdjustForDpiScale);
493   Вызывает FSlateApplication::Get().PushMenu(TargetWidget.ToSharedRef(), FWidgetPath(), MenuContent, MenuPosition, FPopupTransitionEffect::ContextMenu)
494   Вызывает FSlateApplication::Get().SetKeyboardFocus(MenuContent->GetFilterTextBox())
```

<a id="sym-401024"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 498 · function

```
void FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackSimulationStageGroup * StackSimulationStageGroup,TSharedRef<SWidget> TargetWidget)
```

AST · строки 498–515

```
500 Вызывает MenuBuilder.BeginSection("SimulationStageActions", LOCTEXT("SimulationStageActions", "Simulation Stage Actions"))
502 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertSimulationStageAbove", "Insert Above"), LOCTEXT("InsertSimulationStageAboveToolTip", "Insert a new simulation stage above this stage in the stack."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&ShowInsertSimulationStageMenu, TWeakObjectPtr<UNiagaraStackSimulationStageGroup>(StackSimulationStageGroup), 0, TWeakPtr<SWidget>(TargetWidget))))
508 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InsertSimulationStageBelow", "Insert Below"), LOCTEXT("InsertSimulationStageBelowToolTip", "Insert a new simulation stage below this stage in the stack."), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&ShowInsertSimulationStageMenu, TWeakObjectPtr<UNiagaraStackSimulationStageGroup>(StackSimulationStageGroup), 1, TWeakPtr<SWidget>(TargetWidget))))
514 Вызывает MenuBuilder.EndSection()
```

<a id="sym-401025"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 517 · function

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackEntry & StackEntry)
```

AST · строки 517–577

```
519 Если (StackEntry.SupportsStackNotes())
521   Вызывает MenuBuilder.BeginSection("NoteActions", LOCTEXT("NoteActions", "Note Actions"))
523   Если (StackEntry.HasStackNoteData() == false)
525     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddNote", "Add Note"), LOCTEXT("AddNoteTooltip", "Add a note to this row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Comment"), FUIAction(FExecuteAction::CreateUObject(&StackEntry, &UNiagaraStackEntry::AddStackNote)) )
532   Иначе
534     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleInlineNote", "Toggle Inline Note Display"), LOCTEXT("ToggleInlineNoteTooltip", "Toggle the inline display for this row's note.\nAn inlined note will show up in the row itself, saving on space"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Comment"), FUIAction(FExecuteAction::CreateUObject(&StackEntry, &UNiagaraStackEntry::ToggleStackNoteInlineDisplay)) )
541     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CopyNote", "Copy Note"), LOCTEXT("CopyNoteTooltip", "Copy the note of this row"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Copy"), FUIAction(FExecuteAction::CreateUObject(&StackEntry, &UNiagaraStackEntry::CopyStackNote)) )
549   Если (const UNiagaraClipboardContent* ClipboardContent = FNiagaraEditorModule::Get().GetClipboard().GetClipboardContent())
551     Если (ClipboardContent->StackNote.IsValid())
553       Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PasteNote", "Paste Note"), LOCTEXT("TPasteNoteTooltip", "Paste the note copied in the clipboard"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Paste"), FUIAction(FExecuteAction::CreateUObject(&StackEntry, &UNiagaraStackEntry::PasteStackNote)) )
562   Если (StackEntry.HasStackNoteData())
564     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteNote", "Delete Note"), LOCTEXT("DeleteNoteTooltip", "Delete this row's note"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateUObject(&StackEntry, &UNiagaraStackEntry::DeleteStackNoteData)) )
572   Вызывает MenuBuilder.EndSection()
573   Возвращает true
576 Возвращает false
```

<a id="sym-401026"></a>

## FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 579 · function

```
TSharedRef<FDragDropOperation> FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries(const TArray<UNiagaraStackEntry * > & DraggedEntries)
```

AST · строки 579–592

```
581 Объявляет — TSharedRef<FNiagaraStackEntryDragDropOp> DragDropOp = MakeShared<FNiagaraStackEntryDragDropOp>(DraggedEntries);
582 Записывает в DragDropOp->CurrentHoverText значение DraggedEntries.Num() == 1 ? DraggedEntries[0]->GetDisplayName() : FText::Format(LOCTEXT("MultipleEntryDragFormat", "{0} (and {1} others)"), DraggedEntries[0]->GetDisplayName(), FText::AsNumber(DraggedEntries.Num() - 1))
585 Записывает в DragDropOp->CurrentIconBrush значение FNiagaraEditorWidgetsStyle::Get().GetBrush( GetIconNameForExecutionSubcategory(DraggedEntries[0]->GetExecutionSubcategoryName(), true))
587 Записывает в DragDropOp->CurrentIconColorAndOpacity значение FNiagaraEditorWidgetsStyle::Get().GetColor( GetIconColorNameForExecutionCategory(DraggedEntries[0]->GetExecutionCategoryName()))
589 Вызывает DragDropOp->SetupDefaults()
590 Вызывает DragDropOp->Construct()
591 Возвращает DragDropOp
```

<a id="sym-401027"></a>

## FNiagaraStackEditorWidgetsUtilities::HandleDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 594 · function

```
void FNiagaraStackEditorWidgetsUtilities::HandleDragLeave(const FDragDropEvent & InDragDropEvent)
```

AST · строки 594–604

```
596 Если (InDragDropEvent.GetOperation().IsValid())
598   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = InDragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
599   Если (DecoratedDragDropOp.IsValid())
601     Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
```

<a id="sym-401028"></a>

## FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 606 · function

```
TOptional<EItemDropZone> FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry,UNiagaraStackEntry::EDropOptions DropOptions)
```

AST · строки 606–649

```
608 Объявляет — TOptional<EItemDropZone> DropZone;
609 Если (InDragDropEvent.GetOperation().IsValid())
611   Объявляет — TSharedPtr<FDecoratedDragDropOp> DecoratedDragDropOp = InDragDropEvent.GetOperationAs<FDecoratedDragDropOp>();
612   Если (DecoratedDragDropOp.IsValid())
614     Вызывает DecoratedDragDropOp->ResetToDefaultToolTip()
617   Объявляет — UNiagaraStackEntry::EDragOptions DragOptions = UNiagaraStackEntry::EDragOptions::None;
618   Если (InDragDropEvent.IsAltDown() && InDragDropEvent.IsShiftDown() == false && InDragDropEvent.IsControlDown() == false && InDragDropEvent.IsCommandDown() == false)
623     Записывает в DragOptions значение UNiagaraStackEntry::EDragOptions::Copy
626   Объявляет — TOptional<UNiagaraStackEntry::FDropRequestResponse> Response = InTargetEntry->CanDrop(UNiagaraStackEntry::FDropRequest(InDragDropEvent.GetOperation().ToSharedRef(), InDropZone, DragOptions, DropOptions));
627   Если (Response.IsSet())
629     Если (DecoratedDragDropOp.IsValid() && Response.GetValue().DropMessage.IsEmptyOrWhitespace() == false)
631       Записывает в DecoratedDragDropOp->CurrentHoverText значение Response.GetValue().DropMessage
634     Если (Response.GetValue().DropZone.IsSet())
636       Записывает в DropZone значение Response.GetValue().DropZone.GetValue()
638     Иначе
640       Если (DecoratedDragDropOp.IsValid())
642         Записывает в DecoratedDragDropOp->CurrentIconBrush значение FAppStyle::GetBrush("Icons.Error")
643         Записывает в DecoratedDragDropOp->CurrentIconColorAndOpacity значение FLinearColor::White
648 Возвращает DropZone
```

<a id="sym-401029"></a>

## FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 651 · function

```
bool FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry,UNiagaraStackEntry::EDropOptions DropOptions)
```

AST · строки 651–670

```
653 Объявляет — bool bHandled = false;
654 Если (InDragDropEvent.GetOperation().IsValid())
656   Объявляет — UNiagaraStackEntry::EDragOptions DragOptions = UNiagaraStackEntry::EDragOptions::None;
657   Если (InDragDropEvent.IsAltDown() && InDragDropEvent.IsShiftDown() == false && InDragDropEvent.IsControlDown() == false && InDragDropEvent.IsCommandDown() == false)
662     Записывает в DragOptions значение UNiagaraStackEntry::EDragOptions::Copy
665   Объявляет — UNiagaraStackEntry::FDropRequest DropRequest(InDragDropEvent.GetOperation().ToSharedRef(), InDropZone, DragOptions, DropOptions);
666   Записывает в bHandled значение ensureMsgf(InTargetEntry->Drop(DropRequest).IsSet(), TEXT("Failed to drop stack entry when it was requested"))
669 Возвращает bHandled
```

<a id="sym-401030"></a>

## FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.cpp, строка 672 · function

```
FString FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug(UNiagaraStackEntry * StackEntry)
```

AST с фрагментами · строки 672–675

```
674 Возвращает FString::Printf(TEXT("0x%08" UPTRINT_x_FMT " - %s - %s"), (UPTRINT)StackEntry, *StackEntry->GetClass()->GetName(), *StackEntry->GetDisplayName().ToString())
```

<a id="sym-401031"></a>

## FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 20 · prototype

```
FName FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(FName ExecutionCategoryName)
```

[Разбор связанной реализации](symbols-0402.md#sym-401007)

<a id="sym-401032"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 22 · prototype

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(FName ExecutionSubcategoryName,bool bIsHighlighted)
```

[Разбор связанной реализации](symbols-0402.md#sym-401008)

<a id="sym-401033"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 24 · prototype

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(FName ExecutionCategoryName)
```

[Разбор связанной реализации](symbols-0402.md#sym-401009)

<a id="sym-401034"></a>

## FNiagaraStackEditorWidgetsUtilities::GetAddItemButtonStyleNameForExecutionCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 26 · prototype

```
FName FNiagaraStackEditorWidgetsUtilities::GetAddItemButtonStyleNameForExecutionCategory(FName ExecutionCategoryName)
```

[Разбор связанной реализации](symbols-0402.md#sym-401010)

<a id="sym-401035"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 28 · prototype

```
FText FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

[Разбор связанной реализации](symbols-0402.md#sym-401011)

<a id="sym-401036"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 30 · prototype

```
FText FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

[Разбор связанной реализации](symbols-0402.md#sym-401012)

<a id="sym-401037"></a>

## FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 32 · prototype

```
FName FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode InputValueMode)
```

[Разбор связанной реализации](symbols-0402.md#sym-401013)

<a id="sym-401038"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 34 · prototype

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackEntry & StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401016)

<a id="sym-401039"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 36 · prototype

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackItem & StackItem)
```

[Разбор связанной реализации](symbols-0402.md#sym-401020)

<a id="sym-401040"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 38 · prototype

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackModuleItem & StackItem,TSharedRef<SWidget> TargetWidget)
```

[Разбор связанной реализации](symbols-0402.md#sym-401022)

<a id="sym-401041"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 40 · prototype

```
void FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackSimulationStageGroup * SimulationStageGroup,TSharedRef<SWidget> TagetWidget)
```

[Разбор связанной реализации](symbols-0402.md#sym-401024)

<a id="sym-401042"></a>

## FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 42 · prototype

```
bool FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions(FMenuBuilder & MenuBuilder,UNiagaraStackEntry & StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401025)

<a id="sym-401043"></a>

## FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 44 · prototype

```
TSharedRef<FDragDropOperation> FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries(const TArray<UNiagaraStackEntry * > & DraggedEntries)
```

[Разбор связанной реализации](symbols-0402.md#sym-401026)

<a id="sym-401044"></a>

## FNiagaraStackEditorWidgetsUtilities::HandleDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 46 · prototype

```
void FNiagaraStackEditorWidgetsUtilities::HandleDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401027)

<a id="sym-401045"></a>

## FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 48 · prototype

```
TOptional<EItemDropZone> FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry,UNiagaraStackEntry::EDropOptions DropOptions)
```

[Разбор связанной реализации](symbols-0402.md#sym-401028)

<a id="sym-401046"></a>

## FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 50 · prototype

```
bool FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry,UNiagaraStackEntry::EDropOptions DropOptions)
```

[Разбор связанной реализации](symbols-0402.md#sym-401029)

<a id="sym-401047"></a>

## FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraEditorWidgetsUtilities.h, строка 52 · prototype

```
FString FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401030)

<a id="sym-401048"></a>

## FNiagaraOverviewGraphNodeFactory::CreateNodeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraOverviewGraphNodeFactory.cpp, строка 7 · function

```
TSharedPtr<SGraphNode> FNiagaraOverviewGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

AST · строки 7–18

```
9 Объявляет — UNiagaraOverviewNode* OverviewNode = Cast<UNiagaraOverviewNode>(InNode);
10 Если (OverviewNode != nullptr)
12   Возвращает SNew(SNiagaraOverviewStackNode, OverviewNode)
14 Иначе
16   Возвращает FGraphNodeFactory::CreateNodeWidget(InNode)
```

<a id="sym-401049"></a>

## FNiagaraOverviewGraphNodeFactory::CreateNodeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraOverviewGraphNodeFactory.h, строка 13 · prototype

```
TSharedPtr<SGraphNode> FNiagaraOverviewGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0402.md#sym-401048)

<a id="sym-401050"></a>

## FNiagaraScratchPadCommandContext::FNiagaraScratchPadCommandContext

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 19 · function

```
FNiagaraScratchPadCommandContext::FNiagaraScratchPadCommandContext(UNiagaraScratchPadViewModel * InScratchPadViewModel)
```

AST · строки 19–25

```
20 Инициализирует — : Commands(MakeShared<FUICommandList>()) , bCommandsAreSetup(false) , bProcessingCommandBindings(false) , ScratchPadViewModel(InScratchPadViewModel)
24 Пустое тело функции.
```

<a id="sym-401051"></a>

## FNiagaraScratchPadCommandContext::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 27 · function

```
TSharedRef<FUICommandList> FNiagaraScratchPadCommandContext::GetCommands()
```

AST · строки 27–35

```
29 Если (bCommandsAreSetup == false)
31   Вызывает SetupCommands()
32   Записывает в bCommandsAreSetup значение true
34 Возвращает Commands
```

<a id="sym-401052"></a>

## FNiagaraScratchPadCommandContext::ProcessCommandBindings

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 37 · function

```
bool FNiagaraScratchPadCommandContext::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

AST · строки 37–41

```
39 Объявляет — TGuardValue<bool> ProcessingGuard(bProcessingCommandBindings, true);
40 Возвращает GetCommands()->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-401053"></a>

## FNiagaraScratchPadCommandContext::AddMenuItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 43 · function

```
void FNiagaraScratchPadCommandContext::AddMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 43–72

```
45 Вызывает MenuBuilder.BeginSection("ScriptEdit", LOCTEXT("ScriptEditActions", "Edit"))
47 Объявляет — TAttribute<FText> CanRenameToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScratchPadCommandContext::GetCanRenameSelectedScriptToolTip));
48 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, TAttribute<FText>(), CanRenameToolTip)
50 Объявляет — TAttribute<FText> CanCutToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScratchPadCommandContext::GetCanCutSelectedScriptsToolTip));
51 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut, NAME_None, TAttribute<FText>(), CanCutToolTip)
53 Объявляет — TAttribute<FText> CanCopyToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScratchPadCommandContext::GetCanCopySelectedScriptsToolTip));
54 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, TAttribute<FText>(), CanCopyToolTip)
56 Объявляет — TAttribute<FText> CanPasteToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScratchPadCommandContext::GetCanPasteSelectedScriptsToolTip));
57 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None, TAttribute<FText>(), CanPasteToolTip)
59 Объявляет — TAttribute<FText> CanDeleteToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraScratchPadCommandContext::GetCanDeleteSelectedScriptsToolTip));
60 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, TAttribute<FText>(), CanDeleteToolTip)
62 Вызывает MenuBuilder.EndSection()
64 Вызывает MenuBuilder.BeginSection("Script", LOCTEXT("ScriptActions", "Script"))
66 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorModule::Get().Commands().Apply, NAME_None, LOCTEXT("ApplyChangesLabel", "Apply Changes"))
67 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorModule::Get().Commands().Discard, NAME_None, LOCTEXT("DiscardChangesLabel", "Discard Changes"))
68 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorModule::Get().Commands().SelectNextUsage, NAME_None, TAttribute<FText>(), LOCTEXT("SelectNextToolTip", "Select the next usage of this script in the selection stack."))
69 Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorModule::Get().Commands().CreateAssetFromSelection)
71 Вызывает MenuBuilder.EndSection()
```

<a id="sym-401054"></a>

## FNiagaraScratchPadCommandContext::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 74 · function

```
void FNiagaraScratchPadCommandContext::SetupCommands()
```

AST · строки 74–103

```
76 Вызывает Commands->MapAction(FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::RenameSelectedScript), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanRenameSelectedScript)))
79 Вызывает Commands->MapAction(FGenericCommands::Get().Cut, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CutSelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanCutSelectedScripts)))
82 Вызывает Commands->MapAction(FGenericCommands::Get().Copy, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CopySelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanCopySelectedScripts)))
85 Вызывает Commands->MapAction(FGenericCommands::Get().Paste, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::PasteSelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanPasteSelectedScripts)))
88 Вызывает Commands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::DeleteSelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanDeleteSelectedScripts)))
91 Вызывает Commands->MapAction(FNiagaraEditorModule::Get().Commands().Apply, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::ApplyChangesToSelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanApplyChangesToSelectedScripts)))
94 Вызывает Commands->MapAction(FNiagaraEditorModule::Get().Commands().Discard, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::DiscardChangesFromSelectedScripts), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanDiscardChangesFromSelectedScripts)))
97 Вызывает Commands->MapAction(FNiagaraEditorModule::Get().Commands().SelectNextUsage, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::SelectNextUsageForSelectedScript), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanSelectNextUsageForSelectedScript)))
100 Вызывает Commands->MapAction(FNiagaraEditorModule::Get().Commands().CreateAssetFromSelection, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CreateAssetFromSelectedScript), FCanExecuteAction::CreateSP(this, &FNiagaraScratchPadCommandContext::CanCreateAssetFromSelectedScript)))
```

<a id="sym-401055"></a>

## FNiagaraScratchPadCommandContext::RenameSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 105 · function

```
void FNiagaraScratchPadCommandContext::RenameSelectedScript() const
```

AST · строки 105–108

```
107 Вызывает ScratchPadViewModel->GetActiveScriptViewModel()->SetIsPendingRename(true)
```

<a id="sym-401056"></a>

## FNiagaraScratchPadCommandContext::CanRenameSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 110 · function

```
bool FNiagaraScratchPadCommandContext::CanRenameSelectedScript() const
```

AST · строки 110–113

```
112 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid()
```

<a id="sym-401057"></a>

## FNiagaraScratchPadCommandContext::GetCanRenameSelectedScriptToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 115 · function

```
FText FNiagaraScratchPadCommandContext::GetCanRenameSelectedScriptToolTip() const
```

Возвращает результат LOCTEXT с аргументами "RenameToolTip", "Rename the selected scratch pad script". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает LOCTEXT("RenameToolTip", "Rename the selected scratch pad script")
```

<a id="sym-401058"></a>

## FNiagaraScratchPadCommandContext::CanCutSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 120 · function

```
bool FNiagaraScratchPadCommandContext::CanCutSelectedScripts() const
```

AST · строки 120–123

```
122 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid()
```

<a id="sym-401059"></a>

## FNiagaraScratchPadCommandContext::GetCanCutSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 125 · function

```
FText FNiagaraScratchPadCommandContext::GetCanCutSelectedScriptsToolTip() const
```

Возвращает результат LOCTEXT с аргументами "CutToolTip", "Cut the selected scratch pad script.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает LOCTEXT("CutToolTip", "Cut the selected scratch pad script.")
```

<a id="sym-401060"></a>

## FNiagaraScratchPadCommandContext::CutSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 130 · function

```
void FNiagaraScratchPadCommandContext::CutSelectedScripts() const
```

AST · строки 130–138

```
132 Если (CanCutSelectedScripts())
134   Объявляет — FScopedTransaction Transaction(LOCTEXT("CutScratchPadScriptTransaction", "Cut the selected scratch pad script to the system clipboard."));
135   Вызывает ScratchPadViewModel->CopyActiveScript()
136   Вызывает ScratchPadViewModel->DeleteActiveScript()
```

<a id="sym-401061"></a>

## FNiagaraScratchPadCommandContext::CanCopySelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 140 · function

```
bool FNiagaraScratchPadCommandContext::CanCopySelectedScripts() const
```

AST · строки 140–143

```
142 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid()
```

<a id="sym-401062"></a>

## FNiagaraScratchPadCommandContext::GetCanCopySelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 145 · function

```
FText FNiagaraScratchPadCommandContext::GetCanCopySelectedScriptsToolTip() const
```

Возвращает результат LOCTEXT с аргументами "CopyToolTip", "Copy the selected scratch pad script to the system clipboard.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает LOCTEXT("CopyToolTip", "Copy the selected scratch pad script to the system clipboard.")
```

<a id="sym-401063"></a>

## FNiagaraScratchPadCommandContext::CopySelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 150 · function

```
void FNiagaraScratchPadCommandContext::CopySelectedScripts() const
```

Передаёт управление ScratchPadViewModel->CopyActiveScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает ScratchPadViewModel->CopyActiveScript()
```

<a id="sym-401064"></a>

## FNiagaraScratchPadCommandContext::CanPasteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 155 · function

```
bool FNiagaraScratchPadCommandContext::CanPasteSelectedScripts() const
```

Возвращает результат ScratchPadViewModel->CanPasteScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает ScratchPadViewModel->CanPasteScript()
```

<a id="sym-401065"></a>

## FNiagaraScratchPadCommandContext::GetCanPasteSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 160 · function

```
FText FNiagaraScratchPadCommandContext::GetCanPasteSelectedScriptsToolTip() const
```

AST · строки 160–163

```
162 Возвращает LOCTEXT("PasteToolTip", "Paste a scratch pad script from the system clipboard.")
162 Операция — ;
```

<a id="sym-401066"></a>

## FNiagaraScratchPadCommandContext::PasteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 165 · function

```
void FNiagaraScratchPadCommandContext::PasteSelectedScripts() const
```

Передаёт управление ScratchPadViewModel->PasteScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает ScratchPadViewModel->PasteScript()
```

<a id="sym-401067"></a>

## FNiagaraScratchPadCommandContext::CanDeleteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 170 · function

```
bool FNiagaraScratchPadCommandContext::CanDeleteSelectedScripts() const
```

AST · строки 170–173

```
172 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid()
```

<a id="sym-401068"></a>

## FNiagaraScratchPadCommandContext::GetCanDeleteSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 175 · function

```
FText FNiagaraScratchPadCommandContext::GetCanDeleteSelectedScriptsToolTip() const
```

Возвращает результат LOCTEXT с аргументами "DeleteScriptMessage", "Delete this script and reset references to it.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("DeleteScriptMessage", "Delete this script and reset references to it.")
```

<a id="sym-401069"></a>

## FNiagaraScratchPadCommandContext::DeleteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 180 · function

```
void FNiagaraScratchPadCommandContext::DeleteSelectedScripts() const
```

Передаёт управление ScratchPadViewModel->DeleteActiveScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает ScratchPadViewModel->DeleteActiveScript()
```

<a id="sym-401070"></a>

## FNiagaraScratchPadCommandContext::CanApplyChangesToSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 185 · function

```
bool FNiagaraScratchPadCommandContext::CanApplyChangesToSelectedScripts() const
```

AST · строки 185–188

```
187 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid() && ScratchPadViewModel->GetActiveScriptViewModel()->HasUnappliedChanges()
```

<a id="sym-401071"></a>

## FNiagaraScratchPadCommandContext::ApplyChangesToSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 190 · function

```
void FNiagaraScratchPadCommandContext::ApplyChangesToSelectedScripts() const
```

AST · строки 190–196

```
192 Если (CanApplyChangesToSelectedScripts())
194   Вызывает ScratchPadViewModel->GetActiveScriptViewModel()->ApplyChanges()
```

<a id="sym-401072"></a>

## FNiagaraScratchPadCommandContext::CanDiscardChangesFromSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 198 · function

```
bool FNiagaraScratchPadCommandContext::CanDiscardChangesFromSelectedScripts() const
```

AST · строки 198–201

```
200 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid() && ScratchPadViewModel->GetActiveScriptViewModel()->HasUnappliedChanges()
```

<a id="sym-401073"></a>

## FNiagaraScratchPadCommandContext::DiscardChangesFromSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 203 · function

```
void FNiagaraScratchPadCommandContext::DiscardChangesFromSelectedScripts() const
```

AST · строки 203–209

```
205 Если (CanDiscardChangesFromSelectedScripts())
207   Вызывает ScratchPadViewModel->GetActiveScriptViewModel()->DiscardChanges()
```

<a id="sym-401074"></a>

## FNiagaraScratchPadCommandContext::CanSelectNextUsageForSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 211 · function

```
bool FNiagaraScratchPadCommandContext::CanSelectNextUsageForSelectedScript() const
```

Возвращает результат ScratchPadViewModel->CanSelectNextUsageForActiveScript без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает ScratchPadViewModel->CanSelectNextUsageForActiveScript()
```

<a id="sym-401075"></a>

## FNiagaraScratchPadCommandContext::SelectNextUsageForSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 216 · function

```
void FNiagaraScratchPadCommandContext::SelectNextUsageForSelectedScript() const
```

Передаёт управление ScratchPadViewModel->SelectNextUsageForActiveScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 216–219

```
218 Вызывает ScratchPadViewModel->SelectNextUsageForActiveScript()
```

<a id="sym-401076"></a>

## FNiagaraScratchPadCommandContext::CanCreateAssetFromSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 221 · function

```
bool FNiagaraScratchPadCommandContext::CanCreateAssetFromSelectedScript() const
```

AST · строки 221–224

```
223 Возвращает ScratchPadViewModel->GetActiveScriptViewModel().IsValid()
```

<a id="sym-401077"></a>

## FNiagaraScratchPadCommandContext::CreateAssetFromSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.cpp, строка 226 · function

```
void FNiagaraScratchPadCommandContext::CreateAssetFromSelectedScript() const
```

Передаёт управление ScratchPadViewModel->CreateAssetFromActiveScript без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает ScratchPadViewModel->CreateAssetFromActiveScript()
```

<a id="sym-401078"></a>

## FNiagaraScratchPadCommandContext::FNiagaraScratchPadCommandContext

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 15 · prototype

```
FNiagaraScratchPadCommandContext::FNiagaraScratchPadCommandContext(UNiagaraScratchPadViewModel * InScratchPadViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401050)

<a id="sym-401079"></a>

## FNiagaraScratchPadCommandContext::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 17 · prototype

```
TSharedRef<FUICommandList> FNiagaraScratchPadCommandContext::GetCommands()
```

[Разбор связанной реализации](symbols-0402.md#sym-401051)

<a id="sym-401080"></a>

## FNiagaraScratchPadCommandContext::ProcessCommandBindings

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 19 · prototype

```
bool FNiagaraScratchPadCommandContext::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401052)

<a id="sym-401081"></a>

## FNiagaraScratchPadCommandContext::AddMenuItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 21 · prototype

```
void FNiagaraScratchPadCommandContext::AddMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0402.md#sym-401053)

<a id="sym-401082"></a>

## FNiagaraScratchPadCommandContext::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 24 · prototype

```
void FNiagaraScratchPadCommandContext::SetupCommands()
```

[Разбор связанной реализации](symbols-0402.md#sym-401054)

<a id="sym-401083"></a>

## FNiagaraScratchPadCommandContext::RenameSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 26 · prototype

```
void FNiagaraScratchPadCommandContext::RenameSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401055)

<a id="sym-401084"></a>

## FNiagaraScratchPadCommandContext::CanRenameSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 28 · prototype

```
bool FNiagaraScratchPadCommandContext::CanRenameSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401056)

<a id="sym-401085"></a>

## FNiagaraScratchPadCommandContext::GetCanRenameSelectedScriptToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 30 · prototype

```
FText FNiagaraScratchPadCommandContext::GetCanRenameSelectedScriptToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401057)

<a id="sym-401086"></a>

## FNiagaraScratchPadCommandContext::CanCutSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 32 · prototype

```
bool FNiagaraScratchPadCommandContext::CanCutSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401058)

<a id="sym-401087"></a>

## FNiagaraScratchPadCommandContext::GetCanCutSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 34 · prototype

```
FText FNiagaraScratchPadCommandContext::GetCanCutSelectedScriptsToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401059)

<a id="sym-401088"></a>

## FNiagaraScratchPadCommandContext::CutSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 36 · prototype

```
void FNiagaraScratchPadCommandContext::CutSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401060)

<a id="sym-401089"></a>

## FNiagaraScratchPadCommandContext::CanCopySelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 38 · prototype

```
bool FNiagaraScratchPadCommandContext::CanCopySelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401061)

<a id="sym-401090"></a>

## FNiagaraScratchPadCommandContext::GetCanCopySelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 40 · prototype

```
FText FNiagaraScratchPadCommandContext::GetCanCopySelectedScriptsToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401062)

<a id="sym-401091"></a>

## FNiagaraScratchPadCommandContext::CopySelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 42 · prototype

```
void FNiagaraScratchPadCommandContext::CopySelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401063)

<a id="sym-401092"></a>

## FNiagaraScratchPadCommandContext::CanPasteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 44 · prototype

```
bool FNiagaraScratchPadCommandContext::CanPasteSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401064)

<a id="sym-401093"></a>

## FNiagaraScratchPadCommandContext::GetCanPasteSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 46 · prototype

```
FText FNiagaraScratchPadCommandContext::GetCanPasteSelectedScriptsToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401065)

<a id="sym-401094"></a>

## FNiagaraScratchPadCommandContext::PasteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 48 · prototype

```
void FNiagaraScratchPadCommandContext::PasteSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401066)

<a id="sym-401095"></a>

## FNiagaraScratchPadCommandContext::CanDeleteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 50 · prototype

```
bool FNiagaraScratchPadCommandContext::CanDeleteSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401067)

<a id="sym-401096"></a>

## FNiagaraScratchPadCommandContext::GetCanDeleteSelectedScriptsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 52 · prototype

```
FText FNiagaraScratchPadCommandContext::GetCanDeleteSelectedScriptsToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401068)

<a id="sym-401097"></a>

## FNiagaraScratchPadCommandContext::DeleteSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 54 · prototype

```
void FNiagaraScratchPadCommandContext::DeleteSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401069)

<a id="sym-401098"></a>

## FNiagaraScratchPadCommandContext::CanApplyChangesToSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 56 · prototype

```
bool FNiagaraScratchPadCommandContext::CanApplyChangesToSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401070)

<a id="sym-401099"></a>

## FNiagaraScratchPadCommandContext::ApplyChangesToSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 58 · prototype

```
void FNiagaraScratchPadCommandContext::ApplyChangesToSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401071)

<a id="sym-401100"></a>

## FNiagaraScratchPadCommandContext::CanDiscardChangesFromSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 60 · prototype

```
bool FNiagaraScratchPadCommandContext::CanDiscardChangesFromSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401072)

<a id="sym-401101"></a>

## FNiagaraScratchPadCommandContext::DiscardChangesFromSelectedScripts

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 62 · prototype

```
void FNiagaraScratchPadCommandContext::DiscardChangesFromSelectedScripts() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401073)

<a id="sym-401102"></a>

## FNiagaraScratchPadCommandContext::CanSelectNextUsageForSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 64 · prototype

```
bool FNiagaraScratchPadCommandContext::CanSelectNextUsageForSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401074)

<a id="sym-401103"></a>

## FNiagaraScratchPadCommandContext::SelectNextUsageForSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 66 · prototype

```
void FNiagaraScratchPadCommandContext::SelectNextUsageForSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401075)

<a id="sym-401104"></a>

## FNiagaraScratchPadCommandContext::CanCreateAssetFromSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 68 · prototype

```
bool FNiagaraScratchPadCommandContext::CanCreateAssetFromSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401076)

<a id="sym-401105"></a>

## FNiagaraScratchPadCommandContext::CreateAssetFromSelectedScript

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraScratchPadCommandContext.h, строка 70 · prototype

```
void FNiagaraScratchPadCommandContext::CreateAssetFromSelectedScript() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401077)

<a id="sym-401106"></a>

## FNiagaraStackCommandContext::FNiagaraStackCommandContext

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 22 · function

```
FNiagaraStackCommandContext::FNiagaraStackCommandContext()
```

AST · строки 22–27

```
23 Инициализирует — : Commands(MakeShared<FUICommandList>()) , bCommandsAreSetup(false) , bProcessingCommandBindings(false)
26 Пустое тело функции.
```

<a id="sym-401107"></a>

## FNiagaraStackCommandContext::SetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 29 · function

```
void FNiagaraStackCommandContext::SetSelectedEntries(const TArray<UNiagaraStackEntry * > InSelectedEntries)
```

Выполняет присваивание SelectedEntries из InSelectedEntries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в SelectedEntries значение InSelectedEntries
```

<a id="sym-401108"></a>

## FNiagaraStackCommandContext::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 34 · function

```
TSharedRef<FUICommandList> FNiagaraStackCommandContext::GetCommands()
```

AST · строки 34–42

```
36 Если (bCommandsAreSetup == false)
38   Вызывает SetupCommands()
39   Записывает в bCommandsAreSetup значение true
41 Возвращает Commands
```

<a id="sym-401109"></a>

## FNiagaraStackCommandContext::ProcessCommandBindings

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 44 · function

```
bool FNiagaraStackCommandContext::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

AST · строки 44–48

```
46 Объявляет — TGuardValue<bool> ProcessingGuard(bProcessingCommandBindings, true);
47 Возвращает GetCommands()->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-401110"></a>

## FNiagaraStackCommandContext::AddEditMenuItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 50 · function

```
bool FNiagaraStackCommandContext::AddEditMenuItems(FMenuBuilder & MenuBuilder)
```

AST · строки 50–91

```
52 Объявляет — bool bSupportsCut = SelectedEntries.ContainsByPredicate([](const UNiagaraStackEntry* SelectedEntry) { return SelectedEntry->SupportsCut(); });
53 Объявляет — bool bSupportsCopy = SelectedEntries.ContainsByPredicate([](const UNiagaraStackEntry* SelectedEntry) { return SelectedEntry->SupportsCopy(); });
54 Объявляет — bool bSupportsPaste = SelectedEntries.ContainsByPredicate([](const UNiagaraStackEntry* SelectedEntry) { return SelectedEntry->SupportsPaste(); });
55 Объявляет — bool bSupportsDelete = SelectedEntries.ContainsByPredicate([](const UNiagaraStackEntry* SelectedEntry) { return SelectedEntry->SupportsDelete(); });
56 Объявляет — bool bSupportsRename = SelectedEntries.ContainsByPredicate([](const UNiagaraStackEntry* SelectedEntry) { return SelectedEntry->SupportsRename(); });
57 Если (bSupportsCut || bSupportsCopy || bSupportsPaste || bSupportsDelete || bSupportsRename)
59   Вызывает MenuBuilder.BeginSection("EntryEdit", LOCTEXT("EntryEditActions", "Edit"))
61   Если (bSupportsCut)
63     Объявляет — TAttribute<FText> CanCutToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraStackCommandContext::GetCanCutSelectedEntriesToolTip));
64     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut, NAME_None, TAttribute<FText>(), CanCutToolTip)
66   Если (bSupportsCopy)
68     Объявляет — TAttribute<FText> CanCopyToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraStackCommandContext::GetCanCopySelectedEntriesToolTip));
69     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy, NAME_None, TAttribute<FText>(), CanCopyToolTip)
71   Если (bSupportsPaste)
73     Объявляет — TAttribute<FText> CanPasteToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraStackCommandContext::GetCanPasteSelectedEntriesToolTip));
74     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste, NAME_None, TAttribute<FText>(), CanPasteToolTip)
76   Если (bSupportsDelete)
78     Объявляет — TAttribute<FText> CanDeleteToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraStackCommandContext::GetCanDeleteSelectedEntriesToolTip));
79     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, TAttribute<FText>(), CanDeleteToolTip)
81   Если (bSupportsRename)
83     Объявляет — TAttribute<FText> CanRenameToolTip = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FNiagaraStackCommandContext::GetCanRenameSelectedEntriesToolTip));
84     Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, TAttribute<FText>(), CanRenameToolTip)
87   Вызывает MenuBuilder.EndSection()
88   Возвращает true
90 Возвращает false
```

<a id="sym-401111"></a>

## FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 52 · function

```
FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0102(const UNiagaraStackEntry* SelectedEntry)
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает SelectedEntry->SupportsCut()
```

<a id="sym-401112"></a>

## FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 53 · function

```
FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0202(const UNiagaraStackEntry* SelectedEntry)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает SelectedEntry->SupportsCopy()
```

<a id="sym-401113"></a>

## FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 54 · function

```
FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0302(const UNiagaraStackEntry* SelectedEntry)
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — []
54 Возвращает SelectedEntry->SupportsPaste()
```

<a id="sym-401114"></a>

## FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 55 · function

```
FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0402(const UNiagaraStackEntry* SelectedEntry)
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — []
55 Возвращает SelectedEntry->SupportsDelete()
```

<a id="sym-401115"></a>

## FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 56 · function

```
FNiagaraStackCommandContext::AddEditMenuItems::__anon7f7d8dad0502(const UNiagaraStackEntry* SelectedEntry)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает SelectedEntry->SupportsRename()
```

<a id="sym-401116"></a>

## FNiagaraStackCommandContext::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 93 · function

```
void FNiagaraStackCommandContext::SetupCommands()
```

AST · строки 93–131

```
95 Вызывает Commands->MapAction(FGenericCommands::Get().Cut, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CutSelectedEntries), FCanExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CanCutSelectedEntries)))
98 Вызывает Commands->MapAction(FGenericCommands::Get().Copy, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CopySelectedEntries), FCanExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CanCopySelectedEntries)))
101 Вызывает Commands->MapAction(FGenericCommands::Get().Paste, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::PasteSelectedEntries), FCanExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CanPasteSelectedEntries)))
104 Вызывает Commands->MapAction(FGenericCommands::Get().Delete, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::DeleteSelectedEntries), FCanExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CanDeleteSelectedEntries)))
107 Вызывает Commands->MapAction(FGenericCommands::Get().Rename, FUIAction( FExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::RenameSelectedEntries), FCanExecuteAction::CreateSP(this, &FNiagaraStackCommandContext::CanRenameSelectedEntries)))
111 Вызывает Commands->MapAction( FNiagaraEditorCommands::Get().HideDisabledModules, FExecuteAction::CreateLambda([this]() { if (SelectedEntries.Num() > 0) { UNiagaraStackEditorData& EditorData = SelectedEntries[0]->GetSystemViewModel()->GetEditorData().GetStackEditorData(); EditorData.bHideDisabledModules = !EditorData.bHideDisabledModules; } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { if (SelectedEntries.Num() > 0) { UNiagaraStackEditorData& EditorData = SelectedEntries[0]->GetSystemViewModel()->GetEditorData().GetStackEditorData(); return EditorData.bHideDisabledModules; } return false; }))
```

<a id="sym-401117"></a>

## FNiagaraStackCommandContext::SetupCommands::__anon7f7d8dad0602

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 114 · function

```
FNiagaraStackCommandContext::SetupCommands::__anon7f7d8dad0602()
```

Лямбда AST · строки 114–120

```
113 Захват лямбды — [this]
115 Если (SelectedEntries.Num() > 0)
117   Объявляет — UNiagaraStackEditorData& EditorData = SelectedEntries[0]->GetSystemViewModel()->GetEditorData().GetStackEditorData();
118   Записывает в EditorData.bHideDisabledModules значение !EditorData.bHideDisabledModules
```

<a id="sym-401118"></a>

## FNiagaraStackCommandContext::SetupCommands::__anon7f7d8dad0702

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 123 · function

```
FNiagaraStackCommandContext::SetupCommands::__anon7f7d8dad0702()
```

Лямбда AST · строки 123–130

```
122 Захват лямбды — [this]
124 Если (SelectedEntries.Num() > 0)
126   Объявляет — UNiagaraStackEditorData& EditorData = SelectedEntries[0]->GetSystemViewModel()->GetEditorData().GetStackEditorData();
127   Возвращает EditorData.bHideDisabledModules
129 Возвращает false
```

<a id="sym-401119"></a>

## FNiagaraStackCommandContext::CanCutSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 133 · function

```
bool FNiagaraStackCommandContext::CanCutSelectedEntries() const
```

AST · строки 133–142

```
135 Объявляет — FText CanCutMessage;
136 Объявляет — bool bCanCut = FNiagaraStackClipboardUtilities::TestCanCutSelectionWithMessage(SelectedEntries, CanCutMessage);
137 Если (bProcessingCommandBindings && bCanCut == false && CanCutMessage.IsEmptyOrWhitespace() == false)
139   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(CanCutMessage)
141 Возвращает bCanCut
```

<a id="sym-401120"></a>

## FNiagaraStackCommandContext::GetCanCutSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 144 · function

```
FText FNiagaraStackCommandContext::GetCanCutSelectedEntriesToolTip() const
```

AST · строки 144–149

```
146 Объявляет — FText CanCutMessage;
147 Вызывает FNiagaraStackClipboardUtilities::TestCanCutSelectionWithMessage(SelectedEntries, CanCutMessage)
148 Возвращает CanCutMessage
```

<a id="sym-401121"></a>

## FNiagaraStackCommandContext::CutSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 151 · function

```
void FNiagaraStackCommandContext::CutSelectedEntries() const
```

Передаёт управление FNiagaraStackClipboardUtilities::CutSelection с аргументами SelectedEntries. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает FNiagaraStackClipboardUtilities::CutSelection(SelectedEntries)
```

<a id="sym-401122"></a>

## FNiagaraStackCommandContext::CanCopySelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 156 · function

```
bool FNiagaraStackCommandContext::CanCopySelectedEntries() const
```

AST · строки 156–165

```
158 Объявляет — FText CanCopyMessage;
159 Объявляет — bool bCanCopy = FNiagaraStackClipboardUtilities::TestCanCopySelectionWithMessage(SelectedEntries, CanCopyMessage);
160 Если (bProcessingCommandBindings && bCanCopy == false && CanCopyMessage.IsEmptyOrWhitespace() == false)
162   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(CanCopyMessage)
164 Возвращает bCanCopy
```

<a id="sym-401123"></a>

## FNiagaraStackCommandContext::GetCanCopySelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 167 · function

```
FText FNiagaraStackCommandContext::GetCanCopySelectedEntriesToolTip() const
```

AST · строки 167–172

```
169 Объявляет — FText CanCopyMessage;
170 Вызывает FNiagaraStackClipboardUtilities::TestCanCopySelectionWithMessage(SelectedEntries, CanCopyMessage)
171 Возвращает CanCopyMessage
```

<a id="sym-401124"></a>

## FNiagaraStackCommandContext::CopySelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 174 · function

```
void FNiagaraStackCommandContext::CopySelectedEntries() const
```

Передаёт управление FNiagaraStackClipboardUtilities::CopySelection с аргументами SelectedEntries. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает FNiagaraStackClipboardUtilities::CopySelection(SelectedEntries)
```

<a id="sym-401125"></a>

## FNiagaraStackCommandContext::CanPasteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 179 · function

```
bool FNiagaraStackCommandContext::CanPasteSelectedEntries() const
```

AST · строки 179–188

```
181 Объявляет — FText CanPasteMessage;
182 Объявляет — bool bCanPaste = FNiagaraStackClipboardUtilities::TestCanPasteSelectionWithMessage(SelectedEntries, CanPasteMessage);
183 Если (bProcessingCommandBindings && bCanPaste == false && CanPasteMessage.IsEmptyOrWhitespace() == false)
185   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(CanPasteMessage)
187 Возвращает bCanPaste
```

<a id="sym-401126"></a>

## FNiagaraStackCommandContext::GetCanPasteSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 190 · function

```
FText FNiagaraStackCommandContext::GetCanPasteSelectedEntriesToolTip() const
```

AST · строки 190–199

```
192 Объявляет — FText CanPasteMessage;
193 Вызывает FNiagaraStackClipboardUtilities::TestCanPasteSelectionWithMessage(SelectedEntries, CanPasteMessage)
194 Если (CanPasteMessage.IsEmptyOrWhitespace())
196   Записывает в CanPasteMessage значение LOCTEXT("NoValidDataToPaste", "Incompatible or no data to paste.")
198 Возвращает CanPasteMessage
```

<a id="sym-401127"></a>

## FNiagaraStackCommandContext::PasteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 201 · function

```
void FNiagaraStackCommandContext::PasteSelectedEntries() const
```

AST · строки 201–209

```
203 Объявляет — FText PasteWarning;
204 Вызывает FNiagaraStackClipboardUtilities::PasteSelection(SelectedEntries, PasteWarning)
205 Если (PasteWarning.IsEmptyOrWhitespace() == false)
207   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(PasteWarning)
```

<a id="sym-401128"></a>

## FNiagaraStackCommandContext::CanDeleteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 211 · function

```
bool FNiagaraStackCommandContext::CanDeleteSelectedEntries() const
```

AST · строки 211–220

```
213 Объявляет — FText CanDeleteMessage;
214 Объявляет — bool bCanDelete = FNiagaraStackClipboardUtilities::TestCanDeleteSelectionWithMessage(SelectedEntries, CanDeleteMessage);
215 Если (bProcessingCommandBindings && bCanDelete == false && CanDeleteMessage.IsEmptyOrWhitespace() == false)
217   Вызывает FNiagaraEditorUtilities::WarnWithToastAndLog(CanDeleteMessage)
219 Возвращает bCanDelete
```

<a id="sym-401129"></a>

## FNiagaraStackCommandContext::GetCanDeleteSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 222 · function

```
FText FNiagaraStackCommandContext::GetCanDeleteSelectedEntriesToolTip() const
```

AST · строки 222–227

```
224 Объявляет — FText CanDeleteMessage;
225 Вызывает FNiagaraStackClipboardUtilities::TestCanDeleteSelectionWithMessage(SelectedEntries, CanDeleteMessage)
226 Возвращает CanDeleteMessage
```

<a id="sym-401130"></a>

## FNiagaraStackCommandContext::DeleteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 229 · function

```
void FNiagaraStackCommandContext::DeleteSelectedEntries() const
```

Передаёт управление FNiagaraStackClipboardUtilities::DeleteSelection с аргументами SelectedEntries. Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает FNiagaraStackClipboardUtilities::DeleteSelection(SelectedEntries)
```

<a id="sym-401131"></a>

## FNiagaraStackCommandContext::GetCanRenameSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 234 · function

```
FText FNiagaraStackCommandContext::GetCanRenameSelectedEntriesToolTip() const
```

AST · строки 234–247

```
236 Если (SelectedEntries.Num() > 1)
238   Возвращает LOCTEXT("CantRenameMultipleToolTip", "Can't rename multiple items.")
241 Если (!SelectedEntries[0]->SupportsRename())
243   Возвращает LOCTEXT("CantRenameToolTip", "The selected item cannot be renamed.")
246 Возвращает LOCTEXT("RenameToolTip", "Rename the selected item.")
```

<a id="sym-401132"></a>

## FNiagaraStackCommandContext::CanRenameSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 249 · function

```
bool FNiagaraStackCommandContext::CanRenameSelectedEntries() const
```

AST · строки 249–257

```
251 Если (SelectedEntries.Num() == 1)
253   Возвращает SelectedEntries[0]->SupportsRename()
256 Возвращает false
```

<a id="sym-401133"></a>

## FNiagaraStackCommandContext::RenameSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.cpp, строка 259 · function

```
void FNiagaraStackCommandContext::RenameSelectedEntries()
```

AST · строки 259–265

```
261 Если (SelectedEntries.Num() == 1)
263   Вызывает SelectedEntries[0]->SetIsRenamePending(true)
```

<a id="sym-401134"></a>

## FNiagaraStackCommandContext::FNiagaraStackCommandContext

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 15 · prototype

```
FNiagaraStackCommandContext::FNiagaraStackCommandContext()
```

[Разбор связанной реализации](symbols-0402.md#sym-401106)

<a id="sym-401135"></a>

## FNiagaraStackCommandContext::SetSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 17 · prototype

```
void FNiagaraStackCommandContext::SetSelectedEntries(const TArray<UNiagaraStackEntry * > InSelectedEntries)
```

[Разбор связанной реализации](symbols-0402.md#sym-401107)

<a id="sym-401136"></a>

## FNiagaraStackCommandContext::GetCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 19 · prototype

```
TSharedRef<FUICommandList> FNiagaraStackCommandContext::GetCommands()
```

[Разбор связанной реализации](symbols-0402.md#sym-401108)

<a id="sym-401137"></a>

## FNiagaraStackCommandContext::ProcessCommandBindings

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 21 · prototype

```
bool FNiagaraStackCommandContext::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401109)

<a id="sym-401138"></a>

## FNiagaraStackCommandContext::AddEditMenuItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 23 · prototype

```
bool FNiagaraStackCommandContext::AddEditMenuItems(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0402.md#sym-401110)

<a id="sym-401139"></a>

## FNiagaraStackCommandContext::SetupCommands

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 26 · prototype

```
void FNiagaraStackCommandContext::SetupCommands()
```

[Разбор связанной реализации](symbols-0402.md#sym-401116)

<a id="sym-401140"></a>

## FNiagaraStackCommandContext::CanCutSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 28 · prototype

```
bool FNiagaraStackCommandContext::CanCutSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401119)

<a id="sym-401141"></a>

## FNiagaraStackCommandContext::GetCanCutSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 30 · prototype

```
FText FNiagaraStackCommandContext::GetCanCutSelectedEntriesToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401120)

<a id="sym-401142"></a>

## FNiagaraStackCommandContext::CutSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 32 · prototype

```
void FNiagaraStackCommandContext::CutSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401121)

<a id="sym-401143"></a>

## FNiagaraStackCommandContext::CanCopySelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 34 · prototype

```
bool FNiagaraStackCommandContext::CanCopySelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401122)

<a id="sym-401144"></a>

## FNiagaraStackCommandContext::GetCanCopySelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 36 · prototype

```
FText FNiagaraStackCommandContext::GetCanCopySelectedEntriesToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401123)

<a id="sym-401145"></a>

## FNiagaraStackCommandContext::CopySelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 38 · prototype

```
void FNiagaraStackCommandContext::CopySelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401124)

<a id="sym-401146"></a>

## FNiagaraStackCommandContext::CanPasteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 40 · prototype

```
bool FNiagaraStackCommandContext::CanPasteSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401125)

<a id="sym-401147"></a>

## FNiagaraStackCommandContext::GetCanPasteSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 42 · prototype

```
FText FNiagaraStackCommandContext::GetCanPasteSelectedEntriesToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401126)

<a id="sym-401148"></a>

## FNiagaraStackCommandContext::PasteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 44 · prototype

```
void FNiagaraStackCommandContext::PasteSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401127)

<a id="sym-401149"></a>

## FNiagaraStackCommandContext::CanDeleteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 46 · prototype

```
bool FNiagaraStackCommandContext::CanDeleteSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401128)

<a id="sym-401150"></a>

## FNiagaraStackCommandContext::GetCanDeleteSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 48 · prototype

```
FText FNiagaraStackCommandContext::GetCanDeleteSelectedEntriesToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401129)

<a id="sym-401151"></a>

## FNiagaraStackCommandContext::DeleteSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 50 · prototype

```
void FNiagaraStackCommandContext::DeleteSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401130)

<a id="sym-401152"></a>

## FNiagaraStackCommandContext::GetCanRenameSelectedEntriesToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 52 · prototype

```
FText FNiagaraStackCommandContext::GetCanRenameSelectedEntriesToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401131)

<a id="sym-401153"></a>

## FNiagaraStackCommandContext::CanRenameSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 54 · prototype

```
bool FNiagaraStackCommandContext::CanRenameSelectedEntries() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401132)

<a id="sym-401154"></a>

## FNiagaraStackCommandContext::RenameSelectedEntries

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/NiagaraStackCommandContext.h, строка 56 · prototype

```
void FNiagaraStackCommandContext::RenameSelectedEntries()
```

[Разбор связанной реализации](symbols-0402.md#sym-401133)

<a id="sym-401155"></a>

## SNiagaraCurveKeySelector::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 13 · function

```
void SNiagaraCurveKeySelector::Construct(const FArguments & InArgs,TSharedPtr<FCurveEditor> InCurveEditor,const TArray<FCurveEditorTreeItemID> & InCurveTreeItemIds,TSharedPtr<SCurveEditorTree> InCurveEditorTree)
```

AST · строки 13–143

```
15 Записывает в CurveEditor значение InCurveEditor
16 Записывает в OrderedCurveTreeItemIds значение InCurveTreeItemIds
17 Записывает в CurveEditorTree значение InCurveEditorTree
18 Операция — ChildSlot [ SNew(SHorizontalBox) // Zoom to fit button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::ZoomToFitClicked) .ToolTipText(LOCTEXT("ZoomToFitToolTip", "Zoom to fit all keys")) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(FEditorFontGlyphs::Expand) ] ] // Previous curve button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::PreviousCurveClicked) .ToolTipText(LOCTEXT("PreviousCurveToolTip", "Select the previous curve")) .Visibility(this, &SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.ArrowUp")) ] ] // Next curve button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::NextCurveClicked) .ToolTipText(LOCTEXT("NextCurveToolTip", "Select the next curve")) .Visibility(this, &SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Previous key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::PreviousKeyClicked) .ToolTipText(LOCTEXT("PreviousKeyToolTip", "Select the previous key for the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Next key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::NextKeyClicked) .ToolTipText(LOCTEXT("NextKeyToolTip", "Select the next key for the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Add key button + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 1, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::AddKeyClicked) .ToolTipText(LOCTEXT("AddKeyToolTip", "Add a key to the selected curve.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Delete key button + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraCurveKeySelector::DeleteKeyClicked) .ToolTipText(LOCTEXT("DeleteKeyToolTip", "Delete the currently selected keys.")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-401156"></a>

## SNiagaraCurveKeySelector::GetActiveCurveModelAndSelectedKeys

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 145 · function

```
void SNiagaraCurveKeySelector::GetActiveCurveModelAndSelectedKeys(TOptional<FCurveModelID> & OutActiveCurveModelId,TArray<FKeyHandle> & OutSelectedKeyHandles)
```

AST · строки 145–214

```
147 Объявляет — const TMap<FCurveEditorTreeItemID, ECurveEditorTreeSelectionState>& CurveTreeSelection = CurveEditor->GetTree()->GetSelection();
148 Если (CurveTreeSelection.Num() != 0)
151   Объявляет — FCurveEditorTreeItemID FirstSelectedCurveTreeItemId;
152   Цикл — for (int32 i = OrderedCurveTreeItemIds.Num() - 1; i >= 0; i--)
154     Объявляет — const FCurveEditorTreeItemID& CurveTreeItemId = OrderedCurveTreeItemIds[i];
155     Если (CurveTreeSelection.Contains(CurveTreeItemId))
157       Записывает в FirstSelectedCurveTreeItemId значение CurveTreeItemId
158       Выходит из ближайшего цикла или switch — break;
162   Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(FirstSelectedCurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
163   Если (CurveModelIds.Num() == 1)
165     Записывает в OutActiveCurveModelId значение CurveModelIds[0]
167     Объявляет — const FKeyHandleSet* SelectedKeyHandleSet = CurveEditor->GetSelection().GetAll().Find(OutActiveCurveModelId.GetValue());
168     Если (SelectedKeyHandleSet != nullptr)
170       Записывает в OutSelectedKeyHandles значение SelectedKeyHandleSet->AsArray()
174 Иначе
177   Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
178   Если (CurveEditorSelection.IsEmpty() == false)
180     Цикл — for (int32 i = OrderedCurveTreeItemIds.Num() - 1; i >= 0; i--)
182       Объявляет — const FCurveEditorTreeItemID& CurveTreeItemId = OrderedCurveTreeItemIds[i];
183       Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(CurveTreeItemId).GetCurves();
184       Если (CurveModelIds.Num() == 1)
186         Объявляет — const FKeyHandleSet* SelectedKeyHandleSet = CurveEditorSelection.GetAll().Find(CurveModelIds[0]);
187         Если (SelectedKeyHandleSet != nullptr)
189           Записывает в OutActiveCurveModelId значение CurveModelIds[0]
190           Записывает в OutSelectedKeyHandles значение SelectedKeyHandleSet->AsArray()
191           Выходит из ближайшего цикла или switch — break;
196   Иначе
199     Объявляет — const TSet<FCurveModelID>& PinnedCurveIds = CurveEditor->GetPinnedCurves();
200     Если (PinnedCurveIds.Num() > 0)
202       Перебор — for (FCurveEditorTreeItemID& CurveTreeItemId : OrderedCurveTreeItemIds)
204         Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(CurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
205         Если (CurveModelIds.Num() == 1 && PinnedCurveIds.Contains(CurveModelIds[0]))
207           Записывает в OutActiveCurveModelId значение CurveModelIds[0]
208           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-401157"></a>

## SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 216 · function

```
void SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel(FCurveModel & InCurveModel,TArray<FKeyHandlePositionPair> & OutSortedKeyHandlesAndPositions)
```

AST · строки 216–232

```
218 Объявляет — const TArray<FKeyHandle> KeyHandles = InCurveModel.GetAllKeys();
220 Объявляет — TArray<FKeyPosition> KeyPositions;
221 Вызывает KeyPositions.AddDefaulted(KeyHandles.Num())
222 Вызывает InCurveModel.GetKeyPositions(KeyHandles, KeyPositions)
224 Цикл — for (int32 i = 0; i < KeyHandles.Num(); i++)
226   Объявляет — FKeyHandlePositionPair& KeyHandlePositionPair = OutSortedKeyHandlesAndPositions.AddDefaulted_GetRef();
227   Записывает в KeyHandlePositionPair.Handle значение KeyHandles[i]
228   Записывает в KeyHandlePositionPair.Position значение KeyPositions[i]
231 Вызывает OutSortedKeyHandlesAndPositions.Sort([](const FKeyHandlePositionPair& A, const FKeyHandlePositionPair& B) { return A.Position.InputValue < B.Position.InputValue; })
```

<a id="sym-401158"></a>

## SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel::__anon4538b0350102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 231 · function

```
SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel::__anon4538b0350102(const FKeyHandlePositionPair& A, const FKeyHandlePositionPair& B)
```

Лямбда AST · строки 231–231

```
231 Захват лямбды — []
231 Возвращает A.Position.InputValue < B.Position.InputValue
```

<a id="sym-401159"></a>

## SNiagaraCurveKeySelector::GetOrderedActiveCurveModelIds

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 234 · function

```
void SNiagaraCurveKeySelector::GetOrderedActiveCurveModelIds(TArray<FCurveModelID> & OutOrderedActiveCurveModelIds)
```

AST · строки 234–263

```
236 Если (CurveEditor->GetTreeSelection().Num() > 0)
239   Перебор — for (const FCurveEditorTreeItemID& OrderedCurveTreeItemId : OrderedCurveTreeItemIds)
241     Если (CurveEditor->GetTreeSelectionState(OrderedCurveTreeItemId) != ECurveEditorTreeSelectionState::None)
243       Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(OrderedCurveTreeItemId).GetOrCreateCurves(CurveEditor.Get());
244       Если (CurveModelIds.Num() == 1)
246         Вызывает OutOrderedActiveCurveModelIds.Add(CurveModelIds[0])
251 Иначе
254   Перебор — for (const FCurveEditorTreeItemID& OrderedCurveTreeItemId : OrderedCurveTreeItemIds)
256     Объявляет — TArrayView<const FCurveModelID> CurveModelIds = CurveEditor->GetTreeItem(OrderedCurveTreeItemId).GetCurves();
257     Если (CurveModelIds.Num() == 1 && CurveEditor->IsCurvePinned(CurveModelIds[0]))
259       Вызывает OutOrderedActiveCurveModelIds.Add(CurveModelIds[0])
```

<a id="sym-401160"></a>

## SNiagaraCurveKeySelector::NavigateToAdjacentCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 265 · function

```
void SNiagaraCurveKeySelector::NavigateToAdjacentCurve(ENavigateDirection Direction)
```

AST · строки 265–308

```
267 Если (CurveEditorTree.IsValid())
269   Если (CurveEditor->GetTreeSelection().Num() == 0)
271     Вызывает CurveEditorTree->SetItemSelection(OrderedCurveTreeItemIds[0], true)
273   Иначе
275     Объявляет — int32 TargetSelectedTreeItemIndex = INDEX_NONE;
276     Объявляет — int32 StartIndex = Direction == ENavigateDirection::Previous ? 0 : OrderedCurveTreeItemIds.Num() - 1;
277     Объявляет — int32 EndIndex = Direction == ENavigateDirection::Previous ? OrderedCurveTreeItemIds.Num() : -1;
278     Объявляет — int32 IndexOffset = Direction == ENavigateDirection::Previous ? 1 : -1;
279     Цикл — for (int32 i = StartIndex; i != EndIndex; i += IndexOffset)
281       Если (CurveEditor->GetTreeSelectionState(OrderedCurveTreeItemIds[i]) != ECurveEditorTreeSelectionState::None)
283         Записывает в TargetSelectedTreeItemIndex значение i
284         Выходит из ближайшего цикла или switch — break;
288     Если (TargetSelectedTreeItemIndex != INDEX_NONE)
290       Объявляет — int32 IndexToSelect = Direction == ENavigateDirection::Previous ? TargetSelectedTreeItemIndex - 1 : TargetSelectedTreeItemIndex + 1;
294       Если (IndexToSelect > OrderedCurveTreeItemIds.Num() - 1)
296         Записывает в IndexToSelect значение 0
298       Иначе
298         Если (IndexToSelect < 0)
300           Записывает в IndexToSelect значение OrderedCurveTreeItemIds.Num() - 1
303       Вызывает CurveEditorTree->ClearSelection()
304       Вызывает CurveEditorTree->SetItemSelection(OrderedCurveTreeItemIds[IndexToSelect], true)
```

<a id="sym-401161"></a>

## SNiagaraCurveKeySelector::NavigateToAdjacentKey

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 310 · function

```
void SNiagaraCurveKeySelector::NavigateToAdjacentKey(ENavigateDirection Direction)
```

AST · строки 310–435

```
312 Объявляет — TOptional<FCurveModelID> ActiveCurveModelId;
313 Объявляет — TArray<FKeyHandle> SelectedKeyHandles;
314 Вызывает GetActiveCurveModelAndSelectedKeys(ActiveCurveModelId, SelectedKeyHandles)
316 Объявляет — TOptional<FCurveModelID> CurveModelIdToSelect;
317 Объявляет — TOptional<FKeyHandle> KeyHandleToSelect;
318 Если (ActiveCurveModelId.IsSet())
320   Объявляет — FCurveModel* ActiveCurveModel = CurveEditor->GetCurves()[ActiveCurveModelId.GetValue()].Get();
321   Объявляет — TArray<FKeyHandlePositionPair> ActiveSortedKeyHandlePositionPairs;
322   Вызывает GetSortedKeyHandlessAndPositionsForModel(*ActiveCurveModel, ActiveSortedKeyHandlePositionPairs)
324   Если (SelectedKeyHandles.Num() != 0)
327     Объявляет — int32 TargetSelectedKeyIndex = INDEX_NONE;
328     Объявляет — int32 StartIndex = Direction == ENavigateDirection::Previous ? 0 : ActiveSortedKeyHandlePositionPairs.Num() - 1;
329     Объявляет — int32 EndIndex = Direction == ENavigateDirection::Previous ? ActiveSortedKeyHandlePositionPairs.Num() : -1;
330     Объявляет — int32 IndexOffset = Direction == ENavigateDirection::Previous ? 1 : -1;
331     Цикл — for (int32 i = StartIndex; i != EndIndex; i += IndexOffset)
333       Если (SelectedKeyHandles.Contains(ActiveSortedKeyHandlePositionPairs[i].Handle))
335         Записывает в TargetSelectedKeyIndex значение i
336         Выходит из ближайшего цикла или switch — break;
340     Если (TargetSelectedKeyIndex != INDEX_NONE)
342       Если (Direction == ENavigateDirection::Previous && TargetSelectedKeyIndex > 0)
345         Записывает в CurveModelIdToSelect значение ActiveCurveModelId
346         Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[TargetSelectedKeyIndex - 1].Handle
348       Иначе
348         Если (Direction == ENavigateDirection::Next && TargetSelectedKeyIndex < ActiveSortedKeyHandlePositionPairs.Num() - 1)
351           Записывает в CurveModelIdToSelect значение ActiveCurveModelId
352           Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[TargetSelectedKeyIndex + 1].Handle
354         Иначе
357           Объявляет — TArray<FCurveModelID> OrderedActiveCurveModelIds;
358           Вызывает GetOrderedActiveCurveModelIds(OrderedActiveCurveModelIds)
361           Объявляет — FCurveModel* CurveModelToSelect = nullptr;
362           Объявляет — int32 CurrentIndex = OrderedActiveCurveModelIds.IndexOfByKey(ActiveCurveModelId);
363           Если (OrderedActiveCurveModelIds.Num() > 0)
365             Объявляет — int32 CurrentIndexOffset = Direction == ENavigateDirection::Previous ? -1 : 1;
366             Цикл с условием — while (CurveModelIdToSelect.IsSet() == false)
368               Обновляет CurrentIndex операцией += с CurrentIndexOffset
369               Если (CurrentIndex < 0)
371                 Записывает в CurrentIndex значение OrderedActiveCurveModelIds.Num() - 1
373               Иначе
373                 Если (CurrentIndex > OrderedActiveCurveModelIds.Num() - 1)
375                   Записывает в CurrentIndex значение 0
378               Объявляет — FCurveModel* CurrentCurveModel = CurveEditor->GetCurves()[OrderedActiveCurveModelIds[CurrentIndex]].Get();
379               Если (CurrentCurveModel->GetNumKeys() > 0)
381                 Записывает в CurveModelIdToSelect значение OrderedActiveCurveModelIds[CurrentIndex]
382                 Записывает в CurveModelToSelect значение CurrentCurveModel
387           Если (CurveModelIdToSelect == ActiveCurveModelId)
390             Если (Direction == ENavigateDirection::Previous)
392               Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs.Last().Handle
394             Иначе
396               Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[0].Handle
399           Иначе
399             Если (CurveModelToSelect != nullptr)
403               Объявляет — TArray<FKeyHandlePositionPair> SortedKeyHandlePositionPairs;
404               Вызывает GetSortedKeyHandlessAndPositionsForModel(*CurveModelToSelect, SortedKeyHandlePositionPairs)
405               Если (Direction == ENavigateDirection::Previous)
407                 Записывает в KeyHandleToSelect значение SortedKeyHandlePositionPairs.Last().Handle
409               Иначе
411                 Записывает в KeyHandleToSelect значение SortedKeyHandlePositionPairs[0].Handle
417   Иначе
417     Если (ActiveSortedKeyHandlePositionPairs.Num() > 0)
420       Записывает в CurveModelIdToSelect значение ActiveCurveModelId
421       Записывает в KeyHandleToSelect значение ActiveSortedKeyHandlePositionPairs[0].Handle
425 Если (CurveModelIdToSelect.IsSet() && KeyHandleToSelect.IsSet())
427   Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
428   Вызывает CurveEditorSelection.Clear()
429   Вызывает CurveEditorSelection.Add(CurveModelIdToSelect.GetValue(), ECurvePointType::Key, KeyHandleToSelect.GetValue())
431   Объявляет — TArray<FCurveModelID> CurvesToFit;
432   Вызывает CurvesToFit.Add(CurveModelIdToSelect.GetValue())
433   Вызывает CurveEditor->ZoomToFitCurves(CurvesToFit)
```

<a id="sym-401162"></a>

## SNiagaraCurveKeySelector::ZoomToFitClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 437 · function

```
FReply SNiagaraCurveKeySelector::ZoomToFitClicked()
```

AST · строки 437–443

```
439 Объявляет — TArray<FCurveModelID> ActiveCurveModelIds;
440 Вызывает GetOrderedActiveCurveModelIds(ActiveCurveModelIds)
441 Вызывает CurveEditor->ZoomToFitCurves(ActiveCurveModelIds)
442 Возвращает FReply::Handled()
```

<a id="sym-401163"></a>

## SNiagaraCurveKeySelector::PreviousCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 445 · function

```
FReply SNiagaraCurveKeySelector::PreviousCurveClicked()
```

AST · строки 445–449

```
447 Вызывает NavigateToAdjacentCurve(ENavigateDirection::Previous)
448 Возвращает FReply::Handled()
```

<a id="sym-401164"></a>

## SNiagaraCurveKeySelector::NextCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 451 · function

```
FReply SNiagaraCurveKeySelector::NextCurveClicked()
```

AST · строки 451–455

```
453 Вызывает NavigateToAdjacentCurve(ENavigateDirection::Next)
454 Возвращает FReply::Handled()
```

<a id="sym-401165"></a>

## SNiagaraCurveKeySelector::PreviousKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 457 · function

```
FReply SNiagaraCurveKeySelector::PreviousKeyClicked()
```

AST · строки 457–461

```
459 Вызывает NavigateToAdjacentKey(ENavigateDirection::Previous)
460 Возвращает FReply::Handled()
```

<a id="sym-401166"></a>

## SNiagaraCurveKeySelector::NextKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 463 · function

```
FReply SNiagaraCurveKeySelector::NextKeyClicked()
```

AST · строки 463–467

```
465 Вызывает NavigateToAdjacentKey(ENavigateDirection::Next)
466 Возвращает FReply::Handled()
```

<a id="sym-401167"></a>

## SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 469 · function

```
EVisibility SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility() const
```

AST · строки 469–472

```
471 Возвращает OrderedCurveTreeItemIds.Num() == 1 ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-401168"></a>

## SNiagaraCurveKeySelector::AddKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 474 · function

```
FReply SNiagaraCurveKeySelector::AddKeyClicked()
```

AST · строки 474–559

```
476 Объявляет — TOptional<FCurveModelID> CurveModelIdForAdd;
477 Объявляет — TArray<FKeyHandle> SelectedKeyHandles;
478 Вызывает GetActiveCurveModelAndSelectedKeys(CurveModelIdForAdd, SelectedKeyHandles)
480 Если (CurveModelIdForAdd.IsSet())
482   Объявляет — FCurveModel* CurveModelForAdd = CurveEditor->GetCurves()[CurveModelIdForAdd.GetValue()].Get();
484   Объявляет — FKeyPosition NewKeyPosition;
485   Объявляет — FKeyAttributes NewKeyAttributes = CurveEditor->GetDefaultKeyAttributes().Get();
486   Вызывает NewKeyAttributes.SetInterpMode(RCIM_Cubic)
487   Вызывает NewKeyAttributes.SetTangentMode(RCTM_Auto)
488   Если (CurveModelForAdd->GetNumKeys() == 0)
491     Записывает в NewKeyPosition.InputValue значение 0.0f
492     Записывает в NewKeyPosition.OutputValue значение 0.0f
494   Иначе
494     Если (CurveModelForAdd->GetNumKeys() == 1)
497       Объявляет — const TArray<FKeyHandle> KeyHandles = CurveModelForAdd->GetAllKeys();
499       Объявляет — TArray<FKeyPosition> KeyPositions;
500       Вызывает KeyPositions.AddDefaulted()
501       Вызывает CurveModelForAdd->GetKeyPositions(KeyHandles, KeyPositions)
503       Записывает в NewKeyPosition.InputValue значение KeyPositions[0].InputValue + 1
504       Записывает в NewKeyPosition.OutputValue значение KeyPositions[0].OutputValue
506     Иначе
508       Объявляет — TArray<FKeyHandlePositionPair> SortedKeyHandlePositionPairs;
509       Вызывает GetSortedKeyHandlessAndPositionsForModel(*CurveModelForAdd, SortedKeyHandlePositionPairs)
511       Объявляет — int32 IndexToAddAfter = INDEX_NONE;
512       Если (SelectedKeyHandles.Num() > 0)
514         Цикл — for (int32 i = SortedKeyHandlePositionPairs.Num() - 1; i >= 0; i--)
516           Если (SelectedKeyHandles.Contains(SortedKeyHandlePositionPairs[i].Handle))
518             Записывает в IndexToAddAfter значение i
519             Выходит из ближайшего цикла или switch — break;
524       Если (IndexToAddAfter == INDEX_NONE)
526         Записывает в IndexToAddAfter значение SortedKeyHandlePositionPairs.Num() - 1
529       Если (IndexToAddAfter == SortedKeyHandlePositionPairs.Num() - 1)
531         Объявляет — const FKeyPosition& TargetKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter].Position;
532         Объявляет — const FKeyPosition& PreviousKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter - 1].Position;
533         Записывает в NewKeyPosition.InputValue значение TargetKeyPosition.InputValue + (TargetKeyPosition.InputValue - PreviousKeyPosition.InputValue)
534         Записывает в NewKeyPosition.OutputValue значение TargetKeyPosition.OutputValue + (TargetKeyPosition.OutputValue - PreviousKeyPosition.OutputValue)
536       Иначе
538         Объявляет — const FKeyPosition& TargetKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter].Position;
539         Объявляет — const FKeyPosition& NextKeyPosition = SortedKeyHandlePositionPairs[IndexToAddAfter + 1].Position;
540         Записывает в NewKeyPosition.InputValue значение TargetKeyPosition.InputValue + ((NextKeyPosition.InputValue - TargetKeyPosition.InputValue) / 2)
541         Записывает в NewKeyPosition.OutputValue значение TargetKeyPosition.OutputValue + ((NextKeyPosition.OutputValue - TargetKeyPosition.OutputValue) / 2)
545   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddKey", "Add Key"));
546   Объявляет — TOptional<FKeyHandle> NewKeyHandle = CurveModelForAdd->AddKey(NewKeyPosition, NewKeyAttributes);
547   Если (NewKeyHandle.IsSet())
549     Объявляет — FCurveEditorSelection& CurveEditorSelection = CurveEditor->GetSelection();
550     Вызывает CurveEditorSelection.Clear()
551     Вызывает CurveEditorSelection.Add(CurveModelIdForAdd.GetValue(), ECurvePointType::Key, NewKeyHandle.GetValue())
553     Объявляет — TArray<FCurveModelID> CurvesToFit;
554     Вызывает CurvesToFit.Add(CurveModelIdForAdd.GetValue())
555     Вызывает CurveEditor->ZoomToFitCurves(CurvesToFit)
558 Возвращает FReply::Handled()
```

<a id="sym-401169"></a>

## SNiagaraCurveKeySelector::DeleteKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.cpp, строка 561 · function

```
FReply SNiagaraCurveKeySelector::DeleteKeyClicked()
```

AST · строки 561–565

```
563 Вызывает CurveEditor->DeleteSelection()
564 Возвращает FReply::Handled()
```

<a id="sym-401170"></a>

## SNiagaraCurveKeySelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 19 · function

```
SNiagaraCurveKeySelector::SLATE_BEGIN_ARGS(SNiagaraCurveKeySelector)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-401171"></a>

## SNiagaraCurveKeySelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 20 · prototype

```
SNiagaraCurveKeySelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401172"></a>

## SNiagaraCurveKeySelector::GetActiveCurveModelAndSelectedKeys

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 25 · prototype

```
void SNiagaraCurveKeySelector::GetActiveCurveModelAndSelectedKeys(TOptional<FCurveModelID> & OutActiveCurveModelId,TArray<FKeyHandle> & OutSelectedKeyHandles)
```

[Разбор связанной реализации](symbols-0402.md#sym-401156)

<a id="sym-401173"></a>

## SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 33 · prototype

```
void SNiagaraCurveKeySelector::GetSortedKeyHandlessAndPositionsForModel(FCurveModel & InCurveModel,TArray<FKeyHandlePositionPair> & OutSortedKeyHandlesAndPositions)
```

[Разбор связанной реализации](symbols-0402.md#sym-401157)

<a id="sym-401174"></a>

## SNiagaraCurveKeySelector::GetOrderedActiveCurveModelIds

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 34 · prototype

```
void SNiagaraCurveKeySelector::GetOrderedActiveCurveModelIds(TArray<FCurveModelID> & OutOrderedActiveCurveModelIds)
```

[Разбор связанной реализации](symbols-0402.md#sym-401159)

<a id="sym-401175"></a>

## SNiagaraCurveKeySelector::NavigateToAdjacentCurve

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 42 · prototype

```
void SNiagaraCurveKeySelector::NavigateToAdjacentCurve(ENavigateDirection Direction)
```

[Разбор связанной реализации](symbols-0402.md#sym-401160)

<a id="sym-401176"></a>

## SNiagaraCurveKeySelector::NavigateToAdjacentKey

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 43 · prototype

```
void SNiagaraCurveKeySelector::NavigateToAdjacentKey(ENavigateDirection Direction)
```

[Разбор связанной реализации](symbols-0402.md#sym-401161)

<a id="sym-401177"></a>

## SNiagaraCurveKeySelector::ZoomToFitClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 45 · prototype

```
FReply SNiagaraCurveKeySelector::ZoomToFitClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401162)

<a id="sym-401178"></a>

## SNiagaraCurveKeySelector::PreviousCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 46 · prototype

```
FReply SNiagaraCurveKeySelector::PreviousCurveClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401163)

<a id="sym-401179"></a>

## SNiagaraCurveKeySelector::NextCurveClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 47 · prototype

```
FReply SNiagaraCurveKeySelector::NextCurveClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401164)

<a id="sym-401180"></a>

## SNiagaraCurveKeySelector::PreviousKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 48 · prototype

```
FReply SNiagaraCurveKeySelector::PreviousKeyClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401165)

<a id="sym-401181"></a>

## SNiagaraCurveKeySelector::NextKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 49 · prototype

```
FReply SNiagaraCurveKeySelector::NextKeyClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401166)

<a id="sym-401182"></a>

## SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 51 · prototype

```
EVisibility SNiagaraCurveKeySelector::GetNextPreviousCurveButtonVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401167)

<a id="sym-401183"></a>

## SNiagaraCurveKeySelector::AddKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 53 · prototype

```
FReply SNiagaraCurveKeySelector::AddKeyClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401168)

<a id="sym-401184"></a>

## SNiagaraCurveKeySelector::DeleteKeyClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveKeySelector.h, строка 54 · prototype

```
FReply SNiagaraCurveKeySelector::DeleteKeyClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401169)

<a id="sym-401185"></a>

## FNiagaraCurveOverviewTreeItem::FNiagaraCurveOverviewTreeItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 29 · function

```
FNiagaraCurveOverviewTreeItem::FNiagaraCurveOverviewTreeItem(TSharedRef<FNiagaraCurveSelectionTreeNode> InCurveSelectionTreeNode)
```

AST · строки 29–32

```
30 Инициализирует — : CurveSelectionTreeNode(InCurveSelectionTreeNode)
31 Пустое тело функции.
```

<a id="sym-401186"></a>

## FNiagaraCurveOverviewTreeItem::GetCurveSelectionTreeNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 34 · function

```
TSharedRef<FNiagaraCurveSelectionTreeNode> FNiagaraCurveOverviewTreeItem::GetCurveSelectionTreeNode()
```

AST · строки 34–37

```
36 Возвращает CurveSelectionTreeNode
```

<a id="sym-401187"></a>

## FNiagaraCurveOverviewTreeItem::GetWidgetsforNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 39 · function

```
void FNiagaraCurveOverviewTreeItem::GetWidgetsforNode(TSharedRef<FNiagaraCurveSelectionTreeNode> InCurveSelectionTreeNode,TSharedPtr<SWidget> & OutIconWidget,TSharedPtr<SWidget> & OutDisplayNameWidget,TSharedPtr<SWidget> & OutSecondaryIconWidget,TSharedPtr<SWidget> & OutSecondaryDisplayName)
```

AST · строки 39–190

```
41 Выбор ветви — switch (InCurveSelectionTreeNode->GetStyleMode())
43   Ветка ENiagaraCurveSelectionNodeStyleMode::TopLevelObject
45     Записывает в OutIconWidget значение SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush(FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(InCurveSelectionTreeNode->GetExecutionSubcategory(), false))) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(InCurveSelectionTreeNode->GetExecutionCategory())))
50     Записывает в OutDisplayNameWidget значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.TopLevelText")
55     Записывает в OutSecondaryDisplayName значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetSecondDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.SecondaryText") .ColorAndOpacity(FSlateColor::UseSubduedForeground())
60     Выходит из ближайшего цикла или switch — break;
62   Ветка ENiagaraCurveSelectionNodeStyleMode::Script
64     Записывает в OutIconWidget значение SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush(FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(InCurveSelectionTreeNode->GetExecutionSubcategory(), false))) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(InCurveSelectionTreeNode->GetExecutionCategory())))
69     Записывает в OutDisplayNameWidget значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.ScriptText")
74     Выходит из ближайшего цикла или switch — break;
76   Ветка ENiagaraCurveSelectionNodeStyleMode::Module
78     Объявляет — TWeakPtr<FNiagaraCurveSelectionTreeNode> CurveSelectionTreeNodeWeak = InCurveSelectionTreeNode;
79     Объявляет — auto ToolTipLambda = [CurveSelectionTreeNodeWeak]() { TSharedPtr<FNiagaraCurveSelectionTreeNode> PinnedCurveSelectionTreeNode = CurveSelectionTreeNodeWeak.Pin(); return CurveSelectionTreeNodeWeak.IsValid() ? FText::Format(LOCTEXT("ModuleToolTipFormat", "{0} - {1}"), PinnedCurveSelectionTreeNode->GetParent().IsValid() ? PinnedCurveSelectionTreeNode->GetParent()->GetDisplayName() : LOCTEXT("UknownScript", "Unknown Script"), PinnedCurveSelectionTreeNode->GetDisplayName()) : FText(); };
88     Записывает в OutIconWidget значение SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush(FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(InCurveSelectionTreeNode->GetExecutionSubcategory(), false))) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(InCurveSelectionTreeNode->GetExecutionCategory()))) .ToolTipText_Lambda(ToolTipLambda)
94     Записывает в OutDisplayNameWidget значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.ModuleText") .ToolTipText_Lambda(ToolTipLambda)
100     Записывает в OutSecondaryDisplayName значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetSecondDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.SecondaryText") .ColorAndOpacity(FSlateColor::UseSubduedForeground())
105     Выходит из ближайшего цикла или switch — break;
107   Ветка ENiagaraCurveSelectionNodeStyleMode::DynamicInput
109     Если (InCurveSelectionTreeNode->GetIsParameter())
111       Записывает в OutDisplayNameWidget значение SNew(SNiagaraParameterNameTextBlock) .IsReadOnly(true) .ReadOnlyTextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.InputText") .ParameterText(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName)
117     Иначе
119       Записывает в OutDisplayNameWidget значение SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.InputText") .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName)
125     Записывает в OutSecondaryIconWidget значение SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode::Dynamic)) * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f))
130     Записывает в OutSecondaryDisplayName значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetSecondDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.SecondaryText") .ColorAndOpacity(FSlateColor::UseSubduedForeground())
135     Выходит из ближайшего цикла или switch — break;
137   Ветка ENiagaraCurveSelectionNodeStyleMode::DataInterface
139     Если (InCurveSelectionTreeNode->GetIsParameter())
141       Записывает в OutDisplayNameWidget значение SNew(SNiagaraParameterNameTextBlock) .IsReadOnly(true) .ReadOnlyTextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.InputText") .ParameterText(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName)
147     Иначе
149       Записывает в OutDisplayNameWidget значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.InputText")
155     Записывает в OutSecondaryIconWidget значение SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FNiagaraStackEditorWidgetsUtilities::GetIconTextForInputMode(UNiagaraStackFunctionInput::EValueMode::Data)) .ToolTipText(FNiagaraStackEditorWidgetsUtilities::GetIconToolTipForInputMode(UNiagaraStackFunctionInput::EValueMode::Data)) .ColorAndOpacity(FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForInputMode(UNiagaraStackFunctionInput::EValueMode::Data)) * FLinearColor(1.0f, 1.0f, 1.0f, 0.5f))
162     Записывает в OutSecondaryDisplayName значение SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetSecondDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.SecondaryText") .ColorAndOpacity(FSlateColor::UseSubduedForeground())
167     Выходит из ближайшего цикла или switch — break;
169   Ветка ENiagaraCurveSelectionNodeStyleMode::CurveComponent
171     Записывает в OutIconWidget значение SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.8")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity(InCurveSelectionTreeNode->GetCurveColor())
177     Записывает в OutDisplayNameWidget значение SNew(SBox) .VAlign(VAlign_Center) .MinDesiredHeight(22) [ SNew(STextBlock) .Text(InCurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetDisplayName) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.CurveOverview.CurveComponentText") ]
187     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-401188"></a>

## FNiagaraCurveOverviewTreeItem::GetWidgetsforNode::__anonfa0ab2020102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 80 · function

```
FNiagaraCurveOverviewTreeItem::GetWidgetsforNode::__anonfa0ab2020102()
```

Лямбда AST · строки 80–87

```
79 Захват лямбды — [CurveSelectionTreeNodeWeak]
81 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> PinnedCurveSelectionTreeNode = CurveSelectionTreeNodeWeak.Pin();
82 Возвращает CurveSelectionTreeNodeWeak.IsValid() ? FText::Format(LOCTEXT("ModuleToolTipFormat", "{0} - {1}"), PinnedCurveSelectionTreeNode->GetParent().IsValid() ? PinnedCurveSelectionTreeNode->GetParent()->GetDisplayName() : LOCTEXT("UknownScript", "Unknown Script"), PinnedCurveSelectionTreeNode->GetDisplayName()) : FText()
```

<a id="sym-401189"></a>

## FNiagaraCurveOverviewTreeItem::GenerateCurveEditorTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 192 · function

```
TSharedPtr<SWidget> FNiagaraCurveOverviewTreeItem::GenerateCurveEditorTreeWidget(const FName & InColumnName,TWeakPtr<FCurveEditor> InCurveEditor,FCurveEditorTreeItemID InTreeItemID,const TSharedRef<ITableRow> & TableRow)
```

AST · строки 192–303

```
194 Если (InColumnName == ColumnNames.Label)
196   Объявляет — TSharedRef<SHorizontalBox> LabelBox = SNew(SHorizontalBox) .IsEnabled(CurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetIsEnabledAndParentIsEnabled);
198   Объявляет — auto AddWidgetsToLabelBox = [LabelBox](TSharedRef<FNiagaraCurveSelectionTreeNode> InCurveSelectionTreeNode) { TSharedPtr<SWidget> IconWidget; TSharedPtr<SWidget> DisplayNameWidget; TSharedPtr<SWidget> SecondaryIconWidget; TSharedPtr<SWidget> SecondaryDisplayNameWidget; GetWidgetsforNode(InCurveSelectionTreeNode, IconWidget, DisplayNameWidget, SecondaryIconWidget, SecondaryDisplayNameWidget); if (IconWidget.IsValid()) { LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SBox) .WidthOverride(FNiagaraEditorWidgetsStyle::Get().GetFloat("NiagaraEditor.Stack.IconHighlightedSize")) .HeightOverride(22) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ IconWidget.ToSharedRef() ] ]; } if (DisplayNameWidget.IsValid()) { LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 5, 0) [ DisplayNameWidget.ToSharedRef() ]; } if (SecondaryIconWidget.IsValid()) { LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SBox) .WidthOverride(FNiagaraEditorWidgetsStyle::Get().GetFloat("NiagaraEditor.Stack.IconHighlightedSize")) .HeightOverride(22) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SecondaryIconWidget.ToSharedRef() ] ]; } if (SecondaryDisplayNameWidget.IsValid()) { LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 7, 0) [ SecondaryDisplayNameWidget.ToSharedRef() ]; } };
262   Если (CurveSelectionTreeNode->GetStyleMode() == ENiagaraCurveSelectionNodeStyleMode::DataInterface || CurveSelectionTreeNode->GetStyleMode() == ENiagaraCurveSelectionNodeStyleMode::DynamicInput)
265     Объявляет — TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> InputNodes;
266     Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> CurrentNode = CurveSelectionTreeNode;
267     Цикл с условием — while (CurrentNode.IsValid())
269       Вызывает InputNodes.Insert(CurrentNode.ToSharedRef(), 0)
270       Если (CurrentNode->GetParent().IsValid() && CurrentNode->GetParent()->GetStyleMode() == ENiagaraCurveSelectionNodeStyleMode::DynamicInput && CurrentNode->GetParent()->GetShowInTree() == false)
272         Записывает в CurrentNode значение CurrentNode->GetParent()
274       Иначе
276         Записывает в CurrentNode значение nullptr
280     Перебор — for (TSharedRef<FNiagaraCurveSelectionTreeNode> InputNode : InputNodes)
282       Вызывает AddWidgetsToLabelBox(InputNode)
285   Иначе
287     Вызывает AddWidgetsToLabelBox(CurveSelectionTreeNode)
290   Если (CurveSelectionTreeNode->GetToolTipText().IsEmptyOrWhitespace() == false)
292     Вызывает LabelBox->SetToolTipText(CurveSelectionTreeNode->GetToolTipText())
295   Возвращает LabelBox
297 Иначе
297   Если (InColumnName == ColumnNames.PinHeader)
299     Возвращает SNew(SCurveEditorTreePin, InCurveEditor, InTreeItemID, TableRow)
302 Возвращает nullptr
```

<a id="sym-401190"></a>

## FNiagaraCurveOverviewTreeItem::GenerateCurveEditorTreeWidget::__anonfa0ab2020202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 199 · function

```
FNiagaraCurveOverviewTreeItem::GenerateCurveEditorTreeWidget::__anonfa0ab2020202(TSharedRef<FNiagaraCurveSelectionTreeNode> InCurveSelectionTreeNode)
```

Лямбда AST · строки 199–260

```
198 Захват лямбды — [LabelBox]
200 Объявляет — TSharedPtr<SWidget> IconWidget;
201 Объявляет — TSharedPtr<SWidget> DisplayNameWidget;
202 Объявляет — TSharedPtr<SWidget> SecondaryIconWidget;
203 Объявляет — TSharedPtr<SWidget> SecondaryDisplayNameWidget;
204 Вызывает GetWidgetsforNode(InCurveSelectionTreeNode, IconWidget, DisplayNameWidget, SecondaryIconWidget, SecondaryDisplayNameWidget)
205 Если (IconWidget.IsValid())
207   Операция — LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(SBox) .WidthOverride(FNiagaraEditorWidgetsStyle::Get().GetFloat("NiagaraEditor.Stack.IconHighlightedSize")) .HeightOverride(22) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ IconWidget.ToSharedRef() ] ]
222 Если (DisplayNameWidget.IsValid())
224   Операция — LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 5, 0) [ DisplayNameWidget.ToSharedRef() ]
232 Если (SecondaryIconWidget.IsValid())
234   Операция — LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 2, 0) [ SNew(SBox) .WidthOverride(FNiagaraEditorWidgetsStyle::Get().GetFloat("NiagaraEditor.Stack.IconHighlightedSize")) .HeightOverride(22) .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SecondaryIconWidget.ToSharedRef() ] ]
250 Если (SecondaryDisplayNameWidget.IsValid())
252   Операция — LabelBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 7, 0) [ SecondaryDisplayNameWidget.ToSharedRef() ]
```

<a id="sym-401191"></a>

## FNiagaraCurveOverviewTreeItem::CreateCurveModels

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 305 · function

```
void FNiagaraCurveOverviewTreeItem::CreateCurveModels(TArray<TUniquePtr<FCurveModel>> & OutCurveModels)
```

AST · строки 305–317

```
307 Если (CurveSelectionTreeNode->GetCurve() != nullptr && CurveSelectionTreeNode->GetCurveDataInterface().IsValid())
309   Объявляет — TUniquePtr<FRichCurveEditorModelRaw> NewCurve = MakeUnique<FRichCurveEditorModelRaw>(CurveSelectionTreeNode->GetCurve(), CurveSelectionTreeNode->GetCurveDataInterface().Get());
310   Вызывает NewCurve->SetShortDisplayName(CurveSelectionTreeNode->GetDisplayName())
311   Вызывает NewCurve->SetChannelName(CurveSelectionTreeNode->GetCurveName())
312   Вызывает NewCurve->SetColor(CurveSelectionTreeNode->GetCurveColor())
313   Вызывает NewCurve->OnCurveModified().AddSP(CurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::NotifyCurveChanged)
314   Вызывает NewCurve->SetIsReadOnly(TAttribute<bool>::Create(TAttribute<bool>::FGetter::CreateSP(CurveSelectionTreeNode, &FNiagaraCurveSelectionTreeNode::GetCurveIsReadOnly)))
315   Вызывает OutCurveModels.Add(MoveTemp(NewCurve))
```

<a id="sym-401192"></a>

## FNiagaraCurveOverviewTreeItem::PassesFilter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 319 · function

```
bool FNiagaraCurveOverviewTreeItem::PassesFilter(const FCurveEditorTreeFilter * InFilter) const
```

AST · строки 319–330

```
321 Объявляет — const FCurveEditorTreeTextFilter* Filter = static_cast<const FCurveEditorTreeTextFilter*>(InFilter);
322 Перебор — for (const FCurveEditorTreeTextFilterTerm& Term : Filter->GetTerms())
324   Если (NodeMatchesTextFilterTerm(Term))
326     Возвращает true
329 Возвращает false
```

<a id="sym-401193"></a>

## FNiagaraCurveOverviewTreeItem::CompareTreeItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 332 · function

```
bool FNiagaraCurveOverviewTreeItem::CompareTreeItems(const FCurveEditorTreeItem & ItemA,const FCurveEditorTreeItem & ItemB)
```

AST · строки 332–337

```
334 Объявляет — const FNiagaraCurveOverviewTreeItem& NiagaraItemA = static_cast<const FNiagaraCurveOverviewTreeItem&>(*ItemA.GetItem().Get());
335 Объявляет — const FNiagaraCurveOverviewTreeItem& NiagaraItemB = static_cast<const FNiagaraCurveOverviewTreeItem&>(*ItemB.GetItem().Get());
336 Возвращает NiagaraItemA.CompareTo(NiagaraItemB)
```

<a id="sym-401194"></a>

## FNiagaraCurveOverviewTreeItem::NodeMatchesTextFilterTerm

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 340 · function

```
bool FNiagaraCurveOverviewTreeItem::NodeMatchesTextFilterTerm(const FCurveEditorTreeTextFilterTerm & Term) const
```

AST · строки 340–361

```
342 Объявляет — bool bMatched = false;
343 Объявляет — TSharedPtr<FNiagaraCurveSelectionTreeNode> CurrentCurveSelecitonTreeNode = CurveSelectionTreeNode;
344 Перебор — for (const FCurveEditorTreeTextFilterToken& Token : Term.ChildToParentTokens)
346   Если (CurrentCurveSelecitonTreeNode.IsValid() == false)
349     Возвращает false
351   Иначе
351     Если (Token.Match(*CurrentCurveSelecitonTreeNode->GetDisplayName().ToString()) == false)
353       Возвращает false
356   Записывает в bMatched значение true
357   Записывает в CurrentCurveSelecitonTreeNode значение CurrentCurveSelecitonTreeNode->GetParent()
360 Возвращает bMatched
```

<a id="sym-401195"></a>

## FNiagaraCurveOverviewTreeItem::CompareTo

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 363 · function

```
bool FNiagaraCurveOverviewTreeItem::CompareTo(const FNiagaraCurveOverviewTreeItem & OtherItem) const
```

AST · строки 363–375

```
365 Объявляет — const TArray<int32>& SortIndices = CurveSelectionTreeNode->GetSortIndices();
366 Объявляет — const TArray<int32>& OtherSortIndices = OtherItem.CurveSelectionTreeNode->GetSortIndices();
367 Цикл — for (int32 i = 0; i < SortIndices.Num() && i < OtherSortIndices.Num(); ++i)
369   Если (SortIndices[i] < OtherSortIndices[i])
371     Возвращает true
374 Возвращает false
```

<a id="sym-401196"></a>

## SNiagaraCurveOverview::CreateCurveEditorTreeItemsRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 381 · function

```
void SNiagaraCurveOverview::CreateCurveEditorTreeItemsRecursive(FCurveEditorTreeItemID ParentTreeItemID,const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & CurveSelectionTreeNodes,TArray<FGuid> & LastCurveSelectionTreeNodeIds)
```

AST · строки 381–417

```
383 Перебор — for (TSharedRef<FNiagaraCurveSelectionTreeNode> CurveSelectionTreeNode : CurveSelectionTreeNodes)
385   Вызывает LastCurveSelectionTreeNodeIds.RemoveSwap(CurveSelectionTreeNode->GetNodeUniqueId())
387   Объявляет — FCurveEditorTreeItemID LastParentTreeItemId;
388   Объявляет — FCurveEditorTreeItem* ItemForTreeNode = nullptr;
389   Если (CurveSelectionTreeNode->GetShowInTree())
391     Объявляет — FCurveEditorTreeItemID TreeItemId;
392     Объявляет — FCurveEditorTreeItemID* ExistingTreeItemIdPtr = CurveTreeNodeIdToTreeItemIdMap.Find(CurveSelectionTreeNode->GetNodeUniqueId());
393     Если (ExistingTreeItemIdPtr != nullptr)
395       Записывает в TreeItemId значение *ExistingTreeItemIdPtr
396       Записывает в ItemForTreeNode значение &CurveEditor->GetTreeItem(TreeItemId)
398     Иначе
400       Объявляет — TSharedRef<FNiagaraCurveOverviewTreeItem> TreeItem = MakeShared<FNiagaraCurveOverviewTreeItem>(CurveSelectionTreeNode);
401       Объявляет — FCurveEditorTreeItem* NewItem = CurveEditor->AddTreeItem(ParentTreeItemID);
402       Вызывает NewItem->SetStrongItem(TreeItem)
403       Записывает в TreeItemId значение NewItem->GetID()
404       Вызывает CurveTreeNodeIdToTreeItemIdMap.Add(CurveSelectionTreeNode->GetNodeUniqueId(), TreeItemId)
405       Вызывает CurveEditorTree->SetItemExpansion(TreeItemId, CurveSelectionTreeNode->GetIsExpanded())
406       Записывает в ItemForTreeNode значение NewItem
408     Записывает в LastParentTreeItemId значение TreeItemId
410   Иначе
412     Записывает в LastParentTreeItemId значение ParentTreeItemID
415   Вызывает CreateCurveEditorTreeItemsRecursive(LastParentTreeItemId, CurveSelectionTreeNode->GetChildNodes(), LastCurveSelectionTreeNodeIds)
```

<a id="sym-401197"></a>

## SNiagaraCurveOverview::RefreshCurveEditorTreeItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 419 · function

```
void SNiagaraCurveOverview::RefreshCurveEditorTreeItems()
```

AST · строки 419–433

```
421 Объявляет — FScopedCurveEditorTreeEventGuard ScopedCurveEditorTreeEventGuard = CurveEditor->GetTree()->ScopedEventGuard();
423 Объявляет — TArray<FGuid> LastCurveSelectionTreeNodeIds;
424 Вызывает CurveTreeNodeIdToTreeItemIdMap.GetKeys(LastCurveSelectionTreeNodeIds)
425 Вызывает CreateCurveEditorTreeItemsRecursive(FCurveEditorTreeItemID::Invalid(), SystemViewModel->GetCurveSelectionViewModel()->GetRootNodes(), LastCurveSelectionTreeNodeIds)
427 Перебор — for (const FGuid& LastCurveSelectionTreeNodeId : LastCurveSelectionTreeNodeIds)
429   Объявляет — FCurveEditorTreeItemID UnusedTreeItemId = CurveTreeNodeIdToTreeItemIdMap.FindRef(LastCurveSelectionTreeNodeId);
430   Вызывает CurveEditor->RemoveTreeItem(UnusedTreeItemId)
431   Вызывает CurveTreeNodeIdToTreeItemIdMap.Remove(LastCurveSelectionTreeNodeId)
```

<a id="sym-401198"></a>

## SNiagaraCurveOverview::CurveSelectionViewModelRefreshed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 435 · function

```
void SNiagaraCurveOverview::CurveSelectionViewModelRefreshed()
```

Передаёт управление RefreshCurveEditorTreeItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает RefreshCurveEditorTreeItems()
```

<a id="sym-401199"></a>

## SNiagaraCurveOverview::CurveSelectionViewModelRequestSelectNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 440 · function

```
void SNiagaraCurveOverview::CurveSelectionViewModelRequestSelectNode(FGuid NodeIdToSelect)
```

AST · строки 440–467

```
442 Объявляет — FCurveEditorTreeItemID* TreeItemId = CurveTreeNodeIdToTreeItemIdMap.Find(NodeIdToSelect);
443 Если (TreeItemId != nullptr && TreeItemId->IsValid())
445   Объявляет — FCurveEditorTreeItem* TreeItem = CurveEditor->FindTreeItem(*TreeItemId);
446   Если (TreeItem != nullptr)
449     Объявляет — FCurveEditorTreeItem* CurrentTreeItem = TreeItem;
450     Цикл с условием — while (CurrentTreeItem != nullptr)
452       Вызывает CurveEditorTree->SetItemExpansion(CurrentTreeItem->GetID(), true)
453       Объявляет — FCurveEditorTreeItemID ParentId = CurrentTreeItem->GetParentID();
454       Записывает в CurrentTreeItem значение ParentId.IsValid() ? CurveEditor->FindTreeItem(ParentId) : nullptr
460     Объявляет — TArray<FCurveEditorTreeItemID> SelectedTreeItemIds;
461     Вызывает SelectedTreeItemIds.Add(*TreeItemId)
462     Вызывает CurveEditorTree->ClearSelection()
463     Вызывает CurveEditorTree->SetItemSelection(SelectedTreeItemIds, true, ESelectInfo::Direct)
464     Вызывает CurveEditorTree->SetItemExpansion(*TreeItemId, true)
```

<a id="sym-401200"></a>

## SNiagaraCurveOverview::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 469 · function

```
void SNiagaraCurveOverview::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel)
```

AST · строки 469–532

```
471 Записывает в SystemViewModel значение InSystemViewModel
472 Вызывает SystemViewModel->GetCurveSelectionViewModel()->OnRefreshed().AddSP(this, &SNiagaraCurveOverview::CurveSelectionViewModelRefreshed)
473 Вызывает SystemViewModel->GetCurveSelectionViewModel()->OnRequestSelectNode().AddSP(this, &SNiagaraCurveOverview::CurveSelectionViewModelRequestSelectNode)
475 Записывает в CurveEditor значение MakeShared<FCurveEditor>()
476 Объявляет — FCurveEditorInitParams InitParams;
477 Вызывает InitParams.ResolveCurveModelDelegate.BindStatic(&UE::NiagaraEditorWidgets::ResolveNiagaraCurveModel)
478 Вызывает CurveEditor->InitCurveEditor(InitParams)
479 Записывает в CurveEditor->GridLineLabelFormatXAttribute значение LOCTEXT("GridXLabelFormat", "{0}")
480 Вызывает CurveEditor->GetTree()->SetSortPredicate(FCurveEditorTree::FCurveTreeItemSortPredicate::CreateStatic(&FNiagaraCurveOverviewTreeItem::CompareTreeItems))
482 Записывает в CurveEditorPanel значение SNew(SCurveEditorPanel, CurveEditor.ToSharedRef()) .MinimumViewPanelHeight(0.0f) .TreeContent() [ SNew(SVerticalBox) // Search Box + SVerticalBox::Slot() .AutoHeight() [ SNew(SCurveEditorTreeTextFilter, CurveEditor) ] // Curve Tree + SVerticalBox::Slot() [ SAssignNew(CurveEditorTree, SCurveEditorTree, CurveEditor) .SelectColumnWidth(0.0f) .OnMouseButtonDoubleClick(this, &SNiagaraCurveOverview::CurveTreeItemDoubleClicked) ] // Search status + SVerticalBox::Slot() .AutoHeight() [ SNew(SCurveEditorTreeFilterStatusBar, CurveEditor) ] ]
511 Вызывает RefreshCurveEditorTreeItems()
513 Объявляет — FSlimHorizontalToolBarBuilder ToolBarBuilder(CurveEditorPanel->GetCommands(), FMultiBoxCustomization::None, CurveEditorPanel->GetToolbarExtender(), true);
514 Вызывает ToolBarBuilder.BeginSection("Asset")
515 Вызывает ToolBarBuilder.EndSection()
517 Объявляет — TSharedPtr<SOverlay> OverlayWidget;
518 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ ToolBarBuilder.MakeWidget() ] + SVerticalBox::Slot() .Padding(0, 0, 0, 5) [ CurveEditorPanel.ToSharedRef() ] ]
```

<a id="sym-401201"></a>

## SNiagaraCurveOverview::CurveTreeItemDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 534 · function

```
void SNiagaraCurveOverview::CurveTreeItemDoubleClicked(FCurveEditorTreeItemID TreeItemId)
```

AST · строки 534–553

```
536 Объявляет — const FCurveEditorTreeItem* TreeItem = CurveEditor->FindTreeItem(TreeItemId);
537 Если (TreeItem != nullptr)
539   Объявляет — TSharedPtr<ICurveEditorTreeItem> CurveEditorTreeItem = TreeItem->GetItem();
540   Если (CurveEditorTreeItem.IsValid())
542     Объявляет — TSharedPtr<FNiagaraCurveOverviewTreeItem> NiagaraCurveOverviewTreeItem = StaticCastSharedPtr<FNiagaraCurveOverviewTreeItem>(CurveEditorTreeItem);
543     Объявляет — TOptional<FObjectKey> DisplayedObjectKey = NiagaraCurveOverviewTreeItem->GetCurveSelectionTreeNode()->GetDisplayedObjectKey();
544     Если (DisplayedObjectKey.IsSet())
546       Вызывает SystemViewModel->GetSelectionViewModel()->EmptySelection()
547       Вызывает SystemViewModel->GetSelectionViewModel()->AddEntryToSelectionByDisplayedObjectKeyDeferred(DisplayedObjectKey.GetValue())
549       Вызывает SystemViewModel->GetDocumentViewModel()->DrawAttentionToPrimaryDocument()
```

<a id="sym-401202"></a>

## SNiagaraCurveOverview::~SNiagaraCurveOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.cpp, строка 555 · function

```
SNiagaraCurveOverview::~SNiagaraCurveOverview()
```

AST · строки 555–565

```
557 Если (SystemViewModel.IsValid())
559   Если (SystemViewModel->GetCurveSelectionViewModel() != nullptr)
561     Вызывает SystemViewModel->GetCurveSelectionViewModel()->OnRefreshed().RemoveAll(this)
563   Вызывает SystemViewModel.Reset()
```

<a id="sym-401203"></a>

## SNiagaraCurveOverview::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 19 · function

```
SNiagaraCurveOverview::SLATE_BEGIN_ARGS(SNiagaraCurveOverview)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-401204"></a>

## SNiagaraCurveOverview::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 20 · prototype

```
SNiagaraCurveOverview::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401205"></a>

## SNiagaraCurveOverview::~SNiagaraCurveOverview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 24 · prototype

```
SNiagaraCurveOverview::~SNiagaraCurveOverview()
```

[Разбор связанной реализации](symbols-0402.md#sym-401202)

<a id="sym-401206"></a>

## SNiagaraCurveOverview::CreateCurveEditorTreeItemsRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 27 · prototype

```
void SNiagaraCurveOverview::CreateCurveEditorTreeItemsRecursive(FCurveEditorTreeItemID ParentTreeItemID,const TArray<TSharedRef<FNiagaraCurveSelectionTreeNode>> & CurveSelectionTreeNodes,TArray<FGuid> & LastCurveSelectionTreeNodeIds)
```

[Разбор связанной реализации](symbols-0402.md#sym-401196)

<a id="sym-401207"></a>

## SNiagaraCurveOverview::RefreshCurveEditorTreeItems

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 29 · prototype

```
void SNiagaraCurveOverview::RefreshCurveEditorTreeItems()
```

[Разбор связанной реализации](symbols-0402.md#sym-401197)

<a id="sym-401208"></a>

## SNiagaraCurveOverview::CurveSelectionViewModelRefreshed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 31 · prototype

```
void SNiagaraCurveOverview::CurveSelectionViewModelRefreshed()
```

[Разбор связанной реализации](symbols-0402.md#sym-401198)

<a id="sym-401209"></a>

## SNiagaraCurveOverview::CurveSelectionViewModelRequestSelectNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 33 · prototype

```
void SNiagaraCurveOverview::CurveSelectionViewModelRequestSelectNode(FGuid NodeIdToSelect)
```

[Разбор связанной реализации](symbols-0402.md#sym-401199)

<a id="sym-401210"></a>

## SNiagaraCurveOverview::CurveTreeItemDoubleClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveOverview.h, строка 35 · prototype

```
void SNiagaraCurveOverview::CurveTreeItemDoubleClicked(FCurveEditorTreeItemID TreeItemId)
```

[Разбор связанной реализации](symbols-0402.md#sym-401201)

<a id="sym-401211"></a>

## SNiagaraCurveThumbnail::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.cpp, строка 8 · function

```
void SNiagaraCurveThumbnail::Construct(const FArguments & InArgs,const FRichCurve & CurveToDisplay)
```

AST · строки 8–36

```
10 Записывает в Width значение InArgs._Width
11 Записывает в Height значение InArgs._Height
13 Объявляет — float TimeMin;
14 Объявляет — float TimeMax;
15 Объявляет — float ValueMin;
16 Объявляет — float ValueMax;
17 Вызывает CurveToDisplay.GetTimeRange(TimeMin, TimeMax)
18 Вызывает CurveToDisplay.GetValueRange(ValueMin, ValueMax)
20 Объявляет — const float TimeRange = TimeMax - TimeMin;
21 Объявляет — const float ValueRange = ValueMax - ValueMin;
22 Если (!FMath::IsNearlyZero(TimeRange) && !FMath::IsNearlyZero(ValueRange))
24   Объявляет — constexpr int32 Points = 13;
25   Объявляет — const float TimeIncrement = TimeRange / (Points - 1);
26   Цикл — for (int32 i = 0; i < Points; i++)
28     Объявляет — const float Time = TimeMin + i * TimeIncrement;
29     Объявляет — const float Value = CurveToDisplay.Eval(Time);
31     Объявляет — const float NormalizedX = (Time - TimeMin) / TimeRange;
32     Объявляет — const float NormalizedY = (Value - ValueMin) / ValueRange;
33     Вызывает CurvePoints.Add(FVector2D(NormalizedX * Width, (1 - NormalizedY) * Height))
```

<a id="sym-401212"></a>

## SNiagaraCurveThumbnail::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.cpp, строка 38 · function

```
int32 SNiagaraCurveThumbnail::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 38–42

```
40 Вызывает FSlateDrawElement::MakeLines(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), CurvePoints, ESlateDrawEffect::None, InWidgetStyle.GetForegroundColor(), true, 2.0f)
41 Возвращает LayerId
```

<a id="sym-401213"></a>

## SNiagaraCurveThumbnail::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.cpp, строка 44 · function

```
FVector2D SNiagaraCurveThumbnail::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами Width, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FVector2D(Width, Height)
```

<a id="sym-401214"></a>

## SNiagaraCurveThumbnail::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.h, строка 16 · function

```
SNiagaraCurveThumbnail::SLATE_BEGIN_ARGS(SNiagaraCurveThumbnail)
```

AST · строки 16–20

```
17 Инициализирует — : _Width(16) , _Height(8)
19 Пустое тело функции.
```

<a id="sym-401215"></a>

## SNiagaraCurveThumbnail::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.h, строка 21 · prototype

```
SNiagaraCurveThumbnail::SLATE_ARGUMENT(float,Width)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-401216"></a>

## SNiagaraCurveThumbnail::OnPaint

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.h, строка 27 · prototype

```
int32 SNiagaraCurveThumbnail::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401212)

<a id="sym-401217"></a>

## SNiagaraCurveThumbnail::ComputeDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraCurveThumbnail.h, строка 28 · prototype

```
FVector2D SNiagaraCurveThumbnail::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401213)

<a id="sym-401218"></a>

## FNiagaraRendererStackEntryObserver::FNiagaraRendererStackEntryObserver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 25 · function

```
FNiagaraRendererStackEntryObserver::FNiagaraRendererStackEntryObserver()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-401219"></a>

## FNiagaraRendererStackEntryObserver::~FNiagaraRendererStackEntryObserver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 30 · function

```
FNiagaraRendererStackEntryObserver::~FNiagaraRendererStackEntryObserver()
```

AST · строки 30–42

```
32 Если (EmitterHandleViewModelWeak.IsValid())
34   Если (UNiagaraStackViewModel* StackViewModel = EmitterHandleViewModelWeak.Pin()->GetEmitterStackViewModel())
36     Вызывает StackViewModel->OnDataObjectChanged().RemoveAll(this)
37     Вызывает StackViewModel->OnStructureChanged().RemoveAll(this)
41 Вызывает UMaterial::OnMaterialCompilationFinished().RemoveAll(this)
```

<a id="sym-401220"></a>

## FNiagaraRendererStackEntryObserver::Initialize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 44 · function

```
void FNiagaraRendererStackEntryObserver::Initialize(TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 44–55

```
46 Записывает в EmitterHandleViewModelWeak значение InEmitterHandleViewModel
48 Если (UNiagaraStackViewModel* StackViewModel = EmitterHandleViewModelWeak.Pin()->GetEmitterStackViewModel())
50   Вызывает StackViewModel->OnDataObjectChanged().AddSP(this, &FNiagaraRendererStackEntryObserver::OnStackDataObjectChanged)
51   Вызывает StackViewModel->OnStructureChanged().AddSP(this, &FNiagaraRendererStackEntryObserver::OnRenderGroupStructureChanged)
54 Вызывает UMaterial::OnMaterialCompilationFinished().AddSP(this, &FNiagaraRendererStackEntryObserver::OnMaterialCompiled)
```

<a id="sym-401221"></a>

## FNiagaraRendererStackEntryObserver::OnRenderGroupStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 57 · function

```
void FNiagaraRendererStackEntryObserver::OnRenderGroupStructureChanged(ENiagaraStructureChangedFlags NiagaraStructureChangedFlags) const
```

Передаёт управление OnRenderersChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OnRenderersChanged.Broadcast()
```

<a id="sym-401222"></a>

## FNiagaraRendererStackEntryObserver::OnMaterialCompiled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 62 · function

```
void FNiagaraRendererStackEntryObserver::OnMaterialCompiled(class UMaterialInterface * MaterialInterface) const
```

AST · строки 62–93

```
64 Если (EmitterHandleViewModelWeak.IsValid())
66   Объявляет — bool bUsingThisMaterial = false;
67   Объявляет — TArray<UNiagaraStackEntry*> RendererPreviewStackEntries;
68   Вызывает EmitterHandleViewModelWeak.Pin()->GetRendererEntries(RendererPreviewStackEntries)
69   Объявляет — FNiagaraEmitterInstance* InInstance = EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetSimulation().IsValid() ? EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetSimulation().Pin().Get() : nullptr;
70   Перебор — for (UNiagaraStackEntry* Entry : RendererPreviewStackEntries)
72     Объявляет — UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(Entry);
73     Объявляет — UNiagaraRendererProperties* RendererProperties = RendererItem ? RendererItem->GetRendererProperties() : nullptr;
74     Если (RendererProperties == nullptr)
76       Переходит к следующей итерации — continue;
79     Объявляет — TArray<UMaterialInterface*> Materials;
80     Вызывает RendererProperties->GetUsedMaterials(InInstance, Materials)
81     Если (Materials.Contains(MaterialInterface))
83       Записывает в bUsingThisMaterial значение true
84       Выходит из ближайшего цикла или switch — break;
88   Если (bUsingThisMaterial)
90     Вызывает OnRenderersChanged.Broadcast()
```

<a id="sym-401223"></a>

## FNiagaraRendererStackEntryObserver::OnStackDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 95 · function

```
void FNiagaraRendererStackEntryObserver::OnStackDataObjectChanged(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange NiagaraDataObjectChange) const
```

AST · строки 95–105

```
97 Перебор — for (UObject* ChangedObject : ChangedObjects)
99   Если (ChangedObject->IsA<UNiagaraRendererProperties>())
101     Вызывает OnRenderersChanged.Broadcast()
102     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-401224"></a>

## SNiagaraEmitterRendererThumbnails::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 107 · function

```
void SNiagaraEmitterRendererThumbnails::Construct(const FArguments & InArgs,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

AST · строки 107–122

```
109 Записывает в EmitterHandleViewModelWeak значение InEmitterHandleViewModel
110 Записывает в OnRendererThumbnailClickedDelegate значение InArgs._OnRendererThumbnailClicked
112 Записывает в RendererObserver значение MakeShared<FNiagaraRendererStackEntryObserver>()
113 Вызывает RendererObserver->Initialize(InEmitterHandleViewModel)
114 Вызывает RendererObserver->OnRenderersChanged.AddSP(this, &SNiagaraEmitterRendererThumbnails::RefreshThumbnails)
116 Операция — ChildSlot [ SAssignNew(Content, SBox) ]
121 Вызывает RefreshThumbnails()
```

<a id="sym-401225"></a>

## SNiagaraEmitterRendererThumbnails::RefreshThumbnails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 124 · function

```
void SNiagaraEmitterRendererThumbnails::RefreshThumbnails()
```

AST · строки 124–208

```
126 Объявляет — TArray<UNiagaraStackEntry*> RendererPreviewStackEntries;
127 Вызывает EmitterHandleViewModelWeak.Pin()->GetRendererEntries(RendererPreviewStackEntries)
128 Объявляет — FNiagaraEmitterInstance* InInstance = EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetSimulation().IsValid() ? EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetSimulation().Pin().Get() : nullptr;
130 Объявляет — FToolBarBuilder ToolBarBuilder(nullptr, FMultiBoxCustomization::None, nullptr, true);
131 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
133 Цикл — for (int32 StackEntryIndex = 0; StackEntryIndex < RendererPreviewStackEntries.Num(); StackEntryIndex++)
135   Объявляет — UNiagaraStackEntry* Entry = RendererPreviewStackEntries[StackEntryIndex];
136   Объявляет — UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(Entry);
137   Объявляет — UNiagaraRendererProperties* RendererProperties = RendererItem ? RendererItem->GetRendererProperties() : nullptr;
138   Если (RendererProperties == nullptr)
140     Переходит к следующей итерации — continue;
143   Объявляет — TArray<TSharedPtr<SWidget>> Widgets;
144   Объявляет — TArray<TSharedPtr<SWidget>> TooltipWidgets;
145   Вызывает RendererProperties->GetRendererWidgets(InInstance, Widgets, UThumbnailManager::Get().GetSharedThumbnailPool())
146   Вызывает RendererProperties->GetRendererTooltipWidgets(InInstance, TooltipWidgets, UThumbnailManager::Get().GetSharedThumbnailPool())
148   Если (TooltipWidgets.Num() < Widgets.Num())
150     Вызывает UE_LOGF(LogNiagaraEditor, Warning, "Renderer(%ls) has a mismatch of widgets(%d) to tooltips(%d)", *GetFullNameSafe(RendererProperties), Widgets.Num(), TooltipWidgets.Num())
154   Если (Widgets.Num() == 0)
156     Вызывает RendererProperties->CreateDefaultRendererWidget(Widgets)
159   Цикл с условием — while ( TooltipWidgets.Num() < Widgets.Num() )
161     Объявляет — FText BaseText = LOCTEXT("DefaultRendererTooltip", "{0}");
162     Вызывает TooltipWidgets.Add(SNew(STextBlock).Text(FText::FormatOrdered(BaseText, RendererProperties->GetClass()->GetDisplayNameText())))
165   Цикл — for (int32 WidgetIndex = 0; WidgetIndex < Widgets.Num(); WidgetIndex++)
167     Вызывает SetupRendererThumbnailTooltip(Widgets[WidgetIndex], TooltipWidgets[WidgetIndex])
170     Объявляет — TSharedPtr<SWidget> RendererThumbnailWidget = SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .HeightOverride(RendererThumbnailSize) .WidthOverride(RendererThumbnailSize) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ Widgets[WidgetIndex].ToSharedRef() ] ];
184     Если (OnRendererThumbnailClickedDelegate.IsBound())
186       Записывает в RendererThumbnailWidget значение SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .ContentPadding(FMargin(1.f)) .OnClicked(this, &SNiagaraEmitterRendererThumbnails::OnRendererThumbnailClicked, RendererItem) [ RendererThumbnailWidget.ToSharedRef() ]
195     Вызывает ToolBarBuilder.AddWidget( RendererThumbnailWidget.ToSharedRef() )
201   Если (Widgets.Num() > 0 && StackEntryIndex < RendererPreviewStackEntries.Num() - 1)
203     Вызывает ToolBarBuilder.AddSeparator()
207 Вызывает Content->SetContent(ToolBarBuilder.MakeWidget())
```

<a id="sym-401226"></a>

## SNiagaraEmitterRendererThumbnails::SetupRendererThumbnailTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 210 · function

```
void SNiagaraEmitterRendererThumbnails::SetupRendererThumbnailTooltip(TSharedPtr<SWidget> InWidget,TSharedPtr<SWidget> InTooltipWidget)
```

AST · строки 210–239

```
212 Объявляет — TSharedPtr<SToolTip> ThumbnailTooltipWidget;
214 Если (InTooltipWidget->GetType() == TEXT("STextBlock"))
216   Записывает в ThumbnailTooltipWidget значение SNew(SToolTip) .Content() [ InTooltipWidget.ToSharedRef() ]
222 Иначе
224   Записывает в ThumbnailTooltipWidget значение SNew(SToolTip) .Content() [ SNew(SBox) .MaxDesiredHeight(64.0f) .MinDesiredHeight(64.0f) .MaxDesiredWidth(64.0f) .MinDesiredWidth(64.0f) [ InTooltipWidget.ToSharedRef() ] ]
238 Вызывает InWidget->SetToolTip(ThumbnailTooltipWidget)
```

<a id="sym-401227"></a>

## SNiagaraEmitterRendererThumbnails::OnRendererThumbnailClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.cpp, строка 241 · function

```
FReply SNiagaraEmitterRendererThumbnails::OnRendererThumbnailClicked(UNiagaraStackRendererItem * StackRendererItem) const
```

AST · строки 241–249

```
243 Если (OnRendererThumbnailClickedDelegate.IsBound())
245   Возвращает OnRendererThumbnailClickedDelegate.Execute(StackRendererItem)
248 Возвращает FReply::Unhandled()
```

<a id="sym-401228"></a>

## FNiagaraRendererStackEntryObserver::FNiagaraRendererStackEntryObserver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 17 · prototype

```
FNiagaraRendererStackEntryObserver::FNiagaraRendererStackEntryObserver()
```

[Разбор связанной реализации](symbols-0402.md#sym-401218)

<a id="sym-401229"></a>

## FNiagaraRendererStackEntryObserver::~FNiagaraRendererStackEntryObserver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 18 · prototype

```
FNiagaraRendererStackEntryObserver::~FNiagaraRendererStackEntryObserver()
```

[Разбор связанной реализации](symbols-0402.md#sym-401219)

<a id="sym-401230"></a>

## FNiagaraRendererStackEntryObserver::Initialize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 20 · prototype

```
void FNiagaraRendererStackEntryObserver::Initialize(TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401220)

<a id="sym-401231"></a>

## FNiagaraRendererStackEntryObserver::DECLARE_MULTICAST_DELEGATE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 22 · prototype

```
FNiagaraRendererStackEntryObserver::DECLARE_MULTICAST_DELEGATE(FOnRendererGroupStructureChanged)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRendererGroupStructureChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-401232"></a>

## FNiagaraRendererStackEntryObserver::OnRenderGroupStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 27 · prototype

```
void FNiagaraRendererStackEntryObserver::OnRenderGroupStructureChanged(ENiagaraStructureChangedFlags NiagaraStructureChangedFlags) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401221)

<a id="sym-401233"></a>

## FNiagaraRendererStackEntryObserver::OnMaterialCompiled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 28 · prototype

```
void FNiagaraRendererStackEntryObserver::OnMaterialCompiled(class UMaterialInterface * MaterialInterface) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401222)

<a id="sym-401234"></a>

## FNiagaraRendererStackEntryObserver::OnStackDataObjectChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 29 · prototype

```
void FNiagaraRendererStackEntryObserver::OnStackDataObjectChanged(TArray<UObject * > ChangedObjects,ENiagaraDataObjectChange NiagaraDataObjectChange) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401223)

<a id="sym-401235"></a>

## SNiagaraEmitterRendererThumbnails::DECLARE_DELEGATE_RetVal_OneParam

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 41 · prototype

```
SNiagaraEmitterRendererThumbnails::DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnRendererThumbnailClicked,UNiagaraStackRendererItem * StackRendererItem)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnRendererThumbnailClicked,UNiagaraStackRendererItem * StackRendererItem). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-401236"></a>

## SNiagaraEmitterRendererThumbnails::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 43 · function

```
SNiagaraEmitterRendererThumbnails::SLATE_BEGIN_ARGS(SNiagaraEmitterRendererThumbnails)
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-401237"></a>

## SNiagaraEmitterRendererThumbnails::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 45 · prototype

```
SNiagaraEmitterRendererThumbnails::SLATE_EVENT(FOnRendererThumbnailClicked,OnRendererThumbnailClicked)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-401238"></a>

## SNiagaraEmitterRendererThumbnails::RefreshThumbnails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 51 · prototype

```
UE_API void SNiagaraEmitterRendererThumbnails::RefreshThumbnails()
```

[Разбор связанной реализации](symbols-0402.md#sym-401225)

<a id="sym-401239"></a>

## SNiagaraEmitterRendererThumbnails::SetupRendererThumbnailTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 53 · prototype

```
UE_API void SNiagaraEmitterRendererThumbnails::SetupRendererThumbnailTooltip(TSharedPtr<SWidget> InWidget,TSharedPtr<SWidget> InTooltipWidget)
```

[Разбор связанной реализации](symbols-0402.md#sym-401226)

<a id="sym-401240"></a>

## SNiagaraEmitterRendererThumbnails::OnRendererThumbnailClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraEmitterRendererThumbnails.h, строка 54 · prototype

```
UE_API FReply SNiagaraEmitterRendererThumbnails::OnRendererThumbnailClicked(UNiagaraStackRendererItem * StackRendererItem) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401227)

<a id="sym-401241"></a>

## SNiagaraOverviewGraph::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 40 · function

```
void SNiagaraOverviewGraph::Construct(const FArguments & InArgs,TSharedRef<FNiagaraOverviewGraphViewModel> InViewModel,const FAssetData & InEditedAsset)
```

AST · строки 40–160

```
42 Записывает в ViewModel значение InViewModel
43 Вызывает ViewModel->GetNodeSelection()->OnSelectedObjectsChanged().AddSP(this, &SNiagaraOverviewGraph::ViewModelSelectionChanged)
44 Вызывает ViewModel->GetSystemViewModel()->OnPreClose().AddSP(this, &SNiagaraOverviewGraph::PreClose)
45 Вызывает ViewModel->OnNodesPasted().AddSP(this, &SNiagaraOverviewGraph::NodesPasted)
47 Записывает в bUpdatingViewModelSelectionFromGraph значение false
48 Записывает в bUpdatingGraphSelectionFromViewModel значение false
50 Объявляет — SGraphEditor::FGraphEditorEvents Events;
51 Записывает в Events.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &SNiagaraOverviewGraph::GraphSelectionChanged)
52 Записывает в Events.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SNiagaraOverviewGraph::OnCreateGraphActionMenu)
53 Записывает в Events.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &SNiagaraOverviewGraph::OnVerifyNodeTitle)
54 Записывает в Events.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &SNiagaraOverviewGraph::OnNodeTitleCommitted)
56 Объявляет — FGraphAppearanceInfo AppearanceInfo;
57 Если (ViewModel->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
59   Записывает в AppearanceInfo.CornerText значение LOCTEXT("NiagaraOverview_AppearanceCornerTextEmitter", "EMITTER")
62 Иначе
62   Если (ViewModel->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
64     Записывает в AppearanceInfo.CornerText значение LOCTEXT("NiagaraOverview_AppearanceCornerTextSystem", "SYSTEM")
66   Иначе
68     Вызывает ensureMsgf(false, TEXT("Encountered unhandled SystemViewModel Edit Mode!"))
69     Записывает в AppearanceInfo.CornerText значение LOCTEXT("NiagaraOverview_AppearanceCornerTextGeneric", "NIAGARA")
72 Объявляет — TSharedRef<SWidget> TitleBarWidget = SNew(SNiagaraOverviewGraphTitleBar, ViewModel->GetSystemViewModel(), InEditedAsset).Visibility(EVisibility::SelfHitTestInvisible);
74 Объявляет — TSharedRef<FUICommandList> Commands = ViewModel->GetCommands();
75 Вызывает Commands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnCreateComment))
78 Вызывает Commands->MapAction( FNiagaraEditorModule::Get().GetCommands().ZoomToFit, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::ZoomToFit))
81 Вызывает Commands->MapAction( FNiagaraEditorModule::Get().GetCommands().ZoomToFitAll, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::ZoomToFitAll))
85 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnAlignTop) )
89 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnAlignMiddle) )
93 Вызывает Commands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnAlignBottom) )
98 Вызывает Commands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnDistributeNodesH) )
102 Вызывает Commands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnDistributeNodesV) )
106 Вызывает Commands->MapAction(FNiagaraEditorCommands::Get().OpenAddEmitterMenu, FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OpenAddEmitterMenu), FCanExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::CanAddEmitters), FIsActionChecked(), FIsActionButtonVisible::CreateSP(this, &SNiagaraOverviewGraph::CanAddEmitters) )
113 Вызывает Commands->MapAction( FNiagaraEditorCommands::Get().HideDisabledModules, FExecuteAction::CreateLambda([this]() { UNiagaraStackEditorData& EditorData = ViewModel->GetSystemViewModel()->GetEditorData().GetStackEditorData(); EditorData.bHideDisabledModules = !EditorData.bHideDisabledModules; }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { UNiagaraStackEditorData& EditorData = ViewModel->GetSystemViewModel()->GetEditorData().GetStackEditorData(); return EditorData.bHideDisabledModules; }))
127 Записывает в GraphEditor значение SNew(SGraphEditor) .AdditionalCommands(Commands) .Appearance(AppearanceInfo) .TitleBar(TitleBarWidget) .GraphToEdit(ViewModel->GetGraph()) .GraphEvents(Events) .ShowGraphStateOverlay(false)
135 Вызывает GraphEditor->SetNodeFactory(MakeShared<FNiagaraOverviewGraphNodeFactory>())
137 Вызывает GraphEditor->GetCurrentGraph()->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &SNiagaraOverviewGraph::OnNodesCreated))
139 Объявляет — const UNiagaraEditorSettings* NiagaraSettings = GetDefault<UNiagaraEditorSettings>();
140 Объявляет — FNiagaraGraphViewSettings ViewSettings = ViewModel->GetViewSettings();
141 Если (NiagaraSettings->bAlwaysZoomToFitSystemGraph == false && ViewSettings.IsValid())
143   Вызывает GraphEditor->SetViewLocation(ViewSettings.GetLocation(), ViewSettings.GetZoom())
144   Записывает в ZoomToFitFrameDelay значение 0
146 Иначе
151   Записывает в ZoomToFitFrameDelay значение 2
154 Вызывает GraphEditor->GetCurrentGraph()->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &SNiagaraOverviewGraph::OnNodesCreated))
156 Операция — ChildSlot [ GraphEditor.ToSharedRef() ]
```

<a id="sym-401242"></a>

## SNiagaraOverviewGraph::Construct::__anoncb4b59af0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 116 · function

```
SNiagaraOverviewGraph::Construct::__anoncb4b59af0102()
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [this]
117 Объявляет — UNiagaraStackEditorData& EditorData = ViewModel->GetSystemViewModel()->GetEditorData().GetStackEditorData();
118 Записывает в EditorData.bHideDisabledModules значение !EditorData.bHideDisabledModules
```

<a id="sym-401243"></a>

## SNiagaraOverviewGraph::Construct::__anoncb4b59af0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 122 · function

```
SNiagaraOverviewGraph::Construct::__anoncb4b59af0202()
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [this]
123 Объявляет — UNiagaraStackEditorData& EditorData = ViewModel->GetSystemViewModel()->GetEditorData().GetStackEditorData();
124 Возвращает EditorData.bHideDisabledModules
```

<a id="sym-401244"></a>

## SNiagaraOverviewGraph::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 162 · function

```
void SNiagaraOverviewGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 162–172

```
164 Если (ZoomToFitFrameDelay > 0)
166   Операция — ZoomToFitFrameDelay--
167   Если (ZoomToFitFrameDelay == 0)
169     Вызывает GraphEditor->ZoomToFit(false)
```

<a id="sym-401245"></a>

## SNiagaraOverviewGraph::ViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 174 · function

```
void SNiagaraOverviewGraph::ViewModelSelectionChanged()
```

AST · строки 174–192

```
176 Если (bUpdatingViewModelSelectionFromGraph == false)
178   Если (FNiagaraEditorUtilities::SetsMatch(GraphEditor->GetSelectedNodes(), ViewModel->GetNodeSelection()->GetSelectedObjectsResolved()) == false)
180     Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingGraphSelectionFromViewModel, true);
181     Вызывает GraphEditor->ClearSelectionSet()
182     Перебор — for (UObject* SelectedNode : ViewModel->GetNodeSelection()->GetSelectedObjectsResolved())
184       Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(SelectedNode);
185       Если (GraphNode != nullptr)
187         Вызывает GraphEditor->SetNodeSelection(GraphNode, true)
```

<a id="sym-401246"></a>

## SNiagaraOverviewGraph::GraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 194 · function

```
void SNiagaraOverviewGraph::GraphSelectionChanged(const TSet<UObject * > & SelectedNodes)
```

AST · строки 194–208

```
196 Если (bUpdatingGraphSelectionFromViewModel == false)
198   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingViewModelSelectionFromGraph, true);
199   Если (SelectedNodes.Num() == 0)
201     Вызывает ViewModel->GetNodeSelection()->ClearSelectedObjects()
203   Иначе
205     Вызывает ViewModel->GetNodeSelection()->SetSelectedObjects(SelectedNodes)
```

<a id="sym-401247"></a>

## SNiagaraOverviewGraph::PreClose

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 210 · function

```
void SNiagaraOverviewGraph::PreClose()
```

AST · строки 210–219

```
212 Если (ViewModel.IsValid() && GraphEditor.IsValid())
214   Объявляет — FVector2f Location;
215   Объявляет — float Zoom;
216   Вызывает GraphEditor->GetViewLocation(Location, Zoom)
217   Вызывает ViewModel->SetViewSettings(FNiagaraGraphViewSettings(Location, Zoom))
```

<a id="sym-401248"></a>

## SNiagaraOverviewGraph::OpenAddEmitterMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 221 · function

```
void SNiagaraOverviewGraph::OpenAddEmitterMenu()
```

AST · строки 221–237

```
223 Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
224 Объявляет — TSharedPtr<SWindow> ParentWindow = MainFrame.GetParentWindow();
226 Объявляет — FSoftObjectPath Path = GetDefault<UNiagaraEditorSettings>()->EmitterAssetWizardConfiguration;
227 Объявляет — UObject* ConfigUObject = Path.TryLoad();
228 Если (UTaggedAssetBrowserConfiguration* ConfigurationAsset = Cast<UTaggedAssetBrowserConfiguration>(ConfigUObject))
230   Объявляет — TSharedRef<SWindow> AddEmitterWindow = SNew(SNiagaraAddEmitterToSystemWindow, *ConfigurationAsset, ViewModel->GetSystemViewModel());
231   Вызывает FSlateApplication::Get().AddModalWindow(AddEmitterWindow, ParentWindow)
233 Иначе
235   Вызывает UE_LOGFMT(LogNiagaraEditor, Warning, "Could not find emitter wizard configuration asset. Check Niagara Editor settings under Project Settings")
```

<a id="sym-401249"></a>

## SNiagaraOverviewGraph::CanAddEmitters

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 239 · function

```
bool SNiagaraOverviewGraph::CanAddEmitters() const
```

AST · строки 239–242

```
241 Возвращает ViewModel->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? true : false
```

<a id="sym-401250"></a>

## SNiagaraOverviewGraph::OnCreateGraphActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 244 · function

```
FActionMenuContent SNiagaraOverviewGraph::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 244–299

```
246 Если (ViewModel->GetSystemViewModel()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
248   Объявляет — FMenuBuilder MenuBuilder(true, ViewModel->GetCommands(), TSharedPtr<FExtender>(), false, &FAppStyle::Get(), false);
250   Вызывает MenuBuilder.BeginSection(TEXT("NiagaraOverview_EditGraph"), LOCTEXT("EditGraph", "Edit Graph"))
252   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().OpenAddEmitterMenu)
253   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MinimalEmitterLabel", "Add minimal emitter"), FNiagaraEditorUtilities::Tooltips::GetMinimalEmitterCreationTooltip(), FSlateIcon(), FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnCreateEmptyEmitter))
258   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddStatelessEmitter", "Add lightweight emitter"), GetCreateStatelessEmitterTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnCreateStatelessEmitter), FCanExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::CanCreateStatelessEmitter) ) )
267   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CommentsLabel", "Add Comment"), LOCTEXT("AddCommentBoxToolTip", "Add a comment box"), FSlateIcon(), FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnCreateComment))
273   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearIsolatedLabel", "Clear Isolated"), LOCTEXT("ClearIsolatedToolTip", "Clear the current set of isolated emitters."), FSlateIcon(), FExecuteAction::CreateSP(this, &SNiagaraOverviewGraph::OnClearIsolated))
279   Вызывает MenuBuilder.EndSection()
281   Вызывает MenuBuilder.BeginSection(TEXT("NiagaraOverview_View"), LOCTEXT("View", "View"))
283   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ZoomToFit)
284   Вызывает MenuBuilder.AddMenuEntry(FNiagaraEditorCommands::Get().ZoomToFitAll)
286   Вызывает MenuBuilder.EndSection()
288   Вызывает MenuBuilder.BeginSection(TEXT("NiagaraOverview_Edit"), LOCTEXT("Edit", "Edit"))
290   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
292   Вызывает MenuBuilder.EndSection()
294   Объявляет — TSharedRef<SWidget> ActionMenu = MenuBuilder.MakeWidget();
296   Возвращает FActionMenuContent(ActionMenu, ActionMenu)
298 Возвращает FActionMenuContent(SNullWidget::NullWidget, SNullWidget::NullWidget)
```

<a id="sym-401251"></a>

## SNiagaraOverviewGraph::OnCreateEmptyEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 301 · function

```
void SNiagaraOverviewGraph::OnCreateEmptyEmitter()
```

AST · строки 301–304

```
303 Вызывает ViewModel->GetSystemViewModel()->AddMinimalEmitter()
```

<a id="sym-401252"></a>

## SNiagaraOverviewGraph::CanCreateStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 306 · function

```
bool SNiagaraOverviewGraph::CanCreateStatelessEmitter() const
```

AST · строки 306–309

```
308 Возвращает FNiagaraEditorUtilities::IsClassVisibileInGlobalFilter(UNiagaraStatelessEmitter::StaticClass())
```

<a id="sym-401253"></a>

## SNiagaraOverviewGraph::GetCreateStatelessEmitterTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 311 · function

```
FText SNiagaraOverviewGraph::GetCreateStatelessEmitterTooltip() const
```

AST · строки 311–316

```
313 Возвращает CanCreateStatelessEmitter() ? LOCTEXT("AddStatelessEmitterToolTip", "Adds a lightweight emitter without any modules or renderers.") : LOCTEXT("AddStatelessEmitterNotAllowedToolTip", "Lightweight emitters are not available due to project restrictions.")
```

<a id="sym-401254"></a>

## SNiagaraOverviewGraph::OnCreateStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 318 · function

```
void SNiagaraOverviewGraph::OnCreateStatelessEmitter()
```

AST · строки 318–321

```
320 Вызывает ViewModel->GetSystemViewModel()->AddStatelessEmitter()
```

<a id="sym-401255"></a>

## SNiagaraOverviewGraph::OnCreateComment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 323 · function

```
void SNiagaraOverviewGraph::OnCreateComment()
```

AST · строки 323–331

```
326 Если (ViewModel->GetSystemViewModel()->GetEditMode() != ENiagaraSystemViewModelEditMode::EmitterAsset)
328   Объявляет — FNiagaraSchemaAction_NewComment CommentAction = FNiagaraSchemaAction_NewComment(GraphEditor);
329   Вызывает CommentAction.PerformAction(ViewModel->GetGraph(), nullptr, GraphEditor->GetPasteLocation2f(), false)
```

<a id="sym-401256"></a>

## SNiagaraOverviewGraph::OnClearIsolated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 333 · function

```
void SNiagaraOverviewGraph::OnClearIsolated()
```

AST · строки 333–336

```
335 Вызывает ViewModel->GetSystemViewModel()->IsolateEmitters(TArray<FGuid>())
```

<a id="sym-401257"></a>

## SNiagaraOverviewGraph::OnVerifyNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 338 · function

```
bool SNiagaraOverviewGraph::OnVerifyNodeTitle(const FText & NewText,UEdGraphNode * Node,FText & OutErrorMessage) const
```

AST · строки 338–351

```
340 Объявляет — UNiagaraOverviewNode* NiagaraNode = Cast<UNiagaraOverviewNode>(Node);
341 Если (NiagaraNode != nullptr)
343   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> NodeEmitterHandleViewModel = ViewModel->GetSystemViewModel()->GetEmitterHandleViewModelById(NiagaraNode->GetEmitterHandleGuid());
344   Если (ensureMsgf(NodeEmitterHandleViewModel.IsValid(), TEXT("Failed to find EmitterHandleViewModel with matching Emitter GUID to Overview Node!")))
346     Возвращает NodeEmitterHandleViewModel->VerifyNameTextChanged(NewText, OutErrorMessage)
350 Возвращает true
```

<a id="sym-401258"></a>

## SNiagaraOverviewGraph::OnNodeTitleCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 353 · function

```
void SNiagaraOverviewGraph::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 353–386

```
355 Если (NodeBeingChanged)
358   Объявляет — bool bRename = true;
359   Объявляет — FText CurrentNodeTitleText = NodeBeingChanged->GetNodeTitle(ENodeTitleType::FullTitle);
360   Если (CurrentNodeTitleText.EqualTo(NewText))
362     Завершает вызов без значения
365   Если (NodeBeingChanged->IsA(UNiagaraOverviewNode::StaticClass()))
367     Объявляет — UNiagaraOverviewNode* OverviewNodeBeingChanged = Cast<UNiagaraOverviewNode>(NodeBeingChanged);
368     Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> NodeEmitterHandleViewModel = ViewModel->GetSystemViewModel()->GetEmitterHandleViewModelById(OverviewNodeBeingChanged->GetEmitterHandleGuid());
369     Если (ensureMsgf(NodeEmitterHandleViewModel.IsValid(), TEXT("Failed to find EmitterHandleViewModel with matching Emitter GUID to Overview Node!")))
371       Вызывает NodeEmitterHandleViewModel->OnNameTextComitted(NewText, CommitInfo)
373     Иначе
375       Записывает в bRename значение false
379   Если (bRename)
381     Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
382     Вызывает NodeBeingChanged->Modify()
383     Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-401259"></a>

## SNiagaraOverviewGraph::NodesPasted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 388 · function

```
void SNiagaraOverviewGraph::NodesPasted(const TSet<UEdGraphNode * > & PastedNodes)
```

AST · строки 388–395

```
390 Если (PastedNodes.Num() != 0)
392   Вызывает PositionPastedNodes(PastedNodes)
393   Вызывает GraphEditor->NotifyGraphChanged()
```

<a id="sym-401260"></a>

## SNiagaraOverviewGraph::PositionPastedNodes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 397 · function

```
void SNiagaraOverviewGraph::PositionPastedNodes(const TSet<UEdGraphNode * > & PastedNodes)
```

AST · строки 397–420

```
399 Объявляет — FVector2f AvgNodePosition(0.0f, 0.0f);
401 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
403   Обновляет AvgNodePosition.X операцией += с PastedNode->NodePosX
404   Обновляет AvgNodePosition.Y операцией += с PastedNode->NodePosY
407 Объявляет — float InvNumNodes = 1.0f / float(PastedNodes.Num());
408 Обновляет AvgNodePosition.X операцией *= с InvNumNodes
409 Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
411 Объявляет — FVector2f PasteLocation = GraphEditor->GetPasteLocation2f();
412 Перебор — for (UEdGraphNode* PastedNode : PastedNodes)
415   Записывает в PastedNode->NodePosX значение (PastedNode->NodePosX - AvgNodePosition.X) + PasteLocation.X
416   Записывает в PastedNode->NodePosY значение (PastedNode->NodePosY - AvgNodePosition.Y) + PasteLocation.Y
418   Вызывает PastedNode->SnapToGrid(16)
```

<a id="sym-401261"></a>

## SNiagaraOverviewGraph::ZoomToFit

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 422 · function

```
void SNiagaraOverviewGraph::ZoomToFit()
```

Передаёт управление GraphEditor->ZoomToFit с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает GraphEditor->ZoomToFit(true)
```

<a id="sym-401262"></a>

## SNiagaraOverviewGraph::ZoomToFitAll

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 427 · function

```
void SNiagaraOverviewGraph::ZoomToFitAll()
```

Передаёт управление GraphEditor->ZoomToFit с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает GraphEditor->ZoomToFit(false)
```

<a id="sym-401263"></a>

## SNiagaraOverviewGraph::OnAlignTop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 433 · function

```
void SNiagaraOverviewGraph::OnAlignTop()
```

AST · строки 433–439

```
435 Если (GraphEditor.IsValid())
437   Вызывает GraphEditor->OnAlignTop()
```

<a id="sym-401264"></a>

## SNiagaraOverviewGraph::OnAlignMiddle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 441 · function

```
void SNiagaraOverviewGraph::OnAlignMiddle()
```

AST · строки 441–447

```
443 Если (GraphEditor.IsValid())
445   Вызывает GraphEditor->OnAlignMiddle()
```

<a id="sym-401265"></a>

## SNiagaraOverviewGraph::OnAlignBottom

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 449 · function

```
void SNiagaraOverviewGraph::OnAlignBottom()
```

AST · строки 449–455

```
451 Если (GraphEditor.IsValid())
453   Вызывает GraphEditor->OnAlignBottom()
```

<a id="sym-401266"></a>

## SNiagaraOverviewGraph::OnDistributeNodesH

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 457 · function

```
void SNiagaraOverviewGraph::OnDistributeNodesH()
```

AST · строки 457–463

```
459 Если (GraphEditor.IsValid())
461   Вызывает GraphEditor->OnDistributeNodesH()
```

<a id="sym-401267"></a>

## SNiagaraOverviewGraph::OnDistributeNodesV

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 465 · function

```
void SNiagaraOverviewGraph::OnDistributeNodesV()
```

AST · строки 465–471

```
467 Если (GraphEditor.IsValid())
469   Вызывает GraphEditor->OnDistributeNodesV()
```

<a id="sym-401268"></a>

## SNiagaraOverviewGraph::OnNodesCreated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.cpp, строка 473 · function

```
void SNiagaraOverviewGraph::OnNodesCreated(const FEdGraphEditAction & Action)
```

AST · строки 473–493

```
475 Если ((Action.Action & GRAPHACTION_AddNode) != 0)
477   Объявляет — FVector2f PasteLocation = GraphEditor->GetPasteLocation2f();
478   Объявляет — int32 NodeCounter = 0;
480   Перебор — for(const UEdGraphNode* NewNode : Action.Nodes)
482     Объявляет — UEdGraphNode* EditableNode = const_cast<UEdGraphNode*>(NewNode);
483     Записывает в EditableNode->NodePosX значение PasteLocation.X + NodeCounter * 300.f
484     Записывает в EditableNode->NodePosY значение PasteLocation.Y
485     Операция — NodeCounter++
488   Если (Action.Nodes.Num() == 1)
490     Вызывает GraphEditor->JumpToNode(Action.Nodes.Array()[0])
```

<a id="sym-401269"></a>

## SNiagaraOverviewGraph::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 18 · function

```
SNiagaraOverviewGraph::SLATE_BEGIN_ARGS(SNiagaraOverviewGraph)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-401270"></a>

## SNiagaraOverviewGraph::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 19 · prototype

```
SNiagaraOverviewGraph::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401271"></a>

## SNiagaraOverviewGraph::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 23 · prototype

```
void SNiagaraOverviewGraph::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0402.md#sym-401244)

<a id="sym-401272"></a>

## SNiagaraOverviewGraph::ViewModelSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 26 · prototype

```
void SNiagaraOverviewGraph::ViewModelSelectionChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401245)

<a id="sym-401273"></a>

## SNiagaraOverviewGraph::GraphSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 28 · prototype

```
void SNiagaraOverviewGraph::GraphSelectionChanged(const TSet<UObject * > & SelectedNodes)
```

[Разбор связанной реализации](symbols-0402.md#sym-401246)

<a id="sym-401274"></a>

## SNiagaraOverviewGraph::PreClose

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 30 · prototype

```
void SNiagaraOverviewGraph::PreClose()
```

[Разбор связанной реализации](symbols-0402.md#sym-401247)

<a id="sym-401275"></a>

## SNiagaraOverviewGraph::OpenAddEmitterMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 32 · prototype

```
void SNiagaraOverviewGraph::OpenAddEmitterMenu()
```

[Разбор связанной реализации](symbols-0402.md#sym-401248)

<a id="sym-401276"></a>

## SNiagaraOverviewGraph::CanAddEmitters

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 33 · prototype

```
bool SNiagaraOverviewGraph::CanAddEmitters() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401249)

<a id="sym-401277"></a>

## SNiagaraOverviewGraph::OnCreateGraphActionMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 36 · prototype

```
FActionMenuContent SNiagaraOverviewGraph::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0402.md#sym-401250)

Комментарий исходника

```
Called to create context menu when right-clicking on graph
```

<a id="sym-401278"></a>

## SNiagaraOverviewGraph::OnCreateEmptyEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 38 · prototype

```
void SNiagaraOverviewGraph::OnCreateEmptyEmitter()
```

[Разбор связанной реализации](symbols-0402.md#sym-401251)

<a id="sym-401279"></a>

## SNiagaraOverviewGraph::CanCreateStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 39 · prototype

```
bool SNiagaraOverviewGraph::CanCreateStatelessEmitter() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401252)

<a id="sym-401280"></a>

## SNiagaraOverviewGraph::GetCreateStatelessEmitterTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 40 · prototype

```
FText SNiagaraOverviewGraph::GetCreateStatelessEmitterTooltip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401253)

<a id="sym-401281"></a>

## SNiagaraOverviewGraph::OnCreateStatelessEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 41 · prototype

```
void SNiagaraOverviewGraph::OnCreateStatelessEmitter()
```

[Разбор связанной реализации](symbols-0402.md#sym-401254)

<a id="sym-401282"></a>

## SNiagaraOverviewGraph::OnCreateComment

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 42 · prototype

```
void SNiagaraOverviewGraph::OnCreateComment()
```

[Разбор связанной реализации](symbols-0402.md#sym-401255)

<a id="sym-401283"></a>

## SNiagaraOverviewGraph::OnClearIsolated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 43 · prototype

```
void SNiagaraOverviewGraph::OnClearIsolated()
```

[Разбор связанной реализации](symbols-0402.md#sym-401256)

<a id="sym-401284"></a>

## SNiagaraOverviewGraph::OnVerifyNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 45 · prototype

```
bool SNiagaraOverviewGraph::OnVerifyNodeTitle(const FText & NewText,UEdGraphNode * Node,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401257)

<a id="sym-401285"></a>

## SNiagaraOverviewGraph::OnNodeTitleCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 46 · prototype

```
void SNiagaraOverviewGraph::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0402.md#sym-401258)

<a id="sym-401286"></a>

## SNiagaraOverviewGraph::NodesPasted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 49 · prototype

```
void SNiagaraOverviewGraph::NodesPasted(const TSet<UEdGraphNode * > & PastedNodes)
```

[Разбор связанной реализации](symbols-0402.md#sym-401259)

Комментарий исходника

```
Called when nodes are pasted in the System Overview View Model.
```

<a id="sym-401287"></a>

## SNiagaraOverviewGraph::OnNodesCreated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 52 · prototype

```
void SNiagaraOverviewGraph::OnNodesCreated(const FEdGraphEditAction & Action)
```

[Разбор связанной реализации](symbols-0402.md#sym-401268)

Комментарий исходника

```
A callback function to position nodes after they've been created
```

<a id="sym-401288"></a>

## SNiagaraOverviewGraph::PositionPastedNodes

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 55 · prototype

```
void SNiagaraOverviewGraph::PositionPastedNodes(const TSet<UEdGraphNode * > & PastedNodes)
```

[Разбор связанной реализации](symbols-0402.md#sym-401260)

Комментарий исходника

```
Sets the position on a group of newly pasted nodes.
```

<a id="sym-401289"></a>

## SNiagaraOverviewGraph::ZoomToFit

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 57 · prototype

```
void SNiagaraOverviewGraph::ZoomToFit()
```

[Разбор связанной реализации](symbols-0402.md#sym-401261)

<a id="sym-401290"></a>

## SNiagaraOverviewGraph::ZoomToFitAll

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 58 · prototype

```
void SNiagaraOverviewGraph::ZoomToFitAll()
```

[Разбор связанной реализации](symbols-0402.md#sym-401262)

<a id="sym-401291"></a>

## SNiagaraOverviewGraph::OnAlignTop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 60 · prototype

```
void SNiagaraOverviewGraph::OnAlignTop()
```

[Разбор связанной реализации](symbols-0402.md#sym-401263)

<a id="sym-401292"></a>

## SNiagaraOverviewGraph::OnAlignMiddle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 61 · prototype

```
void SNiagaraOverviewGraph::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0402.md#sym-401264)

<a id="sym-401293"></a>

## SNiagaraOverviewGraph::OnAlignBottom

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 62 · prototype

```
void SNiagaraOverviewGraph::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0402.md#sym-401265)

<a id="sym-401294"></a>

## SNiagaraOverviewGraph::OnDistributeNodesH

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 64 · prototype

```
void SNiagaraOverviewGraph::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0402.md#sym-401266)

<a id="sym-401295"></a>

## SNiagaraOverviewGraph::OnDistributeNodesV

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraph.h, строка 65 · prototype

```
void SNiagaraOverviewGraph::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0402.md#sym-401267)

<a id="sym-401296"></a>

## SNiagaraOverviewGraphTitleBar::~SNiagaraOverviewGraphTitleBar

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 18 · function

```
SNiagaraOverviewGraphTitleBar::~SNiagaraOverviewGraphTitleBar()
```

Передаёт управление ClearListeners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает ClearListeners()
```

<a id="sym-401297"></a>

## SNiagaraOverviewGraphTitleBar::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 23 · function

```
void SNiagaraOverviewGraphTitleBar::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,const FAssetData & InEditedAsset)
```

AST · строки 23–33

```
25 Записывает в SystemViewModel значение InSystemViewModel
26 Записывает в EditedAsset значение InEditedAsset
28 Записывает в bScalabilityModeActive значение SystemViewModel.Pin()->GetScalabilityViewModel()->IsActive()
29 Вызывает SystemViewModel.Pin()->GetScalabilityViewModel()->OnScalabilityModeChanged().AddSP(this, &SNiagaraOverviewGraphTitleBar::OnUpdateScalabilityMode)
31 Вызывает AddAssetListeners()
32 Вызывает RebuildWidget()
```

<a id="sym-401298"></a>

## SNiagaraOverviewGraphTitleBar::RebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 35 · function

```
void SNiagaraOverviewGraphTitleBar::RebuildWidget()
```

AST · строки 35–169

```
37 Записывает в ContainerWidget значение SNew(SVerticalBox)
40 Если (bScalabilityModeActive && SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
42   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) [ SNew(SNiagaraSystemEffectTypeBar, SystemViewModel.Pin()->GetSystem()) ] ]
55 Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(SystemViewModel.Pin()->GetOverviewGraphViewModel().Get(), &FNiagaraOverviewGraphViewModel::GetDisplayName) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ]
71 Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::EmitterAsset)
73   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .ColorAndOpacity(this, &SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderColor) .Visibility(this, &SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderVisibility) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(this, &SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ]
92 Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
94   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .ColorAndOpacity(this, &SNiagaraOverviewGraphTitleBar::GetSystemSubheaderColor) .Visibility(this, &SNiagaraOverviewGraphTitleBar::GetSystemSubheaderVisibility) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(this, &SNiagaraOverviewGraphTitleBar::GetSystemSubheaderText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ]
113 Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
115   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .ColorAndOpacity(this, &SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderColor) .Visibility(this, &SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderVisibility) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(this, &SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ]
134 Если (SystemViewModel.IsValid() && SystemViewModel.Pin()->GetEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset)
136   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(TEXT("Graph.TitleBackground"))) .ColorAndOpacity(this, &SNiagaraOverviewGraphTitleBar::GetStatelessInfoHeaderColor) .Visibility(this, &SNiagaraOverviewGraphTitleBar::GetStatelessInfoVisibility) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(this, &SNiagaraOverviewGraphTitleBar::GetStatelessInfoText) .TextStyle(FAppStyle::Get(), TEXT("GraphBreadcrumbButtonText")) .Justification(ETextJustify::Center) ] ]
154 Если (bScalabilityModeActive)
156   Операция — ContainerWidget->AddSlot() .HAlign(HAlign_Fill) .Padding(5.f) .AutoHeight() [ SNew(SNiagaraScalabilityPreviewSettings, *SystemViewModel.Pin()->GetScalabilityViewModel()).Visibility(EVisibility::SelfHitTestInvisible) ]
165 Операция — ChildSlot [ ContainerWidget.ToSharedRef() ]
```

<a id="sym-401299"></a>

## SNiagaraOverviewGraphTitleBar::OnUpdateScalabilityMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 171 · function

```
void SNiagaraOverviewGraphTitleBar::OnUpdateScalabilityMode(bool bActive)
```

AST · строки 171–175

```
173 Записывает в bScalabilityModeActive значение bActive
174 Вызывает RebuildWidget()
```

<a id="sym-401300"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 177 · function

```
FText SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderText() const
```

AST · строки 177–183

```
179 Объявляет — int32 SearchLimit = GetDefault<UNiagaraEditorSettings>()->GetAssetStatsSearchLimit();
180 Объявляет — int32 AffectedAssets = GetEmitterAffectedAssets();
181 Объявляет — FText LimitReachedText = AffectedAssets >= SearchLimit ? LOCTEXT("EmitterSubheaderLimitReachedText", "more than ") : FText();
182 Возвращает FText::Format(LOCTEXT("EmitterSubheaderText", "Note: editing this emitter will affect {0}{1} dependent {1}|plural(one=asset,other=assets)! (across all versions)"), LimitReachedText, FText::AsNumber(AffectedAssets))
```

<a id="sym-401301"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 185 · function

```
EVisibility SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderVisibility() const
```

AST · строки 185–188

```
187 Возвращает GetEmitterAffectedAssets() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401302"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 190 · function

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderColor() const
```

AST · строки 190–193

```
192 Возвращает GetEmitterAffectedAssets() >= 5 ? FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.SystemOverview.AffectedAssetsWarningColor") : FLinearColor::White
```

<a id="sym-401303"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 195 · function

```
FText SNiagaraOverviewGraphTitleBar::GetSystemSubheaderText() const
```

AST · строки 195–217

```
197 Объявляет — TArray<FText> DeprecatedEmitterNames;
198 Если (SystemViewModel.IsValid())
200   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterModel : SystemViewModel.Pin()->GetEmitterHandleViewModels())
202     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterModel->GetEmitterHandle()->GetEmitterData())
204       Если (FVersionedNiagaraEmitterData* ParentData = EmitterData->GetParent().GetEmitterData())
206         Объявляет — bool bHasDeprecatedParentAsset = UE::UserAssetTags::HasUserAssetTag(EmitterData->GetParent().Emitter, "Deprecated");
208         Если (bHasDeprecatedParentAsset || ParentData->bDeprecated)
210           Вызывает DeprecatedEmitterNames.Add(FText::FromName(EmitterModel->GetName()))
216 Возвращает FText::Format(LOCTEXT("SystemSubheaderText", "The following emitters are marked as deprecated: {0}"), FText::Join(FText::FromString(", "), DeprecatedEmitterNames))
```

<a id="sym-401304"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 219 · function

```
EVisibility SNiagaraOverviewGraphTitleBar::GetSystemSubheaderVisibility() const
```

AST · строки 219–222

```
221 Возвращает IsUsingDeprecatedEmitter() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401305"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 224 · function

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetSystemSubheaderColor() const
```

AST · строки 224–227

```
226 Возвращает IsUsingDeprecatedEmitter() ? FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.SystemOverview.AffectedAssetsWarningColor") : FLinearColor::White
```

<a id="sym-401306"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 229 · function

```
EVisibility SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderVisibility() const
```

AST · строки 229–237

```
231 Если (SystemViewModel.IsValid())
233   Объявляет — const UNiagaraSystem& NiagaraSystem = SystemViewModel.Pin()->GetSystem();
234   Возвращает NiagaraSystem.GetCompileForEdit() ? EVisibility::Collapsed : EVisibility::Visible
236 Возвращает EVisibility::Collapsed
```

<a id="sym-401307"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 239 · function

```
FText SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderText() const
```

Возвращает результат LOCTEXT с аргументами "SystemInCompiledForPerformance", "Note: System is compiled for performance.  Edits may result in more compilation.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает LOCTEXT("SystemInCompiledForPerformance", "Note: System is compiled for performance.  Edits may result in more compilation.")
```

<a id="sym-401308"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoHeaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 244 · function

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetStatelessInfoHeaderColor() const
```

AST · строки 244–261

```
246 Если (SystemViewModel.IsValid())
248   Объявляет — const UNiagaraSystem& NiagaraSystem = SystemViewModel.Pin()->GetSystem();
249   Объявляет — const FNiagaraSystemStateData& SystemStateData = NiagaraSystem.GetSystemStateData();
250   Если (SystemStateData.bRunUpdateScript)
252     Возвращает FLinearColor::Red
254   Иначе
254     Если (SystemStateData.bRunSpawnScript)
256       Возвращает FLinearColor::Yellow
258   Возвращает FLinearColor::Green
260 Возвращает FLinearColor::White
```

<a id="sym-401309"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 263 · function

```
EVisibility SNiagaraOverviewGraphTitleBar::GetStatelessInfoVisibility() const
```

AST · строки 263–288

```
265 Если (SystemViewModel.IsValid())
267   Объявляет — const UNiagaraSystem& NiagaraSystem = SystemViewModel.Pin()->GetSystem();
268   Если (NiagaraSystem.GetEmitterHandles().Num() > 0)
270     Объявляет — bool bHasEnabledEmitters = false;
271     Перебор — for (const FNiagaraEmitterHandle& EmitterHandle : NiagaraSystem.GetEmitterHandles())
273       Если (EmitterHandle.GetIsEnabled() == false)
275         Переходит к следующей итерации — continue;
278       Записывает в bHasEnabledEmitters значение true
279       Если (EmitterHandle.GetEmitterMode() != ENiagaraEmitterMode::Stateless)
281         Возвращает EVisibility::Collapsed
284     Возвращает bHasEnabledEmitters ? EVisibility::Visible : EVisibility::Collapsed
287 Возвращает EVisibility::Collapsed
```

<a id="sym-401310"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 290 · function

```
FText SNiagaraOverviewGraphTitleBar::GetStatelessInfoText() const
```

AST · строки 290–307

```
292 Если (SystemViewModel.IsValid())
294   Объявляет — const UNiagaraSystem& NiagaraSystem = SystemViewModel.Pin()->GetSystem();
295   Объявляет — const FNiagaraSystemStateData& SystemStateData = NiagaraSystem.GetSystemStateData();
296   Если (SystemStateData.bRunUpdateScript)
298     Возвращает LOCTEXT("LWEInfo_WorstPerf", "Lightweight Performance: (Normal) Spawn & update scripts are running")
300   Иначе
300     Если (SystemStateData.bRunSpawnScript)
302       Возвращает LOCTEXT("LWEInfo_GoodPerf", "Lightweight Performance: (Good) Spawn script is running")
304   Возвращает LOCTEXT("LWEInfo_BestPerf", "Lightweight Performance: (Best) No scripts are running")
306 Возвращает FText::GetEmpty()
```

<a id="sym-401311"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 309 · function

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderColor() const
```

AST · строки 309–312

```
311 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.SystemOverview.AffectedAssetsWarningColor")
```

<a id="sym-401312"></a>

## SNiagaraOverviewGraphTitleBar::ResetAssetCount

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 314 · function

```
void SNiagaraOverviewGraphTitleBar::ResetAssetCount(const FAssetData &)
```

Передаёт управление EmitterAffectedAssets.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает EmitterAffectedAssets.Reset()
```

<a id="sym-401313"></a>

## SNiagaraOverviewGraphTitleBar::AddAssetListeners

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 319 · function

```
void SNiagaraOverviewGraphTitleBar::AddAssetListeners()
```

AST · строки 319–328

```
321 Если (EditedAsset.IsValid())
323   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
324   Вызывает AssetRegistry.OnAssetUpdated().AddRaw(this, &SNiagaraOverviewGraphTitleBar::ResetAssetCount)
325   Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &SNiagaraOverviewGraphTitleBar::ResetAssetCount)
326   Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &SNiagaraOverviewGraphTitleBar::ResetAssetCount)
```

<a id="sym-401314"></a>

## SNiagaraOverviewGraphTitleBar::ClearListeners

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 330 · function

```
void SNiagaraOverviewGraphTitleBar::ClearListeners()
```

AST · строки 330–339

```
332 Если (EditedAsset.IsValid())
334   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
335   Вызывает AssetRegistry.OnAssetUpdated().RemoveAll(this)
336   Вызывает AssetRegistry.OnAssetAdded().RemoveAll(this)
337   Вызывает AssetRegistry.OnAssetRemoved().RemoveAll(this)
```

<a id="sym-401315"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 341 · function

```
int32 SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets() const
```

AST · строки 341–378

```
343 Если (!EditedAsset.IsValid())
345   Возвращает 0
348 Объявляет — const UNiagaraEditorSettings* EditorSettings = GetDefault<UNiagaraEditorSettings>();
349 Если (EditorSettings->GetDisplayAffectedAssetStats() == false)
351   Возвращает 0
354 Если (!EmitterAffectedAssets.IsSet())
356   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
357   Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
358   Если (AssetRegistry.IsLoadingAssets())
361     Возвращает 0
364   Записывает в EmitterAffectedAssets значение FNiagaraEditorUtilities::GetReferencedAssetCount(EditedAsset, [](const FAssetData& AssetToCheck) { if (AssetToCheck.GetClass() == UNiagaraSystem::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::Count; } if (AssetToCheck.GetClass() == UNiagaraEmitter::StaticClass()) { return FNiagaraEditorUtilities::ETrackAssetResult::CountRecursive; } return FNiagaraEditorUtilities::ETrackAssetResult::Ignore; })
377 Возвращает EmitterAffectedAssets.Get(0)
```

<a id="sym-401316"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets::__anon661517860102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 365 · function

```
SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets::__anon661517860102(const FAssetData& AssetToCheck)
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — []
366 Если (AssetToCheck.GetClass() == UNiagaraSystem::StaticClass())
368   Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Count
370 Если (AssetToCheck.GetClass() == UNiagaraEmitter::StaticClass())
372   Возвращает FNiagaraEditorUtilities::ETrackAssetResult::CountRecursive
374 Возвращает FNiagaraEditorUtilities::ETrackAssetResult::Ignore
```

<a id="sym-401317"></a>

## SNiagaraOverviewGraphTitleBar::IsUsingDeprecatedEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.cpp, строка 380 · function

```
bool SNiagaraOverviewGraphTitleBar::IsUsingDeprecatedEmitter() const
```

AST · строки 380–397

```
382 Если (SystemViewModel.IsValid())
384   Перебор — for (TSharedRef<FNiagaraEmitterHandleViewModel> EmitterModel : SystemViewModel.Pin()->GetEmitterHandleViewModels())
386     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterModel->GetEmitterHandle()->GetEmitterData())
388       Если (FVersionedNiagaraEmitterData* ParentData = EmitterData->GetParent().GetEmitterData())
390         Объявляет — bool bHasDeprecatedParentAsset = UE::UserAssetTags::HasUserAssetTag(EmitterData->GetParent().Emitter, "Deprecated");
391         Возвращает ParentData->bDeprecated || bHasDeprecatedParentAsset
396 Возвращает false
```

<a id="sym-401318"></a>

## SNiagaraOverviewGraphTitleBar::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 19 · function

```
SNiagaraOverviewGraphTitleBar::SLATE_BEGIN_ARGS(SNiagaraOverviewGraphTitleBar)
```

AST · строки 19–21

```
20 Инициализирует — : _OverviewGraph(nullptr)
21 Пустое тело функции.
```

<a id="sym-401319"></a>

## SNiagaraOverviewGraphTitleBar::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 27 · prototype

```
void SNiagaraOverviewGraphTitleBar::Construct(const FArguments & InArgs,TSharedRef<FNiagaraSystemViewModel> InSystemViewModel,const FAssetData & InEditedAsset)
```

[Разбор связанной реализации](symbols-0402.md#sym-401297)

<a id="sym-401320"></a>

## SNiagaraOverviewGraphTitleBar::RebuildWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 29 · prototype

```
void SNiagaraOverviewGraphTitleBar::RebuildWidget()
```

[Разбор связанной реализации](symbols-0402.md#sym-401298)

<a id="sym-401321"></a>

## SNiagaraOverviewGraphTitleBar::OnUpdateScalabilityMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 37 · prototype

```
void SNiagaraOverviewGraphTitleBar::OnUpdateScalabilityMode(bool bActive)
```

[Разбор связанной реализации](symbols-0402.md#sym-401299)

<a id="sym-401322"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 39 · prototype

```
FText SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401300)

<a id="sym-401323"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 40 · prototype

```
EVisibility SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401301)

<a id="sym-401324"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 41 · prototype

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetEmitterSubheaderColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401302)

<a id="sym-401325"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 43 · prototype

```
FText SNiagaraOverviewGraphTitleBar::GetSystemSubheaderText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401303)

<a id="sym-401326"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 44 · prototype

```
EVisibility SNiagaraOverviewGraphTitleBar::GetSystemSubheaderVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401304)

<a id="sym-401327"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemSubheaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 45 · prototype

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetSystemSubheaderColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401305)

<a id="sym-401328"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 47 · prototype

```
EVisibility SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401306)

<a id="sym-401329"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 48 · prototype

```
FText SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401307)

<a id="sym-401330"></a>

## SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 49 · prototype

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetSystemCompileModeHeaderColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401311)

<a id="sym-401331"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoHeaderColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 51 · prototype

```
FLinearColor SNiagaraOverviewGraphTitleBar::GetStatelessInfoHeaderColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401308)

<a id="sym-401332"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 52 · prototype

```
EVisibility SNiagaraOverviewGraphTitleBar::GetStatelessInfoVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401309)

<a id="sym-401333"></a>

## SNiagaraOverviewGraphTitleBar::GetStatelessInfoText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 53 · prototype

```
FText SNiagaraOverviewGraphTitleBar::GetStatelessInfoText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401310)

<a id="sym-401334"></a>

## SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 55 · prototype

```
int32 SNiagaraOverviewGraphTitleBar::GetEmitterAffectedAssets() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401315)

<a id="sym-401335"></a>

## SNiagaraOverviewGraphTitleBar::IsUsingDeprecatedEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 56 · prototype

```
bool SNiagaraOverviewGraphTitleBar::IsUsingDeprecatedEmitter() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401317)

<a id="sym-401336"></a>

## SNiagaraOverviewGraphTitleBar::ResetAssetCount

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 57 · prototype

```
void SNiagaraOverviewGraphTitleBar::ResetAssetCount(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0402.md#sym-401312)

<a id="sym-401337"></a>

## SNiagaraOverviewGraphTitleBar::AddAssetListeners

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 58 · prototype

```
void SNiagaraOverviewGraphTitleBar::AddAssetListeners()
```

[Разбор связанной реализации](symbols-0402.md#sym-401313)

<a id="sym-401338"></a>

## SNiagaraOverviewGraphTitleBar::ClearListeners

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewGraphTitleBar.h, строка 59 · prototype

```
void SNiagaraOverviewGraphTitleBar::ClearListeners()
```

[Разбор связанной реализации](symbols-0402.md#sym-401314)

<a id="sym-401339"></a>

## SNiagaraOverviewInlineParameterBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 28 · function

```
void SNiagaraOverviewInlineParameterBox::Construct(const FArguments & InArgs,UNiagaraStackModuleItem & InStackModuleItem)
```

AST · строки 28–46

```
30 Записывает в ModuleItem значение &InStackModuleItem
32 Операция — ChildSlot .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(Container, SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ScrollBarThickness(FVector2D(2.f, 2.f)) .ScrollBarVisibility(EVisibility::Collapsed) .ConsumeMouseWheel(EConsumeMouseWheel::Always) ]
43 Вызывает ConstructChildren()
45 Вызывает ModuleItem->OnStructureChanged().AddSP(this, &SNiagaraOverviewInlineParameterBox::OnModuleItemStructureChanged)
```

<a id="sym-401340"></a>

## SNiagaraOverviewInlineParameterBox::~SNiagaraOverviewInlineParameterBox

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 48 · function

```
SNiagaraOverviewInlineParameterBox::~SNiagaraOverviewInlineParameterBox()
```

AST · строки 48–59

```
50 Перебор — for(TWeakObjectPtr<UNiagaraStackFunctionInput> BoundInput : BoundFunctionInputs)
52   Если (BoundInput.IsValid())
54     Вызывает BoundInput->OnValueChanged().RemoveAll(this)
58 Вызывает BoundFunctionInputs.Empty()
```

<a id="sym-401341"></a>

## SNiagaraOverviewInlineParameterBox::NavigateToStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 61 · function

```
FReply SNiagaraOverviewInlineParameterBox::NavigateToStack(TWeakObjectPtr<UNiagaraStackFunctionInput> FunctionInput)
```

AST · строки 61–85

```
64 Если (!ModuleItem.IsValid() || !FunctionInput.IsValid() || FunctionInput->IsFinalized())
66   Возвращает FReply::Handled()
69 Вызывает ModuleItem->GetSystemViewModel()->GetSelectionViewModel()->UpdateSelectedEntries({ModuleItem.Get()}, {}, true)
72 Объявляет — TWeakObjectPtr<UNiagaraStackFunctionInput> SubstituteEntry = FindSubstituteEntry(FunctionInput.Get());
73 Если (SubstituteEntry.IsValid())
75   Записывает в FunctionInput значение SubstituteEntry
78 Объявляет — FNiagaraStackEntrySelectionConfig Config;
79 Записывает в Config.bScrollToAndExpand значение true
80 Записывает в Config.bSelectRow значение true
81 Записывает в Config.bPulse значение true
82 Вызывает ModuleItem->GetSystemViewModel()->GetSelectionViewModel()->GetSelectionStackViewModel()->SelectStackEntry(FunctionInput.Get(), Config)
84 Возвращает FReply::Handled()
```

<a id="sym-401342"></a>

## SNiagaraOverviewInlineParameterBox::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 87 · function

```
void SNiagaraOverviewInlineParameterBox::ConstructChildren()
```

AST · строки 87–116

```
89 Вызывает Container->ClearChildren()
90 Вызывает ImageBrushes.Empty()
92 Перебор — for(TWeakObjectPtr<UNiagaraStackFunctionInput> BoundInput : BoundFunctionInputs)
94   Если (BoundInput.IsValid())
96     Вызывает BoundInput->OnValueChanged().RemoveAll(this)
99 Вызывает BoundFunctionInputs.Empty()
101 Объявляет — TArray<TSharedRef<SWidget>> ParameterWidgets = GenerateParameterWidgets();
103 Перебор — for (TSharedRef<SWidget> ParameterWidget : ParameterWidgets)
105   Операция — Container->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(1.f, 0.f)) [ ParameterWidget ]
114 Вызывает SetVisibility(ParameterWidgets.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed)
115 Вызывает Container->SetEnabled(ModuleItem->GetIsEnabledAndOwnerIsEnabled())
```

<a id="sym-401343"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 118 · function

```
TArray<TSharedRef<SWidget>> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets()
```

AST · строки 118–179

```
120 Объявляет — TArray<TSharedRef<SWidget>> ParameterWidgets;
123 Если (!ModuleItem.IsValid())
125   Возвращает ParameterWidgets
128 Объявляет — UNiagaraScriptSource* ScriptSource = CastChecked<UNiagaraScriptSource>(ModuleItem->GetModuleNode().GetFunctionScriptSource());
130 Если (ScriptSource == nullptr)
132   Возвращает ParameterWidgets
136 Объявляет — TMap<TSharedRef<SWidget>, int32> SortOrder;
138 Объявляет — TArray<UNiagaraStackFunctionInput*> FunctionInputs = ModuleItem->GetInlineParameterInputs();
139 Перебор — for(UNiagaraStackFunctionInput* FunctionInput : FunctionInputs)
141   Вызывает FunctionInput->OnValueChanged().RemoveAll(this)
142   Вызывает FunctionInput->OnValueChanged().AddSP(this, &SNiagaraOverviewInlineParameterBox::ConstructChildren)
143   Вызывает BoundFunctionInputs.Add(FunctionInput)
145   Объявляет — TSharedPtr<SWidget> Widget;
146   Выбор ветви — switch (FunctionInput->GetValueMode())
148     Ветка UNiagaraStackFunctionInput::EValueMode::Local
149       Записывает в Widget значение GenerateParameterWidgetFromLocalValue(FunctionInput)
150       Выходит из ближайшего цикла или switch — break;
151     Ветка UNiagaraStackFunctionInput::EValueMode::Dynamic
152       Записывает в Widget значение GenerateParameterWidgetFromDynamicInput(FunctionInput)
153       Выходит из ближайшего цикла или switch — break;
154     Ветка UNiagaraStackFunctionInput::EValueMode::Data
155       Записывает в Widget значение GenerateParameterWidgetFromDataInterface(FunctionInput)
156       Выходит из ближайшего цикла или switch — break;
157     Ветка UNiagaraStackFunctionInput::EValueMode::ObjectAsset
158       Записывает в Widget значение SNullWidget::NullWidget
159       Выходит из ближайшего цикла или switch — break;
160     Ветка default
161       Выходит из ближайшего цикла или switch — break;
164   Если (Widget == SNullWidget::NullWidget)
166     Переходит к следующей итерации — continue;
169   Вызывает SortOrder.Add(Widget.ToSharedRef(), FunctionInput->GetInputMetaData()->InlineParameterSortPriority)
170   Вызывает ParameterWidgets.Add(Widget.ToSharedRef())
173 Вызывает ParameterWidgets.Sort([&](TSharedRef<SWidget> WidgetA, TSharedRef<SWidget> WidgetB) { return SortOrder[WidgetA] < SortOrder[WidgetB]; })
178 Возвращает ParameterWidgets
```

<a id="sym-401344"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets::__anon7d1880c60102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 174 · function

```
SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets::__anon7d1880c60102(TSharedRef<SWidget> WidgetA, TSharedRef<SWidget> WidgetB)
```

Лямбда AST · строки 174–176

```
173 Захват лямбды — [&]
175 Возвращает SortOrder[WidgetA] < SortOrder[WidgetB]
```

<a id="sym-401345"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromLocalValue

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 181 · function

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromLocalValue(UNiagaraStackFunctionInput * FunctionInput)
```

AST · строки 181–349

```
183 Объявляет — bool bGenerateProperWidget = true;
185 Объявляет — FNiagaraTypeDefinition Type = FunctionInput->GetInputType();
186 Объявляет — TOptional<FNiagaraVariableMetaData> InputMetaData = FunctionInput->GetInputMetaData();
187 Объявляет — TSharedPtr<INiagaraEditorTypeUtilities> TypeUtilities = FNiagaraEditorModule::Get().GetTypeUtilities(Type);
190 Объявляет — FNiagaraVariable Variable(Type, FunctionInput->GetInputParameterHandle().GetParameterHandleString());
191 Вызывает Variable.SetData(FunctionInput->GetLocalValueStruct()->GetStructMemory())
194 Объявляет — const FText ValueText = TypeUtilities->GetStackDisplayText(Variable);
195 Объявляет — FText DisplayedText = ValueText;
197 Объявляет — TSharedPtr<IToolTip> TooltipOverride;
199 Объявляет — FLinearColor TypeColor = GetTypeColor(FunctionInput);
200 Объявляет — FLinearColor DisplayedColor = DetermineBackgroundColor(FunctionInput);
202 Объявляет — UTexture2D* Icon = nullptr;
203 Если (const UEnum* Enum = Type.GetEnum())
205   Объявляет — int32 EnumIndex = Enum->GetIndexByValue(*(int32*)FunctionInput->GetLocalValueStruct()->GetStructMemory());
206   Если (InputMetaData->InlineParameterEnumOverrides.IsValidIndex(EnumIndex))
208     Объявляет — const FNiagaraEnumParameterMetaData& EnumParameterMetaData = InputMetaData->InlineParameterEnumOverrides[EnumIndex];
211     Записывает в DisplayedText значение !EnumParameterMetaData.OverrideName.IsNone() ? FText::FromName(EnumParameterMetaData.OverrideName) : DisplayedText
212     Записывает в Icon значение EnumParameterMetaData.IconOverride
213     Записывает в DisplayedColor значение EnumParameterMetaData.bUseColorOverride ? EnumParameterMetaData.ColorOverride : DisplayedColor
216 Иначе
216   Если (Type == FNiagaraTypeDefinition::GetIntDef() && InputMetaData->WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle)
218     Объявляет — int32 Value = *(int32*)FunctionInput->GetLocalValueStruct()->GetStructMemory();
219     Если (InputMetaData->WidgetCustomization.EnumStyleDropdownValues.IsValidIndex(Value))
221       Объявляет — FString ValueString = FString::FromInt(Value);
222       Объявляет — FText DisplayName = InputMetaData->WidgetCustomization.EnumStyleDropdownValues[Value].DisplayName;
223       Объявляет — FText TooltipActualValueText = FText::FormatOrdered(FText::FromString("({0})"), FText::FromString(ValueString));
224       Записывает в DisplayedText значение DisplayName.IsEmptyOrWhitespace() == false ? DisplayName : FText::FromString(ValueString)
226       Объявляет — TSharedRef<SWidget> ValueOverrideTooltip = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(3.f) [ SNew(STextBlock) .Text(LOCTEXT("IntAsEnumParameterTooltipTextOverride", "Value: ")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(3.f) [ SNew(STextBlock) .Text(DisplayedText) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(3.f) [ SNew(STextBlock) .Text(TooltipActualValueText) ];
255       Записывает в TooltipOverride значение FNiagaraParameterUtilities::GetTooltipWidget(Variable, false, ValueOverrideTooltip)
258   Иначе
258     Если (Type == FNiagaraTypeDefinition::GetBoolDef() && InputMetaData->bEnableBoolOverride)
260       Объявляет — const FNiagaraBoolParameterMetaData& BoolParameterMetaData = InputMetaData->InlineParameterBoolOverride;
262       Объявляет — int32 Val = *(int32*)FunctionInput->GetLocalValueStruct()->GetStructMemory();
263       Объявляет — bool bParameterValue = Val == 0 ? false : true;
265       Если (bParameterValue == true)
267         Записывает в DisplayedText значение !BoolParameterMetaData.OverrideNameTrue.IsNone() ? FText::FromName(BoolParameterMetaData.OverrideNameTrue) : DisplayedText
268         Записывает в Icon значение BoolParameterMetaData.IconOverrideTrue
270       Иначе
272         Записывает в DisplayedText значение !BoolParameterMetaData.OverrideNameFalse.IsNone() ? FText::FromName(BoolParameterMetaData.OverrideNameFalse) : DisplayedText
273         Записывает в Icon значение BoolParameterMetaData.IconOverrideFalse
276       Если (BoolParameterMetaData.DisplayMode != ENiagaraBoolDisplayMode::DisplayAlways)
279         Объявляет — bool bDisplayBool = BoolParameterMetaData.DisplayMode == ENiagaraBoolDisplayMode::DisplayIfTrue ? true : false;
280         Если (bDisplayBool != bParameterValue)
282           Записывает в bGenerateProperWidget значение false
286     Иначе
286       Если (Type == FNiagaraTypeDefinition::GetColorDef())
288         Записывает в DisplayedText значение FText::FromName(FunctionInput->GetInputParameterHandle().GetName())
289         Записывает в DisplayedColor значение *(FLinearColor*)FunctionInput->GetLocalValueStruct()->GetStructMemory()
292 Объявляет — TSharedPtr<SWidget> ParameterWidget;
295 Если (bGenerateProperWidget)
297   Объявляет — TWeakObjectPtr<UNiagaraStackFunctionInput> FunctionInputWeak = FunctionInput;
299   Объявляет — TSharedRef<SButton> ParameterWidgetButton = SNew(SButton) .Text(DisplayedText) .TextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.SystemOverview.InlineParameterText")) .ButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.SystemOverview.InlineParameterButton")) .ContentPadding(FMargin(0.f)) .OnClicked(this, &SNiagaraOverviewInlineParameterBox::NavigateToStack, FunctionInputWeak);
307   Если (Icon != nullptr)
309     Объявляет — FSlateImageBrush& ImageBrush = ImageBrushes.Emplace_GetRef(Icon, FVector2D(16.f, 16.f));
310     Объявляет — TSharedRef<SImage> ParameterWidgetIcon= SNew(SImage).Image(&ImageBrush);
311     Вызывает ParameterWidgetButton->SetContent(ParameterWidgetIcon)
312     Вызывает ParameterWidgetButton->SetButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.SystemOverview.InlineParameterButton.Icon"))
315   Иначе
318     Если (DisplayedColor != TypeColor)
320       Вызывает ParameterWidgetButton->SetButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.SystemOverview.InlineParameterButton.NoTint"))
323     Иначе
323       Если (Type.GetEnum())
325         Вызывает ParameterWidgetButton->SetButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.SystemOverview.InlineParameterButton.Enum"))
328     Вызывает ParameterWidgetButton->SetBorderBackgroundColor(DisplayedColor)
331   Записывает в ParameterWidget значение ParameterWidgetButton
333 Иначе
335   Возвращает SNullWidget::NullWidget
339 Если (TooltipOverride != nullptr)
341   Вызывает ParameterWidget->SetToolTip(TooltipOverride)
343 Иначе
345   Объявляет — TSharedRef<SToolTip> TooltipWidget = FNiagaraParameterUtilities::GetTooltipWidget(Variable);
346   Вызывает ParameterWidget->SetToolTip(TooltipWidget)
348 Возвращает ParameterWidget.ToSharedRef()
```

<a id="sym-401346"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 351 · function

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDynamicInput(UNiagaraStackFunctionInput * FunctionInput)
```

AST · строки 351–413

```
353 Если (!ensure(FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic))
355   Вызывает UE_LOGFMT(LogNiagaraEditor, Verbose, "Wrong input configuration for {0}", __FUNCTION__)
356   Возвращает SNullWidget::NullWidget
359 Если (!ensure(FunctionInput->GetInputFunctionCallNode().GetScriptData() != nullptr))
361   Вызывает UE_LOGFMT(LogNiagaraEditor, Verbose, "Invalid dynamic input script {0}", __FUNCTION__)
362   Возвращает SNullWidget::NullWidget
365 Если (!ensure(FunctionInput->GetDynamicInputNode() != nullptr && FunctionInput->GetDynamicInputNode()->GetScriptData() != nullptr))
367   Вызывает UE_LOGFMT(LogNiagaraEditor, Verbose, "Invalid dynamic input script {0}", __FUNCTION__)
368   Возвращает SNullWidget::NullWidget
371 Объявляет — FVersionedNiagaraScriptData* ScriptData = FunctionInput->GetDynamicInputNode()->GetScriptData();
373 Если (ScriptData->InlineOverviewDisplayName.IsEmptyOrWhitespace() == false)
375   Объявляет — TWeakObjectPtr<UNiagaraStackFunctionInput> FunctionInputWeak = FunctionInput;
377   Объявляет — TSharedRef<SButton> ParameterWidgetButton = SNew(SButton) .Text(ScriptData->InlineOverviewDisplayName) .TextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.SystemOverview.InlineParameterText")) .ButtonStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FButtonStyle>("NiagaraEditor.SystemOverview.InlineParameterButton")) .ContentPadding(FMargin(0.f)) .OnClicked(this, &SNiagaraOverviewInlineParameterBox::NavigateToStack, FunctionInputWeak);
384   Вызывает ParameterWidgetButton->SetBorderBackgroundColor(DetermineBackgroundColor(FunctionInput))
386   Объявляет — FNiagaraTypeDefinition Type = FunctionInput->GetInputType();
387   Объявляет — FNiagaraVariable Variable(Type, FunctionInput->GetInputParameterHandle().GetParameterHandleString());
389   Объявляет — TSharedRef<SVerticalBox> DynamicInputInformationBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ SNew(STextBlock).Text(LOCTEXT("DynamicInputLabelKey", "Dynamic Input: ")) ] + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ SNew(STextBlock).Text(FText::FormatOrdered(LOCTEXT("DynamicInputLabelValue", "{0}"), FText::AsCultureInvariant(GetNameSafe(FunctionInput->GetDynamicInputNode()->FunctionScript)))) ] ];
408   Вызывает ParameterWidgetButton->SetToolTip(FNiagaraParameterUtilities::GetTooltipWidget(Variable, false, DynamicInputInformationBox))
409   Возвращает ParameterWidgetButton
412 Возвращает SNullWidget::NullWidget
```

<a id="sym-401347"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDataInterface

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 415 · function

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDataInterface(UNiagaraStackFunctionInput * FunctionInput)
```

AST · строки 415–449

```
448 Возвращает SNullWidget::NullWidget
```

<a id="sym-401348"></a>

## SNiagaraOverviewInlineParameterBox::FindSubstituteEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 451 · function

```
TWeakObjectPtr<UNiagaraStackFunctionInput> SNiagaraOverviewInlineParameterBox::FindSubstituteEntry(const UNiagaraStackFunctionInput * InInput)
```

AST · строки 451–480

```
454 Если (!InInput->GetInputMetaData().IsSet() || !InInput->GetInputMetaData()->bInlineEditConditionToggle)
456   Возвращает nullptr
459 Объявляет — TArray<UNiagaraStackFunctionInput*> AllInputs;
460 Вызывает ModuleItem->GetParameterInputs(AllInputs)
463 Перебор — for(UNiagaraStackFunctionInput* Input : AllInputs)
465   Если (Input->GetHasEditCondition())
467     Если (Input->GetEditConditionVariable().IsSet())
469       Объявляет — FNiagaraParameterHandle EditHandle(Input->GetEditConditionVariable().GetValue().GetName());
471       Если (InInput->GetInputParameterHandle() == EditHandle)
473         Возвращает Input
479 Возвращает nullptr
```

<a id="sym-401349"></a>

## SNiagaraOverviewInlineParameterBox::OnModuleItemStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 482 · function

```
void SNiagaraOverviewInlineParameterBox::OnModuleItemStructureChanged(ENiagaraStructureChangedFlags)
```

Передаёт управление ConstructChildren без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает ConstructChildren()
```

<a id="sym-401350"></a>

## SNiagaraOverviewInlineParameterBox::GetTypeColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 487 · function

```
FLinearColor SNiagaraOverviewInlineParameterBox::GetTypeColor(UNiagaraStackFunctionInput * FunctionInput) const
```

AST · строки 487–503

```
489 Объявляет — FNiagaraTypeDefinition Type = FunctionInput->GetInputType();
490 Объявляет — TOptional<FNiagaraVariableMetaData> InputMetaData = FunctionInput->GetInputMetaData();
493 Объявляет — const FLinearColor OriginalTypeColor = UEdGraphSchema_Niagara::GetTypeColor(Type);
494 Объявляет — FLinearColor ActualTypeColor = OriginalTypeColor;
497 Если (Type.GetEnum() || (Type == FNiagaraTypeDefinition::GetIntDef() && InputMetaData.IsSet() && InputMetaData->WidgetCustomization.WidgetType == ENiagaraInputWidgetType::EnumStyle))
499   Записывает в ActualTypeColor значение FLinearColor(0.02f, 0.02f, 0.02f, 1.f)
502 Возвращает ActualTypeColor
```

<a id="sym-401351"></a>

## SNiagaraOverviewInlineParameterBox::DetermineBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.cpp, строка 505 · function

```
FLinearColor SNiagaraOverviewInlineParameterBox::DetermineBackgroundColor(UNiagaraStackFunctionInput * FunctionInput) const
```

AST · строки 505–509

```
507 Объявляет — TOptional<FNiagaraVariableMetaData> InputMetaData = FunctionInput->GetInputMetaData();
508 Возвращает InputMetaData->bOverrideColor ? InputMetaData->InlineParameterColorOverride : GetTypeColor(FunctionInput)
```

<a id="sym-401352"></a>

## SNiagaraOverviewInlineParameterBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 23 · function

```
SNiagaraOverviewInlineParameterBox::SLATE_BEGIN_ARGS(SNiagaraOverviewInlineParameterBox)
```

Выполняет присваивание _Clipping из EWidgetClipping::OnDemand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-401353"></a>

## SNiagaraOverviewInlineParameterBox::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 28 · prototype

```
SNiagaraOverviewInlineParameterBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401354"></a>

## SNiagaraOverviewInlineParameterBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 30 · prototype

```
void SNiagaraOverviewInlineParameterBox::Construct(const FArguments & InArgs,UNiagaraStackModuleItem & InStackModuleItem)
```

[Разбор связанной реализации](symbols-0402.md#sym-401339)

<a id="sym-401355"></a>

## SNiagaraOverviewInlineParameterBox::NavigateToStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 36 · prototype

```
FReply SNiagaraOverviewInlineParameterBox::NavigateToStack(TWeakObjectPtr<UNiagaraStackFunctionInput> FunctionInput)
```

[Разбор связанной реализации](symbols-0402.md#sym-401341)

Комментарий исходника

```
Selects the module item in the stack and searches for the function input
```

<a id="sym-401356"></a>

## SNiagaraOverviewInlineParameterBox::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 37 · prototype

```
void SNiagaraOverviewInlineParameterBox::ConstructChildren()
```

[Разбор связанной реализации](symbols-0402.md#sym-401342)

<a id="sym-401357"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 38 · prototype

```
TArray<TSharedRef<SWidget>> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgets()
```

[Разбор связанной реализации](symbols-0402.md#sym-401343)

<a id="sym-401358"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromLocalValue

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 39 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromLocalValue(UNiagaraStackFunctionInput * FunctionInput)
```

[Разбор связанной реализации](symbols-0402.md#sym-401345)

<a id="sym-401359"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDynamicInput

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 40 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDynamicInput(UNiagaraStackFunctionInput * FunctionInput)
```

[Разбор связанной реализации](symbols-0402.md#sym-401346)

<a id="sym-401360"></a>

## SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDataInterface

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 41 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewInlineParameterBox::GenerateParameterWidgetFromDataInterface(UNiagaraStackFunctionInput * FunctionInput)
```

[Разбор связанной реализации](symbols-0402.md#sym-401347)

<a id="sym-401361"></a>

## SNiagaraOverviewInlineParameterBox::FindSubstituteEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 44 · prototype

```
TWeakObjectPtr<UNiagaraStackFunctionInput> SNiagaraOverviewInlineParameterBox::FindSubstituteEntry(const UNiagaraStackFunctionInput * Input)
```

[Разбор связанной реализации](symbols-0402.md#sym-401348)

Комментарий исходника

```
We build a substitute map of entries that we want to
```

<a id="sym-401362"></a>

## SNiagaraOverviewInlineParameterBox::OnModuleItemStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 46 · prototype

```
void SNiagaraOverviewInlineParameterBox::OnModuleItemStructureChanged(ENiagaraStructureChangedFlags)
```

[Разбор связанной реализации](symbols-0402.md#sym-401349)

<a id="sym-401363"></a>

## SNiagaraOverviewInlineParameterBox::GetTypeColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 49 · prototype

```
FLinearColor SNiagaraOverviewInlineParameterBox::GetTypeColor(UNiagaraStackFunctionInput * FunctionInput) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401350)

Комментарий исходника

```
Gets the color based on type.
```

<a id="sym-401364"></a>

## SNiagaraOverviewInlineParameterBox::DetermineBackgroundColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewInlineParameterBox.h, строка 52 · prototype

```
FLinearColor SNiagaraOverviewInlineParameterBox::DetermineBackgroundColor(UNiagaraStackFunctionInput * FunctionInput) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401351)

Комментарий исходника

```
Determines the color for a function input. This is usually based on type, but can be overridden and handles special cases.
```

<a id="sym-401365"></a>

## SNiagaraSystemOverviewEntryListRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 67 · function

```
SNiagaraSystemOverviewEntryListRow::SLATE_BEGIN_ARGS(SNiagaraSystemOverviewEntryListRow)
```

AST · строки 67–69

```
68 Инициализирует — : _Style(&GetDefaultStyle())
69 Пустое тело функции.
```

<a id="sym-401366"></a>

## SNiagaraSystemOverviewEntryListRow::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 70 · prototype

```
SNiagaraSystemOverviewEntryListRow::SLATE_STYLE_ARGUMENT(FTableRowStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-401367"></a>

## SNiagaraSystemOverviewEntryListRow::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 76 · prototype

```
SNiagaraSystemOverviewEntryListRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401368"></a>

## SNiagaraSystemOverviewEntryListRow::~SNiagaraSystemOverviewEntryListRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 78 · function

```
SNiagaraSystemOverviewEntryListRow::~SNiagaraSystemOverviewEntryListRow()
```

AST · строки 78–82

```
80 Вызывает StackEntry->OnStructureChanged().RemoveAll(this)
81 Вызывает ScalabilityViewModel->OnScalabilityModeChanged().RemoveAll(this)
```

<a id="sym-401369"></a>

## SNiagaraSystemOverviewEntryListRow::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 84 · function

```
void SNiagaraSystemOverviewEntryListRow::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel,UNiagaraStackEntry * InStackEntry,TSharedRef<FNiagaraStackCommandContext> InStackCommandContext,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 84–243

```
86 Записывает в StackViewModel значение InStackViewModel
87 Записывает в StackEntry значение InStackEntry
88 Записывает в StackCommandContext значение InStackCommandContext
89 Объявляет — FSlateColor IconColor = FNiagaraEditorWidgetsStyle::Get().GetColor(FNiagaraStackEditorWidgetsUtilities::GetColorNameForExecutionCategory(StackEntry->GetExecutionCategoryName()));
91 Записывает в ScalabilityViewModel значение InStackEntry->GetSystemViewModel()->GetScalabilityViewModel()
92 Записывает в bScalabilityModeActive значение ScalabilityViewModel->IsActive()
93 Вызывает ScalabilityViewModel->OnScalabilityModeChanged().AddSP(this, &SNiagaraSystemOverviewEntryListRow::UpdateScalabilityMode)
95 Записывает в ExpandedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Expanded")
96 Записывает в CollapsedImage значение FCoreStyle::Get().GetBrush("TreeArrow_Collapsed")
98 Объявляет — TSharedRef<FNiagaraSystemViewModel> SystemViewModel = StackEntry->GetSystemViewModel();
99 Объявляет — TSharedPtr<FNiagaraEmitterViewModel> EmitterViewModel = StackEntry->GetEmitterViewModel();
100 Если (EmitterViewModel.IsValid())
102   Записывает в EmitterHandleViewModel значение SystemViewModel->GetEmitterHandleViewModelForEmitter(EmitterViewModel->GetEmitter())
105 Вызывает StackEntry->OnStructureChanged().AddSP(this, &SNiagaraSystemOverviewEntryListRow::InvalidateCachedData)
107 Объявляет — TSharedPtr<SBorder> TooltipBorder;
109 Объявляет — TSharedPtr<SOverlay> RowOverlay;
110 Вызывает STableRow<UNiagaraStackEntry*>::Construct(STableRow<UNiagaraStackEntry*>::FArguments() .Style(InArgs._Style) .OnDragDetected(InArgs._OnDragDetected) .OnDragLeave(InArgs._OnDragLeave) .OnCanAcceptDrop(InArgs._OnCanAcceptDrop) .OnAcceptDrop(InArgs._OnAcceptDrop) [ SAssignNew(RowOverlay, SOverlay) + SOverlay::Slot() [ SAssignNew(ScalabilityOverlay, SOverlay) + SOverlay::Slot() [ SAssignNew(TooltipBorder, SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("Niagara.TableViewRowBorder")) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SHorizontalBox) // Expand button + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0, 0, 0, 0) [ SNew(SButton) .ButtonStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.SimpleButton") .Visibility_Lambda([this]() { if (StackEntry->GetCanExpandInOverview()) { return GetOverviewChildrenCount() > 0 ? EVisibility::Visible : EVisibility::Hidden; } else { return EVisibility::Collapsed; } }) .OnClicked_Lambda([this]() { const bool bWillBeExpanded = !StackEntry->GetIsExpandedInOverview(); FText Message = FText::Format(LOCTEXT("ChangedCollapseState", "{0} {1}"), bWillBeExpanded ? LOCTEXT("ChangedCollapseState_Expanded", "Expanded") : LOCTEXT("ChangedCollapseState_Collapsed", "Collapsed"), StackEntry->GetAlternateDisplayName().IsSet() ? StackEntry->GetAlternateDisplayName().GetValue() : StackEntry->GetDisplayName()); FScopedTransaction Transaction(Message); StackEntry->GetStackEditorData().Modify(); StackEntry->SetIsExpandedInOverview(bWillBeExpanded); return FReply::Handled(); }) .ContentPadding(FMargin(0.0f, 1.0f)) [ SNew(SImage) .Image(this, &SNiagaraSystemOverviewEntryListRow::GetExpandButtonImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] + SHorizontalBox::Slot() .Padding(TAttribute<FMargin>(this, &SNiagaraSystemOverviewEntryListRow::GetInnerContentPadding)) [ InArgs._Content.Widget ] ] ] ] // Stack Issue Highlight + SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(this, &SNiagaraSystemOverviewEntryListRow::GetIsssueHighlightColor) .Visibility_Static(&SNiagaraOverviewStack::GetIssueIconVisibility, StackEntry) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBox) .WidthOverride(2) .HeightOverride(10) ] ] ], InOwnerTableView)
197 Если (StackEntry->IsA<UNiagaraStackItem>())
200   Операция — RowOverlay->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .Padding(FMargin(0)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("WhiteBrush")) .BorderBackgroundColor(IconColor) .Padding(FMargin(0)) [ SNew(SBox) .WidthOverride(2) ] ]
217 Если (UNiagaraStackRendererItem* RendererItem = Cast<UNiagaraStackRendererItem>(StackEntry))
219   Операция — ScalabilityOverlay->AddSlot() [ SNew(SBorder) .Visibility_Lambda([this, RendererItem]() { return bScalabilityModeActive && RendererItem->IsExcludedFromScalability() && !RendererItem->IsOwningEmitterExcludedFromScalability() ? EVisibility::HitTestInvisible : EVisibility::Collapsed; }) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.SystemOverview.ExcludedFromScalability.RendererItem")) .BorderBackgroundColor_Lambda([this]() { return FLinearColor(1, 1, 1, FNiagaraEditorUtilities::GetScalabilityTintAlpha(EmitterHandleViewModel.Pin()->GetEmitterHandle())); }) ]
234 Если (StackEntry->UsesCustomTooltipWidget())
236   Вызывает TooltipBorder->SetToolTip(TAttribute<TSharedPtr<IToolTip>>::Create( TAttribute<TSharedPtr<IToolTip>>::FGetter::CreateUObject(StackEntry, &UNiagaraStackEntry::GetCustomTooltipWidget)))
239 Иначе
241   Вызывает TooltipBorder->SetToolTipText(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject(StackEntry, &UNiagaraStackEntry::GetTooltipText)))
```

<a id="sym-401370"></a>

## SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 138 · function

```
SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30102()
```

Лямбда AST · строки 138–149

```
137 Захват лямбды — [this]
139 Если (StackEntry->GetCanExpandInOverview())
141   Возвращает GetOverviewChildrenCount() > 0 ? EVisibility::Visible : EVisibility::Hidden
145 Иначе
147   Возвращает EVisibility::Collapsed
```

<a id="sym-401371"></a>

## SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 151 · function

```
SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30202()
```

Лямбда AST · строки 151–162

```
150 Захват лямбды — [this]
152 Объявляет — const bool bWillBeExpanded = !StackEntry->GetIsExpandedInOverview();
153 Объявляет — FText Message = FText::Format(LOCTEXT("ChangedCollapseState", "{0} {1}"), bWillBeExpanded ? LOCTEXT("ChangedCollapseState_Expanded", "Expanded") : LOCTEXT("ChangedCollapseState_Collapsed", "Collapsed"), StackEntry->GetAlternateDisplayName().IsSet() ? StackEntry->GetAlternateDisplayName().GetValue() : StackEntry->GetDisplayName());
157 Объявляет — FScopedTransaction Transaction(Message);
158 Вызывает StackEntry->GetStackEditorData().Modify()
160 Вызывает StackEntry->SetIsExpandedInOverview(bWillBeExpanded)
161 Возвращает FReply::Handled()
```

<a id="sym-401372"></a>

## SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 223 · function

```
SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30302()
```

Лямбда AST · строки 223–225

```
222 Захват лямбды — [this, RendererItem]
224 Возвращает bScalabilityModeActive && RendererItem->IsExcludedFromScalability() && !RendererItem->IsOwningEmitterExcludedFromScalability() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-401373"></a>

## SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 228 · function

```
SNiagaraSystemOverviewEntryListRow::Construct::__anonfb8788d30402()
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [this]
229 Возвращает FLinearColor(1, 1, 1, FNiagaraEditorUtilities::GetScalabilityTintAlpha(EmitterHandleViewModel.Pin()->GetEmitterHandle()))
```

<a id="sym-401374"></a>

## SNiagaraSystemOverviewEntryListRow::GetDefaultStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 245 · function

```
const FTableRowStyle & SNiagaraSystemOverviewEntryListRow::GetDefaultStyle()
```

Границы Ctags · строки 245–248

```
247 Возвращает FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.SystemOverview.TableViewRow.Item")
```

<a id="sym-401375"></a>

## SNiagaraSystemOverviewEntryListRow::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 250 · function

```
FReply SNiagaraSystemOverviewEntryListRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 250–259

```
252 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
254   Возвращает FReply::Handled() .SetUserFocus(OwnerTablePtr.Pin()->AsWidget(), EFocusCause::Mouse) .CaptureMouse(SharedThis(this))
258 Возвращает STableRow<UNiagaraStackEntry*>::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-401376"></a>

## SNiagaraSystemOverviewEntryListRow::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 261 · function

```
FReply SNiagaraSystemOverviewEntryListRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 261–308

```
263 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
266   Объявляет — UNiagaraSystemSelectionViewModel* Selection = StackEntry->GetSystemViewModel()->GetSelectionViewModel();
267   Если (Selection->ContainsEntry(StackEntry) == false)
269     Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
270     Объявляет — TArray<UNiagaraStackEntry*> DeselectedEntries;
271     Вызывает SelectedEntries.Add(StackEntry)
272     Объявляет — bool bClearSelection = true;
273     Вызывает Selection->UpdateSelectedEntries(SelectedEntries, DeselectedEntries, bClearSelection)
276   Объявляет — FMenuBuilder MenuBuilder(true, StackCommandContext->GetCommands());
277   Объявляет — bool bMenuItemsAdded = false;
279   Если (StackEntry->IsA<UNiagaraStackModuleItem>())
281     Обновляет bMenuItemsAdded операцией |= с FNiagaraStackEditorWidgetsUtilities::AddStackModuleItemContextMenuActions(MenuBuilder, *CastChecked<UNiagaraStackModuleItem>(StackEntry), this->AsShared())
284   Если (StackEntry->IsA<UNiagaraStackItem>())
286     Обновляет bMenuItemsAdded операцией |= с FNiagaraStackEditorWidgetsUtilities::AddStackItemContextMenuActions(MenuBuilder, *CastChecked<UNiagaraStackItem>(StackEntry))
289   Если (StackEntry->IsA<UNiagaraStackSimulationStageGroup>())
291     Вызывает FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions(MenuBuilder, CastChecked<UNiagaraStackSimulationStageGroup>(StackEntry), this->AsShared())
292     Записывает в bMenuItemsAdded значение true
295   Обновляет bMenuItemsAdded операцией |= с FNiagaraStackEditorWidgetsUtilities::AddStackEntryAssetContextMenuActions(MenuBuilder, *StackEntry)
296   Обновляет bMenuItemsAdded операцией |= с StackCommandContext->AddEditMenuItems(MenuBuilder)
297   Обновляет bMenuItemsAdded операцией |= с FNiagaraStackEditorWidgetsUtilities::AddStackNoteContextMenuActions(MenuBuilder, *StackEntry)
299   Если (bMenuItemsAdded)
301     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
302     Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
303     Возвращает FReply::Handled().ReleaseMouseCapture()
305   Возвращает STableRow<UNiagaraStackEntry*>::OnMouseButtonUp(MyGeometry, MouseEvent).ReleaseMouseCapture()
307 Возвращает STableRow<UNiagaraStackEntry*>::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-401377"></a>

## SNiagaraSystemOverviewEntryListRow::OnMouseButtonDoubleClick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 310 · function

```
FReply SNiagaraSystemOverviewEntryListRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 310–333

```
312 Если (UNiagaraStackModuleItem* ModuleItem = Cast<UNiagaraStackModuleItem>(StackEntry))
315   Объявляет — UNiagaraStackEditorData& StackEditorData = ModuleItem->GetSystemViewModel()->GetEditorData().GetStackEditorData();
316   Если (ModuleItem->GetIsEnabled() == false && StackEditorData.bHideDisabledModules)
318     Записывает в StackEditorData.bHideDisabledModules значение false
319     Возвращает FReply::Handled()
322   Если (ModuleItem->OpenSourceAsset())
324     Возвращает FReply::Handled()
327 Иначе
327   Если (UNiagaraStackRendererItem* RenderItem = Cast<UNiagaraStackRendererItem>(StackEntry))
329     Вызывает RenderItem->OpenSourceCodeLocation()
330     Возвращает FReply::Handled()
332 Возвращает FReply::Unhandled()
```

<a id="sym-401378"></a>

## SNiagaraSystemOverviewEntryListRow::GetInnerContentPadding

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 336 · function

```
FMargin SNiagaraSystemOverviewEntryListRow::GetInnerContentPadding() const
```

AST · строки 336–341

```
338 Объявляет — float InnerContentLeftPadding = StackEntry->IsA<UNiagaraStackItem>() ? 5 : 0;
339 Объявляет — float InnerContentRightPadding = 1;
340 Возвращает FMargin(InnerContentLeftPadding, 1, 1, 1)
```

<a id="sym-401379"></a>

## SNiagaraSystemOverviewEntryListRow::GetExpandButtonImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 343 · function

```
const FSlateBrush * SNiagaraSystemOverviewEntryListRow::GetExpandButtonImage() const
```

AST · строки 343–346

```
345 Возвращает StackEntry->GetIsExpandedInOverview() ? ExpandedImage : CollapsedImage
```

<a id="sym-401380"></a>

## SNiagaraSystemOverviewEntryListRow::GetNoteVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 348 · function

```
EVisibility SNiagaraSystemOverviewEntryListRow::GetNoteVisibility() const
```

AST · строки 348–356

```
350 Если (StackEntry->GetStackNote() == nullptr)
352   Возвращает EVisibility::Collapsed
355 Возвращает EVisibility::Visible
```

<a id="sym-401381"></a>

## SNiagaraSystemOverviewEntryListRow::GetOverviewChildrenCount

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 358 · function

```
uint32 SNiagaraSystemOverviewEntryListRow::GetOverviewChildrenCount() const
```

AST · строки 358–368

```
360 Если (ChildrenCount.IsSet() == false)
362   Объявляет — TArray<UNiagaraStackEntry*> Children;
363   Вызывает StackEntry->GetFilteredChildrenOfTypes(Children, {UNiagaraStackItem::StaticClass()})
364   Записывает в ChildrenCount значение Children.Num()
367 Возвращает ChildrenCount.GetValue()
```

<a id="sym-401382"></a>

## SNiagaraSystemOverviewEntryListRow::InvalidateCachedData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 370 · function

```
void SNiagaraSystemOverviewEntryListRow::InvalidateCachedData(ENiagaraStructureChangedFlags Flags)
```

AST · строки 370–374

```
372 Вызывает ChildrenCount.Reset()
373 Вызывает IssueHighlightColor.Reset()
```

<a id="sym-401383"></a>

## SNiagaraSystemOverviewEntryListRow::UpdateScalabilityMode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 376 · function

```
void SNiagaraSystemOverviewEntryListRow::UpdateScalabilityMode(bool bActivated)
```

Выполняет присваивание bScalabilityModeActive из bActivated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–379

```
378 Записывает в bScalabilityModeActive значение bActivated
```

<a id="sym-401384"></a>

## SNiagaraSystemOverviewEntryListRow::GetIsssueHighlightColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 381 · function

```
FSlateColor SNiagaraSystemOverviewEntryListRow::GetIsssueHighlightColor() const
```

AST · строки 381–404

```
383 Если (IssueHighlightColor.IsSet() == false)
385   Объявляет — float DesaturateAmount = .1f;
386   Если (StackEntry->GetTotalNumberOfErrorIssues() > 0)
388     Записывает в IssueHighlightColor значение FStyleColors::AccentRed.GetSpecifiedColor().Desaturate(DesaturateAmount)
390   Иначе
390     Если (StackEntry->GetTotalNumberOfWarningIssues() > 0)
392       Записывает в IssueHighlightColor значение FStyleColors::AccentYellow.GetSpecifiedColor().Desaturate(DesaturateAmount)
394     Иначе
394       Если (StackEntry->GetTotalNumberOfInfoIssues() > 0)
396         Записывает в IssueHighlightColor значение FStyleColors::AccentBlue.GetSpecifiedColor().Desaturate(DesaturateAmount)
398       Иначе
400         Записывает в IssueHighlightColor значение FStyleColors::Transparent
403 Возвращает IssueHighlightColor.GetValue()
```

<a id="sym-401385"></a>

## SNiagaraSystemOverviewEnabledCheckBox::DECLARE_DELEGATE_OneParam

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 425 · prototype

```
SNiagaraSystemOverviewEnabledCheckBox::DECLARE_DELEGATE_OneParam(FOnCheckedChanged,bool)
```

Явное объявление · строки 425–425

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCheckedChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-401386"></a>

## SNiagaraSystemOverviewEnabledCheckBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 427 · function

```
SNiagaraSystemOverviewEnabledCheckBox::SLATE_BEGIN_ARGS(SNiagaraSystemOverviewEnabledCheckBox)
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-401387"></a>

## SNiagaraSystemOverviewEnabledCheckBox::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 428 · prototype

```
SNiagaraSystemOverviewEnabledCheckBox::SLATE_ATTRIBUTE(bool,IsChecked)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401388"></a>

## SNiagaraSystemOverviewEnabledCheckBox::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 430 · prototype

```
SNiagaraSystemOverviewEnabledCheckBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401389"></a>

## SNiagaraSystemOverviewEnabledCheckBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 432 · function

```
void SNiagaraSystemOverviewEnabledCheckBox::Construct(const FArguments & InArgs)
```

AST · строки 432–444

```
434 Записывает в IsChecked значение InArgs._IsChecked
435 Записывает в OnCheckedChanged значение InArgs._OnCheckedChanged
437 Операция — ChildSlot [ SNew(SCheckBox) .OnCheckStateChanged(this, &SNiagaraSystemOverviewEnabledCheckBox::OnButtonClicked) .IsChecked(this, &SNiagaraSystemOverviewEnabledCheckBox::IsEnabled) .ToolTipText(LOCTEXT("EnableCheckBoxToolTip", "Enable or disable this item.")) ]
```

<a id="sym-401390"></a>

## SNiagaraSystemOverviewEnabledCheckBox::OnButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 447 · function

```
void SNiagaraSystemOverviewEnabledCheckBox::OnButtonClicked(ECheckBoxState InNewState)
```

AST · строки 447–450

```
449 Вызывает OnCheckedChanged.ExecuteIfBound(IsChecked.IsBound() && !IsChecked.Get())
```

<a id="sym-401391"></a>

## SNiagaraSystemOverviewEnabledCheckBox::IsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 452 · function

```
ECheckBoxState SNiagaraSystemOverviewEnabledCheckBox::IsEnabled() const
```

AST · строки 452–459

```
454 Если (IsChecked.IsBound())
456   Возвращает IsChecked.Get() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
458 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-401392"></a>

## SNiagaraSystemOverviewItemName::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 468 · function

```
SNiagaraSystemOverviewItemName::SLATE_BEGIN_ARGS(SNiagaraSystemOverviewItemName)
```

AST · строки 468–468

```
468 Пустое тело функции.
```

<a id="sym-401393"></a>

## SNiagaraSystemOverviewItemName::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 469 · prototype

```
SNiagaraSystemOverviewItemName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401394"></a>

## SNiagaraSystemOverviewItemName::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 471 · function

```
void SNiagaraSystemOverviewItemName::Construct(const FArguments & InArgs,UNiagaraStackItem * InStackItem)
```

AST · строки 471–484

```
473 Записывает в StackItem значение InStackItem
474 Вызывает StackItem->OnAlternateDisplayNameChanged().AddSP(this, &SNiagaraSystemOverviewItemName::UpdateFromAlternateDisplayName)
476 Если (StackItem->IsA<UNiagaraStackModuleItem>() && CastChecked<UNiagaraStackModuleItem>(StackItem)->GetModuleNode().IsA<UNiagaraNodeAssignment>())
479   Объявляет — UNiagaraNodeAssignment* AssignmentNode = CastChecked<UNiagaraNodeAssignment>(&CastChecked<UNiagaraStackModuleItem>(StackItem)->GetModuleNode());
480   Вызывает AssignmentNode->OnAssignmentTargetsChanged().AddSP(this, &SNiagaraSystemOverviewItemName::UpdateFromAssignmentTargets)
483 Вызывает UpdateContent()
```

<a id="sym-401395"></a>

## SNiagaraSystemOverviewItemName::~SNiagaraSystemOverviewItemName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 486 · function

```
SNiagaraSystemOverviewItemName::~SNiagaraSystemOverviewItemName()
```

AST · строки 486–499

```
488 Если (StackItem.IsValid() && StackItem->IsFinalized() == false)
490   Вызывает StackItem->OnAlternateDisplayNameChanged().RemoveAll(this)
492   Если (StackItem->IsA<UNiagaraStackModuleItem>() && CastChecked<UNiagaraStackModuleItem>(StackItem)->GetModuleNode().IsA<UNiagaraNodeAssignment>())
495     Объявляет — UNiagaraNodeAssignment* AssignmentNode = CastChecked<UNiagaraNodeAssignment>(&CastChecked<UNiagaraStackModuleItem>(StackItem)->GetModuleNode());
496     Вызывает AssignmentNode->OnAssignmentTargetsChanged().RemoveAll(this)
```

<a id="sym-401396"></a>

## SNiagaraSystemOverviewItemName::UpdateContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 502 · function

```
void SNiagaraSystemOverviewItemName::UpdateContent()
```

AST · строки 502–586

```
504 Объявляет — UNiagaraStackModuleItem* ModuleItem = Cast<UNiagaraStackModuleItem>(StackItem);
505 Объявляет — UNiagaraNodeAssignment* AssignmentNode = ModuleItem != nullptr ? Cast<UNiagaraNodeAssignment>(&ModuleItem->GetModuleNode()) : nullptr;
509 Если (StackItem->GetAlternateDisplayName().IsSet() == false && AssignmentNode != nullptr && AssignmentNode->GetAssignmentTargets().Num() > 0)
513   Вызывает NameTextBlock.Reset()
515   Объявляет — TSharedPtr<SWidget> ParameterWidget;
516   Если (AssignmentNode->GetAssignmentTargets().Num() == 1)
518     Записывает в ParameterWidget значение SNew(SNiagaraParameterName) .ParameterName(AssignmentNode->GetAssignmentTargets()[0].GetName()) .IsReadOnly(true)
522   Иначе
524     Объявляет — TSharedRef<SVerticalBox> ParameterBox = SNew(SVerticalBox);
525     Перебор — for (const FNiagaraVariable& AssignmentTarget : AssignmentNode->GetAssignmentTargets())
527       Операция — ParameterBox->AddSlot() .AutoHeight() .Padding(0.0f, 1.0f, 0.0f, 1.0f) [ SNew(SScaleBox) .UserSpecifiedScale(0.85f) .Stretch(EStretch::UserSpecified) .HAlign(HAlign_Left) [ SNew(SNiagaraParameterName) .ParameterName(AssignmentTarget.GetName()) .IsReadOnly(true) ] ]
542     Записывает в ParameterWidget значение ParameterBox
545   Операция — ChildSlot [ SNew(SHorizontalBox) .IsEnabled_UObject(StackItem.Get(), &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 6.0f, 0.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.OverviewStack.ItemText") .Text(LOCTEXT("SetVariablesPrefix", "Set:")) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() [ ParameterWidget.ToSharedRef() ] ]
564 Иначе
566   Операция — ChildSlot [ SAssignNew(NameTextBlock, STextBlock) .Text(this, &SNiagaraSystemOverviewItemName::GetItemDisplayName) .IsEnabled_UObject(StackItem.Get(), &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .ColorAndOpacity(FSlateColor::UseForeground()) ]
574   Если (StackItem->UsesCustomTooltipWidget())
576     Вызывает NameTextBlock->SetToolTip(TAttribute<TSharedPtr<IToolTip>>::Create( TAttribute<TSharedPtr<IToolTip>>::FGetter::CreateUObject(StackItem.Get(), &UNiagaraStackEntry::GetCustomTooltipWidget)))
579   Иначе
581     Вызывает NameTextBlock->SetToolTipText(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject(StackItem.Get(), &UNiagaraStackEntry::GetTooltipText)))
584   Вызывает UpdateTextStyle()
```

<a id="sym-401397"></a>

## SNiagaraSystemOverviewItemName::UpdateTextStyle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 588 · function

```
void SNiagaraSystemOverviewItemName::UpdateTextStyle()
```

AST · строки 588–601

```
590 Если (NameTextBlock.IsValid())
592   Если (StackItem->GetAlternateDisplayName().IsSet())
594     Вызывает NameTextBlock->SetTextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.SystemOverview.AlternateItemText"))
596   Иначе
598     Вызывает NameTextBlock->SetTextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.OverviewStack.ItemText"))
```

<a id="sym-401398"></a>

## SNiagaraSystemOverviewItemName::GetItemDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 603 · function

```
FText SNiagaraSystemOverviewItemName::GetItemDisplayName() const
```

AST · строки 603–610

```
605 Если (StackItem.IsValid() && StackItem->IsFinalized() == false)
607   Возвращает StackItem->GetAlternateDisplayName().IsSet() ? StackItem->GetAlternateDisplayName().GetValue() : StackItem->GetDisplayName()
609 Возвращает FText::GetEmpty()
```

<a id="sym-401399"></a>

## SNiagaraSystemOverviewItemName::GetItemToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 612 · function

```
FText SNiagaraSystemOverviewItemName::GetItemToolTipText() const
```

AST · строки 612–640

```
614 Если (StackItem.IsValid() && StackItem->IsFinalized() == false)
616   Объявляет — FText CurrentToolTip = StackItem->GetTooltipText();
617   Если (ToolTipCache.IsSet() == false || LastToolTipCache.IdenticalTo(CurrentToolTip) == false)
619     Если (StackItem->GetAlternateDisplayName().IsSet())
621       Объявляет — FText AlternateNameAndOriginalName = FText::Format(LOCTEXT("AlternateNameAndOriginalNameFormat", "{0} ({1})"), StackItem->GetAlternateDisplayName().GetValue(), StackItem->GetDisplayName());
622       Если (CurrentToolTip.IsEmptyOrWhitespace())
624         Записывает в ToolTipCache значение AlternateNameAndOriginalName
626       Иначе
628         Записывает в ToolTipCache значение FText::Format(LOCTEXT("AlternateDisplayNameToolTipFormat", "{0}\n\n{1}"), AlternateNameAndOriginalName, StackItem->GetTooltipText())
631     Иначе
633       Записывает в ToolTipCache значение CurrentToolTip
636   Записывает в LastToolTipCache значение CurrentToolTip
637   Возвращает ToolTipCache.GetValue()
639 Возвращает FText::GetEmpty()
```

<a id="sym-401400"></a>

## SNiagaraSystemOverviewItemName::UpdateFromAlternateDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 642 · function

```
void SNiagaraSystemOverviewItemName::UpdateFromAlternateDisplayName()
```

AST · строки 642–666

```
644 Если (StackItem.IsValid() && StackItem->IsFinalized() == false)
646   Если (StackItem->GetAlternateDisplayName().IsSet())
648     Если (NameTextBlock.IsValid() == false)
650       Вызывает UpdateContent()
652     Иначе
654       Вызывает UpdateTextStyle()
657   Иначе
659     Если (NameTextBlock.IsValid())
661       Вызывает UpdateContent()
665 Вызывает ToolTipCache.Reset()
```

<a id="sym-401401"></a>

## SNiagaraSystemOverviewItemName::UpdateFromAssignmentTargets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 668 · function

```
void SNiagaraSystemOverviewItemName::UpdateFromAssignmentTargets()
```

AST · строки 668–675

```
670 Если (StackItem.IsValid() && StackItem->IsFinalized() == false)
672   Вызывает UpdateContent()
674 Вызывает ToolTipCache.Reset()
```

<a id="sym-401402"></a>

## SNiagaraOverviewStack::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 684 · function

```
void SNiagaraOverviewStack::Construct(const FArguments & InArgs,UNiagaraStackViewModel & InStackViewModel,UNiagaraSystemSelectionViewModel & InOverviewSelectionViewModel)
```

AST · строки 684–716

```
686 Записывает в AllowedClasses значение InArgs._AllowedClasses
688 Записывает в StackCommandContext значение MakeShared<FNiagaraStackCommandContext>()
690 Записывает в bUpdatingOverviewSelectionFromStackSelection значение false
691 Записывает в bUpdatingStackSelectionFromOverviewSelection значение false
694 Записывает в StackViewModel значение &InStackViewModel
695 Записывает в OverviewSelectionViewModel значение &InOverviewSelectionViewModel
696 Вызывает OverviewSelectionViewModel->OnEntrySelectionChanged().AddSP(this, &SNiagaraOverviewStack::SystemSelectionChanged)
698 Операция — ChildSlot [ SAssignNew(EntryListView, SListView<UNiagaraStackEntry*>) .Clipping(EWidgetClipping::OnDemand) .ListItemsSource(&FlattenedEntryList) .OnGenerateRow(this, &SNiagaraOverviewStack::OnGenerateRowForEntry) .OnSelectionChanged(this, &SNiagaraOverviewStack::OnSelectionChanged) .SelectionMode(ESelectionMode::Multi) .OnItemToString_Debug_Static(&FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug) ]
709 Вызывает InStackViewModel.OnExpansionChanged().AddSP(this, &SNiagaraOverviewStack::EntryExpansionChanged)
710 Вызывает InStackViewModel.OnExpansionInOverviewChanged().AddSP(this, &SNiagaraOverviewStack::EntryExpansionInOverviewChanged)
711 Вызывает InStackViewModel.OnStructureChanged().AddSP(this, &SNiagaraOverviewStack::EntryStructureChanged)
713 Записывает в bRefreshEntryListPending значение true
714 Вызывает RefreshEntryList()
715 Вызывает SystemSelectionChanged()
```

<a id="sym-401403"></a>

## SNiagaraOverviewStack::~SNiagaraOverviewStack

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 718 · function

```
SNiagaraOverviewStack::~SNiagaraOverviewStack()
```

AST · строки 718–731

```
720 Если (StackViewModel != nullptr)
722   Вызывает StackViewModel->OnStructureChanged().RemoveAll(this)
723   Вызывает StackViewModel->OnExpansionInOverviewChanged().RemoveAll(this)
724   Вызывает StackViewModel->OnExpansionChanged().RemoveAll(this)
727 Если (OverviewSelectionViewModel != nullptr)
729   Вызывает OverviewSelectionViewModel->OnEntrySelectionChanged().RemoveAll(this)
```

<a id="sym-401404"></a>

## SNiagaraOverviewStack::SupportsKeyboardFocus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 733 · function

```
bool SNiagaraOverviewStack::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 733–736

```
735 Возвращает true
```

<a id="sym-401405"></a>

## SNiagaraOverviewStack::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 738 · function

```
FReply SNiagaraOverviewStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 738–745

```
740 Если (StackCommandContext->ProcessCommandBindings(InKeyEvent))
742   Возвращает FReply::Handled()
744 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-401406"></a>

## SNiagaraOverviewStack::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 747 · function

```
void SNiagaraOverviewStack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление RefreshEntryList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 747–750

```
749 Вызывает RefreshEntryList()
```

<a id="sym-401407"></a>

## SNiagaraOverviewStack::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 752 · function

```
EVisibility SNiagaraOverviewStack::GetIssueIconVisibility(UNiagaraStackEntry * StackEntry)
```

AST · строки 752–769

```
754 Если (StackEntry != nullptr && StackEntry->IsFinalized() == false)
756   Объявляет — bool bDisplayIcon;
757   Если (StackEntry->IsA<UNiagaraStackItemGroup>() && StackEntry->GetCanExpandInOverview() && StackEntry->GetIsExpandedInOverview())
760     Записывает в bDisplayIcon значение StackEntry->GetIssues().Num() > 0
762   Иначе
764     Записывает в bDisplayIcon значение StackEntry->HasIssuesOrAnyChildHasIssues()
766   Возвращает bDisplayIcon ? EVisibility::Visible : EVisibility::Collapsed
768 Возвращает EVisibility::Collapsed
```

<a id="sym-401408"></a>

## SNiagaraOverviewStack::GetUsageIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 771 · function

```
const FSlateBrush * SNiagaraOverviewStack::GetUsageIcon(UNiagaraStackEntry * StackEntry)
```

AST · строки 771–797

```
773 Если (StackEntry != nullptr && StackEntry->IsFinalized() == false)
775   Объявляет — bool bRead = false;
776   Объявляет — bool bWrite = false;
778   Вызывает StackEntry->GetRecursiveUsages(bRead, bWrite)
779   Если (bRead && bWrite)
781     Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.ReadWriteIcon")
783   Иначе
783     Если (bRead)
785       Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.ReadIcon")
787     Иначе
787       Если (bWrite)
789         Возвращает FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.WriteIcon")
791       Иначе
793         Возвращает FAppStyle::Get().GetBrush("WhiteBrush")
796 Возвращает FAppStyle::Get().GetBrush("WhiteBrush")
```

<a id="sym-401409"></a>

## SNiagaraOverviewStack::GetUsageIconWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 800 · function

```
int32 SNiagaraOverviewStack::GetUsageIconWidth(UNiagaraStackEntry * StackEntry)
```

AST · строки 800–806

```
802 Объявляет — const FSlateBrush* Brush = FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.ReadWriteIcon");
803 Если (Brush)
804   Возвращает Brush->GetImageSize().X
805 Возвращает 20
```

<a id="sym-401410"></a>

## SNiagaraOverviewStack::GetUsageIconHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 808 · function

```
int32 SNiagaraOverviewStack::GetUsageIconHeight(UNiagaraStackEntry * StackEntry)
```

AST · строки 808–814

```
810 Объявляет — const FSlateBrush* Brush = FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.ReadWriteIcon");
811 Если (Brush)
812   Возвращает Brush->GetImageSize().Y
813 Возвращает 20
```

<a id="sym-401411"></a>

## SNiagaraOverviewStack::GetUsageIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 816 · function

```
EVisibility SNiagaraOverviewStack::GetUsageIconVisibility(UNiagaraStackEntry * StackEntry)
```

AST · строки 816–825

```
818 Если (StackEntry != nullptr && StackEntry->IsFinalized() == false)
820   Объявляет — bool bDisplayIcon = StackEntry->HasUsagesOrAnyChildHasUsages();
822   Возвращает bDisplayIcon ? EVisibility::Visible : EVisibility::Collapsed
824 Возвращает EVisibility::Collapsed
```

<a id="sym-401412"></a>

## SNiagaraOverviewStack::GetUsageTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 828 · function

```
FText SNiagaraOverviewStack::GetUsageTooltip(UNiagaraStackEntry * StackEntry)
```

AST · строки 828–854

```
830 Если (StackEntry != nullptr && StackEntry->IsFinalized() == false)
832   Объявляет — bool bRead = false;
833   Объявляет — bool bWrite = false;
835   Вызывает StackEntry->GetRecursiveUsages(bRead, bWrite)
836   Если (bRead && bWrite)
838     Возвращает LOCTEXT("UsageTooltipRW", "Reads and writes selected parameter in Parameters panel.")
840   Иначе
840     Если (bRead)
842       Возвращает LOCTEXT("UsageTooltipR", "Reads selected parameter in Parameters panel.")
844     Иначе
844       Если (bWrite)
846         Возвращает LOCTEXT("UsageTooltipW", "Writes selected parameter in Parameters panel.")
848       Иначе
850         Возвращает LOCTEXT("UsageTooltipNone", "Does not touch selected parameter in Parameters panel.")
853 Возвращает FText::GetEmpty()
```

<a id="sym-401413"></a>

## SNiagaraOverviewStack::AddEntriesRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 856 · function

```
void SNiagaraOverviewStack::AddEntriesRecursive(UNiagaraStackEntry & EntryToAdd,TArray<UNiagaraStackEntry * > & EntryList,const TArray<UClass * > & AcceptableClasses,TArray<UNiagaraStackEntry * > ParentChain)
```

AST · строки 856–877

```
858 Если (AcceptableClasses.ContainsByPredicate([&] (UClass* Class) { return EntryToAdd.IsA(Class); }) && EntryToAdd.GetShouldShowInOverview())
860   Вызывает EntryList.Add(&EntryToAdd)
861   Вызывает EntryObjectKeyToParentChain.Add(FObjectKey(&EntryToAdd), ParentChain)
863   Если (!EntryToAdd.GetStackEditorData().GetStackEntryIsExpandedInOverview(EntryToAdd.GetStackEditorDataKey(), true))
865     Завершает вызов без значения
868   Объявляет — TArray<UNiagaraStackEntry*> Children;
869   Вызывает EntryToAdd.GetFilteredChildren(Children)
870   Вызывает ParentChain.Add(&EntryToAdd)
871   Перебор — for (UNiagaraStackEntry* Child : Children)
873     Вызывает checkf(Child != nullptr, TEXT("Stack entry had null child."))
874     Вызывает AddEntriesRecursive(*Child, EntryList, AcceptableClasses, ParentChain)
```

<a id="sym-401414"></a>

## SNiagaraOverviewStack::AddEntriesRecursive::__anonfb8788d30502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 858 · function

```
SNiagaraOverviewStack::AddEntriesRecursive::__anonfb8788d30502(UClass* Class)
```

Лямбда AST · строки 858–858

```
858 Захват лямбды — [&]
858 Возвращает EntryToAdd.IsA(Class)
```

<a id="sym-401415"></a>

## SNiagaraOverviewStack::RefreshEntryList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 879 · function

```
void SNiagaraOverviewStack::RefreshEntryList()
```

AST · строки 879–900

```
881 Если (bRefreshEntryListPending)
883   Вызывает FlattenedEntryList.Empty()
884   Вызывает EntryObjectKeyToParentChain.Empty()
886   Объявляет — UNiagaraStackEntry* RootEntry = StackViewModel->GetRootEntry();
887   Вызывает checkf(RootEntry != nullptr, TEXT("Root entry was null."))
889   Объявляет — TArray<UNiagaraStackEntry*> RootChildren;
890   Вызывает RootEntry->GetFilteredChildren(RootChildren)
891   Перебор — for (UNiagaraStackEntry* RootChild : RootChildren)
893     Объявляет — TArray<UNiagaraStackEntry*> ParentChain;
894     Вызывает AddEntriesRecursive(*RootChild, FlattenedEntryList, AllowedClasses, ParentChain)
897   Записывает в bRefreshEntryListPending значение false
898   Вызывает EntryListView->RequestListRefresh()
```

<a id="sym-401416"></a>

## SNiagaraOverviewStack::EntryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 902 · function

```
void SNiagaraOverviewStack::EntryExpansionChanged()
```

Выполняет присваивание bRefreshEntryListPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 902–905

```
904 Записывает в bRefreshEntryListPending значение true
```

<a id="sym-401417"></a>

## SNiagaraOverviewStack::EntryExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 907 · function

```
void SNiagaraOverviewStack::EntryExpansionInOverviewChanged()
```

Выполняет присваивание bRefreshEntryListPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 907–910

```
909 Записывает в bRefreshEntryListPending значение true
```

<a id="sym-401418"></a>

## SNiagaraOverviewStack::EntryStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 912 · function

```
void SNiagaraOverviewStack::EntryStructureChanged(ENiagaraStructureChangedFlags Flags)
```

Выполняет присваивание bRefreshEntryListPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 912–915

```
914 Записывает в bRefreshEntryListPending значение true
```

<a id="sym-401419"></a>

## SNiagaraOverviewStack::OnGenerateRowForEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 917 · function

```
TSharedRef<ITableRow> SNiagaraOverviewStack::OnGenerateRowForEntry(UNiagaraStackEntry * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 917–1425

```
919 Объявляет — FVector2D IconSize = FNiagaraEditorWidgetsStyle::Get().GetVector("NiagaraEditor.Stack.IconSize");
920 Объявляет — TSharedPtr<SWidget> Content;
921 Объявляет — const FTableRowStyle* RowStyle = &SNiagaraSystemOverviewEntryListRow::GetDefaultStyle();
922 Если (Item->IsA<UNiagaraStackItem>())
924   Объявляет — UNiagaraStackItem* StackItem = CastChecked<UNiagaraStackItem>(Item);
925   Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
927   Объявляет — FSlateColor IconColor(FColor::White);
929   Объявляет — int32 WidthMax = SNiagaraOverviewStack::GetUsageIconWidth(Item);
930   Объявляет — int32 HeightMax = SNiagaraOverviewStack::GetUsageIconHeight(Item);
933   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) //.AutoWidth() .MaxWidth(WidthMax) .Padding(4, 0, 0, 0) [ SNew(SBorder) .BorderImage_Static(&SNiagaraOverviewStack::GetUsageIcon, Item) .Visibility_Static(&SNiagaraOverviewStack::GetUsageIconVisibility, Item) .ToolTipText_Static(& SNiagaraOverviewStack::GetUsageTooltip, Item) .BorderBackgroundColor(IconColor) .Padding(FMargin(0, 0, 0, 1)) [ SNew(SBox) .WidthOverride(WidthMax) .HeightOverride(HeightMax) ] ]
954   Если (StackItem->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Brush)
956     Операция — ContentBox->AddSlot() .Padding(0, 1, 0, 1) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .WidthOverride(IconSize.X) .HeightOverride(IconSize.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_UObject(StackItem, &UNiagaraStackItem::GetIconBrush) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) ] ]
976   Если (StackItem->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Text)
978     Операция — ContentBox->AddSlot() .Padding(0, 1, 0, 1) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .WidthOverride(IconSize.X) .HeightOverride(IconSize.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(StackItem->GetIconText()) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ]
999   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 2, 0, 2) [ SNew(SNiagaraSystemOverviewItemName, StackItem) ]
1008   Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(SNiagaraStackIssueIcon, StackViewModel, StackItem) .IconMode(SNiagaraStackIssueIcon::EIconMode::Compact) .Visibility_Static(&SNiagaraOverviewStack::GetIssueIconVisibility, Item) ]
1018   Объявляет — TSharedRef<SHorizontalBox> OptionsBox = SNew(SHorizontalBox);
1020   Если (StackItem->SupportsStackNotes())
1023     Операция — OptionsBox->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f) [ SNew(SNiagaraStackInlineNote, StackItem) .bInteractable(false) .Visibility_Lambda([StackItem]() { if(StackItem->GetStackNote() == nullptr) { return EVisibility::Collapsed; } return EVisibility::Visible; }) ]
1045   Объявляет — UNiagaraStackModuleItem* StackModuleItem = Cast<UNiagaraStackModuleItem>(StackItem);
1046   Если (StackModuleItem && StackModuleItem->IsScratchModule())
1048     Операция — OptionsBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 0, 3, 1) [ SNew(SImage) .ToolTipText(LOCTEXT("ScratchPadOverviewTooltip", "This module is a scratch pad script.")) .Image(FNiagaraEditorStyle::Get().GetBrush("Tab.ScratchPad")) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) ]
1061   Объявляет — TArray<FNiagaraStackItemCustomIcon> CustomIcons = StackItem->GetCustomIcons();
1062   Перебор — for (const FNiagaraStackItemCustomIcon& CustomIcon : CustomIcons)
1064     Если (CustomIcon.IconBrush == nullptr)
1066       Переходит к следующей итерации — continue;
1069     Операция — OptionsBox->AddSlot() .VAlign(VAlign_Center) .Padding(3, 0) [ SNew(SBorder) .Visibility(CustomIcon.VisibleFunction) .ToolTipText(CustomIcon.ToolTipText) [ SNew(SImage) .Image(CustomIcon.IconBrush) ] ]
1084   Если (StackItem->SupportsDebugDraw())
1086     Объявляет — TOptional<FText> TooltipText = StackItem->GetDebugDrawTooltip();
1087     Операция — OptionsBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 0) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ForegroundColor(FLinearColor::Transparent) .ToolTipText(TooltipText.Get(FNiagaraEditorSharedTexts::DebugDrawUIActionBaseText)) .OnClicked(this, &SNiagaraOverviewStack::ToggleModuleDebugDraw, StackItem) .ContentPadding(FMargin(1.0f)) .ButtonStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.SimpleButton") [ SNew(SImage) .Image(this, &SNiagaraOverviewStack::GetDebugIconBrush, StackItem) ] ]
1108   Если (StackItem->SupportsInheritance())
1110     Операция — OptionsBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(SNiagaraStackInheritanceIcon, StackItem) ]
1120   Операция — OptionsBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(SNiagaraSystemOverviewEnabledCheckBox) .Visibility(this, &SNiagaraOverviewStack::GetEnabledCheckBoxVisibility, StackItem) .IsEnabled_UObject(StackItem, &UNiagaraStackEntry::GetOwnerIsEnabled) .IsChecked_UObject(StackItem, &UNiagaraStackEntry::GetIsEnabled) .OnCheckedChanged_UObject(StackItem, &UNiagaraStackItem::SetIsEnabled) ]
1133   Если (StackModuleItem && StackModuleItem->GetModuleNode().HasValidScriptAndGraph() && StackModuleItem->GetInlineParameterInputs().Num() > 0)
1135     Записывает в ContentBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SWrapBox) // the wrap box will put the inline box into a second row if content box + parameter box would exceed the preferred size .PreferredSize(250.f) + SWrapBox::Slot() .VAlign(VAlign_Center) [ SNew(SBox) .VAlign(VAlign_Center) // despite that, we also have to cap the content box size, since the wrapbox can't wrap a single widget .MaxDesiredWidth(250.f) [ ContentBox ] ] + SWrapBox::Slot() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SBox) .VAlign(VAlign_Center) .MaxDesiredWidth(150.f) [ SNew(SNiagaraOverviewInlineParameterBox, *StackModuleItem) ] ] ] // Perf widget + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(SNiagaraStackRowPerfWidget, Item, ENiagaraPerformanceStateScopeMode::Detailed) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ OptionsBox ]
1180   Иначе
1182     Записывает в ContentBox значение SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SBox) .VAlign(VAlign_Center) .MaxDesiredWidth(250.f) [ ContentBox ] ] // Perf widget + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(SNiagaraStackRowPerfWidget, Item, ENiagaraPerformanceStateScopeMode::Detailed) ] + SHorizontalBox::Slot() .AutoWidth() [ OptionsBox ]
1206   Если (StackModuleItem)
1208     Операция — SAssignNew(Content, SWidgetSwitcher) .WidgetIndex_Lambda([StackModuleItem, this]() { return (StackViewModel->ShouldHideDisabledModules() && StackModuleItem->GetIsEnabled() == false) ? 1 : 0; }) + SWidgetSwitcher::Slot() [ ContentBox ] + SWidgetSwitcher::Slot() [ SNew(SBox) .HeightOverride(4) ]
1220   Иначе
1222     Записывает в Content значение ContentBox
1224   Записывает в RowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.SystemOverview.TableViewRow.Item")
1226 Иначе
1226   Если (Item->IsA<UNiagaraStackItemGroup>())
1228     Объявляет — FName IconName = FNiagaraStackEditorWidgetsUtilities::GetIconNameForExecutionSubcategory(Item->GetExecutionSubcategoryName(), true);
1229     Объявляет — const FSlateBrush* IconBrush = IconName != NAME_None ? FNiagaraEditorWidgetsStyle::Get().GetBrush(IconName) : FAppStyle::Get().GetDefaultBrush();
1231     Объявляет — UNiagaraStackItemGroup* StackItemGroup = CastChecked<UNiagaraStackItemGroup>(Item);
1232     Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
1234     Объявляет — FLinearColor IconColor = FNiagaraEditorWidgetsStyle::Get().GetColor( FNiagaraStackEditorWidgetsUtilities::GetIconColorNameForExecutionCategory(StackItemGroup->GetExecutionCategoryName())).Desaturate(.25f);
1238     Если (StackItemGroup->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Brush)
1240       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 1, 1, 1) [ SNew(SBox) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .WidthOverride(IconSize.X) .HeightOverride(IconSize.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_UObject(StackItemGroup, &UNiagaraStackItemGroup::GetIconBrush) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) .ColorAndOpacity(IconColor) ] ]
1261     Если (StackItemGroup->GetSupportedIconMode() == UNiagaraStackEntry::EIconMode::Text)
1263       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 1, 1, 1) [ SNew(SBox) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .WidthOverride(IconSize.X) .HeightOverride(IconSize.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text(StackItemGroup->GetIconText()) .ColorAndOpacity(IconColor) ] ]
1284     Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(1, 2, 0, 2) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.GroupText") .Text_UObject(Item, &UNiagaraStackEntry::GetDisplayName) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .ColorAndOpacity(FSlateColor::UseForeground()) ]
1297     Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4.0f, 0.0f) [ SNew(SNiagaraStackIssueIcon, StackViewModel, StackItemGroup) .IconMode(SNiagaraStackIssueIcon::EIconMode::Compact) .Visibility_Static(&SNiagaraOverviewStack::GetIssueIconVisibility, Item) ]
1308     Если (StackItemGroup->SupportsSecondaryIcon())
1310       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(4, 1, 0, 1) [ SNew(SBox) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled) .WidthOverride(IconSize.X) .HeightOverride(IconSize.Y) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_UObject(StackItemGroup, &UNiagaraStackItemGroup::GetSecondaryIconBrush) ] ]
1329     Операция — ContentBox->AddSlot() .Padding(0, 0, 2, 0) [ SNew(SSpacer) ]
1336     Операция — ContentBox->AddSlot() .AutoWidth() .Padding(6, 0, 5, 0) [ SNew(SNiagaraStackRowPerfWidget, Item, ENiagaraPerformanceStateScopeMode::Basic) ]
1344     Если (StackItemGroup->SupportsInheritance())
1346       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 0, 0) [ SNew(SNiagaraStackInheritanceIcon, Item) ]
1356     Если (StackItemGroup->SupportsDelete())
1358       Операция — ContentBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .ToolTipText(this, &SNiagaraOverviewStack::GetItemGroupDeleteButtonToolTip, StackItemGroup) .OnClicked(this, &SNiagaraOverviewStack::OnItemGroupDeleteClicked, StackItemGroup) .Visibility(this, &SNiagaraOverviewStack::GetItemGroupDeleteButtonVisibility, StackItemGroup) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D(14.0f, 14.0f)) ] ]
1380     Если (StackItemGroup->SupportsChangeEnabled())
1382       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2, 1, 1, 1) [ SNew(SCheckBox) .ForegroundColor(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("StackItemGroupEnableDisableTooltip", "Enable or disable this item.")) .IsChecked(this, &SNiagaraOverviewStack::ItemGroupCheckEnabledStatus, StackItemGroup) .OnCheckStateChanged(this, &SNiagaraOverviewStack::OnItemGroupEnabledStateChanged, StackItemGroup) .IsEnabled(this, &SNiagaraOverviewStack::GetItemGroupEnabledCheckboxEnabled, StackItemGroup) ]
1396     Если (StackItemGroup->GetAddUtilities() != nullptr)
1398       Операция — ContentBox->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0) [ SNew(SNiagaraStackItemGroupAddButton, StackItemGroup, StackItemGroup->GetAddUtilities()) .Width(22) ]
1408     Записывает в Content значение ContentBox
1409     Записывает в RowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.SystemOverview.TableViewRow.Group")
1411   Иначе
1413     Записывает в Content значение SNullWidget::NullWidget
1416 Возвращает SNew(SNiagaraSystemOverviewEntryListRow, StackViewModel, Item, StackCommandContext.ToSharedRef(), OwnerTable) .Style(RowStyle) .OnDragDetected(this, &SNiagaraOverviewStack::OnRowDragDetected, TWeakObjectPtr<UNiagaraStackEntry>(Item)) .OnDragLeave(this, &SNiagaraOverviewStack::OnRowDragLeave) .OnCanAcceptDrop(this, &SNiagaraOverviewStack::OnRowCanAcceptDrop) .OnAcceptDrop(this, &SNiagaraOverviewStack::OnRowAcceptDrop) [ Content.ToSharedRef() ]
```

<a id="sym-401420"></a>

## SNiagaraOverviewStack::OnGenerateRowForEntry::__anonfb8788d30602

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1032 · function

```
SNiagaraOverviewStack::OnGenerateRowForEntry::__anonfb8788d30602()
```

Лямбда AST · строки 1032–1039

```
1031 Захват лямбды — [StackItem]
1033 Если (StackItem->GetStackNote() == nullptr)
1035   Возвращает EVisibility::Collapsed
1038 Возвращает EVisibility::Visible
```

<a id="sym-401421"></a>

## SNiagaraOverviewStack::OnGenerateRowForEntry::__anonfb8788d30702

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1209 · function

```
SNiagaraOverviewStack::OnGenerateRowForEntry::__anonfb8788d30702()
```

Лямбда AST · строки 1209–1209

```
1209 Захват лямбды — [StackModuleItem, this]
1209 Возвращает (StackViewModel->ShouldHideDisabledModules() && StackModuleItem->GetIsEnabled() == false) ? 1 : 0
```

<a id="sym-401422"></a>

## SNiagaraOverviewStack::GetEnabledCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1427 · function

```
EVisibility SNiagaraOverviewStack::GetEnabledCheckBoxVisibility(UNiagaraStackItem * Item) const
```

AST · строки 1427–1430

```
1429 Возвращает Item->SupportsChangeEnabled() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401423"></a>

## SNiagaraOverviewStack::GetShouldDebugDrawStatusVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1432 · function

```
EVisibility SNiagaraOverviewStack::GetShouldDebugDrawStatusVisibility(UNiagaraStackItem * Item) const
```

AST · строки 1432–1435

```
1434 Возвращает IsModuleDebugDrawEnabled(Item) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401424"></a>

## SNiagaraOverviewStack::IsModuleDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1437 · function

```
bool SNiagaraOverviewStack::IsModuleDebugDrawEnabled(UNiagaraStackItem * Item) const
```

AST · строки 1437–1440

```
1439 Возвращает Item->GetIsEnabled() && Item->IsDebugDrawEnabled()
```

<a id="sym-401425"></a>

## SNiagaraOverviewStack::GetDebugIconBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1442 · function

```
const FSlateBrush * SNiagaraOverviewStack::GetDebugIconBrush(UNiagaraStackItem * Item) const
```

AST · строки 1442–1447

```
1444 Возвращает IsModuleDebugDrawEnabled(Item)? FNiagaraEditorStyle::Get().GetBrush(TEXT("NiagaraEditor.Overview.DebugActive")) : FNiagaraEditorStyle::Get().GetBrush(TEXT("NiagaraEditor.Overview.DebugInactive"))
```

<a id="sym-401426"></a>

## SNiagaraOverviewStack::ToggleModuleDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1449 · function

```
FReply SNiagaraOverviewStack::ToggleModuleDebugDraw(UNiagaraStackItem * Item)
```

AST · строки 1449–1457

```
1451 Если (Item->SupportsDebugDraw())
1453   Вызывает Item->SetDebugDrawEnabled(!Item->IsDebugDrawEnabled())
1456 Возвращает FReply::Handled()
```

<a id="sym-401427"></a>

## SNiagaraOverviewStack::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1459 · function

```
void SNiagaraOverviewStack::OnSelectionChanged(UNiagaraStackEntry * InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1459–1497

```
1461 Если (bUpdatingStackSelectionFromOverviewSelection == false)
1463   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingOverviewSelectionFromStackSelection, true);
1464   Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
1465   Вызывает EntryListView->GetSelectedItems(SelectedEntries)
1467   Объявляет — TArray<UNiagaraStackEntry*> DeselectedEntries;
1469   Перебор — for (TWeakObjectPtr<UNiagaraStackEntry> PreviousSelectedEntry : PreviousSelection)
1471     Если (PreviousSelectedEntry.IsValid() && SelectedEntries.Contains(PreviousSelectedEntry.Get()) == false)
1473       Вызывает DeselectedEntries.Add(PreviousSelectedEntry.Get())
1477   Объявляет — bool bClearCurrentSelection = FSlateApplication::Get().GetModifierKeys().IsControlDown() == false;
1480   Если (InNewSelection && InNewSelection->IsA<UNiagaraStackSystemUserParametersGroup>())
1482     Вызывает InNewSelection->GetSystemViewModel()->FocusTab(TEXT("NiagaraSystemEditor_UserParameters"), true)
1484   Иначе
1486     Вызывает OverviewSelectionViewModel->UpdateSelectedEntries(SelectedEntries, DeselectedEntries, bClearCurrentSelection)
1489   Вызывает PreviousSelection.Empty()
1490   Перебор — for (UNiagaraStackEntry* SelectedEntry : SelectedEntries)
1492     Вызывает PreviousSelection.Add(SelectedEntry)
1495   Вызывает UpdateCommandContextSelection()
```

<a id="sym-401428"></a>

## SNiagaraOverviewStack::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1499 · function

```
void SNiagaraOverviewStack::SystemSelectionChanged()
```

AST · строки 1499–1541

```
1501 Если (bUpdatingOverviewSelectionFromStackSelection == false)
1503   Объявляет — TGuardValue<bool> UpdateGuard(bUpdatingStackSelectionFromOverviewSelection, true);
1505   Объявляет — TArray<UNiagaraStackEntry*> SelectedListViewStackEntries;
1506   Вызывает EntryListView->GetSelectedItems(SelectedListViewStackEntries)
1507   Объявляет — TArray<UNiagaraStackEntry*> SelectedOverviewEntries;
1508   Вызывает OverviewSelectionViewModel->GetSelectedEntries(SelectedOverviewEntries)
1510   Объявляет — TArray<UNiagaraStackEntry*> EntriesToDeselect;
1511   Перебор — for (UNiagaraStackEntry* SelectedListViewStackEntry : SelectedListViewStackEntries)
1513     Если (SelectedOverviewEntries.Contains(SelectedListViewStackEntry) == false)
1515       Вызывает EntriesToDeselect.Add(SelectedListViewStackEntry)
1519   Объявляет — TArray<UNiagaraStackEntry*> EntriesToSelect;
1520   Вызывает RefreshEntryList()
1521   Перебор — for (UNiagaraStackEntry* SelectedOverviewEntry : SelectedOverviewEntries)
1523     Если (FlattenedEntryList.Contains(SelectedOverviewEntry))
1525       Вызывает EntriesToSelect.Add(SelectedOverviewEntry)
1529   Перебор — for (UNiagaraStackEntry* EntryToDeselect : EntriesToDeselect)
1531     Вызывает EntryListView->SetItemSelection(EntryToDeselect, false)
1534   Перебор — for (UNiagaraStackEntry* EntryToSelect : EntriesToSelect)
1536     Вызывает EntryListView->SetItemSelection(EntryToSelect, true)
1539   Вызывает UpdateCommandContextSelection()
```

<a id="sym-401429"></a>

## SNiagaraOverviewStack::UpdateCommandContextSelection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1543 · function

```
void SNiagaraOverviewStack::UpdateCommandContextSelection()
```

AST · строки 1543–1548

```
1545 Объявляет — TArray<UNiagaraStackEntry*> SelectedListViewStackEntries;
1546 Вызывает EntryListView->GetSelectedItems(SelectedListViewStackEntries)
1547 Вызывает StackCommandContext->SetSelectedEntries(SelectedListViewStackEntries)
```

<a id="sym-401430"></a>

## SNiagaraOverviewStack::OnRowDragDetected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1550 · function

```
FReply SNiagaraOverviewStack::OnRowDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TWeakObjectPtr<UNiagaraStackEntry> InStackEntryWeak)
```

AST · строки 1550–1561

```
1552 Объявляет — UNiagaraStackEntry* StackEntry = InStackEntryWeak.Get();
1553 Если (StackEntry != nullptr && StackEntry->CanDrag())
1555   Объявляет — TArray<UNiagaraStackEntry*> EntriesToDrag;
1556   Вызывает StackEntry->GetSystemViewModel()->GetSelectionViewModel()->GetSelectedEntries(EntriesToDrag)
1557   Вызывает EntriesToDrag.AddUnique(StackEntry)
1558   Возвращает FReply::Handled().BeginDragDrop(FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries(EntriesToDrag))
1560 Возвращает FReply::Unhandled()
```

<a id="sym-401431"></a>

## SNiagaraOverviewStack::OnRowDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1563 · function

```
void SNiagaraOverviewStack::OnRowDragLeave(const FDragDropEvent & InDragDropEvent)
```

Передаёт управление FNiagaraStackEditorWidgetsUtilities::HandleDragLeave с аргументами InDragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 1563–1566

```
1565 Вызывает FNiagaraStackEditorWidgetsUtilities::HandleDragLeave(InDragDropEvent)
```

<a id="sym-401432"></a>

## SNiagaraOverviewStack::OnRowCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1568 · function

```
TOptional<EItemDropZone> SNiagaraOverviewStack::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

Возвращает результат FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry с аргументами InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::Overview. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1568–1571

```
1570 Возвращает FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry(InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::Overview)
```

<a id="sym-401433"></a>

## SNiagaraOverviewStack::OnRowAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1573 · function

```
FReply SNiagaraOverviewStack::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

AST · строки 1573–1577

```
1575 Объявляет — bool bHandled = FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry(InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::Overview);
1576 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-401434"></a>

## SNiagaraOverviewStack::OnItemGroupEnabledStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1579 · function

```
void SNiagaraOverviewStack::OnItemGroupEnabledStateChanged(ECheckBoxState InCheckState,UNiagaraStackItemGroup * Group)
```

Передаёт управление Group->SetIsEnabled с аргументами InCheckState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 1579–1582

```
1581 Вызывает Group->SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-401435"></a>

## SNiagaraOverviewStack::ItemGroupCheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1584 · function

```
ECheckBoxState SNiagaraOverviewStack::ItemGroupCheckEnabledStatus(UNiagaraStackItemGroup * Group) const
```

AST · строки 1584–1587

```
1586 Возвращает Group->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401436"></a>

## SNiagaraOverviewStack::GetItemGroupEnabledCheckboxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1589 · function

```
bool SNiagaraOverviewStack::GetItemGroupEnabledCheckboxEnabled(UNiagaraStackItemGroup * Group) const
```

Возвращает результат Group->GetOwnerIsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1589–1592

```
1591 Возвращает Group->GetOwnerIsEnabled()
```

<a id="sym-401437"></a>

## SNiagaraOverviewStack::GetItemGroupDeleteButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1594 · function

```
FText SNiagaraOverviewStack::GetItemGroupDeleteButtonToolTip(UNiagaraStackItemGroup * Group) const
```

AST · строки 1594–1599

```
1596 Объявляет — FText Message;
1597 Вызывает Group->TestCanDeleteWithMessage(Message)
1598 Возвращает Message
```

<a id="sym-401438"></a>

## SNiagaraOverviewStack::GetItemGroupDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1601 · function

```
EVisibility SNiagaraOverviewStack::GetItemGroupDeleteButtonVisibility(UNiagaraStackItemGroup * Group) const
```

AST · строки 1601–1606

```
1603 Объявляет — FText UnusedMessage;
1604 Возвращает Group->SupportsDelete() && Group->TestCanDeleteWithMessage(UnusedMessage) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401439"></a>

## SNiagaraOverviewStack::OnItemGroupDeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.cpp, строка 1608 · function

```
FReply SNiagaraOverviewStack::OnItemGroupDeleteClicked(UNiagaraStackItemGroup * Group)
```

AST · строки 1608–1612

```
1610 Вызывает Group->Delete()
1611 Возвращает FReply::Handled()
```

<a id="sym-401440"></a>

## SNiagaraOverviewStack::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 24 · function

```
SNiagaraOverviewStack::SLATE_BEGIN_ARGS(SNiagaraOverviewStack)
```

AST · строки 24–26

```
25 Инициализирует — : _AllowedClasses({UNiagaraStackItem::StaticClass(), UNiagaraStackItemGroup::StaticClass()})
26 Пустое тело функции.
```

<a id="sym-401441"></a>

## SNiagaraOverviewStack::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 27 · prototype

```
SNiagaraOverviewStack::SLATE_ARGUMENT(TArray<UClass * >,AllowedClasses)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-401442"></a>

## SNiagaraOverviewStack::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 30 · prototype

```
void SNiagaraOverviewStack::Construct(const FArguments & InArgs,UNiagaraStackViewModel & InStackViewModel,UNiagaraSystemSelectionViewModel & InOverviewSelectionViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401402)

<a id="sym-401443"></a>

## SNiagaraOverviewStack::SupportsKeyboardFocus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 34 · prototype

```
bool SNiagaraOverviewStack::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401404)

<a id="sym-401444"></a>

## SNiagaraOverviewStack::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 36 · prototype

```
FReply SNiagaraOverviewStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401405)

<a id="sym-401445"></a>

## SNiagaraOverviewStack::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 38 · prototype

```
void SNiagaraOverviewStack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0402.md#sym-401406)

<a id="sym-401446"></a>

## SNiagaraOverviewStack::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 40 · prototype

```
EVisibility SNiagaraOverviewStack::GetIssueIconVisibility(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401407)

<a id="sym-401447"></a>

## SNiagaraOverviewStack::GetUsageIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 41 · prototype

```
EVisibility SNiagaraOverviewStack::GetUsageIconVisibility(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401411)

<a id="sym-401448"></a>

## SNiagaraOverviewStack::GetUsageIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 42 · prototype

```
const FSlateBrush * SNiagaraOverviewStack::GetUsageIcon(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401408)

<a id="sym-401449"></a>

## SNiagaraOverviewStack::GetUsageIconWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 43 · prototype

```
int32 SNiagaraOverviewStack::GetUsageIconWidth(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401409)

<a id="sym-401450"></a>

## SNiagaraOverviewStack::GetUsageIconHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 44 · prototype

```
int32 SNiagaraOverviewStack::GetUsageIconHeight(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401410)

<a id="sym-401451"></a>

## SNiagaraOverviewStack::GetUsageTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 45 · prototype

```
FText SNiagaraOverviewStack::GetUsageTooltip(UNiagaraStackEntry * StackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401412)

<a id="sym-401452"></a>

## SNiagaraOverviewStack::AddEntriesRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 48 · prototype

```
void SNiagaraOverviewStack::AddEntriesRecursive(UNiagaraStackEntry & EntryToAdd,TArray<UNiagaraStackEntry * > & EntryList,const TArray<UClass * > & AcceptableClasses,TArray<UNiagaraStackEntry * > ParentChain)
```

[Разбор связанной реализации](symbols-0402.md#sym-401413)

<a id="sym-401453"></a>

## SNiagaraOverviewStack::RefreshEntryList

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 50 · prototype

```
void SNiagaraOverviewStack::RefreshEntryList()
```

[Разбор связанной реализации](symbols-0402.md#sym-401415)

<a id="sym-401454"></a>

## SNiagaraOverviewStack::EntryExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 52 · prototype

```
void SNiagaraOverviewStack::EntryExpansionChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401416)

<a id="sym-401455"></a>

## SNiagaraOverviewStack::EntryExpansionInOverviewChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 53 · prototype

```
void SNiagaraOverviewStack::EntryExpansionInOverviewChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401417)

<a id="sym-401456"></a>

## SNiagaraOverviewStack::EntryStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 54 · prototype

```
void SNiagaraOverviewStack::EntryStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0402.md#sym-401418)

<a id="sym-401457"></a>

## SNiagaraOverviewStack::OnGenerateRowForEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 56 · prototype

```
TSharedRef<ITableRow> SNiagaraOverviewStack::OnGenerateRowForEntry(UNiagaraStackEntry * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0402.md#sym-401419)

<a id="sym-401458"></a>

## SNiagaraOverviewStack::GetEnabledCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 58 · prototype

```
EVisibility SNiagaraOverviewStack::GetEnabledCheckBoxVisibility(UNiagaraStackItem * Item) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401422)

<a id="sym-401459"></a>

## SNiagaraOverviewStack::GetShouldDebugDrawStatusVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 60 · prototype

```
EVisibility SNiagaraOverviewStack::GetShouldDebugDrawStatusVisibility(UNiagaraStackItem * Item) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401423)

<a id="sym-401460"></a>

## SNiagaraOverviewStack::IsModuleDebugDrawEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 62 · prototype

```
bool SNiagaraOverviewStack::IsModuleDebugDrawEnabled(UNiagaraStackItem * Item) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401424)

<a id="sym-401461"></a>

## SNiagaraOverviewStack::GetDebugIconBrush

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 64 · prototype

```
const FSlateBrush * SNiagaraOverviewStack::GetDebugIconBrush(UNiagaraStackItem * Item) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401425)

<a id="sym-401462"></a>

## SNiagaraOverviewStack::ToggleModuleDebugDraw

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 66 · prototype

```
FReply SNiagaraOverviewStack::ToggleModuleDebugDraw(UNiagaraStackItem * Item)
```

[Разбор связанной реализации](symbols-0402.md#sym-401426)

<a id="sym-401463"></a>

## SNiagaraOverviewStack::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 68 · prototype

```
void SNiagaraOverviewStack::OnSelectionChanged(UNiagaraStackEntry * InNewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0402.md#sym-401427)

<a id="sym-401464"></a>

## SNiagaraOverviewStack::SystemSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 70 · prototype

```
void SNiagaraOverviewStack::SystemSelectionChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401428)

<a id="sym-401465"></a>

## SNiagaraOverviewStack::UpdateCommandContextSelection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 72 · prototype

```
void SNiagaraOverviewStack::UpdateCommandContextSelection()
```

[Разбор связанной реализации](symbols-0402.md#sym-401429)

<a id="sym-401466"></a>

## SNiagaraOverviewStack::OnRowDragDetected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 74 · prototype

```
FReply SNiagaraOverviewStack::OnRowDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,TWeakObjectPtr<UNiagaraStackEntry> InStackEntryWeak)
```

[Разбор связанной реализации](symbols-0402.md#sym-401430)

<a id="sym-401467"></a>

## SNiagaraOverviewStack::OnRowDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 76 · prototype

```
void SNiagaraOverviewStack::OnRowDragLeave(const FDragDropEvent & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401431)

<a id="sym-401468"></a>

## SNiagaraOverviewStack::OnRowCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 78 · prototype

```
TOptional<EItemDropZone> SNiagaraOverviewStack::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401432)

<a id="sym-401469"></a>

## SNiagaraOverviewStack::OnRowAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 80 · prototype

```
FReply SNiagaraOverviewStack::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401433)

<a id="sym-401470"></a>

## SNiagaraOverviewStack::OnItemGroupEnabledStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 82 · prototype

```
void SNiagaraOverviewStack::OnItemGroupEnabledStateChanged(ECheckBoxState InCheckState,UNiagaraStackItemGroup * Group)
```

[Разбор связанной реализации](symbols-0402.md#sym-401434)

<a id="sym-401471"></a>

## SNiagaraOverviewStack::ItemGroupCheckEnabledStatus

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 83 · prototype

```
ECheckBoxState SNiagaraOverviewStack::ItemGroupCheckEnabledStatus(UNiagaraStackItemGroup * Group) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401435)

<a id="sym-401472"></a>

## SNiagaraOverviewStack::GetItemGroupEnabledCheckboxEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 84 · prototype

```
bool SNiagaraOverviewStack::GetItemGroupEnabledCheckboxEnabled(UNiagaraStackItemGroup * Group) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401436)

<a id="sym-401473"></a>

## SNiagaraOverviewStack::GetItemGroupDeleteButtonToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 86 · prototype

```
FText SNiagaraOverviewStack::GetItemGroupDeleteButtonToolTip(UNiagaraStackItemGroup * Group) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401437)

<a id="sym-401474"></a>

## SNiagaraOverviewStack::GetItemGroupDeleteButtonIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 87 · prototype

```
bool SNiagaraOverviewStack::GetItemGroupDeleteButtonIsEnabled(UNiagaraStackItemGroup * Group) const
```

Реализация для этой записи пока не установлена.

<a id="sym-401475"></a>

## SNiagaraOverviewStack::GetItemGroupDeleteButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 88 · prototype

```
EVisibility SNiagaraOverviewStack::GetItemGroupDeleteButtonVisibility(UNiagaraStackItemGroup * Group) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401438)

<a id="sym-401476"></a>

## SNiagaraOverviewStack::OnItemGroupDeleteClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStack.h, строка 89 · prototype

```
FReply SNiagaraOverviewStack::OnItemGroupDeleteClicked(UNiagaraStackItemGroup * Group)
```

[Разбор связанной реализации](symbols-0402.md#sym-401439)

<a id="sym-401477"></a>

## SNiagaraOverviewStackNode::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 59 · function

```
void SNiagaraOverviewStackNode::Construct(const FArguments & InArgs,UNiagaraOverviewNode * InNode)
```

AST · строки 59–106

```
61 Записывает в GraphNode значение InNode
62 Записывает в OverviewStackNode значение InNode
63 Записывает в StackViewModel значение nullptr
64 Записывает в OverviewSelectionViewModel значение nullptr
65 Записывает в CurrentIssueIndex значение -1
67 Записывает в TitleBorderMargin значение FMargin(2.f, 5.f, 30.f, 3.f)
69 Вызывает EmitterHandleViewModelWeak.Reset()
71 Если (OverviewStackNode->GetOwningSystem() != nullptr)
73   Объявляет — FNiagaraEditorModule& NiagaraEditorModule = FNiagaraEditorModule::Get();
74   Объявляет — TSharedPtr<FNiagaraSystemViewModel> OwningSystemViewModel = NiagaraEditorModule.GetExistingViewModelForSystem(OverviewStackNode->GetOwningSystem());
75   Если (OwningSystemViewModel.IsValid())
78     Вызывает OwningSystemViewModel->OnEmitterHandleViewModelsChanged().AddSP(this, &SNiagaraOverviewStackNode::BindEditorDataDelegates)
79     Если (OverviewStackNode->GetEmitterHandleGuid().IsValid() == false)
81       Записывает в StackViewModel значение OwningSystemViewModel->GetSystemStackViewModel()
83     Иначе
85       Записывает в EmitterHandleViewModelWeak значение OwningSystemViewModel->GetEmitterHandleViewModelById(OverviewStackNode->GetEmitterHandleGuid())
86       Если (EmitterHandleViewModelWeak.IsValid())
88         Записывает в StackViewModel значение EmitterHandleViewModelWeak.Pin()->GetEmitterStackViewModel()
92     Записывает в OverviewSelectionViewModel значение OwningSystemViewModel->GetSelectionViewModel()
93     Записывает в ScalabilityViewModel значение OwningSystemViewModel->GetScalabilityViewModel()
95     Если (ScalabilityViewModel.IsValid())
97       Записывает в bScalabilityModeActive значение ScalabilityViewModel->IsActive()
98       Вызывает ScalabilityViewModel->OnScalabilityModeChanged().AddSP(this, &SNiagaraOverviewStackNode::OnScalabilityModeChanged)
103 Вызывает BindEditorDataDelegates()
105 Вызывает UpdateGraphNode()
```

<a id="sym-401478"></a>

## SNiagaraOverviewStackNode::~SNiagaraOverviewStackNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 108 · function

```
SNiagaraOverviewStackNode::~SNiagaraOverviewStackNode()
```

AST · строки 108–116

```
110 Если (ScalabilityViewModel.IsValid())
112   Вызывает ScalabilityViewModel->OnScalabilityModeChanged().RemoveAll(this)
115 Вызывает UnbindEditorDataDelegates()
```

<a id="sym-401479"></a>

## SNiagaraOverviewStackNode::BindEditorDataDelegates

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 118 · function

```
void SNiagaraOverviewStackNode::BindEditorDataDelegates()
```

AST · строки 118–127

```
120 Вызывает UnbindEditorDataDelegates()
122 Если (EmitterHandleViewModelWeak.IsValid())
124   Вызывает EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().OnPersistentDataChanged().AddSP(this, &SNiagaraOverviewStackNode::RefreshEmitterThumbnailPreview)
125   Вызывает EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().AddSP(this, &SNiagaraOverviewStackNode::UpdateGraphNode)
```

<a id="sym-401480"></a>

## SNiagaraOverviewStackNode::UnbindEditorDataDelegates

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 129 · function

```
void SNiagaraOverviewStackNode::UnbindEditorDataDelegates() const
```

AST · строки 129–136

```
131 Если (EmitterHandleViewModelWeak.IsValid() && EmitterHandleViewModelWeak.Pin()->GetEmitterHandle() != nullptr)
133   Вызывает EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().OnPersistentDataChanged().RemoveAll(this)
134   Вызывает EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().OnSummaryViewStateChanged().RemoveAll(this)
```

<a id="sym-401481"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 138 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 138–149

```
140 Выбор ветви — switch(DisplayMode)
142   Ветка EDisplayMode::Default
143     Возвращает CreateTitleWidget_Default(NodeTitle)
144   Ветка EDisplayMode::Summary
145     Возвращает CreateTitleWidget_Summary(NodeTitle)
146   Ветка default
147     Возвращает CreateTitleWidget_Default(NodeTitle)
```

<a id="sym-401482"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 151 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget()
```

AST · строки 151–162

```
153 Выбор ветви — switch(DisplayMode)
155   Ветка EDisplayMode::Default
156     Возвращает CreateTitleRightWidget_Default()
157   Ветка EDisplayMode::Summary
158     Возвращает CreateTitleRightWidget_Summary()
159   Ветка default
160     Возвращает CreateTitleRightWidget_Default()
```

<a id="sym-401483"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 164 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea()
```

AST · строки 164–175

```
166 Выбор ветви — switch(DisplayMode)
168   Ветка EDisplayMode::Default
169     Возвращает CreateNodeContentArea_Default()
170   Ветка EDisplayMode::Summary
171     Возвращает CreateNodeContentArea_Summary()
172   Ветка default
173     Возвращает CreateNodeContentArea_Default()
```

<a id="sym-401484"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 177 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar()
```

AST · строки 177–188

```
179 Выбор ветви — switch(DisplayMode)
181   Ветка EDisplayMode::Default
182     Возвращает CreateTopContentBar_Default()
183   Ветка EDisplayMode::Summary
184     Возвращает CreateTopContentBar_Summary()
185   Ветка default
186     Возвращает CreateTopContentBar_Default()
```

<a id="sym-401485"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 190 · function

```
FText SNiagaraOverviewStackNode::GetSpawnCountScaleText() const
```

AST · строки 190–204

```
192 Если (EmitterHandleViewModelWeak.IsValid())
194   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModelWeak.Pin()->GetEmitterHandle()->GetInstance().GetEmitterData())
196     Если (EmitterData->GetScalabilitySettings().bScaleSpawnCount)
198       Возвращает FText::FromString(FString::SanitizeFloat(EmitterData->GetScalabilitySettings().SpawnCountScale))
203 Возвращает FText::GetEmpty()
```

<a id="sym-401486"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 206 · function

```
FText SNiagaraOverviewStackNode::GetSpawnCountScaleTooltip() const
```

AST · строки 206–221

```
208 Если (EmitterHandleViewModelWeak.IsValid())
210   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModelWeak.Pin()->GetEmitterHandle()->GetInstance().GetEmitterData())
212     Если (EmitterData->GetScalabilitySettings().bScaleSpawnCount)
214       Возвращает FText::FormatOrdered(LOCTEXT("EmitterSpawnCountScaleInfoTooltip", "This emitter currently uses a Spawn Count Scale of {0}.\nThis affects the number of spawned particles. Enter Scalability Mode to view & edit."), FText::FromString(FString::SanitizeFloat(EmitterData->GetScalabilitySettings().SpawnCountScale)))
220 Возвращает FText::GetEmpty()
```

<a id="sym-401487"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 223 · function

```
EVisibility SNiagaraOverviewStackNode::GetSpawnCountScaleTextVisibility() const
```

AST · строки 223–237

```
225 Если (EmitterHandleViewModelWeak.IsValid())
227   Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandleViewModelWeak.Pin()->GetEmitterHandle()->GetInstance().GetEmitterData())
229     Если (EmitterData->GetScalabilitySettings().bScaleSpawnCount && EmitterData->GetScalabilitySettings().SpawnCountScale != 1.f)
231       Возвращает EVisibility::Visible
236 Возвращает EVisibility::Collapsed
```

<a id="sym-401488"></a>

## SNiagaraOverviewStackNode::IsScalabilityModeActive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 239 · function

```
ECheckBoxState SNiagaraOverviewStackNode::IsScalabilityModeActive() const
```

AST · строки 239–254

```
241 Объявляет — TSharedPtr<FNiagaraSystemViewModel> NiagaraSystemViewModel;
243 Если (ScalabilityViewModel.IsValid())
245   Записывает в NiagaraSystemViewModel значение ScalabilityViewModel->GetSystemViewModel().Pin()
248 Если (NiagaraSystemViewModel.IsValid())
250   Возвращает NiagaraSystemViewModel->GetWorkflowMode().IsEqual(FNiagaraSystemToolkitModeBase::ScalabilityModeName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
253 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-401489"></a>

## SNiagaraOverviewStackNode::OnScalabilityModeStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 256 · function

```
void SNiagaraOverviewStackNode::OnScalabilityModeStateChanged(ECheckBoxState CheckBoxState)
```

AST · строки 256–276

```
258 Объявляет — TSharedPtr<FNiagaraSystemViewModel> NiagaraSystemViewModel;
260 Если (ScalabilityViewModel.IsValid())
262   Записывает в NiagaraSystemViewModel значение ScalabilityViewModel->GetSystemViewModel().Pin()
265 Если (NiagaraSystemViewModel.IsValid())
267   Если (NiagaraSystemViewModel->GetWorkflowMode().IsEqual(FNiagaraSystemToolkitModeBase::ScalabilityModeName))
269     Вызывает NiagaraSystemViewModel->SetWorkflowMode(FNiagaraSystemToolkitModeBase::DefaultModeName)
271   Иначе
273     Вызывает NiagaraSystemViewModel->SetWorkflowMode(FNiagaraSystemToolkitModeBase::ScalabilityModeName)
```

<a id="sym-401490"></a>

## SNiagaraOverviewStackNode::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 278 · function

```
FReply SNiagaraOverviewStackNode::OnCycleThroughIssues()
```

AST · строки 278–312

```
280 Объявляет — const TArray<UNiagaraStackEntry*>& ChildrenWithIssues = StackViewModel->GetRootEntry()->GetAllChildrenWithIssues();
281 Если (ChildrenWithIssues.Num() > 0)
283   Операция — ++CurrentIssueIndex
285   Если (CurrentIssueIndex >= ChildrenWithIssues.Num())
287     Записывает в CurrentIssueIndex значение 0
290   Если (ChildrenWithIssues.IsValidIndex(CurrentIssueIndex))
292     Объявляет — UNiagaraStackEntry* ChildIssue = ChildrenWithIssues[CurrentIssueIndex];
293     Объявляет — UNiagaraStackEntry* ChildToSelect = Cast<UNiagaraStackModuleItem>(ChildIssue);
294     Если (ChildToSelect == nullptr)
296       Записывает в ChildToSelect значение ChildIssue->GetTypedOuter<UNiagaraStackModuleItem>()
299     Если (ChildToSelect == nullptr)
301       Записывает в ChildToSelect значение Cast<UNiagaraStackItemGroup>(ChildIssue)
304     Если (ChildToSelect != nullptr)
306       Вызывает OverviewSelectionViewModel->UpdateSelectedEntries(TArray<UNiagaraStackEntry*> { ChildToSelect }, TArray<UNiagaraStackEntry*>(), true /* bClearCurrentSelection */ )
311 Возвращает FReply::Handled()
```

<a id="sym-401491"></a>

## SNiagaraOverviewStackNode::OnCaptureThumbnailButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 314 · function

```
FReply SNiagaraOverviewStackNode::OnCaptureThumbnailButtonClicked()
```

AST · строки 314–324

```
316 Если (EmitterHandleViewModelWeak.IsValid())
318   Вызывает EmitterHandleViewModelWeak.Pin()->RequestCaptureThumbnail()
320   Возвращает FReply::Handled()
323 Возвращает FReply::Unhandled()
```

<a id="sym-401492"></a>

## SNiagaraOverviewStackNode::OnRendererThumbnailClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 326 · function

```
FReply SNiagaraOverviewStackNode::OnRendererThumbnailClicked(UNiagaraStackRendererItem * StackRendererItem)
```

AST · строки 326–335

```
328 Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
329 Вызывает SelectedEntries.Add(StackRendererItem)
330 Объявляет — TArray<UNiagaraStackEntry*> DeselectedEntries;
331 Вызывает OverviewSelectionViewModel->UpdateSelectedEntries(SelectedEntries, DeselectedEntries, true)
333 Записывает в CurrentIssueIndex значение -1
334 Возвращает FReply::Handled()
```

<a id="sym-401493"></a>

## SNiagaraOverviewStackNode::OnPropertiesButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 337 · function

```
FReply SNiagaraOverviewStackNode::OnPropertiesButtonClicked() const
```

AST · строки 337–349

```
339 Если (EmitterHandleViewModelWeak.IsValid())
341   Объявляет — TArray<UNiagaraStackEmitterPropertiesGroup*> EmitterProperties;
342   Вызывает EmitterHandleViewModelWeak.Pin()->GetEmitterStackViewModel()->GetRootEntry()->GetUnfilteredChildrenOfType(EmitterProperties)
344   Вызывает ensure(EmitterProperties.Num() == 1)
345   Вызывает EmitterHandleViewModelWeak.Pin()->GetOwningSystemViewModel()->GetSelectionViewModel()->UpdateSelectedEntries({EmitterProperties[0]}, {}, true)
348 Возвращает FReply::Handled()
```

<a id="sym-401494"></a>

## SNiagaraOverviewStackNode::RefreshEmitterThumbnailPreview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 351 · function

```
void SNiagaraOverviewStackNode::RefreshEmitterThumbnailPreview()
```

AST · строки 351–366

```
353 Если (EmitterHandleViewModelWeak.IsValid() && ThumbnailContainer.IsValid())
355   Если (EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().GetThumbnail() != nullptr)
357     Записывает в PreviewThumbnail значение MakeShared<FAssetThumbnail>(EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().GetThumbnail(), 200.f, 200.f, UThumbnailManager::Get().GetSharedThumbnailPool())
358     Вызывает ThumbnailContainer->SetContent(PreviewThumbnail->MakeThumbnailWidget())
360   Иначе
362     Записывает в PreviewThumbnail значение MakeShared<FAssetThumbnail>(EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEmitter().Emitter, 200.f, 200.f, UThumbnailManager::Get().GetSharedThumbnailPool())
363     Вызывает ThumbnailContainer->SetContent(PreviewThumbnail->MakeThumbnailWidget())
```

<a id="sym-401495"></a>

## SNiagaraOverviewStackNode::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 368 · function

```
void SNiagaraOverviewStackNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 368–397

```
370 Если (OverviewStackNode != nullptr)
373   Если (FSlateApplication::Get().IsDragDropping())
375     Если (ContentAreaWidget)
377       Вызывает ContentAreaWidget->MarkPrepassAsDirty()
381   Если (OverviewStackNode->IsRenamePending() && !SGraphNode::IsRenamePending())
383     Вызывает SGraphNode::RequestRename()
384     Вызывает OverviewStackNode->RenameStarted()
387   Если (ScalabilityWrapper != nullptr && !UseLowDetailNodeContent())
389     Записывает в LastHighDetailSize значение ScalabilityWrapper->GetTickSpaceGeometry().Size
390     Если (GeometryTickForSize > 0)
393       Операция — GeometryTickForSize--
```

<a id="sym-401496"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 399 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget_Default(TSharedPtr<SNodeTitle> NodeTitle)
```

AST · строки 399–446

```
401 Объявляет — TSharedRef<SWidget> DefaultTitle = SGraphNode::CreateTitleWidget(NodeTitle);
402 Вызывает DefaultTitle->SetToolTipText(TAttribute<FText>::CreateSP(NodeTitle.Get(), &SNodeTitle::GetHeadTitle))
404 Если (StackViewModel == nullptr)
406   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0, 0, 5, 0) [ SNew(STextBlock) .Text(LOCTEXT("InvalidNode", "INVALID")) ] + SHorizontalBox::Slot() [ DefaultTitle ]
419 Объявляет — TSharedPtr<SWidget> TitleWidget = SNew(SHorizontalBox) // Summary View Controls + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.f) [ CreateSummaryViewToggle() ] // Enabled checkbox + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 2.f, 2.f, 2.f) [ CreateEnabledCheckbox() ] // Name + SHorizontalBox::Slot() .Padding(3, 0, 0, 0) .AutoWidth() .MaxWidth(NodeTitleMaxSize) [ DefaultTitle ];
445 Возвращает TitleWidget.ToSharedRef()
```

<a id="sym-401497"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 448 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget_Default()
```

AST · строки 448–493

```
450 Если (StackViewModel == nullptr)
452   Возвращает SNullWidget::NullWidget
454 Возвращает SNew(SHorizontalBox) // open parent button + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 1, 0) [ CreateOpenParentButton() ] // version selector + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .Padding(1, 0, 2, 0) [ CreateVersionSelectorButton() ] // scalability controls + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ CreateScalabilityControls() ] // issue/error icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 1, 0) [ SNew(SNiagaraStackIssueIcon, StackViewModel, StackViewModel->GetRootEntry()) .Visibility(this, &SNiagaraOverviewStackNode::GetIssueIconVisibility) .OnClicked(this, &SNiagaraOverviewStackNode::OnCycleThroughIssues) ]
```

<a id="sym-401498"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 495 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea_Default()
```

AST · строки 495–604

```
497 Объявляет — TSharedPtr<SWidget> ContentWidget;
498 Если (StackViewModel != nullptr && OverviewSelectionViewModel != nullptr)
500   Записывает в ContentWidget значение SNew(SNiagaraOverviewStack, *StackViewModel, *OverviewSelectionViewModel) .AllowedClasses({UNiagaraStackItemGroup::StaticClass(), UNiagaraStackItem::StaticClass()})
503 Иначе
505   Записывает в ContentWidget значение SNullWidget::NullWidget
508 Объявляет — TSharedPtr<SVerticalBox> NodeBox;
511 Объявляет — TSharedRef<SWidget> NodeWidget = SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(2, 2, 2, 4)) [ SAssignNew(NodeBox, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(2.f) [ CreateTopContentBar() ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.f) [ SNew(SBorder) .BorderImage(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.SystemOverview.NodeBackgroundBorder")) .BorderBackgroundColor(FStyleColors::Panel) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0, 0, 0, 4)) [ ContentWidget.ToSharedRef() ] ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ] ];
564 Объявляет — TSharedRef<SWidget> DetailedContent = SNew(SLevelOfDetailBranchNode) .UseLowDetailSlot(this, &SNiagaraOverviewStackNode::UseLowDetailNodeContent) .LowDetail() [ SNew(SBox) .WidthOverride(this, &SNiagaraOverviewStackNode::GetLowDetailDesiredWidth) .HeightOverride(this, &SNiagaraOverviewStackNode::GetLowDetailDesiredHeight) [ SNew(STextBlock) .Text(this, &SNiagaraOverviewStackNode::GetLowDetailNodeTitle) .TextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.SystemOverview.ZoomedOutNodeFont")) .Visibility(EVisibility::HitTestInvisible) .Clipping(EWidgetClipping::Inherit) ] ] .HighDetail() [ NodeWidget ];
584 Записывает в ScalabilityWrapper значение SNew(SOverlay) + SOverlay::Slot() [ DetailedContent ] + SOverlay::Slot() .Padding(0, 1) [ SNew(SBorder) .Visibility(this, &SNiagaraOverviewStackNode::ShowExcludedOverlay) .BorderImage(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.SystemOverview.ExcludedFromScalability.NodeBody")) .BorderBackgroundColor(TAttribute<FSlateColor>(this, &SNiagaraOverviewStackNode::GetScalabilityTintAlpha)) ]
598 Записывает в ContentAreaWidget значение SNew(SInvalidationPanel) [ ScalabilityWrapper.ToSharedRef() ]
603 Возвращает ContentAreaWidget.ToSharedRef()
```

<a id="sym-401499"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 606 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar_Default()
```

AST · строки 606–644

```
608 Объявляет — TSharedRef<SHorizontalBox> TopContentBar = SNew(SHorizontalBox);
610 Если (EmitterHandleViewModelWeak.IsValid())
613   Операция — TopContentBar->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ CreateIsolateButton() ]
623   Операция — TopContentBar->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2, 0, 0, 0) [ CreateBoundsButton() ]
633   Операция — TopContentBar->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .MaxWidth(300.f) [ CreateEmitterRendererThumbnails() ]
643 Возвращает TopContentBar
```

<a id="sym-401500"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 646 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget_Summary(TSharedPtr<SNodeTitle> NodeTitle)
```

Возвращает результат CreateTitleWidget_Default с аргументами NodeTitle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–650

```
649 Возвращает CreateTitleWidget_Default(NodeTitle)
```

<a id="sym-401501"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 652 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget_Summary()
```

AST · строки 652–671

```
654 Если (StackViewModel == nullptr)
656   Возвращает SNullWidget::NullWidget
659 Возвращает SNew(SHorizontalBox) // issue/error icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 1, 0) [ SNew(SNiagaraStackIssueIcon, StackViewModel, StackViewModel->GetRootEntry()) .Visibility(this, &SNiagaraOverviewStackNode::GetIssueIconVisibility) .OnClicked(this, &SNiagaraOverviewStackNode::OnCycleThroughIssues) ]
```

<a id="sym-401502"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 673 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea_Summary()
```

AST · строки 673–686

```
675 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateTopContentBar() ] + SVerticalBox::Slot() .Padding(3.f) [ CreateEmitterThumbnail() ]
```

<a id="sym-401503"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 688 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar_Summary()
```

AST · строки 688–743

```
690 Объявляет — TSharedRef<SHorizontalBox> TopContentBar = SNew(SHorizontalBox);
692 Операция — TopContentBar->AddSlot() .AutoWidth() .Padding(4.f, 5.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ CreateIsolateButton() ]
701 Операция — TopContentBar->AddSlot() [ SNew(SSpacer) ]
706 Операция — TopContentBar->AddSlot() .AutoWidth() .Padding(2.f, 5.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateLocalSpaceToggle() ]
715 Операция — TopContentBar->AddSlot() .AutoWidth() .Padding(2.f, 5.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateDeterminismToggle() ]
724 Операция — TopContentBar->AddSlot() .AutoWidth() .Padding(2.f, 5.f, 4.f, 5.f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ CreateSimTargetToggle() ]
742 Возвращает TopContentBar
```

<a id="sym-401504"></a>

## SNiagaraOverviewStackNode::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 745 · function

```
void SNiagaraOverviewStackNode::UpdateGraphNode()
```

AST · строки 745–754

```
747 Записывает в DisplayMode значение EDisplayMode::Default
748 Если (EmitterHandleViewModelWeak.IsValid())
750   Записывает в DisplayMode значение EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().ShouldShowSummaryView() ? EDisplayMode::Summary : DisplayMode
753 Вызывает SGraphNode::UpdateGraphNode()
```

<a id="sym-401505"></a>

## SNiagaraOverviewStackNode::GetNameOverflowPolicy

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 756 · function

```
TOptional<ETextOverflowPolicy> SNiagaraOverviewStackNode::GetNameOverflowPolicy() const
```

AST · строки 756–767

```
758 Если (EmitterHandleViewModelWeak.IsValid())
760   Если (DisplayMode == EDisplayMode::Summary)
762     Возвращает ETextOverflowPolicy::Ellipsis
766 Возвращает {}
```

<a id="sym-401506"></a>

## SNiagaraOverviewStackNode::GetScalabilityIndicatorVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 769 · function

```
EVisibility SNiagaraOverviewStackNode::GetScalabilityIndicatorVisibility() const
```

AST · строки 769–810

```
771 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
773 Если (EmitterHandleViewModel.IsValid())
775   Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel->GetEmitterHandle();
776   Объявляет — const FNiagaraPlatformSet* EmitterPlatformSet = nullptr;
777   Объявляет — const FNiagaraEmitterScalabilityOverrides* EmitterScalabilityOverrides = nullptr;
779   Если (EmitterHandle->GetEmitterMode() == ENiagaraEmitterMode::Standard)
781     Если (FVersionedNiagaraEmitterData* EmitterData = EmitterHandle->GetInstance().GetEmitterData())
783       Записывает в EmitterPlatformSet значение &EmitterData->Platforms
784       Записывает в EmitterScalabilityOverrides значение &EmitterData->ScalabilityOverrides
787   Иначе
789     Если (UNiagaraStatelessEmitter* StatelessEmitter = EmitterHandle->GetStatelessEmitter())
791       Записывает в EmitterPlatformSet значение &StatelessEmitter->GetPlatformSet()
792       Записывает в EmitterScalabilityOverrides значение &StatelessEmitter->GetScalabilityOverrides()
796   Объявляет — const bool bIsQualityLevelMaskSetup = EmitterPlatformSet && EmitterPlatformSet->QualityLevelMask != INDEX_NONE && EmitterPlatformSet->QualityLevelMask != FNiagaraPlatformSet::GetFullQualityLevelMask(GetDefault<UNiagaraSettings>()->QualityLevels.Num());
797   Объявляет — const bool bIsScalabilitySetup = EmitterScalabilityOverrides && EmitterScalabilityOverrides->Overrides.Num() != 0;
798   Возвращает (bIsQualityLevelMaskSetup || bIsScalabilitySetup) ? EVisibility::Visible : DisplayMode == EDisplayMode::Summary ? EVisibility::Hidden : EVisibility::Collapsed
801 Если (UNiagaraSystem* System = OverviewStackNode->GetOwningSystem())
803   Объявляет — bool bIsQualityLevelMaskSetup = System->GetScalabilityPlatformSet().QualityLevelMask != INDEX_NONE;
804   Объявляет — bool bIsScalabilityOverridden = System->GetOverrideScalabilitySettings();
805   Объявляет — bool bIsScalabilitySetup = bIsScalabilityOverridden || (System->GetScalabilityOverrides().Overrides.Num() != 0 || (bIsQualityLevelMaskSetup && System->GetScalabilityPlatformSet().QualityLevelMask != FNiagaraPlatformSet::GetFullQualityLevelMask(GetDefault<UNiagaraSettings>()->QualityLevels.Num())));
806   Возвращает bIsScalabilitySetup ? EVisibility::Visible : EVisibility::Collapsed
809 Возвращает EVisibility::Collapsed
```

<a id="sym-401507"></a>

## SNiagaraOverviewStackNode::UseLowDetailNodeContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 812 · function

```
bool SNiagaraOverviewStackNode::UseLowDetailNodeContent() const
```

AST · строки 812–825

```
814 Объявляет — const UNiagaraEditorSettings* NiagaraSettings = GetDefault<UNiagaraEditorSettings>();
815 Если (LastHighDetailSize.IsNearlyZero() || GeometryTickForSize > 0 || !NiagaraSettings->bSimplifyStackNodesAtLowResolution)
817   Возвращает false
820 Если (const SGraphPanel* MyOwnerPanel = GetOwnerPanel().Get())
822   Возвращает (MyOwnerPanel->GetCurrentLOD() <= EGraphRenderingLOD::LowDetail)
824 Возвращает false
```

<a id="sym-401508"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 827 · function

```
FVector2D SNiagaraOverviewStackNode::GetLowDetailDesiredSize() const
```

AST · строки 827–830

```
829 Возвращает LastHighDetailSize
```

<a id="sym-401509"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 832 · function

```
FOptionalSize SNiagaraOverviewStackNode::GetLowDetailDesiredWidth() const
```

AST · строки 832–835

```
834 Возвращает LastHighDetailSize.X
```

<a id="sym-401510"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 837 · function

```
FOptionalSize SNiagaraOverviewStackNode::GetLowDetailDesiredHeight() const
```

AST · строки 837–840

```
839 Возвращает LastHighDetailSize.Y
```

<a id="sym-401511"></a>

## NiagaraOverviewStackNode::IsUpperAlphaNumeric

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 850 · function

```
bool NiagaraOverviewStackNode::IsUpperAlphaNumeric(const TCHAR & c)
```

AST · строки 850–853

```
852 Возвращает (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
```

<a id="sym-401512"></a>

## NiagaraOverviewStackNode::PrettySplitString

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 857 · function

```
FString NiagaraOverviewStackNode::PrettySplitString(const FString & Input)
```

AST · строки 857–923

```
859 Объявляет — TArray<FStringView, TInlineAllocator<16>> Parts;
862 Объявляет — int32 Start = 0;
863 Цикл — for (int i = 0; i < Input.Len() - 1; i++)
865   Объявляет — TCHAR currentChar = Input[i];
866   Объявляет — TCHAR nextChar = Input[i + 1];
868   Объявляет — bool bIsLowerAlpha = currentChar >= 'a' && currentChar <= 'z';
871   Если (currentChar == '_')
873     Записывает в Start значение i + 1
876   Иначе
876     Если (nextChar == '_')
878       Вызывает Parts.Add(FStringView(&Input[Start], i - Start + 1))
879       Операция — i++
880       Записывает в Start значение i + 1
883     Иначе
883       Если (bIsLowerAlpha && IsUpperAlphaNumeric(nextChar))
885         Вызывает Parts.Add(FStringView(&Input[Start], i - Start + 1))
886         Записывает в Start значение i + 1
890 Если (Start < Input.Len())
892   Вызывает Parts.Add(FStringView(&Input[Start], Input.Len() - Start))
896 Объявляет — const UNiagaraEditorSettings* NiagaraSettings = GetDefault<UNiagaraEditorSettings>();
897 Объявляет — int32 MaxLength = FMath::Max(3, NiagaraSettings->LowResolutionNodeMaxNameChars);
898 Объявляет — TStringBuilder<128> SplitNameBuilder;
899 Объявляет — int32 RunningLength = 0;
900 Перебор — for (const FStringView& Split : Parts)
903   Если (Split.Len() + RunningLength > MaxLength && SplitNameBuilder.Len() > 0)
905     Вызывает SplitNameBuilder.AppendChar('\n')
906     Записывает в RunningLength значение 0
910   Если (Split.Len() > MaxLength)
912     Вызывает SplitNameBuilder.Append(Split.Left(MaxLength - 2))
913     Вызывает SplitNameBuilder.Append(TEXT("…"))
915   Иначе
917     Вызывает SplitNameBuilder.Append(Split)
919   Обновляет RunningLength операцией += с Split.Len()
922 Возвращает SplitNameBuilder.ToString()
```

<a id="sym-401513"></a>

## SNiagaraOverviewStackNode::GetLowDetailNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 926 · function

```
FText SNiagaraOverviewStackNode::GetLowDetailNodeTitle() const
```

AST · строки 926–934

```
928 Если (FString Title = GetEditableNodeTitle(); LowDetailTitleCache.Key != Title)
930   Записывает в LowDetailTitleCache.Key значение Title
931   Записывает в LowDetailTitleCache.Value значение FText::FromString(NiagaraOverviewStackNode::PrettySplitString(Title))
933 Возвращает LowDetailTitleCache.Value
```

<a id="sym-401514"></a>

## SNiagaraOverviewStackNode::CreateSummaryViewToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 936 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateSummaryViewToggle()
```

AST · строки 936–939

```
938 Возвращает SNew(SNiagaraSummaryViewToggle, EmitterHandleViewModelWeak.Pin() ? EmitterHandleViewModelWeak.Pin() : nullptr)
```

<a id="sym-401515"></a>

## SNiagaraOverviewStackNode::CreateLocalSpaceToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 941 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateLocalSpaceToggle()
```

AST · строки 941–944

```
943 Возвращает SNew(SNiagaraLocalSpaceToggle, EmitterHandleViewModelWeak.Pin() ? EmitterHandleViewModelWeak.Pin() : nullptr)
```

<a id="sym-401516"></a>

## SNiagaraOverviewStackNode::CreateEmitterThumbnail

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 946 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEmitterThumbnail()
```

AST · строки 946–979

```
948 Если (EmitterHandleViewModelWeak.IsValid())
950   Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
952   Объявляет — TSharedRef<SOverlay> PreviewOverlay = SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFill) [ SAssignNew(ThumbnailContainer, SBox) .WidthOverride(EmitterThumbnailSize) .HeightOverride(EmitterThumbnailSize) ] ] + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) .Padding(3.f) [ CreateCaptureThumbnailButton() ];
973   Вызывает RefreshEmitterThumbnailPreview()
975   Возвращает PreviewOverlay
978 Возвращает SNullWidget::NullWidget
```

<a id="sym-401517"></a>

## SNiagaraOverviewStackNode::CreateEmitterRendererThumbnails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 981 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEmitterRendererThumbnails()
```

AST · строки 981–990

```
983 Если (ensureMsgf(EmitterHandleViewModelWeak.IsValid(), TEXT("This should only ever be called on emitter nodes")))
985   Возвращает SNew(SNiagaraEmitterRendererThumbnails, EmitterHandleViewModelWeak.Pin().ToSharedRef()) .OnRendererThumbnailClicked(this, &SNiagaraOverviewStackNode::OnRendererThumbnailClicked)
989 Возвращает SNullWidget::NullWidget
```

<a id="sym-401518"></a>

## SNiagaraOverviewStackNode::CreateEnabledCheckbox

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 992 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEnabledCheckbox()
```

AST · строки 992–998

```
994 Возвращает SNew(SCheckBox) .Visibility(this, &SNiagaraOverviewStackNode::GetEnabledCheckBoxVisibility) .IsChecked(this, &SNiagaraOverviewStackNode::GetEnabledCheckState) .OnCheckStateChanged(this, &SNiagaraOverviewStackNode::OnEnabledCheckStateChanged)
```

<a id="sym-401519"></a>

## SNiagaraOverviewStackNode::CreateIsolateButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1000 · function

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateIsolateButton()
```

AST · строки 1000–1016

```
1002 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .ContentPadding(1) .ToolTipText(this, &SNiagaraOverviewStackNode::GetToggleIsolateToolTip) .OnClicked(this, &SNiagaraOverviewStackNode::OnToggleIsolateButtonClicked) .Visibility(this, &SNiagaraOverviewStackNode::GetToggleIsolateVisibility) .IsFocusable(false) .Content() [ SNew(SImage) .Image(this, &SNiagaraOverviewStackNode::GetToggleIsolateImage) .ColorAndOpacity(this, &SNiagaraOverviewStackNode::GetToggleIsolateImageColor) ]
```

<a id="sym-401520"></a>

## SNiagaraOverviewStackNode::CreateBoundsButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1018 · function

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateBoundsButton()
```

AST · строки 1018–1034

```
1020 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .ContentPadding(1) .ToolTipText(this, &SNiagaraOverviewStackNode::GetToggleBoundsToolTip) .OnClicked(this, &SNiagaraOverviewStackNode::OnToggleBoundsButtonClicked) .Visibility(this, &SNiagaraOverviewStackNode::GetToggleBoundsVisibility) .IsFocusable(false) .Content() [ SNew(SImage) .Image(this, &SNiagaraOverviewStackNode::GetToggleBoundsImage) .ColorAndOpacity(this, &SNiagaraOverviewStackNode::GetToggleBoundsImageColor) ]
```

<a id="sym-401521"></a>

## SNiagaraOverviewStackNode::CreateCaptureThumbnailButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1036 · function

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateCaptureThumbnailButton()
```

AST · строки 1036–1050

```
1038 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .ContentPadding(1) .OnClicked(this, &SNiagaraOverviewStackNode::OnCaptureThumbnailButtonClicked) .IsFocusable(false) .ToolTipText(LOCTEXT("CaptureNewEmitterThumbnailButtonTooltip", "Capture a new thumbnail for this emitter based on the Niagara viewport")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("AssetEditor.SaveThumbnail")) ]
```

<a id="sym-401522"></a>

## SNiagaraOverviewStackNode::CreateOpenParentButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1052 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateOpenParentButton()
```

AST · строки 1052–1068

```
1054 Возвращает SNew(SButton) .IsFocusable(false) .ToolTipText(this, &SNiagaraOverviewStackNode::OpenParentEmitterTooltip) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ContentPadding(2) .OnClicked(this, &SNiagaraOverviewStackNode::OpenParentEmitter) .Visibility(this, &SNiagaraOverviewStackNode::GetOpenParentEmitterVisibility) .DesiredSizeScale(FVector2D(14.0f / 30.0f, 14.0f / 30.0f)) // GoToSourceIcon is 30x30, scale down .Content() [ SNew(SImage) .Image(FNiagaraEditorWidgetsStyle::Get().GetBrush("NiagaraEditor.Stack.GoToSourceIcon")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
```

<a id="sym-401523"></a>

## SNiagaraOverviewStackNode::CreateVersionSelectorButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1070 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateVersionSelectorButton()
```

AST · строки 1070–1087

```
1072 Возвращает SNew(SComboButton) .HasDownArrow(false) .ToolTipText(LOCTEXT("ChangeEmitterVersionToolTip", "Change the parent emitter version")) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu) .ContentPadding(FMargin(2)) .Visibility(this, &SNiagaraOverviewStackNode::GetVersionSelectorVisibility) .ButtonContent() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .ColorAndOpacity(this, &SNiagaraOverviewStackNode::GetVersionSelectorColor) .Text(FEditorFontGlyphs::Random) ]
```

<a id="sym-401524"></a>

## SNiagaraOverviewStackNode::CreateScalabilityControls

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1089 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateScalabilityControls()
```

AST · строки 1089–1126

```
1091 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 4.f) [ // Toggle Button to enter & exit scalability mode SNew(SCheckBox) .Style(&FAppStyle::GetWidgetStyle<FCheckBoxStyle>("ToggleButtonCheckbox")) .IsChecked(this, &SNiagaraOverviewStackNode::IsScalabilityModeActive) .Padding(2.f) .OnCheckStateChanged(this, &SNiagaraOverviewStackNode::OnScalabilityModeStateChanged) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Scalability")) .Visibility(this, &SNiagaraOverviewStackNode::GetScalabilityIndicatorVisibility) .ToolTipText(FText::FormatOrdered(LOCTEXT("ScalabilityIndicatorToolTip", "This {0} has scalability set up. Inspecting and editing scalability is accessible by entering Scalability Mode by clicking this or the button in the toolbar.."), EmitterHandleViewModelWeak.IsValid() ? FText::FromString("emitter") : FText::FromString("system"))) ] ] ] // Spawn Count Scale Info + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(this, &SNiagaraOverviewStackNode::GetSpawnCountScaleText) .ToolTipText(this, &SNiagaraOverviewStackNode::GetSpawnCountScaleTooltip) .Visibility(this, &SNiagaraOverviewStackNode::GetSpawnCountScaleTextVisibility) ]
```

<a id="sym-401525"></a>

## SNiagaraOverviewStackNode::CreateSimTargetToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1128 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateSimTargetToggle()
```

AST · строки 1128–1131

```
1130 Возвращает SNew(SNiagaraSimTargetToggle, EmitterHandleViewModelWeak.IsValid() ? EmitterHandleViewModelWeak.Pin() : nullptr)
```

<a id="sym-401526"></a>

## SNiagaraOverviewStackNode::CreateDeterminismToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1133 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateDeterminismToggle()
```

AST · строки 1133–1136

```
1135 Возвращает SNew(SNiagaraDeterminismToggle, EmitterHandleViewModelWeak.IsValid() ? EmitterHandleViewModelWeak.Pin() : nullptr)
```

<a id="sym-401527"></a>

## SNiagaraOverviewStackNode::CreatePropertiesButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1138 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreatePropertiesButton()
```

AST · строки 1138–1152

```
1140 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .ContentPadding(1) .OnClicked(this, &SNiagaraOverviewStackNode::OnPropertiesButtonClicked) .IsFocusable(false) .ToolTipText(LOCTEXT("SelectEmitterPropertiesButtonTooltip", "Select this emitter's properties")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Details")) ]
```

<a id="sym-401528"></a>

## SNiagaraOverviewStackNode::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1154 · function

```
EVisibility SNiagaraOverviewStackNode::GetIssueIconVisibility() const
```

AST · строки 1154–1157

```
1156 Возвращает StackViewModel->HasIssues() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401529"></a>

## SNiagaraOverviewStackNode::GetEnabledCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1159 · function

```
EVisibility SNiagaraOverviewStackNode::GetEnabledCheckBoxVisibility() const
```

AST · строки 1159–1162

```
1161 Возвращает EmitterHandleViewModelWeak.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401530"></a>

## SNiagaraOverviewStackNode::GetEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1164 · function

```
ECheckBoxState SNiagaraOverviewStackNode::GetEnabledCheckState() const
```

AST · строки 1164–1167

```
1166 Возвращает EmitterHandleViewModelWeak.IsValid() && EmitterHandleViewModelWeak.Pin()->GetIsEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401531"></a>

## SNiagaraOverviewStackNode::GetEnabledImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1169 · function

```
const FSlateBrush * SNiagaraOverviewStackNode::GetEnabledImage() const
```

AST · строки 1169–1174

```
1171 Возвращает EmitterHandleViewModelWeak.IsValid() && EmitterHandleViewModelWeak.Pin()->GetIsEnabled() ? FAppStyle::GetBrush("Icons.Success") : FAppStyle::GetBrush("Icons.MinusCircle")
```

<a id="sym-401532"></a>

## SNiagaraOverviewStackNode::OnEnabledCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1176 · function

```
void SNiagaraOverviewStackNode::OnEnabledCheckStateChanged(ECheckBoxState InCheckState)
```

AST · строки 1176–1183

```
1178 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1179 Если (EmitterHandleViewModel.IsValid())
1181   Вызывает EmitterHandleViewModel->SetIsEnabled(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-401533"></a>

## SNiagaraOverviewStackNode::GetShouldShowSummaryControls

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1185 · function

```
EVisibility SNiagaraOverviewStackNode::GetShouldShowSummaryControls() const
```

AST · строки 1185–1193

```
1187 Если (EmitterHandleViewModelWeak.IsValid() && EmitterHandleViewModelWeak.Pin()->GetEmitterViewModel()->GetEditorData().GetSummaryRoot()->GetChildren().Num() > 0)
1189   Возвращает EVisibility::Visible
1192 Возвращает EVisibility::Collapsed
```

<a id="sym-401534"></a>

## SNiagaraOverviewStackNode::OnToggleIsolateButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1195 · function

```
FReply SNiagaraOverviewStackNode::OnToggleIsolateButtonClicked()
```

AST · строки 1195–1212

```
1197 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1198 Если (EmitterHandleViewModel.IsValid())
1200   Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown())
1203     Вызывает EmitterHandleViewModel->ToggleIsIsolated()
1205   Иначе
1207     Вызывает EmitterHandleViewModel->GetOwningSystemViewModel()->ToggleIsolateEmitterAndSelectedEmitters(EmitterHandleViewModel->GetId())
1211 Возвращает FReply::Handled()
```

<a id="sym-401535"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1214 · function

```
FText SNiagaraOverviewStackNode::GetToggleIsolateToolTip() const
```

AST · строки 1214–1220

```
1216 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1217 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetIsIsolated() ? LOCTEXT("TurnOffEmitterIsolation", "Disable emitter isolation.\nShift+click: toggle only this emitter without affecting other emitters' isolation state.") : LOCTEXT("IsolateThisEmitter", "Enable isolation for this emitter.\nShift+click: toggle only this emitter without affecting other emitters' isolation state.")
```

<a id="sym-401536"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1222 · function

```
EVisibility SNiagaraOverviewStackNode::GetToggleIsolateVisibility() const
```

AST · строки 1222–1229

```
1224 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1225 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetOwningSystemEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401537"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1231 · function

```
const FSlateBrush * SNiagaraOverviewStackNode::GetToggleIsolateImage() const
```

AST · строки 1231–1234

```
1233 Возвращает FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Isolate")
```

<a id="sym-401538"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateImageColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1236 · function

```
FSlateColor SNiagaraOverviewStackNode::GetToggleIsolateImageColor() const
```

AST · строки 1236–1243

```
1238 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1239 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetIsIsolated() ? FAppStyle::GetSlateColor("SelectionColor") : FLinearColor::Gray
```

<a id="sym-401539"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1245 · function

```
FText SNiagaraOverviewStackNode::GetToggleBoundsToolTip() const
```

Возвращает результат LOCTEXT с аргументами "ToggleBoundsTooltip", "Toggle debug emitter bounds visibility on / off". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1245–1248

```
1247 Возвращает LOCTEXT("ToggleBoundsTooltip", "Toggle debug emitter bounds visibility on / off")
```

<a id="sym-401540"></a>

## SNiagaraOverviewStackNode::OnToggleBoundsButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1250 · function

```
FReply SNiagaraOverviewStackNode::OnToggleBoundsButtonClicked()
```

AST · строки 1250–1259

```
1252 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1253 Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel.IsValid() ? EmitterHandleViewModel->GetEmitterHandle() : nullptr;
1254 Если (EmitterHandle)
1256   Вызывает EmitterHandle->SetDebugShowBounds(!EmitterHandle->GetDebugShowBounds())
1258 Возвращает FReply::Handled()
```

<a id="sym-401541"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1261 · function

```
EVisibility SNiagaraOverviewStackNode::GetToggleBoundsVisibility() const
```

AST · строки 1261–1268

```
1263 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1264 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetOwningSystemEditMode() == ENiagaraSystemViewModelEditMode::SystemAsset ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401542"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1270 · function

```
const FSlateBrush * SNiagaraOverviewStackNode::GetToggleBoundsImage() const
```

AST · строки 1270–1273

```
1272 Возвращает FAppStyle::Get().GetBrush("AssetEditor.ToggleShowBounds")
```

<a id="sym-401543"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsImageColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1275 · function

```
FSlateColor SNiagaraOverviewStackNode::GetToggleBoundsImageColor() const
```

AST · строки 1275–1280

```
1277 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1278 Объявляет — FNiagaraEmitterHandle* EmitterHandle = EmitterHandleViewModel.IsValid() ? EmitterHandleViewModel->GetEmitterHandle() : nullptr;
1279 Возвращает EmitterHandle && EmitterHandle->GetDebugShowBounds() ? FAppStyle::GetSlateColor("SelectionColor") : FLinearColor::Gray
```

<a id="sym-401544"></a>

## SNiagaraOverviewStackNode::GetScalabilityTintAlpha

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1282 · function

```
FSlateColor SNiagaraOverviewStackNode::GetScalabilityTintAlpha() const
```

AST · строки 1282–1291

```
1284 Если (EmitterHandleViewModelWeak.IsValid())
1286   Объявляет — float ScalabilityBaseAlpha = FNiagaraEditorUtilities::GetScalabilityTintAlpha(EmitterHandleViewModelWeak.Pin()->GetEmitterHandle());
1287   Возвращает FLinearColor(1, 1, 1, ScalabilityBaseAlpha * GetGraphZoomDistanceAlphaMultiplier())
1290 Возвращает FLinearColor(1, 1, 1, 1)
```

<a id="sym-401545"></a>

## SNiagaraOverviewStackNode::OnScalabilityModeChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1293 · function

```
void SNiagaraOverviewStackNode::OnScalabilityModeChanged(bool bActive)
```

Выполняет присваивание bScalabilityModeActive из bActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1293–1296

```
1295 Записывает в bScalabilityModeActive значение bActive
```

<a id="sym-401546"></a>

## SNiagaraOverviewStackNode::ShowExcludedOverlay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1298 · function

```
EVisibility SNiagaraOverviewStackNode::ShowExcludedOverlay() const
```

AST · строки 1298–1322

```
1301 Если (bScalabilityModeActive)
1303   Если (UNiagaraSystemScalabilityViewModel* ScalabilityVM = ScalabilityViewModel.Get())
1305     Объявляет — const TSharedPtr<FNiagaraSystemViewModel> SystemViewModel = ScalabilityVM->GetSystemViewModel().Pin();
1306     Если (SystemViewModel && !SystemViewModel->GetSystem().IsAllowedByScalability())
1308       Возвращает EVisibility::HitTestInvisible
1312   Если (const TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin())
1314     Если (!EmitterHandleViewModel->GetEmitterHandle()->IsAllowedByScalability())
1316       Возвращает EVisibility::HitTestInvisible
1321 Возвращает EVisibility::Hidden
```

<a id="sym-401547"></a>

## SNiagaraOverviewStackNode::GetGraphZoomDistanceAlphaMultiplier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1324 · function

```
float SNiagaraOverviewStackNode::GetGraphZoomDistanceAlphaMultiplier() const
```

AST · строки 1324–1329

```
1327 Объявляет — float ZoomAmount = OwnerGraphPanelPtr.Pin()->GetZoomAmount();
1328 Возвращает FMath::Lerp(0.4f, 1.f, 1 - ZoomAmount)
```

<a id="sym-401548"></a>

## SNiagaraOverviewStackNode::OpenParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1331 · function

```
FReply SNiagaraOverviewStackNode::OpenParentEmitter()
```

AST · строки 1331–1339

```
1333 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1334 Если (EmitterHandleViewModel.IsValid())
1336   Вызывает FNiagaraEditorUtilities::OpenParentEmitterForEdit(EmitterHandleViewModel->GetEmitterViewModel())
1338 Возвращает FReply::Handled()
```

<a id="sym-401549"></a>

## SNiagaraOverviewStackNode::OpenParentEmitterTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1341 · function

```
FText SNiagaraOverviewStackNode::OpenParentEmitterTooltip() const
```

AST · строки 1341–1364

```
1343 Объявляет — FString TooltipText = LOCTEXT("OpenAndFocusParentEmitterToolTip", "Open and Focus Parent Emitter").ToString();
1344 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1346 Если (EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter() && EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter().Emitter->IsVersioningEnabled())
1348   Объявляет — FVersionedNiagaraEmitter ParentEmitter = EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter();
1349   Объявляет — FText ParentName = FText::FromString(ParentEmitter.Emitter->GetUniqueEmitterName());
1350   Если (FVersionedNiagaraEmitterData* EmitterData = ParentEmitter.GetEmitterData())
1352     Вызывает TooltipText.Append(TEXT(":\n{0} - v{1}.{2}"))
1353     Записывает в TooltipText значение FText::Format(FText::FromString(TooltipText), ParentName, EmitterData->Version.MajorVersion, EmitterData->Version.MinorVersion).ToString()
1357 Если (EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter())
1359   Вызывает TooltipText.Append(TEXT("\n{0}"))
1360   Записывает в TooltipText значение FText::Format(FText::FromString(TooltipText), EmitterHandleViewModel->GetEmitterViewModel()->GetParentPathNameText()).ToString()
1363 Возвращает FText::FromString(TooltipText)
```

<a id="sym-401550"></a>

## SNiagaraOverviewStackNode::GetOpenParentEmitterVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1366 · function

```
EVisibility SNiagaraOverviewStackNode::GetOpenParentEmitterVisibility() const
```

AST · строки 1366–1373

```
1368 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1369 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter() ? EVisibility::Visible : DisplayMode == EDisplayMode::Summary ? EVisibility::Hidden : EVisibility::Collapsed
```

<a id="sym-401551"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1375 · function

```
EVisibility SNiagaraOverviewStackNode::GetVersionSelectorVisibility() const
```

AST · строки 1375–1383

```
1377 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
1378 Возвращает EmitterHandleViewModel.IsValid() && EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter() && EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter().Emitter->IsVersioningEnabled() ? EVisibility::Visible : DisplayMode == EDisplayMode::Summary ? EVisibility::Hidden : EVisibility::Collapsed
```

<a id="sym-401552"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1385 · function

```
FSlateColor SNiagaraOverviewStackNode::GetVersionSelectorColor() const
```

AST · строки 1385–1400

```
1387 Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin())
1389   Объявляет — FVersionedNiagaraEmitter ParentEmitter = EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter();
1390   Если (ParentEmitter.Emitter && ParentEmitter.Emitter->IsVersioningEnabled())
1392     Объявляет — FNiagaraAssetVersion ExposedVersion = ParentEmitter.Emitter->GetExposedVersion();
1393     Если (ParentEmitter.GetEmitterData() == nullptr || ParentEmitter.GetEmitterData()->Version < ExposedVersion)
1395       Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.IconColor.VersionUpgrade")
1399 Возвращает FNiagaraEditorWidgetsStyle::Get().GetColor("NiagaraEditor.Stack.FlatButtonColor")
```

<a id="sym-401553"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1402 · function

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu()
```

AST · строки 1402–1436

```
1404 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1405 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1407 Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin())
1409   Объявляет — FVersionedNiagaraEmitter ParentEmitter = EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter();
1410   Объявляет — TArray<FNiagaraAssetVersion> AssetVersions = ParentEmitter.Emitter->GetAllAvailableVersions();
1411   Перебор — for (FNiagaraAssetVersion& Version : AssetVersions)
1413     Если (!Version.bIsVisibleInVersionSelector)
1415       Переходит к следующей итерации — continue;
1417     Объявляет — FVersionedNiagaraEmitterData* EmitterData = ParentEmitter.Emitter->GetEmitterData(Version.VersionGuid);
1418     Объявляет — bool bIsSelected = ParentEmitter.Version == Version.VersionGuid;
1420     Объявляет — FText Tooltip = LOCTEXT("NiagaraSelectVersion_Tooltip", "Select this version to use for the emitter");
1421     Если (EmitterData && !EmitterData->VersionChangeDescription.IsEmpty())
1423       Записывает в Tooltip значение FText::Format(LOCTEXT("NiagaraSelectVersionChangelist_Tooltip", "Select this version to use for the emitter. Change description for this version:\n{0}"), EmitterData->VersionChangeDescription)
1426     Объявляет — FUIAction UIAction(FExecuteAction::CreateSP(this, &SNiagaraOverviewStackNode::SwitchToVersion, Version), FCanExecuteAction(), FIsActionChecked::CreateLambda([bIsSelected]() { return bIsSelected; }));
1429     Объявляет — FText Format = (Version == ParentEmitter.Emitter->GetExposedVersion()) ? FText::FromString("{0}.{1}*") : FText::FromString("{0}.{1}");
1430     Объявляет — FText Label = FText::Format(Format, Version.MajorVersion, Version.MinorVersion);
1431     Вызывает MenuBuilder.AddMenuEntry(Label, Tooltip, FSlateIcon(), UIAction, NAME_None, EUserInterfaceActionType::RadioButton)
1435 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-401554"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu::__anon1a4127d90102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1428 · function

```
SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu::__anon1a4127d90102()
```

Лямбда AST · строки 1428–1428

```
1428 Захват лямбды — [bIsSelected]
1428 Возвращает bIsSelected
```

<a id="sym-401555"></a>

## SNiagaraOverviewStackNode::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.cpp, строка 1439 · function

```
void SNiagaraOverviewStackNode::SwitchToVersion(FNiagaraAssetVersion Version)
```

AST · строки 1439–1445

```
1441 Если (TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin())
1443   Вызывает FNiagaraEditorUtilities::SwitchParentEmitterVersion(EmitterHandleViewModel->GetEmitterViewModel(), EmitterHandleViewModel->GetOwningSystemViewModel(), Version.VersionGuid)
```

<a id="sym-401556"></a>

## SNiagaraOverviewStackNode::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 27 · function

```
SNiagaraOverviewStackNode::SLATE_BEGIN_ARGS(SNiagaraOverviewStackNode)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-401557"></a>

## SNiagaraOverviewStackNode::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 28 · prototype

```
SNiagaraOverviewStackNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401558"></a>

## SNiagaraOverviewStackNode::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 32 · prototype

```
void SNiagaraOverviewStackNode::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0402.md#sym-401495)

<a id="sym-401559"></a>

## SNiagaraOverviewStackNode::ShouldAllowCulling

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 33 · function

```
bool SNiagaraOverviewStackNode::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-401560"></a>

## SNiagaraOverviewStackNode::BindEditorDataDelegates

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 37 · prototype

```
void SNiagaraOverviewStackNode::BindEditorDataDelegates()
```

[Разбор связанной реализации](symbols-0402.md#sym-401479)

<a id="sym-401561"></a>

## SNiagaraOverviewStackNode::UnbindEditorDataDelegates

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 38 · prototype

```
void SNiagaraOverviewStackNode::UnbindEditorDataDelegates() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401480)

<a id="sym-401562"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 40 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0402.md#sym-401481)

<a id="sym-401563"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 41 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget()
```

[Разбор связанной реализации](symbols-0402.md#sym-401482)

<a id="sym-401564"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 42 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0402.md#sym-401483)

<a id="sym-401565"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 43 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar()
```

[Разбор связанной реализации](symbols-0402.md#sym-401484)

<a id="sym-401566"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 45 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget_Default(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0402.md#sym-401496)

<a id="sym-401567"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 46 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget_Default()
```

[Разбор связанной реализации](symbols-0402.md#sym-401497)

<a id="sym-401568"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 47 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea_Default()
```

[Разбор связанной реализации](symbols-0402.md#sym-401498)

<a id="sym-401569"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar_Default

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 48 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar_Default()
```

[Разбор связанной реализации](symbols-0402.md#sym-401499)

<a id="sym-401570"></a>

## SNiagaraOverviewStackNode::CreateTitleWidget_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 50 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleWidget_Summary(TSharedPtr<SNodeTitle> NodeTitle)
```

[Разбор связанной реализации](symbols-0402.md#sym-401500)

<a id="sym-401571"></a>

## SNiagaraOverviewStackNode::CreateTitleRightWidget_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 51 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTitleRightWidget_Summary()
```

[Разбор связанной реализации](symbols-0402.md#sym-401501)

<a id="sym-401572"></a>

## SNiagaraOverviewStackNode::CreateNodeContentArea_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 52 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateNodeContentArea_Summary()
```

[Разбор связанной реализации](symbols-0402.md#sym-401502)

<a id="sym-401573"></a>

## SNiagaraOverviewStackNode::CreateTopContentBar_Summary

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 53 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateTopContentBar_Summary()
```

[Разбор связанной реализации](symbols-0402.md#sym-401503)

<a id="sym-401574"></a>

## SNiagaraOverviewStackNode::IsHidingPinWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 55 · function

```
bool SNiagaraOverviewStackNode::IsHidingPinWidgets() const
```

Возвращает результат UseLowDetailNodeContent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает UseLowDetailNodeContent()
```

<a id="sym-401575"></a>

## SNiagaraOverviewStackNode::UseLowDetailNodeContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 57 · prototype

```
bool SNiagaraOverviewStackNode::UseLowDetailNodeContent() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401507)

<a id="sym-401576"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredSize

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 58 · prototype

```
FVector2D SNiagaraOverviewStackNode::GetLowDetailDesiredSize() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401508)

<a id="sym-401577"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 59 · prototype

```
FOptionalSize SNiagaraOverviewStackNode::GetLowDetailDesiredWidth() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401509)

<a id="sym-401578"></a>

## SNiagaraOverviewStackNode::GetLowDetailDesiredHeight

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 60 · prototype

```
FOptionalSize SNiagaraOverviewStackNode::GetLowDetailDesiredHeight() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401510)

<a id="sym-401579"></a>

## SNiagaraOverviewStackNode::GetLowDetailNodeTitle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 61 · prototype

```
FText SNiagaraOverviewStackNode::GetLowDetailNodeTitle() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401513)

<a id="sym-401580"></a>

## SNiagaraOverviewStackNode::CreateEnabledCheckbox

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 63 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEnabledCheckbox()
```

[Разбор связанной реализации](symbols-0402.md#sym-401518)

<a id="sym-401581"></a>

## SNiagaraOverviewStackNode::CreateIsolateButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 64 · prototype

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateIsolateButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401519)

<a id="sym-401582"></a>

## SNiagaraOverviewStackNode::CreateBoundsButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 65 · prototype

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateBoundsButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401520)

<a id="sym-401583"></a>

## SNiagaraOverviewStackNode::CreateEmitterThumbnail

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 66 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEmitterThumbnail()
```

[Разбор связанной реализации](symbols-0402.md#sym-401516)

<a id="sym-401584"></a>

## SNiagaraOverviewStackNode::CreateEmitterRendererThumbnails

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 67 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateEmitterRendererThumbnails()
```

[Разбор связанной реализации](symbols-0402.md#sym-401517)

<a id="sym-401585"></a>

## SNiagaraOverviewStackNode::CreateSummaryViewToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 68 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateSummaryViewToggle()
```

[Разбор связанной реализации](symbols-0402.md#sym-401514)

<a id="sym-401586"></a>

## SNiagaraOverviewStackNode::CreateLocalSpaceToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 69 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateLocalSpaceToggle()
```

[Разбор связанной реализации](symbols-0402.md#sym-401515)

<a id="sym-401587"></a>

## SNiagaraOverviewStackNode::CreateCaptureThumbnailButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 70 · prototype

```
TSharedRef<SButton> SNiagaraOverviewStackNode::CreateCaptureThumbnailButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401521)

<a id="sym-401588"></a>

## SNiagaraOverviewStackNode::CreateOpenParentButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 71 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateOpenParentButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401522)

<a id="sym-401589"></a>

## SNiagaraOverviewStackNode::CreateVersionSelectorButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 72 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateVersionSelectorButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401523)

<a id="sym-401590"></a>

## SNiagaraOverviewStackNode::CreateScalabilityControls

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 73 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateScalabilityControls()
```

[Разбор связанной реализации](symbols-0402.md#sym-401524)

<a id="sym-401591"></a>

## SNiagaraOverviewStackNode::CreateSimTargetToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 74 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateSimTargetToggle()
```

[Разбор связанной реализации](symbols-0402.md#sym-401525)

<a id="sym-401592"></a>

## SNiagaraOverviewStackNode::CreateDeterminismToggle

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 75 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreateDeterminismToggle()
```

[Разбор связанной реализации](symbols-0402.md#sym-401526)

<a id="sym-401593"></a>

## SNiagaraOverviewStackNode::CreatePropertiesButton

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 76 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::CreatePropertiesButton()
```

[Разбор связанной реализации](symbols-0402.md#sym-401527)

<a id="sym-401594"></a>

## SNiagaraOverviewStackNode::UpdateGraphNode

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 78 · prototype

```
void SNiagaraOverviewStackNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0402.md#sym-401504)

<a id="sym-401595"></a>

## SNiagaraOverviewStackNode::RefreshEmitterThumbnailPreview

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 80 · prototype

```
void SNiagaraOverviewStackNode::RefreshEmitterThumbnailPreview()
```

[Разбор связанной реализации](symbols-0402.md#sym-401494)

<a id="sym-401596"></a>

## SNiagaraOverviewStackNode::GetNameOverflowPolicy

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 82 · prototype

```
TOptional<ETextOverflowPolicy> SNiagaraOverviewStackNode::GetNameOverflowPolicy() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401505)

<a id="sym-401597"></a>

## SNiagaraOverviewStackNode::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 83 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetIssueIconVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401528)

<a id="sym-401598"></a>

## SNiagaraOverviewStackNode::GetEnabledCheckBoxVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 85 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetEnabledCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401529)

<a id="sym-401599"></a>

## SNiagaraOverviewStackNode::GetEnabledCheckState

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 86 · prototype

```
ECheckBoxState SNiagaraOverviewStackNode::GetEnabledCheckState() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401530)

<a id="sym-401600"></a>

## SNiagaraOverviewStackNode::GetEnabledImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 87 · prototype

```
const FSlateBrush * SNiagaraOverviewStackNode::GetEnabledImage() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401531)

<a id="sym-401601"></a>

## SNiagaraOverviewStackNode::OnEnabledCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 88 · prototype

```
void SNiagaraOverviewStackNode::OnEnabledCheckStateChanged(ECheckBoxState InCheckState)
```

[Разбор связанной реализации](symbols-0402.md#sym-401532)

<a id="sym-401602"></a>

## SNiagaraOverviewStackNode::GetShouldShowSummaryControls

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 89 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetShouldShowSummaryControls() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401533)

<a id="sym-401603"></a>

## SNiagaraOverviewStackNode::OnCaptureThumbnailButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 90 · prototype

```
FReply SNiagaraOverviewStackNode::OnCaptureThumbnailButtonClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401491)

<a id="sym-401604"></a>

## SNiagaraOverviewStackNode::OnRendererThumbnailClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 91 · prototype

```
FReply SNiagaraOverviewStackNode::OnRendererThumbnailClicked(class UNiagaraStackRendererItem * StackRendererItem)
```

[Разбор связанной реализации](symbols-0402.md#sym-401492)

<a id="sym-401605"></a>

## SNiagaraOverviewStackNode::OnPropertiesButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 92 · prototype

```
FReply SNiagaraOverviewStackNode::OnPropertiesButtonClicked() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401493)

<a id="sym-401606"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 94 · prototype

```
FText SNiagaraOverviewStackNode::GetToggleIsolateToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401535)

<a id="sym-401607"></a>

## SNiagaraOverviewStackNode::OnToggleIsolateButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 95 · prototype

```
FReply SNiagaraOverviewStackNode::OnToggleIsolateButtonClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401534)

<a id="sym-401608"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 96 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetToggleIsolateVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401536)

<a id="sym-401609"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 97 · prototype

```
const FSlateBrush * SNiagaraOverviewStackNode::GetToggleIsolateImage() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401537)

<a id="sym-401610"></a>

## SNiagaraOverviewStackNode::GetToggleIsolateImageColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 98 · prototype

```
FSlateColor SNiagaraOverviewStackNode::GetToggleIsolateImageColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401538)

<a id="sym-401611"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 100 · prototype

```
FText SNiagaraOverviewStackNode::GetToggleBoundsToolTip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401539)

<a id="sym-401612"></a>

## SNiagaraOverviewStackNode::OnToggleBoundsButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 101 · prototype

```
FReply SNiagaraOverviewStackNode::OnToggleBoundsButtonClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401540)

<a id="sym-401613"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 102 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetToggleBoundsVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401541)

<a id="sym-401614"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 103 · prototype

```
const FSlateBrush * SNiagaraOverviewStackNode::GetToggleBoundsImage() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401542)

<a id="sym-401615"></a>

## SNiagaraOverviewStackNode::GetToggleBoundsImageColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 104 · prototype

```
FSlateColor SNiagaraOverviewStackNode::GetToggleBoundsImageColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401543)

<a id="sym-401616"></a>

## SNiagaraOverviewStackNode::GetScalabilityIndicatorVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 106 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetScalabilityIndicatorVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401506)

<a id="sym-401617"></a>

## SNiagaraOverviewStackNode::GetScalabilityTintAlpha

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 107 · prototype

```
FSlateColor SNiagaraOverviewStackNode::GetScalabilityTintAlpha() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401544)

<a id="sym-401618"></a>

## SNiagaraOverviewStackNode::OnScalabilityModeChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 108 · prototype

```
void SNiagaraOverviewStackNode::OnScalabilityModeChanged(bool bActive)
```

[Разбор связанной реализации](symbols-0402.md#sym-401545)

<a id="sym-401619"></a>

## SNiagaraOverviewStackNode::ShowExcludedOverlay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 109 · prototype

```
EVisibility SNiagaraOverviewStackNode::ShowExcludedOverlay() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401546)

<a id="sym-401620"></a>

## SNiagaraOverviewStackNode::GetGraphZoomDistanceAlphaMultiplier

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 110 · prototype

```
float SNiagaraOverviewStackNode::GetGraphZoomDistanceAlphaMultiplier() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401547)

<a id="sym-401621"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 112 · prototype

```
FText SNiagaraOverviewStackNode::GetSpawnCountScaleText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401485)

<a id="sym-401622"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 113 · prototype

```
FText SNiagaraOverviewStackNode::GetSpawnCountScaleTooltip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401486)

<a id="sym-401623"></a>

## SNiagaraOverviewStackNode::GetSpawnCountScaleTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 114 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetSpawnCountScaleTextVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401487)

<a id="sym-401624"></a>

## SNiagaraOverviewStackNode::IsScalabilityModeActive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 115 · prototype

```
ECheckBoxState SNiagaraOverviewStackNode::IsScalabilityModeActive() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401488)

<a id="sym-401625"></a>

## SNiagaraOverviewStackNode::OnScalabilityModeStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 116 · prototype

```
void SNiagaraOverviewStackNode::OnScalabilityModeStateChanged(ECheckBoxState CheckBoxState)
```

[Разбор связанной реализации](symbols-0402.md#sym-401489)

<a id="sym-401626"></a>

## SNiagaraOverviewStackNode::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 118 · prototype

```
FReply SNiagaraOverviewStackNode::OnCycleThroughIssues()
```

[Разбор связанной реализации](symbols-0402.md#sym-401490)

<a id="sym-401627"></a>

## SNiagaraOverviewStackNode::OpenParentEmitter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 119 · prototype

```
FReply SNiagaraOverviewStackNode::OpenParentEmitter()
```

[Разбор связанной реализации](symbols-0402.md#sym-401548)

<a id="sym-401628"></a>

## SNiagaraOverviewStackNode::OpenParentEmitterTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 120 · prototype

```
FText SNiagaraOverviewStackNode::OpenParentEmitterTooltip() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401549)

<a id="sym-401629"></a>

## SNiagaraOverviewStackNode::GetOpenParentEmitterVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 121 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetOpenParentEmitterVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401550)

<a id="sym-401630"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 122 · prototype

```
EVisibility SNiagaraOverviewStackNode::GetVersionSelectorVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401551)

<a id="sym-401631"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 123 · prototype

```
FSlateColor SNiagaraOverviewStackNode::GetVersionSelectorColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401552)

<a id="sym-401632"></a>

## SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 124 · prototype

```
TSharedRef<SWidget> SNiagaraOverviewStackNode::GetVersionSelectorDropdownMenu()
```

[Разбор связанной реализации](symbols-0402.md#sym-401553)

<a id="sym-401633"></a>

## SNiagaraOverviewStackNode::SwitchToVersion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraOverviewStackNode.h, строка 125 · prototype

```
void SNiagaraOverviewStackNode::SwitchToVersion(FNiagaraAssetVersion Version)
```

[Разбор связанной реализации](symbols-0402.md#sym-401555)

<a id="sym-401634"></a>

## SNiagaraParameterDropTarget::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.cpp, строка 11 · function

```
void SNiagaraParameterDropTarget::Construct(const FArguments & InArgs)
```

AST · строки 11–18

```
13 Вызывает SDropTarget::Construct(InArgs._DropTargetArgs)
15 Записывает в TargetParameter значение InArgs._TargetParameter
16 Записывает в TypeToTestAgainst значение InArgs._TypeToTestAgainst
17 Записывает в ExecutionCategory значение InArgs._ExecutionCategory
```

<a id="sym-401635"></a>

## SNiagaraParameterDropTarget::OnDragOver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.cpp, строка 20 · function

```
FReply SNiagaraParameterDropTarget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 20–81

```
22 Объявляет — TSharedPtr<FNiagaraParameterDragOperation> ParameterDragOperation = DragDropEvent.GetOperationAs<FNiagaraParameterDragOperation>();
24 Если (ParameterDragOperation.IsValid())
26   Вызывает ensure(TargetParameter.IsSet() || TypeToTestAgainst.IsSet())
28   Объявляет — FText TargetText = TargetParameter.IsSet() ? FText::FromName(TargetParameter->GetName()) : TypeToTestAgainst.IsSet() ? TypeToTestAgainst->GetNameText() : FText::GetEmpty();
30   Если (TargetParameter.IsSet())
32     Записывает в TypeToTestAgainst значение TargetParameter->GetType()
35   Если (!TargetText.IsEmpty() && ExecutionCategory->IsValid())
37     Объявляет — TSharedPtr<FNiagaraParameterAction> Action = StaticCastSharedPtr<FNiagaraParameterAction>(ParameterDragOperation->GetSourceAction());
38     Объявляет — bool bAllowedInExecutionCategory = FNiagaraStackGraphUtilities::ParameterAllowedInExecutionCategory(Action->GetParameter().GetName(), ExecutionCategory.GetValue());
39     Объявляет — FNiagaraTypeDefinition DropType = Action->GetParameter().GetType();
41     Если (bAllowedInExecutionCategory)
44       Если (FNiagaraEditorUtilities::AreTypesAssignable(DropType, TypeToTestAgainst.GetValue()))
47         Вызывает ParameterDragOperation->SetAdditionalText(FText::GetEmpty())
50       Иначе
50         Если (UNiagaraStackFunctionInput::GetPossibleConversionScripts(DropType, TypeToTestAgainst.GetValue()).Num() > 0)
52           Объявляет — UNiagaraScript* ConversionScriptToUse = UNiagaraStackFunctionInput::GetPossibleConversionScripts(DropType, TypeToTestAgainst.GetValue())[0];
53           Объявляет — FText ConversionScriptDescription = ConversionScriptToUse->GetLatestScriptData()->Description;
54           Объявляет — FText ModifiedConversionScriptDescription = ConversionScriptDescription.IsEmpty() ? FText::GetEmpty() : FText::FromString("\n" + ConversionScriptDescription.ToString());
55           Если (FNiagaraTypeDefinition::IsLossyConversion(Action->GetParameter().GetType(), TypeToTestAgainst.GetValue()))
57             Объявляет — FText Format = LOCTEXT("RequiresLossyAdapterDragDropInfo", "A conversion script will be inserted to adapt {0} to {1}.\nThis is a potentially lossy conversion.{2}");
58             Объявляет — FText HoverTooltipText = FText::FormatOrdered(Format, Action->GetParameter().GetType().GetNameText(), TypeToTestAgainst.GetValue().GetNameText(), ModifiedConversionScriptDescription);
59             Вызывает ParameterDragOperation->SetAdditionalText(HoverTooltipText)
61           Иначе
63             Объявляет — FText Format = LOCTEXT("RequiresAdapterDragDropInfo", "A conversion script will be inserted to adapt {0} to {1}.{2}");
64             Объявляет — FText HoverTooltipText = FText::FormatOrdered(Format, Action->GetParameter().GetType().GetNameText(), TypeToTestAgainst.GetValue().GetNameText(), ModifiedConversionScriptDescription);
65             Вызывает ParameterDragOperation->SetAdditionalText(HoverTooltipText)
69     Иначе
71       Объявляет — FText Format = LOCTEXT("ExecutionCategoryNotAllowed", "This parameter is not allowed in execution category {0}.");
72       Объявляет — FText HoverTooltipText = FText::FormatOrdered(Format, FText::FromName(ExecutionCategory.GetValue()));
73       Вызывает ParameterDragOperation->SetAdditionalText(HoverTooltipText)
78 Вызывает AllowDrop(DragDropEvent.GetOperation())
80 Возвращает FReply::Handled()
```

<a id="sym-401636"></a>

## SNiagaraParameterDropTarget::OnDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.cpp, строка 83 · function

```
void SNiagaraParameterDropTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 83–93

```
85 Вызывает SDropTarget::OnDragLeave(DragDropEvent)
87 Объявляет — TSharedPtr<FNiagaraParameterDragOperation> ParameterDragOperation = DragDropEvent.GetOperationAs<FNiagaraParameterDragOperation>();
89 Если (ParameterDragOperation.IsValid())
91   Вызывает ParameterDragOperation->ResetToDefaultToolTip()
```

<a id="sym-401637"></a>

## SNiagaraParameterDropTarget::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.h, строка 21 · function

```
SNiagaraParameterDropTarget::SLATE_BEGIN_ARGS(SNiagaraParameterDropTarget)
```

AST · строки 21–26

```
22 Инициализирует — : _DropTargetArgs(SDropTarget::FArguments()) , _TargetParameter(TOptional<FNiagaraVariable>()) , _TypeToTestAgainst(TOptional<FNiagaraTypeDefinition>()) , _ExecutionCategory(TOptional<FName>())
26 Пустое тело функции.
```

<a id="sym-401638"></a>

## SNiagaraParameterDropTarget::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.h, строка 27 · prototype

```
SNiagaraParameterDropTarget::SLATE_ARGUMENT(SDropTarget::FArguments,DropTargetArgs)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-401639"></a>

## SNiagaraParameterDropTarget::OnDragOver

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.h, строка 35 · prototype

```
UE_API FReply SNiagaraParameterDropTarget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401635)

<a id="sym-401640"></a>

## SNiagaraParameterDropTarget::OnDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraParameterDropTarget.h, строка 36 · prototype

```
UE_API void SNiagaraParameterDropTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401636)

<a id="sym-401641"></a>

## SNiagaraScalabilityPreviewSettings::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 22 · function

```
void SNiagaraScalabilityPreviewSettings::Construct(const FArguments & InArgs,UNiagaraSystemScalabilityViewModel & InScalabilityViewModel)
```

AST · строки 22–61

```
24 Записывает в ScalabilityViewModel значение &InScalabilityViewModel
26 Операция — ChildSlot .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ScalabilityPreviewSettingsLabel", "Preview")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .Padding(2.f) .AutoWidth() [ CreatePreviewQualityLevelWidgets() ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) .Size(FVector2D(1, 1)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SAssignNew(PlatformMenuAnchor, SMenuAnchor) .OnGetMenuContent(this, &SNiagaraScalabilityPreviewSettings::GenerateDeviceProfileTreeWidget) [ CreatePreviewPlatformWidgets() ] ] ]
```

<a id="sym-401642"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewQualityLevelWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 63 · function

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::CreatePreviewQualityLevelWidgets()
```

AST · строки 63–115

```
65 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
66 Вызывает check(Settings)
68 Объявляет — TSharedRef<SWrapBox> QualityLevelWidgetsBox = SNew(SWrapBox) .PreferredSize(600.f) .UseAllottedSize(true);
72 Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
74 Цикл — for (int32 QualityLevel = 0; QualityLevel < NumQualityLevels; ++QualityLevel)
76   Объявляет — bool First = QualityLevel == 0;
77   Объявляет — bool Last = QualityLevel == (NumQualityLevels - 1);
79   Операция — QualityLevelWidgetsBox->AddSlot() .Padding(0, 0, 1, 0) [ SNew(SBox) //.WidthOverride(80.f) .VAlign(VAlign_Top) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SCheckBox) .ToolTipText(GetQualityButtonTooltip(QualityLevel)) .Style(FNiagaraEditorStyle::Get(), First ? "NiagaraEditor.PlatformSet.StartButton" : (Last ? "NiagaraEditor.PlatformSet.EndButton" : "NiagaraEditor.PlatformSet.MiddleButton")) .IsChecked(this, &SNiagaraScalabilityPreviewSettings::IsQLChecked, QualityLevel) .OnCheckStateChanged(this, &SNiagaraScalabilityPreviewSettings::QLCheckStateChanged, QualityLevel) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(6,2,6,4) [ SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.PlatformSet.ButtonText") .Text(FNiagaraPlatformSet::GetQualityLevelText(QualityLevel)) .ColorAndOpacity(this, &SNiagaraScalabilityPreviewSettings::GetQualityLevelButtonTextColor, QualityLevel) .ShadowOffset(FVector2D(1, 1)) ] ] ] ] ]
114 Возвращает QualityLevelWidgetsBox
```

<a id="sym-401643"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 117 · function

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets()
```

AST · строки 117–187

```
119 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SNiagaraScalabilityPreviewSettings::OnResetPreviewPlatformClicked) .ToolTipText(LOCTEXT("ResetPreviewPlatformToolTip", "Reset the platform to preview.")) .Visibility_Lambda([this]() { return ScalabilityViewModel->GetPreviewDeviceProfile().IsSet() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.Scalability.Preview.ResetPlatform")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(LOCTEXT("ChoosePreviewPlatform", "Choose a platform to preview. This is cosmetic only.")) .OnClicked(this, &SNiagaraScalabilityPreviewSettings::TogglePlatformMenuOpen) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) .Visibility_Lambda([this]() { return GetActivePreviewPlatformImage() != nullptr ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .Image(this, &SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformImage) ] ] + SHorizontalBox::Slot() .Padding(2.f) .AutoWidth() [ SNew(STextBlock) .Text(this, &SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformName) ] + SHorizontalBox::Slot() .Padding(2.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .WidthOverride(8.f) .HeightOverride(8.f) [ SNew(SImage) .Image(FNiagaraEditorStyle::Get().GetBrush("NiagaraEditor.PlatformSet.DropdownButton")) ] ] ] ]
```

<a id="sym-401644"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets::__anon0a1b62aa0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 128 · function

```
SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets::__anon0a1b62aa0102()
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [this]
129 Возвращает ScalabilityViewModel->GetPreviewDeviceProfile().IsSet() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401645"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets::__anon0a1b62aa0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 154 · function

```
SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets::__anon0a1b62aa0202()
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [this]
155 Возвращает GetActivePreviewPlatformImage() != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401646"></a>

## SNiagaraScalabilityPreviewSettings::IsQLChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 189 · function

```
ECheckBoxState SNiagaraScalabilityPreviewSettings::IsQLChecked(int32 QualityLevel) const
```

AST · строки 189–192

```
191 Возвращает ScalabilityViewModel->IsViewModeQualityEnabled(QualityLevel) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401647"></a>

## SNiagaraScalabilityPreviewSettings::QLCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 194 · function

```
void SNiagaraScalabilityPreviewSettings::QLCheckStateChanged(ECheckBoxState CheckState,int32 QualityLevel)
```

Передаёт управление ScalabilityViewModel->UpdatePreviewQualityLevel с аргументами QualityLevel. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает ScalabilityViewModel->UpdatePreviewQualityLevel(QualityLevel)
```

<a id="sym-401648"></a>

## SNiagaraScalabilityPreviewSettings::GetQualityLevelButtonTextColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 199 · function

```
FSlateColor SNiagaraScalabilityPreviewSettings::GetQualityLevelButtonTextColor(int32 QualityLevel) const
```

AST · строки 199–204

```
201 Возвращает ScalabilityViewModel->IsViewModeQualityEnabled(QualityLevel) ? FSlateColor(FLinearColor(0.95f, 0.95f, 0.95f)) : FSlateColor::UseForeground()
```

<a id="sym-401649"></a>

## SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 206 · function

```
const FSlateBrush * SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformImage() const
```

AST · строки 206–222

```
208 Если (UDeviceProfile* DeviceProfile = ScalabilityViewModel->GetPreviewDeviceProfile().Get(nullptr))
210   Объявляет — FName PlatformName = *DeviceProfile->DeviceType;
211   Если (const PlatformInfo::FTargetPlatformInfo* Info = PlatformInfo::FindPlatformInfo(PlatformName))
213     Объявляет — const FSlateBrush* DeviceProfileTypeIcon = FAppStyle::GetBrush(Info->GetIconStyleName(EPlatformIconSize::Normal));
214     Если (DeviceProfileTypeIcon != FAppStyle::Get().GetDefaultBrush())
216       Возвращает DeviceProfileTypeIcon
221 Возвращает nullptr
```

<a id="sym-401650"></a>

## SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 224 · function

```
FText SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformName() const
```

AST · строки 224–234

```
226 Если (ScalabilityViewModel->GetPreviewDeviceProfile().IsSet())
228   Возвращает FText::FromString(ScalabilityViewModel->GetPreviewDeviceProfile().GetValue()->GetName())
230 Иначе
232   Возвращает LOCTEXT("Scalability_NoDeviceProfileSet", "No Preview Device Set")
```

<a id="sym-401651"></a>

## SNiagaraScalabilityPreviewSettings::GetQualityButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 236 · function

```
FText SNiagaraScalabilityPreviewSettings::GetQualityButtonTooltip(int32 QualityLevel) const
```

AST · строки 236–240

```
238 Объявляет — FText QualityLevelText = FNiagaraPlatformSet::GetQualityLevelText(QualityLevel);
239 Возвращает FText::FormatOrdered(LOCTEXT("QualityButtonTooltip", "Activates {0} preview. This is cosmetic only.\nEmitters and renderers excluded from preview will show a red overlay and will not be active in the viewport and PIE."), QualityLevelText)
```

<a id="sym-401652"></a>

## SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 242 · function

```
void SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree()
```

AST · строки 242–312

```
245 Объявляет — TArray<TArray<UDeviceProfile*>> DeviceProfilesByHierarchyLevel;
246 Перебор — for (UObject* Profile : UDeviceProfileManager::Get().Profiles)
248   Объявляет — UDeviceProfile* DeviceProfile = CastChecked<UDeviceProfile>(Profile);
250   Если (DeviceProfile && DeviceProfile->IsVisibleForAssets())
252     Объявляет — TFunction<void(int32&, UDeviceProfile*)> FindDepth;
253     Записывает в FindDepth значение [&](int32& Depth, UDeviceProfile* CurrProfile) { if (CurrProfile->Parent) { FindDepth(++Depth, Cast<UDeviceProfile>(CurrProfile->Parent)); } }
261     Объявляет — int32 ProfileDepth = 0;
262     Вызывает FindDepth(ProfileDepth, DeviceProfile)
263     Вызывает DeviceProfilesByHierarchyLevel.SetNum(FMath::Max(ProfileDepth + 1, DeviceProfilesByHierarchyLevel.Num()))
264     Вызывает DeviceProfilesByHierarchyLevel[ProfileDepth].Add(DeviceProfile)
268 Вызывает FullDeviceProfileTree.Reset(DeviceProfilesByHierarchyLevel[0].Num())
269 Цикл — for (int32 RootProfileIdx = 0; RootProfileIdx < DeviceProfilesByHierarchyLevel[0].Num(); ++RootProfileIdx)
271   Объявляет — TFunction<void(FNiagaraDeviceProfileViewModel*, int32)> BuildProfileTree;
272   Записывает в BuildProfileTree значение [&](FNiagaraDeviceProfileViewModel* CurrRoot, int32 CurrLevel) { int32 NextLevel = CurrLevel + 1; if (NextLevel < DeviceProfilesByHierarchyLevel.Num()) { for (UDeviceProfile* PossibleChild : DeviceProfilesByHierarchyLevel[NextLevel]) { if (PossibleChild->Parent == CurrRoot->Profile) { TSharedPtr<FNiagaraDeviceProfileViewModel>& NewChild = CurrRoot->Children.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>()); NewChild->Profile = PossibleChild; BuildProfileTree(NewChild.Get(), NextLevel); } } } }
290   Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel> CurrRoot = MakeShared<FNiagaraDeviceProfileViewModel>();
291   Записывает в CurrRoot->Profile значение DeviceProfilesByHierarchyLevel[0][RootProfileIdx]
292   Вызывает BuildProfileTree(CurrRoot.Get(), 0)
293   Вызывает FullDeviceProfileTree.Add(CurrRoot)
296 Объявляет — const UNiagaraSettings* Settings = GetDefault<UNiagaraSettings>();
297 Вызывает check(Settings)
299 Объявляет — int32 NumQualityLevels = Settings->QualityLevels.Num();
300 Вызывает FilteredDeviceProfileTrees.SetNum(NumQualityLevels)
302 Перебор — for (TSharedPtr<FNiagaraDeviceProfileViewModel>& FullDeviceRoot : FullDeviceProfileTree)
304   Цикл — for (int32 QualityLevel = 0; QualityLevel < NumQualityLevels; ++QualityLevel)
306     Объявляет — TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>>& FilteredRoots = FilteredDeviceProfileTrees[QualityLevel];
308     Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel>& FilteredRoot = FilteredRoots.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>());
309     Записывает в FilteredRoot->Profile значение FullDeviceRoot->Profile
```

<a id="sym-401653"></a>

## SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree::__anon0a1b62aa0302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 254 · function

```
SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree::__anon0a1b62aa0302(int32& Depth, UDeviceProfile* CurrProfile)
```

Лямбда AST · строки 254–259

```
253 Захват лямбды — [&]
255 Если (CurrProfile->Parent)
257   Вызывает FindDepth(++Depth, Cast<UDeviceProfile>(CurrProfile->Parent))
```

<a id="sym-401654"></a>

## SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree::__anon0a1b62aa0402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 273 · function

```
SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree::__anon0a1b62aa0402(FNiagaraDeviceProfileViewModel* CurrRoot, int32 CurrLevel)
```

Лямбда AST · строки 273–287

```
272 Захват лямбды — [&]
274 Объявляет — int32 NextLevel = CurrLevel + 1;
275 Если (NextLevel < DeviceProfilesByHierarchyLevel.Num())
277   Перебор — for (UDeviceProfile* PossibleChild : DeviceProfilesByHierarchyLevel[NextLevel])
279     Если (PossibleChild->Parent == CurrRoot->Profile)
281       Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel>& NewChild = CurrRoot->Children.Add_GetRef(MakeShared<FNiagaraDeviceProfileViewModel>());
282       Записывает в NewChild->Profile значение PossibleChild
283       Вызывает BuildProfileTree(NewChild.Get(), NextLevel)
```

<a id="sym-401655"></a>

## SNiagaraScalabilityPreviewSettings::GenerateDeviceProfileTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 314 · function

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::GenerateDeviceProfileTreeWidget()
```

AST · строки 314–333

```
316 Если (FullDeviceProfileTree.Num() == 0)
318   Вызывает CreateDeviceProfileTree()
321 Объявляет — TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>>* TreeToUse = &FullDeviceProfileTree;
323 Объявляет — TSharedPtr<FNiagaraDeviceProfileViewModel> ClearViewModel = nullptr;
324 Возвращает SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) [ SAssignNew(DeviceProfileTreeWidget, STreeView<TSharedPtr<FNiagaraDeviceProfileViewModel>>) .TreeItemsSource(TreeToUse) .OnGenerateRow(this, &SNiagaraScalabilityPreviewSettings::OnGenerateDeviceProfileTreeRow) .OnGetChildren(this, &SNiagaraScalabilityPreviewSettings::OnGetDeviceProfileTreeChildren) .SelectionMode(ESelectionMode::None) ]
```

<a id="sym-401656"></a>

## SNiagaraScalabilityPreviewSettings::OnGenerateDeviceProfileTreeRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 335 · function

```
TSharedRef<ITableRow> SNiagaraScalabilityPreviewSettings::OnGenerateDeviceProfileTreeRow(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 335–395

```
338 Объявляет — TSharedPtr<SHorizontalBox> RowContainer;
339 Вызывает SAssignNew(RowContainer, SHorizontalBox)
341 Объявляет — int32 ProfileMask = ScalabilityViewModel->GetPreviewPlatformSet()->GetActiveQualityMaskForDeviceProfile(InItem->Profile);
342 Объявляет — FText NameTooltip = FText::Format(LOCTEXT("ProfileQLTooltipFmt", "Effects Quality: {0}"), FNiagaraPlatformSet::GetQualityLevelMaskText(ProfileMask));
345 Если (InItem->Profile->Parent == nullptr)
347   Если (const PlatformInfo::FTargetPlatformInfo* Info = PlatformInfo::FindPlatformInfo(*InItem->Profile->DeviceType))
349     Объявляет — const FSlateBrush* DeviceProfileTypeIcon = FAppStyle::GetBrush(Info->GetIconStyleName(EPlatformIconSize::Normal));
350     Если (DeviceProfileTypeIcon != FAppStyle::Get().GetDefaultBrush())
352       Операция — RowContainer->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(4, 0, 0, 0) [ SNew(SBox) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .Image(DeviceProfileTypeIcon) ] ]
370 Объявляет — FName TextStyleName("NormalText");
371 Объявляет — FSlateColor TextColor(FSlateColor::UseForeground());
373 Операция — RowContainer->AddSlot() .Padding(4, 2, 0, 2) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "NoBorder") .OnClicked(this, &SNiagaraScalabilityPreviewSettings::OnProfileMenuButtonClicked, InItem) .ForegroundColor(TextColor) .ToolTipText(NameTooltip) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TextStyleName) .Text(FText::FromString(InItem->Profile->GetName())) ] ]
390 Возвращает SNew(STableRow<TSharedPtr<FNiagaraDeviceProfileViewModel>>, OwnerTable) .Style(FNiagaraEditorStyle::Get(), "NiagaraEditor.PlatformSet.TreeView") [ RowContainer.ToSharedRef() ]
```

<a id="sym-401657"></a>

## SNiagaraScalabilityPreviewSettings::OnGetDeviceProfileTreeChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 397 · function

```
void SNiagaraScalabilityPreviewSettings::OnGetDeviceProfileTreeChildren(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>> & OutChildren)
```

Выполняет присваивание OutChildren из InItem->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–401

```
400 Записывает в OutChildren значение InItem->Children
```

<a id="sym-401658"></a>

## SNiagaraScalabilityPreviewSettings::TogglePlatformMenuOpen

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 403 · function

```
FReply SNiagaraScalabilityPreviewSettings::TogglePlatformMenuOpen()
```

AST · строки 403–407

```
405 Вызывает PlatformMenuAnchor->SetIsOpen(!PlatformMenuAnchor->IsOpen())
406 Возвращает FReply::Handled()
```

<a id="sym-401659"></a>

## SNiagaraScalabilityPreviewSettings::OnProfileMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 409 · function

```
FReply SNiagaraScalabilityPreviewSettings::OnProfileMenuButtonClicked(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem)
```

AST · строки 409–415

```
411 Вызывает ScalabilityViewModel->UpdatePreviewDeviceProfile(InItem->Profile)
412 Вызывает TogglePlatformMenuOpen()
414 Возвращает FReply::Handled()
```

<a id="sym-401660"></a>

## SNiagaraScalabilityPreviewSettings::OnResetPreviewPlatformClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.cpp, строка 417 · function

```
FReply SNiagaraScalabilityPreviewSettings::OnResetPreviewPlatformClicked()
```

AST · строки 417–421

```
419 Вызывает ScalabilityViewModel->UpdatePreviewDeviceProfile(nullptr)
420 Возвращает FReply::Handled()
```

<a id="sym-401661"></a>

## SNiagaraScalabilityPreviewSettings::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 19 · function

```
SNiagaraScalabilityPreviewSettings::SLATE_BEGIN_ARGS(SNiagaraScalabilityPreviewSettings)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-401662"></a>

## SNiagaraScalabilityPreviewSettings::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 21 · prototype

```
SNiagaraScalabilityPreviewSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401663"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewQualityLevelWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 26 · prototype

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::CreatePreviewQualityLevelWidgets()
```

[Разбор связанной реализации](symbols-0402.md#sym-401642)

<a id="sym-401664"></a>

## SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 27 · prototype

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::CreatePreviewPlatformWidgets()
```

[Разбор связанной реализации](symbols-0402.md#sym-401643)

<a id="sym-401665"></a>

## SNiagaraScalabilityPreviewSettings::IsQLChecked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 29 · prototype

```
ECheckBoxState SNiagaraScalabilityPreviewSettings::IsQLChecked(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401646)

<a id="sym-401666"></a>

## SNiagaraScalabilityPreviewSettings::QLCheckStateChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 30 · prototype

```
void SNiagaraScalabilityPreviewSettings::QLCheckStateChanged(ECheckBoxState CheckState,int32 QualityLevel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401647)

<a id="sym-401667"></a>

## SNiagaraScalabilityPreviewSettings::GetQualityLevelButtonTextColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 31 · prototype

```
FSlateColor SNiagaraScalabilityPreviewSettings::GetQualityLevelButtonTextColor(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401648)

<a id="sym-401668"></a>

## SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformImage

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 32 · prototype

```
const FSlateBrush * SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformImage() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401649)

<a id="sym-401669"></a>

## SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 33 · prototype

```
FText SNiagaraScalabilityPreviewSettings::GetActivePreviewPlatformName() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401650)

<a id="sym-401670"></a>

## SNiagaraScalabilityPreviewSettings::GetQualityButtonTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 34 · prototype

```
FText SNiagaraScalabilityPreviewSettings::GetQualityButtonTooltip(int32 QualityLevel) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401651)

<a id="sym-401671"></a>

## SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 36 · prototype

```
void SNiagaraScalabilityPreviewSettings::CreateDeviceProfileTree()
```

[Разбор связанной реализации](symbols-0402.md#sym-401652)

<a id="sym-401672"></a>

## SNiagaraScalabilityPreviewSettings::GenerateDeviceProfileTreeWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 37 · prototype

```
TSharedRef<SWidget> SNiagaraScalabilityPreviewSettings::GenerateDeviceProfileTreeWidget()
```

[Разбор связанной реализации](symbols-0402.md#sym-401655)

<a id="sym-401673"></a>

## SNiagaraScalabilityPreviewSettings::OnGenerateDeviceProfileTreeRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 38 · prototype

```
TSharedRef<ITableRow> SNiagaraScalabilityPreviewSettings::OnGenerateDeviceProfileTreeRow(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0402.md#sym-401656)

<a id="sym-401674"></a>

## SNiagaraScalabilityPreviewSettings::OnGetDeviceProfileTreeChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 39 · prototype

```
void SNiagaraScalabilityPreviewSettings::OnGetDeviceProfileTreeChildren(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem,TArray<TSharedPtr<FNiagaraDeviceProfileViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0402.md#sym-401657)

<a id="sym-401675"></a>

## SNiagaraScalabilityPreviewSettings::TogglePlatformMenuOpen

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 40 · prototype

```
FReply SNiagaraScalabilityPreviewSettings::TogglePlatformMenuOpen()
```

[Разбор связанной реализации](symbols-0402.md#sym-401658)

<a id="sym-401676"></a>

## SNiagaraScalabilityPreviewSettings::OnProfileMenuButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 42 · prototype

```
FReply SNiagaraScalabilityPreviewSettings::OnProfileMenuButtonClicked(TSharedPtr<FNiagaraDeviceProfileViewModel> InItem)
```

[Разбор связанной реализации](symbols-0402.md#sym-401659)

<a id="sym-401677"></a>

## SNiagaraScalabilityPreviewSettings::OnResetPreviewPlatformClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScalabilityPreviewSettings.h, строка 43 · prototype

```
FReply SNiagaraScalabilityPreviewSettings::OnResetPreviewPlatformClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401660)

<a id="sym-401678"></a>

## SNiagaraScratchPadScriptRow::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 41 · function

```
SNiagaraScratchPadScriptRow::SLATE_BEGIN_ARGS(SNiagaraScratchPadScriptRow)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-401679"></a>

## SNiagaraScratchPadScriptRow::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 42 · prototype

```
SNiagaraScratchPadScriptRow::SLATE_ATTRIBUTE(bool,IsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401680"></a>

## SNiagaraScratchPadScriptRow::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 43 · function

```
SNiagaraScratchPadScriptRow::SLATE_END_ARGS()
```

Границы Ctags · строки 43–87

```
51 Записывает в ScratchPadViewModel значение InScratchPadViewModel
52 Записывает в ScriptViewModel значение InScriptViewModel
53 Записывает в CommandContext значение InCommandContext
54 Записывает в IsSelected значение InArgs._IsSelected
56 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(3, 0, 0, 0) [ SAssignNew(NameEditableText, SInlineEditableTextBlock) .Text(this, &SNiagaraScratchPadScriptRow::GetNameText) .ToolTipText_Static(&SNiagaraScratchPadScriptRow::GetTooltipTextForSelection, ScriptViewModel.ToSharedRef()) .IsSelected(this, &SNiagaraScratchPadScriptRow::GetIsSelected) .OnVerifyTextChanged(this, &SNiagaraScratchPadScriptRow::VerifyNameTextChange) .OnTextCommitted(this, &SNiagaraScratchPadScriptRow::OnNameTextCommitted) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .Visibility(this, &SNiagaraScratchPadScriptRow::GetUnappliedChangesVisibility) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.ScratchPad.EditorHeaderText") .Text(FText::FromString(TEXT("*"))) .ToolTipText(ScriptViewModel.ToSharedRef(), &FNiagaraScratchPadScriptViewModel::GetToolTip) ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] ]
```

<a id="sym-401681"></a>

## SNiagaraScratchPadScriptRow::GetTooltipTextForSelection

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 89 · function

```
FText SNiagaraScratchPadScriptRow::GetTooltipTextForSelection(TSharedRef<FNiagaraScratchPadScriptViewModel> InScriptViewModel)
```

AST · строки 89–92

```
91 Возвращает FText::Format(LOCTEXT("ScratchTooltip", "Script: {0}\r\n{1}\r\n\r\nDouble click to edit script or drag & drop onto the stack.\r\nAn \"*\" indicates that the script has been edited but not applied yet."), InScriptViewModel->GetDisplayName(), InScriptViewModel->GetToolTip())
```

<a id="sym-401682"></a>

## SNiagaraScratchPadScriptRow::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 94 · function

```
void SNiagaraScratchPadScriptRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 94–101

```
96 Если (ScriptViewModel->GetIsPendingRename())
98   Вызывает ScriptViewModel->SetIsPendingRename(false)
99   Вызывает NameEditableText->EnterEditingMode()
```

<a id="sym-401683"></a>

## SNiagaraScratchPadScriptRow::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 103 · function

```
FReply SNiagaraScratchPadScriptRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 103–111

```
105 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
107   Возвращает FReply::Handled() .CaptureMouse(SharedThis(this))
110 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-401684"></a>

## SNiagaraScratchPadScriptRow::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 113 · function

```
FReply SNiagaraScratchPadScriptRow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 113–128

```
115 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
118   Вызывает ScratchPadViewModel->SetActiveScriptViewModel(ScriptViewModel.ToSharedRef())
120   Объявляет — FMenuBuilder MenuBuilder(true, CommandContext->GetCommands());
121   Вызывает CommandContext->AddMenuItems(MenuBuilder)
123   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
124   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
125   Возвращает FReply::Handled().ReleaseMouseCapture()
127 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-401685"></a>

## SNiagaraScratchPadScriptRow::GetNameText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 131 · function

```
FText SNiagaraScratchPadScriptRow::GetNameText() const
```

Возвращает результат ScriptViewModel->GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ScriptViewModel->GetDisplayName()
```

<a id="sym-401686"></a>

## SNiagaraScratchPadScriptRow::GetIsSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 136 · function

```
bool SNiagaraScratchPadScriptRow::GetIsSelected() const
```

Возвращает результат IsSelected.Get с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает IsSelected.Get(false)
```

<a id="sym-401687"></a>

## SNiagaraScratchPadScriptRow::VerifyNameTextChange

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 141 · function

```
bool SNiagaraScratchPadScriptRow::VerifyNameTextChange(const FText & InNewNameText,FText & OutErrorMessage)
```

AST · строки 141–155

```
143 Если (InNewNameText.IsEmpty())
145   Записывает в OutErrorMessage значение NSLOCTEXT("NiagaraScratchPadScriptName", "EmptyNameErrorMessage", "Script name can not be empty.")
146   Возвращает false
148 Если (InNewNameText.ToString().Len() > FNiagaraConstants::MaxScriptNameLength)
150   Записывает в OutErrorMessage значение FText::Format(NSLOCTEXT("NiagaraScratchPadScriptName", "NameTooLongErrorFormat", "The name entered is too long.\nThe maximum script name length is {0}."), FText::AsNumber(FNiagaraConstants::MaxScriptNameLength))
151   Возвращает false
154 Возвращает true
```

<a id="sym-401688"></a>

## SNiagaraScratchPadScriptRow::OnNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 157 · function

```
void SNiagaraScratchPadScriptRow::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

Передаёт управление ScriptViewModel->SetScriptName с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает ScriptViewModel->SetScriptName(InText)
```

<a id="sym-401689"></a>

## SNiagaraScratchPadScriptRow::IsActive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 162 · function

```
bool SNiagaraScratchPadScriptRow::IsActive() const
```

Возвращает результат IsHovered без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает IsHovered()
```

<a id="sym-401690"></a>

## SNiagaraScratchPadScriptRow::GetUnappliedChangesVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 167 · function

```
EVisibility SNiagaraScratchPadScriptRow::GetUnappliedChangesVisibility() const
```

AST · строки 167–170

```
169 Возвращает ScriptViewModel->HasUnappliedChanges() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401691"></a>

## SNiagaraScratchPadScriptSelector::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 182 · function

```
SNiagaraScratchPadScriptSelector::SLATE_BEGIN_ARGS(SNiagaraScratchPadScriptSelector)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-401692"></a>

## SNiagaraScratchPadScriptSelector::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 183 · function

```
SNiagaraScratchPadScriptSelector::SLATE_END_ARGS()
```

Границы Ctags · строки 183–221

```
187 Записывает в ViewModel значение InViewModel
188 Записывает в CommandContext значение InCommandContext
189 Вызывает ViewModel->OnScriptViewModelsChanged().AddSP(this, &SNiagaraScratchPadScriptSelector::ScriptViewModelsChanged)
190 Вызывает ViewModel->OnActiveScriptChanged().AddSP(this, &SNiagaraScratchPadScriptSelector::ActiveScriptChanged)
191 Записывает в bIsUpdatingSelection значение false
193 Операция — ChildSlot [ SAssignNew(ScriptSelector, SNiagaraScriptViewModelSelector) .ClickActivateMode(EItemSelectorClickActivateMode::DoubleClick) .CategoryRowStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.ScratchPad.CategoryRow") .ClearSelectionOnClick(false) .Items(ViewModel->GetScriptViewModels()) .DefaultCategories(ViewModel->GetAvailableUsages()) .OnGetCategoriesForItem(this, &SNiagaraScratchPadScriptSelector::OnGetCategoriesForItem) .OnCompareCategoriesForEquality(this, &SNiagaraScratchPadScriptSelector::OnCompareCategoriesForEquality) .OnCompareCategoriesForSorting(this, &SNiagaraScratchPadScriptSelector::OnCompareCategoriesForSorting) .OnCompareItemsForEquality(this, &SNiagaraScratchPadScriptSelector::OnCompareItemsForEquality) .OnCompareItemsForSorting(this, &SNiagaraScratchPadScriptSelector::OnCompareItemsForSorting) .OnDoesItemMatchFilterText(this, &SNiagaraScratchPadScriptSelector::OnDoesItemMatchFilterText) .OnGenerateWidgetForCategory(this, &SNiagaraScratchPadScriptSelector::OnGenerateWidgetForCategory) .OnGenerateWidgetForItem(this, &SNiagaraScratchPadScriptSelector::OnGenerateWidgetForItem) .OnItemActivated(this, &SNiagaraScratchPadScriptSelector::OnScriptActivated) .OnItemsDragged(this, &SNiagaraScratchPadScriptSelector::OnScriptDragged) .OnSelectionChanged(this, &SNiagaraScratchPadScriptSelector::OnSelectionChanged) ]
215 Если (ViewModel->GetActiveScriptViewModel().IsValid())
217   Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> SelectedViewModels;
218   Вызывает SelectedViewModels.Add(ViewModel->GetActiveScriptViewModel().ToSharedRef())
219   Вызывает ScriptSelector->SetSelectedItems(SelectedViewModels)
```

<a id="sym-401693"></a>

## SNiagaraScratchPadScriptSelector::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 223 · function

```
FReply SNiagaraScratchPadScriptSelector::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 223–230

```
225 Если (CommandContext->ProcessCommandBindings(InKeyEvent))
227   Возвращает FReply::Handled()
229 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-401694"></a>

## SNiagaraScratchPadScriptSelector::OnMouseButtonDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 232 · function

```
FReply SNiagaraScratchPadScriptSelector::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 232–240

```
234 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
236   Возвращает FReply::Handled() .CaptureMouse(SharedThis(this))
239 Возвращает SCompoundWidget::OnMouseButtonDown(MyGeometry, MouseEvent)
```

<a id="sym-401695"></a>

## SNiagaraScratchPadScriptSelector::OnMouseButtonUp

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 242 · function

```
FReply SNiagaraScratchPadScriptSelector::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 242–254

```
244 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
246   Объявляет — FMenuBuilder MenuBuilder(true, CommandContext->GetCommands());
247   Вызывает CommandContext->AddMenuItems(MenuBuilder)
249   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
250   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
251   Возвращает FReply::Handled().ReleaseMouseCapture()
253 Возвращает SCompoundWidget::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-401696"></a>

## SNiagaraScratchPadScriptSelector::ScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 257 · function

```
void SNiagaraScratchPadScriptSelector::ScriptViewModelsChanged()
```

AST · строки 257–263

```
259 Если (ScriptSelector.IsValid())
261   Вызывает ScriptSelector->RefreshItemsAndDefaultCategories(ViewModel->GetScriptViewModels(), ViewModel->GetAvailableUsages())
```

<a id="sym-401697"></a>

## SNiagaraScratchPadScriptSelector::ActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 265 · function

```
void SNiagaraScratchPadScriptSelector::ActiveScriptChanged()
```

AST · строки 265–282

```
267 Если (bIsUpdatingSelection == false)
269   Объявляет — TGuardValue<bool> UpdateGuard(bIsUpdatingSelection, true);
270   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScriptViewModel = ViewModel->GetActiveScriptViewModel();
271   Если (ActiveScriptViewModel.IsValid())
273     Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> SelectedItems;
274     Вызывает SelectedItems.Add(ActiveScriptViewModel.ToSharedRef())
275     Вызывает ScriptSelector->SetSelectedItems(SelectedItems)
277   Иначе
279     Вызывает ScriptSelector->ClearSelectedItems()
```

<a id="sym-401698"></a>

## SNiagaraScratchPadScriptSelector::OnGetCategoriesForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 284 · function

```
TArray<ENiagaraScriptUsage> SNiagaraScratchPadScriptSelector::OnGetCategoriesForItem(const TSharedRef<FNiagaraScratchPadScriptViewModel> & Item)
```

AST · строки 284–289

```
286 Объявляет — TArray<ENiagaraScriptUsage> Categories;
287 Вызывает Categories.Add(Item->GetScripts()[0].Script->GetUsage())
288 Возвращает Categories
```

<a id="sym-401699"></a>

## SNiagaraScratchPadScriptSelector::OnCompareCategoriesForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 291 · function

```
bool SNiagaraScratchPadScriptSelector::OnCompareCategoriesForEquality(const ENiagaraScriptUsage & CategoryA,const ENiagaraScriptUsage & CategoryB) const
```

Результат определяет оператор == для левого операнда CategoryA и правого операнда CategoryB.

AST · строки 291–294

```
293 Возвращает CategoryA == CategoryB
```

<a id="sym-401700"></a>

## SNiagaraScratchPadScriptSelector::OnCompareCategoriesForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 296 · function

```
bool SNiagaraScratchPadScriptSelector::OnCompareCategoriesForSorting(const ENiagaraScriptUsage & CategoryA,const ENiagaraScriptUsage & CategoryB) const
```

AST · строки 296–299

```
298 Возвращает ((int32)CategoryA) < ((int32)CategoryB)
```

<a id="sym-401701"></a>

## SNiagaraScratchPadScriptSelector::OnCompareItemsForEquality

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 301 · function

```
bool SNiagaraScratchPadScriptSelector::OnCompareItemsForEquality(const TSharedRef<FNiagaraScratchPadScriptViewModel> & ItemA,const TSharedRef<FNiagaraScratchPadScriptViewModel> & ItemB) const
```

Результат определяет оператор == для левого операнда ItemA и правого операнда ItemB.

AST · строки 301–304

```
303 Возвращает ItemA == ItemB
```

<a id="sym-401702"></a>

## SNiagaraScratchPadScriptSelector::OnCompareItemsForSorting

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 306 · function

```
bool SNiagaraScratchPadScriptSelector::OnCompareItemsForSorting(const TSharedRef<FNiagaraScratchPadScriptViewModel> & ItemA,const TSharedRef<FNiagaraScratchPadScriptViewModel> & ItemB) const
```

AST · строки 306–309

```
308 Возвращает ItemA->GetDisplayName().CompareTo(ItemB->GetDisplayName()) < 0
```

<a id="sym-401703"></a>

## SNiagaraScratchPadScriptSelector::OnDoesItemMatchFilterText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 311 · function

```
bool SNiagaraScratchPadScriptSelector::OnDoesItemMatchFilterText(const FText & FilterText,const TSharedRef<FNiagaraScratchPadScriptViewModel> & Item)
```

AST · строки 311–314

```
313 Возвращает Item->GetDisplayName().ToString().Find(FilterText.ToString(), ESearchCase::IgnoreCase) != INDEX_NONE
```

<a id="sym-401704"></a>

## SNiagaraScratchPadScriptSelector::OnGenerateWidgetForCategory

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 316 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptSelector::OnGenerateWidgetForCategory(const ENiagaraScriptUsage & Category)
```

AST · строки 316–343

```
318 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.GroupText") .Text(ViewModel->GetDisplayNameForUsage(Category)) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 2.0f, 3.0f, 2.0f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraScratchPadScriptSelector::ScriptSelectorAddButtonClicked, Category) .ContentPadding(FMargin(3.0f, 2.0f, 2.0f, 2.0f)) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-401705"></a>

## SNiagaraScratchPadScriptSelector::OnGenerateWidgetForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 345 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptSelector::OnGenerateWidgetForItem(const TSharedRef<FNiagaraScratchPadScriptViewModel> & Item)
```

AST · строки 345–349

```
347 Возвращает SNew(SNiagaraScratchPadScriptRow, ViewModel, Item, CommandContext) .IsSelected(this, &SNiagaraScratchPadScriptSelector::GetItemIsSelected, TWeakPtr<FNiagaraScratchPadScriptViewModel>(Item))
```

<a id="sym-401706"></a>

## SNiagaraScratchPadScriptSelector::OnScriptActivated

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 351 · function

```
void SNiagaraScratchPadScriptSelector::OnScriptActivated(const TSharedRef<FNiagaraScratchPadScriptViewModel> & ActivatedScript)
```

AST · строки 351–359

```
353 Если (bIsUpdatingSelection == false)
355   Объявляет — TGuardValue<bool> UpdateGuard(bIsUpdatingSelection, true);
356   Вызывает ViewModel->SetActiveScriptViewModel(ActivatedScript)
357   Вызывает ViewModel->OpenEditorForActive()
```

<a id="sym-401707"></a>

## SNiagaraScratchPadScriptSelector::OnScriptDragged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 361 · function

```
FReply SNiagaraScratchPadScriptSelector::OnScriptDragged(const TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> & DraggedItems,const FPointerEvent & MouseEvent) const
```

AST · строки 361–377

```
363 Если (DraggedItems.Num() == 1)
365   Объявляет — TSharedPtr< FNiagaraScratchPadScriptViewModel> ScriptViewModel = DraggedItems[0];
366   Если (ScriptViewModel.IsValid())
368     Объявляет — TSharedRef<FNiagaraScriptDragOperation> DragDropOp = MakeShared<FNiagaraScriptDragOperation>(ScriptViewModel->GetOriginalScript(), ScriptViewModel->GetOriginalScript()->VersionToOpenInEditor, ScriptViewModel->GetDisplayName());
369     Записывает в DragDropOp->CurrentHoverText значение ScriptViewModel->GetDisplayName()
370     Записывает в DragDropOp->CurrentIconBrush значение FNiagaraEditorStyle::Get().GetBrush("Tab.ScratchPad")
371     Вызывает DragDropOp->SetupDefaults()
372     Вызывает DragDropOp->Construct()
373     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
376 Возвращает FReply::Unhandled()
```

<a id="sym-401708"></a>

## SNiagaraScratchPadScriptSelector::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 380 · function

```
void SNiagaraScratchPadScriptSelector::OnSelectionChanged()
```

AST · строки 380–395

```
382 Если (bIsUpdatingSelection == false)
384   Объявляет — TGuardValue<bool> UpdateGuard(bIsUpdatingSelection, true);
385   Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> SelectedScripts = ScriptSelector->GetSelectedItems();
386   Если (SelectedScripts.Num() == 0)
388     Вызывает ViewModel->ResetActiveScriptViewModel()
390   Иначе
390     Если (SelectedScripts.Num())
392       Вызывает ViewModel->SetActiveScriptViewModel(SelectedScripts[0])
```

<a id="sym-401709"></a>

## SNiagaraScratchPadScriptSelector::ScriptSelectorAddButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 397 · function

```
FReply SNiagaraScratchPadScriptSelector::ScriptSelectorAddButtonClicked(ENiagaraScriptUsage Usage)
```

AST · строки 397–407

```
399 Объявляет — FScopedTransaction ScopedTransaction(LOCTEXT("MakeScratchpad", "Make new scratchpad"));
400 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> NewScriptViewModel = ViewModel->CreateNewScript(Usage, ENiagaraScriptUsage::ParticleUpdateScript, FNiagaraTypeDefinition());
401 Если (NewScriptViewModel.IsValid())
403   Вызывает ViewModel->SetActiveScriptViewModel(NewScriptViewModel.ToSharedRef())
404   Вызывает NewScriptViewModel->SetIsPendingRename(true)
406 Возвращает FReply::Handled()
```

<a id="sym-401710"></a>

## SNiagaraScratchPadScriptSelector::GetItemIsSelected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 409 · function

```
bool SNiagaraScratchPadScriptSelector::GetItemIsSelected(TWeakPtr<FNiagaraScratchPadScriptViewModel> ItemWeak) const
```

AST · строки 409–413

```
411 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> Item = ItemWeak.Pin();
412 Возвращает Item.IsValid() && ViewModel->GetActiveScriptViewModel() == Item
```

<a id="sym-401711"></a>

## SNiagaraScratchPadScriptEditorList::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 425 · function

```
SNiagaraScratchPadScriptEditorList::SLATE_BEGIN_ARGS(SNiagaraScratchPadScriptEditorList)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-401712"></a>

## SNiagaraScratchPadScriptEditorList::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 427 · prototype

```
SNiagaraScratchPadScriptEditorList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401713"></a>

## SNiagaraScratchPadScriptEditorList::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 429 · function

```
void SNiagaraScratchPadScriptEditorList::Construct(const FArguments & InArgs,UNiagaraScratchPadViewModel * InViewModel)
```

AST · строки 429–443

```
431 Записывает в ViewModel значение InViewModel
432 Вызывает ViewModel->OnScriptViewModelsChanged().AddSP(this, &SNiagaraScratchPadScriptEditorList::ScriptViewModelsChanged)
433 Вызывает ViewModel->OnEditScriptViewModelsChanged().AddSP(this, &SNiagaraScratchPadScriptEditorList::EditScriptViewModelsChanged)
434 Вызывает ViewModel->OnActiveScriptChanged().AddSP(this, &SNiagaraScratchPadScriptEditorList::ActiveScriptChanged)
435 Записывает в bIsUpdatingSelection значение false
437 Операция — ChildSlot [ SAssignNew(ContentBorder, SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.DarkGroupBorder")) ]
442 Вызывает UpdateContentFromEditScriptViewModels()
```

<a id="sym-401714"></a>

## SNiagaraScratchPadScriptEditorList::ScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 446 · function

```
void SNiagaraScratchPadScriptEditorList::ScriptViewModelsChanged()
```

AST · строки 446–452

```
448 Вызывает ScriptViewModelWidgetPairs.RemoveAll([](const FScriptViewModelWidgetPair& ScriptViewModelWidgetPair) { return ScriptViewModelWidgetPair.ViewModel.IsValid() == false || ScriptViewModelWidgetPair.Widget.IsValid() == false; })
```

<a id="sym-401715"></a>

## SNiagaraScratchPadScriptEditorList::ScriptViewModelsChanged::__anon5af841f30102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 449 · function

```
SNiagaraScratchPadScriptEditorList::ScriptViewModelsChanged::__anon5af841f30102(const FScriptViewModelWidgetPair& ScriptViewModelWidgetPair)
```

Лямбда AST · строки 449–451

```
448 Захват лямбды — []
450 Возвращает ScriptViewModelWidgetPair.ViewModel.IsValid() == false || ScriptViewModelWidgetPair.Widget.IsValid() == false
```

<a id="sym-401716"></a>

## SNiagaraScratchPadScriptEditorList::EditScriptViewModelsChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 454 · function

```
void SNiagaraScratchPadScriptEditorList::EditScriptViewModelsChanged()
```

Передаёт управление UpdateContentFromEditScriptViewModels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 454–457

```
456 Вызывает UpdateContentFromEditScriptViewModels()
```

<a id="sym-401717"></a>

## SNiagaraScratchPadScriptEditorList::FindScriptEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 459 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptEditorList::FindScriptEditor(TSharedRef<FNiagaraScratchPadScriptViewModel> ScriptViewModel)
```

AST · строки 459–474

```
461 Объявляет — FScriptViewModelWidgetPair* ExistingPair = ScriptViewModelWidgetPairs.FindByPredicate([ScriptViewModel](FScriptViewModelWidgetPair& ScriptViewModelWidgetPair) { return ScriptViewModelWidgetPair.ViewModel == ScriptViewModel && ScriptViewModelWidgetPair.Widget.IsValid(); });
466 Если (ExistingPair != nullptr)
468   Возвращает ExistingPair->Widget.ToSharedRef()
470 Иначе
472   Возвращает SNullWidget::NullWidget
```

<a id="sym-401718"></a>

## SNiagaraScratchPadScriptEditorList::FindScriptEditor::__anon5af841f30202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 462 · function

```
SNiagaraScratchPadScriptEditorList::FindScriptEditor::__anon5af841f30202(FScriptViewModelWidgetPair& ScriptViewModelWidgetPair)
```

Лямбда AST · строки 462–464

```
461 Захват лямбды — [ScriptViewModel]
463 Возвращает ScriptViewModelWidgetPair.ViewModel == ScriptViewModel && ScriptViewModelWidgetPair.Widget.IsValid()
```

<a id="sym-401719"></a>

## SNiagaraScratchPadScriptEditorList::UpdateContentFromEditScriptViewModels

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 476 · function

```
void SNiagaraScratchPadScriptEditorList::UpdateContentFromEditScriptViewModels()
```

AST · строки 476–512

```
478 Объявляет — TSharedPtr<SWidget> NewContent;
479 Если (ViewModel->GetEditScriptViewModels().Num() == 0)
481   Записывает в NewContent значение SNew(SBox) .HAlign(HAlign_Center) .Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NoScriptToEdit", "No script selected")) ]
488   Вызывает ScriptEditorList.Reset()
490 Иначе
490   Если (ViewModel->GetEditScriptViewModels().Num() == 1)
492     Записывает в NewContent значение FindScriptEditor(ViewModel->GetEditScriptViewModels()[0])
493     Вызывает ScriptEditorList.Reset()
495   Иначе
497     Если (ScriptEditorList.IsValid())
499       Вызывает ScriptEditorList->RequestListRefresh()
501     Иначе
503       Записывает в ScriptEditorList значение SNew(SListView<TSharedRef<FNiagaraScratchPadScriptViewModel>>) .ListItemsSource(&ViewModel->GetEditScriptViewModels()) .OnGenerateRow(this, &SNiagaraScratchPadScriptEditorList::OnGenerateScriptEditorRow) .OnSelectionChanged(this, &SNiagaraScratchPadScriptEditorList::OnSelectionChanged)
508     Записывает в NewContent значение ScriptEditorList
511 Вызывает ContentBorder->SetContent(NewContent.ToSharedRef())
```

<a id="sym-401720"></a>

## SNiagaraScratchPadScriptEditorList::ActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 514 · function

```
void SNiagaraScratchPadScriptEditorList::ActiveScriptChanged()
```

AST · строки 514–529

```
516 Если (ScriptEditorList.IsValid() && bIsUpdatingSelection == false)
518   Объявляет — TGuardValue<bool> UpdateGuard(bIsUpdatingSelection, true);
519   Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ActiveScriptViewModel = ViewModel->GetActiveScriptViewModel();
520   Если (ActiveScriptViewModel.IsValid())
522     Вызывает ScriptEditorList->SetSelection(ActiveScriptViewModel.ToSharedRef())
524   Иначе
526     Вызывает ScriptEditorList->ClearSelection()
```

<a id="sym-401721"></a>

## SNiagaraScratchPadScriptEditorList::OnGenerateScriptEditorRow

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 531 · function

```
TSharedRef<ITableRow> SNiagaraScratchPadScriptEditorList::OnGenerateScriptEditorRow(TSharedRef<FNiagaraScratchPadScriptViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 531–542

```
533 Возвращает SNew(STableRow<TSharedRef<FNiagaraScratchPadScriptViewModel>>, OwnerTable) [ SNew(SVerticalResizeBox) .ContentHeight(Item, &FNiagaraScratchPadScriptViewModel::GetEditorHeight) .ContentHeightChanged(Item, &FNiagaraScratchPadScriptViewModel::SetEditorHeight) [ FindScriptEditor(Item) ] ]
```

<a id="sym-401722"></a>

## SNiagaraScratchPadScriptEditorList::OnSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 544 · function

```
void SNiagaraScratchPadScriptEditorList::OnSelectionChanged(TSharedPtr<FNiagaraScratchPadScriptViewModel> InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 544–560

```
546 Если (bIsUpdatingSelection == false)
548   Объявляет — TGuardValue<bool> UpdateGuard(bIsUpdatingSelection, true);
549   Объявляет — TArray<TSharedRef<FNiagaraScratchPadScriptViewModel>> SelectedScripts;
550   Вызывает ScriptEditorList->GetSelectedItems(SelectedScripts)
551   Если (SelectedScripts.Num() == 0)
553     Вызывает ViewModel->ResetActiveScriptViewModel()
555   Иначе
555     Если (SelectedScripts.Num())
557       Вызывает ViewModel->SetActiveScriptViewModel(SelectedScripts[0])
```

<a id="sym-401723"></a>

## SNiagaraScratchPadParameterPanel::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 578 · function

```
SNiagaraScratchPadParameterPanel::SLATE_BEGIN_ARGS(SNiagaraScratchPadParameterPanel)
```

AST · строки 578–578

```
578 Пустое тело функции.
```

<a id="sym-401724"></a>

## SNiagaraScratchPadParameterPanel::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 579 · prototype

```
SNiagaraScratchPadParameterPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401725"></a>

## SNiagaraScratchPadParameterPanel::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 581 · function

```
void SNiagaraScratchPadParameterPanel::Construct(const FArguments & InArgs,UNiagaraScratchPadViewModel * InViewModel)
```

AST · строки 581–587

```
583 Записывает в ViewModel значение InViewModel
584 Вызывает ViewModel->OnActiveScriptChanged().AddSP(this, &SNiagaraScratchPadParameterPanel::ActiveScriptChanged)
585 Объявляет — bool bForce = true;
586 Вызывает UpdateContent(bForce)
```

<a id="sym-401726"></a>

## SNiagaraScratchPadParameterPanel::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 589 · function

```
FReply SNiagaraScratchPadParameterPanel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 589–597

```
591 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel = ScriptViewModelWeak.Pin();
592 Если (ScriptViewModel.IsValid() && ScriptViewModel->GetParameterPanelCommands()->ProcessCommandBindings(InKeyEvent))
594   Возвращает FReply::Handled()
596 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-401727"></a>

## SNiagaraScratchPadParameterPanel::UpdateContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 600 · function

```
void SNiagaraScratchPadParameterPanel::UpdateContent(bool bForce)
```

AST · строки 600–654

```
602 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> OldScriptViewModel = ScriptViewModelWeak.Pin();
603 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> NewScriptViewModel = ViewModel->GetActiveScriptViewModel();
604 Если (NewScriptViewModel != OldScriptViewModel || bForce)
606   Записывает в ScriptViewModelWeak значение NewScriptViewModel
607   Если (NewScriptViewModel.IsValid())
609     Объявляет — TSharedPtr<SWidget> ParameterPanelWidget;
610     Если (NewScriptViewModel->GetParameterPanelViewModel().IsValid())
612       Записывает в ParameterPanelWidget значение SNew(SNiagaraParameterPanel, NewScriptViewModel->GetParameterPanelViewModel(), NewScriptViewModel->GetParameterPanelCommands())
614     Иначе
616       Объявляет — TSharedRef<FNiagaraObjectSelection> ScriptSelection = MakeShared<FNiagaraObjectSelection>();
617       Объявляет — const FVersionedNiagaraScript& EditScript = NewScriptViewModel->GetEditScript();
618       Вызывает ScriptSelection->SetSelectedObject(EditScript.Script, &EditScript.Version)
619       Объявляет — TArray<TSharedRef<FNiagaraObjectSelection>> ParameterSelections;
620       Вызывает ParameterSelections.Add(ScriptSelection)
621       Вызывает ParameterSelections.Add(NewScriptViewModel->GetVariableSelection())
623     Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 5.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.ScratchPad.SubSectionHeaderText") .Text(this, &SNiagaraScratchPadParameterPanel::GetSubHeaderText) ] + SVerticalBox::Slot() [ ParameterPanelWidget.ToSharedRef() ] ]
640   Иначе
642     Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Text(LOCTEXT("NoScriptForParameters", "No script selected")) ] ]
```

<a id="sym-401728"></a>

## SNiagaraScratchPadParameterPanel::ActiveScriptChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 656 · function

```
void SNiagaraScratchPadParameterPanel::ActiveScriptChanged()
```

AST · строки 656–660

```
658 Объявляет — bool bForce = false;
659 Вызывает UpdateContent(bForce)
```

<a id="sym-401729"></a>

## SNiagaraScratchPadParameterPanel::GetSubHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 662 · function

```
FText SNiagaraScratchPadParameterPanel::GetSubHeaderText() const
```

AST · строки 662–666

```
664 Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScriptViewModel = ScriptViewModelWeak.Pin();
665 Возвращает ScriptViewModel.IsValid() ? ScriptViewModel->GetDisplayName() : FText()
```

<a id="sym-401730"></a>

## SNiagaraScratchPadSectionBox::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 675 · function

```
SNiagaraScratchPadSectionBox::SLATE_BEGIN_ARGS(SNiagaraScratchPadSectionBox)
```

AST · строки 675–675

```
675 Пустое тело функции.
```

<a id="sym-401731"></a>

## SNiagaraScratchPadSectionBox::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 676 · prototype

```
SNiagaraScratchPadSectionBox::SLATE_ATTRIBUTE(FText,HeaderText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401732"></a>

## SNiagaraScratchPadSectionBox::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 678 · prototype

```
SNiagaraScratchPadSectionBox::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401733"></a>

## SNiagaraScratchPadSectionBox::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 680 · function

```
void SNiagaraScratchPadSectionBox::Construct(const FArguments & InArgs)
```

AST · строки 680–700

```
682 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(1.0f, 5.0f, 0.0f, 4.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.GroupText") .Text(InArgs._HeaderText) .ColorAndOpacity(FSlateColor::UseForeground()) ] + SVerticalBox::Slot() .Padding(5.0f, 0.0f, 3.0f, 5.0f) [ InArgs._Content.Widget ] ]
```

<a id="sym-401734"></a>

## SNiagaraScratchPadScriptManager::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 703 · function

```
void SNiagaraScratchPadScriptManager::Construct(const FArguments & InArgs,UNiagaraScratchPadViewModel * InViewModel)
```

AST · строки 703–753

```
705 Записывает в ViewModel значение InViewModel
706 Вызывает ViewModel->GetObjectSelection()->OnSelectedObjectsChanged().AddSP(this, &SNiagaraScratchPadScriptManager::ObjectSelectionChanged)
708 Записывает в CommandContext значение MakeShared<FNiagaraScratchPadCommandContext>(InViewModel)
710 Операция — ChildSlot [ SNew(SDynamicLayoutBox) .GenerateNamedWidget_Lambda([this](FName InWidgetName) { if (InWidgetName == ScriptSelectorName) { return ConstructScriptSelector(); } else if (InWidgetName == ScriptParameterPanelName) { return ConstructParameterPanel(); } else if (InWidgetName == SelectionEditorName) { return ConstructSelectionEditor(); } else { return SNullWidget::NullWidget; } }) .GenerateNamedLayout_Lambda([this](FName InLayoutName, const SDynamicLayoutBox::FNamedWidgetProvider& InNamedWidgetProvider) { TSharedPtr<SWidget> Layout = SNew(SSplitter) .Style(FAppStyle::Get(), "SplitterDark") .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() .Value(0.3f) [ InNamedWidgetProvider.GetNamedWidget(ScriptSelectorName) ]; return Layout.ToSharedRef(); }) .ChooseLayout_Lambda([this]() { return NarrowLayoutName; }) ]
```

<a id="sym-401735"></a>

## SNiagaraScratchPadScriptManager::Construct::__anon5af841f30302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 714 · function

```
SNiagaraScratchPadScriptManager::Construct::__anon5af841f30302(FName InWidgetName)
```

Лямбда AST · строки 714–731

```
713 Захват лямбды — [this]
715 Если (InWidgetName == ScriptSelectorName)
717   Возвращает ConstructScriptSelector()
719 Иначе
719   Если (InWidgetName == ScriptParameterPanelName)
721     Возвращает ConstructParameterPanel()
723   Иначе
723     Если (InWidgetName == SelectionEditorName)
725       Возвращает ConstructSelectionEditor()
727     Иначе
729       Возвращает SNullWidget::NullWidget
```

<a id="sym-401736"></a>

## SNiagaraScratchPadScriptManager::Construct::__anon5af841f30402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 733 · function

```
SNiagaraScratchPadScriptManager::Construct::__anon5af841f30402(FName InLayoutName, const SDynamicLayoutBox::FNamedWidgetProvider& InNamedWidgetProvider)
```

Лямбда AST · строки 733–747

```
732 Захват лямбды — [this]
734 Объявляет — TSharedPtr<SWidget> Layout = SNew(SSplitter) .Style(FAppStyle::Get(), "SplitterDark") .Orientation(Orient_Vertical) .PhysicalSplitterHandleSize(4.0f) .HitDetectionSplitterHandleSize(6.0f) + SSplitter::Slot() .Value(0.3f) [ InNamedWidgetProvider.GetNamedWidget(ScriptSelectorName) ];
746 Возвращает Layout.ToSharedRef()
```

<a id="sym-401737"></a>

## SNiagaraScratchPadScriptManager::Construct::__anon5af841f30502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 749 · function

```
SNiagaraScratchPadScriptManager::Construct::__anon5af841f30502()
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — [this]
750 Возвращает NarrowLayoutName
```

<a id="sym-401738"></a>

## SNiagaraScratchPadScriptManager::ObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 755 · function

```
void SNiagaraScratchPadScriptManager::ObjectSelectionChanged()
```

AST · строки 755–793

```
757 Объявляет — int32 SelectionCount = ViewModel->GetObjectSelection()->GetSelectedObjects().Num();
758 Если (SelectionCount == 0)
760   Записывает в ObjectSelectionSubHeaderText значение FText()
762 Иначе
762   Если (SelectionCount == 1)
764     Объявляет — UObject* SelectedObject = ViewModel->GetObjectSelection()->GetFirstSelectedObject();
765     Если (SelectedObject->IsA<UEdGraphNode>())
767       Объявляет — UEdGraphNode* SelectedGraphNode = CastChecked<UEdGraphNode>(SelectedObject);
768       Записывает в ObjectSelectionSubHeaderText значение SelectedGraphNode->GetNodeTitle(ENodeTitleType::ListView)
770     Иначе
770       Если (SelectedObject->IsA<UNiagaraScript>())
772         Объявляет — UNiagaraScript* SelectedScript = CastChecked<UNiagaraScript>(SelectedObject);
773         Объявляет — TSharedPtr<FNiagaraScratchPadScriptViewModel> ScratchPadScriptViewModel = ViewModel->GetViewModelForEditScript(SelectedScript);
774         Если (ScratchPadScriptViewModel.IsValid())
776           Записывает в ObjectSelectionSubHeaderText значение ScratchPadScriptViewModel->GetDisplayName()
778         Иначе
780           Записывает в ObjectSelectionSubHeaderText значение FText::FromString(SelectedScript->GetName())
783       Иначе
785         Записывает в ObjectSelectionSubHeaderText значение FText::FromString(SelectedObject->GetName())
788   Иначе
790     Записывает в ObjectSelectionSubHeaderText значение FText::Format(LOCTEXT("MultipleSelectionFormat", "{0} Objects Selected..."), FText::AsNumber(SelectionCount))
```

<a id="sym-401739"></a>

## SNiagaraScratchPadScriptManager::ConstructScriptSelector

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 795 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructScriptSelector()
```

AST · строки 795–802

```
797 Возвращает SNew(SNiagaraScratchPadSectionBox) .HeaderText(LOCTEXT("ScriptManager", "Scratch Script Manager")) [ SNew(SNiagaraScratchPadScriptSelector, ViewModel.Get(), CommandContext) ]
```

<a id="sym-401740"></a>

## SNiagaraScratchPadScriptManager::ConstructParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 804 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructParameterPanel()
```

AST · строки 804–811

```
806 Возвращает SNew(SNiagaraScratchPadSectionBox) .HeaderText(LOCTEXT("ScratchScriptParameters", "Scratch Script Parameters")) [ SNew(SNiagaraScratchPadParameterPanel, ViewModel.Get()) ]
```

<a id="sym-401741"></a>

## SNiagaraScratchPadScriptManager::ConstructSelectionEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 813 · function

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructSelectionEditor()
```

AST · строки 813–842

```
815 Возвращает SNew(SNiagaraScratchPadSectionBox) .HeaderText(LOCTEXT("ScratchPadSelection", "Scratch Pad Selection")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.0f, 2.0f, 2.0f, 5.0f) [ SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.ScratchPad.SubSectionHeaderText") .Visibility(this, &SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderTextVisibility) .Text(this, &SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderText) ] + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() .Padding(FMargin(0.0f, 10.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Visibility(this, &SNiagaraScratchPadScriptManager::GetObjectSelectionNoSelectionTextVisibility) .Text(LOCTEXT("NoObjectSelection", "No object selected")) ] + SVerticalBox::Slot() [ SNew(SNiagaraSelectedObjectsDetails, ViewModel->GetObjectSelection()) ] ]
```

<a id="sym-401742"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 844 · function

```
EVisibility SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderTextVisibility() const
```

AST · строки 844–847

```
846 Возвращает ViewModel->GetObjectSelection()->GetSelectedObjects().Num() != 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401743"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 849 · function

```
FText SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderText() const
```

AST · строки 849–852

```
851 Возвращает ObjectSelectionSubHeaderText
```

<a id="sym-401744"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionNoSelectionTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.cpp, строка 854 · function

```
EVisibility SNiagaraScratchPadScriptManager::GetObjectSelectionNoSelectionTextVisibility() const
```

AST · строки 854–857

```
856 Возвращает ViewModel->GetObjectSelection()->GetSelectedObjects().Num() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401745"></a>

## SNiagaraScratchPadScriptManager::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 17 · function

```
SNiagaraScratchPadScriptManager::SLATE_BEGIN_ARGS(SNiagaraScratchPadScriptManager)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-401746"></a>

## SNiagaraScratchPadScriptManager::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 18 · prototype

```
SNiagaraScratchPadScriptManager::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401747"></a>

## SNiagaraScratchPadScriptManager::ObjectSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 23 · prototype

```
void SNiagaraScratchPadScriptManager::ObjectSelectionChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401738)

<a id="sym-401748"></a>

## SNiagaraScratchPadScriptManager::ConstructScriptSelector

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 25 · prototype

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructScriptSelector()
```

[Разбор связанной реализации](symbols-0402.md#sym-401739)

<a id="sym-401749"></a>

## SNiagaraScratchPadScriptManager::ConstructParameterPanel

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 27 · prototype

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructParameterPanel()
```

[Разбор связанной реализации](symbols-0402.md#sym-401740)

<a id="sym-401750"></a>

## SNiagaraScratchPadScriptManager::ConstructScriptEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 29 · prototype

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructScriptEditor()
```

Реализация для этой записи пока не установлена.

<a id="sym-401751"></a>

## SNiagaraScratchPadScriptManager::ConstructSelectionEditor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 31 · prototype

```
TSharedRef<SWidget> SNiagaraScratchPadScriptManager::ConstructSelectionEditor()
```

[Разбор связанной реализации](symbols-0402.md#sym-401741)

<a id="sym-401752"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 33 · prototype

```
EVisibility SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderTextVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401742)

<a id="sym-401753"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 35 · prototype

```
FText SNiagaraScratchPadScriptManager::GetObjectSelectionSubHeaderText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401743)

<a id="sym-401754"></a>

## SNiagaraScratchPadScriptManager::GetObjectSelectionNoSelectionTextVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraScratchPadScriptManager.h, строка 37 · prototype

```
EVisibility SNiagaraScratchPadScriptManager::GetObjectSelectionNoSelectionTextVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401744)

<a id="sym-401755"></a>

## SNiagaraStackHeaderButtons::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 72 · function

```
SNiagaraStackHeaderButtons::SLATE_BEGIN_ARGS(SNiagaraStackHeaderButtons)
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-401756"></a>

## SNiagaraStackHeaderButtons::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 73 · prototype

```
SNiagaraStackHeaderButtons::SLATE_ATTRIBUTE(EVisibility,IssueIconVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401757"></a>

## SNiagaraStackHeaderButtons::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 74 · prototype

```
SNiagaraStackHeaderButtons::SLATE_EVENT(FSimpleDelegate,OnCycleThroughIssues)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-401758"></a>

## SNiagaraStackHeaderButtons::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 75 · prototype

```
SNiagaraStackHeaderButtons::SLATE_ARGUMENT(TSharedPtr<SNiagaraStack>,ParentStack)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-401759"></a>

## SNiagaraStackHeaderButtons::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 78 · function

```
void SNiagaraStackHeaderButtons::Construct(const FArguments & InArgs,UNiagaraStackEntry * InRootEntry,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 78–124

```
80 Записывает в StackViewModel значение InStackViewModel
81 Записывает в OnCycleThroughIssues значение InArgs._OnCycleThroughIssues
82 Записывает в ParentStackPtr значение InArgs._ParentStack
83 Записывает в TopLevelViewModel значение StackViewModel->GetTopLevelViewModelForEntry(*InRootEntry)
84 Операция — ChildSlot [ SNew(SHorizontalBox) // Issue Icon + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SNew(SNiagaraStackIssueIcon, StackViewModel, InRootEntry) .Visibility(InArgs._IssueIconVisibility) .OnClicked(this, &SNiagaraStackHeaderButtons::OnIssueIconClicked) ] // Options button + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(0, 0, 2, 0) [ SAssignNew(SettingsAnchor, SMenuAnchor) .Placement(MenuPlacement_MenuLeft) .OnGetMenuContent(this, &SNiagaraStackHeaderButtons::OnGetContent) [ SNew(SButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SNiagaraStackHeaderButtons::OpenSubmenu) .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) ] ] ] ]
```

<a id="sym-401760"></a>

## SNiagaraStackHeaderButtons::OnIssueIconClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 127 · function

```
FReply SNiagaraStackHeaderButtons::OnIssueIconClicked() const
```

AST · строки 127–132

```
129 Вызывает StackViewModel->OnCycleThroughIssues(TopLevelViewModel)
130 Вызывает OnCycleThroughIssues.ExecuteIfBound()
131 Возвращает FReply::Handled()
```

<a id="sym-401761"></a>

## SNiagaraStackHeaderButtons::OpenSubmenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 134 · function

```
FReply SNiagaraStackHeaderButtons::OpenSubmenu()
```

AST · строки 134–138

```
136 Вызывает SettingsAnchor->SetIsOpen(!SettingsAnchor->IsOpen())
137 Возвращает FReply::Handled()
```

<a id="sym-401762"></a>

## SNiagaraStackHeaderButtons::OnGetContent

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 140 · function

```
TSharedRef<SWidget> SNiagaraStackHeaderButtons::OnGetContent() const
```

AST · строки 140–147

```
142 Если (ParentStackPtr.IsValid())
144   Возвращает ParentStackPtr.Pin()->GenerateStackMenu(TopLevelViewModel).ToSharedRef()
146 Возвращает SNullWidget::NullWidget
```

<a id="sym-401763"></a>

## SNiagaraStackEmitterHeader::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 160 · function

```
SNiagaraStackEmitterHeader::SLATE_BEGIN_ARGS(SNiagaraStackEmitterHeader)
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-401764"></a>

## SNiagaraStackEmitterHeader::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 161 · prototype

```
SNiagaraStackEmitterHeader::SLATE_ATTRIBUTE(EVisibility,IssueIconVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401765"></a>

## SNiagaraStackEmitterHeader::SLATE_EVENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 162 · prototype

```
SNiagaraStackEmitterHeader::SLATE_EVENT(FSimpleDelegate,OnCycleThroughIssues)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-401766"></a>

## SNiagaraStackEmitterHeader::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 163 · prototype

```
SNiagaraStackEmitterHeader::SLATE_ARGUMENT(TSharedPtr<SNiagaraStack>,ParentStack)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-401767"></a>

## SNiagaraStackEmitterHeader::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 166 · function

```
void SNiagaraStackEmitterHeader::Construct(const FArguments & InArgs,TSharedRef<FNiagaraEmitterHandleViewModel> InEmitterHandleViewModel,UNiagaraStackEntry * InRootEntry,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 166–249

```
168 Записывает в EmitterHandleViewModel значение InEmitterHandleViewModel
169 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) [ SNew(SVerticalBox) //~ Enable check box, view source emitter button, and external header controls. + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) //~ Enabled + SHorizontalBox::Slot() .AutoWidth() .Padding(3) .VAlign(VAlign_Center) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("EnabledToolTip", "Toggles whether this emitter is enabled. Disabled emitters don't simulate or render.")) .IsChecked(EmitterHandleViewModel.ToSharedRef(), &FNiagaraEmitterHandleViewModel::GetIsEnabledCheckState) .OnCheckStateChanged(EmitterHandleViewModel.ToSharedRef(), &FNiagaraEmitterHandleViewModel::OnIsEnabledCheckStateChanged) ] + SHorizontalBox::Slot() .Padding(2) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0f) [ // Name and Source Emitter Name SNew(SWrapBox) .Clipping(EWidgetClipping::ClipToBoundsAlways) .UseAllottedSize(true) + SWrapBox::Slot() [ SAssignNew(EmitterNameTextBlock, SInlineEditableTextBlock) .ToolTipText(this, &SNiagaraStackEmitterHeader::GetEmitterNameToolTip) .Style(FAppStyle::Get(), "DetailsView.NameTextBlockStyle") .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(EmitterHandleViewModel.ToSharedRef(), &FNiagaraEmitterHandleViewModel::GetNameText) .OnTextCommitted(EmitterHandleViewModel.ToSharedRef(), &FNiagaraEmitterHandleViewModel::OnNameTextComitted) .OnVerifyTextChanged(EmitterHandleViewModel.ToSharedRef(), &FNiagaraEmitterHandleViewModel::VerifyNameTextChanged) .IsReadOnly(EmitterHandleViewModel->CanRenameEmitter() == false) ] + SWrapBox::Slot() .Padding(4, 0, 0, 0) [ SNew(STextBlock) .ToolTipText(this, &SNiagaraStackEmitterHeader::GetEmitterNameToolTip) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.HeadingTextBlockSubdued") .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(EmitterHandleViewModel->GetEmitterViewModel(), &FNiagaraEmitterViewModel::GetParentNameText) .Visibility(this, &SNiagaraStackEmitterHeader::GetSourceEmitterNameVisibility) ] ] + SHorizontalBox::Slot() [ SNew(SNiagaraStackHeaderButtons, InRootEntry, InStackViewModel) .IssueIconVisibility(InArgs._IssueIconVisibility) .OnCycleThroughIssues(InArgs._OnCycleThroughIssues) .ParentStack(InArgs._ParentStack) ] ] //~ Stats + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2) [ SNew(STextBlock) .Text(EmitterHandleViewModel->GetEmitterViewModel(), &FNiagaraEmitterViewModel::GetStatsText) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-401768"></a>

## SNiagaraStackEmitterHeader::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 251 · function

```
void SNiagaraStackEmitterHeader::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 251–258

```
253 Если (EmitterHandleViewModel->GetIsRenamePending())
255   Вызывает EmitterHandleViewModel->SetIsRenamePending(false)
256   Вызывает EmitterNameTextBlock->EnterEditingMode()
```

<a id="sym-401769"></a>

## SNiagaraStackEmitterHeader::GetEmitterNameToolTip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 261 · function

```
FText SNiagaraStackEmitterHeader::GetEmitterNameToolTip() const
```

AST · строки 261–273

```
263 Если (EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter())
266   Возвращает FText::Format(LOCTEXT("EmitterNameAndPath", "{0}\nParent: {1}"), EmitterHandleViewModel->GetNameText(), EmitterHandleViewModel->GetEmitterViewModel()->GetParentPathNameText())
268 Иначе
271   Возвращает EmitterHandleViewModel->GetNameText()
```

<a id="sym-401770"></a>

## SNiagaraStackEmitterHeader::GetSourceEmitterNameVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 275 · function

```
EVisibility SNiagaraStackEmitterHeader::GetSourceEmitterNameVisibility() const
```

AST · строки 275–285

```
277 Объявляет — bool bIsRenamed = false;
278 Если (EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter())
280   Объявляет — const FText CurrentNameText = EmitterHandleViewModel->GetNameText();
281   Объявляет — const FText ParentNameText = EmitterHandleViewModel->GetEmitterViewModel()->GetParentNameText();
282   Записывает в bIsRenamed значение CurrentNameText.EqualTo(ParentNameText) == false
284 Возвращает bIsRenamed ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401771"></a>

## SNiagaraStackEmitterHeader::GetOpenSourceEmitterVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 287 · function

```
EVisibility SNiagaraStackEmitterHeader::GetOpenSourceEmitterVisibility() const
```

AST · строки 287–290

```
289 Возвращает EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401772"></a>

## SNiagaraStack::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 299 · function

```
void SNiagaraStack::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel)
```

AST · строки 299–344

```
301 Записывает в StackViewModel значение InStackViewModel
302 Вызывает StackViewModel->OnChangeSearchTextExternal().BindSP(this, &SNiagaraStack::UpdateSearchTextFromExternal)
303 Вызывает StackViewModel->OnStackEntrySelectionRequested().BindSP(this, &SNiagaraStack::SelectStackEntry)
304 Вызывает StackViewModel->OnStructureChanged().AddSP(this, &SNiagaraStack::StackStructureChanged)
305 Вызывает StackViewModel->OnExpansionChanged().AddSP(this, &SNiagaraStack::OnStackExpansionChanged)
306 Вызывает StackViewModel->OnSearchCompleted().AddSP(this, &SNiagaraStack::OnStackSearchComplete)
307 Записывает в NameColumnWidth значение .3f
308 Записывает в ContentColumnWidth значение .7f
309 Записывает в StackCommandContext значение MakeShared<FNiagaraStackCommandContext>()
310 Записывает в bSynchronizeExpansionPending значение true
312 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(1, 1, 1, 4) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) .Padding(5) [ ConstructHeaderWidget() ] ] + SVerticalBox::Slot() .Padding(1) [ SAssignNew(StackTree, STreeView<UNiagaraStackEntry*>) .OnGenerateRow(this, &SNiagaraStack::OnGenerateRowForStackItem) .OnGetChildren(this, &SNiagaraStack::OnGetChildren) .TreeItemsSource(&StackViewModel->GetRootEntryAsArray()) .OnTreeViewScrolled(this, &SNiagaraStack::StackTreeScrolled) .OnSelectionChanged(this, &SNiagaraStack::StackTreeSelectionChanged) .SelectionMode(ESelectionMode::Type::Multi) .OnItemToString_Debug_Static(&FNiagaraStackEditorWidgetsUtilities::StackEntryToStringForListDebug) ] ]
341 Вызывает StackTree->SetScrollOffset(StackViewModel->GetLastScrollPosition())
343 Вызывает SynchronizeTreeExpansion()
```

<a id="sym-401773"></a>

## SNiagaraStack::SynchronizeTreeExpansion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 346 · function

```
void SNiagaraStack::SynchronizeTreeExpansion()
```

AST · строки 346–365

```
348 Записывает в bSynchronizeExpansionPending значение false
349 Объявляет — TArray<UNiagaraStackEntry*> EntriesToProcess(StackViewModel->GetRootEntryAsArray());
350 Цикл с условием — while (EntriesToProcess.Num() > 0)
352   Объявляет — UNiagaraStackEntry* EntryToProcess = EntriesToProcess[0];
353   Вызывает EntriesToProcess.RemoveAtSwap(0)
355   Если (EntryToProcess->GetIsExpanded())
357     Вызывает StackTree->SetItemExpansion(EntryToProcess, true)
358     Вызывает EntryToProcess->GetFilteredChildren(EntriesToProcess)
360   Иначе
362     Вызывает StackTree->SetItemExpansion(EntryToProcess, false)
```

<a id="sym-401774"></a>

## SNiagaraStack::ConstructHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 367 · function

```
TSharedRef<SWidget> SNiagaraStack::ConstructHeaderWidget()
```

AST · строки 367–426

```
369 Объявляет — TSharedPtr<SLayeredImage> ViewOptionsImage;
371 Объявляет — TSharedRef<SWidget> Result = SNew(SVerticalBox) //~ Top level object list view + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SAssignNew(HeaderList, SListView<TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel>>) .ListItemsSource(&StackViewModel->GetTopLevelViewModels()) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SNiagaraStack::OnGenerateRowForTopLevelObject) ] //~ Search, view options + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) .Padding(2, 4, 2, 4) [ // Search box SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("StackSearchBoxHint", "Search the stack")) .SearchResultData(this, &SNiagaraStack::GetSearchResultData) .IsSearching(this, &SNiagaraStack::GetIsSearching) .OnTextChanged(this, &SNiagaraStack::OnSearchTextChanged) .DelayChangeNotificationsWhileTyping(true) .OnTextCommitted(this, &SNiagaraStack::OnSearchBoxTextCommitted) .OnSearch(this, &SNiagaraStack::OnSearchBoxSearch) ] // View options + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") // Use the tool bar item style for this button .HasDownArrow(false) .ToolTipText(LOCTEXT("ViewOptionsToolTip", "View Options")) .OnGetMenuContent(this, &SNiagaraStack::GetViewOptionsMenu) .ContentPadding(1) .MenuPlacement(MenuPlacement_BelowRightAnchor) .ButtonContent() [ SAssignNew(ViewOptionsImage, SLayeredImage) .Image(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ];
423 Вызывает ViewOptionsImage->AddLayer(TAttribute<const FSlateBrush*>(this, &SNiagaraStack::GetViewOptionsBadgeIcon))
425 Возвращает Result
```

<a id="sym-401775"></a>

## SNiagaraStack::UpdateSearchTextFromExternal

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 428 · function

```
void SNiagaraStack::UpdateSearchTextFromExternal(FText NewSearchText)
```

Передаёт управление SearchBox->SetText с аргументами NewSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает SearchBox->SetText(NewSearchText)
```

<a id="sym-401776"></a>

## SNiagaraStack::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 433 · function

```
void SNiagaraStack::OnSearchTextChanged(const FText & SearchText)
```

Передаёт управление StackViewModel->OnSearchTextChanged с аргументами SearchText. Сам вызов записан как отдельная инструкция.

AST · строки 433–436

```
435 Вызывает StackViewModel->OnSearchTextChanged(SearchText)
```

<a id="sym-401777"></a>

## ExpandAllInPath

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 438 · function

```
void ExpandAllInPath(const TArray<UNiagaraStackEntry * > & EntryPath)
```

AST · строки 438–447

```
440 Перебор — for (UNiagaraStackEntry* Entry : EntryPath)
442   Если (!Entry->IsA<UNiagaraStackRoot>())
444     Вызывает Entry->SetIsExpanded(true)
```

<a id="sym-401778"></a>

## SNiagaraStack::ScrollToNextMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 449 · function

```
FReply SNiagaraStack::ScrollToNextMatch()
```

AST · строки 449–465

```
451 Объявляет — int NextMatchIndex = StackViewModel->GetCurrentFocusedEntryIndex() + 1;
452 Объявляет — TArray<UNiagaraStackViewModel::FSearchResult> CurrentSearchResults = StackViewModel->GetCurrentSearchResults();
453 Если (CurrentSearchResults.Num() != 0)
455   Если (NextMatchIndex >= CurrentSearchResults.Num())
457     Записывает в NextMatchIndex значение 0
460   Вызывает ExpandAllInPath(CurrentSearchResults[NextMatchIndex].EntryPath)
463 Вызывает AddSearchScrollOffset(1)
464 Возвращает FReply::Handled()
```

<a id="sym-401779"></a>

## SNiagaraStack::ScrollToPreviousMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 467 · function

```
FReply SNiagaraStack::ScrollToPreviousMatch()
```

AST · строки 467–486

```
469 Объявляет — const int PreviousMatchIndex = StackViewModel->GetCurrentFocusedEntryIndex() - 1;
470 Объявляет — TArray<UNiagaraStackViewModel::FSearchResult> CurrentSearchResults = StackViewModel->GetCurrentSearchResults();
471 Если (CurrentSearchResults.Num() != 0)
473   Если (PreviousMatchIndex >= 0)
475     Вызывает ExpandAllInPath(CurrentSearchResults[PreviousMatchIndex].EntryPath)
477   Иначе
479     Вызывает ExpandAllInPath(CurrentSearchResults.Last().EntryPath)
484 Вызывает AddSearchScrollOffset(-1)
485 Возвращает FReply::Handled()
```

<a id="sym-401780"></a>

## SNiagaraStack::AddSearchScrollOffset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 488 · function

```
void SNiagaraStack::AddSearchScrollOffset(int NumberOfSteps)
```

AST · строки 488–497

```
490 Если (StackViewModel->IsSearching() || StackViewModel->GetCurrentSearchResults().Num() == 0 || NumberOfSteps == 0)
492   Завершает вызов без значения
495 Вызывает StackViewModel->AddSearchScrollOffset(NumberOfSteps)
496 Вызывает ScrollFocusedEntryIntoView()
```

<a id="sym-401781"></a>

## SNiagaraStack::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 499 · function

```
TOptional<SSearchBox::FSearchResultData> SNiagaraStack::GetSearchResultData() const
```

AST · строки 499–506

```
501 Если (StackViewModel->GetCurrentSearchText().IsEmpty())
503   Возвращает TOptional<SSearchBox::FSearchResultData>()
505 Возвращает TOptional<SSearchBox::FSearchResultData>({ StackViewModel->GetCurrentSearchResults().Num(), StackViewModel->GetCurrentFocusedEntryIndex() + 1 })
```

<a id="sym-401782"></a>

## SNiagaraStack::GetIsSearching

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 508 · function

```
bool SNiagaraStack::GetIsSearching() const
```

Возвращает результат StackViewModel->IsSearching без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает StackViewModel->IsSearching()
```

<a id="sym-401783"></a>

## SNiagaraStack::IsEntryFocusedInSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 513 · function

```
bool SNiagaraStack::IsEntryFocusedInSearch(UNiagaraStackEntry * Entry) const
```

AST · строки 513–520

```
515 Если (StackViewModel && Entry && StackViewModel->GetCurrentFocusedEntry() == Entry)
517   Возвращает true
519 Возвращает false
```

<a id="sym-401784"></a>

## SNiagaraStack::SelectStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 522 · function

```
void SNiagaraStack::SelectStackEntry(UNiagaraStackEntry * StackEntry,FNiagaraStackEntrySelectionConfig Config)
```

AST · строки 522–550

```
524 Если (StackViewModel && StackEntry->IsFinalized() == false)
526   Если (Config.bScrollToAndExpand)
528     Объявляет — TArray<UNiagaraStackEntry*> StackEntryPath;
529     Вызывает StackViewModel->GetPathForEntry(StackEntry, StackEntryPath)
530     Вызывает ExpandAllInPath(StackEntryPath)
532     Вызывает StackTree->RequestScrollIntoView(StackEntry)
535   Если (Config.bSelectRow)
537     Вызывает StackTree->SetSelection(StackEntry, ESelectInfo::Type::Direct)
540   Если (Config.bPulse)
543     Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([StackEntry](double CurrentTime, float DeltaTime) { StackEntry->RequestPulse(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-401785"></a>

## SNiagaraStack::SelectStackEntry::__anon9ea9d1bc0102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 544 · function

```
SNiagaraStack::SelectStackEntry::__anon9ea9d1bc0102(double CurrentTime, float DeltaTime)
```

Лямбда AST · строки 544–547

```
543 Захват лямбды — [StackEntry]
545 Вызывает StackEntry->RequestPulse()
546 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-401786"></a>

## SNiagaraStack::ShowEmitterInContentBrowser

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 552 · function

```
void SNiagaraStack::ShowEmitterInContentBrowser(TWeakPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelWeak)
```

AST · строки 552–565

```
554 Объявляет — TSharedPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModel = EmitterHandleViewModelWeak.Pin();
555 Если (EmitterHandleViewModel.IsValid())
557   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
558   Объявляет — TArray<FAssetData> Assets;
559   Если (EmitterHandleViewModel->GetEmitterViewModel()->HasParentEmitter())
561     Вызывает Assets.Add(FAssetData(EmitterHandleViewModel->GetEmitterViewModel()->GetParentEmitter().Emitter))
562     Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
```

<a id="sym-401787"></a>

## CollapseEntriesRecursive

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 567 · function

```
void CollapseEntriesRecursive(TArray<UNiagaraStackEntry * > Entries)
```

AST · строки 567–580

```
569 Перебор — for (UNiagaraStackEntry* Entry : Entries)
571   Если (Entry->GetCanExpand())
573     Вызывает Entry->SetIsExpanded(false)
576   Объявляет — TArray<UNiagaraStackEntry*> Children;
577   Вызывает Entry->GetUnfilteredChildren(Children)
578   Вызывает CollapseEntriesRecursive(Children)
```

<a id="sym-401788"></a>

## SNiagaraStack::CollapseAll

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 582 · function

```
void SNiagaraStack::CollapseAll()
```

AST · строки 582–585

```
584 Вызывает CollapseEntriesRecursive(StackViewModel->GetRootEntryAsArray())
```

<a id="sym-401789"></a>

## SNiagaraStack::GetViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 587 · function

```
TSharedRef<SWidget> SNiagaraStack::GetViewOptionsMenu() const
```

AST · строки 587–662

```
589 Объявляет — FMenuBuilder MenuBuilder(false, nullptr);
591 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowOnlyModifiedLabel", "Show Only Modified Properties"), LOCTEXT("ShowOnlyModifiedToolTip", "Displays only properties that have been changes from their default."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { StackViewModel->SetShowOnlyModified(!StackViewModel->GetShowOnlyModified()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return StackViewModel->GetShowOnlyModified() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::Check)
601 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowAllAdvancedLabel", "Show All Advanced"), LOCTEXT("ShowAllAdvancedToolTip", "Forces all advanced items to be showing in the stack."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { StackViewModel->SetShowAllAdvanced(!StackViewModel->GetShowAllAdvanced()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return StackViewModel->GetShowAllAdvanced() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::Check)
611 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowParameterReadsLabel", "Show Parameter Reads"), LOCTEXT("ShowParameterReadsToolTip", "Whether or not to show the parameters that a module reads from."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { StackViewModel->SetShowLinkedInputs(!StackViewModel->GetShowLinkedInputs()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return StackViewModel->GetShowLinkedInputs() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::Check)
621 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowParameterWritesLabel", "Show Parameter Writes"), LOCTEXT("ShowParameterWritesToolTip", "Whether or not to show parameters that a module writes to."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { StackViewModel->SetShowOutputs(!StackViewModel->GetShowOutputs()); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return StackViewModel->GetShowOutputs() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::Check)
631 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowIssuesLabel", "Show Only Issues"), LOCTEXT("ShowIssuesToolTip", "Hides all modules except those that have unresolved issues. This action is only enabled when system and emitter nodes are selected in the graph, as it could potentially hide any selected modules."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { StackViewModel->SetShowOnlyIssues(!StackViewModel->GetShowOnlyIssues()); }), FCanExecuteAction::CreateLambda([this]() { if (UNiagaraStackEntry* RootEntry = StackViewModel->GetRootEntry()) { if (UNiagaraSystemSelectionViewModel* SelectionViewModel = RootEntry->GetSystemViewModel()->GetSelectionViewModel()) { // only allow the user to toggle this option when a system or emitter node is selected TArray<UNiagaraStackEntry*> SelectedEntries; SelectionViewModel->GetSelectedEntries(SelectedEntries); for (UNiagaraStackEntry* SelectedEntry : SelectedEntries) { if (!SelectedEntry->IsA<UNiagaraStackRoot>()) { return false; } } return SelectedEntries.Num() > 0; } } return false; }), FGetActionCheckState::CreateLambda([this]() { return StackViewModel->GetShowOnlyIssues() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; })), NAME_None, EUserInterfaceActionType::Check)
661 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-401790"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 596 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0202()
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [this]
596 Вызывает StackViewModel->SetShowOnlyModified(!StackViewModel->GetShowOnlyModified())
```

<a id="sym-401791"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 598 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0302()
```

Лямбда AST · строки 598–598

```
598 Захват лямбды — [this]
598 Возвращает StackViewModel->GetShowOnlyModified() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401792"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 606 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0402()
```

Лямбда AST · строки 606–606

```
606 Захват лямбды — [this]
606 Вызывает StackViewModel->SetShowAllAdvanced(!StackViewModel->GetShowAllAdvanced())
```

<a id="sym-401793"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0502

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 608 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0502()
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — [this]
608 Возвращает StackViewModel->GetShowAllAdvanced() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401794"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0602

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 616 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0602()
```

Лямбда AST · строки 616–616

```
616 Захват лямбды — [this]
616 Вызывает StackViewModel->SetShowLinkedInputs(!StackViewModel->GetShowLinkedInputs())
```

<a id="sym-401795"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0702

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 618 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0702()
```

Лямбда AST · строки 618–618

```
618 Захват лямбды — [this]
618 Возвращает StackViewModel->GetShowLinkedInputs() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401796"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0802

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 626 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0802()
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — [this]
626 Вызывает StackViewModel->SetShowOutputs(!StackViewModel->GetShowOutputs())
```

<a id="sym-401797"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0902

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 628 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0902()
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — [this]
628 Возвращает StackViewModel->GetShowOutputs() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401798"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0a02

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 636 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0a02()
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — [this]
636 Вызывает StackViewModel->SetShowOnlyIssues(!StackViewModel->GetShowOnlyIssues())
```

<a id="sym-401799"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0b02

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 638 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0b02()
```

Лямбда AST · строки 638–657

```
637 Захват лямбды — [this]
639 Если (UNiagaraStackEntry* RootEntry = StackViewModel->GetRootEntry())
641   Если (UNiagaraSystemSelectionViewModel* SelectionViewModel = RootEntry->GetSystemViewModel()->GetSelectionViewModel())
644     Объявляет — TArray<UNiagaraStackEntry*> SelectedEntries;
645     Вызывает SelectionViewModel->GetSelectedEntries(SelectedEntries)
646     Перебор — for (UNiagaraStackEntry* SelectedEntry : SelectedEntries)
648       Если (!SelectedEntry->IsA<UNiagaraStackRoot>())
650         Возвращает false
653     Возвращает SelectedEntries.Num() > 0
656 Возвращает false
```

<a id="sym-401800"></a>

## SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0c02

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 658 · function

```
SNiagaraStack::GetViewOptionsMenu::__anon9ea9d1bc0c02()
```

Лямбда AST · строки 658–658

```
658 Захват лямбды — [this]
658 Возвращает StackViewModel->GetShowOnlyIssues() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-401801"></a>

## SNiagaraStack::OnRowDragDetected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 664 · function

```
FReply SNiagaraStack::OnRowDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,UNiagaraStackEntry * InStackEntry)
```

AST · строки 664–673

```
666 Если (InStackEntry->CanDrag())
668   Объявляет — TArray<UNiagaraStackEntry*> DraggedEntries;
669   Вызывает DraggedEntries.Add(InStackEntry)
670   Возвращает FReply::Handled().BeginDragDrop(FNiagaraStackEditorWidgetsUtilities::ConstructDragDropOperationForStackEntries(DraggedEntries))
672 Возвращает FReply::Unhandled()
```

<a id="sym-401802"></a>

## SNiagaraStack::OnRowDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 675 · function

```
void SNiagaraStack::OnRowDragLeave(FDragDropEvent const & InDragDropEvent)
```

Передаёт управление FNiagaraStackEditorWidgetsUtilities::HandleDragLeave с аргументами InDragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 675–678

```
677 Вызывает FNiagaraStackEditorWidgetsUtilities::HandleDragLeave(InDragDropEvent)
```

<a id="sym-401803"></a>

## SNiagaraStack::OnRowCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 680 · function

```
TOptional<EItemDropZone> SNiagaraStack::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

Возвращает результат FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry с аргументами InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает FNiagaraStackEditorWidgetsUtilities::RequestDropForStackEntry(InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::None)
```

<a id="sym-401804"></a>

## SNiagaraStack::OnRowAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 685 · function

```
FReply SNiagaraStack::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

AST · строки 685–689

```
687 Объявляет — bool bHandled = FNiagaraStackEditorWidgetsUtilities::HandleDropForStackEntry(InDragDropEvent, InDropZone, InTargetEntry, UNiagaraStackEntry::EDropOptions::None);
688 Возвращает bHandled ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-401805"></a>

## SNiagaraStack::OnStackSearchComplete

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 691 · function

```
void SNiagaraStack::OnStackSearchComplete(const FNiagaraStackSearchConfig & SearchConfig)
```

AST · строки 691–699

```
693 Вызывает ExpandSearchResults()
695 Если (SearchConfig.bScrollToResult)
697   Вызывает ScrollFocusedEntryIntoView()
```

<a id="sym-401806"></a>

## SNiagaraStack::ExpandSearchResults

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 701 · function

```
void SNiagaraStack::ExpandSearchResults()
```

AST · строки 701–709

```
703 Перебор — for (auto SearchResult : StackViewModel->GetCurrentSearchResults())
705   Вызывает ExpandAllInPath(SearchResult.EntryPath)
708 Записывает в bSynchronizeExpansionPending значение true
```

<a id="sym-401807"></a>

## SNiagaraStack::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 711 · function

```
void SNiagaraStack::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 711–725

```
713 Если (CommitInfo == ETextCommit::OnEnter)
715   Объявляет — bool bIsShiftDown = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
716   Если (bIsShiftDown)
718     Вызывает AddSearchScrollOffset(-1)
720   Иначе
722     Вызывает AddSearchScrollOffset(+1)
```

<a id="sym-401808"></a>

## SNiagaraStack::OnSearchBoxSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 727 · function

```
void SNiagaraStack::OnSearchBoxSearch(SSearchBox::SearchDirection Direction)
```

AST · строки 727–737

```
729 Если (Direction == SSearchBox::Next)
731   Вызывает ScrollToNextMatch()
733 Иначе
733   Если (Direction == SSearchBox::Previous)
735     Вызывает ScrollToPreviousMatch()
```

<a id="sym-401809"></a>

## SNiagaraStack::GetTextColorForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 739 · function

```
FSlateColor SNiagaraStack::GetTextColorForItem(UNiagaraStackEntry * Item) const
```

AST · строки 739–746

```
741 Если (IsEntryFocusedInSearch(Item))
743   Возвращает FSlateColor(FLinearColor(FColor::Orange))
745 Возвращает FSlateColor::UseForeground()
```

<a id="sym-401810"></a>

## SNiagaraStack::ScrollFocusedEntryIntoView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 748 · function

```
void SNiagaraStack::ScrollFocusedEntryIntoView()
```

AST · строки 748–751

```
750 Вызывает StackTree->RequestScrollIntoView(StackViewModel->GetCurrentFocusedEntry())
```

<a id="sym-401811"></a>

## SNiagaraStack::OnGenerateRowForStackItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 753 · function

```
TSharedRef<ITableRow> SNiagaraStack::OnGenerateRowForStackItem(UNiagaraStackEntry * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 753–759

```
755 Объявляет — TSharedRef<SNiagaraStackTableRow> Container = ConstructContainerForItem(Item);
756 Объявляет — FRowWidgets RowWidgets = ConstructNameAndValueWidgetsForItem(Item, Container);
757 Вызывает Container->SetNameAndValueContent(RowWidgets.NameWidget, RowWidgets.ValueWidget)
758 Возвращает Container
```

<a id="sym-401812"></a>

## SNiagaraStack::OnGenerateRowForTopLevelObject

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 761 · function

```
TSharedRef<ITableRow> SNiagaraStack::OnGenerateRowForTopLevelObject(TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 761–803

```
763 Объявляет — TSharedPtr<SWidget> Content;
764 Если (Item->SystemViewModel.IsValid())
766   Записывает в Content значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) .BorderBackgroundColor(FStyleColors::Panel) [ SNew(SHorizontalBox) // System name + SHorizontalBox::Slot() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.ConstantTextBlockStyle") .Text(Item->SystemViewModel.ToSharedRef(), &FNiagaraSystemViewModel::GetDisplayName) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ SNew(SNiagaraStackHeaderButtons, Item->RootEntry.Get(), StackViewModel) .IssueIconVisibility(this, &SNiagaraStack::GetIssueIconVisibility) .OnCycleThroughIssues(this, &SNiagaraStack::OnCycleThroughIssues) .ParentStack(SharedThis(this)) ] ]
791 Иначе
791   Если (Item->EmitterHandleViewModel.IsValid())
793     Записывает в Content значение SNew(SNiagaraStackEmitterHeader, Item->EmitterHandleViewModel.ToSharedRef(), Item->RootEntry.Get(), StackViewModel) .IssueIconVisibility(this, &SNiagaraStack::GetIssueIconVisibility) .OnCycleThroughIssues(this, &SNiagaraStack::OnCycleThroughIssues) .ParentStack(SharedThis(this))
799 Возвращает SNew(STableRow<TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel>>, OwnerTable) [ Content.ToSharedRef() ]
```

<a id="sym-401813"></a>

## SNiagaraStack::GenerateStackMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 805 · function

```
TSharedPtr<SWidget> SNiagaraStack::GenerateStackMenu(TWeakPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModelWeak)
```

AST · строки 805–854

```
807 Объявляет — TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModel = TopLevelViewModelWeak.Pin();
808 Если (TopLevelViewModel.IsValid())
810   Объявляет — TSharedPtr<FUICommandList> GraphCommandList = TopLevelViewModel->RootEntry->GetSystemViewModel()->GetOverviewGraphViewModel()->GetCommands();
811   Объявляет — FMenuBuilder MenuBuilder(true, GraphCommandList);
813   Вызывает FNiagaraEditorUtilities::AddEmitterContextMenuActions(MenuBuilder, TopLevelViewModel->EmitterHandleViewModel)
816   Вызывает MenuBuilder.BeginSection("EmitterEditSection", LOCTEXT("Edit", "Edit"))
818   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
819   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
820   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
821   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
823   Вызывает MenuBuilder.EndSection()
825   Вызывает MenuBuilder.BeginSection("StackActions", LOCTEXT("StackActions", "Stack Actions"))
827   Если (StackViewModel->HasDismissedStackIssues())
829     Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("UndismissIssues", "Undismiss All Stack Issues"), LOCTEXT("ShowAssetInContentBrowserToolTip", "Undismiss all issues that were previously dismissed for this stack, if any"), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(StackViewModel, &UNiagaraStackViewModel::UndismissAllIssues)))
836   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseStack", "Collapse All"), LOCTEXT("CollapseStackToolTip", "Collapses every row in the stack."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStack::CollapseAll)))
842   Объявляет — TSharedPtr<FUICommandInfo> CollapseToHeadersCommand = FNiagaraEditorModule::Get().Commands().CollapseStackToHeaders;
843   Вызывает MenuBuilder.AddMenuEntry( CollapseToHeadersCommand->GetLabel(), CollapseToHeadersCommand->GetDescription(), FSlateIcon(), FUIAction(FExecuteAction::CreateUObject(StackViewModel, &UNiagaraStackViewModel::CollapseToHeaders)))
849   Вызывает MenuBuilder.EndSection()
851   Возвращает MenuBuilder.MakeWidget()
853 Возвращает SNullWidget::NullWidget
```

<a id="sym-401814"></a>

## SNiagaraStack::ConstructContainerForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 856 · function

```
TSharedRef<SNiagaraStackTableRow> SNiagaraStack::ConstructContainerForItem(UNiagaraStackEntry * Item)
```

AST · строки 856–935

```
858 Объявляет — float LeftContentPadding = 0;
859 Объявляет — float RightContentPadding = 0;
860 Объявляет — float ItemContentVerticalPadding = 1;
861 Объявляет — FMargin ContentPadding(LeftContentPadding, 0, RightContentPadding, 0);
862 Объявляет — FSlateColor IndicatorColor = FLinearColor::Transparent;
863 Объявляет — bool bIsCategoryIconHighlighted = false;
864 Объявляет — bool bShowExecutionCategoryIcon = false;
865 Объявляет — const FTableRowStyle* TableRowStyle = nullptr;
866 Выбор ветви — switch (Item->GetStackRowStyle())
868   Ветка UNiagaraStackEntry::EStackRowStyle::GroupHeader
869     Записывает в ContentPadding значение FMargin(LeftContentPadding, 3, 0, 3)
870     Записывает в bIsCategoryIconHighlighted значение true
871     Записывает в bShowExecutionCategoryIcon значение true
872     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemHeader")
873     Выходит из ближайшего цикла или switch — break;
874   Ветка UNiagaraStackEntry::EStackRowStyle::ItemHeader
875     Записывает в ContentPadding значение FMargin(LeftContentPadding, 2, 2, 2)
876     Записывает в bShowExecutionCategoryIcon значение true
877     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemHeader")
878     Выходит из ближайшего цикла или switch — break;
879   Ветка UNiagaraStackEntry::EStackRowStyle::ItemContent
880     Записывает в ContentPadding значение FMargin(LeftContentPadding, ItemContentVerticalPadding, RightContentPadding, ItemContentVerticalPadding)
881     Выходит из ближайшего цикла или switch — break;
882   Ветка UNiagaraStackEntry::EStackRowStyle::ItemContentAdvanced
883     Записывает в ContentPadding значение FMargin(LeftContentPadding, ItemContentVerticalPadding, RightContentPadding, ItemContentVerticalPadding)
884     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemContentAdvanced")
885     Выходит из ближайшего цикла или switch — break;
886   Ветка UNiagaraStackEntry::EStackRowStyle::ItemContentNote
887     Записывает в ContentPadding значение FMargin(LeftContentPadding, ItemContentVerticalPadding, RightContentPadding, ItemContentVerticalPadding)
888     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemContentNote")
889     Выходит из ближайшего цикла или switch — break;
890   Ветка UNiagaraStackEntry::EStackRowStyle::ItemCategory
891     Записывает в ContentPadding значение FMargin(LeftContentPadding, ItemContentVerticalPadding, RightContentPadding, ItemContentVerticalPadding)
892     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemHeader")
893     Выходит из ближайшего цикла или switch — break;
894   Ветка UNiagaraStackEntry::EStackRowStyle::StackIssue
895     Выбор ветви — switch (Item->GetIssueSeverity())
897       Ветка EStackIssueSeverity::Error
898         Записывает в IndicatorColor значение FStyleColors::Error
899         Выходит из ближайшего цикла или switch — break;
900       Ветка EStackIssueSeverity::Warning
901         Записывает в IndicatorColor значение FStyleColors::Warning
902         Выходит из ближайшего цикла или switch — break;
903       Ветка EStackIssueSeverity::Info
904         Записывает в IndicatorColor значение FStyleColors::Foreground
905         Выходит из ближайшего цикла или switch — break;
906       Ветка default
907         Вызывает checkf(false, TEXT("Issue severity not set for stack issue."))
909     Записывает в ContentPadding значение FMargin(LeftContentPadding, ItemContentVerticalPadding, RightContentPadding, ItemContentVerticalPadding)
910     Выходит из ближайшего цикла или switch — break;
911   Ветка UNiagaraStackEntry::EStackRowStyle::Spacer
912     Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.Spacer")
915 Если (TableRowStyle == nullptr)
917   Записывает в TableRowStyle значение &FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTableRowStyle>("NiagaraEditor.Stack.TableViewRow.ItemContent")
920 Возвращает SNew(SNiagaraStackTableRow, StackViewModel, Item, StackCommandContext.ToSharedRef(), StackTree.ToSharedRef()) .Style(TableRowStyle) .ContentPadding(ContentPadding) .IndicatorColor(IndicatorColor) .IsCategoryIconHighlighted(bIsCategoryIconHighlighted) .ShowExecutionCategoryIcon(bShowExecutionCategoryIcon) .NameColumnWidth(this, &SNiagaraStack::GetNameColumnWidth) .OnNameColumnWidthChanged(this, &SNiagaraStack::OnNameColumnWidthChanged) .ValueColumnWidth(this, &SNiagaraStack::GetContentColumnWidth) .OnValueColumnWidthChanged(this, &SNiagaraStack::OnContentColumnWidthChanged) .OnDragDetected(this, &SNiagaraStack::OnRowDragDetected, Item) .OnDragLeave(this, &SNiagaraStack::OnRowDragLeave) .OnCanAcceptDrop(this, &SNiagaraStack::OnRowCanAcceptDrop) .OnAcceptDrop(this, &SNiagaraStack::OnRowAcceptDrop) .IssueIconVisibility(this, &SNiagaraStack::GetIssueIconVisibility)
```

<a id="sym-401815"></a>

## SNiagaraStack::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 938 · function

```
FReply SNiagaraStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 938–945

```
940 Если (StackCommandContext->ProcessCommandBindings(InKeyEvent))
942   Возвращает FReply::Handled()
944 Возвращает SCompoundWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-401816"></a>

## SNiagaraStack::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 947 · function

```
void SNiagaraStack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 947–960

```
950 Если (StackViewModel)
952   Вызывает StackViewModel->Tick()
954 Если (bSynchronizeExpansionPending)
956   Вызывает SynchronizeTreeExpansion()
959 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-401817"></a>

## SNiagaraStack::ConstructNameAndValueWidgetsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 963 · function

```
SNiagaraStack::FRowWidgets SNiagaraStack::ConstructNameAndValueWidgetsForItem(UNiagaraStackEntry * Item,TSharedRef<SNiagaraStackTableRow> Container)
```

AST · строки 963–1253

```
965 Если (Item->IsA<UNiagaraStackItemGroup>())
967   Объявляет — TSharedRef<SWidget> GroupWidget = SNew(SNiagaraStackItemGroup, *CastChecked<UNiagaraStackItemGroup>(Item), StackViewModel);
968   Если (Item->IsA<UNiagaraStackSimulationStageGroup>())
970     Вызывает Container->AddFillRowContextMenuHandler(SNiagaraStackTableRow::FOnFillRowContextMenu::CreateStatic( &FNiagaraStackEditorWidgetsUtilities::AddStackSimulationStageGroupContextMenuActions, CastChecked<UNiagaraStackSimulationStageGroup>(Item), GroupWidget))
973   Возвращает FRowWidgets(GroupWidget)
975 Иначе
975   Если (Item->IsA<UNiagaraStackModuleItem>())
977     Объявляет — TSharedRef<SNiagaraStackModuleItem> ModuleItemWidget = SNew(SNiagaraStackModuleItem, *CastChecked<UNiagaraStackModuleItem>(Item), StackViewModel);
978     Вызывает Container->AddFillRowContextMenuHandler(SNiagaraStackTableRow::FOnFillRowContextMenu::CreateSP(ModuleItemWidget, &SNiagaraStackModuleItem::FillRowContextMenu))
979     Возвращает FRowWidgets(ModuleItemWidget)
981   Иначе
981     Если (Item->IsA<UNiagaraStackFunctionInput>())
983       Объявляет — UNiagaraStackFunctionInput* FunctionInput = CastChecked<UNiagaraStackFunctionInput>(Item);
985       Объявляет — TSharedRef<SNiagaraStackFunctionInputName> FunctionInputNameWidget = SNew(SNiagaraStackFunctionInputName, FunctionInput, StackViewModel) .IsSelected(Container, &SNiagaraStackTableRow::IsSelected);
989       Вызывает FunctionInputNameWidget->OnRequestReconstructRow().AddSP(this, &SNiagaraStack::ReconstructNameAndValueWidgetsForItem, Item)
991       Объявляет — bool bShowInlineDynamicInput = GbEnableExperimentalInlineDynamicInputs && FunctionInput->GetValueMode() == UNiagaraStackFunctionInput::EValueMode::Dynamic && FunctionInput->GetInlineDisplayMode() != ENiagaraStackEntryInlineDisplayMode::None;
995       Объявляет — TSharedPtr<SWidget> FunctionInputValueWidget = nullptr;
996       Если (bShowInlineDynamicInput)
998         Записывает в FunctionInputValueWidget значение SNew(SNiagaraStackInlineDynamicInput, FunctionInput)
1000       Иначе
1002         Записывает в FunctionInputValueWidget значение SNew(SNiagaraStackFunctionInputValue, FunctionInput)
1005       Вызывает Container->AddFillRowContextMenuHandler(SNiagaraStackTableRow::FOnFillRowContextMenu::CreateSP(FunctionInputNameWidget, &SNiagaraStackFunctionInputName::FillRowContextMenu))
1006       Если (bShowInlineDynamicInput && (FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHorizontal || FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphVertical || FunctionInput->GetInlineDisplayMode() == ENiagaraStackEntryInlineDisplayMode::GraphHybrid))
1011         Возвращает FRowWidgets( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ FunctionInputNameWidget ] + SVerticalBox::Slot() .AutoHeight() [ FunctionInputValueWidget.ToSharedRef() ])
1024       Иначе
1026         Возвращает FRowWidgets(FunctionInputNameWidget, FunctionInputValueWidget.ToSharedRef())
1029     Иначе
1029       Если (Item->IsA<UNiagaraStackErrorItem>())
1031         Возвращает FRowWidgets(SNew(SNiagaraStackErrorItem, CastChecked<UNiagaraStackErrorItem>(Item), StackViewModel))
1033       Иначе
1033         Если (Item->IsA<UNiagaraStackErrorItemLongDescription>())
1035           Вызывает Container->SetOverrideNameAlignment(EHorizontalAlignment::HAlign_Fill, EVerticalAlignment::VAlign_Center)
1036           Возвращает FRowWidgets(SNew(STextBlock) .TextStyle(FNiagaraEditorStyle::Get(), "NiagaraEditor.ParameterText") .ToolTipText_UObject(Item, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(Item, &UNiagaraStackEntry::GetDisplayName) .ColorAndOpacity(this, &SNiagaraStack::GetTextColorForItem, Item) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .AutoWrapText(true))
1044         Иначе
1044           Если (Item->IsA<UNiagaraStackErrorItemFix>())
1046             Возвращает FRowWidgets(SNew(SNiagaraStackErrorItemFix, CastChecked<UNiagaraStackErrorItemFix>(Item), StackViewModel))
1048           Иначе
1048             Если (UNiagaraStackNote* StackNote = Cast<UNiagaraStackNote>(Item))
1050               Объявляет — TSharedRef<SNiagaraStackNote> ContentWidget = SNew(SNiagaraStackNote, *StackNote) .bShowEditTextButtons(Container, &SNiagaraStackTableRow::IsHovered);
1053               Вызывает Container->AddFillRowContextMenuHandler(SNiagaraStackTableRow::FOnFillRowContextMenu::CreateSP(ContentWidget, &SNiagaraStackNote::FillRowContextMenu))
1054               Возвращает FRowWidgets(ContentWidget)
1056             Иначе
1056               Если (Item->IsA<UNiagaraStackItemFooter>())
1058                 Объявляет — UNiagaraStackItemFooter* ItemExpander = CastChecked<UNiagaraStackItemFooter>(Item);
1059                 Возвращает FRowWidgets(SNew(SNiagaraStackItemFooter, *ItemExpander))
1061               Иначе
1061                 Если (Item->IsA<UNiagaraStackCategory>())
1063                   Вызывает Container->SetOverrideNameAlignment(HAlign_Left, VAlign_Center)
1064                   Возвращает FRowWidgets(SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ParameterText") .ToolTipText_UObject(Item, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(Item, &UNiagaraStackEntry::GetDisplayName) .ColorAndOpacity(this, &SNiagaraStack::GetTextColorForItem, Item) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetOwnerIsEnabled), SNullWidget::NullWidget)
1073                 Иначе
1073                   Если (Item->IsA<UNiagaraStackModuleItemOutput>())
1075                     Объявляет — UNiagaraStackModuleItemOutput* ModuleItemOutput = CastChecked<UNiagaraStackModuleItemOutput>(Item);
1076                     Возвращает FRowWidgets( SNew(SNiagaraParameterName) .ReadOnlyTextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemText") .ToolTipText_UObject(Item, &UNiagaraStackEntry::GetTooltipText) .ParameterName(ModuleItemOutput->GetOutputParameterHandle().GetParameterHandleString()) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetOwnerIsEnabled) .IsReadOnly(true) )
1086                   Иначе
1086                     Если (Item->IsA<UNiagaraStackValueCollection>())
1088                       Объявляет — UNiagaraStackValueCollection* InputCollection = CastChecked<UNiagaraStackValueCollection>(Item);
1089                       Возвращает FRowWidgets(SNew(SNiagaraStackValueCollection, InputCollection))
1091                     Иначе
1091                       Если (Item->IsA<UNiagaraStackScriptHierarchyRoot>())
1093                         Объявляет — UNiagaraStackScriptHierarchyRoot* ModuleHierarchyRoot = CastChecked<UNiagaraStackScriptHierarchyRoot>(Item);
1094                         Возвращает FRowWidgets(SNew(SNiagaraStackScriptHierarchyRoot, ModuleHierarchyRoot))
1096                       Иначе
1096                         Если (Item->IsA<UNiagaraStackModuleItemOutputCollection>() || Item->IsA<UNiagaraStackModuleItemLinkedInputCollection>())
1099                           Возвращает FRowWidgets( SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.ItemText") .ToolTipText_UObject(Item, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(Item, &UNiagaraStackEntry::GetDisplayName) .ColorAndOpacity(this, &SNiagaraStack::GetTextColorForItem, Item) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetOwnerIsEnabled), SNullWidget::NullWidget)
1109                         Иначе
1109                           Если (Item->IsA<UNiagaraStackPropertyRow>())
1111                             Объявляет — UNiagaraStackPropertyRow* PropertyRow = CastChecked<UNiagaraStackPropertyRow>(Item);
1112                             Объявляет — FNodeWidgets PropertyRowWidgets = PropertyRow->GetDetailTreeNode()->CreateNodeWidgets();
1114                             Объявляет — TAttribute<bool> IsEnabled;
1115                             Вызывает IsEnabled.BindUObject(Item, &UNiagaraStackEntry::GetIsEnabledAndOwnerIsEnabled)
1117                             Вызывает Container->AddFillRowContextMenuHandler(FNiagaraStackPropertyRowUtilities::CreateOnFillRowContextMenu(*PropertyRow, PropertyRowWidgets.Actions))
1119                             Если (PropertyRowWidgets.WholeRowWidget.IsValid())
1121                               Вызывает Container->SetOverrideNameWidth(PropertyRowWidgets.WholeRowWidgetLayoutData.MinWidth, PropertyRowWidgets.WholeRowWidgetLayoutData.MaxWidth)
1122                               Вызывает Container->SetOverrideNameAlignment(PropertyRowWidgets.WholeRowWidgetLayoutData.HorizontalAlignment, PropertyRowWidgets.WholeRowWidgetLayoutData.VerticalAlignment)
1123                               Вызывает PropertyRowWidgets.WholeRowWidget->SetEnabled(IsEnabled)
1124                               Объявляет — TSharedRef<SHorizontalBox> RowBox = SNew(SHorizontalBox);
1125                               Если (PropertyRowWidgets.EditConditionWidget.IsValid())
1127                                 Операция — RowBox->AddSlot() .AutoWidth() .Padding(0, 0, 3, 0) [ PropertyRowWidgets.EditConditionWidget.ToSharedRef() ]
1134                               Операция — RowBox->AddSlot() [ PropertyRowWidgets.WholeRowWidget.ToSharedRef() ]
1140                               Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle();
1141                               Если (PropertyHandle.IsValid() && !(PropertyHandle->IsResetToDefaultCustomized() || PropertyHandle->HasMetaData(TEXT("NoResetToDefault"))))
1143                                 Операция — RowBox->AddSlot() .AutoWidth() .Padding(3, 0, 0, 0) [ SNew(SResetToDefaultPropertyEditor, PropertyHandle) ]
1151                               Возвращает FRowWidgets(RowBox)
1153                             Иначе
1155                               Объявляет — TSharedPtr<const FNiagaraStackObjectPropertyCustomization> Customization = PropertyRow->GetCustomization();
1156                               Если (Customization)
1158                                 Объявляет — TOptional<TSharedPtr<SWidget>> CustomizedNameWidget = Customization->GenerateNameWidget(PropertyRow);
1160                                 Если (CustomizedNameWidget.IsSet())
1162                                   Записывает в PropertyRowWidgets.NameWidget значение CustomizedNameWidget.GetValue()
1166                               Вызывает Container->SetOverrideNameWidth(PropertyRowWidgets.NameWidgetLayoutData.MinWidth, PropertyRowWidgets.NameWidgetLayoutData.MaxWidth)
1167                               Вызывает Container->SetOverrideValueWidth(PropertyRowWidgets.ValueWidgetLayoutData.MinWidth, PropertyRowWidgets.ValueWidgetLayoutData.MaxWidth)
1168                               Вызывает Container->SetOverrideNameAlignment(HAlign_Left, VAlign_Center)
1169                               Вызывает PropertyRowWidgets.NameWidget->SetEnabled(IsEnabled)
1170                               Вызывает PropertyRowWidgets.ValueWidget->SetEnabled(IsEnabled)
1173                               Объявляет — TSharedPtr<SWidget> NameWidget;
1174                               Если (PropertyRowWidgets.EditConditionWidget.IsValid())
1176                                 Записывает в NameWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 3, 0) [ PropertyRowWidgets.EditConditionWidget.ToSharedRef() ] + SHorizontalBox::Slot() [ PropertyRowWidgets.NameWidget.ToSharedRef() ]
1188                               Иначе
1190                                 Записывает в NameWidget значение PropertyRowWidgets.NameWidget
1193                               Объявляет — TSharedRef<SHorizontalBox> ValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) [ PropertyRowWidgets.ValueWidget.ToSharedRef() ];
1201                               Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = PropertyRow->GetDetailTreeNode()->CreatePropertyHandle();
1202                               Если (PropertyHandle.IsValid() && !(PropertyHandle->IsResetToDefaultCustomized() || PropertyHandle->HasMetaData(TEXT("NoResetToDefault"))))
1204                                 Операция — ValueWidget->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3, 0, 0, 0) [ SNew(SResetToDefaultPropertyEditor, PropertyHandle) ]
1213                               Возвращает FRowWidgets(NameWidget.ToSharedRef(), ValueWidget)
1216                           Иначе
1216                             Если (Item->IsA<UNiagaraStackItem>())
1218                               Объявляет — UNiagaraStackItem* StackItem = CastChecked<UNiagaraStackItem>(Item);
1219                               Возвращает FRowWidgets(SNew(SNiagaraStackItem, *StackItem, StackViewModel))
1221                             Иначе
1221                               Если (Item->IsA<UNiagaraStackItemTextContent>())
1223                                 Вызывает Container->SetContentPadding(FMargin(5))
1224                                 Объявляет — UNiagaraStackItemTextContent* ItemTextContent = CastChecked<UNiagaraStackItemTextContent>(Item);
1225                                 Возвращает FRowWidgets(SNew(STextBlock) .TextStyle(FNiagaraEditorWidgetsStyle::Get(), "NiagaraEditor.Stack.TextContentText") .Text(ItemTextContent->GetDisplayName()) .AutoWrapText(true) .Justification(ETextJustify::Center))
1231                               Иначе
1231                                 Если (Item->IsA<UNiagaraStackSummaryCategory>())
1233                                   Вызывает Container->SetOverrideNameAlignment(HAlign_Left, VAlign_Center)
1234                                   Возвращает FRowWidgets(SNew(STextBlock) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle")) .ToolTipText_UObject(Item, &UNiagaraStackEntry::GetTooltipText) .Text_UObject(Item, &UNiagaraStackEntry::GetDisplayName) .ColorAndOpacity(this, &SNiagaraStack::GetTextColorForItem, Item) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .IsEnabled_UObject(Item, &UNiagaraStackEntry::GetOwnerIsEnabled), SNullWidget::NullWidget)
1243                                 Иначе
1243                                   Если (Item->IsA<UNiagaraStackSpacer>())
1245                                     Объявляет — UNiagaraStackSpacer* Spacer = CastChecked<UNiagaraStackSpacer>(Item);
1246                                     Возвращает FRowWidgets(SNew(SBox) .HeightOverride(Spacer->GetSpacerHeight()))
1249                                   Иначе
1251                                     Возвращает FRowWidgets(SNullWidget::NullWidget)
```

<a id="sym-401818"></a>

## SNiagaraStack::ReconstructNameAndValueWidgetsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1255 · function

```
void SNiagaraStack::ReconstructNameAndValueWidgetsForItem(UNiagaraStackEntry * Item)
```

AST · строки 1255–1265

```
1257 Объявляет — TSharedPtr<ITableRow> TableRow = StackTree->WidgetFromItem(Item);
1258 Если (TableRow.IsValid())
1260   Объявляет — TSharedRef<SNiagaraStackTableRow> Container = StaticCastSharedRef<SNiagaraStackTableRow>(TableRow.ToSharedRef());
1261   Вызывает Container->Reset()
1262   Объявляет — FRowWidgets RowWidgets = ConstructNameAndValueWidgetsForItem(Item, Container);
1263   Вызывает Container->SetNameAndValueContent(RowWidgets.NameWidget, RowWidgets.ValueWidget)
```

<a id="sym-401819"></a>

## SNiagaraStack::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1267 · function

```
void SNiagaraStack::OnGetChildren(UNiagaraStackEntry * Item,TArray<UNiagaraStackEntry * > & Children)
```

Передаёт управление Item->GetFilteredChildren с аргументами Children. Сам вызов записан как отдельная инструкция.

AST · строки 1267–1270

```
1269 Вызывает Item->GetFilteredChildren(Children)
```

<a id="sym-401820"></a>

## SNiagaraStack::StackTreeScrolled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1272 · function

```
void SNiagaraStack::StackTreeScrolled(double ScrollValue)
```

Передаёт управление StackViewModel->SetLastScrollPosition с аргументами ScrollValue. Сам вызов записан как отдельная инструкция.

AST · строки 1272–1275

```
1274 Вызывает StackViewModel->SetLastScrollPosition(ScrollValue)
```

<a id="sym-401821"></a>

## SNiagaraStack::StackTreeSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1277 · function

```
void SNiagaraStack::StackTreeSelectionChanged(UNiagaraStackEntry * InNewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 1277–1282

```
1279 Объявляет — TArray<UNiagaraStackEntry*> SelectedStackEntries;
1280 Вызывает StackTree->GetSelectedItems(SelectedStackEntries)
1281 Вызывает StackCommandContext->SetSelectedEntries(SelectedStackEntries)
```

<a id="sym-401822"></a>

## SNiagaraStack::GetNameColumnWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1284 · function

```
float SNiagaraStack::GetNameColumnWidth() const
```

AST · строки 1284–1287

```
1286 Возвращает NameColumnWidth
```

<a id="sym-401823"></a>

## SNiagaraStack::GetContentColumnWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1289 · function

```
float SNiagaraStack::GetContentColumnWidth() const
```

AST · строки 1289–1292

```
1291 Возвращает ContentColumnWidth
```

<a id="sym-401824"></a>

## SNiagaraStack::OnNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1294 · function

```
void SNiagaraStack::OnNameColumnWidthChanged(float Width)
```

Выполняет присваивание NameColumnWidth из Width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1294–1297

```
1296 Записывает в NameColumnWidth значение Width
```

<a id="sym-401825"></a>

## SNiagaraStack::OnContentColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1299 · function

```
void SNiagaraStack::OnContentColumnWidthChanged(float Width)
```

Выполняет присваивание ContentColumnWidth из Width. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1299–1302

```
1301 Записывает в ContentColumnWidth значение Width
```

<a id="sym-401826"></a>

## SNiagaraStack::OnStackExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1304 · function

```
void SNiagaraStack::OnStackExpansionChanged()
```

Выполняет присваивание bSynchronizeExpansionPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1304–1307

```
1306 Записывает в bSynchronizeExpansionPending значение true
```

<a id="sym-401827"></a>

## SNiagaraStack::StackStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1309 · function

```
void SNiagaraStack::StackStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 1309–1314

```
1311 Записывает в bSynchronizeExpansionPending значение true
1312 Вызывает StackTree->RequestTreeRefresh()
1313 Вызывает HeaderList->RequestListRefresh()
```

<a id="sym-401828"></a>

## SNiagaraStack::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1316 · function

```
EVisibility SNiagaraStack::GetIssueIconVisibility() const
```

AST · строки 1316–1319

```
1318 Возвращает StackViewModel->HasIssues() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-401829"></a>

## SNiagaraStack::OnCycleThroughSystemIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1321 · function

```
FReply SNiagaraStack::OnCycleThroughSystemIssues(TSharedPtr<FNiagaraSystemViewModel> SystemViewModel)
```

AST · строки 1321–1332

```
1323 Объявляет — UNiagaraStackEntry* RootEntry = SystemViewModel->GetSystemStackViewModel()->GetRootEntry();
1324 Если (RootEntry != nullptr)
1326   Объявляет — TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModel = StackViewModel->GetTopLevelViewModelForEntry(*RootEntry);
1327   Вызывает StackViewModel->OnCycleThroughIssues(TopLevelViewModel)
1328   Вызывает OnCycleThroughIssues()
1331 Возвращает FReply::Handled()
```

<a id="sym-401830"></a>

## SNiagaraStack::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1334 · function

```
void SNiagaraStack::OnCycleThroughIssues()
```

AST · строки 1334–1346

```
1336 Объявляет — UNiagaraStackEntry* StackEntry = StackViewModel->GetCurrentFocusedIssue();
1338 Объявляет — TArray<UNiagaraStackEntry*> EntryPath;
1339 Вызывает StackViewModel->GetPathForEntry(StackEntry, EntryPath)
1340 Вызывает EntryPath.Add(StackEntry)
1342 Вызывает ExpandAllInPath(EntryPath)
1343 Вызывает SynchronizeTreeExpansion()
1345 Вызывает StackTree->RequestScrollIntoView(StackEntry)
```

<a id="sym-401831"></a>

## SNiagaraStack::GetViewOptionsBadgeIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.cpp, строка 1348 · function

```
const FSlateBrush * SNiagaraStack::GetViewOptionsBadgeIcon() const
```

AST · строки 1348–1356

```
1351 Объявляет — bool bHasBadge = (StackViewModel->GetShowOnlyModified() || StackViewModel->GetShowOnlyIssues() || StackViewModel->GetShowAllAdvanced() || StackViewModel->GetShowLinkedInputs() || StackViewModel->GetShowOutputs());
1355 Возвращает bHasBadge ? FAppStyle::Get().GetBrush("Icons.BadgeModified") : nullptr
```

<a id="sym-401832"></a>

## SNiagaraStack::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 24 · function

```
SNiagaraStack::SLATE_BEGIN_ARGS(SNiagaraStack)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-401833"></a>

## SNiagaraStack::SLATE_END_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 27 · prototype

```
SNiagaraStack::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-401834"></a>

## SNiagaraStack::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 29 · prototype

```
void SNiagaraStack::Construct(const FArguments & InArgs,UNiagaraStackViewModel * InStackViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401772)

<a id="sym-401835"></a>

## SNiagaraStack::GenerateStackMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 31 · prototype

```
TSharedPtr<SWidget> SNiagaraStack::GenerateStackMenu(TWeakPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModelWeak)
```

[Разбор связанной реализации](symbols-0402.md#sym-401813)

<a id="sym-401836"></a>

## SNiagaraStack::FRowWidgets::FRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 36 · function

```
SNiagaraStack::FRowWidgets::FRowWidgets(TSharedRef<SWidget> InNameWidget,TSharedRef<SWidget> InValueWidget)
```

AST · строки 36–40

```
37 Инициализирует — : NameWidget(InNameWidget) , ValueWidget(InValueWidget)
39 Пустое тело функции.
```

<a id="sym-401837"></a>

## SNiagaraStack::FRowWidgets::FRowWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 42 · function

```
SNiagaraStack::FRowWidgets::FRowWidgets(TSharedRef<SWidget> InWholeRowWidget)
```

AST · строки 42–45

```
43 Инициализирует — : NameWidget(InWholeRowWidget)
44 Пустое тело функции.
```

<a id="sym-401838"></a>

## SNiagaraStack::SynchronizeTreeExpansion

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 51 · prototype

```
void SNiagaraStack::SynchronizeTreeExpansion()
```

[Разбор связанной реализации](symbols-0402.md#sym-401773)

<a id="sym-401839"></a>

## SNiagaraStack::OnGenerateRowForStackItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 53 · prototype

```
TSharedRef<ITableRow> SNiagaraStack::OnGenerateRowForStackItem(UNiagaraStackEntry * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0402.md#sym-401811)

<a id="sym-401840"></a>

## SNiagaraStack::OnGenerateRowForTopLevelObject

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 55 · prototype

```
TSharedRef<ITableRow> SNiagaraStack::OnGenerateRowForTopLevelObject(TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0402.md#sym-401812)

<a id="sym-401841"></a>

## SNiagaraStack::ConstructContainerForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 59 · prototype

```
TSharedRef<SNiagaraStackTableRow> SNiagaraStack::ConstructContainerForItem(UNiagaraStackEntry * Item)
```

[Разбор связанной реализации](symbols-0402.md#sym-401814)

<a id="sym-401842"></a>

## SNiagaraStack::ConstructNameAndValueWidgetsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 61 · prototype

```
FRowWidgets SNiagaraStack::ConstructNameAndValueWidgetsForItem(UNiagaraStackEntry * Item,TSharedRef<SNiagaraStackTableRow> Container)
```

[Разбор связанной реализации](symbols-0402.md#sym-401817)

<a id="sym-401843"></a>

## SNiagaraStack::ReconstructNameAndValueWidgetsForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 63 · prototype

```
void SNiagaraStack::ReconstructNameAndValueWidgetsForItem(UNiagaraStackEntry * Item)
```

[Разбор связанной реализации](symbols-0402.md#sym-401818)

<a id="sym-401844"></a>

## SNiagaraStack::OnGetChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 65 · prototype

```
void SNiagaraStack::OnGetChildren(UNiagaraStackEntry * Item,TArray<UNiagaraStackEntry * > & Children)
```

[Разбор связанной реализации](symbols-0402.md#sym-401819)

<a id="sym-401845"></a>

## SNiagaraStack::StackTreeScrolled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 67 · prototype

```
void SNiagaraStack::StackTreeScrolled(double ScrollValue)
```

[Разбор связанной реализации](symbols-0402.md#sym-401820)

<a id="sym-401846"></a>

## SNiagaraStack::StackTreeSelectionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 69 · prototype

```
void SNiagaraStack::StackTreeSelectionChanged(UNiagaraStackEntry * InNewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0402.md#sym-401821)

<a id="sym-401847"></a>

## SNiagaraStack::GetNameColumnWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 71 · prototype

```
float SNiagaraStack::GetNameColumnWidth() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401822)

<a id="sym-401848"></a>

## SNiagaraStack::GetContentColumnWidth

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 72 · prototype

```
float SNiagaraStack::GetContentColumnWidth() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401823)

<a id="sym-401849"></a>

## SNiagaraStack::OnNameColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 74 · prototype

```
void SNiagaraStack::OnNameColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0402.md#sym-401824)

<a id="sym-401850"></a>

## SNiagaraStack::OnContentColumnWidthChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 75 · prototype

```
void SNiagaraStack::OnContentColumnWidthChanged(float Width)
```

[Разбор связанной реализации](symbols-0402.md#sym-401825)

<a id="sym-401851"></a>

## SNiagaraStack::OnStackExpansionChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 77 · prototype

```
void SNiagaraStack::OnStackExpansionChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401826)

<a id="sym-401852"></a>

## SNiagaraStack::StackStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 78 · prototype

```
void SNiagaraStack::StackStructureChanged(ENiagaraStructureChangedFlags Info)
```

[Разбор связанной реализации](symbols-0402.md#sym-401827)

<a id="sym-401853"></a>

## SNiagaraStack::GetVisibilityForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 80 · prototype

```
EVisibility SNiagaraStack::GetVisibilityForItem(UNiagaraStackEntry * Item) const
```

Реализация для этой записи пока не установлена.

<a id="sym-401854"></a>

## SNiagaraStack::OnKeyDown

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 83 · prototype

```
FReply SNiagaraStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401815)

<a id="sym-401855"></a>

## SNiagaraStack::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 84 · prototype

```
void SNiagaraStack::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0402.md#sym-401816)

<a id="sym-401856"></a>

## SNiagaraStack::ConstructHeaderWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 86 · prototype

```
TSharedRef<SWidget> SNiagaraStack::ConstructHeaderWidget()
```

[Разбор связанной реализации](symbols-0402.md#sym-401774)

<a id="sym-401857"></a>

## SNiagaraStack::UpdateSearchTextFromExternal

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 89 · prototype

```
void SNiagaraStack::UpdateSearchTextFromExternal(FText NewSearchText)
```

[Разбор связанной реализации](symbols-0402.md#sym-401775)

Комментарий исходника

```
~stack search stuff
```

<a id="sym-401858"></a>

## SNiagaraStack::OnSearchTextChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 90 · prototype

```
void SNiagaraStack::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0402.md#sym-401776)

<a id="sym-401859"></a>

## SNiagaraStack::ScrollToNextMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 91 · prototype

```
FReply SNiagaraStack::ScrollToNextMatch()
```

[Разбор связанной реализации](symbols-0402.md#sym-401778)

<a id="sym-401860"></a>

## SNiagaraStack::ScrollToPreviousMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 92 · prototype

```
FReply SNiagaraStack::ScrollToPreviousMatch()
```

[Разбор связанной реализации](symbols-0402.md#sym-401779)

<a id="sym-401861"></a>

## SNiagaraStack::GetSearchResultData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 93 · prototype

```
TOptional<SSearchBox::FSearchResultData> SNiagaraStack::GetSearchResultData() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401781)

<a id="sym-401862"></a>

## SNiagaraStack::GetIsSearching

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 94 · prototype

```
bool SNiagaraStack::GetIsSearching() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401782)

<a id="sym-401863"></a>

## SNiagaraStack::OnSearchBoxTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 95 · prototype

```
void SNiagaraStack::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0402.md#sym-401807)

<a id="sym-401864"></a>

## SNiagaraStack::OnSearchBoxSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 96 · prototype

```
void SNiagaraStack::OnSearchBoxSearch(SSearchBox::SearchDirection Direction)
```

[Разбор связанной реализации](symbols-0402.md#sym-401808)

<a id="sym-401865"></a>

## SNiagaraStack::GetTextColorForItem

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 97 · prototype

```
FSlateColor SNiagaraStack::GetTextColorForItem(UNiagaraStackEntry * Item) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401809)

<a id="sym-401866"></a>

## SNiagaraStack::ScrollFocusedEntryIntoView

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 98 · prototype

```
void SNiagaraStack::ScrollFocusedEntryIntoView()
```

[Разбор связанной реализации](symbols-0402.md#sym-401810)

<a id="sym-401867"></a>

## SNiagaraStack::AddSearchScrollOffset

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 99 · prototype

```
void SNiagaraStack::AddSearchScrollOffset(int NumberOfSteps)
```

[Разбор связанной реализации](symbols-0402.md#sym-401780)

<a id="sym-401868"></a>

## SNiagaraStack::OnStackSearchComplete

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 100 · prototype

```
void SNiagaraStack::OnStackSearchComplete(const FNiagaraStackSearchConfig & SearchConfig)
```

[Разбор связанной реализации](symbols-0402.md#sym-401805)

<a id="sym-401869"></a>

## SNiagaraStack::ExpandSearchResults

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 101 · prototype

```
void SNiagaraStack::ExpandSearchResults()
```

[Разбор связанной реализации](symbols-0402.md#sym-401806)

<a id="sym-401870"></a>

## SNiagaraStack::IsEntryFocusedInSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 102 · prototype

```
bool SNiagaraStack::IsEntryFocusedInSearch(UNiagaraStackEntry * Entry) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401783)

<a id="sym-401871"></a>

## SNiagaraStack::SelectStackEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 104 · prototype

```
void SNiagaraStack::SelectStackEntry(UNiagaraStackEntry * StackEntry,FNiagaraStackEntrySelectionConfig Config)
```

[Разбор связанной реализации](symbols-0402.md#sym-401784)

<a id="sym-401872"></a>

## SNiagaraStack::ShowEmitterInContentBrowser

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 107 · prototype

```
void SNiagaraStack::ShowEmitterInContentBrowser(TWeakPtr<FNiagaraEmitterHandleViewModel> EmitterHandleViewModelWeak)
```

[Разбор связанной реализации](symbols-0402.md#sym-401786)

Комментарий исходника

```
Inline menu commands
```

<a id="sym-401873"></a>

## SNiagaraStack::NavigateTo

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 108 · prototype

```
void SNiagaraStack::NavigateTo(UNiagaraStackEntry * Item)
```

Реализация для этой записи пока не установлена.

<a id="sym-401874"></a>

## SNiagaraStack::CollapseAll

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 109 · prototype

```
void SNiagaraStack::CollapseAll()
```

[Разбор связанной реализации](symbols-0402.md#sym-401788)

<a id="sym-401875"></a>

## SNiagaraStack::GetViewOptionsMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 111 · prototype

```
TSharedRef<SWidget> SNiagaraStack::GetViewOptionsMenu() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401789)

<a id="sym-401876"></a>

## SNiagaraStack::OnRowDragDetected

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 114 · prototype

```
FReply SNiagaraStack::OnRowDragDetected(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent,UNiagaraStackEntry * InStackEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401801)

Комментарий исходника

```
Drag/Drop
```

<a id="sym-401877"></a>

## SNiagaraStack::OnRowDragLeave

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 116 · prototype

```
void SNiagaraStack::OnRowDragLeave(FDragDropEvent const & InDragDropEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401802)

<a id="sym-401878"></a>

## SNiagaraStack::OnRowCanAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 118 · prototype

```
TOptional<EItemDropZone> SNiagaraStack::OnRowCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401803)

<a id="sym-401879"></a>

## SNiagaraStack::OnRowAcceptDrop

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 120 · prototype

```
FReply SNiagaraStack::OnRowAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,UNiagaraStackEntry * InTargetEntry)
```

[Разбор связанной реализации](symbols-0402.md#sym-401804)

<a id="sym-401880"></a>

## SNiagaraStack::GetIssueIconVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 122 · prototype

```
EVisibility SNiagaraStack::GetIssueIconVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401828)

<a id="sym-401881"></a>

## SNiagaraStack::OnCycleThroughSystemIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 124 · prototype

```
FReply SNiagaraStack::OnCycleThroughSystemIssues(TSharedPtr<FNiagaraSystemViewModel> SystemViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401829)

<a id="sym-401882"></a>

## SNiagaraStack::OnCycleThroughIssues

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 125 · prototype

```
void SNiagaraStack::OnCycleThroughIssues()
```

[Разбор связанной реализации](symbols-0402.md#sym-401830)

<a id="sym-401883"></a>

## SNiagaraStack::GetViewOptionsBadgeIcon

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStack.h, строка 127 · prototype

```
const FSlateBrush * SNiagaraStack::GetViewOptionsBadgeIcon() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401831)

<a id="sym-401884"></a>

## SNiagaraStackDisplayName::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 15 · function

```
void SNiagaraStackDisplayName::Construct(const FArguments & InArgs,UNiagaraStackEntry & InStackEntry,UNiagaraStackViewModel & InStackViewModel)
```

AST · строки 15–42

```
17 Записывает в StackEntryItem значение &InStackEntry
18 Записывает в StackViewModel значение &InStackViewModel
20 Записывает в NameStyle значение InArgs._NameStyle
21 Записывает в EditableNameStyle значение InArgs._EditableNameStyle
22 Записывает в OriginalNameStyle значение InArgs._OriginalNameStyle
24 Объявляет — TAttribute<FText> EntryToolTipText;
25 Вызывает EntryToolTipText.Bind(this, &SNiagaraStackDisplayName::GetEntryToolTipText)
26 Вызывает SetToolTip(FSlateApplication::Get().MakeToolTip(EntryToolTipText))
28 Объявляет — TAttribute<bool> EntryIsEnabled;
29 Вызывает EntryIsEnabled.Bind(this, &SNiagaraStackDisplayName::GetEntryIsEnabled)
30 Вызывает SetEnabled(EntryIsEnabled)
32 Вызывает StackViewModel->OnStructureChanged().AddSP(this, &SNiagaraStackDisplayName::StackViewModelStructureChanged)
33 Вызывает StackEntryItem->OnAlternateDisplayNameChanged().AddSP(this, &SNiagaraStackDisplayName::StackEntryItemAlternateNameChanged)
35 Операция — ChildSlot [ SAssignNew(Container, SBox) [ ConstructChildren() ] ]
```

<a id="sym-401885"></a>

## SNiagaraStackDisplayName::~SNiagaraStackDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 44 · function

```
SNiagaraStackDisplayName::~SNiagaraStackDisplayName()
```

AST · строки 44–48

```
46 Вызывает StackViewModel->OnStructureChanged().RemoveAll(this)
47 Вызывает StackEntryItem->OnAlternateDisplayNameChanged().RemoveAll(this)
```

<a id="sym-401886"></a>

## SNiagaraStackDisplayName::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 50 · function

```
TSharedRef<SWidget> SNiagaraStackDisplayName::ConstructChildren()
```

AST · строки 50–130

```
52 Вызывает EditableTextBlock.Reset()
53 Объявляет — TArray<TSharedRef<SWidget>> NameWidgets;
56 Объявляет — int32 NumTopLevelEmitters = 0;
57 Перебор — for (const TSharedRef<UNiagaraStackViewModel::FTopLevelViewModel>& TopLevelViewModel : StackViewModel->GetTopLevelViewModels())
59   Если (TopLevelViewModel->EmitterHandleViewModel.IsValid())
61     Операция — NumTopLevelEmitters++
65 Если (NumTopLevelEmitters > 1)
67   Объявляет — TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModel = StackViewModel->GetTopLevelViewModelForEntry(*StackEntryItem);
68   Вызывает NameWidgets.Add(SNew(STextBlock) .TextStyle(NameStyle) .Text(this, &SNiagaraStackDisplayName::GetTopLevelDisplayName, TWeakPtr<UNiagaraStackViewModel::FTopLevelViewModel>(TopLevelViewModel)) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ColorAndOpacity(this, &SNiagaraStackDisplayName::GetTextColorForSearch, FSlateColor::UseForeground()))
74 Записывает в TopLevelViewModelCountAtLastConstruction значение NumTopLevelEmitters
77 Если (StackEntryItem->SupportsRename())
80   Вызывает NameWidgets.Add(SAssignNew(EditableTextBlock, SInlineEditableTextBlock) .Style(EditableNameStyle) .Text(this, &SNiagaraStackDisplayName::GetEntryDisplayName) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ColorAndOpacity(this, &SNiagaraStackEntryWidget::GetTextColorForSearch, FSlateColor::UseForeground()) .OnTextCommitted(this, &SNiagaraStackDisplayName::EntryNameTextCommitted))
87 Иначе
90   Вызывает NameWidgets.Add(SNew(STextBlock) .TextStyle(NameStyle) .Text(this, &SNiagaraStackDisplayName::GetEntryDisplayName) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ColorAndOpacity(this, &SNiagaraStackDisplayName::GetTextColorForSearch, FSlateColor::UseForeground()))
98 Если (StackEntryItem->GetAlternateDisplayName().IsSet())
100   Вызывает NameWidgets.Add(SNew(STextBlock) .TextStyle(OriginalNameStyle) .Text(this, &SNiagaraStackDisplayName::GetOriginalName) .HighlightText_UObject(StackViewModel, &UNiagaraStackViewModel::GetCurrentSearchText) .ColorAndOpacity(this, &SNiagaraStackDisplayName::GetTextColorForSearch, FSlateColor::UseSubduedForeground()))
108 Если (NameWidgets.Num() > 1)
110   Объявляет — TSharedRef<SWrapBox> NamesWrapBox = SNew(SWrapBox) .UseAllottedSize(true);
112   Перебор — for (TSharedRef<SWidget> NameWidget : NameWidgets)
114     Операция — NamesWrapBox->AddSlot() .VAlign(VAlign_Center) .Padding(FMargin(0, 0, 5, 0)) [ NameWidget ]
121   Возвращает NamesWrapBox
123 Иначе
123   Если (NameWidgets.Num() == 1)
125     Возвращает NameWidgets[0]
128 Записывает в TopLevelViewModelCountAtLastConstruction значение -1
129 Возвращает SNullWidget::NullWidget
```

<a id="sym-401887"></a>

## SNiagaraStackDisplayName::GetTopLevelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 132 · function

```
FText SNiagaraStackDisplayName::GetTopLevelDisplayName(TWeakPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModelWeak) const
```

AST · строки 132–148

```
134 Объявляет — TSharedPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModel = TopLevelViewModelWeak.Pin();
135 Если (TopLevelViewModel.IsValid())
137   Если (TopLevelViewModel->GetDisplayName().IdenticalTo(TopLevelDisplayNameCache) == false)
139     Записывает в TopLevelDisplayNameCache значение TopLevelViewModel->GetDisplayName()
140     Записывает в TopLevelDisplayNameFormattedCache значение FText::Format(LOCTEXT("TopLevelDisplayNameFormat", "{0} -"), TopLevelDisplayNameCache)
143 Иначе
145   Записывает в TopLevelDisplayNameFormattedCache значение FText()
147 Возвращает TopLevelDisplayNameFormattedCache
```

<a id="sym-401888"></a>

## SNiagaraStackDisplayName::StackViewModelStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 150 · function

```
void SNiagaraStackDisplayName::StackViewModelStructureChanged(ENiagaraStructureChangedFlags Flags)
```

AST · строки 150–156

```
152 Если (StackEntryItem->IsFinalized() == false && StackViewModel->GetTopLevelViewModels().Num() != TopLevelViewModelCountAtLastConstruction)
154   Вызывает Container->SetContent(ConstructChildren())
```

<a id="sym-401889"></a>

## SNiagaraStackDisplayName::StackEntryItemAlternateNameChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 158 · function

```
void SNiagaraStackDisplayName::StackEntryItemAlternateNameChanged()
```

AST · строки 158–164

```
160 Если (StackEntryItem->IsFinalized() == false)
162   Вызывает Container->SetContent(ConstructChildren())
```

<a id="sym-401890"></a>

## SNiagaraStackDisplayName::GetEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 166 · function

```
FText SNiagaraStackDisplayName::GetEntryDisplayName() const
```

AST · строки 166–169

```
168 Возвращает StackEntryItem->GetAlternateDisplayName().IsSet() ? StackEntryItem->GetAlternateDisplayName().GetValue() : StackEntryItem->GetDisplayName()
```

<a id="sym-401891"></a>

## SNiagaraStackDisplayName::GetOriginalName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 171 · function

```
FText SNiagaraStackDisplayName::GetOriginalName() const
```

AST · строки 171–178

```
173 Если (StackEntryItem->IsFinalized() == false)
175   Возвращает FText::Format(FTextFormat::FromString(TEXT("({0})")), StackEntryItem->GetDisplayName())
177 Возвращает FText::GetEmpty()
```

<a id="sym-401892"></a>

## SNiagaraStackDisplayName::GetEntryToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 180 · function

```
FText SNiagaraStackDisplayName::GetEntryToolTipText() const
```

AST · строки 180–187

```
182 Если (StackEntryItem->IsFinalized() == false)
184   Возвращает StackEntryItem->GetTooltipText()
186 Возвращает FText::GetEmpty()
```

<a id="sym-401893"></a>

## SNiagaraStackDisplayName::GetEntryIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 189 · function

```
bool SNiagaraStackDisplayName::GetEntryIsEnabled() const
```

AST · строки 189–196

```
191 Если (StackEntryItem->IsFinalized() == false)
193   Возвращает StackEntryItem->GetIsEnabledAndOwnerIsEnabled()
195 Возвращает false
```

<a id="sym-401894"></a>

## SNiagaraStackDisplayName::EntryNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 198 · function

```
void SNiagaraStackDisplayName::EntryNameTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 198–204

```
200 Если (StackEntryItem->IsFinalized() == false && CommitInfo != ETextCommit::OnCleared)
202   Вызывает StackEntryItem->OnRenamed(InText)
```

<a id="sym-401895"></a>

## SNiagaraStackDisplayName::StartRename

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 206 · function

```
void SNiagaraStackDisplayName::StartRename()
```

AST · строки 206–212

```
208 Если (EditableTextBlock.IsValid())
210   Вызывает EditableTextBlock->EnterEditingMode()
```

<a id="sym-401896"></a>

## SNiagaraStackEntryWidget::GetTextColorForSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 214 · function

```
FSlateColor SNiagaraStackEntryWidget::GetTextColorForSearch(FSlateColor DefaultColor) const
```

AST · строки 214–221

```
216 Если (IsCurrentSearchMatch())
218   Возвращает FStyleColors::Select
220 Возвращает DefaultColor
```

<a id="sym-401897"></a>

## SNiagaraStackEntryWidget::IsCurrentSearchMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 223 · function

```
bool SNiagaraStackEntryWidget::IsCurrentSearchMatch() const
```

AST · строки 223–227

```
225 Объявляет — UNiagaraStackEntry* FocusedEntry = StackViewModel->GetCurrentFocusedEntry();
226 Возвращает StackEntryItem != nullptr && FocusedEntry == StackEntryItem
```

<a id="sym-401898"></a>

## SNiagaraStackEntryWidget::ExpandEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.cpp, строка 229 · function

```
FReply SNiagaraStackEntryWidget::ExpandEntry()
```

AST · строки 229–233

```
231 Вызывает StackEntryItem->SetIsExpanded(true)
232 Возвращает FReply::Handled()
```

<a id="sym-401899"></a>

## SNiagaraStackEntryWidget::ExpandEntry

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 20 · prototype

```
FReply SNiagaraStackEntryWidget::ExpandEntry()
```

[Разбор связанной реализации](symbols-0402.md#sym-401898)

<a id="sym-401900"></a>

## SNiagaraStackEntryWidget::GetTextColorForSearch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 22 · prototype

```
FSlateColor SNiagaraStackEntryWidget::GetTextColorForSearch(FSlateColor DefaultColor) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401896)

<a id="sym-401901"></a>

## SNiagaraStackEntryWidget::IsCurrentSearchMatch

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 25 · prototype

```
bool SNiagaraStackEntryWidget::IsCurrentSearchMatch() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401897)

<a id="sym-401902"></a>

## SNiagaraStackDisplayName::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 35 · function

```
SNiagaraStackDisplayName::SLATE_BEGIN_ARGS(SNiagaraStackDisplayName)
```

AST · строки 35–41

```
36 Инициализирует — : _NameStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _EditableNameStyle(&FAppStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")) , _OriginalNameStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText"))
40 Записывает в _Clipping значение EWidgetClipping::OnDemand
```

<a id="sym-401903"></a>

## SNiagaraStackDisplayName::SLATE_STYLE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 42 · prototype

```
SNiagaraStackDisplayName::SLATE_STYLE_ARGUMENT(FTextBlockStyle,NameStyle)
```

[Одноимённые определения макроса](macros.md#macro-1818)

<a id="sym-401904"></a>

## SNiagaraStackDisplayName::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 47 · prototype

```
void SNiagaraStackDisplayName::Construct(const FArguments & InArgs,UNiagaraStackEntry & InStackEntry,UNiagaraStackViewModel & InStackViewModel)
```

[Разбор связанной реализации](symbols-0402.md#sym-401884)

<a id="sym-401905"></a>

## SNiagaraStackDisplayName::~SNiagaraStackDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 49 · prototype

```
SNiagaraStackDisplayName::~SNiagaraStackDisplayName()
```

[Разбор связанной реализации](symbols-0402.md#sym-401885)

<a id="sym-401906"></a>

## SNiagaraStackDisplayName::StartRename

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 51 · prototype

```
void SNiagaraStackDisplayName::StartRename()
```

[Разбор связанной реализации](symbols-0402.md#sym-401895)

<a id="sym-401907"></a>

## SNiagaraStackDisplayName::OnEndRename

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 54 · prototype

```
void SNiagaraStackDisplayName::OnEndRename()
```

Реализация для этой записи пока не установлена.

<a id="sym-401908"></a>

## SNiagaraStackDisplayName::ConstructChildren

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 56 · prototype

```
TSharedRef<SWidget> SNiagaraStackDisplayName::ConstructChildren()
```

[Разбор связанной реализации](symbols-0402.md#sym-401886)

<a id="sym-401909"></a>

## SNiagaraStackDisplayName::GetTopLevelDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 58 · prototype

```
FText SNiagaraStackDisplayName::GetTopLevelDisplayName(TWeakPtr<UNiagaraStackViewModel::FTopLevelViewModel> TopLevelViewModelWeak) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401887)

<a id="sym-401910"></a>

## SNiagaraStackDisplayName::StackViewModelStructureChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 60 · prototype

```
void SNiagaraStackDisplayName::StackViewModelStructureChanged(ENiagaraStructureChangedFlags Flags)
```

[Разбор связанной реализации](symbols-0402.md#sym-401888)

<a id="sym-401911"></a>

## SNiagaraStackDisplayName::StackEntryItemAlternateNameChanged

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 62 · prototype

```
void SNiagaraStackDisplayName::StackEntryItemAlternateNameChanged()
```

[Разбор связанной реализации](symbols-0402.md#sym-401889)

<a id="sym-401912"></a>

## SNiagaraStackDisplayName::GetEntryDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 64 · prototype

```
FText SNiagaraStackDisplayName::GetEntryDisplayName() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401890)

<a id="sym-401913"></a>

## SNiagaraStackDisplayName::GetOriginalName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 66 · prototype

```
FText SNiagaraStackDisplayName::GetOriginalName() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401891)

<a id="sym-401914"></a>

## SNiagaraStackDisplayName::GetEntryToolTipText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 68 · prototype

```
FText SNiagaraStackDisplayName::GetEntryToolTipText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401892)

<a id="sym-401915"></a>

## SNiagaraStackDisplayName::GetEntryIsEnabled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 70 · prototype

```
bool SNiagaraStackDisplayName::GetEntryIsEnabled() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401893)

<a id="sym-401916"></a>

## SNiagaraStackDisplayName::EntryNameTextCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackEntryWidget.h, строка 72 · prototype

```
void SNiagaraStackDisplayName::EntryNameTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0402.md#sym-401894)

<a id="sym-401917"></a>

## SNiagaraStackInlineNote::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 21 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SNiagaraStackInlineNote::Construct(const FArguments & InArgs,UNiagaraStackEntry * InStackEntry)
```

AST · строки 21–46

```
23 Записывает в StackEntry значение InStackEntry
24 Записывает в bInteractable значение InArgs._bInteractable
26 Объявляет — TSharedRef<SWidget> ChildWidget = SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Comment")) .ColorAndOpacity(this, &SNiagaraStackInlineNote::GetStackNoteColor);
30 Если (bInteractable)
32   Записывает в ChildWidget значение SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SNiagaraStackInlineNote::OnClicked) .Content() [ ChildWidget ]
40 Операция — ChildSlot [ ChildWidget ]
45 Вызывает UpdateTooltip()
```

<a id="sym-401918"></a>

## SNiagaraStackInlineNote::UpdateTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 48 · function

```
void SNiagaraStackInlineNote::UpdateTooltip()
```

AST · строки 48–54

```
50 Если (StackEntry.IsValid() && StackEntry->GetStackNote() != nullptr)
52   Вызывает SetToolTip(FNiagaraEditorUtilities::Tooltips::CreateStackNoteTooltip(*StackEntry->GetStackNote()))
```

<a id="sym-401919"></a>

## SNiagaraStackInlineNote::OnClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 56 · function

```
FReply SNiagaraStackInlineNote::OnClicked() const
```

AST · строки 56–60

```
58 Вызывает StackEntry->GetStackNote()->ToggleInlineDisplay()
59 Возвращает FReply::Handled()
```

<a id="sym-401920"></a>

## SNiagaraStackInlineNote::GetStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 62 · function

```
FSlateColor SNiagaraStackInlineNote::GetStackNoteColor() const
```

AST · строки 62–70

```
64 Если (StackEntry.IsValid() && StackEntry->IsFinalized() == false && StackEntry->GetStackNote())
66   Возвращает StackEntry->GetStackNote()->GetColor()
69 Возвращает GetDefault<UNiagaraEditorSettings>()->GetDefaultNoteColor()
```

<a id="sym-401921"></a>

## SNiagaraStackInlineNote::OnMouseEnter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 72 · function

```
void SNiagaraStackInlineNote::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 72–78

```
76 Вызывает UpdateTooltip()
77 Вызывает SCompoundWidget::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-401922"></a>

## SNiagaraStackNote::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 80 · function

```
void SNiagaraStackNote::Construct(const FArguments & InArgs,UNiagaraStackNote & InStackNote)
```

AST · строки 80–88

```
82 Записывает в StackNote значение &InStackNote
83 Записывает в ShowEditTextButtons значение InArgs._bShowEditTextButtons
85 Вызывает StackNote->OnRequestEditHeader().BindSP(this, &SNiagaraStackNote::EditHeaderText)
87 Вызывает Rebuild()
```

<a id="sym-401923"></a>

## SNiagaraStackNote::~SNiagaraStackNote

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 90 · function

```
SNiagaraStackNote::~SNiagaraStackNote()
```

AST · строки 90–96

```
92 Если (StackNote.IsValid())
94   Вызывает StackNote->OnRequestEditHeader().Unbind()
```

<a id="sym-401924"></a>

## SNiagaraStackNote::Rebuild

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 98 · function

```
void SNiagaraStackNote::Rebuild()
```

AST · строки 98–220

```
100 Операция — ChildSlot [ SNullWidget::NullWidget ]
105 Объявляет — TOptional<FNiagaraStackNoteData> MatchingStackNote = GetStackNoteData();
106 Если (MatchingStackNote.IsSet() == false)
108   Завершает вызов без значения
111 Объявляет — FNiagaraStackNoteData DisplayedStackNote = MatchingStackNote.GetValue();
113 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .WidthOverride(16.f) [ SNew(SColorBlock) .Color(this, &SNiagaraStackNote::GetStackNoteColor) .OnMouseButtonDown(this, &SNiagaraStackNote::SummonColorPicker) ] ] + SHorizontalBox::Slot() [ SAssignNew(ExpandableArea, SExpandableArea) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(20.f, 2.f, 5.f, 2.f)) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .OnClicked(this, &SNiagaraStackNote::OnToggleInlineDisplayClicked) .ToolTipText(LOCTEXT("InlineNoteButtonTooltip", "Converts this note to an inline note.")) .Content() [ SNew(SBox) .HeightOverride(16.f) .WidthOverride(16.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Comment")) .ColorAndOpacity(this, &SNiagaraStackNote::GetSlateStackNoteColor) ] ] ] + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(HeaderText, SInlineEditableTextBlock) .Text(this, &SNiagaraStackNote::GetStackNoteHeader) .OnTextCommitted(this, &SNiagaraStackNote::CommitStackNoteHeaderUpdate) .Style(&FNiagaraEditorStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("NiagaraEditor.Stack.Note.HeaderEditableText")) .IsSelected(FIsSelected::CreateLambda([]() { return false; })) .AutoWrapNonEditText(true) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(10.f, 2.f) [ SNew(SButton) .OnClicked(this, &SNiagaraStackNote::OnEditHeaderButtonClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .Visibility(this, &SNiagaraStackNote::GetEditNoteHeaderButtonVisibility) .ToolTipText(LOCTEXT("EditHeaderButtonTooltip", "Edit the header of this note.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) ] ] ] ] .BodyContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SAssignNew(BodyText, SInlineEditableTextBlock) .Text(this, &SNiagaraStackNote::GetStackNoteBody) .OnTextCommitted(this, &SNiagaraStackNote::CommitStackNoteBodyUpdate) .AutoWrapNonEditText(true) .AutoWrapMultilineEditText(true) .MultiLine(true) .ModiferKeyForNewLine(EModifierKey::Shift) .IsSelected(FIsSelected::CreateLambda([]() { return false; })) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(10.f, 2.f) [ SNew(SButton) .OnClicked(this, &SNiagaraStackNote::OnEditBodyButtonClicked) .ButtonStyle(&FAppStyle::GetWidgetStyle<FButtonStyle>("HoverHintOnly")) .Visibility(this, &SNiagaraStackNote::GetEditNoteBodyButtonVisibility) .ToolTipText(LOCTEXT("EditMessageButtonTooltip", "Edit the message of this note.")) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Edit")) ] ] ] ] ]
```

<a id="sym-401925"></a>

## SNiagaraStackNote::Rebuild::__anoncb1247520102

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 166 · function

```
SNiagaraStackNote::Rebuild::__anoncb1247520102()
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Возвращает false
```

<a id="sym-401926"></a>

## SNiagaraStackNote::Rebuild::__anoncb1247520202

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 199 · function

```
SNiagaraStackNote::Rebuild::__anoncb1247520202()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Возвращает false
```

<a id="sym-401927"></a>

## SNiagaraStackNote::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 222 · function

```
void SNiagaraStackNote::FillRowContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 222–251

```
224 Вызывает MenuBuilder.BeginSection("NoteActions", LOCTEXT("NoteActions", "Note Actions"))
226 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditTitle", "Edit Title"), LOCTEXT("EditTitleTooltip", "Edit the title of this note."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackNote::EditHeaderText)))
232 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("EditBody", "Edit Message"), LOCTEXT("EditMessageTooltip", "Edit the message of this note."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Edit"), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackNote::EditBodyText)))
238 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ToggleInline", "Toggle Inline Display"), LOCTEXT("ToggleInlineTooltip", "Toggle the Inline Display for this note.\nAn inlined note will show up in the row itself, saving on space."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Comment"), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackNote::ToggleInlineDisplay)))
244 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DeleteNote", "Delete Note"), LOCTEXT("DeleteNoteTooltip", "Delete this note."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericCommands.Delete"), FUIAction(FExecuteAction::CreateSP(this, &SNiagaraStackNote::DeleteStackNote)))
250 Вызывает MenuBuilder.EndSection()
```

<a id="sym-401928"></a>

## SNiagaraStackNote::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 253 · function

```
void SNiagaraStackNote::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 253–263

```
255 Если (StackNote->GetIsRenamePending())
257   Если (HeaderText.IsValid())
259     Вызывает EditBodyText()
260     Вызывает StackNote->SetIsRenamePending(false)
```

<a id="sym-401929"></a>

## SNiagaraStackNote::GetStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 265 · function

```
TOptional<FNiagaraStackNoteData> SNiagaraStackNote::GetStackNoteData() const
```

Возвращает результат StackNote->GetTargetStackNoteData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает StackNote->GetTargetStackNoteData()
```

<a id="sym-401930"></a>

## SNiagaraStackNote::EditHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 270 · function

```
void SNiagaraStackNote::EditHeaderText() const
```

Передаёт управление HeaderText->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает HeaderText->EnterEditingMode()
```

<a id="sym-401931"></a>

## SNiagaraStackNote::EditBodyText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 275 · function

```
void SNiagaraStackNote::EditBodyText() const
```

AST · строки 275–279

```
277 Вызывает ExpandableArea->SetExpanded(true)
278 Вызывает BodyText->EnterEditingMode()
```

<a id="sym-401932"></a>

## SNiagaraStackNote::CommitStackNoteHeaderUpdate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 281 · function

```
void SNiagaraStackNote::CommitStackNoteHeaderUpdate(const FText & Text,ETextCommit::Type Arg)
```

AST · строки 281–291

```
283 Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateNoteHeaderTransaction", "Updated Note Header"));
284 Вызывает StackNote->GetStackEditorData().Modify()
286 Объявляет — FNiagaraStackNoteData UpdatedMessage = GetStackNoteData().GetValue();
287 Записывает в UpdatedMessage.MessageHeader значение Text
289 Вызывает StackNote->GetStackEditorData().AddOrReplaceStackNote(StackNote->GetTargetStackEntryKey(), UpdatedMessage)
290 Вызывает Rebuild()
```

<a id="sym-401933"></a>

## SNiagaraStackNote::CommitStackNoteBodyUpdate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 293 · function

```
void SNiagaraStackNote::CommitStackNoteBodyUpdate(const FText & Text,ETextCommit::Type Arg)
```

AST · строки 293–303

```
295 Объявляет — FScopedTransaction Transaction(LOCTEXT("UpdateNoteMessageTransaction", "Updated Note Message"));
296 Вызывает StackNote->GetStackEditorData().Modify()
298 Объявляет — FNiagaraStackNoteData UpdatedMessage = GetStackNoteData().GetValue();
299 Записывает в UpdatedMessage.Message значение Text
301 Вызывает StackNote->GetStackEditorData().AddOrReplaceStackNote(StackNote->GetTargetStackEntryKey(), UpdatedMessage)
302 Вызывает Rebuild()
```

<a id="sym-401934"></a>

## SNiagaraStackNote::ToggleInlineDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 305 · function

```
void SNiagaraStackNote::ToggleInlineDisplay() const
```

Передаёт управление StackNote->ToggleInlineDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает StackNote->ToggleInlineDisplay()
```

<a id="sym-401935"></a>

## SNiagaraStackNote::DeleteStackNote

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 310 · function

```
void SNiagaraStackNote::DeleteStackNote() const
```

Передаёт управление StackNote->DeleteTargetStackNote без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает StackNote->DeleteTargetStackNote()
```

<a id="sym-401936"></a>

## SNiagaraStackNote::GetStackNoteHeader

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 315 · function

```
FText SNiagaraStackNote::GetStackNoteHeader() const
```

AST · строки 315–318

```
317 Возвращает GetStackNoteData().GetValue().MessageHeader
```

<a id="sym-401937"></a>

## SNiagaraStackNote::GetStackNoteBody

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 320 · function

```
FText SNiagaraStackNote::GetStackNoteBody() const
```

AST · строки 320–323

```
322 Возвращает GetStackNoteData().GetValue().Message
```

<a id="sym-401938"></a>

## SNiagaraStackNote::GetStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 325 · function

```
FLinearColor SNiagaraStackNote::GetStackNoteColor() const
```

Возвращает результат StackNote->GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает StackNote->GetColor()
```

<a id="sym-401939"></a>

## SNiagaraStackNote::GetSlateStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 330 · function

```
FSlateColor SNiagaraStackNote::GetSlateStackNoteColor() const
```

Возвращает результат GetStackNoteColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает GetStackNoteColor()
```

<a id="sym-401940"></a>

## SNiagaraStackNote::OnToggleInlineDisplayClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 335 · function

```
FReply SNiagaraStackNote::OnToggleInlineDisplayClicked() const
```

AST · строки 335–339

```
337 Вызывает ToggleInlineDisplay()
338 Возвращает FReply::Handled()
```

<a id="sym-401941"></a>

## SNiagaraStackNote::OnEditHeaderButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 341 · function

```
FReply SNiagaraStackNote::OnEditHeaderButtonClicked()
```

AST · строки 341–349

```
343 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, double) { EditHeaderText(); return EActiveTimerReturnType::Stop; }))
348 Возвращает FReply::Handled()
```

<a id="sym-401942"></a>

## SNiagaraStackNote::OnEditHeaderButtonClicked::__anoncb1247520302

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 344 · function

```
SNiagaraStackNote::OnEditHeaderButtonClicked::__anoncb1247520302(double, double)
```

Лямбда AST · строки 344–347

```
343 Захват лямбды — [this]
345 Вызывает EditHeaderText()
346 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-401943"></a>

## SNiagaraStackNote::OnEditBodyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 351 · function

```
FReply SNiagaraStackNote::OnEditBodyButtonClicked()
```

AST · строки 351–359

```
353 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double, double) { EditBodyText(); return EActiveTimerReturnType::Stop; }))
358 Возвращает FReply::Handled()
```

<a id="sym-401944"></a>

## SNiagaraStackNote::OnEditBodyButtonClicked::__anoncb1247520402

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 354 · function

```
SNiagaraStackNote::OnEditBodyButtonClicked::__anoncb1247520402(double, double)
```

Лямбда AST · строки 354–357

```
353 Захват лямбды — [this]
355 Вызывает EditBodyText()
356 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-401945"></a>

## SNiagaraStackNote::SummonColorPicker

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 361 · function

```
FReply SNiagaraStackNote::SummonColorPicker(const FGeometry & Geometry,const FPointerEvent & PointerEvent) const
```

AST · строки 361–378

```
363 Объявляет — FColorPickerArgs PickerArgs;
365 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
366 Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create(TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma))
367 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateSP(this, &SNiagaraStackNote::OnColorPickedCommitted)
368 Записывает в PickerArgs.OnColorPickerCancelled значение FOnColorPickerCancelled::CreateSP(this, &SNiagaraStackNote::OnColorPickerCancelled)
369 Записывает в PickerArgs.OnColorPickerWindowClosed значение FOnWindowClosed::CreateSP(this, &SNiagaraStackNote::OnColorPickerClosed)
370 Записывает в PickerArgs.bUseAlpha значение false
371 Записывает в PickerArgs.InitialColor значение GetStackNoteColor()
372 Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение true
373 Записывает в PickerArgs.bOnlyRefreshOnOk значение false
376 Вызывает OpenColorPicker(PickerArgs)
377 Возвращает FReply::Handled()
```

<a id="sym-401946"></a>

## SNiagaraStackNote::OnColorPickedCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 380 · function

```
void SNiagaraStackNote::OnColorPickedCommitted(FLinearColor LinearColor) const
```

Передаёт управление StackNote->UpdateNoteColor с аргументами LinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает StackNote->UpdateNoteColor(LinearColor)
```

<a id="sym-401947"></a>

## SNiagaraStackNote::OnColorPickerCancelled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 385 · function

```
void SNiagaraStackNote::OnColorPickerCancelled(FLinearColor LinearColor) const
```

Передаёт управление StackNote->UpdateNoteColor с аргументами LinearColor. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает StackNote->UpdateNoteColor(LinearColor)
```

<a id="sym-401948"></a>

## SNiagaraStackNote::OnColorPickerClosed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 390 · function

```
void SNiagaraStackNote::OnColorPickerClosed(const TSharedRef<SWindow> & Window) const
```

AST · строки 390–392

```
391 Пустое тело функции.
```

<a id="sym-401949"></a>

## SNiagaraStackNote::GetEditNoteHeaderButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 394 · function

```
EVisibility SNiagaraStackNote::GetEditNoteHeaderButtonVisibility() const
```

AST · строки 394–397

```
396 Возвращает ShowEditTextButtons.Get() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-401950"></a>

## SNiagaraStackNote::GetEditNoteBodyButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.cpp, строка 399 · function

```
EVisibility SNiagaraStackNote::GetEditNoteBodyButtonVisibility() const
```

AST · строки 399–402

```
401 Возвращает ShowEditTextButtons.Get() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-401951"></a>

## SNiagaraStackInlineNote::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 17 · function

```
SNiagaraStackInlineNote::SLATE_BEGIN_ARGS(SNiagaraStackInlineNote)
```

AST · строки 17–19

```
18 Инициализирует — : _bInteractable(true)
19 Пустое тело функции.
```

<a id="sym-401952"></a>

## SNiagaraStackInlineNote::SLATE_ARGUMENT

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 22 · prototype

```
SNiagaraStackInlineNote::SLATE_ARGUMENT(bool,bInteractable)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
If true, a button will be added. If false, it will be a simple image.
```

<a id="sym-401953"></a>

## SNiagaraStackInlineNote::UpdateTooltip

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 27 · prototype

```
UE_API void SNiagaraStackInlineNote::UpdateTooltip()
```

[Разбор связанной реализации](symbols-0402.md#sym-401918)

<a id="sym-401954"></a>

## SNiagaraStackInlineNote::OnClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 29 · prototype

```
UE_API FReply SNiagaraStackInlineNote::OnClicked() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401919)

<a id="sym-401955"></a>

## SNiagaraStackInlineNote::GetStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 31 · prototype

```
UE_API FSlateColor SNiagaraStackInlineNote::GetStackNoteColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401920)

<a id="sym-401956"></a>

## SNiagaraStackInlineNote::OnMouseEnter

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 33 · prototype

```
UE_API void SNiagaraStackInlineNote::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0402.md#sym-401921)

<a id="sym-401957"></a>

## SNiagaraStackNote::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 43 · function

```
SNiagaraStackNote::SLATE_BEGIN_ARGS(SNiagaraStackNote)
```

AST · строки 43–45

```
44 Инициализирует — : _bShowEditTextButtons(true)
45 Пустое тело функции.
```

<a id="sym-401958"></a>

## SNiagaraStackNote::SLATE_ATTRIBUTE

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 46 · prototype

```
SNiagaraStackNote::SLATE_ATTRIBUTE(bool,bShowEditTextButtons)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-401959"></a>

## SNiagaraStackNote::~SNiagaraStackNote

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 50 · prototype

```
UE_API SNiagaraStackNote::~SNiagaraStackNote()
```

[Разбор связанной реализации](symbols-0402.md#sym-401923)

<a id="sym-401960"></a>

## SNiagaraStackNote::Rebuild

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 52 · prototype

```
UE_API void SNiagaraStackNote::Rebuild()
```

[Разбор связанной реализации](symbols-0402.md#sym-401924)

<a id="sym-401961"></a>

## SNiagaraStackNote::FillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 54 · prototype

```
UE_API void SNiagaraStackNote::FillRowContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0402.md#sym-401927)

<a id="sym-401962"></a>

## SNiagaraStackNote::Tick

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 56 · prototype

```
UE_API void SNiagaraStackNote::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0402.md#sym-401928)

<a id="sym-401963"></a>

## SNiagaraStackNote::GetStackNoteData

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 58 · prototype

```
UE_API TOptional<FNiagaraStackNoteData> SNiagaraStackNote::GetStackNoteData() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401929)

<a id="sym-401964"></a>

## SNiagaraStackNote::EditHeaderText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 60 · prototype

```
UE_API void SNiagaraStackNote::EditHeaderText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401930)

<a id="sym-401965"></a>

## SNiagaraStackNote::EditBodyText

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 61 · prototype

```
UE_API void SNiagaraStackNote::EditBodyText() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401931)

<a id="sym-401966"></a>

## SNiagaraStackNote::CommitStackNoteHeaderUpdate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 63 · prototype

```
UE_API void SNiagaraStackNote::CommitStackNoteHeaderUpdate(const FText & Text,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0402.md#sym-401932)

<a id="sym-401967"></a>

## SNiagaraStackNote::CommitStackNoteBodyUpdate

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 64 · prototype

```
UE_API void SNiagaraStackNote::CommitStackNoteBodyUpdate(const FText & Text,ETextCommit::Type Arg)
```

[Разбор связанной реализации](symbols-0402.md#sym-401933)

<a id="sym-401968"></a>

## SNiagaraStackNote::ToggleInlineDisplay

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 66 · prototype

```
UE_API void SNiagaraStackNote::ToggleInlineDisplay() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401934)

<a id="sym-401969"></a>

## SNiagaraStackNote::DeleteStackNote

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 67 · prototype

```
UE_API void SNiagaraStackNote::DeleteStackNote() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401935)

<a id="sym-401970"></a>

## SNiagaraStackNote::GetStackNoteHeader

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 69 · prototype

```
UE_API FText SNiagaraStackNote::GetStackNoteHeader() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401936)

<a id="sym-401971"></a>

## SNiagaraStackNote::GetStackNoteBody

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 70 · prototype

```
UE_API FText SNiagaraStackNote::GetStackNoteBody() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401937)

<a id="sym-401972"></a>

## SNiagaraStackNote::GetStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 71 · prototype

```
UE_API FLinearColor SNiagaraStackNote::GetStackNoteColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401938)

<a id="sym-401973"></a>

## SNiagaraStackNote::GetSlateStackNoteColor

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 72 · prototype

```
UE_API FSlateColor SNiagaraStackNote::GetSlateStackNoteColor() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401939)

<a id="sym-401974"></a>

## SNiagaraStackNote::OnToggleInlineDisplayClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 75 · prototype

```
UE_API FReply SNiagaraStackNote::OnToggleInlineDisplayClicked() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401940)

<a id="sym-401975"></a>

## SNiagaraStackNote::OnEditHeaderButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 77 · prototype

```
UE_API FReply SNiagaraStackNote::OnEditHeaderButtonClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401941)

<a id="sym-401976"></a>

## SNiagaraStackNote::OnEditBodyButtonClicked

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 78 · prototype

```
UE_API FReply SNiagaraStackNote::OnEditBodyButtonClicked()
```

[Разбор связанной реализации](symbols-0402.md#sym-401943)

<a id="sym-401977"></a>

## SNiagaraStackNote::SummonColorPicker

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 80 · prototype

```
UE_API FReply SNiagaraStackNote::SummonColorPicker(const FGeometry & Geometry,const FPointerEvent & PointerEvent) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401945)

<a id="sym-401978"></a>

## SNiagaraStackNote::OnColorPickedCommitted

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 81 · prototype

```
UE_API void SNiagaraStackNote::OnColorPickedCommitted(FLinearColor LinearColor) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401946)

<a id="sym-401979"></a>

## SNiagaraStackNote::OnColorPickerCancelled

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 82 · prototype

```
UE_API void SNiagaraStackNote::OnColorPickerCancelled(FLinearColor LinearColor) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401947)

<a id="sym-401980"></a>

## SNiagaraStackNote::OnColorPickerClosed

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 83 · prototype

```
UE_API void SNiagaraStackNote::OnColorPickerClosed(const TSharedRef<SWindow> & Window) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401948)

<a id="sym-401981"></a>

## SNiagaraStackNote::GetEditNoteHeaderButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 85 · prototype

```
UE_API EVisibility SNiagaraStackNote::GetEditNoteHeaderButtonVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401949)

<a id="sym-401982"></a>

## SNiagaraStackNote::GetEditNoteBodyButtonVisibility

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraStackNote.h, строка 86 · prototype

```
UE_API EVisibility SNiagaraStackNote::GetEditNoteBodyButtonVisibility() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401950)

<a id="sym-401983"></a>

## SNiagaraSystemEffectTypeBar::~SNiagaraSystemEffectTypeBar

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 19 · function

```
SNiagaraSystemEffectTypeBar::~SNiagaraSystemEffectTypeBar()
```

AST · строки 19–22

```
21 Вызывает System->OnScalabilityChanged().RemoveAll(this)
```

<a id="sym-401984"></a>

## SNiagaraSystemEffectTypeBar::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 24 · function

```
void SNiagaraSystemEffectTypeBar::Construct(const FArguments & InArgs,UNiagaraSystem & InSystem)
```

AST · строки 24–70

```
26 Записывает в System значение &InSystem
27 Записывает в EffectType значение System->GetEffectType()
29 Записывает в EffectTypeValuesBox значение SNew(SWrapBox).UseAllottedSize(true)
31 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Объявляет — FSinglePropertyParams EffectTypePropertyArgs;
33 Записывает в EffectTypePropertyArgs.bHideAssetThumbnail значение true
35 Объявляет — TAttribute<int32> WidgetSwitcherIndexAttribute = TAttribute<int32>::CreateSP(this, &SNiagaraSystemEffectTypeBar::GetActiveDetailsWidgetIndex);
36 Операция — ChildSlot .Padding(5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ PropertyEditorModule.CreateSingleProperty(System.Get(), "EffectType", EffectTypePropertyArgs).ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSeparator) .Orientation(Orient_Vertical) ] + SHorizontalBox::Slot() [ SNew(SWidgetSwitcher) .WidgetIndex(WidgetSwitcherIndexAttribute) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(LOCTEXT("NoEffectTypeSelected", "No Effect Type assigned.\nEffect Types are used to provide default scalability settings that can partly be overridden.")) .AutoWrapText(true) ] + SWidgetSwitcher::Slot() [ EffectTypeValuesBox.ToSharedRef() ] ] ]
68 Вызывает UpdateEffectTypeWidgets()
69 Вызывает System->OnScalabilityChanged().AddSP(this, &SNiagaraSystemEffectTypeBar::UpdateEffectType)
```

<a id="sym-401985"></a>

## SNiagaraSystemEffectTypeBar::UpdateEffectTypeWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 72 · function

```
void SNiagaraSystemEffectTypeBar::UpdateEffectTypeWidgets()
```

AST · строки 72–142

```
74 Вызывает EffectTypeValuesBox->ClearChildren()
76 Цикл — for(TFieldIterator<FProperty> PropIt(UNiagaraEffectType::StaticClass(), EFieldIterationFlags::None); PropIt; ++PropIt)
79   Если (!PropIt->HasMetaData(TEXT("DisplayInSystemScalability")))
81     Переходит к следующей итерации — continue;
84   Объявляет — FName PropertyName = PropIt->GetFName();
85   Объявляет — FText PropertyDisplayNameText = PropIt->GetDisplayNameText();
86   Объявляет — FSinglePropertyParams PropertyParams;
87   Записывает в PropertyParams.NamePlacement значение EPropertyNamePlacement::Hidden
89   Если (PropIt->HasMetaData("ScalabilityBarDisplayName"))
91     Записывает в PropertyDisplayNameText значение PropIt->GetMetaDataText("ScalabilityBarDisplayName")
94   Объявляет — TSharedPtr<SWidget> PropertyValueWidget;
95   Записывает в PropertyValueWidget значение CreatePropertyValueWidget(*PropIt)
97   Если (PropertyValueWidget.IsValid())
99     Объявляет — FName ImageName = FName(FString("NiagaraEditor.Scalability.EffectType.") + PropertyName.ToString());
100     Объявляет — const FSlateBrush* ImageBrush = FNiagaraEditorWidgetsStyle::Get().GetBrush(ImageName);
102     Объявляет — TSharedPtr<SWidget> PropertyIconWidget = SNew(SImage) .Image(ImageBrush) .ToolTipText(PropIt->GetToolTipText());
106     Операция — EffectTypeValuesBox->AddSlot() .VAlign(VAlign_Center) .Padding(2.f, 2.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f) [ PropertyIconWidget.ToSharedRef() ] + SHorizontalBox::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.f, 1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(PropertyDisplayNameText) .ToolTipText(PropIt->GetToolTipText()) .TextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.Scalability.EffectType.Property")) ] + SVerticalBox::Slot() .Padding(2.f, 1.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ PropertyValueWidget.ToSharedRef() ] ] ]
```

<a id="sym-401986"></a>

## SNiagaraSystemEffectTypeBar::CreatePropertyValueWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 144 · function

```
TSharedPtr<SWidget> SNiagaraSystemEffectTypeBar::CreatePropertyValueWidget(FProperty * Property)
```

AST · строки 144–195

```
146 Объявляет — TSharedRef<STextBlock> ValueTextBlock = SNew(STextBlock) .TextStyle(&FNiagaraEditorWidgetsStyle::Get().GetWidgetStyle<FTextBlockStyle>("NiagaraEditor.Scalability.EffectType.Property"));
149 Если (!EffectType.IsValid())
151   Вызывает ValueTextBlock->SetText(FText::FromString("-"))
152   Вызывает ValueTextBlock->SetColorAndOpacity(FStyleColors::AccentGray)
154 Иначе
156   Вызывает ValueTextBlock->SetColorAndOpacity(FStyleColors::AccentBlue)
158   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
160     Объявляет — int32 EnumValue = *Property->ContainerPtrToValuePtr<int32>(EffectType.Get());
161     Вызывает ValueTextBlock->SetText(EnumProperty->GetEnum()->GetDisplayNameTextByValue(EnumValue))
164   Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
166     Объявляет — bool BoolValue = BoolProperty->GetPropertyValue_InContainer(EffectType.Get());
167     Вызывает ValueTextBlock->SetText(BoolValue ? FText::FromString("True") : FText::FromString("False"))
170   Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
172     Объявляет — const TObjectPtr<UObject>& ObjectPtr = ObjectProperty->GetPropertyValue_InContainer(EffectType.Get());
174     Если (ObjectPtr)
176       Если (ObjectProperty->HasMetaData("DisplayClassDisplayName"))
178         Вызывает ValueTextBlock->SetText(GetClassDisplayName(ObjectPtr.Get()))
180       Иначе
182         Вызывает ValueTextBlock->SetText(GetObjectName(ObjectPtr.Get()))
185     Иначе
187       Объявляет — UObject* NullObject = nullptr;
188       Вызывает ValueTextBlock->SetText(GetObjectName(NullObject))
189       Вызывает ValueTextBlock->SetColorAndOpacity(FStyleColors::AccentGray)
194 Возвращает ValueTextBlock
```

<a id="sym-401987"></a>

## SNiagaraSystemEffectTypeBar::GetObjectName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 197 · function

```
FText SNiagaraSystemEffectTypeBar::GetObjectName(UObject * Object) const
```

AST · строки 197–200

```
199 Возвращает IsValid(Object) ? FText::FromString(Object->GetName()) : LOCTEXT("NoObjectAssigned", "None")
```

<a id="sym-401988"></a>

## SNiagaraSystemEffectTypeBar::GetClassDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 202 · function

```
FText SNiagaraSystemEffectTypeBar::GetClassDisplayName(UObject * Object) const
```

AST · строки 202–205

```
204 Возвращает IsValid(Object) ? Object->GetClass()->GetDisplayNameText() : LOCTEXT("NoClassAvailable", "None")
```

<a id="sym-401989"></a>

## SNiagaraSystemEffectTypeBar::GetActiveDetailsWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 207 · function

```
int32 SNiagaraSystemEffectTypeBar::GetActiveDetailsWidgetIndex() const
```

AST · строки 207–215

```
209 Если (System->GetEffectType())
211   Возвращает 1
214 Возвращает 0
```

<a id="sym-401990"></a>

## SNiagaraSystemEffectTypeBar::UpdateEffectType

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.cpp, строка 217 · function

```
void SNiagaraSystemEffectTypeBar::UpdateEffectType()
```

AST · строки 217–221

```
219 Записывает в EffectType значение System->GetEffectType()
220 Вызывает UpdateEffectTypeWidgets()
```

<a id="sym-401991"></a>

## SNiagaraSystemEffectTypeBar::SLATE_BEGIN_ARGS

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 15 · function

```
SNiagaraSystemEffectTypeBar::SLATE_BEGIN_ARGS(SNiagaraSystemEffectTypeBar)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-401992"></a>

## SNiagaraSystemEffectTypeBar::~SNiagaraSystemEffectTypeBar

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 19 · prototype

```
SLATE_END_ARGS () SNiagaraSystemEffectTypeBar::~SNiagaraSystemEffectTypeBar()
```

Реализация для этой записи пока не установлена.

<a id="sym-401993"></a>

## SNiagaraSystemEffectTypeBar::Construct

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 21 · prototype

```
void SNiagaraSystemEffectTypeBar::Construct(const FArguments & InArgs,UNiagaraSystem & InSystem)
```

[Разбор связанной реализации](symbols-0402.md#sym-401984)

<a id="sym-401994"></a>

## SNiagaraSystemEffectTypeBar::UpdateEffectTypeWidgets

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 22 · prototype

```
void SNiagaraSystemEffectTypeBar::UpdateEffectTypeWidgets()
```

[Разбор связанной реализации](symbols-0402.md#sym-401985)

<a id="sym-401995"></a>

## SNiagaraSystemEffectTypeBar::CreatePropertyValueWidget

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 24 · prototype

```
TSharedPtr<SWidget> SNiagaraSystemEffectTypeBar::CreatePropertyValueWidget(FProperty * Property)
```

[Разбор связанной реализации](symbols-0402.md#sym-401986)

<a id="sym-401996"></a>

## SNiagaraSystemEffectTypeBar::GetObjectName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 27 · prototype

```
FText SNiagaraSystemEffectTypeBar::GetObjectName(UObject * Object) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401987)

<a id="sym-401997"></a>

## SNiagaraSystemEffectTypeBar::GetClassDisplayName

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 28 · prototype

```
FText SNiagaraSystemEffectTypeBar::GetClassDisplayName(UObject * Object) const
```

[Разбор связанной реализации](symbols-0402.md#sym-401988)

<a id="sym-401998"></a>

## SNiagaraSystemEffectTypeBar::GetActiveDetailsWidgetIndex

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 29 · prototype

```
int32 SNiagaraSystemEffectTypeBar::GetActiveDetailsWidgetIndex() const
```

[Разбор связанной реализации](symbols-0402.md#sym-401989)

<a id="sym-401999"></a>

## SNiagaraSystemEffectTypeBar::UpdateEffectType

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/SNiagaraSystemEffectTypeBar.h, строка 30 · prototype

```
void SNiagaraSystemEffectTypeBar::UpdateEffectType()
```

[Разбор связанной реализации](symbols-0402.md#sym-401990)

<a id="sym-402000"></a>

## FNiagaraStackPropertyRowUtilities::CreateOnFillRowContextMenu

Plugins/FX/Niagara/Source/NiagaraEditorWidgets/Private/Stack/NiagaraStackPropertyRowUtilities.cpp, строка 12 · function

```
SNiagaraStackTableRow::FOnFillRowContextMenu FNiagaraStackPropertyRowUtilities::CreateOnFillRowContextMenu(UNiagaraStackPropertyRow & PropertyRow,const FNodeWidgetActions & GeneratedPropertyNodeWidgetActions)
```

AST · строки 12–15

```
14 Возвращает SNiagaraStackTableRow::FOnFillRowContextMenu::CreateStatic(&OnFillPropertyRowContextMenu, TWeakObjectPtr<UNiagaraStackPropertyRow>(&PropertyRow), GeneratedPropertyNodeWidgetActions)
```

