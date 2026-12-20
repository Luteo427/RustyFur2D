# Записи 868001–869000

[По модулям](README.md) · [Предыдущий том](symbols-0868.md) · [Следующий том](symbols-0870.md)

<a id="sym-868001"></a>

## SDMXFixtureFunctionEditor::Refresh::__anon3b08fa810102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 277 · function

```
SDMXFixtureFunctionEditor::Refresh::__anon3b08fa810102()
```

Лямбда AST · строки 277–284

```
276 Захват лямбды — [SelectedFunctionIndices]
278 Если (SelectedFunctionIndices.Num() > 1)
280   Возвращает LOCTEXT("MultiEditingNotSupportedWarning", "Multi editing Functions is not supported")
283 Возвращает LOCTEXT("NoFunctionSelectedWarning", "No Function selected")
```

<a id="sym-868002"></a>

## SDMXFixtureFunctionEditor::SetFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 292 · function

```
void SDMXFixtureFunctionEditor::SetFunction(UDMXEntityFixtureType * InFixtureType,int32 InModeIndex,int32 InFunctionIndex)
```

AST · строки 292–321

```
294 Объявляет — bool bSuccess = false;
295 Если (ensureMsgf(InFixtureType && InFixtureType->Modes.IsValidIndex(InModeIndex), TEXT("Invalid Fixture Type or Mode Index when setting the Mode in the Function editor.")))
297   Записывает в WeakFixtureType значение InFixtureType
298   Записывает в ModeIndex значение InModeIndex
299   Объявляет — FDMXFixtureMode& Mode = InFixtureType->Modes[ModeIndex];
301   Если (ensureMsgf(Mode.Functions.IsValidIndex(InFunctionIndex), TEXT("Invalid Function Index specified when setting the Function in the Function editor.")))
303     Записывает в FunctionIndex значение InFunctionIndex
304     Объявляет — FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex];
305     Объявляет — const TSharedRef<FStructOnScope> FunctionStructOnScope = MakeShared<FStructOnScope>(FDMXFixtureFunction::StaticStruct(), (uint8*)&Function);
307     Вызывает StructDetailsView->SetStructureData(FunctionStructOnScope)
309     Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Visible)
310     Вызывает InfoTextBlock->SetVisibility(EVisibility::Collapsed)
311     Записывает в bSuccess значение true
315 Если (!bSuccess)
317   Вызывает InfoTextBlock->SetText(LOCTEXT("CannotCreateDetailViewForFunctionWarning", "Cannot create Detail View for Function. Fixture Type, Mode or Function no longer exist."))
318   Вызывает InfoTextBlock->SetVisibility(EVisibility::Visible)
319   Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-868003"></a>

## SDMXFixtureFunctionEditor::OnFixtureTypePropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 323 · function

```
void SDMXFixtureFunctionEditor::OnFixtureTypePropertiesChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 323–329

```
325 Если (!Transaction.IsValid() && FixtureType == WeakFixtureType.Get())
327   Вызывает Refresh()
```

<a id="sym-868004"></a>

## SDMXFixtureFunctionEditor::IsPropertyVisible

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 331 · function

```
bool SDMXFixtureFunctionEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 331–345

```
334 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bAutoChannelSpan) || PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bFixtureMatrixEnabled) || PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ChannelSpan) || PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, FixtureMatrixConfig) || PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions) || PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ModeName))
341   Возвращает false
344 Возвращает true
```

<a id="sym-868005"></a>

## SDMXFixtureFunctionEditor::GetModeBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 347 · function

```
FDMXFixtureMode * SDMXFixtureFunctionEditor::GetModeBeingEdited() const
```

AST · строки 347–358

```
349 Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
351   Если (FixtureType->Modes.IsValidIndex(ModeIndex))
353     Возвращает &FixtureType->Modes[ModeIndex]
357 Возвращает nullptr
```

<a id="sym-868006"></a>

## SDMXFixtureFunctionEditor::GetFunctionBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.cpp, строка 360 · function

```
FDMXFixtureFunction * SDMXFixtureFunctionEditor::GetFunctionBeingEdited() const
```

AST · строки 360–369

```
362 Объявляет — FDMXFixtureMode* EditedModePtr = GetModeBeingEdited();
363 Если (EditedModePtr && EditedModePtr->Functions.IsValidIndex(FunctionIndex))
365   Возвращает &EditedModePtr->Functions[FunctionIndex]
368 Возвращает nullptr
```

<a id="sym-868007"></a>

## SDMXFixtureFunctionEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 25 · function

```
SDMXFixtureFunctionEditor::SLATE_BEGIN_ARGS(SDMXFixtureFunctionEditor)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-868008"></a>

## SDMXFixtureFunctionEditor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 28 · prototype

```
SDMXFixtureFunctionEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868009"></a>

## SDMXFixtureFunctionEditor::NotifyPreChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 35 · prototype

```
void SDMXFixtureFunctionEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0868.md#sym-867998)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-868010"></a>

## SDMXFixtureFunctionEditor::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 36 · prototype

```
void SDMXFixtureFunctionEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0868.md#sym-867999)

<a id="sym-868011"></a>

## SDMXFixtureFunctionEditor::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 41 · prototype

```
void SDMXFixtureFunctionEditor::Refresh()
```

[Разбор связанной реализации](symbols-0868.md#sym-868000)

Комментарий исходника

```
Refereshes the Mode displayed
```

<a id="sym-868012"></a>

## SDMXFixtureFunctionEditor::SetFunction

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 44 · prototype

```
void SDMXFixtureFunctionEditor::SetFunction(UDMXEntityFixtureType * InFixtureType,int32 InModeIndex,int32 InFunctionIndex)
```

[Разбор связанной реализации](symbols-0869.md#sym-868002)

Комментарий исходника

```
Sets the Mode that is being edited
```

<a id="sym-868013"></a>

## SDMXFixtureFunctionEditor::OnFixtureTypePropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 47 · prototype

```
void SDMXFixtureFunctionEditor::OnFixtureTypePropertiesChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868003)

Комментарий исходника

```
Called when the properties of the fixture type changed
```

<a id="sym-868014"></a>

## SDMXFixtureFunctionEditor::IsPropertyVisible

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 50 · prototype

```
bool SDMXFixtureFunctionEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868004)

Комментарий исходника

```
Returns true if the properties are visible
```

<a id="sym-868015"></a>

## SDMXFixtureFunctionEditor::GetModeBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 53 · prototype

```
FDMXFixtureMode * SDMXFixtureFunctionEditor::GetModeBeingEdited() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868005)

Комментарий исходника

```
Returns the Mode currently being edited, or nullptr if the current selection cannot be resolved.
```

<a id="sym-868016"></a>

## SDMXFixtureFunctionEditor::GetFunctionBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureFunctionEditor.h, строка 56 · prototype

```
FDMXFixtureFunction * SDMXFixtureFunctionEditor::GetFunctionBeingEdited() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868006)

Комментарий исходника

```
Returns the Function currently being edited
```

<a id="sym-868017"></a>

## SDMXFixtureModeEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 21 · function

```
void SDMXFixtureModeEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 21–75

```
23 Записывает в WeakDMXEditor значение InDMXEditor
24 Записывает в FixtureTypeSharedData значение InDMXEditor->GetFixtureTypeSharedData()
26 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureModeEditor::OnFixtureTypePropertiesChanged)
27 Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureModeEditor::RequestRefresh)
28 Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureModeEditor::RequestRefresh)
29 Вызывает FixtureTypeSharedData->OnModesSelected.AddSP(this, &SDMXFixtureModeEditor::RequestRefresh)
33 Объявляет — FDetailsViewArgs DetailsViewArgs;
34 Записывает в DetailsViewArgs.bAllowSearch значение true
35 Записывает в DetailsViewArgs.bHideSelectionTip значение false
36 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
37 Записывает в DetailsViewArgs.bShowOptions значение false
38 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
39 Записывает в DetailsViewArgs.bShowObjectLabel значение false
40 Записывает в DetailsViewArgs.bForceHiddenPropertyVisibility значение false
41 Записывает в DetailsViewArgs.bShowScrollBar значение true
42 Записывает в DetailsViewArgs.NotifyHook значение this
44 Объявляет — FStructureDetailsViewArgs StructureDetailsViewArgs;
46 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
47 Записывает в StructDetailsView значение PropertyModule.CreateStructureDetailView(DetailsViewArgs, StructureDetailsViewArgs, nullptr)
48 Вызывает StructDetailsView->GetDetailsView()->SetCustomFilterLabel(LOCTEXT("SearchModePropertiesLabel", "Search Mode Properties"))
49 Вызывает StructDetailsView->GetDetailsView()->SetIsPropertyVisibleDelegate(FIsPropertyVisible::CreateSP(this, &SDMXFixtureModeEditor::IsPropertyVisible))
51 Записывает в StructDetailsViewWidget значение StructDetailsView->GetWidget()
53 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ StructDetailsViewWidget.ToSharedRef() ] + SOverlay::Slot() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SAssignNew(InfoTextBlock, STextBlock) .Visibility(EVisibility::Collapsed) ] ] ]
74 Вызывает RefreshInternal()
```

<a id="sym-868018"></a>

## SDMXFixtureModeEditor::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 77 · function

```
void SDMXFixtureModeEditor::RequestRefresh()
```

AST · строки 77–83

```
79 Если (!RefreshHandle.IsValid())
81   Записывает в RefreshHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXFixtureModeEditor::RefreshInternal))
```

<a id="sym-868019"></a>

## SDMXFixtureModeEditor::NotifyPreChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 85 · function

```
void SDMXFixtureModeEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 85–126

```
87 Объявляет — UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get();
88 Объявляет — FDMXFixtureMode* ModeBeingEditedPtr = GetModeBeingEdited();
89 Если (PropertyAboutToChange && FixtureType && ModeBeingEditedPtr)
91   Вызывает FixtureType->PreEditChange(PropertyAboutToChange)
93   Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
95   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ModeName))
97     Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("RenameModeTransaction", "Mode Name"))
99   Иначе
99     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bFixtureMatrixEnabled))
101       Объявляет — const FText FixtureMatrixEnabledTransactionText = FText::Format( LOCTEXT("AddFunctionTransaction", "Matrix of Mode {0}"), ModeBeingEditedPtr->bFixtureMatrixEnabled == false ? LOCTEXT("FixtureMatrixEnabled", "Enabled") : LOCTEXT("FixtureMatrixDisabled", "Disabled") );
105       Записывает в Transaction значение MakeUnique<FScopedTransaction>(FixtureMatrixEnabledTransactionText)
107       Вызывает FixtureType->SetFixtureMatrixEnabled(ModeIndex, !ModeBeingEditedPtr->bFixtureMatrixEnabled)
109     Иначе
109       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bAutoChannelSpan))
111         Объявляет — const FText SetAutoChannelSpanTransactionText = FText::Format( LOCTEXT("SetAutoChannelSpanTransaction", "Auto Channel Span of Mode {0}"), ModeBeingEditedPtr->bAutoChannelSpan == false ? LOCTEXT("AutoChannelSpanEnabled", "Enabled") : LOCTEXT("AutoChannelSpanDisabled", "Disabled") );
115         Записывает в Transaction значение MakeUnique<FScopedTransaction>(SetAutoChannelSpanTransactionText)
117       Иначе
117         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ChannelSpan))
119           Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetChannelSpanTransaction", "Channel Span of Mode"))
121         Иначе
121           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureCellAttribute, DataType))
123             Записывает в Transaction значение MakeUnique<FScopedTransaction>(LOCTEXT("SetCellAttributeDataType", "CellAttributeDatatType"))
```

<a id="sym-868020"></a>

## SDMXFixtureModeEditor::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 128 · function

```
void SDMXFixtureModeEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 128–179

```
130 Объявляет — UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get();
131 Объявляет — FDMXFixtureMode* ModeBeingEditedPtr = GetModeBeingEdited();
132 Если (FixtureType && ModeBeingEditedPtr)
134   Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
136   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, ModeName))
139     Объявляет — FString OutUniqueModeName;
140     Вызывает FixtureType->SetModeName(ModeIndex, ModeBeingEditedPtr->ModeName, OutUniqueModeName)
142   Иначе
142     Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMatrix, XCells))
144       Объявляет — constexpr bool bSelectMatrix = true;
145       Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(TArray<int32>(), bSelectMatrix)
147     Иначе
147       Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMatrix, YCells))
149         Объявляет — constexpr bool bSelectMatrix = true;
150         Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(TArray<int32>(), bSelectMatrix)
152       Иначе
152         Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bFixtureMatrixEnabled))
154           Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(TArray<int32>(), ModeBeingEditedPtr->bFixtureMatrixEnabled)
155           Вызывает RequestRefresh()
157         Иначе
157           Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, bAutoChannelSpan))
159             Если (ModeBeingEditedPtr->bAutoChannelSpan)
161               Вызывает FixtureType->UpdateChannelSpan(ModeIndex)
163             Вызывает RequestRefresh()
165           Иначе
165             Если (PropertyName == GET_MEMBER_NAME_CHECKED(FDMXFixtureCellAttribute, DataType))
168               Вызывает FixtureType->SetFixtureMatrixEnabled(ModeIndex, false)
169               Вызывает FixtureType->SetFixtureMatrixEnabled(ModeIndex, true)
171               Вызывает FixtureType->UpdateChannelSpan(ModeIndex)
172               Вызывает RequestRefresh()
174   Объявляет — FPropertyChangedEvent ObjectPropertyChangedEvent(PropertyChangedEvent);
175   Вызывает FixtureType->PostEditChangeProperty(ObjectPropertyChangedEvent)
178 Вызывает Transaction.Reset()
```

<a id="sym-868021"></a>

## SDMXFixtureModeEditor::RefreshInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 181 · function

```
void SDMXFixtureModeEditor::RefreshInternal()
```

AST · строки 181–217

```
183 Вызывает RefreshHandle.Invalidate()
185 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
186 Объявляет — const TArray<int32>& SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
188 Объявляет — bool bValidSelection = false;
189 Если (SelectedFixtureTypes.Num() == 1 && SelectedModeIndices.Num() == 1)
191   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
193     Если (FixtureType->Modes.IsValidIndex(SelectedModeIndices[0]))
195       Вызывает SetMode(FixtureType, SelectedModeIndices[0])
196       Записывает в bValidSelection значение true
201 Если (!bValidSelection)
203   Объявляет — const FText ErrorText = [SelectedModeIndices]() { if (SelectedModeIndices.Num() > 1) { return LOCTEXT("MultiEditingNotSupportedWarning", "Multi editing Modes is not supported"); } return LOCTEXT("NoModeSelectedWarning", "No Mode selected"); }();
213   Вызывает InfoTextBlock->SetText(ErrorText)
214   Вызывает InfoTextBlock->SetVisibility(EVisibility::Visible)
215   Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-868022"></a>

## SDMXFixtureModeEditor::RefreshInternal::__anon8cda18400102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 204 · function

```
SDMXFixtureModeEditor::RefreshInternal::__anon8cda18400102()
```

Лямбда AST · строки 204–211

```
203 Захват лямбды — [SelectedModeIndices]
205 Если (SelectedModeIndices.Num() > 1)
207   Возвращает LOCTEXT("MultiEditingNotSupportedWarning", "Multi editing Modes is not supported")
210 Возвращает LOCTEXT("NoModeSelectedWarning", "No Mode selected")
```

<a id="sym-868023"></a>

## SDMXFixtureModeEditor::SetMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 219 · function

```
void SDMXFixtureModeEditor::SetMode(UDMXEntityFixtureType * InFixtureType,int32 InModeIndex)
```

AST · строки 219–239

```
221 Если (ensureMsgf(InFixtureType && InFixtureType->Modes.IsValidIndex(InModeIndex), TEXT("Invalid Fixture Type or Mode when setting the Mode in the Mode editor.")))
223   Записывает в WeakFixtureType значение InFixtureType
224   Записывает в ModeIndex значение InModeIndex
225   Объявляет — FDMXFixtureMode& Mode = InFixtureType->Modes[ModeIndex];
226   Объявляет — const TSharedRef<FStructOnScope> ModeStructOnScope = MakeShared<FStructOnScope>(FDMXFixtureMode::StaticStruct(), (uint8*)&Mode);
228   Вызывает StructDetailsView->SetStructureData(ModeStructOnScope)
230   Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Visible)
231   Вызывает InfoTextBlock->SetVisibility(EVisibility::Collapsed)
233 Иначе
235   Вызывает InfoTextBlock->SetText(LOCTEXT("CannotCreateDetailViewForModeWarning", "Cannot create Detail View for Mode. Fixture Type or Mode no longer exist."))
236   Вызывает InfoTextBlock->SetVisibility(EVisibility::Visible)
237   Вызывает StructDetailsViewWidget->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-868024"></a>

## SDMXFixtureModeEditor::OnFixtureTypePropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 241 · function

```
void SDMXFixtureModeEditor::OnFixtureTypePropertiesChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 241–247

```
243 Если (!Transaction.IsValid() && FixtureType == WeakFixtureType.Get())
245   Вызывает RequestRefresh()
```

<a id="sym-868025"></a>

## SDMXFixtureModeEditor::IsPropertyVisible

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 249 · function

```
bool SDMXFixtureModeEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

AST · строки 249–264

```
251 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions))
253   Возвращает false
255 Если (PropertyAndParent.Property.GetFName() == GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, FixtureMatrixConfig))
257   Если (FDMXFixtureMode* ModeBeingEditedPtr = GetModeBeingEdited())
259     Возвращает ModeBeingEditedPtr->bFixtureMatrixEnabled
263 Возвращает true
```

<a id="sym-868026"></a>

## SDMXFixtureModeEditor::GetModeBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.cpp, строка 266 · function

```
FDMXFixtureMode * SDMXFixtureModeEditor::GetModeBeingEdited() const
```

AST · строки 266–277

```
268 Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
270   Если (FixtureType->Modes.IsValidIndex(ModeIndex))
272     Возвращает &FixtureType->Modes[ModeIndex]
276 Возвращает nullptr
```

<a id="sym-868027"></a>

## SDMXFixtureModeEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 29 · function

```
SDMXFixtureModeEditor::SLATE_BEGIN_ARGS(SDMXFixtureModeEditor)
```

AST · строки 29–30

```
30 Пустое тело функции.
```

<a id="sym-868028"></a>

## SDMXFixtureModeEditor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 32 · prototype

```
SDMXFixtureModeEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868029"></a>

## SDMXFixtureModeEditor::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 38 · prototype

```
void SDMXFixtureModeEditor::RequestRefresh()
```

[Разбор связанной реализации](symbols-0869.md#sym-868018)

Комментарий исходника

```
Requests to refresh the widget on the next tick
```

<a id="sym-868030"></a>

## SDMXFixtureModeEditor::NotifyPreChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 42 · prototype

```
void SDMXFixtureModeEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0869.md#sym-868019)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-868031"></a>

## SDMXFixtureModeEditor::NotifyPostChange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 43 · prototype

```
void SDMXFixtureModeEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0869.md#sym-868020)

<a id="sym-868032"></a>

## SDMXFixtureModeEditor::RefreshInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 48 · prototype

```
void SDMXFixtureModeEditor::RefreshInternal()
```

[Разбор связанной реализации](symbols-0869.md#sym-868021)

Комментарий исходника

```
Refereshes the Mode displayed instantly
```

<a id="sym-868033"></a>

## SDMXFixtureModeEditor::SetMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 51 · prototype

```
void SDMXFixtureModeEditor::SetMode(UDMXEntityFixtureType * InFixtureType,int32 InModeIndex)
```

[Разбор связанной реализации](symbols-0869.md#sym-868023)

Комментарий исходника

```
Sets the Mode that is being edited
```

<a id="sym-868034"></a>

## SDMXFixtureModeEditor::OnFixtureTypePropertiesChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 54 · prototype

```
void SDMXFixtureModeEditor::OnFixtureTypePropertiesChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868024)

Комментарий исходника

```
Called when the properties of the fixture type changed
```

<a id="sym-868035"></a>

## SDMXFixtureModeEditor::IsPropertyVisible

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 57 · prototype

```
bool SDMXFixtureModeEditor::IsPropertyVisible(const FPropertyAndParent & PropertyAndParent) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868025)

Комментарий исходника

```
Returns true if the properties are visible
```

<a id="sym-868036"></a>

## SDMXFixtureModeEditor::GetModeBeingEdited

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureModeEditor.h, строка 60 · prototype

```
FDMXFixtureMode * SDMXFixtureModeEditor::GetModeBeingEdited() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868026)

Комментарий исходника

```
Returns the Mode currently being edited
```

<a id="sym-868037"></a>

## SDMXFixtureTypeEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 23 · function

```
void SDMXFixtureTypeEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 23–110

```
25 Вызывает SDMXEntityEditor::Construct(SDMXEntityEditor::FArguments())
27 Записывает в WeakDMXEditor значение InDMXEditor
28 Записывает в FixtureTypeSharedData значение InDMXEditor->GetFixtureTypeSharedData()
30 Вызывает SetCanTick(false)
31 Записывает в bCanSupportFocus значение false
33 Записывает в FixtureTypeDetailsView значение GenerateFixtureTypeDetailsView()
35 Операция — ChildSlot .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) .ResizeMode(ESplitterResizeMode::FixedPosition) // 1st Collumn + SSplitter::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .ResizeMode(ESplitterResizeMode::FixedPosition) // Top Row + SSplitter::Slot() [ SAssignNew(FixtureTypeTree, SDMXFixtureTypeTree) .DMXEditor(InDMXEditor) ] // Bottom Row + SSplitter::Slot() [ FixtureTypeDetailsView.ToSharedRef() ] ] // 2nd Collumn + SSplitter::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .ResizeMode(ESplitterResizeMode::FixedPosition) // Top Row + SSplitter::Slot() [ SNew(SDMXFixtureTypeModesEditor, InDMXEditor) ] // Bottom Row + SSplitter::Slot() [ SNew(SDMXFixtureModeEditor, InDMXEditor) ] ] // 3rd Collumn + SSplitter::Slot() [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) .ResizeMode(ESplitterResizeMode::FixedPosition) // Top Row + SSplitter::Slot() [ SNew(SDMXFixtureTypeFunctionsEditor, InDMXEditor) ] // Bottom Row + SSplitter::Slot() [ SNew(SDMXFixtureFunctionEditor, InDMXEditor) ] ] ]
106 Вызывает OnFixtureTypesSelected()
109 Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureTypeEditor::OnFixtureTypesSelected)
```

<a id="sym-868038"></a>

## SDMXFixtureTypeEditor::RequestRenameOnNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 112 · function

```
void SDMXFixtureTypeEditor::RequestRenameOnNewEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectionType)
```

AST · строки 112–118

```
114 Вызывает check(FixtureTypeTree.IsValid())
116 Вызывает FixtureTypeTree->UpdateTree()
117 Вызывает FixtureTypeTree->SelectItemByEntity(InEntity, SelectionType)
```

<a id="sym-868039"></a>

## SDMXFixtureTypeEditor::SelectEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 120 · function

```
void SDMXFixtureTypeEditor::SelectEntity(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType)
```

AST · строки 120–125

```
122 Вызывает check(FixtureTypeTree.IsValid())
124 Вызывает FixtureTypeTree->SelectItemByEntity(InEntity, InSelectionType)
```

<a id="sym-868040"></a>

## SDMXFixtureTypeEditor::SelectEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 127 · function

```
void SDMXFixtureTypeEditor::SelectEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type InSelectionType)
```

AST · строки 127–132

```
129 Вызывает check(FixtureTypeTree.IsValid())
131 Вызывает FixtureTypeTree->SelectItemsByEntities(InEntities, InSelectionType)
```

<a id="sym-868041"></a>

## SDMXFixtureTypeEditor::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 134 · function

```
TArray<UDMXEntity * > SDMXFixtureTypeEditor::GetSelectedEntities() const
```

AST · строки 134–139

```
136 Вызывает check(FixtureTypeTree.IsValid())
138 Возвращает FixtureTypeTree->GetSelectedEntities()
```

<a id="sym-868042"></a>

## SDMXFixtureTypeEditor::OnFixtureTypesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 141 · function

```
void SDMXFixtureTypeEditor::OnFixtureTypesSelected()
```

AST · строки 141–153

```
143 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
144 Объявляет — TArray<UObject*> SelectedObjects;
145 Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> WeakSelectedFixtureType : SelectedFixtureTypes)
147   Если (UDMXEntity* SelectedObject = WeakSelectedFixtureType.Get())
149     Вызывает SelectedObjects.Add(SelectedObject)
152 Вызывает FixtureTypeDetailsView->SetObjects(SelectedObjects)
```

<a id="sym-868043"></a>

## SDMXFixtureTypeEditor::GenerateFixtureTypeDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.cpp, строка 155 · function

```
TSharedRef<IDetailsView> SDMXFixtureTypeEditor::GenerateFixtureTypeDetailsView() const
```

AST · строки 155–165

```
157 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
159 Объявляет — FDetailsViewArgs DetailsViewArgs;
160 Записывает в DetailsViewArgs.bAllowSearch значение true
161 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
162 Записывает в DetailsViewArgs.bHideSelectionTip значение true
164 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-868044"></a>

## SDMXFixtureTypeEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 22 · function

```
SDMXFixtureTypeEditor::SLATE_BEGIN_ARGS(SDMXFixtureTypeEditor)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-868045"></a>

## SDMXFixtureTypeEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 29 · prototype

```
void SDMXFixtureTypeEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

[Разбор связанной реализации](symbols-0869.md#sym-868037)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-868046"></a>

## SDMXFixtureTypeEditor::RequestRenameOnNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 32 · prototype

```
void SDMXFixtureTypeEditor::RequestRenameOnNewEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868038)

Комментарий исходника

```
Begin SDMXEntityEditorTab interface
```

<a id="sym-868047"></a>

## SDMXFixtureTypeEditor::SelectEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 33 · prototype

```
void SDMXFixtureTypeEditor::SelectEntity(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868039)

<a id="sym-868048"></a>

## SDMXFixtureTypeEditor::SelectEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 34 · prototype

```
void SDMXFixtureTypeEditor::SelectEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type SelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868040)

<a id="sym-868049"></a>

## SDMXFixtureTypeEditor::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 35 · prototype

```
TArray<UDMXEntity * > SDMXFixtureTypeEditor::GetSelectedEntities() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868041)

<a id="sym-868050"></a>

## SDMXFixtureTypeEditor::OnFixtureTypesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 40 · prototype

```
void SDMXFixtureTypeEditor::OnFixtureTypesSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868042)

Комментарий исходника

```
Called when fixture types were selected
```

<a id="sym-868051"></a>

## SDMXFixtureTypeEditor::GenerateFixtureTypeDetailsView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeEditor.h, строка 43 · prototype

```
TSharedRef<IDetailsView> SDMXFixtureTypeEditor::GenerateFixtureTypeDetailsView() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868043)

Комментарий исходника

```
Generates a details view for the Fixture Type Details
```

<a id="sym-868052"></a>

## SDMXFixtureTypeFunctionsEditor::~SDMXFixtureTypeFunctionsEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 34 · function

```
SDMXFixtureTypeFunctionsEditor::~SDMXFixtureTypeFunctionsEditor()
```

Передаёт управление SaveHeaderRowSettings без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает SaveHeaderRowSettings()
```

<a id="sym-868053"></a>

## SDMXFixtureTypeFunctionsEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 39 · function

```
void SDMXFixtureTypeFunctionsEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 39–87

```
41 Записывает в WeakDMXEditor значение InDMXEditor
42 Записывает в FixtureTypeSharedData значение InDMXEditor->GetFixtureTypeSharedData()
44 Если (ensureMsgf(FixtureTypeSharedData.IsValid(), TEXT("Trying to display modes while Fixture Type Shared Data is not valid")))
47   Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureTypeFunctionsEditor::RebuildList)
48   Вызывает FixtureTypeSharedData->OnModesSelected.AddSP(this, &SDMXFixtureTypeFunctionsEditor::RebuildList)
49   Вызывает FixtureTypeSharedData->OnFunctionsSelected.AddSP(this, &SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged)
50   Вызывает FixtureTypeSharedData->OnMatrixSelectionChanged.AddSP(this, &SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged)
53 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged)
55 Объявляет — static const FTableViewStyle TableViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("TreeView");
57 Операция — ChildSlot [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SDMXFixtureTypeFunctionsEditorCategoryRow, InDMXEditor) .OnSearchTextChanged(this, &SDMXFixtureTypeFunctionsEditor::OnSearchTextChanged) ] // Functions + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.f) [ SAssignNew(ListContentBorder, SBorder) .Padding(2.0f) .BorderImage(&TableViewStyle.BackgroundBrush) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] ]
85 Вызывает RegisterCommands()
86 Вызывает RebuildList()
```

<a id="sym-868054"></a>

## SDMXFixtureTypeFunctionsEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 89 · function

```
FReply SDMXFixtureTypeFunctionsEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 89–97

```
91 Если (CommandList->ProcessCommandBindings(InKeyEvent))
93   Возвращает FReply::Handled()
96 Возвращает FReply::Unhandled()
```

<a id="sym-868055"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 99 · function

```
void SDMXFixtureTypeFunctionsEditor::RebuildList()
```

AST · строки 99–209

```
101 Вызывает SaveHeaderRowSettings()
103 Вызывает FunctionRows.Reset()
104 Вызывает ListContentBorder->ClearContent()
106 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
108   Если (ensureMsgf(FixtureTypeSharedData.IsValid(), TEXT("Trying to access Fixture Type Shared Data after it was destroyed.")))
110     Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
111     Объявляет — const TArray<int32> SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
114     Объявляет — const UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes.Num() == 1 ? SelectedFixtureTypes[0].Get() : nullptr;
116     Если (FixtureType && SelectedModeIndices.Num() == 1 && FixtureType->Modes.IsValidIndex(SelectedModeIndices[0]))
119       Вызывает RebuildListSource()
122       Вызывает ListContentBorder->SetContent ( SAssignNew(ListView, SListView<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>) .HeaderRow(GenerateHeaderRow()) .ListItemsSource(&ListSource) .OnGenerateRow(this, &SDMXFixtureTypeFunctionsEditor::OnGenerateRow) .OnSelectionChanged(this, &SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged) .OnContextMenuOpening(this, &SDMXFixtureTypeFunctionsEditor::OnListContextMenuOpening) .ReturnFocusToSelection(false) )
134       Объявляет — const TArray<int32>& SelectedFunctionIndices = FixtureTypeSharedData->GetSelectedFunctionIndices();
135       Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
136       Перебор — for (const int32 SelectedFunctionIndex : SelectedFunctionIndices)
138         Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>* SelectedItemPtr = Algo::FindByPredicate(ListSource, [SelectedFunctionIndex](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { if (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function) { TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item); return FunctionItem->GetFunctionIndex() == SelectedFunctionIndex; } return false; });
149         Если (SelectedItemPtr)
151           Вызывает SelectedItems.Add(*SelectedItemPtr)
155       Если (FixtureTypeSharedData->IsFixtureMatrixSelected())
157         Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>* SelectedMatrixPtr = Algo::FindByPredicate(ListSource, [](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { return Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix; });
162         Если (SelectedMatrixPtr)
164           Вызывает SelectedItems.Add(*SelectedMatrixPtr)
168       Если (SelectedItems.Num() > 0)
170         Вызывает ListView->SetItemSelection(SelectedItems, true, ESelectInfo::Direct)
171         Вызывает ListView->RequestScrollIntoView(SelectedItems[0])
173       Иначе
173         Если (ListSource.Num() > 0)
176           Вызывает ListView->SetSelection(ListSource[0], ESelectInfo::OnMouseClick)
179     Иначе
179       Если (!FixtureType)
182         Вызывает ListContentBorder->SetContent ( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoFixtureTypeSelectedWarning", "No Fixture Type selected")) ] )
193       Иначе
193         Если (SelectedModeIndices.Num() != 1)
196           Вызывает ListContentBorder->SetContent ( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MultiEditingModesNotSupportedWarning", "Multi-Editing Modes is not supported.")) ] )
```

<a id="sym-868056"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildList::__anon8553ab760102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 139 · function

```
SDMXFixtureTypeFunctionsEditor::RebuildList::__anon8553ab760102(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 139–147

```
138 Захват лямбды — [SelectedFunctionIndex]
140 Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function)
142   Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
143   Возвращает FunctionItem->GetFunctionIndex() == SelectedFunctionIndex
146 Возвращает false
```

<a id="sym-868057"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildList::__anon8553ab760202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 158 · function

```
SDMXFixtureTypeFunctionsEditor::RebuildList::__anon8553ab760202(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Возвращает Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix
```

<a id="sym-868058"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildListSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 211 · function

```
void SDMXFixtureTypeFunctionsEditor::RebuildListSource()
```

AST · строки 211–269

```
213 Вызывает ListSource.Reset()
215 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
217   Если (ensureMsgf(FixtureTypeSharedData.IsValid(), TEXT("Trying to access Fixture Type Shared Data after it was destroyed.")))
219     Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
220     Объявляет — const TArray<int32> SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
223     Объявляет — UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes.Num() == 1 ? SelectedFixtureTypes[0].Get() : nullptr;
224     Если (FixtureType && SelectedModeIndices.Num() == 1 && FixtureType->Modes.IsValidIndex(SelectedModeIndices[0]))
227       Объявляет — const int32 ModeIndex = SelectedModeIndices[0];
228       Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
229       Объявляет — const FDMXFixtureMatrix& Matrix = Mode.FixtureMatrixConfig;
230       Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem> MatrixItem;
232       Объявляет — const FString SearchString = SearchText.ToString();
234       Цикл — for (int32 FunctionIndex = 0; FunctionIndex < Mode.Functions.Num(); FunctionIndex++)
237         Если (Mode.bFixtureMatrixEnabled && !MatrixItem.IsValid() && Matrix.FirstCellChannel <= Mode.Functions[FunctionIndex].Channel)
239           Если (SearchString.IsEmpty() || SearchString.StartsWith(TEXT("m"), ESearchCase::IgnoreCase))
241             Записывает в MatrixItem значение MakeShared<FDMXFixtureTypeFunctionsEditorMatrixItem>(DMXEditor.ToSharedRef(), FixtureType, ModeIndex)
242             Вызывает ListSource.Add(MatrixItem)
247         Объявляет — const FDMXFixtureFunction& Function = Mode.Functions[FunctionIndex];
248         Если (SearchString.IsEmpty() || Function.FunctionName.Contains(SearchString, ESearchCase::IgnoreCase))
250           Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> Item = MakeShared<FDMXFixtureTypeFunctionsEditorFunctionItem>(DMXEditor.ToSharedRef(), FixtureType, ModeIndex, FunctionIndex);
251           Вызывает ListSource.Add(Item)
256       Если (Mode.bFixtureMatrixEnabled && !MatrixItem.IsValid())
258         Если (SearchString.IsEmpty() || SearchString.StartsWith(TEXT("m"), ESearchCase::IgnoreCase))
260           Записывает в MatrixItem значение MakeShared<FDMXFixtureTypeFunctionsEditorMatrixItem>(DMXEditor.ToSharedRef(), FixtureType, ModeIndex)
261           Вызывает ListSource.Add(MatrixItem)
268 Вызывает UpdateItemsStatus()
```

<a id="sym-868059"></a>

## SDMXFixtureTypeFunctionsEditor::UpdateItemsStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 271 · function

```
void SDMXFixtureTypeFunctionsEditor::UpdateItemsStatus()
```

AST · строки 271–353

```
274 Объявляет — TMap<int32, TSet<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>> OccupiedChannelsToItemsMap;
275 Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item : ListSource)
277   Объявляет — TSet<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> ConflictingItems;
279   Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix)
281     Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem> MatrixItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem>(Item);
283     Записывает в MatrixItem->WarningStatus значение FText::GetEmpty()
285     Объявляет — const int32 StartingChannel = MatrixItem->GetStartingChannel();
286     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < MatrixItem->GetNumChannels(); ChannelIndex++)
288       Вызывает OccupiedChannelsToItemsMap.FindOrAdd(StartingChannel + ChannelIndex).Add(MatrixItem)
291   Иначе
293     Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
295     Объявляет — const int32 StartingChannel = FunctionItem->GetStartingChannel();
296     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FunctionItem->GetNumChannels(); ChannelIndex++)
298       Вызывает OccupiedChannelsToItemsMap.FindOrAdd(StartingChannel + ChannelIndex).Add(FunctionItem)
302 Перебор — for (const TTuple<int32, TSet<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>>& OccupiedChannelsToItemsPair : OccupiedChannelsToItemsMap)
304   Если (OccupiedChannelsToItemsPair.Value.Num() > 1)
307     Объявляет — FText NewWarningStatus = LOCTEXT("ConflictingChannelsWarning", "Conflicting Channels in:");
309     Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& ConflictingItem : OccupiedChannelsToItemsPair.Value)
311       Записывает в NewWarningStatus значение FText::Format(LOCTEXT("ConflictingChannelsWarningAppend", "{0} '{1}'"), NewWarningStatus, ConflictingItem->GetDisplayName())
315     Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& ConflictingItem : OccupiedChannelsToItemsPair.Value)
317       Записывает в ConflictingItem->WarningStatus значение NewWarningStatus
323 Объявляет — TMap<FDMXAttributeName, TSet<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>> OccupiedAttributeToItemsMap;
324 Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item : ListSource)
326   Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function)
328     Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
329     Объявляет — const FDMXAttributeName& Attribute = FunctionItem->GetAttributeName();
331     Вызывает OccupiedAttributeToItemsMap.FindOrAdd(Attribute).Add(FunctionItem)
334 Перебор — for (const TTuple<FDMXAttributeName, TSet<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>>& OccupiedAttribueToItemsPair : OccupiedAttributeToItemsMap)
336   Если (OccupiedAttribueToItemsPair.Value.Num() > 1 && OccupiedAttribueToItemsPair.Key.Name != NAME_None)
339     Объявляет — FText NewWarningStatus = FText::Format(LOCTEXT("ConflictingAttributesWarning", "Ambiguous Attribute '{0}' used in:"), FText::FromName(OccupiedAttribueToItemsPair.Key.Name));
341     Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& ConflictingItem : OccupiedAttribueToItemsPair.Value)
343       Записывает в NewWarningStatus значение FText::Format(LOCTEXT("ConflictingAttributesWarningAppend", "{0} '{1}'"), NewWarningStatus, ConflictingItem->GetDisplayName())
347     Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& ConflictingItem : OccupiedAttribueToItemsPair.Value)
349       Записывает в ConflictingItem->WarningStatus значение NewWarningStatus
```

<a id="sym-868060"></a>

## SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 355 · function

```
void SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

AST · строки 355–369

```
357 Если (ChangedFixtureType)
359   Объявляет — const bool bDisplayedFixtureTypeChanged = FixtureTypeSharedData->GetSelectedFixtureTypes().ContainsByPredicate([ChangedFixtureType](TWeakObjectPtr<UDMXEntityFixtureType> FixtureType) { return FixtureType.Get() == ChangedFixtureType; });
364   Если (bDisplayedFixtureTypeChanged)
366     Вызывает RebuildList()
```

<a id="sym-868061"></a>

## SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged::__anon8553ab760302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 360 · function

```
SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged::__anon8553ab760302(TWeakObjectPtr<UDMXEntityFixtureType> FixtureType)
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — [ChangedFixtureType]
361 Возвращает FixtureType.Get() == ChangedFixtureType
```

<a id="sym-868062"></a>

## SDMXFixtureTypeFunctionsEditor::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 371 · function

```
TSharedRef<SHeaderRow> SDMXFixtureTypeFunctionsEditor::GenerateHeaderRow()
```

AST · строки 371–431

```
373 Объявляет — const float StatusColumnWidth = FMath::Max(FAppStyle::Get().GetBrush("Icons.Warning")->GetImageSize().X + 6.f, FAppStyle::Get().GetBrush("Icons.Error")->GetImageSize().X + 6.f);
374 Объявляет — const float DeleteAttributeColumnWidth = FAppStyle::GetBrush("Icons.Delete")->GetImageSize().X + 8.f;
376 Записывает в HeaderRow значение SNew(SHeaderRow)
377 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
379 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(SDMXFixtureTypeFunctionsEditor::FCollumnID::Status) .DefaultLabel(FText()) .FixedWidth(StatusColumnWidth) )
386 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(SDMXFixtureTypeFunctionsEditor::FCollumnID::Channel) .DefaultLabel(LOCTEXT("ChannelColumnLabel", "Ch.")) .FixedWidth(56.f) )
393 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(SDMXFixtureTypeFunctionsEditor::FCollumnID::Name) .DefaultLabel(LOCTEXT("NameColumnLabel", "Name")) .FillWidth(0.5f) )
400 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(SDMXFixtureTypeFunctionsEditor::FCollumnID::Attribute) .DefaultLabel(LOCTEXT("AttributeColumnLabel", "Attribute")) .FillWidth(0.5f) )
407 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(SDMXFixtureTypeFunctionsEditor::FCollumnID::DeleteAttribute) .DefaultLabel(FText()) .FixedWidth(DeleteAttributeColumnWidth) )
415 Если (const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>())
417   Объявляет — const float NameColumnWidth = EditorSettings->FixtureTypeFunctionsEditorSettings.NameColumnWidth;
418   Если (NameColumnWidth > 10.f)
420     Вызывает HeaderRow->SetColumnWidth("Name", NameColumnWidth)
423   Объявляет — const float AttributeColumnWidth = EditorSettings->FixtureTypeFunctionsEditorSettings.AttributeColumnWidth;
424   Если (AttributeColumnWidth > 10.f)
426     Вызывает HeaderRow->SetColumnWidth(SDMXFixtureTypeFunctionsEditor::FCollumnID::Attribute, AttributeColumnWidth)
430 Возвращает HeaderRow.ToSharedRef()
```

<a id="sym-868063"></a>

## SDMXFixtureTypeFunctionsEditor::SaveHeaderRowSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 433 · function

```
void SDMXFixtureTypeFunctionsEditor::SaveHeaderRowSettings()
```

AST · строки 433–453

```
435 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
436 Если (HeaderRow.IsValid() && EditorSettings)
438   Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
440     Если (Column.ColumnId == SDMXFixtureTypeFunctionsEditor::FCollumnID::Name)
442       Записывает в EditorSettings->FixtureTypeFunctionsEditorSettings.NameColumnWidth значение Column.Width.Get()
445     Иначе
445       Если (Column.ColumnId == SDMXFixtureTypeFunctionsEditor::FCollumnID::Attribute)
447         Записывает в EditorSettings->FixtureTypeFunctionsEditorSettings.AttributeColumnWidth значение Column.Width.Get()
451   Вызывает EditorSettings->SaveConfig()
```

<a id="sym-868064"></a>

## SDMXFixtureTypeFunctionsEditor::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 455 · function

```
TSharedRef<ITableRow> SDMXFixtureTypeFunctionsEditor::OnGenerateRow(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 455–475

```
457 Если (InItem->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix)
459   Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem> MatrixItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem>(InItem);
460   Объявляет — TSharedRef<SDMXFixtureTypeFunctionsEditorMatrixRow> MatrixRow = SNew(SDMXFixtureTypeFunctionsEditorMatrixRow, OwnerTable, MatrixItem.ToSharedRef());
462   Возвращает MatrixRow
464 Иначе
466   Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(InItem);
467   Объявляет — TSharedRef<SDMXFixtureTypeFunctionsEditorFunctionRow> FunctionRow = SNew(SDMXFixtureTypeFunctionsEditorFunctionRow, OwnerTable, FunctionItem.ToSharedRef()) .IsSelected(this, &SDMXFixtureTypeFunctionsEditor::IsItemSelectedExclusively, InItem);
471   Вызывает FunctionRows.Add(FunctionRow)
473   Возвращает FunctionRow
```

<a id="sym-868065"></a>

## SDMXFixtureTypeFunctionsEditor::IsItemSelectedExclusively

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 477 · function

```
bool SDMXFixtureTypeFunctionsEditor::IsItemSelectedExclusively(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> InItem) const
```

AST · строки 477–482

```
479 Возвращает ListView->GetNumItemsSelected() == 1 && ListView->IsItemSelected(InItem)
```

<a id="sym-868066"></a>

## SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 484 · function

```
void SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> NewlySelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 484–520

```
486 Если (SelectInfo != ESelectInfo::Direct)
488   Объявляет — const TArray<int32> SelectedFunctionIndicies = GetSelectionAsFunctionIndices();
490   Если (SelectedFunctionIndicies.IsEmpty())
493     Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> ItemsToSelect;
494     Вызывает Algo::CopyIf(ListSource, ItemsToSelect, [&SelectedFunctionIndicies](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { if (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function) { const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item); return SelectedFunctionIndicies.Contains(FunctionItem->GetFunctionIndex()); } return false; })
505     Если (ItemsToSelect.Num() > 0)
507       Вызывает ListView->SetItemSelection(ItemsToSelect, true)
510   Иначе
512     Объявляет — const bool bMatrixSelected = IsMatrixSelected();
513     Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(SelectedFunctionIndicies, bMatrixSelected)
516 Иначе
518   Вызывает ListView->RequestScrollIntoView(NewlySelectedItem)
```

<a id="sym-868067"></a>

## SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged::__anon8553ab760402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 495 · function

```
SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged::__anon8553ab760402(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 495–503

```
494 Захват лямбды — [&SelectedFunctionIndicies]
496 Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function)
498   Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
499   Возвращает SelectedFunctionIndicies.Contains(FunctionItem->GetFunctionIndex())
502 Возвращает false
```

<a id="sym-868068"></a>

## SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 522 · function

```
void SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged()
```

AST · строки 522–559

```
524 Объявляет — const TArray<int32> SelectedFunctionIndices = FixtureTypeSharedData->GetSelectedFunctionIndices();
525 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> NewSelection;
526 Перебор — for (int32 SelectedFunctionIndex : SelectedFunctionIndices)
528   Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>* SelectedItemPtr = Algo::FindByPredicate(ListSource, [SelectedFunctionIndex](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { if (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function) { const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item); return FunctionItem->GetFunctionIndex() == SelectedFunctionIndex; } return false; });
538   Если (SelectedItemPtr)
540     Вызывает NewSelection.Add(*SelectedItemPtr)
544 Если (FixtureTypeSharedData->IsFixtureMatrixSelected())
546   Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>* SelectedItemPtr = Algo::FindByPredicate(ListSource, [](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { return Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix; });
551   Если (SelectedItemPtr)
553     Вызывает NewSelection.Add(*SelectedItemPtr)
557 Вызывает ListView->ClearSelection()
558 Вызывает ListView->SetItemSelection(NewSelection, true, ESelectInfo::Direct)
```

<a id="sym-868069"></a>

## SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged::__anon8553ab760502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 529 · function

```
SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged::__anon8553ab760502(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 529–536

```
528 Захват лямбды — [SelectedFunctionIndex]
530 Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function)
532   Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
533   Возвращает FunctionItem->GetFunctionIndex() == SelectedFunctionIndex
535 Возвращает false
```

<a id="sym-868070"></a>

## SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged::__anon8553ab760602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 547 · function

```
SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged::__anon8553ab760602(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — []
548 Возвращает Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix
```

<a id="sym-868071"></a>

## SDMXFixtureTypeFunctionsEditor::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 561 · function

```
void SDMXFixtureTypeFunctionsEditor::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 561–566

```
563 Записывает в SearchText значение InSearchText
565 Вызывает RebuildList()
```

<a id="sym-868072"></a>

## SDMXFixtureTypeFunctionsEditor::GetSelectionAsFunctionIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 568 · function

```
TArray<int32> SDMXFixtureTypeFunctionsEditor::GetSelectionAsFunctionIndices() const
```

AST · строки 568–587

```
570 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
571 Вызывает ListView->GetSelectedItems(SelectedItems)
573 Объявляет — TArray<int32> SelectedFunctionIndices;
574 Перебор — for (const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item : SelectedItems)
576   Если (Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Function)
578     Объявляет — TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> FunctionItem = StaticCastSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem>(Item);
579     Если (FunctionItem->GetFunctionIndex() != INDEX_NONE)
581       Вызывает SelectedFunctionIndices.Add(FunctionItem->GetFunctionIndex())
586 Возвращает SelectedFunctionIndices
```

<a id="sym-868073"></a>

## SDMXFixtureTypeFunctionsEditor::IsMatrixSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 589 · function

```
bool SDMXFixtureTypeFunctionsEditor::IsMatrixSelected() const
```

AST · строки 589–600

```
591 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
592 Вызывает ListView->GetSelectedItems(SelectedItems)
594 Объявляет — const bool bSelectedItemsContainMatrix = SelectedItems.ContainsByPredicate([](const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item) { return Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix; });
599 Возвращает bSelectedItemsContainMatrix
```

<a id="sym-868074"></a>

## SDMXFixtureTypeFunctionsEditor::IsMatrixSelected::__anon8553ab760702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 595 · function

```
SDMXFixtureTypeFunctionsEditor::IsMatrixSelected::__anon8553ab760702(const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& Item)
```

Лямбда AST · строки 595–597

```
594 Захват лямбды — []
596 Возвращает Item->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix
```

<a id="sym-868075"></a>

## SDMXFixtureTypeFunctionsEditor::OnListContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 602 · function

```
TSharedPtr<SWidget> SDMXFixtureTypeFunctionsEditor::OnListContextMenuOpening()
```

AST · строки 602–619

```
604 Объявляет — const bool bCloseWindowAfterMenuSelection = true;
605 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, CommandList);
607 Вызывает MenuBuilder.BeginSection("BasicOperations")
609 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
610 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
611 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
612 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
613 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
614 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
616 Вызывает MenuBuilder.EndSection()
618 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-868076"></a>

## SDMXFixtureTypeFunctionsEditor::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 621 · function

```
void SDMXFixtureTypeFunctionsEditor::RegisterCommands()
```

AST · строки 621–658

```
624 Если (!CommandList.IsValid())
626   Записывает в CommandList значение MakeShared<FUICommandList>()
628   Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnCutSelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanCutItems)) )
633   Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnCopySelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanCopyItems)) )
638   Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnPasteItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanPasteItems)) )
643   Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnDuplicateItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanDuplicateItems)) )
648   Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnDeleteItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanDeleteItems)) )
653   Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::OnRenameItem), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeFunctionsEditor::CanRenameItem)) )
```

<a id="sym-868077"></a>

## SDMXFixtureTypeFunctionsEditor::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 660 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanCutItems() const
```

AST · строки 660–671

```
662 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
663 Вызывает ListView->GetSelectedItems(SelectedItems)
664 Если (SelectedItems.Num() == 1 && SelectedItems[0]->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix)
666   Возвращает false
669 Объявляет — const int32 NumSelectedItems = ListView->GetNumItemsSelected();
670 Возвращает NumSelectedItems == 1
```

<a id="sym-868078"></a>

## SDMXFixtureTypeFunctionsEditor::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 673 · function

```
void SDMXFixtureTypeFunctionsEditor::OnCutSelectedItems()
```

AST · строки 673–680

```
675 Объявляет — const int32 NumSelectedItems = ListView->GetNumItemsSelected();
676 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CutFunctionTransaction", "Cut Function"));
678 Вызывает OnCopySelectedItems()
679 Вызывает OnDeleteItems()
```

<a id="sym-868079"></a>

## SDMXFixtureTypeFunctionsEditor::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 682 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanCopyItems() const
```

AST · строки 682–692

```
684 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
685 Вызывает ListView->GetSelectedItems(SelectedItems)
686 Если (SelectedItems.Num() == 1 && SelectedItems[0]->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix)
688   Возвращает false
691 Возвращает FixtureTypeSharedData->CanCopyFunctionsToClipboard()
```

<a id="sym-868080"></a>

## SDMXFixtureTypeFunctionsEditor::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 694 · function

```
void SDMXFixtureTypeFunctionsEditor::OnCopySelectedItems()
```

Передаёт управление FixtureTypeSharedData->CopyFunctionsToClipboard без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает FixtureTypeSharedData->CopyFunctionsToClipboard()
```

<a id="sym-868081"></a>

## SDMXFixtureTypeFunctionsEditor::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 699 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanPasteItems() const
```

Возвращает результат FixtureTypeSharedData->CanPasteFunctionsFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает FixtureTypeSharedData->CanPasteFunctionsFromClipboard()
```

<a id="sym-868082"></a>

## SDMXFixtureTypeFunctionsEditor::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 704 · function

```
void SDMXFixtureTypeFunctionsEditor::OnPasteItems()
```

AST · строки 704–712

```
706 Объявляет — TArray<int32> NewlyAddedFunctionIndices;
707 Вызывает FixtureTypeSharedData->PasteFunctionsFromClipboard(NewlyAddedFunctionIndices)
710 Объявляет — constexpr bool bSelectMatrix = false;
711 Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(NewlyAddedFunctionIndices, bSelectMatrix)
```

<a id="sym-868083"></a>

## SDMXFixtureTypeFunctionsEditor::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 714 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanDuplicateItems() const
```

AST · строки 714–718

```
716 Объявляет — const int32 NumSelectedItems = ListView->GetNumItemsSelected();
717 Возвращает NumSelectedItems > 0
```

<a id="sym-868084"></a>

## SDMXFixtureTypeFunctionsEditor::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 720 · function

```
void SDMXFixtureTypeFunctionsEditor::OnDuplicateItems()
```

AST · строки 720–745

```
722 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
723 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Duplicate Functions, but many or no Fixture Type is selected. This should not be possible.")))
725   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
727     Объявляет — const TArray<int32>& SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
728     Если (ensureMsgf(SelectedModeIndices.Num() == 1, TEXT("Trying to Duplicate Functions, but many or no Mode is selected. This should not be possible.")))
730       Объявляет — const FText TransactionText = FText::Format(LOCTEXT("DuplicateFunctionTransaction", "Duplicate Fixture {0}|plural(one=Function, other=Functions)"), GetSelectionAsFunctionIndices().Num());
731       Объявляет — const FScopedTransaction DuplicateFunctionTransaction(TransactionText);
732       Вызывает FixtureType->PreEditChange(FDMXFixtureMode::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions)))
734       Объявляет — TArray<int32> NewlyAddedFunctionIndices;
735       Вызывает FixtureType->DuplicateFunctions(SelectedModeIndices[0], GetSelectionAsFunctionIndices(), NewlyAddedFunctionIndices)
737       Вызывает FixtureType->PostEditChange()
740       Объявляет — constexpr bool bSelectMatrix = false;
741       Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(NewlyAddedFunctionIndices, bSelectMatrix)
```

<a id="sym-868085"></a>

## SDMXFixtureTypeFunctionsEditor::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 747 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanDeleteItems() const
```

AST · строки 747–751

```
749 Объявляет — const int32 NumSelectedItems = ListView->GetNumItemsSelected();
750 Возвращает NumSelectedItems > 0
```

<a id="sym-868086"></a>

## SDMXFixtureTypeFunctionsEditor::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 753 · function

```
void SDMXFixtureTypeFunctionsEditor::OnDeleteItems()
```

AST · строки 753–810

```
755 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
756 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Delete Functions, but many or no Fixture Type is selected. This should not be possible.")))
758   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
760     Объявляет — const TArray<int32>& SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
761     Если (ensureMsgf(SelectedModeIndices.Num() == 1 && FixtureType->Modes.IsValidIndex(SelectedModeIndices[0]), TEXT("Trying to Delete Functions, but many or no Mode is selected. This should not be possible.")))
763       Объявляет — FDMXFixtureMode& Mode = FixtureType->Modes[SelectedModeIndices[0]];
765       Объявляет — const TArray<int32>& SelectedFunctionIndices = GetSelectionAsFunctionIndices();
766       Объявляет — const bool bMatrixSelected = IsMatrixSelected();
768       Если (SelectedFunctionIndices.Num() > 0 || bMatrixSelected)
771         Объявляет — const FText TransactionText = [SelectedFunctionIndices, bMatrixSelected]() { if (SelectedFunctionIndices.Num() > 0 && bMatrixSelected) { return FText::Format(LOCTEXT("DeleteFunctionAndMatrixTransaction", "Delete Fixture {0}|plural(one=Function, other=Functions) and Matrix"), SelectedFunctionIndices.Num()); } else if (SelectedFunctionIndices.Num() > 0) { return FText::Format(LOCTEXT("DeleteFunctionTransaction", "Delete Fixture {0}|plural(one=Function, other=Functions)"), SelectedFunctionIndices.Num()); } else if (bMatrixSelected) { return LOCTEXT("DeleteMatrixTransaction", "Delete Fixture Matrix"); } return FText::GetEmpty(); }();
789         Если (!TransactionText.IsEmpty())
791           Объявляет — const FScopedTransaction DeleteFunctionTransaction(TransactionText);
792           Вызывает FixtureType->PreEditChange(FDMXFixtureMode::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions)))
794           Если (SelectedFunctionIndices.Num() > 0)
796             Вызывает FixtureType->RemoveFunctions(SelectedModeIndices[0], GetSelectionAsFunctionIndices())
799           Если (bMatrixSelected)
801             Записывает в Mode.bFixtureMatrixEnabled значение false
804           Вызывает FixtureType->PostEditChange()
```

<a id="sym-868087"></a>

## SDMXFixtureTypeFunctionsEditor::OnDeleteItems::__anon8553ab760802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 772 · function

```
SDMXFixtureTypeFunctionsEditor::OnDeleteItems::__anon8553ab760802()
```

Лямбда AST · строки 772–786

```
771 Захват лямбды — [SelectedFunctionIndices, bMatrixSelected]
773 Если (SelectedFunctionIndices.Num() > 0 && bMatrixSelected)
775   Возвращает FText::Format(LOCTEXT("DeleteFunctionAndMatrixTransaction", "Delete Fixture {0}|plural(one=Function, other=Functions) and Matrix"), SelectedFunctionIndices.Num())
777 Иначе
777   Если (SelectedFunctionIndices.Num() > 0)
779     Возвращает FText::Format(LOCTEXT("DeleteFunctionTransaction", "Delete Fixture {0}|plural(one=Function, other=Functions)"), SelectedFunctionIndices.Num())
781   Иначе
781     Если (bMatrixSelected)
783       Возвращает LOCTEXT("DeleteMatrixTransaction", "Delete Fixture Matrix")
785 Возвращает FText::GetEmpty()
```

<a id="sym-868088"></a>

## SDMXFixtureTypeFunctionsEditor::CanRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 812 · function

```
bool SDMXFixtureTypeFunctionsEditor::CanRenameItem() const
```

AST · строки 812–822

```
814 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedItems;
815 Вызывает ListView->GetSelectedItems(SelectedItems)
816 Если (SelectedItems.Num() != 1 || SelectedItems[0]->GetType() == FDMXFixtureTypeFunctionsEditorItemBase::EItemType::Matrix)
818   Возвращает false
821 Возвращает true
```

<a id="sym-868089"></a>

## SDMXFixtureTypeFunctionsEditor::OnRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 824 · function

```
void SDMXFixtureTypeFunctionsEditor::OnRenameItem()
```

AST · строки 824–842

```
826 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>> SelectedFunctionItems;
827 Вызывает ListView->GetSelectedItems(SelectedFunctionItems)
829 Если (SelectedFunctionItems.Num() == 1)
831   Объявляет — const TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>& SelectedItem = SelectedFunctionItems[0];
832   Объявляет — const TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow>* SelectedRowPtr = Algo::FindByPredicate(FunctionRows, [SelectedItem](const TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow>& FunctionRow) { return FunctionRow->GetFunctionItem() == SelectedItem; });
837   Если (SelectedRowPtr)
839     Вызывает (*SelectedRowPtr)->EnterFunctionNameEditingMode()
```

<a id="sym-868090"></a>

## SDMXFixtureTypeFunctionsEditor::OnRenameItem::__anon8553ab760902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.cpp, строка 833 · function

```
SDMXFixtureTypeFunctionsEditor::OnRenameItem::__anon8553ab760902(const TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow>& FunctionRow)
```

Лямбда AST · строки 833–835

```
832 Захват лямбды — [SelectedItem]
834 Возвращает FunctionRow->GetFunctionItem() == SelectedItem
```

<a id="sym-868091"></a>

## SDMXFixtureTypeFunctionsEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 42 · function

```
SDMXFixtureTypeFunctionsEditor::SLATE_BEGIN_ARGS(SDMXFixtureTypeFunctionsEditor)
```

AST · строки 42–43

```
43 Пустое тело функции.
```

<a id="sym-868092"></a>

## SDMXFixtureTypeFunctionsEditor::~SDMXFixtureTypeFunctionsEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 48 · prototype

```
SLATE_END_ARGS () SDMXFixtureTypeFunctionsEditor::~SDMXFixtureTypeFunctionsEditor()
```

Комментарий исходника

```
Destructor
```

<a id="sym-868093"></a>

## SDMXFixtureTypeFunctionsEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 51 · prototype

```
void SDMXFixtureTypeFunctionsEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

[Разбор связанной реализации](symbols-0869.md#sym-868053)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-868094"></a>

## SDMXFixtureTypeFunctionsEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 55 · prototype

```
FReply SDMXFixtureTypeFunctionsEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868054)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-868095"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 60 · prototype

```
void SDMXFixtureTypeFunctionsEditor::RebuildList()
```

[Разбор связанной реализации](symbols-0869.md#sym-868055)

Комментарий исходника

```
Rebuilds the Functions List
```

<a id="sym-868096"></a>

## SDMXFixtureTypeFunctionsEditor::RebuildListSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 63 · prototype

```
void SDMXFixtureTypeFunctionsEditor::RebuildListSource()
```

[Разбор связанной реализации](symbols-0869.md#sym-868058)

Комментарий исходника

```
Rebuilds the List Source
```

<a id="sym-868097"></a>

## SDMXFixtureTypeFunctionsEditor::UpdateItemsStatus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 66 · prototype

```
void SDMXFixtureTypeFunctionsEditor::UpdateItemsStatus()
```

[Разбор связанной реализации](symbols-0869.md#sym-868059)

Комментарий исходника

```
Updates the Status of each Item
```

<a id="sym-868098"></a>

## SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 69 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868060)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-868099"></a>

## SDMXFixtureTypeFunctionsEditor::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 72 · prototype

```
TSharedRef<SHeaderRow> SDMXFixtureTypeFunctionsEditor::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0869.md#sym-868062)

Комментарий исходника

```
Generates a heaer row for the Function List
```

<a id="sym-868100"></a>

## SDMXFixtureTypeFunctionsEditor::SaveHeaderRowSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 75 · prototype

```
void SDMXFixtureTypeFunctionsEditor::SaveHeaderRowSettings()
```

[Разбор связанной реализации](symbols-0869.md#sym-868063)

Комментарий исходника

```
Saves header row settings in project settings
```

<a id="sym-868101"></a>

## SDMXFixtureTypeFunctionsEditor::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 78 · prototype

```
TSharedRef<ITableRow> SDMXFixtureTypeFunctionsEditor::OnGenerateRow(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868064)

Комментарий исходника

```
Generates a row in the List of Functions
```

<a id="sym-868102"></a>

## SDMXFixtureTypeFunctionsEditor::IsItemSelectedExclusively

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 81 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::IsItemSelectedExclusively(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> InItem) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868065)

Комментарий исходника

```
Returns true if the item is selected
```

<a id="sym-868103"></a>

## SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 84 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnListSelectionChanged(TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase> NewlySelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868066)

Комментарий исходника

```
Called when the selelction in the list changed
```

<a id="sym-868104"></a>

## SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 87 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnSharedDataFunctionOrMatrixSelectionChanged()
```

[Разбор связанной реализации](symbols-0869.md#sym-868068)

Комментарий исходника

```
Called when the selected Function or Matrix in Fixture Type Shared Data Changed
```

<a id="sym-868105"></a>

## SDMXFixtureTypeFunctionsEditor::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 90 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0869.md#sym-868071)

Комментарий исходника

```
Called when the Search Text changed
```

<a id="sym-868106"></a>

## SDMXFixtureTypeFunctionsEditor::GetSelectionAsFunctionIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 93 · prototype

```
TArray<int32> SDMXFixtureTypeFunctionsEditor::GetSelectionAsFunctionIndices() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868072)

Комментарий исходника

```
Returns the selected Function Indices in the Mode's Function array
```

<a id="sym-868107"></a>

## SDMXFixtureTypeFunctionsEditor::IsMatrixSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 96 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::IsMatrixSelected() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868073)

Комментарий исходника

```
Returns true if the Matrix is selected
```

<a id="sym-868108"></a>

## SDMXFixtureTypeFunctionsEditor::OnListContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 99 · prototype

```
TSharedPtr<SWidget> SDMXFixtureTypeFunctionsEditor::OnListContextMenuOpening()
```

[Разбор связанной реализации](symbols-0869.md#sym-868075)

Комментарий исходника

```
Called when the context menu of the list is opening
```

<a id="sym-868109"></a>

## SDMXFixtureTypeFunctionsEditor::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 131 · prototype

```
void SDMXFixtureTypeFunctionsEditor::RegisterCommands()
```

[Разбор связанной реализации](symbols-0869.md#sym-868076)

Комментарий исходника

```
Registers the commands
```

<a id="sym-868110"></a>

## SDMXFixtureTypeFunctionsEditor::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 133 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanCutItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868077)

<a id="sym-868111"></a>

## SDMXFixtureTypeFunctionsEditor::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 134 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnCutSelectedItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868078)

<a id="sym-868112"></a>

## SDMXFixtureTypeFunctionsEditor::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 135 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanCopyItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868079)

<a id="sym-868113"></a>

## SDMXFixtureTypeFunctionsEditor::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 136 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnCopySelectedItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868080)

<a id="sym-868114"></a>

## SDMXFixtureTypeFunctionsEditor::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 137 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanPasteItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868081)

<a id="sym-868115"></a>

## SDMXFixtureTypeFunctionsEditor::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 138 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnPasteItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868082)

<a id="sym-868116"></a>

## SDMXFixtureTypeFunctionsEditor::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 139 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanDuplicateItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868083)

<a id="sym-868117"></a>

## SDMXFixtureTypeFunctionsEditor::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 140 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnDuplicateItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868084)

<a id="sym-868118"></a>

## SDMXFixtureTypeFunctionsEditor::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 141 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanDeleteItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868085)

<a id="sym-868119"></a>

## SDMXFixtureTypeFunctionsEditor::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 142 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnDeleteItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868086)

<a id="sym-868120"></a>

## SDMXFixtureTypeFunctionsEditor::CanRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 143 · prototype

```
bool SDMXFixtureTypeFunctionsEditor::CanRenameItem() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868088)

<a id="sym-868121"></a>

## SDMXFixtureTypeFunctionsEditor::OnRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditor.h, строка 144 · prototype

```
void SDMXFixtureTypeFunctionsEditor::OnRenameItem()
```

[Разбор связанной реализации](symbols-0869.md#sym-868089)

<a id="sym-868122"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.cpp, строка 23 · function

```
void SDMXFixtureTypeFunctionsEditorCategoryRow::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 23–85

```
25 Записывает в WeakDMXEditor значение InDMXEditor
26 Записывает в SharedData значение InDMXEditor->GetFixtureTypeSharedData()
28 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .Padding(3.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // Search box SNew(SSearchBox) .HintText(LOCTEXT("SearchModesHint", "Search")) .OnTextChanged(InArgs._OnSearchTextChanged) ] // 'Add Function' Button + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoWidth() .Padding(10.f, 2.f, 2.f, 2.f) [ SNew(SButton) .IsEnabled(this, &SDMXFixtureTypeFunctionsEditorCategoryRow::GetIsAddFunctionButtonEnabled) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(this, &SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonTooltipText) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXFixtureTypeFunctionsEditorCategoryRow::OnAddFunctionButtonClicked) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 1.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(STextBlock) .Text(this, &SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonText) ] ] ] ] ]
```

<a id="sym-868123"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetIsAddFunctionButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.cpp, строка 87 · function

```
bool SDMXFixtureTypeFunctionsEditorCategoryRow::GetIsAddFunctionButtonEnabled() const
```

AST · строки 87–93

```
89 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
90 Объявляет — const TArray<int32>& SelectedModeIndices = SharedData->GetSelectedModeIndices();
92 Возвращает SelectedFixtureTypes.Num() == 1 && SelectedModeIndices.Num() == 1
```

<a id="sym-868124"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.cpp, строка 95 · function

```
FText SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonTooltipText() const
```

AST · строки 95–103

```
97 Если (GetIsAddFunctionButtonEnabled())
99   Возвращает FDMXEditorCommands::Get().AddNewFixtureTypeMode->GetDescription()
102 Возвращает LOCTEXT("AddFunctionButtonDisabledTooltip", "Please select a single Mode to add a Function to it.")
```

<a id="sym-868125"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::OnAddFunctionButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.cpp, строка 105 · function

```
FReply SDMXFixtureTypeFunctionsEditorCategoryRow::OnAddFunctionButtonClicked() const
```

AST · строки 105–134

```
107 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
108 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Add Function, but many or no Fixture Type is selected. This should not be possible.")))
110   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
112     Объявляет — const TArray<int32>& SelectedModeIndices = SharedData->GetSelectedModeIndices();
113     Если (ensureMsgf(SelectedModeIndices.Num() == 1, TEXT("Trying to Add Function, but many or no Mode is selected. This should not be possible.")))
115       Объявляет — const FScopedTransaction AddFunctionTransaction(LOCTEXT("AddFunctionTransaction", "Add Fixture Function"));
116       Вызывает FixtureType->PreEditChange(FDMXFixtureMode::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMode, Functions)))
118       Объявляет — const int32 NewFunctionIndex = FixtureType->AddFunction(SelectedModeIndices[0]);
120       Вызывает FixtureType->PostEditChange()
122       Если (NewFunctionIndex != INDEX_NONE)
124         Объявляет — constexpr bool bMatrixSelected = false;
125         Вызывает SharedData->SetFunctionAndMatrixSelection(TArray<int32>({ NewFunctionIndex }), bMatrixSelected)
128       Возвращает FReply::Handled()
133 Возвращает FReply::Unhandled()
```

<a id="sym-868126"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.cpp, строка 136 · function

```
FText SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonText() const
```

AST · строки 136–144

```
138 Если (GetIsAddFunctionButtonEnabled())
140   Возвращает FDMXEditorCommands::Get().AddNewModeFunction->GetLabel()
143 Возвращает LOCTEXT("AddFunctionButtonDisabled", "Please select a single Mode to add a Function to it.")
```

<a id="sym-868127"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 18 · function

```
SDMXFixtureTypeFunctionsEditorCategoryRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeFunctionsEditorCategoryRow)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-868128"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 22 · prototype

```
SDMXFixtureTypeFunctionsEditorCategoryRow::SLATE_EVENT(FOnTextChanged,OnSearchTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the search text changed
```

<a id="sym-868129"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetIsAddFunctionButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 31 · prototype

```
bool SDMXFixtureTypeFunctionsEditorCategoryRow::GetIsAddFunctionButtonEnabled() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868123)

Комментарий исходника

```
Called to determine wether the 'Add New Mode' button is enabled
```

<a id="sym-868130"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 34 · prototype

```
FText SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868124)

Комментарий исходника

```
Called to get the tooltip text of the 'Add New Mode' button
```

<a id="sym-868131"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::OnAddFunctionButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 37 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorCategoryRow::OnAddFunctionButtonClicked() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868125)

Комментарий исходника

```
Called when the 'Add New Mode' button was clicked
```

<a id="sym-868132"></a>

## SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorCategoryRow.h, строка 40 · prototype

```
FText SDMXFixtureTypeFunctionsEditorCategoryRow::GetAddFunctionButtonText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868126)

Комментарий исходника

```
Called to get the text of the 'Add New Mode' button
```

<a id="sym-868133"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 25 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FDMXFixtureTypeFunctionsEditorFunctionItem> & InFunctionItem)
```

AST · строки 25–37

```
27 Записывает в FunctionItem значение InFunctionItem
28 Записывает в IsSelected значение InArgs._IsSelected
30 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>::Construct( FSuperRowType::FArguments() .OnDrop(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDrop) .OnDragEnter(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragEnter) .OnDragLeave(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragLeave), OwnerTable )
```

<a id="sym-868134"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::EnterFunctionNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 39 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::EnterFunctionNameEditingMode()
```

Передаёт управление FunctionNameEditableTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает FunctionNameEditableTextBlock->EnterEditingMode()
```

<a id="sym-868135"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 44 · function

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 44–60

```
46 Объявляет — const bool bLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
47 Объявляет — const TSharedPtr<ITypedTableView<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>> OwnerTable = OwnerTablePtr.Pin();
49 Если (bLeftMouseButton && OwnerTable.IsValid())
51   Если (OwnerTable->Private_GetNumSelectedItems() == 1)
53     Объявляет — TSharedRef<FDMXFixtureFunctionDragDropOp> DragDropOp = MakeShared<FDMXFixtureFunctionDragDropOp>(SharedThis(this));
55     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
59 Возвращает FReply::Unhandled()
```

<a id="sym-868136"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 62 · function

```
TSharedRef<SWidget> SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 62–201

```
64 Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Status)
66   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([this]() { if (!FunctionItem->ErrorStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Error"); } if (!FunctionItem->WarningStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Warning"); } static const FSlateBrush EmptyBrush = FSlateNoResource(); return &EmptyBrush; }) .ToolTipText_Lambda([this]() { if (!FunctionItem->ErrorStatus.IsEmpty()) { return FunctionItem->ErrorStatus; } else if (!FunctionItem->WarningStatus.IsEmpty()) { return FunctionItem->WarningStatus; } return FText::GetEmpty(); }) ]
102 Иначе
102   Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Channel)
104     Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(StartingChannelEditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { const int32 StartingChannel = FunctionItem->GetStartingChannel(); return FText::AsNumber(StartingChannel); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .IsReadOnly(false) .OnVerifyTextChanged(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyStartingChannelChanged) .OnTextCommitted(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnStartingChannelCommitted) .IsSelected(IsSelected) ]
124   Иначе
124     Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Name)
126       Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(FunctionNameEditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { const FText FunctionName = FunctionItem->GetFunctionName(); if (FunctionItem->HasValidAttribute()) { return FunctionName; } else if (!FunctionName.IsEmpty()) { return FText::Format(LOCTEXT("InvalidAttributeFunctionName", "<{0}>"), FunctionItem->GetFunctionName()); } else { return LOCTEXT("InvalidAttributeFunctionName2", "<Unnamed>"); } }) .IsEnabled_Lambda([this]() { return FunctionItem->HasValidAttribute(); }) .ToolTipText_Lambda([this] { return LOCTEXT("InvalidAttributeFunctionNameTooltip", "Empty Channel - No Attribute Set"); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .IsReadOnly(false) .OnVerifyTextChanged(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyFunctionNameChanged) .OnTextCommitted(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnFunctionNameCommitted) .IsSelected(IsSelected) ]
165     Иначе
165       Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Attribute)
167         Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SNameListPicker) .OptionsSource(MakeAttributeLambda(&FDMXAttributeName::GetPredefinedValues)) .Value(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::GetAttributeName) .bDisplayWarningIcon(true) .OnValueChanged(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnUserChangedAttributeName) ]
181       Иначе
181         Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::DeleteAttribute)
183           Возвращает SNew(SButton) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SDMXFixtureTypeFunctionsEditorFunctionRow::OnDeleteAttributeClicked) .ToolTipText(LOCTEXT("RemoveCellAttributeTooltip", "Removes the Cell Attribute")) .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ]
200 Возвращает SNullWidget::NullWidget
```

<a id="sym-868137"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 73 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540102()
```

Лямбда AST · строки 73–86

```
72 Захват лямбды — [this]
74 Если (!FunctionItem->ErrorStatus.IsEmpty())
76   Возвращает FAppStyle::GetBrush("Icons.Error")
79 Если (!FunctionItem->WarningStatus.IsEmpty())
81   Возвращает FAppStyle::GetBrush("Icons.Warning")
84 Объявляет — static const FSlateBrush EmptyBrush = FSlateNoResource();
85 Возвращает &EmptyBrush
```

<a id="sym-868138"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 88 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540202()
```

Лямбда AST · строки 88–99

```
87 Захват лямбды — [this]
89 Если (!FunctionItem->ErrorStatus.IsEmpty())
91   Возвращает FunctionItem->ErrorStatus
93 Иначе
93   Если (!FunctionItem->WarningStatus.IsEmpty())
95     Возвращает FunctionItem->WarningStatus
98 Возвращает FText::GetEmpty()
```

<a id="sym-868139"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 113 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540302()
```

Лямбда AST · строки 113–116

```
112 Захват лямбды — [this]
114 Объявляет — const int32 StartingChannel = FunctionItem->GetStartingChannel();
115 Возвращает FText::AsNumber(StartingChannel)
```

<a id="sym-868140"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 135 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540402()
```

Лямбда AST · строки 135–149

```
134 Захват лямбды — [this]
136 Объявляет — const FText FunctionName = FunctionItem->GetFunctionName();
137 Если (FunctionItem->HasValidAttribute())
139   Возвращает FunctionName
141 Иначе
141   Если (!FunctionName.IsEmpty())
143     Возвращает FText::Format(LOCTEXT("InvalidAttributeFunctionName", "<{0}>"), FunctionItem->GetFunctionName())
145   Иначе
147     Возвращает LOCTEXT("InvalidAttributeFunctionName2", "<Unnamed>")
```

<a id="sym-868141"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 151 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540502()
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [this]
152 Возвращает FunctionItem->HasValidAttribute()
```

<a id="sym-868142"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 155 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn::__anonf94ae1540602
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [this]
156 Возвращает LOCTEXT("InvalidAttributeFunctionNameTooltip", "Empty Channel - No Attribute Set")
```

<a id="sym-868143"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 203 · function

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 203–270

```
205 Если (const TSharedPtr<FDMXFixtureFunctionDragDropOp> FixtureFunctionDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureFunctionDragDropOp>())
207   Если (const TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow> DroppedRow = FixtureFunctionDragDropOp->Row.Pin())
209     Если (const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> DroppedItem = DroppedRow->GetFunctionItem())
211       Если (const TSharedPtr<FDMXFixtureTypeSharedData>& SharedData = DroppedItem->GetFixtureTypeSharedData())
213         Если (UDMXEntityFixtureType* ParentFixtureType = DroppedItem->GetFixtureType().Get())
216           Если (FunctionItem->GetDMXEditor() == DroppedItem->GetDMXEditor())
218             Объявляет — const int32 FunctionToReorderIndex = DroppedRow->GetFunctionItem()->GetFunctionIndex();
219             Объявляет — const int32 InsertAtIndex = FunctionItem->GetFunctionIndex();
221             Объявляет — const FScopedTransaction ReorderFunctionTransaction(LOCTEXT("ReorderFunctionTransaction", "Reorder Fixture Function"));
222             Вызывает ParentFixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Channel)))
224             Вызывает ParentFixtureType->ReorderFunction(FunctionItem->GetModeIndex(), FunctionToReorderIndex, InsertAtIndex)
226             Вызывает ParentFixtureType->PostEditChange()
229             Объявляет — constexpr bool bMatrixSelected = false;
230             Вызывает SharedData->SetFunctionAndMatrixSelection(TArray<int32>({ InsertAtIndex }), bMatrixSelected)
232             Возвращает FReply::Handled()
239 Иначе
239   Если (const TSharedPtr<FDMXFixtureMatrixDragDropOp> FixtureMatrixDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureMatrixDragDropOp>())
241     Если (const TSharedPtr<SDMXFixtureTypeFunctionsEditorMatrixRow> DroppedRow = FixtureMatrixDragDropOp->Row.Pin())
243       Если (const TSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem> DroppedItem = DroppedRow->GetMatrixItem())
245         Если (const TSharedPtr<FDMXFixtureTypeSharedData>& SharedData = FunctionItem->GetFixtureTypeSharedData())
247           Если (UDMXEntityFixtureType* ParentFixtureType = DroppedItem->GetFixtureType().Get())
250             Если (FunctionItem->GetDMXEditor() == DroppedItem->GetDMXEditor())
252               Объявляет — const FScopedTransaction ReorderMatrixTransaction(LOCTEXT("ReorderMatrixTransaction", "Reorder Fixture Matrix"));
253               Вызывает ParentFixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMatrix, FirstCellChannel)))
255               Вызывает ParentFixtureType->ReorderMatrix(FunctionItem->GetModeIndex(), FunctionItem->GetFunctionIndex())
257               Вызывает ParentFixtureType->PostEditChange()
260               Объявляет — constexpr bool bMatrixSelected = true;
261               Вызывает SharedData->SetFunctionAndMatrixSelection(TArray<int32>(), bMatrixSelected)
269 Возвращает FReply::Unhandled()
```

<a id="sym-868144"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 272 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 272–280

```
274 Объявляет — const TSharedPtr<FDMXFixtureFunctionDragDropOp> FixtureFunctionDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureFunctionDragDropOp>();
275 Объявляет — const TSharedPtr<FDMXFixtureMatrixDragDropOp> FixtureMatrixDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureMatrixDragDropOp>();
276 Если (FixtureFunctionDragDropOp.IsValid() || FixtureMatrixDragDropOp.IsValid())
278   Записывает в bIsDragDropTarget значение true
```

<a id="sym-868145"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 282 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bIsDragDropTarget из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в bIsDragDropTarget значение false
```

<a id="sym-868146"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyStartingChannelChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 287 · function

```
bool SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyStartingChannelChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 287–302

```
289 Объявляет — FString StringValue = InNewText.ToString();
290 Объявляет — int32 Value;
291 Если (LexTryParseString<int32>(Value, *StringValue))
293   Если (Value > 0 && Value <= DMX_MAX_ADDRESS)
295     Возвращает true
299 Записывает в OutErrorMessage значение LOCTEXT("InvalidStartingChannelError", "Channel must be set to a value between 1 and 512")
301 Возвращает false
```

<a id="sym-868147"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnStartingChannelCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 304 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnStartingChannelCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 304–319

```
306 Объявляет — FString StringValue = InNewText.ToString();
307 Объявляет — int32 StartingChannel;
308 Если (LexTryParseString<int32>(StartingChannel, *StringValue))
310   Записывает в StartingChannel значение FMath::Clamp(StartingChannel, 1, DMX_MAX_ADDRESS)
311   Вызывает FunctionItem->SetStartingChannel(StartingChannel)
313 Иначе
315   Записывает в StartingChannel значение FunctionItem->GetStartingChannel()
318 Вызывает StartingChannelEditableTextBlock->SetText(FText::AsNumber(StartingChannel))
```

<a id="sym-868148"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyFunctionNameChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 321 · function

```
bool SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyFunctionNameChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 321–335

```
323 Объявляет — FText InvalidReason;
324 Объявляет — const bool bValidFunctionName = FunctionItem->IsValidFunctionName(InNewText, InvalidReason);
326 Если (bValidFunctionName)
328   Возвращает true
330 Иначе
332   Записывает в OutErrorMessage значение InvalidReason
333   Возвращает false
```

<a id="sym-868149"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnFunctionNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 337 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnFunctionNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 337–343

```
339 Объявляет — FText UniqueFunctionName;
340 Вызывает FunctionItem->SetFunctionName(InNewText, UniqueFunctionName)
342 Вызывает FunctionNameEditableTextBlock->SetText(UniqueFunctionName)
```

<a id="sym-868150"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 345 · function

```
FName SDMXFixtureTypeFunctionsEditorFunctionRow::GetAttributeName() const
```

AST · строки 345–348

```
347 Возвращает FunctionItem->GetAttributeName().Name
```

<a id="sym-868151"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnUserChangedAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 350 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnUserChangedAttributeName(FName NewValue)
```

AST · строки 350–366

```
352 Объявляет — FDMXAttributeName NewAttributeName;
353 Вызывает NewAttributeName.SetFromName(NewValue)
355 Вызывает FunctionItem->SetAttributeName(NewAttributeName)
358 Если (TSharedPtr<FDMXEditor> DMXEditor = FunctionItem->GetDMXEditor())
360   Если (TSharedPtr<FDMXFixtureTypeSharedData> SharedData = DMXEditor->GetFixtureTypeSharedData())
362     Объявляет — constexpr bool bMatrixSelected = false;
363     Вызывает SharedData->SetFunctionAndMatrixSelection({ FunctionItem->GetFunctionIndex() }, bMatrixSelected)
```

<a id="sym-868152"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnDeleteAttributeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.cpp, строка 368 · function

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnDeleteAttributeClicked()
```

AST · строки 368–373

```
370 Вызывает FunctionItem->DeleteFunction()
372 Возвращает FReply::Handled()
```

<a id="sym-868153"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 25 · function

```
SDMXFixtureTypeFunctionsEditorFunctionRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeFunctionsEditorFunctionRow)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-868154"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 29 · prototype

```
SDMXFixtureTypeFunctionsEditorFunctionRow::SLATE_EVENT(FIsSelected,IsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Callback to check if the row is selected (should be hooked up if a parent widget is handling selection or focus)
```

<a id="sym-868155"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::EnterFunctionNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 37 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::EnterFunctionNameEditingMode()
```

[Разбор связанной реализации](symbols-0869.md#sym-868134)

Комментарий исходника

```
Enters editing the Function name in its text box
```

<a id="sym-868156"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GetFunctionItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 40 · function

```
const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> SDMXFixtureTypeFunctionsEditorFunctionRow::GetFunctionItem() const
```

AST · строки 40–40

```
40 Возвращает FunctionItem
```

<a id="sym-868157"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::IsBeginDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 43 · function

```
bool SDMXFixtureTypeFunctionsEditorFunctionRow::IsBeginDragged() const
```

AST · строки 43–43

```
43 Возвращает bIsBeingDragged
```

<a id="sym-868158"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::SetIsBeingDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 46 · function

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::SetIsBeingDragged(bool bDragged)
```

Выполняет присваивание bIsBeingDragged из bDragged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в bIsBeingDragged значение bDragged
```

<a id="sym-868159"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 50 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868135)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868160"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 54 · prototype

```
TSharedRef<SWidget> SDMXFixtureTypeFunctionsEditorFunctionRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0869.md#sym-868136)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-868161"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 59 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868143)

Комментарий исходника

```
Called when a dragged row is dropped onto this row
```

<a id="sym-868162"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 62 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868144)

Комментарий исходника

```
Called when a dragged row enters this row
```

<a id="sym-868163"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 65 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868145)

Комментарий исходника

```
Called when a dragged row leaves this row
```

<a id="sym-868164"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyStartingChannelChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 68 · prototype

```
bool SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyStartingChannelChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0869.md#sym-868146)

Комментарий исходника

```
Called to verify the Starting Channel when the User is interactively changing it
```

<a id="sym-868165"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnStartingChannelCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 71 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnStartingChannelCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868147)

Комментарий исходника

```
Called when the Starting Channel was comitted
```

<a id="sym-868166"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyFunctionNameChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 74 · prototype

```
bool SDMXFixtureTypeFunctionsEditorFunctionRow::OnVerifyFunctionNameChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0869.md#sym-868148)

Комментарий исходника

```
Called to verify the Function Name when the User is interactively changing it
```

<a id="sym-868167"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnFunctionNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 77 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnFunctionNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868149)

Комментарий исходника

```
Called when Function Name was comitted
```

<a id="sym-868168"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::GetAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 80 · prototype

```
FName SDMXFixtureTypeFunctionsEditorFunctionRow::GetAttributeName() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868150)

Комментарий исходника

```
Gets the Attribute Name of the Function
```

<a id="sym-868169"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnUserChangedAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 83 · prototype

```
void SDMXFixtureTypeFunctionsEditorFunctionRow::OnUserChangedAttributeName(FName NewValue)
```

[Разбор связанной реализации](symbols-0869.md#sym-868151)

Комментарий исходника

```
Called when the Attribute Name changed
```

<a id="sym-868170"></a>

## SDMXFixtureTypeFunctionsEditorFunctionRow::OnDeleteAttributeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorFunctionRow.h, строка 86 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorFunctionRow::OnDeleteAttributeClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868152)

Комментарий исходника

```
Called when the delete attribute button was clicked
```

<a id="sym-868171"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 24 · function

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FDMXFixtureTypeFunctionsEditorMatrixItem> & InMatrixItem)
```

AST · строки 24–36

```
26 Записывает в MatrixItem значение InMatrixItem
27 Записывает в IsSelected значение InArgs._IsSelected
29 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>::Construct( FSuperRowType::FArguments() .OnDrop(this, &SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDrop) .OnDragEnter(this, &SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragEnter) .OnDragLeave(this, &SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragLeave), OwnerTable )
```

<a id="sym-868172"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 38 · function

```
FReply SDMXFixtureTypeFunctionsEditorMatrixRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 38–54

```
40 Объявляет — const bool bLeftMouseButton = MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton);
41 Объявляет — const TSharedPtr<ITypedTableView<TSharedPtr<FDMXFixtureTypeFunctionsEditorItemBase>>> OwnerTable = OwnerTablePtr.Pin();
43 Если (bLeftMouseButton && OwnerTable.IsValid())
45   Если (OwnerTable->Private_GetNumSelectedItems() == 1)
47     Объявляет — TSharedRef<FDMXFixtureMatrixDragDropOp> DragDropOp = MakeShared<FDMXFixtureMatrixDragDropOp>(SharedThis(this));
49     Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
53 Возвращает FReply::Unhandled()
```

<a id="sym-868173"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 56 · function

```
TSharedRef<SWidget> SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 56–193

```
58 Если (TSharedPtr<FDMXEditor> DMXEditor = MatrixItem->GetDMXEditor())
60   Объявляет — TWeakObjectPtr<UDMXEntityFixtureType> FixtureType = MatrixItem->GetFixtureType();
61   Объявляет — const int32 ModeIndex = MatrixItem->GetModeIndex();
63   Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Status)
65     Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SImage) .Image_Lambda([this]() { if (!MatrixItem->ErrorStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Error"); } if (!MatrixItem->WarningStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Warning"); } static const FSlateBrush EmptyBrush = FSlateNoResource(); return &EmptyBrush; }) .ToolTipText_Lambda([this]() { if (!MatrixItem->ErrorStatus.IsEmpty()) { return MatrixItem->ErrorStatus; } else if (!MatrixItem->WarningStatus.IsEmpty()) { return MatrixItem->WarningStatus; } return FText::GetEmpty(); }) ]
100   Иначе
100     Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Channel)
102       Возвращает SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(StartingChannelEditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { const int32 StartingChannel = MatrixItem->GetStartingChannel(); return FText::AsNumber(StartingChannel); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .IsReadOnly(false) .OnVerifyTextChanged(this, &SDMXFixtureTypeFunctionsEditorMatrixRow::OnVerifyStartingChannelChanged) .OnTextCommitted(this, &SDMXFixtureTypeFunctionsEditorMatrixRow::OnStartingChannelCommitted) .IsSelected(IsSelected) ]
120     Иначе
120       Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Name)
122         Возвращает SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SVerticalBox) // Title + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(LOCTEXT("MatrixColumnTitle", "Fixture Matrix")) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 10)) .Margin(FMargin(2.f, 15.f, 2.f, 5.f)) ] // Matrix (e.g. 4x4) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([this]() { const FDMXFixtureMatrix& Matrix = MatrixItem->GetFixtureMatrix(); return FText::Format(LOCTEXT("MatrixCellConfiguration", "Cell configuration : {0}x{1}"), FText::AsNumber(Matrix.XCells), FText::AsNumber(Matrix.YCells)); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .Margin(FMargin(2.f, 15.f, 2.f, 5.f)) ] // Num Channels + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(FMargin(8.f, 0.f, 0.f, 0.f)) [ SNew(STextBlock) .Text_Lambda([this]() { const int32 NumChannels = MatrixItem->GetNumChannels(); return FText::Format(LOCTEXT("MatrixNumChannels", "Number of DMX Channels : {0}"), FText::AsNumber(NumChannels)); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .Margin(FMargin(2.f, 15.f, 2.f, 5.f)) ] ]
178       Иначе
178         Если (ColumnName == SDMXFixtureTypeFunctionsEditor::FCollumnID::Attribute)
180           Возвращает SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SDMXFixtureTypeMatrixFunctionsEditor, DMXEditor.ToSharedRef(), FixtureType, ModeIndex) ]
192 Возвращает SNullWidget::NullWidget
```

<a id="sym-868174"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 73 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430102()
```

Лямбда AST · строки 73–85

```
72 Захват лямбды — [this]
74 Если (!MatrixItem->ErrorStatus.IsEmpty())
76   Возвращает FAppStyle::GetBrush("Icons.Error")
79 Если (!MatrixItem->WarningStatus.IsEmpty())
81   Возвращает FAppStyle::GetBrush("Icons.Warning")
83 Объявляет — static const FSlateBrush EmptyBrush = FSlateNoResource();
84 Возвращает &EmptyBrush
```

<a id="sym-868175"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 87 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430202()
```

Лямбда AST · строки 87–97

```
86 Захват лямбды — [this]
88 Если (!MatrixItem->ErrorStatus.IsEmpty())
90   Возвращает MatrixItem->ErrorStatus
92 Иначе
92   Если (!MatrixItem->WarningStatus.IsEmpty())
94     Возвращает MatrixItem->WarningStatus
96 Возвращает FText::GetEmpty()
```

<a id="sym-868176"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 109 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430302()
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [this]
110 Объявляет — const int32 StartingChannel = MatrixItem->GetStartingChannel();
111 Возвращает FText::AsNumber(StartingChannel)
```

<a id="sym-868177"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 152 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430402()
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [this]
153 Объявляет — const FDMXFixtureMatrix& Matrix = MatrixItem->GetFixtureMatrix();
154 Возвращает FText::Format(LOCTEXT("MatrixCellConfiguration", "Cell configuration : {0}x{1}"), FText::AsNumber(Matrix.XCells), FText::AsNumber(Matrix.YCells))
```

<a id="sym-868178"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 169 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anonb024db430502()
```

Лямбда AST · строки 169–172

```
168 Захват лямбды — [this]
170 Объявляет — const int32 NumChannels = MatrixItem->GetNumChannels();
171 Возвращает FText::Format(LOCTEXT("MatrixNumChannels", "Number of DMX Channels : {0}"), FText::AsNumber(NumChannels))
```

<a id="sym-868179"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 195 · function

```
FReply SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

AST · строки 195–238

```
198 Если (const TSharedPtr<FDMXFixtureFunctionDragDropOp> FixtureFunctionDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureFunctionDragDropOp>())
200   Если (const TSharedPtr<SDMXFixtureTypeFunctionsEditorFunctionRow> DroppedRow = FixtureFunctionDragDropOp->Row.Pin())
202     Если (const TSharedPtr<FDMXFixtureTypeFunctionsEditorFunctionItem> DroppedFunctionItem = DroppedRow->GetFunctionItem())
204       Если (const TSharedPtr<FDMXFixtureTypeSharedData>& SharedData = DroppedFunctionItem->GetFixtureTypeSharedData())
206         Если (UDMXEntityFixtureType* ParentFixtureType = MatrixItem->GetFixtureType().Get())
209           Если (MatrixItem->GetFixtureType() == ParentFixtureType)
211             Объявляет — const int32 ModeIndex = MatrixItem->GetModeIndex();
213             Если (ParentFixtureType->Modes.IsValidIndex(ModeIndex))
215               Объявляет — const int32 FunctionToReorderIndex = DroppedFunctionItem->GetFunctionIndex();
217               Объявляет — const FScopedTransaction ReorderFunctionTransaction(LOCTEXT("ReorderFunctionTransaction", "Reorder Fixture Function"));
218               Вызывает ParentFixtureType->PreEditChange(FDMXFixtureFunction::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureFunction, Channel)))
220               Вызывает ParentFixtureType->ReorderMatrix(ModeIndex, FunctionToReorderIndex)
222               Вызывает ParentFixtureType->PostEditChange()
225               Объявляет — constexpr bool bMatrixSelected = false;
226               Вызывает SharedData->SetFunctionAndMatrixSelection(TArray<int32>{ FunctionToReorderIndex }, bMatrixSelected)
228               Возвращает FReply::Handled()
237 Возвращает FReply::Unhandled()
```

<a id="sym-868180"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 240 · function

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

AST · строки 240–246

```
242 Если (const TSharedPtr<FDMXFixtureFunctionDragDropOp> FixtureFunctionDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureFunctionDragDropOp>())
244   Записывает в bIsDragDropTarget значение true
```

<a id="sym-868181"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 248 · function

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 248–254

```
250 Если (const TSharedPtr<FDMXFixtureFunctionDragDropOp> FixtureFunctionDragDropOp = DragDropEvent.GetOperationAs<FDMXFixtureFunctionDragDropOp>())
252   Записывает в bIsDragDropTarget значение false
```

<a id="sym-868182"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnVerifyStartingChannelChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 256 · function

```
bool SDMXFixtureTypeFunctionsEditorMatrixRow::OnVerifyStartingChannelChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 256–271

```
258 Объявляет — FString StringValue = InNewText.ToString();
259 Объявляет — int32 Value;
260 Если (LexTryParseString<int32>(Value, *StringValue))
262   Если (Value > 0 && Value <= DMX_MAX_ADDRESS)
264     Возвращает true
268 Записывает в OutErrorMessage значение LOCTEXT("InvalidStartingChannelError", "Channel must be set to a value between 1 and 512")
270 Возвращает false
```

<a id="sym-868183"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnStartingChannelCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.cpp, строка 273 · function

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnStartingChannelCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 273–288

```
275 Объявляет — FString StringValue = InNewText.ToString();
276 Объявляет — int32 StartingChannel;
277 Если (LexTryParseString<int32>(StartingChannel, *StringValue))
279   Записывает в StartingChannel значение FMath::Clamp(StartingChannel, 1, DMX_MAX_ADDRESS)
280   Вызывает MatrixItem->SetStartingChannel(StartingChannel)
282 Иначе
284   Записывает в StartingChannel значение MatrixItem->GetStartingChannel()
287 Вызывает StartingChannelEditableTextBlock->SetText(FText::AsNumber(StartingChannel))
```

<a id="sym-868184"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 21 · function

```
SDMXFixtureTypeFunctionsEditorMatrixRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeFunctionsEditorMatrixRow)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-868185"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 24 · prototype

```
SDMXFixtureTypeFunctionsEditorMatrixRow::SLATE_EVENT(FIsSelected,IsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Callback to check if the row is selected (should be hooked up if a parent widget is handling selection or focus)
```

<a id="sym-868186"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GetMatrixItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 32 · function

```
const TSharedPtr<FDMXFixtureTypeFunctionsEditorMatrixItem> SDMXFixtureTypeFunctionsEditorMatrixRow::GetMatrixItem() const
```

AST · строки 32–32

```
32 Возвращает MatrixItem
```

<a id="sym-868187"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::IsBeginDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 35 · function

```
bool SDMXFixtureTypeFunctionsEditorMatrixRow::IsBeginDragged() const
```

AST · строки 35–35

```
35 Возвращает bIsBeingDragged
```

<a id="sym-868188"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::SetIsBeingDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 38 · function

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::SetIsBeingDragged(bool bDragged)
```

Выполняет присваивание bIsBeingDragged из bDragged. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в bIsBeingDragged значение bDragged
```

<a id="sym-868189"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 42 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorMatrixRow::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868172)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868190"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 46 · prototype

```
TSharedRef<SWidget> SDMXFixtureTypeFunctionsEditorMatrixRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0869.md#sym-868173)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-868191"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 51 · prototype

```
FReply SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDrop(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868179)

Комментарий исходника

```
Called when a dragged row is dropped onto this row
```

<a id="sym-868192"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 54 · prototype

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragEnter(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868180)

Комментарий исходника

```
Called when a dragged row enters this row
```

<a id="sym-868193"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragLeave

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 57 · prototype

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnRowDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868181)

Комментарий исходника

```
Called when a dragged row leaves this row
```

<a id="sym-868194"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnVerifyStartingChannelChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 60 · prototype

```
bool SDMXFixtureTypeFunctionsEditorMatrixRow::OnVerifyStartingChannelChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0869.md#sym-868182)

Комментарий исходника

```
Called to verify the Starting Channel when the User is interactively changing it
```

<a id="sym-868195"></a>

## SDMXFixtureTypeFunctionsEditorMatrixRow::OnStartingChannelCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeFunctionsEditorMatrixRow.h, строка 63 · prototype

```
void SDMXFixtureTypeFunctionsEditorMatrixRow::OnStartingChannelCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868183)

Комментарий исходника

```
Called when the Starting Channel was comitted
```

<a id="sym-868196"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 23 · function

```
void SDMXFixtureTypeMatrixFunctionsEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor,TWeakObjectPtr<UDMXEntityFixtureType> InFixtureType,int32 InModeIndex)
```

AST · строки 23–61

```
25 Записывает в WeakDMXEditor значение InDMXEditor
26 Записывает в FixtureType значение InFixtureType
27 Записывает в ModeIndex значение InModeIndex
29 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureTypeMatrixFunctionsEditor::OnFixtureTypeChanged)
31 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SDMXFixtureTypeMatrixFunctionsEditorCategoryRow, InDMXEditor) ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SAssignNew(CellAttributesListView, SListView<TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem>>) .HeaderRow(GenerateHeaderRow()) .ListItemsSource(&CellAttributesListSource) .OnGenerateRow(this, &SDMXFixtureTypeMatrixFunctionsEditor::OnGenerateCellAttributeRow) .SelectionMode(ESelectionMode::None) ] ] ]
60 Вызывает RefreshList()
```

<a id="sym-868197"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 63 · function

```
TSharedRef<SHeaderRow> SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow()
```

AST · строки 63–105

```
65 Объявляет — const float StatusColumnWidth = FMath::Max(FAppStyle::GetBrush("Icons.Warning")->GetImageSize().X + 8.f, FAppStyle::GetBrush("Icons.Error")->GetImageSize().X + 8.f);
66 Объявляет — const float DeleteAttributeColumnWidth = FAppStyle::GetBrush("Icons.Delete")->GetImageSize().X + 8.f;
68 Объявляет — TAttribute<EVisibility> HeaderRowVisiblityAttribute = TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateLambda([this]() { return CellAttributesListSource.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }));
73 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow).Visibility(HeaderRowVisiblityAttribute);
74 Объявляет — SHeaderRow::FColumn::FArguments ColumnArgs;
76 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Status) .DefaultLabel(FText()) .FixedWidth(StatusColumnWidth) )
83 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Channel) .DefaultLabel(LOCTEXT("ChannelColumnLabel", "Rel. Ch.")) .FixedWidth(56.f) )
90 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Attribute) .DefaultLabel(LOCTEXT("AttributeColumnLabel", "Attribute")) .FillWidth(1.f) )
97 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::DeleteAttribute) .DefaultLabel(FText()) .FixedWidth(DeleteAttributeColumnWidth) )
104 Возвращает HeaderRow
```

<a id="sym-868198"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow::__anon5e449d4b0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 69 · function

```
SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow::__anon5e449d4b0102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [this]
70 Возвращает CellAttributesListSource.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-868199"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnGenerateCellAttributeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 107 · function

```
TSharedRef<ITableRow> SDMXFixtureTypeMatrixFunctionsEditor::OnGenerateCellAttributeRow(TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 107–114

```
109 Объявляет — TSharedRef<SDMXFixtureTypeMatrixFunctionsEditorMatrixRow> CellAttributeRow = SNew(SDMXFixtureTypeMatrixFunctionsEditorMatrixRow, OwnerTable, InItem.ToSharedRef()) .OnRequestDelete(this, &SDMXFixtureTypeMatrixFunctionsEditor::OnCellAttributeRowRequestDelete, InItem);
113 Возвращает CellAttributeRow
```

<a id="sym-868200"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnCellAttributeRowRequestDelete

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 116 · function

```
void SDMXFixtureTypeMatrixFunctionsEditor::OnCellAttributeRowRequestDelete(TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem> RowItem)
```

AST · строки 116–121

```
118 Вызывает RowItem->RemoveFromFixtureType()
120 Вызывает RefreshList()
```

<a id="sym-868201"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 123 · function

```
void SDMXFixtureTypeMatrixFunctionsEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

Передаёт управление RefreshList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает RefreshList()
```

<a id="sym-868202"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::RefreshList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.cpp, строка 128 · function

```
void SDMXFixtureTypeMatrixFunctionsEditor::RefreshList()
```

AST · строки 128–171

```
130 Вызывает CellAttributesListSource.Reset()
133 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
135   Если (FixtureType.IsValid() && FixtureType->Modes.IsValidIndex(ModeIndex))
137     Объявляет — const FDMXFixtureMode& Mode = FixtureType->Modes[ModeIndex];
139     Объявляет — TMap<FDMXAttributeName, TSet<TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem>>> AttributeToConflictingItemsMap;
140     Объявляет — int32 ChannelOffset = 0;
141     Цикл — for (int32 CellAttributeIndex = 0; CellAttributeIndex < Mode.FixtureMatrixConfig.CellAttributes.Num(); CellAttributeIndex++)
143       Объявляет — const FDMXFixtureCellAttribute& CellAttribute = Mode.FixtureMatrixConfig.CellAttributes[CellAttributeIndex];
144       Объявляет — const int32 ChannelNumber = CellAttributeIndex + 1 + ChannelOffset;
146       Объявляет — TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem> MatrixFunctionItem = MakeShared<FDMXFixtureTypeMatrixFunctionsEditorItem>(DMXEditor.ToSharedRef(), FixtureType, ModeIndex, CellAttributeIndex);
147       Записывает в MatrixFunctionItem->ChannelNumberText значение FText::AsNumber(ChannelNumber)
148       Вызывает CellAttributesListSource.Add(MatrixFunctionItem)
150       Объявляет — const FDMXAttributeName& Attribute = CellAttribute.Attribute.Name;
151       Вызывает AttributeToConflictingItemsMap.FindOrAdd(Attribute).Add(MatrixFunctionItem)
153       Обновляет ChannelOffset операцией += с CellAttribute.GetNumChannels() - 1
157     Перебор — for (const TTuple<FDMXAttributeName, TSet<TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem>>>& AttributeToConflictingItemsPair : AttributeToConflictingItemsMap)
159       Если (AttributeToConflictingItemsPair.Value.Num() > 1 && AttributeToConflictingItemsPair.Key.Name != NAME_None)
161         Перебор — for (const TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem>& ConflictingItem : AttributeToConflictingItemsPair.Value)
163           Записывает в ConflictingItem->WarningStatus значение FText::Format(LOCTEXT("AmbiguousCellAttribute", "Attribute {0} used more than once."), FText::FromName(AttributeToConflictingItemsPair.Key.Name))
170 Вызывает CellAttributesListView->RequestListRefresh()
```

<a id="sym-868203"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 34 · function

```
SDMXFixtureTypeMatrixFunctionsEditor::SLATE_BEGIN_ARGS(SDMXFixtureTypeMatrixFunctionsEditor)
```

AST · строки 34–35

```
35 Пустое тело функции.
```

<a id="sym-868204"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 37 · prototype

```
SDMXFixtureTypeMatrixFunctionsEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868205"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 44 · prototype

```
TSharedRef<SHeaderRow> SDMXFixtureTypeMatrixFunctionsEditor::GenerateHeaderRow()
```

[Разбор связанной реализации](symbols-0869.md#sym-868197)

Комментарий исходника

```
Generates a heaer row for the Function List
```

<a id="sym-868206"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnGenerateCellAttributeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 47 · prototype

```
TSharedRef<ITableRow> SDMXFixtureTypeMatrixFunctionsEditor::OnGenerateCellAttributeRow(TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868199)

Комментарий исходника

```
Called when a Cell Attributes List View row is generated
```

<a id="sym-868207"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnCellAttributeRowRequestDelete

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 50 · prototype

```
void SDMXFixtureTypeMatrixFunctionsEditor::OnCellAttributeRowRequestDelete(TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem> RowItem)
```

[Разбор связанной реализации](symbols-0869.md#sym-868200)

Комментарий исходника

```
Called when a Cell Attribute Row wants to be deleted
```

<a id="sym-868208"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 53 · prototype

```
void SDMXFixtureTypeMatrixFunctionsEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868201)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-868209"></a>

## SDMXFixtureTypeMatrixFunctionsEditor::RefreshList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditor.h, строка 56 · prototype

```
void SDMXFixtureTypeMatrixFunctionsEditor::RefreshList()
```

[Разбор связанной реализации](symbols-0869.md#sym-868202)

Комментарий исходника

```
Refreshes the List of Matrix Functions
```

<a id="sym-868210"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.cpp, строка 23 · function

```
void SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 23–71

```
25 Записывает в WeakDMXEditor значение InDMXEditor
26 Записывает в SharedData значение InDMXEditor->GetFixtureTypeSharedData()
28 Операция — ChildSlot .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SBorder) .Padding(3.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(10.f, 2.f, 2.f, 2.f)) [ SNew(SButton) .IsEnabled(this, &SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetIsAddCellAttributeButtonEnabled) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(this, &SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonTooltipText) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::OnAddCellAttributeButtonClicked) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 1.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(STextBlock) .Text(this, &SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonText) ] ] ] ] ]
```

<a id="sym-868211"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetIsAddCellAttributeButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.cpp, строка 73 · function

```
bool SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetIsAddCellAttributeButtonEnabled() const
```

AST · строки 73–79

```
75 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
76 Объявляет — const TArray<int32>& SelectedModeIndices = SharedData->GetSelectedModeIndices();
78 Возвращает SelectedFixtureTypes.Num() == 1 && SelectedModeIndices.Num() == 1
```

<a id="sym-868212"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.cpp, строка 81 · function

```
FText SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonTooltipText() const
```

AST · строки 81–89

```
83 Если (GetIsAddCellAttributeButtonEnabled())
85   Возвращает FDMXEditorCommands::Get().AddNewFixtureTypeMode->GetDescription()
88 Возвращает NSLOCTEXT("SDMXFixtureTypeMatrixFunctionsEditorCategoryRow", "AddCellAttributeButtonDisabledTooltip", "Please select a single Mode to add a Cell Attribute to it.")
```

<a id="sym-868213"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::OnAddCellAttributeButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.cpp, строка 91 · function

```
FReply SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::OnAddCellAttributeButtonClicked() const
```

AST · строки 91–114

```
93 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
94 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Add Cell Attribute, but many or no Fixture Type is selected. This should not be possible.")))
96   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
98     Объявляет — const TArray<int32>& SelectedModeIndices = SharedData->GetSelectedModeIndices();
99     Если (ensureMsgf(SelectedModeIndices.Num() == 1, TEXT("Trying to Add Cell Attribute, but many or no Mode is selected. This should not be possible.")))
101       Объявляет — const FScopedTransaction AddCellAttributeTransaction(LOCTEXT("AddCellAttributeTransaction", "Add Cell Attribute"));
102       Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(FDMXFixtureMatrix, CellAttributes)))
104       Вызывает FixtureType->AddCellAttribute(SelectedModeIndices[0])
106       Вызывает FixtureType->PostEditChange()
109     Возвращает FReply::Handled()
113 Возвращает FReply::Unhandled()
```

<a id="sym-868214"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.cpp, строка 116 · function

```
FText SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonText() const
```

AST · строки 116–124

```
118 Если (GetIsAddCellAttributeButtonEnabled())
120   Возвращает NSLOCTEXT("SDMXFixtureTypeMatrixFunctionsEditorCategoryRow", "AddCellAttributeButtonText", "Add Cell Attribute")
123 Возвращает NSLOCTEXT("SDMXFixtureTypeMatrixFunctionsEditorCategoryRow", "AddCellAttributeButtonDisabledText", "Please select a single Mode to add a Function to it.")
```

<a id="sym-868215"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 17 · function

```
SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeMatrixFunctionsEditorCategoryRow)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-868216"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 20 · prototype

```
SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868217"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetIsAddCellAttributeButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 27 · prototype

```
bool SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetIsAddCellAttributeButtonEnabled() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868211)

Комментарий исходника

```
Called to determine wether the 'Add New Mode' button is enabled
```

<a id="sym-868218"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 30 · prototype

```
FText SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868212)

Комментарий исходника

```
Called to get the tooltip text of the 'Add New Mode' button
```

<a id="sym-868219"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::OnAddCellAttributeButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 33 · prototype

```
FReply SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::OnAddCellAttributeButtonClicked() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868213)

Комментарий исходника

```
Called when the 'Add New Mode' button was clicked
```

<a id="sym-868220"></a>

## SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorCategoryRow.h, строка 36 · prototype

```
FText SDMXFixtureTypeMatrixFunctionsEditorCategoryRow::GetAddCellAttributeButtonText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868214)

Комментарий исходника

```
Called to get the text of the 'Add New Mode' button
```

<a id="sym-868221"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 22 · function

```
void SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FDMXFixtureTypeMatrixFunctionsEditorItem> InCellAttributeItem)
```

AST · строки 22–31

```
24 Записывает в CellAttributeItem значение InCellAttributeItem
25 Записывает в OnRequestDelete значение InArgs._OnRequestDelete
27 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXFixtureTypeMatrixFunctionsEditorItem>>::Construct( FSuperRowType::FArguments(), OwnerTable )
```

<a id="sym-868222"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 33 · function

```
TSharedRef<SWidget> SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 33–113

```
35 Если (ColumnName == FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Status)
37   Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SImage) .Image_Lambda([this]() { if (!CellAttributeItem->ErrorStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Error"); } if (!CellAttributeItem->WarningStatus.IsEmpty()) { return FAppStyle::GetBrush("Icons.Warning"); } static const FSlateBrush EmptyBrush = FSlateNoResource(); return &EmptyBrush; }) .ToolTipText_Lambda([this]() { if (!CellAttributeItem->ErrorStatus.IsEmpty()) { return CellAttributeItem->ErrorStatus; } else if (!CellAttributeItem->WarningStatus.IsEmpty()) { return CellAttributeItem->WarningStatus; } return FText::GetEmpty(); }) ]
72 Иначе
72   Если (ColumnName == FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Channel)
74     Возвращает SNew(SBorder) .Padding(4.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(CellAttributeItem->ChannelNumberText) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) ]
84   Иначе
84     Если (ColumnName == FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::Attribute)
86       Возвращает SNew(SNameListPicker) .OptionsSource(MakeAttributeLambda(&FDMXAttributeName::GetPredefinedValues)) .Value(this, &SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GetCellAttributeName) .bDisplayWarningIcon(true) .OnValueChanged(this, &SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SetCellAttributeName)
93     Иначе
93       Если (ColumnName == FDMXFixtureTypeMatrixFunctionsEditorCollumnIDs::DeleteAttribute)
95         Возвращает SNew(SButton) .ContentPadding(2.0f) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::OnDeleteCellAttributeClicked) .ToolTipText(LOCTEXT("RemoveCellAttributeTooltip", "Removes the Cell Attribute")) .ForegroundColor(FSlateColor::UseForeground()) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FLinearColor(0.6f, 0.6f, 0.6f)) ]
112 Возвращает SNullWidget::NullWidget
```

<a id="sym-868223"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anone67facb80102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 45 · function

```
SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anone67facb80102()
```

Лямбда AST · строки 45–57

```
44 Захват лямбды — [this]
46 Если (!CellAttributeItem->ErrorStatus.IsEmpty())
48   Возвращает FAppStyle::GetBrush("Icons.Error")
51 Если (!CellAttributeItem->WarningStatus.IsEmpty())
53   Возвращает FAppStyle::GetBrush("Icons.Warning")
55 Объявляет — static const FSlateBrush EmptyBrush = FSlateNoResource();
56 Возвращает &EmptyBrush
```

<a id="sym-868224"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anone67facb80202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 59 · function

```
SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn::__anone67facb80202()
```

Лямбда AST · строки 59–69

```
58 Захват лямбды — [this]
60 Если (!CellAttributeItem->ErrorStatus.IsEmpty())
62   Возвращает CellAttributeItem->ErrorStatus
64 Иначе
64   Если (!CellAttributeItem->WarningStatus.IsEmpty())
66     Возвращает CellAttributeItem->WarningStatus
68 Возвращает FText::GetEmpty()
```

<a id="sym-868225"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::OnDeleteCellAttributeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 115 · function

```
FReply SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::OnDeleteCellAttributeClicked()
```

AST · строки 115–120

```
117 Вызывает OnRequestDelete.ExecuteIfBound()
119 Возвращает FReply::Handled()
```

<a id="sym-868226"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 122 · function

```
FName SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GetCellAttributeName() const
```

AST · строки 122–125

```
124 Возвращает CellAttributeItem->GetCellAttributeName().Name
```

<a id="sym-868227"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.cpp, строка 127 · function

```
void SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SetCellAttributeName(FName NewValue)
```

AST · строки 127–133

```
129 Объявляет — FDMXAttributeName NewAttributeName;
130 Вызывает NewAttributeName.SetFromName(NewValue)
132 Вызывает CellAttributeItem->SetCellAttributeName(NewAttributeName)
```

<a id="sym-868228"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 23 · function

```
SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeMatrixFunctionsEditorMatrixRow)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-868229"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 26 · prototype

```
SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SLATE_EVENT(FSimpleDelegate,OnRequestDelete)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-868230"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 35 · prototype

```
TSharedRef<SWidget> SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0869.md#sym-868222)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-868231"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::OnDeleteCellAttributeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 40 · prototype

```
FReply SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::OnDeleteCellAttributeClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868225)

Комментарий исходника

```
Called when the delete Cell Attribute Button was clicked
```

<a id="sym-868232"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 43 · prototype

```
FName SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::GetCellAttributeName() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868226)

Комментарий исходника

```
Returns the Name of the Cell Attribute
```

<a id="sym-868233"></a>

## SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SetCellAttributeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeMatrixFunctionsEditorMatrixRow.h, строка 46 · prototype

```
void SDMXFixtureTypeMatrixFunctionsEditorMatrixRow::SetCellAttributeName(FName NewValue)
```

[Разбор связанной реализации](symbols-0869.md#sym-868227)

Комментарий исходника

```
Sets the Cell Attribute of the Matrix
```

<a id="sym-868234"></a>

## SDMXFixtureTypeModesEditor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 23 · function

```
void SDMXFixtureTypeModesEditor::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 23–101

```
25 Записывает в WeakDMXEditor значение InDMXEditor
26 Записывает в FixtureTypeSharedData значение InDMXEditor->GetFixtureTypeSharedData()
28 Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureTypeModesEditor::RebuildList)
29 Вызывает FixtureTypeSharedData->OnModesSelected.AddSP(this, &SDMXFixtureTypeModesEditor::OnFixtureTypeSharedDataSelectedModes)
31 Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureTypeModesEditor::OnFixtureTypeChanged)
33 Объявляет — static const FTableViewStyle TableViewStyle = FAppStyle::Get().GetWidgetStyle<FTableViewStyle>("TreeView");
35 Операция — ChildSlot [ SNew(SVerticalBox) // Header + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SDMXFixtureTypeModesEditorCategoryRow, InDMXEditor) .OnSearchTextChanged(this, &SDMXFixtureTypeModesEditor::OnSearchTextChanged) ] // Modes + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.f) [ SAssignNew(ListContentBorder, SBorder) .Padding(2.0f) .BorderImage(&TableViewStyle.BackgroundBrush) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] // Revision + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoHeight() [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .ToolTipText(LOCTEXT("ShowAllRevisionsTooltip", "When checked, all revisions of the GDTF Modes in this GDTF are displayed, otherwise only the latest revisions are displayed.\nThis option is available as this Fixture Type is based on a GDTF and contains Modes with more than one revision.")) .Visibility(this, &SDMXFixtureTypeModesEditor::GetRevisionCheckBoxVisibility) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(8.f, 0.f) .FillWidth(1.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(LOCTEXT("ShowAllRevisionsCheckboxLabel", "Show all revisions")) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(RevisionCheckBox, SCheckBox) .OnCheckStateChanged(this, &SDMXFixtureTypeModesEditor::OnRevisionCheckBoxStateChanged) ] ] ] ]
99 Вызывает RegisterCommands()
100 Вызывает RebuildList()
```

<a id="sym-868235"></a>

## SDMXFixtureTypeModesEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 103 · function

```
FReply SDMXFixtureTypeModesEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 103–111

```
105 Если (CommandList->ProcessCommandBindings(InKeyEvent))
107   Возвращает FReply::Handled()
110 Возвращает FReply::Unhandled()
```

<a id="sym-868236"></a>

## SDMXFixtureTypeModesEditor::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 113 · function

```
void SDMXFixtureTypeModesEditor::OnSearchTextChanged(const FText & InSearchText)
```

AST · строки 113–118

```
115 Записывает в SearchText значение InSearchText
117 Вызывает RebuildList()
```

<a id="sym-868237"></a>

## SDMXFixtureTypeModesEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 120 · function

```
void SDMXFixtureTypeModesEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

AST · строки 120–126

```
122 Если (ChangedFixtureType)
124   Вызывает RebuildList()
```

<a id="sym-868238"></a>

## SDMXFixtureTypeModesEditor::RebuildList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 128 · function

```
void SDMXFixtureTypeModesEditor::RebuildList()
```

AST · строки 128–219

```
130 Вызывает ModeRows.Reset()
131 Вызывает ListSource.Reset()
132 Вызывает ListContentBorder->ClearContent()
134 Если (TSharedPtr<FDMXEditor> DMXEditor = WeakDMXEditor.Pin())
136   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
139   Если (SelectedFixtureTypes.Num() == 1 && SelectedFixtureTypes[0].IsValid())
141     Объявляет — const UDMXEntityFixtureType& FixtureType = *SelectedFixtureTypes[0];
144     Записывает в bHasModeRevisions значение false
147     Объявляет — const FString SearchString = SearchText.ToString();
149     Цикл — for (int32 ModeIndex = 0; ModeIndex < FixtureType.Modes.Num(); ModeIndex++)
151       Если (SearchString.IsEmpty() || FixtureType.Modes[ModeIndex].ModeName.Contains(SearchString, ESearchCase::IgnoreCase))
153         Объявляет — const TSharedRef<FDMXFixtureTypeModesEditorModeItem> ModeItem = MakeShared<FDMXFixtureTypeModesEditorModeItem>(DMXEditor.ToSharedRef(), SelectedFixtureTypes[0], ModeIndex);
155         Объявляет — const bool bIsNewerRevision = !ListSource.IsEmpty() && !FixtureType.GDTFSource.IsNull() && ModeItem->GetGDTFModeNumber() != INDEX_NONE && ModeItem->GetGDTFModeNumber() == ListSource.Last()->GetGDTFModeNumber();
161         Обновляет bHasModeRevisions операцией |= с bIsNewerRevision
164         Если (bHasModeRevisions && bIsNewerRevision && FixtureType.bShowOnlyLatestGDTFModeRevisions)
166           Вызывает ListSource.Pop()
169         Вызывает ListSource.Add(ModeItem)
174     Вызывает ListContentBorder->SetContent ( SAssignNew(ListView, SListView<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>>) .ListItemsSource(&ListSource) .OnGenerateRow(this, &SDMXFixtureTypeModesEditor::OnGenerateModeRow) .OnSelectionChanged(this, &SDMXFixtureTypeModesEditor::OnListSelectionChanged) .OnContextMenuOpening(this, &SDMXFixtureTypeModesEditor::OnListContextMenuOpening) .ReturnFocusToSelection(false) )
184     Вызывает RebuildSelection()
186   Иначе
186     Если (SelectedFixtureTypes.Num() == 0)
188       Записывает в bHasModeRevisions значение false
191       Вызывает ListContentBorder->SetContent ( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoFixtureTypeSelectedWarning", "No Fixture Type selected")) ] )
202     Иначе
204       Записывает в bHasModeRevisions значение false
207       Вызывает ListContentBorder->SetContent ( SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MultiEditingModesNotSupportedWarning", "Multi-Editing Fixture Types is not supported.")) ] )
```

<a id="sym-868239"></a>

## SDMXFixtureTypeModesEditor::RebuildSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 221 · function

```
void SDMXFixtureTypeModesEditor::RebuildSelection()
```

AST · строки 221–244

```
224 Объявляет — TArray<int32> SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
225 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>> NewSelection;
226 Перебор — for (const TSharedPtr<FDMXFixtureTypeModesEditorModeItem>& Item : ListSource)
228   Если (SelectedModeIndices.Contains(Item->GetModeIndex()))
230     Вызывает NewSelection.Add(Item)
234 Если (NewSelection.Num() > 0)
236   Вызывает ListView->SetItemSelection(NewSelection, true, ESelectInfo::Direct)
237   Вызывает ListView->RequestScrollIntoView(NewSelection[0])
239 Иначе
239   Если (ListSource.Num() > 0)
242     Вызывает ListView->SetSelection(ListSource[0], ESelectInfo::OnMouseClick)
```

<a id="sym-868240"></a>

## SDMXFixtureTypeModesEditor::OnGenerateModeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 246 · function

```
TSharedRef<ITableRow> SDMXFixtureTypeModesEditor::OnGenerateModeRow(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 246–255

```
248 Объявляет — TSharedRef<SDMXFixtureTypeModesEditorModeRow> ModeRow = SNew(SDMXFixtureTypeModesEditorModeRow, OwnerTable, InItem.ToSharedRef()) .IsSelected(this, &SDMXFixtureTypeModesEditor::IsItemSelectedExclusively, InItem);
252 Вызывает ModeRows.Add(ModeRow)
254 Возвращает ModeRow
```

<a id="sym-868241"></a>

## SDMXFixtureTypeModesEditor::IsItemSelectedExclusively

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 257 · function

```
bool SDMXFixtureTypeModesEditor::IsItemSelectedExclusively(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> InItem) const
```

AST · строки 257–262

```
259 Возвращает ListView->GetNumItemsSelected() == 1 && ListView->IsItemSelected(InItem)
```

<a id="sym-868242"></a>

## SDMXFixtureTypeModesEditor::OnListSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 264 · function

```
void SDMXFixtureTypeModesEditor::OnListSelectionChanged(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> NewlySelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 264–280

```
266 Если (SelectInfo != ESelectInfo::Direct)
269   Если (ListView.IsValid() && ListView->GetNumItemsSelected() == 0)
271     Вызывает RebuildSelection()
274   Вызывает FixtureTypeSharedData->SelectModes(GetListSelectionAsModeIndices())
276 Иначе
278   Вызывает ListView->RequestScrollIntoView(NewlySelectedItem)
```

<a id="sym-868243"></a>

## SDMXFixtureTypeModesEditor::OnFixtureTypeSharedDataSelectedModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 282 · function

```
void SDMXFixtureTypeModesEditor::OnFixtureTypeSharedDataSelectedModes()
```

AST · строки 282–300

```
284 Если (ListView.IsValid())
286   Объявляет — const TArray<int32>& SelectedModeIndices = FixtureTypeSharedData->GetSelectedModeIndices();
288   Объявляет — TArray<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>> NewSelection;
289   Перебор — for (const TSharedPtr<FDMXFixtureTypeModesEditorModeItem>& Item : ListSource)
291     Если (SelectedModeIndices.Contains(Item->GetModeIndex()))
293       Вызывает NewSelection.Add(Item)
297   Вызывает ListView->ClearSelection()
298   Вызывает ListView->SetItemSelection(NewSelection, true, ESelectInfo::Direct)
```

<a id="sym-868244"></a>

## SDMXFixtureTypeModesEditor::OnRevisionCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 302 · function

```
void SDMXFixtureTypeModesEditor::OnRevisionCheckBoxStateChanged(ECheckBoxState NewCheckState)
```

AST · строки 302–313

```
304 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
305 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to set if latest mode revisions are shown for fixture type, but fixture type is invalid.")) && ensureMsgf(!SelectedFixtureTypes[0]->GDTFSource.IsNull(), TEXT("Trying to set if latest mode revisions are shown for fixture type, but fixture type has no GDTF.")) && SelectedFixtureTypes[0].IsValid())
309   Записывает в SelectedFixtureTypes[0]->bShowOnlyLatestGDTFModeRevisions значение NewCheckState != ECheckBoxState::Checked
311   Вызывает RebuildList()
```

<a id="sym-868245"></a>

## SDMXFixtureTypeModesEditor::GetRevisionCheckBoxVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 315 · function

```
EVisibility SDMXFixtureTypeModesEditor::GetRevisionCheckBoxVisibility() const
```

Выбирает возвращаемое выражение по условию bHasModeRevisions. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 315–318

```
317 Возвращает bHasModeRevisions ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-868246"></a>

## SDMXFixtureTypeModesEditor::GetListSelectionAsModeIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 320 · function

```
TArray<int32> SDMXFixtureTypeModesEditor::GetListSelectionAsModeIndices() const
```

AST · строки 320–335

```
322 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>> SelectedModeItems;
323 Вызывает ListView->GetSelectedItems(SelectedModeItems)
325 Объявляет — TArray<int32> SelectedModeIndices;
326 Перебор — for (const TSharedPtr<FDMXFixtureTypeModesEditorModeItem>& ModeItem : SelectedModeItems)
328   Если (ModeItem.IsValid() && ModeItem->GetModeIndex() != INDEX_NONE)
330     Вызывает SelectedModeIndices.Add(ModeItem->GetModeIndex())
334 Возвращает SelectedModeIndices
```

<a id="sym-868247"></a>

## SDMXFixtureTypeModesEditor::OnListContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 337 · function

```
TSharedPtr<SWidget> SDMXFixtureTypeModesEditor::OnListContextMenuOpening()
```

AST · строки 337–354

```
339 Объявляет — const bool bCloseWindowAfterMenuSelection = true;
340 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, CommandList);
342 Вызывает MenuBuilder.BeginSection("BasicOperations")
344 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
345 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
346 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
347 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
348 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
349 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
351 Вызывает MenuBuilder.EndSection()
353 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-868248"></a>

## SDMXFixtureTypeModesEditor::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 356 · function

```
void SDMXFixtureTypeModesEditor::RegisterCommands()
```

AST · строки 356–393

```
359 Если (!CommandList.IsValid())
361   Записывает в CommandList значение MakeShared<FUICommandList>()
363   Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnCutSelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanCutItems)) )
368   Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnCopySelectedItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanCopyItems)) )
373   Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnPasteItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanPasteItems)) )
378   Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnDuplicateItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanDuplicateItems)) )
383   Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnDeleteItems), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanDeleteItems)) )
388   Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::OnRenameItem), FCanExecuteAction::CreateSP(this, &SDMXFixtureTypeModesEditor::CanRenameItem)) )
```

<a id="sym-868249"></a>

## SDMXFixtureTypeModesEditor::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 395 · function

```
bool SDMXFixtureTypeModesEditor::CanCutItems() const
```

AST · строки 395–399

```
397 Объявляет — int32 NumSelectedItems = ListView->GetNumItemsSelected();
398 Возвращает NumSelectedItems > 0
```

<a id="sym-868250"></a>

## SDMXFixtureTypeModesEditor::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 401 · function

```
void SDMXFixtureTypeModesEditor::OnCutSelectedItems()
```

AST · строки 401–409

```
403 Объявляет — int32 NumSelectedItems = ListView->GetNumItemsSelected();
404 Объявляет — const FText TransactionText = FText::Format(LOCTEXT("CutModeTransaction", "Cut Fixture {0}|plural(one=Mode, other=Modes)"), GetListSelectionAsModeIndices().Num());
405 Объявляет — const FScopedTransaction CutModeTransaction(TransactionText);
407 Вызывает OnCopySelectedItems()
408 Вызывает OnDeleteItems()
```

<a id="sym-868251"></a>

## SDMXFixtureTypeModesEditor::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 411 · function

```
bool SDMXFixtureTypeModesEditor::CanCopyItems() const
```

Возвращает результат FixtureTypeSharedData->CanCopyModesToClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает FixtureTypeSharedData->CanCopyModesToClipboard()
```

<a id="sym-868252"></a>

## SDMXFixtureTypeModesEditor::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 416 · function

```
void SDMXFixtureTypeModesEditor::OnCopySelectedItems()
```

Передаёт управление FixtureTypeSharedData->CopyModesToClipboard без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает FixtureTypeSharedData->CopyModesToClipboard()
```

<a id="sym-868253"></a>

## SDMXFixtureTypeModesEditor::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 421 · function

```
bool SDMXFixtureTypeModesEditor::CanPasteItems() const
```

Возвращает результат FixtureTypeSharedData->CanPasteModesFromClipboard без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает FixtureTypeSharedData->CanPasteModesFromClipboard()
```

<a id="sym-868254"></a>

## SDMXFixtureTypeModesEditor::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 426 · function

```
void SDMXFixtureTypeModesEditor::OnPasteItems()
```

AST · строки 426–432

```
428 Объявляет — TArray<int32> NewlyAddedModeIndices;
429 Вызывает FixtureTypeSharedData->PasteModesFromClipboard(NewlyAddedModeIndices)
431 Вызывает FixtureTypeSharedData->SelectModes(NewlyAddedModeIndices)
```

<a id="sym-868255"></a>

## SDMXFixtureTypeModesEditor::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 434 · function

```
bool SDMXFixtureTypeModesEditor::CanDuplicateItems() const
```

AST · строки 434–438

```
436 Объявляет — int32 NumSelectedItems = ListView->GetNumItemsSelected();
437 Возвращает NumSelectedItems > 0
```

<a id="sym-868256"></a>

## SDMXFixtureTypeModesEditor::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 440 · function

```
void SDMXFixtureTypeModesEditor::OnDuplicateItems()
```

AST · строки 440–461

```
442 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
443 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Duplicate Modes, but many or no Fixture Type is selected. This should not be possible.")))
445   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
447     Объявляет — const FText TransactionText = FText::Format(LOCTEXT("DuplicateModesTransaction", "Duplicate Fixture {0}|plural(one=Mode, other=Modes)"), GetListSelectionAsModeIndices().Num());
448     Объявляет — const FScopedTransaction DuplicateModesTransaction(TransactionText);
450     Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes)))
452     Объявляет — TArray<int32> NewlyAddedModeIndices;
453     Вызывает FixtureType->DuplicateModes(GetListSelectionAsModeIndices(), NewlyAddedModeIndices)
455     Вызывает FixtureType->PostEditChange()
458     Вызывает FixtureTypeSharedData->SelectModes(NewlyAddedModeIndices)
```

<a id="sym-868257"></a>

## SDMXFixtureTypeModesEditor::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 463 · function

```
bool SDMXFixtureTypeModesEditor::CanDeleteItems() const
```

AST · строки 463–467

```
465 Объявляет — int32 NumSelectedItems = ListView->GetNumItemsSelected();
466 Возвращает NumSelectedItems > 0
```

<a id="sym-868258"></a>

## SDMXFixtureTypeModesEditor::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 469 · function

```
void SDMXFixtureTypeModesEditor::OnDeleteItems()
```

AST · строки 469–505

```
471 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
472 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Delete Modes, but many or no Fixture Type is selected. This should not be possible.")))
474   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
476     Объявляет — const FText TransactionText = FText::Format(LOCTEXT("DeleteModesTransaction", "Delete Fixture {0}|plural(one=Mode, other=Modes)"), GetListSelectionAsModeIndices().Num());
477     Объявляет — const FScopedTransaction DeleteModesTransaction(TransactionText);
479     Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes)))
481     Объявляет — const TArray<int32>& SelectedModeIndices = GetListSelectionAsModeIndices();
482     Вызывает FixtureType->RemoveModes(SelectedModeIndices)
484     Вызывает FixtureType->PostEditChange()
487     Если (FixtureType->Modes.Num() == 0)
489       Вызывает FixtureTypeSharedData->SelectModes(TArray<int32>())
491     Иначе
491       Если (SelectedModeIndices.Num() > 0)
493         Объявляет — const int32 DesiredSelection = SelectedModeIndices.Last() - SelectedModeIndices.Num() + 1;
494         Если (FixtureType->Modes.IsValidIndex(DesiredSelection))
496           Вызывает FixtureTypeSharedData->SelectModes(TArray<int32>({ DesiredSelection }))
498         Иначе
500           Вызывает FixtureTypeSharedData->SelectModes(TArray<int32>({ FixtureType->Modes.Num() - 1 }))
```

<a id="sym-868259"></a>

## SDMXFixtureTypeModesEditor::CanRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 507 · function

```
bool SDMXFixtureTypeModesEditor::CanRenameItem() const
```

AST · строки 507–511

```
509 Объявляет — int32 NumSelectedItems = ListView->GetNumItemsSelected();
510 Возвращает NumSelectedItems == 1
```

<a id="sym-868260"></a>

## SDMXFixtureTypeModesEditor::OnRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 513 · function

```
void SDMXFixtureTypeModesEditor::OnRenameItem()
```

AST · строки 513–531

```
515 Объявляет — TArray<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>> SelectedModeItems;
516 Вызывает ListView->GetSelectedItems(SelectedModeItems)
518 Если (SelectedModeItems.Num() == 1)
520   Объявляет — const TSharedPtr<FDMXFixtureTypeModesEditorModeItem>& SelectedItem = SelectedModeItems[0];
521   Объявляет — const TSharedPtr<SDMXFixtureTypeModesEditorModeRow>* SelectedRowPtr = ModeRows.FindByPredicate([SelectedItem](const TSharedPtr<SDMXFixtureTypeModesEditorModeRow>& ModeRow) { return ModeRow->GetModeItem() == SelectedItem; });
526   Если (SelectedRowPtr)
528     Вызывает (*SelectedRowPtr)->EnterModeNameEditingMode()
```

<a id="sym-868261"></a>

## SDMXFixtureTypeModesEditor::OnRenameItem::__anon2b4000150102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.cpp, строка 522 · function

```
SDMXFixtureTypeModesEditor::OnRenameItem::__anon2b4000150102(const TSharedPtr<SDMXFixtureTypeModesEditorModeRow>& ModeRow)
```

Лямбда AST · строки 522–524

```
521 Захват лямбды — [SelectedItem]
523 Возвращает ModeRow->GetModeItem() == SelectedItem
```

<a id="sym-868262"></a>

## SDMXFixtureTypeModesEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 28 · function

```
SDMXFixtureTypeModesEditor::SLATE_BEGIN_ARGS(SDMXFixtureTypeModesEditor)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-868263"></a>

## SDMXFixtureTypeModesEditor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 31 · prototype

```
SDMXFixtureTypeModesEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868264"></a>

## SDMXFixtureTypeModesEditor::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 38 · prototype

```
FReply SDMXFixtureTypeModesEditor::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868235)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-868265"></a>

## SDMXFixtureTypeModesEditor::RebuildList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 43 · prototype

```
void SDMXFixtureTypeModesEditor::RebuildList()
```

[Разбор связанной реализации](symbols-0869.md#sym-868238)

Комментарий исходника

```
Rebuilds the List of Modes
```

<a id="sym-868266"></a>

## SDMXFixtureTypeModesEditor::RebuildSelection

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 46 · prototype

```
void SDMXFixtureTypeModesEditor::RebuildSelection()
```

[Разбор связанной реализации](symbols-0869.md#sym-868239)

Комментарий исходника

```
Rebuilds selection from what's selected in Fixture Type Shared Data
```

<a id="sym-868267"></a>

## SDMXFixtureTypeModesEditor::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 49 · prototype

```
void SDMXFixtureTypeModesEditor::OnFixtureTypeChanged(const UDMXEntityFixtureType * ChangedFixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868237)

Комментарий исходника

```
Called when a fixture type changed
```

<a id="sym-868268"></a>

## SDMXFixtureTypeModesEditor::OnSearchTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 52 · prototype

```
void SDMXFixtureTypeModesEditor::OnSearchTextChanged(const FText & SearchText)
```

[Разбор связанной реализации](symbols-0869.md#sym-868236)

Комментарий исходника

```
Called when the Search Text changed
```

<a id="sym-868269"></a>

## SDMXFixtureTypeModesEditor::OnGenerateModeRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 55 · prototype

```
TSharedRef<ITableRow> SDMXFixtureTypeModesEditor::OnGenerateModeRow(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868240)

Комментарий исходника

```
Generates a row in the List of Modes
```

<a id="sym-868270"></a>

## SDMXFixtureTypeModesEditor::IsItemSelectedExclusively

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 58 · prototype

```
bool SDMXFixtureTypeModesEditor::IsItemSelectedExclusively(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> InItem) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868241)

Комментарий исходника

```
Returns true if the item is selected
```

<a id="sym-868271"></a>

## SDMXFixtureTypeModesEditor::OnListSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 61 · prototype

```
void SDMXFixtureTypeModesEditor::OnListSelectionChanged(TSharedPtr<FDMXFixtureTypeModesEditorModeItem> NewlySelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868242)

Комментарий исходника

```
Called when the selelction in the list changed
```

<a id="sym-868272"></a>

## SDMXFixtureTypeModesEditor::OnFixtureTypeSharedDataSelectedModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 64 · prototype

```
void SDMXFixtureTypeModesEditor::OnFixtureTypeSharedDataSelectedModes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868243)

Комментарий исходника

```
Called when modes were selected in Fixture Type Shared Data
```

<a id="sym-868273"></a>

## SDMXFixtureTypeModesEditor::OnRevisionCheckBoxStateChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 67 · prototype

```
void SDMXFixtureTypeModesEditor::OnRevisionCheckBoxStateChanged(ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0869.md#sym-868244)

Комментарий исходника

```
Called when the show all revisions check box state changed
```

<a id="sym-868274"></a>

## SDMXFixtureTypeModesEditor::GetRevisionCheckBoxVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 70 · prototype

```
EVisibility SDMXFixtureTypeModesEditor::GetRevisionCheckBoxVisibility() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868245)

Комментарий исходника

```
Returns the visibility of the Revisions section
```

<a id="sym-868275"></a>

## SDMXFixtureTypeModesEditor::GetListSelectionAsModeIndices

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 73 · prototype

```
TArray<int32> SDMXFixtureTypeModesEditor::GetListSelectionAsModeIndices() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868246)

Комментарий исходника

```
Returns the selected Modes in the List as Indices in the Modes array
```

<a id="sym-868276"></a>

## SDMXFixtureTypeModesEditor::OnListContextMenuOpening

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 76 · prototype

```
TSharedPtr<SWidget> SDMXFixtureTypeModesEditor::OnListContextMenuOpening()
```

[Разбор связанной реализации](symbols-0869.md#sym-868247)

Комментарий исходника

```
Called when the context menu of the list is opening
```

<a id="sym-868277"></a>

## SDMXFixtureTypeModesEditor::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 114 · prototype

```
void SDMXFixtureTypeModesEditor::RegisterCommands()
```

[Разбор связанной реализации](symbols-0869.md#sym-868248)

Комментарий исходника

```
Registers the commands
```

<a id="sym-868278"></a>

## SDMXFixtureTypeModesEditor::CanCutItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 116 · prototype

```
bool SDMXFixtureTypeModesEditor::CanCutItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868249)

<a id="sym-868279"></a>

## SDMXFixtureTypeModesEditor::OnCutSelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 117 · prototype

```
void SDMXFixtureTypeModesEditor::OnCutSelectedItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868250)

<a id="sym-868280"></a>

## SDMXFixtureTypeModesEditor::CanCopyItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 118 · prototype

```
bool SDMXFixtureTypeModesEditor::CanCopyItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868251)

<a id="sym-868281"></a>

## SDMXFixtureTypeModesEditor::OnCopySelectedItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 119 · prototype

```
void SDMXFixtureTypeModesEditor::OnCopySelectedItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868252)

<a id="sym-868282"></a>

## SDMXFixtureTypeModesEditor::CanPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 120 · prototype

```
bool SDMXFixtureTypeModesEditor::CanPasteItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868253)

<a id="sym-868283"></a>

## SDMXFixtureTypeModesEditor::OnPasteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 121 · prototype

```
void SDMXFixtureTypeModesEditor::OnPasteItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868254)

<a id="sym-868284"></a>

## SDMXFixtureTypeModesEditor::CanDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 122 · prototype

```
bool SDMXFixtureTypeModesEditor::CanDuplicateItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868255)

<a id="sym-868285"></a>

## SDMXFixtureTypeModesEditor::OnDuplicateItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 123 · prototype

```
void SDMXFixtureTypeModesEditor::OnDuplicateItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868256)

<a id="sym-868286"></a>

## SDMXFixtureTypeModesEditor::CanDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 124 · prototype

```
bool SDMXFixtureTypeModesEditor::CanDeleteItems() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868257)

<a id="sym-868287"></a>

## SDMXFixtureTypeModesEditor::OnDeleteItems

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 125 · prototype

```
void SDMXFixtureTypeModesEditor::OnDeleteItems()
```

[Разбор связанной реализации](symbols-0869.md#sym-868258)

<a id="sym-868288"></a>

## SDMXFixtureTypeModesEditor::CanRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 126 · prototype

```
bool SDMXFixtureTypeModesEditor::CanRenameItem() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868259)

<a id="sym-868289"></a>

## SDMXFixtureTypeModesEditor::OnRenameItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditor.h, строка 127 · prototype

```
void SDMXFixtureTypeModesEditor::OnRenameItem()
```

[Разбор связанной реализации](symbols-0869.md#sym-868260)

<a id="sym-868290"></a>

## SDMXFixtureTypeModesEditorCategoryRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.cpp, строка 22 · function

```
void SDMXFixtureTypeModesEditorCategoryRow::Construct(const FArguments & InArgs,const TSharedRef<FDMXEditor> & InDMXEditor)
```

AST · строки 22–84

```
24 Записывает в WeakDMXEditor значение InDMXEditor
25 Записывает в SharedData значение InDMXEditor->GetFixtureTypeSharedData()
27 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SBorder) .Padding(3.0f) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ // Search box SNew(SSearchBox) .HintText(LOCTEXT("SearchModesHint", "Search")) .OnTextChanged(InArgs._OnSearchTextChanged) ] // 'Add Mode' Button + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoWidth() .Padding(10.f, 2.f, 2.f, 2.f) [ SNew(SButton) .IsEnabled(this, &SDMXFixtureTypeModesEditorCategoryRow::GetIsAddModeButtonEnabled) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(this, &SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonTooltipText) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXFixtureTypeModesEditorCategoryRow::OnAddModeButtonClicked) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.f, 1.f)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2.f, 0.f, 2.f, 0.f)) [ SNew(STextBlock) .Text(this, &SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonText) ] ] ] ] ]
```

<a id="sym-868291"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetIsAddModeButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.cpp, строка 86 · function

```
bool SDMXFixtureTypeModesEditorCategoryRow::GetIsAddModeButtonEnabled() const
```

AST · строки 86–91

```
88 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
90 Возвращает SelectedFixtureTypes.Num() == 1
```

<a id="sym-868292"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.cpp, строка 93 · function

```
FText SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonTooltipText() const
```

AST · строки 93–101

```
95 Если (GetIsAddModeButtonEnabled())
97   Возвращает FDMXEditorCommands::Get().AddNewFixtureTypeMode->GetDescription()
100 Возвращает NSLOCTEXT("SDMXFixtureTypeModesEditorCategoryRow", "AddModeButtonDisabledTooltip", "Please select a single Fixture Type to add a Mode to it.")
```

<a id="sym-868293"></a>

## SDMXFixtureTypeModesEditorCategoryRow::OnAddModeButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.cpp, строка 103 · function

```
FReply SDMXFixtureTypeModesEditorCategoryRow::OnAddModeButtonClicked() const
```

AST · строки 103–127

```
105 Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>>& SelectedFixtureTypes = SharedData->GetSelectedFixtureTypes();
106 Если (ensureMsgf(SelectedFixtureTypes.Num() == 1, TEXT("Trying to Add Mode, but many or no Fixture Type is selected. This should not be possible.")))
108   Если (UDMXEntityFixtureType* FixtureType = SelectedFixtureTypes[0].Get())
110     Объявляет — const FScopedTransaction AddModeTransaction(LOCTEXT("AddModeTransaction", "Add Fixture Mode"));
111     Вызывает FixtureType->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Modes)))
113     Объявляет — const int32 NewModeIndex = FixtureType->AddMode();
115     Вызывает FixtureType->PostEditChange()
117     Если (NewModeIndex != INDEX_NONE)
119       Вызывает SharedData->SelectModes(TArray<int32>({ NewModeIndex }))
122     Возвращает FReply::Handled()
126 Возвращает FReply::Unhandled()
```

<a id="sym-868294"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.cpp, строка 129 · function

```
FText SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonText() const
```

AST · строки 129–137

```
131 Если (GetIsAddModeButtonEnabled())
133   Возвращает FDMXEditorCommands::Get().AddNewFixtureTypeMode->GetLabel()
136 Возвращает NSLOCTEXT("SDMXFixtureTypeModesEditorCategoryRow", "AddModeButtonDisabled", "Please select a single Fixture Type to add a Mode to it.")
```

<a id="sym-868295"></a>

## SDMXFixtureTypeModesEditorCategoryRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 18 · function

```
SDMXFixtureTypeModesEditorCategoryRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeModesEditorCategoryRow)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-868296"></a>

## SDMXFixtureTypeModesEditorCategoryRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 22 · prototype

```
SDMXFixtureTypeModesEditorCategoryRow::SLATE_EVENT(FOnTextChanged,OnSearchTextChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when the search text changed
```

<a id="sym-868297"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetIsAddModeButtonEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 31 · prototype

```
bool SDMXFixtureTypeModesEditorCategoryRow::GetIsAddModeButtonEnabled() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868291)

Комментарий исходника

```
Called to determine wether the 'Add New Mode' button is enabled
```

<a id="sym-868298"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonTooltipText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 34 · prototype

```
FText SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonTooltipText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868292)

Комментарий исходника

```
Called to get the tooltip text of the 'Add New Mode' button
```

<a id="sym-868299"></a>

## SDMXFixtureTypeModesEditorCategoryRow::OnAddModeButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 37 · prototype

```
FReply SDMXFixtureTypeModesEditorCategoryRow::OnAddModeButtonClicked() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868293)

Комментарий исходника

```
Called when the 'Add New Mode' button was clicked
```

<a id="sym-868300"></a>

## SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorCategoryRow.h, строка 40 · prototype

```
FText SDMXFixtureTypeModesEditorCategoryRow::GetAddModeButtonText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868294)

Комментарий исходника

```
Called to get the text of the 'Add New Mode' button
```

<a id="sym-868301"></a>

## SDMXFixtureTypeModesEditorModeRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.cpp, строка 18 · function

```
void SDMXFixtureTypeModesEditorModeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,TSharedRef<FDMXFixtureTypeModesEditorModeItem> InModeItem)
```

AST с фрагментами · строки 18–57

```
20 Записывает в ModeItem значение InModeItem
21 Записывает в IsSelected значение InArgs._IsSelected
23 Фрагмент с неоднозначным синтаксисом — STableRow<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>>::Construct(typename STableRow<TSharedPtr<FDMXFixtureTypeModesEditorModeItem>>::FArguments(), OwnerTable)
23 Операция — ;
25 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .FillWidth(1) [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Text_Lambda([this]() { return ModeItem->GetModeName(); }) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .IsReadOnly(false) .OnVerifyTextChanged(this, &SDMXFixtureTypeModesEditorModeRow::OnVerifyModeNameChanged) .OnTextCommitted(this, &SDMXFixtureTypeModesEditorModeRow::OnModeNameCommitted) .IsSelected(IsSelected) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3.f, 0) [ SAssignNew(PopupErrorText, SPopupErrorText) ] ]
56 Вызывает PopupErrorText->SetError(FText::GetEmpty())
```

<a id="sym-868302"></a>

## SDMXFixtureTypeModesEditorModeRow::Construct::__anond24e2a320102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.cpp, строка 38 · function

```
SDMXFixtureTypeModesEditorModeRow::Construct::__anond24e2a320102()
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [this]
39 Возвращает ModeItem->GetModeName()
```

<a id="sym-868303"></a>

## SDMXFixtureTypeModesEditorModeRow::EnterModeNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.cpp, строка 59 · function

```
void SDMXFixtureTypeModesEditorModeRow::EnterModeNameEditingMode()
```

Передаёт управление InlineEditableTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает InlineEditableTextBlock->EnterEditingMode()
```

<a id="sym-868304"></a>

## SDMXFixtureTypeModesEditorModeRow::OnVerifyModeNameChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.cpp, строка 64 · function

```
bool SDMXFixtureTypeModesEditorModeRow::OnVerifyModeNameChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 64–79

```
66 Объявляет — FText InvalidReason;
67 Объявляет — const bool bValidModeName = ModeItem->IsValidModeName(InNewText, InvalidReason);
69 Если (bValidModeName)
71   Вызывает PopupErrorText->SetError(FText::GetEmpty())
73 Иначе
75   Вызывает PopupErrorText->SetError(InvalidReason)
78 Возвращает true
```

<a id="sym-868305"></a>

## SDMXFixtureTypeModesEditorModeRow::OnModeNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.cpp, строка 81 · function

```
void SDMXFixtureTypeModesEditorModeRow::OnModeNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 81–94

```
83 Если (InNewText.IsEmpty())
85   Завершает вызов без значения
88 Объявляет — FText UniqueModeName;
89 Вызывает ModeItem->SetModeName(InNewText, UniqueModeName)
91 Вызывает InlineEditableTextBlock->SetText(UniqueModeName)
93 Вызывает PopupErrorText->SetError(FText::GetEmpty())
```

<a id="sym-868306"></a>

## SDMXFixtureTypeModesEditorModeRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 23 · function

```
SDMXFixtureTypeModesEditorModeRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeModesEditorModeRow)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-868307"></a>

## SDMXFixtureTypeModesEditorModeRow::SLATE_EVENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 27 · prototype

```
SDMXFixtureTypeModesEditorModeRow::SLATE_EVENT(FIsSelected,IsSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Callback to check if the row is selected (should be hooked up if a parent widget is handling selection or focus)
```

<a id="sym-868308"></a>

## SDMXFixtureTypeModesEditorModeRow::EnterModeNameEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 35 · prototype

```
void SDMXFixtureTypeModesEditorModeRow::EnterModeNameEditingMode()
```

[Разбор связанной реализации](symbols-0869.md#sym-868303)

Комментарий исходника

```
Enters editing the Mode name in its text box
```

<a id="sym-868309"></a>

## SDMXFixtureTypeModesEditorModeRow::GetModeItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 38 · function

```
const TSharedPtr<FDMXFixtureTypeModesEditorModeItem> SDMXFixtureTypeModesEditorModeRow::GetModeItem() const
```

AST · строки 38–38

```
38 Возвращает ModeItem
```

<a id="sym-868310"></a>

## SDMXFixtureTypeModesEditorModeRow::OnVerifyModeNameChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 42 · prototype

```
bool SDMXFixtureTypeModesEditorModeRow::OnVerifyModeNameChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0869.md#sym-868304)

Комментарий исходника

```
Called to verify the Mode Name when the User is interactively changing it
```

<a id="sym-868311"></a>

## SDMXFixtureTypeModesEditorModeRow::OnModeNameCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeModesEditorModeRow.h, строка 45 · prototype

```
void SDMXFixtureTypeModesEditorModeRow::OnModeNameCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868305)

Комментарий исходника

```
Called when Mode Name was comitted
```

<a id="sym-868312"></a>

## SDMXFixtureTypeTree::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 30 · function

```
void SDMXFixtureTypeTree::Construct(const FArguments & InArgs)
```

AST · строки 30–61

```
32 Объявляет — SDMXEntityTreeViewBase::FArguments BaseArguments = SDMXEntityTreeViewBase::FArguments() .DMXEditor(InArgs._DMXEditor);
36 Вызывает SDMXEntityTreeViewBase::Construct(BaseArguments)
38 Если (const TSharedPtr<FDMXEditor> PinnedDMXEditor = DMXEditor.Pin())
40   Вызывает CommandList->MapAction(FDMXEditorCommands::Get().AddNewEntityFixtureType, FUIAction(FExecuteAction::CreateSP(this, &SDMXFixtureTypeTree::AddNewFixtureType)) )
44   Записывает в FixtureTypeSharedData значение PinnedDMXEditor->GetFixtureTypeSharedData()
45   Вызывает FixtureTypeSharedData->OnFixtureTypesSelected.AddSP(this, &SDMXFixtureTypeTree::OnFixtureTypesSelected)
46   Вызывает PinnedDMXEditor->GetFixturePatchSharedData()->OnFixturePatchSelectionChanged.AddSP(this, &SDMXFixtureTypeTree::OnFixturePatchesSelected)
49   Вызывает PinnedDMXEditor->GetDMXLibrary()->GetOnEntitiesAdded().AddSP(this, &SDMXFixtureTypeTree::OnEntitiesAdded)
50   Вызывает PinnedDMXEditor->GetDMXLibrary()->GetOnEntitiesRemoved().AddSP(this, &SDMXFixtureTypeTree::OnEntitiesRemoved)
51   Вызывает UDMXEntityFixtureType::GetOnFixtureTypeChanged().AddSP(this, &SDMXFixtureTypeTree::OnFixtureTypeChanged)
54   Объявляет — TArray<UDMXEntityFixtureType*> FixtureTypes = GetDMXLibrary()->GetEntitiesTypeCast<UDMXEntityFixtureType>();
55   Если (FixtureTypes.Num() > 0)
57     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> InitialSelection = { FixtureTypes[0] };
58     Вызывает FixtureTypeSharedData->SelectFixtureTypes(InitialSelection)
```

<a id="sym-868313"></a>

## SDMXFixtureTypeTree::CreateEntityNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 63 · function

```
TSharedPtr<FDMXEntityTreeEntityNode> SDMXFixtureTypeTree::CreateEntityNode(UDMXEntity * Entity)
```

AST · строки 63–77

```
65 Вызывает check(Entity)
66 Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> NewNode = MakeShared<FDMXEntityTreeEntityNode>(Entity);
67 Вызывает RefreshFilteredState(NewNode, false)
70 Объявляет — FText InvalidReason;
71 Если (!Entity->IsValidEntity(InvalidReason))
73   Вызывает NewNode->SetErrorStatus(InvalidReason)
76 Возвращает NewNode
```

<a id="sym-868314"></a>

## SDMXFixtureTypeTree::GenerateAddNewEntityButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 79 · function

```
TSharedRef<SWidget> SDMXFixtureTypeTree::GenerateAddNewEntityButton()
```

AST · строки 79–112

```
81 Объявляет — FText AddButtonLabel = FDMXEditorCommands::Get().AddNewEntityFixtureType->GetLabel();
82 Объявляет — FText AddButtonToolTip = FDMXEditorCommands::Get().AddNewEntityFixtureType->GetDescription();
84 Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .ToolTipText(AddButtonToolTip) .ContentPadding(FMargin(5.0f, 1.0f)) .OnClicked(this, &SDMXFixtureTypeTree::OnAddNewFixtureTypeClicked) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0, 1)) [ SNew(SImage) .Image(FAppStyle::GetBrush("Plus")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(2, 0, 2, 0)) [ SNew(STextBlock) .Text(AddButtonLabel) ] ]
```

<a id="sym-868315"></a>

## SDMXFixtureTypeTree::RebuildNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 114 · function

```
void SDMXFixtureTypeTree::RebuildNodes(const TSharedPtr<FDMXEntityTreeRootNode> & InRootNode)
```

AST · строки 114–151

```
116 Вызывает EntityNodeToEntityRowMap.Reset()
118 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
119 Вызывает check(IsValid(Library))
121 Вызывает Library->ForEachEntityOfType<UDMXEntityFixtureType>([this](UDMXEntityFixtureType* FixtureType) { // Create this entity's node TSharedPtr<FDMXEntityTreeEntityNode> FixtureTypeNode = CreateEntityNode(FixtureType); // For each Entity, we find or create a category node then add the entity as its child const FDMXFixtureCategory DMXCategory = FixtureType->DMXCategory; const FText DMXCategoryName = FText::FromName(DMXCategory); // Get the category if already existent or create it constexpr FDMXEntityTreeCategoryNode::ECategoryType CategoryType = FDMXEntityTreeCategoryNode::ECategoryType::DMXCategory; TSharedPtr<FDMXEntityTreeNodeBase> CategoryNode = GetOrCreateCategoryNode(CategoryType, DMXCategoryName, FixtureType->DMXCategory); CategoryNode->AddChild(FixtureTypeNode); } )
138 Вызывает InRootNode->SortChildren()
141 Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
142 Объявляет — TArray<UDMXEntity*> SelectedEntities;
143 Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> WeakFixtureType : SelectedFixtureTypes)
145   Если (WeakFixtureType.IsValid())
147     Вызывает SelectedEntities.Add(WeakFixtureType.Get())
150 Вызывает SelectItemsByEntities(SelectedEntities)
```

<a id="sym-868316"></a>

## SDMXFixtureTypeTree::RebuildNodes::__anona9d07ee60102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 122 · function

```
SDMXFixtureTypeTree::RebuildNodes::__anona9d07ee60102(UDMXEntityFixtureType* FixtureType)
```

Лямбда AST · строки 122–135

```
121 Захват лямбды — [this]
124 Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> FixtureTypeNode = CreateEntityNode(FixtureType);
127 Объявляет — const FDMXFixtureCategory DMXCategory = FixtureType->DMXCategory;
128 Объявляет — const FText DMXCategoryName = FText::FromName(DMXCategory);
131 Объявляет — constexpr FDMXEntityTreeCategoryNode::ECategoryType CategoryType = FDMXEntityTreeCategoryNode::ECategoryType::DMXCategory;
132 Объявляет — TSharedPtr<FDMXEntityTreeNodeBase> CategoryNode = GetOrCreateCategoryNode(CategoryType, DMXCategoryName, FixtureType->DMXCategory);
134 Вызывает CategoryNode->AddChild(FixtureTypeNode)
```

<a id="sym-868317"></a>

## SDMXFixtureTypeTree::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 153 · function

```
TSharedRef<ITableRow> SDMXFixtureTypeTree::OnGenerateRow(TSharedPtr<FDMXEntityTreeNodeBase> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 153–185

```
156 Если (Node->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::CategoryNode)
158   Вызывает SetNodeExpansion(Node, true)
160   Объявляет — const TSharedPtr<FDMXEntityTreeCategoryNode> CategoryNode = StaticCastSharedPtr<FDMXEntityTreeCategoryNode>(Node);
161   Объявляет — constexpr bool bIsRootCategory = true;
163   Возвращает SNew(SDMXFixtureTypeTreeCategoryRow, OwnerTable, CategoryNode, bIsRootCategory, SharedThis(this)) .OnFixtureTypeOrderChanged(OnEntityOrderChangedDelegate) [ SNew(STextBlock) .Text(Node->GetDisplayNameText()) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ]
172 Иначе
174   Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(Node);
176   Объявляет — TSharedRef<SDMXFixtureTypeTreeFixtureTypeRow> FixtureTypeRow = SNew(SDMXFixtureTypeTreeFixtureTypeRow, EntityNode, OwnerTable, SharedThis(this)) .OnGetFilterText(this, &SDMXFixtureTypeTree::GetFilterText) .OnEntityDragged(this, &SDMXFixtureTypeTree::OnEntitiesDragged) .OnFixtureTypeOrderChanged(OnEntityOrderChangedDelegate);
181   Вызывает EntityNodeToEntityRowMap.Add(EntityNode.ToSharedRef(), FixtureTypeRow)
183   Возвращает FixtureTypeRow
```

<a id="sym-868318"></a>

## SDMXFixtureTypeTree::OnContextMenuOpen

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 187 · function

```
TSharedPtr<SWidget> SDMXFixtureTypeTree::OnContextMenuOpen()
```

AST · строки 187–216

```
189 Объявляет — const bool bCloseWindowAfterMenuSelection = true;
190 Объявляет — FMenuBuilder MenuBuilder(bCloseWindowAfterMenuSelection, CommandList);
192 Если (GetSelectedEntities().Num() > 0)
194   Вызывает MenuBuilder.BeginSection("BasicOperations")
196   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename)
197   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Cut)
198   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Copy)
199   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
200   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Duplicate)
201   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
203   Вызывает MenuBuilder.EndSection()
205 Иначе
207   Вызывает MenuBuilder.BeginSection("BasicOperations")
209   Вызывает MenuBuilder.AddMenuEntry(FDMXEditorCommands::Get().AddNewEntityFixtureType)
210   Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Paste)
212   Вызывает MenuBuilder.EndSection()
215 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-868319"></a>

## SDMXFixtureTypeTree::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 218 · function

```
void SDMXFixtureTypeTree::OnSelectionChanged(TSharedPtr<FDMXEntityTreeNodeBase> InSelectedNodePtr,ESelectInfo::Type SelectInfo)
```

AST · строки 218–260

```
220 Если (!bChangingSelection)
222   Объявляет — TGuardValue<bool> RecursionGuard(bChangingSelection, true);
224   Объявляет — const TArray<UDMXEntity*> NewSelection = GetSelectedEntities();
227   Если (GetSelectedEntities().Num() == 0)
229     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> OldSelection = FixtureTypeSharedData->GetSelectedFixtureTypes();
230     Объявляет — TArray<UDMXEntity*> OldSelectionAsEntities;
231     Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> SelectedFixtureType : OldSelection)
233       Если (UDMXEntityFixtureType* SelectedEntity = SelectedFixtureType.Get())
235         Вызывает OldSelectionAsEntities.Add(SelectedEntity)
239     Если (OldSelectionAsEntities.Num() > 0)
241       Вызывает SelectItemsByEntities(OldSelectionAsEntities)
244   Иначе
247     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes;
249     Перебор — for (UDMXEntity* Entity : NewSelection)
251       Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(Entity))
253         Вызывает SelectedFixtureTypes.Add(FixtureType)
257     Вызывает FixtureTypeSharedData->SelectFixtureTypes(SelectedFixtureTypes)
```

<a id="sym-868320"></a>

## SDMXFixtureTypeTree::OnCutSelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 262 · function

```
void SDMXFixtureTypeTree::OnCutSelectedNodes()
```

AST · строки 262–269

```
264 Объявляет — TArray<UDMXEntity*>&& SelectedNodes = GetSelectedEntities();
265 Объявляет — const FScopedTransaction Transaction(SelectedNodes.Num() > 1 ? LOCTEXT("CutFixtureTypes", "Cut Fixture Types") : LOCTEXT("CutFixtureType", "Cut Fixture Type"));
267 Вызывает OnCopySelectedNodes()
268 Вызывает OnDeleteNodes()
```

<a id="sym-868321"></a>

## SDMXFixtureTypeTree::CanCutNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 271 · function

```
bool SDMXFixtureTypeTree::CanCutNodes() const
```

AST · строки 271–274

```
273 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-868322"></a>

## SDMXFixtureTypeTree::OnCopySelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 276 · function

```
void SDMXFixtureTypeTree::OnCopySelectedNodes()
```

AST · строки 276–282

```
278 Объявляет — TArray<UDMXEntity*>&& EntitiesToCopy = GetSelectedEntities();
281 Вызывает FDMXEditorUtils::CopyEntities(MoveTemp(EntitiesToCopy))
```

<a id="sym-868323"></a>

## SDMXFixtureTypeTree::CanCopyNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 284 · function

```
bool SDMXFixtureTypeTree::CanCopyNodes() const
```

AST · строки 284–288

```
286 Объявляет — TArray<UDMXEntity*>&& EntitiesToCopy = GetSelectedEntities();
287 Возвращает EntitiesToCopy.Num() > 0
```

<a id="sym-868324"></a>

## SDMXFixtureTypeTree::OnPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 290 · function

```
void SDMXFixtureTypeTree::OnPasteNodes()
```

AST · строки 290–330

```
293 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
294 Вызывает check(IsValid(Library))
297 Объявляет — TArray<UDMXEntity*> NewObjects = FDMXEditorUtils::CreateEntitiesFromClipboard(Library);
299 Если (NewObjects.Num() != 0)
302   Объявляет — const FScopedTransaction PasteEntities(NewObjects.Num() > 1 ? LOCTEXT("PasteFixtureTypes", "Paste Fixture Types") : LOCTEXT("PasteFixtureType", "Paste Fixture Type"));
303   Вызывает Library->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
306   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> NewFixtureTypes;
307   Перебор — for (UDMXEntity* NewEntity : NewObjects)
309     Вызывает check(NewEntity)
312     Вызывает NewEntity->Rename(*MakeUniqueObjectName(Library, NewEntity->GetClass()).ToString(), Library, REN_DoNotDirty | REN_DontCreateRedirectors)
315     Вызывает NewEntity->SetName(FDMXRuntimeUtils::FindUniqueEntityName(Library, NewEntity->GetClass(), NewEntity->GetDisplayName()))
318     Вызывает NewEntity->SetParentLibrary(Library)
319     Вызывает NewEntity->RefreshID()
321     Вызывает NewFixtureTypes.Add(CastChecked<UDMXEntityFixtureType>(NewEntity))
324   Вызывает Library->PostEditChange()
326   Вызывает FixtureTypeSharedData->SelectFixtureTypes(NewFixtureTypes)
328   Вызывает UpdateTree()
```

<a id="sym-868325"></a>

## SDMXFixtureTypeTree::CanPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 332 · function

```
bool SDMXFixtureTypeTree::CanPasteNodes() const
```

AST · строки 332–338

```
334 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
335 Вызывает check(IsValid(Library))
337 Возвращает FDMXEditorUtils::CanPasteEntities(Library)
```

<a id="sym-868326"></a>

## SDMXFixtureTypeTree::OnDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 340 · function

```
void SDMXFixtureTypeTree::OnDuplicateNodes()
```

AST · строки 340–376

```
342 Объявляет — UDMXLibrary* Library = GetDMXLibrary();
343 Вызывает check(IsValid(Library))
345 Объявляет — TArray<UDMXEntity*> SelectedEntities = GetSelectedEntities();
347 Если (Library && SelectedEntities.Num() > 0)
349   Объявляет — const FScopedTransaction Transaction(SelectedEntities.Num() > 1 ? LOCTEXT("DuplicateFixtureTypes", "Duplicate Fixture Types") : LOCTEXT("DuplicateFixtureType", "Duplicate Fixture Type"));
350   Вызывает Library->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
352   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> NewFixtureTypes;
353   Вызывает NewFixtureTypes.Reserve(SelectedEntities.Num())
356   Объявляет — int32 NewEntityIndex = Library->FindEntityIndex(SelectedEntities.Last(0));
357   Перебор — for (UDMXEntity* Entity : SelectedEntities)
359     Объявляет — FObjectDuplicationParameters DuplicationParams(Entity, GetDMXLibrary());
361     Если (UDMXEntityFixtureType* EntityCopy = CastChecked<UDMXEntityFixtureType>(StaticDuplicateObjectEx(DuplicationParams)))
363       Вызывает EntityCopy->SetName(FDMXRuntimeUtils::FindUniqueEntityName(Library, EntityCopy->GetClass(), EntityCopy->GetDisplayName()))
364       Вызывает NewFixtureTypes.Add(EntityCopy)
366       Вызывает Library->SetEntityIndex(EntityCopy, ++NewEntityIndex)
370   Вызывает Library->PostEditChange()
372   Вызывает FixtureTypeSharedData->SelectFixtureTypes(NewFixtureTypes)
374   Вызывает UpdateTree()
```

<a id="sym-868327"></a>

## SDMXFixtureTypeTree::CanDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 378 · function

```
bool SDMXFixtureTypeTree::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает CanCopyNodes()
```

<a id="sym-868328"></a>

## SDMXFixtureTypeTree::OnDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 383 · function

```
void SDMXFixtureTypeTree::OnDeleteNodes()
```

AST · строки 383–499

```
386 Объявляет — TArray<UDMXEntity*> EntitiesToDelete = GetSelectedEntities();
388 Объявляет — TArray<UDMXEntityFixtureType*> FixtureTypesToDelete;
389 Перебор — for (UDMXEntity* Entity : EntitiesToDelete)
391   Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(Entity))
393     Вызывает FixtureTypesToDelete.Add(FixtureType)
397 Если (FixtureTypesToDelete.Num() == 0)
399   Завершает вызов без значения
403 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
404 Объявляет — TArray<UDMXEntity*> EntitiesInUse;
405 Перебор — for (UDMXEntity* Entity : EntitiesToDelete)
407   Если (FDMXEditorUtils::IsEntityUsed(DMXLibrary, Entity))
409     Вызывает EntitiesInUse.Add(Entity)
414 Объявляет — const bool bConfirmDelete = [&EntitiesInUse]() { if (EntitiesInUse.Num() > 0) { const FText ConfirmDeleteText = FText::Format(LOCTEXT("ConfirmDeleteEntityInUse", "Fixture Patches use {0}|plural(one = this, other = these) Fixture {0}|plural(one = Type, other = Types). Do you really want to delete {0}|plural(one = it, other = them)?"), EntitiesInUse.Num() == 1); const FText DialogTitleText = LOCTEXT("DeleteFixtureTypesDialogTitle", "Delete Fixture Types"); EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, ConfirmDeleteText, DialogTitleText); if (DialogResult == EAppReturnType::No) { return false; } } return true; }();
434 Если (bConfirmDelete)
437   Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNodeToSelect = [&FixtureTypesToDelete, this]() -> TSharedPtr<FDMXEntityTreeEntityNode> { const TArray<TSharedPtr<FDMXEntityTreeEntityNode>> EntityNodes = GetEntityNodes(); for (const TSharedPtr<FDMXEntityTreeEntityNode>& EntityNode : EntityNodes) { if (EntityNode.IsValid() && !FixtureTypesToDelete.Contains(EntityNode->GetEntity())) { return EntityNode; } } return nullptr; }();
452   Если (EntityNodeToSelect.IsValid())
454     Если (UDMXEntityFixtureType* FixtureTypeToSelect = Cast<UDMXEntityFixtureType>(EntityNodeToSelect->GetEntity()))
456       Вызывает SelectItemByNode(EntityNodeToSelect.ToSharedRef())
458       Объявляет — const TArray<TWeakObjectPtr<UDMXEntityFixtureType>> FixtureTypesToSelect = { FixtureTypeToSelect };
459       Вызывает FixtureTypeSharedData->SelectFixtureTypes(FixtureTypesToSelect)
462   Иначе
465     Вызывает FixtureTypeSharedData->SelectFixtureTypes(TArray<TWeakObjectPtr<UDMXEntityFixtureType>>())
468   Объявляет — const FScopedTransaction Transaction(EntitiesToDelete.Num() > 1 ? LOCTEXT("RemoveEntities", "Remove Entities") : LOCTEXT("RemoveEntity", "Remove Entity"));
471   Объявляет — const TArray<UDMXEntityFixturePatch*> FixturePatches = DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>();
472   Объявляет — TArray<UDMXEntityFixturePatch*> AffectedFixturePatches;
473   Вызывает Algo::TransformIf(FixturePatches, AffectedFixturePatches, [&FixtureTypesToDelete](const UDMXEntityFixturePatch* FixturePatch) { return FixturePatch && FixtureTypesToDelete.Contains(FixturePatch->GetFixtureType()); }, [&FixtureTypesToDelete](UDMXEntityFixturePatch* FixturePatch) { return FixturePatch; })
482   Перебор — for (UDMXEntityFixturePatch* FixturePatch : AffectedFixturePatches)
484     Вызывает FixturePatch->Modify()
488   Вызывает DMXLibrary->PreEditChange(UDMXLibrary::StaticClass()->FindPropertyByName(UDMXLibrary::GetEntitiesPropertyName()))
489   Перебор — for (UDMXEntityFixtureType* FixtureType : FixtureTypesToDelete)
491     Вызывает ensureMsgf(DMXLibrary == FixtureType->GetParentLibrary(), TEXT("Unexpected DMX Library of Fixture Type and DMX Library of Editor do not match when removing Fixture Types."))
492     Объявляет — const FDMXEntityFixtureTypeRef FixtureTypeRef(FixtureType);
493     Вызывает UDMXEntityFixtureType::RemoveFixtureTypeFromLibrary(FixtureTypeRef)
495   Вызывает DMXLibrary->PostEditChange()
497   Вызывает UpdateTree()
```

<a id="sym-868329"></a>

## SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 415 · function

```
SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60202()
```

Лямбда AST · строки 415–432

```
414 Захват лямбды — [&EntitiesInUse]
416 Если (EntitiesInUse.Num() > 0)
418   Объявляет — const FText ConfirmDeleteText = FText::Format(LOCTEXT("ConfirmDeleteEntityInUse", "Fixture Patches use {0}|plural(one = this, other = these) Fixture {0}|plural(one = Type, other = Types). Do you really want to delete {0}|plural(one = it, other = them)?"), EntitiesInUse.Num() == 1);
422   Объявляет — const FText DialogTitleText = LOCTEXT("DeleteFixtureTypesDialogTitle", "Delete Fixture Types");
424   Объявляет — EAppReturnType::Type DialogResult = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::No, ConfirmDeleteText, DialogTitleText);
425   Если (DialogResult == EAppReturnType::No)
427     Возвращает false
431 Возвращает true
```

<a id="sym-868330"></a>

## SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 438 · function

```
TSharedPtr<FDMXEntityTreeEntityNode> SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60302()
```

Лямбда AST · строки 438–449

```
437 Захват лямбды — [&FixtureTypesToDelete, this]
439 Объявляет — const TArray<TSharedPtr<FDMXEntityTreeEntityNode>> EntityNodes = GetEntityNodes();
441 Перебор — for (const TSharedPtr<FDMXEntityTreeEntityNode>& EntityNode : EntityNodes)
443   Если (EntityNode.IsValid() && !FixtureTypesToDelete.Contains(EntityNode->GetEntity()))
445     Возвращает EntityNode
448 Возвращает nullptr
```

<a id="sym-868331"></a>

## SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 475 · function

```
SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60402(const UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — [&FixtureTypesToDelete]
476 Возвращает FixturePatch && FixtureTypesToDelete.Contains(FixturePatch->GetFixtureType())
```

<a id="sym-868332"></a>

## SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 479 · function

```
SDMXFixtureTypeTree::OnDeleteNodes::__anona9d07ee60502(UDMXEntityFixturePatch* FixturePatch)
```

Лямбда AST · строки 479–481

```
478 Захват лямбды — [&FixtureTypesToDelete]
480 Возвращает FixturePatch
```

<a id="sym-868333"></a>

## SDMXFixtureTypeTree::CanDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 501 · function

```
bool SDMXFixtureTypeTree::CanDeleteNodes() const
```

AST · строки 501–504

```
503 Возвращает GetSelectedEntities().Num() > 0
```

<a id="sym-868334"></a>

## SDMXFixtureTypeTree::OnRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 506 · function

```
void SDMXFixtureTypeTree::OnRenameNode()
```

AST · строки 506–522

```
508 Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SelectedItems = GetSelectedNodes();
510 Если (SelectedItems.Num() == 1 && SelectedItems[0].IsValid() && SelectedItems[0]->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode)
512   Вызывает RequestScrollIntoView(SelectedItems[0].ToSharedRef())
514   Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(SelectedItems[0]);
515   Объявляет — const TSharedPtr<SDMXFixtureTypeTreeFixtureTypeRow> FixtureTypeRow = FindEntityRowByNode(EntityNode.ToSharedRef());
517   Если (FixtureTypeRow.IsValid())
519     Вызывает FixtureTypeRow->EnterRenameMode()
```

<a id="sym-868335"></a>

## SDMXFixtureTypeTree::CanRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 524 · function

```
bool SDMXFixtureTypeTree::CanRenameNode() const
```

AST · строки 524–532

```
526 Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SelectedItems = GetSelectedNodes();
528 Возвращает SelectedItems.Num() == 1 && SelectedItems[0].IsValid() && SelectedItems[0]->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode
```

<a id="sym-868336"></a>

## SDMXFixtureTypeTree::FindEntityRowByNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 534 · function

```
TSharedPtr<SDMXFixtureTypeTreeFixtureTypeRow> SDMXFixtureTypeTree::FindEntityRowByNode(const TSharedRef<FDMXEntityTreeEntityNode> & EntityNode)
```

AST · строки 534–542

```
536 Если (const TSharedRef<SDMXFixtureTypeTreeFixtureTypeRow>* RowPtr = EntityNodeToEntityRowMap.Find(EntityNode))
538   Возвращает *RowPtr
541 Возвращает nullptr
```

<a id="sym-868337"></a>

## SDMXFixtureTypeTree::OnFixtureTypesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 544 · function

```
void SDMXFixtureTypeTree::OnFixtureTypesSelected()
```

AST · строки 544–561

```
546 Если (!bChangingSelection)
548   Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixtureType>> SelectedFixtureTypes = FixtureTypeSharedData->GetSelectedFixtureTypes();
550   Объявляет — TArray<UDMXEntity*> NewSelection;
551   Перебор — for (TWeakObjectPtr<UDMXEntityFixtureType> WeakFixtureType : SelectedFixtureTypes)
553     Если (UDMXEntityFixtureType* FixtureType = WeakFixtureType.Get())
555       Вызывает NewSelection.Add(FixtureType)
559   Вызывает SelectItemsByEntities(NewSelection)
```

<a id="sym-868338"></a>

## SDMXFixtureTypeTree::OnFixturePatchesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 563 · function

```
void SDMXFixtureTypeTree::OnFixturePatchesSelected()
```

AST · строки 563–584

```
565 Если (!bChangingSelection)
567   Если (TSharedPtr<FDMXEditor> PinnedDMXEditor = DMXEditor.Pin())
569     Объявляет — TArray<TWeakObjectPtr<UDMXEntityFixturePatch>> SelectedFixturePatches = PinnedDMXEditor->GetFixturePatchSharedData()->GetSelectedFixturePatches();
572     Если (SelectedFixturePatches.Num() == 1)
574       Если (UDMXEntityFixturePatch* FixturePatch = SelectedFixturePatches[0].Get())
576         Если (UDMXEntityFixtureType* FixtureType = FixturePatch->GetFixtureType())
578           Вызывает SelectItemsByEntities(TArray<UDMXEntity*>({ FixtureType }))
```

<a id="sym-868339"></a>

## SDMXFixtureTypeTree::OnEntitiesAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 586 · function

```
void SDMXFixtureTypeTree::OnEntitiesAdded(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

AST · строки 586–606

```
588 Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Pin())
590   Вызывает Entities.RemoveAll([](UDMXEntity* Entity) { return !IsValid(Entity) || Entity->GetClass() != UDMXEntityFixtureType::StaticClass(); })
597   Если (PinnedEditor->GetDMXLibrary() == Library && Entities.Num() > 0)
599     Вызывает FixtureTypeSharedData->SelectModes(TArray<int32>())
600     Объявляет — constexpr bool bMatrixSelected = false;
601     Вызывает FixtureTypeSharedData->SetFunctionAndMatrixSelection(TArray<int32>(), bMatrixSelected)
603     Вызывает UpdateTree()
```

<a id="sym-868340"></a>

## SDMXFixtureTypeTree::OnEntitiesAdded::__anona9d07ee60602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 591 · function

```
SDMXFixtureTypeTree::OnEntitiesAdded::__anona9d07ee60602(UDMXEntity* Entity)
```

Лямбда AST · строки 591–595

```
590 Захват лямбды — []
592 Возвращает !IsValid(Entity) || Entity->GetClass() != UDMXEntityFixtureType::StaticClass()
```

<a id="sym-868341"></a>

## SDMXFixtureTypeTree::OnEntitiesRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 608 · function

```
void SDMXFixtureTypeTree::OnEntitiesRemoved(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

AST · строки 608–624

```
610 Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Pin())
612   Вызывает Entities.RemoveAll([](UDMXEntity* Entity) { return !IsValid(Entity) || Entity->GetClass() != UDMXEntityFixtureType::StaticClass(); })
619   Если (PinnedEditor->GetDMXLibrary() == Library && Entities.Num() > 0)
621     Вызывает UpdateTree()
```

<a id="sym-868342"></a>

## SDMXFixtureTypeTree::OnEntitiesRemoved::__anona9d07ee60702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 613 · function

```
SDMXFixtureTypeTree::OnEntitiesRemoved::__anona9d07ee60702(UDMXEntity* Entity)
```

Лямбда AST · строки 613–617

```
612 Захват лямбды — []
614 Возвращает !IsValid(Entity) || Entity->GetClass() != UDMXEntityFixtureType::StaticClass()
```

<a id="sym-868343"></a>

## SDMXFixtureTypeTree::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 626 · function

```
void SDMXFixtureTypeTree::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

AST · строки 626–637

```
628 Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Pin())
630   Если (FixtureType && PinnedEditor->GetDMXLibrary() == FixtureType->GetParentLibrary())
632     Объявляет — TArray<UDMXEntity*> SelectedEntities = GetSelectedEntities();
633     Вызывает UpdateTree()
634     Вызывает SelectItemsByEntities(SelectedEntities)
```

<a id="sym-868344"></a>

## SDMXFixtureTypeTree::OnAddNewFixtureTypeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 639 · function

```
FReply SDMXFixtureTypeTree::OnAddNewFixtureTypeClicked()
```

AST · строки 639–643

```
641 Вызывает AddNewFixtureType()
642 Возвращает FReply::Handled()
```

<a id="sym-868345"></a>

## SDMXFixtureTypeTree::AddNewFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.cpp, строка 645 · function

```
void SDMXFixtureTypeTree::AddNewFixtureType()
```

AST · строки 645–660

```
647 Если (TSharedPtr<FDMXEditor> PinnedEditor = DMXEditor.Pin())
649   Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateFixtureTypeTransaction", "Create DMX Fixture Type"));
651   Объявляет — FDMXEntityFixtureTypeConstructionParams FixtureTypeConstructionParams;
652   Записывает в FixtureTypeConstructionParams.ParentDMXLibrary значение PinnedEditor->GetDMXLibrary()
654   Объявляет — UDMXEntityFixtureType* NewFixtureType = UDMXEntityFixtureType::CreateFixtureTypeInLibrary(FixtureTypeConstructionParams);
656   Вызывает FixtureTypeSharedData->SelectFixtureTypes(TArray<TWeakObjectPtr<UDMXEntityFixtureType>>({ NewFixtureType }))
658   Вызывает UpdateTree()
```

<a id="sym-868346"></a>

## SDMXFixtureTypeTree::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 22 · function

```
SDMXFixtureTypeTree::SLATE_BEGIN_ARGS(SDMXFixtureTypeTree)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-868347"></a>

## SDMXFixtureTypeTree::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 25 · prototype

```
SDMXFixtureTypeTree::SLATE_ARGUMENT(TWeakPtr<FDMXEditor>,DMXEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The DMX Editor that owns this widget
```

<a id="sym-868348"></a>

## SDMXFixtureTypeTree::~SDMXFixtureTypeTree

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 33 · function

```
SDMXFixtureTypeTree::~SDMXFixtureTypeTree()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-868349"></a>

## SDMXFixtureTypeTree::CreateEntityNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 36 · prototype

```
TSharedPtr<FDMXEntityTreeEntityNode> SDMXFixtureTypeTree::CreateEntityNode(UDMXEntity * Entity)
```

[Разбор связанной реализации](symbols-0869.md#sym-868313)

Комментарий исходника

```
Creates a Node for the entity
```

<a id="sym-868350"></a>

## SDMXFixtureTypeTree::GenerateAddNewEntityButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 40 · prototype

```
TSharedRef<SWidget> SDMXFixtureTypeTree::GenerateAddNewEntityButton()
```

[Разбор связанной реализации](symbols-0869.md#sym-868314)

Комментарий исходника

```
~ Begin SDMXEntityTreeViewBase interface
```

<a id="sym-868351"></a>

## SDMXFixtureTypeTree::RebuildNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 41 · prototype

```
void SDMXFixtureTypeTree::RebuildNodes(const TSharedPtr<FDMXEntityTreeRootNode> & InRootNode)
```

[Разбор связанной реализации](symbols-0869.md#sym-868315)

<a id="sym-868352"></a>

## SDMXFixtureTypeTree::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 42 · prototype

```
TSharedRef<ITableRow> SDMXFixtureTypeTree::OnGenerateRow(TSharedPtr<FDMXEntityTreeNodeBase> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868317)

<a id="sym-868353"></a>

## SDMXFixtureTypeTree::OnContextMenuOpen

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 43 · prototype

```
TSharedPtr<SWidget> SDMXFixtureTypeTree::OnContextMenuOpen()
```

[Разбор связанной реализации](symbols-0869.md#sym-868318)

<a id="sym-868354"></a>

## SDMXFixtureTypeTree::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 44 · prototype

```
void SDMXFixtureTypeTree::OnSelectionChanged(TSharedPtr<FDMXEntityTreeNodeBase> InSelectedNodePtr,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868319)

<a id="sym-868355"></a>

## SDMXFixtureTypeTree::OnCutSelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 45 · prototype

```
void SDMXFixtureTypeTree::OnCutSelectedNodes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868320)

<a id="sym-868356"></a>

## SDMXFixtureTypeTree::CanCutNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 46 · prototype

```
bool SDMXFixtureTypeTree::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868321)

<a id="sym-868357"></a>

## SDMXFixtureTypeTree::OnCopySelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 47 · prototype

```
void SDMXFixtureTypeTree::OnCopySelectedNodes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868322)

<a id="sym-868358"></a>

## SDMXFixtureTypeTree::CanCopyNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 48 · prototype

```
bool SDMXFixtureTypeTree::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868323)

<a id="sym-868359"></a>

## SDMXFixtureTypeTree::OnPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 49 · prototype

```
void SDMXFixtureTypeTree::OnPasteNodes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868324)

<a id="sym-868360"></a>

## SDMXFixtureTypeTree::CanPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 50 · prototype

```
bool SDMXFixtureTypeTree::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868325)

<a id="sym-868361"></a>

## SDMXFixtureTypeTree::CanDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 51 · prototype

```
bool SDMXFixtureTypeTree::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868327)

<a id="sym-868362"></a>

## SDMXFixtureTypeTree::OnDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 52 · prototype

```
void SDMXFixtureTypeTree::OnDuplicateNodes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868326)

<a id="sym-868363"></a>

## SDMXFixtureTypeTree::OnDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 53 · prototype

```
void SDMXFixtureTypeTree::OnDeleteNodes()
```

[Разбор связанной реализации](symbols-0869.md#sym-868328)

<a id="sym-868364"></a>

## SDMXFixtureTypeTree::CanDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 54 · prototype

```
bool SDMXFixtureTypeTree::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868333)

<a id="sym-868365"></a>

## SDMXFixtureTypeTree::OnRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 55 · prototype

```
void SDMXFixtureTypeTree::OnRenameNode()
```

[Разбор связанной реализации](symbols-0869.md#sym-868334)

<a id="sym-868366"></a>

## SDMXFixtureTypeTree::CanRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 56 · prototype

```
bool SDMXFixtureTypeTree::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868335)

<a id="sym-868367"></a>

## SDMXFixtureTypeTree::OnFixtureTypesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 61 · prototype

```
void SDMXFixtureTypeTree::OnFixtureTypesSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868337)

Комментарий исходника

```
Called when Fixture Types were selected in Fixture Type Shared Data
```

<a id="sym-868368"></a>

## SDMXFixtureTypeTree::OnFixturePatchesSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 64 · prototype

```
void SDMXFixtureTypeTree::OnFixturePatchesSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868338)

Комментарий исходника

```
Called when Fixture Patches were selected in Fixture Patch Shared Data
```

<a id="sym-868369"></a>

## SDMXFixtureTypeTree::OnEntitiesAdded

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 67 · prototype

```
void SDMXFixtureTypeTree::OnEntitiesAdded(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0869.md#sym-868339)

Комментарий исходника

```
Called when an Entity was added from the edited DMX Library
```

<a id="sym-868370"></a>

## SDMXFixtureTypeTree::OnEntitiesRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 70 · prototype

```
void SDMXFixtureTypeTree::OnEntitiesRemoved(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0869.md#sym-868341)

Комментарий исходника

```
Called when an Entity was removed from the edited DMX Library
```

<a id="sym-868371"></a>

## SDMXFixtureTypeTree::OnFixtureTypeChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 73 · prototype

```
void SDMXFixtureTypeTree::OnFixtureTypeChanged(const UDMXEntityFixtureType * FixtureType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868343)

Комментарий исходника

```
Called when a Fixture Type changed
```

<a id="sym-868372"></a>

## SDMXFixtureTypeTree::OnAddNewFixtureTypeClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 76 · prototype

```
FReply SDMXFixtureTypeTree::OnAddNewFixtureTypeClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868344)

Комментарий исходника

```
Called when the Add button was clicked
```

<a id="sym-868373"></a>

## SDMXFixtureTypeTree::AddNewFixtureType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 79 · prototype

```
void SDMXFixtureTypeTree::AddNewFixtureType()
```

[Разбор связанной реализации](symbols-0869.md#sym-868345)

Комментарий исходника

```
Adds a new Fixture Type to the Library
```

<a id="sym-868374"></a>

## SDMXFixtureTypeTree::FindEntityRowByNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTree.h, строка 82 · prototype

```
TSharedPtr<SDMXFixtureTypeTreeFixtureTypeRow> SDMXFixtureTypeTree::FindEntityRowByNode(const TSharedRef<FDMXEntityTreeEntityNode> & EntityNode)
```

[Разбор связанной реализации](symbols-0869.md#sym-868336)

Комментарий исходника

```
Returns the row that corresponds to the node
```

<a id="sym-868375"></a>

## SDMXFixtureTypeTreeCategoryRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 21 · function

```
void SDMXFixtureTypeTreeCategoryRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,TSharedPtr<FDMXEntityTreeCategoryNode> InCategoryNode,bool bInIsRootCategory,TWeakPtr<SDMXFixtureTypeTree> InFixtureTypeTree)
```

AST · строки 21–67

```
23 Вызывает check(InCategoryNode.IsValid())
25 Записывает в WeakFixtureTypeTree значение InFixtureTypeTree
26 Записывает в WeakCategoryNode значение InCategoryNode
28 Записывает в OnFixtureTypeOrderChanged значение InArgs._OnFixtureTypeOrderChanged
31 Объявляет — const FLinearColor BackgroundTint(0.6f, 0.6f, 0.6f, bInIsRootCategory ? 1.0f : 0.3f);
34 Операция — ChildSlot .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SAssignNew(ContentBorder, SBorder) .BorderImage(this, &SDMXFixtureTypeTreeCategoryRow::GetBackgroundImageBrush) .Padding(FMargin(0.0f, 3.0f)) .BorderBackgroundColor(BackgroundTint) .ToolTipText(InCategoryNode->GetToolTip()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(SExpanderArrow, STableRow<TSharedPtr<FDMXEntityTreeCategoryNode>>::SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ InArgs._Content.Widget ] ] ]
61 Вызывает STableRow<TSharedPtr<FDMXEntityTreeCategoryNode>>::ConstructInternal( STableRow<TSharedPtr<FDMXEntityTreeCategoryNode>>::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-868376"></a>

## SDMXFixtureTypeTreeCategoryRow::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 69 · function

```
void SDMXFixtureTypeTreeCategoryRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 69–75

```
71 Если (TSharedPtr<FDMXEntityDragDropOperation> EntityDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityDragDropOperation>())
73   Вызывает TestCanDropWithFeedback(EntityDragDropOp.ToSharedRef())
```

<a id="sym-868377"></a>

## SDMXFixtureTypeTreeCategoryRow::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 77 · function

```
FReply SDMXFixtureTypeTreeCategoryRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 77–141

```
79 Объявляет — const TSharedPtr<FDMXEntityDragDropOperation> EntityDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityDragDropOperation>();
80 Объявляет — const TSharedPtr<SDMXFixtureTypeTree> FixtureTypeTree = WeakFixtureTypeTree.Pin();
81 Объявляет — const TSharedPtr<FDMXEntityTreeCategoryNode> CategoryNode = WeakCategoryNode.Pin();
82 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
84 Если (EntityDragDropOp.IsValid() && CategoryNode.IsValid() && DMXLibrary)
86   Если (TestCanDropWithFeedback(EntityDragDropOp.ToSharedRef()))
88     Объявляет — const TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities = EntityDragDropOp->GetDraggedEntities();
91     Объявляет — const FScopedTransaction ChangeCategoryTransaction = FScopedTransaction( FText::Format(LOCTEXT("ChangeEntitiesCategory", "Change {0}|plural(one=Entity, other=Entities) category"), DraggedEntities.Num()) );
95     Вызывает DMXLibrary->Modify()
97     Объявляет — const FDMXFixtureCategory& FixtureCategory = CategoryNode->GetCategoryValue();
98     Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
100       Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(Entity))
102         Вызывает FixtureType->Modify()
104         Вызывает FixtureType->PreEditChange(nullptr)
105         Записывает в FixtureType->DMXCategory значение FixtureCategory
106         Вызывает FixtureType->PostEditChange()
110     Если (CategoryNode->GetChildren().Num() > 0)
112       Если (TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(CategoryNode->GetChildren().Last(0)))
115         Объявляет — UDMXEntity* LastEntityInCategory = EntityNode->GetEntity();
116         Объявляет — const int32 LastEntityIndex = DMXLibrary->FindEntityIndex(LastEntityInCategory);
117         Вызывает check(LastEntityIndex != INDEX_NONE)
121         Объявляет — int32 DesiredIndex = LastEntityIndex + 1;
122         Цикл — for (int32 EntityIndex = DraggedEntities.Num() - 1; EntityIndex > -1; --EntityIndex)
124           Если (UDMXEntity* Entity = DraggedEntities[EntityIndex].Get())
126             Вызывает DMXLibrary->SetEntityIndex(Entity, DesiredIndex)
132     Вызывает FixtureTypeTree->UpdateTree()
134     Вызывает OnFixtureTypeOrderChanged.ExecuteIfBound()
136     Возвращает FReply::Handled().EndDragDrop()
140 Возвращает FReply::Unhandled()
```

<a id="sym-868378"></a>

## SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 143 · function

```
bool SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback(const TSharedRef<FDMXEntityDragDropOperation> & EntityDragDropOp) const
```

AST · строки 143–213

```
145 Если (const TSharedPtr<FDMXEntityTreeCategoryNode> CategoryNode = WeakCategoryNode.Pin())
148   Объявляет — const bool bOnlyFixturePatchesAreDragged = [EntityDragDropOp]() { for (UClass* Class : EntityDragDropOp->GetDraggedEntityTypes()) { if (Class != UDMXEntityFixtureType::StaticClass()) { return false; } } return true; }();
161   Объявляет — const bool bRowAndEntitiesAreOfSameLibrary = [EntityDragDropOp, this]() { UDMXLibrary* DMXLibrary = GetDMXLibrary(); for (TWeakObjectPtr<UDMXEntity> Entity : EntityDragDropOp->GetDraggedEntities()) { if (Entity.IsValid() && Entity->GetParentLibrary() != DMXLibrary) { return false; } } return true; }();
174   Если (bOnlyFixturePatchesAreDragged && bRowAndEntitiesAreOfSameLibrary)
176     Если (CategoryNode->CanDropOntoCategory())
178       Объявляет — const TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities = EntityDragDropOp->GetDraggedEntities();
179       Объявляет — const TArray<TSharedRef<FDMXEntityTreeCategoryNode>> DraggedFromCategories = GetCategoryNodesFromDragDropOp(EntityDragDropOp);
181       Если (DraggedFromCategories.Num() == 1 && DraggedFromCategories[0] == CategoryNode)
184         Вызывает EntityDragDropOp->SetFeedbackMessageError(FText::Format( LOCTEXT("DragIntoSelfCategory", "The selected {0} {1}|plural(one=is, other=are) already in this category"), FDMXEditorUtils::GetEntityTypeNameText(UDMXEntityFixtureType::StaticClass(), DraggedEntities.Num() > 1), DraggedEntities.Num() ))
190         Возвращает false
192       Иначе
195         Объявляет — const FText ListTypeText = LOCTEXT("Property_DMXCategory", "DMX Category");
196         Объявляет — const FText CategoryText = CategoryNode->GetDisplayNameText();
198         Вызывает EntityDragDropOp->SetFeedbackMessageOK(FText::Format( LOCTEXT("ReorderBeforeAndSetProperty", "Reorder {0} before '{1}'\nSet {2} = '{3}'"), EntityDragDropOp->GetDraggedEntitiesName(), CategoryNode->GetDisplayNameText(), ListTypeText, CategoryText ))
206         Возвращает true
212 Возвращает false
```

<a id="sym-868379"></a>

## SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback::__anon62d083dc0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 149 · function

```
SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback::__anon62d083dc0102()
```

Лямбда AST · строки 149–158

```
148 Захват лямбды — [EntityDragDropOp]
150 Перебор — for (UClass* Class : EntityDragDropOp->GetDraggedEntityTypes())
152   Если (Class != UDMXEntityFixtureType::StaticClass())
154     Возвращает false
157 Возвращает true
```

<a id="sym-868380"></a>

## SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback::__anon62d083dc0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 162 · function

```
SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback::__anon62d083dc0202()
```

Лямбда AST · строки 162–172

```
161 Захват лямбды — [EntityDragDropOp, this]
163 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
164 Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : EntityDragDropOp->GetDraggedEntities())
166   Если (Entity.IsValid() && Entity->GetParentLibrary() != DMXLibrary)
168     Возвращает false
171 Возвращает true
```

<a id="sym-868381"></a>

## SDMXFixtureTypeTreeCategoryRow::GetCategoryNodesFromDragDropOp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 215 · function

```
TArray<TSharedRef<FDMXEntityTreeCategoryNode>> SDMXFixtureTypeTreeCategoryRow::GetCategoryNodesFromDragDropOp(const TSharedRef<FDMXEntityDragDropOperation> & DragDropOp) const
```

AST · строки 215–236

```
217 Объявляет — TArray<TSharedRef<FDMXEntityTreeCategoryNode>> CategoryNodes;
218 Если (const TSharedPtr<SDMXFixtureTypeTree>& FixtureTypeTree = WeakFixtureTypeTree.Pin())
220   Объявляет — TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities = DragDropOp->GetDraggedEntities();
222   Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
224     Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(Entity.Get()))
226       Объявляет — TSharedPtr<FDMXEntityTreeCategoryNode> CategoryNode = FixtureTypeTree->FindCategoryNodeOfEntity(FixtureType);
227       Если (CategoryNode.IsValid())
229         Вызывает CategoryNodes.Add(CategoryNode.ToSharedRef())
235 Возвращает CategoryNodes
```

<a id="sym-868382"></a>

## SDMXFixtureTypeTreeCategoryRow::GetBackgroundImageBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 238 · function

```
const FSlateBrush * SDMXFixtureTypeTreeCategoryRow::GetBackgroundImageBrush() const
```

AST · строки 238–252

```
240 Если (IsHovered())
242   Возвращает IsItemExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
246 Иначе
248   Возвращает IsItemExpanded() ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-868383"></a>

## SDMXFixtureTypeTreeCategoryRow::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.cpp, строка 254 · function

```
UDMXLibrary * SDMXFixtureTypeTreeCategoryRow::GetDMXLibrary() const
```

AST · строки 254–262

```
256 Если (const TSharedPtr<SDMXFixtureTypeTree>& FixtureTypeTree = WeakFixtureTypeTree.Pin())
258   Возвращает FixtureTypeTree->GetDMXLibrary()
261 Возвращает nullptr
```

<a id="sym-868384"></a>

## SDMXFixtureTypeTreeCategoryRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 23 · function

```
SDMXFixtureTypeTreeCategoryRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeTreeCategoryRow)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-868385"></a>

## SDMXFixtureTypeTreeCategoryRow::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 25 · prototype

```
SDMXFixtureTypeTreeCategoryRow::SLATE_DEFAULT_SLOT(typename SDMXFixtureTypeTreeCategoryRow::FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-868386"></a>

## SDMXFixtureTypeTreeCategoryRow::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 36 · prototype

```
void SDMXFixtureTypeTreeCategoryRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868376)

Комментарий исходника

```
~ SWidget interface begin
```

<a id="sym-868387"></a>

## SDMXFixtureTypeTreeCategoryRow::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 37 · prototype

```
FReply SDMXFixtureTypeTreeCategoryRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868377)

<a id="sym-868388"></a>

## SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 42 · prototype

```
bool SDMXFixtureTypeTreeCategoryRow::TestCanDropWithFeedback(const TSharedRef<FDMXEntityDragDropOperation> & EntityDragDropOp) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868378)

Комментарий исходника

```
Returns true if the drag drop op can be dropped on this row
```

<a id="sym-868389"></a>

## SDMXFixtureTypeTreeCategoryRow::GetCategoryNodesFromDragDropOp

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 45 · prototype

```
TArray<TSharedRef<FDMXEntityTreeCategoryNode>> SDMXFixtureTypeTreeCategoryRow::GetCategoryNodesFromDragDropOp(const TSharedRef<FDMXEntityDragDropOperation> & DragDropOp) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868381)

Комментарий исходника

```
Returns the categories nodes the entities were dragged out from
```

<a id="sym-868390"></a>

## SDMXFixtureTypeTreeCategoryRow::GetBackgroundImageBrush

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 48 · prototype

```
const FSlateBrush * SDMXFixtureTypeTreeCategoryRow::GetBackgroundImageBrush() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868382)

Комментарий исходника

```
Returns the background image brush
```

<a id="sym-868391"></a>

## SDMXFixtureTypeTreeCategoryRow::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeCategoryRow.h, строка 51 · prototype

```
UDMXLibrary * SDMXFixtureTypeTreeCategoryRow::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868383)

Комментарий исходника

```
Returns the DMXLibrary of this row
```

<a id="sym-868392"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 22 · function

```
void SDMXFixtureTypeTreeFixtureTypeRow::Construct(const FArguments & InArgs,TSharedPtr<FDMXEntityTreeEntityNode> InEntityNode,TSharedPtr<STableViewBase> InOwnerTableView,TWeakPtr<SDMXFixtureTypeTree> InFixtureTypeTree)
```

AST · строки 22–75

```
31 Объявляет — STableRow<TSharedPtr<FDMXEntityTreeEntityNode>>::FArguments BaseArguments = STableRow<TSharedPtr<FDMXEntityTreeEntityNode>>::FArguments() .SignalSelectionMode(ETableRowSignalSelectionMode::Instantaneous) .OnDragDetected(this, &SDMXFixtureTypeTreeFixtureTypeRow::HandleOnDragDetected);
35 Вызывает STableRow<TSharedPtr<FDMXEntityTreeEntityNode>>::Construct(BaseArguments, InOwnerTableView.ToSharedRef())
37 Записывает в WeakEntityNode значение InEntityNode
38 Записывает в WeakFixtureTypeTree значение InFixtureTypeTree
40 Записывает в OnEntityDragged значение InArgs._OnEntityDragged
41 Записывает в OnGetFilterText значение InArgs._OnGetFilterText
42 Записывает в OnFixtureTypeOrderChanged значение InArgs._OnFixtureTypeOrderChanged
44 Объявляет — const FSlateFontInfo NameFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
46 Операция — ChildSlot [ SNew(SHorizontalBox) // Status icon to show the user if there's an error with the Entity's usability + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SDMXFixtureTypeTreeFixtureTypeRow::GetStatusIcon) .ToolTipText(this, &SDMXFixtureTypeTreeFixtureTypeRow::GetStatusToolTip) ] // Entity's name + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(3.0f, 0.0f) [ SAssignNew(InlineEditableFixtureTypeNameWidget, SInlineEditableTextBlock) .Text(this, &SDMXFixtureTypeTreeFixtureTypeRow::GetFixtureTypeName) .Font(NameFont) .HighlightText(this, &SDMXFixtureTypeTreeFixtureTypeRow::GetFilterText) .OnTextCommitted(this, &SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextCommit) .OnVerifyTextChanged(this, &SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextVerifyChanged) .IsSelected(this, &SDMXFixtureTypeTreeFixtureTypeRow::IsSelected) ] ]
```

<a id="sym-868393"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::EnterRenameMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 77 · function

```
void SDMXFixtureTypeTreeFixtureTypeRow::EnterRenameMode()
```

Передаёт управление InlineEditableFixtureTypeNameWidget->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает InlineEditableFixtureTypeNameWidget->EnterEditingMode()
```

<a id="sym-868394"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 82 · function

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 82–97

```
84 Объявляет — const TSharedPtr<SDMXFixtureTypeTree> FixtureTypeTree = WeakFixtureTypeTree.Pin();
85 Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin();
87 Если (FixtureTypeTree.IsValid() && EntityNode.IsValid())
89   Вызывает FixtureTypeTree->SelectItemByNode(EntityNode.ToSharedRef())
91   Вызывает InlineEditableFixtureTypeNameWidget->EnterEditingMode()
93   Возвращает FReply::Handled()
96 Возвращает FReply::Unhandled()
```

<a id="sym-868395"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 99 · function

```
void SDMXFixtureTypeTreeFixtureTypeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 99–105

```
101 Если (TSharedPtr<FDMXEntityDragDropOperation> EntityDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityDragDropOperation>())
103   Вызывает TestCanDropWithFeedback(EntityDragDropOp.ToSharedRef())
```

<a id="sym-868396"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 107 · function

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 107–166

```
109 Объявляет — const TSharedPtr<FDMXEntityDragDropOperation> EntityDragDropOp = DragDropEvent.GetOperationAs<FDMXEntityDragDropOperation>();
110 Объявляет — const TSharedPtr<SDMXFixtureTypeTree> FixtureTypeTree = WeakFixtureTypeTree.Pin();
111 Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin();
112 Объявляет — UDMXLibrary* DMXLibrary = FixtureTypeTree.IsValid() ? FixtureTypeTree->GetDMXLibrary() : nullptr;
113 Объявляет — UDMXEntityFixtureType* HoveredFixtureType = EntityNode.IsValid() ? Cast<UDMXEntityFixtureType>(EntityNode->GetEntity()) : nullptr;
115 Если (EntityDragDropOp.IsValid() && FixtureTypeTree.IsValid() && EntityNode.IsValid() && DMXLibrary && HoveredFixtureType)
117   Если (TestCanDropWithFeedback(EntityDragDropOp.ToSharedRef()))
119     Объявляет — const TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities = EntityDragDropOp->GetDraggedEntities();
122     Объявляет — const FScopedTransaction ReorderTransaction = FScopedTransaction( FText::Format(LOCTEXT("ReorderEntities", "Reorder {0}|plural(one=Entity, other=Entities)"), DraggedEntities.Num()) );
126     Вызывает DMXLibrary->Modify()
129     Объявляет — const int32 InsertBeforeIndex = DMXLibrary->FindEntityIndex(HoveredFixtureType);
130     Вызывает check(InsertBeforeIndex != INDEX_NONE)
133     Цикл — for (int32 EntityIndex = DraggedEntities.Num() - 1; EntityIndex > -1; --EntityIndex)
135       Если (DraggedEntities[EntityIndex].IsValid())
137         Объявляет — UDMXEntity* Entity = DraggedEntities[EntityIndex].Get();
138         Вызывает DMXLibrary->SetEntityIndex(Entity, InsertBeforeIndex)
143     Объявляет — TSharedPtr<FDMXEntityTreeCategoryNode> TargetCategoryNode = StaticCastSharedPtr<FDMXEntityTreeCategoryNode>(EntityNode->GetParent().Pin());
144     Вызывает check(TargetCategoryNode.IsValid())
146     Объявляет — const FDMXFixtureCategory& FixtureCategory = TargetCategoryNode->GetCategoryValue();
147     Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
149       Если (UDMXEntityFixtureType* FixtureType = Cast<UDMXEntityFixtureType>(Entity))
151         Вызывает FixtureType->Modify()
152         Записывает в FixtureType->DMXCategory значение FixtureCategory
157     Вызывает FixtureTypeTree->UpdateTree()
159     Вызывает OnFixtureTypeOrderChanged.ExecuteIfBound()
161     Возвращает FReply::Handled().EndDragDrop()
165 Возвращает FReply::Unhandled()
```

<a id="sym-868397"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 168 · function

```
bool SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback(const TSharedRef<FDMXEntityDragDropOperation> & EntityDragDropOp) const
```

AST · строки 168–237

```
170 Объявляет — const TSharedPtr<SDMXFixtureTypeTree> FixtureTypeTree = WeakFixtureTypeTree.Pin();
171 Объявляет — const TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin();
172 Объявляет — UDMXEntityFixtureType* HoveredFixtureType = EntityNode.IsValid() ? Cast<UDMXEntityFixtureType>(EntityNode->GetEntity()) : nullptr;
174 Если (FixtureTypeTree.IsValid() && EntityNode.IsValid() && HoveredFixtureType)
176   Объявляет — const TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities = EntityDragDropOp->GetDraggedEntities();
178   Объявляет — const bool bOnlyFixtureTypesAreDragged = [DraggedEntities]() { for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities) { if (Entity.IsValid() && Entity->GetClass() != UDMXEntityFixtureType::StaticClass()) { return false; } } return true; }();
190   Объявляет — const bool bRowAndEntitiesAreOfSameDMXLibrary = [DraggedEntities, this]() { UDMXLibrary* DMXLibrary = GetDMXLibrary(); for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities) { if (Entity.IsValid() && Entity->GetParentLibrary() != DMXLibrary) { return false; } } return true; }();
203   Если (bOnlyFixtureTypesAreDragged && bRowAndEntitiesAreOfSameDMXLibrary)
206     Если (DraggedEntities.Contains(HoveredFixtureType))
208       Вызывает EntityDragDropOp->SetFeedbackMessageError(FText::Format( LOCTEXT("ReorderBeforeItself", "Drop {0} on itself"), EntityDragDropOp->GetDraggedEntitiesName() ))
213       Возвращает false
216     Вызывает check(EntityNode->GetParent().IsValid())
217     Объявляет — TSharedPtr<FDMXEntityTreeCategoryNode> TargetCategoryNode = StaticCastSharedPtr<FDMXEntityTreeCategoryNode>(EntityNode->GetParent().Pin());
218     Вызывает check(TargetCategoryNode.IsValid())
221     Объявляет — FText ListTypeText = LOCTEXT("Property_DMXCategory", "DMX Category");
222     Объявляет — FText CategoryText = TargetCategoryNode->GetDisplayNameText();
224     Вызывает EntityDragDropOp->SetFeedbackMessageOK(FText::Format( LOCTEXT("ReorderBeforeAndSetProperty", "Reorder {0} before '{1}'\nSet {2} = '{3}'"), EntityDragDropOp->GetDraggedEntitiesName(), FText::FromString(HoveredFixtureType->GetDisplayName()), ListTypeText, CategoryText ))
232     Возвращает true
236 Возвращает false
```

<a id="sym-868398"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback::__anon6a144c070102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 179 · function

```
SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback::__anon6a144c070102()
```

Лямбда AST · строки 179–188

```
178 Захват лямбды — [DraggedEntities]
180 Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
182   Если (Entity.IsValid() && Entity->GetClass() != UDMXEntityFixtureType::StaticClass())
184     Возвращает false
187 Возвращает true
```

<a id="sym-868399"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback::__anon6a144c070202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 191 · function

```
SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback::__anon6a144c070202()
```

Лямбда AST · строки 191–201

```
190 Захват лямбды — [DraggedEntities, this]
192 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
193 Перебор — for (TWeakObjectPtr<UDMXEntity> Entity : DraggedEntities)
195   Если (Entity.IsValid() && Entity->GetParentLibrary() != DMXLibrary)
197     Возвращает false
200 Возвращает true
```

<a id="sym-868400"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetFilterText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 239 · function

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetFilterText() const
```

AST · строки 239–246

```
241 Если (OnGetFilterText.IsBound())
243   Возвращает OnGetFilterText.Execute()
245 Возвращает FText()
```

<a id="sym-868401"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextCommit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 248 · function

```
void SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextCommit(const FText & InNewName,ETextCommit::Type InTextCommit)
```

AST · строки 248–274

```
250 Объявляет — TSharedPtr<SDMXFixtureTypeTree> FixtureTypeTree = WeakFixtureTypeTree.Pin();
251 Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin();
252 Объявляет — UDMXEntity* Entity = EntityNode.IsValid() ? EntityNode->GetEntity() : nullptr;
253 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
255 Если (FixtureTypeTree.IsValid() && EntityNode.IsValid() && Entity && DMXLibrary)
257   Объявляет — const FString NewNameString = InNewName.ToString();
260   Если (NewNameString.Equals(EntityNode->GetDisplayNameString()))
262     Завершает вызов без значения
265   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameEntity", "Rename Entity"));
266   Вызывает Entity->PreEditChange(UDMXEntityFixtureType::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UDMXEntityFixtureType, Name)))
268   Вызывает FDMXEditorUtils::RenameEntity(DMXLibrary, Entity, NewNameString)
270   Вызывает Entity->PostEditChange()
272   Вызывает FixtureTypeTree->SelectItemByName(NewNameString, ESelectInfo::OnMouseClick)
```

<a id="sym-868402"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextVerifyChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 276 · function

```
bool SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 276–299

```
278 Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin();
279 Объявляет — UDMXEntity* Entity = EntityNode.IsValid() ? EntityNode->GetEntity() : nullptr;
280 Объявляет — UDMXLibrary* DMXLibrary = GetDMXLibrary();
282 Если (EntityNode.IsValid() && Entity && DMXLibrary)
284   Объявляет — FString TextAsString = InNewText.ToString();
285   Если (TextAsString.Equals(EntityNode->GetDisplayNameString()))
287     Возвращает true
290   Возвращает FDMXEditorUtils::ValidateEntityName( TextAsString, DMXLibrary, Entity->GetClass(), OutErrorMessage )
298 Возвращает false
```

<a id="sym-868403"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetFixtureTypeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 301 · function

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetFixtureTypeName() const
```

AST · строки 301–308

```
303 Если (TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin())
305   Возвращает EntityNode->GetDisplayNameText()
307 Возвращает LOCTEXT("InvalidNodeLabel", "Invalid Node")
```

<a id="sym-868404"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::HandleOnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 310 · function

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 310–321

```
312 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && OnEntityDragged.IsBound())
314   Если (TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin())
316     Возвращает OnEntityDragged.Execute(EntityNode, MouseEvent)
320 Возвращает FReply::Unhandled()
```

<a id="sym-868405"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetStatusIcon

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 323 · function

```
const FSlateBrush * SDMXFixtureTypeTreeFixtureTypeRow::GetStatusIcon() const
```

AST · строки 323–341

```
325 Объявляет — static FSlateNoResource EmptyBrush = FSlateNoResource();
327 Если (TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin())
329   Если (!EntityNode->GetErrorStatus().IsEmpty())
331     Возвращает FAppStyle::GetBrush("Icons.Error")
334   Если (!EntityNode->GetWarningStatus().IsEmpty())
336     Возвращает FAppStyle::GetBrush("Icons.Warning")
340 Возвращает &EmptyBrush
```

<a id="sym-868406"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetStatusToolTip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 343 · function

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetStatusToolTip() const
```

AST · строки 343–361

```
345 Если (TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = WeakEntityNode.Pin())
347   Объявляет — const FText& ErrorStatus = EntityNode->GetErrorStatus();
348   Если (!ErrorStatus.IsEmpty())
350     Возвращает ErrorStatus
353   Объявляет — const FText& WarningStatus = EntityNode->GetWarningStatus();
354   Если (!WarningStatus.IsEmpty())
356     Возвращает WarningStatus
360 Возвращает FText::GetEmpty()
```

<a id="sym-868407"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.cpp, строка 363 · function

```
UDMXLibrary * SDMXFixtureTypeTreeFixtureTypeRow::GetDMXLibrary() const
```

AST · строки 363–371

```
365 Если (const TSharedPtr<SDMXFixtureTypeTree>& FixtureTypeTree = WeakFixtureTypeTree.Pin())
367   Возвращает FixtureTypeTree->GetDMXLibrary()
370 Возвращает nullptr
```

<a id="sym-868408"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 23 · prototype

```
SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_RetVal_TwoParams(FReply,FOnEntityDragged,TSharedPtr<FDMXEntityTreeNodeBase>,const FPointerEvent &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnEntityDragged,TSharedPtr<FDMXEntityTreeNodeBase>,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-868409"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 24 · prototype

```
SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_RetVal(FText,FOnGetFilterText)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetFilterText). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-868410"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 25 · prototype

```
SDMXFixtureTypeTreeFixtureTypeRow::DECLARE_DELEGATE_OneParam(FOnAutoAssignChannelStateChanged,bool)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAutoAssignChannelStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-868411"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 28 · function

```
SDMXFixtureTypeTreeFixtureTypeRow::SLATE_BEGIN_ARGS(SDMXFixtureTypeTreeFixtureTypeRow)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-868412"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::SLATE_DEFAULT_SLOT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 30 · prototype

```
SDMXFixtureTypeTreeFixtureTypeRow::SLATE_DEFAULT_SLOT(typename SDMXFixtureTypeTreeFixtureTypeRow::FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-868413"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::EnterRenameMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 46 · prototype

```
void SDMXFixtureTypeTreeFixtureTypeRow::EnterRenameMode()
```

[Разбор связанной реализации](symbols-0869.md#sym-868393)

Комментарий исходника

```
Starts renaming the widget (enters editing mode on its Editable Text Block)
```

<a id="sym-868414"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 50 · prototype

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868394)

Комментарий исходника

```
~ SWidget interface begin
```

<a id="sym-868415"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnDragEnter

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 51 · prototype

```
void SDMXFixtureTypeTreeFixtureTypeRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868395)

<a id="sym-868416"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnDrop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 52 · prototype

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868396)

<a id="sym-868417"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 57 · prototype

```
bool SDMXFixtureTypeTreeFixtureTypeRow::TestCanDropWithFeedback(const TSharedRef<FDMXEntityDragDropOperation> & EntityDragDropOp) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868397)

Комментарий исходника

```
Returns true if the drag drop op can be dropped on this row
```

<a id="sym-868418"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::HandleOnDragDetected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 60 · prototype

```
FReply SDMXFixtureTypeTreeFixtureTypeRow::HandleOnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868404)

Комментарий исходника

```
Called when the row is being dragged
```

<a id="sym-868419"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetFilterText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 63 · prototype

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetFilterText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868400)

Комментарий исходника

```
Get the current filter text from the search box
```

<a id="sym-868420"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextVerifyChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 66 · prototype

```
bool SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextVerifyChanged(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0869.md#sym-868402)

Комментарий исходника

```
Verifies the name of the component when changing it
```

<a id="sym-868421"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextCommit

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 69 · prototype

```
void SDMXFixtureTypeTreeFixtureTypeRow::OnNameTextCommit(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0869.md#sym-868401)

Комментарий исходника

```
Commits the new name of the component
```

<a id="sym-868422"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetFixtureTypeName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 72 · prototype

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetFixtureTypeName() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868403)

Комментарий исходника

```
Returns the name of the patch as text
```

<a id="sym-868423"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetStatusIcon

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 75 · prototype

```
const FSlateBrush * SDMXFixtureTypeTreeFixtureTypeRow::GetStatusIcon() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868405)

Комментарий исходника

```
Get the icon for the Entity usability status. If it's all good, it's an emtpy image.
```

<a id="sym-868424"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetStatusToolTip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 78 · prototype

```
FText SDMXFixtureTypeTreeFixtureTypeRow::GetStatusToolTip() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868406)

Комментарий исходника

```
Get the tool tip text for the status icon
```

<a id="sym-868425"></a>

## SDMXFixtureTypeTreeFixtureTypeRow::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/FixtureType/SDMXFixtureTypeTreeFixtureTypeRow.h, строка 81 · prototype

```
UDMXLibrary * SDMXFixtureTypeTreeFixtureTypeRow::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868407)

Комментарий исходника

```
Returns the DMXLibrary of this row
```

<a id="sym-868426"></a>

## SDMXLibraryEditorTab::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/LibrarySettings/SDMXLibraryEditorTab.cpp, строка 13 · function

```
void SDMXLibraryEditorTab::Construct(const FArguments & InArgs)
```

AST · строки 13–37

```
15 Записывает в DMXEditor значение InArgs._DMXEditor
18 Объявляет — FDetailsViewArgs DetailsViewArgs;
19 Записывает в DetailsViewArgs.bAllowSearch значение false
20 Записывает в DetailsViewArgs.bHideSelectionTip значение true
21 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение false
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Объявляет — const TSharedRef<IDetailsView> DMXLibraryDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
26 Вызывает DMXLibraryDetailsView->RegisterInstancedCustomPropertyLayout(UDMXLibrary::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(FDMXLibraryDetails::MakeInstance))
28 Если (IsValid(InArgs._DMXLibrary))
30   Вызывает DMXLibraryDetailsView->SetObject(InArgs._DMXLibrary, true)
32   Операция — ChildSlot [ DMXLibraryDetailsView ]
```

<a id="sym-868427"></a>

## SDMXLibraryEditorTab::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/LibrarySettings/SDMXLibraryEditorTab.h, строка 21 · function

```
SDMXLibraryEditorTab::SLATE_BEGIN_ARGS(SDMXLibraryEditorTab)
```

AST · строки 21–22

```
22 Пустое тело функции.
```

<a id="sym-868428"></a>

## SDMXLibraryEditorTab::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/LibrarySettings/SDMXLibraryEditorTab.h, строка 32 · prototype

```
void SDMXLibraryEditorTab::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868426)

Комментарий исходника

```
Constructs this widget
```

<a id="sym-868429"></a>

## UE::DMX::FDMXConflictMonitorActiveObjectItem::FDMXConflictMonitorActiveObjectItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorActiveObjectItem.cpp, строка 7 · function

```
UE::DMX::FDMXConflictMonitorActiveObjectItem::FDMXConflictMonitorActiveObjectItem(const FName & InObjectName,const FSoftObjectPath & InObjectPath)
```

AST · строки 7–10

```
8 Инициализирует — : ObjectName(InObjectName) , ObjectPath(InObjectPath)
10 Пустое тело функции.
```

<a id="sym-868430"></a>

## UE::DMX::FDMXConflictMonitorActiveObjectItem::FDMXConflictMonitorActiveObjectItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorActiveObjectItem.h, строка 17 · prototype

```
UE::DMX::FDMXConflictMonitorActiveObjectItem::FDMXConflictMonitorActiveObjectItem(const FName & ObjectName,const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0869.md#sym-868429)

Комментарий исходника

```
Constructor. Object Path is allowed to be invalid
```

<a id="sym-868431"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 17 · function

```
UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel(const TArray<TSharedRef<FDMXMonitoredOutboundDMXData>> & InConflicts)
```

AST · строки 17–21

```
18 Инициализирует — : Conflicts(InConflicts)
20 Вызывает ParseConflict()
```

<a id="sym-868432"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetConflictAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 23 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetConflictAsString(bool bRichTextMarkup) const
```

AST · строки 23–45

```
25 Если (bRichTextMarkup)
27   Объявляет — FString Result = Title;
28   Перебор — for (const FString& Detail : Details)
30     Вызывает Result.Append(TEXT("\n") + Detail)
33   Возвращает Result
35 Иначе
37   Объявляет — FString Result = GetStringNoMarkup(Title);
38   Перебор — for (const FString& Detail : Details)
40     Вызывает Result.Append(TEXT("\n") + GetStringNoMarkup(Detail))
43   Возвращает Result
```

<a id="sym-868433"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 47 · function

```
void UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict()
```

AST · строки 47–143

```
49 Объявляет — TArray<FName> NameStacks;
50 Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Conflict : Conflicts)
52   Вызывает NameStacks.AddUnique(Conflict->Trace)
56 Вызывает Algo::Sort(NameStacks, [](const FName& SenderA, const FName& SenderB) { return SenderA.Compare(SenderB) < 0; })
61 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
62 Объявляет — const uint8 Depth = EditorSettings->ConflictMonitorSettings.Depth;
64 Объявляет — int32 CountStack = 0;
65 Объявляет — TArray<FString> PrimaryNames;
66 Перебор — for (const FName& NameStack : NameStacks)
68   Операция — ++CountStack
69   Объявляет — const bool bFirstNameInStack = &NameStack == &NameStacks[0];
71   Объявляет — TArray<FString> Substrings;
72   Вызывает NameStack.ToString().ParseIntoArray(Substrings, TEXT(","))
75   Если (Substrings.Num() > Depth)
77     Вызывает Substrings.SetNum(Depth)
80   Объявляет — FString DetailsString;
81   Цикл — for (int32 SubstringIndex = 0; SubstringIndex < Substrings.Num(); SubstringIndex++)
83     Объявляет — const bool bPrimaryName = &Substrings[SubstringIndex] == &Substrings[0];
84     Объявляет — const FString CleanSubstring = FPaths::GetBaseFilename(Substrings[SubstringIndex]);
87     Если (bPrimaryName && bFirstNameInStack)
89       Объявляет — FString FirstTraceInStack = LOCTEXT("ConflictDetected", "Send DMX Conflict: ").ToString() + CleanSubstring;
90       Записывает в FirstTraceInStack значение StyleString(FirstTraceInStack, TEXT("ConflictLog.Title"))
92       Вызывает PrimaryNames.Add(CleanSubstring)
93       Вызывает Title.Append(FirstTraceInStack)
95     Иначе
95       Если (bPrimaryName)
97         Объявляет — FString FirstTraceInStack = TEXT(" / ") + CleanSubstring;
98         Записывает в FirstTraceInStack значение StyleString(FirstTraceInStack, TEXT("ConflictLog.Title"))
102         Если (!PrimaryNames.Contains(CleanSubstring))
104           Вызывает PrimaryNames.Add(CleanSubstring)
105           Вызывает Title.Append(FirstTraceInStack)
110     Если (Depth == 1)
112       Выходит из ближайшего цикла или switch — break;
116     Если (bPrimaryName)
118       Объявляет — const FString Number = TEXT("\t\t") + FString::FromInt(CountStack) + TEXT(". ");
119       Объявляет — const FString FirstTraceInStack = StyleString(Number + CleanSubstring, TEXT("ConflictLog.Warning"));
120       Записывает в DetailsString значение FirstTraceInStack
122     Иначе
124       Объявляет — const FString NextTraceInStack = StyleString(TEXT(" -> ") + CleanSubstring, TEXT("ConflictLog.Warning"));
125       Вызывает DetailsString.Append(NextTraceInStack)
129   Вызывает Details.Add(DetailsString)
132 Если (Depth > 1)
135   Объявляет — const FString Port = StyleString(LOCTEXT("PortInfo", "\t\tPort: ").ToString() + GetPortNameString(), TEXT("ConflictLog.Error"));
136   Объявляет — const FString Universe = StyleString(LOCTEXT("UniverseInfo", "Universe: ").ToString() + GetUniverseString(), TEXT("ConflictLog.Error"));
137   Объявляет — const FString Channels = StyleString(LOCTEXT("ChannelInfo", "Channel: ").ToString() + GetChannelsString(), TEXT("ConflictLog.Error"));
139   Объявляет — const FString DetailsSeparator = StyleString(TEXT(" - "), TEXT("ConflictLog.Error"));
140   Вызывает Details.Add(Port + DetailsSeparator + Universe + DetailsSeparator + Channels)
141   Вызывает Details.Add(TEXT(""))
```

<a id="sym-868434"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict::__anonc879b9490102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 57 · function

```
UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict::__anonc879b9490102(const FName& SenderA, const FName& SenderB)
```

Лямбда AST · строки 57–59

```
56 Захват лямбды — []
58 Возвращает SenderA.Compare(SenderB) < 0
```

<a id="sym-868435"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetPortNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 145 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetPortNameString() const
```

AST · строки 145–168

```
147 Объявляет — static const FText InvalidPortName = LOCTEXT("InvalidPortName", "<Invalid Port>");
149 Объявляет — TArray<FName> PortNames;
150 Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Conflict : Conflicts)
152   Объявляет — const FName PortName = Conflict->OutputPort.IsValid() ? *Conflict->OutputPort.Pin()->GetPortName() : *InvalidPortName.ToString();
153   Вызывает PortNames.AddUnique(PortName)
156 Объявляет — FString UniquePortString;
157 Перебор — for (const FName& PortName : PortNames)
159   Вызывает UniquePortString.Append(PortName.ToString())
161   Если (&PortName != &PortNames.Last())
163     Вызывает UniquePortString.Append(TEXT(", "))
167 Возвращает UniquePortString
```

<a id="sym-868436"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetUniverseString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 170 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetUniverseString() const
```

AST · строки 170–177

```
172 Если (!Conflicts.IsEmpty())
174   Возвращает FString::FromInt(Conflicts[0]->LocalUniverseID)
176 Возвращает FString()
```

<a id="sym-868437"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetChannelsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 179 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetChannelsString() const
```

AST · строки 179–223

```
181 Объявляет — TArray<int32> Channels;
184 Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Conflict : Conflicts)
186   Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Other : Conflicts)
188     Перебор — for (const TTuple<int32, uint8>& ChannelToValuePair : Conflict->ChannelToValueMap)
190       Если (Other->ChannelToValueMap.Contains(ChannelToValuePair.Key))
192         Вызывает Channels.AddUnique(ChannelToValuePair.Key)
197 Вызывает Algo::Sort(Channels)
199 Объявляет — FString ChannelsString;
200 Объявляет — constexpr int32 MaxIndex = 31;
201 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Channels.Num(); ChannelIndex++)
203   Вызывает ChannelsString.Append(FString::FromInt(Channels[ChannelIndex]))
205   Если (ChannelIndex >= MaxIndex)
207     Выходит из ближайшего цикла или switch — break;
210   Если (&Channels[ChannelIndex] != &Channels.Last())
212     Вызывает ChannelsString.Append(TEXT(", "))
216 Если (Channels.Num() >= MaxIndex + 1)
218   Объявляет — const FText MoreText = FText::Format(LOCTEXT("MoreText", " (and {0} more)"), FText::FromString(FString::FromInt(Channels.Num() - MaxIndex + 1)));
219   Вызывает ChannelsString.Append(MoreText.ToString())
222 Возвращает ChannelsString
```

<a id="sym-868438"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::StyleString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 225 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::StyleString(FString String,FString MarkupString) const
```

AST · строки 225–228

```
227 Возвращает FString::Printf(TEXT("<%s>%s</>"), *MarkupString, *String)
```

<a id="sym-868439"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetStringNoMarkup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.cpp, строка 230 · function

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetStringNoMarkup(const FString & String) const
```

AST · строки 230–242

```
232 Объявляет — const FRegexPattern RegexPattern(TEXT("(<.*?>)"));
233 Объявляет — FRegexMatcher Matcher(RegexPattern, String);
235 Объявляет — FString Result = String;
236 Цикл с условием — while (Matcher.FindNext())
238   Вызывает Result.ReplaceInline(*Matcher.GetCaptureGroup(1), TEXT(""))
241 Возвращает Result
```

<a id="sym-868440"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 18 · prototype

```
UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel(const TArray<TSharedRef<FDMXMonitoredOutboundDMXData>> & InConflicts)
```

[Разбор связанной реализации](symbols-0869.md#sym-868431)

<a id="sym-868441"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetConflictAsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 20 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetConflictAsString(bool bRichTextMarkup=false) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868432)

<a id="sym-868442"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 24 · prototype

```
void UE::DMX::FDMXConflictMonitorConflictModel::ParseConflict()
```

[Разбор связанной реализации](symbols-0869.md#sym-868433)

Комментарий исходника

```
Parses the conflict as string, stores it in Title and Details members
```

<a id="sym-868443"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetPortNameString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 30 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetPortNameString() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868435)

Комментарий исходника

```
Returns the name of the ports in which a conflict occurs
```

<a id="sym-868444"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetUniverseString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 33 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetUniverseString() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868436)

Комментарий исходника

```
Returns the universe string
```

<a id="sym-868445"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetChannelsString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 36 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetChannelsString() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868437)

Комментарий исходника

```
Returns the channels string
```

<a id="sym-868446"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::StyleString

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 39 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::StyleString(FString String,FString MarkupString) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868438)

Комментарий исходника

```
Applies the style to the string
```

<a id="sym-868447"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::GetStringNoMarkup

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 42 · prototype

```
FString UE::DMX::FDMXConflictMonitorConflictModel::GetStringNoMarkup(const FString & String) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868439)

Комментарий исходника

```
Returns the string without markup
```

<a id="sym-868448"></a>

## UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/DMXConflictMonitorConflictModel.h, строка 44 · prototype

```
UE::DMX::FDMXConflictMonitorConflictModel::FDMXConflictMonitorConflictModel()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-868449"></a>

## FDMXUniverseMonitorChannelItem::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 23 · function

```
void FDMXUniverseMonitorChannelItem::SetValue(uint8 NewValue)
```

AST с фрагментами · строки 23–29

```
25 Вызывает check (Widget.IsValid()) Widget->SetValue(NewValue)
28 Записывает в Value значение NewValue
```

<a id="sym-868450"></a>

## FDMXUniverseMonitorChannelItem::GetWidgetChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 31 · function

```
TSharedRef<SDMXChannel> FDMXUniverseMonitorChannelItem::GetWidgetChecked() const
```

AST · строки 31–35

```
33 Вызывает check(Widget.IsValid())
34 Возвращает Widget.ToSharedRef()
```

<a id="sym-868451"></a>

## FDMXUniverseMonitorChannelItem::CreateWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 37 · function

```
void FDMXUniverseMonitorChannelItem::CreateWidget(uint8 InitialValue)
```

AST · строки 37–46

```
40 Вызывает check(!Widget.IsValid())
42 Записывает в Widget значение SNew(SDMXChannel) .ChannelID(ChannelID) .Value(InitialValue)
```

<a id="sym-868452"></a>

## SDMXActivityInUniverse::~SDMXActivityInUniverse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 48 · function

```
SDMXActivityInUniverse::~SDMXActivityInUniverse()
```

AST · строки 48–55

```
50 Объявляет — TSharedPtr<FActiveTimerHandle> PinnedTimerHandle = AnimationTimerHandle.Pin();
51 Если (PinnedTimerHandle.IsValid())
53   Вызывает UnRegisterActiveTimer(PinnedTimerHandle.ToSharedRef())
```

<a id="sym-868453"></a>

## SDMXActivityInUniverse::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 57 · function

```
void SDMXActivityInUniverse::Construct(const FArguments & InArgs)
```

AST · строки 57–118

```
59 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
60 Вызывает SetCanTick(false)
62 Записывает в UniverseID значение InArgs._UniverseID
64 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) // Universe Label + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .AutoWidth() [ SNew(SBox) .WidthOverride(60.0f) .MaxDesiredWidth(60.0f) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(this, &SDMXActivityInUniverse::GetIDLabel) .ColorAndOpacity(FSlateColor(IDColor)) .Justification(ETextJustify::Left) .Font(FDMXEditorStyle::Get().GetFontStyle("DMXEditor.Font.InputUniverseID")) ] ] // Channels View + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SAssignNew(ChannelList, SListView<TSharedPtr<FDMXUniverseMonitorChannelItem>>) .OnGenerateRow(this, &SDMXActivityInUniverse::GenerateChannelRow) .ListItemsSource(&ChannelListSource) .Orientation(EOrientation::Orient_Horizontal) .ScrollbarVisibility(EVisibility::Collapsed) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) ] ]
114 Цикл — for (int ChannelID = 1; ChannelID <= DMX_MAX_ADDRESS; ChannelID++)
116   Вызывает Channels.Add(MakeShared<FDMXUniverseMonitorChannelItem>(ChannelID))
```

<a id="sym-868454"></a>

## SDMXActivityInUniverse::VisualizeBuffer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 120 · function

```
void SDMXActivityInUniverse::VisualizeBuffer(const TArray<uint8,TFixedAllocator<DMX_UNIVERSE_SIZE>> & Values)
```

AST · строки 120–136

```
123 Если (Buffer != Values)
126   Если (!AnimationTimerHandle.IsValid())
128     Записывает в AnimationTimerHandle значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDMXActivityInUniverse::UpdateValueChangedAnim))
131   Записывает в NewValueFreshness значение 1.0f
133   Записывает в Buffer значение Values
134   Вызывает UpdateChannels()
```

<a id="sym-868455"></a>

## SDMXActivityInUniverse::UpdateChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 138 · function

```
void SDMXActivityInUniverse::UpdateChannels()
```

AST · строки 138–179

```
140 Объявляет — bool bNumChannelsChanged = false;
141 Перебор — for (const TSharedPtr<FDMXUniverseMonitorChannelItem>& ChannelItem : Channels)
143   Объявляет — int32 ChannelIndex = ChannelItem->GetChannelID() - 1;
144   Если (!Buffer.IsValidIndex(ChannelIndex))
146     Завершает вызов без значения
150   Если (ChannelItem->GetValue() != Buffer[ChannelIndex])
152     Если (ChannelItem->HasWidget())
154       Вызывает ChannelItem->SetValue(Buffer[ChannelIndex])
156     Иначе
159       Вызывает ChannelItem->CreateWidget(Buffer[ChannelIndex])
160       Вызывает ChannelItem->SetValue(Buffer[ChannelIndex])
163       Вызывает ChannelListSource.Add(ChannelItem)
164       Записывает в bNumChannelsChanged значение true
169 Если (bNumChannelsChanged)
172   Вызывает ChannelListSource.Sort([](const TSharedPtr<FDMXUniverseMonitorChannelItem>& ChannelA, const TSharedPtr<FDMXUniverseMonitorChannelItem>& ChannelB) { return ChannelA->GetChannelID() < ChannelB->GetChannelID(); })
176   Вызывает check(ChannelList.IsValid())
177   Вызывает ChannelList->RequestListRefresh()
```

<a id="sym-868456"></a>

## SDMXActivityInUniverse::UpdateChannels::__anon1e1120740102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 172 · function

```
SDMXActivityInUniverse::UpdateChannels::__anon1e1120740102(const TSharedPtr<FDMXUniverseMonitorChannelItem>& ChannelA, const TSharedPtr<FDMXUniverseMonitorChannelItem>& ChannelB)
```

Лямбда AST · строки 172–174

```
172 Захват лямбды — []
173 Возвращает ChannelA->GetChannelID() < ChannelB->GetChannelID()
```

<a id="sym-868457"></a>

## SDMXActivityInUniverse::GenerateChannelRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 181 · function

```
TSharedRef<ITableRow> SDMXActivityInUniverse::GenerateChannelRow(TSharedPtr<FDMXUniverseMonitorChannelItem> ChannelItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 181–188

```
183 Возвращает SNew(STableRow<TSharedPtr<SDMXChannel>>, OwnerTable) [ ChannelItem->GetWidgetChecked() ]
```

<a id="sym-868458"></a>

## SDMXActivityInUniverse::UpdateValueChangedAnim

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 190 · function

```
EActiveTimerReturnType SDMXActivityInUniverse::UpdateValueChangedAnim(double InCurrentTime,float InDeltaTime)
```

AST · строки 190–204

```
192 Записывает в NewValueFreshness значение FMath::Max(NewValueFreshness - InDeltaTime / NewValueChangedAnimDuration, 0.0f)
195 Если (NewValueFreshness <= 0.0f)
197   Объявляет — TSharedPtr<FActiveTimerHandle> PinnedTimerHandle = AnimationTimerHandle.Pin();
198   Если (PinnedTimerHandle.IsValid())
200     Вызывает UnRegisterActiveTimer(PinnedTimerHandle.ToSharedRef())
203 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-868459"></a>

## SDMXActivityInUniverse::GetIDLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 206 · function

```
FText SDMXActivityInUniverse::GetIDLabel() const
```

AST · строки 206–209

```
208 Возвращает FText::AsNumber(UniverseID.Get())
```

<a id="sym-868460"></a>

## SDMXActivityInUniverse::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.cpp, строка 211 · function

```
FSlateColor SDMXActivityInUniverse::GetBackgroundColor() const
```

AST · строки 211–229

```
213 Объявляет — const float CurrentPercent = 0.5f;
216 Объявляет — static const float NormalIntensity = 0.3f;
217 Объявляет — static const float FreshValueIntensity = 0.7f;
219 Объявляет — const float ValueFreshnessIntensity = FMath::Lerp(NormalIntensity, FreshValueIntensity, NewValueFreshness * NewValueFreshness);
222 Объявляет — static const FVector LowValueColor = FVector(0.0f, 0.045f, 0.15f);
223 Объявляет — static const FVector HighValueColor = FVector(0.0f, 0.3f, 1.0f);
224 Объявляет — const FVector ColorFromChannelValue = FMath::Lerp(LowValueColor, HighValueColor, CurrentPercent);
227 Объявляет — FVector Result = ColorFromChannelValue * ValueFreshnessIntensity;
228 Возвращает FSlateColor(FLinearColor(Result.X, Result.Y, Result.Z))
```

<a id="sym-868461"></a>

## FDMXUniverseMonitorChannelItem::FDMXUniverseMonitorChannelItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 18 · function

```
FDMXUniverseMonitorChannelItem::FDMXUniverseMonitorChannelItem(int32 InChannelID)
```

AST · строки 18–20

```
19 Инициализирует — : ChannelID(InChannelID)
20 Пустое тело функции.
```

<a id="sym-868462"></a>

## FDMXUniverseMonitorChannelItem::GetChannelID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 22 · function

```
int32 FDMXUniverseMonitorChannelItem::GetChannelID() const
```

AST · строки 22–22

```
22 Возвращает ChannelID
```

<a id="sym-868463"></a>

## FDMXUniverseMonitorChannelItem::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 23 · function

```
uint8 FDMXUniverseMonitorChannelItem::GetValue() const
```

AST · строки 23–23

```
23 Возвращает Value
```

<a id="sym-868464"></a>

## FDMXUniverseMonitorChannelItem::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 24 · prototype

```
void FDMXUniverseMonitorChannelItem::SetValue(uint8 NewValue)
```

[Разбор связанной реализации](symbols-0869.md#sym-868449)

<a id="sym-868465"></a>

## FDMXUniverseMonitorChannelItem::GetWidgetChecked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 26 · prototype

```
TSharedRef<SDMXChannel> FDMXUniverseMonitorChannelItem::GetWidgetChecked() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868450)

<a id="sym-868466"></a>

## FDMXUniverseMonitorChannelItem::HasWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 27 · function

```
bool FDMXUniverseMonitorChannelItem::HasWidget() const
```

Возвращает результат Widget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает Widget.IsValid()
```

<a id="sym-868467"></a>

## FDMXUniverseMonitorChannelItem::CreateWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 28 · prototype

```
void FDMXUniverseMonitorChannelItem::CreateWidget(uint8 InitialValue)
```

[Разбор связанной реализации](symbols-0869.md#sym-868451)

<a id="sym-868468"></a>

## SDMXActivityInUniverse::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 43 · function

```
SDMXActivityInUniverse::SLATE_BEGIN_ARGS(SDMXActivityInUniverse)
```

AST · строки 43–45

```
44 Инициализирует — : _UniverseID(0)
45 Пустое тело функции.
```

<a id="sym-868469"></a>

## SDMXActivityInUniverse::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 48 · prototype

```
SDMXActivityInUniverse::SLATE_ATTRIBUTE(uint32,UniverseID)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The universe ID this widget represents
```

<a id="sym-868470"></a>

## SDMXActivityInUniverse::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 55 · prototype

```
void SDMXActivityInUniverse::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868453)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-868471"></a>

## SDMXActivityInUniverse::VisualizeBuffer

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 58 · prototype

```
void SDMXActivityInUniverse::VisualizeBuffer(const TArray<uint8,TFixedAllocator<DMX_UNIVERSE_SIZE>> & Values)
```

[Разбор связанной реализации](symbols-0869.md#sym-868454)

Комментарий исходника

```
Visualizes specified buffer
```

<a id="sym-868472"></a>

## SDMXActivityInUniverse::GetUniverseID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 61 · function

```
uint32 SDMXActivityInUniverse::GetUniverseID() const
```

Возвращает результат UniverseID.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает UniverseID.Get()
```

<a id="sym-868473"></a>

## SDMXActivityInUniverse::UpdateChannels

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 65 · prototype

```
void SDMXActivityInUniverse::UpdateChannels()
```

[Разбор связанной реализации](symbols-0869.md#sym-868455)

Комментарий исходника

```
Updates Channels along with their UI representation
```

<a id="sym-868474"></a>

## SDMXActivityInUniverse::GenerateChannelRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 68 · prototype

```
TSharedRef<class ITableRow> SDMXActivityInUniverse::GenerateChannelRow(TSharedPtr<class FDMXUniverseMonitorChannelItem> InChannelView,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868457)

Комментарий исходника

```
Generates a widget for the Channels List View
```

<a id="sym-868475"></a>

## SDMXActivityInUniverse::UpdateValueChangedAnim

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 91 · prototype

```
EActiveTimerReturnType SDMXActivityInUniverse::UpdateValueChangedAnim(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868458)

Комментарий исходника

```
Updates the variable that controls the color animation progress for the Value Bar.
This is called by a timer.
```

<a id="sym-868476"></a>

## SDMXActivityInUniverse::GetIDLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 94 · prototype

```
FText SDMXActivityInUniverse::GetIDLabel() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868459)

Комментарий исходника

```
Returns the universe ID in Text form to display it in the UI
```

<a id="sym-868477"></a>

## SDMXActivityInUniverse::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityInUniverse.h, строка 97 · prototype

```
FSlateColor SDMXActivityInUniverse::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868460)

Комментарий исходника

```
Returns the fill color for the ValueBar
```

<a id="sym-868478"></a>

## SDMXActivityMonitor::SDMXActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 30 · function

```
SDMXActivityMonitor::SDMXActivityMonitor()
```

AST · строки 30–34

```
31 Инициализирует — : MinUniverseID(1) , MaxUniverseID(100) , AnalyticsProvider("ActivityMonitor")
34 Пустое тело функции.
```

<a id="sym-868479"></a>

## SDMXActivityMonitor::~SDMXActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 36 · function

```
SDMXActivityMonitor::~SDMXActivityMonitor()
```

AST · строки 36–44

```
38 Вызывает check(SourceSelector.IsValid())
40 Перебор — for (const TSharedRef<FDMXRawListener>& Input : DMXListeners)
42   Вызывает Input->Stop()
```

<a id="sym-868480"></a>

## SDMXActivityMonitor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 47 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXActivityMonitor::Construct(const FArguments & InArgs)
```

AST · строки 47–234

```
49 Вызывает SetCanTick(true)
51 Объявляет — const TSharedRef<SScrollBar> HorizontalScrollBar = SNew(SScrollBar) .Orientation(Orient_Horizontal);
54 Объявляет — const TSharedRef<SScrollBar> VerticalScrollBar = SNew(SScrollBar) .Orientation(Orient_Vertical);
57 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SWrapBox) .InnerSlotPadding(FVector2D(35.0f, 10.0f)) .UseAllottedSize(true) // Source Selector + SWrapBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(SourceSelector, SDMXMonitorSourceSelector) .OnSourceSelected(this, &SDMXActivityMonitor::OnSourceSelected) ] // Min & Max Universe ID + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("LocalUniversesLabel", "Monitored Local Universes")) ] + SHorizontalBox::Slot() .Padding(10.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(40.f) [ SAssignNew(MinUniverseIDEditableTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(FString::FromInt(MinUniverseID))) .OnTextCommitted(this, &SDMXActivityMonitor::OnMinUniverseIDValueCommitted) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(STextBlock) .Text(LOCTEXT("ToLabel", "to")) ] + SHorizontalBox::Slot() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(40.f) [ SAssignNew(MaxUniverseIDEditableTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(FString::FromInt(MaxUniverseID))) .OnTextCommitted(this, &SDMXActivityMonitor::OnMaxUniverseIDValueCommitted) ] ] ] // Clear button + SWrapBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ClearTextLabel", "Clear DMX Buffers")) .OnClicked(this, &SDMXActivityMonitor::OnClearButtonClicked) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(3.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(LOCTEXT("LocalUniverseLabel", "Universe")) .Font(FDMXEditorStyle::Get().GetFontStyle("DMXEditor.Font.InputUniverseHeader")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(12.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Top) [ SNew(STextBlock) .Text(LOCTEXT("ChannelValueLabel", "Addr / Value")) .Font(FDMXEditorStyle::Get().GetFontStyle("DMXEditor.Font.InputUniverseHeader")) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Horizontal) .ExternalScrollbar(HorizontalScrollBar) + SScrollBox::Slot() .FillSize(1.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) .ExternalScrollbar(VerticalScrollBar) + SScrollBox::Slot() [ SAssignNew(UniverseList, SListView<TSharedPtr<SDMXActivityInUniverse>>) .ListItemsSource(&UniverseListSource) .Visibility(EVisibility::Visible) .OnGenerateRow(this, &SDMXActivityMonitor::OnGenerateUniverseRow) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ VerticalScrollBar ] ] + SVerticalBox::Slot() .AutoHeight() [ HorizontalScrollBar ] ]
228 Вызывает LoadMonitorSettings()
230 Вызывает UpdateListenerRegistration()
232 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &SDMXActivityMonitor::OnPortsChanged)
233 Вызывает FDMXPortManager::Get().GetOnBuffersCleared().AddSP(this, &SDMXActivityMonitor::OnPortBuffersCleared)
```

<a id="sym-868481"></a>

## SDMXActivityMonitor::ResizeDataMapToUniverseRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 238 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXActivityMonitor::ResizeDataMapToUniverseRange()
```

AST · строки 238–249

```
240 Объявляет — const TMap<int32, TArray<uint8, TFixedAllocator<DMX_UNIVERSE_SIZE>>> CachedUniverseToDataMap = UniverseToDataMap;
242 Перебор — for (const TTuple<int32, TArray<uint8, TFixedAllocator<DMX_UNIVERSE_SIZE>>>& UniverseToDataKvp : CachedUniverseToDataMap)
244   Если (UniverseToDataKvp.Key < MinUniverseID || UniverseToDataKvp.Key > MaxUniverseID)
246     Вызывает UniverseToDataMap.Remove(UniverseToDataKvp.Key)
```

<a id="sym-868482"></a>

## SDMXActivityMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 251 · function

```
void SDMXActivityMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 251–274

```
253 Вызывает check(SourceSelector.IsValid())
256 Объявляет — FDMXSignalSharedPtr DMXSignal;
257 Перебор — for (const TSharedRef<FDMXRawListener>& Input : DMXListeners)
259   Объявляет — int32 LocalUniverseID;
260   Цикл с условием — while (Input->DequeueSignal(this, DMXSignal, LocalUniverseID))
262     Если (LocalUniverseID >= MinUniverseID && LocalUniverseID <= MaxUniverseID)
264       Записывает в UniverseToDataMap.FindOrAdd(LocalUniverseID) значение DMXSignal->ChannelData
269 Перебор — for (const TTuple<int32, TArray<uint8, TFixedAllocator<DMX_UNIVERSE_SIZE>>>& UniverseToDataKvp : UniverseToDataMap)
271   Объявляет — const TSharedRef<SDMXActivityInUniverse>& ActivityWidget = GetOrCreateActivityWidget(UniverseToDataKvp.Key);
272   Вызывает ActivityWidget->VisualizeBuffer(UniverseToDataKvp.Value)
```

<a id="sym-868483"></a>

## SDMXActivityMonitor::OnGenerateUniverseRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 275 · function

```
TSharedRef<ITableRow> SDMXActivityMonitor::OnGenerateUniverseRow(TSharedPtr<SDMXActivityInUniverse> ActivityWidget,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 275–282

```
277 Возвращает SNew(STableRow<TSharedPtr<SDMXActivityInUniverse>>, OwnerTable) [ ActivityWidget.ToSharedRef() ]
```

<a id="sym-868484"></a>

## SDMXActivityMonitor::LoadMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 284 · function

```
void SDMXActivityMonitor::LoadMonitorSettings()
```

AST · строки 284–307

```
286 Вызывает check(SourceSelector.IsValid())
287 Вызывает check(MinUniverseIDEditableTextBox.IsValid())
288 Вызывает check(MaxUniverseIDEditableTextBox.IsValid())
291 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
293 Объявляет — FText MinUniverseIDText = FText::FromString(FString::FromInt(DMXEditorSettings->ActivityMonitorMinUniverseID));
294 Вызывает MinUniverseIDEditableTextBox->SetText(MinUniverseIDText)
295 Вызывает OnMinUniverseIDValueCommitted(MinUniverseIDText, ETextCommit::Default)
297 Объявляет — FText MaxUniverseIDText = FText::FromString(FString::FromInt(DMXEditorSettings->ActivityMonitorMaxUniverseID));
298 Вызывает MaxUniverseIDEditableTextBox->SetText(MaxUniverseIDText)
299 Вызывает OnMaxUniverseIDValueCommitted(MaxUniverseIDText, ETextCommit::Default)
302 Вызывает SourceSelector->SetMonitorAllPorts(DMXEditorSettings->ChannelsMonitorSource.bMonitorAllPorts)
303 Вызывает SourceSelector->SetMonitorInputPorts(DMXEditorSettings->ChannelsMonitorSource.bMonitorInputPorts)
304 Вызывает SourceSelector->SetMonitoredPortGuid(DMXEditorSettings->ChannelsMonitorSource.MonitoredPortGuid)
306 Вызывает ClearDisplay()
```

<a id="sym-868485"></a>

## SDMXActivityMonitor::SaveMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 309 · function

```
void SDMXActivityMonitor::SaveMonitorSettings() const
```

AST · строки 309–327

```
311 Вызывает check(SourceSelector.IsValid())
314 Объявляет — FDMXMonitorSourceDescriptor MonitorSourceDescriptor;
315 Записывает в MonitorSourceDescriptor.bMonitorAllPorts значение SourceSelector->IsMonitorAllPorts()
316 Записывает в MonitorSourceDescriptor.bMonitorInputPorts значение SourceSelector->IsMonitorInputPorts()
317 Записывает в MonitorSourceDescriptor.MonitoredPortGuid значение SourceSelector->GetMonitoredPortGuid()
320 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
321 Вызывает check(DMXEditorSettings)
323 Записывает в DMXEditorSettings->ChannelsMonitorSource значение MonitorSourceDescriptor
324 Записывает в DMXEditorSettings->ActivityMonitorMinUniverseID значение MinUniverseID
325 Записывает в DMXEditorSettings->ActivityMonitorMaxUniverseID значение MaxUniverseID
326 Вызывает DMXEditorSettings->SaveConfig()
```

<a id="sym-868486"></a>

## SDMXActivityMonitor::GetOrCreateActivityWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 329 · function

```
TSharedRef<SDMXActivityInUniverse> SDMXActivityMonitor::GetOrCreateActivityWidget(int32 UniverseID)
```

AST · строки 329–354

```
331 Объявляет — TSharedPtr<SDMXActivityInUniverse>* BufferViewPtr = UniverseListSource.FindByPredicate([&](const TSharedPtr<SDMXActivityInUniverse>& BufferViewCandidate) { return BufferViewCandidate->GetUniverseID() == UniverseID; });
335 Объявляет — TSharedPtr<SDMXActivityInUniverse> BufferView = BufferViewPtr ? *BufferViewPtr : nullptr;
336 Если (!BufferView.IsValid())
338   Записывает в BufferView значение SNew(SDMXActivityInUniverse) .UniverseID(UniverseID)
342   Вызывает UniverseListSource.Add(BufferView)
345   Вызывает UniverseListSource.Sort([](const TSharedPtr<SDMXActivityInUniverse>& ViewA, const TSharedPtr<SDMXActivityInUniverse>& ViewB) { return ViewA->GetUniverseID() < ViewB->GetUniverseID(); })
349   Вызывает UniverseList->RequestListRefresh()
352 Вызывает check(BufferView.IsValid())
353 Возвращает BufferView.ToSharedRef()
```

<a id="sym-868487"></a>

## SDMXActivityMonitor::GetOrCreateActivityWidget::__anon67b9d3340102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 331 · function

```
SDMXActivityMonitor::GetOrCreateActivityWidget::__anon67b9d3340102(const TSharedPtr<SDMXActivityInUniverse>& BufferViewCandidate)
```

Лямбда AST · строки 331–333

```
331 Захват лямбды — [&]
332 Возвращает BufferViewCandidate->GetUniverseID() == UniverseID
```

<a id="sym-868488"></a>

## SDMXActivityMonitor::GetOrCreateActivityWidget::__anon67b9d3340202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 345 · function

```
SDMXActivityMonitor::GetOrCreateActivityWidget::__anon67b9d3340202(const TSharedPtr<SDMXActivityInUniverse>& ViewA, const TSharedPtr<SDMXActivityInUniverse>& ViewB)
```

Лямбда AST · строки 345–347

```
345 Захват лямбды — []
346 Возвращает ViewA->GetUniverseID() < ViewB->GetUniverseID()
```

<a id="sym-868489"></a>

## SDMXActivityMonitor::OnMinUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 356 · function

```
void SDMXActivityMonitor::OnMinUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

AST · строки 356–395

```
358 Вызывает check(MinUniverseIDEditableTextBox.IsValid())
359 Вызывает check(MaxUniverseIDEditableTextBox.IsValid())
361 Если (!InNewText.IsNumeric())
364   Вызывает MinUniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(MinUniverseID)))
366 Иначе
368   Объявляет — int32 NewValue;
369   Если (LexTryParseString<int32>(NewValue, *InNewText.ToString()))
371     Если (NewValue != MinUniverseID)
373       Если (NewValue >= 0 && NewValue <= MaxUniverseID)
375         Записывает в MinUniverseID значение NewValue
377       Иначе
377         Если (NewValue < 0)
380           Вызывает MinUniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(0)))
382         Иначе
382           Если (NewValue > MaxUniverseID)
385             Вызывает MinUniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(MaxUniverseID)))
388       Вызывает ClearDisplay()
389       Вызывает SaveMonitorSettings()
394 Вызывает ResizeDataMapToUniverseRange()
```

<a id="sym-868490"></a>

## SDMXActivityMonitor::OnMaxUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 397 · function

```
void SDMXActivityMonitor::OnMaxUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

AST · строки 397–429

```
399 Вызывает check(MinUniverseIDEditableTextBox.IsValid())
400 Вызывает check(MaxUniverseIDEditableTextBox.IsValid())
402 Если (!InNewText.IsNumeric())
405   Вызывает MaxUniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(MaxUniverseID)))
407 Иначе
409   Объявляет — int32 NewValue = FCString::Atoi(*InNewText.ToString());
411   Если (NewValue != MaxUniverseID)
413     Если (NewValue >= 0 && NewValue >= MinUniverseID)
415       Записывает в MaxUniverseID значение NewValue
417     Иначе
417       Если (NewValue < MinUniverseID)
420         Вызывает MinUniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(MinUniverseID)))
423     Вызывает ClearDisplay()
424     Вызывает SaveMonitorSettings()
428 Вызывает ResizeDataMapToUniverseRange()
```

<a id="sym-868491"></a>

## SDMXActivityMonitor::OnSourceSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 431 · function

```
void SDMXActivityMonitor::OnSourceSelected()
```

AST · строки 431–438

```
433 Вызывает ClearDisplay()
435 Вызывает SaveMonitorSettings()
437 Вызывает UpdateListenerRegistration()
```

<a id="sym-868492"></a>

## SDMXActivityMonitor::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 440 · function

```
void SDMXActivityMonitor::OnPortsChanged()
```

AST · строки 440–445

```
442 Вызывает ClearDisplay()
444 Вызывает UpdateListenerRegistration()
```

<a id="sym-868493"></a>

## SDMXActivityMonitor::OnPortBuffersCleared

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 447 · function

```
void SDMXActivityMonitor::OnPortBuffersCleared()
```

Передаёт управление ClearDisplay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает ClearDisplay()
```

<a id="sym-868494"></a>

## SDMXActivityMonitor::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 452 · function

```
FReply SDMXActivityMonitor::OnClearButtonClicked()
```

AST · строки 452–457

```
454 Вызывает UDMXSubsystem::ClearDMXBuffers()
456 Возвращает FReply::Handled()
```

<a id="sym-868495"></a>

## SDMXActivityMonitor::ClearDisplay

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 459 · function

```
void SDMXActivityMonitor::ClearDisplay()
```

AST · строки 459–467

```
461 Вызывает check(UniverseList.IsValid())
463 Вызывает UniverseToDataMap.Reset()
465 Вызывает UniverseListSource.Reset()
466 Вызывает UniverseList->RequestListRefresh()
```

<a id="sym-868496"></a>

## SDMXActivityMonitor::UpdateListenerRegistration

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.cpp, строка 469 · function

```
void SDMXActivityMonitor::UpdateListenerRegistration()
```

AST · строки 469–502

```
471 Вызывает check(SourceSelector.IsValid())
474 Перебор — for (const TSharedRef<FDMXRawListener>& Input : DMXListeners)
476   Вызывает Input->Stop()
478 Вызывает DMXListeners.Reset()
480 Если (SourceSelector->IsMonitorInputPorts())
483   Перебор — for (const FDMXInputPortSharedRef& InputPort : SourceSelector->GetSelectedInputPorts())
485     Объявляет — TSharedRef<FDMXRawListener> NewListener = MakeShared<FDMXRawListener>(InputPort);
486     Вызывает DMXListeners.Add(NewListener)
488     Вызывает NewListener->Start()
491 Иначе
493   Перебор — for (const FDMXOutputPortSharedRef& OutputPort : SourceSelector->GetSelectedOutputPorts())
496     Объявляет — TSharedRef<FDMXRawListener> NewListener = MakeShared<FDMXRawListener>(OutputPort);
497     Вызывает DMXListeners.Add(NewListener)
499     Вызывает NewListener->Start()
```

<a id="sym-868497"></a>

## SDMXActivityMonitor::SDMXActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 28 · prototype

```
SDMXActivityMonitor::SDMXActivityMonitor()
```

[Разбор связанной реализации](symbols-0869.md#sym-868478)

<a id="sym-868498"></a>

## SDMXActivityMonitor::~SDMXActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 30 · prototype

```
SDMXActivityMonitor::~SDMXActivityMonitor()
```

[Разбор связанной реализации](symbols-0869.md#sym-868479)

<a id="sym-868499"></a>

## SDMXActivityMonitor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 32 · function

```
SDMXActivityMonitor::SLATE_BEGIN_ARGS(SDMXActivityMonitor)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-868500"></a>

## SDMXActivityMonitor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 35 · prototype

```
SDMXActivityMonitor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868501"></a>

## SDMXActivityMonitor::ClearAllDMXBuffers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 42 · prototype

```
void SDMXActivityMonitor::ClearAllDMXBuffers()
```

Комментарий исходника

```
Clears all DMX Buffers
```

<a id="sym-868502"></a>

## SDMXActivityMonitor::ResizeDataMapToUniverseRange

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 45 · prototype

```
void SDMXActivityMonitor::ResizeDataMapToUniverseRange()
```

Комментарий исходника

```
Resizes Latest Data to the Min and Max Universe Range
```

<a id="sym-868503"></a>

## SDMXActivityMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 52 · prototype

```
void SDMXActivityMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868482)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868504"></a>

## SDMXActivityMonitor::LoadMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 57 · prototype

```
void SDMXActivityMonitor::LoadMonitorSettings()
```

[Разбор связанной реализации](symbols-0869.md#sym-868484)

Комментарий исходника

```
Initialize values from DMX Editor Settings
```

<a id="sym-868505"></a>

## SDMXActivityMonitor::SaveMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 60 · prototype

```
void SDMXActivityMonitor::SaveMonitorSettings() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868485)

Комментарий исходника

```
Saves settings of the monitor in config
```

<a id="sym-868506"></a>

## SDMXActivityMonitor::GetOrCreateActivityWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 63 · prototype

```
TSharedRef<SDMXActivityInUniverse> SDMXActivityMonitor::GetOrCreateActivityWidget(int32 UniverseID)
```

[Разбор связанной реализации](symbols-0869.md#sym-868486)

Комментарий исходника

```
Returns a view for specified universe ID, creates one if it doesn't exist yet
```

<a id="sym-868507"></a>

## SDMXActivityMonitor::OnMinUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 66 · prototype

```
void SDMXActivityMonitor::OnMinUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868489)

Комментарий исходника

```
Called when a Min Universe ID value was commited
```

<a id="sym-868508"></a>

## SDMXActivityMonitor::OnMaxUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 69 · prototype

```
void SDMXActivityMonitor::OnMaxUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868490)

Комментарий исходника

```
Called when a Max Universe ID value was commited
```

<a id="sym-868509"></a>

## SDMXActivityMonitor::OnSourceSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 72 · prototype

```
void SDMXActivityMonitor::OnSourceSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868491)

Комментарий исходника

```
Called when a Source was selected in the Monitor Source Selector
```

<a id="sym-868510"></a>

## SDMXActivityMonitor::OnPortsChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 75 · prototype

```
void SDMXActivityMonitor::OnPortsChanged()
```

[Разбор связанной реализации](symbols-0869.md#sym-868492)

Комментарий исходника

```
Called when ports changed
```

<a id="sym-868511"></a>

## SDMXActivityMonitor::OnPortBuffersCleared

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 78 · prototype

```
void SDMXActivityMonitor::OnPortBuffersCleared()
```

[Разбор связанной реализации](symbols-0869.md#sym-868493)

Комментарий исходника

```
Called when port buffers were cleared
```

<a id="sym-868512"></a>

## SDMXActivityMonitor::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 81 · prototype

```
FReply SDMXActivityMonitor::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868494)

Комментарий исходника

```
Called when the clear ui values button was clicked
```

<a id="sym-868513"></a>

## SDMXActivityMonitor::ClearDisplay

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 84 · prototype

```
void SDMXActivityMonitor::ClearDisplay()
```

[Разбор связанной реализации](symbols-0869.md#sym-868495)

Комментарий исходника

```
Remove all displayed  values on the universes monitor
```

<a id="sym-868514"></a>

## SDMXActivityMonitor::UpdateListenerRegistration

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 87 · prototype

```
void SDMXActivityMonitor::UpdateListenerRegistration()
```

[Разбор связанной реализации](symbols-0869.md#sym-868496)

Комментарий исходника

```
Reregisters self as Listener to the ports active
```

<a id="sym-868515"></a>

## SDMXActivityMonitor::OnGenerateUniverseRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXActivityMonitor.h, строка 97 · prototype

```
TSharedRef<ITableRow> SDMXActivityMonitor::OnGenerateUniverseRow(TSharedPtr<SDMXActivityInUniverse> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868483)

Комментарий исходника

```
Called by SListView to generate custom list table row
```

<a id="sym-868516"></a>

## SDMXChannelsMonitor::SDMXChannelsMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 24 · function

```
SDMXChannelsMonitor::SDMXChannelsMonitor()
```

AST · строки 24–27

```
25 Инициализирует — : UniverseID(1) , AnalyticsProvider("ChannelsMonitor")
27 Пустое тело функции.
```

<a id="sym-868517"></a>

## SDMXChannelsMonitor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 30 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXChannelsMonitor::Construct(const FArguments & InArgs)
```

AST · строки 30–135

```
32 Вызывает SetCanTick(true)
34 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(15.0f) .HAlign(HAlign_Fill) .AutoHeight() [ SNew(SWrapBox) .InnerSlotPadding(FVector2D(36.0f, 10.0f)) .UseAllottedSize(true) // Source Selector + SWrapBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(SourceSelector, SDMXMonitorSourceSelector) .OnSourceSelected(this, &SDMXChannelsMonitor::OnSourceSelected) ] // Universe ID + SWrapBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("UniverseIDLabel", "Local Universe")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(10.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .MinDesiredWidth(40.f) [ SAssignNew(UniverseIDEditableTextBox, SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(FText::FromString(LexToString(UniverseID))) .OnTextCommitted(this, &SDMXChannelsMonitor::OnUniverseIDValueCommitted) ] ] ] // Clear button + SWrapBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .OnClicked(this, &SDMXChannelsMonitor::OnClearButtonClicked) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("ClearTextLabel", "Clear DMX Buffers")) ] ] ] // Separator + SVerticalBox::Slot() .AutoHeight() .Padding(3.0f) [ SNew(SSeparator) .Orientation(Orient_Horizontal) ] // Channel Widgets + SVerticalBox::Slot() [ SNew(SScrollBox) .Orientation(Orient_Vertical) .ScrollBarAlwaysVisible(false) + SScrollBox::Slot() .HAlign(HAlign_Fill) [ SAssignNew(ChannelValuesBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(1.0f, 1.0f)) ] ] ]
128 Вызывает LoadMonitorSettings()
131 Вызывает CreateChannelValueWidgets()
132 Вызывает ZeroChannelValues()
134 Вызывает FDMXPortManager::Get().GetOnBuffersCleared().AddSP(this, &SDMXChannelsMonitor::OnPortBuffersCleared)
```

<a id="sym-868518"></a>

## SDMXChannelsMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 138 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXChannelsMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 138–169

```
140 Объявляет — FDMXSignalSharedPtr Signal;
142 Если (SourceSelector->IsMonitorInputPorts())
145   Перебор — for (const TSharedRef<FDMXInputPort>& InputPort : SourceSelector->GetSelectedInputPorts())
147     Если (InputPort->GameThreadGetDMXSignal(UniverseID, Signal))
149       Выходит из ближайшего цикла или switch — break;
153 Иначе
155   Перебор — for (const TSharedRef<FDMXOutputPort>& OutputPort : SourceSelector->GetSelectedOutputPorts())
157     Объявляет — constexpr bool bEvenIfNotLoopbackToEngine = true;
158     Если (OutputPort->GameThreadGetDMXSignal(UniverseID, Signal, bEvenIfNotLoopbackToEngine))
160       Выходит из ближайшего цикла или switch — break;
165 Если (Signal.IsValid())
167   Вызывает SetChannelValues(Signal->ChannelData)
```

<a id="sym-868519"></a>

## SDMXChannelsMonitor::CreateChannelValueWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 171 · function

```
void SDMXChannelsMonitor::CreateChannelValueWidgets()
```

AST · строки 171–193

```
173 Если (!ChannelValuesBox.IsValid())
175   Завершает вызов без значения
178 Цикл — for (uint32 ChannelID = 1; ChannelID <= DMX_UNIVERSE_SIZE; ++ChannelID)
180   Объявляет — TSharedPtr<SDMXChannel> ChannelValueWidget;
182   Операция — ChannelValuesBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(ChannelValueWidget, SDMXChannel) .ChannelID(ChannelID) .Value(0) ]
191   Вызывает ChannelValueWidgets.Add(ChannelValueWidget)
```

<a id="sym-868520"></a>

## SDMXChannelsMonitor::LoadMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 195 · function

```
void SDMXChannelsMonitor::LoadMonitorSettings()
```

AST · строки 195–208

```
198 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
200 Объявляет — FText UniverseIDText = FText::FromString(FString::FromInt(DMXEditorSettings->ChannelsMonitorUniverseID));
201 Вызывает UniverseIDEditableTextBox->SetText(UniverseIDText)
202 Вызывает OnUniverseIDValueCommitted(UniverseIDText, ETextCommit::Default)
205 Вызывает SourceSelector->SetMonitorAllPorts(DMXEditorSettings->ChannelsMonitorSource.bMonitorAllPorts)
206 Вызывает SourceSelector->SetMonitorInputPorts(DMXEditorSettings->ChannelsMonitorSource.bMonitorInputPorts)
207 Вызывает SourceSelector->SetMonitoredPortGuid(DMXEditorSettings->ChannelsMonitorSource.MonitoredPortGuid)
```

<a id="sym-868521"></a>

## SDMXChannelsMonitor::SaveMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 210 · function

```
void SDMXChannelsMonitor::SaveMonitorSettings() const
```

AST · строки 210–231

```
213 Если (!SourceSelector.IsValid())
215   Завершает вызов без значения
219 Объявляет — FDMXMonitorSourceDescriptor MonitorSourceDescriptor;
220 Записывает в MonitorSourceDescriptor.bMonitorAllPorts значение SourceSelector->IsMonitorAllPorts()
221 Записывает в MonitorSourceDescriptor.bMonitorInputPorts значение SourceSelector->IsMonitorInputPorts()
222 Записывает в MonitorSourceDescriptor.MonitoredPortGuid значение SourceSelector->GetMonitoredPortGuid()
225 Объявляет — UDMXEditorSettings* DMXEditorSettings = GetMutableDefault<UDMXEditorSettings>();
226 Вызывает check(DMXEditorSettings)
228 Записывает в DMXEditorSettings->ChannelsMonitorSource значение MonitorSourceDescriptor
229 Записывает в DMXEditorSettings->ChannelsMonitorUniverseID значение UniverseID
230 Вызывает DMXEditorSettings->SaveConfig()
```

<a id="sym-868522"></a>

## SDMXChannelsMonitor::OnSourceSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 233 · function

```
void SDMXChannelsMonitor::OnSourceSelected()
```

AST · строки 233–237

```
235 Вызывает ZeroChannelValues()
236 Вызывает SaveMonitorSettings()
```

<a id="sym-868523"></a>

## SDMXChannelsMonitor::ZeroChannelValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 239 · function

```
void SDMXChannelsMonitor::ZeroChannelValues()
```

AST · строки 239–245

```
241 Цикл — for (int32 ChannelID = 0; ChannelID < ChannelValueWidgets.Num(); ++ChannelID)
243   Вызывает ChannelValueWidgets[ChannelID]->SetValue(0)
```

<a id="sym-868524"></a>

## SDMXChannelsMonitor::SetChannelValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 247 · function

```
void SDMXChannelsMonitor::SetChannelValues(const TArray<uint8> & Buffer)
```

AST · строки 247–255

```
249 Вызывает check(Buffer.Num() <= ChannelValueWidgets.Num())
251 Цикл — for (int32 ChannelID = 0; ChannelID < Buffer.Num(); ++ChannelID)
253   Вызывает ChannelValueWidgets[ChannelID]->SetValue(Buffer[ChannelID])
```

<a id="sym-868525"></a>

## SDMXChannelsMonitor::OnUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 257 · function

```
void SDMXChannelsMonitor::OnUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

AST · строки 257–286

```
260 Если (!InNewText.IsNumeric())
262   Вызывает UniverseIDEditableTextBox->SetText(FText::FromString(LexToString(UniverseID)))
264 Иначе
266   Объявляет — int32 NewValue = FCString::Atoi(*InNewText.ToString());
268   Если (NewValue != UniverseID)
271     Если (NewValue >= 0)
273       Записывает в UniverseID значение NewValue
275       Вызывает SaveMonitorSettings()
277     Иначе
280       Вызывает UniverseIDEditableTextBox->SetText(FText::FromString(FString::FromInt(0)))
284   Вызывает ZeroChannelValues()
```

<a id="sym-868526"></a>

## SDMXChannelsMonitor::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 288 · function

```
FReply SDMXChannelsMonitor::OnClearButtonClicked()
```

AST · строки 288–293

```
290 Вызывает UDMXSubsystem::ClearDMXBuffers()
292 Возвращает FReply::Handled()
```

<a id="sym-868527"></a>

## SDMXChannelsMonitor::OnPortBuffersCleared

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.cpp, строка 295 · function

```
void SDMXChannelsMonitor::OnPortBuffersCleared()
```

Передаёт управление ZeroChannelValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает ZeroChannelValues()
```

<a id="sym-868528"></a>

## SDMXChannelsMonitor::SDMXChannelsMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 25 · prototype

```
SDMXChannelsMonitor::SDMXChannelsMonitor()
```

[Разбор связанной реализации](symbols-0869.md#sym-868516)

<a id="sym-868529"></a>

## SDMXChannelsMonitor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 27 · function

```
SDMXChannelsMonitor::SLATE_BEGIN_ARGS(SDMXChannelsMonitor)
```

AST · строки 27–28

```
28 Пустое тело функции.
```

<a id="sym-868530"></a>

## SDMXChannelsMonitor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 30 · prototype

```
SDMXChannelsMonitor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868531"></a>

## SDMXChannelsMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 37 · prototype

```
void SDMXChannelsMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
~Begin SWidget Interface
```

<a id="sym-868532"></a>

## SDMXChannelsMonitor::CreateChannelValueWidgets

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 42 · prototype

```
void SDMXChannelsMonitor::CreateChannelValueWidgets()
```

[Разбор связанной реализации](symbols-0869.md#sym-868519)

Комментарий исходника

```
Creates the channel value widgets
```

<a id="sym-868533"></a>

## SDMXChannelsMonitor::LoadMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 45 · prototype

```
void SDMXChannelsMonitor::LoadMonitorSettings()
```

[Разбор связанной реализации](symbols-0869.md#sym-868520)

Комментарий исходника

```
Initialize values from DMX Editor Settings
```

<a id="sym-868534"></a>

## SDMXChannelsMonitor::SaveMonitorSettings

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 48 · prototype

```
void SDMXChannelsMonitor::SaveMonitorSettings() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868521)

Комментарий исходника

```
Saves settings of the monitor in config
```

<a id="sym-868535"></a>

## SDMXChannelsMonitor::ZeroChannelValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 51 · prototype

```
void SDMXChannelsMonitor::ZeroChannelValues()
```

[Разбор связанной реализации](symbols-0869.md#sym-868523)

Комментарий исходника

```
Set the channel widgets to 0
```

<a id="sym-868536"></a>

## SDMXChannelsMonitor::SetChannelValues

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 54 · prototype

```
void SDMXChannelsMonitor::SetChannelValues(const TArray<uint8> & Buffer)
```

[Разбор связанной реализации](symbols-0869.md#sym-868524)

Комментарий исходника

```
Set the channel widgets to the values of the buffer
```

<a id="sym-868537"></a>

## SDMXChannelsMonitor::OnSourceSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 57 · prototype

```
void SDMXChannelsMonitor::OnSourceSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868522)

Комментарий исходника

```
Called when a source was selected in the Source Selector
```

<a id="sym-868538"></a>

## SDMXChannelsMonitor::OnUniverseIDValueCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 60 · prototype

```
void SDMXChannelsMonitor::OnUniverseIDValueCommitted(const FText & InNewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0869.md#sym-868525)

Комментарий исходника

```
Called when the universe ID was committed
```

<a id="sym-868539"></a>

## SDMXChannelsMonitor::OnClearButtonClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 63 · prototype

```
FReply SDMXChannelsMonitor::OnClearButtonClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868526)

Комментарий исходника

```
Called when the clear bButton was clicked
```

<a id="sym-868540"></a>

## SDMXChannelsMonitor::OnPortBuffersCleared

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXChannelsMonitor.h, строка 66 · prototype

```
void SDMXChannelsMonitor::OnPortBuffersCleared()
```

[Разбор связанной реализации](symbols-0869.md#sym-868527)

Комментарий исходника

```
Called when port buffers were cleared
```

<a id="sym-868541"></a>

## UE::DMX::SDMXConflictMonitor::SDMXConflictMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 39 · function

```
UE::DMX::SDMXConflictMonitor::SDMXConflictMonitor()
```

AST · строки 39–42

```
40 Инициализирует — : StatusInfo(EDMXConflictMonitorStatusInfo::Idle) , AnalyticsProvider("ConflictMonitor")
42 Пустое тело функции.
```

<a id="sym-868542"></a>

## UE::DMX::SDMXConflictMonitor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 44 · function

```
void UE::DMX::SDMXConflictMonitor::Construct(const FArguments & InArgs)
```

AST · строки 44–138

```
46 Вызывает SetupCommandList()
47 Вызывает SetCanTick(false)
49 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SDMXConflictMonitorToolbar, CommandList.ToSharedRef()) .StatusInfo_Lambda([this]() { return StatusInfo; }) .TimeGameThread_Lambda([this]() { return TimeGameThread; }) .OnDepthChanged_Lambda([this]() { Refresh(); }) ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(16.f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) // Log + SSplitter::Slot() .Value(0.62f) .MinSize(10.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() .AutoSize() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(LogTextBlock, SRichTextBlock) .Visibility(EVisibility::HitTestInvisible) .AutoWrapText(true) .TextStyle(FAppStyle::Get(), "MessageLog") .DecoratorStyleSet(&FDMXEditorStyle::Get()) ] ] ] // Active objects + SSplitter::Slot() .Value(0.38f) .MinSize(10.f) [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() .FillSize(1.f) [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SAssignNew(ActiveObjectList, SListView<TSharedPtr<FDMXConflictMonitorActiveObjectItem>>) .HeaderRow(GenerateActiveObjectHeaderRow()) .ListItemsSource(&ActiveObjectListSource) .OnGenerateRow(this, &SDMXConflictMonitor::OnGenerateActiveObjectRow) ] ] ] ] ]
131 Вызывает Refresh()
133 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
134 Если (EditorSettings->ConflictMonitorSettings.bRunWhenOpened)
136   Вызывает Play()
```

<a id="sym-868543"></a>

## UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 60 · function

```
UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990102()
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [this]
61 Возвращает StatusInfo
```

<a id="sym-868544"></a>

## UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 64 · function

```
UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990202()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [this]
65 Возвращает TimeGameThread
```

<a id="sym-868545"></a>

## UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 68 · function

```
UE::DMX::SDMXConflictMonitor::Construct::__anonc1e2bd990302()
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [this]
69 Вызывает Refresh()
```

<a id="sym-868546"></a>

## UE::DMX::SDMXConflictMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 140 · function

```
void UE::DMX::SDMXConflictMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 140–187

```
142 Вызывает SCOPE_CYCLE_COUNTER(STAT_DMXConflictMonitorUI)
144 Объявляет — const double StartTime = FPlatformTime::Seconds();
146 Если (FSlateApplication::Get().AnyMenusVisible())
148   Завершает вызов без значения
151 Объявляет — const FDMXConflictMonitor* ConflictMonitor = FDMXConflictMonitor::Get();
152 Если (!ConflictMonitor)
154   Завершает вызов без значения
158 Объявляет — const TArray<TSharedRef<FDMXMonitoredOutboundDMXData>> NewOutboundData = ConflictMonitor->GetMonitoredOutboundData();
159 Объявляет — const bool bDataChanged = NewOutboundData.Num() != CachedOutboundData.Num() || Algo::AnyOf(NewOutboundData, [this](const TSharedRef<FDMXMonitoredOutboundDMXData>& Data) { return Algo::NoneOf(CachedOutboundData, [&Data](const TSharedRef<FDMXMonitoredOutboundDMXData>& Other) { return Other->Trace == Data->Trace; }); });
169 Объявляет — const TMap<FName, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>> NewOutboundConflicts = ConflictMonitor->GetOutboundConflictsSynchronous();
170 Объявляет — const bool bConflictsChanged = !CachedOutboundConflicts.OrderIndependentCompareEqual(NewOutboundConflicts);
172 Объявляет — const bool bLeftMouseButtonDown = FSlateApplication::Get().GetPressedMouseButtons().Contains(EKeys::LeftMouseButton);
174 Если ((bDataChanged || bConflictsChanged) && !bLeftMouseButtonDown)
176   Записывает в CachedOutboundData значение NewOutboundData
177   Записывает в CachedOutboundConflicts значение NewOutboundConflicts
178   Вызывает Refresh()
181 Вызывает UpdateStatusInfo()
183 Объявляет — const double ConflictMonitorTimeGameThread = ConflictMonitor->GetTimeGameThread();
185 Объявляет — const double EndTime = FPlatformTime::Seconds();
186 Записывает в TimeGameThread значение (EndTime - StartTime) * 1000.0 + ConflictMonitorTimeGameThread
```

<a id="sym-868547"></a>

## UE::DMX::SDMXConflictMonitor::Tick::__anonc1e2bd990402

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 162 · function

```
UE::DMX::SDMXConflictMonitor::Tick::__anonc1e2bd990402(const TSharedRef<FDMXMonitoredOutboundDMXData>& Data)
```

Лямбда AST · строки 162–167

```
161 Захват лямбды — [this]
163 Возвращает Algo::NoneOf(CachedOutboundData, [&Data](const TSharedRef<FDMXMonitoredOutboundDMXData>& Other) { return Other->Trace == Data->Trace; })
```

<a id="sym-868548"></a>

## UE::DMX::SDMXConflictMonitor::Tick::__anonc1e2bd990402::__anonc1e2bd990502

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 164 · function

```
UE::DMX::SDMXConflictMonitor::Tick::__anonc1e2bd990402::__anonc1e2bd990502(const TSharedRef<FDMXMonitoredOutboundDMXData>& Other)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — [&Data]
165 Возвращает Other->Trace == Data->Trace
```

<a id="sym-868549"></a>

## UE::DMX::SDMXConflictMonitor::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 189 · function

```
FReply UE::DMX::SDMXConflictMonitor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FReply::Handled()
```

<a id="sym-868550"></a>

## UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 194 · function

```
TSharedRef<SHeaderRow> UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow()
```

AST · строки 194–236

```
196 Объявляет — const TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) .Visibility_Lambda([this]() { const bool bIsActive = StatusInfo == EDMXConflictMonitorStatusInfo::OK || StatusInfo == EDMXConflictMonitorStatusInfo::Conflict; return bIsActive ? EVisibility::Visible : EVisibility::Collapsed; });
207 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FActiveObjectCollumnID::ObjectName) .DefaultLabel(LOCTEXT("ActiveObjectLabel", "Objects sending DMX")) .FillWidth(1.f) )
214 Объявляет — const FText AssetActionText = LOCTEXT("AssetActionLabel", "Asset Action");
215 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
216 Объявляет — const float AssetActionLabelSize = FontMeasureService->Measure(AssetActionText, FAppStyle::GetFontStyle("NormalText")).X + 8.f;
218 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FActiveObjectCollumnID::OpenAsset) .DefaultLabel(AssetActionText) .ManualWidth(AssetActionLabelSize) )
225 Объявляет — const FText BrowseToText = LOCTEXT("BrowseToAssetLabel", "Browse To");
226 Объявляет — const float BrowseToTextLabelSize = FontMeasureService->Measure(BrowseToText, FAppStyle::GetFontStyle("NormalText")).X + 16.f;
228 Вызывает HeaderRow->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(FActiveObjectCollumnID::ShowInContentBrowser) .DefaultLabel(BrowseToText) .ManualWidth(BrowseToTextLabelSize) )
235 Возвращает HeaderRow
```

<a id="sym-868551"></a>

## UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow::__anonc1e2bd990602

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 199 · function

```
UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow::__anonc1e2bd990602()
```

Лямбда AST · строки 199–205

```
198 Захват лямбды — [this]
200 Объявляет — const bool bIsActive = StatusInfo == EDMXConflictMonitorStatusInfo::OK || StatusInfo == EDMXConflictMonitorStatusInfo::Conflict;
204 Возвращает bIsActive ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-868552"></a>

## UE::DMX::SDMXConflictMonitor::OnGenerateActiveObjectRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 238 · function

```
TSharedRef<ITableRow> UE::DMX::SDMXConflictMonitor::OnGenerateActiveObjectRow(TSharedPtr<FDMXConflictMonitorActiveObjectItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 238–243

```
240 Возвращает SNew(SDMXConflictMonitorActiveObjectRow, OwnerTable, InItem.ToSharedRef()) .Visibility(EVisibility::SelfHitTestInvisible)
```

<a id="sym-868553"></a>

## UE::DMX::SDMXConflictMonitor::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 245 · function

```
void UE::DMX::SDMXConflictMonitor::Refresh()
```

AST · строки 245–310

```
247 Объявляет — const bool bStopped = !UserSession.IsValid();
248 Если (bStopped)
250   Завершает вызов без значения
254 Объявляет — TArray<TSharedPtr<FDMXConflictMonitorConflictModel>> NewModels;
255 Вызывает Algo::Transform(CachedOutboundConflicts, NewModels, [](const TPair<FName, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>>& Conflicts) { return MakeShared<FDMXConflictMonitorConflictModel>(Conflicts.Value); })
260 Объявляет — FString NewLogText;
261 Перебор — for (const TSharedPtr<FDMXConflictMonitorConflictModel>& Model : NewModels)
263   Объявляет — constexpr bool bWithMarkup = true;
264   Вызывает NewLogText.Append(Model->GetConflictAsString(bWithMarkup))
265   Вызывает NewLogText.Append(TEXT("\n"))
269 Объявляет — TMap<FName, TSharedPtr<FDMXConflictMonitorActiveObjectItem>> ObjectNameToItemMap;
270 Перебор — for (const TSharedRef<FDMXMonitoredOutboundDMXData>& Data : CachedOutboundData)
272   Объявляет — const FString Trace = Data->Trace.ToString();
274   Объявляет — const FRegexPattern ObjectPattern(TEXT("\\/([^\\/,]+)(?=(?:,|$))"));
275   Объявляет — FRegexMatcher ObjectMatcher(ObjectPattern, Trace);
277   Объявляет — const FRegexPattern ObjectPathPattern(TEXT("^([^,]+)"));
278   Объявляет — FRegexMatcher ObjectPathMatcher(ObjectPathPattern, Trace);
280   Объявляет — const FName ObjectName = ObjectMatcher.FindNext() ? *ObjectMatcher.GetCaptureGroup(1) : *Trace;
281   Объявляет — const FName ObjectPath = ObjectPathMatcher.FindNext() ? *ObjectPathMatcher.GetCaptureGroup(1) : FName();
282   Объявляет — const FSoftObjectPath SoftObjectPath(ObjectPath.ToString());
284   Вызывает ObjectNameToItemMap.FindOrAdd(ObjectName, MakeShared<FDMXConflictMonitorActiveObjectItem>(ObjectName, SoftObjectPath))
288 Записывает в Models значение NewModels
289 Вызывает LogTextBlock->SetText(FText::FromString(NewLogText))
291 Вызывает ActiveObjectListSource.Reset()
292 Вызывает ObjectNameToItemMap.GenerateValueArray(ActiveObjectListSource)
293 Вызывает ActiveObjectList->RequestListRefresh()
296 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
297 Если (!NewModels.IsEmpty() && IsScanning() && EditorSettings->ConflictMonitorSettings.bAutoPause)
299   Вызывает Pause()
303 Если (IsPrintingToLog())
305   Перебор — for (const TSharedPtr<FDMXConflictMonitorConflictModel>& Model : NewModels)
307     Вызывает UE_LOGF(LogDMXEditor, Log, "%ls", *Model->GetConflictAsString())
```

<a id="sym-868554"></a>

## UE::DMX::SDMXConflictMonitor::Refresh::__anonc1e2bd990702

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 256 · function

```
UE::DMX::SDMXConflictMonitor::Refresh::__anonc1e2bd990702(const TPair<FName, TArray<TSharedRef<FDMXMonitoredOutboundDMXData>>>& Conflicts)
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — []
257 Возвращает MakeShared<FDMXConflictMonitorConflictModel>(Conflicts.Value)
```

<a id="sym-868555"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 312 · function

```
void UE::DMX::SDMXConflictMonitor::SetupCommandList()
```

AST · строки 312–383

```
314 Записывает в CommandList значение MakeShared<FUICommandList>()
316 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().StartScan, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::Play), FCanExecuteAction::CreateLambda([this] { return !GetCanTick() && !bIsPaused; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { return !GetCanTick() && !bIsPaused; }) )
329 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().PauseScan, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::Pause), FCanExecuteAction::CreateLambda([this] { return GetCanTick(); }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { return GetCanTick(); }) )
342 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().ResumeScan, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::Play), FCanExecuteAction::CreateLambda([this] { return !GetCanTick() && bIsPaused; }), FIsActionChecked(), FIsActionButtonVisible::CreateLambda([this] { return !GetCanTick() && bIsPaused; }) )
355 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().StopScan, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::Stop), FCanExecuteAction::CreateLambda([this] { return GetCanTick() || bIsPaused; }) )
363 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().ToggleAutoPause, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::ToggleAutoPause), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXConflictMonitor::IsAutoPause) )
369 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().TogglePrintToLog, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::TogglePrintToLog), FCanExecuteAction::CreateLambda([this] { return IsAutoPause(); }), FIsActionChecked::CreateSP(this, &SDMXConflictMonitor::IsPrintingToLog) )
378 Вызывает CommandList->MapAction(FDMXConflictMonitorCommands::Get().ToggleRunWhenOpened, FExecuteAction::CreateSP(this, &SDMXConflictMonitor::ToggleRunWhenOpened), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SDMXConflictMonitor::IsRunWhenOpened) )
```

<a id="sym-868556"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990802

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 319 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990802
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [this]
320 Возвращает !GetCanTick() && !bIsPaused
```

<a id="sym-868557"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990902

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 324 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990902
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [this]
325 Возвращает !GetCanTick() && !bIsPaused
```

<a id="sym-868558"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990a02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 332 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990a02
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Возвращает GetCanTick()
```

<a id="sym-868559"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990b02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 337 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990b02
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [this]
338 Возвращает GetCanTick()
```

<a id="sym-868560"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990c02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 345 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990c02
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [this]
346 Возвращает !GetCanTick() && bIsPaused
```

<a id="sym-868561"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990d02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 350 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990d02
```

Лямбда AST · строки 350–352

```
349 Захват лямбды — [this]
351 Возвращает !GetCanTick() && bIsPaused
```

<a id="sym-868562"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990e02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 358 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990e02
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [this]
359 Возвращает GetCanTick() || bIsPaused
```

<a id="sym-868563"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990f02

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 372 · function

```
UE::DMX::SDMXConflictMonitor::SetupCommandList::__anonc1e2bd990f02
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [this]
373 Возвращает IsAutoPause()
```

<a id="sym-868564"></a>

## UE::DMX::SDMXConflictMonitor::Play

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 385 · function

```
void UE::DMX::SDMXConflictMonitor::Play()
```

AST · строки 385–393

```
387 Записывает в UserSession значение FDMXConflictMonitor::Join("SDMXConflictMonitor")
389 Записывает в bIsPaused значение false
390 Вызывает SetCanTick(true)
392 Вызывает UpdateStatusInfo()
```

<a id="sym-868565"></a>

## UE::DMX::SDMXConflictMonitor::Pause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 395 · function

```
void UE::DMX::SDMXConflictMonitor::Pause()
```

AST · строки 395–403

```
397 Вызывает UserSession.Reset()
399 Записывает в bIsPaused значение true
400 Вызывает SetCanTick(false)
402 Вызывает UpdateStatusInfo()
```

<a id="sym-868566"></a>

## UE::DMX::SDMXConflictMonitor::Stop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 405 · function

```
void UE::DMX::SDMXConflictMonitor::Stop()
```

AST · строки 405–422

```
407 Вызывает UserSession.Reset()
409 Записывает в bIsPaused значение false
410 Вызывает SetCanTick(false)
412 Вызывает CachedOutboundData.Reset()
413 Вызывает CachedOutboundConflicts.Reset()
414 Вызывает Models.Reset()
415 Вызывает Refresh()
417 Вызывает UpdateStatusInfo()
420 Вызывает ActiveObjectListSource.Reset()
421 Вызывает ActiveObjectList->RequestListRefresh()
```

<a id="sym-868567"></a>

## UE::DMX::SDMXConflictMonitor::SetAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 424 · function

```
void UE::DMX::SDMXConflictMonitor::SetAutoPause(bool bEnabled)
```

AST · строки 424–430

```
426 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
427 Записывает в EditorSettings->ConflictMonitorSettings.bAutoPause значение bEnabled
429 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-868568"></a>

## UE::DMX::SDMXConflictMonitor::ToggleAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 432 · function

```
void UE::DMX::SDMXConflictMonitor::ToggleAutoPause()
```

AST · строки 432–435

```
434 Вызывает SetAutoPause(!IsAutoPause())
```

<a id="sym-868569"></a>

## UE::DMX::SDMXConflictMonitor::IsAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 437 · function

```
bool UE::DMX::SDMXConflictMonitor::IsAutoPause() const
```

AST · строки 437–441

```
439 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
440 Возвращает EditorSettings->ConflictMonitorSettings.bAutoPause
```

<a id="sym-868570"></a>

## UE::DMX::SDMXConflictMonitor::SetPrintToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 443 · function

```
void UE::DMX::SDMXConflictMonitor::SetPrintToLog(bool bEnabled)
```

AST · строки 443–449

```
445 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
446 Записывает в EditorSettings->ConflictMonitorSettings.bPrintToLog значение bEnabled
448 Вызывает EditorSettings->SaveConfig()
```

<a id="sym-868571"></a>

## UE::DMX::SDMXConflictMonitor::TogglePrintToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 451 · function

```
void UE::DMX::SDMXConflictMonitor::TogglePrintToLog()
```

AST · строки 451–454

```
453 Вызывает SetPrintToLog(!IsPrintingToLog())
```

<a id="sym-868572"></a>

## UE::DMX::SDMXConflictMonitor::IsPrintingToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 456 · function

```
bool UE::DMX::SDMXConflictMonitor::IsPrintingToLog() const
```

AST · строки 456–461

```
459 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
460 Возвращает EditorSettings->ConflictMonitorSettings.bPrintToLog && IsAutoPause()
```

<a id="sym-868573"></a>

## UE::DMX::SDMXConflictMonitor::SetRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 463 · function

```
void UE::DMX::SDMXConflictMonitor::SetRunWhenOpened(bool bEnabled)
```

AST · строки 463–471

```
465 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
466 Если (EditorSettings->ConflictMonitorSettings.bRunWhenOpened != bEnabled)
468   Записывает в EditorSettings->ConflictMonitorSettings.bRunWhenOpened значение bEnabled
469   Вызывает EditorSettings->SaveConfig()
```

<a id="sym-868574"></a>

## UE::DMX::SDMXConflictMonitor::ToggleRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 473 · function

```
void UE::DMX::SDMXConflictMonitor::ToggleRunWhenOpened()
```

AST · строки 473–476

```
475 Вызывает SetRunWhenOpened(!IsRunWhenOpened())
```

<a id="sym-868575"></a>

## UE::DMX::SDMXConflictMonitor::IsRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 478 · function

```
bool UE::DMX::SDMXConflictMonitor::IsRunWhenOpened() const
```

AST · строки 478–482

```
480 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
481 Возвращает EditorSettings->ConflictMonitorSettings.bRunWhenOpened
```

<a id="sym-868576"></a>

## UE::DMX::SDMXConflictMonitor::IsScanning

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 484 · function

```
bool UE::DMX::SDMXConflictMonitor::IsScanning() const
```

AST · строки 484–487

```
486 Возвращает GetCanTick() && !bIsPaused
```

<a id="sym-868577"></a>

## UE::DMX::SDMXConflictMonitor::UpdateStatusInfo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.cpp, строка 489 · function

```
void UE::DMX::SDMXConflictMonitor::UpdateStatusInfo()
```

AST · строки 489–507

```
491 Если (bIsPaused)
493   Записывает в StatusInfo значение EDMXConflictMonitorStatusInfo::Paused
495 Иначе
495   Если (!GetCanTick())
497     Записывает в StatusInfo значение EDMXConflictMonitorStatusInfo::Idle
499   Иначе
499     Если (Models.IsEmpty())
501       Записывает в StatusInfo значение EDMXConflictMonitorStatusInfo::OK
503     Иначе
505       Записывает в StatusInfo значение EDMXConflictMonitorStatusInfo::Conflict
```

<a id="sym-868578"></a>

## UE::DMX::SDMXConflictMonitor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 30 · function

```
UE::DMX::SDMXConflictMonitor::SLATE_BEGIN_ARGS(SDMXConflictMonitor)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-868579"></a>

## UE::DMX::SDMXConflictMonitor::SDMXConflictMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 35 · prototype

```
SLATE_END_ARGS () UE::DMX::SDMXConflictMonitor::SDMXConflictMonitor()
```

Реализация для этой записи пока не установлена.

<a id="sym-868580"></a>

## UE::DMX::SDMXConflictMonitor::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 38 · prototype

```
void UE::DMX::SDMXConflictMonitor::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868542)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-868581"></a>

## UE::DMX::SDMXConflictMonitor::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 50 · prototype

```
void UE::DMX::SDMXConflictMonitor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868546)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868582"></a>

## UE::DMX::SDMXConflictMonitor::OnMouseButtonDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 51 · prototype

```
FReply UE::DMX::SDMXConflictMonitor::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868549)

<a id="sym-868583"></a>

## UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 56 · prototype

```
TSharedRef<SHeaderRow> UE::DMX::SDMXConflictMonitor::GenerateActiveObjectHeaderRow()
```

[Разбор связанной реализации](symbols-0869.md#sym-868550)

Комментарий исходника

```
Generates the header row of the active objects list
```

<a id="sym-868584"></a>

## UE::DMX::SDMXConflictMonitor::OnGenerateActiveObjectRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 59 · prototype

```
TSharedRef<ITableRow> UE::DMX::SDMXConflictMonitor::OnGenerateActiveObjectRow(TSharedPtr<FDMXConflictMonitorActiveObjectItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0869.md#sym-868552)

Комментарий исходника

```
Generates a row for an object that is actively sending DMX
```

<a id="sym-868585"></a>

## UE::DMX::SDMXConflictMonitor::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 62 · prototype

```
void UE::DMX::SDMXConflictMonitor::Refresh()
```

[Разбор связанной реализации](symbols-0869.md#sym-868553)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-868586"></a>

## UE::DMX::SDMXConflictMonitor::SetupCommandList

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 65 · prototype

```
void UE::DMX::SDMXConflictMonitor::SetupCommandList()
```

[Разбор связанной реализации](symbols-0869.md#sym-868555)

Комментарий исходника

```
Initializes the command list for this widget
```

<a id="sym-868587"></a>

## UE::DMX::SDMXConflictMonitor::UpdateStatusInfo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 68 · prototype

```
void UE::DMX::SDMXConflictMonitor::UpdateStatusInfo()
```

[Разбор связанной реализации](symbols-0869.md#sym-868577)

Комментарий исходника

```
Updates the status info for this monitor
```

<a id="sym-868588"></a>

## UE::DMX::SDMXConflictMonitor::IsScanning

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 71 · prototype

```
bool UE::DMX::SDMXConflictMonitor::IsScanning() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868576)

Комментарий исходника

```
Returns true if the monitor is scanning
```

<a id="sym-868589"></a>

## UE::DMX::SDMXConflictMonitor::Play

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 73 · prototype

```
void UE::DMX::SDMXConflictMonitor::Play()
```

[Разбор связанной реализации](symbols-0869.md#sym-868564)

<a id="sym-868590"></a>

## UE::DMX::SDMXConflictMonitor::Pause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 74 · prototype

```
void UE::DMX::SDMXConflictMonitor::Pause()
```

[Разбор связанной реализации](symbols-0869.md#sym-868565)

<a id="sym-868591"></a>

## UE::DMX::SDMXConflictMonitor::Stop

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 75 · prototype

```
void UE::DMX::SDMXConflictMonitor::Stop()
```

[Разбор связанной реализации](symbols-0869.md#sym-868566)

<a id="sym-868592"></a>

## UE::DMX::SDMXConflictMonitor::SetAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 77 · prototype

```
void UE::DMX::SDMXConflictMonitor::SetAutoPause(bool bEnabled)
```

[Разбор связанной реализации](symbols-0869.md#sym-868567)

<a id="sym-868593"></a>

## UE::DMX::SDMXConflictMonitor::ToggleAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 78 · prototype

```
void UE::DMX::SDMXConflictMonitor::ToggleAutoPause()
```

[Разбор связанной реализации](symbols-0869.md#sym-868568)

<a id="sym-868594"></a>

## UE::DMX::SDMXConflictMonitor::IsAutoPause

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 79 · prototype

```
bool UE::DMX::SDMXConflictMonitor::IsAutoPause() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868569)

<a id="sym-868595"></a>

## UE::DMX::SDMXConflictMonitor::SetPrintToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 81 · prototype

```
void UE::DMX::SDMXConflictMonitor::SetPrintToLog(bool bEnabled)
```

[Разбор связанной реализации](symbols-0869.md#sym-868570)

<a id="sym-868596"></a>

## UE::DMX::SDMXConflictMonitor::TogglePrintToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 82 · prototype

```
void UE::DMX::SDMXConflictMonitor::TogglePrintToLog()
```

[Разбор связанной реализации](symbols-0869.md#sym-868571)

<a id="sym-868597"></a>

## UE::DMX::SDMXConflictMonitor::IsPrintingToLog

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 83 · prototype

```
bool UE::DMX::SDMXConflictMonitor::IsPrintingToLog() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868572)

<a id="sym-868598"></a>

## UE::DMX::SDMXConflictMonitor::SetRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 85 · prototype

```
void UE::DMX::SDMXConflictMonitor::SetRunWhenOpened(bool bEnabled)
```

[Разбор связанной реализации](symbols-0869.md#sym-868573)

<a id="sym-868599"></a>

## UE::DMX::SDMXConflictMonitor::ToggleRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 86 · prototype

```
void UE::DMX::SDMXConflictMonitor::ToggleRunWhenOpened()
```

[Разбор связанной реализации](symbols-0869.md#sym-868574)

<a id="sym-868600"></a>

## UE::DMX::SDMXConflictMonitor::IsRunWhenOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitor.h, строка 87 · prototype

```
bool UE::DMX::SDMXConflictMonitor::IsRunWhenOpened() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868575)

<a id="sym-868601"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 23 · function

```
void UE::DMX::SDMXConflictMonitorActiveObjectRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & OwnerTable,const TSharedRef<FDMXConflictMonitorActiveObjectItem> & InActiveObjectItem)
```

AST · строки 23–31

```
25 Записывает в ActiveObjectItem значение InActiveObjectItem
27 Вызывает SMultiColumnTableRow<TSharedPtr<FDMXConflictMonitorActiveObjectItem>>::Construct( FSuperRowType::FArguments(), OwnerTable )
```

<a id="sym-868602"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 33 · function

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 33–124

```
35 Объявляет — const FMargin Padding(4.f, 2.f, 4.f, 2.f);
36 Если (ColumnName == SDMXConflictMonitor::FActiveObjectCollumnID::ObjectName)
38   Возвращает SNew(SBorder) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(Padding) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "MessageLog") .Text_Lambda([this, SharedThis = AsShared()]() { return FText::FromString(ActiveObjectItem->ObjectName.ToString()); }) ]
54 Иначе
54   Если (ColumnName == SDMXConflictMonitor::FActiveObjectCollumnID::OpenAsset)
56     Возвращает SNew(SBorder) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(Padding) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this, SharedThis = AsShared()] { return ActiveObjectItem->ObjectPath.IsNull() ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(LOCTEXT("UnavailableAssetHyperlink", "unknown")) .TextStyle(FAppStyle::Get(), "NormalFont") ] + SWidgetSwitcher::Slot() [ SNew(SHyperlink) .Text(LOCTEXT("OpenAssetHyperlink", "Open Asset")) .Style(FAppStyle::Get(), "Common.GotoNativeCodeHyperlink") .OnNavigate(this, &SDMXConflictMonitorActiveObjectRow::OnOpenAssetClicked) ] ]
85   Иначе
85     Если (ColumnName == SDMXConflictMonitor::FActiveObjectCollumnID::ShowInContentBrowser)
87       Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(Padding) [ SNew(SWidgetSwitcher) .WidgetIndex_Lambda([this, SharedThis = AsShared()] { return ActiveObjectItem->ObjectPath.IsNull() ? 0 : 1; }) + SWidgetSwitcher::Slot() [ SNew(STextBlock) .Text(FText()) .TextStyle(FAppStyle::Get(), "NormalFont") ] + SWidgetSwitcher::Slot() [ SNew(SButton) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Search")) .OnMouseButtonDown(this, &SDMXConflictMonitorActiveObjectRow::OnShowInContentBrowserClicked) ] ] ]
118     Иначе
120       Вызывает checkf(0, TEXT("Unhandled column ID"))
123 Возвращает SNullWidget::NullWidget
```

<a id="sym-868603"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 49 · function

```
UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40102()
```

Лямбда AST · строки 49–51

```
48 Захват лямбды — [this, SharedThis = AsShared()]
50 Возвращает FText::FromString(ActiveObjectItem->ObjectName.ToString())
```

<a id="sym-868604"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 65 · function

```
UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40202
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [this, SharedThis = AsShared()]
66 Возвращает ActiveObjectItem->ObjectPath.IsNull() ? 0 : 1
```

<a id="sym-868605"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 96 · function

```
UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn::__anon2d61b4e40302
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [this, SharedThis = AsShared()]
97 Возвращает ActiveObjectItem->ObjectPath.IsNull() ? 0 : 1
```

<a id="sym-868606"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::OnOpenAssetClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 126 · function

```
void UE::DMX::SDMXConflictMonitorActiveObjectRow::OnOpenAssetClicked()
```

AST · строки 126–134

```
128 Если (UObject* AssetObject = ActiveObjectItem->ObjectPath.TryLoad())
130   Объявляет — TArray<UObject*> Assets;
131   Вызывает Assets.Add(AssetObject)
132   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAssets(Assets)
```

<a id="sym-868607"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::OnShowInContentBrowserClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.cpp, строка 136 · function

```
FReply UE::DMX::SDMXConflictMonitorActiveObjectRow::OnShowInContentBrowserClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 136–147

```
138 Если (UObject* AssetObject = ActiveObjectItem->ObjectPath.TryLoad())
140   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
141   Объявляет — TArray<FAssetData> Assets;
142   Вызывает Assets.Add(AssetObject)
143   Вызывает ContentBrowserModule.Get().SyncBrowserToAssets(Assets)
146 Возвращает FReply::Handled()
```

<a id="sym-868608"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.h, строка 19 · function

```
UE::DMX::SDMXConflictMonitorActiveObjectRow::SLATE_BEGIN_ARGS(SDMXConflictMonitorActiveObjectRow)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-868609"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.h, строка 22 · prototype

```
UE::DMX::SDMXConflictMonitorActiveObjectRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-868610"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorActiveObjectRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0869.md#sym-868602)

Комментарий исходника

```
~ Begin SMultiColumnTableRow interface
```

<a id="sym-868611"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::OnOpenAssetClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.h, строка 34 · prototype

```
void UE::DMX::SDMXConflictMonitorActiveObjectRow::OnOpenAssetClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868606)

Комментарий исходника

```
Called when the open asset hyperlink was clicked
```

<a id="sym-868612"></a>

## UE::DMX::SDMXConflictMonitorActiveObjectRow::OnShowInContentBrowserClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorActiveObjectRow.h, строка 37 · prototype

```
FReply UE::DMX::SDMXConflictMonitorActiveObjectRow::OnShowInContentBrowserClicked(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868607)

Комментарий исходника

```
Called when the show in content browser button was clicked
```

<a id="sym-868613"></a>

## UE::DMX::Private::SDMXConflictMonitorScanInfo::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 27 · function

```
UE::DMX::Private::SDMXConflictMonitorScanInfo::SLATE_BEGIN_ARGS(SDMXConflictMonitorScanInfo)
```

AST · строки 27–29

```
28 Инициализирует — : _IsScanning(false)
29 Пустое тело функции.
```

<a id="sym-868614"></a>

## UE::DMX::Private::SDMXConflictMonitorScanInfo::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 32 · function

```
UE::DMX::Private::SDMXConflictMonitorScanInfo::SLATE_ATTRIBUTE(bool,IsScanning)
```

Границы Ctags · строки 32–71

```
39 Записывает в IsScanning значение InArgs._IsScanning
41 Вызывает SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SDMXConflictMonitorScanInfo::GetWidgetVisibility))
43 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) // Throbber + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(2.f, 0.f, 6.f, 0.f) [ SNew(SCircularThrobber) .Radius(8.5f) ] // Scanning Info + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("ScanningText", "Scanning..")) ] ]
```

<a id="sym-868615"></a>

## UE::DMX::Private::SDMXConflictMonitorScanInfo::GetWidgetVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 74 · function

```
EVisibility UE::DMX::Private::SDMXConflictMonitorScanInfo::GetWidgetVisibility() const
```

AST · строки 74–79

```
76 Возвращает IsScanning.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-868616"></a>

## UE::DMX::SDMXConflictMonitorToolbar::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 86 · function

```
void UE::DMX::SDMXConflictMonitorToolbar::Construct(const FArguments & InArgs,const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 86–103

```
88 Записывает в CommandList значение InCommandList
89 Записывает в OnDepthChanged значение InArgs._OnDepthChanged
91 Записывает в CachedTimeGameThread значение InArgs._TimeGameThread.Get()
93 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ CreateToolbarMenu(InArgs) ] ]
```

<a id="sym-868617"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 105 · function

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu(const FArguments & InArgs)
```

AST · строки 105–254

```
107 Записывает в StatusInfo значение InArgs._StatusInfo
108 Записывает в OnDepthChanged значение InArgs._OnDepthChanged
110 Объявляет — FToolBarBuilder ToolbarBuilder(CommandList, FMultiBoxCustomization::None);
111 Объявляет — const FName NoExtender = NAME_None;
113 Вызывает ToolbarBuilder.BeginSection("PlaySection")
116 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeftPlay")
117 Вызывает ToolbarBuilder.AddToolBarButton(FDMXConflictMonitorCommands::Get().StartScan, NoExtender, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PlayDMX"))
122 Вызывает ToolbarBuilder.EndStyleOverride()
125 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeft")
126 Вызывает ToolbarBuilder.AddToolBarButton(FDMXConflictMonitorCommands::Get().PauseScan, NoExtender, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.PauseDMX"))
131 Вызывает ToolbarBuilder.EndStyleOverride()
134 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateLeftPlay")
135 Вызывает ToolbarBuilder.AddToolBarButton(FDMXConflictMonitorCommands::Get().ResumeScan, NoExtender, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.ResumeDMX"))
140 Вызывает ToolbarBuilder.EndStyleOverride()
143 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateCenterStop")
144 Вызывает ToolbarBuilder.AddToolBarButton(FDMXConflictMonitorCommands::Get().StopScan, NoExtender, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FDMXEditorStyle::Get().GetStyleSetName(), "Icons.StopDMX"))
149 Вызывает ToolbarBuilder.EndStyleOverride()
151 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRightCombo")
152 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateSP(this, &SDMXConflictMonitorToolbar::CreateSettingsMenu), LOCTEXT("SettingsLabel", "Settings"), LOCTEXT("SettingsToolTip", "Settings for the conflict monitor."), TAttribute<FSlateIcon>(), true)
160 Вызывает ToolbarBuilder.EndSection()
161 Вызывает ToolbarBuilder.EndStyleOverride()
163 Вызывает ToolbarBuilder.BeginStyleOverride("Toolbar.BackplateRight")
164 Вызывает ToolbarBuilder.AddSeparator()
165 Вызывает ToolbarBuilder.EndStyleOverride()
167 Вызывает ToolbarBuilder.EndSection()
169 Вызывает ToolbarBuilder.BeginSection("ScanSection")
172 Вызывает ToolbarBuilder.AddWidget( SNew(Private::SDMXConflictMonitorScanInfo) .IsScanning_Lambda([this]() { return StatusInfo.Get() == EDMXConflictMonitorStatusInfo::OK || StatusInfo.Get() == EDMXConflictMonitorStatusInfo::Conflict; }) )
182 Вызывает ToolbarBuilder.EndSection()
184 Вызывает ToolbarBuilder.BeginStyleOverride("AssetEditorToolbar")
185 Вызывает ToolbarBuilder.BeginSection("StatusSection")
188 Вызывает ToolbarBuilder.AddWidget( SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("StatusLabel", "Status: ")) ] )
199 Вызывает ToolbarBuilder.AddWidget( SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(this, &SDMXConflictMonitorToolbar::GetStatusText) .ColorAndOpacity(this, &SDMXConflictMonitorToolbar::GetStatusTextColor) ] )
210 Вызывает ToolbarBuilder.EndSection()
212 Вызывает ToolbarBuilder.BeginSection("Stats")
214 Объявляет — const FName TutorialHighlight = NAME_None;
215 Объявляет — constexpr bool bSearchable = true;
217 Вызывает ToolbarBuilder.AddWidget( SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SBorder) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .MinDesiredWidth(100.f) .Text_Lambda([TimeGameThreadAttribute = InArgs._TimeGameThread, this]() { const double DeltaTime = FSlateApplication::Get().GetDeltaTime(); const double TimeGameThread = TimeGameThreadAttribute.Get(); CachedTimeGameThread = CachedTimeGameThread + (TimeGameThread - CachedTimeGameThread) * (DeltaTime / 1.0); FNumberFormattingOptions Options; Options.SetMaximumFractionalDigits(2); Options.SetMinimumFractionalDigits(2); const FText ValueText = FText::AsNumber(CachedTimeGameThread, &Options); return FText::Format(LOCTEXT("PerformanceText", "CPU Usage (GameThread): {0}ms"), ValueText); }) ] ], TutorialHighlight, bSearchable, HAlign_Right)
251 Вызывает ToolbarBuilder.EndSection()
253 Возвращает ToolbarBuilder.MakeWidget()
```

<a id="sym-868618"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu::__anon961bc5ec0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 175 · function

```
UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu::__anon961bc5ec0102()
```

Лямбда AST · строки 175–179

```
174 Захват лямбды — [this]
176 Возвращает StatusInfo.Get() == EDMXConflictMonitorStatusInfo::OK || StatusInfo.Get() == EDMXConflictMonitorStatusInfo::Conflict
```

<a id="sym-868619"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu::__anon961bc5ec0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 231 · function

```
UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu::__anon961bc5ec0202()
```

Лямбда AST · строки 231–244

```
230 Захват лямбды — [TimeGameThreadAttribute = InArgs._TimeGameThread, this]
232 Объявляет — const double DeltaTime = FSlateApplication::Get().GetDeltaTime();
234 Объявляет — const double TimeGameThread = TimeGameThreadAttribute.Get();
236 Записывает в CachedTimeGameThread значение CachedTimeGameThread + (TimeGameThread - CachedTimeGameThread) * (DeltaTime / 1.0)
238 Объявляет — FNumberFormattingOptions Options;
239 Вызывает Options.SetMaximumFractionalDigits(2)
240 Вызывает Options.SetMinimumFractionalDigits(2)
242 Объявляет — const FText ValueText = FText::AsNumber(CachedTimeGameThread, &Options);
243 Возвращает FText::Format(LOCTEXT("PerformanceText", "CPU Usage (GameThread): {0}ms"), ValueText)
```

<a id="sym-868620"></a>

## UE::DMX::SDMXConflictMonitorToolbar::GetStatusText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 256 · function

```
FText UE::DMX::SDMXConflictMonitorToolbar::GetStatusText() const
```

AST · строки 256–272

```
258 Выбор ветви — switch (StatusInfo.Get())
260   Ветка EDMXConflictMonitorStatusInfo::Idle
261     Возвращает LOCTEXT("StatusIdle", "Idle")
262   Ветка EDMXConflictMonitorStatusInfo::Paused
263     Возвращает LOCTEXT("StatusPaused", "Paused")
264   Ветка EDMXConflictMonitorStatusInfo::OK
265     Возвращает LOCTEXT("StatusOK", "OK")
266   Ветка EDMXConflictMonitorStatusInfo::Conflict
267     Возвращает LOCTEXT("StatusConflict", "Conflict")
268   Ветка default
269     Вызывает checkNoEntry()
271 Возвращает FText::GetEmpty()
```

<a id="sym-868621"></a>

## UE::DMX::SDMXConflictMonitorToolbar::GetStatusTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 274 · function

```
FSlateColor UE::DMX::SDMXConflictMonitorToolbar::GetStatusTextColor() const
```

AST · строки 274–290

```
276 Выбор ветви — switch (StatusInfo.Get())
278   Ветка EDMXConflictMonitorStatusInfo::Idle
279   Ветка EDMXConflictMonitorStatusInfo::Paused
280     Возвращает FLinearColor::White.CopyWithNewOpacity(0.9f)
281   Ветка EDMXConflictMonitorStatusInfo::OK
282     Возвращает FLinearColor::Green.CopyWithNewOpacity(0.9f)
283   Ветка EDMXConflictMonitorStatusInfo::Conflict
284     Возвращает FLinearColor::Red.CopyWithNewOpacity(0.9f)
285   Ветка default
286     Вызывает checkNoEntry()
289 Возвращает FSlateColor()
```

<a id="sym-868622"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 292 · function

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu()
```

AST · строки 292–329

```
294 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
295 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, CommandList);
297 Вызывает MenuBuilder.BeginSection("OptionsSection", LOCTEXT("OptionsSectionTitle", "Options"))
299 Вызывает MenuBuilder.AddMenuEntry(FDMXConflictMonitorCommands::Get().ToggleAutoPause)
300 Вызывает MenuBuilder.AddMenuEntry(FDMXConflictMonitorCommands::Get().TogglePrintToLog)
302 Вызывает MenuBuilder.EndSection()
304 Вызывает MenuBuilder.BeginSection("MonitorSection", LOCTEXT("MonitorSectionTitle", "Monitor"))
306 Вызывает MenuBuilder.AddMenuEntry(FDMXConflictMonitorCommands::Get().ToggleRunWhenOpened)
308 Объявляет — const TSharedRef<SWidget> EditDepthWidget = SNew(SNumericEntryBox<uint8>) .MinDesiredValueWidth(40.f) .MinValue(1) .MinSliderValue(0) .MaxSliderValue(8) .AllowSpin(true) .ToolTipText(LOCTEXT("DepthTooltip", "The displayed depth of the traces. If 1, only shows the top level traces.")) .Value_Lambda([]() { const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>(); return EditorSettings->ConflictMonitorSettings.Depth; }) .OnValueChanged(this, &SDMXConflictMonitorToolbar::SetDepth);
323 Вызывает MenuBuilder.AddWidget(EditDepthWidget, LOCTEXT("DepthLabel", "Depth"))
326 Вызывает MenuBuilder.EndSection()
328 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-868623"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu::__anon961bc5ec0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 317 · function

```
UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu::__anon961bc5ec0302()
```

Лямбда AST · строки 317–320

```
316 Захват лямбды — []
318 Объявляет — const UDMXEditorSettings* EditorSettings = GetDefault<UDMXEditorSettings>();
319 Возвращает EditorSettings->ConflictMonitorSettings.Depth
```

<a id="sym-868624"></a>

## UE::DMX::SDMXConflictMonitorToolbar::SetDepth

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.cpp, строка 331 · function

```
void UE::DMX::SDMXConflictMonitorToolbar::SetDepth(uint8 InDepth)
```

AST · строки 331–341

```
333 Объявляет — UDMXEditorSettings* EditorSettings = GetMutableDefault<UDMXEditorSettings>();
334 Если (EditorSettings->ConflictMonitorSettings.Depth != InDepth)
336   Записывает в EditorSettings->ConflictMonitorSettings.Depth значение InDepth
337   Вызывает EditorSettings->SaveConfig()
339   Вызывает OnDepthChanged.ExecuteIfBound()
```

<a id="sym-868625"></a>

## UE::DMX::SDMXConflictMonitorToolbar::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 27 · function

```
UE::DMX::SDMXConflictMonitorToolbar::SLATE_BEGIN_ARGS(SDMXConflictMonitorToolbar)
```

AST · строки 27–30

```
28 Инициализирует — : _StatusInfo(EDMXConflictMonitorStatusInfo::Idle) , _TimeGameThread(0.0)
30 Пустое тело функции.
```

<a id="sym-868626"></a>

## UE::DMX::SDMXConflictMonitorToolbar::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 33 · prototype

```
UE::DMX::SDMXConflictMonitorToolbar::SLATE_ATTRIBUTE(EDMXConflictMonitorStatusInfo,StatusInfo)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The status of the monitor
```

<a id="sym-868627"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 48 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorToolbar::CreateToolbarMenu(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868617)

Комментарий исходника

```
Creates the toolbar menu
```

<a id="sym-868628"></a>

## UE::DMX::SDMXConflictMonitorToolbar::GetStatusText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 51 · prototype

```
FText UE::DMX::SDMXConflictMonitorToolbar::GetStatusText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868620)

Комментарий исходника

```
Returns the current status text
```

<a id="sym-868629"></a>

## UE::DMX::SDMXConflictMonitorToolbar::GetStatusTextColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 54 · prototype

```
FSlateColor UE::DMX::SDMXConflictMonitorToolbar::GetStatusTextColor() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868621)

Комментарий исходника

```
Returns the current status text color
```

<a id="sym-868630"></a>

## UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 57 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXConflictMonitorToolbar::CreateSettingsMenu()
```

[Разбор связанной реализации](symbols-0869.md#sym-868622)

Комментарий исходника

```
Generates the settings menu
```

<a id="sym-868631"></a>

## UE::DMX::SDMXConflictMonitorToolbar::SetDepth

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXConflictMonitorToolbar.h, строка 60 · prototype

```
void UE::DMX::SDMXConflictMonitorToolbar::SetDepth(uint8 InDepth)
```

[Разбор связанной реализации](symbols-0869.md#sym-868624)

Комментарий исходника

```
Sets a new depth
```

<a id="sym-868632"></a>

## SDMXMonitorSourceSelector::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 24 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDMXMonitorSourceSelector::Construct(const FArguments & InArgs)
```

AST · строки 24–142

```
26 Записывает в OnSourceSelected значение InArgs._OnSourceSelected
28 Вызывает check(IODirectionNames.Num() == 2)
30 Объявляет — TSharedPtr<FText> InitialDirection = InArgs._bSelectInput ? IODirectionNames[0] : IODirectionNames[1];
31 Вызывает check(InitialDirection.IsValid())
33 Операция — ChildSlot [ SNew(SHorizontalBox) // Monitor All Ports Checkbox + SHorizontalBox::Slot() .Padding(FMargin(36.f, 0.f, 0.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("MonitorAllLabel", "Monitor All Ports")) ] + SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) .AutoWidth() [ SAssignNew(MonitorAllPortsCheckBox, SCheckBox) .OnCheckStateChanged(this, &SDMXMonitorSourceSelector::OnMonitorAllPortsCheckBoxChanged) .IsChecked(InArgs._bMonitorAllPorts) ] ] // IO Direction ComboBox + SHorizontalBox::Slot() .Padding(FMargin(36.f, 0.f, 0.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(MonitoredIODirectionWrapper, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(40.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("SourceLabel", "Source")) ] ] + SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(80.0f) [ SAssignNew(MonitoredIODirectionComboBox, SComboBox<TSharedPtr<FText>>) .OptionsSource(&IODirectionNames) .InitiallySelectedItem(InitialDirection) .OnGenerateWidget(this, &SDMXMonitorSourceSelector::GenerateIODirectionEntry) .OnSelectionChanged(this, &SDMXMonitorSourceSelector::OnMonitoredIODirectionChanged) [ SAssignNew(MonitoredIODirectionTextBlock, STextBlock) .Text(*InitialDirection) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ] ] ] // Port Selector + SHorizontalBox::Slot() .Padding(FMargin(36.f, 0.f, 0.f, 0.f)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SAssignNew(PortSelectorWrapper, SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .MinDesiredWidth(40.f) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(LOCTEXT("PortLabel", "Port")) ] ] + SHorizontalBox::Slot() .Padding(10.f, 0.f, 0.f, 0.f) .AutoWidth() [ SAssignNew(PortSelector, SDMXPortSelector) .Mode(InArgs._PortSelectorMode) .InitialSelection(InArgs._InitiallySelectedGuid) .OnPortSelected(this, &SDMXMonitorSourceSelector::OnPortSelected) ] ] ]
139 Вызывает UpdateMonitoredPorts()
141 Вызывает FDMXPortManager::Get().OnPortsChanged.AddSP(this, &SDMXMonitorSourceSelector::UpdateMonitoredPorts)
```

<a id="sym-868633"></a>

## SDMXMonitorSourceSelector::IsMonitorAllPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 145 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SDMXMonitorSourceSelector::IsMonitorAllPorts() const
```

AST · строки 145–150

```
147 Вызывает check(MonitorAllPortsCheckBox.IsValid())
149 Возвращает MonitorAllPortsCheckBox->GetCheckedState() == ECheckBoxState::Checked
```

<a id="sym-868634"></a>

## SDMXMonitorSourceSelector::SetMonitorAllPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 152 · function

```
void SDMXMonitorSourceSelector::SetMonitorAllPorts(bool bMonitorAllPorts)
```

AST · строки 152–158

```
154 Вызывает check(MonitorAllPortsCheckBox.IsValid())
156 Вызывает MonitorAllPortsCheckBox->SetIsChecked(bMonitorAllPorts)
157 Вызывает UpdateMonitoredPorts()
```

<a id="sym-868635"></a>

## SDMXMonitorSourceSelector::IsMonitorInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 160 · function

```
bool SDMXMonitorSourceSelector::IsMonitorInputPorts() const
```

AST · строки 160–176

```
162 Вызывает check(IODirectionNames.Num() == 2)
163 Вызывает check(MonitoredIODirectionComboBox.IsValid())
165 Если (IsMonitorAllPorts())
167   Объявляет — TSharedPtr<FText> SelectedDirectionItem = MonitoredIODirectionComboBox->GetSelectedItem();
168   Возвращает SelectedDirectionItem == IODirectionNames[0]
170 Иначе
170   Если (PortSelector->GetSelectedInputPort().IsValid())
172     Возвращает true
175 Возвращает false
```

<a id="sym-868636"></a>

## SDMXMonitorSourceSelector::SetMonitorInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 178 · function

```
void SDMXMonitorSourceSelector::SetMonitorInputPorts(bool bMonitorInputPorts)
```

AST · строки 178–193

```
180 Вызывает check(IODirectionNames.Num() == 2)
181 Вызывает check(MonitoredIODirectionComboBox.IsValid())
183 Если (bMonitorInputPorts)
185   Вызывает MonitoredIODirectionComboBox->SetSelectedItem(IODirectionNames[0])
187 Иначе
189   Вызывает MonitoredIODirectionComboBox->SetSelectedItem(IODirectionNames[1])
192 Вызывает UpdateMonitoredPorts()
```

<a id="sym-868637"></a>

## SDMXMonitorSourceSelector::GetMonitoredPortGuid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 195 · function

```
FGuid SDMXMonitorSourceSelector::GetMonitoredPortGuid() const
```

AST · строки 195–210

```
197 Вызывает check(PortSelector.IsValid())
199 Если (FDMXInputPortSharedPtr SelectedInputPort = PortSelector->GetSelectedInputPort())
201   Возвращает SelectedInputPort->GetPortGuid()
204 Если (FDMXOutputPortSharedPtr SelectedOutputPort = PortSelector->GetSelectedOutputPort())
206   Возвращает SelectedOutputPort->GetPortGuid()
209 Возвращает FGuid()
```

<a id="sym-868638"></a>

## SDMXMonitorSourceSelector::SetMonitoredPortGuid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 212 · function

```
void SDMXMonitorSourceSelector::SetMonitoredPortGuid(const FGuid & PortGuid)
```

AST · строки 212–219

```
214 Если (PortGuid.IsValid())
216   Вызывает PortSelector->SelectPort(PortGuid)
217   Вызывает UpdateMonitoredPorts()
```

<a id="sym-868639"></a>

## SDMXMonitorSourceSelector::UpdateMonitoredPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 221 · function

```
void SDMXMonitorSourceSelector::UpdateMonitoredPorts()
```

AST · строки 221–287

```
223 Вызывает check(MonitorAllPortsCheckBox.IsValid())
224 Вызывает check(MonitoredIODirectionComboBox.IsValid())
225 Вызывает check(PortSelector.IsValid())
226 Вызывает check(MonitoredIODirectionWrapper.IsValid())
227 Вызывает check(PortSelectorWrapper.IsValid())
229 Вызывает SelectedInputPorts.Reset()
230 Вызывает SelectedOutputPorts.Reset()
232 Объявляет — const bool bMonitorAllPorts = MonitorAllPortsCheckBox->GetCheckedState() == ECheckBoxState::Checked;
233 Если (bMonitorAllPorts)
235   Вызывает MonitoredIODirectionWrapper->SetVisibility(EVisibility::Visible)
236   Вызывает PortSelectorWrapper->SetVisibility(EVisibility::Collapsed)
238   Если (IsMonitorInputPorts())
240     Записывает в SelectedInputPorts значение FDMXPortManager::Get().GetInputPorts()
242   Иначе
244     Записывает в SelectedOutputPorts значение FDMXPortManager::Get().GetOutputPorts()
247 Иначе
249   Вызывает MonitoredIODirectionWrapper->SetVisibility(EVisibility::Collapsed)
250   Вызывает PortSelectorWrapper->SetVisibility(EVisibility::Visible)
252   Если (IsMonitorInputPorts())
254     Если (FDMXInputPortSharedPtr InputPort = PortSelector->GetSelectedInputPort())
256       Если (InputPort.IsValid())
258         Вызывает SelectedInputPorts.Add(InputPort.ToSharedRef())
263     Если (SelectedInputPorts.IsEmpty() && FDMXPortManager::Get().GetInputPorts().Num() > 0)
265       Объявляет — const FDMXInputPortSharedRef& NewSelection = FDMXPortManager::Get().GetInputPorts()[0];
266       Вызывает PortSelector->SelectPort(NewSelection->GetPortGuid())
269   Иначе
271     Если (FDMXOutputPortSharedPtr OutputPort = PortSelector->GetSelectedOutputPort())
273       Если (OutputPort.IsValid())
275         Вызывает SelectedOutputPorts.Add(OutputPort.ToSharedRef())
280     Если (SelectedOutputPorts.IsEmpty() && FDMXPortManager::Get().GetOutputPorts().Num() > 0)
282       Объявляет — const FDMXOutputPortSharedRef& NewSelection = FDMXPortManager::Get().GetOutputPorts()[0];
283       Вызывает PortSelector->SelectPort(NewSelection->GetPortGuid())
```

<a id="sym-868640"></a>

## SDMXMonitorSourceSelector::GenerateIODirectionEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 289 · function

```
TSharedRef<SWidget> SDMXMonitorSourceSelector::GenerateIODirectionEntry(TSharedPtr<FText> IODirectionNameToAdd)
```

AST · строки 289–295

```
291 Возвращает SNew(STextBlock) .Text(*IODirectionNameToAdd) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-868641"></a>

## SDMXMonitorSourceSelector::OnMonitorAllPortsCheckBoxChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 297 · function

```
void SDMXMonitorSourceSelector::OnMonitorAllPortsCheckBoxChanged(const ECheckBoxState NewCheckState)
```

AST · строки 297–301

```
299 Вызывает UpdateMonitoredPorts()
300 Вызывает OnSourceSelected.ExecuteIfBound()
```

<a id="sym-868642"></a>

## SDMXMonitorSourceSelector::OnMonitoredIODirectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 303 · function

```
void SDMXMonitorSourceSelector::OnMonitoredIODirectionChanged(TSharedPtr<FText> SelectedIODirectionName,ESelectInfo::Type SelectInfo)
```

AST · строки 303–311

```
305 Вызывает check(MonitoredIODirectionTextBlock.IsValid())
307 Вызывает MonitoredIODirectionTextBlock->SetText(*SelectedIODirectionName)
309 Вызывает UpdateMonitoredPorts()
310 Вызывает OnSourceSelected.ExecuteIfBound()
```

<a id="sym-868643"></a>

## SDMXMonitorSourceSelector::OnPortSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.cpp, строка 313 · function

```
void SDMXMonitorSourceSelector::OnPortSelected()
```

AST · строки 313–317

```
315 Вызывает UpdateMonitoredPorts()
316 Вызывает OnSourceSelected.ExecuteIfBound()
```

<a id="sym-868644"></a>

## SDMXMonitorSourceSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 25 · function

```
SDMXMonitorSourceSelector::SLATE_BEGIN_ARGS(SDMXMonitorSourceSelector)
```

AST · строки 25–30

```
26 Инициализирует — : _bMonitorAllPorts(true) , _bSelectInput(true) , _PortSelectorMode(EDMXPortSelectorMode::SelectFromAvailableInputsAndOutputs) , _InitiallySelectedGuid(FGuid())
30 Пустое тело функции.
```

<a id="sym-868645"></a>

## SDMXMonitorSourceSelector::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 32 · prototype

```
SDMXMonitorSourceSelector::SLATE_ARGUMENT(bool,bMonitorAllPorts)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-868646"></a>

## SDMXMonitorSourceSelector::IsMonitorAllPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 48 · prototype

```
bool SDMXMonitorSourceSelector::IsMonitorAllPorts() const
```

Комментарий исходника

```
Returns true if the Monitor All Ports CheckBox is checked
```

<a id="sym-868647"></a>

## SDMXMonitorSourceSelector::SetMonitorAllPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 51 · prototype

```
void SDMXMonitorSourceSelector::SetMonitorAllPorts(bool bMonitorAllPorts)
```

[Разбор связанной реализации](symbols-0869.md#sym-868634)

Комментарий исходника

```
Sets the monitor all ports checkbox to checked or unchecked depending on the bMonitorAllPorts Argument
```

<a id="sym-868648"></a>

## SDMXMonitorSourceSelector::IsMonitorInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 54 · prototype

```
bool SDMXMonitorSourceSelector::IsMonitorInputPorts() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868635)

Комментарий исходника

```
Returns true if Input is selected in the IODirection ComboBox
```

<a id="sym-868649"></a>

## SDMXMonitorSourceSelector::SetMonitorInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 57 · prototype

```
void SDMXMonitorSourceSelector::SetMonitorInputPorts(bool bMonitorInputPorts)
```

[Разбор связанной реализации](symbols-0869.md#sym-868636)

Комментарий исходника

```
Set the IODirection to Input if bMonitorInputPorts argument is true, else sets it to Output
```

<a id="sym-868650"></a>

## SDMXMonitorSourceSelector::GetMonitoredPortGuid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 60 · prototype

```
FGuid SDMXMonitorSourceSelector::GetMonitoredPortGuid() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868637)

Комментарий исходника

```
Returns the Monitored Port Guid from the Port Selector, or an invalid Guid if the Port Selector holds no selection
```

<a id="sym-868651"></a>

## SDMXMonitorSourceSelector::SetMonitoredPortGuid

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 63 · prototype

```
void SDMXMonitorSourceSelector::SetMonitoredPortGuid(const FGuid & PortGuid)
```

[Разбор связанной реализации](symbols-0869.md#sym-868638)

Комментарий исходника

```
Sets the Port Guid to select specified port, if the Guid is valid, else selects the first port if a port is available
```

<a id="sym-868652"></a>

## SDMXMonitorSourceSelector::GetSelectedInputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 65 · function

```
const TArray<FDMXInputPortSharedRef> & SDMXMonitorSourceSelector::GetSelectedInputPorts() const
```

Границы Ctags · строки 65–65

```
65 Возвращает SelectedInputPorts
```

<a id="sym-868653"></a>

## SDMXMonitorSourceSelector::GetSelectedOutputPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 66 · function

```
const TArray<FDMXOutputPortSharedRef> & SDMXMonitorSourceSelector::GetSelectedOutputPorts() const
```

Границы Ctags · строки 66–66

```
66 Возвращает SelectedOutputPorts
```

<a id="sym-868654"></a>

## SDMXMonitorSourceSelector::UpdateMonitoredPorts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 70 · prototype

```
void SDMXMonitorSourceSelector::UpdateMonitoredPorts()
```

[Разбор связанной реализации](symbols-0869.md#sym-868639)

Комментарий исходника

```
Updates the monitored ports
```

<a id="sym-868655"></a>

## SDMXMonitorSourceSelector::GenerateIODirectionEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 73 · prototype

```
TSharedRef<SWidget> SDMXMonitorSourceSelector::GenerateIODirectionEntry(TSharedPtr<FText> SourceNameToAdd)
```

[Разбор связанной реализации](symbols-0869.md#sym-868640)

Комментарий исходника

```
Generates an entry in the monitor source combo box
```

<a id="sym-868656"></a>

## SDMXMonitorSourceSelector::OnMonitorAllPortsCheckBoxChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 76 · prototype

```
void SDMXMonitorSourceSelector::OnMonitorAllPortsCheckBoxChanged(const ECheckBoxState NewCheckState)
```

[Разбор связанной реализации](symbols-0869.md#sym-868641)

Комментарий исходника

```
Called when the Monitor All Ports Check Box state changed
```

<a id="sym-868657"></a>

## SDMXMonitorSourceSelector::OnMonitoredIODirectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 79 · prototype

```
void SDMXMonitorSourceSelector::OnMonitoredIODirectionChanged(TSharedPtr<FText> SelectedIODirectionName,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868642)

Комментарий исходника

```
Called when an IO Direction to be monitored was selected in related combo box
```

<a id="sym-868658"></a>

## SDMXMonitorSourceSelector::OnPortSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/Monitors/SDMXMonitorSourceSelector.h, строка 82 · prototype

```
void SDMXMonitorSourceSelector::OnPortSelected()
```

[Разбор связанной реализации](symbols-0869.md#sym-868643)

Комментарий исходника

```
Called when a port was selected in the Port Selector
```

<a id="sym-868659"></a>

## UE::DMX::FDMXPatchToolItem::FDMXPatchToolItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/DMXPatchToolItem.h, строка 16 · function

```
UE::DMX::FDMXPatchToolItem::FDMXPatchToolItem(TSoftObjectPtr<UDMXLibrary> InDMXLibrary)
```

AST · строки 16–18

```
17 Инициализирует — : SoftDMXLibrary(InDMXLibrary)
18 Пустое тело функции.
```

<a id="sym-868660"></a>

## UE::DMX::SDMXPatchTool::SDMXPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 24 · function

```
UE::DMX::SDMXPatchTool::SDMXPatchTool()
```

AST · строки 24–26

```
25 Инициализирует — : AnalyticsProvider("PatchTool")
26 Пустое тело функции.
```

<a id="sym-868661"></a>

## UE::DMX::SDMXPatchTool::~SDMXPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 28 · function

```
UE::DMX::SDMXPatchTool::~SDMXPatchTool()
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-868662"></a>

## UE::DMX::SDMXPatchTool::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 31 · function

```
void UE::DMX::SDMXPatchTool::Construct(const FArguments & InArgs)
```

AST · строки 31–43

```
33 Вызывает Refresh()
36 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
37 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SDMXPatchTool::OnAssetAddedOrRemoved)
38 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SDMXPatchTool::OnAssetAddedOrRemoved)
41 Вызывает UDMXLibrary::GetOnEntitiesAdded().AddSP(this, &SDMXPatchTool::OnEntitiesAddedOrRemoved)
42 Вызывает UDMXLibrary::GetOnEntitiesRemoved().AddSP(this, &SDMXPatchTool::OnEntitiesAddedOrRemoved)
```

<a id="sym-868663"></a>

## UE::DMX::SDMXPatchTool::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 45 · function

```
void UE::DMX::SDMXPatchTool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 45–50

```
47 Вызывает Collector.AddReferencedObject(DMXLibrary)
48 Вызывает Collector.AddReferencedObject(FixturePatch)
49 Вызывает Collector.AddReferencedObjects(FixturePatchSource)
```

<a id="sym-868664"></a>

## UE::DMX::SDMXPatchTool::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 52 · function

```
FString UE::DMX::SDMXPatchTool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDMXPatchTool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("SDMXPatchTool")
```

<a id="sym-868665"></a>

## UE::DMX::SDMXPatchTool::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 57 · function

```
void UE::DMX::SDMXPatchTool::RequestRefresh()
```

AST · строки 57–63

```
59 Если (!RefreshTimerHandle.IsValid())
61   Записывает в RefreshTimerHandle значение GEditor->GetTimerManager()->SetTimerForNextTick(FTimerDelegate::CreateSP(this, &SDMXPatchTool::Refresh))
```

<a id="sym-868666"></a>

## UE::DMX::SDMXPatchTool::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 65 · function

```
void UE::DMX::SDMXPatchTool::Refresh()
```

AST · строки 65–260

```
67 Вызывает RefreshTimerHandle.Invalidate()
70 Вызывает LibrarySource.Reset()
72 Объявляет — UDMXSubsystem* Subsystem = UDMXSubsystem::GetDMXSubsystem_Pure();
73 Вызывает check(Subsystem)
75 Вызывает Algo::Transform(Subsystem->GetDMXLibraries(), LibrarySource, [](const TSoftObjectPtr<UDMXLibrary>& SoftDMXLibrary) { return MakeShared<FDMXPatchToolItem>(SoftDMXLibrary); })
81 Объявляет — const bool bCanSelectDMXLibrary = DMXLibrary && Algo::FindBy(LibrarySource, DMXLibrary.Get(), &FDMXPatchToolItem::SoftDMXLibrary) != nullptr;
82 Если (!bCanSelectDMXLibrary)
84   Записывает в DMXLibrary значение !LibrarySource.IsEmpty() ? LibrarySource[0]->SoftDMXLibrary.LoadSynchronous() : nullptr
87 Объявляет — const TSharedPtr<FDMXPatchToolItem>* SelectDMXLibraryItemPtr = Algo::FindBy(LibrarySource, DMXLibrary.Get(), &FDMXPatchToolItem::SoftDMXLibrary);
88 Объявляет — const TSharedPtr<FDMXPatchToolItem> SelectDMXLibraryItem = SelectDMXLibraryItemPtr ? *SelectDMXLibraryItemPtr : nullptr;
92 Вызывает FixturePatchSource.Reset()
93 Если (DMXLibrary)
95   Записывает в FixturePatchSource значение ObjectPtrWrap(DMXLibrary->GetEntitiesTypeCast<UDMXEntityFixturePatch>())
98 Объявляет — const bool bCanSelectFixturePatch = FixturePatch && FixturePatchSource.Contains(FixturePatch);
99 Если (!bCanSelectFixturePatch)
101   Записывает в FixturePatch значение !FixturePatchSource.IsEmpty() ? FixturePatchSource[0] : nullptr
106 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SGridPanel) // Library Selection Label + SGridPanel::Slot(0, 0) .Padding(4.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(160.f) .MaxDesiredWidth(160.f) [ SNew(STextBlock) .Text(LOCTEXT("DMXLibraryComboboxLabel", "DMX Library")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] ] // Library Selection Combo Box + SGridPanel::Slot(1, 0) .Padding(4.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(LibraryComboBox, SComboBox<TSharedPtr<FDMXPatchToolItem>>) .OnGenerateWidget(this, &SDMXPatchTool::GenerateLibraryComboBoxEntry) .OnSelectionChanged(this, &SDMXPatchTool::OnLibrarySelected) .OptionsSource(&ObjectPtrDecay(LibrarySource)) .InitiallySelectedItem(SelectDMXLibraryItem) [ SNew(STextBlock) .Text_Lambda([this]() { return DMXLibrary ? FText::FromString(DMXLibrary->GetName()) : LOCTEXT("NoDMXLibraryAvailableInfo", "No DMX Library available"); }) ] ] ] // Patch Selection Label + SGridPanel::Slot(0, 1) .Padding(4.f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .MinDesiredWidth(160.f) .MaxDesiredWidth(160.f) [ SNew(STextBlock) .Text(LOCTEXT("DMXFixturePatchComboboxLabel", "Fixture Patch")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] ] // Patch Selection Combo Box + SGridPanel::Slot(1, 1) .Padding(4.f) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .AutoWidth() .VAlign(VAlign_Center) [ SAssignNew(FixturePatchComboBox, SComboBox<UDMXEntityFixturePatch*>) .OnGenerateWidget(this, &SDMXPatchTool::GenerateFixturePatchComboBoxEntry) .OnSelectionChanged(this, &SDMXPatchTool::OnFixturePatchSelected) .OptionsSource(&ObjectPtrDecay(FixturePatchSource)) .InitiallySelectedItem(FixturePatch) [ SNew(STextBlock) .Text_Lambda([this]() { return FixturePatch ? FText::FromString(FixturePatch->Name) : LOCTEXT("NoPatchAvailableInfo", "No DMX Library selected"); }) ] ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(8.f) [ SNew(SButton) .OnClicked(this, &SDMXPatchTool::OnAddressIncrementalClicked) [ SNew(STextBlock) .Text(LOCTEXT("AddressIncrementalButtonText", "Address incremental")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(8.f) [ SNew(SButton) .OnClicked(this, &SDMXPatchTool::OnAddressSameClicked) [ SNew(STextBlock) .Text(LOCTEXT("AddressSameButtonText", "Address same")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] ] ] + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) .Padding(8.f) [ SNew(SButton) .OnClicked(this, &SDMXPatchTool::OnAddressAndRenameClicked) [ SNew(STextBlock) .Text(LOCTEXT("AddressAndRenameButtonText", "Address and Rename")) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 14)) ] ] ]
```

<a id="sym-868667"></a>

## UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 77 · function

```
UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000102(const TSoftObjectPtr<UDMXLibrary>& SoftDMXLibrary)
```

Лямбда AST · строки 77–79

```
76 Захват лямбды — []
78 Возвращает MakeShared<FDMXPatchToolItem>(SoftDMXLibrary)
```

<a id="sym-868668"></a>

## UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 154 · function

```
UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000202()
```

Лямбда AST · строки 154–158

```
153 Захват лямбды — [this]
155 Возвращает DMXLibrary ? FText::FromString(DMXLibrary->GetName()) : LOCTEXT("NoDMXLibraryAvailableInfo", "No DMX Library available")
```

<a id="sym-868669"></a>

## UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 200 · function

```
UE::DMX::SDMXPatchTool::Refresh::__anondfcc3e000302()
```

Лямбда AST · строки 200–204

```
199 Захват лямбды — [this]
201 Возвращает FixturePatch ? FText::FromString(FixturePatch->Name) : LOCTEXT("NoPatchAvailableInfo", "No DMX Library selected")
```

<a id="sym-868670"></a>

## UE::DMX::SDMXPatchTool::OnAddressIncrementalClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 262 · function

```
FReply UE::DMX::SDMXPatchTool::OnAddressIncrementalClicked()
```

AST · строки 262–292

```
264 Объявляет — UDMXEntityFixturePatch* SelectedFixturePatch = FixturePatchComboBox->GetSelectedItem();
265 Если (SelectedFixturePatch)
267   Объявляет — int32 IndexOfPatch = FixturePatchSource.IndexOfByKey(SelectedFixturePatch);
269   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
271     Если (AActor* Actor = Cast<AActor>(*It))
273       Перебор — for (UDMXComponent* Component : TInlineComponentArray<UDMXComponent*>(Actor))
275         Если (FixturePatchSource.IsValidIndex(IndexOfPatch))
277           Объявляет — UDMXEntityFixturePatch* NextFixturePatch = FixturePatchSource[IndexOfPatch];
278           Вызывает Component->SetFixturePatch(NextFixturePatch)
280           Операция — IndexOfPatch++
282         Иначе
284           Возвращает FReply::Handled()
291 Возвращает FReply::Handled()
```

<a id="sym-868671"></a>

## UE::DMX::SDMXPatchTool::OnAddressSameClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 294 · function

```
FReply UE::DMX::SDMXPatchTool::OnAddressSameClicked()
```

AST · строки 294–312

```
296 Объявляет — UDMXEntityFixturePatch* SelectedFixturePatch = FixturePatchComboBox->GetSelectedItem();
297 Если (SelectedFixturePatch)
299   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
301     Если (AActor* Actor = Cast<AActor>(*It))
303       Перебор — for (UDMXComponent* Component : TInlineComponentArray<UDMXComponent*>(Actor))
305         Вызывает Component->SetFixturePatch(SelectedFixturePatch)
311 Возвращает FReply::Handled()
```

<a id="sym-868672"></a>

## UE::DMX::SDMXPatchTool::OnAddressAndRenameClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 314 · function

```
FReply UE::DMX::SDMXPatchTool::OnAddressAndRenameClicked()
```

AST · строки 314–347

```
316 Объявляет — UDMXEntityFixturePatch* SelectedFixturePatch = FixturePatchComboBox->GetSelectedItem();
317 Если (SelectedFixturePatch)
319   Объявляет — int32 IndexOfPatch = FixturePatchSource.IndexOfByKey(SelectedFixturePatch);
321   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
323     Если (AActor* Actor = Cast<AActor>(*It))
325       Перебор — for (UDMXComponent* Component : TInlineComponentArray<UDMXComponent*>(Actor))
327         Если (FixturePatchSource.IsValidIndex(IndexOfPatch))
329           Объявляет — UDMXEntityFixturePatch* NextFixturePatch = FixturePatchSource[IndexOfPatch];
330           Вызывает Component->SetFixturePatch(NextFixturePatch)
333           Вызывает Actor->SetActorLabel(NextFixturePatch->Name)
335           Операция — IndexOfPatch++
337         Иначе
339           Возвращает FReply::Handled()
346 Возвращает FReply::Handled()
```

<a id="sym-868673"></a>

## UE::DMX::SDMXPatchTool::GenerateLibraryComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 349 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPatchTool::GenerateLibraryComboBoxEntry(TSharedPtr<FDMXPatchToolItem> ItemToAdd)
```

AST · строки 349–356

```
351 Объявляет — const FText LibraryName = FText::FromString(ItemToAdd->SoftDMXLibrary.GetAssetName());
353 Возвращает SNew(STextBlock) .Text(LibraryName)
```

<a id="sym-868674"></a>

## UE::DMX::SDMXPatchTool::OnLibrarySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 358 · function

```
void UE::DMX::SDMXPatchTool::OnLibrarySelected(TSharedPtr<FDMXPatchToolItem> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 358–366

```
360 Если (DMXLibrary.Get() != SelectedItem->SoftDMXLibrary)
362   Записывает в DMXLibrary значение SelectedItem->SoftDMXLibrary.LoadSynchronous()
364   Вызывает RequestRefresh()
```

<a id="sym-868675"></a>

## UE::DMX::SDMXPatchTool::GenerateFixturePatchComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 368 · function

```
TSharedRef<SWidget> UE::DMX::SDMXPatchTool::GenerateFixturePatchComboBoxEntry(UDMXEntityFixturePatch * FixturePatchToAdd)
```

AST · строки 368–375

```
370 Объявляет — const FText FixturePatchName = FText::FromString(FixturePatchToAdd->Name);
372 Возвращает SNew(STextBlock) .Text(FixturePatchName)
```

<a id="sym-868676"></a>

## UE::DMX::SDMXPatchTool::OnFixturePatchSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 377 · function

```
void UE::DMX::SDMXPatchTool::OnFixturePatchSelected(UDMXEntityFixturePatch * SelectedFixturePatch,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание FixturePatch из SelectedFixturePatch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 377–380

```
379 Записывает в FixturePatch значение SelectedFixturePatch
```

<a id="sym-868677"></a>

## UE::DMX::SDMXPatchTool::OnAssetAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 382 · function

```
void UE::DMX::SDMXPatchTool::OnAssetAddedOrRemoved(const FAssetData & AssetData)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает RequestRefresh()
```

<a id="sym-868678"></a>

## UE::DMX::SDMXPatchTool::OnEntitiesAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.cpp, строка 387 · function

```
void UE::DMX::SDMXPatchTool::OnEntitiesAddedOrRemoved(UDMXLibrary * ChangedDMXLibrary,TArray<UDMXEntity * > Entities)
```

Передаёт управление RequestRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает RequestRefresh()
```

<a id="sym-868679"></a>

## UE::DMX::SDMXPatchTool::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 30 · function

```
UE::DMX::SDMXPatchTool::SLATE_BEGIN_ARGS(SDMXPatchTool)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-868680"></a>

## UE::DMX::SDMXPatchTool::SDMXPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 35 · prototype

```
SLATE_END_ARGS () UE::DMX::SDMXPatchTool::SDMXPatchTool()
```

Реализация для этой записи пока не установлена.

<a id="sym-868681"></a>

## UE::DMX::SDMXPatchTool::~SDMXPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 36 · prototype

```
UE::DMX::SDMXPatchTool::~SDMXPatchTool()
```

[Разбор связанной реализации](symbols-0869.md#sym-868661)

<a id="sym-868682"></a>

## UE::DMX::SDMXPatchTool::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 39 · prototype

```
void UE::DMX::SDMXPatchTool::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868662)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-868683"></a>

## UE::DMX::SDMXPatchTool::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 43 · prototype

```
void UE::DMX::SDMXPatchTool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0869.md#sym-868663)

Комментарий исходника

```
~Begin FGCObject interface
```

<a id="sym-868684"></a>

## UE::DMX::SDMXPatchTool::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 44 · prototype

```
FString UE::DMX::SDMXPatchTool::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868664)

<a id="sym-868685"></a>

## UE::DMX::SDMXPatchTool::RequestRefresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 48 · prototype

```
void UE::DMX::SDMXPatchTool::RequestRefresh()
```

[Разбор связанной реализации](symbols-0869.md#sym-868665)

Комментарий исходника

```
Refreshes the widget on the next tick
```

<a id="sym-868686"></a>

## UE::DMX::SDMXPatchTool::Refresh

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 51 · prototype

```
void UE::DMX::SDMXPatchTool::Refresh()
```

[Разбор связанной реализации](symbols-0869.md#sym-868666)

Комментарий исходника

```
Refreshes the widget
```

<a id="sym-868687"></a>

## UE::DMX::SDMXPatchTool::OnAddressIncrementalClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 54 · prototype

```
FReply UE::DMX::SDMXPatchTool::OnAddressIncrementalClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868670)

Комментарий исходника

```
Called when the Address Incremental Button was clicked
```

<a id="sym-868688"></a>

## UE::DMX::SDMXPatchTool::OnAddressSameClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 57 · prototype

```
FReply UE::DMX::SDMXPatchTool::OnAddressSameClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868671)

Комментарий исходника

```
Called when the Address Same Button was clicked
```

<a id="sym-868689"></a>

## UE::DMX::SDMXPatchTool::OnAddressAndRenameClicked

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 60 · prototype

```
FReply UE::DMX::SDMXPatchTool::OnAddressAndRenameClicked()
```

[Разбор связанной реализации](symbols-0869.md#sym-868672)

Комментарий исходника

```
Called when the Address And Rename Button was clicked
```

<a id="sym-868690"></a>

## UE::DMX::SDMXPatchTool::GenerateLibraryComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 63 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPatchTool::GenerateLibraryComboBoxEntry(TSharedPtr<FDMXPatchToolItem> LibraryToAdd)
```

[Разбор связанной реализации](symbols-0869.md#sym-868673)

Комментарий исходника

```
Generates an entry in the library combo box
```

<a id="sym-868691"></a>

## UE::DMX::SDMXPatchTool::OnLibrarySelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 66 · prototype

```
void UE::DMX::SDMXPatchTool::OnLibrarySelected(TSharedPtr<FDMXPatchToolItem> SelectedLibrary,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868674)

Комментарий исходника

```
Called when a dmx library was slected
```

<a id="sym-868692"></a>

## UE::DMX::SDMXPatchTool::GenerateFixturePatchComboBoxEntry

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 72 · prototype

```
TSharedRef<SWidget> UE::DMX::SDMXPatchTool::GenerateFixturePatchComboBoxEntry(UDMXEntityFixturePatch * FixturePatchToAdd)
```

[Разбор связанной реализации](symbols-0869.md#sym-868675)

Комментарий исходника

```
Generates an entry in the library combo box
```

<a id="sym-868693"></a>

## UE::DMX::SDMXPatchTool::OnFixturePatchSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 75 · prototype

```
void UE::DMX::SDMXPatchTool::OnFixturePatchSelected(UDMXEntityFixturePatch * SelectedFixturePatch,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868676)

Комментарий исходника

```
Called when a fixture patch was slected
```

<a id="sym-868694"></a>

## UE::DMX::SDMXPatchTool::OnAssetAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 78 · prototype

```
void UE::DMX::SDMXPatchTool::OnAssetAddedOrRemoved(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-0869.md#sym-868677)

Комментарий исходника

```
Called when an asset was added or removed
```

<a id="sym-868695"></a>

## UE::DMX::SDMXPatchTool::OnEntitiesAddedOrRemoved

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/PatchTool/SDMXPatchTool.h, строка 81 · prototype

```
void UE::DMX::SDMXPatchTool::OnEntitiesAddedOrRemoved(UDMXLibrary * Library,TArray<UDMXEntity * > Entities)
```

[Разбор связанной реализации](symbols-0869.md#sym-868678)

Комментарий исходника

```
Called when the library was edited
```

<a id="sym-868696"></a>

## SAssetPickerButton::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 36 · function

```
void SAssetPickerButton::Construct(const FArguments & InArgs)
```

AST · строки 36–108

```
38 Записывает в CurrentAssetValue значение InArgs._CurrentAssetValue
39 Записывает в OnParentIsHovered значение InArgs._OnParentIsHovered
40 Записывает в OnAssetSelected значение InArgs._OnAssetSelected
42 Записывает в AssetClass значение InArgs._AssetClass
43 Записывает в AllowedClasses значение InArgs._AllowedClasses
44 Записывает в DisallowedClasses значение InArgs._DisallowedClasses
46 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(2,0) .MaxWidth(100.0f) [ SAssignNew(AssetPickerAnchor, SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor( this, &SAssetPickerButton::OnGetComboForeground) .ContentPadding( FMargin(2,2,2,1) ) .ButtonColorAndOpacity( this, &SAssetPickerButton::OnGetWidgetBackground ) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .ColorAndOpacity( this, &SAssetPickerButton::OnGetComboForeground ) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .Text( this, &SAssetPickerButton::OnGetComboTextValue ) .ToolTipText( this, &SAssetPickerButton::GetObjectToolTip ) ] .OnGetMenuContent(this, &SAssetPickerButton::GenerateAssetPicker) ] // Use button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SAssignNew(UseButton, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SAssetPickerButton::OnGetWidgetBackground ) .OnClicked(this, &SAssetPickerButton::OnClickUse) .ContentPadding(1.f) .ToolTipText(LOCTEXT("UseSelectionTooltip", "Use asset browser selection")) [ SNew(SImage) .ColorAndOpacity( this, &SAssetPickerButton::OnGetWidgetForeground ) .Image( FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft")) ) ] ] // Browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SAssignNew(BrowseButton, SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ButtonColorAndOpacity( this, &SAssetPickerButton::OnGetWidgetBackground ) .OnClicked(this, &SAssetPickerButton::OnClickBrowse) .ContentPadding(0) .ToolTipText(LOCTEXT("BrowseTooltip", "Browse")) [ SNew(SImage) .ColorAndOpacity( this, &SAssetPickerButton::OnGetWidgetForeground ) .Image( FAppStyle::GetBrush(TEXT("Icons.Search")) ) ] ] ]
```

<a id="sym-868697"></a>

## SAssetPickerButton::GetObjectToolTip

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 110 · function

```
FText SAssetPickerButton::GetObjectToolTip() const
```

AST · строки 110–123

```
112 Объявляет — const FAssetData& CurrentAssetData = GetAssetData();
113 Объявляет — FText Value;
114 Если (CurrentAssetData.IsValid())
116   Записывает в Value значение FText::FromString(CurrentAssetData.GetFullName())
118 Иначе
120   Записывает в Value значение FText::GetEmpty()
122 Возвращает Value
```

<a id="sym-868698"></a>

## SAssetPickerButton::OnClickUse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 125 · function

```
FReply SAssetPickerButton::OnClickUse()
```

AST · строки 125–139

```
127 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
129 Если (AssetClass != nullptr)
131   Объявляет — UObject* SelectedObject = GEditor->GetSelectedObjects()->GetTop(AssetClass.Get());
132   Если (SelectedObject != nullptr && OnAssetSelected.IsBound())
134     Вызывает OnAssetSelected.Execute(FAssetData(SelectedObject, true))
138 Возвращает FReply::Handled()
```

<a id="sym-868699"></a>

## SAssetPickerButton::OnClickBrowse

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 141 · function

```
FReply SAssetPickerButton::OnClickBrowse()
```

AST · строки 141–152

```
143 Объявляет — const FAssetData& AssetData = GetAssetData();
144 Если (AssetData.IsValid())
146   Объявляет — TArray<FAssetData> Objects;
147   Вызывает Objects.Add(AssetData)
149   Вызывает GEditor->SyncBrowserToObjects(Objects)
151 Возвращает FReply::Handled()
```

<a id="sym-868700"></a>

## SAssetPickerButton::GenerateAssetPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 154 · function

```
TSharedRef<SWidget> SAssetPickerButton::GenerateAssetPicker()
```

AST · строки 154–193

```
157 Объявляет — UClass* AllowedClass = AssetClass != nullptr ? AssetClass.Get() : UObject::StaticClass();
159 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
161 Объявляет — FAssetPickerConfig AssetPickerConfig;
162 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(AllowedClass->GetClassPathName())
163 Записывает в AssetPickerConfig.bAllowNullSelection значение true
164 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
165 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SAssetPickerButton::OnAssetSelectedFromPicker)
166 Записывает в AssetPickerConfig.OnAssetEnterPressed значение FOnAssetEnterPressed::CreateSP(this, &SAssetPickerButton::OnAssetEnterPressedInPicker)
167 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
168 Записывает в AssetPickerConfig.bAllowDragging значение false
170 Если (AllowedClasses.Num() > 0)
173   Вызывает AssetPickerConfig.Filter.ClassPaths.Empty()
174   Записывает в AssetPickerConfig.Filter.ClassPaths значение AllowedClasses
177 Если (DisallowedClasses.Num() > 0)
179   Вызывает AssetPickerConfig.Filter.RecursiveClassPathsExclusionSet.Append(DisallowedClasses)
182 Возвращает SNew(SBox) .HeightOverride(300) .WidthOverride(300) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-868701"></a>

## SAssetPickerButton::OnAssetSelectedFromPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 195 · function

```
void SAssetPickerButton::OnAssetSelectedFromPicker(const struct FAssetData & AssetData)
```

AST · строки 195–209

```
197 Объявляет — const FAssetData& CurrentAssetData = GetAssetData();
198 Если (CurrentAssetData != AssetData)
200   Вызывает OnAssetSelected.Execute(AssetData)
202   Вызывает AssetPickerAnchor->SetIsOpen(false)
204   Если (OnAssetSelected.IsBound())
206     Вызывает OnAssetSelected.Execute(AssetData)
```

<a id="sym-868702"></a>

## SAssetPickerButton::OnAssetEnterPressedInPicker

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 211 · function

```
void SAssetPickerButton::OnAssetEnterPressedInPicker(const TArray<FAssetData> & InSelectedAssets)
```

AST · строки 211–217

```
213 Если (InSelectedAssets.Num() > 0)
215   Вызывает OnAssetSelectedFromPicker(InSelectedAssets[0])
```

<a id="sym-868703"></a>

## SAssetPickerButton::GetDefaultComboText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 219 · function

```
FText SAssetPickerButton::GetDefaultComboText() const
```

Возвращает результат LOCTEXT с аргументами "DefaultComboText", "Select Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает LOCTEXT("DefaultComboText", "Select Asset")
```

<a id="sym-868704"></a>

## SAssetPickerButton::OnGetComboTextValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 224 · function

```
FText SAssetPickerButton::OnGetComboTextValue() const
```

AST · строки 224–240

```
226 Объявляет — FText Value = GetDefaultComboText();
228 Объявляет — const FAssetData& CurrentAssetData = GetAssetData();
230 Если (UField* Field = Cast<UField>(CurrentAssetValue.Get().Get()))
232   Записывает в Value значение Field->GetDisplayNameText()
234 Иначе
234   Если (CurrentAssetData.IsValid())
236     Записывает в Value значение FText::FromString(CurrentAssetData.AssetName.ToString())
239 Возвращает Value
```

<a id="sym-868705"></a>

## SAssetPickerButton::GetIsParentHovered

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 242 · function

```
bool SAssetPickerButton::GetIsParentHovered() const
```

AST · строки 242–249

```
244 Если (OnParentIsHovered.IsBound())
246   Возвращает OnParentIsHovered.Execute()
248 Возвращает false
```

<a id="sym-868706"></a>

## SAssetPickerButton::OnGetComboForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 251 · function

```
FSlateColor SAssetPickerButton::OnGetComboForeground() const
```

AST · строки 251–255

```
253 Объявляет — float Alpha = IsHovered() || GetIsParentHovered() ? AssetPickerButtonDefs::ActiveComboAlpha : AssetPickerButtonDefs::InActiveComboAlpha;
254 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-868707"></a>

## SAssetPickerButton::OnGetWidgetForeground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 257 · function

```
FSlateColor SAssetPickerButton::OnGetWidgetForeground() const
```

AST · строки 257–261

```
259 Объявляет — float Alpha = IsHovered() || GetIsParentHovered() ? AssetPickerButtonDefs::ActivePinForegroundAlpha : AssetPickerButtonDefs::InactivePinForegroundAlpha;
260 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-868708"></a>

## SAssetPickerButton::OnGetWidgetBackground

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 263 · function

```
FSlateColor SAssetPickerButton::OnGetWidgetBackground() const
```

AST · строки 263–267

```
265 Объявляет — float Alpha = IsHovered() || GetIsParentHovered() ? AssetPickerButtonDefs::ActivePinBackgroundAlpha : AssetPickerButtonDefs::InactivePinBackgroundAlpha;
266 Возвращает FSlateColor(FLinearColor(1.f, 1.f, 1.f, Alpha))
```

<a id="sym-868709"></a>

## SAssetPickerButton::GetAssetData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SAssetPickerButton.cpp, строка 269 · function

```
const FAssetData & SAssetPickerButton::GetAssetData() const
```

Границы Ctags · строки 269–288

```
271 Если (UObject* Object = CurrentAssetValue.Get().Get())
273   Если (FSoftObjectPath(Object) != CachedAssetData.GetSoftObjectPath())
276     Записывает в CachedAssetData значение FAssetData(Object, true)
279 Иначе
281   Если (CachedAssetData.IsValid())
283     Записывает в CachedAssetData значение FAssetData()
287 Возвращает CachedAssetData
```

<a id="sym-868710"></a>

## SDMXChannel::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 25 · function

```
void SDMXChannel::Construct(const FArguments & InArgs)
```

AST · строки 25–114

```
27 Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
28 Вызывает SetCanTick(false)
30 Записывает в ChannelID значение InArgs._ChannelID
31 Записывает в Value значение InArgs._Value
32 Записывает в NewValueFreshness значение 0.0f
34 Объявляет — constexpr float PaddingInfo = 3.0f;
37 Записывает в ChannelIDTextBlock значение SNew(STextBlock) .Text(GetChannelIDText()) .ColorAndOpacity(InArgs._ChannelIDTextColor) .MinDesiredWidth(24.0f) .Justification(ETextJustify::Center) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
45 Записывает в ChannelValueTextBlock значение SNew(STextBlock) .Text(GetValueText()) .ColorAndOpacity(InArgs._ValueTextColor) .MinDesiredWidth(24.0f) .Justification(ETextJustify::Center) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
54 Объявляет — TSharedPtr<STextBlock> UpperWidget;
55 Объявляет — TSharedPtr<STextBlock> LowerWidget;
57 Если (!InArgs._bShowChannelIDBottom)
59   Записывает в UpperWidget значение ChannelIDTextBlock
60   Записывает в LowerWidget значение ChannelValueTextBlock
62 Иначе
64   Записывает в UpperWidget значение ChannelValueTextBlock
65   Записывает в LowerWidget значение ChannelIDTextBlock
68 Операция — ChildSlot [ SNew(SBox) .WidthOverride(36.f) .HeightOverride(36.f) [ SNew(SOverlay) // Background color image + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(BarColorBorder, SImage) .Image(FDMXEditorStyle::Get().GetBrush(TEXT("DMXEditor.WhiteBrush"))) .ColorAndOpacity(GetBackgroundColor()) ] // Info + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(PaddingInfo) [ SNew(SVerticalBox) // ID Label + SVerticalBox::Slot() .FillHeight(0.5f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ UpperWidget.ToSharedRef() ] // Value Label + SVerticalBox::Slot() .FillHeight(0.5f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ LowerWidget.ToSharedRef() ] ] ] ]
```

<a id="sym-868711"></a>

## SDMXChannel::SetChannelID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 116 · function

```
void SDMXChannel::SetChannelID(uint32 NewChannelID)
```

Выполняет присваивание ChannelID из NewChannelID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в ChannelID значение NewChannelID
```

<a id="sym-868712"></a>

## SDMXChannel::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 121 · function

```
void SDMXChannel::SetValue(uint8 NewValue)
```

AST · строки 121–141

```
123 Вызывает check(ChannelValueTextBlock.IsValid())
126 Если (NewValue != Value)
128   Записывает в Value значение NewValue
130   Вызывает ChannelValueTextBlock->SetText(GetValueText())
133   Если (!AnimationTimerHandle.IsValid())
135     Записывает в AnimationTimerHandle значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDMXChannel::UpdateValueChangedAnim))
139   Записывает в NewValueFreshness значение 1.0f
```

<a id="sym-868713"></a>

## SDMXChannel::UpdateValueChangedAnim

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 143 · function

```
EActiveTimerReturnType SDMXChannel::UpdateValueChangedAnim(double InCurrentTime,float InDeltaTime)
```

AST · строки 143–159

```
145 Записывает в NewValueFreshness значение FMath::Max(NewValueFreshness - InDeltaTime / NewValueChangedAnimDuration, 0.0f)
147 Вызывает BarColorBorder->SetColorAndOpacity(GetBackgroundColor())
150 Если (NewValueFreshness <= 0.0f)
152   Объявляет — TSharedPtr<FActiveTimerHandle> PinnedTimerHandle = AnimationTimerHandle.Pin();
153   Если (PinnedTimerHandle.IsValid())
155     Вызывает UnRegisterActiveTimer(PinnedTimerHandle.ToSharedRef())
158 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-868714"></a>

## SDMXChannel::GetChannelIDText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 161 · function

```
FText SDMXChannel::GetChannelIDText() const
```

Возвращает результат FText::AsNumber с аргументами ChannelID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FText::AsNumber(ChannelID)
```

<a id="sym-868715"></a>

## SDMXChannel::GetValueText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 166 · function

```
FText SDMXChannel::GetValueText() const
```

Возвращает результат FText::AsNumber с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FText::AsNumber(Value)
```

<a id="sym-868716"></a>

## SDMXChannel::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.cpp, строка 171 · function

```
FSlateColor SDMXChannel::GetBackgroundColor() const
```

AST · строки 171–195

```
173 Объявляет — const float CurrentPercent = static_cast<float>(Value) / static_cast<float>(DMX_MAX_CHANNEL_VALUE);
176 Если (CurrentPercent <= 0.0f)
178   Возвращает FLinearColor(0, 0, 0, 0)
182 Объявляет — static const float NormalIntensity = 0.3f;
183 Объявляет — static const float FreshValueIntensity = 0.7f;
185 Объявляет — const float ValueFreshnessIntensity = FMath::Lerp(NormalIntensity, FreshValueIntensity, NewValueFreshness * NewValueFreshness);
188 Объявляет — static const FVector LowValueColor = FVector(0, 0.045f, 0.15f);
189 Объявляет — static const FVector HighValueColor = FVector(0, 0.3f, 1.0f);
190 Объявляет — const FVector ColorFromChannelValue = FMath::Lerp(LowValueColor, HighValueColor, CurrentPercent);
193 Объявляет — FVector Result = ColorFromChannelValue * ValueFreshnessIntensity;
194 Возвращает FSlateColor(FLinearColor(Result.X, Result.Y, Result.Z))
```

<a id="sym-868717"></a>

## SDMXChannel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 27 · function

```
SDMXChannel::SLATE_BEGIN_ARGS(SDMXChannel)
```

AST · строки 27–33

```
28 Инициализирует — : _ChannelID(0) , _Value(0) , _bShowChannelIDBottom(false) , _ChannelIDTextColor(FLinearColor::White.CopyWithNewOpacity(.6f)) , _ValueTextColor(FLinearColor::White.CopyWithNewOpacity(.9f))
33 Пустое тело функции.
```

<a id="sym-868718"></a>

## SDMXChannel::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 36 · prototype

```
SDMXChannel::SLATE_ARGUMENT(uint32,ChannelID)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The channel ID this widget represents
```

<a id="sym-868719"></a>

## SDMXChannel::SetChannelID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 56 · prototype

```
void SDMXChannel::SetChannelID(uint32 NewChannelID)
```

[Разбор связанной реализации](symbols-0869.md#sym-868711)

Комментарий исходника

```
Sets the channel ID this widget represents
```

<a id="sym-868720"></a>

## SDMXChannel::GetChannelID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 59 · function

```
uint32 SDMXChannel::GetChannelID() const
```

AST · строки 59–62

```
61 Возвращает ChannelID
```

<a id="sym-868721"></a>

## SDMXChannel::SetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 65 · prototype

```
void SDMXChannel::SetValue(uint8 NewValue)
```

[Разбор связанной реализации](symbols-0869.md#sym-868712)

Комментарий исходника

```
Sets the current value from the channel
```

<a id="sym-868722"></a>

## SDMXChannel::GetValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 68 · function

```
uint8 SDMXChannel::GetValue() const
```

AST · строки 68–71

```
70 Возвращает Value
```

<a id="sym-868723"></a>

## SDMXChannel::UpdateValueChangedAnim

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 77 · prototype

```
EActiveTimerReturnType SDMXChannel::UpdateValueChangedAnim(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868713)

Комментарий исходника

```
Updates the variable that controls the color animation progress for the Value Bar.
This is called by a timer.
```

<a id="sym-868724"></a>

## SDMXChannel::GetChannelIDText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 103 · prototype

```
FText SDMXChannel::GetChannelIDText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868714)

Комментарий исходника

```
Returns the channel ID in Text form to display it in the UI
```

<a id="sym-868725"></a>

## SDMXChannel::GetValueText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 106 · prototype

```
FText SDMXChannel::GetValueText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868715)

Комментарий исходника

```
Returns the channel value in Text form to display it in the UI
```

<a id="sym-868726"></a>

## SDMXChannel::GetBackgroundColor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXChannel.h, строка 109 · prototype

```
FSlateColor SDMXChannel::GetBackgroundColor() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868716)

Комментарий исходника

```
Returns the fill color for the ValueBar
```

<a id="sym-868727"></a>

## SDMXEntityEditor::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 17 · function

```
SDMXEntityEditor::SLATE_BEGIN_ARGS(SDMXEntityEditor)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-868728"></a>

## SDMXEntityEditor::SLATE_END_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 20 · function

```
SDMXEntityEditor::SLATE_END_ARGS()
```

Границы Ctags · строки 20–24

```
24 Пустое тело функции.
```

<a id="sym-868729"></a>

## SDMXEntityEditor::RequestRenameOnNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 30 · prototype

```
void SDMXEntityEditor::RequestRenameOnNewEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectionType)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868730"></a>

## SDMXEntityEditor::SelectEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 33 · prototype

```
void SDMXEntityEditor::SelectEntity(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType=ESelectInfo::Type::Direct)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868731"></a>

## SDMXEntityEditor::SelectEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 36 · prototype

```
void SDMXEntityEditor::SelectEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type SelectionType=ESelectInfo::Type::Direct)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868732"></a>

## SDMXEntityEditor::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityEditor.h, строка 39 · prototype

```
TArray<UDMXEntity * > SDMXEntityEditor::GetSelectedEntities() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868733"></a>

## SDMXEntityTreeViewBase::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 20 · function

```
void SDMXEntityTreeViewBase::Construct(const FArguments & InArgs)
```

AST · строки 20–124

```
23 Записывает в DMXEditor значение InArgs._DMXEditor
26 Записывает в CommandList значение MakeShared<FUICommandList>()
27 Вызывает CommandList->MapAction(FGenericCommands::Get().Cut, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnCutSelectedNodes), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanCutNodes)) )
31 Вызывает CommandList->MapAction(FGenericCommands::Get().Copy, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnCopySelectedNodes), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanCopyNodes)) )
35 Вызывает CommandList->MapAction(FGenericCommands::Get().Paste, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnPasteNodes), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanPasteNodes)) )
39 Вызывает CommandList->MapAction(FGenericCommands::Get().Duplicate, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnDuplicateNodes), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanDuplicateNodes)) )
43 Вызывает CommandList->MapAction(FGenericCommands::Get().Delete, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnDeleteNodes), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanDeleteNodes)) )
47 Вызывает CommandList->MapAction(FGenericCommands::Get().Rename, FUIAction(FExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::OnRenameNode), FCanExecuteAction::CreateSP(this, &SDMXEntityTreeViewBase::CanRenameNode)) )
52 Вызывает GEditor->RegisterForUndo(this)
54 Объявляет — TSharedPtr<SBorder> HeaderBox = SNew(SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("DetailsView.CategoryTop")) .BorderBackgroundColor(FLinearColor(0.6f, 0.6f, 0.6f, 1.0f)) [ SNew(SHorizontalBox) // [+ Add New] button + SHorizontalBox::Slot() .Padding(3.0f) .AutoWidth() .HAlign(HAlign_Left) [ GenerateAddNewEntityButton() ] // Filter box + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .Padding(3.0f) [ SAssignNew(FilterBox, SSearchBox) .HintText(LOCTEXT("SearchEntitiesHint", "Search entities")) .OnTextChanged(this, &SDMXEntityTreeViewBase::OnFilterTextChanged) ] ];
85 Записывает в RootNode значение MakeShared<FDMXEntityTreeRootNode>()
86 Записывает в EntitiesTreeWidget значение SNew(STreeView<TSharedPtr<FDMXEntityTreeNodeBase>>) .TreeItemsSource(&RootNode->GetChildren()) .SelectionMode(ESelectionMode::Multi) .OnGenerateRow(this, &SDMXEntityTreeViewBase::OnGenerateRow) .OnGetChildren(this, &SDMXEntityTreeViewBase::OnGetChildren) .OnExpansionChanged(this, &SDMXEntityTreeViewBase::OnExpansionChanged) .OnSelectionChanged(this, &SDMXEntityTreeViewBase::OnSelectionChanged) .OnContextMenuOpening(this, &SDMXEntityTreeViewBase::OnContextMenuOpen) .HighlightParentNodesForSelection(false)
96 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0) .AutoHeight() .HAlign(HAlign_Fill) [ HeaderBox.ToSharedRef() ] + SVerticalBox::Slot() .Padding(0) [ SNew(SBorder) .Padding(2.0f) .BorderImage(FAppStyle::GetBrush("SCSEditor.TreePanel")) [ EntitiesTreeWidget.ToSharedRef() ] ] ]
120 Вызывает UpdateTree()
123 Записывает в OnActiveTabChangedDelegateHandle значение FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SDMXEntityTreeViewBase::OnActiveTabChanged))
```

<a id="sym-868734"></a>

## SDMXEntityTreeViewBase::~SDMXEntityTreeViewBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 126 · function

```
SDMXEntityTreeViewBase::~SDMXEntityTreeViewBase()
```

AST · строки 126–130

```
128 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Unsubscribe(OnActiveTabChangedDelegateHandle)
129 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-868735"></a>

## SDMXEntityTreeViewBase::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 132 · function

```
void SDMXEntityTreeViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 132–162

```
134 Если (RefreshTreeViewState != EDMXRefreshTreeViewState::NoRefreshRequested)
136   Объявляет — const bool bRegenerateNodes = RefreshTreeViewState == EDMXRefreshTreeViewState::RegenerateNodes;
137   Вызывает UpdateTreeInternal(bRegenerateNodes)
139   Записывает в RefreshTreeViewState значение EDMXRefreshTreeViewState::NoRefreshRequested
142 Если (PendingSelection.Num() > 0)
145   Вызывает FilterBox->SetText(FText::GetEmpty())
147   Вызывает EntitiesTreeWidget->ClearSelection()
148   Вызывает EntitiesTreeWidget->SetItemSelection(PendingSelection, true, ESelectInfo::OnMouseClick)
150   Вызывает PendingSelection.Reset()
153 Если (PendingExpandItemMap.Num() > 0)
155   Перебор — for (const TTuple<TSharedRef<FDMXEntityTreeNodeBase>, bool>& NodeToExpansionStatePair : PendingExpandItemMap)
157     Вызывает EntitiesTreeWidget->SetItemExpansion(NodeToExpansionStatePair.Key, NodeToExpansionStatePair.Value)
160   Вызывает PendingExpandItemMap.Reset()
```

<a id="sym-868736"></a>

## SDMXEntityTreeViewBase::UpdateTreeInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 164 · function

```
void SDMXEntityTreeViewBase::UpdateTreeInternal(bool bRegenerateTreeNodes)
```

AST · строки 164–201

```
167 Если (DMXEditor.IsValid() && EntitiesTreeWidget.IsValid())
169   Если (bRegenerateTreeNodes)
172     Объявляет — TSet<TSharedPtr<FDMXEntityTreeNodeBase>> CollapsedTreeNodes;
173     Вызывает GetCollapsedNodes(CollapsedTreeNodes)
176     Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SelectedTreeNodes = EntitiesTreeWidget->GetSelectedItems();
178     Вызывает RootNode->ClearChildren()
179     Вызывает RebuildNodes(RootNode)
182     Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> CollapsedTreeNodeArray = CollapsedTreeNodes.Array();
183     Цикл — for (int32 i = 0; i < CollapsedTreeNodeArray.Num(); ++i)
186       Объявляет — TSharedPtr<FDMXEntityTreeNodeBase> NodeToExpandPtr = FindNodeByName(CollapsedTreeNodeArray[i]->GetDisplayNameText());
187       Если (NodeToExpandPtr.IsValid())
189         Вызывает EntitiesTreeWidget->SetItemExpansion(NodeToExpandPtr, false)
191       Иначе
193         Вызывает EntitiesTreeWidget->SetItemExpansion(NodeToExpandPtr, true)
199   Вызывает EntitiesTreeWidget->RequestTreeRefresh()
```

<a id="sym-868737"></a>

## SDMXEntityTreeViewBase::UpdateTree

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 203 · function

```
void SDMXEntityTreeViewBase::UpdateTree(bool bRegenerateTreeNodes)
```

AST · строки 203–213

```
205 Если (bRegenerateTreeNodes)
207   Записывает в RefreshTreeViewState значение EDMXRefreshTreeViewState::RegenerateNodes
209 Иначе
211   Записывает в RefreshTreeViewState значение EDMXRefreshTreeViewState::UpdateNodes
```

<a id="sym-868738"></a>

## SDMXEntityTreeViewBase::GetEntityNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 215 · function

```
TArray<TSharedPtr<FDMXEntityTreeEntityNode>> SDMXEntityTreeViewBase::GetEntityNodes(TSharedPtr<FDMXEntityTreeNodeBase> ParentNode) const
```

AST · строки 215–235

```
217 Объявляет — TArray<TSharedPtr<FDMXEntityTreeEntityNode>> Result;
219 Записывает в ParentNode значение ParentNode.IsValid() ? ParentNode : GetRootNode()
220 Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Child : ParentNode->GetChildren())
222   Если (Child.IsValid())
224     Если (Child->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode)
226       Вызывает Result.Add(StaticCastSharedPtr<FDMXEntityTreeEntityNode>(Child))
230     Вызывает Result.Append(GetEntityNodes(Child))
234 Возвращает Result
```

<a id="sym-868739"></a>

## SDMXEntityTreeViewBase::FindCategoryNodeOfEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 237 · function

```
TSharedPtr<FDMXEntityTreeCategoryNode> SDMXEntityTreeViewBase::FindCategoryNodeOfEntity(UDMXEntity * Entity) const
```

AST · строки 237–251

```
239 Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = FindNodeByEntity(Entity);
240 Если (EntityNode.IsValid())
242   Объявляет — TSharedPtr<FDMXEntityTreeNodeBase> CategoryNode = EntityNode->GetParent().Pin();
243   Если (CategoryNode.IsValid())
245     Вызывает check(CategoryNode->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::CategoryNode)
246     Возвращает StaticCastSharedPtr<FDMXEntityTreeCategoryNode>(CategoryNode)
250 Возвращает nullptr
```

<a id="sym-868740"></a>

## SDMXEntityTreeViewBase::FindNodeByEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 253 · function

```
TSharedPtr<FDMXEntityTreeEntityNode> SDMXEntityTreeViewBase::FindNodeByEntity(const UDMXEntity * Entity,TSharedPtr<FDMXEntityTreeNodeBase> StartNode) const
```

AST · строки 253–285

```
255 Если (Entity)
258   Если (!StartNode.IsValid())
260     Записывает в StartNode значение RootNode
264   Если (StartNode.IsValid() && StartNode->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode)
266     Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(StartNode);
267     Если (EntityNode->GetEntity() == Entity)
269       Возвращает EntityNode
274   Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& ChildNode : StartNode->GetChildren())
276     Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = FindNodeByEntity(Entity, ChildNode);
277     Если (EntityNode.IsValid())
279       Возвращает EntityNode
284 Возвращает nullptr
```

<a id="sym-868741"></a>

## SDMXEntityTreeViewBase::FindNodeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 287 · function

```
TSharedPtr<FDMXEntityTreeNodeBase> SDMXEntityTreeViewBase::FindNodeByName(const FText & InName,TSharedPtr<FDMXEntityTreeNodeBase> StartNode) const
```

AST · строки 287–319

```
289 Если (!InName.IsEmpty())
292   Если (!StartNode.IsValid())
294     Записывает в StartNode значение RootNode
298   Если (StartNode.IsValid())
301     Если (StartNode->GetDisplayNameText().CompareTo(InName) == 0)
303       Возвращает StartNode
308   Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& ChildNode : StartNode->GetChildren())
310     Объявляет — TSharedPtr<FDMXEntityTreeNodeBase> Node = FindNodeByName(InName, ChildNode);
311     Если (Node.IsValid())
313       Возвращает Node
318 Возвращает nullptr
```

<a id="sym-868742"></a>

## SDMXEntityTreeViewBase::SelectItemByNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 321 · function

```
void SDMXEntityTreeViewBase::SelectItemByNode(const TSharedRef<FDMXEntityTreeNodeBase> & Node,ESelectInfo::Type SelectInfo)
```

AST · строки 321–324

```
323 Записывает в PendingSelection значение { Node }
```

<a id="sym-868743"></a>

## SDMXEntityTreeViewBase::SelectItemByEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 326 · function

```
void SDMXEntityTreeViewBase::SelectItemByEntity(const UDMXEntity * Entity,ESelectInfo::Type SelectInfo)
```

AST · строки 326–341

```
329 Если (!Entity)
331   Вызывает EntitiesTreeWidget->ClearSelection()
333 Иначе
335   Объявляет — const TSharedPtr<FDMXEntityTreeNodeBase>& ItemNode = FindNodeByEntity(Entity);
336   Если (ItemNode.IsValid())
338     Записывает в PendingSelection значение { ItemNode }
```

<a id="sym-868744"></a>

## SDMXEntityTreeViewBase::SelectItemsByEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 343 · function

```
void SDMXEntityTreeViewBase::SelectItemsByEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type SelectInfo)
```

AST · строки 343–363

```
346 Если (InEntities.Num() == 0)
348   Вызывает EntitiesTreeWidget->ClearSelection()
350 Иначе
352   Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SelectedNodes;
353   Перебор — for (UDMXEntity* Entity : InEntities)
355     Если (TSharedPtr<FDMXEntityTreeNodeBase> EntityNode = FindNodeByEntity(Entity))
357       Объявляет — const TSharedPtr<FDMXEntityTreeNodeBase>& ItemNode = FindNodeByEntity(Entity);
358       Вызывает SelectedNodes.Add(EntityNode)
361   Записывает в PendingSelection значение SelectedNodes
```

<a id="sym-868745"></a>

## SDMXEntityTreeViewBase::SelectItemByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 365 · function

```
void SDMXEntityTreeViewBase::SelectItemByName(const FString & ItemName,ESelectInfo::Type SelectInfo)
```

AST · строки 365–380

```
368 Если (ItemName.IsEmpty())
370   Вызывает EntitiesTreeWidget->ClearSelection()
372 Иначе
374   Объявляет — const TSharedPtr<FDMXEntityTreeNodeBase>& ItemNode = FindNodeByName(FText::FromString(ItemName));
375   Если (ItemNode.IsValid())
377     Записывает в PendingSelection значение { ItemNode }
```

<a id="sym-868746"></a>

## SDMXEntityTreeViewBase::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 382 · function

```
TArray<UDMXEntity * > SDMXEntityTreeViewBase::GetSelectedEntities() const
```

AST · строки 382–400

```
384 Объявляет — TArray<UDMXEntity*> SelectedEntities;
386 Если (EntitiesTreeWidget.IsValid())
388   Объявляет — const TArray<TSharedPtr<FDMXEntityTreeNodeBase>>& SelectedItems = EntitiesTreeWidget->GetSelectedItems();
389   Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Node : SelectedItems)
391     Если (Node.IsValid() && Node->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode)
393       Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(Node);
394       Вызывает SelectedEntities.Add(EntityNode->GetEntity())
399 Возвращает SelectedEntities
```

<a id="sym-868747"></a>

## SDMXEntityTreeViewBase::IsNodeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 403 · function

```
bool SDMXEntityTreeViewBase::IsNodeSelected(const TSharedPtr<FDMXEntityTreeNodeBase> & Node) const
```

Возвращает результат EntitiesTreeWidget->IsItemSelected с аргументами Node. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает EntitiesTreeWidget->IsItemSelected(Node)
```

<a id="sym-868748"></a>

## SDMXEntityTreeViewBase::GetSelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 408 · function

```
TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SDMXEntityTreeViewBase::GetSelectedNodes() const
```

Возвращает результат EntitiesTreeWidget->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает EntitiesTreeWidget->GetSelectedItems()
```

<a id="sym-868749"></a>

## SDMXEntityTreeViewBase::GetNumExpandedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 413 · function

```
int32 SDMXEntityTreeViewBase::GetNumExpandedNodes() const
```

AST · строки 413–419

```
415 Объявляет — TSet<TSharedPtr<FDMXEntityTreeNodeBase>> ExpandedTreeNodes;
416 Вызывает EntitiesTreeWidget->GetExpandedItems(ExpandedTreeNodes)
418 Возвращает ExpandedTreeNodes.Num()
```

<a id="sym-868750"></a>

## SDMXEntityTreeViewBase::SetNodeExpansion

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 421 · function

```
void SDMXEntityTreeViewBase::SetNodeExpansion(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bExpandItem)
```

AST · строки 421–427

```
423 Если (Node.IsValid())
425   Вызывает PendingExpandItemMap.Add(Node.ToSharedRef(), bExpandItem)
```

<a id="sym-868751"></a>

## SDMXEntityTreeViewBase::RequestScrollIntoView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 429 · function

```
void SDMXEntityTreeViewBase::RequestScrollIntoView(TSharedPtr<FDMXEntityTreeNodeBase> Node)
```

Передаёт управление EntitiesTreeWidget->RequestScrollIntoView с аргументами Node. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает EntitiesTreeWidget->RequestScrollIntoView(Node)
```

<a id="sym-868752"></a>

## SDMXEntityTreeViewBase::GetFilterText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 435 · function

```
FText SDMXEntityTreeViewBase::GetFilterText() const
```

Возвращает результат FilterBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FilterBox->GetText()
```

<a id="sym-868753"></a>

## SDMXEntityTreeViewBase::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 440 · function

```
UDMXLibrary * SDMXEntityTreeViewBase::GetDMXLibrary() const
```

AST · строки 440–451

```
442 Если (DMXEditor.IsValid())
444   Объявляет — TSharedPtr<FDMXEditor> PinnedEditor(DMXEditor.Pin());
445   Если (PinnedEditor.IsValid())
447     Возвращает PinnedEditor->GetDMXLibrary()
450 Возвращает nullptr
```

<a id="sym-868754"></a>

## SDMXEntityTreeViewBase::OnEntitiesDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 453 · function

```
FReply SDMXEntityTreeViewBase::OnEntitiesDragged(TSharedPtr<FDMXEntityTreeNodeBase> Node,const FPointerEvent & MouseEvent)
```

AST · строки 453–481

```
455 Если (Node.IsValid() && Node->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode)
457   Объявляет — TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SelectedItems = EntitiesTreeWidget->GetSelectedItems();
458   Объявляет — TArray<TWeakObjectPtr<UDMXEntity>> DraggedEntities;
460   Перебор — for (TSharedPtr<FDMXEntityTreeNodeBase> SelectedItem : SelectedItems)
462     Если (ensureMsgf(SelectedItem->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::EntityNode, TEXT("Unexpected non-entity node is selected")))
464       Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(SelectedItem);
465       Вызывает DraggedEntities.Add(EntityNode->GetEntity())
470   Если (DraggedEntities.Num() == 0)
472     Объявляет — TSharedPtr<FDMXEntityTreeEntityNode> EntityNode = StaticCastSharedPtr<FDMXEntityTreeEntityNode>(Node);
473     Вызывает DraggedEntities.Add(EntityNode->GetEntity())
476   Объявляет — TSharedRef<FDMXEntityDragDropOperation> DragOperation = MakeShared<FDMXEntityDragDropOperation>(GetDMXLibrary(), DraggedEntities);
477   Возвращает FReply::Handled().BeginDragDrop(DragOperation)
480 Возвращает FReply::Unhandled()
```

<a id="sym-868755"></a>

## SDMXEntityTreeViewBase::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 483 · function

```
FReply SDMXEntityTreeViewBase::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 483–491

```
485 Если (CommandList->ProcessCommandBindings(InKeyEvent))
487   Возвращает FReply::Handled()
490 Возвращает FReply::Unhandled()
```

<a id="sym-868756"></a>

## SDMXEntityTreeViewBase::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 493 · function

```
void SDMXEntityTreeViewBase::PostUndo(bool bSuccess)
```

AST · строки 493–501

```
495 Если (UDMXLibrary* Library = GetDMXLibrary())
497   Вызывает Library->Modify()
500 Вызывает UpdateTree()
```

<a id="sym-868757"></a>

## SDMXEntityTreeViewBase::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 503 · function

```
void SDMXEntityTreeViewBase::PostRedo(bool bSuccess)
```

AST · строки 503–511

```
505 Если (UDMXLibrary* Library = GetDMXLibrary())
507   Вызывает Library->Modify()
510 Вызывает UpdateTree()
```

<a id="sym-868758"></a>

## SDMXEntityTreeViewBase::OnGetChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 513 · function

```
void SDMXEntityTreeViewBase::OnGetChildren(TSharedPtr<FDMXEntityTreeNodeBase> InNode,TArray<TSharedPtr<FDMXEntityTreeNodeBase>> & OutChildren)
```

AST · строки 513–540

```
515 Если (InNode.IsValid())
517   Объявляет — const TArray<TSharedPtr<FDMXEntityTreeNodeBase>>& Children = InNode->GetChildren();
519   Если (!GetFilterText().IsEmpty())
521     Вызывает OutChildren.Reserve(Children.Num())
523     Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Child : Children)
525       Если (!Child->IsFlaggedForFiltration())
527         Вызывает OutChildren.Add(Child)
531   Иначе
533     Записывает в OutChildren значение Children
536 Иначе
538   Вызывает OutChildren.Empty()
```

<a id="sym-868759"></a>

## SDMXEntityTreeViewBase::OnExpansionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 542 · function

```
void SDMXEntityTreeViewBase::OnExpansionChanged(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bInExpansionState)
```

AST · строки 542–549

```
545 Если (Node.IsValid() && GetFilterText().IsEmpty())
547   Вызывает Node->SetExpansionState(bInExpansionState)
```

<a id="sym-868760"></a>

## SDMXEntityTreeViewBase::RefreshFilteredState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 551 · function

```
bool SDMXEntityTreeViewBase::RefreshFilteredState(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bRecursive)
```

AST · строки 551–587

```
553 Объявляет — FString FilterText = FText::TrimPrecedingAndTrailing(GetFilterText()).ToString();
554 Объявляет — TArray<FString> FilterTerms;
555 Вызывает FilterText.ParseIntoArray(FilterTerms, TEXT(" "), /*CullEmpty =*/true)
557 Операция — struct RefreshFilteredState_Inner { static void RefreshFilteredState(TSharedPtr<FDMXEntityTreeNodeBase> InNode, const TArray<FString>& InFilterTerms, bool bInRecursive) { if (bInRecursive) { for (TSharedPtr<FDMXEntityTreeNodeBase> Child : InNode->GetChildren()) { RefreshFilteredState(Child, InFilterTerms, bInRecursive); } } FString DisplayStr = InNode->GetDisplayNameString(); bool bIsFilteredOut = false; for (const FString& FilterTerm : InFilterTerms) { if (!DisplayStr.Contains(FilterTerm)) { bIsFilteredOut = true; } } // if we're not recursing, then assume this is for a new node and we need to update the parent // otherwise, assume the parent was hit as part of the recursion InNode->UpdateCachedFilterState(!bIsFilteredOut, /*bUpdateParent =*/!bInRecursive); } }
585 Вызывает RefreshFilteredState_Inner::RefreshFilteredState(Node, FilterTerms, bRecursive)
586 Возвращает Node->IsFlaggedForFiltration()
```

<a id="sym-868761"></a>

## SDMXEntityTreeViewBase::RefreshFilteredState::RefreshFilteredState_Inner::RefreshFilteredState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 559 · function

```
void SDMXEntityTreeViewBase::RefreshFilteredState::RefreshFilteredState_Inner::RefreshFilteredState(TSharedPtr<FDMXEntityTreeNodeBase> InNode,const TArray<FString> & InFilterTerms,bool bInRecursive)
```

AST · строки 559–582

```
561 Если (bInRecursive)
563   Перебор — for (TSharedPtr<FDMXEntityTreeNodeBase> Child : InNode->GetChildren())
565     Вызывает RefreshFilteredState(Child, InFilterTerms, bInRecursive)
569 Объявляет — FString DisplayStr = InNode->GetDisplayNameString();
571 Объявляет — bool bIsFilteredOut = false;
572 Перебор — for (const FString& FilterTerm : InFilterTerms)
574   Если (!DisplayStr.Contains(FilterTerm))
576     Записывает в bIsFilteredOut значение true
581 Вызывает InNode->UpdateCachedFilterState(!bIsFilteredOut, /*bUpdateParent =*/!bInRecursive)
```

<a id="sym-868762"></a>

## SDMXEntityTreeViewBase::OnFilterTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 589 · function

```
void SDMXEntityTreeViewBase::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 589–601

```
591 Перебор — for (TSharedPtr<FDMXEntityTreeNodeBase> Node : RootNode->GetChildren())
593   Вызывает RefreshFilteredState(Node, true)
597 Вызывает EntitiesTreeWidget->ClearSelection()
599 Объявляет — constexpr bool bRegenerateTreeNodes = false;
600 Вызывает UpdateTree(bRegenerateTreeNodes)
```

<a id="sym-868763"></a>

## SDMXEntityTreeViewBase::GetCollapsedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 603 · function

```
void SDMXEntityTreeViewBase::GetCollapsedNodes(TSet<TSharedPtr<FDMXEntityTreeNodeBase>> & OutCollapsedNodes,TSharedPtr<FDMXEntityTreeNodeBase> InParentNodePtr) const
```

AST · строки 603–624

```
605 Если (!InParentNodePtr.IsValid())
607   Записывает в InParentNodePtr значение RootNode
610 Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Node : InParentNodePtr->GetChildren())
612   Если (Node->GetChildren().Num() > 0)
614     Если (!EntitiesTreeWidget->IsItemExpanded(Node))
616       Вызывает OutCollapsedNodes.Add(Node)
618     Иначе
620       Вызывает GetCollapsedNodes(OutCollapsedNodes, Node)
```

<a id="sym-868764"></a>

## SDMXEntityTreeViewBase::OnActiveTabChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 626 · function

```
void SDMXEntityTreeViewBase::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 626–632

```
628 Если (IsInTab(NewlyActivated))
630   Вызывает UpdateTree()
```

<a id="sym-868765"></a>

## SDMXEntityTreeViewBase::IsInTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.cpp, строка 634 · function

```
bool SDMXEntityTreeViewBase::IsInTab(TSharedPtr<SDockTab> InDockTab) const
```

AST · строки 634–660

```
639 Если (InDockTab.IsValid())
642   Объявляет — TSharedPtr<SWidget> TabContent = InDockTab->GetContent();
644   Объявляет — TSharedPtr<SWidget> CurrentParent = GetParentWidget();
646   Цикл с условием — while (CurrentParent.IsValid())
648     Если (CurrentParent == TabContent)
650       Возвращает true
652     Записывает в CurrentParent значение CurrentParent->GetParentWidget()
656   Возвращает false
659 Возвращает false
```

<a id="sym-868766"></a>

## SDMXEntityTreeViewBase::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 31 · prototype

```
SDMXEntityTreeViewBase::DECLARE_DELEGATE_OneParam(FDMXOnSelectionChanged,const TArray<UDMXEntity * > &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FDMXOnSelectionChanged,const TArray<UDMXEntity * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-868767"></a>

## SDMXEntityTreeViewBase::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 33 · function

```
SDMXEntityTreeViewBase::SLATE_BEGIN_ARGS(SDMXEntityTreeViewBase)
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-868768"></a>

## SDMXEntityTreeViewBase::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 36 · prototype

```
SDMXEntityTreeViewBase::SLATE_ARGUMENT(TWeakPtr<FDMXEditor>,DMXEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The DMX Editor that owns this widget
```

<a id="sym-868769"></a>

## SDMXEntityTreeViewBase::~SDMXEntityTreeViewBase

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 44 · prototype

```
SDMXEntityTreeViewBase::~SDMXEntityTreeViewBase()
```

[Разбор связанной реализации](symbols-0869.md#sym-868734)

Комментарий исходника

```
Destructor
```

<a id="sym-868770"></a>

## SDMXEntityTreeViewBase::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 48 · prototype

```
void SDMXEntityTreeViewBase::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868735)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868771"></a>

## SDMXEntityTreeViewBase::UpdateTreeInternal

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 52 · prototype

```
void SDMXEntityTreeViewBase::UpdateTreeInternal(bool bRegenerateTreeNodes=true)
```

[Разбор связанной реализации](symbols-0869.md#sym-868736)

Комментарий исходника

```
Internally refreshes the the tree widget, actually carrying out the update
```

<a id="sym-868772"></a>

## SDMXEntityTreeViewBase::UpdateTree

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 56 · prototype

```
void SDMXEntityTreeViewBase::UpdateTree(bool bRegenerateTreeNodes=true)
```

[Разбор связанной реализации](symbols-0869.md#sym-868737)

Комментарий исходника

```
Updates the Tree Widget
```

<a id="sym-868773"></a>

## SDMXEntityTreeViewBase::GetOrCreateCategoryNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 64 · function

```
TSharedRef<FDMXEntityTreeCategoryNode> SDMXEntityTreeViewBase::GetOrCreateCategoryNode(const FDMXEntityTreeCategoryNode::ECategoryType InCategoryType,const FText InCategoryName,ValueType Value,TSharedPtr<FDMXEntityTreeNodeBase> InParentNode=nullptr,const FText & InToolTip=FText::GetEmpty ())
```

AST · строки 64–97

```
66 Перебор — for (const TSharedPtr<FDMXEntityTreeNodeBase>& Node : InParentNode.IsValid() ? InParentNode->GetChildren() : RootNode->GetChildren())
68   Если (Node.IsValid() && Node->GetNodeType() == FDMXEntityTreeNodeBase::ENodeType::CategoryNode)
70     Объявляет — TSharedPtr<FDMXEntityTreeCategoryNode> ExistingCategoryNode = StaticCastSharedPtr<FDMXEntityTreeCategoryNode>(Node);
71     Если (ExistingCategoryNode->GetCategoryType() == InCategoryType && ExistingCategoryNode->GetDisplayNameText().CompareTo(InCategoryName) == 0)
73       Возвращает ExistingCategoryNode.ToSharedRef()
79 Объявляет — TSharedRef<FDMXEntityTreeCategoryNode> NewNode = MakeShared<FDMXEntityTreeCategoryNode>(InCategoryType, InCategoryName, Value, InToolTip);
80 Если (InParentNode.IsValid())
82   Вызывает InParentNode->AddChild(NewNode)
84 Иначе
86   Вызывает RootNode->AddChild(NewNode)
89 Объявляет — constexpr bool bRefreshFilteredStateRecursive = false;
90 Вызывает RefreshFilteredState(NewNode, bRefreshFilteredStateRecursive)
92 Объявляет — constexpr bool bExpandItem = false;
93 Вызывает EntitiesTreeWidget->SetItemExpansion(NewNode, bExpandItem)
94 Вызывает NewNode->SetExpansionState(bExpandItem)
96 Возвращает NewNode
```

<a id="sym-868774"></a>

## SDMXEntityTreeViewBase::GetEntityNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 100 · prototype

```
TArray<TSharedPtr<FDMXEntityTreeEntityNode>> SDMXEntityTreeViewBase::GetEntityNodes(TSharedPtr<FDMXEntityTreeNodeBase> ParentNode=nullptr) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868738)

Комментарий исходника

```
Returns the Entity Nodes in the Tree
```

<a id="sym-868775"></a>

## SDMXEntityTreeViewBase::FindCategoryNodeOfEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 103 · prototype

```
TSharedPtr<FDMXEntityTreeCategoryNode> SDMXEntityTreeViewBase::FindCategoryNodeOfEntity(UDMXEntity * Entity) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868739)

Комментарий исходника

```
Returns the category node of the entity, or null if is not in the list
```

<a id="sym-868776"></a>

## SDMXEntityTreeViewBase::FindNodeByEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 106 · prototype

```
TSharedPtr<FDMXEntityTreeEntityNode> SDMXEntityTreeViewBase::FindNodeByEntity(const UDMXEntity * Entity,TSharedPtr<FDMXEntityTreeNodeBase> StartNode=nullptr) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868740)

Комментарий исходника

```
Helper method to recursively find a tree node for the given DMX Entity starting at the given tree node
```

<a id="sym-868777"></a>

## SDMXEntityTreeViewBase::FindNodeByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 109 · prototype

```
TSharedPtr<FDMXEntityTreeNodeBase> SDMXEntityTreeViewBase::FindNodeByName(const FText & Name,TSharedPtr<FDMXEntityTreeNodeBase> StartNode=nullptr) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868741)

Комментарий исходника

```
Helper method to recursively find a tree node with the given name starting at the given tree node
```

<a id="sym-868778"></a>

## SDMXEntityTreeViewBase::SelectItemByNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 112 · prototype

```
void SDMXEntityTreeViewBase::SelectItemByNode(const TSharedRef<FDMXEntityTreeNodeBase> & Node,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868742)

Комментарий исходника

```
Selects an item
```

<a id="sym-868779"></a>

## SDMXEntityTreeViewBase::SelectItemByEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 115 · prototype

```
void SDMXEntityTreeViewBase::SelectItemByEntity(const UDMXEntity * InEntity,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868743)

Комментарий исходника

```
Selects an item by Entity
```

<a id="sym-868780"></a>

## SDMXEntityTreeViewBase::SelectItemsByEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 118 · prototype

```
void SDMXEntityTreeViewBase::SelectItemsByEntities(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868744)

Комментарий исходника

```
Selects items by an Array of Entites
```

<a id="sym-868781"></a>

## SDMXEntityTreeViewBase::SelectItemByName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 121 · prototype

```
void SDMXEntityTreeViewBase::SelectItemByName(const FString & ItemName,ESelectInfo::Type SelectInfo=ESelectInfo::Direct)
```

[Разбор связанной реализации](symbols-0869.md#sym-868745)

Комментарий исходника

```
Selects an item by name
```

<a id="sym-868782"></a>

## SDMXEntityTreeViewBase::GetSelectedEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 124 · prototype

```
TArray<UDMXEntity * > SDMXEntityTreeViewBase::GetSelectedEntities() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868746)

Комментарий исходника

```
Get only the valid selected entities
```

<a id="sym-868783"></a>

## SDMXEntityTreeViewBase::IsNodeSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 127 · prototype

```
bool SDMXEntityTreeViewBase::IsNodeSelected(const TSharedPtr<FDMXEntityTreeNodeBase> & Node) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868747)

Комментарий исходника

```
Returns true if the node is selected
```

<a id="sym-868784"></a>

## SDMXEntityTreeViewBase::GetSelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 130 · prototype

```
TArray<TSharedPtr<FDMXEntityTreeNodeBase>> SDMXEntityTreeViewBase::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868748)

Комментарий исходника

```
Returns the selcted nodes
```

<a id="sym-868785"></a>

## SDMXEntityTreeViewBase::GetNumExpandedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 133 · prototype

```
int32 SDMXEntityTreeViewBase::GetNumExpandedNodes() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868749)

Комментарий исходника

```
Returns the number of expanded nodes
```

<a id="sym-868786"></a>

## SDMXEntityTreeViewBase::SetNodeExpansion

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 136 · prototype

```
void SDMXEntityTreeViewBase::SetNodeExpansion(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bExpandItem)
```

[Разбор связанной реализации](symbols-0869.md#sym-868750)

Комментарий исходника

```
Sets the node to be expaned or collapsed
```

<a id="sym-868787"></a>

## SDMXEntityTreeViewBase::RequestScrollIntoView

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 139 · prototype

```
void SDMXEntityTreeViewBase::RequestScrollIntoView(TSharedPtr<FDMXEntityTreeNodeBase> Node)
```

[Разбор связанной реализации](symbols-0869.md#sym-868751)

Комментарий исходника

```
Requests to scroll the node into view
```

<a id="sym-868788"></a>

## SDMXEntityTreeViewBase::GetFilterText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 142 · prototype

```
FText SDMXEntityTreeViewBase::GetFilterText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868752)

Комментарий исходника

```
Gets current filter from the FilterBox
```

<a id="sym-868789"></a>

## SDMXEntityTreeViewBase::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 145 · prototype

```
UDMXLibrary * SDMXEntityTreeViewBase::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868753)

Комментарий исходника

```
Gets the DMX Library object being edited
```

<a id="sym-868790"></a>

## SDMXEntityTreeViewBase::GetRootNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 148 · function

```
const TSharedPtr<FDMXEntityTreeRootNode> & SDMXEntityTreeViewBase::GetRootNode() const
```

Границы Ctags · строки 148–148

```
148 Возвращает RootNode
```

<a id="sym-868791"></a>

## SDMXEntityTreeViewBase::OnEntitiesDragged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 151 · prototype

```
FReply SDMXEntityTreeViewBase::OnEntitiesDragged(TSharedPtr<FDMXEntityTreeNodeBase> InNodePtr,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868754)

Комментарий исходника

```
Handler for when an entity from the list is dragged
```

<a id="sym-868792"></a>

## SDMXEntityTreeViewBase::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 155 · prototype

```
FReply SDMXEntityTreeViewBase::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868755)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-868793"></a>

## SDMXEntityTreeViewBase::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 159 · prototype

```
void SDMXEntityTreeViewBase::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0869.md#sym-868756)

Комментарий исходника

```
~ Begin FEditorUndoClient Interface
```

<a id="sym-868794"></a>

## SDMXEntityTreeViewBase::PostRedo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 160 · prototype

```
void SDMXEntityTreeViewBase::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0869.md#sym-868757)

<a id="sym-868795"></a>

## SDMXEntityTreeViewBase::GenerateAddNewEntityButton

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 164 · prototype

```
TSharedRef<SWidget> SDMXEntityTreeViewBase::GenerateAddNewEntityButton()
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868796"></a>

## SDMXEntityTreeViewBase::RebuildNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 167 · prototype

```
void SDMXEntityTreeViewBase::RebuildNodes(const TSharedPtr<FDMXEntityTreeRootNode> & RootNode)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868797"></a>

## SDMXEntityTreeViewBase::OnGenerateRow

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 170 · prototype

```
TSharedRef<ITableRow> SDMXEntityTreeViewBase::OnGenerateRow(TSharedPtr<FDMXEntityTreeNodeBase> Node,const TSharedRef<STableViewBase> & OwnerTable)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868798"></a>

## SDMXEntityTreeViewBase::OnGetChildren

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 173 · prototype

```
void SDMXEntityTreeViewBase::OnGetChildren(TSharedPtr<FDMXEntityTreeNodeBase> InNode,TArray<TSharedPtr<FDMXEntityTreeNodeBase>> & OutChildren)
```

[Разбор связанной реализации](symbols-0869.md#sym-868758)

Комментарий исходника

```
Gets the children of specified Node
```

<a id="sym-868799"></a>

## SDMXEntityTreeViewBase::OnExpansionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 176 · prototype

```
void SDMXEntityTreeViewBase::OnExpansionChanged(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-0869.md#sym-868759)

Комментарий исходника

```
Called when the expansion of a Node changed
```

<a id="sym-868800"></a>

## SDMXEntityTreeViewBase::OnContextMenuOpen

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 179 · prototype

```
TSharedPtr<SWidget> SDMXEntityTreeViewBase::OnContextMenuOpen()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868801"></a>

## SDMXEntityTreeViewBase::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 182 · prototype

```
void SDMXEntityTreeViewBase::OnSelectionChanged(TSharedPtr<FDMXEntityTreeNodeBase> InSelectedNodePtr,ESelectInfo::Type SelectInfo)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868802"></a>

## SDMXEntityTreeViewBase::OnCutSelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 185 · prototype

```
void SDMXEntityTreeViewBase::OnCutSelectedNodes()
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868803"></a>

## SDMXEntityTreeViewBase::CanCutNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 186 · prototype

```
bool SDMXEntityTreeViewBase::CanCutNodes() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868804"></a>

## SDMXEntityTreeViewBase::OnCopySelectedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 189 · prototype

```
void SDMXEntityTreeViewBase::OnCopySelectedNodes()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868805"></a>

## SDMXEntityTreeViewBase::CanCopyNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 190 · prototype

```
bool SDMXEntityTreeViewBase::CanCopyNodes() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868806"></a>

## SDMXEntityTreeViewBase::OnPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 193 · prototype

```
void SDMXEntityTreeViewBase::OnPasteNodes()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868807"></a>

## SDMXEntityTreeViewBase::CanPasteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 194 · prototype

```
bool SDMXEntityTreeViewBase::CanPasteNodes() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868808"></a>

## SDMXEntityTreeViewBase::CanDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 197 · prototype

```
bool SDMXEntityTreeViewBase::CanDuplicateNodes() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868809"></a>

## SDMXEntityTreeViewBase::OnDuplicateNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 198 · prototype

```
void SDMXEntityTreeViewBase::OnDuplicateNodes()
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868810"></a>

## SDMXEntityTreeViewBase::OnDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 201 · prototype

```
void SDMXEntityTreeViewBase::OnDeleteNodes()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868811"></a>

## SDMXEntityTreeViewBase::CanDeleteNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 202 · prototype

```
bool SDMXEntityTreeViewBase::CanDeleteNodes() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868812"></a>

## SDMXEntityTreeViewBase::OnRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 205 · prototype

```
void SDMXEntityTreeViewBase::OnRenameNode()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868813"></a>

## SDMXEntityTreeViewBase::CanRenameNode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 206 · prototype

```
bool SDMXEntityTreeViewBase::CanRenameNode() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-868814"></a>

## SDMXEntityTreeViewBase::RefreshFilteredState

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 213 · prototype

```
bool SDMXEntityTreeViewBase::RefreshFilteredState(TSharedPtr<FDMXEntityTreeNodeBase> Node,bool bRecursive)
```

[Разбор связанной реализации](symbols-0869.md#sym-868760)

Комментарий исходника

```
Compares the filter bar's text with the item's component name. Use
bRecursive to refresh the state of child nodes as well. Returns true if
the node is set to be filtered out
```

<a id="sym-868815"></a>

## SDMXEntityTreeViewBase::OnFilterTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 235 · prototype

```
void SDMXEntityTreeViewBase::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0869.md#sym-868762)

Комментарий исходника

```
Callback when the filter is changed, forces the action tree(s) to filter
```

<a id="sym-868816"></a>

## SDMXEntityTreeViewBase::GetCollapsedNodes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 238 · prototype

```
void SDMXEntityTreeViewBase::GetCollapsedNodes(TSet<TSharedPtr<FDMXEntityTreeNodeBase>> & OutCollapsedNodes,TSharedPtr<FDMXEntityTreeNodeBase> InParentNode=nullptr) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868763)

Комментарий исходника

```
Returns the set of expandable nodes that are currently collapsed in the UI
```

<a id="sym-868817"></a>

## SDMXEntityTreeViewBase::OnActiveTabChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 241 · prototype

```
void SDMXEntityTreeViewBase::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-0869.md#sym-868764)

Комментарий исходника

```
Called when the active tab in the editor changes
```

<a id="sym-868818"></a>

## SDMXEntityTreeViewBase::IsInTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXEntityTreeViewBase.h, строка 244 · prototype

```
bool SDMXEntityTreeViewBase::IsInTab(TSharedPtr<SDockTab> InDockTab) const
```

[Разбор связанной реализации](symbols-0869.md#sym-868765)

Комментарий исходника

```
Searches this widget's parents to see if it's a child of InDockTab
```

<a id="sym-868819"></a>

## UE::DMX::SDMXGDTFOptionWindow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 19 · function

```
void UE::DMX::SDMXGDTFOptionWindow::Construct(const FArguments & InArgs)
```

AST · строки 19–167

```
21 Вызывает check(InArgs._ImportUI)
23 Записывает в ImportUI значение InArgs._ImportUI
24 Записывает в WidgetWindow значение InArgs._WidgetWindow
26 Объявляет — TSharedPtr<SBox> ImportTypeDisplay;
27 Объявляет — TSharedPtr<SHorizontalBox> HeaderButtons;
28 Объявляет — TSharedPtr<SBox> InspectorBox;
30 Операция — this->ChildSlot [ SNew(SBox) .MaxDesiredHeight(InArgs._MaxWindowHeight) .MaxDesiredWidth(InArgs._MaxWindowWidth) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(ImportTypeDisplay, SBox) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.LabelFont")) .Text(LOCTEXT("Import_CurrentFileTitle", "Current Asset: ")) ] + SHorizontalBox::Slot() .Padding(5.f, 0.f, 0.f, 0.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("CurveEd.InfoFont")) .Text(InArgs._FullPath) .ToolTipText(InArgs._FullPath) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2.f) [ SAssignNew(InspectorBox, SBox) .MaxDesiredHeight(650.0f) .WidthOverride(400.0f) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(2.f) [ SNew(SUniformGridPanel) .SlotPadding(2.f) + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("OptionWindow_ImportAll", "Import All")) .ToolTipText(LOCTEXT("OptionWindow_ImportAll_ToolTip", "Import all files with these same settings")) .OnClicked(this, &SDMXGDTFOptionWindow::OnImportAll) ] + SUniformGridPanel::Slot(2, 0) [ SAssignNew(ImportButton, SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("OptionWindow_Import", "Import")) .OnClicked(this, &SDMXGDTFOptionWindow::OnImport) ] + SUniformGridPanel::Slot(3, 0) [ SNew(SButton) .HAlign(HAlign_Center) .Text(LOCTEXT("OptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("OptionWindow_Cancel_ToolTip", "Cancels importing this file")) .OnClicked(this, &SDMXGDTFOptionWindow::OnCancel) ] ] ] ]
121 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
122 Объявляет — FDetailsViewArgs DetailsViewArgs;
123 Записывает в DetailsViewArgs.bAllowSearch значение false
124 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
125 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
127 Вызывает InspectorBox->SetContent(DetailsView->AsShared())
129 Вызывает ImportTypeDisplay->SetContent( SNew(SBorder) .Padding(FMargin(3)) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SDMXGDTFOptionWindow::GetImportTypeDisplayText) ] + SHorizontalBox::Slot() [ SNew(SBox) .HAlign(HAlign_Right) [ SAssignNew(HeaderButtons, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.f, 0.f)) [ SNew(SButton) .Text(LOCTEXT("OptionWindow_ResetOptions", "Reset to Default")) .OnClicked(this, &SDMXGDTFOptionWindow::OnResetToDefaultClick) ] ] ] ] )
163 Если (UDMXGDTFImportUI* ImportUIPtr = ImportUI.Get())
165   Вызывает DetailsView->SetObject(ImportUIPtr)
```

<a id="sym-868820"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 169 · function

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnImport()
```

AST · строки 169–177

```
171 Записывает в bShouldImport значение true
172 Если (WidgetWindow.IsValid())
174   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
176 Возвращает FReply::Handled()
```

<a id="sym-868821"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnImportAll

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 179 · function

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnImportAll()
```

AST · строки 179–183

```
181 Записывает в bShouldImportAll значение true
182 Возвращает OnImport()
```

<a id="sym-868822"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnCancel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 185 · function

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnCancel()
```

AST · строки 185–194

```
187 Записывает в bShouldImport значение false
188 Записывает в bShouldImportAll значение false
189 Если (WidgetWindow.IsValid())
191   Вызывает WidgetWindow.Pin()->RequestDestroyWindow()
193 Возвращает FReply::Handled()
```

<a id="sym-868823"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 196 · function

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 196–204

```
198 Если (InKeyEvent.GetKey() == EKeys::Escape)
200   Возвращает OnCancel()
203 Возвращает FReply::Unhandled()
```

<a id="sym-868824"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnResetToDefaultClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 206 · function

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnResetToDefaultClick() const
```

AST · строки 206–215

```
208 Если (UDMXGDTFImportUI* ImportUIPtr = ImportUI.Get())
210   Вызывает ImportUIPtr->ResetToDefault()
212   Вызывает DetailsView->SetObject(ImportUIPtr, true)
214 Возвращает FReply::Handled()
```

<a id="sym-868825"></a>

## UE::DMX::SDMXGDTFOptionWindow::GetImportTypeDisplayText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.cpp, строка 217 · function

```
FText UE::DMX::SDMXGDTFOptionWindow::GetImportTypeDisplayText() const
```

AST · строки 217–220

```
219 Возвращает FText::FromString(TEXT("Import GDTF"))
```

<a id="sym-868826"></a>

## UE::DMX::SDMXGDTFOptionWindow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 22 · function

```
UE::DMX::SDMXGDTFOptionWindow::SLATE_BEGIN_ARGS(SDMXGDTFOptionWindow)
```

AST · строки 22–28

```
23 Инициализирует — : _ImportUI(nullptr) , _WidgetWindow() , _FullPath() , _MaxWindowHeight(0.0f) , _MaxWindowWidth(0.0f)
28 Пустое тело функции.
```

<a id="sym-868827"></a>

## UE::DMX::SDMXGDTFOptionWindow::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 39 · prototype

```
void UE::DMX::SDMXGDTFOptionWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0869.md#sym-868819)

<a id="sym-868828"></a>

## UE::DMX::SDMXGDTFOptionWindow::ShouldImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 41 · function

```
bool UE::DMX::SDMXGDTFOptionWindow::ShouldImport() const
```

AST · строки 41–41

```
41 Возвращает bShouldImport
```

<a id="sym-868829"></a>

## UE::DMX::SDMXGDTFOptionWindow::ShouldImportAll

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 43 · function

```
bool UE::DMX::SDMXGDTFOptionWindow::ShouldImportAll() const
```

AST · строки 43–43

```
43 Возвращает bShouldImportAll
```

<a id="sym-868830"></a>

## UE::DMX::SDMXGDTFOptionWindow::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 47 · function

```
bool UE::DMX::SDMXGDTFOptionWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-868831"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 48 · prototype

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868823)

<a id="sym-868832"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnImport

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 51 · prototype

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnImport()
```

[Разбор связанной реализации](symbols-0869.md#sym-868820)

<a id="sym-868833"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnImportAll

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 52 · prototype

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnImportAll()
```

[Разбор связанной реализации](symbols-0869.md#sym-868821)

<a id="sym-868834"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnCancel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 53 · prototype

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnCancel()
```

[Разбор связанной реализации](symbols-0869.md#sym-868822)

<a id="sym-868835"></a>

## UE::DMX::SDMXGDTFOptionWindow::OnResetToDefaultClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 54 · prototype

```
FReply UE::DMX::SDMXGDTFOptionWindow::OnResetToDefaultClick() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868824)

<a id="sym-868836"></a>

## UE::DMX::SDMXGDTFOptionWindow::GetImportTypeDisplayText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXGDTFOptionWindow.h, строка 55 · prototype

```
FText UE::DMX::SDMXGDTFOptionWindow::GetImportTypeDisplayText() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868825)

<a id="sym-868837"></a>

## SDMXLibraryFromMVRImportOptions::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.cpp, строка 17 · function

```
void SDMXLibraryFromMVRImportOptions::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & ParentWindow,UDMXLibraryFromMVRImportOptions * DMXLibraryFromMVRImportOptions)
```

AST · строки 17–91

```
19 Если (!ensureAlwaysMsgf(DMXLibraryFromMVRImportOptions, TEXT("Invalid Options object for DMX Library from MVR Import Options widget.")))
21   Завершает вызов без значения
24 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Объявляет — FDetailsViewArgs DetailsViewArgs;
26 Записывает в DetailsViewArgs.bAllowSearch значение false
27 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
28 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
30 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UDMXLibraryFromMVRImportOptions::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(FDMXLibraryFromMVRImportOptionsDetails::MakeInstance))
32 Вызывает DetailsView->SetObject(DMXLibraryFromMVRImportOptions)
35 Записывает в DMXLibraryFromMVRImportOptions->bCancelled значение true
37 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.f) [ DetailsView ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 2.f) [ SAssignNew(ImportButton, SPrimaryButton) .Text(LOCTEXT("OptionWindow_Import", "Import")) .OnClicked_Lambda([ParentWindow, DMXLibraryFromMVRImportOptions]() { DMXLibraryFromMVRImportOptions->bCancelled = false; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoWidth() .Padding(4.f, 2.f) [ SNew(SButton) .Text(LOCTEXT("OptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("OptionWindow_Cancel_ToolTip", "Cancels importing this file")) .OnClicked_Lambda([ParentWindow]() { ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ]
90 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SDMXLibraryFromMVRImportOptions::SetFocusPostConstruct))
```

<a id="sym-868838"></a>

## SDMXLibraryFromMVRImportOptions::Construct::__anone908b4da0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.cpp, строка 65 · function

```
SDMXLibraryFromMVRImportOptions::Construct::__anone908b4da0102()
```

Лямбда AST · строки 65–69

```
64 Захват лямбды — [ParentWindow, DMXLibraryFromMVRImportOptions]
66 Записывает в DMXLibraryFromMVRImportOptions->bCancelled значение false
67 Вызывает ParentWindow->RequestDestroyWindow()
68 Возвращает FReply::Handled()
```

<a id="sym-868839"></a>

## SDMXLibraryFromMVRImportOptions::Construct::__anone908b4da0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.cpp, строка 82 · function

```
SDMXLibraryFromMVRImportOptions::Construct::__anone908b4da0202()
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [ParentWindow]
83 Вызывает ParentWindow->RequestDestroyWindow()
84 Возвращает FReply::Handled()
```

<a id="sym-868840"></a>

## SDMXLibraryFromMVRImportOptions::SetFocusPostConstruct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.cpp, строка 93 · function

```
EActiveTimerReturnType SDMXLibraryFromMVRImportOptions::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

AST · строки 93–101

```
95 Если (ImportButton.IsValid())
97   Вызывает FSlateApplication::Get().SetKeyboardFocus(ImportButton, EFocusCause::SetDirectly)
100 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-868841"></a>

## SDMXLibraryFromMVRImportOptions::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.cpp, строка 103 · function

```
FReply SDMXLibraryFromMVRImportOptions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 103–114

```
105 Если (InKeyEvent.GetKey() == EKeys::Escape)
107   Если (UDMXLibraryFromMVRImportOptions* ImportOptions = WeakImportOptions.Get())
109     Записывает в ImportOptions->bCancelled значение true
113 Возвращает FReply::Unhandled()
```

<a id="sym-868842"></a>

## SDMXLibraryFromMVRImportOptions::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.h, строка 18 · function

```
SDMXLibraryFromMVRImportOptions::SLATE_BEGIN_ARGS(SDMXLibraryFromMVRImportOptions)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-868843"></a>

## SDMXLibraryFromMVRImportOptions::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.h, строка 20 · prototype

```
SDMXLibraryFromMVRImportOptions::SLATE_ARGUMENT(FVector2D,MaxWidgetSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-868844"></a>

## SDMXLibraryFromMVRImportOptions::SupportsKeyboardFocus

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.h, строка 29 · function

```
bool SDMXLibraryFromMVRImportOptions::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-868845"></a>

## SDMXLibraryFromMVRImportOptions::OnKeyDown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.h, строка 30 · prototype

```
FReply SDMXLibraryFromMVRImportOptions::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0869.md#sym-868841)

<a id="sym-868846"></a>

## SDMXLibraryFromMVRImportOptions::SetFocusPostConstruct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXLibraryFromMVRImportOptions.h, строка 35 · prototype

```
EActiveTimerReturnType SDMXLibraryFromMVRImportOptions::SetFocusPostConstruct(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0869.md#sym-868840)

Комментарий исходника

```
Sets focus after the widget was constructed (next tick)
```

<a id="sym-868847"></a>

## UE::DMX::SDMXMVRExportOptions::~SDMXMVRExportOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.cpp, строка 14 · function

```
UE::DMX::SDMXMVRExportOptions::~SDMXMVRExportOptions()
```

AST · строки 14–18

```
16 Объявляет — UDMXMVRExportOptions* ExportOptions = GetMutableDefault<UDMXMVRExportOptions>();
17 Вызывает ExportOptions->SaveConfig()
```

<a id="sym-868848"></a>

## UE::DMX::SDMXMVRExportOptions::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.cpp, строка 20 · function

```
void UE::DMX::SDMXMVRExportOptions::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & ParentWindow)
```

AST · строки 20–87

```
23 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Объявляет — FDetailsViewArgs DetailsViewArgs;
25 Записывает в DetailsViewArgs.bAllowSearch значение false
26 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
27 Объявляет — const TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
29 Вызывает DetailsView->SetObject(GetMutableDefault<UDMXMVRExportOptions>())
31 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillHeight(1.f) [ DetailsView ] + SVerticalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(4.f, 2.f) [ SNew(SPrimaryButton) .Text(LOCTEXT("OptionWindow_Export", "Export")) .OnClicked_Lambda([ParentWindow]() { UDMXMVRExportOptions* ExportOptions = GetMutableDefault<UDMXMVRExportOptions>(); ExportOptions->bCanceled = false; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .AutoWidth() .Padding(4.f, 2.f) [ SNew(SButton) .Text(LOCTEXT("OptionWindow_Cancel", "Cancel")) .OnClicked_Lambda([ParentWindow]() { UDMXMVRExportOptions* ExportOptions = GetMutableDefault<UDMXMVRExportOptions>(); ExportOptions->bCanceled = true; ParentWindow->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ]
```

<a id="sym-868849"></a>

## UE::DMX::SDMXMVRExportOptions::Construct::__anone43f91180102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.cpp, строка 59 · function

```
UE::DMX::SDMXMVRExportOptions::Construct::__anone43f91180102()
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [ParentWindow]
60 Объявляет — UDMXMVRExportOptions* ExportOptions = GetMutableDefault<UDMXMVRExportOptions>();
61 Записывает в ExportOptions->bCanceled значение false
63 Вызывает ParentWindow->RequestDestroyWindow()
64 Возвращает FReply::Handled()
```

<a id="sym-868850"></a>

## UE::DMX::SDMXMVRExportOptions::Construct::__anone43f91180202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.cpp, строка 77 · function

```
UE::DMX::SDMXMVRExportOptions::Construct::__anone43f91180202()
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [ParentWindow]
78 Объявляет — UDMXMVRExportOptions* ExportOptions = GetMutableDefault<UDMXMVRExportOptions>();
79 Записывает в ExportOptions->bCanceled значение true
81 Вызывает ParentWindow->RequestDestroyWindow()
82 Возвращает FReply::Handled()
```

<a id="sym-868851"></a>

## UE::DMX::SDMXMVRExportOptions::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.h, строка 14 · function

```
UE::DMX::SDMXMVRExportOptions::SLATE_BEGIN_ARGS(SDMXMVRExportOptions)
```

AST · строки 14–15

```
15 Пустое тело функции.
```

<a id="sym-868852"></a>

## UE::DMX::SDMXMVRExportOptions::~SDMXMVRExportOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.h, строка 19 · prototype

```
SLATE_END_ARGS () UE::DMX::SDMXMVRExportOptions::~SDMXMVRExportOptions()
```

Реализация для этой записи пока не установлена.

<a id="sym-868853"></a>

## UE::DMX::SDMXMVRExportOptions::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXMVRExportOptions.h, строка 22 · prototype

```
void UE::DMX::SDMXMVRExportOptions::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & ParentWindow)
```

[Разбор связанной реализации](symbols-0869.md#sym-868848)

Комментарий исходника

```
Constructs the widget
```

<a id="sym-868854"></a>

## SDMXNamedTypeRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 28 · function

```
SDMXNamedTypeRow::SLATE_BEGIN_ARGS(SDMXNamedTypeRow)
```

AST · строки 28–29

```
29 Пустое тело функции.
```

<a id="sym-868855"></a>

## SDMXNamedTypeRow::SLATE_ARGUMENT

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 31 · function

```
SDMXNamedTypeRow::SLATE_ARGUMENT(FText,NameEmptyError)
```

Границы Ctags с фрагментами · строки 31–76

```
40 Фрагмент с неоднозначным синтаксисом — STableRow<TSharedPtr<NamedType>>::Construct(typename STableRow<TSharedPtr<NamedType>>::FArguments(), OwnerTable)
40 Операция — ;
42 Вызывает check(InItem.IsValid())
44 Записывает в Item значение StaticCastSharedPtr<IDMXNamedType>(InItem)
46 Записывает в NameEmptyError значение InArgs._NameEmptyError
47 Записывает в NameDuplicateError значение InArgs._NameDuplicateError
49 Объявляет — FString Name;
50 Вызывает Item->GetName(Name)
52 Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .FillWidth(1) [ SAssignNew(InlineEditableTextBlock, SInlineEditableTextBlock) .Text(FText::FromString(Name)) .Font(FCoreStyle::GetDefaultFontStyle("Regular", 10)) .IsReadOnly(false) .OnVerifyTextChanged(this, &SDMXNamedTypeRow::OnVerifyTextChanged) .OnTextCommitted(this, &SDMXNamedTypeRow::OnTextCommitted) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(3, 0) [ SAssignNew(ErrorTextWidget, SPopupErrorText) ] ]
75 Вызывает ErrorTextWidget->SetError(FText::GetEmpty())
```

<a id="sym-868856"></a>

## SDMXNamedTypeRow::GetItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 79 · function

```
TSharedPtr<NamedType> SDMXNamedTypeRow::GetItem() const
```

AST · строки 79–79

```
79 Возвращает StaticCastSharedPtr<NamedType>(Item)
```

<a id="sym-868857"></a>

## SDMXNamedTypeRow::EnterEditingMode

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 82 · function

```
void SDMXNamedTypeRow::EnterEditingMode()
```

AST · строки 82–86

```
84 Вызывает FSlateApplication::Get().SetKeyboardFocus(InlineEditableTextBlock)
85 Вызывает InlineEditableTextBlock->EnterEditingMode()
```

<a id="sym-868858"></a>

## SDMXNamedTypeRow::Tick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 90 · function

```
void SDMXNamedTypeRow::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 90–98

```
92 Если (!InlineEditableTextBlock->IsInEditMode())
94   Объявляет — FString Name;
95   Вызывает Item->GetName(Name)
96   Вызывает InlineEditableTextBlock->SetText(FText::FromString(Name))
```

<a id="sym-868859"></a>

## SDMXNamedTypeRow::OnMouseButtonDoubleClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 100 · function

```
FReply SDMXNamedTypeRow::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 100–104

```
102 Вызывает InlineEditableTextBlock->EnterEditingMode()
103 Возвращает FReply::Handled()
```

<a id="sym-868860"></a>

## SDMXNamedTypeRow::OnVerifyTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 108 · function

```
bool SDMXNamedTypeRow::OnVerifyTextChanged(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 108–137

```
110 Если (FText::TrimPrecedingAndTrailing(InNewText).IsEmpty())
112   Вызывает ErrorTextWidget->SetError(NameEmptyError)
113   Возвращает true
116 Объявляет — FString OldName;
117 Вызывает Item->GetName(OldName)
119 Объявляет — const FString& NewName = InNewText.ToString();
121 Если (OldName == NewName)
123   Вызывает ErrorTextWidget->SetError(FText::GetEmpty())
124   Возвращает true
127 Если (Item->IsNameUnique(NewName))
129   Вызывает ErrorTextWidget->SetError(FText::GetEmpty())
131 Иначе
133   Вызывает ErrorTextWidget->SetError(NameDuplicateError)
136 Возвращает true
```

<a id="sym-868861"></a>

## SDMXNamedTypeRow::OnTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXNamedTypeRow.h, строка 140 · function

```
void SDMXNamedTypeRow::OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 140–162

```
142 Объявляет — FString OldName;
143 Вызывает Item->GetName(OldName)
145 Объявляет — const FString& NewName = InNewText.ToString();
147 Если (OldName == NewName)
149   Завершает вызов без значения
152 Объявляет — FString UniqueNewName;
153 Вызывает Item->SetName(NewName, UniqueNewName)
155 Вызывает InlineEditableTextBlock->SetText(FText::FromString(UniqueNewName))
157 Вызывает ErrorTextWidget->SetError(FText::GetEmpty())
161 Вызывает FSlateApplication::Get().ClearKeyboardFocus()
```

<a id="sym-868862"></a>

## SDMXSignalFormatSelector::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 21 · function

```
void SDMXSignalFormatSelector::Construct(const FArguments & InArgs)
```

AST · строки 21–87

```
23 Записывает в HasMultipleValues значение InArgs._HasMultipleValues
24 Записывает в OnSignalFormatSelectedDelegate значение InArgs._OnSignalFormatSelected
26 Записывает в SignalFormatsSource значение AvailableSignalFormats
29 Если (InArgs._InitialSelection != EDMXFixtureSignalFormat::E32Bit)
31   Вызывает SignalFormatsSource.RemoveAt(3)
34 Объявляет — const TSharedRef<FString>& InitialSelection = [InArgs, this]() { switch (InArgs._InitialSelection) { case EDMXFixtureSignalFormat::E8Bit: return SignalFormatsSource[0].ToSharedRef(); case EDMXFixtureSignalFormat::E16Bit: return SignalFormatsSource[1].ToSharedRef(); case EDMXFixtureSignalFormat::E24Bit: return SignalFormatsSource[2].ToSharedRef(); case EDMXFixtureSignalFormat::E32Bit: return SignalFormatsSource[3].ToSharedRef(); default: checkNoEntry(); // Unhahndled enum value return SignalFormatsSource[0].ToSharedRef(); } }();
52 Операция — ChildSlot [ SAssignNew(ComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&SignalFormatsSource) .InitiallySelectedItem(InitialSelection) .OnSelectionChanged(this, &SDMXSignalFormatSelector::OnSignalFormatSelected) .OnGenerateWidget(this, &SDMXSignalFormatSelector::GenerateComboBoxWidget) [ SAssignNew(SelectionTextBlock, STextBlock) .Text_Lambda([this, InArgs]() { if (HasMultipleValues.IsBound() && HasMultipleValues.Get()) { return LOCTEXT("HasMultipleValues", "Multiple Values"); } switch (GetSelectedSignalFormat()) { case EDMXFixtureSignalFormat::E8Bit: return FText::FromString(*SignalFormatsSource[0]); case EDMXFixtureSignalFormat::E16Bit: return FText::FromString(*SignalFormatsSource[1]); case EDMXFixtureSignalFormat::E24Bit: return FText::FromString(*SignalFormatsSource[2]); case EDMXFixtureSignalFormat::E32Bit: return FText::FromString(*SignalFormatsSource[3]); default: return LOCTEXT("InvalidSelection", "Invalid Selection"); } }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) ] ]
```

<a id="sym-868863"></a>

## SDMXSignalFormatSelector::Construct::__anon14e221fd0102

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 35 · function

```
SDMXSignalFormatSelector::Construct::__anon14e221fd0102()
```

Лямбда AST · строки 35–50

```
34 Захват лямбды — [InArgs, this]
36 Выбор ветви — switch (InArgs._InitialSelection)
38   Ветка EDMXFixtureSignalFormat::E8Bit
39     Возвращает SignalFormatsSource[0].ToSharedRef()
40   Ветка EDMXFixtureSignalFormat::E16Bit
41     Возвращает SignalFormatsSource[1].ToSharedRef()
42   Ветка EDMXFixtureSignalFormat::E24Bit
43     Возвращает SignalFormatsSource[2].ToSharedRef()
44   Ветка EDMXFixtureSignalFormat::E32Bit
45     Возвращает SignalFormatsSource[3].ToSharedRef()
46   Ветка default
47     Вызывает checkNoEntry()
48     Возвращает SignalFormatsSource[0].ToSharedRef()
```

<a id="sym-868864"></a>

## SDMXSignalFormatSelector::Construct::__anon14e221fd0202

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 62 · function

```
SDMXSignalFormatSelector::Construct::__anon14e221fd0202()
```

Лямбда AST · строки 62–82

```
61 Захват лямбды — [this, InArgs]
63 Если (HasMultipleValues.IsBound() && HasMultipleValues.Get())
65   Возвращает LOCTEXT("HasMultipleValues", "Multiple Values")
68 Выбор ветви — switch (GetSelectedSignalFormat())
70   Ветка EDMXFixtureSignalFormat::E8Bit
71     Возвращает FText::FromString(*SignalFormatsSource[0])
72   Ветка EDMXFixtureSignalFormat::E16Bit
73     Возвращает FText::FromString(*SignalFormatsSource[1])
74   Ветка EDMXFixtureSignalFormat::E24Bit
75     Возвращает FText::FromString(*SignalFormatsSource[2])
76   Ветка EDMXFixtureSignalFormat::E32Bit
77     Возвращает FText::FromString(*SignalFormatsSource[3])
78   Ветка default
79     Возвращает LOCTEXT("InvalidSelection", "Invalid Selection")
```

<a id="sym-868865"></a>

## SDMXSignalFormatSelector::GetSelectedSignalFormat

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 89 · function

```
EDMXFixtureSignalFormat SDMXSignalFormatSelector::GetSelectedSignalFormat() const
```

AST · строки 89–112

```
91 Объявляет — const TSharedPtr<FString> SelectedItem = ComboBox->GetSelectedItem();
93 Если (SelectedItem == AvailableSignalFormats[0])
95   Возвращает EDMXFixtureSignalFormat::E8Bit
97 Иначе
97   Если (SelectedItem == AvailableSignalFormats[1])
99     Возвращает EDMXFixtureSignalFormat::E16Bit
101   Иначе
101     Если (SelectedItem == AvailableSignalFormats[2])
103       Возвращает EDMXFixtureSignalFormat::E24Bit
105     Иначе
105       Если (SelectedItem == AvailableSignalFormats[3])
107         Возвращает EDMXFixtureSignalFormat::E32Bit
110 Вызывает checkNoEntry()
111 Возвращает EDMXFixtureSignalFormat::E8Bit
```

<a id="sym-868866"></a>

## SDMXSignalFormatSelector::GenerateComboBoxWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 114 · function

```
TSharedRef<SWidget> SDMXSignalFormatSelector::GenerateComboBoxWidget(TSharedPtr<FString> Item)
```

AST · строки 114–123

```
116 Возвращает SNew(STextBlock) .Text_Lambda([this, Item]() { return FText::FromString(*Item); }) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont")))
```

<a id="sym-868867"></a>

## SDMXSignalFormatSelector::GenerateComboBoxWidget::__anon14e221fd0302

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 119 · function

```
SDMXSignalFormatSelector::GenerateComboBoxWidget::__anon14e221fd0302()
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [this, Item]
120 Возвращает FText::FromString(*Item)
```

<a id="sym-868868"></a>

## SDMXSignalFormatSelector::OnSignalFormatSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.cpp, строка 125 · function

```
void SDMXSignalFormatSelector::OnSignalFormatSelected(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 125–130

```
127 Объявляет — EDMXFixtureSignalFormat SelectedSignalFormat = GetSelectedSignalFormat();
129 Вызывает OnSignalFormatSelectedDelegate.ExecuteIfBound(SelectedSignalFormat)
```

<a id="sym-868869"></a>

## SDMXSignalFormatSelector::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 17 · prototype

```
SDMXSignalFormatSelector::DECLARE_DELEGATE_OneParam(FDMXOnSignalFormatSelected,EDMXFixtureSignalFormat)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FDMXOnSignalFormatSelected,EDMXFixtureSignalFormat). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-868870"></a>

## SDMXSignalFormatSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 20 · function

```
SDMXSignalFormatSelector::SLATE_BEGIN_ARGS(SDMXSignalFormatSelector)
```

AST · строки 20–22

```
21 Инициализирует — : _InitialSelection()
22 Пустое тело функции.
```

<a id="sym-868871"></a>

## SDMXSignalFormatSelector::SLATE_ATTRIBUTE

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 24 · prototype

```
SDMXSignalFormatSelector::SLATE_ATTRIBUTE(bool,HasMultipleValues)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-868872"></a>

## SDMXSignalFormatSelector::GetSelectedSignalFormat

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 38 · prototype

```
EDMXFixtureSignalFormat SDMXSignalFormatSelector::GetSelectedSignalFormat() const
```

[Разбор связанной реализации](symbols-0869.md#sym-868865)

Комментарий исходника

```
Returns the selected Signal Format
```

<a id="sym-868873"></a>

## SDMXSignalFormatSelector::GenerateComboBoxWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 42 · prototype

```
TSharedRef<SWidget> SDMXSignalFormatSelector::GenerateComboBoxWidget(TSharedPtr<FString> Item)
```

[Разбор связанной реализации](symbols-0869.md#sym-868866)

Комментарий исходника

```
Generates the widget displayed on the combo box
```

<a id="sym-868874"></a>

## SDMXSignalFormatSelector::OnSignalFormatSelected

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SDMXSignalFormatSelector.h, строка 45 · prototype

```
void SDMXSignalFormatSelector::OnSignalFormatSelected(TSharedPtr<FString> SelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0869.md#sym-868868)

Комментарий исходника

```
Called when a Signal Format was selected
```

<a id="sym-868875"></a>

## SNameListPicker::Construct

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 22 · function

```
void SNameListPicker::Construct(const FArguments & InArgs)
```

AST · строки 22–101

```
24 Записывает в ValueAttribute значение InArgs._Value
25 Записывает в HasMultipleValuesAttribute значение InArgs._HasMultipleValues
26 Записывает в bDisplayWarningIcon значение InArgs._bDisplayWarningIcon
27 Записывает в OptionsSourceAttr значение InArgs._OptionsSource
28 Записывает в MaxVisibleItems значение InArgs._MaxVisibleItems
29 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
31 Вызывает UpdateOptionsSource()
33 Записывает в EdititableTextBox значение SNew(SEditableTextBox) .Font(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .Text(this, &SNameListPicker::GetCurrentNameLabel) .OnTextCommitted(this, &SNameListPicker::OnTextCommitted)
39 Вызывает SAssignNew(OptionsListView, SListView< TSharedPtr<FName> >) .ListItemsSource(&FilteredOptions) .OnMouseButtonClick(this, &SNameListPicker::OnClickItem) .OnSelectionChanged(this, &SNameListPicker::OnSelectionChanged) .OnGenerateRow(this, &SNameListPicker::GenerateNameItemWidget) .SelectionMode(ESelectionMode::Single)
45 Вызывает UpdateFilteredOptions(TEXT(""))
48 Вызывает SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("ValueSearchHint", "Search Values")) .Visibility(this, &SNameListPicker::GetSearchBoxVisibility) .OnTextChanged(this, &SNameListPicker::OnSearchBoxTextChanged) .OnTextCommitted(this, &SNameListPicker::OnSearchBoxTextCommitted)
55 Операция — SAssignNew(NamesListDropdown, SListViewSelectorDropdownMenu< TSharedPtr<FName> >, SearchBox, OptionsListView) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding(2) [ SNew(SBox) .WidthOverride(250) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(1.f) .AutoHeight() [ SearchBox.ToSharedRef() ] +SVerticalBox::Slot() .MaxHeight(200.0f) [ OptionsListView.ToSharedRef() ] ] ] ]
83 Вызывает SAssignNew(PickerComboButton, SComboButton) .ButtonContent() [ EdititableTextBox.ToSharedRef() ] .MenuContent() [ NamesListDropdown.ToSharedRef() ] .IsFocusable(true) .ContentPadding(2.0f) .OnComboBoxOpened(this, &SNameListPicker::OnMenuOpened)
95 Вызывает PickerComboButton->SetMenuContentWidgetToFocus(SearchBox)
97 Операция — ChildSlot [ PickerComboButton.ToSharedRef() ]
```

<a id="sym-868876"></a>

## SNameListPicker::UpdateOptionsSource

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 103 · function

```
void SNameListPicker::UpdateOptionsSource()
```

AST · строки 103–118

```
106 Объявляет — const int32 NumOptions = OptionsSourceAttr.Get().Num() + 1;
108 Вызывает OptionsSource.Reset()
109 Вызывает OptionsSource.Reserve(NumOptions)
112 Вызывает OptionsSource.Add(MakeShared<FName>(NAME_None))
114 Перебор — for (const FName& Name : OptionsSourceAttr.Get())
116   Вызывает OptionsSource.Add(MakeShared<FName>(Name))
```

<a id="sym-868877"></a>

## SNameListPicker::GenerateNameItemWidget

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 120 · function

```
TSharedRef<ITableRow> SNameListPicker::GenerateNameItemWidget(TSharedPtr<FName> InItem,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 120–146

```
122 Объявляет — TSharedPtr<STextBlock> RowTextBlock = nullptr;
123 Объявляет — TSharedRef< STableRow< TSharedPtr<FName> > > TableRow = SNew(STableRow< TSharedPtr<FName> >, OwnerTable) .ShowSelection(true) .Content() [ SAssignNew(RowTextBlock, STextBlock) ];
131 Если (!InItem.IsValid())
133   Вызывает UE_LOG_DMXEDITOR(Warning, TEXT("InItem for GenerateProtocolItemWidget was null!"))
134   Вызывает RowTextBlock->SetText(LOCTEXT("NullComboBoxItemLabel", "Null Error"))
135   Возвращает TableRow
138 Если (InItem->IsEqual(NAME_None))
140   Вызывает RowTextBlock->SetText(NoneLabel)
141   Возвращает TableRow
144 Вызывает RowTextBlock->SetText(FText::FromName(*InItem))
145 Возвращает TableRow
```

<a id="sym-868878"></a>

## SNameListPicker::OnSelectionChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 148 · function

```
void SNameListPicker::OnSelectionChanged(const TSharedPtr<FName> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 148–161

```
150 Если (SelectInfo == ESelectInfo::OnKeyPress || SelectInfo == ESelectInfo::OnNavigation)
152   Завершает вызов без значения
155 Если (Item.IsValid())
157   Вызывает EdititableTextBox->SetText(FText::FromString(Item->ToString()))
160 Вызывает OnUserSelectedItem(Item)
```

<a id="sym-868879"></a>

## SNameListPicker::OnClickItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 163 · function

```
void SNameListPicker::OnClickItem(const TSharedPtr<FName> Item)
```

Передаёт управление OnUserSelectedItem с аргументами Item. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OnUserSelectedItem(Item)
```

<a id="sym-868880"></a>

## SNameListPicker::OnUserSelectedItem

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 168 · function

```
void SNameListPicker::OnUserSelectedItem(const TSharedPtr<FName> Item)
```

AST · строки 168–188

```
170 Если (!Item.IsValid())
172   Завершает вызов без значения
175 Если (OnValueChangedDelegate.IsBound())
177   Вызывает OnValueChangedDelegate.Execute(*Item)
179 Иначе
179   Если (!ValueAttribute.IsBound())
181     Записывает в ValueAttribute значение *Item
184 Если (PickerComboButton.IsValid())
186   Вызывает PickerComboButton->SetIsOpen(false)
```

<a id="sym-868881"></a>

## SNameListPicker::GetSelectedItemFromCurrentValue

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 190 · function

```
TSharedPtr<FName> SNameListPicker::GetSelectedItemFromCurrentValue() const
```

AST · строки 190–215

```
192 Объявляет — TSharedPtr<FName> InitiallySelected = nullptr;
194 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
195 Если (bHasMultipleValues)
197   Возвращает InitiallySelected
200 Объявляет — const FName CurrentValue = ValueAttribute.Get();
202 Перебор — for (TSharedPtr<FName> NameItem : OptionsSource)
204   Если (NameItem != nullptr)
206     Если (CurrentValue.IsEqual(*NameItem))
208       Записывает в InitiallySelected значение NameItem
209       Выходит из ближайшего цикла или switch — break;
214 Возвращает InitiallySelected
```

<a id="sym-868882"></a>

## SNameListPicker::OnMenuOpened

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 217 · function

```
void SNameListPicker::OnMenuOpened()
```

AST · строки 217–235

```
219 Если (GetSearchBoxVisibility() != EVisibility::Collapsed)
221   Вызывает SearchBox->SetText(FText::GetEmpty())
222   Вызывает UpdateFilteredOptions(TEXT(""))
224 Иначе
226   Вызывает FSlateApplication::Get().SetKeyboardFocus(OptionsListView, EFocusCause::SetDirectly)
229 Если (OptionsListView.IsValid())
231   Объявляет — const TSharedPtr<FName> SelectedName = GetSelectedItemFromCurrentValue();
232   Вызывает OptionsListView->SetSelection(SelectedName, ESelectInfo::OnKeyPress)
233   Вызывает OptionsListView->RequestScrollIntoView(SelectedName)
```

<a id="sym-868883"></a>

## SNameListPicker::GetSearchBoxVisibility

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 237 · function

```
EVisibility SNameListPicker::GetSearchBoxVisibility() const
```

AST · строки 237–240

```
239 Возвращает OptionsSource.Num() > MaxVisibleItems ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-868884"></a>

## SNameListPicker::OnSearchBoxTextChanged

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 242 · function

```
void SNameListPicker::OnSearchBoxTextChanged(const FText & InSearchText)
```

AST · строки 242–245

```
244 Вызывает UpdateFilteredOptions(InSearchText.ToString())
```

<a id="sym-868885"></a>

## SNameListPicker::OnSearchBoxTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 247 · function

```
void SNameListPicker::OnSearchBoxTextCommitted(const FText & NewText,ETextCommit::Type CommitInfo)
```

AST · строки 247–253

```
249 Если (CommitInfo == ETextCommit::OnEnter && FilteredOptions.Num() > 0)
251   Вызывает OptionsListView->SetSelection(FilteredOptions[0], ESelectInfo::Direct)
```

<a id="sym-868886"></a>

## SNameListPicker::UpdateFilteredOptions

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 255 · function

```
void SNameListPicker::UpdateFilteredOptions(const FString & Filter)
```

AST · строки 255–296

```
258 Если (OptionsSource.Num() == 0 || Filter.IsEmpty())
260   Записывает в FilteredOptions значение OptionsSource
262 Иначе
264   Вызывает FilteredOptions.Reset()
266   Объявляет — const FString FilterTrimmed = Filter.TrimStartAndEnd();
267   Объявляет — TArray<FString> FilterTerms;
268   Вызывает FilterTrimmed.ParseIntoArray(FilterTerms, TEXT(" "), /*bInCullEmpty=*/true)
270   Перебор — for (TSharedPtr<FName>& NameOption : OptionsSource)
272     Если (!NameOption.IsValid() || NameOption->IsEqual(NAME_None))
274       Переходит к следующей итерации — continue;
277     Перебор — for (const FString& FilterTerm : FilterTerms)
279       Если (NameOption->ToString().Contains(FilterTerm))
281         Вызывает FilteredOptions.Add(NameOption)
282         Выходит из ближайшего цикла или switch — break;
288   Если (FilteredOptions.Num() > 0)
290     Вызывает OptionsListView->SetSelection(FilteredOptions[0], ESelectInfo::OnKeyPress)
295 Вызывает OptionsListView->RequestListRefresh()
```

<a id="sym-868887"></a>

## SNameListPicker::GetCurrentNameLabel

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 298 · function

```
FText SNameListPicker::GetCurrentNameLabel() const
```

AST · строки 298–313

```
300 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
301 Если (bHasMultipleValues)
303   Возвращает LOCTEXT("MultipleValuesText", "<multiple values>")
306 Объявляет — const FName CurrentName = ValueAttribute.IsSet() ? ValueAttribute.Get() : NAME_None;
307 Если (CurrentName.IsEqual(NAME_None))
309   Возвращает NoneLabel
312 Возвращает FText::FromName(CurrentName)
```

<a id="sym-868888"></a>

## SNameListPicker::OnTextCommitted

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Private/Widgets/SNameListPicker.cpp, строка 315 · function

```
void SNameListPicker::OnTextCommitted(const FText & InNewText,ETextCommit::Type InTextCommit)
```

AST · строки 315–333

```
317 Если (InNewText.IsEmpty())
319   Завершает вызов без значения
322 Объявляет — const FName Value = *InNewText.ToString().TrimStartAndEnd();
323 Вызывает EdititableTextBox->SetText(FText::FromName(Value))
325 Если (OnValueChangedDelegate.IsBound())
327   Вызывает OnValueChangedDelegate.Execute(Value)
329 Иначе
329   Если (!ValueAttribute.IsBound())
331     Записывает в ValueAttribute значение Value
```

<a id="sym-868889"></a>

## FDMXEditorCommands::FDMXEditorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Commands/DMXEditorCommands.h, строка 13 · prototype

```
FDMXEditorCommands::FDMXEditorCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866303)

<a id="sym-868890"></a>

## FDMXEditorCommands::RegisterCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/Commands/DMXEditorCommands.h, строка 16 · prototype

```
void FDMXEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866304)

Комментарий исходника

```
~ Begin TCommands implementation
```

<a id="sym-868891"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGetBaseNameForNewEntity,TSubclassOf<UDMXEntity>,FString &)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGetBaseNameForNewEntity,TSubclassOf<UDMXEntity>,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-868892"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnSetupNewEntity,UDMXEntity *)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSetupNewEntity,UDMXEntity *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-868893"></a>

## FDMXEditor::FDMXEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 36 · prototype

```
FDMXEditor::FDMXEditor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866502)

<a id="sym-868894"></a>

## FDMXEditor::GetToolkitFName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 39 · prototype

```
FName FDMXEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866503)

Комментарий исходника

```
~ Begin IToolkit implementation
```

<a id="sym-868895"></a>

## FDMXEditor::GetBaseToolkitName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 40 · prototype

```
FText FDMXEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866504)

<a id="sym-868896"></a>

## FDMXEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 41 · prototype

```
FString FDMXEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866505)

<a id="sym-868897"></a>

## FDMXEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 42 · prototype

```
FLinearColor FDMXEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866506)

<a id="sym-868898"></a>

## FDMXEditor::OnAddNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 46 · prototype

```
void FDMXEditor::OnAddNewEntity(TSubclassOf<UDMXEntity> InEntityClass)
```

[Разбор связанной реализации](symbols-0867.md#sym-866519)

Комментарий исходника

```
Adds a new Entity to this DMX Library
```

<a id="sym-868899"></a>

## FDMXEditor::InvokeEditorTabFromEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 49 · prototype

```
bool FDMXEditor::InvokeEditorTabFromEntityType(TSubclassOf<UDMXEntity> InEntityClass)
```

[Разбор связанной реализации](symbols-0867.md#sym-866521)

Комментарий исходника

```
Activate the editor tab suited to edit Entities of type InEntityClass
```

<a id="sym-868900"></a>

## FDMXEditor::OnAddNewEntity_OnClick

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 51 · function

```
FReply FDMXEditor::OnAddNewEntity_OnClick(TSubclassOf<UDMXEntity> InEntityClass)
```

AST · строки 51–51

```
51 Вызывает OnAddNewEntity(InEntityClass)
51 Возвращает FReply::Handled()
```

<a id="sym-868901"></a>

## FDMXEditor::CanAddNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 54 · function

```
bool FDMXEditor::CanAddNewEntity(TSubclassOf<UDMXEntity> InEntityClass) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-868902"></a>

## FDMXEditor::NewEntity_IsVisibleForType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 56 · prototype

```
bool FDMXEditor::NewEntity_IsVisibleForType(TSubclassOf<UDMXEntity> InEntityClass) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866522)

<a id="sym-868903"></a>

## FDMXEditor::RenameNewlyAddedEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 59 · prototype

```
void FDMXEditor::RenameNewlyAddedEntity(UDMXEntity * InEntity,TSubclassOf<UDMXEntity> InEntityClass)
```

[Разбор связанной реализации](symbols-0867.md#sym-866523)

Комментарий исходника

```
Utility function to handle all steps required to rename a newly added Entity
```

<a id="sym-868904"></a>

## FDMXEditor::GetEditorWidgetForEntityType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 62 · prototype

```
TSharedPtr<SDMXEntityEditor> FDMXEditor::GetEditorWidgetForEntityType(TSubclassOf<UDMXEntity> InEntityClass) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866524)

Комментарий исходника

```
Gets the content widget for the tab that edits Entities from InEntityClass
```

<a id="sym-868905"></a>

## FDMXEditor::SelectEntityInItsTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 65 · prototype

```
void FDMXEditor::SelectEntityInItsTypeTab(UDMXEntity * InEntity,ESelectInfo::Type InSelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0867.md#sym-866525)

Комментарий исходника

```
Switch to the correct tab to select an Entity for editing
```

<a id="sym-868906"></a>

## FDMXEditor::SelectEntitiesInTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 67 · prototype

```
void FDMXEditor::SelectEntitiesInTypeTab(const TArray<UDMXEntity * > & InEntities,ESelectInfo::Type InSelectionType=ESelectInfo::Type::Direct)
```

[Разбор связанной реализации](symbols-0867.md#sym-866526)

Комментарий исходника

```
Switch to the correct tab for the first Entity's type and select the Entities
```

<a id="sym-868907"></a>

## FDMXEditor::GetSelectedEntitiesFromTypeTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 69 · prototype

```
TArray<UDMXEntity * > FDMXEditor::GetSelectedEntitiesFromTypeTab(TSubclassOf<UDMXEntity> InEntityClass) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866527)

Комментарий исходника

```
Get the selected entities from the tab that stores the passed in type
```

<a id="sym-868908"></a>

## FDMXEditor::GetDMXLibraryEditorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 72 · function

```
TSharedRef<SDMXLibraryEditorTab> FDMXEditor::GetDMXLibraryEditorTab() const
```

Возвращает результат DMXLibraryEditorTab.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает DMXLibraryEditorTab.ToSharedRef()
```

<a id="sym-868909"></a>

## FDMXEditor::GetFixturePatchEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 73 · function

```
TSharedRef<SDMXFixturePatchEditor> FDMXEditor::GetFixturePatchEditor() const
```

Возвращает результат FixturePatchEditor.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает FixturePatchEditor.ToSharedRef()
```

<a id="sym-868910"></a>

## FDMXEditor::GetFixtureTypeEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 74 · function

```
TSharedRef<SDMXFixtureTypeEditor> FDMXEditor::GetFixtureTypeEditor() const
```

Возвращает результат FixtureTypeEditor.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FixtureTypeEditor.ToSharedRef()
```

<a id="sym-868911"></a>

## FDMXEditor::GetOnGetBaseNameForNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 77 · function

```
FOnGetBaseNameForNewEntity & FDMXEditor::GetOnGetBaseNameForNewEntity()
```

Границы Ctags · строки 77–77

```
77 Возвращает OnGetBaseNameForNewEntity
```

<a id="sym-868912"></a>

## FDMXEditor::GetOnSetupNewEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 80 · function

```
FOnSetupNewEntity & FDMXEditor::GetOnSetupNewEntity()
```

Границы Ctags · строки 80–80

```
80 Возвращает OnSetupNewEntity
```

<a id="sym-868913"></a>

## FDMXEditor::InitEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 83 · prototype

```
void FDMXEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866507)

Комментарий исходника

```
Edits the specified DMX library
```

<a id="sym-868914"></a>

## FDMXEditor::CommonInitialization

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 86 · prototype

```
void FDMXEditor::CommonInitialization(UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866508)

Комментарий исходника

```
Should be called when initializing
```

<a id="sym-868915"></a>

## FDMXEditor::GetDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 89 · prototype

```
UDMXLibrary * FDMXEditor::GetDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866511)

Комментарий исходника

```
Get the DMX library being edited
```

<a id="sym-868916"></a>

## FDMXEditor::GetToolbarBuilder

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 91 · function

```
TSharedPtr<FDMXEditorToolbar> FDMXEditor::GetToolbarBuilder()
```

AST · строки 91–91

```
91 Возвращает Toolbar
```

<a id="sym-868917"></a>

## FDMXEditor::RegisterToolbarTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 93 · prototype

```
void FDMXEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0867.md#sym-866514)

<a id="sym-868918"></a>

## FDMXEditor::CreateDefaultTabContents

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 98 · prototype

```
void FDMXEditor::CreateDefaultTabContents(UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866515)

Комментарий исходника

```
Creates the widgets that go into the tabs (note: does not create the tabs themselves) *
```

<a id="sym-868919"></a>

## FDMXEditor::CreateDefaultCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 101 · prototype

```
void FDMXEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866516)

Комментарий исходника

```
Create Default Commands *
```

<a id="sym-868920"></a>

## FDMXEditor::InitalizeExtenders

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 104 · prototype

```
void FDMXEditor::InitalizeExtenders()
```

[Разбор связанной реализации](symbols-0867.md#sym-866509)

Комментарий исходника

```
Called during initialization of the DMX editor to register commands and extenders.
```

<a id="sym-868921"></a>

## FDMXEditor::RegisterApplicationModes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 107 · prototype

```
void FDMXEditor::RegisterApplicationModes(UDMXLibrary * DMXLibrary,bool bShouldOpenInDefaultsMode,bool bNewlyCreated=false)
```

[Разбор связанной реализации](symbols-0867.md#sym-866510)

Комментарий исходника

```
Called during initialization of the DMX editor to register any application modes.
```

<a id="sym-868922"></a>

## FDMXEditor::ImportDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 111 · prototype

```
void FDMXEditor::ImportDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866512)

Комментарий исходника

```
Imports the DMX Library from an MVR File
```

<a id="sym-868923"></a>

## FDMXEditor::ExportDMXLibrary

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 114 · prototype

```
void FDMXEditor::ExportDMXLibrary() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866513)

Комментарий исходника

```
Exports the DMX Library as MVR File
```

<a id="sym-868924"></a>

## FDMXEditor::CreateDMXLibraryEditorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 117 · prototype

```
TSharedRef<SDMXLibraryEditorTab> FDMXEditor::CreateDMXLibraryEditorTab()
```

[Разбор связанной реализации](symbols-0867.md#sym-866528)

Комментарий исходника

```
~ Generate Editor widgets for tabs
```

<a id="sym-868925"></a>

## FDMXEditor::CreateFixtureTypeEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 118 · prototype

```
TSharedRef<SDMXFixtureTypeEditor> FDMXEditor::CreateFixtureTypeEditor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866529)

<a id="sym-868926"></a>

## FDMXEditor::CreateFixturePatchEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 119 · prototype

```
TSharedRef<SDMXFixturePatchEditor> FDMXEditor::CreateFixturePatchEditor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866530)

<a id="sym-868927"></a>

## FDMXEditor::GetFixtureTypeSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 142 · prototype

```
TSharedPtr<FDMXFixtureTypeSharedData> FDMXEditor::GetFixtureTypeSharedData() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866531)

Комментарий исходника

```
Gets the fixture type shared data instance
```

<a id="sym-868928"></a>

## FDMXEditor::GetFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditor.h, строка 145 · prototype

```
const TSharedPtr<FDMXFixturePatchSharedData> & FDMXEditor::GetFixturePatchSharedData() const
```

[Разбор связанной реализации](symbols-0867.md#sym-866532)

Комментарий исходника

```
Gets the Fixture Patch shared Data Instance
```

<a id="sym-868929"></a>

## FDMXEditorModule::StartupModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 30 · prototype

```
void FDMXEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866534)

Комментарий исходника

```
~ Begin IModuleInterface implementation
```

<a id="sym-868930"></a>

## FDMXEditorModule::ShutdownModule

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 31 · prototype

```
void FDMXEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0867.md#sym-866535)

<a id="sym-868931"></a>

## FDMXEditorModule::GetMenuExtensibilityManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 35 · function

```
TSharedPtr<FExtensibilityManager> FDMXEditorModule::GetMenuExtensibilityManager()
```

AST · строки 35–35

```
35 Возвращает MenuExtensibilityManager
```

<a id="sym-868932"></a>

## FDMXEditorModule::GetToolBarExtensibilityManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 39 · function

```
TSharedPtr<FExtensibilityManager> FDMXEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 39–39

```
39 Возвращает ToolBarExtensibilityManager
```

<a id="sym-868933"></a>

## FDMXEditorModule::Get

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 43 · prototype

```
FDMXEditorModule & FDMXEditorModule::Get()
```

[Разбор связанной реализации](symbols-0867.md#sym-866536)

Комментарий исходника

```
Get the instance of this module.
```

<a id="sym-868934"></a>

## FDMXEditorModule::CreateEditor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 56 · prototype

```
TSharedRef<FDMXEditor> FDMXEditorModule::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UDMXLibrary * DMXLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866537)

Комментарий исходника

```
Creates an instance of a DMX Library editor object.

Note: This function should not be called directly. It should be called from AssetTools handler

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	DMXLibrary				The DMX object to start editing

@return	Interface to the new DMX editor
```

<a id="sym-868935"></a>

## FDMXEditorModule::ExportDMXLibraryAsMVRFile

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 59 · prototype

```
void FDMXEditorModule::ExportDMXLibraryAsMVRFile(UDMXLibrary * DMXLibrary,const FString & DesiredName=TEXT ("")) const
```

[Разбор связанной реализации](symbols-0867.md#sym-866538)

Комментарий исходника

```
Exports a DMX Library as MVR file
```

<a id="sym-868936"></a>

## FDMXEditorModule::GetLevelEditorToolbarDMXMenuExtender

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 62 · function

```
TSharedPtr<FExtender> FDMXEditorModule::GetLevelEditorToolbarDMXMenuExtender() const
```

AST · строки 62–62

```
62 Возвращает LevelEditorToolbarDMXMenuExtender
```

<a id="sym-868937"></a>

## FDMXEditorModule::GetAssetCategory

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 64 · function

```
EAssetTypeCategories::Type FDMXEditorModule::GetAssetCategory()
```

AST · строки 64–64

```
64 Возвращает DMXEditorAssetCategory
```

<a id="sym-868938"></a>

## FDMXEditorModule::FixGDTFAssetNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 81 · prototype

```
void FDMXEditorModule::FixGDTFAssetNames()
```

[Разбор связанной реализации](symbols-0867.md#sym-866539)

Комментарий исходника

```
Before 5.4, GDTF assets could be stored containing invalid characters such as @ common to most GDTFs. This function mends all asset names.
```

<a id="sym-868939"></a>

## FDMXEditorModule::BindDMXEditorCommands

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 84 · prototype

```
void FDMXEditorModule::BindDMXEditorCommands()
```

[Разбор связанной реализации](symbols-0867.md#sym-866542)

Комментарий исходника

```
Binds commands for the DMX editor
```

<a id="sym-868940"></a>

## FDMXEditorModule::ExtendLevelEditorToolbar

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 87 · prototype

```
void FDMXEditorModule::ExtendLevelEditorToolbar()
```

[Разбор связанной реализации](symbols-0867.md#sym-866543)

Комментарий исходника

```
Creates the level editor toolbar extender
```

<a id="sym-868941"></a>

## FDMXEditorModule::CreateLevelEditorToolbarDMXMenuExtender

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 90 · prototype

```
void FDMXEditorModule::CreateLevelEditorToolbarDMXMenuExtender()
```

[Разбор связанной реализации](symbols-0867.md#sym-866545)

Комментарий исходника

```
Creates the Extender for the Level Editor Toolbar DMX Menu
```

<a id="sym-868942"></a>

## FDMXEditorModule::GenerateDMXLevelEditorToolbarMenu

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 93 · prototype

```
TSharedRef<class SWidget> FDMXEditorModule::GenerateDMXLevelEditorToolbarMenu()
```

[Разбор связанной реализации](symbols-0867.md#sym-866546)

Комментарий исходника

```
Generates the level editor toolbar DMX Menu
```

<a id="sym-868943"></a>

## FDMXEditorModule::RegisterAssetTypeCategories

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 97 · prototype

```
void FDMXEditorModule::RegisterAssetTypeCategories()
```

[Разбор связанной реализации](symbols-0867.md#sym-866547)

Комментарий исходника

```
Registers asset types categories
```

<a id="sym-868944"></a>

## FDMXEditorModule::RegisterClassCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 100 · prototype

```
void FDMXEditorModule::RegisterClassCustomizations()
```

[Разбор связанной реализации](symbols-0867.md#sym-866548)

Комментарий исходника

```
Registers global class customizations
```

<a id="sym-868945"></a>

## FDMXEditorModule::RegisterPropertyTypeCustomizations

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 103 · prototype

```
void FDMXEditorModule::RegisterPropertyTypeCustomizations()
```

[Разбор связанной реализации](symbols-0867.md#sym-866549)

Комментарий исходника

```
Registers global property type customizations
```

<a id="sym-868946"></a>

## FDMXEditorModule::RegisterSequencerTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 106 · prototype

```
void FDMXEditorModule::RegisterSequencerTypes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866550)

Комментарий исходника

```
Registers sequencer related types
```

<a id="sym-868947"></a>

## FDMXEditorModule::RegisterNomadTabSpawners

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 109 · prototype

```
void FDMXEditorModule::RegisterNomadTabSpawners()
```

[Разбор связанной реализации](symbols-0867.md#sym-866551)

Комментарий исходника

```
Registers nomad tab spawners
```

<a id="sym-868948"></a>

## FDMXEditorModule::StartupPIEManager

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 112 · prototype

```
void FDMXEditorModule::StartupPIEManager()
```

[Разбор связанной реализации](symbols-0867.md#sym-866552)

Комментарий исходника

```
Starts up the pie manager
```

<a id="sym-868949"></a>

## FDMXEditorModule::OnSpawnChannelsMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 116 · prototype

```
TSharedRef<class SDockTab> FDMXEditorModule::OnSpawnChannelsMonitorTab(const class FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866553)

Комментарий исходника

```
Called when the nomad tab spawner tries to spawn a channels monitor tab
```

<a id="sym-868950"></a>

## FDMXEditorModule::OnSpawnActivityMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 119 · prototype

```
TSharedRef<class SDockTab> FDMXEditorModule::OnSpawnActivityMonitorTab(const class FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866554)

Комментарий исходника

```
Called when the nomad tab spawner tries to spawn an activity monitor tab
```

<a id="sym-868951"></a>

## FDMXEditorModule::OnSpawnConflictMonitorTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 122 · prototype

```
TSharedRef<class SDockTab> FDMXEditorModule::OnSpawnConflictMonitorTab(const class FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866555)

Комментарий исходника

```
Called when the nomad tab spawner tries to spawn an activity monitor tab
```

<a id="sym-868952"></a>

## FDMXEditorModule::OnSpawnPatchToolTab

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 125 · prototype

```
TSharedRef<class SDockTab> FDMXEditorModule::OnSpawnPatchToolTab(const class FSpawnTabArgs & InSpawnTabArgs)
```

[Разбор связанной реализации](symbols-0867.md#sym-866556)

Комментарий исходника

```
Called when the nomad tab spawner tries to spawn a patch tool tab
```

<a id="sym-868953"></a>

## FDMXEditorModule::OpenChannelsMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 128 · prototype

```
void FDMXEditorModule::OpenChannelsMonitor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866557)

Комментарий исходника

```
Opens the channel monitor
```

<a id="sym-868954"></a>

## FDMXEditorModule::OpenActivityMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 131 · prototype

```
void FDMXEditorModule::OpenActivityMonitor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866558)

Комментарий исходника

```
Opens the activity monitor
```

<a id="sym-868955"></a>

## FDMXEditorModule::OpenConflictMonitor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 134 · prototype

```
void FDMXEditorModule::OpenConflictMonitor()
```

[Разбор связанной реализации](symbols-0867.md#sym-866559)

Комментарий исходника

```
Opens the conflict monitor
```

<a id="sym-868956"></a>

## FDMXEditorModule::OpenPatchTool

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 137 · prototype

```
void FDMXEditorModule::OpenPatchTool()
```

[Разбор связанной реализации](symbols-0867.md#sym-866560)

Комментарий исходника

```
Opens the patch tool
```

<a id="sym-868957"></a>

## FDMXEditorModule::OnToggleSendDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 140 · prototype

```
void FDMXEditorModule::OnToggleSendDMX()
```

[Разбор связанной реализации](symbols-0867.md#sym-866561)

Комментарий исходника

```
Called when the Toggle Receive DMX menu command is selected
```

<a id="sym-868958"></a>

## FDMXEditorModule::IsSendDMXEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 143 · prototype

```
bool FDMXEditorModule::IsSendDMXEnabled()
```

[Разбор связанной реализации](symbols-0867.md#sym-866562)

Комментарий исходника

```
Returns true if send dmx is enabled
```

<a id="sym-868959"></a>

## FDMXEditorModule::OnToggleReceiveDMX

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 146 · prototype

```
void FDMXEditorModule::OnToggleReceiveDMX()
```

[Разбор связанной реализации](symbols-0867.md#sym-866563)

Комментарий исходника

```
Called when the Toggle Receive DMX menu command is selected
```

<a id="sym-868960"></a>

## FDMXEditorModule::IsReceiveDMXEnabled

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 149 · prototype

```
bool FDMXEditorModule::IsReceiveDMXEnabled()
```

[Разбор связанной реализации](symbols-0867.md#sym-866564)

Комментарий исходника

```
Returns true if receive dmx is enabled
```

<a id="sym-868961"></a>

## FDMXEditorModule::RegisterCustomClassLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 161 · prototype

```
void FDMXEditorModule::RegisterCustomClassLayout(FName ClassName,FOnGetDetailCustomizationInstance DetailLayoutDelegate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866565)

Комментарий исходника

```
Helper to register a custom class layout, to ease unregistering with the corresponding unregister method.

@param ClassName					The class name to register for details customization
@param DetailLayoutDelegate		The delegate to call to get the custom detail layout instance
```

<a id="sym-868962"></a>

## FDMXEditorModule::UnregisterCustomClassLayouts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 164 · prototype

```
void FDMXEditorModule::UnregisterCustomClassLayouts()
```

[Разбор связанной реализации](symbols-0867.md#sym-866566)

Комментарий исходника

```
Unregisteres all registered custom class layouts
```

<a id="sym-868963"></a>

## FDMXEditorModule::RegisterCustomPropertyTypeLayout

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 172 · prototype

```
void FDMXEditorModule::RegisterCustomPropertyTypeLayout(FName PropertyTypeName,FOnGetPropertyTypeCustomizationInstance PropertyTypeLayoutDelegate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866567)

Комментарий исходника

```
Helper to register a custom struct, to ease unregistering with the corresponding unregister method.

@param StructName				The name of the struct to register for property customization
@param StructLayoutDelegate		The delegate to call to get the custom detail layout instance
```

<a id="sym-868964"></a>

## FDMXEditorModule::UnregisterCustomPropertyTypeLayouts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 175 · prototype

```
void FDMXEditorModule::UnregisterCustomPropertyTypeLayouts()
```

[Разбор связанной реализации](symbols-0867.md#sym-866568)

Комментарий исходника

```
Unregisteres all registered custom property type layouts
```

<a id="sym-868965"></a>

## FDMXEditorModule::RegisterCustomSequencerTrackType

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 182 · prototype

```
void FDMXEditorModule::RegisterCustomSequencerTrackType(const FOnCreateTrackEditor & CreateTrackEditorDelegate)
```

[Разбор связанной реализации](symbols-0867.md#sym-866569)

Комментарий исходника

```
Helper to register a custom sequencer track type, to ease unregistering with the corresponding unregister method.
	
@param CreateTrackEditorDelegate		Delegate executed to create the custom track type
```

<a id="sym-868966"></a>

## FDMXEditorModule::UnregisterCustomSequencerTrackTypes

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 185 · prototype

```
void FDMXEditorModule::UnregisterCustomSequencerTrackTypes()
```

[Разбор связанной реализации](symbols-0867.md#sym-866570)

Комментарий исходника

```
Unregisteres all custom sequencer track types
```

<a id="sym-868967"></a>

## FDMXEditorModule::RegisterNomadTabSpawner

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 195 · prototype

```
FTabSpawnerEntry & FDMXEditorModule::RegisterNomadTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab=FCanSpawnTab ())
```

[Разбор связанной реализации](symbols-0867.md#sym-866571)

Комментарий исходника

```
Helper to register a new normad tab spawner with the tab manager, to ease unregistering with the corresponding unregister method.

@param			TabId The TabId to register the spawner for.
@param			OnSpawnTab The callback that will be used to spawn the tab.
@param			CanSpawnTab The callback that will be used to ask if spawning the tab is allowed
@return			The registration entry for the spawner.
```

<a id="sym-868968"></a>

## FDMXEditorModule::UnregisterNomadTabSpawners

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorModule.h, строка 198 · prototype

```
void FDMXEditorModule::UnregisterNomadTabSpawners()
```

[Разбор связанной реализации](symbols-0867.md#sym-866572)

Комментарий исходника

```
Unregisteres all nomad tab spawners
```

<a id="sym-868969"></a>

## FDMXOutputConsoleFaderDescriptor::FDMXOutputConsoleFaderDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorSettings.h, строка 88 · function

```
FDMXOutputConsoleFaderDescriptor::FDMXOutputConsoleFaderDescriptor()
```

AST · строки 88–95

```
89 Инициализирует — : Value(0) , MaxValue(255) , MinValue(0) , UniversID(1) , StartingAddress(1) , EndingAddress(1)
95 Пустое тело функции.
```

<a id="sym-868970"></a>

## FDMXMonitorSourceDescriptor::FDMXMonitorSourceDescriptor

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorSettings.h, строка 131 · function

```
FDMXMonitorSourceDescriptor::FDMXMonitorSourceDescriptor()
```

AST · строки 131–135

```
132 Инициализирует — : bMonitorAllPorts(true) , bMonitorInputPorts(true) , MonitoredPortGuid(FGuid())
135 Пустое тело функции.
```

<a id="sym-868971"></a>

## FDMXEditorStyle::FDMXEditorStyle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 15 · prototype

```
FDMXEditorStyle::FDMXEditorStyle()
```

[Разбор связанной реализации](symbols-0867.md#sym-866573)

Комментарий исходника

```
Constructor
```

<a id="sym-868972"></a>

## FDMXEditorStyle::~FDMXEditorStyle

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 18 · prototype

```
FDMXEditorStyle::~FDMXEditorStyle()
```

[Разбор связанной реализации](symbols-0867.md#sym-866574)

Комментарий исходника

```
Desonstructor
```

<a id="sym-868973"></a>

## FDMXEditorStyle::Get

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 21 · prototype

```
const FDMXEditorStyle & FDMXEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0867.md#sym-866575)

Комментарий исходника

```
Returns the singleton ISlateStyle instance for DMX editor style
```

<a id="sym-868974"></a>

## FDMXEditorStyle::Initialize

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 30 · prototype

```
void FDMXEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0867.md#sym-866576)

Комментарий исходника

```
DEPRECATED 5.0
```

<a id="sym-868975"></a>

## FDMXEditorStyle::Shutdown

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 34 · prototype

```
void FDMXEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0867.md#sym-866577)

Комментарий исходника

```
DEPRECATED 5.0
```

<a id="sym-868976"></a>

## FDMXEditorStyle::ReloadTextures

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorStyle.h, строка 38 · prototype

```
void FDMXEditorStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0867.md#sym-866578)

Комментарий исходника

```
DEPRECATED 5.0
```

<a id="sym-868977"></a>

## FDMXEditorUtils::ValidateEntityName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 28 · prototype

```
bool FDMXEditorUtils::ValidateEntityName(const FString & NewEntityName,const UDMXLibrary * InLibrary,UClass * InEntityClass,FText & OutReason)
```

[Разбор связанной реализации](symbols-0867.md#sym-866585)

Комментарий исходника

```
Validates an Entity name, also checking for uniqueness among others of the same type.
@param NewEntityName		The name to validate.
@param InLibrary			The DMXLibrary object to check for name uniqueness.
@param InEntityClass		The type to check other Entities' names
@param OutReason			If false is returned, contains a text with the reason for it.
@return True if the name would be a valid one.
```

<a id="sym-868978"></a>

## FDMXEditorUtils::RenameEntity

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 31 · prototype

```
void FDMXEditorUtils::RenameEntity(UDMXLibrary * InLibrary,UDMXEntity * InEntity,const FString & NewName)
```

[Разбор связанной реализации](symbols-0867.md#sym-866587)

Комментарий исходника

```
Renames an Entity
```

<a id="sym-868979"></a>

## FDMXEditorUtils::IsEntityUsed

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 34 · prototype

```
bool FDMXEditorUtils::IsEntityUsed(const UDMXLibrary * InLibrary,const UDMXEntity * InEntity)
```

[Разбор связанной реализации](symbols-0867.md#sym-866588)

Комментарий исходника

```
Checks if the Entity is being referenced by other objects.
```

<a id="sym-868980"></a>

## FDMXEditorUtils::CopyEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 37 · prototype

```
void FDMXEditorUtils::CopyEntities(const TArray<UDMXEntity * > && EntitiesToCopy)
```

[Разбор связанной реализации](symbols-0867.md#sym-866590)

Комментарий исходника

```
Copies Entities to the operating system's clipboard.
```

<a id="sym-868981"></a>

## FDMXEditorUtils::CanPasteEntities

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 40 · prototype

```
bool FDMXEditorUtils::CanPasteEntities(UDMXLibrary * ParentLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866591)

Комментарий исходника

```
Determines whether the current contents of the clipboard contain paste-able DMX Entity information
```

<a id="sym-868982"></a>

## FDMXEditorUtils::CreateEntitiesFromClipboard

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 48 · prototype

```
TArray<UDMXEntity * > FDMXEditorUtils::CreateEntitiesFromClipboard(UDMXLibrary * ParentLibrary)
```

[Разбор связанной реализации](symbols-0867.md#sym-866592)

Комментарий исходника

```
Creates the copied DMX Entities from the clipboard without attempting to paste/apply them in any way

@param ParentLibrary			The library in which the entities are created.
@return						The array of newly created enities.
```

<a id="sym-868983"></a>

## FDMXEditorUtils::AreFixtureTypesIdentical

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 55 · prototype

```
bool FDMXEditorUtils::AreFixtureTypesIdentical(const UDMXEntityFixtureType * A,const UDMXEntityFixtureType * B)
```

[Разбор связанной реализации](symbols-0867.md#sym-866593)

Комментарий исходника

```
Compares the property values of two Fixture Types, including properties in arrays,
and returns true if they are almost all the same.
Name, ID and Parent Library are ignored.
```

<a id="sym-868984"></a>

## FDMXEditorUtils::GetEntityTypeNameText

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 58 · prototype

```
FText FDMXEditorUtils::GetEntityTypeNameText(TSubclassOf<UDMXEntity> EntityClass,bool bPlural=false)
```

[Разбор связанной реализации](symbols-0867.md#sym-866594)

Комментарий исходника

```
Returns the Entity class type name (e.g: Fixture Type for UDMXEntityFixtureType) in singular or plural
```

<a id="sym-868985"></a>

## FDMXEditorUtils::UpdatePatchColors

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 65 · prototype

```
void FDMXEditorUtils::UpdatePatchColors(UDMXLibrary * Library)
```

[Разбор связанной реализации](symbols-0867.md#sym-866595)

Комментарий исходника

```
Creates a unique color for all patches that use the default color FLinearColor(1.0f, 0.0f, 1.0f)

@param Library				The library the patches resides in.
```

<a id="sym-868986"></a>

## FDMXEditorUtils::GetAllAssetsOfClass

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 74 · prototype

```
void FDMXEditorUtils::GetAllAssetsOfClass(UClass * Class,TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0867.md#sym-866597)

Комментарий исходника

```
Retrieve all assets for a given class via the asset registry. Will load into memory if needed.

@param Class					The class to lookup.
@param OutObjects			All found objects.
```

<a id="sym-868987"></a>

## FDMXEditorUtils::DoesLibraryHaveUniverseConflicts

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 83 · prototype

```
bool FDMXEditorUtils::DoesLibraryHaveUniverseConflicts(UDMXLibrary * Library,FText & OutInputPortConflictMessage,FText & OutOutputPortConflictMessage)
```

[Разбор связанной реализации](symbols-0867.md#sym-866598)

Комментарий исходника

```
Locate universe conflicts between libraries

@param Library					The library to be tested.
@param OutConflictMessage		Message containing found conflicts
@return							True if there is at least one conflict found.
```

<a id="sym-868988"></a>

## FDMXEditorUtils::ClearAllDMXPortBuffers

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 87 · prototype

```
void FDMXEditorUtils::ClearAllDMXPortBuffers()
```

[Разбор связанной реализации](symbols-0867.md#sym-866599)

Комментарий исходника

```
Zeros memory in all active DMX buffers of all protocols
```

<a id="sym-868989"></a>

## FDMXEditorUtils::ClearFixturePatchCachedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 91 · prototype

```
void FDMXEditorUtils::ClearFixturePatchCachedData()
```

[Разбор связанной реализации](symbols-0867.md#sym-866600)

Комментарий исходника

```
Clears cached data fixture patches received
```

<a id="sym-868990"></a>

## FDMXEditorUtils::GetOrCreatePackage

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 94 · prototype

```
UPackage * FDMXEditorUtils::GetOrCreatePackage(TWeakObjectPtr<UObject> Parent,const FString & DesiredName)
```

[Разбор связанной реализации](symbols-0867.md#sym-866602)

Комментарий исходника

```
Gets the package or creates a new one if it doesn't exist
```

<a id="sym-868991"></a>

## FDMXEditorUtils::ParseAttributeNames

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 97 · prototype

```
TArray<FString> FDMXEditorUtils::ParseAttributeNames(const FString & InputString)
```

[Разбор связанной реализации](symbols-0867.md#sym-866603)

Комментарий исходника

```
Parses Attribute Names from a String, format can be 'Dimmer', 'Dimmer, Pan, Tilt''. If no valid Attribute Names  can be parsed, returned Array is empty.
```

<a id="sym-868992"></a>

## FDMXEditorUtils::ParseUniverses

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 100 · prototype

```
TArray<int32> FDMXEditorUtils::ParseUniverses(const FString & InputString)
```

[Разбор связанной реализации](symbols-0867.md#sym-866604)

Комментарий исходника

```
Parses Universes from a String, format can be '1.', 'Uni 1', 'Universe 1', 'Uni 1, 3-4'. If no valid Universe can be parsed, returned Array is empty.
```

<a id="sym-868993"></a>

## FDMXEditorUtils::ParseAddress

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 103 · prototype

```
bool FDMXEditorUtils::ParseAddress(const FString & InputString,int32 & OutAddress)
```

[Разбор связанной реализации](symbols-0867.md#sym-866605)

Комментарий исходника

```
Parses an Address from a String, exected format is in the form of 'universe.address', e.g. '1.1'
```

<a id="sym-868994"></a>

## FDMXEditorUtils::ParseFixtureIDs

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 106 · prototype

```
TArray<int32> FDMXEditorUtils::ParseFixtureIDs(const FString & InputString)
```

[Разбор связанной реализации](symbols-0867.md#sym-866607)

Комментарий исходника

```
Parses Fixture IDs from a String. Format can be '1', '1, 3-4'. If no valid Fixture ID can be parsed, returned Array is empty
```

<a id="sym-868995"></a>

## FDMXEditorUtils::ParseFixtureID

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 109 · prototype

```
bool FDMXEditorUtils::ParseFixtureID(const FString & InputString,int32 & OutFixtureID)
```

[Разбор связанной реализации](symbols-0867.md#sym-866606)

Комментарий исходника

```
Parses a Fixture ID from a String, exected format is an integral value, e.g. '1'
```

<a id="sym-868996"></a>

## FDMXEditorUtils::FDMXEditorUtils

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXEditorUtils.h, строка 112 · prototype

```
FDMXEditorUtils::FDMXEditorUtils()
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-868997"></a>

## FDMXFixturePatchSharedData::FDMXFixturePatchSharedData

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 27 · prototype

```
FDMXFixturePatchSharedData::FDMXFixturePatchSharedData(TWeakPtr<FDMXEditor> InDMXEditorPtr)
```

[Разбор связанной реализации](symbols-0867.md#sym-866608)

Комментарий исходника

```
Constructor
```

<a id="sym-868998"></a>

## FDMXFixturePatchSharedData::AddReferencedObjects

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 30 · prototype

```
void FDMXFixturePatchSharedData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0867.md#sym-866609)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-868999"></a>

## FDMXFixturePatchSharedData::GetReferencerName

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 31 · function

```
FString FDMXFixturePatchSharedData::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "DMXEditor::DMXFixturePatchSharedData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает TEXT("DMXEditor::DMXFixturePatchSharedData")
```

<a id="sym-869000"></a>

## FDMXFixturePatchSharedData::PostUndo

Plugins/VirtualProduction/DMX/DMXEngine/Source/DMXEditor/Public/DMXFixturePatchSharedData.h, строка 38 · prototype

```
void FDMXFixturePatchSharedData::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0867.md#sym-866610)

Комментарий исходника

```
~Begin EditorUndoClient interface
```

