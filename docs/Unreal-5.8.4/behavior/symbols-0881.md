# Записи 880001–881000

[По модулям](README.md) · [Предыдущий том](symbols-0880.md) · [Следующий том](symbols-0882.md)

<a id="sym-880001"></a>

## SDMMaterialDesigner::OnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 105 · prototype

```
void SDMMaterialDesigner::OnSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0880.md#sym-879967)

Комментарий исходника

```
Events
```

<a id="sym-880002"></a>

## SDMMaterialDesigner::OnLayoutChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 107 · prototype

```
void SDMMaterialDesigner::OnLayoutChanged()
```

[Разбор связанной реализации](symbols-0880.md#sym-879968)

<a id="sym-880003"></a>

## SDMMaterialDesigner::SetEditorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 109 · prototype

```
bool SDMMaterialDesigner::SetEditorLayout(EDMMaterialEditorLayout InLayout,UDynamicMaterialModelBase * InMaterialModelBase,UDynamicMaterialModelBase * InCurrentPreviewMaterial)
```

[Разбор связанной реализации](symbols-0880.md#sym-879969)

<a id="sym-880004"></a>

## SDMMaterialDesigner::SetEditorLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialDesigner.h, строка 112 · prototype

```
bool SDMMaterialDesigner::SetEditorLayout(EDMMaterialEditorLayout InLayout,const FDMObjectMaterialProperty & InObjectMaterialProperty,UDynamicMaterialModelBase * InCurrentPreviewMaterial)
```

[Разбор связанной реализации](symbols-0880.md#sym-879970)

<a id="sym-880005"></a>

## FDMKeyTracker::FDMKeyTracker

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 63 · function

```
FDMKeyTracker::FDMKeyTracker(const FKey & InTrackedKey)
```

AST · строки 63–68

```
64 Инициализирует — : TrackedKey(InTrackedKey) , bKeyDown(false)
66 Пустое тело функции.
```

<a id="sym-880006"></a>

## FDMKeyTracker::GetTrackedKey

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 70 · function

```
const FKey & FDMKeyTracker::GetTrackedKey() const
```

Границы Ctags · строки 70–73

```
72 Возвращает TrackedKey
```

<a id="sym-880007"></a>

## FDMKeyTracker::IsKeyDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 75 · function

```
bool FDMKeyTracker::IsKeyDown() const
```

AST · строки 75–78

```
77 Возвращает bKeyDown
```

<a id="sym-880008"></a>

## FDMKeyTracker::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 81 · function

```
void FDMKeyTracker::Tick(const float InDeltaTime,FSlateApplication & InSlateApp,TSharedRef<ICursor> InCursor)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-880009"></a>

## FDMKeyTracker::HandleKeyDownEvent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 85 · function

```
bool FDMKeyTracker::HandleKeyDownEvent(FSlateApplication & InSlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 85–93

```
87 Если (InKeyEvent.GetKey() == TrackedKey)
89   Записывает в bKeyDown значение true
92 Возвращает false
```

<a id="sym-880010"></a>

## FDMKeyTracker::HandleKeyUpEvent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 96 · function

```
bool FDMKeyTracker::HandleKeyUpEvent(FSlateApplication & InSlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 96–104

```
98 Если (InKeyEvent.GetKey() == TrackedKey)
100   Записывает в bKeyDown значение false
103 Возвращает false
```

<a id="sym-880011"></a>

## FDMKeyTracker::GetDebugName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 106 · function

```
const TCHAR * FDMKeyTracker::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FDMKeyTracker". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TEXT("FDMKeyTracker")
```

<a id="sym-880012"></a>

## SDMMaterialEditor::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 117 · function

```
void SDMMaterialEditor::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 117–119

```
118 Пустое тело функции.
```

<a id="sym-880013"></a>

## SDMMaterialEditor::SDMMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 121 · function

```
SDMMaterialEditor::SDMMaterialEditor()
```

AST · строки 121–135

```
122 Инициализирует — : SplitterSlot(nullptr) , CommandList(MakeShared<FUICommandList>()) , PreviewMaterialManager(MakeShared<FDMPreviewMaterialManager>()) , bSkipApplyOnCompile(false)
127 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
129   Если (Settings->ShouldAutomaticallyApplyToSourceOnPreviewCompile())
132     Записывает в bSkipApplyOnCompile значение true
```

<a id="sym-880014"></a>

## SDMMaterialEditor::~SDMMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 137 · function

```
SDMMaterialEditor::~SDMMaterialEditor()
```

AST · строки 137–159

```
139 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
140 Вызывает CloseMaterialPreviewTab()
141 Вызывает DestroyMaterialPreviewToolTip()
143 Если (KeyTracker_V.IsValid() && FSlateApplication::IsInitialized())
145   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(KeyTracker_V.ToSharedRef())
148 Если (!FDynamicMaterialModule::AreUObjectsSafe())
150   Завершает вызов без значения
153 Вызывает UnbindEditorOnlyDataUpdate()
155 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
157   Вызывает Settings->GetOnSettingsChanged().RemoveAll(this)
```

<a id="sym-880015"></a>

## SDMMaterialEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 161 · function

```
void SDMMaterialEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 161–200

```
163 Записывает в DesignerWidgetWeak значение InDesignerWidget
165 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::GlobalSettings
166 Записывает в SelectionContext.Property значение EDMMaterialPropertyType::None
168 Вызывает SelectionContext.PageHistory.Add(FDMMaterialEditorPage::GlobalSettings)
169 Записывает в SelectionContext.PageHistoryCount значение 1
172 Вызывает SelectionContext.PageHistory.Reserve(20)
174 Вызывает SetCanTick(false)
176 Записывает в ContentSlot значение TDMWidgetSlot<SWidget>(SharedThis(this), 0, SNullWidget::NullWidget)
178 Если (InArgs._MaterialProperty.IsSet())
180   Вызывает SetObjectMaterialProperty(InArgs._MaterialProperty.GetValue(), InArgs._PreviewMaterialModelBase)
182 Иначе
182   Если (IsValid(InArgs._MaterialModelBase))
184     Вызывает SetMaterialModelBase(InArgs._MaterialModelBase, InArgs._PreviewMaterialModelBase)
186   Иначе
188     Вызывает ensureMsgf(false, TEXT("No valid material model passed to Material DesignerWidget Editor."))
191 Вызывает FCoreDelegates::OnEnginePreExit.AddSP(this, &SDMMaterialEditor::OnEnginePreExit)
193 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
195   Вызывает Settings->GetOnSettingsChanged().AddSP(this, &SDMMaterialEditor::OnSettingsChanged)
198 Записывает в KeyTracker_V значение MakeShared<FDMKeyTracker>(EKeys::V)
199 Вызывает FSlateApplication::Get().RegisterInputPreProcessor(KeyTracker_V)
```

<a id="sym-880016"></a>

## SDMMaterialEditor::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 202 · function

```
TSharedPtr<SDMMaterialDesigner> SDMMaterialEditor::GetDesignerWidget() const
```

Возвращает результат DesignerWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает DesignerWidgetWeak.Pin()
```

<a id="sym-880017"></a>

## SDMMaterialEditor::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 207 · function

```
UDynamicMaterialModelBase * SDMMaterialEditor::GetOriginalMaterialModelBase() const
```

Возвращает результат OriginalMaterialModelBaseWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает OriginalMaterialModelBaseWeak.Get()
```

<a id="sym-880018"></a>

## SDMMaterialEditor::GetPreviewMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 212 · function

```
UDynamicMaterialModelBase * SDMMaterialEditor::GetPreviewMaterialModelBase() const
```

Возвращает результат PreviewMaterialModelBase.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает PreviewMaterialModelBase.Get()
```

<a id="sym-880019"></a>

## SDMMaterialEditor::SetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 217 · function

```
void SDMMaterialEditor::SetMaterialModelBase(UDynamicMaterialModelBase * InMaterialModelBase,UDynamicMaterialModelBase * InPreviewMaterialModelBase)
```

AST · строки 217–260

```
219 Записывает в OriginalMaterialModelBaseWeak значение InMaterialModelBase
221 Если (!InMaterialModelBase)
223   Записывает в PreviewMaterialModelBase значение nullptr
225 Иначе
225   Если (InPreviewMaterialModelBase)
227     Записывает в PreviewMaterialModelBase значение InPreviewMaterialModelBase
228     Вызывает PreviewMaterialModelBase->MarkOriginalUpdated()
230   Иначе
232     Записывает в PreviewMaterialModelBase значение UDMMaterialModelFunctionLibrary::CreatePreviewModel(InMaterialModelBase)
234     Объявляет — UDynamicMaterialInstanceFactory* Factory = NewObject<UDynamicMaterialInstanceFactory>();
236     Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(Factory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), GetTransientPackage(), NAME_None, RF_Transactional, PreviewMaterialModelBase, nullptr ));
245     Записывает в PreviewMaterialInstance значение NewInstance
247     Вызывает PreviewMaterialModelBase->MarkOriginalUpdated()
250 Вызывает EditGlobalSettings()
252 Вызывает CreateLayout()
254 Вызывает UnbindEditorOnlyDataUpdate()
256 Если (PreviewMaterialModelBase)
258   Вызывает BindEditorOnlyDataUpdate(PreviewMaterialModelBase)
```

<a id="sym-880020"></a>

## SDMMaterialEditor::GetPreviewMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 262 · function

```
UDynamicMaterialModel * SDMMaterialEditor::GetPreviewMaterialModel() const
```

AST · строки 262–270

```
264 Если (UDynamicMaterialModelBase* MaterialModelBase = GetPreviewMaterialModelBase())
266   Возвращает MaterialModelBase->ResolveMaterialModel()
269 Возвращает nullptr
```

<a id="sym-880021"></a>

## SDMMaterialEditor::IsDynamicModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 272 · function

```
bool SDMMaterialEditor::IsDynamicModel() const
```

AST · строки 272–275

```
274 Возвращает !!Cast<UDynamicMaterialModelDynamic>(GetPreviewMaterialModelBase())
```

<a id="sym-880022"></a>

## SDMMaterialEditor::GetMaterialObjectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 277 · function

```
const FDMObjectMaterialProperty * SDMMaterialEditor::GetMaterialObjectProperty() const
```

AST · строки 277–285

```
279 Если (ObjectMaterialPropertyOpt.IsSet())
281   Возвращает &ObjectMaterialPropertyOpt.GetValue()
284 Возвращает nullptr
```

<a id="sym-880023"></a>

## SDMMaterialEditor::SetObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 287 · function

```
void SDMMaterialEditor::SetObjectMaterialProperty(const FDMObjectMaterialProperty & InObjectProperty,UDynamicMaterialModelBase * InPreviewMaterialModelBase)
```

AST · строки 287–299

```
289 Объявляет — UDynamicMaterialModelBase* MaterialModelBase = InObjectProperty.GetMaterialModelBase();
291 Если (!ensureMsgf(MaterialModelBase, TEXT("Invalid object material property value.")))
293   Вызывает ClearSlots()
294   Завершает вызов без значения
297 Записывает в ObjectMaterialPropertyOpt значение InObjectProperty
298 Вызывает SetMaterialModelBase(MaterialModelBase, InPreviewMaterialModelBase)
```

<a id="sym-880024"></a>

## SDMMaterialEditor::GetMaterialActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 301 · function

```
AActor * SDMMaterialEditor::GetMaterialActor() const
```

AST · строки 301–309

```
303 Если (ObjectMaterialPropertyOpt.IsSet())
305   Возвращает ObjectMaterialPropertyOpt.GetValue().GetTypedOuter<AActor>()
308 Возвращает nullptr
```

<a id="sym-880025"></a>

## SDMMaterialEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 311 · function

```
UDMMaterialComponent * SDMMaterialEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

AST · строки 311–328

```
313 Если (!PreviewMaterialModelBase)
315   Возвращает nullptr
318 Объявляет — UDynamicMaterialModelBase* OriginalMaterialModelBase = GetOriginalMaterialModelBase();
320 Если (!OriginalMaterialModelBase)
322   Возвращает nullptr
325 Объявляет — const FString RelativePath = InPreviewComponent->GetPathName(PreviewMaterialModelBase);
327 Возвращает UDMMaterialModelFunctionLibrary::FindSubobject<UDMMaterialComponent>(OriginalMaterialModelBase, *RelativePath)
```

<a id="sym-880026"></a>

## SDMMaterialEditor::GetEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 330 · function

```
EDMMaterialEditorMode SDMMaterialEditor::GetEditMode() const
```

AST · строки 330–333

```
332 Возвращает SelectionContext.EditorMode
```

<a id="sym-880027"></a>

## SDMMaterialEditor::SetMaterialActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 335 · function

```
void SDMMaterialEditor::SetMaterialActor(AActor * InActor)
```

AST · строки 335–345

```
337 Если (GetMaterialActor() == InActor)
339   Завершает вызов без значения
342 Объявляет — TSharedRef<SDMToolBar> NewToolBar = SNew(SDMToolBar, SharedThis(this), FDMObjectMaterialProperty(InActor, 0));
344 Операция — ToolBarSlot << NewToolBar
```

<a id="sym-880028"></a>

## SDMMaterialEditor::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 347 · function

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialEditor::GetSlotEditorWidget() const
```

Применяет унарный оператор & к SlotEditorSlot и возвращает результат.

AST · строки 347–350

```
349 Возвращает &SlotEditorSlot
```

<a id="sym-880029"></a>

## SDMMaterialEditor::GetComponentEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 352 · function

```
TSharedPtr<SDMMaterialComponentEditor> SDMMaterialEditor::GetComponentEditorWidget() const
```

Применяет унарный оператор & к ComponentEditorSlot и возвращает результат.

AST · строки 352–355

```
354 Возвращает &ComponentEditorSlot
```

<a id="sym-880030"></a>

## SDMMaterialEditor::SlotSelectedSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 357 · function

```
UDMMaterialSlot * SDMMaterialEditor::SlotSelectedSlot() const
```

Возвращает результат SelectionContext.Slot.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает SelectionContext.Slot.Get()
```

<a id="sym-880031"></a>

## SDMMaterialEditor::GetSelectedComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 362 · function

```
UDMMaterialComponent * SDMMaterialEditor::GetSelectedComponent() const
```

Возвращает результат SelectionContext.Component.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает SelectionContext.Component.Get()
```

<a id="sym-880032"></a>

## SDMMaterialEditor::GetSelectedPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 367 · function

```
EDMMaterialPropertyType SDMMaterialEditor::GetSelectedPropertyType() const
```

AST · строки 367–370

```
369 Возвращает SelectionContext.Property
```

<a id="sym-880033"></a>

## SDMMaterialEditor::SelectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 372 · function

```
void SDMMaterialEditor::SelectProperty(EDMMaterialPropertyType InProperty,bool bInForceRefresh)
```

AST · строки 372–397

```
374 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::EditSlot && SelectionContext.Property == InProperty && !bInForceRefresh)
376   Завершает вызов без значения
379 Записывает в SelectionContext.bModeChanged значение bInForceRefresh || (SelectionContext.EditorMode != EDMMaterialEditorMode::EditSlot)
381 Вызывает SelectProperty_Impl(InProperty)
383 Вызывает PageHistoryAdd({EDMMaterialEditorMode::EditSlot, InProperty})
385 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(GetPreviewMaterialModelBase()))
387   Объявляет — UDMMaterialSlot* CurrentSlot = SelectionContext.Slot.Get();
389   Если (!CurrentSlot || !EditorOnlyData->GetMaterialPropertiesForSlot(CurrentSlot).Contains(InProperty))
391     Если (UDMMaterialSlot* PropertySlot = EditorOnlyData->GetSlotForMaterialProperty(InProperty))
393       Вызывает EditSlot(PropertySlot)
```

<a id="sym-880034"></a>

## SDMMaterialEditor::GetCommandList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 399 · function

```
const TSharedRef<FUICommandList> & SDMMaterialEditor::GetCommandList() const
```

Границы Ctags · строки 399–402

```
401 Возвращает CommandList
```

<a id="sym-880035"></a>

## SDMMaterialEditor::GetPreviewMaterialManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 404 · function

```
TSharedRef<FDMPreviewMaterialManager> SDMMaterialEditor::GetPreviewMaterialManager() const
```

AST · строки 404–407

```
406 Возвращает PreviewMaterialManager
```

<a id="sym-880036"></a>

## SDMMaterialEditor::EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 409 · function

```
void SDMMaterialEditor::EditSlot(UDMMaterialSlot * InSlot,bool bInForceRefresh)
```

AST · строки 409–442

```
411 Если (!bInForceRefresh && SlotEditorSlot.IsValid() && SlotEditorSlot->GetSlot() == InSlot)
413   Завершает вызов без значения
416 Записывает в SelectionContext.bModeChanged значение bInForceRefresh || (SelectionContext.EditorMode != EDMMaterialEditorMode::EditSlot)
418 Вызывает EditSlot_Impl(InSlot)
420 Вызывает SelectionContext.Component.Reset()
422 Если (!InSlot)
424   Завершает вызов без значения
427 Объявляет — UDMMaterialLayerObject* SelectedLayer = SelectionContext.Layer.Get();
429 Если (SelectedLayer && SelectedLayer->GetSlot() == InSlot)
431   Завершает вызов без значения
434 Перебор — for (const TObjectPtr<UDMMaterialLayerObject>& Layer : InSlot->GetLayers())
436   Если (UDMMaterialStage* Stage = Layer->GetFirstValidStage(EDMMaterialLayerStage::All))
438     Вызывает EditComponent(Stage)
439     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880037"></a>

## SDMMaterialEditor::EditComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 444 · function

```
void SDMMaterialEditor::EditComponent(UDMMaterialComponent * InComponent,bool bInForceRefresh)
```

AST · строки 444–452

```
446 Если (!bInForceRefresh && ComponentEditorSlot.IsValid() && ComponentEditorSlot->GetComponent() == InComponent)
448   Завершает вызов без значения
451 Вызывает EditComponent_Impl(InComponent)
```

<a id="sym-880038"></a>

## SDMMaterialEditor::EditGlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 454 · function

```
void SDMMaterialEditor::EditGlobalSettings(bool bInForceRefresh)
```

AST · строки 454–466

```
456 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::GlobalSettings && !bInForceRefresh)
458   Завершает вызов без значения
461 Записывает в SelectionContext.bModeChanged значение bInForceRefresh || (SelectionContext.EditorMode != EDMMaterialEditorMode::GlobalSettings)
463 Вызывает PageHistoryAdd(FDMMaterialEditorPage::GlobalSettings)
465 Вызывает EditGlobalSettings_Impl()
```

<a id="sym-880039"></a>

## SDMMaterialEditor::EditProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 468 · function

```
void SDMMaterialEditor::EditProperties(bool bInForceRefresh)
```

AST · строки 468–480

```
470 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::Properties && !bInForceRefresh)
472   Завершает вызов без значения
475 Записывает в SelectionContext.bModeChanged значение bInForceRefresh || (SelectionContext.EditorMode != EDMMaterialEditorMode::Properties)
477 Вызывает PageHistoryAdd(FDMMaterialEditorPage::Properties)
479 Вызывает EditProperties_Impl()
```

<a id="sym-880040"></a>

## SDMMaterialEditor::OnLayerSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 482 · function

```
void SDMMaterialEditor::OnLayerSelected(const TSharedRef<SDMMaterialSlotLayerView> & InSlotView,const TSharedPtr<FDMMaterialLayerReference> & InLayerView)
```

AST · строки 482–486

```
485 Записывает в SelectionContext.Layer значение InLayerView.IsValid() ? InLayerView->GetLayer() : nullptr
```

<a id="sym-880041"></a>

## SDMMaterialEditor::OnStageSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 488 · function

```
void SDMMaterialEditor::OnStageSelected(const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem,UDMMaterialStage * InStage)
```

Передаёт управление EditComponent с аргументами InStage. Сам вызов записан как отдельная инструкция.

AST · строки 488–491

```
490 Вызывает EditComponent(InStage)
```

<a id="sym-880042"></a>

## SDMMaterialEditor::OnEffectSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 493 · function

```
void SDMMaterialEditor::OnEffectSelected(const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InEffect)
```

Передаёт управление EditComponent с аргументами InEffect. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает EditComponent(InEffect)
```

<a id="sym-880043"></a>

## SDMMaterialEditor::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 498 · function

```
void SDMMaterialEditor::OpenMaterialPreviewTab()
```

AST · строки 498–550

```
500 Если (!PreviewMaterialModelBase)
502   Завершает вызов без значения
505 Вызывает CloseMaterialPreviewTab()
507 Вызывает FSlateApplication::Get().CloseToolTip()
509 Объявляет — const FName TabId = TEXT("MaterialPreviewTab");
511 Если (!FGlobalTabmanager::Get()->HasTabSpawner(TabId))
513   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( TabId, FOnSpawnTab::CreateLambda( [TabId](const FSpawnTabArgs& InArgs) { TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(FText::FromName(TabId)) .LabelSuffix(LOCTEXT("TabSuffix", "Material Preview")); DockTab->SetTabIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()).GetIcon()); return DockTab; } ) )
530 Записывает в MaterialPreviewTab значение FGlobalTabmanager::Get()->TryInvokeTab(TabId)
531 Вызывает MaterialPreviewTab->ActivateInParent(ETabActivationCause::SetDirectly)
532 Вызывает MaterialPreviewTab->SetLabel(FText::FromString(PreviewMaterialModelBase->GetPathName()))
533 Вызывает MaterialPreviewTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateSPLambda( this, [this](TSharedRef<SDockTab> InDockTab) { MaterialPreviewTabSlot.ClearWidget(); }))
540 Объявляет — TSharedRef<SBox> Wrapper = SNew(SBox);
542 Записывает в MaterialPreviewTabSlot значение TDMWidgetSlot<SWidget>( Wrapper, 0, SNew(SDMMaterialPreview, SharedThis(this), PreviewMaterialModelBase) .IsPopout(true) )
549 Вызывает MaterialPreviewTab->SetContent(Wrapper)
```

<a id="sym-880044"></a>

## SDMMaterialEditor::OpenMaterialPreviewTab::__anon53f53cc80102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 517 · function

```
SDMMaterialEditor::OpenMaterialPreviewTab::__anon53f53cc80102(const FSpawnTabArgs& InArgs)
```

Лямбда AST · строки 517–525

```
516 Захват лямбды — [TabId]
518 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(FText::FromName(TabId)) .LabelSuffix(LOCTEXT("TabSuffix", "Material Preview"));
522 Вызывает DockTab->SetTabIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()).GetIcon())
524 Возвращает DockTab
```

<a id="sym-880045"></a>

## SDMMaterialEditor::OpenMaterialPreviewTab::__anon53f53cc80202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 536 · function

```
SDMMaterialEditor::OpenMaterialPreviewTab::__anon53f53cc80202(TSharedRef<SDockTab> InDockTab)
```

Лямбда AST · строки 536–538

```
535 Захват лямбды — [this]
537 Вызывает MaterialPreviewTabSlot.ClearWidget()
```

<a id="sym-880046"></a>

## SDMMaterialEditor::CloseMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 552 · function

```
void SDMMaterialEditor::CloseMaterialPreviewTab()
```

AST · строки 552–560

```
554 Если (MaterialPreviewTab.IsValid())
556   Вызывает MaterialPreviewTabSlot.ClearWidget()
557   Вызывает MaterialPreviewTab->RequestCloseTab()
558   Вызывает MaterialPreviewTab.Reset()
```

<a id="sym-880047"></a>

## SDMMaterialEditor::GetMaterialPreviewToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 562 · function

```
TSharedPtr<IToolTip> SDMMaterialEditor::GetMaterialPreviewToolTip()
```

AST · строки 562–609

```
564 Если (!PreviewMaterialModelBase)
566   Возвращает nullptr
569 Объявляет — UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get();
571 Если (!Settings)
573   Возвращает nullptr
576 Вызывает DestroyMaterialPreviewToolTip()
578 Объявляет — TSharedRef<SBox> Wrapper = SNew(SBox) .WidthOverride(TAttribute<FOptionalSize>::CreateWeakLambda( Settings, [Settings] { return Settings->ThumbnailSize; } )) .HeightOverride(TAttribute<FOptionalSize>::CreateWeakLambda( Settings, [Settings] { return Settings->ThumbnailSize; } ));
594 Записывает в MaterialPreviewToolTipSlot значение TDMWidgetSlot<SWidget>( Wrapper, 0, SNew(SDMMaterialPreview, SharedThis(this), PreviewMaterialModelBase) .ShowMenu(false) )
601 Записывает в MaterialPreviewToolTip значение SNew(SToolTip) .IsInteractive(false) .BorderImage(FCoreStyle::Get().GetBrush("ToolTip.Background")) [ Wrapper ]
608 Возвращает MaterialPreviewToolTip.ToSharedRef()
```

<a id="sym-880048"></a>

## SDMMaterialEditor::GetMaterialPreviewToolTip::__anon53f53cc80302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 582 · function

```
SDMMaterialEditor::GetMaterialPreviewToolTip::__anon53f53cc80302
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [Settings]
583 Возвращает Settings->ThumbnailSize
```

<a id="sym-880049"></a>

## SDMMaterialEditor::GetMaterialPreviewToolTip::__anon53f53cc80402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 589 · function

```
SDMMaterialEditor::GetMaterialPreviewToolTip::__anon53f53cc80402
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [Settings]
590 Возвращает Settings->ThumbnailSize
```

<a id="sym-880050"></a>

## SDMMaterialEditor::DestroyMaterialPreviewToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 611 · function

```
void SDMMaterialEditor::DestroyMaterialPreviewToolTip()
```

AST · строки 611–618

```
613 Если (MaterialPreviewToolTip.IsValid())
615   Вызывает MaterialPreviewToolTipSlot.ClearWidget()
616   Вызывает MaterialPreviewToolTip.Reset()
```

<a id="sym-880051"></a>

## SDMMaterialEditor::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 620 · function

```
void SDMMaterialEditor::Validate()
```

AST · строки 620–661

```
622 Если (!FDynamicMaterialModule::AreUObjectsSafe())
624   Завершает вызов без значения
627 Объявляет — UDynamicMaterialModelBase* OriginalMaterialModelBase = GetOriginalMaterialModelBase();
629 Если (!IsValid(OriginalMaterialModelBase) || !IsValid(PreviewMaterialModelBase))
631   Вызывает Close()
632   Завершает вызов без значения
635 Если (ObjectMaterialPropertyOpt.IsSet() && ObjectMaterialPropertyOpt->IsValid())
637   Объявляет — const FDMObjectMaterialProperty& ObjectMaterialProperty = ObjectMaterialPropertyOpt.GetValue();
638   Объявляет — UDynamicMaterialModelBase* MaterialModelBaseFromProperty = ObjectMaterialProperty.GetMaterialModelBase();
640   Если (!UDMMaterialModelFunctionLibrary::IsModelValid(OriginalMaterialModelBase))
642     Записывает в MaterialModelBaseFromProperty значение nullptr
645   Если (OriginalMaterialModelBase != MaterialModelBaseFromProperty)
647     Если (TSharedPtr<SDMMaterialDesigner> DesignerWidget = DesignerWidgetWeak.Pin())
649       Вызывает DesignerWidget->OpenObjectMaterialProperty(ObjectMaterialProperty)
650       Завершает вызов без значения
654 Иначе
654   Если (!UDMMaterialModelFunctionLibrary::IsModelValid(OriginalMaterialModelBase))
656     Вызывает Close()
657     Завершает вызов без значения
660 Вызывает ValidateSlots()
```

<a id="sym-880052"></a>

## SDMMaterialEditor::GetOnEditedSlotChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 663 · function

```
SDMMaterialEditor::FOnEditedSlotChanged::RegistrationType & SDMMaterialEditor::GetOnEditedSlotChanged()
```

Границы Ctags · строки 663–666

```
665 Возвращает OnEditedSlotChanged
```

<a id="sym-880053"></a>

## SDMMaterialEditor::GetOnEditedComponentChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 668 · function

```
SDMMaterialEditor::FOnEditedComponentChanged::RegistrationType & SDMMaterialEditor::GetOnEditedComponentChanged()
```

Границы Ctags · строки 668–671

```
670 Возвращает OnEditedComponentChanged
```

<a id="sym-880054"></a>

## SDMMaterialEditor::SupportsKeyboardFocus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 673 · function

```
bool SDMMaterialEditor::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 673–676

```
675 Возвращает true
```

<a id="sym-880055"></a>

## SDMMaterialEditor::OnKeyDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 678 · function

```
FReply SDMMaterialEditor::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 678–707

```
681 Если (CheckOpacityInput(InKeyEvent))
683   Возвращает FReply::Handled()
686 Если (CommandList->ProcessCommandBindings(InKeyEvent))
688   Возвращает FReply::Handled()
693 Объявляет — const TArray<TSharedRef<const FInputChord>> DeleteChords = { FGenericCommands::Get().Delete->GetActiveChord(EMultipleKeyBindingIndex::Primary), FGenericCommands::Get().Delete->GetActiveChord(EMultipleKeyBindingIndex::Secondary) };
698 Перебор — for (const TSharedRef<const FInputChord>& DeleteChord : DeleteChords)
700   Если (DeleteChord->Key == InKeyEvent.GetKey())
702     Возвращает FReply::Handled()
706 Возвращает FReply::Unhandled()
```

<a id="sym-880056"></a>

## SDMMaterialEditor::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 709 · function

```
FReply SDMMaterialEditor::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

AST · строки 709–717

```
711 Если (CommandList->ProcessCommandBindings(InPointerEvent))
713   Возвращает FReply::Handled()
716 Возвращает SCompoundWidget::OnMouseButtonDown(InGeometry, InPointerEvent)
```

<a id="sym-880057"></a>

## SDMMaterialEditor::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 719 · function

```
void SDMMaterialEditor::PostUndo(bool bInSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 719–722

```
721 Вызывает OnUndo()
```

<a id="sym-880058"></a>

## SDMMaterialEditor::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 724 · function

```
void SDMMaterialEditor::PostRedo(bool bInSuccess)
```

Передаёт управление OnUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 724–727

```
726 Вызывает OnUndo()
```

<a id="sym-880059"></a>

## SDMMaterialEditor::AddReferencedObjects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 729 · function

```
void SDMMaterialEditor::AddReferencedObjects(FReferenceCollector & InCollector)
```

AST · строки 729–740

```
731 Если (PreviewMaterialInstance)
733   Вызывает InCollector.AddReferencedObject(PreviewMaterialInstance)
736 Если (PreviewMaterialModelBase)
738   Вызывает InCollector.AddReferencedObject(PreviewMaterialModelBase)
```

<a id="sym-880060"></a>

## SDMMaterialEditor::GetReferencerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 742 · function

```
FString SDMMaterialEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDMMaterialEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает TEXT("SDMMaterialEditor")
```

<a id="sym-880061"></a>

## SDMMaterialEditor::GetSaveablePackage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 747 · function

```
UPackage * SDMMaterialEditor::GetSaveablePackage(UObject * InObject)
```

AST · строки 747–762

```
749 Если (!IsValid(InObject))
751   Возвращает nullptr
754 Объявляет — UPackage* Package = InObject->GetPackage();
756 Если (!Package || Package->HasAllFlags(RF_Transient))
758   Возвращает nullptr
761 Возвращает Package
```

<a id="sym-880062"></a>

## SDMMaterialEditor::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 764 · function

```
void SDMMaterialEditor::BindCommands(SDMMaterialSlotEditor * InSlotEditor)
```

AST · строки 764–845

```
766 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
767 Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
769 Записывает в CommandList значение MakeShared<FUICommandList>()
771 Вызывает CommandList->MapAction( DMEditorCommands.NavigateForward, FExecuteAction::CreateSP(this, &SDMMaterialEditor::NavigateForward_Execute), FCanExecuteAction::CreateSP(this, &SDMMaterialEditor::NavigateForward_CanExecute) )
777 Вызывает CommandList->MapAction( DMEditorCommands.NavigateBack, FExecuteAction::CreateSP(this, &SDMMaterialEditor::NavigateBack_Execute), FCanExecuteAction::CreateSP(this, &SDMMaterialEditor::NavigateBack_CanExecute) )
783 Вызывает CommandList->MapAction( DMEditorCommands.AddDefaultLayer, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::AddNewLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanAddNewLayer) )
789 Вызывает CommandList->MapAction( DMEditorCommands.InsertDefaultLayerAbove, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::InsertNewLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanInsertNewLayer) )
795 Перебор — for (const TPair<FKey, FDynamicMaterialEditorCommands::FOpacityCommand>& OpacityCommandPair : DMEditorCommands.SetOpacities)
797   Объявляет — const float Opacity = OpacityCommandPair.Value.Opacity;
798   Объявляет — const TSharedPtr<FUICommandInfo>& OpacityCommand = OpacityCommandPair.Value.Command;
800   Вызывает CommandList->MapAction( OpacityCommand, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::SetOpacity_Execute, Opacity), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::SetOpacity_CanExecute) )
807 Вызывает CommandList->MapAction( GenericCommands.Copy, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CopySelectedLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanCopySelectedLayer) )
813 Вызывает CommandList->MapAction( GenericCommands.Cut, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CutSelectedLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanCutSelectedLayer) )
819 Вызывает CommandList->MapAction( GenericCommands.Paste, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::PasteLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanPasteLayer) )
825 Вызывает CommandList->MapAction( GenericCommands.Duplicate, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::DuplicateSelectedLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanDuplicateSelectedLayer) )
831 Вызывает CommandList->MapAction( GenericCommands.Delete, FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::DeleteSelectedLayer), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::CanDeleteSelectedLayer) )
837 Цикл — for (int32 LayerIndex = 0; LayerIndex < DMEditorCommands.SelectLayers.Num(); ++LayerIndex)
839   Вызывает CommandList->MapAction( DMEditorCommands.SelectLayers[LayerIndex], FExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::SelectLayer_Execute, LayerIndex), FCanExecuteAction::CreateSP(InSlotEditor, &SDMMaterialSlotEditor::SelectLayer_CanExecute, LayerIndex) )
```

<a id="sym-880063"></a>

## SDMMaterialEditor::IsPropertyValidForModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 847 · function

```
bool SDMMaterialEditor::IsPropertyValidForModel(EDMMaterialPropertyType InProperty) const
```

AST · строки 847–873

```
849 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(GetPreviewMaterialModelBase());
851 Если (!EditorOnlyData)
853   Возвращает false
856 Если (UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(InProperty))
858   Если (Property->IsValidForModel(*EditorOnlyData))
860     Возвращает true
864 Если (InProperty == EDMMaterialPropertyType::Opacity)
866   Если (UDMMaterialProperty* Property = EditorOnlyData->GetMaterialProperty(EDMMaterialPropertyType::OpacityMask))
868     Возвращает Property->IsValidForModel(*EditorOnlyData)
872 Возвращает false
```

<a id="sym-880064"></a>

## SDMMaterialEditor::Close

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 875 · function

```
void SDMMaterialEditor::Close()
```

AST · строки 875–881

```
877 Если (TSharedPtr<SDMMaterialDesigner> DesignerWidget = DesignerWidgetWeak.Pin())
879   Вызывает DesignerWidget->ShowSelectPrompt()
```

<a id="sym-880065"></a>

## SDMMaterialEditor::ValidateSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 883 · function

```
void SDMMaterialEditor::ValidateSlots()
```

AST · строки 883–966

```
885 Если (ContentSlot.HasBeenInvalidated())
887   Вызывает CreateLayout()
888   Завершает вызов без значения
891 Если (ToolBarSlot.HasBeenInvalidated())
893   Операция — ToolBarSlot << CreateSlot_ToolBar()
896 Если (MainSlot.HasBeenInvalidated())
898   Операция — MainSlot << CreateSlot_Main()
900 Иначе
902   Вызывает ValidateSlots_Main()
904   Если (MaterialPreviewSlot.HasBeenInvalidated())
906     Операция — MaterialPreviewSlot << CreateSlot_Preview()
909   Если (PropertySelectorSlot.HasBeenInvalidated())
911     Операция — PropertySelectorSlot << CreateSlot_PropertySelector()
914   Выбор ветви — switch (SelectionContext.EditorMode)
916     Ветка EDMMaterialEditorMode::GlobalSettings
917       Если (GlobalSettingsEditorSlot.HasBeenInvalidated())
919         Операция — GlobalSettingsEditorSlot << CreateSlot_GlobalSettingsEditor()
921       Иначе
923         Вызывает GlobalSettingsEditorSlot->Validate()
925       Выходит из ближайшего цикла или switch — break;
927     Ветка EDMMaterialEditorMode::Properties
928       Если (MaterialPropertiesSlot.HasBeenInvalidated())
930         Операция — MaterialPropertiesSlot << CreateSlot_MaterialProperties()
932       Иначе
934         Вызывает MaterialPropertiesSlot->Validate()
936       Выходит из ближайшего цикла или switch — break;
938     Ветка default
939       Если (SlotEditorSlot.HasBeenInvalidated())
941         Операция — SlotEditorSlot << CreateSlot_SlotEditor()
943       Иначе
945         Вызывает SlotEditorSlot->ValidateSlots()
948       Если (ComponentEditorSlot.HasBeenInvalidated())
950         Операция — ComponentEditorSlot << CreateSlot_ComponentEditor()
952       Иначе
954         Вызывает ComponentEditorSlot->Validate()
956       Выходит из ближайшего цикла или switch — break;
960 Если (StatusBarSlot.HasBeenInvalidated())
962   Операция — StatusBarSlot << CreateSlot_StatusBar()
965 Записывает в SelectionContext.bModeChanged значение false
```

<a id="sym-880066"></a>

## SDMMaterialEditor::ClearSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 968 · function

```
void SDMMaterialEditor::ClearSlots()
```

AST · строки 968–982

```
970 Вызывает ContentSlot.ClearWidget()
971 Вызывает ToolBarSlot.ClearWidget()
972 Вызывает MainSlot.ClearWidget()
973 Вызывает SlotEditorSlot.ClearWidget()
974 Вызывает MaterialPreviewSlot.ClearWidget()
975 Вызывает PropertySelectorSlot.ClearWidget()
976 Вызывает GlobalSettingsEditorSlot.ClearWidget()
977 Записывает в SplitterSlot значение nullptr
978 Вызывает ComponentEditorSlot.ClearWidget()
979 Вызывает StatusBarSlot.ClearWidget()
981 Вызывает ClearSlots_Main()
```

<a id="sym-880067"></a>

## SDMMaterialEditor::PageHistoryAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 984 · function

```
void SDMMaterialEditor::PageHistoryAdd(const FDMMaterialEditorPage & InPage)
```

AST · строки 984–1004

```
986 Если (SelectionContext.PageHistory.IsValidIndex(SelectionContext.PageHistoryActive) && SelectionContext.PageHistory[SelectionContext.PageHistoryActive] == InPage)
988   Завершает вызов без значения
991 Объявляет — const int32 NewPageIndex = SelectionContext.PageHistoryActive + 1;
993 Если (!SelectionContext.PageHistory.IsValidIndex(NewPageIndex))
995   Вызывает SelectionContext.PageHistory.Add(InPage)
997 Иначе
999   Записывает в SelectionContext.PageHistory[NewPageIndex] значение InPage
1002 Записывает в SelectionContext.PageHistoryActive значение NewPageIndex
1003 Записывает в SelectionContext.PageHistoryCount значение NewPageIndex + 1
```

<a id="sym-880068"></a>

## SDMMaterialEditor::ApplyToOriginal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1006 · function

```
void SDMMaterialEditor::ApplyToOriginal()
```

AST · строки 1006–1067

```
1008 Объявляет — UDynamicMaterialModelBase* Preview = GetPreviewMaterialModelBase();
1010 Если (!Preview)
1012   Завершает вызов без значения
1015 Объявляет — UDynamicMaterialModelBase* Original = GetOriginalMaterialModelBase();
1017 Если (!Original)
1019   Завершает вызов без значения
1022 Если (UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(Preview))
1024   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(PreviewMaterialModel))
1026     Если (EditorOnlyData->HasBuildBeenRequested())
1028       Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Immediate)
1033 Объявляет — UDynamicMaterialInstance* OriginalMaterialInstance = Original->GetDynamicMaterialInstance();
1035 Если (GUndo)
1037   Вызывает Original->Modify()
1040 Вызывает UDMMaterialModelFunctionLibrary::MirrorMaterialModel(Preview, Original)
1042 Записывает в OriginalMaterialModelBaseWeak значение Original
1044 Если (OriginalMaterialInstance)
1046   Вызывает OriginalMaterialInstance->SetMaterialModel(Original)
1047   Вызывает Original->SetDynamicMaterialInstance(OriginalMaterialInstance)
1050 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(Original))
1052   Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Immediate)
1055 Если (OriginalMaterialInstance)
1057   Вызывает OriginalMaterialInstance->InitializeMIDPublic()
1058   Вызывает Original->ApplyComponents(OriginalMaterialInstance)
1061 Вызывает MainSlot.Invalidate()
1063 Если (PreviewMaterialModelBase)
1065   Вызывает PreviewMaterialModelBase->MarkOriginalUpdated()
```

<a id="sym-880069"></a>

## SDMMaterialEditor::Compile

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1069 · function

```
void SDMMaterialEditor::Compile()
```

AST · строки 1069–1078

```
1071 Если (PreviewMaterialModelBase && !PreviewMaterialModelBase->IsA<UDynamicMaterialModelDynamic>())
1073   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(PreviewMaterialModelBase.Get()))
1075     Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Immediate)
```

<a id="sym-880070"></a>

## SDMMaterialEditor::SetActivePage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1080 · function

```
bool SDMMaterialEditor::SetActivePage(const FDMMaterialEditorPage & InPage)
```

AST · строки 1080–1101

```
1082 Выбор ветви — switch (InPage.EditorMode)
1085   Ветка EDMMaterialEditorMode::MaterialPreview
1086   Ветка default
1087     Возвращает false
1089   Ветка EDMMaterialEditorMode::GlobalSettings
1090     Вызывает EditGlobalSettings()
1091     Возвращает true
1093   Ветка EDMMaterialEditorMode::Properties
1094     Вызывает EditProperties()
1095     Возвращает true
1097   Ветка EDMMaterialEditorMode::EditSlot
1098     Вызывает SelectProperty(InPage.MaterialProperty)
1099     Возвращает true
```

<a id="sym-880071"></a>

## SDMMaterialEditor::SaveOriginal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1103 · function

```
void SDMMaterialEditor::SaveOriginal()
```

AST · строки 1103–1116

```
1105 Если (UDynamicMaterialModelBase* MaterialModelBase = GetOriginalMaterialModelBase())
1107   Вызывает ApplyToOriginal()
1109   Если (!!GetSaveablePackage(MaterialModelBase))
1111     Объявляет — TArray<UObject*> AssetsToSave;
1112     Вызывает AssetsToSave.Add(MaterialModelBase)
1113     Вызывает UPackageTools::SavePackagesForObjects(AssetsToSave)
```

<a id="sym-880072"></a>

## SDMMaterialEditor::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1118 · function

```
void SDMMaterialEditor::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

AST · строки 1118–1138

```
1120 Если (InTextureAssets.Num() < 2)
1122   Завершает вызов без значения
1125 Вызывает UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive( InTextureAssets, FDMTextureSetBuilderOnComplete::CreateSPLambda( this, [this](UDMTextureSet* InTextureSet, bool bInWasAccepted) { if (bInWasAccepted) { HandleDrop_TextureSet(InTextureSet); } } ) )
```

<a id="sym-880073"></a>

## SDMMaterialEditor::HandleDrop_CreateTextureSet::__anon53f53cc80502

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1130 · function

```
SDMMaterialEditor::HandleDrop_CreateTextureSet::__anon53f53cc80502(UDMTextureSet* InTextureSet, bool bInWasAccepted)
```

Лямбда AST · строки 1130–1135

```
1129 Захват лямбды — [this]
1131 Если (bInWasAccepted)
1133   Вызывает HandleDrop_TextureSet(InTextureSet)
```

<a id="sym-880074"></a>

## SDMMaterialEditor::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1140 · function

```
void SDMMaterialEditor::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

AST · строки 1140–1189

```
1142 Если (!InTextureSet)
1144   Завершает вызов без значения
1147 Объявляет — UDynamicMaterialModel* MaterialModel = GetPreviewMaterialModel();
1149 Если (!MaterialModel)
1151   Завершает вызов без значения
1154 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
1156 Если (!EditorOnlyData)
1158   Завершает вызов без значения
1161 Объявляет — const EAppReturnType::Type Result = FMessageDialog::Open( EAppMsgType::YesNoCancel, LOCTEXT("ReplaceSlotsTextureSet", "Material Designer Texture Set.\n\n" "Replace Slots?\n\n" "- Yes: Delete Layers.\n" "- No: Add Layers.\n" "- Cancel") );
1171 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DropTextureSet", "Drop Texture Set"));
1173 Выбор ветви — switch (Result)
1175   Ветка EAppReturnType::No
1176     Вызывает EditorOnlyData->Modify()
1177     Вызывает UDMTextureSetFunctionLibrary::AddTextureSetToModel(EditorOnlyData, InTextureSet, /* Replace */ false)
1178     Выходит из ближайшего цикла или switch — break;
1180   Ветка EAppReturnType::Yes
1181     Вызывает EditorOnlyData->Modify()
1182     Вызывает UDMTextureSetFunctionLibrary::AddTextureSetToModel(EditorOnlyData, InTextureSet, /* Replace */ true)
1183     Выходит из ближайшего цикла или switch — break;
1185   Ветка default
1186     Вызывает Transaction.Transaction.Cancel()
1187     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880075"></a>

## SDMMaterialEditor::PageHistoryBack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1191 · function

```
bool SDMMaterialEditor::PageHistoryBack()
```

AST · строки 1191–1210

```
1193 Объявляет — const int32 NewPageIndex = SelectionContext.PageHistoryActive - 1;
1195 Если (!SelectionContext.PageHistory.IsValidIndex(NewPageIndex))
1197   Возвращает false
1200 Объявляет — const int32 OldPageIndex = SelectionContext.PageHistoryActive;
1201 Записывает в SelectionContext.PageHistoryActive значение NewPageIndex
1203 Если (!SetActivePage(SelectionContext.PageHistory[NewPageIndex]))
1205   Записывает в SelectionContext.PageHistoryActive значение OldPageIndex
1206   Возвращает false
1209 Возвращает true
```

<a id="sym-880076"></a>

## SDMMaterialEditor::PageHistoryForward

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1212 · function

```
bool SDMMaterialEditor::PageHistoryForward()
```

AST · строки 1212–1231

```
1214 Объявляет — const int32 NewPageIndex = SelectionContext.PageHistoryActive + 1;
1216 Если (NewPageIndex >= SelectionContext.PageHistoryCount || !SelectionContext.PageHistory.IsValidIndex(NewPageIndex))
1218   Возвращает false
1221 Объявляет — const int32 OldPageIndex = SelectionContext.PageHistoryActive;
1222 Записывает в SelectionContext.PageHistoryActive значение NewPageIndex
1224 Если (!SetActivePage(SelectionContext.PageHistory[NewPageIndex]))
1226   Записывает в SelectionContext.PageHistoryActive значение OldPageIndex
1227   Возвращает false
1230 Возвращает true
```

<a id="sym-880077"></a>

## SDMMaterialEditor::CreateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1233 · function

```
void SDMMaterialEditor::CreateLayout()
```

AST · строки 1233–1236

```
1235 Операция — ContentSlot << CreateSlot_Container()
```

<a id="sym-880078"></a>

## SDMMaterialEditor::CreateSlot_Container

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1238 · function

```
TSharedRef<SWidget> SDMMaterialEditor::CreateSlot_Container()
```

AST · строки 1238–1271

```
1240 Объявляет — SVerticalBox::FSlot* ToolBarSlotPtr = nullptr;
1241 Объявляет — SVerticalBox::FSlot* MainSlotPtr = nullptr;
1242 Объявляет — SVerticalBox::FSlot* StatusBarSlotPtr = nullptr;
1244 Объявляет — TSharedRef<SVerticalBox> NewContainer = SNew(SVerticalBox) + SVerticalBox::Slot() .Expose(ToolBarSlotPtr) .AutoHeight() [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(MainSlotPtr) .FillHeight(1.0f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .Expose(StatusBarSlotPtr) .AutoHeight() [ SNullWidget::NullWidget ];
1266 Записывает в ToolBarSlot значение TDMWidgetSlot<SDMToolBar>(ToolBarSlotPtr, CreateSlot_ToolBar())
1267 Записывает в MainSlot значение TDMWidgetSlot<SWidget>(MainSlotPtr, CreateSlot_Main())
1268 Записывает в StatusBarSlot значение TDMWidgetSlot<SDMStatusBar>(StatusBarSlotPtr, CreateSlot_StatusBar())
1270 Возвращает NewContainer
```

<a id="sym-880079"></a>

## SDMMaterialEditor::CreateSlot_ToolBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1273 · function

```
TSharedRef<SDMToolBar> SDMMaterialEditor::CreateSlot_ToolBar()
```

AST · строки 1273–1282

```
1275 Возвращает SNew( SDMToolBar, SharedThis(this), ObjectMaterialPropertyOpt.IsSet() ? ObjectMaterialPropertyOpt.GetValue() : FDMObjectMaterialProperty(GetMaterialActor(), 0) )
```

<a id="sym-880080"></a>

## SDMMaterialEditor::CreateSlot_GlobalSettingsEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1284 · function

```
TSharedRef<SDMMaterialGlobalSettingsEditor> SDMMaterialEditor::CreateSlot_GlobalSettingsEditor()
```

AST · строки 1284–1287

```
1286 Возвращает SNew(SDMMaterialGlobalSettingsEditor, SharedThis(this), GetPreviewMaterialModelBase())
```

<a id="sym-880081"></a>

## SDMMaterialEditor::CreateSlot_MaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1289 · function

```
TSharedRef<SDMMaterialProperties> SDMMaterialEditor::CreateSlot_MaterialProperties()
```

AST · строки 1289–1292

```
1291 Возвращает SNew(SDMMaterialProperties, SharedThis(this))
```

<a id="sym-880082"></a>

## SDMMaterialEditor::CreateSlot_Preview

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1294 · function

```
TSharedRef<SWidget> SDMMaterialEditor::CreateSlot_Preview()
```

AST · строки 1294–1314

```
1296 Возвращает SNew(SOverlay) + SOverlay::Slot() [ SNew(SDMMaterialPreview, SharedThis(this), GetPreviewMaterialModelBase()) ] + SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Bottom) .Padding(3.f, 2.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("TinyText")) .Text(IsDynamicModel() ? LOCTEXT("MaterialInstance", "Instance") : LOCTEXT("MaterialTemplate", "Material")) .ShadowColorAndOpacity(FLinearColor::Black) .ShadowOffset(FVector2D(1.0)) ]
```

<a id="sym-880083"></a>

## SDMMaterialEditor::CreateSlot_PropertySelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1316 · function

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor::CreateSlot_PropertySelector()
```

AST · строки 1316–1339

```
1318 Объявляет — TSharedRef<SDMMaterialPropertySelector> NewPropertySelector = CreateSlot_PropertySelector_Impl();
1320 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::EditSlot && SelectionContext.Property == EDMMaterialPropertyType::None)
1322   Если (UDynamicMaterialModel* MaterialModel = GetPreviewMaterialModel())
1324     Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
1326       Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
1328         Если (PropertyPair.Value->IsEnabled() && PropertyPair.Value->IsValidForModel(*EditorOnlyData))
1330           Записывает в SelectionContext.Property значение PropertyPair.Key
1331           Выходит из ближайшего цикла или switch — break;
1338 Возвращает NewPropertySelector
```

<a id="sym-880084"></a>

## SDMMaterialEditor::CreateSlot_SlotEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1341 · function

```
TSharedRef<SDMMaterialSlotEditor> SDMMaterialEditor::CreateSlot_SlotEditor()
```

AST · строки 1341–1361

```
1343 Объявляет — UDMMaterialSlot* Slot = SelectionContext.Slot.Get();
1345 Объявляет — TSharedRef<SDMMaterialSlotEditor> NewSlotEditor = SNew(SDMMaterialSlotEditor, SharedThis(this), Slot);
1347 Если (UDMMaterialLayerObject* Layer = SelectionContext.Layer.Get())
1349   Вызывает NewSlotEditor->SetSelectedLayer(Layer)
1352 Вызывает NewSlotEditor->GetOnLayerSelectionChanged().AddSP(this, &SDMMaterialEditor::OnLayerSelected)
1353 Вызывает NewSlotEditor->GetOnStageSelectionChanged().AddSP(this, &SDMMaterialEditor::OnStageSelected)
1354 Вызывает NewSlotEditor->GetOnEffectSelectionChanged().AddSP(this, &SDMMaterialEditor::OnEffectSelected)
1356 Вызывает BindCommands(&*NewSlotEditor)
1358 Вызывает OnEditedSlotChanged.Broadcast(NewSlotEditor, Slot)
1360 Возвращает NewSlotEditor
```

<a id="sym-880085"></a>

## SDMMaterialEditor::CreateSlot_ComponentEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1363 · function

```
TSharedRef<SDMMaterialComponentEditor> SDMMaterialEditor::CreateSlot_ComponentEditor()
```

AST · строки 1363–1372

```
1365 Объявляет — UDMMaterialComponent* Component = SelectionContext.Component.Get();
1367 Объявляет — TSharedRef<SDMMaterialComponentEditor> NewComponentEditor = SNew(SDMMaterialComponentEditor, SharedThis(this), Component);
1369 Вызывает OnEditedComponentChanged.Broadcast(NewComponentEditor, Component)
1371 Возвращает NewComponentEditor
```

<a id="sym-880086"></a>

## SDMMaterialEditor::CreateSlot_StatusBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1374 · function

```
TSharedRef<SDMStatusBar> SDMMaterialEditor::CreateSlot_StatusBar()
```

AST · строки 1374–1377

```
1376 Возвращает SNew(SDMStatusBar, SharedThis(this), GetPreviewMaterialModelBase())
```

<a id="sym-880087"></a>

## SDMMaterialEditor::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1379 · function

```
void SDMMaterialEditor::OnUndo()
```

AST · строки 1379–1390

```
1381 Объявляет — UDynamicMaterialModelBase* OriginalMaterialModel = GetOriginalMaterialModelBase();
1383 Если (!IsValid(OriginalMaterialModel))
1385   Вызывает Close()
1386   Завершает вызов без значения
1389 Вызывает ApplySelectionContext()
```

<a id="sym-880088"></a>

## SDMMaterialEditor::ApplySelectionContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1392 · function

```
void SDMMaterialEditor::ApplySelectionContext()
```

AST · строки 1392–1438

```
1394 Выбор ветви — switch (SelectionContext.EditorMode)
1396   Ветка EDMMaterialEditorMode::MaterialPreview
1398     Выходит из ближайшего цикла или switch — break;
1400   Ветка EDMMaterialEditorMode::EditSlot
1401     Вызывает EditSlot(SelectionContext.Slot.Get())
1402     Выходит из ближайшего цикла или switch — break;
1404   Ветка EDMMaterialEditorMode::GlobalSettings
1405     Вызывает EditGlobalSettings()
1406     Выходит из ближайшего цикла или switch — break;
1408   Ветка EDMMaterialEditorMode::Properties
1409     Вызывает EditProperties()
1410     Выходит из ближайшего цикла или switch — break;
1413 Если (SelectionContext.EditorMode == EDMMaterialEditorMode::EditSlot)
1415   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(GetPreviewMaterialModelBase()))
1417     Если (UDMMaterialSlot* Slot = SelectionContext.Slot.Get())
1419       Объявляет — const TArray<EDMMaterialPropertyType> SlotProperties = EditorOnlyData->GetMaterialPropertiesForSlot(Slot);
1421       Если (!SlotProperties.IsEmpty())
1423         Вызывает SelectProperty(SlotProperties[0])
1424         Завершает вызов без значения
1428     Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& PropertyPair : EditorOnlyData->GetMaterialProperties())
1430       Если (PropertyPair.Value->IsEnabled() && PropertyPair.Value->IsValidForModel(*EditorOnlyData))
1432         Вызывает SelectProperty(PropertyPair.Key)
1433         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880089"></a>

## SDMMaterialEditor::OnEnginePreExit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1440 · function

```
void SDMMaterialEditor::OnEnginePreExit()
```

AST · строки 1440–1445

```
1442 Вызывает MaterialPreviewSlot.ClearWidget()
1443 Вызывает CloseMaterialPreviewTab()
1444 Вызывает DestroyMaterialPreviewToolTip()
```

<a id="sym-880090"></a>

## SDMMaterialEditor::OnEditorSplitterResized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1447 · function

```
void SDMMaterialEditor::OnEditorSplitterResized()
```

AST · строки 1447–1458

```
1449 Если (SplitterSlot)
1451   Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1453     Объявляет — const float SplitterLocation = static_cast<SSplitter::FSlot*>(SplitterSlot)->GetSizeValue();
1454     Записывает в Settings->SplitterLocation значение SplitterLocation
1455     Вызывает Settings->SaveConfig()
```

<a id="sym-880091"></a>

## SDMMaterialEditor::BindEditorOnlyDataUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1460 · function

```
void SDMMaterialEditor::BindEditorOnlyDataUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 1460–1472

```
1462 Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(InMaterialModelBase))
1464   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
1466     Записывает в EditorOnlyDataUpdateObject значение EditorOnlyData
1467     Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().AddSP(this, &SDMMaterialEditor::OnMaterialBuilt)
1468     Вызывает EditorOnlyData->GetOnPropertyUpdateDelegate().AddSP(this, &SDMMaterialEditor::OnPropertyUpdate)
1469     Вызывает EditorOnlyData->GetOnSlotListUpdateDelegate().AddSP(this, &SDMMaterialEditor::OnSlotListUpdate)
```

<a id="sym-880092"></a>

## SDMMaterialEditor::UnbindEditorOnlyDataUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1474 · function

```
void SDMMaterialEditor::UnbindEditorOnlyDataUpdate()
```

AST · строки 1474–1482

```
1476 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = EditorOnlyDataUpdateObject.Get())
1478   Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().RemoveAll(this)
1479   Вызывает EditorOnlyData->GetOnPropertyUpdateDelegate().RemoveAll(this)
1480   Вызывает EditorOnlyData->GetOnSlotListUpdateDelegate().RemoveAll(this)
```

<a id="sym-880093"></a>

## SDMMaterialEditor::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1484 · function

```
void SDMMaterialEditor::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 1484–1501

```
1486 Вызывает PropertySelectorSlot.Invalidate()
1488 Если (bSkipApplyOnCompile)
1490   Записывает в bSkipApplyOnCompile значение false
1491   Завершает вызов без значения
1494 Если (UDynamicMaterialEditorSettings* Settings = UDynamicMaterialEditorSettings::Get())
1496   Если (Settings->ShouldAutomaticallyApplyToSourceOnPreviewCompile())
1498     Вызывает ApplyToOriginal()
```

<a id="sym-880094"></a>

## SDMMaterialEditor::OnPropertyUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1503 · function

```
void SDMMaterialEditor::OnPropertyUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

Передаёт управление PropertySelectorSlot.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1503–1506

```
1505 Вызывает PropertySelectorSlot.Invalidate()
```

<a id="sym-880095"></a>

## SDMMaterialEditor::OnSlotListUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1508 · function

```
void SDMMaterialEditor::OnSlotListUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

Передаёт управление PropertySelectorSlot.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1508–1511

```
1510 Вызывает PropertySelectorSlot.Invalidate()
```

<a id="sym-880096"></a>

## SDMMaterialEditor::OnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1513 · function

```
void SDMMaterialEditor::OnSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 1513–1526

```
1515 Если (!PropertySelectorSlot.IsValid())
1517   Завершает вызов без значения
1520 Объявляет — const FName MemberName = InPropertyChangedEvent.GetMemberPropertyName();
1522 Если (MemberName == GET_MEMBER_NAME_CHECKED(UDynamicMaterialEditorSettings, bUseFullChannelNamesInTopSlimLayout))
1524   Вызывает PropertySelectorSlot.Invalidate()
```

<a id="sym-880097"></a>

## SDMMaterialEditor::NavigateForward_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1528 · function

```
void SDMMaterialEditor::NavigateForward_Execute()
```

Передаёт управление PageHistoryForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1528–1531

```
1530 Вызывает PageHistoryForward()
```

<a id="sym-880098"></a>

## SDMMaterialEditor::NavigateForward_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1533 · function

```
bool SDMMaterialEditor::NavigateForward_CanExecute()
```

AST · строки 1533–1536

```
1535 Возвращает (SelectionContext.PageHistoryActive + 1) < SelectionContext.PageHistoryCount
```

<a id="sym-880099"></a>

## SDMMaterialEditor::NavigateBack_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1538 · function

```
void SDMMaterialEditor::NavigateBack_Execute()
```

Передаёт управление PageHistoryBack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1538–1541

```
1540 Вызывает PageHistoryBack()
```

<a id="sym-880100"></a>

## SDMMaterialEditor::NavigateBack_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1543 · function

```
bool SDMMaterialEditor::NavigateBack_CanExecute()
```

Результат определяет оператор > для левого операнда SelectionContext.PageHistoryActive и правого операнда 0.

AST · строки 1543–1546

```
1545 Возвращает SelectionContext.PageHistoryActive > 0
```

<a id="sym-880101"></a>

## SDMMaterialEditor::CheckOpacityInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1548 · function

```
bool SDMMaterialEditor::CheckOpacityInput(const FKeyEvent & InKeyEvent)
```

AST · строки 1548–1564

```
1550 Если (!KeyTracker_V.IsValid() || !KeyTracker_V->IsKeyDown() || InKeyEvent.GetKey() == KeyTracker_V->GetTrackedKey())
1552   Возвращает false
1555 Объявляет — const FDynamicMaterialEditorCommands& DMEditorCommands = FDynamicMaterialEditorCommands::Get();
1557 Если (const FDynamicMaterialEditorCommands::FOpacityCommand* OpacityCommandPair = DMEditorCommands.SetOpacities.Find(InKeyEvent.GetKey()))
1559   Объявляет — const TSharedRef<FUICommandInfo>& OpacityCommand = OpacityCommandPair->Command;
1560   Возвращает CommandList->TryExecuteAction(OpacityCommand)
1563 Возвращает false
```

<a id="sym-880102"></a>

## SDMMaterialEditor::SelectProperty_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1566 · function

```
void SDMMaterialEditor::SelectProperty_Impl(EDMMaterialPropertyType InProperty)
```

AST · строки 1566–1578

```
1568 Вызывает SlotEditorSlot.Invalidate()
1569 Записывает в SplitterSlot значение nullptr
1571 Если (SelectionContext.EditorMode != EDMMaterialEditorMode::EditSlot)
1573   Записывает в SelectionContext.bModeChanged значение true
1576 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::EditSlot
1577 Записывает в SelectionContext.Property значение InProperty
```

<a id="sym-880103"></a>

## SDMMaterialEditor::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1580 · function

```
void SDMMaterialEditor::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

AST · строки 1580–1589

```
1582 Вызывает SlotEditorSlot.Invalidate()
1583 Записывает в SplitterSlot значение nullptr
1585 Вызывает ComponentEditorSlot.Invalidate()
1587 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::EditSlot
1588 Записывает в SelectionContext.Slot значение InSlot
```

<a id="sym-880104"></a>

## SDMMaterialEditor::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1591 · function

```
void SDMMaterialEditor::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

AST · строки 1591–1605

```
1593 Если (SelectionContext.EditorMode != EDMMaterialEditorMode::EditSlot)
1595   Вызывает SlotEditorSlot.Invalidate()
1596   Записывает в SplitterSlot значение nullptr
1597   Вызывает GlobalSettingsEditorSlot.Invalidate()
1598   Вызывает MaterialPropertiesSlot.Invalidate()
1601 Вызывает ComponentEditorSlot.Invalidate()
1603 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::EditSlot
1604 Записывает в SelectionContext.Component значение InComponent
```

<a id="sym-880105"></a>

## SDMMaterialEditor::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1607 · function

```
void SDMMaterialEditor::EditGlobalSettings_Impl()
```

AST · строки 1607–1624

```
1609 Если (SelectionContext.EditorMode != EDMMaterialEditorMode::GlobalSettings)
1611   Вызывает SlotEditorSlot.Invalidate()
1612   Записывает в SplitterSlot значение nullptr
1613   Вызывает ComponentEditorSlot.Invalidate()
1614   Вызывает MaterialPropertiesSlot.Invalidate()
1617 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::GlobalSettings
1618 Записывает в SelectionContext.Property значение EDMMaterialPropertyType::None
1619 Вызывает SelectionContext.Slot.Reset()
1620 Вызывает SelectionContext.Layer.Reset()
1622 Вызывает GlobalSettingsEditorSlot.Invalidate()
```

<a id="sym-880106"></a>

## SDMMaterialEditor::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.cpp, строка 1626 · function

```
void SDMMaterialEditor::EditProperties_Impl()
```

AST · строки 1626–1642

```
1628 Если (SelectionContext.EditorMode != EDMMaterialEditorMode::Properties)
1630   Вызывает SlotEditorSlot.Invalidate()
1631   Записывает в SplitterSlot значение nullptr
1632   Вызывает ComponentEditorSlot.Invalidate()
1633   Вызывает GlobalSettingsEditorSlot.Invalidate()
1636 Записывает в SelectionContext.EditorMode значение EDMMaterialEditorMode::Properties
1637 Записывает в SelectionContext.Property значение EDMMaterialPropertyType::None
1638 Вызывает SelectionContext.Slot.Reset()
1639 Вызывает SelectionContext.Layer.Reset()
1641 Вызывает MaterialPropertiesSlot.Invalidate()
```

<a id="sym-880107"></a>

## SDMMaterialEditor::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 56 · function

```
SDMMaterialEditor::SLATE_DECLARE_WIDGET(SDMMaterialEditor,SCompoundWidget)
```

Границы Ctags · строки 56–62

```
62 Пустое тело функции.
```

<a id="sym-880108"></a>

## SDMMaterialEditor::GetSaveablePackage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 69 · prototype

```
UPackage * SDMMaterialEditor::GetSaveablePackage(UObject * InObject)
```

[Разбор связанной реализации](symbols-0881.md#sym-880061)

<a id="sym-880109"></a>

## SDMMaterialEditor::SDMMaterialEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 71 · prototype

```
SDMMaterialEditor::SDMMaterialEditor()
```

[Разбор связанной реализации](symbols-0881.md#sym-880013)

<a id="sym-880110"></a>

## SDMMaterialEditor::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 75 · prototype

```
void SDMMaterialEditor::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0881.md#sym-880015)

<a id="sym-880111"></a>

## SDMMaterialEditor::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 77 · prototype

```
TSharedPtr<SDMMaterialDesigner> SDMMaterialEditor::GetDesignerWidget() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880016)

<a id="sym-880112"></a>

## SDMMaterialEditor::GetOriginalMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 80 · prototype

```
UDynamicMaterialModelBase * SDMMaterialEditor::GetOriginalMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880017)

Комментарий исходника

```
Material Model / Actor
```

<a id="sym-880113"></a>

## SDMMaterialEditor::GetPreviewMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 82 · prototype

```
UDynamicMaterialModelBase * SDMMaterialEditor::GetPreviewMaterialModelBase() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880018)

<a id="sym-880114"></a>

## SDMMaterialEditor::GetPreviewMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 84 · prototype

```
UDynamicMaterialModel * SDMMaterialEditor::GetPreviewMaterialModel() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880020)

<a id="sym-880115"></a>

## SDMMaterialEditor::IsDynamicModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 86 · prototype

```
bool SDMMaterialEditor::IsDynamicModel() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880021)

<a id="sym-880116"></a>

## SDMMaterialEditor::GetMaterialObjectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 88 · prototype

```
const FDMObjectMaterialProperty * SDMMaterialEditor::GetMaterialObjectProperty() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880022)

<a id="sym-880117"></a>

## SDMMaterialEditor::GetMaterialActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 90 · prototype

```
AActor * SDMMaterialEditor::GetMaterialActor() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880024)

<a id="sym-880118"></a>

## SDMMaterialEditor::GetOriginalComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 92 · prototype

```
UDMMaterialComponent * SDMMaterialEditor::GetOriginalComponent(UDMMaterialComponent * InPreviewComponent) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880025)

<a id="sym-880119"></a>

## SDMMaterialEditor::GetEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 95 · prototype

```
EDMMaterialEditorMode SDMMaterialEditor::GetEditMode() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880026)

Комментарий исходника

```
Widget Components
```

<a id="sym-880120"></a>

## SDMMaterialEditor::GetSelectedPropertyType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 97 · prototype

```
EDMMaterialPropertyType SDMMaterialEditor::GetSelectedPropertyType() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880032)

<a id="sym-880121"></a>

## SDMMaterialEditor::GetCommandList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 99 · prototype

```
const TSharedRef<FUICommandList> & SDMMaterialEditor::GetCommandList() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880034)

<a id="sym-880122"></a>

## SDMMaterialEditor::GetPreviewMaterialManager

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 101 · prototype

```
TSharedRef<FDMPreviewMaterialManager> SDMMaterialEditor::GetPreviewMaterialManager() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880035)

<a id="sym-880123"></a>

## SDMMaterialEditor::GetSlotEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 103 · prototype

```
TSharedPtr<SDMMaterialSlotEditor> SDMMaterialEditor::GetSlotEditorWidget() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880028)

<a id="sym-880124"></a>

## SDMMaterialEditor::GetComponentEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 105 · prototype

```
TSharedPtr<SDMMaterialComponentEditor> SDMMaterialEditor::GetComponentEditorWidget() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880029)

<a id="sym-880125"></a>

## SDMMaterialEditor::SlotSelectedSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 107 · prototype

```
UDMMaterialSlot * SDMMaterialEditor::SlotSelectedSlot() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880030)

<a id="sym-880126"></a>

## SDMMaterialEditor::GetSelectedComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 109 · prototype

```
UDMMaterialComponent * SDMMaterialEditor::GetSelectedComponent() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880031)

<a id="sym-880127"></a>

## SDMMaterialEditor::SelectProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 112 · prototype

```
void SDMMaterialEditor::SelectProperty(EDMMaterialPropertyType InProperty,bool bInForceRefresh=false)
```

[Разбор связанной реализации](symbols-0881.md#sym-880033)

Комментарий исходника

```
Actions
```

<a id="sym-880128"></a>

## SDMMaterialEditor::EditSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 114 · prototype

```
void SDMMaterialEditor::EditSlot(UDMMaterialSlot * InSlot,bool bInForceRefresh=false)
```

[Разбор связанной реализации](symbols-0881.md#sym-880036)

<a id="sym-880129"></a>

## SDMMaterialEditor::EditComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 116 · prototype

```
void SDMMaterialEditor::EditComponent(UDMMaterialComponent * InComponent,bool bInForceRefresh=false)
```

[Разбор связанной реализации](symbols-0881.md#sym-880037)

<a id="sym-880130"></a>

## SDMMaterialEditor::EditGlobalSettings

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 118 · prototype

```
void SDMMaterialEditor::EditGlobalSettings(bool bInForceRefresh=false)
```

[Разбор связанной реализации](symbols-0881.md#sym-880038)

<a id="sym-880131"></a>

## SDMMaterialEditor::EditProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 120 · prototype

```
void SDMMaterialEditor::EditProperties(bool bInForceRefresh=false)
```

[Разбор связанной реализации](symbols-0881.md#sym-880039)

<a id="sym-880132"></a>

## SDMMaterialEditor::OnLayerSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 122 · prototype

```
void SDMMaterialEditor::OnLayerSelected(const TSharedRef<SDMMaterialSlotLayerView> & InSlotView,const TSharedPtr<FDMMaterialLayerReference> & InLayerView)
```

[Разбор связанной реализации](symbols-0881.md#sym-880040)

<a id="sym-880133"></a>

## SDMMaterialEditor::OnStageSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 124 · prototype

```
void SDMMaterialEditor::OnStageSelected(const TSharedRef<SDMMaterialSlotLayerItem> & InLayerItem,UDMMaterialStage * InStage)
```

[Разбор связанной реализации](symbols-0881.md#sym-880041)

<a id="sym-880134"></a>

## SDMMaterialEditor::OnEffectSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 126 · prototype

```
void SDMMaterialEditor::OnEffectSelected(const TSharedRef<SDMMaterialSlotLayerEffectView> & InEffectView,UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0881.md#sym-880042)

<a id="sym-880135"></a>

## SDMMaterialEditor::OpenMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 128 · prototype

```
void SDMMaterialEditor::OpenMaterialPreviewTab()
```

[Разбор связанной реализации](symbols-0881.md#sym-880043)

<a id="sym-880136"></a>

## SDMMaterialEditor::CloseMaterialPreviewTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 130 · prototype

```
void SDMMaterialEditor::CloseMaterialPreviewTab()
```

[Разбор связанной реализации](symbols-0881.md#sym-880046)

<a id="sym-880137"></a>

## SDMMaterialEditor::GetMaterialPreviewToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 132 · prototype

```
TSharedPtr<IToolTip> SDMMaterialEditor::GetMaterialPreviewToolTip()
```

[Разбор связанной реализации](symbols-0881.md#sym-880047)

<a id="sym-880138"></a>

## SDMMaterialEditor::DestroyMaterialPreviewToolTip

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 134 · prototype

```
void SDMMaterialEditor::DestroyMaterialPreviewToolTip()
```

[Разбор связанной реализации](symbols-0881.md#sym-880050)

<a id="sym-880139"></a>

## SDMMaterialEditor::Validate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 136 · prototype

```
void SDMMaterialEditor::Validate()
```

[Разбор связанной реализации](symbols-0881.md#sym-880051)

<a id="sym-880140"></a>

## SDMMaterialEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 138 · prototype

```
SDMMaterialEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEditedSlotChanged,const TSharedRef<SDMMaterialSlotEditor> &,UDMMaterialSlot *)
```

Явное объявление · строки 138–138

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditedSlotChanged,const TSharedRef<SDMMaterialSlotEditor> &,UDMMaterialSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-880141"></a>

## SDMMaterialEditor::GetOnEditedSlotChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 139 · prototype

```
FOnEditedSlotChanged::RegistrationType & SDMMaterialEditor::GetOnEditedSlotChanged()
```

[Разбор связанной реализации](symbols-0881.md#sym-880052)

<a id="sym-880142"></a>

## SDMMaterialEditor::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 141 · prototype

```
SDMMaterialEditor::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEditedComponentChanged,const TSharedRef<SDMMaterialComponentEditor> &,UDMMaterialComponent *)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditedComponentChanged,const TSharedRef<SDMMaterialComponentEditor> &,UDMMaterialComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-880143"></a>

## SDMMaterialEditor::GetOnEditedComponentChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 142 · prototype

```
FOnEditedComponentChanged::RegistrationType & SDMMaterialEditor::GetOnEditedComponentChanged()
```

[Разбор связанной реализации](symbols-0881.md#sym-880053)

<a id="sym-880144"></a>

## SDMMaterialEditor::PageHistoryBack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 144 · prototype

```
bool SDMMaterialEditor::PageHistoryBack()
```

[Разбор связанной реализации](symbols-0881.md#sym-880075)

<a id="sym-880145"></a>

## SDMMaterialEditor::PageHistoryForward

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 146 · prototype

```
bool SDMMaterialEditor::PageHistoryForward()
```

[Разбор связанной реализации](symbols-0881.md#sym-880076)

<a id="sym-880146"></a>

## SDMMaterialEditor::SetActivePage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 148 · prototype

```
bool SDMMaterialEditor::SetActivePage(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0881.md#sym-880070)

<a id="sym-880147"></a>

## SDMMaterialEditor::SaveOriginal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 150 · prototype

```
void SDMMaterialEditor::SaveOriginal()
```

[Разбор связанной реализации](symbols-0881.md#sym-880071)

<a id="sym-880148"></a>

## SDMMaterialEditor::ApplyToOriginal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 152 · prototype

```
void SDMMaterialEditor::ApplyToOriginal()
```

[Разбор связанной реализации](symbols-0881.md#sym-880068)

<a id="sym-880149"></a>

## SDMMaterialEditor::Compile

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 154 · prototype

```
void SDMMaterialEditor::Compile()
```

[Разбор связанной реализации](symbols-0881.md#sym-880069)

<a id="sym-880150"></a>

## SDMMaterialEditor::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 156 · prototype

```
void SDMMaterialEditor::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

[Разбор связанной реализации](symbols-0881.md#sym-880072)

<a id="sym-880151"></a>

## SDMMaterialEditor::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 158 · prototype

```
void SDMMaterialEditor::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

[Разбор связанной реализации](symbols-0881.md#sym-880074)

<a id="sym-880152"></a>

## SDMMaterialEditor::SupportsKeyboardFocus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 161 · prototype

```
bool SDMMaterialEditor::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880054)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-880153"></a>

## SDMMaterialEditor::OnKeyDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 162 · prototype

```
FReply SDMMaterialEditor::OnKeyDown(const FGeometry & InMyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880055)

<a id="sym-880154"></a>

## SDMMaterialEditor::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 163 · prototype

```
FReply SDMMaterialEditor::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InPointerEvent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880056)

<a id="sym-880155"></a>

## SDMMaterialEditor::PostUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 167 · prototype

```
void SDMMaterialEditor::PostUndo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0881.md#sym-880057)

Комментарий исходника

```
~ Begin FUndoClient
```

<a id="sym-880156"></a>

## SDMMaterialEditor::PostRedo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 168 · prototype

```
void SDMMaterialEditor::PostRedo(bool bInSuccess)
```

[Разбор связанной реализации](symbols-0881.md#sym-880058)

<a id="sym-880157"></a>

## SDMMaterialEditor::AddReferencedObjects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 172 · prototype

```
void SDMMaterialEditor::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-0881.md#sym-880059)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-880158"></a>

## SDMMaterialEditor::GetReferencerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 173 · prototype

```
FString SDMMaterialEditor::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880060)

<a id="sym-880159"></a>

## SDMMaterialEditor::SetMaterialModelBase

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 214 · prototype

```
void SDMMaterialEditor::SetMaterialModelBase(UDynamicMaterialModelBase * InMaterialModelBase,UDynamicMaterialModelBase * InPreviewMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880019)

Комментарий исходника

```
Operations
```

<a id="sym-880160"></a>

## SDMMaterialEditor::SetObjectMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 216 · prototype

```
void SDMMaterialEditor::SetObjectMaterialProperty(const FDMObjectMaterialProperty & InObjectProperty,UDynamicMaterialModelBase * InPreviewMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880023)

<a id="sym-880161"></a>

## SDMMaterialEditor::SetMaterialActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 218 · prototype

```
void SDMMaterialEditor::SetMaterialActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0881.md#sym-880027)

<a id="sym-880162"></a>

## SDMMaterialEditor::BindCommands

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 220 · prototype

```
void SDMMaterialEditor::BindCommands(SDMMaterialSlotEditor * InSlotEditor)
```

[Разбор связанной реализации](symbols-0881.md#sym-880062)

<a id="sym-880163"></a>

## SDMMaterialEditor::IsPropertyValidForModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 222 · prototype

```
bool SDMMaterialEditor::IsPropertyValidForModel(EDMMaterialPropertyType InProperty) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880063)

<a id="sym-880164"></a>

## SDMMaterialEditor::Close

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 224 · prototype

```
void SDMMaterialEditor::Close()
```

[Разбор связанной реализации](symbols-0881.md#sym-880064)

<a id="sym-880165"></a>

## SDMMaterialEditor::ValidateSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 226 · prototype

```
void SDMMaterialEditor::ValidateSlots()
```

[Разбор связанной реализации](symbols-0881.md#sym-880065)

<a id="sym-880166"></a>

## SDMMaterialEditor::ValidateSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 228 · prototype

```
void SDMMaterialEditor::ValidateSlots_Main()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-880167"></a>

## SDMMaterialEditor::ClearSlots

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 230 · prototype

```
void SDMMaterialEditor::ClearSlots()
```

[Разбор связанной реализации](symbols-0881.md#sym-880066)

<a id="sym-880168"></a>

## SDMMaterialEditor::ClearSlots_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 232 · prototype

```
void SDMMaterialEditor::ClearSlots_Main()
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-880169"></a>

## SDMMaterialEditor::PageHistoryAdd

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 234 · prototype

```
void SDMMaterialEditor::PageHistoryAdd(const FDMMaterialEditorPage & InPage)
```

[Разбор связанной реализации](symbols-0881.md#sym-880067)

<a id="sym-880170"></a>

## SDMMaterialEditor::CreateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 237 · prototype

```
void SDMMaterialEditor::CreateLayout()
```

[Разбор связанной реализации](symbols-0881.md#sym-880077)

Комментарий исходника

```
Slots
```

<a id="sym-880171"></a>

## SDMMaterialEditor::CreateSlot_Container

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 239 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor::CreateSlot_Container()
```

[Разбор связанной реализации](symbols-0881.md#sym-880078)

<a id="sym-880172"></a>

## SDMMaterialEditor::CreateSlot_ToolBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 241 · prototype

```
TSharedRef<SDMToolBar> SDMMaterialEditor::CreateSlot_ToolBar()
```

[Разбор связанной реализации](symbols-0881.md#sym-880079)

<a id="sym-880173"></a>

## SDMMaterialEditor::CreateSlot_Main

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 243 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor::CreateSlot_Main()
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-880174"></a>

## SDMMaterialEditor::CreateSlot_GlobalSettingsEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 245 · prototype

```
TSharedRef<SDMMaterialGlobalSettingsEditor> SDMMaterialEditor::CreateSlot_GlobalSettingsEditor()
```

[Разбор связанной реализации](symbols-0881.md#sym-880080)

<a id="sym-880175"></a>

## SDMMaterialEditor::CreateSlot_MaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 247 · prototype

```
TSharedRef<SDMMaterialProperties> SDMMaterialEditor::CreateSlot_MaterialProperties()
```

[Разбор связанной реализации](symbols-0881.md#sym-880081)

<a id="sym-880176"></a>

## SDMMaterialEditor::CreateSlot_Preview

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 249 · prototype

```
TSharedRef<SWidget> SDMMaterialEditor::CreateSlot_Preview()
```

[Разбор связанной реализации](symbols-0881.md#sym-880082)

<a id="sym-880177"></a>

## SDMMaterialEditor::CreateSlot_PropertySelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 251 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor::CreateSlot_PropertySelector()
```

[Разбор связанной реализации](symbols-0881.md#sym-880083)

<a id="sym-880178"></a>

## SDMMaterialEditor::CreateSlot_PropertySelector_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 253 · prototype

```
TSharedRef<SDMMaterialPropertySelector> SDMMaterialEditor::CreateSlot_PropertySelector_Impl()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-880179"></a>

## SDMMaterialEditor::CreateSlot_SlotEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 255 · prototype

```
TSharedRef<SDMMaterialSlotEditor> SDMMaterialEditor::CreateSlot_SlotEditor()
```

[Разбор связанной реализации](symbols-0881.md#sym-880084)

<a id="sym-880180"></a>

## SDMMaterialEditor::CreateSlot_ComponentEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 257 · prototype

```
TSharedRef<SDMMaterialComponentEditor> SDMMaterialEditor::CreateSlot_ComponentEditor()
```

[Разбор связанной реализации](symbols-0881.md#sym-880085)

<a id="sym-880181"></a>

## SDMMaterialEditor::CreateSlot_StatusBar

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 259 · prototype

```
TSharedRef<SDMStatusBar> SDMMaterialEditor::CreateSlot_StatusBar()
```

[Разбор связанной реализации](symbols-0881.md#sym-880086)

<a id="sym-880182"></a>

## SDMMaterialEditor::OnUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 262 · prototype

```
void SDMMaterialEditor::OnUndo()
```

[Разбор связанной реализации](symbols-0881.md#sym-880087)

Комментарий исходника

```
Events
```

<a id="sym-880183"></a>

## SDMMaterialEditor::ApplySelectionContext

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 264 · prototype

```
void SDMMaterialEditor::ApplySelectionContext()
```

[Разбор связанной реализации](symbols-0881.md#sym-880088)

<a id="sym-880184"></a>

## SDMMaterialEditor::OnEnginePreExit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 267 · prototype

```
void SDMMaterialEditor::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0881.md#sym-880089)

Комментарий исходника

```
The material preview window is not cleaned up properly on uobject shutdown, so do it here.
```

<a id="sym-880185"></a>

## SDMMaterialEditor::OnEditorSplitterResized

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 269 · prototype

```
void SDMMaterialEditor::OnEditorSplitterResized()
```

[Разбор связанной реализации](symbols-0881.md#sym-880090)

<a id="sym-880186"></a>

## SDMMaterialEditor::BindEditorOnlyDataUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 271 · prototype

```
void SDMMaterialEditor::BindEditorOnlyDataUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880091)

<a id="sym-880187"></a>

## SDMMaterialEditor::UnbindEditorOnlyDataUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 273 · prototype

```
void SDMMaterialEditor::UnbindEditorOnlyDataUpdate()
```

[Разбор связанной реализации](symbols-0881.md#sym-880092)

<a id="sym-880188"></a>

## SDMMaterialEditor::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 275 · prototype

```
void SDMMaterialEditor::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880093)

<a id="sym-880189"></a>

## SDMMaterialEditor::OnPropertyUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 277 · prototype

```
void SDMMaterialEditor::OnPropertyUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880094)

<a id="sym-880190"></a>

## SDMMaterialEditor::OnSlotListUpdate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 279 · prototype

```
void SDMMaterialEditor::OnSlotListUpdate(UDynamicMaterialModelBase * InMaterialModelBase)
```

[Разбор связанной реализации](symbols-0881.md#sym-880095)

<a id="sym-880191"></a>

## SDMMaterialEditor::OnSettingsChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 281 · prototype

```
void SDMMaterialEditor::OnSettingsChanged(const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880096)

<a id="sym-880192"></a>

## SDMMaterialEditor::NavigateForward_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 283 · prototype

```
void SDMMaterialEditor::NavigateForward_Execute()
```

[Разбор связанной реализации](symbols-0881.md#sym-880097)

<a id="sym-880193"></a>

## SDMMaterialEditor::NavigateForward_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 284 · prototype

```
bool SDMMaterialEditor::NavigateForward_CanExecute()
```

[Разбор связанной реализации](symbols-0881.md#sym-880098)

<a id="sym-880194"></a>

## SDMMaterialEditor::NavigateBack_Execute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 286 · prototype

```
void SDMMaterialEditor::NavigateBack_Execute()
```

[Разбор связанной реализации](symbols-0881.md#sym-880099)

<a id="sym-880195"></a>

## SDMMaterialEditor::NavigateBack_CanExecute

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 287 · prototype

```
bool SDMMaterialEditor::NavigateBack_CanExecute()
```

[Разбор связанной реализации](symbols-0881.md#sym-880100)

<a id="sym-880196"></a>

## SDMMaterialEditor::CheckOpacityInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 289 · prototype

```
bool SDMMaterialEditor::CheckOpacityInput(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880101)

<a id="sym-880197"></a>

## SDMMaterialEditor::SelectProperty_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 292 · prototype

```
void SDMMaterialEditor::SelectProperty_Impl(EDMMaterialPropertyType InProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880102)

Комментарий исходника

```
Actions
```

<a id="sym-880198"></a>

## SDMMaterialEditor::EditSlot_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 294 · prototype

```
void SDMMaterialEditor::EditSlot_Impl(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880103)

<a id="sym-880199"></a>

## SDMMaterialEditor::EditComponent_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 296 · prototype

```
void SDMMaterialEditor::EditComponent_Impl(UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880104)

<a id="sym-880200"></a>

## SDMMaterialEditor::EditGlobalSettings_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 298 · prototype

```
void SDMMaterialEditor::EditGlobalSettings_Impl()
```

[Разбор связанной реализации](symbols-0881.md#sym-880105)

<a id="sym-880201"></a>

## SDMMaterialEditor::EditProperties_Impl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialEditor.h, строка 300 · prototype

```
void SDMMaterialEditor::EditProperties_Impl()
```

[Разбор связанной реализации](symbols-0881.md#sym-880106)

<a id="sym-880202"></a>

## SDMMaterialSelectPrompt::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialSelectPrompt.cpp, строка 12 · function

```
void SDMMaterialSelectPrompt::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-880203"></a>

## SDMMaterialSelectPrompt::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialSelectPrompt.cpp, строка 16 · function

```
void SDMMaterialSelectPrompt::Construct(const FArguments & InArgs)
```

AST · строки 16–31

```
18 Вызывает SetCanTick(false)
20 Операция — ChildSlot [ SNew(SBox) .HAlign(HAlign_Center) .Padding(5.0f, 5.0f, 5.0f, 5.0f) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(LOCTEXT("NoActiveMaterial", "No active Material Designer Material.")) ] ]
```

<a id="sym-880204"></a>

## SDMMaterialSelectPrompt::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialSelectPrompt.h, строка 9 · function

```
SDMMaterialSelectPrompt::SLATE_DECLARE_WIDGET(SDMMaterialSelectPrompt,SCompoundWidget)
```

Границы Ctags · строки 9–11

```
11 Пустое тело функции.
```

<a id="sym-880205"></a>

## SDMMaterialSelectPrompt::~SDMMaterialSelectPrompt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialSelectPrompt.h, строка 15 · prototype

```
SDMMaterialSelectPrompt::~SDMMaterialSelectPrompt()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-880206"></a>

## SDMMaterialSelectPrompt::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialSelectPrompt.h, строка 17 · prototype

```
void SDMMaterialSelectPrompt::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0881.md#sym-880203)

<a id="sym-880207"></a>

## SDMMaterialWizard::PrivateRegisterAttributes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 50 · function

```
void SDMMaterialWizard::PrivateRegisterAttributes(FSlateAttributeDescriptor::FInitializer &)
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-880208"></a>

## SDMMaterialWizard::~SDMMaterialWizard

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 54 · function

```
SDMMaterialWizard::~SDMMaterialWizard()
```

AST · строки 54–70

```
56 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
58 Если (!FDynamicMaterialModule::AreUObjectsSafe())
60   Завершает вызов без значения
63 Если (UDynamicMaterialModel* MaterialModel = MaterialModelWeak.Get())
65   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
67     Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().RemoveAll(this)
```

<a id="sym-880209"></a>

## SDMMaterialWizard::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 72 · function

```
void SDMMaterialWizard::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

AST · строки 72–120

```
74 Записывает в DesignerWidgetWeak значение InDesignerWidget
75 Записывает в MaterialModelWeak значение InArgs._MaterialModel
76 Записывает в MaterialObjectProperty значение InArgs._MaterialProperty
78 Вызывает SetCanTick(false)
80 Вызывает FCoreDelegates::OnEnginePreExit.AddSP(this, &SDMMaterialWizard::OnEnginePreExit)
82 Если (MaterialObjectProperty.IsSet())
84   Если (UDynamicMaterialModelBase* MaterialModelBase = MaterialObjectProperty.GetValue().GetMaterialModelBase())
86     Если (UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(MaterialModelBase))
89       Записывает в MaterialModelWeak значение MaterialModel
94 Если (const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>())
96   Если (!Settings->MaterialChannelPresets.IsEmpty())
98     Записывает в CurrentPreset значение Settings->MaterialChannelPresets[0].Name
102 Если (UDynamicMaterialModel* MaterialModel = MaterialModelWeak.Get())
104   Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel))
107     Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().AddSP(this, &SDMMaterialWizard::OnMaterialBuilt)
111 Операция — ChildSlot [ SNew(SScrollBox) + SScrollBox::Slot() .VAlign(EVerticalAlignment::VAlign_Fill) [ CreateLayout() ] ]
```

<a id="sym-880210"></a>

## SDMMaterialWizard::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 122 · function

```
TSharedPtr<SDMMaterialDesigner> SDMMaterialWizard::GetDesignerWidget() const
```

Возвращает результат DesignerWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает DesignerWidgetWeak.Pin()
```

<a id="sym-880211"></a>

## SDMMaterialWizard::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 127 · function

```
UDynamicMaterialModel * SDMMaterialWizard::GetMaterialModel() const
```

Возвращает результат MaterialModelWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает MaterialModelWeak.Get()
```

<a id="sym-880212"></a>

## SDMMaterialWizard::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 132 · function

```
void SDMMaterialWizard::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

AST · строки 132–152

```
134 Если (InTextureAssets.Num() < 2)
136   Завершает вызов без значения
139 Вызывает UDMTextureSetBlueprintFunctionLibrary::CreateTextureSetFromAssetsInteractive( InTextureAssets, FDMTextureSetBuilderOnComplete::CreateSPLambda( this, [this](UDMTextureSet* InTextureSet, bool bInWasAccepted) { if (bInWasAccepted) { HandleDrop_TextureSet(InTextureSet); } } ) )
```

<a id="sym-880213"></a>

## SDMMaterialWizard::HandleDrop_CreateTextureSet::__anone2f069920102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 144 · function

```
SDMMaterialWizard::HandleDrop_CreateTextureSet::__anone2f069920102(UDMTextureSet* InTextureSet, bool bInWasAccepted)
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [this]
145 Если (bInWasAccepted)
147   Вызывает HandleDrop_TextureSet(InTextureSet)
```

<a id="sym-880214"></a>

## SDMMaterialWizard::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 154 · function

```
void SDMMaterialWizard::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

AST · строки 154–212

```
156 Если (!InTextureSet)
158   Завершает вызов без значения
161 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
163 Если (!MaterialModel)
165   Если (!MaterialObjectProperty.IsSet())
167     Завершает вызов без значения
170   Если (!MaterialObjectProperty->IsValid())
172     Завершает вызов без значения
175   Объявляет — UDynamicMaterialInstance* Material = MaterialObjectProperty->GetMaterial();
177   Если (!Material)
179     Записывает в MaterialModel значение UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject(*MaterialObjectProperty)
181   Иначе
183     Объявляет — UDynamicMaterialModelBase* MaterialModelBase = Material->GetMaterialModelBase();
185     Если (!MaterialModelBase)
187       Завершает вызов без значения
190     Записывает в MaterialModel значение Cast<UDynamicMaterialModel>(MaterialModelBase)
193   Если (!MaterialModel)
195     Завершает вызов без значения
199 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
201 Если (!EditorOnlyData)
203   Завершает вызов без значения
206 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("DropTextureSet", "Drop Texture Set"));
208 Вызывает EditorOnlyData->Modify()
209 Вызывает UDMTextureSetFunctionLibrary::AddTextureSetToModel(EditorOnlyData, InTextureSet, /* Replace */ true)
211 Вызывает OpenMaterialInEditor()
```

<a id="sym-880215"></a>

## SDMMaterialWizard::CreateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 214 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateLayout()
```

AST · строки 214–246

```
216 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
218 Возвращает SNew(SBox) .Padding(SeparationDistance) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, SeparationDistance, 0.0f, 0.f) [ CreateModeSelector() ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, SeparationDistance, 0.0f, 0.f) [ SAssignNew(Switcher, SWidgetSwitcher) + SWidgetSwitcher::Slot() [ CreateNewTemplateLayout() ] + SWidgetSwitcher::Slot() [ CreateNewInstanceLayout() ] ] ]
```

<a id="sym-880216"></a>

## SDMMaterialWizard::CreateModeSelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 248 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateModeSelector()
```

AST · строки 248–309

```
250 Объявляет — TSharedRef<SHorizontalBox> Container = SNew(SHorizontalBox);
252 Цикл — for (int32 SwitcherIndex = 0; SwitcherIndex < EDMMaterialWizardMode::Count; ++SwitcherIndex)
254   Выбор ветви — switch (SwitcherIndex)
256     Ветка EDMMaterialWizardMode::Template
258       Операция — Container->AddSlot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FMargin(10.f, 6.f)) .IsChecked(this, &SDMMaterialWizard::IsModeSelected, EDMMaterialWizardMode::Template) .OnCheckStateChanged(this, &SDMMaterialWizard::SetMode, EDMMaterialWizardMode::Template) .ToolTipText(LOCTEXT("PresetModeToolTip", "Set up a new Material based on simple channel presets.")) .Content() [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "BoldFont") .Text(LOCTEXT("PresetMode", "New Material")) ] ]
278       Выходит из ближайшего цикла или switch — break;
281     Ветка EDMMaterialWizardMode::Instance
283       Операция — Container->AddSlot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.f, 0.f, 5.f, 0.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FMargin(10.f, 6.f)) .IsChecked(this, &SDMMaterialWizard::IsModeSelected, EDMMaterialWizardMode::Instance) .OnCheckStateChanged(this, &SDMMaterialWizard::SetMode, EDMMaterialWizardMode::Instance) .ToolTipText(LOCTEXT("TemplateModeToolTip", "Create a new Material Designer Instance based on a template.")) .Content() [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "BoldFont") .Text(LOCTEXT("TemplateMode", "New Material Instance")) ] ]
303       Выходит из ближайшего цикла или switch — break;
308 Возвращает Container
```

<a id="sym-880217"></a>

## SDMMaterialWizard::CreateNewTemplateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 311 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplateLayout()
```

AST · строки 311–362

```
313 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
315 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, SeparationDistance, 0.0f, TitleContentDistance) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "BoldFont") .Text(LOCTEXT("MaterialType", "Material Type")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) .Padding(0.0f, 0.f, 0.0f, TitleContentDistance) [ CreateNewTemplate_ChannelPresets() ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, SeparationDistance, 0.0f, TitleContentDistance) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "BoldFont") .Text(LOCTEXT("AvailableChannels", "Available Channels")) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SAssignNew(PresetChannelContainer, SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) [ CreateNewTemplate_ChannelList() ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.0f, SeparationDistance, 0.0f, 0.f) [ CreateNewTemplate_AcceptButton() ]
```

<a id="sym-880218"></a>

## SDMMaterialWizard::CreateNewTemplate_ChannelPresets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 364 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_ChannelPresets()
```

AST · строки 364–392

```
366 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
368 Объявляет — TSharedRef<SWrapBox> ChannelPresets = SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(WrapBoxSlotPadding) .Orientation(EOrientation::Orient_Horizontal);
373 Перебор — for (const FDMMaterialChannelListPreset& Preset : GetDefault<UDynamicMaterialEditorSettings>()->MaterialChannelPresets)
375   Операция — ChannelPresets->AddSlot() [ SNew(SCheckBox) .Style(FDynamicMaterialEditorStyle::Get(), "DulledSectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(ButtonPadding) .IsChecked(this, &SDMMaterialWizard::Preset_GetState, Preset.Name) .OnCheckStateChanged(this, &SDMMaterialWizard::Preset_OnChange, Preset.Name) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(FText::FromName(Preset.Name)) ] ]
391 Возвращает ChannelPresets
```

<a id="sym-880219"></a>

## SDMMaterialWizard::CreateNewTemplate_ChannelList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 394 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_ChannelList()
```

AST · строки 394–441

```
396 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
398 Объявляет — TSharedRef<SWrapBox> ChannelPresets = SNew(SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(WrapBoxSlotPadding) .Orientation(EOrientation::Orient_Horizontal);
403 Если (const FDMMaterialChannelListPreset* Preset = GetDefault<UDynamicMaterialEditorSettings>()->GetPresetByName(CurrentPreset))
405   Объявляет — TArray<EDMMaterialPropertyType> ChannelList;
407   Перебор — for (const TPair<EDMMaterialPropertyType, UDMMaterialProperty*>& Property : GetDefault<UDynamicMaterialModelEditorOnlyData>()->GetMaterialProperties())
409     Если (Property.Key == EDMMaterialPropertyType::OpacityMask)
411       Переходит к следующей итерации — continue;
414     Если (!Preset->IsPropertyEnabled(Property.Key))
416       Переходит к следующей итерации — continue;
419     Вызывает ChannelList.Add(Property.Key)
422   Цикл — for (int32 Index = 0; Index < ChannelList.Num(); ++Index)
424     Объявляет — const FText PropertyName = UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(ChannelList[Index]);
426     Объявляет — const FText Name = Index == (ChannelList.Num() - 1) ? FText::Format(LOCTEXT("ListEnd", "{0}."), PropertyName) : FText::Format(LOCTEXT("ListEntry", "{0},"), PropertyName);
430     Операция — ChannelPresets->AddSlot() .Padding(TextPadding) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "TinyText") .Text(Name) ]
440 Возвращает ChannelPresets
```

<a id="sym-880220"></a>

## SDMMaterialWizard::CreateNewInstanceLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 443 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstanceLayout()
```

AST · строки 443–479

```
445 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(3.f) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 3.f) [ CreateNewInstance_SearchBox() ] + SVerticalBox::Slot() .AutoHeight() [ CreateNewInstance_Picker() ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.f, 10.f, 0.f, 0.f) [ CreateNewInstance_AcceptButton() ]
```

<a id="sym-880221"></a>

## SDMMaterialWizard::CreateNewInstance_SearchBox

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 481 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_SearchBox()
```

AST · строки 481–488

```
483 Возвращает SAssignNew(AssetSearchBox, SAssetSearchBox) .HintText(NSLOCTEXT("ContentBrowser", "SearchBoxHint", "Search Assets")) .OnTextChanged(this, &SDMMaterialWizard::OnSearchBoxChanged) .OnTextCommitted(this, &SDMMaterialWizard::OnSearchBoxCommitted) .DelayChangeNotificationsWhileTyping(true)
```

<a id="sym-880222"></a>

## SDMMaterialWizard::CreateNewInstance_Picker

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 490 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_Picker()
```

AST · строки 490–535

```
492 Объявляет — FARFilter Filter;
493 Вызывает Filter.ClassPaths.Add(FTopLevelAssetPath(UDynamicMaterialInstance::StaticClass()))
494 Записывает в Filter.bIncludeOnlyOnDiskAssets значение true
495 Вызывает Filter.PackagePaths.Reset()
497 Записывает в TextFilter значение MakeShared<FAssetTextFilter>()
498 Вызывает TextFilter->SetIncludeClassName(true)
499 Вызывает TextFilter->SetIncludeAssetPath(false)
500 Вызывает TextFilter->SetIncludeCollectionNames(false)
502 Записывает в AssetView значение SNew(SAssetView) .InitialCategoryFilter(EContentBrowserItemCategoryFilter::IncludeAssets) .SelectionMode(ESelectionMode::Single) .OnShouldFilterAsset(this, &SDMMaterialWizard::ShouldFilterOutAsset) .OnItemsActivated(this, &SDMMaterialWizard::OnAssetsActivated) .InitialBackendFilter(Filter) .InitialViewType(EAssetViewType::Tile) .InitialAssetSelection({}) .ShowBottomToolbar(false) .AllowDragging(false) .CanShowClasses(false) .CanShowFolders(true) .CanShowReadOnlyFolders(true) .ShowViewOptions(false) .bShowPathViewFilters(false) .FilterRecursivelyWithBackendFilter(false) .CanShowRealTimeThumbnails(true) .CanShowDevelopersFolder(true) .ForceShowEngineContent(true) .ForceShowPluginContent(true) .HighlightedText(TAttribute<FText>(this, &SDMMaterialWizard::GetSearchText)) .ThumbnailLabel(EThumbnailLabel::AssetName) .AllowFocusOnSync(false) .InitialThumbnailSize(EThumbnailSize::Small) .ShowTypeInTileView(false) .TextFilter(TextFilter)
529 Вызывает AssetView->OverrideShowEngineContent()
530 Вызывает AssetView->OverrideShowPluginContent()
531 Вызывает AssetView->OverrideShowDeveloperContent()
532 Вызывает AssetView->RequestSlowFullListRefresh()
534 Возвращает AssetView.ToSharedRef()
```

<a id="sym-880223"></a>

## SDMMaterialWizard::CreateNewInstance_AcceptButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 537 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_AcceptButton()
```

AST · строки 537–551

```
539 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
541 Возвращает SNew(SButton) .IsEnabled(this, &SDMMaterialWizard::NewInstance_CanAccept) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SDMMaterialWizard::NewInstanceAccept_OnClick) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(LOCTEXT("Continue", "Continue")) ]
```

<a id="sym-880224"></a>

## SDMMaterialWizard::CreateNewTemplate_AcceptButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 553 · function

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_AcceptButton()
```

AST · строки 553–566

```
555 Объявляет — using namespace UE::DynamicMaterialDesigner::Private;
557 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SDMMaterialWizard::NewTemplateAccept_OnClick) [ SNew(STextBlock) .TextStyle(FDynamicMaterialEditorStyle::Get(), "RegularFont") .Text(LOCTEXT("Continue", "Continue")) ]
```

<a id="sym-880225"></a>

## SDMMaterialWizard::Preset_GetState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 568 · function

```
ECheckBoxState SDMMaterialWizard::Preset_GetState(FName InPresetName) const
```

AST · строки 568–573

```
570 Возвращает CurrentPreset == InPresetName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-880226"></a>

## SDMMaterialWizard::Preset_OnChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 575 · function

```
void SDMMaterialWizard::Preset_OnChange(ECheckBoxState InState,FName InPresetName)
```

AST · строки 575–586

```
577 Если (InState == ECheckBoxState::Checked)
579   Записывает в CurrentPreset значение InPresetName
581   Если (PresetChannelContainer.IsValid())
583     Вызывает PresetChannelContainer->SetContent(CreateNewTemplate_ChannelList())
```

<a id="sym-880227"></a>

## SDMMaterialWizard::NewTemplateAccept_OnClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 588 · function

```
FReply SDMMaterialWizard::NewTemplateAccept_OnClick()
```

AST · строки 588–634

```
590 Если (CurrentPreset.IsNone())
592   Возвращает FReply::Handled()
595 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
597 Если (!DesignerWidget.IsValid())
599   Возвращает FReply::Handled()
602 Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
604   Вызывает SetChannelListInModel(CurrentPreset, MaterialModel)
606 Иначе
606   Если (MaterialObjectProperty.IsSet())
608     Если (MaterialObjectProperty->IsValid())
610       Объявляет — const FDMScopedUITransaction Transaction(LOCTEXT("CreateMaterialDesignerMaterialInActor", "Create Material Designer Material in Actor"));
612       Если (UObject* Outer = MaterialObjectProperty->GetOuter())
614         Вызывает Outer->Modify()
617       Вызывает CreateTemplateMaterialInActor(CurrentPreset, MaterialObjectProperty.GetValue())
619     Иначе
621       Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid actor property to create new template in."))
623       Вызывает DesignerWidget->ShowSelectPrompt()
626   Иначе
628     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Missing material information for new template."))
630     Вызывает DesignerWidget->ShowSelectPrompt()
633 Возвращает FReply::Handled()
```

<a id="sym-880228"></a>

## SDMMaterialWizard::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 636 · function

```
void SDMMaterialWizard::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

AST · строки 636–662

```
638 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
640 Если (!MaterialModel)
642   Завершает вызов без значения
645 Если (InMaterialModel != MaterialModel)
647   Завершает вызов без значения
650 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
652 Если (!EditorOnlyData)
654   Завершает вызов без значения
657 Если (!EditorOnlyData->NeedsWizard())
659   Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().RemoveAll(this)
660   Вызывает OpenMaterialInEditor()
```

<a id="sym-880229"></a>

## SDMMaterialWizard::OpenMaterialInEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 664 · function

```
void SDMMaterialWizard::OpenMaterialInEditor()
```

AST · строки 664–689

```
666 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
668 Если (!DesignerWidget.IsValid())
670   Завершает вызов без значения
673 Если (MaterialObjectProperty.IsSet())
675   Если (DesignerWidget->OpenObjectMaterialProperty(*MaterialObjectProperty))
677     Завершает вызов без значения
680 Иначе
680   Если (UDynamicMaterialModel* MaterialModel = MaterialModelWeak.Get())
682     Если (DesignerWidget->OpenMaterialModelBase(MaterialModel))
684       Завершает вызов без значения
688 Вызывает DesignerWidget->Empty()
```

<a id="sym-880230"></a>

## SDMMaterialWizard::IsModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 691 · function

```
ECheckBoxState SDMMaterialWizard::IsModeSelected(EDMMaterialWizardMode InMode) const
```

AST · строки 691–699

```
693 Если (Switcher.IsValid() && Switcher->GetActiveWidgetIndex() == InMode)
695   Возвращает ECheckBoxState::Checked
698 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-880231"></a>

## SDMMaterialWizard::SetMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 701 · function

```
void SDMMaterialWizard::SetMode(ECheckBoxState InState,EDMMaterialWizardMode InMode)
```

AST · строки 701–707

```
703 Если (InState == ECheckBoxState::Checked && Switcher.IsValid())
705   Вызывает Switcher->SetActiveWidgetIndex(InMode)
```

<a id="sym-880232"></a>

## SDMMaterialWizard::OnSearchBoxChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 709 · function

```
void SDMMaterialWizard::OnSearchBoxChanged(const FText & InSearchText)
```

Передаёт управление SetSearchText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 709–712

```
711 Вызывает SetSearchText(InSearchText)
```

<a id="sym-880233"></a>

## SDMMaterialWizard::OnSearchBoxCommitted

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 714 · function

```
void SDMMaterialWizard::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type InCommitInfo)
```

Передаёт управление SetSearchText с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 714–717

```
716 Вызывает SetSearchText(InSearchText)
```

<a id="sym-880234"></a>

## SDMMaterialWizard::GetSearchText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 719 · function

```
FText SDMMaterialWizard::GetSearchText() const
```

AST · строки 719–727

```
721 Если (TextFilter.IsValid())
723   Возвращает TextFilter->GetRawFilterText()
726 Возвращает FText::GetEmpty()
```

<a id="sym-880235"></a>

## SDMMaterialWizard::SetSearchText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 729 · function

```
void SDMMaterialWizard::SetSearchText(const FText & InSearchText)
```

AST · строки 729–738

```
731 Если (InSearchText.ToString().Equals(TextFilter->GetRawFilterText().ToString(), ESearchCase::CaseSensitive))
733   Завершает вызов без значения
736 Вызывает TextFilter->SetRawFilterText(InSearchText)
737 Вызывает AssetView->SetUserSearching(!InSearchText.IsEmpty())
```

<a id="sym-880236"></a>

## SDMMaterialWizard::ShouldFilterOutAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 740 · function

```
bool SDMMaterialWizard::ShouldFilterOutAsset(const FAssetData & InAsset) const
```

AST · строки 740–785

```
742 Объявляет — UDynamicMaterialInstance* MaterialInstance = Cast<UDynamicMaterialInstance>(InAsset.GetAsset());
744 Если (!MaterialInstance)
746   Возвращает true
749 Объявляет — UDynamicMaterialModelBase* AssetMaterialModelBase = MaterialInstance->GetMaterialModelBase();
751 Если (!AssetMaterialModelBase)
753   Возвращает true
757 Если (!AssetMaterialModelBase->IsA<UDynamicMaterialModel>())
759   Возвращает true
762 Если (UDynamicMaterialModel* MaterialModel = MaterialModelWeak.Get())
765   Если (AssetMaterialModelBase == MaterialModel)
767     Возвращает true
771 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(AssetMaterialModelBase);
773 Если (!EditorOnlyData)
775   Возвращает true
779 Если (EditorOnlyData->NeedsWizard())
781   Возвращает true
784 Возвращает false
```

<a id="sym-880237"></a>

## SDMMaterialWizard::NewInstance_CanAccept

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 787 · function

```
bool SDMMaterialWizard::NewInstance_CanAccept() const
```

AST · строки 787–790

```
789 Возвращает AssetView.IsValid() && !AssetView->GetSelectedAssets().IsEmpty()
```

<a id="sym-880238"></a>

## SDMMaterialWizard::OnAssetsActivated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 792 · function

```
void SDMMaterialWizard::OnAssetsActivated(TArrayView<const FContentBrowserItem> InSelectedItems,EAssetTypeActivationMethod::Type InActivationMethod)
```

AST · строки 792–821

```
794 Если (InSelectedItems.IsEmpty() || InActivationMethod == EAssetTypeActivationMethod::Previewed)
796   Завершает вызов без значения
799 Объявляет — FAssetData AssetData;
801 Если (!InSelectedItems[0].Legacy_TryGetAssetData(AssetData))
803   Завершает вызов без значения
806 Объявляет — UDynamicMaterialInstance* Instance = Cast<UDynamicMaterialInstance>(AssetData.GetAsset());
808 Если (!Instance)
810   Завершает вызов без значения
813 Объявляет — UDynamicMaterialModel* MaterialModel = Cast<UDynamicMaterialModel>(Instance->GetMaterialModelBase());
815 Если (!MaterialModel)
817   Завершает вызов без значения
820 Вызывает SelectTemplate(MaterialModel)
```

<a id="sym-880239"></a>

## SDMMaterialWizard::NewInstanceAccept_OnClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 823 · function

```
FReply SDMMaterialWizard::NewInstanceAccept_OnClick()
```

AST · строки 823–834

```
825 Если (!AssetView.IsValid())
827   Возвращает FReply::Handled()
830 Объявляет — TArray<FContentBrowserItem> SelectedItems = AssetView->GetSelectedItems();
831 Вызывает OnAssetsActivated(SelectedItems, EAssetTypeActivationMethod::DoubleClicked)
833 Возвращает FReply::Handled()
```

<a id="sym-880240"></a>

## SDMMaterialWizard::OnEnginePreExit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 836 · function

```
void SDMMaterialWizard::OnEnginePreExit()
```

AST · строки 836–844

```
838 Вызывает TextFilter.Reset()
839 Вызывает AssetSearchBox.Reset()
840 Вызывает AssetView.Reset()
841 Вызывает Switcher.Reset()
843 Вызывает ChildSlot.DetachWidget()
```

<a id="sym-880241"></a>

## SDMMaterialWizard::SelectTemplate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 846 · function

```
void SDMMaterialWizard::SelectTemplate(UDynamicMaterialModel * InTemplateModel)
```

AST · строки 846–897

```
848 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
850 Если (!DesignerWidget.IsValid())
852   Завершает вызов без значения
855 Если (MaterialObjectProperty.IsSet())
857   Если (MaterialObjectProperty->IsValid())
859     Объявляет — const FDMScopedUITransaction Transaction(LOCTEXT("CreateMaterialDesignerInstanceInActor", "Create Material Designer Instance in Actor"));
861     Если (UObject* Outer = MaterialObjectProperty->GetOuter())
863       Вызывает Outer->Modify()
866     Вызывает CreateNewDynamicInstanceInActor(InTemplateModel, MaterialObjectProperty.GetValue())
868   Иначе
870     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid actor property to create new dynamic material in."))
872     Вызывает DesignerWidget->ShowSelectPrompt()
875 Иначе
875   Если (UDynamicMaterialModel* MaterialModel = GetMaterialModel())
877     Если (UDynamicMaterialInstance* Instance = MaterialModel->GetDynamicMaterialInstance())
879       Объявляет — const FDMScopedUITransaction Transaction(LOCTEXT("ReplaceMaterialDesignerModelInMaterial", "Replace Material Designer Model in Material"));
880       Вызывает Instance->Modify()
882       Вызывает CreateDynamicMaterialInInstance(InTemplateModel, Instance)
884     Иначе
886       Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Unable to find material instance to create new dynamic material in."))
888       Вызывает DesignerWidget->ShowSelectPrompt()
891   Иначе
893     Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Missing material information for dynamic material."))
895     Вызывает DesignerWidget->ShowSelectPrompt()
```

<a id="sym-880242"></a>

## SDMMaterialWizard::CreateDynamicMaterialInInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 899 · function

```
void SDMMaterialWizard::CreateDynamicMaterialInInstance(UDynamicMaterialModel * InTemplateModel,UDynamicMaterialInstance * InToInstance)
```

AST · строки 899–915

```
901 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
903 Если (!DesignerWidget.IsValid())
905   Завершает вызов без значения
908 Если (!UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial(InTemplateModel, InToInstance))
910   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new dynamic model in existing instance."))
911   Завершает вызов без значения
914 Вызывает DesignerWidget->OpenMaterialModelBase(InToInstance->GetMaterialModelBase())
```

<a id="sym-880243"></a>

## SDMMaterialWizard::CreateNewDynamicInstanceInActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 917 · function

```
void SDMMaterialWizard::CreateNewDynamicInstanceInActor(UDynamicMaterialModel * InFromModel,FDMObjectMaterialProperty & InMaterialObjectProperty)
```

AST · строки 917–963

```
919 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
921 Если (!DesignerWidget.IsValid())
923   Завершает вызов без значения
926 Объявляет — UObject* Outer = InMaterialObjectProperty.GetOuter();
928 Если (!Outer)
930   Завершает вызов без значения
933 Объявляет — UDynamicMaterialInstanceFactory* Factory = NewObject<UDynamicMaterialInstanceFactory>(GetTransientPackage(), TEXT("MaterialDesigner"));
935 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(Factory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), Outer, NAME_None, RF_Transactional | RF_Public, nullptr, GWarn ));
944 Если (!NewInstance)
946   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new material instance."))
947   Завершает вызов без значения
950 Если (!UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial(InFromModel, NewInstance))
952   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new dynamic model in new instance."))
953   Завершает вызов без значения
956 Если (!UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(InMaterialObjectProperty, NewInstance))
958   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to set material instance on object."))
959   Завершает вызов без значения
962 Вызывает DesignerWidget->OpenObjectMaterialProperty(InMaterialObjectProperty)
```

<a id="sym-880244"></a>

## SDMMaterialWizard::SetChannelListInModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 965 · function

```
void SDMMaterialWizard::SetChannelListInModel(FName InChannelList,UDynamicMaterialModel * InMaterialModel)
```

AST · строки 965–1000

```
967 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
969 Если (!DesignerWidget.IsValid())
971   Завершает вызов без значения
974 Объявляет — UDynamicMaterialModel* MaterialModel = GetMaterialModel();
976 Если (!MaterialModel)
978   Завершает вызов без значения
981 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(MaterialModel);
983 Если (!EditorOnlyData)
985   Завершает вызов без значения
988 Вызывает EditorOnlyData->GetOnMaterialBuiltDelegate().RemoveAll(this)
989 Вызывает EditorOnlyData->SetChannelListPreset(InChannelList)
990 Вызывает EditorOnlyData->OnWizardComplete()
992 Если (MaterialObjectProperty.IsSet())
994   Вызывает DesignerWidget->OpenObjectMaterialProperty(*MaterialObjectProperty)
996 Иначе
998   Вызывает DesignerWidget->OpenMaterialModelBase(MaterialModel)
```

<a id="sym-880245"></a>

## SDMMaterialWizard::CreateTemplateMaterialInActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.cpp, строка 1002 · function

```
void SDMMaterialWizard::CreateTemplateMaterialInActor(FName InChannelList,FDMObjectMaterialProperty & InMaterialObjectProperty)
```

AST · строки 1002–1049

```
1004 Объявляет — TSharedPtr<SDMMaterialDesigner> DesignerWidget = GetDesignerWidget();
1006 Если (!DesignerWidget.IsValid())
1008   Завершает вызов без значения
1011 Объявляет — UObject* Outer = InMaterialObjectProperty.GetOuter();
1013 Если (!Outer)
1015   Завершает вызов без значения
1018 Объявляет — UDynamicMaterialInstanceFactory* Factory = NewObject<UDynamicMaterialInstanceFactory>(GetTransientPackage(), TEXT("MaterialDesigner"));
1020 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(Factory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), Outer, NAME_None, RF_Transactional | RF_Public, nullptr, GWarn ));
1029 Если (!NewInstance)
1031   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new material instance."))
1032   Завершает вызов без значения
1035 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(NewInstance))
1037   Вызывает EditorOnlyData->SetChannelListPreset(InChannelList)
1038   Вызывает EditorOnlyData->OnWizardComplete()
1039   Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Immediate)
1042 Если (!UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(InMaterialObjectProperty, NewInstance))
1044   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to set material template on object."))
1045   Завершает вызов без значения
1048 Вызывает DesignerWidget->OpenMaterialModelBase(NewInstance->GetMaterialModelBase())
```

<a id="sym-880246"></a>

## SDMMaterialWizard::SLATE_DECLARE_WIDGET

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 32 · function

```
SDMMaterialWizard::SLATE_DECLARE_WIDGET(SDMMaterialWizard,SCompoundWidget)
```

Границы Ctags · строки 32–37

```
37 Пустое тело функции.
```

<a id="sym-880247"></a>

## SDMMaterialWizard::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 38 · prototype

```
SDMMaterialWizard::SLATE_ARGUMENT(UDynamicMaterialModel *,MaterialModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-880248"></a>

## SDMMaterialWizard::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 44 · prototype

```
void SDMMaterialWizard::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialDesigner> & InDesignerWidget)
```

[Разбор связанной реализации](symbols-0881.md#sym-880209)

<a id="sym-880249"></a>

## SDMMaterialWizard::GetDesignerWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 46 · prototype

```
TSharedPtr<SDMMaterialDesigner> SDMMaterialWizard::GetDesignerWidget() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880210)

<a id="sym-880250"></a>

## SDMMaterialWizard::GetMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 48 · prototype

```
UDynamicMaterialModel * SDMMaterialWizard::GetMaterialModel() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880211)

<a id="sym-880251"></a>

## SDMMaterialWizard::HandleDrop_CreateTextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 50 · prototype

```
void SDMMaterialWizard::HandleDrop_CreateTextureSet(const TArray<FAssetData> & InTextureAssets)
```

[Разбор связанной реализации](symbols-0881.md#sym-880212)

<a id="sym-880252"></a>

## SDMMaterialWizard::HandleDrop_TextureSet

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 52 · prototype

```
void SDMMaterialWizard::HandleDrop_TextureSet(UDMTextureSet * InTextureSet)
```

[Разбор связанной реализации](symbols-0881.md#sym-880214)

<a id="sym-880253"></a>

## SDMMaterialWizard::CreateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 74 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateLayout()
```

[Разбор связанной реализации](symbols-0881.md#sym-880215)

Комментарий исходника

```
Creation of widgets.
```

<a id="sym-880254"></a>

## SDMMaterialWizard::CreateModeSelector

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 75 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateModeSelector()
```

[Разбор связанной реализации](symbols-0881.md#sym-880216)

<a id="sym-880255"></a>

## SDMMaterialWizard::CreateNewTemplateLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 76 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplateLayout()
```

[Разбор связанной реализации](symbols-0881.md#sym-880217)

<a id="sym-880256"></a>

## SDMMaterialWizard::CreateNewTemplate_ChannelPresets

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 77 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_ChannelPresets()
```

[Разбор связанной реализации](symbols-0881.md#sym-880218)

<a id="sym-880257"></a>

## SDMMaterialWizard::CreateNewTemplate_ChannelList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 78 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_ChannelList()
```

[Разбор связанной реализации](symbols-0881.md#sym-880219)

<a id="sym-880258"></a>

## SDMMaterialWizard::CreateNewTemplate_AcceptButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 79 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewTemplate_AcceptButton()
```

[Разбор связанной реализации](symbols-0881.md#sym-880224)

<a id="sym-880259"></a>

## SDMMaterialWizard::CreateNewInstanceLayout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 80 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstanceLayout()
```

[Разбор связанной реализации](symbols-0881.md#sym-880220)

<a id="sym-880260"></a>

## SDMMaterialWizard::CreateNewInstance_SearchBox

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 81 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_SearchBox()
```

[Разбор связанной реализации](symbols-0881.md#sym-880221)

<a id="sym-880261"></a>

## SDMMaterialWizard::CreateNewInstance_Picker

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 82 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_Picker()
```

[Разбор связанной реализации](symbols-0881.md#sym-880222)

<a id="sym-880262"></a>

## SDMMaterialWizard::CreateNewInstance_AcceptButton

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 83 · prototype

```
TSharedRef<SWidget> SDMMaterialWizard::CreateNewInstance_AcceptButton()
```

[Разбор связанной реализации](symbols-0881.md#sym-880223)

<a id="sym-880263"></a>

## SDMMaterialWizard::Preset_GetState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 86 · prototype

```
ECheckBoxState SDMMaterialWizard::Preset_GetState(FName InPresetName) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880225)

Комментарий исходника

```
Attributes and Events
```

<a id="sym-880264"></a>

## SDMMaterialWizard::Preset_OnChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 87 · prototype

```
void SDMMaterialWizard::Preset_OnChange(ECheckBoxState InState,FName InPresetName)
```

[Разбор связанной реализации](symbols-0881.md#sym-880226)

<a id="sym-880265"></a>

## SDMMaterialWizard::NewTemplateAccept_OnClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 89 · prototype

```
FReply SDMMaterialWizard::NewTemplateAccept_OnClick()
```

[Разбор связанной реализации](symbols-0881.md#sym-880227)

<a id="sym-880266"></a>

## SDMMaterialWizard::OnMaterialBuilt

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 91 · prototype

```
void SDMMaterialWizard::OnMaterialBuilt(UDynamicMaterialModelBase * InMaterialModel)
```

[Разбор связанной реализации](symbols-0881.md#sym-880228)

<a id="sym-880267"></a>

## SDMMaterialWizard::OpenMaterialInEditor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 93 · prototype

```
void SDMMaterialWizard::OpenMaterialInEditor()
```

[Разбор связанной реализации](symbols-0881.md#sym-880229)

<a id="sym-880268"></a>

## SDMMaterialWizard::IsModeSelected

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 95 · prototype

```
ECheckBoxState SDMMaterialWizard::IsModeSelected(EDMMaterialWizardMode InMode) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880230)

<a id="sym-880269"></a>

## SDMMaterialWizard::SetMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 97 · prototype

```
void SDMMaterialWizard::SetMode(ECheckBoxState InState,EDMMaterialWizardMode InMode)
```

[Разбор связанной реализации](symbols-0881.md#sym-880231)

<a id="sym-880270"></a>

## SDMMaterialWizard::OnSearchBoxChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 99 · prototype

```
void SDMMaterialWizard::OnSearchBoxChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0881.md#sym-880232)

<a id="sym-880271"></a>

## SDMMaterialWizard::OnSearchBoxCommitted

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 100 · prototype

```
void SDMMaterialWizard::OnSearchBoxCommitted(const FText & InSearchText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0881.md#sym-880233)

<a id="sym-880272"></a>

## SDMMaterialWizard::GetSearchText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 102 · prototype

```
FText SDMMaterialWizard::GetSearchText() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880234)

<a id="sym-880273"></a>

## SDMMaterialWizard::SetSearchText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 103 · prototype

```
void SDMMaterialWizard::SetSearchText(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0881.md#sym-880235)

<a id="sym-880274"></a>

## SDMMaterialWizard::ShouldFilterOutAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 105 · prototype

```
bool SDMMaterialWizard::ShouldFilterOutAsset(const FAssetData & InAsset) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880236)

<a id="sym-880275"></a>

## SDMMaterialWizard::NewInstance_CanAccept

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 107 · prototype

```
bool SDMMaterialWizard::NewInstance_CanAccept() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880237)

<a id="sym-880276"></a>

## SDMMaterialWizard::OnAssetsActivated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 109 · prototype

```
void SDMMaterialWizard::OnAssetsActivated(TArrayView<const FContentBrowserItem> InSelectedItems,EAssetTypeActivationMethod::Type InActivationMethod)
```

[Разбор связанной реализации](symbols-0881.md#sym-880238)

<a id="sym-880277"></a>

## SDMMaterialWizard::NewInstanceAccept_OnClick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 111 · prototype

```
FReply SDMMaterialWizard::NewInstanceAccept_OnClick()
```

[Разбор связанной реализации](symbols-0881.md#sym-880239)

<a id="sym-880278"></a>

## SDMMaterialWizard::OnEnginePreExit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 113 · prototype

```
void SDMMaterialWizard::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-0881.md#sym-880240)

<a id="sym-880279"></a>

## SDMMaterialWizard::SelectTemplate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 116 · prototype

```
void SDMMaterialWizard::SelectTemplate(UDynamicMaterialModel * InTemplateModel)
```

[Разбор связанной реализации](symbols-0881.md#sym-880241)

Комментарий исходника

```
Operations
```

<a id="sym-880280"></a>

## SDMMaterialWizard::CreateDynamicMaterialInInstance

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 118 · prototype

```
void SDMMaterialWizard::CreateDynamicMaterialInInstance(UDynamicMaterialModel * InTemplateModel,UDynamicMaterialInstance * InToInstance)
```

[Разбор связанной реализации](symbols-0881.md#sym-880242)

<a id="sym-880281"></a>

## SDMMaterialWizard::CreateNewDynamicInstanceInActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 120 · prototype

```
void SDMMaterialWizard::CreateNewDynamicInstanceInActor(UDynamicMaterialModel * InFromModel,FDMObjectMaterialProperty & InMaterialObjectProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880243)

<a id="sym-880282"></a>

## SDMMaterialWizard::SetChannelListInModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 122 · prototype

```
void SDMMaterialWizard::SetChannelListInModel(FName InChannelList,UDynamicMaterialModel * InMaterialModel)
```

[Разбор связанной реализации](symbols-0881.md#sym-880244)

<a id="sym-880283"></a>

## SDMMaterialWizard::CreateTemplateMaterialInActor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/SDMMaterialWizard.h, строка 124 · prototype

```
void SDMMaterialWizard::CreateTemplateMaterialInActor(FName InChannelList,FDMObjectMaterialProperty & InMaterialObjectProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880245)

<a id="sym-880284"></a>

## SDMMaterialComponentPreview::SDMMaterialComponentPreview

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 19 · function

```
SDMMaterialComponentPreview::SDMMaterialComponentPreview()
```

AST · строки 19–24

```
20 Инициализирует — : Brush(FSlateMaterialBrush(FVector2D(1.f, 1.f))) , PreviewSize(FVector2D(48.f))
23 Вызывает Brush.SetUVRegion(FBox2f(FVector2f::ZeroVector, FVector2f::UnitVector))
```

<a id="sym-880285"></a>

## SDMMaterialComponentPreview::~SDMMaterialComponentPreview

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 26 · function

```
SDMMaterialComponentPreview::~SDMMaterialComponentPreview()
```

AST · строки 26–48

```
28 Если (EndOfFrameDelegateHandle.IsValid())
30   Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameDelegateHandle)
31   Вызывает EndOfFrameDelegateHandle.Reset()
34 Если (!FDynamicMaterialModule::AreUObjectsSafe())
36   Завершает вызов без значения
39 Если (UDMMaterialComponent* Component = ComponentWeak.Get())
41   Вызывает Component->GetOnUpdate().RemoveAll(this)
43   Если (TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin())
45     Вызывает EditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterial(Component)
```

<a id="sym-880286"></a>

## SDMMaterialComponentPreview::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 50 · function

```
void SDMMaterialComponentPreview::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InComponent)
```

AST · строки 50–74

```
52 Записывает в EditorWidgetWeak значение InEditorWidget
53 Записывает в ComponentWeak значение InComponent
54 Записывает в PreviewSize значение InArgs._PreviewSize
56 Записывает в PreviewMaterialBaseWeak значение InEditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterial(InComponent)
57 Записывает в PreviewMaterialDynamicWeak значение InEditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterialDynamic(PreviewMaterialBaseWeak.Get())
58 Записывает в MaterialModelBaseWeak значение InEditorWidget->GetPreviewMaterialModelBase()
60 Вызывает SetCanTick(true)
62 Если (ensure(IsValid(InComponent)))
64   Вызывает InComponent->GetOnUpdate().AddSP(this, &SDMMaterialComponentPreview::OnComponentUpdated)
65   Вызывает OnComponentUpdated(InComponent, InComponent, EDMUpdateType::Structure)
68 Операция — ChildSlot [ SAssignNew(PreviewImage, SImage) .Image(&Brush) .DesiredSizeOverride(PreviewSize) ]
```

<a id="sym-880287"></a>

## SDMMaterialComponentPreview::GetBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 76 · function

```
FSlateMaterialBrush & SDMMaterialComponentPreview::GetBrush()
```

Границы Ctags · строки 76–79

```
78 Возвращает Brush
```

<a id="sym-880288"></a>

## SDMMaterialComponentPreview::GetPreviewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 81 · function

```
const FVector2D & SDMMaterialComponentPreview::GetPreviewSize() const
```

Границы Ctags · строки 81–84

```
83 Возвращает PreviewSize
```

<a id="sym-880289"></a>

## SDMMaterialComponentPreview::SetPreviewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 86 · function

```
void SDMMaterialComponentPreview::SetPreviewSize(const FVector2D & InSize)
```

AST · строки 86–99

```
88 Если (PreviewSize.Equals(InSize))
90   Завершает вызов без значения
93 Записывает в PreviewSize значение InSize
95 Если (PreviewImage.IsValid())
97   Вызывает PreviewImage->SetDesiredSizeOverride(PreviewSize)
```

<a id="sym-880290"></a>

## SDMMaterialComponentPreview::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 101 · function

```
UDMMaterialComponent * SDMMaterialComponentPreview::GetComponent() const
```

Возвращает результат ComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает ComponentWeak.Get()
```

<a id="sym-880291"></a>

## SDMMaterialComponentPreview::GetPreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 106 · function

```
UMaterial * SDMMaterialComponentPreview::GetPreviewMaterial() const
```

Возвращает результат PreviewMaterialBaseWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает PreviewMaterialBaseWeak.Get()
```

<a id="sym-880292"></a>

## SDMMaterialComponentPreview::GetPreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 111 · function

```
UMaterialInstanceDynamic * SDMMaterialComponentPreview::GetPreviewMaterialDynamic() const
```

Возвращает результат PreviewMaterialDynamicWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает PreviewMaterialDynamicWeak.Get()
```

<a id="sym-880293"></a>

## SDMMaterialComponentPreview::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 116 · function

```
void SDMMaterialComponentPreview::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 116–124

```
118 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
120 Если (!PreviewMaterialBaseWeak.IsValid() || !PreviewMaterialDynamicWeak.IsValid())
122   Вызывает Brush.SetMaterial(nullptr)
```

<a id="sym-880294"></a>

## SDMMaterialComponentPreview::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 126 · function

```
void SDMMaterialComponentPreview::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

AST · строки 126–171

```
129 Если (EndOfFrameDelegateHandle.IsValid())
131   Завершает вызов без значения
134 Если (InComponent != ComponentWeak.Get() || !IsValid(InComponent) || !InComponent->IsComponentValid())
136   Завершает вызов без значения
139 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
141 Если (!EditorWidget.IsValid())
143   Завершает вызов без значения
146 Объявляет — UMaterialInstanceDynamic* MID = PreviewMaterialDynamicWeak.Get();
148 Если (MID && !EnumHasAnyFlags(InUpdateType, EDMUpdateType::Structure))
150   Если (UDMMaterialValue* Value = Cast<UDMMaterialValue>(InSource))
152     Вызывает Value->SetMIDParameter(MID)
154   Иначе
154     Если (UDMMaterialValueDynamic* ValueDynamic = Cast<UDMMaterialValueDynamic>(InSource))
156       Вызывает ValueDynamic->SetMIDParameter(MID)
158     Иначе
158       Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(InSource))
160         Вызывает TextureUV->SetMIDParameters(MID)
162       Иначе
162         Если (UDMTextureUVDynamic* TextureUVDynamic = Cast<UDMTextureUVDynamic>(InSource))
164           Вызывает TextureUVDynamic->SetMIDParameters(MID)
167 Иначе
167   Если (!EndOfFrameDelegateHandle.IsValid())
169     Записывает в EndOfFrameDelegateHandle значение FCoreDelegates::OnEndFrame.AddSP(this, &SDMMaterialComponentPreview::OnEndOfFrame)
```

<a id="sym-880295"></a>

## SDMMaterialComponentPreview::OnEndOfFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 173 · function

```
void SDMMaterialComponentPreview::OnEndOfFrame()
```

AST · строки 173–182

```
175 Если (EndOfFrameDelegateHandle.IsValid())
177   Вызывает FCoreDelegates::OnEndFrame.Remove(EndOfFrameDelegateHandle)
178   Вызывает EndOfFrameDelegateHandle.Reset()
181 Вызывает RecreateMaterial()
```

<a id="sym-880296"></a>

## SDMMaterialComponentPreview::RecreateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.cpp, строка 184 · function

```
void SDMMaterialComponentPreview::RecreateMaterial()
```

AST · строки 184–247

```
186 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = EditorWidgetWeak.Pin();
188 Если (!EditorWidget.IsValid())
190   Завершает вызов без значения
193 Объявляет — UDMMaterialComponent* Component = ComponentWeak.Get();
195 Если (!Component)
197   Завершает вызов без значения
200 Объявляет — UMaterial* PreviewMaterialBase = PreviewMaterialBaseWeak.Get();
202 Если (!PreviewMaterialBase)
204   Записывает в PreviewMaterialBase значение EditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterial(Component)
207 Если (UDMMaterialStage* Stage = Cast<UDMMaterialStage>(Component))
209   Вызывает Stage->GeneratePreviewMaterial(PreviewMaterialBase)
211   Вызывает EditorWidget->GetPreviewMaterialManager()->FreePreviewMaterialDynamic(PreviewMaterialBase)
212   Записывает в PreviewMaterialDynamicWeak значение EditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterialDynamic(PreviewMaterialBase)
214   Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
216   Если (UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(PreviewMaterialModelBase))
218     Вызывает PreviewMaterialModel->ApplyComponents(PreviewMaterialDynamicWeak.Get())
220   Иначе
220     Если (UDynamicMaterialModelDynamic* PreviewMaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
222       Вызывает PreviewMaterialModelDynamic->ApplyComponents(PreviewMaterialDynamicWeak.Get())
225   Вызывает Brush.SetMaterial(PreviewMaterialDynamicWeak.Get())
227 Иначе
227   Если (UDMMaterialProperty* Property = Cast<UDMMaterialProperty>(Component))
229     Вызывает Property->GeneratePreviewMaterial(PreviewMaterialBase)
231     Вызывает EditorWidget->GetPreviewMaterialManager()->FreePreviewMaterialDynamic(PreviewMaterialBase)
232     Записывает в PreviewMaterialDynamicWeak значение EditorWidget->GetPreviewMaterialManager()->CreatePreviewMaterialDynamic(PreviewMaterialBase)
234     Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = EditorWidget->GetPreviewMaterialModelBase();
236     Если (UDynamicMaterialModel* PreviewMaterialModel = Cast<UDynamicMaterialModel>(PreviewMaterialModelBase))
238       Вызывает PreviewMaterialModel->ApplyComponents(PreviewMaterialDynamicWeak.Get())
240     Иначе
240       Если (UDynamicMaterialModelDynamic* PreviewMaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
242         Вызывает PreviewMaterialModelDynamic->ApplyComponents(PreviewMaterialDynamicWeak.Get())
245     Вызывает Brush.SetMaterial(PreviewMaterialDynamicWeak.Get())
```

<a id="sym-880297"></a>

## SDMMaterialComponentPreview::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 25 · function

```
SDMMaterialComponentPreview::SLATE_BEGIN_ARGS(SDMMaterialComponentPreview)
```

AST · строки 25–27

```
26 Инициализирует — : _PreviewSize(FVector2D(48.f, 48.f))
27 Пустое тело функции.
```

<a id="sym-880298"></a>

## SDMMaterialComponentPreview::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 28 · prototype

```
SDMMaterialComponentPreview::SLATE_ARGUMENT(FVector2D,PreviewSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-880299"></a>

## SDMMaterialComponentPreview::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 35 · prototype

```
void SDMMaterialComponentPreview::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880286)

<a id="sym-880300"></a>

## SDMMaterialComponentPreview::GetBrush

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 37 · prototype

```
FSlateMaterialBrush & SDMMaterialComponentPreview::GetBrush()
```

[Разбор связанной реализации](symbols-0881.md#sym-880287)

<a id="sym-880301"></a>

## SDMMaterialComponentPreview::GetPreviewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 39 · prototype

```
const FVector2D & SDMMaterialComponentPreview::GetPreviewSize() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880288)

<a id="sym-880302"></a>

## SDMMaterialComponentPreview::SetPreviewSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 41 · prototype

```
void SDMMaterialComponentPreview::SetPreviewSize(const FVector2D & InSize)
```

[Разбор связанной реализации](symbols-0881.md#sym-880289)

<a id="sym-880303"></a>

## SDMMaterialComponentPreview::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 43 · prototype

```
UDMMaterialComponent * SDMMaterialComponentPreview::GetComponent() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880290)

<a id="sym-880304"></a>

## SDMMaterialComponentPreview::GetPreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 45 · prototype

```
UMaterial * SDMMaterialComponentPreview::GetPreviewMaterial() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880291)

<a id="sym-880305"></a>

## SDMMaterialComponentPreview::GetPreviewMaterialDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 47 · prototype

```
UMaterialInstanceDynamic * SDMMaterialComponentPreview::GetPreviewMaterialDynamic() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880292)

<a id="sym-880306"></a>

## SDMMaterialComponentPreview::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 50 · prototype

```
void SDMMaterialComponentPreview::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0881.md#sym-880293)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-880307"></a>

## SDMMaterialComponentPreview::OnComponentUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 64 · prototype

```
void SDMMaterialComponentPreview::OnComponentUpdated(UDMMaterialComponent * InComponent,UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0881.md#sym-880294)

<a id="sym-880308"></a>

## SDMMaterialComponentPreview::OnEndOfFrame

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 66 · prototype

```
void SDMMaterialComponentPreview::OnEndOfFrame()
```

[Разбор связанной реализации](symbols-0881.md#sym-880295)

<a id="sym-880309"></a>

## SDMMaterialComponentPreview::RecreateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMMaterialComponentPreview.h, строка 68 · prototype

```
void SDMMaterialComponentPreview::RecreateMaterial()
```

[Разбор связанной реализации](symbols-0881.md#sym-880296)

<a id="sym-880310"></a>

## SDMTextureUVVisualizer::SDMTextureUVVisualizer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 49 · function

```
SDMTextureUVVisualizer::SDMTextureUVVisualizer()
```

AST · строки 49–61

```
50 Инициализирует — : bIsPopout(false) , bPivotEditMode(false) , CurrentAbsoluteSize(FVector2f::ZeroVector) , CurrentAbsoluteCenter(FVector2f::ZeroVector) , ScrubbingMode(EScrubbingMode::None) , ScrubbingStartAbsoluteCenter(FVector2f::ZeroVector) , ScrubbingStartAbsoluteMouse(FVector2f::ZeroVector) , HandleAxis(EHandleAxis::None) , ValueStart(FVector2D::ZeroVector) , bInvertTiling(false)
60 Пустое тело функции.
```

<a id="sym-880311"></a>

## SDMTextureUVVisualizer::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 63 · function

```
void SDMTextureUVVisualizer::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage)
```

AST · строки 63–86

```
65 Вызывает check(InMaterialStage)
66 Вызывает check(InArgs._TextureUV || InArgs._TextureUVDynamic)
68 Записывает в EditorWidgetWeak значение InEditorWidget
69 Записывает в StageWeak значение InMaterialStage
71 Записывает в TextureUVComponentWeak значение InArgs._TextureUV ? static_cast<UDMMaterialComponent*>(InArgs._TextureUV) : static_cast<UDMMaterialComponent*>(InArgs._TextureUVDynamic)
75 Записывает в bIsPopout значение InArgs._IsPopout
77 Вызывает SetCanTick(true)
79 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
81 Операция — ChildSlot [ SAssignNew(StagePreview, SDMMaterialComponentPreview, InEditorWidget, InMaterialStage) .PreviewSize(bIsPopout ? TextureUVVisualizerPopoutImageSize : TextureUVVisualizerImageSize) ]
```

<a id="sym-880312"></a>

## SDMTextureUVVisualizer::GetScrubbingMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 88 · function

```
SDMTextureUVVisualizer::EScrubbingMode SDMTextureUVVisualizer::GetScrubbingMode() const
```

AST · строки 88–91

```
90 Возвращает ScrubbingMode
```

<a id="sym-880313"></a>

## SDMTextureUVVisualizer::IsInPivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 93 · function

```
bool SDMTextureUVVisualizer::IsInPivotEditMode() const
```

AST · строки 93–96

```
95 Возвращает bPivotEditMode
```

<a id="sym-880314"></a>

## SDMTextureUVVisualizer::SetInPivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 98 · function

```
void SDMTextureUVVisualizer::SetInPivotEditMode(bool bInEditingPivot)
```

Выполняет присваивание bPivotEditMode из bInEditingPivot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в bPivotEditMode значение bInEditingPivot
```

<a id="sym-880315"></a>

## SDMTextureUVVisualizer::TogglePivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 103 · function

```
void SDMTextureUVVisualizer::TogglePivotEditMode()
```

AST · строки 103–106

```
105 Вызывает SetInPivotEditMode(!IsInPivotEditMode())
```

<a id="sym-880316"></a>

## SDMTextureUVVisualizer::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 108 · function

```
UDMMaterialStage * SDMTextureUVVisualizer::GetStage() const
```

Возвращает результат StageWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает StageWeak.Get()
```

<a id="sym-880317"></a>

## SDMTextureUVVisualizer::GetTextureUVComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 113 · function

```
UDMMaterialComponent * SDMTextureUVVisualizer::GetTextureUVComponent() const
```

Возвращает результат TextureUVComponentWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает TextureUVComponentWeak.Get()
```

<a id="sym-880318"></a>

## SDMTextureUVVisualizer::GetTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 118 · function

```
UDMTextureUV * SDMTextureUVVisualizer::GetTextureUV() const
```

AST · строки 118–121

```
120 Возвращает Cast<UDMTextureUV>(GetTextureUVComponent())
```

<a id="sym-880319"></a>

## SDMTextureUVVisualizer::GetTextureUVDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 123 · function

```
UDMTextureUVDynamic * SDMTextureUVVisualizer::GetTextureUVDynamic() const
```

AST · строки 123–126

```
125 Возвращает Cast<UDMTextureUVDynamic>(GetTextureUVComponent())
```

<a id="sym-880320"></a>

## SDMTextureUVVisualizer::GetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 128 · function

```
const FVector2D & SDMTextureUVVisualizer::GetOffset() const
```

Границы Ctags · строки 128–141

```
130 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
132   Возвращает TextureUVDynamic->GetOffset()
135 Если (UDMTextureUV* TextureUV = GetTextureUV())
137   Возвращает TextureUV->GetOffset()
140 Возвращает GetDefault<UDMTextureUV>()->GetOffset()
```

<a id="sym-880321"></a>

## SDMTextureUVVisualizer::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 143 · function

```
bool SDMTextureUVVisualizer::SetOffset(const FVector2D & InOffset)
```

AST · строки 143–158

```
145 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
147   Вызывает TextureUVDynamic->SetOffset(InOffset)
148   Возвращает true
151 Если (UDMTextureUV* TextureUV = GetTextureUV())
153   Вызывает TextureUV->SetOffset(InOffset)
154   Возвращает true
157 Возвращает false
```

<a id="sym-880322"></a>

## SDMTextureUVVisualizer::GetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 160 · function

```
float SDMTextureUVVisualizer::GetRotation() const
```

AST · строки 160–173

```
162 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
164   Возвращает TextureUVDynamic->GetRotation()
167 Если (UDMTextureUV* TextureUV = GetTextureUV())
169   Возвращает TextureUV->GetRotation()
172 Возвращает GetDefault<UDMTextureUV>()->GetRotation()
```

<a id="sym-880323"></a>

## SDMTextureUVVisualizer::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 175 · function

```
bool SDMTextureUVVisualizer::SetRotation(float InRotation)
```

AST · строки 175–190

```
177 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
179   Вызывает TextureUVDynamic->SetRotation(InRotation)
180   Возвращает true
183 Если (UDMTextureUV* TextureUV = GetTextureUV())
185   Вызывает TextureUV->SetRotation(InRotation)
186   Возвращает true
189 Возвращает false
```

<a id="sym-880324"></a>

## SDMTextureUVVisualizer::GetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 192 · function

```
const FVector2D & SDMTextureUVVisualizer::GetTiling() const
```

Границы Ctags · строки 192–205

```
194 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
196   Возвращает TextureUVDynamic->GetTiling()
199 Если (UDMTextureUV* TextureUV = GetTextureUV())
201   Возвращает TextureUV->GetTiling()
204 Возвращает GetDefault<UDMTextureUV>()->GetTiling()
```

<a id="sym-880325"></a>

## SDMTextureUVVisualizer::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 207 · function

```
bool SDMTextureUVVisualizer::SetTiling(const FVector2D & InTiling)
```

AST · строки 207–222

```
209 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
211   Вызывает TextureUVDynamic->SetTiling(InTiling)
212   Возвращает true
215 Если (UDMTextureUV* TextureUV = GetTextureUV())
217   Вызывает TextureUV->SetTiling(InTiling)
218   Возвращает true
221 Возвращает false
```

<a id="sym-880326"></a>

## SDMTextureUVVisualizer::GetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 224 · function

```
const FVector2D & SDMTextureUVVisualizer::GetPivot() const
```

Границы Ctags · строки 224–237

```
226 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
228   Возвращает TextureUVDynamic->GetPivot()
231 Если (UDMTextureUV* TextureUV = GetTextureUV())
233   Возвращает TextureUV->GetPivot()
236 Возвращает GetDefault<UDMTextureUV>()->GetPivot()
```

<a id="sym-880327"></a>

## SDMTextureUVVisualizer::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 239 · function

```
bool SDMTextureUVVisualizer::SetPivot(const FVector2D & InPivot)
```

AST · строки 239–254

```
241 Если (UDMTextureUVDynamic* TextureUVDynamic = GetTextureUVDynamic())
243   Вызывает TextureUVDynamic->SetPivot(InPivot)
244   Возвращает true
247 Если (UDMTextureUV* TextureUV = GetTextureUV())
249   Вызывает TextureUV->SetPivot(InPivot)
250   Возвращает true
253 Возвращает false
```

<a id="sym-880328"></a>

## SDMTextureUVVisualizer::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 256 · function

```
void SDMTextureUVVisualizer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 256–283

```
258 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
260 Записывает в CurrentAbsoluteSize значение StagePreview->GetTickSpaceGeometry().GetAbsoluteSize()
261 Записывает в CurrentAbsoluteCenter значение StagePreview->GetTickSpaceGeometry().GetAbsolutePosition() + (CurrentAbsoluteSize * 0.5f)
263 Если (ScrubbingMode != EScrubbingMode::None)
265   Если (!FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton))
267     Вызывает SetScrubbingMode(EScrubbingMode::None, EHandleAxis::None)
269   Иначе
271     Вызывает UpdateScrub()
274 Иначе
276   Вызывает ScrubbingTransaction.Reset()
279 Если (bIsPopout)
281   Вызывает UpdatePopoutUVs()
```

<a id="sym-880329"></a>

## SDMTextureUVVisualizer::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 285 · function

```
FReply SDMTextureUVVisualizer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 285–309

```
287 Объявляет — const bool bIsLeftMouse = InMouseEvent.GetEffectingButton() != EKeys::RightMouseButton;
289 Если (!bIsLeftMouse)
291   Возвращает SCompoundWidget::OnMouseButtonDown(InGeometry, InMouseEvent)
295 Объявляет — const FVector2f MousePosition = FSlateApplication::Get().GetCursorPos();
296 Объявляет — const bool bResetToDefault = InMouseEvent.GetModifierKeys().IsControlDown();
298 Если (TryClickCenterHandle(MousePosition, bResetToDefault))
300   Возвращает FReply::Handled()
303 Если (bPivotEditMode && TryClickCircleHandle(MousePosition, bResetToDefault))
305   Возвращает FReply::Handled()
308 Возвращает FReply::Unhandled()
```

<a id="sym-880330"></a>

## SDMTextureUVVisualizer::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 311 · function

```
FCursorReply SDMTextureUVVisualizer::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent) const
```

AST · строки 311–360

```
313 Если (HandleAxis != EHandleAxis::None)
315   Возвращает FCursorReply::Cursor(EMouseCursor::Crosshairs)
318 Объявляет — const FVector2f MousePosition = FSlateApplication::Get().GetCursorPos();
321 Если (!StagePreview->GetTickSpaceGeometry().IsUnderLocation(MousePosition))
323   Возвращает SCompoundWidget::OnCursorQuery(InGeometry, InCursorEvent)
327 Объявляет — EHandleAxis Axis = GetCenterHandleAxis(MousePosition);
329 Выбор ветви — switch (Axis)
331   Ветка EHandleAxis::X
332     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
334   Ветка EHandleAxis::Y
335     Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
337   Ветка EHandleAxis::XY
338     Возвращает FCursorReply::Cursor(EMouseCursor::CardinalCross)
341 Если (bPivotEditMode)
344   Записывает в Axis значение GetCircleHandleAxis(MousePosition)
346   Выбор ветви — switch (Axis)
348     Ветка EHandleAxis::X
349       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
351     Ветка EHandleAxis::Y
352       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
354     Ветка EHandleAxis::XY
355       Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
359 Возвращает SCompoundWidget::OnCursorQuery(InGeometry, InCursorEvent)
```

<a id="sym-880331"></a>

## SDMTextureUVVisualizer::OnPaint

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 362 · function

```
int32 SDMTextureUVVisualizer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 362–546

```
365 Записывает в InLayerId значение SCompoundWidget::OnPaint(InArgs, InAllottedGeometry, InMyCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled)
367 Если (!GetTextureUVComponent())
369   Возвращает InLayerId
372 Операция — ++InLayerId
374 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
376 Объявляет — static const FSlateColorBrush WhiteBrush = FSlateColorBrush(FLinearColor(1.f, 1.f, 1.f, 1.f));
377 Объявляет — static const FLinearColor BorderColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
378 Объявляет — static const FLinearColor NormalColor = FLinearColor(1.f, 1.f, 1.f, 0.25f);
379 Объявляет — static const FLinearColor HighlightColor = FStyleColors::Primary.GetSpecifiedColor();
381 Объявляет — const float Rotation = GetRotation();
382 Объявляет — const float RotationRadians = FMath::DegreesToRadians(Rotation);
383 Объявляет — const FVector2f LocalCenterOffset = GetOffsetLocation(InAllottedGeometry.GetLocalSize());
384 Объявляет — const FVector2f LocalPivotOffset = GetPivotLocation(InAllottedGeometry.GetLocalSize());
386 Объявляет — auto DrawRotatedBox = [this, &OutDrawElements, &InLayerId, &InAllottedGeometry, &Rotation, &LocalCenterOffset, &LocalPivotOffset] (const FVector2f& InLocation, const FVector2f& InSize, const FLinearColor& InColor, float InRotationRadians) { const FVector2f& BaseLocation = bPivotEditMode ? LocalPivotOffset : LocalCenterOffset; const FVector2f Location = BaseLocation + InLocation - InSize * 0.5f; const FVector2f RotationOffset = BaseLocation - Location; FSlateDrawElement::MakeRotatedBox( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry( InSize, FSlateLayoutTransform(Location) ), &WhiteBrush, ESlateDrawEffect::NoPixelSnapping, InRotationRadians, RotationOffset, FSlateDrawElement::ERotationSpace::RelativeToElement, InColor ); return Location; };
412 Объявляет — auto DrawRotatedBorderBox = [&DrawRotatedBox](const FVector2f& InLocation, const FVector2f& InSize, const FLinearColor& InInnerColor, float InRotationRadians) { DrawRotatedBox(InLocation, InSize, BorderColor, InRotationRadians); return DrawRotatedBox(InLocation, InSize - FVector2f(TextureUVVisualizerBorder, TextureUVVisualizerBorder), InInnerColor, InRotationRadians); };
419 Вызывает DrawRotatedBorderBox( FVector2f::ZeroVector, FVector2f(TextureUVVisualizerLargeRadius, TextureUVVisualizerLargeRadius) * 2.f, NormalColor, bPivotEditMode ? 0 : RotationRadians )
426 Если (ScrubbingMode == EScrubbingMode::Offset || ScrubbingMode == EScrubbingMode::Pivot)
428   Если (HandleAxis != EHandleAxis::Y)
430     Вызывает DrawRotatedBox( FVector2f(TextureUVVisualizerLargeRadius - TextureUVVisualizerSmallRadius * 0.5f - 2.f, 0.f), FVector2f(TextureUVVisualizerSmallRadius, TextureUVVisualizerLargeRadius * 2.f - TextureUVVisualizerBorder * 0.5f), HighlightColor, bPivotEditMode ? 0 : RotationRadians )
437     Вызывает DrawRotatedBox( FVector2f(-TextureUVVisualizerLargeRadius + TextureUVVisualizerSmallRadius * 0.5f + 2.f, 0.f), FVector2f(TextureUVVisualizerSmallRadius, TextureUVVisualizerLargeRadius * 2.f - TextureUVVisualizerBorder * 0.5f), HighlightColor, bPivotEditMode ? 0 : RotationRadians )
445   Если (HandleAxis != EHandleAxis::X)
447     Вызывает DrawRotatedBox( FVector2f(0.f, TextureUVVisualizerLargeRadius - TextureUVVisualizerSmallRadius * 0.5f - 2.f), FVector2f(TextureUVVisualizerLargeRadius * 2.f - TextureUVVisualizerBorder * 0.5f, TextureUVVisualizerSmallRadius), HighlightColor, bPivotEditMode ? 0 : RotationRadians )
454     Вызывает DrawRotatedBox( FVector2f(0.f, -TextureUVVisualizerLargeRadius + TextureUVVisualizerSmallRadius * 0.5f + 2.f), FVector2f(TextureUVVisualizerLargeRadius * 2.f - TextureUVVisualizerBorder * 0.5f, TextureUVVisualizerSmallRadius), HighlightColor, bPivotEditMode ? 0 : RotationRadians )
463 Если (bPivotEditMode)
466   Объявляет — float RadiusAtAngle[16];
468   Цикл — for (int32 Direction = 0; Direction < 16; ++Direction)
470     Записывает в RadiusAtAngle[Direction] значение GetCircleHandleRadiusAtAngle(static_cast<float>(Direction) * 22.5f)
473   Вызывает DrawRotatedBorderBox( FVector2f(0.f, RadiusAtAngle[0]), FVector2f(TextureUVVisualizerLargeRadius, TextureUVVisualizerLargeRadius), (ScrubbingMode == EScrubbingMode::Tiling && HandleAxis == EHandleAxis::Y) ? HighlightColor : NormalColor, RotationRadians )
480   Вызывает DrawRotatedBorderBox( FVector2f(RadiusAtAngle[4], 0.f), FVector2f(TextureUVVisualizerLargeRadius, TextureUVVisualizerLargeRadius), (ScrubbingMode == EScrubbingMode::Tiling && HandleAxis == EHandleAxis::X) ? HighlightColor : NormalColor, RotationRadians )
487   Вызывает DrawRotatedBorderBox( FVector2f(0.f, -RadiusAtAngle[8]), FVector2f(TextureUVVisualizerLargeRadius, TextureUVVisualizerLargeRadius), (ScrubbingMode == EScrubbingMode::Tiling && HandleAxis == EHandleAxis::Y) ? HighlightColor : NormalColor, RotationRadians )
494   Вызывает DrawRotatedBorderBox( FVector2f(-RadiusAtAngle[12], 0.f), FVector2f(TextureUVVisualizerLargeRadius, TextureUVVisualizerLargeRadius), (ScrubbingMode == EScrubbingMode::Tiling && HandleAxis == EHandleAxis::X) ? HighlightColor : NormalColor, RotationRadians )
502   Объявляет — auto AngleRadiusToLocation = [&LocalPivotOffset, &Rotation, &RadiusAtAngle](int32 InAngleIndex) { const float Angle = FMath::DegreesToRadians(static_cast<float>(InAngleIndex) * 22.5f - Rotation); return LocalPivotOffset + (FVector2f(FMath::Sin(Angle), FMath::Cos(Angle)) * RadiusAtAngle[InAngleIndex]); };
508   Объявляет — auto DrawPartialCicle = [this, &OutDrawElements, &InLayerId, &InAllottedGeometry, &AngleRadiusToLocation](int32 InStartIndex) { const TArray<FVector2f> Points = { AngleRadiusToLocation(InStartIndex), AngleRadiusToLocation(InStartIndex + 1), AngleRadiusToLocation(InStartIndex + 2) }; FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::NoPixelSnapping, BorderColor, true, TextureUVVisualizerSmallRadius ); FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::NoPixelSnapping, ScrubbingMode == EScrubbingMode::Rotation ? HighlightColor : NormalColor, true, TextureUVVisualizerSmallRadius - 2.f ); };
539   Вызывает DrawPartialCicle(1)
540   Вызывает DrawPartialCicle(5)
541   Вызывает DrawPartialCicle(9)
542   Вызывает DrawPartialCicle(13)
545 Возвращает InLayerId
```

<a id="sym-880332"></a>

## SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 388 · function

```
SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0102(const FVector2f& InLocation, const FVector2f& InSize, const FLinearColor& InColor, float InRotationRadians)
```

Лямбда AST · строки 388–410

```
386 Захват лямбды — [this, &OutDrawElements, &InLayerId, &InAllottedGeometry, &Rotation, &LocalCenterOffset, &LocalPivotOffset]
389 Объявляет — const FVector2f& BaseLocation = bPivotEditMode ? LocalPivotOffset : LocalCenterOffset;
390 Объявляет — const FVector2f Location = BaseLocation + InLocation - InSize * 0.5f;
392 Объявляет — const FVector2f RotationOffset = BaseLocation - Location;
394 Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry( InSize, FSlateLayoutTransform(Location) ), &WhiteBrush, ESlateDrawEffect::NoPixelSnapping, InRotationRadians, RotationOffset, FSlateDrawElement::ERotationSpace::RelativeToElement, InColor )
409 Возвращает Location
```

<a id="sym-880333"></a>

## SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 413 · function

```
SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0202(const FVector2f& InLocation, const FVector2f& InSize, const FLinearColor& InInnerColor, float InRotationRadians)
```

Лямбда AST · строки 413–416

```
412 Захват лямбды — [&DrawRotatedBox]
414 Вызывает DrawRotatedBox(InLocation, InSize, BorderColor, InRotationRadians)
415 Возвращает DrawRotatedBox(InLocation, InSize - FVector2f(TextureUVVisualizerBorder, TextureUVVisualizerBorder), InInnerColor, InRotationRadians)
```

<a id="sym-880334"></a>

## SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 503 · function

```
SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0302(int32 InAngleIndex)
```

Лямбда AST · строки 503–506

```
502 Захват лямбды — [&LocalPivotOffset, &Rotation, &RadiusAtAngle]
504 Объявляет — const float Angle = FMath::DegreesToRadians(static_cast<float>(InAngleIndex) * 22.5f - Rotation);
505 Возвращает LocalPivotOffset + (FVector2f(FMath::Sin(Angle), FMath::Cos(Angle)) * RadiusAtAngle[InAngleIndex])
```

<a id="sym-880335"></a>

## SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 509 · function

```
SDMTextureUVVisualizer::OnPaint::__anonc6c51e6c0402(int32 InStartIndex)
```

Лямбда AST · строки 509–537

```
508 Захват лямбды — [this, &OutDrawElements, &InLayerId, &InAllottedGeometry, &AngleRadiusToLocation]
510 Объявляет — const TArray<FVector2f> Points = { AngleRadiusToLocation(InStartIndex), AngleRadiusToLocation(InStartIndex + 1), AngleRadiusToLocation(InStartIndex + 2) };
516 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::NoPixelSnapping, BorderColor, true, TextureUVVisualizerSmallRadius )
527 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InLayerId, InAllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::NoPixelSnapping, ScrubbingMode == EScrubbingMode::Rotation ? HighlightColor : NormalColor, true, TextureUVVisualizerSmallRadius - 2.f )
```

<a id="sym-880336"></a>

## SDMTextureUVVisualizer::HasValidGeometry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 548 · function

```
bool SDMTextureUVVisualizer::HasValidGeometry() const
```

AST · строки 548–553

```
551 Возвращает !FMath::IsNearlyZero(CurrentAbsoluteSize.X) && !FMath::IsNearlyZero(CurrentAbsoluteSize.Y) && !FMath::IsNearlyZero(CurrentAbsoluteCenter.X) && !FMath::IsNearlyZero(CurrentAbsoluteCenter.Y)
```

<a id="sym-880337"></a>

## SDMTextureUVVisualizer::GetCircleHandleBaseRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 555 · function

```
float SDMTextureUVVisualizer::GetCircleHandleBaseRadius() const
```

AST · строки 555–563

```
557 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
559 Объявляет — const FVector2f ImageSize = StagePreview->GetBrush().GetImageSize();
560 Объявляет — const float CircleHandleRadius = FMath::Min(ImageSize.X, ImageSize.Y) * TextureUVVisualizerCircleHandleBaseRadiusMultiplier;
562 Возвращает FMath::Clamp(CircleHandleRadius, 10, 50.f) * TextureUVVisualizerCircleHandleBaseRadiusClampedMultiplier
```

<a id="sym-880338"></a>

## SDMTextureUVVisualizer::ApplyTextureUVTransform

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 565 · function

```
FVector2f SDMTextureUVVisualizer::ApplyTextureUVTransform(const FVector2f & InUV) const
```

AST · строки 565–595

```
567 Объявляет — FVector2f Offset = static_cast<FVector2f>(GetOffset());
568 Обновляет Offset.Y операцией *= с -1.f
570 Объявляет — const float Rotation = GetRotation();
571 Объявляет — const FVector2f& Tiling = static_cast<FVector2f>(GetTiling());
572 Объявляет — const FVector2f& Pivot = static_cast<FVector2f>(GetPivot());
574 Объявляет — FVector2f TransformedUV = InUV;
575 Обновляет TransformedUV операцией -= с Pivot
577 Если (!FMath::IsNearlyZero(Rotation))
579   Записывает в TransformedUV значение TransformedUV.GetRotated(Rotation)
582 Обновляет TransformedUV операцией /= с Tiling
583 Обновляет TransformedUV операцией += с Pivot
585 Если (!FMath::IsNearlyZero(Rotation))
587   Обновляет TransformedUV операцией += с (Offset / Tiling).GetRotated(Rotation)
589 Иначе
591   Обновляет TransformedUV операцией += с Offset / Tiling
594 Возвращает TransformedUV
```

<a id="sym-880339"></a>

## SDMTextureUVVisualizer::GetOffsetLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 597 · function

```
FVector2f SDMTextureUVVisualizer::GetOffsetLocation(const FVector2f & InSize) const
```

AST · строки 597–607

```
599 Объявляет — static const FVector2f Center = {0.5f, 0.5f};
601 Если (bIsPopout)
603   Возвращает ToPopoutLocation(FVector2f::UnitVector, ApplyTextureUVTransform(Center)) * InSize
606 Возвращает ApplyTextureUVTransform(Center) * InSize
```

<a id="sym-880340"></a>

## SDMTextureUVVisualizer::GetPivotLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 609 · function

```
FVector2f SDMTextureUVVisualizer::GetPivotLocation(const FVector2f & InSize) const
```

AST · строки 609–617

```
611 Если (bIsPopout)
613   Возвращает ToPopoutLocation(FVector2f::UnitVector, static_cast<FVector2f>(GetPivot())) * InSize
616 Возвращает static_cast<FVector2f>(GetPivot()) * InSize
```

<a id="sym-880341"></a>

## SDMTextureUVVisualizer::GetAbsoluteOffsetLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 619 · function

```
FVector2f SDMTextureUVVisualizer::GetAbsoluteOffsetLocation() const
```

AST · строки 619–622

```
621 Возвращает CurrentAbsoluteCenter - (CurrentAbsoluteSize * 0.5f) + GetOffsetLocation(CurrentAbsoluteSize)
```

<a id="sym-880342"></a>

## SDMTextureUVVisualizer::GetAbsolutePivotLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 624 · function

```
FVector2f SDMTextureUVVisualizer::GetAbsolutePivotLocation() const
```

AST · строки 624–627

```
626 Возвращает CurrentAbsoluteCenter - (CurrentAbsoluteSize * 0.5f) + GetPivotLocation(CurrentAbsoluteSize)
```

<a id="sym-880343"></a>

## SDMTextureUVVisualizer::GetCircleHandleRadiusAtAngle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 629 · function

```
float SDMTextureUVVisualizer::GetCircleHandleRadiusAtAngle(float InAngle) const
```

AST · строки 629–655

```
631 Объявляет — const float BaseDistance = GetCircleHandleBaseRadius();
633 Если (!IsValid(GetTextureUVComponent()))
635   Возвращает BaseDistance
638 Объявляет — const FVector2D& Tiling = GetTiling();
640 Если (FMath::IsNearlyEqual(Tiling.X, Tiling.Y))
642   Возвращает BaseDistance / Tiling.X
645 Объявляет — const float RadianAngle = FMath::DegreesToRadians(InAngle);
647 Объявляет — const FVector2f TilingFloat = static_cast<FVector2f>(Tiling);
649 Объявляет — const FVector2f Offset = { FMath::Sin(RadianAngle) / TilingFloat.X, FMath::Cos(RadianAngle) / TilingFloat.Y };
654 Возвращает BaseDistance * Offset.Size()
```

<a id="sym-880344"></a>

## SDMTextureUVVisualizer::GetCenterHandleAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 657 · function

```
SDMTextureUVVisualizer::EHandleAxis SDMTextureUVVisualizer::GetCenterHandleAxis(const FVector2f & InAbsolutePosition) const
```

AST · строки 657–717

```
659 Если (!HasValidGeometry())
661   Возвращает EHandleAxis::None
664 Если (!IsValid(GetTextureUVComponent()))
666   Возвращает EHandleAxis::None
669 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
671 Объявляет — const FVector2f HandleLocation = bPivotEditMode ? GetAbsolutePivotLocation() : GetAbsoluteOffsetLocation();
672 Объявляет — FVector2f HandleOffset = InAbsolutePosition - HandleLocation;
674 Если (!bPivotEditMode)
676   Объявляет — const float Rotation = GetRotation();
678   Если (!FMath::IsNearlyZero(Rotation))
680     Записывает в HandleOffset значение HandleOffset.GetRotated(-Rotation)
684 Записывает в HandleOffset.X значение FMath::Abs(HandleOffset.X)
685 Записывает в HandleOffset.Y значение FMath::Abs(HandleOffset.Y)
687 Объявляет — const float UIScale = GetTickSpaceGeometry().Scale;
689 Если (UIScale > 0)
691   Обновляет HandleOffset операцией /= с UIScale
694 Объявляет — static constexpr float LargeMinusSmallRadius = TextureUVVisualizerLargeRadius - TextureUVVisualizerSmallRadius;
696 Если (HandleOffset.X <= LargeMinusSmallRadius && HandleOffset.Y <= LargeMinusSmallRadius)
698   Возвращает EHandleAxis::XY
701 Если (HandleOffset.X <= LargeMinusSmallRadius && HandleOffset.Y <= TextureUVVisualizerLargeRadius)
703   Возвращает EHandleAxis::Y
706 Если (HandleOffset.X <= TextureUVVisualizerLargeRadius && HandleOffset.Y <= LargeMinusSmallRadius)
708   Возвращает EHandleAxis::X
711 Если (HandleOffset.X <= TextureUVVisualizerLargeRadius && HandleOffset.Y <= TextureUVVisualizerLargeRadius)
713   Возвращает EHandleAxis::XY
716 Возвращает EHandleAxis::None
```

<a id="sym-880345"></a>

## SDMTextureUVVisualizer::GetCircleHandleAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 719 · function

```
SDMTextureUVVisualizer::EHandleAxis SDMTextureUVVisualizer::GetCircleHandleAxis(const FVector2f & InAbsolutePosition) const
```

AST · строки 719–807

```
721 Если (!IsValid(GetTextureUVComponent()))
723   Возвращает EHandleAxis::None
726 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
728 Объявляет — float UIScale = GetTickSpaceGeometry().Scale;
730 Если (FMath::IsNearlyZero(UIScale))
732   Записывает в UIScale значение 1.f
735 Объявляет — const FVector2f HandleOffset = (InAbsolutePosition - GetAbsolutePivotLocation()) / UIScale;
737 Объявляет — const float DistanceFromHandle = HandleOffset.Size();
738 Объявляет — const FVector2D& Tiling2D = GetTiling();
740 Объявляет — float Angle = 90.f - FMath::RadiansToDegrees(FMath::Atan2(HandleOffset.Y, HandleOffset.X)) + GetRotation();
741 Объявляет — float DistanceFromCircleHandle;
743 Если (FMath::IsNearlyEqual(Tiling2D.X, Tiling2D.Y))
745   Записывает в DistanceFromCircleHandle значение FMath::Abs(DistanceFromHandle - GetCircleHandleBaseRadius()) / UIScale
747 Иначе
749   Записывает в DistanceFromCircleHandle значение FMath::Abs(DistanceFromHandle - GetCircleHandleRadiusAtAngle(Angle)) / UIScale
752 Если (DistanceFromCircleHandle > TextureUVVisualizerCircleHandleRadius)
754   Возвращает EHandleAxis::None
757 Обновляет Angle операцией += с 22.5f
758 Записывает в Angle значение UE::Math::TRotator<float>::ClampAxis(Angle)
760 Объявляет — constexpr float AnglePerQuadrant = 360.f / 8.f;
761 Объявляет — constexpr float TopEnd = AnglePerQuadrant;
762 Объявляет — constexpr float TopRightEnd = TopEnd + AnglePerQuadrant;
763 Объявляет — constexpr float RightEnd = TopRightEnd + AnglePerQuadrant;
764 Объявляет — constexpr float BottomRightEnd = RightEnd + AnglePerQuadrant;
765 Объявляет — constexpr float BottomEnd = BottomRightEnd + AnglePerQuadrant;
766 Объявляет — constexpr float BottomLeftEnd = BottomEnd + AnglePerQuadrant;
767 Объявляет — constexpr float LeftEnd = BottomLeftEnd + AnglePerQuadrant;
768 Объявляет — constexpr float TopLeftEnd = LeftEnd + AnglePerQuadrant;
770 Если (Angle < TopEnd)
772   Возвращает EHandleAxis::Y
775 Если (Angle < TopRightEnd)
777   Возвращает EHandleAxis::XY
780 Если (Angle < RightEnd)
782   Возвращает EHandleAxis::X
785 Если (Angle < BottomRightEnd)
787   Возвращает EHandleAxis::XY
790 Если (Angle < BottomEnd)
792   Возвращает EHandleAxis::Y
795 Если (Angle < BottomLeftEnd)
797   Возвращает EHandleAxis::XY
800 Если (Angle < LeftEnd)
802   Возвращает EHandleAxis::X
806 Возвращает EHandleAxis::XY
```

<a id="sym-880346"></a>

## SDMTextureUVVisualizer::TryClickCenterHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 809 · function

```
bool SDMTextureUVVisualizer::TryClickCenterHandle(const FVector2f & InMousePosition,bool bInResetToDefault)
```

AST · строки 809–900

```
811 Если (!IsValid(GetTextureUVComponent()))
813   Возвращает false
817 Объявляет — EHandleAxis Axis = GetCenterHandleAxis(InMousePosition);
819 Если (Axis == EHandleAxis::None)
821   Если (!bInResetToDefault)
823     Возвращает false
826   Если (!bPivotEditMode)
828     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetOffset", "Reset Offset to Default."));
829     Вызывает SetOffset(FVector2D::ZeroVector)
831   Иначе
833     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetPivot", "Reset Pivot to Default."));
834     Вызывает SetPivot(FVector2D::ZeroVector)
837   Возвращает true
841 Если (!bPivotEditMode)
843   Если (!bInResetToDefault)
845     Вызывает SetScrubbingMode(EScrubbingMode::Offset, Axis)
847   Иначе
849     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetOffset", "Reset Offset to Default."));
850     Вызывает ModifyTextureUVComponent()
851     Объявляет — FVector2D NewOffset = GetOffset();
853     Если (Axis == EHandleAxis::X)
855       Записывает в NewOffset.X значение 0
857     Иначе
857       Если (Axis == EHandleAxis::Y)
859         Записывает в NewOffset.Y значение 0
861       Иначе
863         Записывает в NewOffset значение FVector2D::ZeroVector
866     Вызывает SetOffset(NewOffset)
870 Иначе
872   Если (!bInResetToDefault)
874     Вызывает SetScrubbingMode(EScrubbingMode::Pivot, Axis)
876   Иначе
878     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetPivot", "Reset Pivot to Default."));
879     Вызывает ModifyTextureUVComponent()
880     Объявляет — FVector2D NewPivot = GetOffset();
882     Если (Axis == EHandleAxis::X)
884       Записывает в NewPivot.X значение 0.5
886     Иначе
886       Если (Axis == EHandleAxis::Y)
888         Записывает в NewPivot.Y значение 0.5
890       Иначе
892         Записывает в NewPivot значение FVector2D(0.5, 0.5)
895     Вызывает SetPivot(NewPivot)
899 Возвращает true
```

<a id="sym-880347"></a>

## SDMTextureUVVisualizer::TryClickCircleHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 902 · function

```
bool SDMTextureUVVisualizer::TryClickCircleHandle(const FVector2f & InMousePosition,bool bInResetToDefault)
```

AST · строки 902–992

```
904 Если (!IsValid(GetTextureUVComponent()))
906   Возвращает false
909 Объявляет — const float Rotation = GetRotation();
910 Объявляет — const FVector2f AbsolutePivotLocation = GetAbsolutePivotLocation();
913 Объявляет — const bool bRegularInvertTiling = Rotation <= 90.f || Rotation > 270.f;
916 Объявляет — EHandleAxis Axis = GetCircleHandleAxis(InMousePosition);
918 Выбор ветви — switch (Axis)
920   Ветка default
921     Если (!bInResetToDefault)
923       Возвращает false
927     Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRotationAndTiling", "Reset Rotation and Tiling to Default."));
928     Вызывает ModifyTextureUVComponent()
929     Вызывает SetRotation(0)
930     Вызывает SetTiling(FVector2D::UnitVector)
933     Возвращает true
936   Ветка EHandleAxis::XY
938     Если (!bInResetToDefault)
940       Вызывает SetScrubbingMode(EScrubbingMode::Rotation, Axis)
942     Иначе
944       Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetRotation", "Reset Rotation to Default."));
945       Вызывает ModifyTextureUVComponent()
946       Вызывает SetRotation(0.f)
949     Выходит из ближайшего цикла или switch — break;
952   Ветка EHandleAxis::X
954     Если (!bInResetToDefault)
956       Вызывает SetScrubbingMode(EScrubbingMode::Tiling, Axis)
957       Записывает в bInvertTiling значение (InMousePosition.X <= AbsolutePivotLocation.X) == bRegularInvertTiling
959     Иначе
961       Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetTilingeX", "Reset Tiling X to Default."));
962       Вызывает ModifyTextureUVComponent()
963       Объявляет — FVector2D NewTiling = GetTiling();
964       Записывает в NewTiling.X значение 1.0
965       Вызывает SetTiling(NewTiling)
968     Выходит из ближайшего цикла или switch — break;
971   Ветка EHandleAxis::Y
973     Если (!bInResetToDefault)
975       Вызывает SetScrubbingMode(EScrubbingMode::Tiling, Axis)
976       Записывает в bInvertTiling значение (InMousePosition.Y <= AbsolutePivotLocation.Y) == bRegularInvertTiling
978     Иначе
980       Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetTilingY", "Reset Tiling Y to Default."));
981       Вызывает ModifyTextureUVComponent()
982       Объявляет — FVector2D NewTiling = GetTiling();
983       Записывает в NewTiling.Y значение 1.0
984       Вызывает SetTiling(NewTiling)
987     Выходит из ближайшего цикла или switch — break;
991 Возвращает true
```

<a id="sym-880348"></a>

## SDMTextureUVVisualizer::UpdatePopoutUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 994 · function

```
void SDMTextureUVVisualizer::UpdatePopoutUVs()
```

AST · строки 994–1015

```
996 Объявляет — FBox2d UVRegion = FBox2d(FVector2D(-1, -1), FVector2D(2, 2));
998 Если (!FMath::IsNearlyZero(CurrentAbsoluteSize.X) && !FMath::IsNearlyZero(CurrentAbsoluteSize.Y))
1000   Если (CurrentAbsoluteSize.Y <= CurrentAbsoluteSize.X)
1002     Объявляет — const float Multiplier = CurrentAbsoluteSize.X / CurrentAbsoluteSize.Y;
1003     Записывает в UVRegion.Min.X значение 0.5f - (Multiplier * 1.5f)
1004     Записывает в UVRegion.Max.X значение 0.5f + (Multiplier * 1.5f)
1006   Иначе
1008     Объявляет — const float Multiplier = CurrentAbsoluteSize.Y / CurrentAbsoluteSize.X;
1009     Записывает в UVRegion.Min.Y значение 0.5f - (Multiplier * 1.5f)
1010     Записывает в UVRegion.Max.Y значение 0.5f + (Multiplier * 1.5f)
1014 Вызывает StagePreview->GetBrush().SetUVRegion(UVRegion)
```

<a id="sym-880349"></a>

## SDMTextureUVVisualizer::SetScrubbingMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1017 · function

```
void SDMTextureUVVisualizer::SetScrubbingMode(EScrubbingMode InMode,EHandleAxis InAxis)
```

AST · строки 1017–1081

```
1019 Объявляет — UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent();
1021 Если (InMode != EScrubbingMode::None && (InAxis == EHandleAxis::None || !IsValid(TextureUVComponent) || !HasValidGeometry()))
1023   Записывает в InMode значение EScrubbingMode::None
1026 Записывает в ScrubbingMode значение InMode
1027 Записывает в HandleAxis значение ScrubbingMode != EScrubbingMode::None ? InAxis : EHandleAxis::None
1029 Если (InMode == EScrubbingMode::None)
1031   Вызывает ScrubbingTransaction.Reset()
1032   Завершает вызов без значения
1035 Записывает в ScrubbingStartAbsoluteCenter значение CurrentAbsoluteCenter
1036 Записывает в ScrubbingStartAbsoluteMouse значение FSlateApplication::Get().GetCursorPos()
1037 Объявляет — FProperty* TextureProperty = nullptr;
1039 Выбор ветви — switch (ScrubbingMode)
1041   Ветка EScrubbingMode::Offset
1042     Записывает в ValueStart значение GetOffset()
1043     Записывает в TextureProperty значение UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Offset)
1044     Вызывает UE_LOGF(LogDynamicMaterialEditor, Verbose, "Started Offset mode")
1045     Выходит из ближайшего цикла или switch — break;
1047   Ветка EScrubbingMode::Rotation
1049     Записывает в ValueStart.X значение GetRotation()
1052     Объявляет — const FVector2f MouseOffset = ScrubbingStartAbsoluteMouse - GetAbsolutePivotLocation();
1053     Записывает в ValueStart.Y значение FMath::RadiansToDegrees(FMath::Atan2(MouseOffset.Y, MouseOffset.X))
1055     Записывает в TextureProperty значение UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Rotation)
1057     Вызывает UE_LOGF(LogDynamicMaterialEditor, Verbose, "Started Rotation mode")
1058     Выходит из ближайшего цикла или switch — break;
1061   Ветка EScrubbingMode::Tiling
1062     Записывает в ValueStart значение GetTiling()
1063     Записывает в TextureProperty значение UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Tiling)
1064     Вызывает UE_LOGF(LogDynamicMaterialEditor, Verbose, "Started Tiling mode")
1065     Выходит из ближайшего цикла или switch — break;
1067   Ветка EScrubbingMode::Pivot
1068     Записывает в ValueStart значение GetPivot()
1069     Записывает в TextureProperty значение UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Pivot)
1070     Вызывает UE_LOGF(LogDynamicMaterialEditor, Verbose, "Started Pivot mode")
1071     Выходит из ближайшего цикла или switch — break;
1073   Ветка default
1074     Завершает вызов без значения
1077 Записывает в ScrubbingTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("VisualizerUVScrubbingTransaction", "UV Visualizer Scrub"))
1078 Вызывает ModifyTextureUVComponent()
1080 Вызывает TextureUVComponent->PreEditChange(TextureProperty)
```

<a id="sym-880350"></a>

## SDMTextureUVVisualizer::ToPopoutLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1083 · function

```
FVector2f SDMTextureUVVisualizer::ToPopoutLocation(const FVector2f & InSize,FVector2f && InLocation) const
```

AST · строки 1083–1100

```
1085 Объявляет — const FBox2d BrushUV = StagePreview->GetBrush().GetUVRegion();
1087 Записывает в InLocation.X значение FMath::GetMappedRangeValueUnclamped<float, float>( FVector2f(BrushUV.Min.X, BrushUV.Max.X), {0, 1}, InLocation.X / InSize.X ) * InSize.X
1093 Записывает в InLocation.Y значение FMath::GetMappedRangeValueUnclamped<float, float>( FVector2f(BrushUV.Min.Y, BrushUV.Max.Y), {0, 1}, InLocation.Y / InSize.Y ) * InSize.Y
1099 Возвращает InLocation
```

<a id="sym-880351"></a>

## SDMTextureUVVisualizer::FromPopoutLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1102 · function

```
FVector2f SDMTextureUVVisualizer::FromPopoutLocation(const FVector2f & InSize,FVector2f && InLocation) const
```

AST · строки 1102–1119

```
1104 Объявляет — const FBox2d BrushUV = StagePreview->GetBrush().GetUVRegion();
1106 Записывает в InLocation.X значение FMath::GetMappedRangeValueUnclamped<float, float>( {0, 1}, FVector2f(BrushUV.Min.X, BrushUV.Max.X), InLocation.X / InSize.X ) * InSize.X
1112 Записывает в InLocation.Y значение FMath::GetMappedRangeValueUnclamped<float, float>( {0, 1}, FVector2f(BrushUV.Min.Y, BrushUV.Max.Y), InLocation.Y / InSize.Y ) * InSize.Y
1118 Возвращает InLocation
```

<a id="sym-880352"></a>

## SDMTextureUVVisualizer::ModifyTextureUVComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1121 · function

```
void SDMTextureUVVisualizer::ModifyTextureUVComponent()
```

AST · строки 1121–1127

```
1123 Если (UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent())
1125   Вызывает TextureUVComponent->Modify()
```

<a id="sym-880353"></a>

## SDMTextureUVVisualizer::UpdateScrub

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1129 · function

```
void SDMTextureUVVisualizer::UpdateScrub()
```

AST · строки 1129–1157

```
1131 Выбор ветви — switch (ScrubbingMode)
1133   Ветка EScrubbingMode::Offset
1134     Вызывает UpdateScrub_Offset()
1135     Выходит из ближайшего цикла или switch — break;
1137   Ветка EScrubbingMode::Rotation
1138     Вызывает UpdateScrub_Rotation()
1139     Выходит из ближайшего цикла или switch — break;
1141   Ветка EScrubbingMode::Tiling
1142     Вызывает UpdateScrub_Tiling()
1143     Выходит из ближайшего цикла или switch — break;
1145   Ветка EScrubbingMode::Pivot
1146     Вызывает UpdateScrub_Pivot()
1147     Выходит из ближайшего цикла или switch — break;
1149   Ветка default
1150     Завершает вызов без значения
1153 Если (GEditor)
1155   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-880354"></a>

## SDMTextureUVVisualizer::UpdateScrub_Offset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1159 · function

```
void SDMTextureUVVisualizer::UpdateScrub_Offset()
```

AST · строки 1159–1207

```
1161 Объявляет — UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent();
1163 Если (!IsValid(TextureUVComponent))
1165   Завершает вызов без значения
1168 Объявляет — const FVector2f MouseOffset = FSlateApplication::Get().GetCursorPos() - ScrubbingStartAbsoluteMouse;
1169 Объявляет — const FBox2d BrushUV = StagePreview->GetBrush().GetUVRegion();
1171 Объявляет — FVector2D OffsetChange = static_cast<FVector2D>(MouseOffset / CurrentAbsoluteSize);
1172 Обновляет OffsetChange.X операцией *= с (BrushUV.Max.X - BrushUV.Min.X)
1173 Обновляет OffsetChange.Y операцией *= с (BrushUV.Max.Y - BrushUV.Min.Y)
1175 Объявляет — const float Rotation = GetRotation();
1177 Если (!FMath::IsNearlyZero(Rotation))
1179   Записывает в OffsetChange значение OffsetChange.GetRotated(-Rotation)
1182 Обновляет OffsetChange операцией *= с GetTiling()
1184 Если (HandleAxis == EHandleAxis::X)
1186   Записывает в OffsetChange.Y значение 0
1188 Иначе
1190   Обновляет OffsetChange.Y операцией *= с -1.0
1193 Если (HandleAxis == EHandleAxis::Y)
1195   Записывает в OffsetChange.X значение 0
1198 Вызывает SetOffset(ValueStart + OffsetChange)
1200 Объявляет — FPropertyChangedEvent ChangedEvent( UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Offset), EPropertyChangeType::Interactive, {TextureUVComponent} );
1206 Вызывает TextureUVComponent->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-880355"></a>

## SDMTextureUVVisualizer::UpdateScrub_Rotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1209 · function

```
void SDMTextureUVVisualizer::UpdateScrub_Rotation()
```

AST · строки 1209–1232

```
1211 Объявляет — UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent();
1213 Если (!IsValid(TextureUVComponent))
1215   Завершает вызов без значения
1218 Объявляет — const FVector2f AbsoluteMousePosition = FSlateApplication::Get().GetCursorPos();
1219 Объявляет — const FVector2f CurrentMouseOffset = AbsoluteMousePosition - GetAbsolutePivotLocation();
1220 Объявляет — const float Angle = FMath::RadiansToDegrees(FMath::Atan2(CurrentMouseOffset.Y, CurrentMouseOffset.X));
1221 Объявляет — const float NewValue = UE::Math::TRotator<float>::ClampAxis(ValueStart.X + Angle - ValueStart.Y);
1223 Вызывает SetRotation(NewValue)
1225 Объявляет — FPropertyChangedEvent ChangedEvent( UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Rotation), EPropertyChangeType::Interactive, {TextureUVComponent} );
1231 Вызывает TextureUVComponent->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-880356"></a>

## SDMTextureUVVisualizer::UpdateScrub_Tiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1234 · function

```
void SDMTextureUVVisualizer::UpdateScrub_Tiling()
```

AST · строки 1234–1311

```
1236 Объявляет — UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent();
1238 Если (!IsValid(TextureUVComponent))
1240   Завершает вызов без значения
1243 Объявляет — const FVector2f MouseOffset = FSlateApplication::Get().GetCursorPos() - ScrubbingStartAbsoluteMouse;
1244 Объявляет — const FBox2d BrushUV = StagePreview->GetBrush().GetUVRegion();
1246 Объявляет — FVector2D TilingChange = static_cast<FVector2D>(MouseOffset / CurrentAbsoluteSize);
1247 Обновляет TilingChange.X операцией *= с (BrushUV.Max.X - BrushUV.Min.X)
1248 Обновляет TilingChange.Y операцией *= с (BrushUV.Max.Y - BrushUV.Min.Y)
1249 Обновляет TilingChange операцией /= с GetTiling()
1251 Если (!bInvertTiling)
1253   Обновляет TilingChange операцией *= с -1.f
1256 Объявляет — const float Rotation = GetRotation();
1258 Если (!FMath::IsNearlyZero(Rotation))
1260   Записывает в TilingChange значение TilingChange.GetRotated(-Rotation)
1263 Если (HandleAxis == EHandleAxis::X)
1265   Записывает в TilingChange.Y значение 0
1267 Иначе
1269   Обновляет TilingChange.Y операцией *= с -1.0
1272 Если (HandleAxis == EHandleAxis::Y)
1274   Записывает в TilingChange.X значение 0
1277 Объявляет — FVector2D NewTiling = ValueStart;
1279 Если (HandleAxis == EHandleAxis::X)
1281   Если (TilingChange.X > 0)
1283     Записывает в NewTiling.X значение FMath::Max(0.001, NewTiling.X * (1.f + TilingChange.X))
1285   Иначе
1287     Записывает в NewTiling.X значение FMath::Max(0.001, NewTiling.X / (1.f - TilingChange.X))
1290 Иначе
1292   Если (TilingChange.Y > 0)
1294     Записывает в NewTiling.Y значение FMath::Max(0.001, NewTiling.Y / (1.f + TilingChange.Y))
1296   Иначе
1298     Записывает в NewTiling.Y значение FMath::Max(0.001, NewTiling.Y * (1.f - TilingChange.Y))
1302 Вызывает SetTiling(NewTiling)
1304 Объявляет — FPropertyChangedEvent ChangedEvent( UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Tiling), EPropertyChangeType::Interactive, {TextureUVComponent} );
1310 Вызывает TextureUVComponent->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-880357"></a>

## SDMTextureUVVisualizer::UpdateScrub_Pivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.cpp, строка 1313 · function

```
void SDMTextureUVVisualizer::UpdateScrub_Pivot()
```

AST · строки 1313–1347

```
1315 Объявляет — UDMMaterialComponent* TextureUVComponent = GetTextureUVComponent();
1317 Если (!IsValid(TextureUVComponent))
1319   Завершает вызов без значения
1322 Объявляет — const FVector2f MouseOffset = FSlateApplication::Get().GetCursorPos() - ScrubbingStartAbsoluteMouse;
1323 Объявляет — const FBox2d BrushUV = StagePreview->GetBrush().GetUVRegion();
1325 Объявляет — FVector2D PivotChange = static_cast<FVector2D>(MouseOffset / CurrentAbsoluteSize);
1326 Обновляет PivotChange.X операцией *= с (BrushUV.Max.X - BrushUV.Min.X)
1327 Обновляет PivotChange.Y операцией *= с (BrushUV.Max.Y - BrushUV.Min.Y)
1329 Если (HandleAxis == EHandleAxis::X)
1331   Записывает в PivotChange.Y значение 0
1333 Иначе
1333   Если (HandleAxis == EHandleAxis::Y)
1335     Записывает в PivotChange.X значение 0
1338 Вызывает SetPivot(ValueStart + PivotChange)
1340 Объявляет — FPropertyChangedEvent ChangedEvent( UDMTextureUV::StaticClass()->FindPropertyByName(UDMTextureUV::NAME_Pivot), EPropertyChangeType::Interactive, {TextureUVComponent} );
1346 Вызывает TextureUVComponent->PostEditChangeProperty(ChangedEvent)
```

<a id="sym-880358"></a>

## SDMTextureUVVisualizer::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 46 · function

```
SDMTextureUVVisualizer::SLATE_BEGIN_ARGS(SDMTextureUVVisualizer)
```

AST · строки 46–50

```
47 Инициализирует — : _TextureUV(nullptr) , _TextureUVDynamic(nullptr) , _IsPopout(false)
50 Пустое тело функции.
```

<a id="sym-880359"></a>

## SDMTextureUVVisualizer::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 51 · prototype

```
SDMTextureUVVisualizer::SLATE_ARGUMENT(UDMTextureUV *,TextureUV)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-880360"></a>

## SDMTextureUVVisualizer::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 59 · prototype

```
void SDMTextureUVVisualizer::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage)
```

[Разбор связанной реализации](symbols-0881.md#sym-880311)

Комментарий исходника

```
The TextureUV should be a sub-property of the stage
```

<a id="sym-880361"></a>

## SDMTextureUVVisualizer::GetEditorWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 61 · function

```
TSharedPtr<SDMMaterialEditor> SDMTextureUVVisualizer::GetEditorWidget() const
```

Возвращает результат EditorWidgetWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает EditorWidgetWeak.Pin()
```

<a id="sym-880362"></a>

## SDMTextureUVVisualizer::GetScrubbingMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 63 · prototype

```
EScrubbingMode SDMTextureUVVisualizer::GetScrubbingMode() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880312)

<a id="sym-880363"></a>

## SDMTextureUVVisualizer::IsInPivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 65 · prototype

```
bool SDMTextureUVVisualizer::IsInPivotEditMode() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880313)

<a id="sym-880364"></a>

## SDMTextureUVVisualizer::SetInPivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 67 · prototype

```
void SDMTextureUVVisualizer::SetInPivotEditMode(bool bInEditingPivot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880314)

<a id="sym-880365"></a>

## SDMTextureUVVisualizer::TogglePivotEditMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 69 · prototype

```
void SDMTextureUVVisualizer::TogglePivotEditMode()
```

[Разбор связанной реализации](symbols-0881.md#sym-880315)

<a id="sym-880366"></a>

## SDMTextureUVVisualizer::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 71 · prototype

```
UDMMaterialStage * SDMTextureUVVisualizer::GetStage() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880316)

<a id="sym-880367"></a>

## SDMTextureUVVisualizer::GetTextureUVComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 73 · prototype

```
UDMMaterialComponent * SDMTextureUVVisualizer::GetTextureUVComponent() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880317)

<a id="sym-880368"></a>

## SDMTextureUVVisualizer::GetTextureUV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 75 · prototype

```
UDMTextureUV * SDMTextureUVVisualizer::GetTextureUV() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880318)

<a id="sym-880369"></a>

## SDMTextureUVVisualizer::GetTextureUVDynamic

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 77 · prototype

```
UDMTextureUVDynamic * SDMTextureUVVisualizer::GetTextureUVDynamic() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880319)

<a id="sym-880370"></a>

## SDMTextureUVVisualizer::GetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 79 · prototype

```
const FVector2D & SDMTextureUVVisualizer::GetOffset() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880320)

<a id="sym-880371"></a>

## SDMTextureUVVisualizer::SetOffset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 80 · prototype

```
bool SDMTextureUVVisualizer::SetOffset(const FVector2D & InOffset)
```

[Разбор связанной реализации](symbols-0881.md#sym-880321)

<a id="sym-880372"></a>

## SDMTextureUVVisualizer::GetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 82 · prototype

```
float SDMTextureUVVisualizer::GetRotation() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880322)

<a id="sym-880373"></a>

## SDMTextureUVVisualizer::SetRotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 83 · prototype

```
bool SDMTextureUVVisualizer::SetRotation(float InRotation)
```

[Разбор связанной реализации](symbols-0881.md#sym-880323)

<a id="sym-880374"></a>

## SDMTextureUVVisualizer::GetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 85 · prototype

```
const FVector2D & SDMTextureUVVisualizer::GetTiling() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880324)

<a id="sym-880375"></a>

## SDMTextureUVVisualizer::SetTiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 86 · prototype

```
bool SDMTextureUVVisualizer::SetTiling(const FVector2D & InTiling)
```

[Разбор связанной реализации](symbols-0881.md#sym-880325)

<a id="sym-880376"></a>

## SDMTextureUVVisualizer::GetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 88 · prototype

```
const FVector2D & SDMTextureUVVisualizer::GetPivot() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880326)

<a id="sym-880377"></a>

## SDMTextureUVVisualizer::SetPivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 89 · prototype

```
bool SDMTextureUVVisualizer::SetPivot(const FVector2D & InPivot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880327)

<a id="sym-880378"></a>

## SDMTextureUVVisualizer::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 92 · prototype

```
void SDMTextureUVVisualizer::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0881.md#sym-880328)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-880379"></a>

## SDMTextureUVVisualizer::OnMouseButtonDown

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 93 · prototype

```
FReply SDMTextureUVVisualizer::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880329)

<a id="sym-880380"></a>

## SDMTextureUVVisualizer::OnCursorQuery

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 94 · prototype

```
FCursorReply SDMTextureUVVisualizer::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880330)

<a id="sym-880381"></a>

## SDMTextureUVVisualizer::OnPaint

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 95 · prototype

```
int32 SDMTextureUVVisualizer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InMyCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880331)

<a id="sym-880382"></a>

## SDMTextureUVVisualizer::HasValidGeometry

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 116 · prototype

```
bool SDMTextureUVVisualizer::HasValidGeometry() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880336)

<a id="sym-880383"></a>

## SDMTextureUVVisualizer::GetCircleHandleBaseRadius

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 118 · prototype

```
float SDMTextureUVVisualizer::GetCircleHandleBaseRadius() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880337)

<a id="sym-880384"></a>

## SDMTextureUVVisualizer::ApplyTextureUVTransform

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 120 · prototype

```
FVector2f SDMTextureUVVisualizer::ApplyTextureUVTransform(const FVector2f & InUV) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880338)

<a id="sym-880385"></a>

## SDMTextureUVVisualizer::GetOffsetLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 122 · prototype

```
FVector2f SDMTextureUVVisualizer::GetOffsetLocation(const FVector2f & InSize) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880339)

<a id="sym-880386"></a>

## SDMTextureUVVisualizer::GetPivotLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 124 · prototype

```
FVector2f SDMTextureUVVisualizer::GetPivotLocation(const FVector2f & InSize) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880340)

<a id="sym-880387"></a>

## SDMTextureUVVisualizer::GetAbsoluteOffsetLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 126 · prototype

```
FVector2f SDMTextureUVVisualizer::GetAbsoluteOffsetLocation() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880341)

<a id="sym-880388"></a>

## SDMTextureUVVisualizer::GetAbsolutePivotLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 128 · prototype

```
FVector2f SDMTextureUVVisualizer::GetAbsolutePivotLocation() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880342)

<a id="sym-880389"></a>

## SDMTextureUVVisualizer::GetCircleHandleRadiusAtAngle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 131 · prototype

```
float SDMTextureUVVisualizer::GetCircleHandleRadiusAtAngle(float InAngle) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880343)

Комментарий исходника

```
Degrees clockwise from +Y axis
```

<a id="sym-880390"></a>

## SDMTextureUVVisualizer::GetCenterHandleAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 133 · prototype

```
EHandleAxis SDMTextureUVVisualizer::GetCenterHandleAxis(const FVector2f & InAbsolutePosition) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880344)

<a id="sym-880391"></a>

## SDMTextureUVVisualizer::GetCircleHandleAxis

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 135 · prototype

```
EHandleAxis SDMTextureUVVisualizer::GetCircleHandleAxis(const FVector2f & InAbsolutePosition) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880345)

<a id="sym-880392"></a>

## SDMTextureUVVisualizer::TryClickCenterHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 137 · prototype

```
bool SDMTextureUVVisualizer::TryClickCenterHandle(const FVector2f & InMousePosition,bool bInResetToDefault)
```

[Разбор связанной реализации](symbols-0881.md#sym-880346)

<a id="sym-880393"></a>

## SDMTextureUVVisualizer::TryClickCircleHandle

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 139 · prototype

```
bool SDMTextureUVVisualizer::TryClickCircleHandle(const FVector2f & InMousePosition,bool bInResetToDefault)
```

[Разбор связанной реализации](symbols-0881.md#sym-880347)

<a id="sym-880394"></a>

## SDMTextureUVVisualizer::UpdatePopoutUVs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 141 · prototype

```
void SDMTextureUVVisualizer::UpdatePopoutUVs()
```

[Разбор связанной реализации](symbols-0881.md#sym-880348)

<a id="sym-880395"></a>

## SDMTextureUVVisualizer::SetScrubbingMode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 143 · prototype

```
void SDMTextureUVVisualizer::SetScrubbingMode(EScrubbingMode InMode,EHandleAxis InAxis)
```

[Разбор связанной реализации](symbols-0881.md#sym-880349)

<a id="sym-880396"></a>

## SDMTextureUVVisualizer::ToPopoutLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 145 · prototype

```
FVector2f SDMTextureUVVisualizer::ToPopoutLocation(const FVector2f & InSize,FVector2f && InLocation) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880350)

<a id="sym-880397"></a>

## SDMTextureUVVisualizer::FromPopoutLocation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 147 · prototype

```
FVector2f SDMTextureUVVisualizer::FromPopoutLocation(const FVector2f & InSize,FVector2f && InLocation) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880351)

<a id="sym-880398"></a>

## SDMTextureUVVisualizer::ModifyTextureUVComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 149 · prototype

```
void SDMTextureUVVisualizer::ModifyTextureUVComponent()
```

[Разбор связанной реализации](symbols-0881.md#sym-880352)

<a id="sym-880399"></a>

## SDMTextureUVVisualizer::UpdateScrub

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 151 · prototype

```
void SDMTextureUVVisualizer::UpdateScrub()
```

[Разбор связанной реализации](symbols-0881.md#sym-880353)

<a id="sym-880400"></a>

## SDMTextureUVVisualizer::UpdateScrub_Offset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 152 · prototype

```
void SDMTextureUVVisualizer::UpdateScrub_Offset()
```

[Разбор связанной реализации](symbols-0881.md#sym-880354)

<a id="sym-880401"></a>

## SDMTextureUVVisualizer::UpdateScrub_Rotation

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 153 · prototype

```
void SDMTextureUVVisualizer::UpdateScrub_Rotation()
```

[Разбор связанной реализации](symbols-0881.md#sym-880355)

<a id="sym-880402"></a>

## SDMTextureUVVisualizer::UpdateScrub_Tiling

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 154 · prototype

```
void SDMTextureUVVisualizer::UpdateScrub_Tiling()
```

[Разбор связанной реализации](symbols-0881.md#sym-880356)

<a id="sym-880403"></a>

## SDMTextureUVVisualizer::UpdateScrub_Pivot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizer.h, строка 155 · prototype

```
void SDMTextureUVVisualizer::UpdateScrub_Pivot()
```

[Разбор связанной реализации](symbols-0881.md#sym-880357)

<a id="sym-880404"></a>

## UE::DynamicMaterialEditor::Private::GetVisualizerTab

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 38 · function

```
TSharedPtr<SDockTab> UE::DynamicMaterialEditor::Private::GetVisualizerTab(FName InTabId)
```

AST · строки 38–60

```
40 Если (!FGlobalTabmanager::Get()->HasTabSpawner(InTabId))
42   Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( InTabId, FOnSpawnTab::CreateLambda( [InTabId](const FSpawnTabArgs& InArgs) { TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(FText::FromName(InTabId)) .LabelSuffix(LOCTEXT("TabSuffix", "[UV Vis]")); DockTab->SetTabIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()).GetIcon()); return DockTab; } ) )
59 Возвращает FGlobalTabmanager::Get()->TryInvokeTab(InTabId)
```

<a id="sym-880405"></a>

## UE::DynamicMaterialEditor::Private::GetVisualizerTab::__anon9eb12e930102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 46 · function

```
UE::DynamicMaterialEditor::Private::GetVisualizerTab::__anon9eb12e930102(const FSpawnTabArgs& InArgs)
```

Лямбда AST · строки 46–54

```
45 Захват лямбды — [InTabId]
47 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(FText::FromName(InTabId)) .LabelSuffix(LOCTEXT("TabSuffix", "[UV Vis]"));
51 Вызывает DockTab->SetTabIcon(FSlateIconFinder::FindIconForClass(UMaterial::StaticClass()).GetIcon())
53 Возвращает DockTab
```

<a id="sym-880406"></a>

## SDMTextureUVVisualizerPopout::CreatePopout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 63 · function

```
void SDMTextureUVVisualizerPopout::CreatePopout(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage,UDMTextureUV * InTextureUV)
```

AST · строки 63–80

```
65 Если (!IsValid(InMaterialStage) || !IsValid(InTextureUV))
67   Завершает вызов без значения
70 Объявляет — TSharedPtr<SDockTab> Tab = UE::DynamicMaterialEditor::Private::GetVisualizerTab(TabId);
72 Если (!Tab.IsValid())
74   Завершает вызов без значения
77 Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
78 Вызывает Tab->SetLabel(FText::FromString(InTextureUV->GetPathName()))
79 Вызывает Tab->SetContent(SNew(SDMTextureUVVisualizerPopout, InEditorWidget, InMaterialStage).TextureUV(InTextureUV))
```

<a id="sym-880407"></a>

## SDMTextureUVVisualizerPopout::CreatePopout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 82 · function

```
void SDMTextureUVVisualizerPopout::CreatePopout(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage,UDMTextureUVDynamic * InTextureUVDynamic)
```

AST · строки 82–99

```
84 Если (!IsValid(InMaterialStage) || !IsValid(InTextureUVDynamic))
86   Завершает вызов без значения
89 Объявляет — TSharedPtr<SDockTab> Tab = UE::DynamicMaterialEditor::Private::GetVisualizerTab(TabId);
91 Если (!Tab.IsValid())
93   Завершает вызов без значения
96 Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
97 Вызывает Tab->SetLabel(FText::FromString(InTextureUVDynamic->GetPathName()))
98 Вызывает Tab->SetContent(SNew(SDMTextureUVVisualizerPopout, InEditorWidget, InMaterialStage).TextureUVDynamic(InTextureUVDynamic))
```

<a id="sym-880408"></a>

## SDMTextureUVVisualizerPopout::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 101 · function

```
void SDMTextureUVVisualizerPopout::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage)
```

AST · строки 101–192

```
103 Вызывает check(InMaterialStage)
104 Вызывает check(InArgs._TextureUV || InArgs._TextureUVDynamic)
106 Вызывает SetCanTick(false)
108 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) .Padding(3.f, 0.f, 0.f, 0.f) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(Visualizer, SDMTextureUVVisualizer, InEditorWidget, InMaterialStage) .TextureUV(InArgs._TextureUV) .TextureUVDynamic(InArgs._TextureUVDynamic) .IsPopout(true) ] + SOverlay::Slot() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Top) .Visibility(EVisibility::HitTestInvisible) [ SNew(SColorBlock) .Color(FLinearColor(0, 0, 0, 0.5)) .Size(this, &SDMTextureUVVisualizerPopout::GetHorizontalBarSize) ] ] + SOverlay::Slot() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Bottom) .Visibility(EVisibility::HitTestInvisible) [ SNew(SColorBlock) .Color(FLinearColor(0, 0, 0, 0.5)) .Size(this, &SDMTextureUVVisualizerPopout::GetHorizontalBarSize) ] ] + SOverlay::Slot() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .Visibility(EVisibility::HitTestInvisible) [ SNew(SColorBlock) .Color(FLinearColor(0, 0, 0, 0.5)) .Size(this, &SDMTextureUVVisualizerPopout::GetSideBlockSize) ] ] + SOverlay::Slot() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .Visibility(EVisibility::HitTestInvisible) [ SNew(SColorBlock) .Color(FLinearColor(0, 0, 0, 0.5)) .Size(this, &SDMTextureUVVisualizerPopout::GetSideBlockSize) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Top) [ SNew(SBox) .WidthOverride(300.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Top) [ CreatePropertyWidget( InEditorWidget, InArgs._TextureUV ? static_cast<UDMMaterialComponent*>(InArgs._TextureUV) : static_cast<UDMMaterialComponent*>(InArgs._TextureUVDynamic) ) ] ] ]
```

<a id="sym-880409"></a>

## SDMTextureUVVisualizerPopout::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 194 · function

```
void SDMTextureUVVisualizerPopout::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

AST · строки 194–196

```
195 Пустое тело функции.
```

<a id="sym-880410"></a>

## SDMTextureUVVisualizerPopout::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 198 · function

```
void SDMTextureUVVisualizerPopout::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

AST · строки 198–200

```
199 Пустое тело функции.
```

<a id="sym-880411"></a>

## SDMTextureUVVisualizerPopout::GetModeButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 202 · function

```
FText SDMTextureUVVisualizerPopout::GetModeButtonText() const
```

AST · строки 202–210

```
204 Если (Visualizer.IsValid() && Visualizer->IsInPivotEditMode())
206   Возвращает LOCTEXT("VisualizerPivot", "Pivot")
209 Возвращает LOCTEXT("VisualizerOffset", "Offset")
```

<a id="sym-880412"></a>

## SDMTextureUVVisualizerPopout::GetHorizontalBarSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 212 · function

```
FVector2D SDMTextureUVVisualizerPopout::GetHorizontalBarSize() const
```

AST · строки 212–230

```
214 Если (Visualizer.IsValid())
216   Объявляет — const FVector2f LocalSize = Visualizer->GetTickSpaceGeometry().GetLocalSize();
218   Если (!FMath::IsNearlyZero(LocalSize.X) && !FMath::IsNearlyZero(LocalSize.Y))
220     Если (LocalSize.Y <= LocalSize.X)
222       Возвращает FVector2D(1, LocalSize.Y / 3.f)
225     Возвращает FVector2D(1, LocalSize.X / 3.f + (LocalSize.Y - LocalSize.X) * 0.5f)
229 Возвращает FVector2D::UnitVector
```

<a id="sym-880413"></a>

## SDMTextureUVVisualizerPopout::GetSideBlockSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 232 · function

```
FVector2D SDMTextureUVVisualizerPopout::GetSideBlockSize() const
```

AST · строки 232–250

```
234 Если (Visualizer.IsValid())
236   Объявляет — const FVector2f LocalSize = Visualizer->GetTickSpaceGeometry().GetLocalSize();
238   Если (!FMath::IsNearlyZero(LocalSize.X) && !FMath::IsNearlyZero(LocalSize.Y))
240     Если (LocalSize.X <= LocalSize.Y)
242       Возвращает FVector2D(LocalSize.X / 3.f, LocalSize.X / 3.f)
245     Возвращает FVector2D(LocalSize.Y / 3.f + (LocalSize.X - LocalSize.Y) * 0.5f, LocalSize.Y / 3.f)
249 Возвращает FVector2D::UnitVector
```

<a id="sym-880414"></a>

## SDMTextureUVVisualizerPopout::CreatePropertyWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 252 · function

```
TSharedRef<SWidget> SDMTextureUVVisualizerPopout::CreatePropertyWidget(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InComponent)
```

AST · строки 252–437

```
255 Вызывает FDMWidgetLibrary::Get().ClearPropertyHandles(this)
257 Если (!InComponent)
259   Возвращает SNullWidget::NullWidget
262 Объявляет — const bool bIsDynamic = InComponent && InComponent->IsA<UDMTextureUVDynamic>();
264 Объявляет — FCustomDetailsViewArgs Args;
265 Записывает в Args.KeyframeHandler значение nullptr
266 Записывает в Args.bAllowGlobalExtensions значение true
267 Записывает в Args.bAllowResetToDefault значение true
268 Записывает в Args.bShowCategories значение false
270 Объявляет — UWorld* World = InComponent->GetWorld();
272 Если (!World)
274   Если (UDynamicMaterialModelBase* OriginalMaterialModelBase = InEditorWidget->GetOriginalMaterialModelBase())
276     Записывает в World значение OriginalMaterialModelBase->GetWorld()
280 Если (World)
282   Если (UDMWorldSubsystem* WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
284     Записывает в Args.KeyframeHandler значение WorldSubsystem->GetKeyframeHandler()
288 Объявляет — TSharedRef<ICustomDetailsView> DetailsView = ICustomDetailsViewModule::Get().CreateCustomDetailsView(Args);
289 Объявляет — const FCustomDetailsViewItemId RootId = DetailsView->GetRootItem()->GetItemId();
291 Объявляет — TArray<FDMPropertyHandle> TextureUVPropertyRows;
292 Объявляет — TSet<UObject*> ProcessedObjects;
294 Объявляет — FDMComponentPropertyRowGeneratorParams Params(TextureUVPropertyRows, ProcessedObjects);
295 Записывает в Params.Owner значение this
296 Записывает в Params.NotifyHook значение this
297 Записывает в Params.Object значение InComponent
298 Записывает в Params.PreviewMaterialModelBase значение InEditorWidget->GetPreviewMaterialModelBase()
299 Записывает в Params.OriginalMaterialModelBase значение InEditorWidget->GetOriginalMaterialModelBase()
301 Если (bIsDynamic)
303   Вызывает FDMTextureUVDynamicPropertyRowGenerator::AddPopoutComponentProperties(Params)
305 Иначе
307   Вызывает FDMTextureUVPropertyRowGenerator::AddPopoutComponentProperties(Params)
310 Объявляет — FDMPropertyHandle EditModeButtonRow;
311 Записывает в EditModeButtonRow.ValueName значение TEXT("EditMode")
312 Записывает в EditModeButtonRow.NameOverride значение LOCTEXT("EditMode", "Edit Mode")
313 Записывает в EditModeButtonRow.ValueWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillContentWidth(1.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FVector2D(10.f, 3.f)) .IsChecked(this, &SDMTextureUVVisualizerPopout::GetModeCheckBoxState, /* Is Pivot */ false) .OnCheckStateChanged(this, &SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged, /* Is Pivot */ false) .ToolTipText(LOCTEXT("VisualizerOffsetToolTip", "Allows changing of the UV offset.")) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("VisualizerOffset", "Offset")) ] ] + SHorizontalBox::Slot() .FillContentWidth(1.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FVector2D(10.f, 3.f)) .IsChecked(this, &SDMTextureUVVisualizerPopout::GetModeCheckBoxState, /* Is Pivot */ true) .OnCheckStateChanged(this, &SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged, /* Is Pivot */ true) .ToolTipText(LOCTEXT("VisualizerPivotToolTip", "Allows changing of the UV pivot, rotation and tiling.")) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("VisualizerPivot", "Pivot")) ] ]
349 Вызывает TextureUVPropertyRows.Add(EditModeButtonRow)
351 Перебор — for (const FDMPropertyHandle& EditRow : TextureUVPropertyRows)
353   Объявляет — const bool bHasValidCustomWidget = EditRow.ValueWidget.IsValid() && !EditRow.ValueName.IsNone() && EditRow.NameOverride.IsSet();
355   Если (!EditRow.PreviewHandle.DetailTreeNode && !bHasValidCustomWidget)
357     Переходит к следующей итерации — continue;
360   Объявляет — ECustomDetailsTreeInsertPosition Position = ECustomDetailsTreeInsertPosition::Child;
362   Если (EditRow.PreviewHandle.PropertyHandle.IsValid())
364     Если (EditRow.PreviewHandle.PropertyHandle->HasMetaData("HighPriority"))
366       Записывает в Position значение ECustomDetailsTreeInsertPosition::FirstChild
368     Иначе
368       Если (EditRow.PreviewHandle.PropertyHandle->HasMetaData("LowPriority"))
370         Записывает в Position значение ECustomDetailsTreeInsertPosition::LastChild
374   Если (bHasValidCustomWidget)
376     Объявляет — TSharedPtr<ICustomDetailsViewCustomItem> Item = DetailsView->CreateCustomItem( DetailsView->GetRootItem(), EditRow.ValueName, EditRow.NameOverride.GetValue(), EditRow.NameToolTipOverride.Get(FText::GetEmpty()) );
383     Если (!Item.IsValid())
385       Переходит к следующей итерации — continue;
388     Если (!EditRow.bEnabled)
390       Вызывает Item->AsItem()->SetEnabledOverride(false)
393     Вызывает Item->SetValueWidget(EditRow.ValueWidget.ToSharedRef())
394     Вызывает DetailsView->ExtendTree(RootId, Position, Item->AsItem())
395     Переходит к следующей итерации — continue;
398   Если (!EditRow.PreviewHandle.DetailTreeNode)
400     Переходит к следующей итерации — continue;
403   Объявляет — TSharedRef<ICustomDetailsViewItem> Item = DetailsView->CreateDetailTreeItem(DetailsView->GetRootItem(), EditRow.PreviewHandle.DetailTreeNode.ToSharedRef());
405   Если (EditRow.NameOverride.IsSet())
407     Вызывает Item->SetOverrideWidget( ECustomDetailsViewWidgetType::Name, SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EditRow.NameOverride.GetValue()) .ToolTipText(EditRow.NameToolTipOverride.Get(FText::GetEmpty())) )
416   Если (!EditRow.bEnabled)
418     Вызывает Item->SetEnabledOverride(false)
421   Если (EditRow.PreviewHandle.PropertyHandle->HasMetaData("NotKeyframeable"))
423     Вызывает Item->SetKeyframeEnabled(false)
426   Если (EditRow.ResetToDefaultOverride.IsSet())
428     Вызывает Item->SetResetToDefaultOverride(EditRow.ResetToDefaultOverride.GetValue())
431   Вызывает DetailsView->ExtendTree(RootId, Position, Item)
434 Вызывает DetailsView->RebuildTree(ECustomDetailsViewBuildType::InstantBuild)
436 Возвращает DetailsView
```

<a id="sym-880415"></a>

## SDMTextureUVVisualizerPopout::GetModeCheckBoxState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 439 · function

```
ECheckBoxState SDMTextureUVVisualizerPopout::GetModeCheckBoxState(bool bInIsPivot) const
```

AST · строки 439–449

```
441 Если (!Visualizer.IsValid())
443   Возвращает ECheckBoxState::Undetermined
446 Возвращает Visualizer->IsInPivotEditMode() == bInIsPivot ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-880416"></a>

## SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.cpp, строка 451 · function

```
void SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged(ECheckBoxState InState,bool bInIsPivot)
```

AST · строки 451–459

```
453 Если (InState != ECheckBoxState::Checked || !Visualizer.IsValid())
455   Завершает вызов без значения
458 Вызывает Visualizer->SetInPivotEditMode(bInIsPivot)
```

<a id="sym-880417"></a>

## SDMTextureUVVisualizerPopout::CreatePopout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 33 · prototype

```
void SDMTextureUVVisualizerPopout::CreatePopout(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage,UDMTextureUV * InTextureUV)
```

[Разбор связанной реализации](symbols-0881.md#sym-880406)

<a id="sym-880418"></a>

## SDMTextureUVVisualizerPopout::CreatePopout

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 35 · prototype

```
void SDMTextureUVVisualizerPopout::CreatePopout(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage,UDMTextureUVDynamic * InTextureUVDynamic)
```

[Разбор связанной реализации](symbols-0881.md#sym-880407)

<a id="sym-880419"></a>

## SDMTextureUVVisualizerPopout::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 37 · function

```
SDMTextureUVVisualizerPopout::SLATE_BEGIN_ARGS(SDMTextureUVVisualizerPopout)
```

AST · строки 37–40

```
38 Инициализирует — : _TextureUV(nullptr) , _TextureUVDynamic(nullptr)
40 Пустое тело функции.
```

<a id="sym-880420"></a>

## SDMTextureUVVisualizerPopout::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 41 · prototype

```
SDMTextureUVVisualizerPopout::SLATE_ARGUMENT(UDMTextureUV *,TextureUV)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-880421"></a>

## SDMTextureUVVisualizerPopout::NotifyPreChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 49 · prototype

```
void SDMTextureUVVisualizerPopout::NotifyPreChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0881.md#sym-880409)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-880422"></a>

## SDMTextureUVVisualizerPopout::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 50 · prototype

```
void SDMTextureUVVisualizerPopout::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0881.md#sym-880410)

<a id="sym-880423"></a>

## SDMTextureUVVisualizerPopout::GetModeButtonText

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 56 · prototype

```
FText SDMTextureUVVisualizerPopout::GetModeButtonText() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880411)

<a id="sym-880424"></a>

## SDMTextureUVVisualizerPopout::GetHorizontalBarSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 58 · prototype

```
FVector2D SDMTextureUVVisualizerPopout::GetHorizontalBarSize() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880412)

<a id="sym-880425"></a>

## SDMTextureUVVisualizerPopout::GetSideBlockSize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 60 · prototype

```
FVector2D SDMTextureUVVisualizerPopout::GetSideBlockSize() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880413)

<a id="sym-880426"></a>

## SDMTextureUVVisualizerPopout::CreatePropertyWidget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 62 · prototype

```
TSharedRef<SWidget> SDMTextureUVVisualizerPopout::CreatePropertyWidget(const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0881.md#sym-880414)

<a id="sym-880427"></a>

## SDMTextureUVVisualizerPopout::GetModeCheckBoxState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 64 · prototype

```
ECheckBoxState SDMTextureUVVisualizerPopout::GetModeCheckBoxState(bool bInIsPivot) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880415)

<a id="sym-880428"></a>

## SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerPopout.h, строка 66 · prototype

```
void SDMTextureUVVisualizerPopout::OnModeCheckBoxStateChanged(ECheckBoxState InState,bool bInIsPivot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880416)

<a id="sym-880429"></a>

## SDMTextureUVVisualizerProperty::Construct

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 20 · function

```
void SDMTextureUVVisualizerProperty::Construct(const FArguments & InArgs,const TSharedRef<SDMMaterialEditor> & InEditorWidget,UDMMaterialStage * InMaterialStage)
```

AST · строки 20–119

```
22 Вызывает check(InMaterialStage)
23 Вызывает check(InArgs._TextureUV || InArgs._TextureUVDynamic)
25 Вызывает SetCanTick(false)
27 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(0.f, 3.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SButton) .OnClicked(this, &SDMTextureUVVisualizerProperty::OnToggleVisualizerClicked) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("ToggleVisualizer", "Toggle")) ] ] + SHorizontalBox::Slot() .FillContentWidth(1.f) [ SNew(SButton) .OnClicked(this, &SDMTextureUVVisualizerProperty::OnOpenPopoutClicked) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("PopoutVisualizer", "Popout")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) .Padding(0.f, 3.f, 0.f, 0.f) [ SNew(SBox) .Visibility(this, &SDMTextureUVVisualizerProperty::GetVisualizerVisibility) .MinAspectRatio(1) .MaxAspectRatio(1) [ SAssignNew(Visualizer, SDMTextureUVVisualizer, InEditorWidget, InMaterialStage) .TextureUV(InArgs._TextureUV) .TextureUVDynamic(InArgs._TextureUVDynamic) .IsPopout(false) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SHorizontalBox) .Visibility(this, &SDMTextureUVVisualizerProperty::GetVisualizerVisibility) + SHorizontalBox::Slot() .FillContentWidth(1.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FVector2D(5.f, 3.f)) .IsChecked(this, &SDMTextureUVVisualizerProperty::GetModeCheckBoxState, /* Is Pivot */ false) .OnCheckStateChanged(this, &SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged, /* Is Pivot */ false) .ToolTipText(LOCTEXT("VisualizerOffsetToolTip", "Allows changing of the UV offset.")) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("VisualizerOffset", "Offset")) ] ] + SHorizontalBox::Slot() .FillContentWidth(1.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "DetailsView.SectionButton") .HAlign(EHorizontalAlignment::HAlign_Center) .Padding(FVector2D(5.f, 3.f)) .IsChecked(this, &SDMTextureUVVisualizerProperty::GetModeCheckBoxState, /* Is Pivot */ true) .OnCheckStateChanged(this, &SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged, /* Is Pivot */ true) .ToolTipText(LOCTEXT("VisualizerPivotToolTip", "Allows changing of the UV pivot, rotation and tiling.")) .Content() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("VisualizerPivot", "Pivot")) ] ] ] ]
```

<a id="sym-880430"></a>

## SDMTextureUVVisualizerProperty::OnToggleVisualizerClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 121 · function

```
FReply SDMTextureUVVisualizerProperty::OnToggleVisualizerClicked()
```

AST · строки 121–130

```
123 Если (UDynamicMaterialEditorSettings* Settings = GetMutableDefault<UDynamicMaterialEditorSettings>())
125   Записывает в Settings->bUVVisualizerVisible значение !Settings->bUVVisualizerVisible
126   Вызывает Settings->SaveConfig()
129 Возвращает FReply::Handled()
```

<a id="sym-880431"></a>

## SDMTextureUVVisualizerProperty::OnToggleModeClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 132 · function

```
FReply SDMTextureUVVisualizerProperty::OnToggleModeClicked()
```

AST · строки 132–140

```
134 Если (Visualizer.IsValid())
136   Вызывает Visualizer->TogglePivotEditMode()
139 Возвращает FReply::Handled()
```

<a id="sym-880432"></a>

## SDMTextureUVVisualizerProperty::OnOpenPopoutClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 142 · function

```
FReply SDMTextureUVVisualizerProperty::OnOpenPopoutClicked()
```

AST · строки 142–174

```
144 Если (!Visualizer.IsValid())
146   Возвращает FReply::Handled()
149 Объявляет — UDMMaterialStage* Stage = Visualizer->GetStage();
150 Объявляет — UDMMaterialComponent* TextureUVComponent = Visualizer->GetTextureUVComponent();
152 Если (!IsValid(Stage) || !IsValid(TextureUVComponent))
154   Возвращает FReply::Handled()
157 Объявляет — TSharedPtr<SDMMaterialEditor> EditorWidget = Visualizer->GetEditorWidget();
159 Если (!EditorWidget.IsValid())
161   Возвращает FReply::Handled()
164 Если (UDMTextureUV* TextureUV = Cast<UDMTextureUV>(TextureUVComponent))
166   Вызывает SDMTextureUVVisualizerPopout::CreatePopout(EditorWidget.ToSharedRef(), Stage, TextureUV)
168 Иначе
168   Если (UDMTextureUVDynamic* TextureUVDynamic = Cast<UDMTextureUVDynamic>(TextureUVComponent))
170     Вызывает SDMTextureUVVisualizerPopout::CreatePopout(EditorWidget.ToSharedRef(), Stage, TextureUVDynamic)
173 Возвращает FReply::Handled()
```

<a id="sym-880433"></a>

## SDMTextureUVVisualizerProperty::GetVisualizerVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 176 · function

```
EVisibility SDMTextureUVVisualizerProperty::GetVisualizerVisibility() const
```

AST · строки 176–186

```
178 Если (const UDynamicMaterialEditorSettings* Settings = GetDefault<UDynamicMaterialEditorSettings>())
180   Возвращает Settings->bUVVisualizerVisible ? EVisibility::Visible : EVisibility::Collapsed
185 Возвращает EVisibility::Collapsed
```

<a id="sym-880434"></a>

## SDMTextureUVVisualizerProperty::GetModeCheckBoxState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 188 · function

```
ECheckBoxState SDMTextureUVVisualizerProperty::GetModeCheckBoxState(bool bInIsPivot) const
```

AST · строки 188–198

```
190 Если (!Visualizer.IsValid())
192   Возвращает ECheckBoxState::Undetermined
195 Возвращает Visualizer->IsInPivotEditMode() == bInIsPivot ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-880435"></a>

## SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.cpp, строка 200 · function

```
void SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged(ECheckBoxState InState,bool bInIsPivot)
```

AST · строки 200–208

```
202 Если (InState != ECheckBoxState::Checked || !Visualizer.IsValid())
204   Завершает вызов без значения
207 Вызывает Visualizer->SetInPivotEditMode(bInIsPivot)
```

<a id="sym-880436"></a>

## SDMTextureUVVisualizerProperty::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 23 · function

```
SDMTextureUVVisualizerProperty::SLATE_BEGIN_ARGS(SDMTextureUVVisualizerProperty)
```

AST · строки 23–26

```
24 Инициализирует — : _TextureUV(nullptr) , _TextureUVDynamic(nullptr)
26 Пустое тело функции.
```

<a id="sym-880437"></a>

## SDMTextureUVVisualizerProperty::SLATE_ARGUMENT

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 27 · prototype

```
SDMTextureUVVisualizerProperty::SLATE_ARGUMENT(UDMTextureUV *,TextureUV)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-880438"></a>

## SDMTextureUVVisualizerProperty::OnToggleVisualizerClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 37 · prototype

```
FReply SDMTextureUVVisualizerProperty::OnToggleVisualizerClicked()
```

[Разбор связанной реализации](symbols-0881.md#sym-880430)

<a id="sym-880439"></a>

## SDMTextureUVVisualizerProperty::OnToggleModeClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 39 · prototype

```
FReply SDMTextureUVVisualizerProperty::OnToggleModeClicked()
```

[Разбор связанной реализации](symbols-0881.md#sym-880431)

<a id="sym-880440"></a>

## SDMTextureUVVisualizerProperty::OnOpenPopoutClicked

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 41 · prototype

```
FReply SDMTextureUVVisualizerProperty::OnOpenPopoutClicked()
```

[Разбор связанной реализации](symbols-0881.md#sym-880432)

<a id="sym-880441"></a>

## SDMTextureUVVisualizerProperty::GetVisualizerVisibility

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 43 · prototype

```
EVisibility SDMTextureUVVisualizerProperty::GetVisualizerVisibility() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880433)

<a id="sym-880442"></a>

## SDMTextureUVVisualizerProperty::GetModeCheckBoxState

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 45 · prototype

```
ECheckBoxState SDMTextureUVVisualizerProperty::GetModeCheckBoxState(bool bInIsPivot) const
```

[Разбор связанной реализации](symbols-0881.md#sym-880434)

<a id="sym-880443"></a>

## SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/UI/Widgets/Visualizers/SDMTextureUVVisualizerProperty.h, строка 47 · prototype

```
void SDMTextureUVVisualizerProperty::OnModeCheckBoxStateChanged(ECheckBoxState InState,bool bInIsPivot)
```

[Разбор связанной реализации](symbols-0881.md#sym-880435)

<a id="sym-880444"></a>

## UDMBuildRequestSubsystem::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 11 · function

```
UDMBuildRequestSubsystem * UDMBuildRequestSubsystem::Get()
```

AST · строки 11–19

```
13 Если (!GEditor)
15   Возвращает nullptr
18 Возвращает GEditor->GetEditorSubsystem<UDMBuildRequestSubsystem>()
```

<a id="sym-880445"></a>

## UDMBuildRequestSubsystem::Deinitialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 21 · function

```
void UDMBuildRequestSubsystem::Deinitialize()
```

AST · строки 21–26

```
23 Вызывает Super::Deinitialize()
25 Вызывает BuildRequestList.Empty()
```

<a id="sym-880446"></a>

## UDMBuildRequestSubsystem::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 28 · function

```
void UDMBuildRequestSubsystem::Tick(float InDeltaTime)
```

Передаёт управление ProcessBuildRequestList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает ProcessBuildRequestList()
```

<a id="sym-880447"></a>

## UDMBuildRequestSubsystem::GetStatId

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 33 · function

```
TStatId UDMBuildRequestSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UDMBuildRequestSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UDMBuildRequestSubsystem, STATGROUP_Tickables)
```

<a id="sym-880448"></a>

## UDMBuildRequestSubsystem::AddBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 38 · function

```
void UDMBuildRequestSubsystem::AddBuildRequest(UObject * InToBuild,bool bInDirtyAssets)
```

AST · строки 38–49

```
40 Если (!IsValid(InToBuild))
42   Завершает вызов без значения
45 Вызывает BuildRequestList.Add({InToBuild->GetPathName(), bInDirtyAssets})
48 Вызывает UDMMaterialComponent::PreventClean(UE_KINDA_SMALL_NUMBER)
```

<a id="sym-880449"></a>

## UDMBuildRequestSubsystem::RemoveBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 51 · function

```
void UDMBuildRequestSubsystem::RemoveBuildRequest(UObject * InToNotBuild)
```

AST · строки 51–59

```
53 Если (!InToNotBuild)
55   Завершает вызов без значения
58 Вызывает BuildRequestList.Remove({InToNotBuild->GetPathName(), /* Dirty Assets */ false})
```

<a id="sym-880450"></a>

## UDMBuildRequestSubsystem::RemoveBuildRequestForOuter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 61 · function

```
void UDMBuildRequestSubsystem::RemoveBuildRequestForOuter(UObject * InOuter)
```

AST · строки 61–86

```
63 Если (!InOuter)
65   Завершает вызов без значения
68 Объявляет — const FString ObjectPath = InOuter->GetPathName();
69 Объявляет — const int32 ObjectPathLength = ObjectPath.Len();
71 Цикл — for (TSet<FDMBuildRequestEntry>::TIterator Iter(BuildRequestList); Iter; ++Iter)
73   Если (Iter->AssetPath.Len() > ObjectPathLength && Iter->AssetPath.StartsWith(ObjectPath))
76     Выбор ветви — switch (Iter->AssetPath[ObjectPathLength])
78       Ветка '.'
79       Ветка '/'
80       Ветка ':'
81         Вызывает Iter.RemoveCurrent()
82         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880451"></a>

## UDMBuildRequestSubsystem::ProcessBuildRequestList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 88 · function

```
void UDMBuildRequestSubsystem::ProcessBuildRequestList()
```

AST · строки 88–106

```
90 Если (UDMMaterialComponent::CanClean() == false)
92   Завершает вызов без значения
95 Объявляет — TArray<FDMBuildRequestEntry> BuildRequestListLocal;
96 Вызывает BuildRequestListLocal.Append(BuildRequestList.Array())
97 Вызывает BuildRequestList.Empty()
99 Перебор — for (const FDMBuildRequestEntry& ToBuild : BuildRequestListLocal)
101   Если (UObject* Object = FindObject<UObject>(nullptr, *ToBuild.AssetPath, EFindObjectFlags::None))
103     Вызывает ProcessBuildRequest(Object, ToBuild.bDirtyAssets)
```

<a id="sym-880452"></a>

## UDMBuildRequestSubsystem::ProcessBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.cpp, строка 108 · function

```
void UDMBuildRequestSubsystem::ProcessBuildRequest(UObject * InToBuild,bool bInDirtyAssets)
```

AST · строки 108–121

```
110 Если (!IsValid(InToBuild))
112   Завершает вызов без значения
115 Если (InToBuild->GetClass()->ImplementsInterface(UDMBuildable::StaticClass()) == false)
117   Завершает вызов без значения
120 Вызывает IDMBuildable::Execute_DoBuild(InToBuild, bInDirtyAssets)
```

<a id="sym-880453"></a>

## FDMBuildRequestEntry::operator ==

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 17 · function

```
bool FDMBuildRequestEntry::operator ==(const FDMBuildRequestEntry & InOther) const
```

Результат определяет оператор == для левого операнда AssetPath и правого операнда InOther.AssetPath.

AST · строки 17–20

```
19 Возвращает AssetPath == InOther.AssetPath
```

<a id="sym-880454"></a>

## GetTypeHash

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 22 · function

```
uint32 GetTypeHash(const FDMBuildRequestEntry & InEntry)
```

Возвращает результат GetTypeHash с аргументами InEntry.AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает GetTypeHash(InEntry.AssetPath)
```

<a id="sym-880455"></a>

## UDMBuildRequestSubsystem::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 34 · prototype

```
UDMBuildRequestSubsystem * UDMBuildRequestSubsystem::Get()
```

[Разбор связанной реализации](symbols-0881.md#sym-880444)

<a id="sym-880456"></a>

## UDMBuildRequestSubsystem::AddBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 36 · prototype

```
void UDMBuildRequestSubsystem::AddBuildRequest(UObject * InToBuild,bool bInDirtyAssets)
```

[Разбор связанной реализации](symbols-0881.md#sym-880448)

<a id="sym-880457"></a>

## UDMBuildRequestSubsystem::RemoveBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 38 · prototype

```
void UDMBuildRequestSubsystem::RemoveBuildRequest(UObject * InToNotBuild)
```

[Разбор связанной реализации](symbols-0881.md#sym-880449)

<a id="sym-880458"></a>

## UDMBuildRequestSubsystem::RemoveBuildRequestForOuter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 40 · prototype

```
void UDMBuildRequestSubsystem::RemoveBuildRequestForOuter(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0881.md#sym-880450)

<a id="sym-880459"></a>

## UDMBuildRequestSubsystem::Deinitialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 43 · prototype

```
void UDMBuildRequestSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0881.md#sym-880445)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-880460"></a>

## UDMBuildRequestSubsystem::Tick

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 47 · prototype

```
void UDMBuildRequestSubsystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0881.md#sym-880446)

Комментарий исходника

```
~ Begin FTickableEditorObject
```

<a id="sym-880461"></a>

## UDMBuildRequestSubsystem::GetTickableTickType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 48 · function

```
ETickableTickType UDMBuildRequestSubsystem::GetTickableTickType() const
```

AST · строки 48–48

```
48 Возвращает ETickableTickType::Always
```

<a id="sym-880462"></a>

## UDMBuildRequestSubsystem::GetStatId

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 49 · prototype

```
TStatId UDMBuildRequestSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880447)

<a id="sym-880463"></a>

## UDMBuildRequestSubsystem::ProcessBuildRequestList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 55 · prototype

```
void UDMBuildRequestSubsystem::ProcessBuildRequestList()
```

[Разбор связанной реализации](symbols-0881.md#sym-880451)

<a id="sym-880464"></a>

## UDMBuildRequestSubsystem::ProcessBuildRequest

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMBuildRequestSubsystem.h, строка 57 · prototype

```
void UDMBuildRequestSubsystem::ProcessBuildRequest(UObject * InToBuild,bool bInDirtyAssets)
```

[Разбор связанной реализации](symbols-0881.md#sym-880452)

<a id="sym-880465"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.cpp, строка 15 · function

```
void UE::DynamicMaterialEditor::Private::BuildExpressionInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const TArray<FDMInputInputs> & Inputs)
```

AST · строки 15–34

```
17 Выбор ветви — switch (Inputs.Num())
19   Ветка 0
20     Выходит из ближайшего цикла или switch — break;
22   Ветка 1
23     Вызывает BuildExpressionOneInput(InBuildState, InputConnectionMap, Inputs[0])
24     Выходит из ближайшего цикла или switch — break;
26   Ветка 2
27     Вызывает BuildExpressionTwoInputs(InBuildState, InputConnectionMap, Inputs[0], Inputs[1])
28     Выходит из ближайшего цикла или switch — break;
30   Ветка default
31     Вызывает BuildExpressionThreeInputs(InBuildState, InputConnectionMap, Inputs[0], Inputs[1], Inputs[2])
32     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880466"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionOneInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.cpp, строка 36 · function

```
void UE::DynamicMaterialEditor::Private::BuildExpressionOneInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne)
```

AST · строки 36–56

```
39 Объявляет — int32 OutputIndex;
40 Объявляет — int32 OutputChannel;
42 Объявляет — const TArray<UMaterialExpression*> InputOneExpression = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputOne.InputIndex, InputOne.ChannelInputs, OutputIndex, OutputChannel );
50 Вызывает InBuildState->GetBuildUtils().UpdatePreviewMaterial( InputOneExpression.Last(), OutputIndex, OutputChannel, 32 )
```

<a id="sym-880467"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionTwoInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.cpp, строка 58 · function

```
void UE::DynamicMaterialEditor::Private::BuildExpressionTwoInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne,const FDMInputInputs & InputTwo)
```

AST · строки 58–110

```
61 Объявляет — UMaterialExpressionTextureCoordinate* TexCoord = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionTextureCoordinate>(UE_DM_NodeComment_Default);
62 Объявляет — UMaterialExpressionComponentMask* Mask = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionComponentMask>(UE_DM_NodeComment_Default);
63 Объявляет — UMaterialExpressionIf* IfExpr = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionIf>(UE_DM_NodeComment_Default);
65 Вызывает TexCoord->ConnectExpression(&Mask->Input, 0)
67 Записывает в Mask->R значение 1
68 Записывает в Mask->G значение 0
69 Записывает в Mask->B значение 0
70 Записывает в Mask->A значение 0
71 Вызывает Mask->ConnectExpression(&IfExpr->A, 0)
73 Записывает в IfExpr->ConstB значение 0.5
75 Вызывает InBuildState->AddOtherExpressions({TexCoord, Mask, IfExpr})
77 Объявляет — int32 OutputIndexOne;
78 Объявляет — int32 OutputChannelOne;
79 Объявляет — int32 OutputIndexTwo;
80 Объявляет — int32 OutputChannelTwo;
82 Объявляет — const TArray<UMaterialExpression*> InputOneExpressions = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputOne.InputIndex, InputOne.ChannelInputs, OutputIndexOne, OutputChannelOne );
90 Объявляет — const TArray<UMaterialExpression*> InputTwoExpressions = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputTwo.InputIndex, InputTwo.ChannelInputs, OutputIndexTwo, OutputChannelTwo );
98 Вызывает InputOneExpressions.Last()->ConnectExpression(&IfExpr->ALessThanB, OutputIndexOne)
99 Вызывает InputOneExpressions.Last()->ConnectExpression(&IfExpr->AEqualsB, OutputIndexOne)
100 Вызывает InputTwoExpressions.Last()->ConnectExpression(&IfExpr->AGreaterThanB, OutputIndexTwo)
102 Объявляет — const TArray<FExpressionOutput>& OutputsOne = InputOneExpressions.Last()->GetOutputs();
103 Объявляет — const TArray<FExpressionOutput>& OutputsTwo = InputTwoExpressions.Last()->GetOutputs();
105 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr->ALessThanB, OutputsOne[OutputIndexOne], OutputChannelOne)
106 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr->AEqualsB, OutputsOne[OutputIndexOne], OutputChannelOne)
107 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr->AGreaterThanB, OutputsTwo[OutputIndexTwo], OutputChannelTwo)
109 Вызывает InBuildState->GetBuildUtils().UpdatePreviewMaterial(IfExpr, 0, 0, 32)
```

<a id="sym-880468"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionThreeInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.cpp, строка 112 · function

```
void UE::DynamicMaterialEditor::Private::BuildExpressionThreeInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne,const FDMInputInputs & InputTwo,const FDMInputInputs & InputThree)
```

AST · строки 112–183

```
115 Объявляет — UMaterialExpressionTextureCoordinate* TexCoord = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionTextureCoordinate>(UE_DM_NodeComment_Default);
116 Объявляет — UMaterialExpressionComponentMask* Mask = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionComponentMask>(UE_DM_NodeComment_Default);
117 Объявляет — UMaterialExpressionIf* IfExpr1 = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionIf>(UE_DM_NodeComment_Default);
118 Объявляет — UMaterialExpressionIf* IfExpr2 = InBuildState->GetBuildUtils().CreateExpression<UMaterialExpressionIf>(UE_DM_NodeComment_Default);
120 Вызывает TexCoord->ConnectExpression(&Mask->Input, 0)
122 Записывает в Mask->R значение 1
123 Записывает в Mask->G значение 0
124 Записывает в Mask->B значение 0
125 Записывает в Mask->A значение 0
126 Вызывает Mask->ConnectExpression(&IfExpr1->A, 0)
127 Вызывает Mask->ConnectExpression(&IfExpr2->A, 0)
129 Записывает в IfExpr1->ConstB значение 0.33f
130 Вызывает IfExpr1->ConnectExpression(&IfExpr2->ALessThanB, 0)
131 Вызывает IfExpr1->ConnectExpression(&IfExpr2->AEqualsB, 0)
133 Записывает в IfExpr2->ConstB значение 0.66f
135 Вызывает InBuildState->AddOtherExpressions({TexCoord, Mask, IfExpr1, IfExpr1})
137 Объявляет — int32 OutputIndexOne;
138 Объявляет — int32 OutputChannelOne;
139 Объявляет — int32 OutputIndexTwo;
140 Объявляет — int32 OutputChannelTwo;
141 Объявляет — int32 OutputIndexThree;
142 Объявляет — int32 OutputChannelThree;
144 Объявляет — const TArray<UMaterialExpression*> InputOneExpressions = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputOne.InputIndex, InputOne.ChannelInputs, OutputIndexOne, OutputChannelOne );
152 Объявляет — const TArray<UMaterialExpression*> InputTwoExpressions = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputTwo.InputIndex, InputTwo.ChannelInputs, OutputIndexTwo, OutputChannelTwo );
160 Объявляет — const TArray<UMaterialExpression*> InputThreeExpressions = InBuildState->GetBuildUtils().CreateExpressionInputs( InputConnectionMap, InputThree.InputIndex, InputThree.ChannelInputs, OutputIndexThree, OutputChannelThree );
168 Вызывает InputOneExpressions.Last()->ConnectExpression(&IfExpr1->ALessThanB, OutputIndexOne)
169 Вызывает InputOneExpressions.Last()->ConnectExpression(&IfExpr1->AEqualsB, OutputIndexOne)
170 Вызывает InputTwoExpressions.Last()->ConnectExpression(&IfExpr1->AGreaterThanB, OutputIndexTwo)
171 Вызывает InputThreeExpressions.Last()->ConnectExpression(&IfExpr2->AGreaterThanB, OutputIndexThree)
173 Объявляет — const TArray<FExpressionOutput>& OutputsOne = InputOneExpressions.Last()->GetOutputs();
174 Объявляет — const TArray<FExpressionOutput>& OutputsTwo = InputTwoExpressions.Last()->GetOutputs();
175 Объявляет — const TArray<FExpressionOutput>& OutputsThree = InputThreeExpressions.Last()->GetOutputs();
177 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr1->ALessThanB, OutputsOne[OutputIndexOne], OutputChannelOne)
178 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr1->AEqualsB, OutputsOne[OutputIndexOne], OutputChannelOne)
179 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr1->AGreaterThanB, OutputsTwo[OutputIndexTwo], OutputChannelTwo)
180 Вызывает UE::DynamicMaterialEditor::Private::SetMask(IfExpr2->AGreaterThanB, OutputsThree[OutputIndexThree], OutputChannelThree)
182 Вызывает InBuildState->GetBuildUtils().UpdatePreviewMaterial(IfExpr2, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 32)
```

<a id="sym-880469"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.h, строка 15 · prototype

```
void UE::DynamicMaterialEditor::Private::BuildExpressionInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const TArray<FDMInputInputs> & Inputs)
```

[Разбор связанной реализации](symbols-0881.md#sym-880465)

<a id="sym-880470"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionOneInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.h, строка 18 · prototype

```
void UE::DynamicMaterialEditor::Private::BuildExpressionOneInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne)
```

[Разбор связанной реализации](symbols-0881.md#sym-880466)

<a id="sym-880471"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionTwoInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.h, строка 21 · prototype

```
void UE::DynamicMaterialEditor::Private::BuildExpressionTwoInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne,const FDMInputInputs & InputTwo)
```

[Разбор связанной реализации](symbols-0881.md#sym-880467)

<a id="sym-880472"></a>

## UE::DynamicMaterialEditor::Private::BuildExpressionThreeInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMInputNodeBuilder.h, строка 24 · prototype

```
void UE::DynamicMaterialEditor::Private::BuildExpressionThreeInputs(const TSharedRef<FDMMaterialBuildState> & InBuildState,const TArray<FDMMaterialStageConnection> & InputConnectionMap,const FDMInputInputs & InputOne,const FDMInputInputs & InputTwo,const FDMInputInputs & InputThree)
```

[Разбор связанной реализации](symbols-0881.md#sym-880468)

<a id="sym-880473"></a>

## UE::DynamicMaterialEditor::Private::GetEffectPresetBasePath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 29 · function

```
FString UE::DynamicMaterialEditor::Private::GetEffectPresetBasePath(bool bInAllowCreate=true)
```

AST · строки 29–49

```
31 Объявляет — const FString ProjectPath = FPaths::ProjectDir() / JsonPath;
33 Если (FPaths::DirectoryExists(ProjectPath))
35   Возвращает ProjectPath
38 Если (bInAllowCreate)
40   Вызывает IFileManager::Get().MakeDirectory(*ProjectPath, /* Create tree */ true)
42   Если (FPaths::DirectoryExists(ProjectPath))
44     Возвращает ProjectPath
48 Возвращает ""
```

<a id="sym-880474"></a>

## UE::DynamicMaterialEditor::Private::GetEffectPresetPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 51 · function

```
FString UE::DynamicMaterialEditor::Private::GetEffectPresetPath(const FString & InPresetName)
```

AST · строки 51–54

```
53 Возвращает GetEffectPresetBasePath() / InPresetName + TEXT(".json")
```

<a id="sym-880475"></a>

## UE::DynamicMaterialEditor::Private::LoadPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 56 · function

```
bool UE::DynamicMaterialEditor::Private::LoadPreset(const FString & InPath,FDMMaterialEffectStackJson & OutPreset)
```

AST · строки 56–120

```
58 Объявляет — FString FileJsonString;
60 Если (!FFileHelper::LoadFileToString(FileJsonString, *InPath))
62   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Unable to load Json file: %ls", *InPath)
63   Возвращает false
66 Объявляет — const TSharedPtr<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(FileJsonString);
67 Объявляет — TSharedPtr<FJsonObject> RootObject;
69 Если (!FJsonSerializer::Deserialize(JsonReader.ToSharedRef(), RootObject))
71   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Unable to parse file [%ls]. Json=[%ls]", *InPath, *FileJsonString)
72   Возвращает false
75 Если (!RootObject->HasTypedField<EJson::Array>(EffectListFieldName))
77   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Malformed data in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
78   Возвращает false
81 Объявляет — const TArray<TSharedPtr<FJsonValue>> EffectList = RootObject->GetArrayField(EffectListFieldName);
83 Объявляет — FDMMaterialEffectStackJson MaterialEffectStackJson;
84 Вызывает MaterialEffectStackJson.Effects.Reserve(EffectList.Num())
86 Перебор — for (const TSharedPtr<FJsonValue>& JsonMaterialEffect : EffectList)
88   Объявляет — const TSharedPtr<FJsonObject>* JsonMaterialEffectObject = nullptr;
90   Если (JsonMaterialEffect->TryGetObject(JsonMaterialEffectObject))
92     Если (!(*JsonMaterialEffectObject)->HasTypedField<EJson::Object>(EffectDataFieldName))
94       Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Malformed data in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
95       Возвращает false
98     Объявляет — FDMMaterialEffectJson MaterialEffectJson;
100     Если (!FDMJsonUtils::Deserialize<UDMMaterialEffect>((*JsonMaterialEffectObject)->Values[EffectClassFieldName], MaterialEffectJson.Class))
102       Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Invalid class in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
103       Возвращает false
106     Записывает в MaterialEffectJson.Data значение (*JsonMaterialEffectObject)->Values[EffectDataFieldName]
108     Вызывает MaterialEffectStackJson.Effects.Add(MaterialEffectJson)
110   Иначе
112     Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Material Effect Preset Subsystem: LoadPreset() - Malformed data in json [%ls]. Json=[%ls]", *InPath, *FileJsonString)
113     Возвращает false
117 Записывает в OutPreset значение MoveTemp(MaterialEffectStackJson)
119 Возвращает true
```

<a id="sym-880476"></a>

## UE::DynamicMaterialEditor::Private::SavePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 122 · function

```
bool UE::DynamicMaterialEditor::Private::SavePreset(const FString & InPath,const FDMMaterialEffectStackJson & InPreset)
```

AST · строки 122–155

```
124 Объявляет — TArray<TSharedPtr<FJsonValue>> EffectList;
125 Вызывает EffectList.Reserve(InPreset.Effects.Num())
127 Перебор — for (const FDMMaterialEffectJson& MaterialEffectJson : InPreset.Effects)
129   Объявляет — TSharedRef<FJsonObject> JsonMaterialEffectObject = MakeShared<FJsonObject>();
130   Вызывает JsonMaterialEffectObject->SetField(EffectClassFieldName, FDMJsonUtils::Serialize(MaterialEffectJson.Class))
131   Вызывает JsonMaterialEffectObject->SetField(EffectDataFieldName, MaterialEffectJson.Data)
133   Вызывает EffectList.Add(MakeShared<FJsonValueObject>(JsonMaterialEffectObject))
136 Объявляет — TSharedRef<FJsonObject> RootObject = MakeShared<FJsonObject>();
137 Вызывает RootObject->SetArrayField(EffectListFieldName, EffectList)
139 Объявляет — FString FileJsonString;
140 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&FileJsonString);
142 Если (!FJsonSerializer::Serialize(RootObject, Writer))
144   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Material Effect Preset Subsystem: SavePreset() - Unable to serialize [%ls]. Json=[%ls]", *InPath, *FileJsonString)
145   Возвращает false
148 Если (!FFileHelper::SaveStringToFile(FileJsonString, *InPath))
150   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Material Effect Preset Subsystem: SavePreset() - Unable to save Json file: %ls", *InPath)
151   Возвращает false
154 Возвращает true
```

<a id="sym-880477"></a>

## UDMMaterialEffectStackPresetSubsystem::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 158 · function

```
UDMMaterialEffectStackPresetSubsystem * UDMMaterialEffectStackPresetSubsystem::Get()
```

AST · строки 158–166

```
160 Если (!GEditor)
162   Возвращает nullptr
165 Возвращает GEditor->GetEditorSubsystem<UDMMaterialEffectStackPresetSubsystem>()
```

<a id="sym-880478"></a>

## UDMMaterialEffectStackPresetSubsystem::SavePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 168 · function

```
bool UDMMaterialEffectStackPresetSubsystem::SavePreset(const FString & InPresetName,const FDMMaterialEffectStackJson & InPreset) const
```

AST · строки 168–194

```
170 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
172 Если (InPreset.Effects.Num() == 0)
174   Возвращает false
177 Объявляет — const FString Path = GetEffectPresetBasePath(/* Allow create */ true);
179 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
181   Возвращает false
184 Объявляет — const FString PresetFile = GetEffectPresetPath(InPresetName);
186 Если (!UE::DynamicMaterialEditor::Private::SavePreset(PresetFile, InPreset))
188   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: SavePreset() - Failed [%ls]", *InPresetName)
189   Возвращает false
192 Вызывает UE_LOGF(LogDynamicMaterialEditor, Log, "Material Effect Preset Subsystem: SavePreset() - Success [%ls]", *InPresetName)
193 Возвращает true
```

<a id="sym-880479"></a>

## UDMMaterialEffectStackPresetSubsystem::LoadPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 196 · function

```
bool UDMMaterialEffectStackPresetSubsystem::LoadPreset(const FString & InPresetName,FDMMaterialEffectStackJson & OutPreset) const
```

AST · строки 196–217

```
198 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
200 Объявляет — const FString Path = GetEffectPresetBasePath(/* Allow create */ false);
202 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
204   Возвращает false
207 Объявляет — const FString PresetFile = GetEffectPresetPath(InPresetName);
209 Если (!UE::DynamicMaterialEditor::Private::LoadPreset(PresetFile, OutPreset))
211   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Material Effect Preset Subsystem: LoadPreset() - Failed [%ls]", *InPresetName)
212   Возвращает false
215 Вызывает UE_LOGF(LogDynamicMaterialEditor, Log, "Material Effect Preset Subsystem: LoadPreset() - Success [%ls]", *InPresetName)
216 Возвращает true
```

<a id="sym-880480"></a>

## UDMMaterialEffectStackPresetSubsystem::RemovePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 219 · function

```
bool UDMMaterialEffectStackPresetSubsystem::RemovePreset(const FString & InPresetName) const
```

AST · строки 219–238

```
221 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
223 Объявляет — const FString Path = GetEffectPresetBasePath(/* Allow create */ false);
225 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
227   Возвращает false
230 Объявляет — const FString PresetFile = GetEffectPresetPath(InPresetName);
232 Если (!FPaths::FileExists(PresetFile))
234   Возвращает false
237 Возвращает IFileManager::Get().Delete(*PresetFile)
```

<a id="sym-880481"></a>

## UDMMaterialEffectStackPresetSubsystem::GetPresetNames

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialEffectStackPresetSubsystem.cpp, строка 240 · function

```
TArray<FString> UDMMaterialEffectStackPresetSubsystem::GetPresetNames() const
```

AST · строки 240–264

```
242 Объявляет — using namespace UE::DynamicMaterialEditor::Private;
244 Объявляет — const FString Path = GetEffectPresetBasePath(/* Allow create */ false);
246 Если (Path.IsEmpty() || !FPaths::DirectoryExists(Path))
248   Возвращает {}
251 Объявляет — TArray<FString> JsonFiles;
252 Вызывает IFileManager::Get().FindFiles(JsonFiles, *Path, TEXT(".json"))
254 Объявляет — TArray<FString> PresetNames;
256 Перебор — for (const FString& JsonFile : JsonFiles)
258   Объявляет — const FString JsonFilePath = Path / JsonFile;
259   Объявляет — const FString PresetName = FPaths::GetBaseFilename(JsonFilePath, /* Remove Path */ true);
260   Вызывает PresetNames.Add(PresetName)
263 Возвращает PresetNames
```

<a id="sym-880482"></a>

## UDMMaterialFunctionFunctionLibrary::ApplyMetaData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionFunctionLibrary.cpp, строка 25 · function

```
void UDMMaterialFunctionFunctionLibrary::ApplyMetaData(const FFunctionExpressionInput & InFunctionInput,const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 25–79

```
28 Объявляет — const TArray<FString> MetaNames = {TEXT("UIMin"), TEXT("UIMax"), TEXT("ClampMin"), TEXT("ClampMax")};
30 Объявляет — TArray<FString> MetaDatas;
31 Вызывает InFunctionInput.ExpressionInput->Desc.ParseIntoArray(MetaDatas, TEXT(","))
33 Перебор — for (FString& MetaData : MetaDatas)
35   Объявляет — const int32 EqualsPosition = MetaData.Find(TEXT("="));
37   Если (EqualsPosition == INDEX_NONE)
39     Переходит к следующей итерации — continue;
42   Объявляет — const FString MetaDataName = MetaData.Left(EqualsPosition).TrimStartAndEnd();
44   Объявляет — bool bValidName = false;
46   Перебор — for (const FString& Name : MetaNames)
48     Если (MetaDataName.Equals(Name, ESearchCase::IgnoreCase))
50       Записывает в bValidName значение true
51       Выходит из ближайшего цикла или switch — break;
55   Если (!bValidName)
57     Переходит к следующей итерации — continue;
60   Объявляет — const FString MetaDataValue = MetaData.Mid(EqualsPosition + 1).TrimStartAndEnd();
61   Объявляет — bool bValidValue = true;
63   Цикл — for (int32 Index = 0; Index < MetaDataValue.Len(); ++Index)
65     Если (MetaDataValue[Index] != '.' && MetaDataValue[Index] != '-' && (MetaDataValue[Index] < '0' || MetaDataValue[Index] > '9'))
67       Записывает в bValidValue значение false
68       Выходит из ближайшего цикла или switch — break;
72   Если (!bValidValue)
74     Переходит к следующей итерации — continue;
77   Вызывает InPropertyHandle->SetInstanceMetaData(*MetaDataName, MetaDataValue)
```

<a id="sym-880483"></a>

## UDMMaterialFunctionFunctionLibrary::GetInputValueType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionFunctionLibrary.cpp, строка 81 · function

```
EDMValueType UDMMaterialFunctionFunctionLibrary::GetInputValueType(UMaterialExpressionFunctionInput * InFunctionInput)
```

AST · строки 81–115

```
83 Если (!InFunctionInput)
85   Возвращает EDMValueType::VT_None
88 Выбор ветви — switch (InFunctionInput->InputType)
90   Ветка EFunctionInputType::FunctionInput_Scalar
91     Возвращает EDMValueType::VT_Float1
93   Ветка EFunctionInputType::FunctionInput_Vector2
94     Возвращает EDMValueType::VT_Float2
96   Ветка EFunctionInputType::FunctionInput_Vector3
97     Если (UDynamicMaterialEditorSettings::IsUseLinearColorForVectorsEnabled())
99       Возвращает EDMValueType::VT_Float3_RGB
102     Возвращает EDMValueType::VT_Float3_XYZ
104   Ветка EFunctionInputType::FunctionInput_Vector4
105     Возвращает EDMValueType::VT_Float4_RGBA
107   Ветка EFunctionInputType::FunctionInput_Texture2D
108   Ветка EFunctionInputType::FunctionInput_TextureCube
109   Ветка EFunctionInputType::FunctionInput_VolumeTexture
110     Возвращает EDMValueType::VT_Texture
112   Ветка default
113     Возвращает EDMValueType::VT_None
```

<a id="sym-880484"></a>

## UDMMaterialFunctionFunctionLibrary::SetInputDefault

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionFunctionLibrary.cpp, строка 117 · function

```
void UDMMaterialFunctionFunctionLibrary::SetInputDefault(UMaterialExpressionFunctionInput * InFunctionInput,UDMMaterialValue * InValue)
```

AST · строки 117–179

```
119 Если (!InFunctionInput || !InFunctionInput->bUsePreviewValueAsDefault)
121   Завершает вызов без значения
124 Объявляет — const EDMValueType ValueType = GetInputValueType(InFunctionInput);
126 Выбор ветви — switch (ValueType)
128   Ветка EDMValueType::VT_Float1
129     Если (UDMMaterialValueFloat1* Float1Value = Cast<UDMMaterialValueFloat1>(InValue))
131       Вызывает Float1Value->SetDefaultValue(InFunctionInput->PreviewValue.X)
132       Вызывает Float1Value->ApplyDefaultValue()
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EDMValueType::VT_Float2
137     Если (UDMMaterialValueFloat2* Float2Value = Cast<UDMMaterialValueFloat2>(InValue))
139       Вызывает Float2Value->SetDefaultValue({InFunctionInput->PreviewValue.X, InFunctionInput->PreviewValue.Y})
140       Вызывает Float2Value->ApplyDefaultValue()
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EDMValueType::VT_Float3_XYZ
145     Если (UDMMaterialValueFloat3XYZ* Float3XYZ = Cast<UDMMaterialValueFloat3XYZ>(InValue))
147       Вызывает Float3XYZ->SetDefaultValue({InFunctionInput->PreviewValue.X, InFunctionInput->PreviewValue.Y, InFunctionInput->PreviewValue.Z})
148       Вызывает Float3XYZ->ApplyDefaultValue()
150     Выходит из ближайшего цикла или switch — break;
152   Ветка EDMValueType::VT_Float3_RGB
153     Если (UDMMaterialValueFloat3RGB* Float3RGB = Cast<UDMMaterialValueFloat3RGB>(InValue))
155       Вызывает Float3RGB->SetDefaultValue({InFunctionInput->PreviewValue.X, InFunctionInput->PreviewValue.Y, InFunctionInput->PreviewValue.Z})
156       Вызывает Float3RGB->ApplyDefaultValue()
158     Выходит из ближайшего цикла или switch — break;
160   Ветка EDMValueType::VT_Float4_RGBA
161     Если (UDMMaterialValueFloat4* Float4Value = Cast<UDMMaterialValueFloat4>(InValue))
163       Вызывает Float4Value->SetDefaultValue(InFunctionInput->PreviewValue)
164       Вызывает Float4Value->ApplyDefaultValue()
166     Выходит из ближайшего цикла или switch — break;
168   Ветка EDMValueType::VT_Texture
169     Если (UDMMaterialValueTexture* TextureValue = Cast<UDMMaterialValueTexture>(InValue))
171       Вызывает SetInputDefault_Texture(InFunctionInput, TextureValue)
173     Выходит из ближайшего цикла или switch — break;
175   Ветка default
177     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-880485"></a>

## UDMMaterialFunctionFunctionLibrary::SetInputDefault_Texture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionFunctionLibrary.cpp, строка 181 · function

```
void UDMMaterialFunctionFunctionLibrary::SetInputDefault_Texture(UMaterialExpressionFunctionInput * InFunctionInput,UDMMaterialValueTexture * InTextureValue)
```

AST · строки 181–197

```
183 Если (!InFunctionInput || !InTextureValue)
185   Завершает вызов без значения
188 Объявляет — UMaterialExpressionTextureObject* TextureObject = Cast<UMaterialExpressionTextureObject>(InFunctionInput->Preview.Expression);
190 Если (!TextureObject || !TextureObject->Texture)
192   Завершает вызов без значения
195 Вызывает InTextureValue->SetDefaultValue(TextureObject->Texture)
196 Вызывает InTextureValue->ApplyDefaultValue()
```

<a id="sym-880486"></a>

## FDMMaterialFunctionLibrary::LoadFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 8 · function

```
UMaterialFunctionInterface * FDMMaterialFunctionLibrary::LoadFunction(const FString & Path)
```

AST · строки 8–11

```
10 Возвращает LoadObject<UMaterialFunctionInterface>(nullptr, *Path)
```

<a id="sym-880487"></a>

## FDMMaterialFunctionLibrary::GetFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 13 · function

```
UMaterialFunctionInterface * FDMMaterialFunctionLibrary::GetFunction(const FName & Name,const FString & Path)
```

AST · строки 13–28

```
15 Объявляет — TStrongObjectPtr<UMaterialFunctionInterface>* FunctionPtr = LoadedFunctions.Find(Name);
17 Если (FunctionPtr)
19   Возвращает (*FunctionPtr).Get()
22 Объявляет — UMaterialFunctionInterface* LoadedFunction = LoadFunction(Path);
25 Вызывает LoadedFunctions.Emplace(Name, TStrongObjectPtr<UMaterialFunctionInterface>(LoadedFunction))
27 Возвращает LoadedFunction
```

<a id="sym-880488"></a>

## FDMMaterialFunctionLibrary::MakeExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 30 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::MakeExpression(UMaterial * Parent,UMaterialFunctionInterface * Function,const FString & InComment)
```

AST · строки 30–43

```
32 Вызывает check(Parent)
33 Вызывает check(Function)
35 Объявляет — UMaterialExpressionMaterialFunctionCall* MFC = NewObject<UMaterialExpressionMaterialFunctionCall>(Parent, NAME_None, RF_Transactional);
36 Вызывает MFC->SetMaterialFunction(Function)
37 Вызывает MFC->UpdateFromFunctionResource()
38 Записывает в MFC->Desc значение InComment
40 Вызывает Parent->GetEditorOnlyData()->ExpressionCollection.AddExpression(MFC)
42 Возвращает MFC
```

<a id="sym-880489"></a>

## FDMMaterialFunctionLibrary::MakeExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 45 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::MakeExpression(UMaterial * Parent,const FName & Name,const FString & Path,const FString & InComment)
```

AST · строки 45–57

```
47 Вызывает check(Parent)
49 Объявляет — UMaterialFunctionInterface* Function = GetFunction(Name, Path);
51 Если (!Function)
53   Возвращает nullptr
56 Возвращает MakeExpression(Parent, Function, InComment)
```

<a id="sym-880490"></a>

## FDMMaterialFunctionLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 59 · function

```
FDMMaterialFunctionLibrary & FDMMaterialFunctionLibrary::Get()
```

Границы Ctags · строки 59–63

```
61 Объявляет — static FDMMaterialFunctionLibrary FunctionLibrary;
62 Возвращает FunctionLibrary
```

<a id="sym-880491"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat2Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 65 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat2Components(UMaterial * Parent,const FString & InComment)
```

AST · строки 65–73

```
67 Возвращает MakeExpression( Parent, "BreakOutFloat2Components", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakOutFloat2Components.BreakOutFloat2Components"), InComment )
```

<a id="sym-880492"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat3Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 75 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat3Components(UMaterial * Parent,const FString & InComment)
```

AST · строки 75–83

```
77 Возвращает MakeExpression( Parent, "BreakOutFloat3Components", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakOutFloat3Components.BreakOutFloat3Components"), InComment )
```

<a id="sym-880493"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat4Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 85 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat4Components(UMaterial * Parent,const FString & InComment)
```

AST · строки 85–93

```
87 Возвращает MakeExpression( Parent, "BreakOutFloat4Components", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/BreakOutFloat4Components.BreakOutFloat4Components"), InComment )
```

<a id="sym-880494"></a>

## FDMMaterialFunctionLibrary::GetRGVtoHSV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 95 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetRGVtoHSV(UMaterial * Parent,const FString & InComment)
```

AST · строки 95–103

```
97 Возвращает MakeExpression( Parent, "RGVtoHSV", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/RGBtoHSV.RGBtoHSV"), InComment )
```

<a id="sym-880495"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 105 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat2(UMaterial * Parent,const FString & InComment)
```

AST · строки 105–113

```
107 Возвращает MakeExpression( Parent, "MakeFloat2", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/MakeFloat2.MakeFloat2"), InComment )
```

<a id="sym-880496"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat3

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 115 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat3(UMaterial * Parent,const FString & InComment)
```

AST · строки 115–123

```
117 Возвращает MakeExpression( Parent, "MakeFloat3", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/MakeFloat3.MakeFloat3"), InComment )
```

<a id="sym-880497"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat4

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 125 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat4(UMaterial * Parent,const FString & InComment)
```

AST · строки 125–133

```
127 Возвращает MakeExpression( Parent, "MakeFloat4", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility/MakeFloat4.MakeFloat4"), InComment )
```

<a id="sym-880498"></a>

## FDMMaterialFunctionLibrary::GetCustomRotator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 136 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetCustomRotator(UMaterial * Parent,const FString & InComment)
```

AST · строки 136–144

```
138 Возвращает MakeExpression( Parent, "CustomRotator", TEXT("/Engine/Functions/Engine_MaterialFunctions02/Texturing/CustomRotator.CustomRotator"), InComment )
```

<a id="sym-880499"></a>

## FDMMaterialFunctionLibrary::GetRadialGradientExponential

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.cpp, строка 146 · function

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetRadialGradientExponential(UMaterial * Parent,const FString & InComment)
```

AST · строки 146–154

```
148 Возвращает MakeExpression( Parent, "RadialGradientExponential", TEXT("/Engine/Functions/Engine_MaterialFunctions01/Gradient/RadialGradientExponential.RadialGradientExponential"), InComment )
```

<a id="sym-880500"></a>

## FDMMaterialFunctionLibrary::Get

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 14 · prototype

```
FDMMaterialFunctionLibrary & FDMMaterialFunctionLibrary::Get()
```

[Разбор связанной реализации](symbols-0881.md#sym-880490)

<a id="sym-880501"></a>

## FDMMaterialFunctionLibrary::GetFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 16 · prototype

```
UMaterialFunctionInterface * FDMMaterialFunctionLibrary::GetFunction(const FName & Name,const FString & Path)
```

[Разбор связанной реализации](symbols-0881.md#sym-880487)

<a id="sym-880502"></a>

## FDMMaterialFunctionLibrary::LoadFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 18 · prototype

```
UMaterialFunctionInterface * FDMMaterialFunctionLibrary::LoadFunction(const FString & Path)
```

[Разбор связанной реализации](symbols-0881.md#sym-880486)

<a id="sym-880503"></a>

## FDMMaterialFunctionLibrary::MakeExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 20 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::MakeExpression(UMaterial * Parent,UMaterialFunctionInterface * Function,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880488)

<a id="sym-880504"></a>

## FDMMaterialFunctionLibrary::MakeExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 21 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::MakeExpression(UMaterial * Parent,const FName & Name,const FString & Path,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880489)

<a id="sym-880505"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat2Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 23 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat2Components(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880491)

<a id="sym-880506"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat3Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 24 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat3Components(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880492)

<a id="sym-880507"></a>

## FDMMaterialFunctionLibrary::GetBreakOutFloat4Components

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 25 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetBreakOutFloat4Components(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880493)

<a id="sym-880508"></a>

## FDMMaterialFunctionLibrary::GetRGVtoHSV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 26 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetRGVtoHSV(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880494)

<a id="sym-880509"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat2

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 27 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat2(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880495)

<a id="sym-880510"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat3

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 28 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat3(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880496)

<a id="sym-880511"></a>

## FDMMaterialFunctionLibrary::GetMakeFloat4

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 29 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetMakeFloat4(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880497)

<a id="sym-880512"></a>

## FDMMaterialFunctionLibrary::GetCustomRotator

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 30 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetCustomRotator(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880498)

<a id="sym-880513"></a>

## FDMMaterialFunctionLibrary::GetRadialGradientExponential

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialFunctionLibrary.h, строка 31 · prototype

```
UMaterialExpressionMaterialFunctionCall * FDMMaterialFunctionLibrary::GetRadialGradientExponential(UMaterial * Parent,const FString & InComment)
```

[Разбор связанной реализации](symbols-0881.md#sym-880499)

<a id="sym-880514"></a>

## UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialInstanceFunctionLibrary.cpp, строка 30 · function

```
TArray<FDMObjectMaterialProperty> UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties(AActor * InActor)
```

AST · строки 30–60

```
32 Объявляет — TArray<FDMObjectMaterialProperty> ActorProperties;
34 Если (!IsValid(InActor))
36   Возвращает ActorProperties
39 Объявляет — FDMGetObjectMaterialPropertiesDelegate PropertyGenerator = FDynamicMaterialEditorModule::GetCustomMaterialPropertyGenerator(InActor->GetClass());
41 Если (PropertyGenerator.IsBound())
43   Записывает в ActorProperties значение PropertyGenerator.Execute(InActor)
45   Если (!ActorProperties.IsEmpty())
47     Возвращает ActorProperties
51 Вызывает InActor->ForEachComponent<UPrimitiveComponent>(/* Include Child Actors */ false, [&ActorProperties](UPrimitiveComponent* InComp) { for (int32 MaterialIdx = 0; MaterialIdx < InComp->GetNumMaterials(); ++MaterialIdx) { ActorProperties.Add({InComp, MaterialIdx}); } })
59 Возвращает ActorProperties
```

<a id="sym-880515"></a>

## UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties::__anon478a4e8b0102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialInstanceFunctionLibrary.cpp, строка 52 · function

```
UDMMaterialInstanceFunctionLibrary::GetActorMaterialProperties::__anon478a4e8b0102(UPrimitiveComponent* InComp)
```

Лямбда AST · строки 52–57

```
51 Захват лямбды — [&ActorProperties]
53 Цикл — for (int32 MaterialIdx = 0; MaterialIdx < InComp->GetNumMaterials(); ++MaterialIdx)
55   Вызывает ActorProperties.Add({InComp, MaterialIdx})
```

<a id="sym-880516"></a>

## UDMMaterialInstanceFunctionLibrary::SetMaterialInObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialInstanceFunctionLibrary.cpp, строка 62 · function

```
bool UDMMaterialInstanceFunctionLibrary::SetMaterialInObject(FDMObjectMaterialProperty & InMaterialProperty,UDynamicMaterialInstance * InInstance)
```

AST · строки 62–92

```
65 Если (!InMaterialProperty.IsValid())
67   Возвращает false
70 Объявляет — bool bSubsystemTakenOver = false;
72 Если (UObject* const Outer = InMaterialProperty.GetOuter())
74   Если (const UWorld* const World = Outer->GetWorld())
76     Если (IsValid(World))
78       Если (UDMWorldSubsystem* const WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
80         Записывает в bSubsystemTakenOver значение WorldSubsystem->ExecuteMaterialValueSetterDelegate(InMaterialProperty, InInstance)
86 Если (!bSubsystemTakenOver)
88   Вызывает InMaterialProperty.SetMaterial(InInstance)
91 Возвращает InMaterialProperty.GetMaterial() == InInstance
```

<a id="sym-880517"></a>

## UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialInstanceFunctionLibrary.cpp, строка 94 · function

```
UDynamicMaterialModel * UDMMaterialInstanceFunctionLibrary::CreateMaterialInObject(FDMObjectMaterialProperty & InMaterialProperty)
```

AST · строки 94–130

```
96 Если (!InMaterialProperty.IsValid())
98   Возвращает nullptr
101 Объявляет — UObject* const Outer = InMaterialProperty.GetOuter();
103 Если (!Outer)
105   Возвращает nullptr
108 Объявляет — UDynamicMaterialInstanceFactory* const InstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
109 Вызывает check(InstanceFactory)
111 Объявляет — UDynamicMaterialInstance* const NewInstance = Cast<UDynamicMaterialInstance>(InstanceFactory->FactoryCreateNew(UDynamicMaterialInstance::StaticClass(), Outer, NAME_None, RF_Transactional, nullptr, GWarn));
113 Вызывает check(NewInstance)
115 Объявляет — UDynamicMaterialModel* MaterialModel = NewInstance->GetMaterialModel();
117 Если (!MaterialModel)
119   Возвращает nullptr
122 Вызывает SetMaterialInObject(InMaterialProperty, NewInstance)
124 Если (IDynamicMaterialModelEditorOnlyDataInterface* EditorOnlyData = MaterialModel->GetEditorOnlyData())
126   Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
129 Возвращает MaterialModel
```

<a id="sym-880518"></a>

## UDMMaterialModelFunctionLibrary::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 34 · function

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportMaterial(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 34–72

```
36 Если (!IsValid(InMaterialModelBase))
38   Возвращает nullptr
41 Объявляет — UDynamicMaterialInstance* MaterialInstance = InMaterialModelBase->GetDynamicMaterialInstance();
43 Если (!IsValid(MaterialInstance))
45   Возвращает nullptr
48 Объявляет — const FString CurrentName = (InMaterialModelBase->IsA<UDynamicMaterialModel>() ? TEXT("MD_") : TEXT("MDI_")) + RemoveAssetPrefix(MaterialInstance->GetName());
50 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
51 Объявляет — FString PackageName, AssetName;
52 Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
54 Объявляет — IContentBrowserSingleton& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
55 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowserModule.GetCurrentPath();
56 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game");
58 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
59 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
60 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
61 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
62 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
64 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
66 Если (SaveObjectPath.IsEmpty())
68   Возвращает nullptr
71 Возвращает ExportMaterial(MaterialInstance->GetMaterialModelBase(), SaveObjectPath)
```

<a id="sym-880519"></a>

## UDMMaterialModelFunctionLibrary::ExportMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 74 · function

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportMaterial(UDynamicMaterialModelBase * InMaterialModel,const FString & InSavePath)
```

AST · строки 74–147

```
76 Если (!IsValid(InMaterialModel))
78   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid material to export."))
79   Возвращает nullptr
82 Если (InSavePath.IsEmpty())
84   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid material save path to export."))
85   Возвращает nullptr
88 Объявляет — UDynamicMaterialInstance* Instance = InMaterialModel->GetDynamicMaterialInstance();
89 Если (!Instance)
91   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to find a Material Designer Material to export."), true, InMaterialModel)
92   Возвращает nullptr
95 Объявляет — const FString PackagePath = FPaths::GetBaseFilename(*InSavePath, false);
97 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
98 Если (!Package)
100   Вызывает UE::DynamicMaterialEditor::Private::LogError(FString::Printf(TEXT("Failed to create package for Material Designer Material (%s)."), *PackagePath))
101   Возвращает nullptr
104 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*InSavePath, true);
106 Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(Instance, Package, *AssetName, RF_Public | RF_Standalone, nullptr, EDuplicateMode::Normal, EInternalObjectFlags::None);
109 Объявляет — UObject* NewAsset = StaticDuplicateObjectEx(Params);
110 Если (!NewAsset)
112   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new Material Designer Material asset."))
113   Возвращает nullptr
117 Вызывает NewAsset->SetFlags(RF_Public | RF_Standalone)
119 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(NewAsset);
121 Если (NewInstance)
123   Если (InMaterialModel->IsA<UDynamicMaterialModel>())
125     Если (UDynamicMaterialModel* NewModel = NewInstance->GetMaterialModel())
127       Если (IDynamicMaterialModelEditorOnlyDataInterface* ModelEditorOnlyData = NewModel->GetEditorOnlyData())
129         Вызывает ModelEditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Immediate)
133   Иначе
133     Если (InMaterialModel->IsA<UDynamicMaterialModelDynamic>())
135       Вызывает NewInstance->InitializeMIDPublic()
139 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
141 Если (FEngineAnalytics::IsAvailable())
143   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportedMaterial"))
146 Возвращает NewInstance
```

<a id="sym-880520"></a>

## UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 149 · function

```
UMaterial * UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial(UDynamicMaterialModelBase * InMaterialModelBase)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 149–152

```
151 Возвращает nullptr
```

<a id="sym-880521"></a>

## UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 154 · function

```
UMaterial * UDMMaterialModelFunctionLibrary::ExportGeneratedMaterial(UDynamicMaterialModelBase * InMaterialModelBase,const FString & InSavePath)
```

AST · строки 154–209

```
156 Если (!IsValid(InMaterialModelBase))
158   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid material to export."))
159   Возвращает nullptr
162 Если (InSavePath.IsEmpty())
164   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Invalid material save path to export."))
165   Возвращает nullptr
168 Объявляет — UMaterial* GeneratedMaterial = InMaterialModelBase->GetGeneratedMaterial();
170 Если (!GeneratedMaterial)
172   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to find a generated material to export."))
173   Возвращает nullptr
176 Объявляет — const FString PackagePath = FPaths::GetBaseFilename(*InSavePath, false);
178 Объявляет — UPackage* Package = CreatePackage(*PackagePath);
179 Если (!Package)
181   Вызывает UE::DynamicMaterialEditor::Private::LogError(FString::Printf(TEXT("Failed to create package for exported material (%s)."), *PackagePath))
182   Возвращает nullptr
185 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*InSavePath, true);
187 Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(GeneratedMaterial, Package, *AssetName, RF_Public | RF_Standalone, nullptr, EDuplicateMode::Normal, EInternalObjectFlags::None);
190 Объявляет — UObject* NewAsset = StaticDuplicateObjectEx(Params);
192 Если (!NewAsset)
194   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to create new material asset."))
195   Возвращает nullptr
199 Вызывает NewAsset->SetFlags(RF_Public | RF_Standalone)
201 Вызывает FAssetRegistryModule::AssetCreated(NewAsset)
203 Если (FEngineAnalytics::IsAvailable())
205   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportedGeneratedMaterial"))
208 Возвращает Cast<UMaterial>(NewAsset)
```

<a id="sym-880522"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 211 · function

```
UDynamicMaterialModel * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 211–247

```
213 Объявляет — UDynamicMaterialModel* ParentModel = InMaterialModelDynamic->GetParentModel();
215 Если (!ParentModel)
217   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find parent model.")
218   Возвращает nullptr
222 Объявляет — const FString CurrentName = TEXT("MDM_") + RemoveAssetPrefix(InMaterialModelDynamic->GetName());
224 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
225 Объявляет — FString PackageName, AssetName;
226 Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
228 Объявляет — IContentBrowserSingleton& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
229 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowserModule.GetCurrentPath();
230 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game");
232 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
233 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
234 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
235 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
236 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
238 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
240 Если (SaveObjectPath.IsEmpty())
242   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "No path was chosen for saving the new editable asset, cancelling.")
243   Возвращает nullptr
246 Возвращает ExportToTemplateMaterialModel(InMaterialModelDynamic, SaveObjectPath)
```

<a id="sym-880523"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 249 · function

```
UDynamicMaterialModel * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterialModel(UDynamicMaterialModelDynamic * InMaterialModelDynamic,const FString & InSavePath)
```

AST · строки 249–291

```
251 Объявляет — UDynamicMaterialModel* ParentModel = InMaterialModelDynamic->GetParentModel();
253 Если (!ParentModel)
255   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find parent model.")
256   Возвращает nullptr
260 Объявляет — UDynamicMaterialModel* NewModel = InMaterialModelDynamic->ToEditable(GetTransientPackage());
262 Если (!NewModel)
264   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to convert dynamic asset to editable.")
265   Возвращает nullptr
269 Объявляет — const FString PackageName = FPaths::GetBaseFilename(*InSavePath, false);
270 Объявляет — UPackage* Package = CreatePackage(*PackageName);
272 Если (!Package)
274   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to create new package for editable asset.")
275   Возвращает nullptr
278 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*InSavePath, true);
280 Вызывает NewModel->Rename(nullptr, Package, UE::DynamicMaterial::RenameFlags)
281 Вызывает NewModel->SetFlags(RF_Transactional | RF_Public | RF_Standalone)
283 Вызывает FAssetRegistryModule::AssetCreated(NewModel)
285 Если (FEngineAnalytics::IsAvailable())
287   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportToTemplateMaterialModel"))
290 Возвращает NewModel
```

<a id="sym-880524"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 293 · function

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial(UDynamicMaterialModelDynamic * InMaterialModelDynamic)
```

AST · строки 293–337

```
295 Объявляет — UDynamicMaterialModel* ParentModel = InMaterialModelDynamic->GetParentModel();
297 Если (!ParentModel)
299   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find parent model.")
300   Возвращает nullptr
303 Объявляет — UDynamicMaterialInstance* OldInstance = InMaterialModelDynamic->GetDynamicMaterialInstance();
305 Если (!OldInstance)
307   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find material instance.")
308   Возвращает nullptr
312 Объявляет — const FString CurrentName = TEXT("MD_") + RemoveAssetPrefix(OldInstance ? OldInstance->GetName() : InMaterialModelDynamic->GetName());
314 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
315 Объявляет — FString PackageName, AssetName;
316 Вызывает AssetTools.CreateUniqueAssetName(CurrentName, TEXT(""), PackageName, AssetName)
318 Объявляет — IContentBrowserSingleton& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
319 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowserModule.GetCurrentPath();
320 Объявляет — const FString PathStr = CurrentPath.HasInternalPath() ? CurrentPath.GetInternalPathString() : TEXT("/Game");
322 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
323 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
324 Записывает в SaveAssetDialogConfig.DefaultPath значение PathStr
325 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::Disallow
326 Записывает в SaveAssetDialogConfig.DefaultAssetName значение AssetName
328 Объявляет — const FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
330 Если (SaveObjectPath.IsEmpty())
332   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "No path was chosen for saving the new editable asset, cancelling.")
333   Возвращает nullptr
336 Возвращает ExportToTemplateMaterial(InMaterialModelDynamic, SaveObjectPath)
```

<a id="sym-880525"></a>

## UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 339 · function

```
UDynamicMaterialInstance * UDMMaterialModelFunctionLibrary::ExportToTemplateMaterial(UDynamicMaterialModelDynamic * InMaterialModelDynamic,const FString & InSavePath)
```

AST · строки 339–395

```
341 Объявляет — UDynamicMaterialModel* ParentModel = InMaterialModelDynamic->GetParentModel();
343 Если (!ParentModel)
345   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find parent model.")
346   Возвращает nullptr
349 Объявляет — UDynamicMaterialInstance* OldInstance = InMaterialModelDynamic->GetDynamicMaterialInstance();
351 Если (!OldInstance)
353   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to find material instance.")
354   Возвращает nullptr
358 Объявляет — UDynamicMaterialModel* NewModel = InMaterialModelDynamic->ToEditable(GetTransientPackage());
360 Если (!NewModel)
362   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to convert dynamic asset to editable.")
363   Возвращает nullptr
367 Объявляет — const FString PackageName = FPaths::GetBaseFilename(*InSavePath, false);
368 Объявляет — UPackage* Package = CreatePackage(*PackageName);
370 Если (!Package)
372   Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "Failed to create new package for editable asset.")
373   Возвращает nullptr
376 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*InSavePath, true);
378 Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(GetMutableDefault<UDynamicMaterialInstanceFactory>()->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), Package, *AssetName, RF_Transactional | RF_Public | RF_Standalone, NewModel, nullptr ));
387 Вызывает FAssetRegistryModule::AssetCreated(NewInstance)
389 Если (FEngineAnalytics::IsAvailable())
391   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.MaterialDesigner"), TEXT("Action"), TEXT("ExportToTemplateMaterial"))
394 Возвращает NewInstance
```

<a id="sym-880526"></a>

## UDMMaterialModelFunctionLibrary::IsModelValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 397 · function

```
bool UDMMaterialModelFunctionLibrary::IsModelValid(UDynamicMaterialModelBase * InMaterialModelBase)
```

AST · строки 397–437

```
399 Если (!IsValid(InMaterialModelBase))
401   Возвращает false
404 Если (UWorld* World = InMaterialModelBase->GetWorld())
406   Если (UDMWorldSubsystem* WorldSubsystem = World->GetSubsystem<UDMWorldSubsystem>())
408     Если (!WorldSubsystem->ExecuteIsValidDelegate(InMaterialModelBase))
410       Возвращает false
415 Объявляет — UActorComponent* ComponentOuter = InMaterialModelBase->GetTypedOuter<UActorComponent>();
417 Если (ComponentOuter && !IsValid(ComponentOuter))
419   Возвращает false
422 Объявляет — AActor* ActorOuter = InMaterialModelBase->GetTypedOuter<AActor>();
424 Если (ActorOuter && !IsValid(ActorOuter))
426   Возвращает false
429 Объявляет — UPackage* PackageOuter = InMaterialModelBase->GetPackage();
431 Если (PackageOuter && !IsValid(PackageOuter))
433   Возвращает false
436 Возвращает true
```

<a id="sym-880527"></a>

## UDMMaterialModelFunctionLibrary::DuplicateModelBetweenMaterials

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 439 · function

```
bool UDMMaterialModelFunctionLibrary::DuplicateModelBetweenMaterials(UDynamicMaterialModel * InFromModel,UDynamicMaterialInstance * InToInstance)
```

AST · строки 439–487

```
441 Если (!InFromModel || !InToInstance)
443   Возвращает false
446 Объявляет — UDynamicMaterialModelBase* CurrentModel = InToInstance->GetMaterialModelBase();
447 Объявляет — FString CurrentName;
449 Если (CurrentModel)
451   Записывает в CurrentName значение CurrentModel->GetName()
453   Объявляет — const FString NewName = CurrentName + TEXT("_OLD");
454   Объявляет — const FName NewNameUnique = MakeUniqueObjectName(GetTransientPackage(), CurrentModel->GetClass(), *NewName);
455   Вызывает CurrentModel->Rename(*NewNameUnique.ToString(), GetTransientPackage(), UE::DynamicMaterial::RenameFlags)
457   Вызывает InToInstance->SetMaterialModel(nullptr)
460 Объявляет — FObjectDuplicationParameters Params = InitStaticDuplicateObjectParams(InFromModel, InToInstance, InFromModel->GetFName(), InFromModel->GetFlags(), nullptr, EDuplicateMode::Normal, EInternalObjectFlags::None);
463 Объявляет — UDynamicMaterialModel* NewModel = Cast<UDynamicMaterialModel>(StaticDuplicateObjectEx(Params));
465 Если (!NewModel)
467   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to copy Material Model."))
470   Вызывает CurrentModel->Rename(CurrentName.IsEmpty() ? nullptr : *CurrentName, InToInstance, UE::DynamicMaterial::RenameFlags)
472   Возвращает false
475 Вызывает NewModel->Rename(CurrentName.IsEmpty() ? nullptr : *CurrentName, InToInstance, UE::DynamicMaterial::RenameFlags)
477 Вызывает InToInstance->SetMaterialModel(NewModel)
478 Вызывает NewModel->SetDynamicMaterialInstance(InToInstance)
479 Вызывает InToInstance->InitializeMIDPublic()
481 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(NewModel))
483   Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
486 Возвращает true
```

<a id="sym-880528"></a>

## UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 489 · function

```
bool UDMMaterialModelFunctionLibrary::CreateModelInstanceInMaterial(UDynamicMaterialModel * InFromModel,UDynamicMaterialInstance * InToInstance)
```

AST · строки 489–529

```
491 Если (!InFromModel || !InToInstance)
493   Возвращает false
496 Объявляет — UDynamicMaterialModelBase* CurrentModel = InToInstance->GetMaterialModelBase();
497 Объявляет — FString CurrentName;
499 Если (CurrentModel)
501   Записывает в CurrentName значение CurrentModel->GetName()
503   Объявляет — const FString NewName = CurrentName + TEXT("_OLD");
504   Объявляет — const FName NewNameUnique = MakeUniqueObjectName(GetTransientPackage(), CurrentModel->GetClass(), *NewName);
505   Вызывает CurrentModel->Rename(*NewNameUnique.ToString(), GetTransientPackage(), UE::DynamicMaterial::RenameFlags)
507   Вызывает InToInstance->SetMaterialModel(nullptr)
510 Объявляет — UDynamicMaterialModelDynamic* NewModelDynamic = UDynamicMaterialModelDynamic::Create(InToInstance, InFromModel);
512 Если (!NewModelDynamic)
514   Вызывает UE::DynamicMaterialEditor::Private::LogError(TEXT("Failed to make Material Designer Model Instance."))
517   Вызывает CurrentModel->Rename(CurrentName.IsEmpty() ? nullptr : *CurrentName, InToInstance, UE::DynamicMaterial::RenameFlags)
519   Возвращает false
522 Вызывает NewModelDynamic->Rename(CurrentName.IsEmpty() ? nullptr : *CurrentName, InToInstance, UE::DynamicMaterial::RenameFlags)
524 Вызывает InToInstance->SetMaterialModel(NewModelDynamic)
525 Вызывает NewModelDynamic->SetDynamicMaterialInstance(InToInstance)
526 Вызывает InToInstance->InitializeMIDPublic()
528 Возвращает true
```

<a id="sym-880529"></a>

## UDMMaterialModelFunctionLibrary::RemoveAssetPrefix

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 531 · function

```
FString UDMMaterialModelFunctionLibrary::RemoveAssetPrefix(const FString & InAssetName)
```

AST · строки 531–549

```
533 Если (InAssetName.StartsWith(TEXT("MD_")))
535   Возвращает InAssetName.RightChop(3)
537 Иначе
537   Если (InAssetName.StartsWith(TEXT("MDI_")) // Material Designer Instance || InAssetName.StartsWith(TEXT("MDD_")) // Material Designer Dynamic (defunct) || InAssetName.StartsWith(TEXT("MDM_")))
541     Возвращает InAssetName.RightChop(4)
543   Иначе
543     Если (InAssetName.StartsWith(TEXT("MDMI_")))
545       Возвращает InAssetName.RightChop(5)
548 Возвращает InAssetName
```

<a id="sym-880530"></a>

## UDMMaterialModelFunctionLibrary::CreatePreviewModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 551 · function

```
UDynamicMaterialModelBase * UDMMaterialModelFunctionLibrary::CreatePreviewModel(UDynamicMaterialModelBase * InOriginalModelBase)
```

AST · строки 551–569

```
553 Объявляет — UDynamicMaterialModelBase* PreviewMaterialModelBase = Cast<UDynamicMaterialModelBase>(StaticDuplicateObject(InOriginalModelBase, GetTransientPackage()));
554 Вызывает PreviewMaterialModelBase->SetDynamicMaterialInstance(nullptr)
556 Если (UDynamicMaterialModelDynamic* MaterialModelDynamic = Cast<UDynamicMaterialModelDynamic>(PreviewMaterialModelBase))
558   Вызывает MaterialModelDynamic->EnsureComponents()
561 Если (UDynamicMaterialModelEditorOnlyData* EditorOnlyData = UDynamicMaterialModelEditorOnlyData::Get(PreviewMaterialModelBase))
563   Вызывает EditorOnlyData->RequestMaterialBuild(EDMBuildRequestType::Async)
566 Вызывает PreviewMaterialModelBase->MarkOriginalUpdated()
568 Возвращает PreviewMaterialModelBase
```

<a id="sym-880531"></a>

## UDMMaterialModelFunctionLibrary::MirrorMaterialModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 571 · function

```
void UDMMaterialModelFunctionLibrary::MirrorMaterialModel(UDynamicMaterialModelBase * InSource,UDynamicMaterialModelBase * & InTarget)
```

AST · строки 571–596

```
573 Если (!InSource || !InTarget || InSource->GetClass() != InTarget->GetClass())
575   Завершает вызов без значения
578 Объявляет — TMap<UObject*, UObject*> ReplacedObjects;
580 Объявляет — FObjectDuplicationParameters Params(InSource, InTarget->GetOuter());
581 Записывает в Params.CreatedObjects значение &ReplacedObjects
582 Записывает в Params.DestClass значение InSource->GetClass()
583 Записывает в Params.DestName значение InTarget->GetFName()
585 Если (UDynamicMaterialInstance* SourceInstance = InSource->GetDynamicMaterialInstance())
587   Если (UDynamicMaterialInstance* TargetInstance = InTarget->GetDynamicMaterialInstance())
589     Вызывает Params.DuplicationSeed.Add(SourceInstance, TargetInstance)
593 Записывает в InTarget значение Cast<UDynamicMaterialModelBase>(StaticDuplicateObjectEx(Params))
595 Вызывает GEngine->NotifyToolsOfObjectReplacement(ReplacedObjects)
```

<a id="sym-880532"></a>

## UDMMaterialModelFunctionLibrary::FindSubobject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialModelFunctionLibrary.cpp, строка 598 · function

```
UObject * UDMMaterialModelFunctionLibrary::FindSubobject(UObject * InOuter,FStringView InPath)
```

AST · строки 598–626

```
600 Если (InPath.IsEmpty())
602   Возвращает InOuter
605 Объявляет — int32 Index = INDEX_NONE;
606 Вызывает InPath.FindChar(TEXT('.'), Index)
608 Если (Index >= 0)
610   Объявляет — const FStringView FirstPath = InPath.Left(Index);
611   Вызывает InPath.RightChopInline(Index + 1)
613   Если (!FirstPath.IsEmpty())
615     Объявляет — const FString PathSection(FirstPath);
617     Если (UObject* Subobject = StaticFindObjectFast(UObject::StaticClass(), InOuter, *PathSection))
619       Возвращает FindSubobject(Subobject, InPath)
624 Объявляет — const FString Path(InPath);
625 Возвращает StaticFindObjectFast(UObject::StaticClass(), InOuter, *Path)
```

<a id="sym-880533"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 33 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer(UDMMaterialSlot * InSlot,UDMMaterialStage * InNewBaseStage,UDMMaterialStage * InNewMaskStage)
```

AST · строки 33–126

```
36 Если (!ensure(IsValid(InSlot)))
38   Возвращает nullptr
41 Если (InNewBaseStage && !ensure(IsValid(InNewBaseStage)))
43   Возвращает nullptr
46 Если (InNewMaskStage && !ensure(IsValid(InNewMaskStage)))
48   Возвращает nullptr
51 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = InSlot->GetMaterialModelEditorOnlyData();
53 Если (!ensure(IsValid(ModelEditorOnlyData)))
55   Возвращает nullptr
58 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
61 Объявляет — const FDMUpdateGuard Guard;
63 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("AddLayer", "Add Layer"));
64 Вызывает InSlot->Modify()
66 Объявляет — EDMMaterialPropertyType MaterialProperty = EDMMaterialPropertyType::None;
68 Если (InSlot->GetLayers().IsEmpty())
70   Объявляет — TArray<EDMMaterialPropertyType> SlotProperties = ModelEditorOnlyData->GetMaterialPropertiesForSlot(InSlot);
72   Если (ensureMsgf(!SlotProperties.IsEmpty(), TEXT("Cannot find material property.")))
74     Записывает в MaterialProperty значение SlotProperties[0]
76   Иначе
78     Возвращает nullptr
81 Иначе
83   Записывает в MaterialProperty значение InSlot->GetLayers().Last()->GetMaterialProperty()
86 Если (!ensureMsgf(MaterialProperty != EDMMaterialPropertyType::None, TEXT("Could not find material property.")))
88   Возвращает nullptr
91 Если (!InNewBaseStage && !InNewMaskStage)
93   Записывает в Layer значение InSlot->AddDefaultLayer(MaterialProperty)
95 Иначе
95   Если (!InNewMaskStage)
97     Записывает в Layer значение InSlot->AddLayer(MaterialProperty, InNewBaseStage)
99   Иначе
101     Записывает в Layer значение InSlot->AddLayerWithMask(MaterialProperty, InNewBaseStage, InNewMaskStage)
105 Объявляет — const bool bValidLayer = IsValid(Layer);
106 Объявляет — UDMMaterialStageSource* Source = nullptr;
108 Если (bValidLayer)
110   Если (UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Base))
112     Записывает в Source значение Stage->GetSource()
116 Если (IsValid(Source))
118   Вызывает Source->Update(Layer, EDMUpdateType::Structure)
120 Иначе
120   Если (bValidLayer)
122     Вызывает Layer->Update(Layer, EDMUpdateType::Structure)
125 Возвращает Layer
```

<a id="sym-880534"></a>

## UDMMaterialSlotFunctionLibrary::AddTextureLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 128 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddTextureLayer(UDMMaterialSlot * InSlot,UTexture * InTexture,EDMMaterialPropertyType InPropertyType,bool bInReplaceSlot)
```

AST · строки 128–213

```
131 Если (GUndo)
133   Вызывает InSlot->Modify()
136 Объявляет — UDMMaterialLayerObject* Layer = nullptr;
138 Объявляет — const FDMUpdateGuard Guard;
140 Записывает в Layer значение InSlot->AddDefaultLayer(InPropertyType)
142 Если (!ensure(Layer))
144   Возвращает nullptr
147 Объявляет — bool bMadeChange = true;
149 Объявляет — UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Base);
151 Если (!ensure(Stage))
153   Возвращает nullptr
156 Объявляет — UDMMaterialStageInputExpression* NewExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
165 Если (!ensure(NewExpression))
167   Возвращает nullptr
170 Объявляет — UDMMaterialSubStage* SubStage = NewExpression->GetSubStage();
172 Если (!ensure(SubStage))
174   Возвращает nullptr
177 Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
185 Если (ensure(InputValue))
187   Объявляет — UDMMaterialValueTexture* InputTexture = Cast<UDMMaterialValueTexture>(InputValue->GetValue());
189   Если (ensure(InputTexture))
191     Вызывает InputTexture->SetValue(InTexture)
195 Если (bInReplaceSlot)
197   Цикл — for (int32 Index = InSlot->GetLayers().Num() - 1; Index >= 0; --Index)
199     Объявляет — UDMMaterialLayerObject* LayerIter = InSlot->GetLayer(Index);
201     Если (!LayerIter || LayerIter->GetStage(EDMMaterialLayerStage::Base) == Stage)
203       Переходит к следующей итерации — continue;
206     Вызывает InSlot->RemoveLayer(LayerIter)
210 Вызывает Layer->Update(Layer, EDMUpdateType::Structure)
212 Возвращает Layer
```

<a id="sym-880535"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 215 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(UDMMaterialSlot * InSlot,EDMValueType InValueType)
```

AST · строки 215–221

```
217 Возвращает AddNewLayer_NewLocalValue( InSlot, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass() )
```

<a id="sym-880536"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 223 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewLocalValue(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 223–243

```
226 Если (!ensure(IsValid(InSlot)))
228   Возвращает nullptr
231 Объявляет — UDMMaterialStage* NewBase = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
232 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewBase);
234 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( NewBase, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InValueClass, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
242 Возвращает NewLayer
```

<a id="sym-880537"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_GlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 245 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_GlobalValue(UDMMaterialSlot * InSlot,UDMMaterialValue * InValue)
```

AST · строки 245–277

```
247 Если (!ensure(IsValid(InSlot)))
249   Возвращает nullptr
252 Объявляет — UDynamicMaterialModelEditorOnlyData* ModelEditorOnlyData = InSlot->GetMaterialModelEditorOnlyData();
253 Если (!ensure(ModelEditorOnlyData))
255   Возвращает nullptr
258 Если (!ensure(IsValid(InValue)) || !ensure(InValue->GetMaterialModel() == ModelEditorOnlyData->GetMaterialModel()))
260   Возвращает nullptr
263 Объявляет — UDMMaterialStage* NewBase = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
264 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewBase);
266 Вызывает UDMMaterialStageInputValue::ChangeStageInput_Value( NewBase, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InValue, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
276 Возвращает NewLayer
```

<a id="sym-880538"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 279 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(UDMMaterialSlot * InSlot,EDMValueType InValueType)
```

AST · строки 279–285

```
281 Возвращает AddNewLayer_NewGlobalValue( InSlot, UDMValueDefinitionLibrary::GetValueDefinition(InValueType).GetValueClass() )
```

<a id="sym-880539"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 287 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_NewGlobalValue(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialValue> InValueClass)
```

AST · строки 287–307

```
290 Если (!ensure(IsValid(InSlot)))
292   Возвращает nullptr
295 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
296 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
298 Вызывает UDMMaterialStageInputValue::ChangeStageInput_NewValue( NewStage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InValueClass, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
306 Возвращает NewLayer
```

<a id="sym-880540"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 309 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Slot(UDMMaterialSlot * InTargetSlot,UDMMaterialSlot * InSourceSlot,EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 309–337

```
312 Если (!InTargetSlot || !IsValid(InTargetSlot))
314   Возвращает nullptr
317 Если (!ensure(IsValid(InSourceSlot)) || !ensure(InTargetSlot != InSourceSlot) || !ensure(InSourceSlot->GetMaterialModelEditorOnlyData() == InTargetSlot->GetMaterialModelEditorOnlyData()))
320   Возвращает nullptr
323 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
324 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InTargetSlot, NewStage);
326 Вызывает UDMMaterialStageInputSlot::ChangeStageInput_Slot( NewStage, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, InSourceSlot, InMaterialProperty, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
336 Возвращает NewLayer
```

<a id="sym-880541"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 339 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Expression(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

AST · строки 339–369

```
342 Если (!ensure(IsValid(InSlot)))
344   Возвращает nullptr
347 Если (!ensure(IsValid(InExpressionClass)) || !ensure(InExpressionClass != UDMMaterialStageExpression::StaticClass()))
349   Возвращает nullptr
353 Объявляет — FDMScopedUITransaction Transaction(LOCTEXT("AddLayerExpression", "Add Layer (Expression)"));
354 Вызывает InSlot->Modify()
356 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
357 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
359 Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( NewStage, InExpressionClass, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
368 Возвращает NewLayer
```

<a id="sym-880542"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Blend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 371 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Blend(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageBlend> InBlendClass)
```

AST · строки 371–397

```
374 Если (!ensure(IsValid(InSlot)))
376   Возвращает nullptr
379 Если (!ensure(IsValid(InBlendClass)) || !ensure(InBlendClass != UDMMaterialStageBlend::StaticClass()))
381   Возвращает nullptr
384 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(InBlendClass);
385 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
387 Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( NewStage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
396 Возвращает NewLayer
```

<a id="sym-880543"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 399 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Gradient(UDMMaterialSlot * InSlot,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

AST · строки 399–424

```
402 Если (!ensure(IsValid(InSlot)))
404   Возвращает nullptr
407 Если (!ensure(IsValid(InGradientClass)) || !ensure(InGradientClass != UDMMaterialStageGradient::StaticClass()))
409   Возвращает nullptr
412 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
413 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
415 Вызывает UDMMaterialStageInputGradient::ChangeStageInput_Gradient( NewStage, InGradientClass, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
423 Возвращает NewLayer
```

<a id="sym-880544"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_UV

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 426 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_UV(UDMMaterialSlot * InSlot)
```

AST · строки 426–450

```
428 Если (!ensure(IsValid(InSlot)))
430   Возвращает nullptr
433 Объявляет — UDynamicMaterialModelEditorOnlyData* EditorOnlyData = InSlot->GetMaterialModelEditorOnlyData();
435 Если (!ensure(EditorOnlyData))
437   Возвращает nullptr
440 Объявляет — UDynamicMaterialModel* MaterialModel = EditorOnlyData->GetMaterialModel();
442 Если (!ensure(MaterialModel))
444   Возвращает nullptr
447 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageInputTextureUV::CreateStage(MaterialModel);
449 Возвращает AddNewLayer(InSlot, NewStage)
```

<a id="sym-880545"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 452 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_MaterialFunction(UDMMaterialSlot * InSlot,UMaterialFunctionInterface * InFunction)
```

AST · строки 452–478

```
455 Если (!ensure(IsValid(InSlot)))
457   Возвращает nullptr
460 Если (!InFunction)
462   Записывает в InFunction значение UDMMaterialStageFunction::GetNoOpFunction()
465 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
466 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
468 Вызывает UDMMaterialStageInputFunction::ChangeStageInput_Function( NewStage, InFunction, UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL )
477 Возвращает NewLayer
```

<a id="sym-880546"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 480 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_SceneTexture(UDMMaterialSlot * InSlot)
```

AST · строки 480–512

```
482 Если (!ensure(IsValid(InSlot)))
484   Возвращает nullptr
487 Объявляет — UDMMaterialStage* NewStage = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
488 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewStage);
490 Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( NewStage, UDMMaterialStageExpressionSceneTexture::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS )
499 Если (UDMMaterialStage* MaskStage = NewLayer->GetStage(EDMMaterialLayerStage::Mask))
501   Вызывает UDMMaterialStageInputExpression::ChangeStageInput_Expression( MaskStage, UDMMaterialStageExpressionSceneTexture::StaticClass(), UDMMaterialStageThroughputLayerBlend::InputMaskSource, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::FOURTH_CHANNEL )
511 Возвращает NewLayer
```

<a id="sym-880547"></a>

## UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSlotFunctionLibrary.cpp, строка 514 · function

```
UDMMaterialLayerObject * UDMMaterialSlotFunctionLibrary::AddNewLayer_Renderer(UDMMaterialSlot * InSlot,TSubclassOf<UDMRenderTargetRenderer> InRendererClass)
```

AST · строки 514–528

```
517 Если (!ensure(IsValid(InSlot)))
519   Возвращает nullptr
522 Объявляет — UDMMaterialStage* NewBase = UDMMaterialStageBlend::CreateStage(UDMMaterialStageBlendNormal::StaticClass());
523 Объявляет — UDMMaterialLayerObject* NewLayer = AddNewLayer(InSlot, NewBase);
525 Вызывает UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(NewBase, InRendererClass, UDMMaterialStageBlend::InputB)
527 Возвращает NewLayer
```

<a id="sym-880548"></a>

## FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 27 · function

```
void FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget(UMaterialInterface * InMaterial,UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 27–67

```
29 Вызывает InMaterial->EnsureIsComplete()
31 Объявляет — FTextureRenderTargetResource* RenderTargetResource = InRenderTarget->GameThread_GetRenderTargetResource();
33 Объявляет — UCanvas* Canvas = NewObject<UCanvas>(GetTransientPackage());
35 Объявляет — FCanvas RenderCanvas( RenderTargetResource, nullptr, FGameTime::CreateUndilated(0, 0), GEngine->GetDefaultWorldFeatureLevel() );
42 Вызывает Canvas->Init(InRenderTarget->SizeX, InRenderTarget->SizeY, nullptr, &RenderCanvas)
45 Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("DrawMaterialToRenderTarget", "DrawMaterialToRenderTarget: %s", InRenderTarget->GetFName())
47 Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
53 Вызывает Canvas->K2_DrawMaterial(InMaterial, FVector2D(0, 0), FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY), FVector2D(0, 0))
55 Вызывает RenderCanvas.Flush_GameThread()
56 Записывает в Canvas->Canvas значение nullptr
59 Вызывает InRenderTarget->UpdateResourceImmediate(false)
61 Вызывает ENQUEUE_RENDER_COMMAND(ResetSceneTextureExtentHistory)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->ResetSceneTextureExtentsHistory(); })
```

<a id="sym-880549"></a>

## FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget::__anon9aef1ca00102

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 49 · function

```
FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget::__anon9aef1ca00102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [RenderTargetResource]
50 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-880550"></a>

## FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget::__anon9aef1ca00202

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 63 · function

```
FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget::__anon9aef1ca00202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [RenderTargetResource]
64 Вызывает RenderTargetResource->ResetSceneTextureExtentsHistory()
```

<a id="sym-880551"></a>

## FDMMaterialShapshotLibrary::CreateSnapshotRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 69 · function

```
UTextureRenderTarget2D * FDMMaterialShapshotLibrary::CreateSnapshotRenderTarget(const FIntPoint & InTextureSize)
```

AST · строки 69–81

```
71 Объявляет — UTextureRenderTarget2D* RenderTarget = NewObject<UTextureRenderTarget2D>(GetTransientPackage());
72 Вызывает check(RenderTarget)
73 Записывает в RenderTarget->RenderTargetFormat значение RTF_RGBA32f
74 Записывает в RenderTarget->ClearColor значение FLinearColor::Black
75 Записывает в RenderTarget->bAutoGenerateMips значение false
76 Записывает в RenderTarget->bCanCreateUAV значение false
77 Вызывает RenderTarget->InitAutoFormat(InTextureSize.X, InTextureSize.Y)
78 Вызывает RenderTarget->UpdateResourceImmediate(true)
80 Возвращает RenderTarget
```

<a id="sym-880552"></a>

## FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 83 · function

```
void FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader(FRHICommandListImmediate & InRHICmdList,FTextureRenderTargetResource * InSourceTextureResource,FTextureRenderTargetResource * InDestTargetResource)
```

AST · строки 83–120

```
85 Объявляет — FRDGBuilder GraphBuilder(InRHICmdList);
87 Объявляет — const FTextureRHIRef& SourceTexture = InSourceTextureResource->GetRenderTargetTexture();
88 Объявляет — const FTextureRHIRef& DestTarget = InDestTargetResource->GetRenderTargetTexture();
90 Объявляет — FRDGTexture* InputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(SourceTexture, TEXT("SourceTexture")));
91 Объявляет — FRDGTexture* OutputTexture = GraphBuilder.RegisterExternalTexture(CreateRenderTarget(DestTarget, TEXT("DestTarget")));
92 Объявляет — const FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
96 Объявляет — const FScreenPassTextureViewport InputViewport(InputTexture);
97 Объявляет — const FScreenPassTextureViewport OutputViewport(OutputTexture);
99 Объявляет — const TShaderMapRef<FScreenPassVS> VertexShader(GlobalShaderMap);
102 Объявляет — const FIntRect ViewRect(FIntPoint(0, 0), InputTexture->Desc.Extent);
105 Объявляет — const FSceneViewFamily ViewFamily(FSceneViewFamily::ConstructionValues(nullptr, nullptr, FEngineShowFlags(ESFIM_Game)) .SetTime(FGameTime()));
107 Объявляет — FSceneViewInitOptions ViewInitOptions;
108 Записывает в ViewInitOptions.ViewFamily значение &ViewFamily
109 Вызывает ViewInitOptions.SetViewRectangle(ViewRect)
110 Записывает в ViewInitOptions.ViewOrigin значение FVector::ZeroVector
111 Записывает в ViewInitOptions.ViewRotationMatrix значение FMatrix::Identity
112 Записывает в ViewInitOptions.ProjectionMatrix значение FMatrix::Identity
113 Объявляет — const FSceneView ViewInfo(ViewInitOptions);
115 Объявляет — const TShaderMapRef<FDMAlphaOneMinusPS> PixelShader(GlobalShaderMap);
116 Объявляет — FDMAlphaOneMinusPS::FParameters* Parameters = PixelShader->AllocateAndSetParameters(GraphBuilder, InputTexture, OutputTexture);
117 Вызывает AddDrawScreenPass(GraphBuilder, RDG_EVENT_NAME("ApplyAlphaOneMinusShader"), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, Parameters)
119 Вызывает GraphBuilder.Execute()
```

<a id="sym-880553"></a>

## FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 122 · function

```
UTextureRenderTarget2D * FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 122–136

```
124 Объявляет — FTextureRenderTargetResource* Source = InRenderTarget->GameThread_GetRenderTargetResource();
126 Объявляет — UTextureRenderTarget2D* OutRenderTarget = CreateSnapshotRenderTarget({InRenderTarget->SizeX, InRenderTarget->SizeY});
127 Объявляет — FTextureRenderTargetResource* Target = OutRenderTarget->GameThread_GetRenderTargetResource();
129 Вызывает ENQUEUE_RENDER_COMMAND(ApplyAlphaOneMinusCommand)( [Source, Target](FRHICommandListImmediate& InRHICmdList) { ApplyAlphaOneMinusShader(InRHICmdList, Source, Target); })
135 Возвращает OutRenderTarget
```

<a id="sym-880554"></a>

## FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader::__anon9aef1ca00302

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 131 · function

```
FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader::__anon9aef1ca00302(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [Source, Target]
132 Вызывает ApplyAlphaOneMinusShader(InRHICmdList, Source, Target)
```

<a id="sym-880555"></a>

## FDMMaterialShapshotLibrary::SnapshotMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 138 · function

```
bool FDMMaterialShapshotLibrary::SnapshotMaterial(UMaterialInterface * InMaterial,const FIntPoint & InTextureSize,const FString & InSavePath)
```

AST · строки 138–197

```
140 Объявляет — const FString PackageName = FPaths::GetBaseFilename(*InSavePath, false);
141 Объявляет — const FString AssetName = FPaths::GetBaseFilename(*InSavePath, true);
143 Объявляет — UTextureRenderTarget2D* RenderTarget = CreateSnapshotRenderTarget(InTextureSize);
145 Если (!RenderTarget)
147   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Unable to create render target for material snapshot.")
148   Возвращает false
151 Вызывает RenderMaterialToRenderTarget(InMaterial, RenderTarget)
154 Объявляет — UTextureRenderTarget2D* FixedAlphaRenderTarget = ApplyAlphaOneMinusShader(RenderTarget);
157 Объявляет — UTexture2D* Texture = FixedAlphaRenderTarget->ConstructTexture2D(GetTransientPackage(), AssetName, RF_Public | RF_Standalone);
159 Если (!Texture)
161   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Unable to texture for material snapshot.")
162   Возвращает false
165 Вызывает RenderTarget->ReleaseResource()
166 Вызывает FixedAlphaRenderTarget->ReleaseResource()
169 Объявляет — UPackage* Package = CreatePackage(*PackageName);
171 Если (!Package)
173   Вызывает UE_LOGF(LogDynamicMaterialEditor, Warning, "Unable to create package for material snapshot.")
174   Возвращает false
177 Вызывает Texture->Rename(*AssetName, Package, UE::DynamicMaterial::RenameFlags)
179 Вызывает FAssetRegistryModule::AssetCreated(Package)
182 Объявляет — const FString HyperLinkText = FPaths::ConvertRelativePathToFull(InSavePath);
184 Объявляет — FNotificationInfo Info(LOCTEXT("SnapshotCreated", "Snapshot created."));
186 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([](FString SourceFilePath) { FPlatformProcess::ExploreFolder(*(FPaths::GetPath(SourceFilePath))); }, HyperLinkText)
191 Записывает в Info.HyperlinkText значение FText::FromString(HyperLinkText)
192 Записывает в Info.ExpireDuration значение 3.0f
194 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
196 Возвращает true
```

<a id="sym-880556"></a>

## FDMMaterialShapshotLibrary::SnapshotMaterial::__anon9aef1ca00402

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.cpp, строка 187 · function

```
FDMMaterialShapshotLibrary::SnapshotMaterial::__anon9aef1ca00402(FString SourceFilePath)
```

Лямбда AST · строки 187–189

```
186 Захват лямбды — []
188 Вызывает FPlatformProcess::ExploreFolder(*(FPaths::GetPath(SourceFilePath)))
```

<a id="sym-880557"></a>

## FDMMaterialShapshotLibrary::SnapshotMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.h, строка 16 · prototype

```
bool FDMMaterialShapshotLibrary::SnapshotMaterial(UMaterialInterface * InMaterial,const FIntPoint & InTextureSize,const FString & InSavePath)
```

[Разбор связанной реализации](symbols-0881.md#sym-880555)

<a id="sym-880558"></a>

## FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.h, строка 19 · prototype

```
void FDMMaterialShapshotLibrary::RenderMaterialToRenderTarget(UMaterialInterface * InMaterial,UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0881.md#sym-880548)

<a id="sym-880559"></a>

## FDMMaterialShapshotLibrary::CreateSnapshotRenderTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.h, строка 21 · prototype

```
UTextureRenderTarget2D * FDMMaterialShapshotLibrary::CreateSnapshotRenderTarget(const FIntPoint & InTextureSize)
```

[Разбор связанной реализации](symbols-0881.md#sym-880551)

<a id="sym-880560"></a>

## FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.h, строка 23 · prototype

```
void FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader(FRHICommandListImmediate & InRHICmdList,FTextureRenderTargetResource * InSourceTextureResource,FTextureRenderTargetResource * InDestTargetResource)
```

[Разбор связанной реализации](symbols-0881.md#sym-880552)

<a id="sym-880561"></a>

## FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialSnapshotLibrary.h, строка 26 · prototype

```
UTextureRenderTarget2D * FDMMaterialShapshotLibrary::ApplyAlphaOneMinusShader(UTextureRenderTarget2D * InRenderTarget)
```

[Разбор связанной реализации](symbols-0881.md#sym-880553)

<a id="sym-880562"></a>

## UDMMaterialStageFunctionLibrary::FindDefaultStageOpacityInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialStageFunctionLibrary.cpp, строка 18 · function

```
UDMMaterialStageInputValue * UDMMaterialStageFunctionLibrary::FindDefaultStageOpacityInputValue(UDMMaterialStage * InStage)
```

AST · строки 18–33

```
20 Если (!InStage)
22   Возвращает nullptr
25 Объявляет — UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(InStage->GetSource());
27 Если (!Blend)
29   Возвращает nullptr
32 Возвращает Blend->GetOpacityValue(InStage)
```

<a id="sym-880563"></a>

## UDMMaterialStageFunctionLibrary::SetStageInputToRenderer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMMaterialStageFunctionLibrary.cpp, строка 35 · function

```
void UDMMaterialStageFunctionLibrary::SetStageInputToRenderer(UDMMaterialStage * InStage,TSubclassOf<UDMRenderTargetRenderer> InRendererClass,int32 InInputIndex)
```

AST · строки 35–79

```
37 Объявляет — UDMMaterialStageInputExpression* InputExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( InStage, UDMMaterialStageExpressionTextureSample::StaticClass(), InInputIndex, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::THREE_CHANNELS );
46 Если (!ensure(InputExpression))
48   Завершает вызов без значения
51 Объявляет — UDMMaterialSubStage* SubStage = InputExpression->GetSubStage();
53 Если (!ensure(SubStage))
55   Завершает вызов без значения
58 Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, UDMMaterialValueRenderTarget::StaticClass(), FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
66 Если (!ensure(InputValue))
68   Завершает вызов без значения
71 Объявляет — UDMMaterialValueRenderTarget* RenderTargetValue = Cast<UDMMaterialValueRenderTarget>(InputValue->GetValue());
73 Если (!RenderTargetValue)
75   Завершает вызов без значения
78 Вызывает UDMRenderTargetRenderer::CreateRenderTargetRenderer(InRendererClass, RenderTargetValue)
```

<a id="sym-880564"></a>

## UE::DynamicMaterialEditor::Private::SetMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 16 · function

```
void UE::DynamicMaterialEditor::Private::SetMask(FExpressionInput & InInputConnector,const FExpressionOutput & InOutputConnector,int32 InChannelOverride)
```

AST · строки 16–42

```
18 Объявляет — const bool bUseOutputMask = (InChannelOverride != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL);
20 Если (!bUseOutputMask)
22   Вызывает InInputConnector.SetMask(InOutputConnector.Mask, InOutputConnector.MaskR, InOutputConnector.MaskG, InOutputConnector.MaskB, InOutputConnector.MaskA)
24 Иначе
26   Объявляет — int32 MaskR = (!!(InChannelOverride & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)) * (!!(InOutputConnector.MaskR));
27   Объявляет — int32 MaskG = (!!(InChannelOverride & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)) * (!!(InOutputConnector.MaskG));
28   Объявляет — int32 MaskB = (!!(InChannelOverride & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)) * (!!(InOutputConnector.MaskB));
29   Объявляет — int32 MaskA = (!!(InChannelOverride & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)) * (!!(InOutputConnector.MaskA));
31   Объявляет — int32 MatchingMasks = MaskR + MaskG + MaskB + MaskA;
33   Если (MatchingMasks == 0)
35     Вызывает InInputConnector.SetMask(InOutputConnector.Mask, InOutputConnector.MaskR, InOutputConnector.MaskG, InOutputConnector.MaskB, InOutputConnector.MaskA)
37   Иначе
39     Вызывает InInputConnector.SetMask(1, MaskR, MaskG, MaskB, MaskA)
```

<a id="sym-880565"></a>

## UE::DynamicMaterialEditor::Private::ChannelIndexToChannelBit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 44 · function

```
int32 UE::DynamicMaterialEditor::Private::ChannelIndexToChannelBit(int32 InChannelIndex)
```

AST · строки 44–67

```
46 Выбор ветви — switch (InChannelIndex)
48   Ветка 0
49     Возвращает FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
51   Ветка 1
52     Возвращает FDMMaterialStageConnectorChannel::FIRST_CHANNEL
54   Ветка 2
55     Возвращает FDMMaterialStageConnectorChannel::SECOND_CHANNEL
57   Ветка 3
58     Возвращает FDMMaterialStageConnectorChannel::THIRD_CHANNEL
60   Ветка 4
61     Возвращает FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
63   Ветка default
64     Вызывает checkNoEntry()
65     Возвращает 0
```

<a id="sym-880566"></a>

## UE::DynamicMaterialEditor::Private::ChannelBitToChannelIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 69 · function

```
int32 UE::DynamicMaterialEditor::Private::ChannelBitToChannelIndex(int32 InChannelBit)
```

AST · строки 69–92

```
71 Выбор ветви — switch (InChannelBit)
73   Ветка FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
74     Возвращает 0
76   Ветка FDMMaterialStageConnectorChannel::FIRST_CHANNEL
77     Возвращает 1
79   Ветка FDMMaterialStageConnectorChannel::SECOND_CHANNEL
80     Возвращает 2
82   Ветка FDMMaterialStageConnectorChannel::THIRD_CHANNEL
83     Возвращает 3
85   Ветка FDMMaterialStageConnectorChannel::FOURTH_CHANNEL
86     Возвращает 4
88   Ветка default
89     Вызывает checkNoEntry()
90     Возвращает 0
```

<a id="sym-880567"></a>

## UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 94 · function

```
bool UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 94–97

```
96 Возвращает InMaterialProperty >= EDMMaterialPropertyType::Custom1 && InMaterialProperty <= EDMMaterialPropertyType::Custom4
```

<a id="sym-880568"></a>

## UE::DynamicMaterialEditor::Private::LogError

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 102 · function

```
void UE::DynamicMaterialEditor::Private::LogError(const FString & InMessage,bool bInToast,const UObject * InSource)
```

AST · строки 102–120

```
104 Объявляет — const FString Message = IsValid(InSource) ? FString::Printf(TEXT("%s (Source: %s)"), *InMessage, *InSource->GetPathName()) : InMessage;
108 Вызывает UE_LOGF(LogDynamicMaterialEditor, Error, "%ls", *Message)
110 Если (bAllowUIFeedback && bInToast)
112   Объявляет — const FText MessageText = IsValid(InSource) ? FText::Format(LogErrorObjectFormat, FText::FromString(InMessage), FText::FromString(InSource->GetPathName())) : FText::FromString(InMessage);
116   Объявляет — FNotificationInfo Info(MessageText);
117   Записывает в Info.ExpireDuration значение 5.0f
118   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-880569"></a>

## UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 122 · function

```
FText UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 122–125

```
124 Возвращает StaticEnum<EDMMaterialPropertyType>()->GetDisplayNameTextByValue(static_cast<int64>(InMaterialProperty))
```

<a id="sym-880570"></a>

## UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 127 · function

```
FText UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(EDMMaterialPropertyType InMaterialProperty)
```

AST · строки 127–141

```
129 Объявляет — constexpr const TCHAR* ShortNameName = TEXT("ShortName");
131 Объявляет — UEnum* PropertyEnum = StaticEnum<EDMMaterialPropertyType>();
133 Объявляет — const FString ShortName = PropertyEnum->GetMetaData(ShortNameName, PropertyEnum->GetIndexByValue(static_cast<int64>(InMaterialProperty)));
135 Если (!ShortName.IsEmpty())
137   Возвращает FText::FromString(ShortName)
140 Возвращает GetMaterialPropertyLongDisplayName(InMaterialProperty)
```

<a id="sym-880571"></a>

## FDMMaterialLayerReference::FDMMaterialLayerReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 144 · function

```
FDMMaterialLayerReference::FDMMaterialLayerReference()
```

AST · строки 144–147

```
145 Инициализирует — : FDMMaterialLayerReference(nullptr)
146 Пустое тело функции.
```

<a id="sym-880572"></a>

## FDMMaterialLayerReference::FDMMaterialLayerReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 149 · function

```
FDMMaterialLayerReference::FDMMaterialLayerReference(UDMMaterialLayerObject * InLayer)
```

Выполняет присваивание LayerWeak из InLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в LayerWeak значение InLayer
```

<a id="sym-880573"></a>

## FDMMaterialLayerReference::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 154 · function

```
UDMMaterialLayerObject * FDMMaterialLayerReference::GetLayer() const
```

Возвращает результат LayerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает LayerWeak.Get()
```

<a id="sym-880574"></a>

## FDMMaterialLayerReference::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 159 · function

```
bool FDMMaterialLayerReference::IsValid() const
```

AST · строки 159–167

```
161 Если (UDMMaterialLayerObject* Layer = GetLayer())
163   Возвращает Layer->FindIndex() != INDEX_NONE
166 Возвращает false
```

<a id="sym-880575"></a>

## FDMScopedUITransaction::FDMScopedUITransaction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.cpp, строка 169 · function

```
FDMScopedUITransaction::FDMScopedUITransaction(const FText & InSessionName,bool bInShouldActuallyTransact)
```

AST · строки 169–173

```
170 Инициализирует — : Transaction(FScopedTransaction(InSessionName, bInShouldActuallyTransact)) , UIFeedbackGuard(TGuardValue<bool>(UE::DynamicMaterialEditor::Private::bAllowUIFeedback, true))
172 Пустое тело функции.
```

<a id="sym-880576"></a>

## UE::DynamicMaterialEditor::Private::SetMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 28 · prototype

```
void UE::DynamicMaterialEditor::Private::SetMask(FExpressionInput & InInputConnector,const FExpressionOutput & InOutputConnector,int32 InChannelOverride)
```

[Разбор связанной реализации](symbols-0881.md#sym-880564)

<a id="sym-880577"></a>

## UE::DynamicMaterialEditor::Private::ChannelIndexToChannelBit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 31 · prototype

```
int32 UE::DynamicMaterialEditor::Private::ChannelIndexToChannelBit(int32 InChannelIndex)
```

[Разбор связанной реализации](symbols-0881.md#sym-880565)

Комментарий исходника

```
Converts 0,1,2,3,4 to 0,1,2,4,8
```

<a id="sym-880578"></a>

## UE::DynamicMaterialEditor::Private::ChannelBitToChannelIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 33 · prototype

```
int32 UE::DynamicMaterialEditor::Private::ChannelBitToChannelIndex(int32 InChannelBit)
```

[Разбор связанной реализации](symbols-0881.md#sym-880566)

<a id="sym-880579"></a>

## UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 35 · prototype

```
bool UE::DynamicMaterialEditor::Private::IsCustomMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880567)

<a id="sym-880580"></a>

## UE::DynamicMaterialEditor::Private::LogError

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 37 · prototype

```
void UE::DynamicMaterialEditor::Private::LogError(const FString & InMessage,bool bInToast=true,const UObject * InSource=nullptr)
```

[Разбор связанной реализации](symbols-0881.md#sym-880568)

<a id="sym-880581"></a>

## UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 39 · prototype

```
FText UE::DynamicMaterialEditor::Private::GetMaterialPropertyLongDisplayName(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880569)

<a id="sym-880582"></a>

## UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 41 · prototype

```
FText UE::DynamicMaterialEditor::Private::GetMaterialPropertyShortDisplayName(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0881.md#sym-880570)

<a id="sym-880583"></a>

## FDMMaterialLayerReference::FDMMaterialLayerReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 48 · prototype

```
FDMMaterialLayerReference::FDMMaterialLayerReference()
```

[Разбор связанной реализации](symbols-0881.md#sym-880571)

<a id="sym-880584"></a>

## FDMMaterialLayerReference::FDMMaterialLayerReference

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 49 · prototype

```
FDMMaterialLayerReference::FDMMaterialLayerReference(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0881.md#sym-880572)

<a id="sym-880585"></a>

## FDMMaterialLayerReference::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 51 · prototype

```
UDMMaterialLayerObject * FDMMaterialLayerReference::GetLayer() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880573)

<a id="sym-880586"></a>

## FDMMaterialLayerReference::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 53 · prototype

```
bool FDMMaterialLayerReference::IsValid() const
```

[Разбор связанной реализации](symbols-0881.md#sym-880574)

<a id="sym-880587"></a>

## FDMScopedUITransaction::FDMScopedUITransaction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMPrivate.h, строка 61 · prototype

```
FDMScopedUITransaction::FDMScopedUITransaction(const FText & InSessionName,bool bInShouldActuallyTransact=true)
```

[Разбор связанной реализации](symbols-0881.md#sym-880575)

<a id="sym-880588"></a>

## UDMTextureSetFunctionLibrary::AddTextureSetToModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Private/Utils/DMTextureSetFunctionLibrary.cpp, строка 28 · function

```
bool UDMTextureSetFunctionLibrary::AddTextureSetToModel(UDynamicMaterialModelEditorOnlyData * InEditorOnlyData,UDMTextureSet * InTextureSet,bool bInReplaceSlots)
```

AST · строки 28–234

```
31 Если (!InEditorOnlyData || !InTextureSet)
33   Возвращает false
36 Объявляет — bool bMadeChange = false;
38 Объявляет — TArray<UDMMaterialProperty*> InvalidProperties;
40 Перебор — for (const TPair<EDMTextureSetMaterialProperty, FDMMaterialTexture>& MaterialTexture : InTextureSet->GetTextures())
42   Если (MaterialTexture.Value.Texture.IsNull())
44     Переходит к следующей итерации — continue;
47   Объявляет — const EDMMaterialPropertyType PropertyType = FDMUtils::TextureSetMaterialPropertyToMaterialPropertyType(MaterialTexture.Key);
49   Если (PropertyType == EDMMaterialPropertyType::None)
51     Переходит к следующей итерации — continue;
54   Объявляет — UDMMaterialProperty* Property = InEditorOnlyData->GetMaterialProperty(PropertyType);
56   Если (!Property)
58     Переходит к следующей итерации — continue;
61   Если (!Property->IsEnabled())
63     Вызывает Property->SetEnabled(true)
66   Если (!Property->IsValidForModel(*InEditorOnlyData))
68     Вызывает InvalidProperties.Add(Property)
71   Объявляет — UDMMaterialSlot* Slot = InEditorOnlyData->GetSlotForMaterialProperty(PropertyType);
73   Если (!Slot)
75     Записывает в Slot значение InEditorOnlyData->AddSlotForMaterialProperty(PropertyType)
77     Если (!Slot)
79       Переходит к следующей итерации — continue;
83   Объявляет — UTexture* Texture = MaterialTexture.Value.Texture.LoadSynchronous();
85   Если (!Texture)
87     Переходит к следующей итерации — continue;
90   Если (GUndo)
92     Вызывает Slot->Modify()
95   Объявляет — UDMMaterialLayerObject* Layer = nullptr;
98   Объявляет — const FDMUpdateGuard Guard;
100   Записывает в Layer значение Slot->AddDefaultLayer(PropertyType)
102   Если (!ensure(Layer))
104     Переходит к следующей итерации — continue;
107   Записывает в bMadeChange значение true
109   Объявляет — UDMMaterialStage* Stage = Layer->GetStage(EDMMaterialLayerStage::Base);
111   Если (!ensure(Stage))
113     Переходит к следующей итерации — continue;
116   Объявляет — UDMMaterialStageInputExpression* NewExpression = UDMMaterialStageInputExpression::ChangeStageInput_Expression( Stage, UDMMaterialStageExpressionTextureSample::StaticClass(), UDMMaterialStageBlend::InputB, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
125   Если (!ensure(NewExpression))
127     Переходит к следующей итерации — continue;
130   Объявляет — UDMMaterialSubStage* SubStage = NewExpression->GetSubStage();
132   Если (!ensure(SubStage))
134     Переходит к следующей итерации — continue;
137   Объявляет — UDMMaterialStageInputValue* InputValue = UDMMaterialStageInputValue::ChangeStageInput_NewLocalValue( SubStage, 0, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL, EDMValueType::VT_Texture, FDMMaterialStageConnectorChannel::WHOLE_CHANNEL );
145   Если (ensure(InputValue))
147     Объявляет — UDMMaterialValueTexture* InputTexture = Cast<UDMMaterialValueTexture>(InputValue->GetValue());
149     Если (ensure(InputTexture))
152       Вызывает InputTexture->SetValue(Texture)
156   Если (UDMMaterialStageBlend* Blend = Cast<UDMMaterialStageBlend>(Stage->GetSource()))
158     Объявляет — EAvaColorChannel AvaColorChannel = EAvaColorChannel::None;
160     Если (EnumHasAnyFlags(MaterialTexture.Value.TextureChannel, EDMTextureChannelMask::Red))
162       Обновляет AvaColorChannel операцией |= с EAvaColorChannel::Red
165     Если (EnumHasAnyFlags(MaterialTexture.Value.TextureChannel, EDMTextureChannelMask::Green))
167       Обновляет AvaColorChannel операцией |= с EAvaColorChannel::Green
170     Если (EnumHasAnyFlags(MaterialTexture.Value.TextureChannel, EDMTextureChannelMask::Blue))
172       Обновляет AvaColorChannel операцией |= с EAvaColorChannel::Blue
175     Если (EnumHasAnyFlags(MaterialTexture.Value.TextureChannel, EDMTextureChannelMask::Alpha))
177       Обновляет AvaColorChannel операцией |= с EAvaColorChannel::Alpha
180     Если (AvaColorChannel != EAvaColorChannel::RGBA)
182       Вызывает Blend->SetBaseChannelOverride(AvaColorChannel)
186   Если (bInReplaceSlots)
188     Цикл — for (int32 Index = Slot->GetLayers().Num() - 1; Index >= 0; --Index)
190       Объявляет — UDMMaterialLayerObject* LayerIter = Slot->GetLayer(Index);
192       Если (!LayerIter || LayerIter->GetStage(EDMMaterialLayerStage::Base) == Stage)
194         Переходит к следующей итерации — continue;
197       Вызывает Slot->RemoveLayer(LayerIter)
202   Вызывает Layer->Update(Layer, EDMUpdateType::Structure)
209 Если (!InvalidProperties.IsEmpty())
211   Объявляет — const FText WarningFormat = LOCTEXT( "AddTextureSetFormat", "The following channels contain textures but are not valid for the current material settings:\n\n{0}""" );
216   Объявляет — const FText IndividualWarningFormat = LOCTEXT("AddTextureSetIndividualFormat", "- {0}\n");
218   Объявляет — TArray<FText> ErrorStrings;
219   Вызывает ErrorStrings.Reserve(InvalidProperties.Num())
221   Перебор — for (UDMMaterialProperty* Property : InvalidProperties)
223     Вызывает ErrorStrings.Add(FText::Format(IndividualWarningFormat, Property->GetDescription()))
226   Объявляет — const FText FullWarning = FText::Format(WarningFormat, FText::Join(FText::GetEmpty(), ErrorStrings));
228   Объявляет — FNotificationInfo Info(FullWarning);
229   Записывает в Info.ExpireDuration значение 5.0f
230   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
233 Возвращает bMadeChange
```

<a id="sym-880589"></a>

## UDMMaterialEffect::StageTypeToEffectType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 35 · prototype

```
EDMMaterialEffectTarget UDMMaterialEffect::StageTypeToEffectType(EDMMaterialLayerStage InStageType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877073)

<a id="sym-880590"></a>

## UDMMaterialEffect::CreateEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 38 · prototype

```
UDMMaterialEffect * UDMMaterialEffect::CreateEffect(UDMMaterialEffectStack * InEffectStack,TSubclassOf<UDMMaterialEffect> InEffectClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877074)

<a id="sym-880591"></a>

## UDMMaterialEffect::CreateEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 41 · function

```
InEffectClass * UDMMaterialEffect::CreateEffect(UDMMaterialEffectStack * InEffectStack)
```

AST · строки 41–44

```
43 Возвращает Cast<InEffectClass>(CreateEffect(InEffectStack, InEffectClass::StaticClass()))
```

<a id="sym-880592"></a>

## UDMMaterialEffect::UDMMaterialEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 46 · prototype

```
UDMMaterialEffect::UDMMaterialEffect()
```

[Разбор связанной реализации](symbols-0878.md#sym-877075)

<a id="sym-880593"></a>

## UDMMaterialEffect::GetEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 49 · prototype

```
UDMMaterialEffectStack * UDMMaterialEffect::GetEffectStack() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877076)

<a id="sym-880594"></a>

## UDMMaterialEffect::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 53 · prototype

```
int32 UDMMaterialEffect::FindIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877077)

Комментарий исходника

```
Retrieves the index of this effect in the effect stack.
```

<a id="sym-880595"></a>

## UDMMaterialEffect::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 56 · prototype

```
bool UDMMaterialEffect::IsEnabled() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877079)

<a id="sym-880596"></a>

## UDMMaterialEffect::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 59 · prototype

```
bool UDMMaterialEffect::SetEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0878.md#sym-877080)

<a id="sym-880597"></a>

## UDMMaterialEffect::GetEffectTarget

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 63 · prototype

```
EDMMaterialEffectTarget UDMMaterialEffect::GetEffectTarget() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877081)

Комментарий исходника

```
Returns the type of nodes which this effect targets.
```

<a id="sym-880598"></a>

## UDMMaterialEffect::GetEffectName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 66 · prototype

```
FText UDMMaterialEffect::GetEffectName() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877082)

<a id="sym-880599"></a>

## UDMMaterialEffect::GetEffectDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 69 · function

```
FText UDMMaterialEffect::GetEffectDescription() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 69–72

```
72 Возвращает true
```

<a id="sym-880600"></a>

## UDMMaterialEffect::ApplyTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 75 · prototype

```
void UDMMaterialEffect::ApplyTo(const TSharedRef<FDMMaterialBuildState> & InBuildState,TArray<UMaterialExpression * > & InOutExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InLastExpressionOutputIndex) const
```

Явное объявление · строки 75–75

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-880601"></a>

## UDMMaterialEffect::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 83 · prototype

```
FString UDMMaterialEffect::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877084)

<a id="sym-880602"></a>

## UDMMaterialEffect::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 84 · prototype

```
FText UDMMaterialEffect::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877085)

<a id="sym-880603"></a>

## UDMMaterialEffect::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 85 · prototype

```
void UDMMaterialEffect::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877086)

<a id="sym-880604"></a>

## UDMMaterialEffect::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 86 · prototype

```
void UDMMaterialEffect::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877087)

<a id="sym-880605"></a>

## UDMMaterialEffect::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffect.h, строка 90 · prototype

```
void UDMMaterialEffect::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877088)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880606"></a>

## UDMMaterialEffectFunction::UDMMaterialEffectFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 18 · prototype

```
UDMMaterialEffectFunction::UDMMaterialEffectFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877089)

<a id="sym-880607"></a>

## UDMMaterialEffectFunction::GetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 21 · prototype

```
UMaterialFunctionInterface * UDMMaterialEffectFunction::GetMaterialFunction() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877090)

<a id="sym-880608"></a>

## UDMMaterialEffectFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 24 · prototype

```
bool UDMMaterialEffectFunction::SetMaterialFunction(UMaterialFunctionInterface * InFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877091)

<a id="sym-880609"></a>

## UDMMaterialEffectFunction::GetInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 28 · prototype

```
UDMMaterialValue * UDMMaterialEffectFunction::GetInputValue(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877092)

Комментарий исходника

```
Returns the value used as the function input.
```

<a id="sym-880610"></a>

## UDMMaterialEffectFunction::BP_GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 31 · prototype

```
TArray<UDMMaterialValue * > UDMMaterialEffectFunction::BP_GetInputValues() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877093)

<a id="sym-880611"></a>

## UDMMaterialEffectFunction::GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 33 · prototype

```
const TArray<TObjectPtr<UDMMaterialValue>> & UDMMaterialEffectFunction::GetInputValues() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877094)

<a id="sym-880612"></a>

## UDMMaterialEffectFunction::JsonSerialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 37 · prototype

```
TSharedPtr<FJsonValue> UDMMaterialEffectFunction::JsonSerialize() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877095)

Комментарий исходника

```
~ Begin IDMJsonSerializable
```

<a id="sym-880613"></a>

## UDMMaterialEffectFunction::JsonDeserialize

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 38 · prototype

```
bool UDMMaterialEffectFunction::JsonDeserialize(const TSharedPtr<FJsonValue> & InJsonValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877096)

<a id="sym-880614"></a>

## UDMMaterialEffectFunction::GetEffectName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 43 · prototype

```
FText UDMMaterialEffectFunction::GetEffectName() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877097)

Комментарий исходника

```
~ Begin UDMMaterialEffect
```

<a id="sym-880615"></a>

## UDMMaterialEffectFunction::GetEffectDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 44 · prototype

```
FText UDMMaterialEffectFunction::GetEffectDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877098)

<a id="sym-880616"></a>

## UDMMaterialEffectFunction::IsCompatibleWith

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 45 · prototype

```
bool UDMMaterialEffectFunction::IsCompatibleWith(UDMMaterialEffect * InEffect) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877099)

<a id="sym-880617"></a>

## UDMMaterialEffectFunction::ApplyTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 46 · prototype

```
void UDMMaterialEffectFunction::ApplyTo(const TSharedRef<FDMMaterialBuildState> & InBuildState,TArray<UMaterialExpression * > & InOutExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877100)

<a id="sym-880618"></a>

## UDMMaterialEffectFunction::GetAsset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 48 · prototype

```
UObject * UDMMaterialEffectFunction::GetAsset() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877101)

<a id="sym-880619"></a>

## UDMMaterialEffectFunction::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 52 · prototype

```
FText UDMMaterialEffectFunction::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877102)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880620"></a>

## UDMMaterialEffectFunction::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 53 · prototype

```
void UDMMaterialEffectFunction::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877103)

<a id="sym-880621"></a>

## UDMMaterialEffectFunction::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 57 · prototype

```
bool UDMMaterialEffectFunction::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877104)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880622"></a>

## UDMMaterialEffectFunction::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 58 · prototype

```
void UDMMaterialEffectFunction::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877105)

<a id="sym-880623"></a>

## UDMMaterialEffectFunction::OnMaterialFunctionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 69 · prototype

```
void UDMMaterialEffectFunction::OnMaterialFunctionChanged()
```

[Разбор связанной реализации](symbols-0878.md#sym-877106)

Комментарий исходника

```
Re-inits the function.
```

<a id="sym-880624"></a>

## UDMMaterialEffectFunction::InitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 72 · prototype

```
void UDMMaterialEffectFunction::InitFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877109)

Комментарий исходника

```
Adds required inputs.
```

<a id="sym-880625"></a>

## UDMMaterialEffectFunction::DeinitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 75 · prototype

```
void UDMMaterialEffectFunction::DeinitFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877107)

Комментарий исходника

```
Removes inputs.
```

<a id="sym-880626"></a>

## UDMMaterialEffectFunction::NeedsFunctionInit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 78 · prototype

```
bool UDMMaterialEffectFunction::NeedsFunctionInit() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877108)

Комментарий исходника

```
Returns true if the input values do not match the function's input pins.
```

<a id="sym-880627"></a>

## UDMMaterialEffectFunction::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 81 · prototype

```
UDMMaterialComponent * UDMMaterialEffectFunction::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877110)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880628"></a>

## UDMMaterialEffectFunction::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 82 · prototype

```
void UDMMaterialEffectFunction::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877111)

<a id="sym-880629"></a>

## UDMMaterialEffectFunction::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectFunction.h, строка 83 · prototype

```
void UDMMaterialEffectFunction::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877112)

<a id="sym-880630"></a>

## UDMMaterialEffectStack::CreateEffectStackForSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 48 · function

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStackForSlot(UDMMaterialSlot * InSlot)
```

Возвращает результат CreateEffectStack с аргументами InSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает CreateEffectStack(InSlot)
```

<a id="sym-880631"></a>

## UDMMaterialEffectStack::CreateEffectStackForLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 54 · function

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStackForLayer(UDMMaterialLayerObject * InLayer)
```

Возвращает результат CreateEffectStack с аргументами InLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает CreateEffectStack(InLayer)
```

<a id="sym-880632"></a>

## UDMMaterialEffectStack::CreateEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 59 · prototype

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStack(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877113)

<a id="sym-880633"></a>

## UDMMaterialEffectStack::CreateEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 60 · prototype

```
UDMMaterialEffectStack * UDMMaterialEffectStack::CreateEffectStack(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0878.md#sym-877114)

<a id="sym-880634"></a>

## UDMMaterialEffectStack::UDMMaterialEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 62 · prototype

```
UDMMaterialEffectStack::UDMMaterialEffectStack()
```

[Разбор связанной реализации](symbols-0878.md#sym-877115)

<a id="sym-880635"></a>

## UDMMaterialEffectStack::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 65 · prototype

```
UDMMaterialSlot * UDMMaterialEffectStack::GetSlot() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877116)

<a id="sym-880636"></a>

## UDMMaterialEffectStack::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 68 · prototype

```
UDMMaterialLayerObject * UDMMaterialEffectStack::GetLayer() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877117)

<a id="sym-880637"></a>

## UDMMaterialEffectStack::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 71 · prototype

```
bool UDMMaterialEffectStack::IsEnabled() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877118)

<a id="sym-880638"></a>

## UDMMaterialEffectStack::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 74 · prototype

```
bool UDMMaterialEffectStack::SetEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0878.md#sym-877119)

<a id="sym-880639"></a>

## UDMMaterialEffectStack::GetEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 77 · prototype

```
UDMMaterialEffect * UDMMaterialEffectStack::GetEffect(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877120)

<a id="sym-880640"></a>

## UDMMaterialEffectStack::BP_GetEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 80 · prototype

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::BP_GetEffects() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877121)

<a id="sym-880641"></a>

## UDMMaterialEffectStack::GetEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 82 · prototype

```
const TArray<TObjectPtr<UDMMaterialEffect>> & UDMMaterialEffectStack::GetEffects() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877122)

<a id="sym-880642"></a>

## UDMMaterialEffectStack::HasEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 85 · prototype

```
bool UDMMaterialEffectStack::HasEffect(const UDMMaterialEffect * InEffect) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877123)

<a id="sym-880643"></a>

## UDMMaterialEffectStack::AddEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 88 · prototype

```
bool UDMMaterialEffectStack::AddEffect(UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0878.md#sym-877124)

<a id="sym-880644"></a>

## UDMMaterialEffectStack::SetEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 91 · prototype

```
UDMMaterialEffect * UDMMaterialEffectStack::SetEffect(int32 InIndex,UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0878.md#sym-877125)

<a id="sym-880645"></a>

## UDMMaterialEffectStack::BP_MoveEffectByIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 94 · function

```
bool UDMMaterialEffectStack::BP_MoveEffectByIndex(int32 InIndex,int32 InNewIndex)
```

Возвращает результат MoveEffect с аргументами InIndex, InNewIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает MoveEffect(InIndex, InNewIndex)
```

<a id="sym-880646"></a>

## UDMMaterialEffectStack::MoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 99 · prototype

```
bool UDMMaterialEffectStack::MoveEffect(int32 InIndex,int32 InNewIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877126)

<a id="sym-880647"></a>

## UDMMaterialEffectStack::BP_MoveEffectByValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 102 · function

```
bool UDMMaterialEffectStack::BP_MoveEffectByValue(UDMMaterialEffect * InEffect,int32 InNewIndex)
```

Возвращает результат MoveEffect с аргументами InEffect, InNewIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает MoveEffect(InEffect, InNewIndex)
```

<a id="sym-880648"></a>

## UDMMaterialEffectStack::MoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 107 · prototype

```
bool UDMMaterialEffectStack::MoveEffect(UDMMaterialEffect * InEffect,int32 InNewIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877127)

<a id="sym-880649"></a>

## UDMMaterialEffectStack::BP_RemoveEffectByIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 110 · function

```
UDMMaterialEffect * UDMMaterialEffectStack::BP_RemoveEffectByIndex(int32 InIndex)
```

Возвращает результат RemoveEffect с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает RemoveEffect(InIndex)
```

<a id="sym-880650"></a>

## UDMMaterialEffectStack::RemoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 115 · prototype

```
UDMMaterialEffect * UDMMaterialEffectStack::RemoveEffect(int32 InIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877129)

<a id="sym-880651"></a>

## UDMMaterialEffectStack::BP_RemoveEffectByValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 118 · function

```
bool UDMMaterialEffectStack::BP_RemoveEffectByValue(UDMMaterialEffect * InEffect)
```

Возвращает результат RemoveEffect с аргументами InEffect. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает RemoveEffect(InEffect)
```

<a id="sym-880652"></a>

## UDMMaterialEffectStack::RemoveEffect

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 123 · prototype

```
bool UDMMaterialEffectStack::RemoveEffect(UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0878.md#sym-877130)

<a id="sym-880653"></a>

## UDMMaterialEffectStack::ApplyEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 126 · prototype

```
bool UDMMaterialEffectStack::ApplyEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,EDMMaterialEffectTarget InEffectTarget,TArray<UMaterialExpression * > & InOutStageExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877132)

Комментарий исходника

```
Apply all matching effect types to the expressions and add them to the array.
```

<a id="sym-880654"></a>

## UDMMaterialEffectStack::CreatePreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 131 · prototype

```
FDMMaterialEffectStackJson UDMMaterialEffectStack::CreatePreset()
```

[Разбор связанной реализации](symbols-0878.md#sym-877133)

Комментарий исходника

```
Creates a preset based on the current stage.
```

<a id="sym-880655"></a>

## UDMMaterialEffectStack::ApplyPreset

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 135 · prototype

```
void UDMMaterialEffectStack::ApplyPreset(const FDMMaterialEffectStackJson & InPreset)
```

[Разбор связанной реализации](symbols-0878.md#sym-877134)

Комментарий исходника

```
Apply the given preset to this stack. Does not remove old effects.
```

<a id="sym-880656"></a>

## UDMMaterialEffectStack::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 138 · prototype

```
UDMMaterialComponent * UDMMaterialEffectStack::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877135)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880657"></a>

## UDMMaterialEffectStack::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 139 · prototype

```
FString UDMMaterialEffectStack::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877136)

<a id="sym-880658"></a>

## UDMMaterialEffectStack::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 140 · prototype

```
FText UDMMaterialEffectStack::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877137)

<a id="sym-880659"></a>

## UDMMaterialEffectStack::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 141 · prototype

```
void UDMMaterialEffectStack::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877138)

<a id="sym-880660"></a>

## UDMMaterialEffectStack::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 142 · prototype

```
void UDMMaterialEffectStack::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877139)

<a id="sym-880661"></a>

## UDMMaterialEffectStack::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 146 · prototype

```
bool UDMMaterialEffectStack::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877140)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880662"></a>

## UDMMaterialEffectStack::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 147 · prototype

```
void UDMMaterialEffectStack::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877141)

<a id="sym-880663"></a>

## UDMMaterialEffectStack::GetIncompatibleEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 157 · prototype

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::GetIncompatibleEffects(UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0878.md#sym-877142)

<a id="sym-880664"></a>

## UDMMaterialEffectStack::RemoveIncompatibleEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 160 · prototype

```
TArray<UDMMaterialEffect * > UDMMaterialEffectStack::RemoveIncompatibleEffects(UDMMaterialEffect * InEffect)
```

[Разбор связанной реализации](symbols-0878.md#sym-877143)

Комментарий исходника

```
Returns the removed effects.
```

<a id="sym-880665"></a>

## UDMMaterialEffectStack::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 163 · prototype

```
UDMMaterialComponent * UDMMaterialEffectStack::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877144)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880666"></a>

## UDMMaterialEffectStack::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 164 · prototype

```
void UDMMaterialEffectStack::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877145)

<a id="sym-880667"></a>

## UDMMaterialEffectStack::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialEffectStack.h, строка 165 · prototype

```
void UDMMaterialEffectStack::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877146)

<a id="sym-880668"></a>

## UDMMaterialLayerObject::CreateLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 32 · prototype

```
UDMMaterialLayerObject * UDMMaterialLayerObject::CreateLayer(UDMMaterialSlot * InSlot,EDMMaterialPropertyType InMaterialProperty,const TArray<UDMMaterialStage * > & InStages)
```

[Разбор связанной реализации](symbols-0878.md#sym-877150)

<a id="sym-880669"></a>

## UDMMaterialLayerObject::DeserializeFromString

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 35 · prototype

```
UDMMaterialLayerObject * UDMMaterialLayerObject::DeserializeFromString(UDMMaterialSlot * InOuter,const FString & InSerializedString)
```

[Разбор связанной реализации](symbols-0878.md#sym-877198)

<a id="sym-880670"></a>

## UDMMaterialLayerObject::UDMMaterialLayerObject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 37 · prototype

```
UDMMaterialLayerObject::UDMMaterialLayerObject()
```

[Разбор связанной реализации](symbols-0878.md#sym-877151)

<a id="sym-880671"></a>

## UDMMaterialLayerObject::GetSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 40 · prototype

```
UDMMaterialSlot * UDMMaterialLayerObject::GetSlot() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877152)

<a id="sym-880672"></a>

## UDMMaterialLayerObject::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 44 · prototype

```
int32 UDMMaterialLayerObject::FindIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877153)

Комментарий исходника

```
Find the index of this layer in the slot.
```

<a id="sym-880673"></a>

## UDMMaterialLayerObject::GetLayerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 47 · function

```
const FText & UDMMaterialLayerObject::GetLayerName() const
```

Границы Ctags · строки 47–47

```
47 Возвращает LayerName
```

<a id="sym-880674"></a>

## UDMMaterialLayerObject::SetLayerName

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 50 · prototype

```
void UDMMaterialLayerObject::SetLayerName(const FText & InName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877157)

<a id="sym-880675"></a>

## UDMMaterialLayerObject::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 53 · prototype

```
bool UDMMaterialLayerObject::IsEnabled() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877180)

<a id="sym-880676"></a>

## UDMMaterialLayerObject::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 56 · prototype

```
bool UDMMaterialLayerObject::SetEnabled(bool bInIsEnabled)
```

[Разбор связанной реализации](symbols-0878.md#sym-877181)

<a id="sym-880677"></a>

## UDMMaterialLayerObject::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 59 · prototype

```
EDMMaterialPropertyType UDMMaterialLayerObject::GetMaterialProperty() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877160)

<a id="sym-880678"></a>

## UDMMaterialLayerObject::SetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 62 · prototype

```
bool UDMMaterialLayerObject::SetMaterialProperty(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877161)

<a id="sym-880679"></a>

## UDMMaterialLayerObject::IsTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 66 · prototype

```
bool UDMMaterialLayerObject::IsTextureUVLinkEnabled() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877162)

Комментарий исходника

```
Texture UV Link means that all stages use the same Texture UV from the base stage, if available.
```

<a id="sym-880680"></a>

## UDMMaterialLayerObject::SetTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 70 · prototype

```
bool UDMMaterialLayerObject::SetTextureUVLinkEnabled(bool bInValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877163)

Комментарий исходника

```
Texture UV Link means that all stages use the same Texture UV from the base stage, if available.
```

<a id="sym-880681"></a>

## UDMMaterialLayerObject::ToggleTextureUVLinkEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 74 · prototype

```
bool UDMMaterialLayerObject::ToggleTextureUVLinkEnabled()
```

[Разбор связанной реализации](symbols-0878.md#sym-877164)

Комментарий исходника

```
Texture UV Link means that all stages use the same Texture UV from the base stage, if available.
```

<a id="sym-880682"></a>

## UDMMaterialLayerObject::GetPreviousLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 77 · prototype

```
UDMMaterialLayerObject * UDMMaterialLayerObject::GetPreviousLayer(EDMMaterialPropertyType InUsingProperty,EDMMaterialLayerStage InSearchFor) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877165)

<a id="sym-880683"></a>

## UDMMaterialLayerObject::GetNextLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 80 · prototype

```
UDMMaterialLayerObject * UDMMaterialLayerObject::GetNextLayer(EDMMaterialPropertyType InUsingProperty,EDMMaterialLayerStage InSearchFor) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877166)

<a id="sym-880684"></a>

## UDMMaterialLayerObject::CanMoveLayerAbove

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 83 · prototype

```
bool UDMMaterialLayerObject::CanMoveLayerAbove(UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877183)

<a id="sym-880685"></a>

## UDMMaterialLayerObject::CanMoveLayerBelow

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 86 · prototype

```
bool UDMMaterialLayerObject::CanMoveLayerBelow(UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877184)

<a id="sym-880686"></a>

## UDMMaterialLayerObject::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 89 · prototype

```
UDMMaterialStage * UDMMaterialLayerObject::GetStage(EDMMaterialLayerStage InStageType=EDMMaterialLayerStage::All,bool bInCheckEnabled=false) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877175)

<a id="sym-880687"></a>

## UDMMaterialLayerObject::GetStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 92 · prototype

```
TArray<UDMMaterialStage * > UDMMaterialLayerObject::GetStages(EDMMaterialLayerStage InStageType=EDMMaterialLayerStage::All,bool bInCheckEnabled=false) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877176)

<a id="sym-880688"></a>

## UDMMaterialLayerObject::GetAllStages

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 94 · prototype

```
const TArray<TObjectPtr<UDMMaterialStage>> & UDMMaterialLayerObject::GetAllStages() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877177)

<a id="sym-880689"></a>

## UDMMaterialLayerObject::GetStageType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 97 · prototype

```
EDMMaterialLayerStage UDMMaterialLayerObject::GetStageType(const UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877155)

<a id="sym-880690"></a>

## UDMMaterialLayerObject::GetFirstValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 100 · prototype

```
UDMMaterialStage * UDMMaterialLayerObject::GetFirstValidStage(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877167)

<a id="sym-880691"></a>

## UDMMaterialLayerObject::GetLastValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 103 · prototype

```
UDMMaterialStage * UDMMaterialLayerObject::GetLastValidStage(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877168)

<a id="sym-880692"></a>

## UDMMaterialLayerObject::HasValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 106 · prototype

```
bool UDMMaterialLayerObject::HasValidStage(const UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877178)

<a id="sym-880693"></a>

## UDMMaterialLayerObject::HasValidStageOfType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 109 · prototype

```
bool UDMMaterialLayerObject::HasValidStageOfType(EDMMaterialLayerStage InStageScope=EDMMaterialLayerStage::All) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877179)

<a id="sym-880694"></a>

## UDMMaterialLayerObject::IsStageEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 112 · prototype

```
bool UDMMaterialLayerObject::IsStageEnabled(EDMMaterialLayerStage InStageScope=EDMMaterialLayerStage::All) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877182)

<a id="sym-880695"></a>

## UDMMaterialLayerObject::GetFirstEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 116 · prototype

```
UDMMaterialStage * UDMMaterialLayerObject::GetFirstEnabledStage(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877169)

Комментарий исходника

```
Checks for the first enabled and valid stage.
```

<a id="sym-880696"></a>

## UDMMaterialLayerObject::GetLastEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 120 · prototype

```
UDMMaterialStage * UDMMaterialLayerObject::GetLastEnabledStage(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877170)

Комментарий исходника

```
Checks for the last enabled and valid stage.
```

<a id="sym-880697"></a>

## UDMMaterialLayerObject::SetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 124 · prototype

```
bool UDMMaterialLayerObject::SetStage(EDMMaterialLayerStage InStageType,UDMMaterialStage * InStage)
```

[Разбор связанной реализации](symbols-0878.md#sym-877171)

Комментарий исходника

```
Replace the specified stage.
```

<a id="sym-880698"></a>

## UDMMaterialLayerObject::AreAllStagesValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 127 · prototype

```
bool UDMMaterialLayerObject::AreAllStagesValid(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877158)

<a id="sym-880699"></a>

## UDMMaterialLayerObject::AreAllStagesEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 131 · prototype

```
bool UDMMaterialLayerObject::AreAllStagesEnabled(EDMMaterialLayerStage InStageScope) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877159)

Комментарий исходника

```
Checks if both stages are enabled and valid
```

<a id="sym-880700"></a>

## UDMMaterialLayerObject::ForEachValidStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 134 · prototype

```
void UDMMaterialLayerObject::ForEachValidStage(EDMMaterialLayerStage InStageScope,FStageCallbackFunc InCallback) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877172)

Комментарий исходника

```
Iterate over all the valid stages, whether they are enabled or not.
```

<a id="sym-880701"></a>

## UDMMaterialLayerObject::ForEachEnabledStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 137 · prototype

```
void UDMMaterialLayerObject::ForEachEnabledStage(EDMMaterialLayerStage InStageScope,FStageCallbackFunc InCallback) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877173)

Комментарий исходника

```
Iterate over only the enabled stages.
```

<a id="sym-880702"></a>

## UDMMaterialLayerObject::GetEffectStack

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 140 · prototype

```
UDMMaterialEffectStack * UDMMaterialLayerObject::GetEffectStack() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877174)

<a id="sym-880703"></a>

## UDMMaterialLayerObject::SerializeToString

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 143 · prototype

```
FString UDMMaterialLayerObject::SerializeToString() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877185)

Комментарий исходника

```
Used for copy+pasting.
```

<a id="sym-880704"></a>

## UDMMaterialLayerObject::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 145 · prototype

```
void UDMMaterialLayerObject::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877186)

<a id="sym-880705"></a>

## UDMMaterialLayerObject::ApplyEffects

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 148 · prototype

```
bool UDMMaterialLayerObject::ApplyEffects(const TSharedRef<FDMMaterialBuildState> & InBuildState,const UDMMaterialStage * InStage,TArray<UMaterialExpression * > & InOutStageExpressions,int32 & InOutLastExpressionOutputChannel,int32 & InOutLastExpressionOutputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877187)

Комментарий исходника

```
Apply the effects from this layer's effect stack to the given expressions based on the type of stage.
```

<a id="sym-880706"></a>

## UDMMaterialLayerObject::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 152 · prototype

```
UDMMaterialComponent * UDMMaterialLayerObject::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877188)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880707"></a>

## UDMMaterialLayerObject::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 153 · prototype

```
FString UDMMaterialLayerObject::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877189)

<a id="sym-880708"></a>

## UDMMaterialLayerObject::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 154 · prototype

```
FText UDMMaterialLayerObject::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877190)

<a id="sym-880709"></a>

## UDMMaterialLayerObject::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 155 · prototype

```
void UDMMaterialLayerObject::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877191)

<a id="sym-880710"></a>

## UDMMaterialLayerObject::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 156 · prototype

```
void UDMMaterialLayerObject::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877192)

<a id="sym-880711"></a>

## UDMMaterialLayerObject::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 160 · prototype

```
bool UDMMaterialLayerObject::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877193)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880712"></a>

## UDMMaterialLayerObject::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 161 · prototype

```
void UDMMaterialLayerObject::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877194)

<a id="sym-880713"></a>

## UDMMaterialLayerObject::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 184 · prototype

```
UDMMaterialComponent * UDMMaterialLayerObject::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877195)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880714"></a>

## UDMMaterialLayerObject::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 185 · prototype

```
void UDMMaterialLayerObject::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877196)

<a id="sym-880715"></a>

## UDMMaterialLayerObject::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialLayer.h, строка 186 · prototype

```
void UDMMaterialLayerObject::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877197)

<a id="sym-880716"></a>

## UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 42 · prototype

```
UDMMaterialProperty * UDMMaterialProperty::CreateCustomMaterialPropertyDefaultSubobject(UDynamicMaterialModelEditorOnlyData * InModelEditorOnlyData,EDMMaterialPropertyType InMaterialProperty,const FName & InSubObjName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877202)

Комментарий исходника

```
Craetes a material property as a default subobject of the EditorOnlyData object.
@param InModelEditorOnlyData The parent EditorOnlyData object.
@param InMaterialProperty The property type of the material property.
@param InSubObjName The subobject name.
@return The newly created default subobject.
```

<a id="sym-880717"></a>

## UDMMaterialProperty::UDMMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 45 · prototype

```
UDMMaterialProperty::UDMMaterialProperty()
```

[Разбор связанной реализации](symbols-0878.md#sym-877199)

<a id="sym-880718"></a>

## UDMMaterialProperty::GetMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 48 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDMMaterialProperty::GetMaterialModelEditorOnlyData() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877203)

<a id="sym-880719"></a>

## UDMMaterialProperty::GetMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 51 · function

```
EDMMaterialPropertyType UDMMaterialProperty::GetMaterialProperty() const
```

AST · строки 51–51

```
51 Возвращает MaterialProperty
```

<a id="sym-880720"></a>

## UDMMaterialProperty::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 54 · function

```
bool UDMMaterialProperty::IsEnabled() const
```

AST · строки 54–54

```
54 Возвращает bEnabled
```

<a id="sym-880721"></a>

## UDMMaterialProperty::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 57 · prototype

```
void UDMMaterialProperty::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0878.md#sym-877204)

<a id="sym-880722"></a>

## UDMMaterialProperty::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 63 · prototype

```
FText UDMMaterialProperty::GetDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877205)

Комментарий исходника

```
The description of this property based on the EDMMaterialPropertyType enum.
```

<a id="sym-880723"></a>

## UDMMaterialProperty::IsMaterialPin

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 70 · prototype

```
bool UDMMaterialProperty::IsMaterialPin() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877206)

Комментарий исходника

```
Whether this property represents a material pin. Only materials properties with a pin will
be generated by default.
```

<a id="sym-880724"></a>

## UDMMaterialProperty::GetInputConnectorType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 76 · function

```
EDMValueType UDMMaterialProperty::GetInputConnectorType() const
```

AST · строки 76–76

```
76 Возвращает InputConnectorType
```

<a id="sym-880725"></a>

## UDMMaterialProperty::GetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 82 · function

```
const FDMMaterialStageConnection & UDMMaterialProperty::GetInputConnectionMap() const
```

Границы Ctags · строки 82–82

```
82 Возвращает InputConnectionMap
```

<a id="sym-880726"></a>

## UDMMaterialProperty::GetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 87 · function

```
FDMMaterialStageConnection & UDMMaterialProperty::GetInputConnectionMap()
```

Границы Ctags · строки 87–87

```
87 Возвращает InputConnectionMap
```

<a id="sym-880727"></a>

## UDMMaterialProperty::GetOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 94 · function

```
UMaterialFunctionInterface * UDMMaterialProperty::GetOutputProcessor() const
```

AST · строки 94–94

```
94 Возвращает OutputProcessor
```

<a id="sym-880728"></a>

## UDMMaterialProperty::SetOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 101 · prototype

```
void UDMMaterialProperty::SetOutputProcessor(UMaterialFunctionInterface * InFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877229)

Комментарий исходника

```
The output process is an optional material function which is applied in between the property and its inputs.
@param InFunction The new output processor.
```

<a id="sym-880729"></a>

## UDMMaterialProperty::IsValidForModel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 108 · prototype

```
bool UDMMaterialProperty::IsValidForModel(const UDynamicMaterialModelEditorOnlyData & InEditorOnlyData) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877230)

Комментарий исходника

```
Check whether the current model settings are valid for this property.
@param InMaterialModel The model with the settings.
@return True if it is valid.
```

<a id="sym-880730"></a>

## UDMMaterialProperty::ResetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 114 · prototype

```
void UDMMaterialProperty::ResetInputConnectionMap()
```

[Разбор связанной реализации](symbols-0878.md#sym-877207)

Комментарий исходника

```
Empty the connection map and recalculate the input types.
```

<a id="sym-880731"></a>

## UDMMaterialProperty::GetDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 121 · prototype

```
UMaterialExpression * UDMMaterialProperty::GetDefaultInput(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877208)

Комментарий исходника

```
Generates a default input node for this property if the layer stack is empty.
@param InBuildState The current build state.
@return The last in the chain of any expressions created (for direct connection to the property).
```

<a id="sym-880732"></a>

## UDMMaterialProperty::GetTextureSamplerType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 126 · prototype

```
TEnumAsByte<EMaterialSamplerType> UDMMaterialProperty::GetTextureSamplerType() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877209)

Комментарий исходника

```
@return The texture sample type to use for any texture samplers connected to this property.
```

<a id="sym-880733"></a>

## UDMMaterialProperty::OnSlotAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 132 · prototype

```
void UDMMaterialProperty::OnSlotAdded(UDMMaterialSlot * InSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877210)

Комментарий исходника

```
Triggered when a slot is added to this property. Should create useful, default layer stack.
@param InSlot The slot that was created.
```

<a id="sym-880734"></a>

## UDMMaterialProperty::AddDefaultBaseStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 137 · prototype

```
void UDMMaterialProperty::AddDefaultBaseStage(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0878.md#sym-877211)

Комментарий исходника

```
Adds the default base stage for a layer in this property.
```

<a id="sym-880735"></a>

## UDMMaterialProperty::AddDefaultMaskStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 142 · prototype

```
void UDMMaterialProperty::AddDefaultMaskStage(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0878.md#sym-877212)

Комментарий исходника

```
Adds the default mask stage for a layer in this property.
```

<a id="sym-880736"></a>

## UDMMaterialProperty::AddComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 150 · prototype

```
UDMMaterialComponent * UDMMaterialProperty::AddComponent(FName InName,UDMMaterialComponent * InComponent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877213)

Комментарий исходника

```
Adds a component to the component list. Sets component state to added.
@param InName The name of the component in the map.
@param InComponent The component to add.
@return The replaced component from the map.
```

<a id="sym-880737"></a>

## UDMMaterialProperty::HasComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 157 · prototype

```
bool UDMMaterialProperty::HasComponent(FName InName) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877214)

Комментарий исходника

```
Checks to see if a component with this name exists.
@param InName The name of the component.
@return True if it exists, even if it isn't valid.
```

<a id="sym-880738"></a>

## UDMMaterialProperty::GetComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 164 · prototype

```
UDMMaterialComponent * UDMMaterialProperty::GetComponent(FName InName) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877215)

Комментарий исходника

```
Fetches a component from the component list.
@param InName The name of the component.
@return The component in the map with that name.
```

<a id="sym-880739"></a>

## UDMMaterialProperty::GetTypedComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 167 · function

```
InClassName * UDMMaterialProperty::GetTypedComponent(FName InName) const
```

AST · строки 167–170

```
169 Возвращает Cast<InClassName>(GetComponent(InName))
```

<a id="sym-880740"></a>

## UDMMaterialProperty::RemoveComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 177 · prototype

```
UDMMaterialComponent * UDMMaterialProperty::RemoveComponent(FName InName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877216)

Комментарий исходника

```
Removes the component from the component list. Sets component state to removed.
@param InName The name of the component.
@return The removed component.
```

<a id="sym-880741"></a>

## UDMMaterialProperty::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 182 · prototype

```
void UDMMaterialProperty::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877217)

Комментарий исходника

```
Generates the base expressions for this slot.
```

<a id="sym-880742"></a>

## UDMMaterialProperty::GenerateOpacityExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 187 · prototype

```
void UDMMaterialProperty::GenerateOpacityExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState,UDMMaterialSlot * InFromSlot,EDMMaterialPropertyType InFromProperty,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877218)

Комментарий исходника

```
Adds expressions to opacity properties based on color channel.
```

<a id="sym-880743"></a>

## UDMMaterialProperty::AddAlphaMultiplier

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 193 · prototype

```
void UDMMaterialProperty::AddAlphaMultiplier(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877219)

Комментарий исходника

```
Adds the alpha multiplier.
```

<a id="sym-880744"></a>

## UDMMaterialProperty::AddOutputProcessor

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 198 · prototype

```
void UDMMaterialProperty::AddOutputProcessor(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877220)

Комментарий исходника

```
Adds the output processor to the end of the current expression chain.
```

<a id="sym-880745"></a>

## UDMMaterialProperty::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 203 · prototype

```
void UDMMaterialProperty::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877221)

Комментарий исходника

```
Adds nodes to the given material based on this property's generated expressions.
```

<a id="sym-880746"></a>

## UDMMaterialProperty::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 206 · prototype

```
void UDMMaterialProperty::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877224)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880747"></a>

## UDMMaterialProperty::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 207 · prototype

```
FString UDMMaterialProperty::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877201)

<a id="sym-880748"></a>

## UDMMaterialProperty::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 208 · prototype

```
void UDMMaterialProperty::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877225)

<a id="sym-880749"></a>

## UDMMaterialProperty::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 209 · prototype

```
void UDMMaterialProperty::PreEditChange(FProperty * InPropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0878.md#sym-877226)

<a id="sym-880750"></a>

## UDMMaterialProperty::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 210 · prototype

```
void UDMMaterialProperty::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877227)

<a id="sym-880751"></a>

## UDMMaterialProperty::LoadDeprecatedModelData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 213 · prototype

```
void UDMMaterialProperty::LoadDeprecatedModelData(UDMMaterialProperty * InOldProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877228)

<a id="sym-880752"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 216 · prototype

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,float InDefaultValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877235)

<a id="sym-880753"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 217 · prototype

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector2d & InDefaultValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877236)

<a id="sym-880754"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 218 · prototype

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector3d & InDefaultValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877237)

<a id="sym-880755"></a>

## UDMMaterialProperty::CreateConstant

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 219 · prototype

```
UMaterialExpression * UDMMaterialProperty::CreateConstant(const TSharedRef<FDMMaterialBuildState> & InBuildState,const FVector4d & InDefaultValue)
```

[Разбор связанной реализации](symbols-0878.md#sym-877238)

<a id="sym-880756"></a>

## UDMMaterialProperty::UDMMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 260 · prototype

```
UDMMaterialProperty::UDMMaterialProperty(EDMMaterialPropertyType InMaterialProperty,EDMValueType InInputConnectorType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877200)

<a id="sym-880757"></a>

## UDMMaterialProperty::OnOutputProcessorUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 266 · prototype

```
void UDMMaterialProperty::OnOutputProcessorUpdated()
```

[Разбор связанной реализации](symbols-0878.md#sym-877231)

Комментарий исходника

```
Triggered when the output process is updated either through PostEditChangeProperty or via the setter.
Will potentially reset the value to null if it is invalid.
```

<a id="sym-880758"></a>

## UDMMaterialProperty::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 269 · prototype

```
UDMMaterialComponent * UDMMaterialProperty::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877232)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880759"></a>

## UDMMaterialProperty::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 270 · prototype

```
void UDMMaterialProperty::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877233)

<a id="sym-880760"></a>

## UDMMaterialProperty::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialProperty.h, строка 271 · prototype

```
void UDMMaterialProperty::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877234)

<a id="sym-880761"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnMaterialSlotConnectorsUpdated,UDMMaterialSlot *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnMaterialSlotConnectorsUpdated,UDMMaterialSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-880762"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 21 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnMaterialSlotPropertiesUpdated,UDMMaterialSlot *)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnMaterialSlotPropertiesUpdated,UDMMaterialSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-880763"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FDMOnMaterialSlotLayersUpdated,UDMMaterialSlot *)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FDMOnMaterialSlotLayersUpdated,UDMMaterialSlot *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-880764"></a>

## UDMMaterialSlot::UDMMaterialSlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 38 · prototype

```
UDMMaterialSlot::UDMMaterialSlot()
```

[Разбор связанной реализации](symbols-0878.md#sym-877253)

<a id="sym-880765"></a>

## UDMMaterialSlot::GetMaterialModelEditorOnlyData

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 41 · prototype

```
UDynamicMaterialModelEditorOnlyData * UDMMaterialSlot::GetMaterialModelEditorOnlyData() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877254)

<a id="sym-880766"></a>

## UDMMaterialSlot::GetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 45 · function

```
int32 UDMMaterialSlot::GetIndex() const
```

AST · строки 45–45

```
45 Возвращает Index
```

<a id="sym-880767"></a>

## UDMMaterialSlot::SetIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 47 · function

```
void UDMMaterialSlot::SetIndex(int32 InNewIndex)
```

Выполняет присваивание Index из InNewIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в Index значение InNewIndex
```

<a id="sym-880768"></a>

## UDMMaterialSlot::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 50 · prototype

```
FText UDMMaterialSlot::GetDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877255)

<a id="sym-880769"></a>

## UDMMaterialSlot::GetOutputConnectorTypesForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 54 · prototype

```
const TArray<EDMValueType> & UDMMaterialSlot::GetOutputConnectorTypesForMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877257)

Комментарий исходника

```
Returns the output types for the last layer with the given material property.
```

<a id="sym-880770"></a>

## UDMMaterialSlot::GetAllOutputConnectorTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 58 · prototype

```
TSet<EDMValueType> UDMMaterialSlot::GetAllOutputConnectorTypes() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877258)

Комментарий исходника

```
Returns all possible output connector types.
```

<a id="sym-880771"></a>

## UDMMaterialSlot::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 61 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::GetLayer(int32 InLayerIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877256)

<a id="sym-880772"></a>

## UDMMaterialSlot::FindLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 64 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::FindLayer(const UDMMaterialStage * InBaseOrMask) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877243)

<a id="sym-880773"></a>

## UDMMaterialSlot::BP_GetLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 67 · prototype

```
TArray<UDMMaterialLayerObject * > UDMMaterialSlot::BP_GetLayers() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877245)

<a id="sym-880774"></a>

## UDMMaterialSlot::GetLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 69 · function

```
const TArray<TObjectPtr<UDMMaterialLayerObject>> & UDMMaterialSlot::GetLayers() const
```

Границы Ctags · строки 69–69

```
69 Возвращает LayerObjects
```

<a id="sym-880775"></a>

## UDMMaterialSlot::AddDefaultLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 73 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::AddDefaultLayer(EDMMaterialPropertyType InMaterialProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877259)

Комментарий исходника

```
Adds the default layer type for this slot based on the given material property.
```

<a id="sym-880776"></a>

## UDMMaterialSlot::AddLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 77 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::AddLayer(EDMMaterialPropertyType InMaterialProperty,UDMMaterialStage * InNewBase)
```

[Разбор связанной реализации](symbols-0878.md#sym-877260)

Комментарий исходника

```
Adds the default layer (with specified base) based on the given material property.
```

<a id="sym-880777"></a>

## UDMMaterialSlot::AddLayerWithMask

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 81 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::AddLayerWithMask(EDMMaterialPropertyType InMaterialProperty,UDMMaterialStage * InNewBase,UDMMaterialStage * InNewMask)
```

[Разбор связанной реализации](symbols-0878.md#sym-877261)

Комментарий исходника

```
Adds a new layer with the specified base and mask layers.
```

<a id="sym-880778"></a>

## UDMMaterialSlot::PasteLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 85 · prototype

```
bool UDMMaterialSlot::PasteLayer(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0878.md#sym-877262)

Комментарий исходника

```
Adds the specified layer to the end of the layer list.
```

<a id="sym-880779"></a>

## UDMMaterialSlot::CanRemoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 89 · prototype

```
bool UDMMaterialSlot::CanRemoveLayer(UDMMaterialLayerObject * InLayer) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877263)

Комментарий исходника

```
Can't be removed if it is the last remaining layer.
```

<a id="sym-880780"></a>

## UDMMaterialSlot::RemoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 93 · prototype

```
bool UDMMaterialSlot::RemoveLayer(UDMMaterialLayerObject * InLayer)
```

[Разбор связанной реализации](symbols-0878.md#sym-877264)

Комментарий исходника

```
Removes the layer, if possible.
```

<a id="sym-880781"></a>

## UDMMaterialSlot::MoveLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 96 · prototype

```
bool UDMMaterialSlot::MoveLayer(UDMMaterialLayerObject * InLayer,int32 InNewIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877239)

<a id="sym-880782"></a>

## UDMMaterialSlot::MoveLayerBefore

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 99 · prototype

```
bool UDMMaterialSlot::MoveLayerBefore(UDMMaterialLayerObject * InLayer,UDMMaterialLayerObject * InBeforeLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877241)

<a id="sym-880783"></a>

## UDMMaterialSlot::MoveLayerAfter

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 102 · prototype

```
bool UDMMaterialSlot::MoveLayerAfter(UDMMaterialLayerObject * InLayer,UDMMaterialLayerObject * InAfterLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877242)

<a id="sym-880784"></a>

## UDMMaterialSlot::GetLastLayerForMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 106 · prototype

```
UDMMaterialLayerObject * UDMMaterialSlot::GetLastLayerForMaterialProperty(EDMMaterialPropertyType InMaterialProperty) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877247)

Комментарий исходника

```
Useful for determining output types.
```

<a id="sym-880785"></a>

## UDMMaterialSlot::UpdateOutputConnectorTypes

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 108 · prototype

```
void UDMMaterialSlot::UpdateOutputConnectorTypes()
```

[Разбор связанной реализации](symbols-0878.md#sym-877251)

<a id="sym-880786"></a>

## UDMMaterialSlot::UpdateMaterialProperties

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 110 · prototype

```
void UDMMaterialSlot::UpdateMaterialProperties()
```

[Разбор связанной реализации](symbols-0878.md#sym-877252)

<a id="sym-880787"></a>

## UDMMaterialSlot::GetOnConnectorsUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 113 · function

```
FDMOnMaterialSlotConnectorsUpdated::RegistrationType & UDMMaterialSlot::GetOnConnectorsUpdateDelegate()
```

Границы Ctags · строки 113–113

```
113 Возвращает OnConnectorsUpdateDelegate
```

<a id="sym-880788"></a>

## UDMMaterialSlot::GetOnPropertiesUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 116 · function

```
FDMOnMaterialSlotPropertiesUpdated::RegistrationType & UDMMaterialSlot::GetOnPropertiesUpdateDelegate()
```

Границы Ctags · строки 116–116

```
116 Возвращает OnPropertiesUpdateDelegate
```

<a id="sym-880789"></a>

## UDMMaterialSlot::GetOnLayersUpdateDelegate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 119 · function

```
FDMOnMaterialSlotLayersUpdated::RegistrationType & UDMMaterialSlot::GetOnLayersUpdateDelegate()
```

Границы Ctags · строки 119–119

```
119 Возвращает OnLayersUpdateDelegate
```

<a id="sym-880790"></a>

## UDMMaterialSlot::OnPropertiesUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 122 · prototype

```
void UDMMaterialSlot::OnPropertiesUpdated()
```

[Разбор связанной реализации](symbols-0878.md#sym-877265)

Комментарий исходника

```
Calls OnPropertiesUpdateDelegate when the property for this slot is updated.
```

<a id="sym-880791"></a>

## UDMMaterialSlot::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 124 · prototype

```
void UDMMaterialSlot::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877266)

<a id="sym-880792"></a>

## UDMMaterialSlot::GetSlotsReferencedBy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 127 · function

```
const TMap<TWeakObjectPtr<UDMMaterialSlot>,int32> & UDMMaterialSlot::GetSlotsReferencedBy() const
```

Границы Ctags · строки 127–127

```
127 Возвращает SlotsReferencedBy
```

<a id="sym-880793"></a>

## UDMMaterialSlot::K2_GetSlotsReferencedBy

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 131 · prototype

```
TArray<UDMMaterialSlot * > UDMMaterialSlot::K2_GetSlotsReferencedBy() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877267)

Комментарий исходника

```
Returns an array of the slots referencing this slot.
```

<a id="sym-880794"></a>

## UDMMaterialSlot::ReferencedBySlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 134 · prototype

```
bool UDMMaterialSlot::ReferencedBySlot(UDMMaterialSlot * InOtherSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877268)

Комментарий исходника

```
Returns true if a new associated is created
```

<a id="sym-880795"></a>

## UDMMaterialSlot::UnreferencedBySlot

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 137 · prototype

```
bool UDMMaterialSlot::UnreferencedBySlot(UDMMaterialSlot * InOtherSlot)
```

[Разбор связанной реализации](symbols-0878.md#sym-877269)

Комментарий исходника

```
Returns true if all associations have been removed
```

<a id="sym-880796"></a>

## UDMMaterialSlot::SetLayerMaterialPropertyAndReplaceOthers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 141 · prototype

```
bool UDMMaterialSlot::SetLayerMaterialPropertyAndReplaceOthers(UDMMaterialLayerObject * InLayer,EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

[Разбор связанной реализации](symbols-0878.md#sym-877270)

Комментарий исходника

```
Sets the material property of the given layer and changes all other layers matching that property to a different one.
```

<a id="sym-880797"></a>

## UDMMaterialSlot::ChangeMaterialProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 146 · prototype

```
bool UDMMaterialSlot::ChangeMaterialProperty(EDMMaterialPropertyType InPropertyFrom,EDMMaterialPropertyType InPropertyTo)
```

[Разбор связанной реализации](symbols-0878.md#sym-877271)

Комментарий исходника

```
Changes the material property of all matching layers to another.
```

<a id="sym-880798"></a>

## UDMMaterialSlot::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 149 · prototype

```
void UDMMaterialSlot::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877248)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880799"></a>

## UDMMaterialSlot::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 150 · prototype

```
FString UDMMaterialSlot::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877272)

<a id="sym-880800"></a>

## UDMMaterialSlot::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 151 · function

```
UDMMaterialComponent * UDMMaterialSlot::GetParentComponent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 151–151

```
151 Возвращает nullptr
```

<a id="sym-880801"></a>

## UDMMaterialSlot::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 152 · prototype

```
void UDMMaterialSlot::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877274)

<a id="sym-880802"></a>

## UDMMaterialSlot::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 156 · prototype

```
bool UDMMaterialSlot::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877275)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880803"></a>

## UDMMaterialSlot::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 157 · prototype

```
void UDMMaterialSlot::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877276)

<a id="sym-880804"></a>

## UDMMaterialSlot::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 158 · prototype

```
void UDMMaterialSlot::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877277)

<a id="sym-880805"></a>

## UDMMaterialSlot::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 179 · prototype

```
void UDMMaterialSlot::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877249)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880806"></a>

## UDMMaterialSlot::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 180 · prototype

```
void UDMMaterialSlot::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877250)

<a id="sym-880807"></a>

## UDMMaterialSlot::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 181 · prototype

```
UDMMaterialComponent * UDMMaterialSlot::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877273)

<a id="sym-880808"></a>

## UDMMaterialSlot::ConvertDeprecatedLayers

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialSlot.h, строка 189 · prototype

```
void UDMMaterialSlot::ConvertDeprecatedLayers(TArray<FDMMaterialLayer> & InLayers)
```

[Разбор связанной реализации](symbols-0878.md#sym-877278)

<a id="sym-880809"></a>

## UDMMaterialStage::CreateMaterialStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 56 · prototype

```
UDMMaterialStage * UDMMaterialStage::CreateMaterialStage(UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877279)

<a id="sym-880810"></a>

## UDMMaterialStage::UDMMaterialStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 58 · prototype

```
UDMMaterialStage::UDMMaterialStage()
```

[Разбор связанной реализации](symbols-0878.md#sym-877280)

<a id="sym-880811"></a>

## UDMMaterialStage::GetLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 61 · prototype

```
UDMMaterialLayerObject * UDMMaterialStage::GetLayer() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877289)

<a id="sym-880812"></a>

## UDMMaterialStage::GetSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 64 · function

```
UDMMaterialStageSource * UDMMaterialStage::GetSource() const
```

AST · строки 64–64

```
64 Возвращает Source
```

<a id="sym-880813"></a>

## UDMMaterialStage::IsEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 67 · function

```
bool UDMMaterialStage::IsEnabled() const
```

AST · строки 67–67

```
67 Возвращает bEnabled
```

<a id="sym-880814"></a>

## UDMMaterialStage::SetEnabled

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 70 · prototype

```
bool UDMMaterialStage::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0878.md#sym-877290)

<a id="sym-880815"></a>

## UDMMaterialStage::CanChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 73 · function

```
bool UDMMaterialStage::CanChangeSource() const
```

AST · строки 73–73

```
73 Возвращает bCanChangeSource
```

<a id="sym-880816"></a>

## UDMMaterialStage::SetCanChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 76 · function

```
void UDMMaterialStage::SetCanChangeSource(bool bInCanChangeSource)
```

Выполняет присваивание bCanChangeSource из bInCanChangeSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в bCanChangeSource значение bInCanChangeSource
```

<a id="sym-880817"></a>

## UDMMaterialStage::SetSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 79 · prototype

```
void UDMMaterialStage::SetSource(UDMMaterialStageSource * InSource)
```

[Разбор связанной реализации](symbols-0878.md#sym-877291)

<a id="sym-880818"></a>

## UDMMaterialStage::GetInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 82 · function

```
const TArray<UDMMaterialStageInput * > & UDMMaterialStage::GetInputs() const
```

Границы Ctags · строки 82–82

```
82 Возвращает Inputs
```

<a id="sym-880819"></a>

## UDMMaterialStage::GetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 86 · function

```
const TArray<FDMMaterialStageConnection> & UDMMaterialStage::GetInputConnectionMap() const
```

Границы Ctags · строки 86–86

```
86 Возвращает InputConnectionMap
```

<a id="sym-880820"></a>

## UDMMaterialStage::GetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 88 · function

```
TArray<FDMMaterialStageConnection> & UDMMaterialStage::GetInputConnectionMap()
```

Границы Ctags · строки 88–88

```
88 Возвращает InputConnectionMap
```

<a id="sym-880821"></a>

## UDMMaterialStage::GetSourceType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 91 · prototype

```
EDMValueType UDMMaterialStage::GetSourceType(const FDMMaterialStageConnectorChannel & InChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877294)

<a id="sym-880822"></a>

## UDMMaterialStage::IsInputMapped

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 95 · prototype

```
bool UDMMaterialStage::IsInputMapped(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877295)

Комментарий исходника

```
Returns true if the given source's input is mapped to an input (or the previous stage).
```

<a id="sym-880823"></a>

## UDMMaterialStage::IsCompatibleWithPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 103 · prototype

```
bool UDMMaterialStage::IsCompatibleWithPreviousStage(const UDMMaterialStage * InPreviousStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877312)

Комментарий исходника

```
Returns true if the output of the previous stage can connect to this stage.
It is now up to the user to sort this particular problem out because it would do more harm than good
to force correctness in "transition states" while the user is changing settings.
```

<a id="sym-880824"></a>

## UDMMaterialStage::IsCompatibleWithNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 107 · prototype

```
bool UDMMaterialStage::IsCompatibleWithNextStage(const UDMMaterialStage * InNextStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877313)

Комментарий исходника

```
@see IsCompatibleWithPreviousStage
```

<a id="sym-880825"></a>

## UDMMaterialStage::AddInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 110 · prototype

```
void UDMMaterialStage::AddInput(UDMMaterialStageInput * InNewInput)
```

[Разбор связанной реализации](symbols-0878.md#sym-877314)

<a id="sym-880826"></a>

## UDMMaterialStage::RemoveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 113 · prototype

```
void UDMMaterialStage::RemoveInput(UDMMaterialStageInput * InInput)
```

[Разбор связанной реализации](symbols-0878.md#sym-877315)

<a id="sym-880827"></a>

## UDMMaterialStage::RemoveAllInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 116 · prototype

```
void UDMMaterialStage::RemoveAllInputs()
```

[Разбор связанной реализации](symbols-0878.md#sym-877316)

<a id="sym-880828"></a>

## UDMMaterialStage::InputUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 119 · prototype

```
void UDMMaterialStage::InputUpdated(UDMMaterialStageInput * InInput,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877297)

Комментарий исходника

```
Called when one of the inputs triggers it's Update event.
```

<a id="sym-880829"></a>

## UDMMaterialStage::ResetInputConnectionMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 123 · prototype

```
void UDMMaterialStage::ResetInputConnectionMap()
```

[Разбор связанной реализации](symbols-0878.md#sym-877298)

Комментарий исходника

```
Verifies the entire input connection map.
```

<a id="sym-880830"></a>

## UDMMaterialStage::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 125 · prototype

```
void UDMMaterialStage::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877299)

<a id="sym-880831"></a>

## UDMMaterialStage::GetPreviousStagesPropertyMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 128 · prototype

```
TMap<EDMMaterialPropertyType,UDMMaterialLayerObject * > UDMMaterialStage::GetPreviousStagesPropertyMap()
```

[Разбор связанной реализации](symbols-0878.md#sym-877300)

Комментарий исходника

```
Get the last layer for each property type from the previous stages.
```

<a id="sym-880832"></a>

## UDMMaterialStage::GetPropertyMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 131 · prototype

```
TMap<EDMMaterialPropertyType,UDMMaterialLayerObject * > UDMMaterialStage::GetPropertyMap()
```

[Разбор связанной реализации](symbols-0878.md#sym-877301)

Комментарий исходника

```
Get the last layer for each property type from all stages.
```

<a id="sym-880833"></a>

## UDMMaterialStage::ChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 136 · function

```
UDMMaterialStageSource * UDMMaterialStage::ChangeSource(TSubclassOf<UDMMaterialStageSource> InSourceClass)
```

Возвращает результат ChangeSource с аргументами InSourceClass, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает ChangeSource(InSourceClass, nullptr)
```

<a id="sym-880834"></a>

## UDMMaterialStage::ChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 141 · prototype

```
UDMMaterialStageSource * UDMMaterialStage::ChangeSource(TSubclassOf<UDMMaterialStageSource> InSourceClass,FSourceInitFunctionPtr InPreInit)
```

[Разбор связанной реализации](symbols-0878.md#sym-877311)

<a id="sym-880835"></a>

## UDMMaterialStage::ChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 145 · function

```
InSourceClass * UDMMaterialStage::ChangeSource(FSourceInitFunctionPtr InPreInit=nullptr)
```

AST · строки 145–148

```
147 Возвращает Cast<InSourceClass>(ChangeSource(InSourceClass::StaticClass(), InPreInit))
```

<a id="sym-880836"></a>

## UDMMaterialStage::ChangeSource

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 151 · function

```
InSourceClass * UDMMaterialStage::ChangeSource(TSubclassOf<UDMMaterialStageSource> InSourceSubclass,FSourceInitFunctionPtr InPreInit=nullptr)
```

AST · строки 151–154

```
153 Возвращает Cast<InSourceClass>(ChangeSource(InSourceSubclass, InPreInit))
```

<a id="sym-880837"></a>

## UDMMaterialStage::ChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 159 · function

```
UDMMaterialStageInput * UDMMaterialStage::ChangeInput(TSubclassOf<UDMMaterialStageInput> InInputClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel)
```

Возвращает результат ChangeInput с аргументами InInputClass, InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–163

```
162 Возвращает ChangeInput(InInputClass, InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, nullptr)
```

<a id="sym-880838"></a>

## UDMMaterialStage::ChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 173 · prototype

```
UDMMaterialStageInput * UDMMaterialStage::ChangeInput(TSubclassOf<UDMMaterialStageInput> InInputClass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,FInputInitFunctionPtr InPreInit)
```

[Разбор связанной реализации](symbols-0878.md#sym-877303)

Комментарий исходника

```
Creates a new input value and maps it to a specific source input.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InOutputIdx The output index of the new input.
@param InOutputChannel The channel of the output to connect.
@param InPreInit Called on the new input before initialisation.
```

<a id="sym-880839"></a>

## UDMMaterialStage::ChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 177 · function

```
InInputClass * UDMMaterialStage::ChangeInput(int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,FInputInitFunctionPtr InPreInit=nullptr)
```

AST · строки 177–182

```
180 Возвращает Cast<InInputClass>(ChangeInput(InInputClass::StaticClass(), InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, InPreInit))
```

<a id="sym-880840"></a>

## UDMMaterialStage::ChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 185 · function

```
InInputClass * UDMMaterialStage::ChangeInput(TSubclassOf<UDMMaterialStageInput> InInputSubclass,int32 InInputIdx,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,FInputInitFunctionPtr InPreInit=nullptr)
```

AST · строки 185–190

```
188 Возвращает Cast<InInputClass>(ChangeInput(InInputSubclass, InInputIdx, InInputChannel, InOutputIdx, InOutputChannel, InPreInit))
```

<a id="sym-880841"></a>

## UDMMaterialStage::ChangeInput_PreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 194 · prototype

```
UDMMaterialStageSource * UDMMaterialStage::ChangeInput_PreviousStage(int32 InInputIdx,int32 InInputChannel,EDMMaterialPropertyType InPreviousStageProperty,int32 InOutputIdx,int32 InOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877304)

Комментарий исходника

```
Changes the input of the given input index to the output of the previous stage with the given material property.
```

<a id="sym-880842"></a>

## UDMMaterialStage::RemoveUnusedInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 198 · prototype

```
void UDMMaterialStage::RemoveUnusedInputs()
```

[Разбор связанной реализации](symbols-0878.md#sym-877302)

<a id="sym-880843"></a>

## UDMMaterialStage::VerifyAllInputMaps

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 202 · prototype

```
bool UDMMaterialStage::VerifyAllInputMaps()
```

[Разбор связанной реализации](symbols-0878.md#sym-877309)

Комментарий исходника

```
Returns true if any changes were made
```

<a id="sym-880844"></a>

## UDMMaterialStage::VerifyInputMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 206 · prototype

```
bool UDMMaterialStage::VerifyInputMap(int32 InInputIdx)
```

[Разбор связанной реализации](symbols-0878.md#sym-877310)

Комментарий исходника

```
Returns true if any changes were made
```

<a id="sym-880845"></a>

## UDMMaterialStage::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 209 · prototype

```
void UDMMaterialStage::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877319)

<a id="sym-880846"></a>

## UDMMaterialStage::FindInputChannel

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 211 · prototype

```
const FDMMaterialStageConnectorChannel * UDMMaterialStage::FindInputChannel(UDMMaterialStageInput * InStageInput)
```

[Разбор связанной реализации](symbols-0878.md#sym-877317)

<a id="sym-880847"></a>

## UDMMaterialStage::UpdateInputMap

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 221 · prototype

```
void UDMMaterialStage::UpdateInputMap(int32 InInputIdx,int32 InSourceIndex,int32 InInputChannel,int32 InOutputIdx,int32 InOutputChannel,EDMMaterialPropertyType InStageProperty)
```

[Разбор связанной реализации](symbols-0878.md#sym-877305)

Комментарий исходника

```
Changes the input mapping.
@param InInputIdx Index of the source input.
@param InInputChannel The channel of the input that the input connects to.
@param InOutputIdx The output index of the new input.
@param InOutputChannel The channel of the output to connect.
@param InStageProperty The property for previous stage connections.
```

<a id="sym-880848"></a>

## UDMMaterialStage::FindIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 226 · prototype

```
int32 UDMMaterialStage::FindIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877306)

Комментарий исходника

```
Returns the index of this stage in the layer.
```

<a id="sym-880849"></a>

## UDMMaterialStage::GetPreviousStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 229 · prototype

```
UDMMaterialStage * UDMMaterialStage::GetPreviousStage() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877307)

<a id="sym-880850"></a>

## UDMMaterialStage::GetNextStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 232 · prototype

```
UDMMaterialStage * UDMMaterialStage::GetNextStage() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877308)

<a id="sym-880851"></a>

## UDMMaterialStage::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 235 · prototype

```
FText UDMMaterialStage::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877292)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880852"></a>

## UDMMaterialStage::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 236 · prototype

```
FSlateIcon UDMMaterialStage::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877293)

<a id="sym-880853"></a>

## UDMMaterialStage::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 237 · prototype

```
void UDMMaterialStage::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877296)

<a id="sym-880854"></a>

## UDMMaterialStage::GetComponentPathComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 238 · prototype

```
FString UDMMaterialStage::GetComponentPathComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877286)

<a id="sym-880855"></a>

## UDMMaterialStage::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 239 · prototype

```
UDMMaterialComponent * UDMMaterialStage::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877283)

<a id="sym-880856"></a>

## UDMMaterialStage::PostEditorDuplicate

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 240 · prototype

```
void UDMMaterialStage::PostEditorDuplicate(UDynamicMaterialModel * InMaterialModel,UDMMaterialComponent * InParent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877284)

<a id="sym-880857"></a>

## UDMMaterialStage::Modify

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 244 · prototype

```
bool UDMMaterialStage::Modify(bool bInAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-0878.md#sym-877285)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880858"></a>

## UDMMaterialStage::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 245 · prototype

```
void UDMMaterialStage::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877318)

<a id="sym-880859"></a>

## UDMMaterialStage::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 266 · prototype

```
void UDMMaterialStage::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877281)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880860"></a>

## UDMMaterialStage::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 267 · prototype

```
void UDMMaterialStage::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877282)

<a id="sym-880861"></a>

## UDMMaterialStage::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 268 · prototype

```
void UDMMaterialStage::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877287)

<a id="sym-880862"></a>

## UDMMaterialStage::GetSubComponentByPath

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStage.h, строка 269 · prototype

```
UDMMaterialComponent * UDMMaterialStage::GetSubComponentByPath(FDMComponentPath & InPath,const FDMComponentPathSegment & InPathSegment) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877288)

<a id="sym-880863"></a>

## UDMMaterialStageBlend::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 35 · prototype

```
UDMMaterialStage * UDMMaterialStageBlend::CreateStage(TSubclassOf<UDMMaterialStageBlend> InMaterialStageBlendClass,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877332)

<a id="sym-880864"></a>

## UDMMaterialStageBlend::GetAvailableBlends

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 37 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageBlend::GetAvailableBlends()
```

[Разбор связанной реализации](symbols-0878.md#sym-877333)

<a id="sym-880865"></a>

## UDMMaterialStageBlend::UDMMaterialStageBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 39 · prototype

```
UDMMaterialStageBlend::UDMMaterialStageBlend()
```

[Разбор связанной реализации](symbols-0878.md#sym-877320)

<a id="sym-880866"></a>

## UDMMaterialStageBlend::GetInputAlpha

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 41 · prototype

```
UDMMaterialValueFloat1 * UDMMaterialStageBlend::GetInputAlpha() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877353)

<a id="sym-880867"></a>

## UDMMaterialStageBlend::GetInputB

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 42 · prototype

```
UDMMaterialStageInput * UDMMaterialStageBlend::GetInputB() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877354)

<a id="sym-880868"></a>

## UDMMaterialStageBlend::GetBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 45 · prototype

```
EAvaColorChannel UDMMaterialStageBlend::GetBaseChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877323)

<a id="sym-880869"></a>

## UDMMaterialStageBlend::SetBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 48 · prototype

```
void UDMMaterialStageBlend::SetBaseChannelOverride(EAvaColorChannel InMaskChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877324)

<a id="sym-880870"></a>

## UDMMaterialStageBlend::GetBlendDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 51 · prototype

```
const FText & UDMMaterialStageBlend::GetBlendDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877325)

<a id="sym-880871"></a>

## UDMMaterialStageBlend::CreateBlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 54 · prototype

```
void UDMMaterialStageBlend::CreateBlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel)
```

[Разбор связанной реализации](symbols-0881.md#sym-880899)

<a id="sym-880872"></a>

## UDMMaterialStageBlend::BlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 62 · prototype

```
void UDMMaterialStageBlend::BlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877326)

Комментарий исходника

```
When building the opacity (mask) base input, combines the previous layer's alpha output with this ones.
```

<a id="sym-880873"></a>

## UDMMaterialStageBlend::GetOpacityValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 67 · prototype

```
UDMMaterialStageInputValue * UDMMaterialStageBlend::GetOpacityValue(UDMMaterialStage * InStage) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877327)

<a id="sym-880874"></a>

## UDMMaterialStageBlend::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 70 · prototype

```
bool UDMMaterialStageBlend::CanInputAcceptType(int32 InputIndex,EDMValueType ValueType) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877335)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-880875"></a>

## UDMMaterialStageBlend::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 71 · prototype

```
void UDMMaterialStageBlend::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877343)

<a id="sym-880876"></a>

## UDMMaterialStageBlend::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 72 · prototype

```
bool UDMMaterialStageBlend::CanChangeInput(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877344)

<a id="sym-880877"></a>

## UDMMaterialStageBlend::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 73 · prototype

```
bool UDMMaterialStageBlend::CanChangeInputType(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877345)

<a id="sym-880878"></a>

## UDMMaterialStageBlend::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 74 · prototype

```
bool UDMMaterialStageBlend::IsInputVisible(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877346)

<a id="sym-880879"></a>

## UDMMaterialStageBlend::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 75 · prototype

```
int32 UDMMaterialStageBlend::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877347)

<a id="sym-880880"></a>

## UDMMaterialStageBlend::OnPostInputAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 77 · prototype

```
void UDMMaterialStageBlend::OnPostInputAdded(int32 InInputIdx)
```

[Разбор связанной реализации](symbols-0878.md#sym-877348)

<a id="sym-880881"></a>

## UDMMaterialStageBlend::GetStageDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 81 · prototype

```
FText UDMMaterialStageBlend::GetStageDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877349)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880882"></a>

## UDMMaterialStageBlend::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 82 · prototype

```
bool UDMMaterialStageBlend::SupportsLayerMaskTextureUVLink() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877350)

<a id="sym-880883"></a>

## UDMMaterialStageBlend::GetLayerMaskLinkTextureUVInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 83 · prototype

```
FDMExpressionInput UDMMaterialStageBlend::GetLayerMaskLinkTextureUVInputExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877351)

<a id="sym-880884"></a>

## UDMMaterialStageBlend::GetMaskAlphaBlendNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 84 · prototype

```
void UDMMaterialStageBlend::GetMaskAlphaBlendNode(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877336)

<a id="sym-880885"></a>

## UDMMaterialStageBlend::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 86 · prototype

```
bool UDMMaterialStageBlend::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877337)

<a id="sym-880886"></a>

## UDMMaterialStageBlend::GetComponentIcon

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 91 · prototype

```
FSlateIcon UDMMaterialStageBlend::GetComponentIcon() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877338)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880887"></a>

## UDMMaterialStageBlend::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 92 · prototype

```
void UDMMaterialStageBlend::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877339)

<a id="sym-880888"></a>

## UDMMaterialStageBlend::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 96 · prototype

```
void UDMMaterialStageBlend::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877340)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880889"></a>

## UDMMaterialStageBlend::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 97 · prototype

```
void UDMMaterialStageBlend::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877341)

<a id="sym-880890"></a>

## UDMMaterialStageBlend::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 101 · prototype

```
void UDMMaterialStageBlend::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0878.md#sym-877342)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-880891"></a>

## UDMMaterialStageBlend::GenerateBlendList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 107 · prototype

```
void UDMMaterialStageBlend::GenerateBlendList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877334)

<a id="sym-880892"></a>

## UDMMaterialStageBlend::UDMMaterialStageBlend

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 118 · prototype

```
UDMMaterialStageBlend::UDMMaterialStageBlend(const FText & InName,const FText & InDescription)
```

[Разбор связанной реализации](symbols-0878.md#sym-877321)

<a id="sym-880893"></a>

## UDMMaterialStageBlend::CanUseBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 121 · prototype

```
bool UDMMaterialStageBlend::CanUseBaseChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877322)

Комментарий исходника

```
Returns true if there are any outputs on the base input that have more than 1 channel.
```

<a id="sym-880894"></a>

## UDMMaterialStageBlend::GetDefaultBaseChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 124 · prototype

```
int32 UDMMaterialStageBlend::GetDefaultBaseChannelOverrideOutputIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877328)

Комментарий исходника

```
Returns the first output on the base input that has more than 1 channel.
```

<a id="sym-880895"></a>

## UDMMaterialStageBlend::IsValidBaseChannelOverrideOutputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 127 · prototype

```
bool UDMMaterialStageBlend::IsValidBaseChannelOverrideOutputIndex(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877329)

Комментарий исходника

```
Returns true if the given base output supports more than 1 channel.
```

<a id="sym-880896"></a>

## UDMMaterialStageBlend::PullBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 130 · prototype

```
void UDMMaterialStageBlend::PullBaseChannelOverride() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877330)

Комментарий исходника

```
Reads the current output setting from the input map.
```

<a id="sym-880897"></a>

## UDMMaterialStageBlend::PushBaseChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 133 · prototype

```
void UDMMaterialStageBlend::PushBaseChannelOverride()
```

[Разбор связанной реализации](symbols-0878.md#sym-877331)

Комментарий исходника

```
Takes the override setting and applies it to the input map.
```

<a id="sym-880898"></a>

## UDMMaterialStageBlend::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 136 · prototype

```
void UDMMaterialStageBlend::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877352)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-880899"></a>

## UDMMaterialStageBlend::CreateBlendOpacityLayer

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlend.h, строка 141 · function

```
void UDMMaterialStageBlend::CreateBlendOpacityLayer(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InBaseLayerOpacityExpression,int32 InBaseOutputIndex,int32 InBaseOutputChannel,UMaterialExpression * InMyLayerOpacityExpression,int32 InMyOutputIndex,int32 InMyOutputChannel,TArray<UMaterialExpression * > & OutAddedExpressions,int32 & OutOutputIndex,int32 & OutOutputChannel)
```

AST · строки 141–180

```
146 Объявляет — InNodeType* Operator = InBuildState->GetBuildUtils().CreateExpression<InNodeType>(UE_DM_NodeComment_Default);
147 Вызывает check(Operator)
149 Записывает в Operator->A.Expression значение InBaseLayerOpacityExpression
150 Записывает в Operator->A.OutputIndex значение InBaseOutputIndex
151 Записывает в Operator->A.Mask значение 0
153 Если (InBaseOutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
155   Записывает в Operator->A.Mask значение 1
156   Записывает в Operator->A.MaskR значение !!(InBaseOutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
157   Записывает в Operator->A.MaskG значение !!(InBaseOutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
158   Записывает в Operator->A.MaskB значение !!(InBaseOutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
159   Записывает в Operator->A.MaskA значение !!(InBaseOutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
162 Записывает в Operator->B.Expression значение InMyLayerOpacityExpression
163 Записывает в Operator->B.OutputIndex значение InMyOutputIndex
164 Записывает в Operator->B.Mask значение 0
166 Если (InMyOutputChannel != FDMMaterialStageConnectorChannel::WHOLE_CHANNEL)
168   Записывает в Operator->B.Mask значение 1
169   Записывает в Operator->B.MaskR значение !!(InMyOutputChannel & FDMMaterialStageConnectorChannel::FIRST_CHANNEL)
170   Записывает в Operator->B.MaskG значение !!(InMyOutputChannel & FDMMaterialStageConnectorChannel::SECOND_CHANNEL)
171   Записывает в Operator->B.MaskB значение !!(InMyOutputChannel & FDMMaterialStageConnectorChannel::THIRD_CHANNEL)
172   Записывает в Operator->B.MaskA значение !!(InMyOutputChannel & FDMMaterialStageConnectorChannel::FOURTH_CHANNEL)
175 Вызывает OutAddedExpressions.Add(Operator)
178 Записывает в OutOutputIndex значение 0
179 Записывает в OutOutputChannel значение FDMMaterialStageConnectorChannel::WHOLE_CHANNEL
```

<a id="sym-880900"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlendFunction.h, строка 19 · prototype

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877355)

<a id="sym-880901"></a>

## UDMMaterialStageBlendFunction::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlendFunction.h, строка 22 · prototype

```
void UDMMaterialStageBlendFunction::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InInputIdx,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877359)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-880902"></a>

## UDMMaterialStageBlendFunction::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlendFunction.h, строка 27 · prototype

```
void UDMMaterialStageBlendFunction::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877358)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880903"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlendFunction.h, строка 34 · prototype

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction(const FText & InName,const FText & InDescription,UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877356)

<a id="sym-880904"></a>

## UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageBlendFunction.h, строка 37 · prototype

```
UDMMaterialStageBlendFunction::UDMMaterialStageBlendFunction(const FText & InName,const FText & InDescription,const FName & InFunctionName,const FString & InFunctionPath)
```

[Разбор связанной реализации](symbols-0878.md#sym-877357)

Комментарий исходника

```
Loads the function asset.
```

<a id="sym-880905"></a>

## UDMMaterialStageExpression::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 43 · prototype

```
UDMMaterialStage * UDMMaterialStageExpression::CreateStage(TSubclassOf<UDMMaterialStageExpression> InMaterialStageExpressionClass,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877360)

<a id="sym-880906"></a>

## UDMMaterialStageExpression::FindClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 47 · prototype

```
TSubclassOf<UMaterialExpression> UDMMaterialStageExpression::FindClass(FString InClassName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877361)

Комментарий исходника

```
Some expressions are either exported or not at random. Use this to find ones that aren't.
```

<a id="sym-880907"></a>

## UDMMaterialStageExpression::UDMMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 49 · prototype

```
UDMMaterialStageExpression::UDMMaterialStageExpression()
```

[Разбор связанной реализации](symbols-0878.md#sym-877365)

<a id="sym-880908"></a>

## UDMMaterialStageExpression::GetAvailableSourceExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 51 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageExpression::GetAvailableSourceExpressions()
```

[Разбор связанной реализации](symbols-0878.md#sym-877362)

<a id="sym-880909"></a>

## UDMMaterialStageExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 54 · prototype

```
UDMMaterialStageExpression * UDMMaterialStageExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageExpression> InExpressionClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877363)

<a id="sym-880910"></a>

## UDMMaterialStageExpression::ChangeStageSource_Expression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 58 · function

```
UDMMaterialStageExpression * UDMMaterialStageExpression::ChangeStageSource_Expression(UDMMaterialStage * InStage)
```

AST · строки 58–61

```
60 Возвращает ChangeStageSource_Expression(InStage, InExpressionClass::StaticClass())
```

<a id="sym-880911"></a>

## UDMMaterialStageExpression::GetMaterialExpressionClass

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 64 · function

```
TSubclassOf<UMaterialExpression> UDMMaterialStageExpression::GetMaterialExpressionClass() const
```

AST · строки 64–64

```
64 Возвращает MaterialExpressionClass
```

<a id="sym-880912"></a>

## UDMMaterialStageExpression::GetMenus

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 67 · function

```
const TArray<EDMExpressionMenu> & UDMMaterialStageExpression::GetMenus() const
```

Границы Ctags · строки 67–67

```
67 Возвращает Menus
```

<a id="sym-880913"></a>

## UDMMaterialStageExpression::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 70 · prototype

```
void UDMMaterialStageExpression::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877367)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880914"></a>

## UDMMaterialStageExpression::GenerateExpressionList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 76 · prototype

```
void UDMMaterialStageExpression::GenerateExpressionList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877364)

<a id="sym-880915"></a>

## UDMMaterialStageExpression::UDMMaterialStageExpression

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageExpression.h, строка 84 · prototype

```
UDMMaterialStageExpression::UDMMaterialStageExpression(const FText & InName,TSubclassOf<UMaterialExpression> InClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877366)

<a id="sym-880916"></a>

## UDMMaterialStageFunction::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 22 · prototype

```
UDMMaterialStage * UDMMaterialStageFunction::CreateStage(UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877368)

<a id="sym-880917"></a>

## UDMMaterialStageFunction::ChangeStageSource_Function

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 25 · prototype

```
UDMMaterialStageFunction * UDMMaterialStageFunction::ChangeStageSource_Function(UDMMaterialStage * InStage,UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877369)

<a id="sym-880918"></a>

## UDMMaterialStageFunction::GetNoOpFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 28 · prototype

```
UMaterialFunctionInterface * UDMMaterialStageFunction::GetNoOpFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877371)

<a id="sym-880919"></a>

## UDMMaterialStageFunction::UDMMaterialStageFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 30 · prototype

```
UDMMaterialStageFunction::UDMMaterialStageFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877384)

<a id="sym-880920"></a>

## UDMMaterialStageFunction::GetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 33 · function

```
UMaterialFunctionInterface * UDMMaterialStageFunction::GetMaterialFunction() const
```

Возвращает результат MaterialFunction.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает MaterialFunction.Get()
```

<a id="sym-880921"></a>

## UDMMaterialStageFunction::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 36 · prototype

```
void UDMMaterialStageFunction::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877372)

<a id="sym-880922"></a>

## UDMMaterialStageFunction::GetInputValue

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 39 · prototype

```
UDMMaterialValue * UDMMaterialStageFunction::GetInputValue(int32 InIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877373)

<a id="sym-880923"></a>

## UDMMaterialStageFunction::GetInputValues

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 42 · prototype

```
TArray<UDMMaterialValue * > UDMMaterialStageFunction::GetInputValues() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877374)

<a id="sym-880924"></a>

## UDMMaterialStageFunction::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 45 · prototype

```
void UDMMaterialStageFunction::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877375)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-880925"></a>

## UDMMaterialStageFunction::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 46 · prototype

```
bool UDMMaterialStageFunction::CanChangeInput(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877376)

<a id="sym-880926"></a>

## UDMMaterialStageFunction::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 47 · prototype

```
bool UDMMaterialStageFunction::CanChangeInputType(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877377)

<a id="sym-880927"></a>

## UDMMaterialStageFunction::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 48 · prototype

```
bool UDMMaterialStageFunction::IsInputVisible(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877378)

<a id="sym-880928"></a>

## UDMMaterialStageFunction::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 52 · prototype

```
void UDMMaterialStageFunction::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877379)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880929"></a>

## UDMMaterialStageFunction::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 56 · prototype

```
FText UDMMaterialStageFunction::GetComponentDescription() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877380)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880930"></a>

## UDMMaterialStageFunction::PreEditChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 60 · prototype

```
void UDMMaterialStageFunction::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0878.md#sym-877381)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880931"></a>

## UDMMaterialStageFunction::PostEditChangeProperty

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 61 · prototype

```
void UDMMaterialStageFunction::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0878.md#sym-877382)

<a id="sym-880932"></a>

## UDMMaterialStageFunction::PostLoad

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 62 · prototype

```
void UDMMaterialStageFunction::PostLoad()
```

[Разбор связанной реализации](symbols-0878.md#sym-877383)

<a id="sym-880933"></a>

## UDMMaterialStageFunction::OnMaterialFunctionChanged

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 73 · prototype

```
void UDMMaterialStageFunction::OnMaterialFunctionChanged()
```

[Разбор связанной реализации](symbols-0878.md#sym-877385)

<a id="sym-880934"></a>

## UDMMaterialStageFunction::InitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 75 · prototype

```
void UDMMaterialStageFunction::InitFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877387)

<a id="sym-880935"></a>

## UDMMaterialStageFunction::DeinitFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 77 · prototype

```
void UDMMaterialStageFunction::DeinitFunction()
```

[Разбор связанной реализации](symbols-0878.md#sym-877388)

<a id="sym-880936"></a>

## UDMMaterialStageFunction::NeedsFunctionInit

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 79 · prototype

```
bool UDMMaterialStageFunction::NeedsFunctionInit() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877386)

<a id="sym-880937"></a>

## UDMMaterialStageFunction::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 82 · prototype

```
void UDMMaterialStageFunction::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877389)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880938"></a>

## UDMMaterialStageFunction::OnComponentRemoved

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageFunction.h, строка 83 · prototype

```
void UDMMaterialStageFunction::OnComponentRemoved()
```

[Разбор связанной реализации](symbols-0878.md#sym-877390)

<a id="sym-880939"></a>

## UDMMaterialStageGradient::CreateStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 32 · prototype

```
UDMMaterialStage * UDMMaterialStageGradient::CreateStage(TSubclassOf<UDMMaterialStageGradient> InMaterialStageGradientClass,UDMMaterialLayerObject * InLayer=nullptr)
```

[Разбор связанной реализации](symbols-0878.md#sym-877394)

<a id="sym-880940"></a>

## UDMMaterialStageGradient::GetAvailableGradients

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 34 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageGradient::GetAvailableGradients()
```

[Разбор связанной реализации](symbols-0878.md#sym-877395)

<a id="sym-880941"></a>

## UDMMaterialStageGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 37 · prototype

```
UDMMaterialStageGradient * UDMMaterialStageGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage,TSubclassOf<UDMMaterialStageGradient> InGradientClass)
```

[Разбор связанной реализации](symbols-0878.md#sym-877396)

<a id="sym-880942"></a>

## UDMMaterialStageGradient::ChangeStageSource_Gradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 41 · function

```
UDMMaterialStageGradient * UDMMaterialStageGradient::ChangeStageSource_Gradient(UDMMaterialStage * InStage)
```

AST · строки 41–44

```
43 Возвращает ChangeStageSource_Gradient(InStage, InGradientClass::StaticClass())
```

<a id="sym-880943"></a>

## UDMMaterialStageGradient::UDMMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 46 · prototype

```
UDMMaterialStageGradient::UDMMaterialStageGradient()
```

[Разбор связанной реализации](symbols-0878.md#sym-877391)

<a id="sym-880944"></a>

## UDMMaterialStageGradient::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 49 · prototype

```
bool UDMMaterialStageGradient::CanChangeInputType(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877397)

Комментарий исходника

```
~ Begin UDMMaterialStageThroughput
```

<a id="sym-880945"></a>

## UDMMaterialStageGradient::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 50 · prototype

```
void UDMMaterialStageGradient::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877398)

<a id="sym-880946"></a>

## UDMMaterialStageGradient::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 54 · prototype

```
void UDMMaterialStageGradient::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877399)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880947"></a>

## UDMMaterialStageGradient::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 55 · function

```
bool UDMMaterialStageGradient::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-880948"></a>

## UDMMaterialStageGradient::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 56 · function

```
int32 UDMMaterialStageGradient::GetLayerMaskTextureUVLinkInputIndex() const
```

AST · строки 56–56

```
56 Возвращает 0
```

<a id="sym-880949"></a>

## UDMMaterialStageGradient::GenerateGradientList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 62 · prototype

```
void UDMMaterialStageGradient::GenerateGradientList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877400)

<a id="sym-880950"></a>

## UDMMaterialStageGradient::UDMMaterialStageGradient

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 68 · prototype

```
UDMMaterialStageGradient::UDMMaterialStageGradient(const FText & InName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877392)

<a id="sym-880951"></a>

## UDMMaterialStageGradient::SetMaterialFunction

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageGradient.h, строка 71 · prototype

```
bool UDMMaterialStageGradient::SetMaterialFunction(UMaterialFunctionInterface * InMaterialFunction)
```

[Разбор связанной реализации](symbols-0878.md#sym-877393)

Комментарий исходника

```
Always set the function. Returns whether an update was called.
```

<a id="sym-880952"></a>

## UDMMaterialStageInput::GetChannelDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageInput.h, строка 23 · prototype

```
FText UDMMaterialStageInput::GetChannelDescription(const FDMMaterialStageConnectorChannel & Channel)
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-880953"></a>

## UDMMaterialStageInput::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageInput.h, строка 28 · prototype

```
void UDMMaterialStageInput::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877401)

<a id="sym-880954"></a>

## UDMMaterialStageInput::UpdateOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageInput.h, строка 33 · function

```
void UDMMaterialStageInput::UpdateOutputConnectors()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-880955"></a>

## UDMMaterialStageInput::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageInput.h, строка 36 · prototype

```
void UDMMaterialStageInput::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877402)

Комментарий исходника

```
~ Begin UDMMaterialStageSource
```

<a id="sym-880956"></a>

## UDMMaterialStageInput::GetComponentPathInternal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageInput.h, строка 40 · prototype

```
void UDMMaterialStageInput::GetComponentPathInternal(TArray<FString> & OutChildComponentPathComponents) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877404)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880957"></a>

## UDMMaterialStageSource::GetAvailableSourceClasses

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 26 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageSource::GetAvailableSourceClasses()
```

[Разбор связанной реализации](symbols-0878.md#sym-877409)

<a id="sym-880958"></a>

## UDMMaterialStageSource::GetStage

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 29 · prototype

```
UDMMaterialStage * UDMMaterialStageSource::GetStage() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877405)

<a id="sym-880959"></a>

## UDMMaterialStageSource::GetStageDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 33 · function

```
FText UDMMaterialStageSource::GetStageDescription() const
```

Возвращает результат GetComponentDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает GetComponentDescription()
```

<a id="sym-880960"></a>

## UDMMaterialStageSource::GetOutputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 36 · function

```
const TArray<FDMMaterialStageConnector> & UDMMaterialStageSource::GetOutputConnectors() const
```

Границы Ctags · строки 36–36

```
36 Возвращает OutputConnectors
```

<a id="sym-880961"></a>

## UDMMaterialStageSource::GetMaskAlphaBlendNode

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 39 · prototype

```
void UDMMaterialStageSource::GetMaskAlphaBlendNode(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * & OutExpression,int32 & OutOutputIndex,int32 & OutOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877408)

Комментарий исходника

```
For pre-multiplied alpha, this retrieves the node which should be multiplied against.
```

<a id="sym-880962"></a>

## UDMMaterialStageSource::GenerateExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 42 · function

```
void UDMMaterialStageSource::GenerateExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

Границы Ctags · строки 42–49

```
49 Пустое тело функции.
```

<a id="sym-880963"></a>

## UDMMaterialStageSource::GeneratePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 53 · prototype

```
void UDMMaterialStageSource::GeneratePreviewMaterial(UMaterial * InPreviewMaterial)
```

[Разбор связанной реализации](symbols-0878.md#sym-877411)

Комментарий исходника

```
Generates a material representing just this node.
```

<a id="sym-880964"></a>

## UDMMaterialStageSource::GetInnateMaskOutput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 59 · prototype

```
int32 UDMMaterialStageSource::GetInnateMaskOutput(int32 OutputIndex,int32 OutputChannels) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877412)

Комментарий исходника

```
Returns the output index (channel WHOLE_CHANNEL) if this expression has pre-masked outputs.
Returns INDEX_NONE if it is not supported.
```

<a id="sym-880965"></a>

## UDMMaterialStageSource::GetOutputChannelOverride

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 66 · function

```
int32 UDMMaterialStageSource::GetOutputChannelOverride(int32 InOutputIndex) const
```

AST · строки 66–66

```
66 Возвращает INDEX_NONE
```

<a id="sym-880966"></a>

## UDMMaterialStageSource::GenerateStagePreviewMaterial

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 69 · prototype

```
bool UDMMaterialStageSource::GenerateStagePreviewMaterial(UDMMaterialStage * InStage,UMaterial * InPreviewMaterial,UMaterialExpression * & OutMaterialExpression,int32 & OutputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877413)

Комментарий исходника

```
Generates a preview material based on this source, as owned by the given stage.
```

<a id="sym-880967"></a>

## UDMMaterialStageSource::NotifyPostChange

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 73 · prototype

```
void UDMMaterialStageSource::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,class FEditPropertyChain * InPropertyThatChanged)
```

[Разбор связанной реализации](symbols-0878.md#sym-877414)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-880968"></a>

## UDMMaterialStageSource::Update

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 77 · prototype

```
void UDMMaterialStageSource::Update(UDMMaterialComponent * InSource,EDMUpdateType InUpdateType)
```

[Разбор связанной реализации](symbols-0878.md#sym-877406)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880969"></a>

## UDMMaterialStageSource::GetParentComponent

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 78 · prototype

```
UDMMaterialComponent * UDMMaterialStageSource::GetParentComponent() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877416)

<a id="sym-880970"></a>

## UDMMaterialStageSource::PostEditUndo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 82 · prototype

```
void UDMMaterialStageSource::PostEditUndo()
```

[Разбор связанной реализации](symbols-0878.md#sym-877415)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-880971"></a>

## UDMMaterialStageSource::GenerateClassList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 88 · prototype

```
void UDMMaterialStageSource::GenerateClassList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877410)

<a id="sym-880972"></a>

## UDMMaterialStageSource::OnComponentAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageSource.h, строка 94 · prototype

```
void UDMMaterialStageSource::OnComponentAdded()
```

[Разбор связанной реализации](symbols-0878.md#sym-877407)

Комментарий исходника

```
~ Begin UDMMaterialComponent
```

<a id="sym-880973"></a>

## FDMExpressionInput::IsValid

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 21 · function

```
bool FDMExpressionInput::IsValid() const
```

AST · строки 21–24

```
23 Возвращает OutputExpressions.IsEmpty() == false && OutputIndex != INDEX_NONE && OutputChannel != INDEX_NONE
```

<a id="sym-880974"></a>

## UDMMaterialStageThroughput::GetAvailableThroughputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 36 · prototype

```
const TArray<TStrongObjectPtr<UClass>> & UDMMaterialStageThroughput::GetAvailableThroughputs()
```

[Разбор связанной реализации](symbols-0878.md#sym-877417)

<a id="sym-880975"></a>

## UDMMaterialStageThroughput::UDMMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 38 · prototype

```
UDMMaterialStageThroughput::UDMMaterialStageThroughput()
```

[Разбор связанной реализации](symbols-0878.md#sym-877437)

<a id="sym-880976"></a>

## UDMMaterialStageThroughput::GetDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 41 · function

```
const FText & UDMMaterialStageThroughput::GetDescription() const
```

Границы Ctags · строки 41–41

```
41 Возвращает Name
```

<a id="sym-880977"></a>

## UDMMaterialStageThroughput::IsInputRequired

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 45 · function

```
bool UDMMaterialStageThroughput::IsInputRequired() const
```

AST · строки 45–45

```
45 Возвращает bInputRequired
```

<a id="sym-880978"></a>

## UDMMaterialStageThroughput::AllowsNestedInputs

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 49 · function

```
bool UDMMaterialStageThroughput::AllowsNestedInputs() const
```

AST · строки 49–49

```
49 Возвращает bAllowNestedInputs
```

<a id="sym-880979"></a>

## UDMMaterialStageThroughput::GetInputConnectors

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 52 · function

```
const TArray<FDMMaterialStageConnector> & UDMMaterialStageThroughput::GetInputConnectors() const
```

Границы Ctags · строки 52–52

```
52 Возвращает InputConnectors
```

<a id="sym-880980"></a>

## UDMMaterialStageThroughput::CanInputAcceptType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 55 · prototype

```
bool UDMMaterialStageThroughput::CanInputAcceptType(int32 InThroughputInputIndex,EDMValueType InValueType) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877418)

<a id="sym-880981"></a>

## UDMMaterialStageThroughput::CanInputConnectTo

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 62 · prototype

```
bool UDMMaterialStageThroughput::CanInputConnectTo(int32 InThroughputInputIndex,const FDMMaterialStageConnector & InOutputConnector,int32 InOutputChannel,bool bInCheckSingleFloat=false)
```

[Разбор связанной реализации](symbols-0878.md#sym-877419)

Комментарий исходника

```
Whether the given output connector can connect to this node.
@param bInCheckSingleFloat If the initial compatibility check fails, it will again check against a single float.
```

<a id="sym-880982"></a>

## UDMMaterialStageThroughput::CanChangeInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 66 · prototype

```
bool UDMMaterialStageThroughput::CanChangeInput(int32 InThroughputInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877420)

Комментарий исходника

```
Whether the value of the given input change.
```

<a id="sym-880983"></a>

## UDMMaterialStageThroughput::CanChangeInputType

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 69 · prototype

```
bool UDMMaterialStageThroughput::CanChangeInputType(int32 InThroughputInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877421)

Комментарий исходника

```
Whether you can change the type of the given input.
```

<a id="sym-880984"></a>

## UDMMaterialStageThroughput::IsInputVisible

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 72 · prototype

```
bool UDMMaterialStageThroughput::IsInputVisible(int32 InThroughputInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877422)

Комментарий исходника

```
Whether this input will show up in the Material Designer editor.
```

<a id="sym-880985"></a>

## UDMMaterialStageThroughput::ConnectOutputToInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 81 · prototype

```
void UDMMaterialStageThroughput::ConnectOutputToInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel)
```

[Разбор связанной реализации](symbols-0878.md#sym-877424)

Комментарий исходника

```
Connect the output of a node to the given input of this node.
@param InExpressionInputIndex The input index of this node.
@param InSourceExpression The node to take the input from.
@param InSourceOutputIndex The output index of the source expression.
@param InSourceOutputChannel The channel of the output (RGBA).
```

<a id="sym-880986"></a>

## UDMMaterialStageThroughput::SupportsLayerMaskTextureUVLink

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 85 · function

```
bool UDMMaterialStageThroughput::SupportsLayerMaskTextureUVLink() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–85

```
85 Возвращает false
```

<a id="sym-880987"></a>

## UDMMaterialStageThroughput::GetLayerMaskTextureUVLinkInputIndex

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 88 · prototype

```
int32 UDMMaterialStageThroughput::GetLayerMaskTextureUVLinkInputIndex() const
```

[Разбор связанной реализации](symbols-0878.md#sym-877426)

Комментарий исходника

```
Returns the input index for the default implementation of the below method.
```

<a id="sym-880988"></a>

## UDMMaterialStageThroughput::GetLayerMaskLinkTextureUVInputExpressions

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 94 · prototype

```
FDMExpressionInput UDMMaterialStageThroughput::GetLayerMaskLinkTextureUVInputExpressions(const TSharedRef<FDMMaterialBuildState> & InBuildState) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877427)

Комментарий исходника

```
Returns all the material nodes requires to create this node's Texture UV input. 
If you override this method, you do not need to override GetLayerMaskTextureUVLinkInputIndex.
```

<a id="sym-880989"></a>

## UDMMaterialStageThroughput::GetExpressionForInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 101 · prototype

```
UMaterialExpression * UDMMaterialStageThroughput::GetExpressionForInput(const TArray<UMaterialExpression * > & InStageSourceExpressions,int32 InThroughputInputIndex,int32 InExpressionInputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877428)

Комментарий исходника

```
Override this to redirect inputs to other nodes.
Returns the first node in the array by default
--> In [ ]-[ ]-[ ] Out -->
```

<a id="sym-880990"></a>

## UDMMaterialStageThroughput::AddDefaultInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 105 · prototype

```
void UDMMaterialStageThroughput::AddDefaultInput(int32 InInputIndex) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877430)

Комментарий исходника

```
When the node is instantiated, this method adds default input values based on type.
```

<a id="sym-880991"></a>

## UDMMaterialStageThroughput::ResolveInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 111 · prototype

```
int32 UDMMaterialStageThroughput::ResolveInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877431)

Комментарий исходника

```
Generates (or retrieves) expressions that produce this input for the node.
@return the actual output index of the material expression
```

<a id="sym-880992"></a>

## UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 115 · prototype

```
int32 UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInput(const TSharedRef<FDMMaterialBuildState> & InBuildState,int32 InThroughputInputIndex,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877432)

Комментарий исходника

```
If this is on a Mask stage and it is the UV input index, this method is used to retrieve the base stage's UV input.
```

<a id="sym-880993"></a>

## UDMMaterialStageThroughput::OnInputUpdated

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 119 · function

```
void UDMMaterialStageThroughput::OnInputUpdated(int32 InThroughputInputIndex,EDMUpdateType InUpdateType)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-880994"></a>

## UDMMaterialStageThroughput::OnPostInputAdded

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 121 · function

```
void UDMMaterialStageThroughput::OnPostInputAdded(int32 InInputIdx)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-880995"></a>

## UDMMaterialStageThroughput::GetComponentDescription

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 124 · function

```
FText UDMMaterialStageThroughput::GetComponentDescription() const
```

Возвращает результат GetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает GetDescription()
```

<a id="sym-880996"></a>

## UDMMaterialStageThroughput::GenerateThroughputList

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 130 · prototype

```
void UDMMaterialStageThroughput::GenerateThroughputList()
```

[Разбор связанной реализации](symbols-0878.md#sym-877436)

<a id="sym-880997"></a>

## UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInputImpl

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 133 · prototype

```
int32 UDMMaterialStageThroughput::ResolveLayerMaskTextureUVLinkInputImpl(const TSharedRef<FDMMaterialBuildState> & InBuildState,const UDMMaterialStageSource * InStageSource,FDMMaterialStageConnectorChannel & OutChannel,TArray<UMaterialExpression * > & OutExpressions)
```

[Разбор связанной реализации](symbols-0878.md#sym-877433)

Комментарий исходника

```
@See ResolveLayerMaskTextureUVLinkInput
```

<a id="sym-880998"></a>

## UDMMaterialStageThroughput::UDMMaterialStageThroughput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 136 · prototype

```
UDMMaterialStageThroughput::UDMMaterialStageThroughput(const FText & InName)
```

[Разбор связанной реализации](symbols-0878.md#sym-877438)

<a id="sym-880999"></a>

## UDMMaterialStageThroughput::ShouldKeepInput

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 151 · prototype

```
bool UDMMaterialStageThroughput::ShouldKeepInput(int32 InThroughputInputIndex)
```

[Разбор связанной реализации](symbols-0878.md#sym-877423)

Комментарий исходника

```
When the stage's source is changed, whether the given of input from the previous source should be kept.
```

<a id="sym-881000"></a>

## UDMMaterialStageThroughput::ConnectOutputToInput_Internal

Plugins/VirtualProduction/DynamicMaterial/Source/DynamicMaterialEditor/Public/Components/DMMaterialStageThroughput.h, строка 154 · prototype

```
void UDMMaterialStageThroughput::ConnectOutputToInput_Internal(const TSharedRef<FDMMaterialBuildState> & InBuildState,UMaterialExpression * InTargetExpression,int32 InExpressionInputIndex,UMaterialExpression * InSourceExpression,int32 InSourceOutputIndex,int32 InSourceOutputChannel) const
```

[Разбор связанной реализации](symbols-0878.md#sym-877425)

Комментарий исходника

```
@See ConnectOutputToInput
```

