# Записи 1057001–1058000

[По модулям](README.md) · [Предыдущий том](symbols-1057.md) · [Следующий том](symbols-1059.md)

<a id="sym-1057001"></a>

## UE::MassDebugger::SQueryEditor::HandleNameTextCommitted

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 193 · function

```
void UE::MassDebugger::SQueryEditor::HandleNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 193–204

```
195 Если (Query.IsValid())
197   Записывает в Query->Name значение InText.ToString()
198   Вызывает NotifyRequirementsChanged()
199   Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
201     Вызывает Model->RefreshQueries()
```

<a id="sym-1057002"></a>

## UE::MassDebugger::SQueryEditor::OnGenerateFragmentRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 206 · function

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditor::OnGenerateFragmentRow(TSharedPtr<FFragmentEntry> InEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 206–210

```
208 Объявляет — TSharedPtr<SQueryEditor> SharedThis = StaticCastSharedPtr<SQueryEditor>(AsShared().ToSharedPtr());
209 Возвращает SNew(SFragmentSelectorRow, OwnerTable, InEntry, SharedThis.ToSharedRef(), false)
```

<a id="sym-1057003"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 212 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<FFragmentEntry> & InEntry,TSharedRef<SQueryEditor> InOwnerRequirementsEditor,bool bInShowTags)
```

Границы Ctags · строки 212–357

```
214 Записывает в OwnerRequirementsEditor значение InOwnerRequirementsEditor
215 Вызывает ConstructInternal(InArgs, InOwnerTable)
217 Объявляет — TArray<TSharedPtr<FString>>* FragmentNamesPtr;
218 Объявляет — TSharedPtr<SWidget> AccessModeSelector;
219 Объявляет — TWeakPtr<SQueryEditor::SFragmentSelectorRow> WeakThisPtr = StaticCastWeakPtr<SQueryEditor::SFragmentSelectorRow>(AsWeak());
221 Записывает в bShowTags значение bInShowTags
222 Если (bShowTags)
224   Записывает в FragmentNamesPtr значение &InOwnerRequirementsEditor->AvailableTagNames
225   Записывает в AccessModeSelector значение SNullWidget::NullWidget.ToSharedPtr()
227 Иначе
229   Записывает в FragmentNamesPtr значение &InOwnerRequirementsEditor->AvailableFragmentNames
231   Записывает в AccessModeSelector значение SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&InOwnerRequirementsEditor->FragmentAccessNames) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InName) { return SNew(STextBlock).Text(FText::FromName(*InName)); }) .OnSelectionChanged_Lambda([WeakThisPtr, InEntry](TSharedPtr<FName> NewName, ESelectInfo::Type) { TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && InEntry.IsValid() && NewName.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid()) { SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin(); InEntry->AccessMode = Editor.FragmentAccessMap[*NewName]; Editor.NotifyRequirementsChanged(); } }) [ SNew(STextBlock).Text_Lambda([InEntry]() { switch (InEntry->AccessMode) { case EMassFragmentAccess::ReadOnly: return LOCTEXT("ReadOnly", "ReadOnly"); case EMassFragmentAccess::ReadWrite: return LOCTEXT("ReadWrite", "ReadWrite"); default: return LOCTEXT("NoneAccess", "<None>"); } }) ]
263 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SAssignNew(FragmentsComboBox, SSearchableComboBox) .OptionsSource(FragmentNamesPtr) .OnGenerateWidget_Lambda([](const TSharedPtr<FString>& InItem) { return SNew(STextBlock) .Text(InItem ? FText::FromString(*InItem) : FText::GetEmpty()); }) .OnSelectionChanged_Lambda([WeakThisPtr, InEntry](const TSharedPtr<FString> Value, ESelectInfo::Type) { TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && InEntry.IsValid() && Value.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid()) { SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin(); if (SharedThis->bShowTags) { InEntry->StructType = Editor.TagNamesToTypes[*Value]; } else { InEntry->StructType = Editor.FragmentNamesToTypes[*Value]; } Editor.NotifyRequirementsChanged(); } }) .Content() [ SNew(STextBlock) .Text_Lambda([InEntry]() -> FText { if (InEntry.IsValid() && InEntry->StructType.IsValid()) { return InEntry->StructType->GetDisplayNameText(); } return LOCTEXT("NoneFragment", "<None>"); }) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ AccessModeSelector.ToSharedRef() ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SComboBox<TSharedPtr<FName>>) .OptionsSource(&InOwnerRequirementsEditor->FragmentPresenceNames) .OnSelectionChanged_Lambda([WeakThisPtr, InEntry](TSharedPtr<FName> NewName, ESelectInfo::Type) { TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin(); if (SharedThis.IsValid() && InEntry.IsValid() && NewName.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid()) { SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin(); InEntry->Presence = Editor.FragmentPresenceMap[*NewName]; Editor.NotifyRequirementsChanged(); } }) .OnGenerateWidget_Lambda([](TSharedPtr<FName> InName) { return SNew(STextBlock).Text(FText::FromName(*InName)); }) [ SNew(STextBlock).Text_Lambda([InEntry]() { if (!InEntry.IsValid()) return LOCTEXT("NonePres", "<None>"); switch (InEntry->Presence) { case EMassFragmentPresence::All: return LOCTEXT("All", "All"); case EMassFragmentPresence::Any: return LOCTEXT("Any", "Any"); case EMassFragmentPresence::Optional: return LOCTEXT("Optional", "Optional"); default: return LOCTEXT("None", "None"); } }) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton) .Text(LOCTEXT("Remove", "Remove")) .OnClicked( &InOwnerRequirementsEditor.Get(), bShowTags ? &SQueryEditor::OnRemoveTag : &SQueryEditor::OnRemoveFragment, InEntry) ] ]
```

<a id="sym-1057004"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0202

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 234 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0202(TSharedPtr<FName> InName)
```

Лямбда AST · строки 234–236

```
233 Захват лямбды — []
235 Возвращает SNew(STextBlock).Text(FText::FromName(*InName))
```

<a id="sym-1057005"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0302

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 238 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0302(TSharedPtr<FName> NewName, ESelectInfo::Type)
```

Лямбда AST · строки 238–246

```
237 Захват лямбды — [WeakThisPtr, InEntry]
239 Объявляет — TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin();
240 Если (SharedThis.IsValid() && InEntry.IsValid() && NewName.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid())
242   Объявляет — SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin();
243   Записывает в InEntry->AccessMode значение Editor.FragmentAccessMap[*NewName]
244   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057006"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0402

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 249 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0402()
```

Лямбда AST · строки 249–259

```
248 Захват лямбды — [InEntry]
250 Выбор ветви — switch (InEntry->AccessMode)
252   Ветка EMassFragmentAccess::ReadOnly
253     Возвращает LOCTEXT("ReadOnly", "ReadOnly")
254   Ветка EMassFragmentAccess::ReadWrite
255     Возвращает LOCTEXT("ReadWrite", "ReadWrite")
256   Ветка default
257     Возвращает LOCTEXT("NoneAccess", "<None>")
```

<a id="sym-1057007"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0502

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 271 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0502(const TSharedPtr<FString>& InItem)
```

Лямбда AST · строки 271–274

```
270 Захват лямбды — []
272 Возвращает SNew(STextBlock) .Text(InItem ? FText::FromString(*InItem) : FText::GetEmpty())
```

<a id="sym-1057008"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0602

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 276 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0602(const TSharedPtr<FString> Value, ESelectInfo::Type)
```

Лямбда AST · строки 276–291

```
275 Захват лямбды — [WeakThisPtr, InEntry]
277 Объявляет — TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin();
278 Если (SharedThis.IsValid() && InEntry.IsValid() && Value.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid())
280   Объявляет — SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin();
281   Если (SharedThis->bShowTags)
283     Записывает в InEntry->StructType значение Editor.TagNamesToTypes[*Value]
285   Иначе
287     Записывает в InEntry->StructType значение Editor.FragmentNamesToTypes[*Value]
289   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057009"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0702

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 296 · function

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0702()
```

Лямбда AST · строки 296–302

```
295 Захват лямбды — [InEntry]
297 Если (InEntry.IsValid() && InEntry->StructType.IsValid())
299   Возвращает InEntry->StructType->GetDisplayNameText()
301 Возвращает LOCTEXT("NoneFragment", "<None>")
```

<a id="sym-1057010"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0802

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 316 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0802(TSharedPtr<FName> NewName, ESelectInfo::Type)
```

Лямбда AST · строки 316–324

```
315 Захват лямбды — [WeakThisPtr, InEntry]
317 Объявляет — TSharedPtr<SQueryEditor::SFragmentSelectorRow> SharedThis = WeakThisPtr.Pin();
318 Если (SharedThis.IsValid() && InEntry.IsValid() && NewName.IsValid() && SharedThis->OwnerRequirementsEditor.IsValid())
320   Объявляет — SQueryEditor& Editor = *SharedThis->OwnerRequirementsEditor.Pin();
321   Записывает в InEntry->Presence значение Editor.FragmentPresenceMap[*NewName]
322   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057011"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0902

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 326 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0902(TSharedPtr<FName> InName)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Возвращает SNew(STextBlock).Text(FText::FromName(*InName))
```

<a id="sym-1057012"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0a02

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 331 · function

```
UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct::__anon93139fff0a02()
```

Лямбда AST · строки 331–344

```
330 Захват лямбды — [InEntry]
332 Если (!InEntry.IsValid())
332   Возвращает LOCTEXT("NonePres", "<None>")
333 Выбор ветви — switch (InEntry->Presence)
335   Ветка EMassFragmentPresence::All
336     Возвращает LOCTEXT("All", "All")
337   Ветка EMassFragmentPresence::Any
338     Возвращает LOCTEXT("Any", "Any")
339   Ветка EMassFragmentPresence::Optional
340     Возвращает LOCTEXT("Optional", "Optional")
341   Ветка default
342     Возвращает LOCTEXT("None", "None")
```

<a id="sym-1057013"></a>

## UE::MassDebugger::SQueryEditor::OnGenerateTagRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 359 · function

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditor::OnGenerateTagRow(TSharedPtr<FFragmentEntry> InEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 359–363

```
361 Объявляет — TSharedPtr<SQueryEditor> SharedThis = StaticCastSharedPtr<SQueryEditor>(AsShared().ToSharedPtr());
362 Возвращает SNew(SFragmentSelectorRow, OwnerTable, InEntry, SharedThis.ToSharedRef(), true)
```

<a id="sym-1057014"></a>

## UE::MassDebugger::SQueryEditor::OnAddFragment

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 365 · function

```
FReply UE::MassDebugger::SQueryEditor::OnAddFragment()
```

AST · строки 365–376

```
367 Объявляет — TSharedPtr<FFragmentEntry> NewFragmentEntry = MakeShared<FFragmentEntry>();
368 Если (AvailableFragmentNames.Num() > 0)
370   Записывает в NewFragmentEntry->StructType значение (FragmentNamesToTypes[*AvailableFragmentNames[0]])
372 Вызывает FragmentEntries.Add(NewFragmentEntry)
373 Вызывает FragmentListView->RequestListRefresh()
374 Вызывает NotifyRequirementsChanged()
375 Возвращает FReply::Handled()
```

<a id="sym-1057015"></a>

## UE::MassDebugger::SQueryEditor::OnRemoveFragment

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 378 · function

```
FReply UE::MassDebugger::SQueryEditor::OnRemoveFragment(TSharedPtr<FFragmentEntry> InEntry)
```

AST · строки 378–384

```
380 Вызывает FragmentEntries.Remove(InEntry)
381 Вызывает FragmentListView->RequestListRefresh()
382 Вызывает NotifyRequirementsChanged()
383 Возвращает FReply::Handled()
```

<a id="sym-1057016"></a>

## UE::MassDebugger::SQueryEditor::OnAddTag

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 386 · function

```
FReply UE::MassDebugger::SQueryEditor::OnAddTag()
```

AST · строки 386–397

```
388 Объявляет — TSharedPtr<FFragmentEntry> NewTagEntry = MakeShared<FFragmentEntry>();
389 Если (AvailableTagNames.Num() > 0)
391   Записывает в NewTagEntry->StructType значение (TagNamesToTypes[*AvailableTagNames[0]])
393 Вызывает TagEntries.Add(NewTagEntry)
394 Вызывает TagListView->RequestListRefresh()
395 Вызывает NotifyRequirementsChanged()
396 Возвращает FReply::Handled()
```

<a id="sym-1057017"></a>

## UE::MassDebugger::SQueryEditor::OnRemoveTag

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 399 · function

```
FReply UE::MassDebugger::SQueryEditor::OnRemoveTag(TSharedPtr<FFragmentEntry> InEntry)
```

AST · строки 399–405

```
401 Вызывает TagEntries.Remove(InEntry)
402 Вызывает TagListView->RequestListRefresh()
403 Вызывает NotifyRequirementsChanged()
404 Возвращает FReply::Handled()
```

<a id="sym-1057018"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentTypeChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 407 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentTypeChanged(TSharedPtr<TWeakObjectPtr<const UScriptStruct>> NewType,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

Границы Ctags · строки 407–415

```
409 Если (Entry.IsValid() && NewType.IsValid() && NewType->Get() && OwnerRequirementsEditor.IsValid())
411   Объявляет — SQueryEditor& Editor = *OwnerRequirementsEditor.Pin();
412   Записывает в Entry->StructType значение NewType->Get()
413   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057019"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentAccessChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 417 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentAccessChanged(EMassFragmentAccess NewAccess,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

Границы Ctags · строки 417–425

```
419 Если (Entry.IsValid() && OwnerRequirementsEditor.IsValid())
421   Объявляет — SQueryEditor& Editor = *OwnerRequirementsEditor.Pin();
422   Записывает в Entry->AccessMode значение NewAccess
423   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057020"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentPresenceChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 427 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentPresenceChanged(EMassFragmentPresence NewPresence,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

Границы Ctags · строки 427–435

```
429 Если (Entry.IsValid() && OwnerRequirementsEditor.IsValid())
431   Объявляет — SQueryEditor& Editor = *OwnerRequirementsEditor.Pin();
432   Записывает в Entry->Presence значение NewPresence
433   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057021"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagTypeChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 437 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagTypeChanged(TSharedPtr<TWeakObjectPtr<const UScriptStruct>> NewType,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

Границы Ctags · строки 437–445

```
439 Если (Entry.IsValid() && NewType.IsValid() && NewType->Get() && OwnerRequirementsEditor.IsValid())
441   Объявляет — SQueryEditor& Editor = *OwnerRequirementsEditor.Pin();
442   Записывает в Entry->StructType значение NewType->Get()
443   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057022"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagPresenceChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 447 · function

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagPresenceChanged(EMassFragmentPresence NewPresence,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

Границы Ctags · строки 447–455

```
449 Если (Entry.IsValid() && OwnerRequirementsEditor.IsValid())
451   Объявляет — SQueryEditor& Editor = *OwnerRequirementsEditor.Pin();
452   Записывает в Entry->Presence значение NewPresence
453   Вызывает Editor.NotifyRequirementsChanged()
```

<a id="sym-1057023"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetFragmentTypeText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 457 · function

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetFragmentTypeText(TSharedPtr<FFragmentEntry> Entry) const
```

Границы Ctags · строки 457–462

```
459 Возвращает Entry.IsValid() && Entry->StructType.IsValid() ? FText::FromName(Entry->StructType->GetFName()) : LOCTEXT("NoneFragment", "<None>")
```

<a id="sym-1057024"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagTypeText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 464 · function

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagTypeText(TSharedPtr<FFragmentEntry> Entry) const
```

Границы Ctags · строки 464–469

```
466 Возвращает Entry.IsValid() && Entry->StructType.IsValid() ? FText::FromName(Entry->StructType->GetFName()) : LOCTEXT("NoneTag", "<None>")
```

<a id="sym-1057025"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagPresenceText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 471 · function

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagPresenceText(TSharedPtr<FFragmentEntry> Entry) const
```

Границы Ctags · строки 471–485

```
473 Если (!Entry.IsValid())
473   Возвращает LOCTEXT("NonePres", "<None>")
474 Выбор ветви — switch (Entry->Presence)
476   Ветка EMassFragmentPresence::All
477     Возвращает LOCTEXT("All", "All")
478   Ветка EMassFragmentPresence::Any
479     Возвращает LOCTEXT("Any", "Any")
480   Ветка EMassFragmentPresence::Optional
481     Возвращает LOCTEXT("Optional", "Optional")
482   Ветка default
483     Возвращает LOCTEXT("None", "None")
```

<a id="sym-1057026"></a>

## UE::MassDebugger::SQueryEditor::NotifyRequirementsChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.cpp, строка 487 · function

```
void UE::MassDebugger::SQueryEditor::NotifyRequirementsChanged()
```

AST · строки 487–495

```
489 Вызывает ApplyChanges()
491 Если (OnRequirementsChanged.IsBound())
493   Вызывает OnRequirementsChanged.Execute(Query)
```

<a id="sym-1057027"></a>

## UE::MassDebugger::DECLARE_DELEGATE_OneParam

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 19 · prototype

```
UE::MassDebugger::DECLARE_DELEGATE_OneParam(FRequirementsChanged,TSharedPtr<FEditableQuery> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FRequirementsChanged,TSharedPtr<FEditableQuery> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1057028"></a>

## UE::MassDebugger::SQueryEditor::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 25 · function

```
UE::MassDebugger::SQueryEditor::SLATE_BEGIN_ARGS(SQueryEditor)
```

AST · строки 25–28

```
26 Инициализирует — : _DebuggerModel() , _InitialRequirements()
28 Пустое тело функции.
```

<a id="sym-1057029"></a>

## UE::MassDebugger::SQueryEditor::SLATE_ARGUMENT

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 29 · prototype

```
UE::MassDebugger::SQueryEditor::SLATE_ARGUMENT(TSharedPtr<FMassDebuggerModel>,DebuggerModel)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1057030"></a>

## UE::MassDebugger::SQueryEditor::SetQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 35 · prototype

```
void UE::MassDebugger::SQueryEditor::SetQuery(TSharedPtr<FEditableQuery> & InQuery)
```

[Разбор связанной реализации](symbols-1057.md#sym-1056998)

<a id="sym-1057031"></a>

## UE::MassDebugger::SQueryEditor::ApplyChanges

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 38 · prototype

```
void UE::MassDebugger::SQueryEditor::ApplyChanges()
```

[Разбор связанной реализации](symbols-1057.md#sym-1056999)

<a id="sym-1057032"></a>

## UE::MassDebugger::SQueryEditor::Load

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 39 · prototype

```
void UE::MassDebugger::SQueryEditor::Load()
```

[Разбор связанной реализации](symbols-1057.md#sym-1057000)

<a id="sym-1057033"></a>

## UE::MassDebugger::SQueryEditor::HandleNameTextCommitted

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 40 · prototype

```
void UE::MassDebugger::SQueryEditor::HandleNameTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057001)

<a id="sym-1057034"></a>

## UE::MassDebugger::SQueryEditor::OnGenerateFragmentRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 42 · prototype

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditor::OnGenerateFragmentRow(TSharedPtr<FFragmentEntry> InEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057002)

<a id="sym-1057035"></a>

## UE::MassDebugger::SQueryEditor::OnGenerateTagRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 44 · prototype

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditor::OnGenerateTagRow(TSharedPtr<FFragmentEntry> InEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057013)

<a id="sym-1057036"></a>

## UE::MassDebugger::SQueryEditor::OnAddFragment

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 46 · prototype

```
FReply UE::MassDebugger::SQueryEditor::OnAddFragment()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057014)

<a id="sym-1057037"></a>

## UE::MassDebugger::SQueryEditor::OnRemoveFragment

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 47 · prototype

```
FReply UE::MassDebugger::SQueryEditor::OnRemoveFragment(TSharedPtr<FFragmentEntry> InEntry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057015)

<a id="sym-1057038"></a>

## UE::MassDebugger::SQueryEditor::OnAddTag

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 49 · prototype

```
FReply UE::MassDebugger::SQueryEditor::OnAddTag()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057016)

<a id="sym-1057039"></a>

## UE::MassDebugger::SQueryEditor::OnRemoveTag

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 50 · prototype

```
FReply UE::MassDebugger::SQueryEditor::OnRemoveTag(TSharedPtr<FFragmentEntry> InEntry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057017)

<a id="sym-1057040"></a>

## UE::MassDebugger::SQueryEditor::NotifyRequirementsChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 52 · prototype

```
void UE::MassDebugger::SQueryEditor::NotifyRequirementsChanged()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057026)

<a id="sym-1057041"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 72 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable,const TSharedPtr<FFragmentEntry> & InEntry,TSharedRef<SQueryEditor> InOwnerRequirementsEditor,bool bInShowTags)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057003)

<a id="sym-1057042"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentTypeChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 76 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentTypeChanged(TSharedPtr<TWeakObjectPtr<const UScriptStruct>> NewType,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057018)

<a id="sym-1057043"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentAccessChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 77 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentAccessChanged(EMassFragmentAccess NewAccess,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057019)

<a id="sym-1057044"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentPresenceChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 78 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnFragmentPresenceChanged(EMassFragmentPresence NewPresence,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057020)

<a id="sym-1057045"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagTypeChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 79 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagTypeChanged(TSharedPtr<TWeakObjectPtr<const UScriptStruct>> NewType,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057021)

<a id="sym-1057046"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagPresenceChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 80 · prototype

```
void UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::OnTagPresenceChanged(EMassFragmentPresence NewPresence,ESelectInfo::Type,TSharedPtr<FFragmentEntry> Entry)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057022)

<a id="sym-1057047"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetFragmentTypeText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 82 · prototype

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetFragmentTypeText(TSharedPtr<FFragmentEntry> Entry) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057023)

<a id="sym-1057048"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagTypeText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 83 · prototype

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagTypeText(TSharedPtr<FFragmentEntry> Entry) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057024)

<a id="sym-1057049"></a>

## UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagPresenceText

Source/Editor/MassEntityDebugger/Private/SMassQueryEditor.h, строка 84 · prototype

```
FText UE::MassDebugger::SQueryEditor::SFragmentSelectorRow::GetTagPresenceText(TSharedPtr<FFragmentEntry> Entry) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057025)

<a id="sym-1057050"></a>

## UE::MassDebugger::SQueryEditorView::Construct

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 21 · function

```
void UE::MassDebugger::SQueryEditorView::Construct(const FArguments & InArgs,TSharedRef<FMassDebuggerModel> InDebuggerModel)
```

AST · строки 21–144

```
23 Записывает в DebuggerModel значение InDebuggerModel
24 Вызывает InDebuggerModel->OnRefreshDelegate.AddSP(this, &SQueryEditorView::OnRefresh)
25 Вызывает InDebuggerModel->OnQueriesChangedDelegate.AddSP(this, &SQueryEditorView::OnRefresh)
27 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(4) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton) .OnClicked(this, &SQueryEditorView::OnSaveQuery) .ToolTipText(LOCTEXT("SaveQuery_Tooltip", "Save selected query")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Save")) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton) .OnClicked(this, &SQueryEditorView::OnSaveAllQueries) .ToolTipText(LOCTEXT("SaveAllQueries_Tooltip", "Save all queries")) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.SaveModified")) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton) .OnClicked(this, &SQueryEditorView::OnCopyQuery) .ToolTipText(LOCTEXT("CopyQuery_Tooltip", "Copy selected query as JSON")) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Copy")) ] ] + SHorizontalBox::Slot().AutoWidth().Padding(2) [ SNew(SButton) .OnClicked(this, &SQueryEditorView::OnPasteQuery) .ToolTipText(LOCTEXT("PasteQuery_Tooltip", "Paste JSON from clipboard as new query")) .Content() [ SNew(SImage) .Image(FAppStyle::GetBrush("GenericCommands.Paste")) ] ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SButton) .Text(LOCTEXT("AddQuery", "Add Query")) .OnClicked(this, &SQueryEditorView::OnAddQuery) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SNew(SSeparator) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(2) [ SAssignNew(QueryListView, SListView<TSharedPtr<FEditableQuery>>) .ListItemsSource(&InDebuggerModel->QueryList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SQueryEditorView::OnGenerateQueryRow) .OnSelectionChanged_Lambda([this, WeakModel = InDebuggerModel.ToWeakPtr()](TSharedPtr<FEditableQuery> InQuery, ESelectInfo::Type InSelectType) { if(TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin()) { if (!InQuery.IsValid()) { if (SelectedQuery.IsValid() && Model->QueryList.Contains(SelectedQuery)) { QueryListView->SetSelection(SelectedQuery); } else { SelectedQuery = Model->QueryList.Num() > 0 ? Model->QueryList[0] : InQuery; QueryEditor->SetQuery(SelectedQuery); } } else { SelectedQuery = InQuery; QueryEditor->SetQuery(SelectedQuery); } } }) ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4) [ SAssignNew(QueryEditor, SQueryEditor) .DebuggerModel(InDebuggerModel) .InitialRequirements(FMassFragmentRequirements()) .OnRequirementsChanged(this, &SQueryEditorView::OnRequirementsChanged) ] ]
143 Вызывает InDebuggerModel->RegisterQueryEditor(SharedThis(this))
```

<a id="sym-1057051"></a>

## UE::MassDebugger::SQueryEditorView::Construct::__anond2e9113a0102

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 108 · function

```
UE::MassDebugger::SQueryEditorView::Construct::__anond2e9113a0102(TSharedPtr<FEditableQuery> InQuery, ESelectInfo::Type InSelectType)
```

Лямбда AST · строки 108–129

```
107 Захват лямбды — [this, WeakModel = InDebuggerModel.ToWeakPtr()]
109 Если (TSharedPtr<FMassDebuggerModel> Model = WeakModel.Pin())
111   Если (!InQuery.IsValid())
113     Если (SelectedQuery.IsValid() && Model->QueryList.Contains(SelectedQuery))
115       Вызывает QueryListView->SetSelection(SelectedQuery)
117     Иначе
119       Записывает в SelectedQuery значение Model->QueryList.Num() > 0 ? Model->QueryList[0] : InQuery
120       Вызывает QueryEditor->SetQuery(SelectedQuery)
123   Иначе
125     Записывает в SelectedQuery значение InQuery
126     Вызывает QueryEditor->SetQuery(SelectedQuery)
```

<a id="sym-1057052"></a>

## UE::MassDebugger::SQueryEditorView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 146 · function

```
void UE::MassDebugger::SQueryEditorView::OnRefresh()
```

AST · строки 146–152

```
148 Если (QueryListView.IsValid())
150   Вызывает QueryListView->RequestListRefresh()
```

<a id="sym-1057053"></a>

## UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 154 · function

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow(TSharedPtr<FEditableQuery> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 154–193

```
156 Возвращает SNew(STableRow<TSharedPtr<FEditableQuery>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.3f) .VAlign(VAlign_Center) .Padding(2) [ SNew(STextBlock) .Text_Lambda([InItem]() { return InItem.IsValid() ? FText::FromString(InItem->Name) : FText::GetEmpty(); }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .Text(LOCTEXT("ViewEntities", "View Entities")) .OnClicked(this, &SQueryEditorView::OnViewEntities, InItem) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2) [ SNew(SButton) .OnClicked(this, &SQueryEditorView::OnDeleteQuery, InItem) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
```

<a id="sym-1057054"></a>

## UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow::__anond2e9113a0202

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 166 · function

```
UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow::__anond2e9113a0202()
```

Лямбда AST · строки 166–170

```
165 Захват лямбды — [InItem]
167 Возвращает InItem.IsValid() ? FText::FromString(InItem->Name) : FText::GetEmpty()
```

<a id="sym-1057055"></a>

## UE::MassDebugger::SQueryEditorView::OnAddQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 195 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnAddQuery()
```

AST · строки 195–212

```
197 Объявляет — TSharedPtr<FEditableQuery> NewQuery = MakeShared<FEditableQuery>();
198 Записывает в NewQuery->Name значение TEXT("NewQuery")
200 Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
202   Вызывает Model->QueryList.Add(NewQuery)
203   Если (QueryListView.IsValid())
205     Вызывает QueryListView->RequestListRefresh()
206     Вызывает QueryListView->SetSelection(NewQuery)
207     Вызывает QueryListView->RequestScrollIntoView(NewQuery)
209   Вызывает Model->RefreshQueries()
211 Возвращает FReply::Handled()
```

<a id="sym-1057056"></a>

## UE::MassDebugger::SQueryEditorView::OnDeleteQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 214 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnDeleteQuery(TSharedPtr<FEditableQuery> InItem)
```

AST · строки 214–232

```
216 Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
218   Вызывает Model->QueryList.Remove(InItem)
219   Если (QueryListView.IsValid())
221     Вызывает QueryListView->RequestListRefresh()
224   Если (SelectedQuery == InItem && QueryEditor.IsValid())
226     Вызывает SelectedQuery.Reset()
227     Вызывает QueryEditor->SetQuery(SelectedQuery)
229   Вызывает Model->RefreshQueries()
231 Возвращает FReply::Handled()
```

<a id="sym-1057057"></a>

## UE::MassDebugger::SQueryEditorView::OnEditQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 234 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnEditQuery(TSharedPtr<FEditableQuery> InItem)
```

AST · строки 234–245

```
236 Если (!InItem.IsValid() || !QueryEditor.IsValid())
238   Возвращает FReply::Unhandled()
241 Записывает в SelectedQuery значение InItem
243 Вызывает QueryEditor->SetQuery(SelectedQuery)
244 Возвращает FReply::Handled()
```

<a id="sym-1057058"></a>

## UE::MassDebugger::SQueryEditorView::OnViewEntities

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 247 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnViewEntities(TSharedPtr<FEditableQuery> InItem)
```

AST · строки 247–256

```
249 Объявляет — TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin();
250 Если (InItem.IsValid() && Model.IsValid() && !Model->IsStale())
252   Объявляет — FMassEntityQuery Query = InItem->BuildEntityQuery(Model->Environment->GetMutableEntityManager().ToSharedRef());
253   Вызывает Model->ShowEntitiesView(0, Query)
255 Возвращает FReply::Handled()
```

<a id="sym-1057059"></a>

## UE::MassDebugger::SQueryEditorView::OnRequirementsChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 258 · function

```
void UE::MassDebugger::SQueryEditorView::OnRequirementsChanged(TSharedPtr<FEditableQuery> & Query)
```

AST · строки 258–260

```
259 Пустое тело функции.
```

<a id="sym-1057060"></a>

## UE::MassDebugger::SQueryEditorView::ShowQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 262 · function

```
void UE::MassDebugger::SQueryEditorView::ShowQuery(const FMassEntityQuery & InQuery,const FString & InQueryName)
```

AST · строки 262–278

```
264 Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
266   Объявляет — TSharedPtr<FEditableQuery> NewQuery = MakeShared<FEditableQuery>();
267   Записывает в NewQuery->Name значение InQueryName
268   Вызывает NewQuery->InitFromEntityQuery(InQuery, *Model)
269   Вызывает Model->QueryList.Add(NewQuery)
270   Если (QueryListView.IsValid())
272     Вызывает QueryListView->RequestListRefresh()
273     Вызывает QueryListView->SetSelection(NewQuery)
274     Вызывает QueryListView->RequestScrollIntoView(NewQuery)
276   Вызывает Model->RefreshQueries()
```

<a id="sym-1057061"></a>

## UE::MassDebugger::SQueryEditorView::OnSaveQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 280 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnSaveQuery()
```

AST · строки 280–331

```
282 Если (!SelectedQuery.IsValid())
284   Возвращает FReply::Handled()
287 Объявляет — const FString FileName = TEXT("Queries.json");
288 Объявляет — const FString SavedDir = FPaths::ProjectSavedDir() / TEXT("MassDebugger");
289 Вызывает IFileManager::Get().MakeDirectory(*SavedDir, true)
290 Объявляет — const FString FullPath = SavedDir / FileName;
292 Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
293 Объявляет — TArray<TSharedPtr<FJsonValue>> QueriesArray;
294 Если (FPaths::FileExists(FullPath))
296   Объявляет — FString Existing;
297   Вызывает FFileHelper::LoadFileToString(Existing, *FullPath)
298   Объявляет — TSharedPtr<FJsonObject> Loaded;
299   Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Existing);
300   Если (FJsonSerializer::Deserialize(Reader, Loaded) && Loaded.IsValid())
302     Объявляет — const TArray<TSharedPtr<FJsonValue>>* QueriesArrayJson;
302     Операция — ;
303     Вызывает Loaded->TryGetArrayField(TEXT("Queries"), QueriesArrayJson)
307 Объявляет — const TSharedPtr<FJsonObject> SelJson = SelectedQuery->SerializeToJson();
308 Объявляет — bool bReplaced = false;
309 Цикл — for (int32 i = 0; i < QueriesArray.Num(); ++i)
311   Если (QueriesArray[i]->AsObject()->GetStringField(TEXT("Name")) == SelectedQuery->Name)
313     Записывает в QueriesArray[i] значение MakeShared<FJsonValueObject>(SelJson)
314     Записывает в bReplaced значение true
315     Выходит из ближайшего цикла или switch — break;
318 Если (!bReplaced)
320   Вызывает QueriesArray.Add(MakeShared<FJsonValueObject>(SelJson))
323 Вызывает RootObject->SetArrayField(TEXT("Queries"), QueriesArray)
325 Объявляет — FString OutString;
326 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutString);
327 Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
328 Вызывает FFileHelper::SaveStringToFile(OutString, *FullPath)
330 Возвращает FReply::Handled()
```

<a id="sym-1057062"></a>

## UE::MassDebugger::SQueryEditorView::OnSaveAllQueries

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 333 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnSaveAllQueries()
```

AST · строки 333–356

```
335 Если (TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin())
337   Объявляет — const FString FileName = TEXT("Queries.json");
338   Объявляет — const FString SavedDir = FPaths::ProjectSavedDir() / TEXT("MassDebugger");
339   Вызывает IFileManager::Get().MakeDirectory(*SavedDir, /*Tree=*/true)
340   Объявляет — const FString FullPath = SavedDir / FileName;
342   Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShared<FJsonObject>();
343   Объявляет — TArray<TSharedPtr<FJsonValue>> QueriesArray;
344   Перебор — for (TSharedPtr<FEditableQuery>& Query : Model->QueryList)
346     Вызывает QueriesArray.Add(MakeShared<FJsonValueObject>(Query->SerializeToJson()))
348   Вызывает RootObject->SetArrayField(TEXT("Queries"), MoveTemp(QueriesArray))
350   Объявляет — FString OutString;
351   Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&OutString);
352   Вызывает FJsonSerializer::Serialize(RootObject.ToSharedRef(), Writer)
353   Вызывает FFileHelper::SaveStringToFile(OutString, *FullPath)
355 Возвращает FReply::Handled()
```

<a id="sym-1057063"></a>

## UE::MassDebugger::SQueryEditorView::OnCopyQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 358 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnCopyQuery()
```

AST · строки 358–371

```
360 Если (!SelectedQuery.IsValid())
362   Возвращает FReply::Handled()
365 Объявляет — FString JsonString;
366 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&JsonString);
367 Вызывает FJsonSerializer::Serialize(SelectedQuery->SerializeToJson().ToSharedRef(), Writer)
369 Вызывает FPlatformApplicationMisc::ClipboardCopy(*JsonString)
370 Возвращает FReply::Handled()
```

<a id="sym-1057064"></a>

## UE::MassDebugger::SQueryEditorView::OnPasteQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 373 · function

```
FReply UE::MassDebugger::SQueryEditorView::OnPasteQuery()
```

AST · строки 373–393

```
375 Объявляет — TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin();
377 Объявляет — FString ClipboardText;
378 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
380 Объявляет — TSharedPtr<FEditableQuery> NewQuery = MakeShared<FEditableQuery>();
381 Если (Model && NewQuery->DeserializeFromJsonString(ClipboardText))
383   Вызывает Model->QueryList.Add(NewQuery)
384   Если (QueryListView.IsValid())
386     Вызывает QueryListView->RequestListRefresh()
387     Вызывает QueryListView->SetSelection(NewQuery)
388     Вызывает QueryListView->RequestScrollIntoView(NewQuery)
390   Вызывает Model->RefreshQueries()
392 Возвращает FReply::Handled()
```

<a id="sym-1057065"></a>

## UE::MassDebugger::SQueryEditorView::OnQueriesChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.cpp, строка 395 · function

```
void UE::MassDebugger::SQueryEditorView::OnQueriesChanged()
```

AST · строки 395–421

```
397 Объявляет — TSharedPtr<FMassDebuggerModel> Model = DebuggerModel.Pin();
398 Если (!Model)
400   Завершает вызов без значения
403 Если (QueryListView.IsValid())
405   Вызывает QueryListView->RequestListRefresh()
408 Если (Model->QueryList.Num() > 0)
410   Записывает в SelectedQuery значение Model->QueryList[0]
411   Вызывает QueryListView->SetSelection(SelectedQuery)
413 Иначе
415   Вызывает SelectedQuery.Reset()
417 Если (QueryEditor.IsValid())
419   Вызывает QueryEditor->SetQuery(SelectedQuery)
```

<a id="sym-1057066"></a>

## UE::MassDebugger::SQueryEditorView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 17 · function

```
UE::MassDebugger::SQueryEditorView::SLATE_BEGIN_ARGS(SQueryEditorView)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1057067"></a>

## UE::MassDebugger::SQueryEditorView::SLATE_END_ARGS

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 18 · prototype

```
UE::MassDebugger::SQueryEditorView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1057068"></a>

## UE::MassDebugger::SQueryEditorView::OnRefresh

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 23 · prototype

```
void UE::MassDebugger::SQueryEditorView::OnRefresh()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057052)

Комментарий исходника

```
~SMassDebuggerViewBase interface
```

<a id="sym-1057069"></a>

## UE::MassDebugger::SQueryEditorView::OnProcessorsSelected

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 24 · function

```
void UE::MassDebugger::SQueryEditorView::OnProcessorsSelected(TConstArrayView<TSharedPtr<FMassDebuggerProcessorData>> SelectedProcessors,ESelectInfo::Type SelectInfo)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-1057070"></a>

## UE::MassDebugger::SQueryEditorView::OnArchetypesSelected

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 26 · function

```
void UE::MassDebugger::SQueryEditorView::OnArchetypesSelected(TConstArrayView<TSharedPtr<FMassDebuggerArchetypeData>> SelectedArchetypes,ESelectInfo::Type SelectInfo)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1057071"></a>

## UE::MassDebugger::SQueryEditorView::ShowQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 29 · prototype

```
void UE::MassDebugger::SQueryEditorView::ShowQuery(const FMassEntityQuery & InQuery,const FString & InQueryName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057060)

<a id="sym-1057072"></a>

## UE::MassDebugger::SQueryEditorView::OnSaveQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 31 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnSaveQuery()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057061)

<a id="sym-1057073"></a>

## UE::MassDebugger::SQueryEditorView::OnSaveAllQueries

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 32 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnSaveAllQueries()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057062)

<a id="sym-1057074"></a>

## UE::MassDebugger::SQueryEditorView::OnCopyQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 33 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnCopyQuery()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057063)

<a id="sym-1057075"></a>

## UE::MassDebugger::SQueryEditorView::OnPasteQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 34 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnPasteQuery()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057064)

<a id="sym-1057076"></a>

## UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 44 · prototype

```
TSharedRef<ITableRow> UE::MassDebugger::SQueryEditorView::OnGenerateQueryRow(TSharedPtr<FEditableQuery> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057053)

<a id="sym-1057077"></a>

## UE::MassDebugger::SQueryEditorView::OnAddQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 45 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnAddQuery()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057055)

<a id="sym-1057078"></a>

## UE::MassDebugger::SQueryEditorView::OnDeleteQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 46 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnDeleteQuery(TSharedPtr<FEditableQuery> InItem)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057056)

<a id="sym-1057079"></a>

## UE::MassDebugger::SQueryEditorView::OnEditQuery

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 47 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnEditQuery(TSharedPtr<FEditableQuery> InItem)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057057)

<a id="sym-1057080"></a>

## UE::MassDebugger::SQueryEditorView::OnViewEntities

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 48 · prototype

```
FReply UE::MassDebugger::SQueryEditorView::OnViewEntities(TSharedPtr<FEditableQuery> InItem)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057058)

<a id="sym-1057081"></a>

## UE::MassDebugger::SQueryEditorView::OnRequirementsChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 49 · prototype

```
void UE::MassDebugger::SQueryEditorView::OnRequirementsChanged(TSharedPtr<FEditableQuery> & Query)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057059)

<a id="sym-1057082"></a>

## UE::MassDebugger::SQueryEditorView::OnQueriesChanged

Source/Editor/MassEntityDebugger/Private/SMassQueryEditorView.h, строка 50 · prototype

```
void UE::MassDebugger::SQueryEditorView::OnQueriesChanged()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057065)

<a id="sym-1057083"></a>

## IMassDebuggerModule::Get

Source/Editor/MassEntityDebugger/Public/IMassDebuggerModule.h, строка 21 · function

```
IMassDebuggerModule & IMassDebuggerModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IMassDebuggerModule>("MassEntityDebugger")
```

<a id="sym-1057084"></a>

## IMassDebuggerModule::IsAvailable

Source/Editor/MassEntityDebugger/Public/IMassDebuggerModule.h, строка 31 · function

```
bool IMassDebuggerModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("MassEntityDebugger")
```

<a id="sym-1057085"></a>

## FMassEntityEditorStyle::InContent

Source/Editor/MassEntityEditor/Private/MassEditorStyle.cpp, строка 16 · function

```
FString FMassEntityEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 16–20

```
18 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("MassEntityEditorModule"))->GetContentDir() / TEXT("Slate");
19 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-1057086"></a>

## FMassEntityEditorStyle::Initialize

Source/Editor/MassEntityEditor/Private/MassEditorStyle.cpp, строка 22 · function

```
void FMassEntityEditorStyle::Initialize()
```

AST · строки 22–112

```
24 Если (StyleSet.IsValid())
26   Завершает вызов без значения
29 Объявляет — const FVector2f Icon8x8(8.0f, 8.0f);
30 Объявляет — const FVector2f Icon16x16(16.0f, 16.0f);
32 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(GetStyleSetName())
34 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
35 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
37 Объявляет — const FScrollBarStyle ScrollBar = FAppStyle::GetWidgetStyle<FScrollBarStyle>("ScrollBar");
38 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
42 Объявляет — FTextBlockStyle StateIcon = FTextBlockStyle(NormalText) .SetFont(FAppStyle::Get().GetFontStyle("FontAwesome.12")) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f, 0.5f));
45 Вызывает StyleSet->Set("Mass.Icon", StateIcon)
47 Объявляет — FTextBlockStyle StateTitle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 12)) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f));
50 Вызывает StyleSet->Set("Mass.State.Title", StateTitle)
52 Объявляет — FEditableTextBoxStyle StateTitleEditableText = FEditableTextBoxStyle() .SetTextStyle(NormalText) .SetFont(DEFAULT_FONT("Bold", 10)) .SetBackgroundImageNormal(BOX_BRUSH("Common/TextBox", FMargin(4.0f / 16.0f))) .SetBackgroundImageHovered(BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageFocused(BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageReadOnly(BOX_BRUSH("Common/TextBox_ReadOnly", FMargin(4.0f / 16.0f))) .SetScrollBarStyle(ScrollBar);
60 Вызывает StyleSet->Set("Mass.State.TitleEditableText", StateTitleEditableText)
62 Вызывает StyleSet->Set("Mass.State.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(StateTitle) .SetEditableTextBoxStyle(StateTitleEditableText))
69 Объявляет — FTextBlockStyle TaskTitle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 11)) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f));
72 Вызывает StyleSet->Set("Mass.Task.Title", TaskTitle)
74 Объявляет — FEditableTextBoxStyle TaskTitleEditableText = FEditableTextBoxStyle() .SetTextStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 9)) .SetBackgroundImageNormal(BOX_BRUSH("Common/TextBox", FMargin(4.0f / 16.0f))) .SetBackgroundImageHovered(BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageFocused(BOX_BRUSH("Common/TextBox_Hovered", FMargin(4.0f / 16.0f))) .SetBackgroundImageReadOnly(BOX_BRUSH("Common/TextBox_ReadOnly", FMargin(4.0f / 16.0f))) .SetScrollBarStyle(ScrollBar);
82 Вызывает StyleSet->Set("Mass.Task.TitleEditableText", TaskTitleEditableText)
84 Вызывает StyleSet->Set("Mass.Task.TitleInlineEditableText", FInlineEditableTextBlockStyle() .SetTextStyle(TaskTitle) .SetEditableTextBoxStyle(TaskTitleEditableText))
91 Объявляет — FTextBlockStyle StateTitle = FTextBlockStyle(NormalText) .SetFont(DEFAULT_FONT("Regular", 10)) .SetColorAndOpacity(FLinearColor(230.0f / 255.0f, 230.0f / 255.0f, 230.0f / 255.0f));
94 Вызывает StyleSet->Set("Mass.Details", StateTitle)
97 Объявляет — const FLinearColor SelectionColor = FColor(0, 0, 0, 32);
98 Объявляет — const FTableRowStyle& NormalTableRowStyle = FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row");
99 Вызывает StyleSet->Set("Mass.Selection", FTableRowStyle(NormalTableRowStyle) .SetActiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetActiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetInactiveBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetInactiveHoveredBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) .SetSelectorFocusedBrush(IMAGE_BRUSH("Common/Selection", Icon8x8, SelectionColor)) )
109 Вызывает StyleSet->Set("ClassIcon.MassEntityHandle", new IMAGE_BRUSH_SVG("Icons/AssetIcons/MassEntityHandle_16", Icon16x16))
111 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-1057087"></a>

## FMassEntityEditorStyle::Shutdown

Source/Editor/MassEntityEditor/Private/MassEditorStyle.cpp, строка 117 · function

```
void FMassEntityEditorStyle::Shutdown()
```

AST · строки 117–125

```
119 Если (StyleSet.IsValid())
121   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
122   Вызывает ensure(StyleSet.IsUnique())
123   Вызывает StyleSet.Reset()
```

<a id="sym-1057088"></a>

## FMassEntityEditorStyle::GetStyleSetName

Source/Editor/MassEntityEditor/Private/MassEditorStyle.cpp, строка 127 · function

```
FName FMassEntityEditorStyle::GetStyleSetName()
```

AST · строки 127–131

```
129 Объявляет — static FName StyleName("MassEntityEditorStyle");
130 Возвращает StyleName
```

<a id="sym-1057089"></a>

## FMassEditorNotification::Show

Source/Editor/MassEntityEditor/Private/MassEntityEditor.cpp, строка 11 · function

```
void FMassEditorNotification::Show()
```

AST · строки 11–32

```
13 Объявляет — FMessageLog MessageLog(UE::Mass::Editor::MessageLogPageName);
15 Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(Severity)) ->AddToken(FTextToken::Create(Message))
18 Если (bIncludeSeeOutputLogForDetails)
20   Вызывает MessageLog.AddMessage(FTokenizedMessage::Create(EMessageSeverity::Info)) ->AddToken(FActionToken::Create(LOCTEXT("MassSeeLogForDetails", "See the log for more details.") , LOCTEXT("MassSeeLogForDetailsTooltip", "Open the Output Log tab.") , FOnActionTokenExecuted::CreateLambda([]() { FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog")); })) )
31 Вызывает MessageLog.Notify(Message, EMessageSeverity::Info, /*bForce=*/true)
```

<a id="sym-1057090"></a>

## FMassEditorNotification::Show::__anonc99327950102

Source/Editor/MassEntityEditor/Private/MassEntityEditor.cpp, строка 24 · function

```
FMassEditorNotification::Show::__anonc99327950102()
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FName("OutputLog"))
```

<a id="sym-1057091"></a>

## IMPLEMENT_MODULE

Source/Editor/MassEntityEditor/Private/MassEntityEditorModule.cpp, строка 21 · function

```
IMPLEMENT_MODULE(FMassEntityEditorModule,MassEntityEditor)
```

Границы Ctags · строки 21–52

```
25 Объявляет — using namespace UE::Mass;
27 Записывает в MenuExtensibilityManager значение MakeShareable(new FExtensibilityManager)
28 Записывает в ToolBarExtensibilityManager значение MakeShareable(new FExtensibilityManager)
30 Вызывает FMassEntityEditorStyle::Initialize()
32 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
33   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
34   Объявляет — FMessageLogInitializationOptions InitOptions;
35   Записывает в InitOptions.bShowPages значение true
36   Записывает в InitOptions.bShowFilters значение true
37   Вызывает MessageLogModule.RegisterLogListing(Editor::MessageLogPageName , FText::FromName(Editor::MessageLogPageName), InitOptions)
40   Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddStatic(&FMassEntityEditorModule::OnWorldCleanup)
42   Вызывает FModuleManager::Get().LoadModule("MassEntityDebugger")
46 Записывает в RuntimeExtension значение MakeUnique<FMassRewindDebuggerRuntimeExtension>()
47 Записывает в EntityTrackCreator значение MakeUnique<Trace::FEntityTrackCreator>()
49 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
50 Вызывает ModularFeatures.RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RuntimeExtension.Get())
51 Вызывает ModularFeatures.RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, EntityTrackCreator.Get())
```

<a id="sym-1057092"></a>

## FMassEntityEditorModule::ShutdownModule

Source/Editor/MassEntityEditor/Private/MassEntityEditorModule.cpp, строка 54 · function

```
void FMassEntityEditorModule::ShutdownModule()
```

AST · строки 54–79

```
56 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
59 Если (RuntimeExtension.IsValid())
61   Вызывает ModularFeatures.UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, RuntimeExtension.Get())
63 Если (EntityTrackCreator.IsValid())
65   Вызывает ModularFeatures.UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, EntityTrackCreator.Get())
67 Вызывает RuntimeExtension.Reset()
68 Вызывает EntityTrackCreator.Reset()
70 Вызывает ProcessorClassCache.Reset()
71 Вызывает MenuExtensibilityManager.Reset()
72 Вызывает ToolBarExtensibilityManager.Reset()
74 Вызывает FMassEntityEditorStyle::Shutdown()
76 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
77   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
```

<a id="sym-1057093"></a>

## FMassEntityEditorModule::OnWorldCleanup

Source/Editor/MassEntityEditor/Private/MassEntityEditorModule.cpp, строка 82 · function

```
void FMassEntityEditorModule::OnWorldCleanup(UWorld *,bool,bool)
```

AST · строки 82–86

```
85 Вызывает FMessageLog(UE::Mass::Editor::MessageLogPageName).NewPage(FText::FromName(UE::Mass::Editor::MessageLogPageName))
```

<a id="sym-1057094"></a>

## UE::Mass::FMassEditorPhaseTickTask::FMassEditorPhaseTickTask

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 15 · function

```
UE::Mass::FMassEditorPhaseTickTask::FMassEditorPhaseTickTask(const TSharedRef<FMassProcessingPhaseManager> & InPhaseManager,const EMassProcessingPhase InPhase,const float InDeltaTime)
```

AST · строки 15–20

```
16 Инициализирует — : PhaseManager(InPhaseManager) , Phase(InPhase) , DeltaTime(InDeltaTime)
19 Пустое тело функции.
```

<a id="sym-1057095"></a>

## UE::Mass::FMassEditorPhaseTickTask::GetStatId

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 22 · function

```
TStatId UE::Mass::FMassEditorPhaseTickTask::GetStatId()
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMassEditorPhaseTickTask, STATGROUP_TaskGraphTasks. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMassEditorPhaseTickTask, STATGROUP_TaskGraphTasks)
```

<a id="sym-1057096"></a>

## UE::Mass::FMassEditorPhaseTickTask::GetDesiredThread

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 27 · function

```
ENamedThreads::Type UE::Mass::FMassEditorPhaseTickTask::GetDesiredThread()
```

AST · строки 27–27

```
27 Возвращает ENamedThreads::GameThread
```

<a id="sym-1057097"></a>

## UE::Mass::FMassEditorPhaseTickTask::GetSubsequentsMode

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 28 · function

```
ESubsequentsMode::Type UE::Mass::FMassEditorPhaseTickTask::GetSubsequentsMode()
```

AST · строки 28–28

```
28 Возвращает ESubsequentsMode::TrackSubsequents
```

<a id="sym-1057098"></a>

## UE::Mass::FMassEditorPhaseTickTask::DoTask

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 30 · function

```
void UE::Mass::FMassEditorPhaseTickTask::DoTask(ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 30–35

```
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMassEditorPhaseTickTask)
34 Вызывает PhaseManager->TriggerPhase(Phase, DeltaTime, MyCompletionGraphEvent)
```

<a id="sym-1057099"></a>

## UE::Mass::FMassEditorTickFunction::FMassEditorTickFunction

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 44 · function

```
UE::Mass::FMassEditorTickFunction::FMassEditorTickFunction(UMassEntityEditorSubsystem & InOwner)
```

AST · строки 44–46

```
45 Инициализирует — : Owner(InOwner)
46 Пустое тело функции.
```

<a id="sym-1057100"></a>

## UE::Mass::FMassEditorTickFunction::Tick

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 49 · function

```
void UE::Mass::FMassEditorTickFunction::Tick(float DeltaTime)
```

Передаёт управление Owner.Tick с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Owner.Tick(DeltaTime)
```

<a id="sym-1057101"></a>

## UE::Mass::FMassEditorTickFunction::GetTickableTickType

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 54 · function

```
ETickableTickType UE::Mass::FMassEditorTickFunction::GetTickableTickType() const
```

AST · строки 54–57

```
56 Возвращает ETickableTickType::Always
```

<a id="sym-1057102"></a>

## UE::Mass::FMassEditorTickFunction::GetStatId

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 59 · function

```
TStatId UE::Mass::FMassEditorTickFunction::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMassEditorTickFunction, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMassEditorTickFunction, STATGROUP_Tickables)
```

<a id="sym-1057103"></a>

## UMassEntityEditorSubsystem::UMassEntityEditorSubsystem

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 73 · function

```
UMassEntityEditorSubsystem::UMassEntityEditorSubsystem()
```

AST · строки 73–80

```
74 Инициализирует — : EntityManager(MakeShareable(new FMassEntityManager(this))) // we explicitly configure FMassProcessingPhaseManager to be in Editor mode since in this context we will not // get a valid UWorld to deduce that - this subsystem runs for the editor itself, not for worlds loaded in the editor. , PhaseManager(new FMassProcessingPhaseManager(EProcessorExecutionFlags::Editor))
78 Пустое тело функции.
```

<a id="sym-1057104"></a>

## UMassEntityEditorSubsystem::~UMassEntityEditorSubsystem

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 82 · function

```
UMassEntityEditorSubsystem::~UMassEntityEditorSubsystem()
```

AST · строки 82–89

```
84 Если (EditorTickFunction)
86   Вызывает UE_LOGF(LogMass, Warning, "UMassEntityEditorSubsystem::EditorTickFunction still valid in the destructor indicating that UMassEntityEditorSubsystem::Deinitialize had not been called")
87   Вызывает StopAndCleanUp()
```

<a id="sym-1057105"></a>

## UMassEntityEditorSubsystem::Get

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 91 · function

```
UMassEntityEditorSubsystem * UMassEntityEditorSubsystem::Get()
```

AST · строки 91–94

```
93 Возвращает GEngine ? GEngine->GetEngineSubsystem<UMassEntityEditorSubsystem>() : nullptr
```

<a id="sym-1057106"></a>

## UMassEntityEditorSubsystem::Initialize

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 96 · function

```
void UMassEntityEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 96–110

```
98 Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
99 Вызывает check(Settings)
100 Если (Settings->IsInitialized2())
102   Вызывает InitializeMassInternals()
104 Иначе
106   Записывает в OnSettingsInitializedHandle значение Settings->GetOnInitialized().AddUObject(this, &UMassEntityEditorSubsystem::InitializeMassInternals)
109 Вызывает Super::Initialize(Collection)
```

<a id="sym-1057107"></a>

## UMassEntityEditorSubsystem::Deinitialize

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 112 · function

```
void UMassEntityEditorSubsystem::Deinitialize()
```

AST · строки 112–116

```
114 Вызывает StopAndCleanUp()
115 Вызывает Super::Deinitialize()
```

<a id="sym-1057108"></a>

## UMassEntityEditorSubsystem::ShouldCreateSubsystem

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 118 · function

```
bool UMassEntityEditorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 118–125

```
120 Ветка препроцессора — #if WITH_EDITOR
121   Возвращает true
122   Ветка препроцессора — #else
123     Возвращает false
```

<a id="sym-1057109"></a>

## UMassEntityEditorSubsystem::InitializeMassInternals

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 127 · function

```
void UMassEntityEditorSubsystem::InitializeMassInternals()
```

AST · строки 127–156

```
133 Записывает в EditorTickFunction значение new UE::Mass::FMassEditorTickFunction(*this)
135 Объявляет — FMassEntityManagerStorageInitParams InitParams;
136 Вызывает InitParams.Emplace<FMassEntityManager_InitParams_Concurrent>( FMassEntityManager_InitParams_Concurrent { .MaxEntityCount = 1llu << 28, .MaxEntitiesPerPage = 1 << 16 })
142 Вызывает EntityManager->Initialize(InitParams)
145 Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
146 Вызывает check(Settings)
147 Объявляет — TConstArrayView<FMassProcessingPhaseConfig> MainPhasesConfig = Settings->GetProcessingPhasesConfig();
148 Цикл — for (int PhaseIndex = 0; PhaseIndex < (int)EMassProcessingPhase::MAX; ++PhaseIndex)
150   Записывает в ProcessingPhasesConfig[PhaseIndex] значение MainPhasesConfig[PhaseIndex]
153 Вызывает PhaseManager->Initialize(*this, ProcessingPhasesConfig)
155 Вызывает PhaseManager->Start(EntityManager)
```

<a id="sym-1057110"></a>

## UMassEntityEditorSubsystem::StopAndCleanUp

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 158 · function

```
void UMassEntityEditorSubsystem::StopAndCleanUp()
```

AST · строки 158–174

```
160 Если (EditorTickFunction)
162   Операция — delete EditorTickFunction
163   Записывает в EditorTickFunction значение nullptr
166 Вызывает PhaseManager->Stop()
168 Если (OnSettingsInitializedHandle.IsValid())
170   Объявляет — UMassEntitySettings* Settings = GetMutableDefault<UMassEntitySettings>();
171   Вызывает check(Settings)
172   Вызывает Settings->GetOnInitialized().Remove(OnSettingsInitializedHandle)
```

<a id="sym-1057111"></a>

## UMassEntityEditorSubsystem::Tick

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 176 · function

```
void UMassEntityEditorSubsystem::Tick(float DeltaTime)
```

AST с фрагментами · строки 176–199

```
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMassEntityEditorSubsystem::Tick)
179 Записывает в IsProcessing значение true
181 Вызывает OnPreTickDelegate.Broadcast(DeltaTime)
183 Объявляет — FGraphEventRef CompletionEvent;
184 Цикл — for (int PhaseIndex = 0; PhaseIndex < (int)EMassProcessingPhase::MAX; ++PhaseIndex)
186   Объявляет — const FGraphEventArray Prerequisites = { CompletionEvent };
187   Записывает в CompletionEvent значение TGraphTask<UE::Mass::FMassEditorPhaseTickTask>::CreateTask(&Prerequisites) .ConstructAndDispatchWhenReady(PhaseManager, EMassProcessingPhase(PhaseIndex), DeltaTime)
191 Если (CompletionEvent.IsValid())
193   Вызывает CompletionEvent->Wait()
196 Вызывает OnPostTickDelegate.Broadcast(DeltaTime)
198 Записывает в IsProcessing значение false
```

<a id="sym-1057112"></a>

## UMassEntityEditorSubsystem::RegisterDynamicProcessor

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 201 · function

```
void UMassEntityEditorSubsystem::RegisterDynamicProcessor(UMassProcessor & Processor)
```

AST · строки 201–205

```
203 Вызывает checkf(!IsProcessing, TEXT("Unable to add dynamic processors to Mass during processing."))
204 Вызывает PhaseManager->RegisterDynamicProcessor(Processor)
```

<a id="sym-1057113"></a>

## UMassEntityEditorSubsystem::UnregisterDynamicProcessor

Source/Editor/MassEntityEditor/Private/MassEntityEditorSubsystem.cpp, строка 207 · function

```
void UMassEntityEditorSubsystem::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

AST · строки 207–211

```
209 Вызывает checkf(!IsProcessing, TEXT("Unable to remove dynamic processors to Mass during processing."))
210 Вызывает PhaseManager->UnregisterDynamicProcessor(Processor)
```

<a id="sym-1057114"></a>

## UE::Mass::Trace::FEntityEventCache::Update

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 13 · function

```
void UE::Mass::Trace::FEntityEventCache::Update(const IMassTraceProvider & Provider,const TraceServices::IAnalysisSession & Session)
```

AST · строки 13–64

```
18 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(Provider);
19 Объявляет — const uint64 CurrentCounter = Provider.GetUpdateCounter();
20 Если (CurrentCounter == LastUpdateCounter)
22   Завершает вызов без значения
24 Записывает в LastUpdateCounter значение CurrentCounter
26 Объявляет — FWriteScopeLock WriteLock(CacheLock);
27 Вызывает EntityEvents.Reset()
28 Вызывает ArchetypeEntities.Reset()
29 Вызывает ActiveArchetypeIds.Reset()
31 Объявляет — const uint64 TotalEvents = Provider.GetEntityEventCount();
32 Если (TotalEvents == 0)
34   Завершает вызов без значения
37 Вызывает Provider.EnumerateEntityEvents(0, TotalEvents, [this](const FEntityEventRecord& Record, uint64 /*EventIndex*/) { FCachedEntityEventRecord& CachedRecord = EntityEvents.FindOrAdd(Record.Entity).AddDefaulted_GetRef(); static_cast<FEntityEventRecord&>(CachedRecord) = Record; ArchetypeEntities.FindOrAdd(Record.ArchetypeID).Add(Record.Entity); ActiveArchetypeIds.Add(Record.ArchetypeID); })
47 Вызывает ConvertTimesToRecordingTime(Session)
55 Объявляет — FWriteScopeLock WriteLock(CacheLock);
56 Перебор — for (TPair<uint64, TArray<FCachedEntityEventRecord>>& Pair : EntityEvents)
58   Вызывает Pair.Value.Sort([](const FCachedEntityEventRecord& A, const FCachedEntityEventRecord& B) { return A.ProfileTime < B.ProfileTime; })
```

<a id="sym-1057115"></a>

## UE::Mass::Trace::FEntityEventCache::Update::__anon793466a20102

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 39 · function

```
UE::Mass::Trace::FEntityEventCache::Update::__anon793466a20102(const FEntityEventRecord& Record, uint64 )
```

Лямбда AST · строки 39–44

```
38 Захват лямбды — [this]
40 Объявляет — FCachedEntityEventRecord& CachedRecord = EntityEvents.FindOrAdd(Record.Entity).AddDefaulted_GetRef();
41 Записывает в static_cast<FEntityEventRecord&>(CachedRecord) значение Record
42 Вызывает ArchetypeEntities.FindOrAdd(Record.ArchetypeID).Add(Record.Entity)
43 Вызывает ActiveArchetypeIds.Add(Record.ArchetypeID)
```

<a id="sym-1057116"></a>

## UE::Mass::Trace::FEntityEventCache::Update::__anon793466a20202

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 59 · function

```
UE::Mass::Trace::FEntityEventCache::Update::__anon793466a20202(const FCachedEntityEventRecord& A, const FCachedEntityEventRecord& B)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает A.ProfileTime < B.ProfileTime
```

<a id="sym-1057117"></a>

## UE::Mass::Trace::FEntityEventCache::ConvertTimesToRecordingTime

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 66 · function

```
void UE::Mass::Trace::FEntityEventCache::ConvertTimesToRecordingTime(const TraceServices::IAnalysisSession & Session)
```

AST · строки 66–114

```
68 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
69 Объявляет — const TraceServices::IFrameProvider& FrameProvider = TraceServices::ReadFrameProvider(Session);
72 Перебор — for (TPair<uint64, TArray<FCachedEntityEventRecord>>& Pair : EntityEvents)
74   Перебор — for (FCachedEntityEventRecord& Event : Pair.Value)
76     Записывает в Event.FrameIndex значение FrameProvider.GetFrameNumberForTimestamp(TraceFrameType_Game, Event.ProfileTime)
88 Объявляет — const uint64 FrameCount = FrameProvider.GetFrameCount(TraceFrameType_Game);
89 Если (FrameCount == 0)
91   Завершает вызов без значения
94 Объявляет — const TraceServices::FFrame* FirstFrame = FrameProvider.GetFrame(TraceFrameType_Game, 0);
95 Если (!FirstFrame)
97   Завершает вызов без значения
100 Объявляет — const double ProfileStart = FirstFrame->StartTime;
101 Перебор — for (TPair<uint64, TArray<FCachedEntityEventRecord>>& Pair : EntityEvents)
103   Перебор — for (FCachedEntityEventRecord& Event : Pair.Value)
108     Если (Event.Time == Event.ProfileTime)
110       Обновляет Event.Time операцией -= с ProfileStart
```

<a id="sym-1057118"></a>

## UE::Mass::Trace::FEntityEventCache::GetEntityEvents

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 116 · function

```
TConstArrayView<FEntityEventCache::FCachedEntityEventRecord> UE::Mass::Trace::FEntityEventCache::GetEntityEvents(const uint64 EntityId) const
```

AST · строки 116–124

```
118 Объявляет — FReadScopeLock ReadLock(CacheLock);
119 Если (const TArray<FCachedEntityEventRecord>* Events = EntityEvents.Find(EntityId))
121   Возвращает MakeArrayView(*Events)
123 Возвращает {}
```

<a id="sym-1057119"></a>

## UE::Mass::Trace::FEntityEventCache::GetEntitiesForArchetype

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.cpp, строка 126 · function

```
const TSet<uint64> * UE::Mass::Trace::FEntityEventCache::GetEntitiesForArchetype(const uint64 ArchetypeId) const
```

AST · строки 126–130

```
128 Объявляет — FReadScopeLock ReadLock(CacheLock);
129 Возвращает ArchetypeEntities.Find(ArchetypeId)
```

<a id="sym-1057120"></a>

## UE::Mass::Trace::FEntityEventCache::Update

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 33 · prototype

```
void UE::Mass::Trace::FEntityEventCache::Update(const IMassTraceProvider & Provider,const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057114)

Комментарий исходника

```
Rebuild indices from the provider if GetUpdateCounter() has changed.
```

<a id="sym-1057121"></a>

## UE::Mass::Trace::FEntityEventCache::GetEntityEvents

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 37 · prototype

```
TConstArrayView<FCachedEntityEventRecord> UE::Mass::Trace::FEntityEventCache::GetEntityEvents(uint64 EntityId) const
```

Комментарий исходника

```
Get all events for a specific entity. Returns empty array if entity not found.
```

<a id="sym-1057122"></a>

## UE::Mass::Trace::FEntityEventCache::GetEntitiesForArchetype

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 40 · prototype

```
const TSet<uint64> * UE::Mass::Trace::FEntityEventCache::GetEntitiesForArchetype(uint64 ArchetypeId) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057119)

Комментарий исходника

```
Get all entity IDs that have events referencing a specific archetype.
```

<a id="sym-1057123"></a>

## UE::Mass::Trace::FEntityEventCache::GetActiveArchetypeIds

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 43 · function

```
const TSet<uint64> & UE::Mass::Trace::FEntityEventCache::GetActiveArchetypeIds() const
```

Границы Ctags · строки 43–47

```
45 Объявляет — FReadScopeLock ReadLock(CacheLock);
46 Возвращает ActiveArchetypeIds
```

<a id="sym-1057124"></a>

## UE::Mass::Trace::FEntityEventCache::HasData

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 50 · function

```
bool UE::Mass::Trace::FEntityEventCache::HasData() const
```

AST · строки 50–54

```
52 Объявляет — FReadScopeLock ReadLock(CacheLock);
53 Возвращает EntityEvents.Num() > 0
```

<a id="sym-1057125"></a>

## UE::Mass::Trace::FEntityEventCache::ConvertTimesToRecordingTime

Source/Editor/MassEntityEditor/Private/Trace/MassEntityEventCache.h, строка 61 · prototype

```
void UE::Mass::Trace::FEntityEventCache::ConvertTimesToRecordingTime(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057117)

Комментарий исходника

```
Resolve frame indices from ProfileTime and ensure Event.Time is in ElapsedTime
(recording time) space. New traces already carry correct ElapsedTime from emission;
old traces lacking the RecordingTime field have Time == ProfileTime and are normalized
relative to the first frame's start time as a backward-compatibility fallback.
```

<a id="sym-1057126"></a>

## UE::Mass::Trace::ColorFromArchetypeId

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 20 · function

```
FLinearColor UE::Mass::Trace::ColorFromArchetypeId(const uint64 ArchetypeId)
```

AST · строки 20–44

```
24 Объявляет — uint64 H = ArchetypeId;
25 Обновляет H операцией ^= с H >> 33
26 Обновляет H операцией *= с 0xff51afd7ed558ccdULL
27 Обновляет H операцией ^= с H >> 33
28 Обновляет H операцией *= с 0xc4ceb9fe1a85ec53ULL
29 Обновляет H операцией ^= с H >> 33
32 Объявляет — constexpr float GoldenRatio = 0.618033988749895f;
33 Объявляет — const float Hue = FMath::Frac(static_cast<float>(H & 0xFFFF) / 65535.0f + GoldenRatio);
36 Объявляет — const uint8 Saturation = 180 + static_cast<uint8>((H >> 16) % 40);
37 Объявляет — const uint8 Value = 190 + static_cast<uint8>((H >> 24) % 50);
39 Возвращает FLinearColor::MakeFromHSV8( static_cast<uint8>(Hue * 255.0f), Saturation, Value ).CopyWithNewOpacity(0.55f)
```

<a id="sym-1057127"></a>

## UE::Mass::Trace::BuildArchetypeTooltip

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 46 · function

```
FText UE::Mass::Trace::BuildArchetypeTooltip(const IMassTraceProvider & Provider,const uint64 ArchetypeID)
```

AST · строки 46–74

```
50 Объявляет — const FArchetypeInfo* Info = nullptr;
52 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(Provider);
53 Записывает в Info значение Provider.FindArchetypeById(ArchetypeID)
55 Если (!Info || Info->Fragments.Num() == 0)
57   Возвращает FText()
59 Объявляет — FString Name;
60 Объявляет — constexpr int32 MaxDisplayedFragments = 3;
61 Цикл — for (int32 Idx = 0; Idx < FMath::Min(MaxDisplayedFragments, Info->Fragments.Num()); ++Idx)
63   Если (Idx > 0)
65     Обновляет Name операцией += с TEXT(", ")
67   Обновляет Name операцией += с Info->Fragments[Idx]->Name
69 Если (Info->Fragments.Num() > MaxDisplayedFragments)
71   Обновляет Name операцией += с FString::Printf(TEXT(" (+%d)"), Info->Fragments.Num() - MaxDisplayedFragments)
73 Возвращает FText::FromString(MoveTemp(Name))
```

<a id="sym-1057128"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetTargetTypeNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 81 · function

```
FName UE::Mass::Trace::FEntityTrackCreator::GetTargetTypeNameInternal() const
```

AST · строки 81–85

```
83 Объявляет — static const FName Name(TEXT("MassEntityHandle"));
84 Возвращает Name
```

<a id="sym-1057129"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 87 · function

```
FName UE::Mass::Trace::FEntityTrackCreator::GetNameInternal() const
```

AST · строки 87–91

```
89 Объявляет — static const FName Name(TEXT("MassEntity"));
90 Возвращает Name
```

<a id="sym-1057130"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetTrackTypesInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 93 · function

```
void UE::Mass::Trace::FEntityTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

AST · строки 93–96

```
95 Вызывает Types.Add({ FName(TEXT("MassEntity")), LOCTEXT("MassEntity", "Mass Entity") })
```

<a id="sym-1057131"></a>

## UE::Mass::Trace::FEntityTrackCreator::CreateTrackInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 98 · function

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::Mass::Trace::FEntityTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 98–108

```
100 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
101 Если (Session)
103   Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
104   Вызывает Cache->Update(Provider, *Session)
107 Возвращает MakeShared<FEntityTrack>(InObjectId.GetMainId(), Cache)
```

<a id="sym-1057132"></a>

## UE::Mass::Trace::FEntityTrackCreator::HasDebugInfoInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 110 · function

```
bool UE::Mass::Trace::FEntityTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

AST · строки 110–121

```
112 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
113 Если (!Session)
115   Возвращает false
118 Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
119 Вызывает Cache->Update(Provider, *Session)
120 Возвращает Cache->GetEntityEvents(InObjectId.GetMainId()).Num() > 0
```

<a id="sym-1057133"></a>

## UE::Mass::Trace::FEntityTrack::FEntityTrack

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 126 · function

```
UE::Mass::Trace::FEntityTrack::FEntityTrack(const uint64 InEntityId,TSharedRef<FEntityEventCache> InCache)
```

AST · строки 126–135

```
127 Инициализирует — : EntityId(InEntityId) , Cache(MoveTemp(InCache))
130 Записывает в EventData значение MakeShared<SEventTimelineView::FTimelineEventData>()
131 Записывает в Icon значение FSlateIcon("EditorStyle", "ClassIcon.Object")
133 Объявляет — const FMassEntityHandle EntityHandle(FMassEntityHandle::FromNumber(InEntityId));
134 Записывает в DisplayName значение LOCTEXT("EntityTrack", "Composition")
```

<a id="sym-1057134"></a>

## UE::Mass::Trace::FEntityTrack::UpdateInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 137 · function

```
bool UE::Mass::Trace::FEntityTrack::UpdateInternal()
```

AST · строки 137–251

```
140 Если (DetailsView.IsValid())
142   Вызывает DetailsView->SetScrubTime(IRewindDebugger::Instance()->GetScrubTime())
145 Операция — TicksSinceEventRebuild++
146 Если (TicksSinceEventRebuild <= 10)
148   Возвращает false
150 Записывает в TicksSinceEventRebuild значение 0
152 Вызывает EventData->EventPoints.Reset()
153 Вызывает EventData->EventWindows.Reset()
155 Объявляет — const TConstArrayView<FEntityEventCache::FCachedEntityEventRecord> Events = Cache->GetEntityEvents(EntityId);
156 Если (Events.Num() == 0)
158   Возвращает false
161 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
162 Если (Session == nullptr)
164   Возвращает false
167 Объявляет — const TRange<double> ViewRange = IRewindDebugger::Instance()->GetCurrentViewRange();
168 Объявляет — const double StartTime = ViewRange.GetLowerBoundValue();
169 Объявляет — const double EndTime = ViewRange.GetUpperBoundValue();
171 Объявляет — const IMassTraceProvider& Provider = ReadMassTraceProvider(*Session);
173 Объявляет — double WindowStart = -1.0;
174 Объявляет — uint64 CurrentArchetypeID = 0;
179 Объявляет — auto CloseCurrentWindow = [this, &Provider, &WindowStart, &CurrentArchetypeID](const double WindowEnd, const bool bStillActive) { if (WindowStart < 0.0) { return; } const FText Tooltip(BuildArchetypeTooltip(Provider, CurrentArchetypeID)); FLinearColor WindowColor = ColorFromArchetypeId(CurrentArchetypeID); if (bStillActive) { // Brighter and more opaque for the still-active window WindowColor = WindowColor.CopyWithNewOpacity(0.85f); } EventData->EventWindows.Add({ WindowStart, WindowEnd, Tooltip, bStillActive ? LOCTEXT("Active", "(active)") : FText(), WindowColor }); WindowStart = -1.0; CurrentArchetypeID = 0; };
202 Перебор — for (const FEntityEventCache::FCachedEntityEventRecord& Event : Events)
204   Объявляет — const bool bInViewRange = Event.Time >= StartTime && Event.Time <= EndTime;
206   Выбор ветви — switch (Event.Operation)
208     Ветка EEntityEventType::Created
209       Записывает в WindowStart значение Event.Time
210       Записывает в CurrentArchetypeID значение Event.ArchetypeID
211       Если (bInViewRange)
213         Объявляет — const FText Tooltip(BuildArchetypeTooltip(Provider, Event.ArchetypeID));
214         Вызывает EventData->EventPoints.Add({Event.Time, LOCTEXT("Created", "Created"), Tooltip, CreatedColor})
216       Выходит из ближайшего цикла или switch — break;
218     Ветка EEntityEventType::ArchetypeChange
220       Вызывает CloseCurrentWindow(Event.Time, /*bStillActive*/ false)
221       Записывает в WindowStart значение Event.Time
222       Записывает в CurrentArchetypeID значение Event.ArchetypeID
223       Если (bInViewRange)
225         Объявляет — const FText Tooltip(BuildArchetypeTooltip(Provider, Event.ArchetypeID));
226         Вызывает EventData->EventPoints.Add({Event.Time, LOCTEXT("ArchetypeChange", "Archetype Change"), Tooltip, ArchetypeChangeColor})
228       Выходит из ближайшего цикла или switch — break;
230     Ветка EEntityEventType::Destroyed
231       Вызывает CloseCurrentWindow(Event.Time, /*bStillActive*/ false)
232       Если (bInViewRange)
234         Вызывает EventData->EventPoints.Add({Event.Time, LOCTEXT("Destroyed", "Destroyed"), FText(), DestroyedColor})
236       Выходит из ближайшего цикла или switch — break;
238     Ветка default
239       Выходит из ближайшего цикла или switch — break;
244 Если (WindowStart >= 0.0)
246   Объявляет — const double RecordingEnd = IRewindDebugger::Instance()->GetRecordingDuration();
247   Вызывает CloseCurrentWindow(RecordingEnd, /*bStillActive*/ true)
250 Возвращает false
```

<a id="sym-1057135"></a>

## UE::Mass::Trace::FEntityTrack::UpdateInternal::__anoncafff2210102

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 180 · function

```
UE::Mass::Trace::FEntityTrack::UpdateInternal::__anoncafff2210102(const double WindowEnd, const bool bStillActive)
```

Лямбда AST · строки 180–200

```
179 Захват лямбды — [this, &Provider, &WindowStart, &CurrentArchetypeID]
181 Если (WindowStart < 0.0)
183   Завершает вызов без значения
185 Объявляет — const FText Tooltip(BuildArchetypeTooltip(Provider, CurrentArchetypeID));
186 Объявляет — FLinearColor WindowColor = ColorFromArchetypeId(CurrentArchetypeID);
187 Если (bStillActive)
190   Записывает в WindowColor значение WindowColor.CopyWithNewOpacity(0.85f)
192 Вызывает EventData->EventWindows.Add({ WindowStart, WindowEnd, Tooltip, bStillActive ? LOCTEXT("Active", "(active)") : FText(), WindowColor })
198 Записывает в WindowStart значение -1.0
199 Записывает в CurrentArchetypeID значение 0
```

<a id="sym-1057136"></a>

## UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 253 · function

```
TSharedPtr<SWidget> UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal()
```

AST · строки 253–261

```
255 Возвращает SNew(SEventTimelineView) .ViewRange_Lambda([]() { return IRewindDebugger::Instance()->GetCurrentViewRange(); }) .EventData_Raw(this, &FEntityTrack::GetEventData)
```

<a id="sym-1057137"></a>

## UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal::__anoncafff2210202

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 257 · function

```
UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal::__anoncafff2210202()
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — []
258 Возвращает IRewindDebugger::Instance()->GetCurrentViewRange()
```

<a id="sym-1057138"></a>

## UE::Mass::Trace::FEntityTrack::GetDetailsViewInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 263 · function

```
TSharedPtr<SWidget> UE::Mass::Trace::FEntityTrack::GetDetailsViewInternal()
```

AST · строки 263–272

```
265 Если (!DetailsView.IsValid())
267   Вызывает SAssignNew(DetailsView, SMassEntityDetailsView) .EntityId(EntityId) .Cache(&Cache.Get())
271 Возвращает DetailsView
```

<a id="sym-1057139"></a>

## UE::Mass::Trace::FEntityTrack::GetEventData

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 274 · function

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::Mass::Trace::FEntityTrack::GetEventData() const
```

AST · строки 274–277

```
276 Возвращает EventData
```

<a id="sym-1057140"></a>

## UE::Mass::Trace::FEntityTrack::GetIconInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 279 · function

```
FSlateIcon UE::Mass::Trace::FEntityTrack::GetIconInternal()
```

AST · строки 279–282

```
281 Возвращает Icon
```

<a id="sym-1057141"></a>

## UE::Mass::Trace::FEntityTrack::GetNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 284 · function

```
FName UE::Mass::Trace::FEntityTrack::GetNameInternal() const
```

AST · строки 284–287

```
286 Возвращает FName(*FString::Printf(TEXT("MassEntity_%llu"), EntityId))
```

<a id="sym-1057142"></a>

## UE::Mass::Trace::FEntityTrack::GetDisplayNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 289 · function

```
FText UE::Mass::Trace::FEntityTrack::GetDisplayNameInternal() const
```

AST · строки 289–292

```
291 Возвращает DisplayName
```

<a id="sym-1057143"></a>

## UE::Mass::Trace::FEntityTrack::HasDebugDataInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 294 · function

```
bool UE::Mass::Trace::FEntityTrack::HasDebugDataInternal() const
```

AST · строки 294–297

```
296 Возвращает Cache->GetEntityEvents(EntityId).Num() > 0
```

<a id="sym-1057144"></a>

## UE::Mass::Trace::FEntityTrack::GetStepCommandTooltipInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 299 · function

```
FText UE::Mass::Trace::FEntityTrack::GetStepCommandTooltipInternal(const RewindDebugger::EStepMode StepMode) const
```

AST · строки 299–313

```
301 Объявляет — using RewindDebugger::EStepMode;
302 Выбор ветви — switch (StepMode)
304   Ветка EStepMode::Forward
305     Возвращает LOCTEXT("StepForwardTooltip", "Step to next event in Mass Entity track")
306   Ветка EStepMode::Backward
307     Возвращает LOCTEXT("StepBackwardTooltip", "Step to previous event in Mass Entity track")
308   Ветка default
309     Вызывает ensureMsgf(false, TEXT("Unhandled step mode value: %d"), EnumToUnderlyingType(StepMode))
310     Выходит из ближайшего цикла или switch — break;
312 Возвращает {}
```

<a id="sym-1057145"></a>

## UE::Mass::Trace::FEntityTrack::GetStepFrameTimeInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.cpp, строка 315 · function

```
TOptional<double> UE::Mass::Trace::FEntityTrack::GetStepFrameTimeInternal(const RewindDebugger::EStepMode StepMode,const FScrubTimeInformation & CurrentScrubTime) const
```

AST · строки 315–351

```
317 Объявляет — const TConstArrayView<FEntityEventCache::FCachedEntityEventRecord> Events = Cache->GetEntityEvents(EntityId);
318 Если (Events.Num() == 0)
320   Возвращает {}
323 Объявляет — const double ScrubTime = CurrentScrubTime.ElapsedTime;
325 Объявляет — using RewindDebugger::EStepMode;
326 Если (StepMode == EStepMode::Forward)
329   Перебор — for (const FEntityEventCache::FCachedEntityEventRecord& Event : Events)
331     Если (Event.Time > ScrubTime + UE_DOUBLE_SMALL_NUMBER)
333       Возвращает Event.Time
337 Иначе
340   Цикл — for (int32 Index = Events.Num() - 1; Index >= 0; --Index)
342     Если (Events[Index].Time < ScrubTime - UE_DOUBLE_SMALL_NUMBER)
344       Возвращает Events[Index].Time
350 Возвращает ScrubTime
```

<a id="sym-1057146"></a>

## UE::Mass::Trace::FEntityTrack::FEntityTrack

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 22 · prototype

```
UE::Mass::Trace::FEntityTrack::FEntityTrack(uint64 InEntityId,TSharedRef<FEntityEventCache> InCache)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057133)

<a id="sym-1057147"></a>

## UE::Mass::Trace::FEntityTrack::GetEntityId

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 24 · function

```
uint64 UE::Mass::Trace::FEntityTrack::GetEntityId() const
```

AST · строки 24–27

```
26 Возвращает EntityId
```

<a id="sym-1057148"></a>

## UE::Mass::Trace::FEntityTrack::UpdateInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 31 · prototype

```
bool UE::Mass::Trace::FEntityTrack::UpdateInternal()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057134)

Комментарий исходника

```
~ FRewindDebuggerTrack interface
```

<a id="sym-1057149"></a>

## UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 32 · prototype

```
TSharedPtr<SWidget> UE::Mass::Trace::FEntityTrack::GetTimelineViewInternal()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057136)

<a id="sym-1057150"></a>

## UE::Mass::Trace::FEntityTrack::GetDetailsViewInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 33 · prototype

```
TSharedPtr<SWidget> UE::Mass::Trace::FEntityTrack::GetDetailsViewInternal()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057138)

<a id="sym-1057151"></a>

## UE::Mass::Trace::FEntityTrack::GetIconInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 34 · prototype

```
FSlateIcon UE::Mass::Trace::FEntityTrack::GetIconInternal()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057140)

<a id="sym-1057152"></a>

## UE::Mass::Trace::FEntityTrack::GetNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 35 · prototype

```
FName UE::Mass::Trace::FEntityTrack::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057141)

<a id="sym-1057153"></a>

## UE::Mass::Trace::FEntityTrack::GetDisplayNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 36 · prototype

```
FText UE::Mass::Trace::FEntityTrack::GetDisplayNameInternal() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057142)

<a id="sym-1057154"></a>

## UE::Mass::Trace::FEntityTrack::GetObjectIdInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 37 · function

```
uint64 UE::Mass::Trace::FEntityTrack::GetObjectIdInternal() const
```

AST · строки 37–40

```
39 Возвращает EntityId
```

<a id="sym-1057155"></a>

## UE::Mass::Trace::FEntityTrack::HasDebugDataInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 41 · prototype

```
bool UE::Mass::Trace::FEntityTrack::HasDebugDataInternal() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057143)

<a id="sym-1057156"></a>

## UE::Mass::Trace::FEntityTrack::GetStepCommandTooltipInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 42 · prototype

```
FText UE::Mass::Trace::FEntityTrack::GetStepCommandTooltipInternal(RewindDebugger::EStepMode StepMode) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057144)

<a id="sym-1057157"></a>

## UE::Mass::Trace::FEntityTrack::GetStepFrameTimeInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 43 · prototype

```
TOptional<double> UE::Mass::Trace::FEntityTrack::GetStepFrameTimeInternal(RewindDebugger::EStepMode StepMode,const FScrubTimeInformation & CurrentScrubTime) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057145)

<a id="sym-1057158"></a>

## UE::Mass::Trace::FEntityTrack::GetEventData

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 45 · prototype

```
TSharedPtr<SEventTimelineView::FTimelineEventData> UE::Mass::Trace::FEntityTrack::GetEventData() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057139)

<a id="sym-1057159"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetTargetTypeNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 66 · prototype

```
FName UE::Mass::Trace::FEntityTrackCreator::GetTargetTypeNameInternal() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057128)

<a id="sym-1057160"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetNameInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 67 · prototype

```
FName UE::Mass::Trace::FEntityTrackCreator::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057129)

<a id="sym-1057161"></a>

## UE::Mass::Trace::FEntityTrackCreator::GetTrackTypesInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 68 · prototype

```
void UE::Mass::Trace::FEntityTrackCreator::GetTrackTypesInternal(TArray<RewindDebugger::FRewindDebuggerTrackType> & Types) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057130)

<a id="sym-1057162"></a>

## UE::Mass::Trace::FEntityTrackCreator::CreateTrackInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 69 · prototype

```
TSharedPtr<RewindDebugger::FRewindDebuggerTrack> UE::Mass::Trace::FEntityTrackCreator::CreateTrackInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057131)

<a id="sym-1057163"></a>

## UE::Mass::Trace::FEntityTrackCreator::HasDebugInfoInternal

Source/Editor/MassEntityEditor/Private/Trace/MassEntityTrack.h, строка 70 · prototype

```
bool UE::Mass::Trace::FEntityTrackCreator::HasDebugInfoInternal(const RewindDebugger::FObjectId & InObjectId) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057132)

<a id="sym-1057164"></a>

## FMassRewindDebuggerRuntimeExtension::RecordingStarted

Source/Editor/MassEntityEditor/Private/Trace/MassRewindDebuggerIntegration.cpp, строка 6 · function

```
void FMassRewindDebuggerRuntimeExtension::RecordingStarted()
```

AST · строки 6–9

```
8 Вызывает UE::Trace::ToggleChannel(TEXT("MassChannel"), true)
```

<a id="sym-1057165"></a>

## FMassRewindDebuggerRuntimeExtension::RecordingStopped

Source/Editor/MassEntityEditor/Private/Trace/MassRewindDebuggerIntegration.cpp, строка 11 · function

```
void FMassRewindDebuggerRuntimeExtension::RecordingStopped()
```

AST · строки 11–14

```
13 Вызывает UE::Trace::ToggleChannel(TEXT("MassChannel"), false)
```

<a id="sym-1057166"></a>

## FMassRewindDebuggerRuntimeExtension::RecordingStarted

Source/Editor/MassEntityEditor/Private/Trace/MassRewindDebuggerIntegration.h, строка 14 · prototype

```
void FMassRewindDebuggerRuntimeExtension::RecordingStarted()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057164)

<a id="sym-1057167"></a>

## FMassRewindDebuggerRuntimeExtension::RecordingStopped

Source/Editor/MassEntityEditor/Private/Trace/MassRewindDebuggerIntegration.h, строка 15 · prototype

```
void FMassRewindDebuggerRuntimeExtension::RecordingStopped()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057165)

<a id="sym-1057168"></a>

## SMassArchetypeDiffRow::SLATE_BEGIN_ARGS

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 41 · function

```
SMassArchetypeDiffRow::SLATE_BEGIN_ARGS(SMassArchetypeDiffRow)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1057169"></a>

## SMassArchetypeDiffRow::SLATE_ARGUMENT

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 42 · function

```
SMassArchetypeDiffRow::SLATE_ARGUMENT(TSharedPtr<FEntry>,Entry)
```

Границы Ctags · строки 42–49

```
47 Записывает в Entry значение InArgs._Entry
48 Вызывает SMultiColumnTableRow::Construct(SMultiColumnTableRow::FArguments(), InOwnerTableView)
```

<a id="sym-1057170"></a>

## SMassArchetypeDiffRow::GenerateWidgetForColumn

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 51 · function

```
TSharedRef<SWidget> SMassArchetypeDiffRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 51–152

```
53 Объявляет — using namespace UE::MassEntityDetailsView::Private;
55 Если (!Entry.IsValid() || !Entry->Info)
57   Возвращает SNullWidget::NullWidget
60 Объявляет — const FText FragName = FText::FromString(Entry->Info->Name);
62 Если (ColumnName == PreviousColumnName)
65   Если (Entry->Status == EDiffStatus::Removed)
67     Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("PrefixRemove", "- {0}"), FragName)) .ColorAndOpacity(RemovedColor)
72   Если (Entry->bHasPrevious)
74     Возвращает SNew(STextBlock) .Text(FragName) .ColorAndOpacity(UnchangedColor)
78   Возвращает SNullWidget::NullWidget
81 Если (ColumnName == PreviousStepColumnName)
83   Если (Entry->RemovedAtStep > 0)
85     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Entry->RemovedAtStep)) .ColorAndOpacity(RemovedColor)
89   Возвращает SNullWidget::NullWidget
92 Если (ColumnName == CurrentColumnName)
95   Если (Entry->Status == EDiffStatus::Removed)
97     Возвращает SNullWidget::NullWidget
100   Объявляет — FText DisplayText;
101   Объявляет — FLinearColor Color = UnchangedColor;
103   Выбор ветви — switch (Entry->Status)
105     Ветка EDiffStatus::Unchanged
106       Записывает в DisplayText значение FragName
107       Выходит из ближайшего цикла или switch — break;
108     Ветка EDiffStatus::Added
109       Записывает в Color значение AddedColor
110       Записывает в DisplayText значение FText::Format(LOCTEXT("PrefixAdd", "+ {0}"), FragName)
111       Выходит из ближайшего цикла или switch — break;
112     Ветка EDiffStatus::Readded
113       Записывает в Color значение ReaddedColor
114       Записывает в DisplayText значение FText::Format(LOCTEXT("PrefixReadd", "~ {0}"), FragName)
115       Выходит из ближайшего цикла или switch — break;
116     Ветка default
117       Выходит из ближайшего цикла или switch — break;
120   Возвращает SNew(STextBlock) .Text(DisplayText) .ColorAndOpacity(Color)
125 Если (ColumnName == CurrentStepColumnName)
127   Если (Entry->AddedAtStep > 0)
129     Объявляет — const FLinearColor Color = Entry->Status == EDiffStatus::Readded ? ReaddedColor : AddedColor;
130     Возвращает SNew(STextBlock) .Text(FText::AsNumber(Entry->AddedAtStep)) .ColorAndOpacity(Color)
134   Возвращает SNullWidget::NullWidget
137 Если (ColumnName == TypeColumnName)
139   Возвращает SNew(STextBlock) .Text(GetTypeText()) .ColorAndOpacity(InfoColor)
144 Если (ColumnName == SizeColumnName)
146   Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("SizeFmt", "{0}b"), FText::AsNumber(Entry->Info->Size))) .ColorAndOpacity(InfoColor)
151 Возвращает SNullWidget::NullWidget
```

<a id="sym-1057171"></a>

## SMassArchetypeDiffRow::GetTypeText

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 155 · function

```
FText SMassArchetypeDiffRow::GetTypeText() const
```

AST · строки 155–176

```
157 Объявляет — using namespace UE::Mass::Trace;
159 Выбор ветви — switch (Entry->Info->Type)
161   Ветка EFragmentType::Fragment
162     Возвращает LOCTEXT("TFragment", "Fragment")
163   Ветка EFragmentType::Tag
164     Возвращает LOCTEXT("TTag", "Tag")
165   Ветка EFragmentType::Shared
166     Возвращает LOCTEXT("TShared", "Shared")
167   Ветка EFragmentType::Sparse
168     Возвращает LOCTEXT("TSparse", "Sparse")
169   Ветка EFragmentType::ConstShared
170     Возвращает LOCTEXT("TConstShared", "Const Shared")
171   Ветка EFragmentType::SparseTag
172     Возвращает LOCTEXT("TSparseTag", "Sparse Tag")
173   Ветка default
174     Возвращает LOCTEXT("TUnknown", "Unknown")
```

<a id="sym-1057172"></a>

## SMassEntityDetailsView::Construct

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 185 · function

```
void SMassEntityDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 185–252

```
187 Объявляет — using namespace UE::MassEntityDetailsView::Private;
188 Записывает в EntityId значение InArgs._EntityId
189 Записывает в Cache значение InArgs._Cache
191 Записывает в SortColumn значение CurrentColumnName
193 Записывает в HeaderRow значение SNew(SHeaderRow) + SHeaderRow::Column(PreviousColumnName) .DefaultLabel(LOCTEXT("ColPrev", "Previous")) .FillWidth(1.0f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, PreviousColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged) + SHeaderRow::Column(PreviousStepColumnName) .DefaultLabel(LOCTEXT("ColPrevStep", "Step")) .FillWidth(0.2f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, PreviousStepColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged) + SHeaderRow::Column(CurrentColumnName) .DefaultLabel(LOCTEXT("ColCurr", "Current")) .FillWidth(1.0f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, CurrentColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged) + SHeaderRow::Column(CurrentStepColumnName) .DefaultLabel(LOCTEXT("ColCurrStep", "Step")) .FillWidth(0.2f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, CurrentStepColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged) + SHeaderRow::Column(TypeColumnName) .DefaultLabel(LOCTEXT("ColType", "Type")) .FillWidth(0.5f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, TypeColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged) + SHeaderRow::Column(SizeColumnName) .DefaultLabel(LOCTEXT("ColSize", "Size")) .FillWidth(0.3f) .SortMode(this, &SMassEntityDetailsView::GetSortModeForColumn, SizeColumnName) .OnSort(this, &SMassEntityDetailsView::OnSortModeChanged)
230 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.0f, 2.0f) [ SAssignNew(MergeInfoText, STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Italic", 8)) .ColorAndOpacity(FSlateColor(FLinearColor(0.5f, 0.5f, 0.5f))) .Visibility(EVisibility::Collapsed) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ListView, SListView<TSharedPtr<FFragmentEntry>>) .ListItemsSource(&FragmentEntries) .OnGenerateRow(this, &SMassEntityDetailsView::OnGenerateRow) .SelectionMode(ESelectionMode::None) .HeaderRow(HeaderRow) ] ]
```

<a id="sym-1057173"></a>

## SMassEntityDetailsView::SetScrubTime

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 254 · function

```
void SMassEntityDetailsView::SetScrubTime(const double Time)
```

Выполняет присваивание CurrentScrubTime из Time. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в CurrentScrubTime значение Time
```

<a id="sym-1057174"></a>

## SMassEntityDetailsView::Tick

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 259 · function

```
void SMassEntityDetailsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 259–279

```
261 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
263 Объявляет — const double ScrubTime = IRewindDebugger::Instance()->GetScrubTime();
264 Вызывает SetScrubTime(ScrubTime)
266 Объявляет — const FArchetypeResolution Resolution = ResolveArchetypesAtScrubTime();
268 Если (Resolution.CurrentArchetype != LastDisplayedArchetypeId || Resolution.PreviousArchetype != LastDisplayedPreviousArchetypeId || Resolution.MergeCount != LastDisplayedMergeCount)
272   Записывает в LastDisplayedArchetypeId значение Resolution.CurrentArchetype
273   Записывает в LastDisplayedPreviousArchetypeId значение Resolution.PreviousArchetype
274   Записывает в LastDisplayedArchetypeBeforeBatch значение Resolution.ArchetypeBeforeBatch
275   Записывает в LastDisplayedMergeCount значение Resolution.MergeCount
276   Записывает в LastBatchArchetypeIds значение Resolution.BatchArchetypeIds
277   Вызывает RebuildFragmentList()
```

<a id="sym-1057175"></a>

## SMassEntityDetailsView::OnGenerateRow

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 281 · function

```
TSharedRef<ITableRow> SMassEntityDetailsView::OnGenerateRow(TSharedPtr<FFragmentEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 281–286

```
285 Возвращает SNew(SMassArchetypeDiffRow, OwnerTable).Entry(Entry)
```

<a id="sym-1057176"></a>

## SMassEntityDetailsView::ResolveArchetypesAtScrubTime

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 288 · function

```
SMassEntityDetailsView::FArchetypeResolution SMassEntityDetailsView::ResolveArchetypesAtScrubTime() const
```

AST · строки 288–361

```
290 Объявляет — using namespace UE::Mass::Trace;
292 Объявляет — FArchetypeResolution Result;
294 Если (!Cache)
296   Возвращает Result
299 Объявляет — TConstArrayView<FEntityEventCache::FCachedEntityEventRecord> Events = Cache->GetEntityEvents(EntityId);
300 Объявляет — uint32 LastFrameIndex = MAX_uint32;
301 Объявляет — int32 CurrentBatchChangeCount = 0;
302 Объявляет — TArray<uint64> CurrentBatchArchetypeIds;
304 Перебор — for (const FEntityEventCache::FCachedEntityEventRecord& Record : Events)
306   Если (Record.Time > CurrentScrubTime + UE_DOUBLE_SMALL_NUMBER)
308     Выходит из ближайшего цикла или switch — break;
312   Если (Record.FrameIndex != LastFrameIndex)
314     Записывает в Result.ArchetypeBeforeBatch значение Result.CurrentArchetype
315     Записывает в LastFrameIndex значение Record.FrameIndex
316     Записывает в CurrentBatchChangeCount значение 0
317     Вызывает CurrentBatchArchetypeIds.Reset()
321   Выбор ветви — switch (Record.Operation)
323     Ветка EEntityEventType::Created
324       Записывает в Result.ArchetypeBeforeBatch значение 0
325       Записывает в Result.PreviousArchetype значение 0
326       Записывает в Result.CurrentArchetype значение Record.ArchetypeID
327       Вызывает CurrentBatchArchetypeIds.Add(Record.ArchetypeID)
328       Операция — CurrentBatchChangeCount++
329       Выходит из ближайшего цикла или switch — break;
330     Ветка EEntityEventType::ArchetypeChange
331       Записывает в Result.PreviousArchetype значение Result.CurrentArchetype
332       Записывает в Result.CurrentArchetype значение Record.ArchetypeID
333       Вызывает CurrentBatchArchetypeIds.Add(Record.ArchetypeID)
334       Операция — CurrentBatchChangeCount++
335       Выходит из ближайшего цикла или switch — break;
336     Ветка EEntityEventType::Destroyed
337       Записывает в Result.PreviousArchetype значение Result.CurrentArchetype
338       Записывает в Result.CurrentArchetype значение 0
339       Операция — CurrentBatchChangeCount++
340       Выходит из ближайшего цикла или switch — break;
341     Ветка default
342       Выходит из ближайшего цикла или switch — break;
351 Если (Result.ArchetypeBeforeBatch == 0 && CurrentBatchChangeCount > 1 && CurrentBatchArchetypeIds.Num() > 0)
353   Записывает в Result.ArchetypeBeforeBatch значение CurrentBatchArchetypeIds[0]
354   Вызывает CurrentBatchArchetypeIds.RemoveAt(0)
355   Операция — CurrentBatchChangeCount--
358 Записывает в Result.MergeCount значение CurrentBatchChangeCount
359 Записывает в Result.BatchArchetypeIds значение MoveTemp(CurrentBatchArchetypeIds)
360 Возвращает Result
```

<a id="sym-1057177"></a>

## SMassEntityDetailsView::RebuildFragmentList

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 363 · function

```
void SMassEntityDetailsView::RebuildFragmentList()
```

AST · строки 363–591

```
365 Объявляет — using namespace UE::Mass::Trace;
367 Вызывает FragmentEntries.Reset()
369 Объявляет — const uint64 ArchetypeAtScrubTime = LastDisplayedArchetypeId;
373 Объявляет — const uint64 PreviousArchetypeId = LastDisplayedArchetypeBeforeBatch;
376 Если (LastDisplayedMergeCount > 1 && PreviousArchetypeId != 0)
378   Вызывает MergeInfoText->SetText(FText::Format( LOCTEXT("MergedNote", "Merged {0} archetype changes in one frame"), FText::AsNumber(LastDisplayedMergeCount)))
381   Вызывает MergeInfoText->SetVisibility(EVisibility::Visible)
383 Иначе
385   Вызывает MergeInfoText->SetVisibility(EVisibility::Collapsed)
389 Вызывает HeaderRow->SetShowGeneratedColumn(UE::MassEntityDetailsView::Private::PreviousColumnName, PreviousArchetypeId != 0)
392 Объявляет — const bool bHasSteps = LastDisplayedMergeCount > 1 && LastDisplayedArchetypeBeforeBatch != 0;
393 Вызывает HeaderRow->SetShowGeneratedColumn(UE::MassEntityDetailsView::Private::PreviousStepColumnName, bHasSteps)
394 Вызывает HeaderRow->SetShowGeneratedColumn(UE::MassEntityDetailsView::Private::CurrentStepColumnName, bHasSteps)
396 Если (ArchetypeAtScrubTime == 0)
398   Если (ListView.IsValid())
400     Вызывает ListView->RequestListRefresh()
402   Завершает вызов без значения
405 Объявляет — const TraceServices::IAnalysisSession* Session = IRewindDebugger::Instance()->GetAnalysisSession();
406 Если (!Session)
408   Завершает вызов без значения
411 Объявляет — const IMassTraceProvider& MassTraceProvider = ReadMassTraceProvider(*Session);
413 Объявляет — const FArchetypeInfo* CurrentArchetype = nullptr;
414 Объявляет — const FArchetypeInfo* PreviousArchetype = nullptr;
416 Объявляет — TraceServices::FProviderReadScopeLock ReadLock(MassTraceProvider);
417 Записывает в CurrentArchetype значение MassTraceProvider.FindArchetypeById(ArchetypeAtScrubTime)
418 Если (PreviousArchetypeId != 0)
420   Записывает в PreviousArchetype значение MassTraceProvider.FindArchetypeById(PreviousArchetypeId)
424 Если (!CurrentArchetype)
426   Если (ListView.IsValid())
428     Вызывает ListView->RequestListRefresh()
430   Завершает вызов без значения
434 Объявляет — TSet<uint64> PreviousFragmentIds;
435 Объявляет — TSet<uint64> CurrentFragmentIds;
437 Если (PreviousArchetype)
439   Перебор — for (const FFragmentInfo* Fragment : PreviousArchetype->Fragments)
441     Если (Fragment)
443       Вызывает PreviousFragmentIds.Add(Fragment->Id)
448 Перебор — for (const FFragmentInfo* Fragment : CurrentArchetype->Fragments)
450   Если (Fragment)
452     Вызывает CurrentFragmentIds.Add(Fragment->Id)
458 Объявляет — TMap<uint64, int32> AddedAtStep;
459 Объявляет — TMap<uint64, int32> RemovedAtStep;
460 Объявляет — TSet<uint64> ReaddedIds;
462 Если (LastDisplayedMergeCount > 1 && LastDisplayedArchetypeBeforeBatch != 0)
464   Объявляет — TraceServices::FProviderReadScopeLock ReadLock(MassTraceProvider);
469   Объявляет — TSet<uint64> StepFragmentIds;
470   Если (const FArchetypeInfo* BatchStartArchetype = MassTraceProvider.FindArchetypeById(LastDisplayedArchetypeBeforeBatch))
472     Перебор — for (const FFragmentInfo* Fragment : BatchStartArchetype->Fragments)
474       Если (Fragment)
476         Вызывает StepFragmentIds.Add(Fragment->Id)
481   Цикл — for (int32 StepIdx = 0; StepIdx < LastBatchArchetypeIds.Num(); ++StepIdx)
483     Объявляет — const FArchetypeInfo* StepArchetype = MassTraceProvider.FindArchetypeById(LastBatchArchetypeIds[StepIdx]);
484     Если (!StepArchetype)
486       Переходит к следующей итерации — continue;
489     Объявляет — TSet<uint64> NextFragmentIds;
490     Перебор — for (const FFragmentInfo* Fragment : StepArchetype->Fragments)
492       Если (Fragment)
494         Вызывает NextFragmentIds.Add(Fragment->Id)
498     Перебор — for (uint64 Id : NextFragmentIds)
500       Если (!StepFragmentIds.Contains(Id))
502         Если (RemovedAtStep.Contains(Id))
504           Вызывает ReaddedIds.Add(Id)
506         Если (!AddedAtStep.Contains(Id))
508           Вызывает AddedAtStep.Add(Id, StepIdx + 1)
513     Перебор — for (uint64 Id : StepFragmentIds)
515       Если (!NextFragmentIds.Contains(Id))
517         Если (AddedAtStep.Contains(Id))
519           Вызывает ReaddedIds.Add(Id)
521         Если (!RemovedAtStep.Contains(Id))
523           Вызывает RemovedAtStep.Add(Id, StepIdx + 1)
528     Записывает в StepFragmentIds значение MoveTemp(NextFragmentIds)
533 Перебор — for (const FFragmentInfo* Fragment : CurrentArchetype->Fragments)
535   Если (!Fragment)
537     Переходит к следующей итерации — continue;
540   Объявляет — const bool bInPrevious = PreviousArchetype && PreviousFragmentIds.Contains(Fragment->Id);
541   Объявляет — const bool bIsReadded = ReaddedIds.Contains(Fragment->Id) && bInPrevious;
543   Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
544   Записывает в Entry->Info значение Fragment
545   Записывает в Entry->bHasPrevious значение bInPrevious
547   Если (bIsReadded)
549     Записывает в Entry->Status значение EDiffStatus::Readded
550     Записывает в Entry->AddedAtStep значение AddedAtStep.FindRef(Fragment->Id)
551     Записывает в Entry->RemovedAtStep значение RemovedAtStep.FindRef(Fragment->Id)
553   Иначе
553     Если (!bInPrevious && PreviousArchetype)
555       Записывает в Entry->Status значение EDiffStatus::Added
556       Записывает в Entry->AddedAtStep значение AddedAtStep.FindRef(Fragment->Id)
558     Иначе
560       Записывает в Entry->Status значение EDiffStatus::Unchanged
563   Вызывает FragmentEntries.Add(MoveTemp(Entry))
567 Если (PreviousArchetype)
569   Перебор — for (const FFragmentInfo* Fragment : PreviousArchetype->Fragments)
571     Если (!Fragment || CurrentFragmentIds.Contains(Fragment->Id))
573       Переходит к следующей итерации — continue;
576     Объявляет — TSharedPtr<FFragmentEntry> Entry = MakeShared<FFragmentEntry>();
577     Записывает в Entry->Info значение Fragment
578     Записывает в Entry->Status значение EDiffStatus::Removed
579     Записывает в Entry->RemovedAtStep значение RemovedAtStep.FindRef(Fragment->Id)
580     Записывает в Entry->bHasPrevious значение true
581     Вызывает FragmentEntries.Add(MoveTemp(Entry))
585 Вызывает SortFragmentEntries()
587 Если (ListView.IsValid())
589   Вызывает ListView->RequestListRefresh()
```

<a id="sym-1057178"></a>

## SMassEntityDetailsView::GetSortModeForColumn

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 593 · function

```
EColumnSortMode::Type SMassEntityDetailsView::GetSortModeForColumn(const FName ColumnId) const
```

AST · строки 593–596

```
595 Возвращает ColumnId == SortColumn ? SortMode : EColumnSortMode::None
```

<a id="sym-1057179"></a>

## SMassEntityDetailsView::OnSortModeChanged

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 598 · function

```
void SMassEntityDetailsView::OnSortModeChanged(const EColumnSortPriority::Type,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 598–608

```
600 Записывает в SortColumn значение ColumnId
601 Записывает в SortMode значение InSortMode
602 Вызывает SortFragmentEntries()
604 Если (ListView.IsValid())
606   Вызывает ListView->RequestListRefresh()
```

<a id="sym-1057180"></a>

## SMassEntityDetailsView::SortFragmentEntries

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 610 · function

```
void SMassEntityDetailsView::SortFragmentEntries()
```

AST · строки 610–645

```
612 Объявляет — using namespace UE::MassEntityDetailsView::Private;
614 Объявляет — const bool bAscending = SortMode != EColumnSortMode::Descending;
616 Вызывает FragmentEntries.Sort([this, bAscending](const TSharedPtr<FFragmentEntry>& A, const TSharedPtr<FFragmentEntry>& B) { int32 Cmp = 0; if (SortColumn == TypeColumnName) { Cmp = static_cast<int32>(A->Info->Type) - static_cast<int32>(B->Info->Type); } else if (SortColumn == SizeColumnName) { Cmp = static_cast<int32>(A->Info->Size) - static_cast<int32>(B->Info->Size); } else if (SortColumn == PreviousStepColumnName) { Cmp = A->RemovedAtStep - B->RemovedAtStep; } else if (SortColumn == CurrentStepColumnName) { Cmp = A->AddedAtStep - B->AddedAtStep; } // Default / tie-break: sort by fragment name if (Cmp == 0) { Cmp = A->Info->Name.Compare(B->Info->Name); } return bAscending ? Cmp < 0 : Cmp > 0; })
```

<a id="sym-1057181"></a>

## SMassEntityDetailsView::SortFragmentEntries::__anon3565b0c00102

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.cpp, строка 617 · function

```
SMassEntityDetailsView::SortFragmentEntries::__anon3565b0c00102(const TSharedPtr<FFragmentEntry>& A, const TSharedPtr<FFragmentEntry>& B)
```

Лямбда AST · строки 617–644

```
616 Захват лямбды — [this, bAscending]
618 Объявляет — int32 Cmp = 0;
620 Если (SortColumn == TypeColumnName)
622   Записывает в Cmp значение static_cast<int32>(A->Info->Type) - static_cast<int32>(B->Info->Type)
624 Иначе
624   Если (SortColumn == SizeColumnName)
626     Записывает в Cmp значение static_cast<int32>(A->Info->Size) - static_cast<int32>(B->Info->Size)
628   Иначе
628     Если (SortColumn == PreviousStepColumnName)
630       Записывает в Cmp значение A->RemovedAtStep - B->RemovedAtStep
632     Иначе
632       Если (SortColumn == CurrentStepColumnName)
634         Записывает в Cmp значение A->AddedAtStep - B->AddedAtStep
638 Если (Cmp == 0)
640   Записывает в Cmp значение A->Info->Name.Compare(B->Info->Name)
643 Возвращает bAscending ? Cmp < 0 : Cmp > 0
```

<a id="sym-1057182"></a>

## SMassEntityDetailsView::SLATE_BEGIN_ARGS

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 46 · function

```
SMassEntityDetailsView::SLATE_BEGIN_ARGS(SMassEntityDetailsView)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1057183"></a>

## SMassEntityDetailsView::SLATE_ARGUMENT

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 47 · prototype

```
SMassEntityDetailsView::SLATE_ARGUMENT(uint64,EntityId)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1057184"></a>

## SMassEntityDetailsView::SetScrubTime

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 52 · prototype

```
void SMassEntityDetailsView::SetScrubTime(double Time)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057173)

<a id="sym-1057185"></a>

## SMassEntityDetailsView::Tick

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 55 · prototype

```
void SMassEntityDetailsView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057174)

<a id="sym-1057186"></a>

## SMassEntityDetailsView::RebuildFragmentList

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 67 · prototype

```
void SMassEntityDetailsView::RebuildFragmentList()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057177)

<a id="sym-1057187"></a>

## SMassEntityDetailsView::SortFragmentEntries

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 68 · prototype

```
void SMassEntityDetailsView::SortFragmentEntries()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057180)

<a id="sym-1057188"></a>

## SMassEntityDetailsView::ResolveArchetypesAtScrubTime

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 69 · prototype

```
FArchetypeResolution SMassEntityDetailsView::ResolveArchetypesAtScrubTime() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057176)

<a id="sym-1057189"></a>

## SMassEntityDetailsView::GetSortModeForColumn

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 71 · prototype

```
EColumnSortMode::Type SMassEntityDetailsView::GetSortModeForColumn(FName ColumnId) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057178)

<a id="sym-1057190"></a>

## SMassEntityDetailsView::OnSortModeChanged

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 72 · prototype

```
void SMassEntityDetailsView::OnSortModeChanged(EColumnSortPriority::Type Priority,const FName & ColumnId,EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057179)

<a id="sym-1057191"></a>

## SMassEntityDetailsView::OnGenerateRow

Source/Editor/MassEntityEditor/Private/Trace/SMassEntityDetailsView.h, строка 74 · prototype

```
TSharedRef<ITableRow> SMassEntityDetailsView::OnGenerateRow(TSharedPtr<FFragmentEntry> Entry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057175)

<a id="sym-1057192"></a>

## FMassEntityEditorStyle::Initialize

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 12 · prototype

```
UE_API void FMassEntityEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057086)

<a id="sym-1057193"></a>

## FMassEntityEditorStyle::Shutdown

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 13 · prototype

```
UE_API void FMassEntityEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057087)

<a id="sym-1057194"></a>

## FMassEntityEditorStyle::Get

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 14 · function

```
TSharedPtr<ISlateStyle> FMassEntityEditorStyle::Get()
```

AST · строки 14–14

```
14 Возвращает StyleSet
```

<a id="sym-1057195"></a>

## FMassEntityEditorStyle::GetStyleSetName

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 15 · prototype

```
UE_API FName FMassEntityEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057088)

<a id="sym-1057196"></a>

## FMassEntityEditorStyle::GetBrush

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 17 · function

```
const FSlateBrush * FMassEntityEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=NULL)
```

Возвращает результат StyleSet->GetBrush с аргументами PropertyName, Specifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает StyleSet->GetBrush(PropertyName, Specifier)
```

<a id="sym-1057197"></a>

## FMassEntityEditorStyle::InContent

Source/Editor/MassEntityEditor/Public/MassEditorStyle.h, строка 22 · prototype

```
UE_API FString FMassEntityEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057085)

<a id="sym-1057198"></a>

## FMassEditorNotification::Show

Source/Editor/MassEntityEditor/Public/MassEntityEditor.h, строка 25 · prototype

```
UE_API void FMassEditorNotification::Show()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057089)

<a id="sym-1057199"></a>

## FMassEntityEditorModule::StartupModule

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 29 · prototype

```
UE_API void FMassEntityEditorModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1057200"></a>

## FMassEntityEditorModule::ShutdownModule

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 30 · prototype

```
UE_API void FMassEntityEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057092)

<a id="sym-1057201"></a>

## FMassEntityEditorModule::GetMenuExtensibilityManager

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 32 · function

```
TSharedPtr<FExtensibilityManager> FMassEntityEditorModule::GetMenuExtensibilityManager()
```

AST · строки 32–35

```
34 Возвращает MenuExtensibilityManager
```

<a id="sym-1057202"></a>

## FMassEntityEditorModule::GetToolBarExtensibilityManager

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 37 · function

```
TSharedPtr<FExtensibilityManager> FMassEntityEditorModule::GetToolBarExtensibilityManager()
```

AST · строки 37–40

```
39 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1057203"></a>

## FMassEntityEditorModule::GetProcessorClassCache

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 42 · function

```
TSharedPtr<FGraphNodeClassHelper> FMassEntityEditorModule::GetProcessorClassCache()
```

AST · строки 42–45

```
44 Возвращает ProcessorClassCache
```

<a id="sym-1057204"></a>

## FMassEntityEditorModule::OnWorldCleanup

Source/Editor/MassEntityEditor/Public/MassEntityEditorModule.h, строка 49 · prototype

```
UE_API void FMassEntityEditorModule::OnWorldCleanup(UWorld *,bool,bool)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057093)

<a id="sym-1057205"></a>

## UMassEntityEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 27 · prototype

```
UMassEntityEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPreTick,float)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1057206"></a>

## UMassEntityEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 28 · prototype

```
UMassEntityEditorSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostTick,float)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1057207"></a>

## UMassEntityEditorSubsystem::UMassEntityEditorSubsystem

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 30 · prototype

```
UE_API UMassEntityEditorSubsystem::UMassEntityEditorSubsystem()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057103)

<a id="sym-1057208"></a>

## UMassEntityEditorSubsystem::~UMassEntityEditorSubsystem

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 31 · prototype

```
UE_API UMassEntityEditorSubsystem::~UMassEntityEditorSubsystem()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057104)

<a id="sym-1057209"></a>

## UMassEntityEditorSubsystem::Get

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 33 · prototype

```
UE_API UMassEntityEditorSubsystem * UMassEntityEditorSubsystem::Get()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057105)

<a id="sym-1057210"></a>

## UMassEntityEditorSubsystem::GetMutableEntityManager

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 35 · function

```
TSharedRef<FMassEntityManager> UMassEntityEditorSubsystem::GetMutableEntityManager()
```

AST · строки 35–35

```
35 Возвращает EntityManager
```

<a id="sym-1057211"></a>

## UMassEntityEditorSubsystem::GetMutablePhaseManager

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 36 · function

```
TSharedRef<FMassProcessingPhaseManager> UMassEntityEditorSubsystem::GetMutablePhaseManager()
```

AST · строки 36–36

```
36 Возвращает PhaseManager
```

<a id="sym-1057212"></a>

## UMassEntityEditorSubsystem::GetOnPreTickDelegate

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 38 · function

```
FOnPreTick & UMassEntityEditorSubsystem::GetOnPreTickDelegate()
```

Границы Ctags · строки 38–38

```
38 Возвращает OnPreTickDelegate
```

<a id="sym-1057213"></a>

## UMassEntityEditorSubsystem::GetOnPostTickDelegate

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 39 · function

```
FOnPostTick & UMassEntityEditorSubsystem::GetOnPostTickDelegate()
```

Границы Ctags · строки 39–39

```
39 Возвращает OnPostTickDelegate
```

<a id="sym-1057214"></a>

## UMassEntityEditorSubsystem::RegisterDynamicProcessor

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 42 · prototype

```
UE_API void UMassEntityEditorSubsystem::RegisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057112)

Комментарий исходника

```
Registers a dynamic processor. This needs to be a fully formed processor and will be slotted in during the next tick.
```

<a id="sym-1057215"></a>

## UMassEntityEditorSubsystem::UnregisterDynamicProcessor

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 44 · prototype

```
UE_API void UMassEntityEditorSubsystem::UnregisterDynamicProcessor(UMassProcessor & Processor)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057113)

Комментарий исходника

```
Removes a previously registered dynamic processor of throws an assert if not found.
```

<a id="sym-1057216"></a>

## UMassEntityEditorSubsystem::Initialize

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 48 · prototype

```
UE_API void UMassEntityEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057106)

Комментарий исходника

```
USubsystem interface begin
```

<a id="sym-1057217"></a>

## UMassEntityEditorSubsystem::Deinitialize

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 49 · prototype

```
UE_API void UMassEntityEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057107)

<a id="sym-1057218"></a>

## UMassEntityEditorSubsystem::ShouldCreateSubsystem

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 50 · prototype

```
UE_API bool UMassEntityEditorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057108)

<a id="sym-1057219"></a>

## UMassEntityEditorSubsystem::InitializeMassInternals

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 53 · prototype

```
UE_API void UMassEntityEditorSubsystem::InitializeMassInternals()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057109)

<a id="sym-1057220"></a>

## UMassEntityEditorSubsystem::StopAndCleanUp

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 54 · prototype

```
UE_API void UMassEntityEditorSubsystem::StopAndCleanUp()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057110)

<a id="sym-1057221"></a>

## UMassEntityEditorSubsystem::Tick

Source/Editor/MassEntityEditor/Public/MassEntityEditorSubsystem.h, строка 57 · prototype

```
UE_API void UMassEntityEditorSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057111)

<a id="sym-1057222"></a>

## FMaterialDiffPanel::GeneratePanel

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 28 · prototype

```
void FMaterialDiffPanel::GeneratePanel(UEdGraph * NewGraph,UEdGraph * OldGraph)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057282)

Комментарий исходника

```
Generate a panel for NewGraph diffed against OldGraph
```

<a id="sym-1057223"></a>

## FMaterialDiffPanel::GeneratePanel

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 31 · prototype

```
void FMaterialDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057283)

Комментарий исходника

```
Generate a panel that displays the Graph and reflects the items in the DiffResults
```

<a id="sym-1057224"></a>

## FMaterialDiffPanel::CopySelectedNodes

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 34 · prototype

```
void FMaterialDiffPanel::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057288)

Комментарий исходника

```
Called when user hits keyboard shortcut to copy nodes
```

<a id="sym-1057225"></a>

## FMaterialDiffPanel::GetSelectedNodes

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 37 · prototype

```
FGraphPanelSelectionSet FMaterialDiffPanel::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057287)

Комментарий исходника

```
Gets whatever nodes are selected in the Graph Editor
```

<a id="sym-1057226"></a>

## FMaterialDiffPanel::CanCopyNodes

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 40 · prototype

```
bool FMaterialDiffPanel::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057289)

Комментарий исходника

```
Can user copy any of the selected nodes?
```

<a id="sym-1057227"></a>

## FMaterialDiffPanel::SelectDownstreamNodes

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 42 · prototype

```
void FMaterialDiffPanel::SelectDownstreamNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057290)

<a id="sym-1057228"></a>

## FMaterialDiffPanel::SelectUpstreamNodes

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 43 · prototype

```
void FMaterialDiffPanel::SelectUpstreamNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057291)

<a id="sym-1057229"></a>

## FMaterialDiffPanel::OnPreviewNode

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 45 · prototype

```
void FMaterialDiffPanel::OnPreviewNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057292)

<a id="sym-1057230"></a>

## FMaterialDiffPanel::FocusDiff

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 48 · prototype

```
void FMaterialDiffPanel::FocusDiff(UEdGraphPin & Pin)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057293)

Комментарий исходника

```
Functions used to focus/find a particular change in a diff result
```

<a id="sym-1057231"></a>

## FMaterialDiffPanel::FocusDiff

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 49 · prototype

```
void FMaterialDiffPanel::FocusDiff(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057294)

<a id="sym-1057232"></a>

## FMaterialDiffPanel::GetMaterialNodeDetailsViewWidget

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 51 · prototype

```
TSharedRef<SWidget> FMaterialDiffPanel::GetMaterialNodeDetailsViewWidget() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057295)

<a id="sym-1057233"></a>

## FMaterialDiffPanel::SetViewportToDisplay

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 53 · prototype

```
void FMaterialDiffPanel::SetViewportToDisplay()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057296)

<a id="sym-1057234"></a>

## FMaterialDiffPanel::GetViewportToDisplay

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 55 · prototype

```
TSharedRef<SWidget> FMaterialDiffPanel::GetViewportToDisplay() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057297)

<a id="sym-1057235"></a>

## FMaterialDiffPanel::SetViewportVisibility

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 57 · prototype

```
void FMaterialDiffPanel::SetViewportVisibility(bool bShowViewport)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057298)

<a id="sym-1057236"></a>

## FMaterialDiffPanel::SetPreviewExpression

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 59 · prototype

```
void FMaterialDiffPanel::SetPreviewExpression(UMaterialExpression * NewPreviewExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057299)

<a id="sym-1057237"></a>

## FMaterialDiffPanel::SetPreviewMaterial

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 61 · prototype

```
void FMaterialDiffPanel::SetPreviewMaterial(UMaterialInterface * InMaterialInterface) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057300)

<a id="sym-1057238"></a>

## FMaterialDiffPanel::UpdatePreviewMaterial

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 63 · prototype

```
void FMaterialDiffPanel::UpdatePreviewMaterial() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057301)

<a id="sym-1057239"></a>

## FMaterialDiffPanel::AddReferencedObjects

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 104 · prototype

```
void FMaterialDiffPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057302)

Комментарий исходника

```
Begin FGCObject interface
```

<a id="sym-1057240"></a>

## FMaterialDiffPanel::GetReferencerName

Source/Editor/MaterialEditor/Internal/DiffTool/MaterialDiffPanel.h, строка 105 · prototype

```
FString FMaterialDiffPanel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057303)

<a id="sym-1057241"></a>

## SMaterialDiff::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 36 · function

```
SMaterialDiff::SLATE_BEGIN_ARGS(SMaterialDiff)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1057242"></a>

## SMaterialDiff::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 37 · prototype

```
SMaterialDiff::SLATE_ARGUMENT(TObjectPtr<UMaterialGraph>,OldMaterialGraph)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1057243"></a>

## SMaterialDiff::~SMaterialDiff

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 48 · prototype

```
UE_API SMaterialDiff::~SMaterialDiff()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057327)

<a id="sym-1057244"></a>

## SMaterialDiff::OnGraphChanged

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 51 · prototype

```
UE_API void SMaterialDiff::OnGraphChanged(FMaterialToDiff * Diff)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057328)

Комментарий исходника

```
Called when a new Graph is clicked on by user
```

<a id="sym-1057245"></a>

## SMaterialDiff::OnGraphSelectionChanged

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 54 · prototype

```
UE_API void SMaterialDiff::OnGraphSelectionChanged(TSharedPtr<FMaterialToDiff> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057329)

Комментарий исходника

```
Called when user clicks on a new graph list item
```

<a id="sym-1057246"></a>

## SMaterialDiff::OnDiffListSelectionChanged

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 57 · prototype

```
UE_API void SMaterialDiff::OnDiffListSelectionChanged(TSharedPtr<FMaterialDiffResultItem> TheDiff)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057330)

Комментарий исходника

```
Called when user clicks on an entry in the listview of differences
```

<a id="sym-1057247"></a>

## SMaterialDiff::DefaultEmptyPanel

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 60 · prototype

```
UE_API TSharedRef<SWidget> SMaterialDiff::DefaultEmptyPanel()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057332)

Комментарий исходника

```
Helper function for generating an empty widget
```

<a id="sym-1057248"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 63 · prototype

```
UE_API TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(FText WindowTitle,TObjectPtr<UMaterialGraph> OldMaterialGraph,TObjectPtr<UMaterialGraph> NewMaterialGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057333)

Комментарий исходника

```
Helper function to create a window that holds a diff widget
```

<a id="sym-1057249"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 66 · prototype

```
UE_API TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(TObjectPtr<UMaterialGraph> OldMaterialGraph,TObjectPtr<UMaterialGraph> NewMaterialGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057334)

Комментарий исходника

```
Helper function to create a window that holds a diff widget (default window title)
```

<a id="sym-1057250"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 69 · prototype

```
UE_API TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(FText WindowTitle,TObjectPtr<UMaterialInstance> OldMaterialInstance,TObjectPtr<UMaterialInstance> NewMaterialInstance,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057361)

Комментарий исходника

```
Create a diff window for two material instances
```

<a id="sym-1057251"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 72 · prototype

```
UE_API TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(TObjectPtr<UMaterialInstance> OldMaterialInstance,TObjectPtr<UMaterialInstance> NewMaterialInstance,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057362)

Комментарий исходника

```
Create a diff window for two material instances (default window title)
```

<a id="sym-1057252"></a>

## SMaterialDiff::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 74 · prototype

```
SMaterialDiff::DECLARE_MULTICAST_DELEGATE_OneParam(FOnWindowClosedEvent,TSharedRef<SMaterialDiff>)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWindowClosedEvent,TSharedRef<SMaterialDiff>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1057253"></a>

## SMaterialDiff::NextDiff

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 79 · prototype

```
UE_API void SMaterialDiff::NextDiff()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057335)

Комментарий исходника

```
Called when user clicks button to go to next difference
```

<a id="sym-1057254"></a>

## SMaterialDiff::PrevDiff

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 82 · prototype

```
UE_API void SMaterialDiff::PrevDiff()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057336)

Комментарий исходника

```
Called when user clicks button to go to prev difference
```

<a id="sym-1057255"></a>

## SMaterialDiff::HasNextDiff

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 85 · prototype

```
UE_API bool SMaterialDiff::HasNextDiff() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057337)

Комментарий исходника

```
Called to determine whether we have a list of differences to cycle through
```

<a id="sym-1057256"></a>

## SMaterialDiff::HasPrevDiff

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 86 · prototype

```
UE_API bool SMaterialDiff::HasPrevDiff() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057338)

<a id="sym-1057257"></a>

## SMaterialDiff::ToggleViewport

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 89 · prototype

```
UE_API void SMaterialDiff::ToggleViewport()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057339)

Комментарий исходника

```
User toggles the option to show/hide preview viewports
```

<a id="sym-1057258"></a>

## SMaterialDiff::GetViewportImage

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 92 · prototype

```
UE_API FSlateIcon SMaterialDiff::GetViewportImage() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057340)

Комментарий исходника

```
Get the image to show for the toggle viewport option
```

<a id="sym-1057259"></a>

## SMaterialDiff::FindGraphToDiffEntry

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 95 · prototype

```
UE_API FMaterialToDiff * SMaterialDiff::FindGraphToDiffEntry(const FString & GraphPath)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057341)

Комментарий исходника

```
Find the FMaterialToDiff that displays the graph with GraphPath relative path
```

<a id="sym-1057260"></a>

## SMaterialDiff::FocusOnMaterialGraphRevisions

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 98 · prototype

```
UE_API void SMaterialDiff::FocusOnMaterialGraphRevisions(FMaterialToDiff * Diff)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057342)

Комментарий исходника

```
Bring these revisions of graph into focus on main display
```

<a id="sym-1057261"></a>

## SMaterialDiff::OnToggleLockView

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 101 · prototype

```
UE_API void SMaterialDiff::OnToggleLockView()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057343)

Комментарий исходника

```
User toggles the option to lock the views between the two material graphs
```

<a id="sym-1057262"></a>

## SMaterialDiff::OnToggleSplitViewMode

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 104 · prototype

```
UE_API void SMaterialDiff::OnToggleSplitViewMode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057344)

Комментарий исходника

```
User toggles the option to change the split view mode betwwen vertical and horizontal
```

<a id="sym-1057263"></a>

## SMaterialDiff::GetLockViewImage

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 107 · prototype

```
UE_API FSlateIcon SMaterialDiff::GetLockViewImage() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057345)

Комментарий исходника

```
Get the image to show for the toggle lock option
```

<a id="sym-1057264"></a>

## SMaterialDiff::GetSplitViewModeImage

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 110 · prototype

```
UE_API FSlateIcon SMaterialDiff::GetSplitViewModeImage() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057346)

Комментарий исходника

```
Get the image to show for the toggle split view mode option
```

<a id="sym-1057265"></a>

## SMaterialDiff::ResetGraphEditors

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 113 · prototype

```
UE_API void SMaterialDiff::ResetGraphEditors()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057347)

Комментарий исходника

```
Reset the graph editor, called when user switches graphs to display
```

<a id="sym-1057266"></a>

## SMaterialDiff::GetDiffPanelForNode

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 119 · prototype

```
UE_API FMaterialDiffPanel & SMaterialDiff::GetDiffPanelForNode(UEdGraphNode & Node)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057348)

Комментарий исходника

```
Get Graph editor associated with this Graph
```

<a id="sym-1057267"></a>

## SMaterialDiff::HandleGraphChanged

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 122 · prototype

```
UE_API void SMaterialDiff::HandleGraphChanged(const FString & GraphPath)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057349)

Комментарий исходника

```
Event handler that updates the graph view when user selects a new graph
```

<a id="sym-1057268"></a>

## SMaterialDiff::GenerateDifferencesList

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 125 · prototype

```
UE_API void SMaterialDiff::GenerateDifferencesList()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057351)

Комментарий исходника

```
Function used to generate the list of differences and the widgets needed to calculate that list
```

<a id="sym-1057269"></a>

## SMaterialDiff::OnCloseAssetEditor

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 128 · prototype

```
UE_API void SMaterialDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057353)

Комментарий исходника

```
Called when editor may need to be closed
```

<a id="sym-1057270"></a>

## SMaterialDiff::FMaterialGraphDiffControl::FMaterialGraphDiffControl

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 132 · function

```
SMaterialDiff::FMaterialGraphDiffControl::FMaterialGraphDiffControl()
```

AST · строки 132–134

```
132 Инициализирует — : Widget(), DiffControl(nullptr)
133 Пустое тело функции.
```

<a id="sym-1057271"></a>

## SMaterialDiff::GenerateMaterialGraphPanel

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 140 · prototype

```
UE_API FMaterialGraphDiffControl SMaterialDiff::GenerateMaterialGraphPanel()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057354)

<a id="sym-1057272"></a>

## SMaterialDiff::GenerateMaterialGraphWidgetForPanel

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 142 · prototype

```
UE_API TSharedRef<SOverlay> SMaterialDiff::GenerateMaterialGraphWidgetForPanel(FMaterialDiffPanel & OutDiffPanel) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057355)

<a id="sym-1057273"></a>

## SMaterialDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 143 · prototype

```
UE_API TSharedRef<SBox> SMaterialDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057356)

<a id="sym-1057274"></a>

## SMaterialDiff::SetCurrentMode

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 146 · prototype

```
UE_API void SMaterialDiff::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057357)

Комментарий исходника

```
Accessor and event handler for toggling between diff view modes - only GraphMode for now:
```

<a id="sym-1057275"></a>

## SMaterialDiff::GetCurrentMode

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 148 · function

```
FName SMaterialDiff::GetCurrentMode() const
```

AST · строки 148–148

```
148 Возвращает CurrentMode
```

<a id="sym-1057276"></a>

## SMaterialDiff::OnModeChanged

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 150 · prototype

```
UE_API void SMaterialDiff::OnModeChanged(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057358)

<a id="sym-1057277"></a>

## SMaterialDiff::UpdateTopSectionVisibility

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 152 · prototype

```
UE_API void SMaterialDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057359)

<a id="sym-1057278"></a>

## SMaterialDiff::SetCurrentWidgetIndex

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 154 · prototype

```
UE_API void SMaterialDiff::SetCurrentWidgetIndex(int32 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1057279"></a>

## SMaterialDiff::GetCurrentWidgetIndex

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 155 · prototype

```
UE_API int32 SMaterialDiff::GetCurrentWidgetIndex() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057326)

<a id="sym-1057280"></a>

## SMaterialDiff::AddMaterialInstanceDetailCustomization

Source/Editor/MaterialEditor/Internal/DiffTool/Widgets/SMaterialDiff.h, строка 205 · prototype

```
void SMaterialDiff::AddMaterialInstanceDetailCustomization(const TSharedRef<IDetailsView> & DetailsView)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057360)

Комментарий исходника

```
Registers FMaterialInstanceParameterDetails customization on instance diff details views
```

<a id="sym-1057281"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialEditorDiff,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1057282"></a>

## FMaterialDiffPanel::GeneratePanel

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 31 · function

```
void FMaterialDiffPanel::GeneratePanel(UEdGraph * NewGraph,UEdGraph * OldGraph)
```

AST · строки 31–36

```
33 Объявляет — const TSharedPtr<TArray<FDiffSingleResult>> Diff = MakeShared<TArray<FDiffSingleResult>>();
34 Вызывает FGraphDiffControl::DiffGraphs(OldGraph, NewGraph, *Diff)
35 Вызывает GeneratePanel(NewGraph, Diff, TAttribute<int32>{})
```

<a id="sym-1057283"></a>

## FMaterialDiffPanel::GeneratePanel

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 38 · function

```
void FMaterialDiffPanel::GeneratePanel(UEdGraph * Graph,TSharedPtr<TArray<FDiffSingleResult>> DiffResults,TAttribute<int32> FocusedDiffResult)
```

AST · строки 38–158

```
40 Если (GraphEditor.IsValid() && GraphEditor.Pin()->GetCurrentGraph() == Graph)
42   Завершает вызов без значения
46 Объявляет — TSharedPtr<SWidget> Widget = SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialGraphDiffPanelNoGraphTip", "Graph does not exist in this revision")) ];
55 Если (Graph)
57   Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
59   Объявляет — const auto SelectionChangedHandler = [this](const FGraphPanelSelectionSet& SelectionSet) { if (MaterialNodeDetailsView) { if (SelectionSet.Array().Num() == 1) { if (UMaterialGraphNode_Base* MaterialNode = Cast<UMaterialGraphNode_Base>(SelectionSet.Array()[0])) { MaterialNodeDetailsView->SetObject(MaterialNode->GetMaterialNodeOwner()); MaterialNodeDetailsView->HighlightProperty(PropertyToFocus); MaterialNodeDetailsView->SetVisibility(EVisibility::Visible); MaterialNodeDetailsView->SetIsPropertyEditingEnabledDelegate( FIsPropertyEditingEnabled::CreateLambda([]() { return false; })); } else if (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(SelectionSet.Array()[0])) { MaterialNodeDetailsView->SetObject(CommentNode); MaterialNodeDetailsView->SetVisibility(EVisibility::Visible); } else { MaterialNodeDetailsView->SetVisibility(EVisibility::Hidden); } } else { MaterialNodeDetailsView->SetVisibility(EVisibility::Hidden); } } };
89   Объявляет — const auto ContextMenuHandler = [this](UEdGraph* CurrentGraph, const UEdGraphNode* InGraphNode, const UEdGraphPin* InGraphPin, FMenuBuilder* MenuBuilder, bool bIsDebugging) { if (MenuBuilder) { MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy); MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().SelectDownstreamNodes); MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().SelectUpstreamNodes); if (const UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(InGraphNode)) { if (UMaterialExpression* MaterialExpression = MaterialGraphNode->MaterialExpression) { // Don't show preview option for bools if (!MaterialExpression->IsA(UMaterialExpressionStaticBool::StaticClass()) && !MaterialExpression->IsA(UMaterialExpressionStaticBoolParameter::StaticClass())) { // Add a preview node option if only one node is selected if (MaterialGraphNode->MaterialExpression == PreviewExpression) { // If we are already previewing the selected node, the menu option should tell the user that this will stop previewing MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().StopPreviewNode); } else { // The menu option should tell the user this node will be previewed. MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().StartPreviewNode); } } } } return FActionMenuContent(MenuBuilder->MakeWidget()); } return FActionMenuContent(); };
123   Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateLambda(SelectionChangedHandler)
124   Записывает в InEvents.OnCreateNodeOrPinMenu значение SGraphEditor::FOnCreateNodeOrPinMenu::CreateLambda(ContextMenuHandler)
127   Если (!GraphEditorCommands.IsValid())
129     Записывает в GraphEditorCommands значение MakeShared<FUICommandList>()
131     Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FMaterialDiffPanel::CopySelectedNodes), FCanExecuteAction::CreateRaw(this, &FMaterialDiffPanel::CanCopyNodes))
134     Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().SelectDownstreamNodes, FExecuteAction::CreateRaw(this, &FMaterialDiffPanel::SelectDownstreamNodes))
136     Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().SelectUpstreamNodes, FExecuteAction::CreateRaw(this, &FMaterialDiffPanel::SelectUpstreamNodes))
138     Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().StartPreviewNode, FExecuteAction::CreateRaw(this, &FMaterialDiffPanel::OnPreviewNode))
140     Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().StopPreviewNode, FExecuteAction::CreateRaw(this, &FMaterialDiffPanel::OnPreviewNode))
144   Объявляет — TSharedRef<SGraphEditor> Editor = SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .GraphToEdit(Graph) .GraphToDiff(nullptr) .DiffResults(DiffResults) .FocusedDiffResult(FocusedDiffResult) .IsEditable(false) .GraphEvents(InEvents);
153   Записывает в GraphEditor значение Editor
154   Записывает в Widget значение Editor
157 Вызывает GraphEditorBox->SetContent(Widget.ToSharedRef())
```

<a id="sym-1057284"></a>

## FMaterialDiffPanel::GeneratePanel::__anon075f27f90102

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 59 · function

```
FMaterialDiffPanel::GeneratePanel::__anon075f27f90102(const FGraphPanelSelectionSet& SelectionSet)
```

Лямбда AST · строки 59–87

```
59 Захват лямбды — [this]
60 Если (MaterialNodeDetailsView)
62   Если (SelectionSet.Array().Num() == 1)
64     Если (UMaterialGraphNode_Base* MaterialNode = Cast<UMaterialGraphNode_Base>(SelectionSet.Array()[0]))
66       Вызывает MaterialNodeDetailsView->SetObject(MaterialNode->GetMaterialNodeOwner())
67       Вызывает MaterialNodeDetailsView->HighlightProperty(PropertyToFocus)
68       Вызывает MaterialNodeDetailsView->SetVisibility(EVisibility::Visible)
69       Вызывает MaterialNodeDetailsView->SetIsPropertyEditingEnabledDelegate( FIsPropertyEditingEnabled::CreateLambda([]() { return false; }))
72     Иначе
72       Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(SelectionSet.Array()[0]))
74         Вызывает MaterialNodeDetailsView->SetObject(CommentNode)
75         Вызывает MaterialNodeDetailsView->SetVisibility(EVisibility::Visible)
77       Иначе
79         Вызывает MaterialNodeDetailsView->SetVisibility(EVisibility::Hidden)
82   Иначе
84     Вызывает MaterialNodeDetailsView->SetVisibility(EVisibility::Hidden)
```

<a id="sym-1057285"></a>

## FMaterialDiffPanel::GeneratePanel::__anon075f27f90102::__anon075f27f90202

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 70 · function

```
FMaterialDiffPanel::GeneratePanel::__anon075f27f90102::__anon075f27f90202()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Возвращает false
```

<a id="sym-1057286"></a>

## FMaterialDiffPanel::GeneratePanel::__anon075f27f90302

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 89 · function

```
FMaterialDiffPanel::GeneratePanel::__anon075f27f90302(UEdGraph* CurrentGraph, const UEdGraphNode* InGraphNode, const UEdGraphPin* InGraphPin, FMenuBuilder* MenuBuilder, bool bIsDebugging)
```

Лямбда AST · строки 89–121

```
89 Захват лямбды — [this]
90 Если (MenuBuilder)
92   Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy)
93   Вызывает MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().SelectDownstreamNodes)
94   Вызывает MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().SelectUpstreamNodes)
95   Если (const UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(InGraphNode))
97     Если (UMaterialExpression* MaterialExpression = MaterialGraphNode->MaterialExpression)
100       Если (!MaterialExpression->IsA(UMaterialExpressionStaticBool::StaticClass()) && !MaterialExpression->IsA(UMaterialExpressionStaticBoolParameter::StaticClass()))
103         Если (MaterialGraphNode->MaterialExpression == PreviewExpression)
106           Вызывает MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().StopPreviewNode)
108         Иначе
111           Вызывает MenuBuilder->AddMenuEntry(FMaterialEditorCommands::Get().StartPreviewNode)
117   Возвращает FActionMenuContent(MenuBuilder->MakeWidget())
120 Возвращает FActionMenuContent()
```

<a id="sym-1057287"></a>

## FMaterialDiffPanel::GetSelectedNodes

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 160 · function

```
FGraphPanelSelectionSet FMaterialDiffPanel::GetSelectedNodes() const
```

AST · строки 160–171

```
162 Объявляет — FGraphPanelSelectionSet CurrentSelection{};
163 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin();
165 Если (FocusedGraphEd.IsValid())
167   Записывает в CurrentSelection значение FocusedGraphEd->GetSelectedNodes()
170 Возвращает CurrentSelection
```

<a id="sym-1057288"></a>

## FMaterialDiffPanel::CopySelectedNodes

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 173 · function

```
void FMaterialDiffPanel::CopySelectedNodes()
```

AST · строки 173–181

```
176 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
178 Объявляет — FString ExportedText;
179 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
180 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-1057289"></a>

## FMaterialDiffPanel::CanCopyNodes

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 183 · function

```
bool FMaterialDiffPanel::CanCopyNodes() const
```

AST · строки 183–197

```
186 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
187 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
189   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
190   Если (Node && Node->CanDuplicateNode())
192     Возвращает true
196 Возвращает false
```

<a id="sym-1057290"></a>

## FMaterialDiffPanel::SelectDownstreamNodes

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 199 · function

```
void FMaterialDiffPanel::SelectDownstreamNodes() const
```

AST · строки 199–261

```
201 Объявляет — TArray<UMaterialGraphNode*> NodesToCheck;
202 Объявляет — TArray<UMaterialGraphNode*> CheckedNodes;
203 Объявляет — TArray<UMaterialGraphNode*> NodesToSelect;
205 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
207 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
209   Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
210   Если (GraphNode)
212     Вызывает NodesToCheck.Add(GraphNode)
216 Объявляет — int32 WatchDogWhile = 0;
217 Объявляет — static constexpr int32 LimitIteration = 100;
218 Цикл с условием — while (WatchDogWhile++ < LimitIteration && NodesToCheck.Num() > 0)
220   Объявляет — UMaterialGraphNode* CurrentNode = NodesToCheck.Last();
221   Перебор — for (UEdGraphPin* Pin : CurrentNode->Pins)
223     Если (Pin->Direction == EGPD_Output)
225       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
227         Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Pin->LinkedTo[LinkIndex]->GetOwningNode());
228         Если (LinkedNode)
230           Объявляет — int32 FoundIndex = -1;
231           Вызывает CheckedNodes.Find(LinkedNode, FoundIndex)
233           Если (FoundIndex < 0)
235             Вызывает NodesToSelect.Add(LinkedNode)
236             Вызывает NodesToCheck.Add(LinkedNode)
244   Вызывает CheckedNodes.Add(CurrentNode)
245   Вызывает NodesToCheck.Remove(CurrentNode)
248 Если (WatchDogWhile >= LimitIteration)
250   Вызывает UE_LOGF(LogMaterialEditorDiff, Warning, "FMaterialDiffPanel::SelectDownstreamNodes - Infinite loop encounter")
251   Завершает вызов без значения
254 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin())
256   Цикл — for (int32 Index = 0; Index < NodesToSelect.Num(); ++Index)
258     Вызывает FocusedGraphEd->SetNodeSelection(NodesToSelect[Index], true)
```

<a id="sym-1057291"></a>

## FMaterialDiffPanel::SelectUpstreamNodes

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 263 · function

```
void FMaterialDiffPanel::SelectUpstreamNodes() const
```

AST · строки 263–325

```
265 Объявляет — TArray<UMaterialGraphNode*> NodesToCheck;
266 Объявляет — TArray<UMaterialGraphNode*> CheckedNodes;
267 Объявляет — TArray<UMaterialGraphNode*> NodesToSelect;
269 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
271 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
273   Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
274   Если (GraphNode)
276     Вызывает NodesToCheck.Add(GraphNode)
280 Объявляет — int32 WatchDogWhile = 0;
281 Объявляет — static constexpr int32 LimitIteration = 100;
282 Цикл с условием — while (WatchDogWhile++ < LimitIteration && NodesToCheck.Num() > 0)
284   Объявляет — UMaterialGraphNode* CurrentNode = NodesToCheck.Last();
285   Перебор — for (UEdGraphPin* Pin : CurrentNode->Pins)
287     Если (Pin->Direction == EGPD_Input)
289       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
291         Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Pin->LinkedTo[LinkIndex]->GetOwningNode());
292         Если (LinkedNode)
294           Объявляет — int32 FoundIndex = -1;
295           Вызывает CheckedNodes.Find(LinkedNode, FoundIndex)
297           Если (FoundIndex < 0)
299             Вызывает NodesToSelect.Add(LinkedNode)
300             Вызывает NodesToCheck.Add(LinkedNode)
308   Вызывает CheckedNodes.Add(CurrentNode)
309   Вызывает NodesToCheck.Remove(CurrentNode)
312 Если (WatchDogWhile >= LimitIteration)
314   Вызывает UE_LOGF(LogMaterialEditorDiff, Warning, "FMaterialDiffPanel::SelectUpstreamNodes - Infinite loop encounter")
315   Завершает вызов без значения
318 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin())
320   Цикл — for (int32 Index = 0; Index < NodesToSelect.Num(); ++Index)
322     Вызывает FocusedGraphEd->SetNodeSelection(NodesToSelect[Index], true)
```

<a id="sym-1057292"></a>

## FMaterialDiffPanel::OnPreviewNode

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 327 · function

```
void FMaterialDiffPanel::OnPreviewNode()
```

AST · строки 327–346

```
329 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
330 Если (SelectedNodes.Num() == 1)
332   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
334     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
335     Если (GraphNode)
337       Если (TSharedPtr<SGraphEditor> FocusedGraphEd = GraphEditor.Pin())
339         Вызывает FocusedGraphEd->NotifyGraphChanged()
342       Вызывает SetPreviewExpression(GraphNode->MaterialExpression)
```

<a id="sym-1057293"></a>

## FMaterialDiffPanel::FocusDiff

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 348 · function

```
void FMaterialDiffPanel::FocusDiff(UEdGraphPin & Pin)
```

AST · строки 348–354

```
350 Если (GraphEditor.IsValid())
352   Вызывает GraphEditor.Pin()->JumpToPin(&Pin)
```

<a id="sym-1057294"></a>

## FMaterialDiffPanel::FocusDiff

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 356 · function

```
void FMaterialDiffPanel::FocusDiff(UEdGraphNode & Node)
```

AST · строки 356–362

```
358 Если (GraphEditor.IsValid())
360   Вызывает GraphEditor.Pin()->JumpToNode(&Node, false)
```

<a id="sym-1057295"></a>

## FMaterialDiffPanel::GetMaterialNodeDetailsViewWidget

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 364 · function

```
TSharedRef<SWidget> FMaterialDiffPanel::GetMaterialNodeDetailsViewWidget() const
```

AST · строки 364–368

```
367 Возвращает MaterialNodeDetailsView ? MaterialNodeDetailsView.ToSharedRef() : TSharedRef<SWidget>(SNew(SBorder))
```

<a id="sym-1057296"></a>

## FMaterialDiffPanel::SetViewportToDisplay

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 370 · function

```
void FMaterialDiffPanel::SetViewportToDisplay()
```

AST · строки 370–434

```
373 Объявляет — UMaterialInterface* PreviewTarget = nullptr;
375 Если (MaterialInstance)
377   Записывает в PreviewTarget значение MaterialInstance
379 Иначе
379   Если (MaterialGraph)
381     Записывает в PreviewTarget значение MaterialGraph->Material
384 Если (!PreviewTarget)
386   Завершает вызов без значения
389 Если (PreviewTarget->IsUIMaterial())
391   Вызывает SAssignNew(Preview2DViewport, SMaterialEditorUIPreviewViewport, PreviewTarget)
394 Вызывает SAssignNew(Preview3DViewport, SMaterialEditor3DPreviewViewport) .PreviewMaterial(PreviewTarget)
397 Если (Preview3DViewport->PreviewMeshComponent != nullptr)
399   Вызывает Preview3DViewport->GetViewportClient()->FocusViewportOnBox(Preview3DViewport->PreviewMeshComponent->Bounds.GetBox(), true)
403 Если (MaterialGraph->MaterialFunction && MaterialGraph->Material)
405   Объявляет — bool bSetPreviewExpression = false;
406   Объявляет — UMaterialExpressionFunctionOutput* FirstOutput = nullptr;
407   Цикл — for (int32 ExpressionIndex = MaterialGraph->Material->GetExpressions().Num() - 1; ExpressionIndex >= 0; ExpressionIndex--)
409     Объявляет — UMaterialExpression* Expression = MaterialGraph->Material->GetExpressions()[ExpressionIndex];
412     Записывает в Expression->Function значение nullptr
413     Записывает в Expression->Material значение MaterialGraph->Material
415     Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
416     Если (FunctionOutput)
418       Записывает в FirstOutput значение FunctionOutput
419       Если (FunctionOutput->bLastPreviewed)
421         Записывает в bSetPreviewExpression значение true
424         Вызывает SetPreviewExpression(FunctionOutput)
429   Если (!bSetPreviewExpression && FirstOutput)
431     Вызывает SetPreviewExpression(FirstOutput)
```

<a id="sym-1057297"></a>

## FMaterialDiffPanel::GetViewportToDisplay

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 436 · function

```
TSharedRef<SWidget> FMaterialDiffPanel::GetViewportToDisplay() const
```

AST · строки 436–444

```
438 Если (Preview2DViewport)
440   Возвращает Preview2DViewport.ToSharedRef()
443 Возвращает Preview3DViewport ? Preview3DViewport.ToSharedRef() : TSharedRef<SWidget>(SNew(SBorder))
```

<a id="sym-1057298"></a>

## FMaterialDiffPanel::SetViewportVisibility

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 446 · function

```
void FMaterialDiffPanel::SetViewportVisibility(bool bShowViewport)
```

AST · строки 446–457

```
448 Если (Preview2DViewport)
450   Вызывает Preview2DViewport->SetVisibility(bShowViewport ? EVisibility::Visible : EVisibility::Collapsed)
453 Если (Preview3DViewport)
455   Вызывает Preview3DViewport->SetVisibility(bShowViewport ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-1057299"></a>

## FMaterialDiffPanel::SetPreviewExpression

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 459 · function

```
void FMaterialDiffPanel::SetPreviewExpression(UMaterialExpression * NewPreviewExpression)
```

AST · строки 459–533

```
461 Если (!MaterialGraph)
463   Завершает вызов без значения
466 Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(NewPreviewExpression);
468 Объявляет — const UMaterial* Material = MaterialGraph->Material;
470 Если (!NewPreviewExpression || PreviewExpression == NewPreviewExpression)
472   Если (FunctionOutput)
474     Записывает в FunctionOutput->bLastPreviewed значение false
477   Записывает в PreviewExpression значение nullptr
478   Если (ExpressionPreviewMaterial)
480     Вызывает ExpressionPreviewMaterial->GetExpressionCollection().Empty()
482   Вызывает SetPreviewMaterial(MaterialGraph->Material)
484   Вызывает UpdatePreviewMaterial()
486 Иначе
488   Если (ExpressionPreviewMaterial == nullptr)
491     Записывает в ExpressionPreviewMaterial значение NewObject<UPreviewMaterial>(GetTransientPackage(), NAME_None, RF_Public)
492     Записывает в ExpressionPreviewMaterial->bIsPreviewMaterial значение true
493     Записывает в ExpressionPreviewMaterial->bEnableNewHLSLGenerator значение Material->IsUsingNewHLSLGenerator()
496     Если (Material->IsUIMaterial())
498       Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_UI
500     Иначе
500       Если (Material->IsPostProcessMaterial())
502         Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_PostProcess
506   Если (FunctionOutput)
508     Записывает в FunctionOutput->bLastPreviewed значение true
510   Иначе
513     Объявляет — UMaterialExpressionBreakMaterialAttributes* BreakExpr = Cast<UMaterialExpressionBreakMaterialAttributes>(NewPreviewExpression);
514     Если (BreakExpr && BreakExpr->GetInput(0) && BreakExpr->GetInput(0)->Expression)
516       Записывает в NewPreviewExpression значение BreakExpr->GetInput(0)->Expression
522   Вызывает ExpressionPreviewMaterial->AssignExpressionCollection(Material->GetExpressionCollection())
525   Вызывает SetPreviewMaterial(ExpressionPreviewMaterial)
528   Записывает в PreviewExpression значение NewPreviewExpression
531   Вызывает UpdatePreviewMaterial()
```

<a id="sym-1057300"></a>

## FMaterialDiffPanel::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 536 · function

```
void FMaterialDiffPanel::SetPreviewMaterial(UMaterialInterface * InMaterialInterface) const
```

AST · строки 536–547

```
538 Если (Preview2DViewport)
540   Вызывает Preview2DViewport->SetPreviewMaterial(InMaterialInterface)
543 Если (Preview3DViewport)
545   Вызывает Preview3DViewport->SetPreviewMaterial(InMaterialInterface)
```

<a id="sym-1057301"></a>

## FMaterialDiffPanel::UpdatePreviewMaterial

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 549 · function

```
void FMaterialDiffPanel::UpdatePreviewMaterial() const
```

AST · строки 549–586

```
551 Если (!MaterialGraph)
553   Завершает вызов без значения
556 Если (PreviewExpression && ExpressionPreviewMaterial)
558   Вызывает ExpressionPreviewMaterial->UpdateCachedExpressionData()
559   Вызывает PreviewExpression->ConnectToPreviewMaterial(ExpressionPreviewMaterial, 0)
562 Объявляет — const UMaterial* Material = MaterialGraph->Material;
564 Если (PreviewExpression)
566   Вызывает check(ExpressionPreviewMaterial)
570   Вызывает ExpressionPreviewMaterial->AssignExpressionCollection(Material->GetExpressionCollection())
571   Записывает в ExpressionPreviewMaterial->bEnableNewHLSLGenerator значение Material->IsUsingNewHLSLGenerator()
573   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
574   Вызывает UpdateContext.AddMaterial(ExpressionPreviewMaterial)
577   Вызывает ExpressionPreviewMaterial->PreEditChange(nullptr)
578   Вызывает ExpressionPreviewMaterial->PostEditChange()
582 Если (Preview3DViewport)
584   Вызывает Preview3DViewport->RefreshViewport()
```

<a id="sym-1057302"></a>

## FMaterialDiffPanel::AddReferencedObjects

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 588 · function

```
void FMaterialDiffPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 588–595

```
590 Вызывает Collector.AddReferencedObject(ExpressionPreviewMaterial)
591 Вызывает Collector.AddReferencedObject(PreviewExpression)
592 Вызывает Collector.AddReferencedObject(MaterialGraph)
593 Вызывает Collector.AddReferencedObject(MaterialInstance)
594 Вызывает Collector.AddReferencedObject(EditorProxy)
```

<a id="sym-1057303"></a>

## FMaterialDiffPanel::GetReferencerName

Source/Editor/MaterialEditor/Private/DiffTool/MaterialDiffPanel.cpp, строка 597 · function

```
FString FMaterialDiffPanel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMaterialDiffPanel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 597–600

```
599 Возвращает TEXT("FMaterialDiffPanel")
```

<a id="sym-1057304"></a>

## FMaterialToDiff::FMaterialToDiff

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 15 · function

```
FMaterialToDiff::FMaterialToDiff(SMaterialDiff * InDiffWidget,UMaterialGraph * InOldGraph,UMaterialGraph * InNewGraph,const FRevisionInfo & InOldRevision,const FRevisionInfo & InNewRevision)
```

AST · строки 15–26

```
16 Инициализирует — : FoundDiffs(MakeShared<TArray<FDiffSingleResult>>()) , DiffWidget(InDiffWidget) , OldGraph(InOldGraph) , NewGraph(InNewGraph) , OldRevision(InOldRevision) , NewRevision(InNewRevision)
23 Вызывает check(InOldGraph || InNewGraph)
25 Вызывает BuildDiffSourceArray()
```

<a id="sym-1057305"></a>

## FMaterialToDiff::~FMaterialToDiff

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 28 · function

```
FMaterialToDiff::~FMaterialToDiff()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1057306"></a>

## FMaterialToDiff::GenerateTreeEntries

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 32 · function

```
void FMaterialToDiff::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

AST · строки 32–76

```
34 Если (!DiffListSource.IsEmpty())
36   Записывает в RealDifferencesStartIndex значение OutRealDifferences.Num()
39 Объявляет — TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> Children;
40 Перебор — for (const TSharedPtr<FMaterialDiffResultItem>& Difference : DiffListSource)
42   Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> ChildEntry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(DiffWidget, &SMaterialDiff::OnDiffListSelectionChanged, Difference), FGenerateDiffEntryWidget::CreateSP(Difference.ToSharedRef(), &FMaterialDiffResultItem::GenerateWidget));
45   Вызывает Children.Push(ChildEntry)
46   Вызывает OutRealDifferences.Push(ChildEntry)
49 Если (Children.Num() == 0)
52   Вызывает Children.Push(FBlueprintDifferenceTreeEntry::NoDifferencesEntry())
55 Объявляет — TSharedPtr<FBlueprintDifferenceTreeEntry> Entry = MakeShared<FBlueprintDifferenceTreeEntry>( FOnDiffEntryFocused::CreateSP(DiffWidget, &SMaterialDiff::OnGraphSelectionChanged, TSharedPtr<FMaterialToDiff>(AsShared()), ESelectInfo::Direct), FGenerateDiffEntryWidget::CreateSP(AsShared(), &FMaterialToDiff::GenerateCategoryWidget), Children);
59 Вызывает OutTreeEntries.Push(Entry)
62 Объявляет — FString GraphName;
63 Объявляет — const UMaterialGraph* Graph = OldGraph ? OldGraph : NewGraph;
64 Если (const UEdGraphSchema* Schema = Graph->GetSchema())
66   Объявляет — FGraphDisplayInfo DisplayInfo;
67   Вызывает Schema->GetGraphDisplayInformation(*Graph, DisplayInfo)
69   Записывает в GraphName значение DisplayInfo.DisplayName.ToString()
71 Иначе
73   Записывает в GraphName значение Graph->GetFName().ToString()
75 Вызывает GenerateCategoryCommentTreeEntries(OutTreeEntries.Last()->Children, OutRealDifferences, GraphName)
```

<a id="sym-1057307"></a>

## FMaterialToDiff::GetOldGraph

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 78 · function

```
UMaterialGraph * FMaterialToDiff::GetOldGraph() const
```

AST · строки 78–81

```
80 Возвращает OldGraph
```

<a id="sym-1057308"></a>

## FMaterialToDiff::GetNewGraph

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 83 · function

```
UMaterialGraph * FMaterialToDiff::GetNewGraph() const
```

AST · строки 83–86

```
85 Возвращает NewGraph
```

<a id="sym-1057309"></a>

## FMaterialToDiff::GetToolTip

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 88 · function

```
FText FMaterialToDiff::GetToolTip()
```

AST · строки 88–115

```
90 Если (OldGraph && NewGraph)
92   Если (DiffListSource.Num() > 0)
94     Возвращает LOCTEXT("ContainsDifferences", "Revisions are different")
96   Иначе
98     Возвращает LOCTEXT("MaterialGraphsIdentical", "Revisions appear to be identical")
101 Иначе
103   Объявляет — UMaterialGraph* GoodGraph = OldGraph ? OldGraph : NewGraph;
104   Вызывает check(GoodGraph)
105   Объявляет — const FRevisionInfo& Revision = NewGraph ? OldRevision : NewRevision;
106   Объявляет — FText RevisionText = LOCTEXT("CurrentRevision", "Current Revision");
108   Если (!Revision.Revision.IsEmpty())
110     Записывает в RevisionText значение FText::Format(LOCTEXT("Revision Number", "Revision {0}"), FText::FromString(Revision.Revision))
113   Возвращает FText::Format(LOCTEXT("MissingGraph", "Graph '{0}' missing from {1}"), FText::FromString(GoodGraph->GetName()), RevisionText)
```

<a id="sym-1057310"></a>

## FMaterialToDiff::GenerateCategoryWidget

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 117 · function

```
TSharedRef<SWidget> FMaterialToDiff::GenerateCategoryWidget()
```

AST · строки 117–154

```
119 Объявляет — const UMaterialGraph* Graph = OldGraph ? OldGraph : NewGraph;
120 Вызывает check(Graph)
122 Объявляет — FLinearColor Color = (OldGraph && NewGraph) ? DiffViewUtils::Identical() : FLinearColor(0.3f, 0.3f, 1.f);
124 Объявляет — const bool bHasDiffs = DiffListSource.Num() > 0;
126 Если (bHasDiffs)
128   Записывает в Color значение DiffViewUtils::Differs()
131 Объявляет — FText GraphName;
132 Если (const UEdGraphSchema* Schema = Graph->GetSchema())
134   Объявляет — FGraphDisplayInfo DisplayInfo;
135   Вызывает Schema->GetGraphDisplayInformation(*Graph, DisplayInfo)
137   Записывает в GraphName значение DisplayInfo.DisplayName
139 Иначе
141   Записывает в GraphName значение FText::FromName(Graph->GetFName())
144 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(STextBlock) .ColorAndOpacity(Color) .Text(GraphName) .ToolTipText(GetToolTip()) ] +DiffViewUtils::Box(OldGraph != nullptr, Color) +DiffViewUtils::Box(NewGraph != nullptr, Color)
```

<a id="sym-1057311"></a>

## FMaterialToDiff::BuildDiffSourceArray

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.cpp, строка 156 · function

```
void FMaterialToDiff::BuildDiffSourceArray()
```

AST · строки 156–189

```
158 Вызывает FoundDiffs->Empty()
159 Вызывает FGraphDiffControl::DiffGraphs(OldGraph, NewGraph, *FoundDiffs)
161 Вызывает Algo::SortBy(*FoundDiffs, &FDiffSingleResult::Diff)
163 Вызывает DiffListSource.Empty()
164 Перебор — for (const FDiffSingleResult& Diff : *FoundDiffs)
166   Объявляет — TSharedRef<FMaterialDiffResultItem> DiffResultItem = MakeShared<FMaterialDiffResultItem>(Diff);
168   Если (Diff.Diff == EDiffType::NODE_PROPERTY && Diff.Object1 && Diff.Object2)
170     Цикл — for (TFieldIterator<FProperty> PropertyIt(Diff.Object1->GetClass(), EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
173       Если (PropertyIt->GetName().Equals(Diff.DisplayString.ToString()))
175         Вызывает DiffResultItem->Property.AddProperty(FPropertyInfo(*PropertyIt))
178         Записывает в DiffResultItem->Result.DisplayString значение FText::Format(LOCTEXT("Diff_MaterialGraphNodePropertyFormat", "Property Changed: {0} in {1}"), FText::FromString(PropertyIt->GetName()), FText::FromString(Diff.Object1->GetName()))
182         Выходит из ближайшего цикла или switch — break;
187   Вызывает DiffListSource.Add(DiffResultItem)
```

<a id="sym-1057312"></a>

## FMaterialToDiff::FMaterialToDiff

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 18 · prototype

```
FMaterialToDiff::FMaterialToDiff(SMaterialDiff * DiffWidget,UMaterialGraph * OldGraph,UMaterialGraph * NewGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057304)

<a id="sym-1057313"></a>

## FMaterialToDiff::GenerateTreeEntries

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 22 · prototype

```
void FMaterialToDiff::GenerateTreeEntries(TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutTreeEntries,TArray<TSharedPtr<FBlueprintDifferenceTreeEntry>> & OutRealDifferences)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057306)

Комментарий исходника

```
Add widgets to the differences tree
```

<a id="sym-1057314"></a>

## FMaterialToDiff::GetOldGraph

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 25 · prototype

```
UMaterialGraph * FMaterialToDiff::GetOldGraph() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057307)

Комментарий исходника

```
Get old(left) graph
```

<a id="sym-1057315"></a>

## FMaterialToDiff::GetNewGraph

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 28 · prototype

```
UMaterialGraph * FMaterialToDiff::GetNewGraph() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057308)

Комментарий исходника

```
Get new(right) graph
```

<a id="sym-1057316"></a>

## FMaterialToDiff::GetToolTip

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 39 · prototype

```
FText FMaterialToDiff::GetToolTip()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057309)

Комментарий исходника

```
Get tooltip for category
```

<a id="sym-1057317"></a>

## FMaterialToDiff::GenerateCategoryWidget

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 42 · prototype

```
TSharedRef<SWidget> FMaterialToDiff::GenerateCategoryWidget()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057310)

Комментарий исходника

```
Generate Widget for category list
```

<a id="sym-1057318"></a>

## FMaterialToDiff::BuildDiffSourceArray

Source/Editor/MaterialEditor/Private/DiffTool/MaterialToDiff.h, строка 45 · prototype

```
void FMaterialToDiff::BuildDiffSourceArray()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057311)

Комментарий исходника

```
Build up the Diff Source Array
```

<a id="sym-1057319"></a>

## SMaterialDiff::Construct

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 43 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMaterialDiff::Construct(const FArguments & InArgs)
```

AST · строки 43–414

```
45 Вызывает check(InArgs._OldMaterialGraph || InArgs._NewMaterialGraph || InArgs._OldMaterialInstance || InArgs._NewMaterialInstance)
47 Если (InArgs._OldMaterialInstance || InArgs._NewMaterialInstance)
49   Записывает в PanelOld.MaterialInstance значение InArgs._OldMaterialInstance
50   Записывает в PanelNew.MaterialInstance значение InArgs._NewMaterialInstance
55   Объявляет — auto CreateEditorProxy = [](UMaterialInstance* MI) -> UMaterialEditorInstanceConstant* { UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>(MI); if (!MIC) { return nullptr; } UMaterialEditorInstanceConstant* Proxy = NewObject<UMaterialEditorInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional); Proxy->SetSourceInstance(MIC); return Proxy; };
68   Записывает в PanelOld.EditorProxy значение CreateEditorProxy(PanelOld.MaterialInstance)
69   Записывает в PanelNew.EditorProxy значение CreateEditorProxy(PanelNew.MaterialInstance)
71   Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
72   Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
76   Объявляет — auto BuildResolvedGraph = [](UMaterial* ParentCopy, UMaterialInstance* Instance) -> UMaterialGraph* { UMaterialGraph* Graph = CastChecked<UMaterialGraph>( FBlueprintEditorUtils::CreateNewGraph( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass())); Graph->Material = ParentCopy; Graph->MaterialFunction = nullptr; Graph->RebuildGraph(); // Apply static switch overrides from the instance if (Instance) { FStaticParameterSet StaticParams = Instance->GetStaticParameters(); TMap<FName, bool> SwitchOverrides; for (const FStaticSwitchParameter& Param : StaticParams.StaticSwitchParameters) { if (Param.bOverride) { SwitchOverrides.Add(Param.ParameterInfo.Name, Param.Value); } } for (UEdGraphNode* Node : Graph->Nodes) { if (UMaterialGraphNode* MatNode = Cast<UMaterialGraphNode>(Node)) { if (UMaterialExpressionStaticSwitchParameter* SwitchExpr = Cast<UMaterialExpressionStaticSwitchParameter>(MatNode->MaterialExpression)) { if (const bool* Override = SwitchOverrides.Find(SwitchExpr->ParameterName)) { SwitchExpr->DefaultValue = *Override; } } } } } return Graph; };
120   Если (UMaterial* OldParent = PanelOld.MaterialInstance ? PanelOld.MaterialInstance->GetMaterial() : nullptr)
122     Записывает в PanelOld.MaterialGraph значение BuildResolvedGraph(DuplicateObject<UMaterial>(OldParent, GetTransientPackage()), PanelOld.MaterialInstance)
124   Если (UMaterial* NewParent = PanelNew.MaterialInstance ? PanelNew.MaterialInstance->GetMaterial() : nullptr)
126     Записывает в PanelNew.MaterialGraph значение BuildResolvedGraph(DuplicateObject<UMaterial>(NewParent, GetTransientPackage()), PanelNew.MaterialInstance)
130   Если (PanelOld.MaterialInstance && PanelNew.MaterialInstance)
132     Объявляет — const bool bSameParent = PanelOld.MaterialInstance->GetMaterial() == PanelNew.MaterialInstance->GetMaterial();
133     Объявляет — const bool bHasStaticPermutation = PanelOld.MaterialInstance->bHasStaticPermutationResource || PanelNew.MaterialInstance->bHasStaticPermutationResource;
134     Записывает в bShowGraphDiff значение bSameParent && bHasStaticPermutation
137 Иначе
139   Записывает в PanelOld.MaterialGraph значение InArgs._OldMaterialGraph
140   Записывает в PanelNew.MaterialGraph значение InArgs._NewMaterialGraph
141   Записывает в PanelOld.RevisionInfo значение InArgs._OldRevision
142   Записывает в PanelNew.RevisionInfo значение InArgs._NewRevision
144   Записывает в PanelOld.bShowAssetName значение InArgs._ShowAssetNames
145   Записывает в PanelNew.bShowAssetName значение InArgs._ShowAssetNames
147   Записывает в bShowGraphDiff значение true
150 Объявляет — UObject* OldAsset = nullptr;
151 Если (PanelOld.EditorProxy)
153   Записывает в OldAsset значение PanelOld.EditorProxy
155 Иначе
155   Если (PanelOld.MaterialGraph && PanelOld.MaterialGraph->MaterialFunction)
157     Записывает в OldAsset значение PanelOld.MaterialGraph->MaterialFunction
159   Иначе
159     Если (PanelOld.MaterialGraph)
161       Записывает в OldAsset значение PanelOld.MaterialGraph->Material
164 Объявляет — UObject* NewAsset = nullptr;
165 Если (PanelNew.EditorProxy)
167   Записывает в NewAsset значение PanelNew.EditorProxy
169 Иначе
169   Если (PanelNew.MaterialGraph && PanelNew.MaterialGraph->MaterialFunction)
171     Записывает в NewAsset значение PanelNew.MaterialGraph->MaterialFunction
173   Иначе
173     Если (PanelNew.MaterialGraph)
175       Записывает в NewAsset значение PanelNew.MaterialGraph->Material
178 Если (InArgs._ParentWindow.IsValid())
180   Записывает в WeakParentWindow значение InArgs._ParentWindow
182   Записывает в AssetEditorCloseDelegate значение GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().AddSP(this, &SMaterialDiff::OnCloseAssetEditor)
185 Объявляет — FToolBarBuilder NavToolBarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
186 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SMaterialDiff::PrevDiff), FCanExecuteAction::CreateSP(this, &SMaterialDiff::HasPrevDiff)), NAME_None, LOCTEXT("PrevDiffLabel", "Prev"), LOCTEXT("PrevDiffTooltip", "Go to previous difference"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.PrevDiff") )
195 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SMaterialDiff::NextDiff), FCanExecuteAction::CreateSP(this, &SMaterialDiff::HasNextDiff)), NAME_None, LOCTEXT("NextDiffLabel", "Next"), LOCTEXT("NextDiffTooltip", "Go to next difference"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDif.NextDiff") )
204 Вызывает NavToolBarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateSP(this, &SMaterialDiff::ToggleViewport)), NAME_None, LOCTEXT("ToggleViewportLabel", "Toggle Viewport"), LOCTEXT("ToggleViewportTooltip", "Show/Hide a preview Viewport for the Materials diffed"), TAttribute<FSlateIcon>(this, &SMaterialDiff::GetViewportImage) )
213 Объявляет — FToolBarBuilder GraphToolbarBuilder(TSharedPtr< const FUICommandList >(), FMultiBoxCustomization::None);
214 Вызывает GraphToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SMaterialDiff::OnToggleLockView)), NAME_None, LOCTEXT("LockMaterialGraphsLabel", "Lock/Unlock"), LOCTEXT("LockMaterialGraphsTooltip", "Force all graph views to change together, or allow independent scrolling/zooming"), TAttribute<FSlateIcon>(this, &SMaterialDiff::GetLockViewImage) )
221 Вызывает GraphToolbarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &SMaterialDiff::OnToggleSplitViewMode)), NAME_None, LOCTEXT("SplitMaterialGraphsModeLabel", "Vertical/Horizontal"), LOCTEXT("SplitMaterialGraphsModeLabelTooltip", "Toggles the split view of Material Graphs between vertical and horizontal"), TAttribute<FSlateIcon>(this, &SMaterialDiff::GetSplitViewModeImage) )
229 Записывает в DifferencesTreeView значение DiffTreeView::CreateTreeView(&PrimaryDifferencesList)
231 Вызывает GenerateDifferencesList()
233 Объявляет — const auto TextBlock = [](FText Text) -> TSharedRef<SWidget> { return SNew(SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]; };
247 Записывает в TopRevisionInfoWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SSplitter) .PhysicalSplitterHandleSize(10.0f) + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelOld.MaterialGraph, PanelOld.RevisionInfo, FText())) ] + SSplitter::Slot() .Value(.5f) [ TextBlock(DiffViewUtils::GetPanelLabel(PanelNew.MaterialGraph, PanelNew.RevisionInfo, FText())) ] ]
272 Записывает в GraphToolBarWidget значение SNew(SSplitter) .Visibility(EVisibility::HitTestInvisible) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) ] + SSplitter::Slot() .Value(.8f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ GraphToolbarBuilder.MakeWidget() ] ]
292 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Docking.Tab", ".ContentAreaBrush")) [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Top) [ TopRevisionInfoWidget.ToSharedRef() ] + SOverlay::Slot() .Padding(0.f, 6.f, 0.f, 4.f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(0.f, 2.f, 0.f, 5.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled(bShowGraphDiff) .OnClicked_Lambda([this]()->FReply { SetCurrentWidgetIndex(0); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromString("Graph")) ] ] +SHorizontalBox::Slot() [ SNew(SButton) .HAlign(HAlign_Center) .OnClicked_Lambda([this]()->FReply { SetCurrentWidgetIndex(1); return FReply::Handled(); }) [ SNew(STextBlock) .Text(FText::FromString("Properties")) ] ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(WidgetSwitcher, SWidgetSwitcher) .WidgetIndex(this, &SMaterialDiff::GetCurrentWidgetIndex) + SWidgetSwitcher::Slot() [ SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Top) .Padding(0.0f, 6.0f, 0.0f, 4.0f) [ GraphToolBarWidget.ToSharedRef() ] +SOverlay::Slot() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 2.0f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() [ NavToolBarBuilder.MakeWidget() ] +SHorizontalBox::Slot() [ SNew(SSpacer) ] ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SSplitter) +SSplitter::Slot() .Value(.2f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ DifferencesTreeView.ToSharedRef() ] ] +SSplitter::Slot() .Value(.8f) [ SAssignNew(ModeContents, SBox) ] ] ] ] + SWidgetSwitcher::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() [ SNew(SDetailsDiff) .OldAsset(OldAsset) .NewAsset(NewAsset) .OldRevision(PanelOld.RevisionInfo) .NewRevision(PanelNew.RevisionInfo) .ShowAssetNames(true) .ParentWindow(WeakParentWindow.Pin()) .OnCustomizeDetailsWidget_Raw(this, &SMaterialDiff::AddMaterialInstanceDetailCustomization) ] ] ] ] ] ]
411 Записывает в CurrentWidgetIndex значение (PanelOld.MaterialInstance || PanelNew.MaterialInstance) ? 1 : 0
413 Вызывает HandleGraphChanged(FString{})
```

<a id="sym-1057320"></a>

## SMaterialDiff::Construct::__anonce32d0c20102

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 56 · function

```
UMaterialEditorInstanceConstant * SMaterialDiff::Construct::__anonce32d0c20102(UMaterialInstance* MI)
```

Лямбда AST · строки 56–66

```
55 Захват лямбды — []
57 Объявляет — UMaterialInstanceConstant* MIC = Cast<UMaterialInstanceConstant>(MI);
58 Если (!MIC)
60   Возвращает nullptr
63 Объявляет — UMaterialEditorInstanceConstant* Proxy = NewObject<UMaterialEditorInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional);
64 Вызывает Proxy->SetSourceInstance(MIC)
65 Возвращает Proxy
```

<a id="sym-1057321"></a>

## SMaterialDiff::Construct::__anonce32d0c20202

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 77 · function

```
UMaterialGraph * SMaterialDiff::Construct::__anonce32d0c20202(UMaterial* ParentCopy, UMaterialInstance* Instance)
```

Лямбда AST · строки 77–118

```
76 Захват лямбды — []
78 Объявляет — UMaterialGraph* Graph = CastChecked<UMaterialGraph>( FBlueprintEditorUtils::CreateNewGraph( GetTransientPackage(), MakeUniqueObjectName(GetTransientPackage(), UMaterialGraph::StaticClass()), UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()));
84 Записывает в Graph->Material значение ParentCopy
85 Записывает в Graph->MaterialFunction значение nullptr
86 Вызывает Graph->RebuildGraph()
89 Если (Instance)
91   Объявляет — FStaticParameterSet StaticParams = Instance->GetStaticParameters();
93   Объявляет — TMap<FName, bool> SwitchOverrides;
94   Перебор — for (const FStaticSwitchParameter& Param : StaticParams.StaticSwitchParameters)
96     Если (Param.bOverride)
98       Вызывает SwitchOverrides.Add(Param.ParameterInfo.Name, Param.Value)
102   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
104     Если (UMaterialGraphNode* MatNode = Cast<UMaterialGraphNode>(Node))
106       Если (UMaterialExpressionStaticSwitchParameter* SwitchExpr = Cast<UMaterialExpressionStaticSwitchParameter>(MatNode->MaterialExpression))
108         Если (const bool* Override = SwitchOverrides.Find(SwitchExpr->ParameterName))
110           Записывает в SwitchExpr->DefaultValue значение *Override
117 Возвращает Graph
```

<a id="sym-1057322"></a>

## SMaterialDiff::Construct::__anonce32d0c20302

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 234 · function

```
TSharedRef<SWidget> SMaterialDiff::Construct::__anonce32d0c20302(FText Text)
```

Лямбда AST · строки 234–245

```
233 Захват лямбды — []
235 Возвращает SNew(SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Visibility(EVisibility::HitTestInvisible) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(Text) ]
```

<a id="sym-1057323"></a>

## SMaterialDiff::Construct::__anonce32d0c20402

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 317 · function

```
FReply SMaterialDiff::Construct::__anonce32d0c20402()
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [this]
317 Вызывает SetCurrentWidgetIndex(0)
317 Возвращает FReply::Handled()
```

<a id="sym-1057324"></a>

## SMaterialDiff::Construct::__anonce32d0c20502

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 327 · function

```
FReply SMaterialDiff::Construct::__anonce32d0c20502()
```

Лямбда AST · строки 327–327

```
327 Захват лямбды — [this]
327 Вызывает SetCurrentWidgetIndex(1)
327 Возвращает FReply::Handled()
```

<a id="sym-1057325"></a>

## SMaterialDiff::SetCurrentWidgetIndex

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 417 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void SMaterialDiff::SetCurrentWidgetIndex(int32 Index)
```

Выполняет присваивание CurrentWidgetIndex из Index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 417–420

```
419 Записывает в CurrentWidgetIndex значение Index
```

<a id="sym-1057326"></a>

## SMaterialDiff::GetCurrentWidgetIndex

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 423 · function

```
int32 SMaterialDiff::GetCurrentWidgetIndex() const
```

AST · строки 423–426

```
425 Возвращает CurrentWidgetIndex
```

<a id="sym-1057327"></a>

## SMaterialDiff::~SMaterialDiff

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 428 · function

```
SMaterialDiff::~SMaterialDiff()
```

AST · строки 428–434

```
430 Если (AssetEditorCloseDelegate.IsValid())
432   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
```

<a id="sym-1057328"></a>

## SMaterialDiff::OnGraphChanged

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 436 · function

```
void SMaterialDiff::OnGraphChanged(FMaterialToDiff * Diff)
```

AST · строки 436–442

```
438 Если (PanelNew.GraphEditor.IsValid() && PanelNew.GraphEditor.Pin()->GetCurrentGraph() == Diff->GetNewGraph())
440   Вызывает FocusOnMaterialGraphRevisions(Diff)
```

<a id="sym-1057329"></a>

## SMaterialDiff::OnGraphSelectionChanged

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 444 · function

```
void SMaterialDiff::OnGraphSelectionChanged(TSharedPtr<FMaterialToDiff> Item,ESelectInfo::Type SelectionType)
```

AST · строки 444–452

```
446 Если (!Item.IsValid())
448   Завершает вызов без значения
451 Вызывает FocusOnMaterialGraphRevisions(Item.Get())
```

<a id="sym-1057330"></a>

## SMaterialDiff::OnDiffListSelectionChanged

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 454 · function

```
void SMaterialDiff::OnDiffListSelectionChanged(TSharedPtr<FMaterialDiffResultItem> TheDiff)
```

AST · строки 454–491

```
456 Вызывает check(!TheDiff->Result.OwningObjectPath.IsEmpty())
458 Вызывает FocusOnMaterialGraphRevisions(FindGraphToDiffEntry(TheDiff->Result.OwningObjectPath))
459 Объявляет — FDiffSingleResult Result = TheDiff->Result;
461 Объявляет — const auto SafeClearSelection = [](TWeakPtr<SGraphEditor> GraphEditor) { TSharedPtr<SGraphEditor> GraphEditorPtr = GraphEditor.Pin(); if (GraphEditorPtr.IsValid()) { GraphEditorPtr->ClearSelectionSet(); } };
469 Вызывает SafeClearSelection(PanelNew.GraphEditor)
470 Вызывает SafeClearSelection(PanelOld.GraphEditor)
472 Если (Result.Pin1)
474   Вызывает GetDiffPanelForNode(*Result.Pin1->GetOwningNode()).FocusDiff(*Result.Pin1)
475   Если (Result.Pin2)
477     Вызывает GetDiffPanelForNode(*Result.Pin2->GetOwningNode()).FocusDiff(*Result.Pin2)
480 Иначе
480   Если (Result.Node1)
482     Вызывает GetDiffPanelForNode(*Result.Node1).FocusDiff(*Result.Node1)
483     Если (Result.Node2)
485       Вызывает GetDiffPanelForNode(*Result.Node2).FocusDiff(*Result.Node2)
489 Записывает в PanelOld.PropertyToFocus значение TheDiff->Property
490 Записывает в PanelNew.PropertyToFocus значение TheDiff->Property
```

<a id="sym-1057331"></a>

## SMaterialDiff::OnDiffListSelectionChanged::__anonce32d0c20602

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 461 · function

```
SMaterialDiff::OnDiffListSelectionChanged::__anonce32d0c20602(TWeakPtr<SGraphEditor> GraphEditor)
```

Лямбда AST · строки 461–467

```
461 Захват лямбды — []
462 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = GraphEditor.Pin();
463 Если (GraphEditorPtr.IsValid())
465   Вызывает GraphEditorPtr->ClearSelectionSet()
```

<a id="sym-1057332"></a>

## SMaterialDiff::DefaultEmptyPanel

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 493 · function

```
TSharedRef<SWidget> SMaterialDiff::DefaultEmptyPanel()
```

AST · строки 493–503

```
495 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("MaterialGraphDiffGraphsToolTip", "Select Material Graph to Diff")) ]
```

<a id="sym-1057333"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 505 · function

```
TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(FText WindowTitle,TObjectPtr<UMaterialGraph> OldMaterialGraph,TObjectPtr<UMaterialGraph> NewMaterialGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 505–535

```
509 Объявляет — bool bIsSingleAsset = !OldMaterialGraph || !NewMaterialGraph || (OldMaterialGraph->GetName() == NewMaterialGraph->GetName());
511 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000, 800));
515 Вызывает Window->SetContent(SNew(SMaterialDiff) .OldMaterialGraph(OldMaterialGraph) .NewMaterialGraph(NewMaterialGraph) .OldRevision(OldRevision) .NewRevision(NewRevision) .ShowAssetNames(!bIsSingleAsset) .ParentWindow(Window))
524 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
525 Если (ActiveModal.IsValid())
527   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
529 Иначе
531   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
534 Возвращает Window
```

<a id="sym-1057334"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 537 · function

```
TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(TObjectPtr<UMaterialGraph> OldMaterialGraph,TObjectPtr<UMaterialGraph> NewMaterialGraph,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

AST · строки 537–566

```
539 Вызывает check(OldMaterialGraph || NewMaterialGraph)
543 Объявляет — const bool bIsSingleAsset = !OldMaterialGraph || !NewMaterialGraph || (NewMaterialGraph->MaterialFunction && OldMaterialGraph->MaterialFunction && NewMaterialGraph->MaterialFunction.GetName() == OldMaterialGraph->MaterialFunction.GetName()) || (NewMaterialGraph->Material.GetName() == OldMaterialGraph->Material.GetName());
548 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("NamelessMaterialGraphDiff", "{0} Diff"), ObjectClass->GetDisplayNameText());
550 Если (bIsSingleAsset)
553   Объявляет — FString MaterialGraphName{};
554   Если (NewMaterialGraph)
556     Записывает в MaterialGraphName значение NewMaterialGraph->MaterialFunction ? NewMaterialGraph->MaterialFunction.GetName() : NewMaterialGraph->Material.GetName()
558   Иначе
560     Записывает в MaterialGraphName значение OldMaterialGraph->MaterialFunction ? OldMaterialGraph->MaterialFunction.GetName() : OldMaterialGraph->Material.GetName()
562   Записывает в WindowTitle значение FText::Format(LOCTEXT("NamedMaterialGraphDiff", "{0} - {1} Diff"), FText::FromString(MaterialGraphName), ObjectClass->GetDisplayNameText())
565 Возвращает CreateDiffWindow(WindowTitle, OldMaterialGraph, NewMaterialGraph, OldRevision, NewRevision)
```

<a id="sym-1057335"></a>

## SMaterialDiff::NextDiff

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 568 · function

```
void SMaterialDiff::NextDiff()
```

AST · строки 568–571

```
570 Вызывает DiffTreeView::HighlightNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1057336"></a>

## SMaterialDiff::PrevDiff

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 573 · function

```
void SMaterialDiff::PrevDiff()
```

AST · строки 573–576

```
575 Вызывает DiffTreeView::HighlightPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences, PrimaryDifferencesList)
```

<a id="sym-1057337"></a>

## SMaterialDiff::HasNextDiff

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 578 · function

```
bool SMaterialDiff::HasNextDiff() const
```

AST · строки 578–581

```
580 Возвращает DiffTreeView::HasNextDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1057338"></a>

## SMaterialDiff::HasPrevDiff

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 583 · function

```
bool SMaterialDiff::HasPrevDiff() const
```

AST · строки 583–586

```
585 Возвращает DiffTreeView::HasPrevDifference(DifferencesTreeView.ToSharedRef(), RealDifferences)
```

<a id="sym-1057339"></a>

## SMaterialDiff::ToggleViewport

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 588 · function

```
void SMaterialDiff::ToggleViewport()
```

AST · строки 588–594

```
590 Записывает в bShowViewport значение !bShowViewport
592 Вызывает PanelOld.SetViewportVisibility(bShowViewport)
593 Вызывает PanelNew.SetViewportVisibility(bShowViewport)
```

<a id="sym-1057340"></a>

## SMaterialDiff::GetViewportImage

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 596 · function

```
FSlateIcon SMaterialDiff::GetViewportImage() const
```

AST · строки 596–599

```
598 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports")
```

<a id="sym-1057341"></a>

## SMaterialDiff::FindGraphToDiffEntry

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 601 · function

```
FMaterialToDiff * SMaterialDiff::FindGraphToDiffEntry(const FString & GraphPath)
```

AST · строки 601–613

```
603 Если (MaterialGraphToDiff)
605   Объявляет — FString SearchGraphPath = MaterialGraphToDiff->GetOldGraph() ? FGraphDiffControl::GetGraphPath(MaterialGraphToDiff->GetOldGraph()) : FGraphDiffControl::GetGraphPath(MaterialGraphToDiff->GetNewGraph());
606   Если (SearchGraphPath.Equals(GraphPath, ESearchCase::CaseSensitive))
608     Возвращает MaterialGraphToDiff.Get()
612 Возвращает nullptr
```

<a id="sym-1057342"></a>

## SMaterialDiff::FocusOnMaterialGraphRevisions

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 615 · function

```
void SMaterialDiff::FocusOnMaterialGraphRevisions(FMaterialToDiff * Diff)
```

AST · строки 615–629

```
617 Если (!Diff)
619   Завершает вызов без значения
622 Объявляет — UEdGraph* Graph = Diff->GetOldGraph() ? Diff->GetOldGraph() : Diff->GetNewGraph();
624 Объявляет — FString GraphPath = FGraphDiffControl::GetGraphPath(Graph);
626 Вызывает HandleGraphChanged(GraphPath)
628 Вызывает ResetGraphEditors()
```

<a id="sym-1057343"></a>

## SMaterialDiff::OnToggleLockView

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 631 · function

```
void SMaterialDiff::OnToggleLockView()
```

AST · строки 631–635

```
633 Записывает в bLockViews значение !bLockViews
634 Вызывает ResetGraphEditors()
```

<a id="sym-1057344"></a>

## SMaterialDiff::OnToggleSplitViewMode

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 637 · function

```
void SMaterialDiff::OnToggleSplitViewMode()
```

AST · строки 637–645

```
639 Записывает в bVerticalSplitGraphMode значение !bVerticalSplitGraphMode
641 Если (SSplitter* DiffGraphSplitterPtr = DiffGraphSplitter.Get())
643   Вызывает DiffGraphSplitterPtr->SetOrientation(bVerticalSplitGraphMode ? Orient_Horizontal : Orient_Vertical)
```

<a id="sym-1057345"></a>

## SMaterialDiff::GetLockViewImage

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 647 · function

```
FSlateIcon SMaterialDiff::GetLockViewImage() const
```

AST · строки 647–650

```
649 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), bLockViews ? "Icons.Lock" : "Icons.Unlock")
```

<a id="sym-1057346"></a>

## SMaterialDiff::GetSplitViewModeImage

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 652 · function

```
FSlateIcon SMaterialDiff::GetSplitViewModeImage() const
```

AST · строки 652–655

```
654 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), bVerticalSplitGraphMode ? "BlueprintDif.VerticalDiff" : "BlueprintDif.HorizontalDiff")
```

<a id="sym-1057347"></a>

## SMaterialDiff::ResetGraphEditors

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 657 · function

```
void SMaterialDiff::ResetGraphEditors()
```

AST · строки 657–672

```
659 Если (PanelOld.GraphEditor.IsValid() && PanelNew.GraphEditor.IsValid())
661   Если (bLockViews)
663     Вызывает PanelOld.GraphEditor.Pin()->LockToGraphEditor(PanelNew.GraphEditor)
664     Вызывает PanelNew.GraphEditor.Pin()->LockToGraphEditor(PanelOld.GraphEditor)
666   Иначе
668     Вызывает PanelOld.GraphEditor.Pin()->UnlockFromGraphEditor(PanelNew.GraphEditor)
669     Вызывает PanelNew.GraphEditor.Pin()->UnlockFromGraphEditor(PanelOld.GraphEditor)
```

<a id="sym-1057348"></a>

## SMaterialDiff::GetDiffPanelForNode

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 674 · function

```
FMaterialDiffPanel & SMaterialDiff::GetDiffPanelForNode(UEdGraphNode & Node)
```

Границы Ctags · строки 674–691

```
676 Объявляет — TSharedPtr<SGraphEditor> OldGraphEditorPtr = PanelOld.GraphEditor.Pin();
677 Если (OldGraphEditorPtr.IsValid() && Node.GetGraph() == OldGraphEditorPtr->GetCurrentGraph())
679   Возвращает PanelOld
682 Объявляет — TSharedPtr<SGraphEditor> NewGraphEditorPtr = PanelNew.GraphEditor.Pin();
683 Если (NewGraphEditorPtr.IsValid() && Node.GetGraph() == NewGraphEditorPtr->GetCurrentGraph())
685   Возвращает PanelNew
688 Вызывает ensureMsgf(false, TEXT("Looking for node %s but it cannot be found in provided panels"), *Node.GetName())
689 Объявляет — static FMaterialDiffPanel Default {};
690 Возвращает Default
```

<a id="sym-1057349"></a>

## SMaterialDiff::HandleGraphChanged

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 693 · function

```
void SMaterialDiff::HandleGraphChanged(const FString & GraphPath)
```

AST · строки 693–728

```
695 Вызывает SetCurrentMode(GraphMode)
697 Объявляет — TSharedPtr<TArray<FDiffSingleResult>> DiffResults;
698 Объявляет — int32 RealDifferencesStartIndex = INDEX_NONE;
700 Объявляет — UEdGraph* NewGraph = MaterialGraphToDiff->GetNewGraph();
701 Объявляет — UEdGraph* OldGraph = MaterialGraphToDiff->GetOldGraph();
702 Записывает в DiffResults значение MaterialGraphToDiff->FoundDiffs
703 Записывает в RealDifferencesStartIndex значение MaterialGraphToDiff->RealDifferencesStartIndex
705 Объявляет — const TAttribute<int32> FocusedDiffResult = TAttribute<int32>::CreateLambda([this, RealDifferencesStartIndex]() { int32 FocusedDiffResult = INDEX_NONE; if (RealDifferencesStartIndex != INDEX_NONE) { FocusedDiffResult = DiffTreeView::CurrentDifference(DifferencesTreeView.ToSharedRef(), RealDifferences) - RealDifferencesStartIndex; } // find selected index in all the graphs, and subtract the index of the first entry in this graph return FocusedDiffResult; });
717 Если (!PanelOld.GraphEditor.IsValid())
719   Вызывает PanelOld.GeneratePanel(OldGraph, DiffResults, FocusedDiffResult)
722 Если (!PanelNew.GraphEditor.IsValid())
724   Вызывает PanelNew.GeneratePanel(NewGraph, DiffResults, FocusedDiffResult)
727 Вызывает ResetGraphEditors()
```

<a id="sym-1057350"></a>

## SMaterialDiff::HandleGraphChanged::__anonce32d0c20702

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 705 · function

```
SMaterialDiff::HandleGraphChanged::__anonce32d0c20702()
```

Лямбда AST · строки 705–714

```
705 Захват лямбды — [this, RealDifferencesStartIndex]
706 Объявляет — int32 FocusedDiffResult = INDEX_NONE;
707 Если (RealDifferencesStartIndex != INDEX_NONE)
709   Записывает в FocusedDiffResult значение DiffTreeView::CurrentDifference(DifferencesTreeView.ToSharedRef(), RealDifferences) - RealDifferencesStartIndex
713 Возвращает FocusedDiffResult
```

<a id="sym-1057351"></a>

## SMaterialDiff::GenerateDifferencesList

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 730 · function

```
void SMaterialDiff::GenerateDifferencesList()
```

AST · строки 730–768

```
732 Вызывает PrimaryDifferencesList.Empty()
733 Вызывает RealDifferences.Empty()
735 Объявляет — const auto CreateDetailsView = []() { FDetailsViewArgs DetailsViewArgs; DetailsViewArgs.bHideSelectionTip = true; DetailsViewArgs.DefaultsOnlyVisibility = EEditDefaultsOnlyNodeVisibility::Hide; DetailsViewArgs.bShowSectionSelector = true; DetailsViewArgs.bAllowFavoriteSystem = true; DetailsViewArgs.bShowScrollBar = true; DetailsViewArgs.NameAreaSettings = FDetailsViewArgs::HideNameArea; FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor"); return PropertyModule.CreateDetailView(DetailsViewArgs); };
748 Если (PanelOld.MaterialGraph)
750   Записывает в PanelOld.MaterialNodeDetailsView значение CreateDetailsView()
752 Если (PanelNew.MaterialGraph)
754   Записывает в PanelNew.MaterialNodeDetailsView значение CreateDetailsView()
757 Вызывает ModePanels.Add(GraphMode, GenerateMaterialGraphPanel())
759 Записывает в MaterialGraphToDiff значение MakeShared<FMaterialToDiff>(this, PanelOld.MaterialGraph, PanelNew.MaterialGraph, PanelOld.RevisionInfo, PanelNew.RevisionInfo)
764 Вызывает MaterialGraphToDiff->EnableComments(DifferencesTreeView.ToWeakPtr())
765 Вызывает MaterialGraphToDiff->GenerateTreeEntries(PrimaryDifferencesList, RealDifferences)
767 Вызывает DifferencesTreeView->RebuildList()
```

<a id="sym-1057352"></a>

## SMaterialDiff::GenerateDifferencesList::__anonce32d0c20802

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 735 · function

```
SMaterialDiff::GenerateDifferencesList::__anonce32d0c20802()
```

Лямбда AST · строки 735–746

```
735 Захват лямбды — []
736 Объявляет — FDetailsViewArgs DetailsViewArgs;
737 Записывает в DetailsViewArgs.bHideSelectionTip значение true
738 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
739 Записывает в DetailsViewArgs.bShowSectionSelector значение true
740 Записывает в DetailsViewArgs.bAllowFavoriteSystem значение true
741 Записывает в DetailsViewArgs.bShowScrollBar значение true
742 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
744 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
745 Возвращает PropertyModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-1057353"></a>

## SMaterialDiff::OnCloseAssetEditor

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 770 · function

```
void SMaterialDiff::OnCloseAssetEditor(UObject * Asset,EAssetEditorCloseReason CloseReason)
```

AST · строки 770–787

```
772 Если (CloseReason == EAssetEditorCloseReason::CloseAllAssetEditors)
775   Вызывает SetVisibility(EVisibility::Collapsed)
777   Если (AssetEditorCloseDelegate.IsValid())
779     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OnAssetEditorRequestClose().Remove(AssetEditorCloseDelegate)
782   Если (WeakParentWindow.IsValid())
784     Вызывает WeakParentWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1057354"></a>

## SMaterialDiff::GenerateMaterialGraphPanel

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 789 · function

```
SMaterialDiff::FMaterialGraphDiffControl SMaterialDiff::GenerateMaterialGraphPanel()
```

AST · строки 789–847

```
791 Объявляет — FMaterialGraphDiffControl MaterialGraphPanel{};
793 Вызывает PanelOld.SetViewportToDisplay()
794 Вызывает PanelNew.SetViewportToDisplay()
796 Записывает в MaterialGraphPanel.Widget значение SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSplitter) .Orientation(Orient_Vertical) +SSplitter::Slot() .Value(0.6f) [ SAssignNew(DiffGraphSplitter, SSplitter) .PhysicalSplitterHandleSize(10.0f) .Orientation(bVerticalSplitGraphMode ? Orient_Horizontal : Orient_Vertical) +SSplitter::Slot() [ GenerateMaterialGraphWidgetForPanel(PanelOld) ] +SSplitter::Slot() [ GenerateMaterialGraphWidgetForPanel(PanelNew) ] ] +SSplitter::Slot() .Value(0.4f) [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() [ PanelOld.GetViewportToDisplay() ] +SSplitter::Slot() [ PanelOld.GetMaterialNodeDetailsViewWidget() ] +SSplitter::Slot() [ PanelNew.GetMaterialNodeDetailsViewWidget() ] +SSplitter::Slot() [ PanelNew.GetViewportToDisplay() ] ] ] ]
846 Возвращает MaterialGraphPanel
```

<a id="sym-1057355"></a>

## SMaterialDiff::GenerateMaterialGraphWidgetForPanel

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 849 · function

```
TSharedRef<SOverlay> SMaterialDiff::GenerateMaterialGraphWidgetForPanel(FMaterialDiffPanel & OutDiffPanel) const
```

AST · строки 849–867

```
851 Возвращает SNew(SOverlay) + SOverlay::Slot() // Graph slot [ SAssignNew(OutDiffPanel.GraphEditorBox, SBox) .HAlign(HAlign_Fill) [ DefaultEmptyPanel() ] ] +SOverlay::Slot() // Revision info slot .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(20.0f, 10.0f)) [ GenerateRevisionInfoWidgetForPanel(OutDiffPanel.OverlayGraphRevisionInfo, DiffViewUtils::GetPanelLabel(OutDiffPanel.MaterialGraph, OutDiffPanel.RevisionInfo, FText())) ]
```

<a id="sym-1057356"></a>

## SMaterialDiff::GenerateRevisionInfoWidgetForPanel

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 869 · function

```
TSharedRef<SBox> SMaterialDiff::GenerateRevisionInfoWidgetForPanel(TSharedPtr<SWidget> & OutGeneratedWidget,const FText & InRevisionText) const
```

AST · строки 869–882

```
871 Возвращает SAssignNew(OutGeneratedWidget,SBox) .Padding(FMargin(4.0f, 10.0f)) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .Text(InRevisionText) .ShadowColorAndOpacity(FColor::Black) .ShadowOffset(FVector2D(1.4f, 1.4f)) ]
```

<a id="sym-1057357"></a>

## SMaterialDiff::SetCurrentMode

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 884 · function

```
void SMaterialDiff::SetCurrentMode(FName NewMode)
```

AST · строки 884–898

```
886 Записывает в CurrentMode значение NewMode
888 Если (FMaterialGraphDiffControl* FoundControl = ModePanels.Find(NewMode))
890   Вызывает ModeContents->SetContent(FoundControl->Widget.ToSharedRef())
892 Иначе
894   Вызывает ensureMsgf(false, TEXT("Diff panel does not support mode %s"), *NewMode.ToString())
897 Вызывает OnModeChanged(NewMode)
```

<a id="sym-1057358"></a>

## SMaterialDiff::OnModeChanged

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 900 · function

```
void SMaterialDiff::OnModeChanged(const FName & InNewViewMode) const
```

Передаёт управление UpdateTopSectionVisibility с аргументами InNewViewMode. Сам вызов записан как отдельная инструкция.

AST · строки 900–903

```
902 Вызывает UpdateTopSectionVisibility(InNewViewMode)
```

<a id="sym-1057359"></a>

## SMaterialDiff::UpdateTopSectionVisibility

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 905 · function

```
void SMaterialDiff::UpdateTopSectionVisibility(const FName & InNewViewMode) const
```

AST · строки 905–925

```
907 Объявляет — SSplitter* GraphToolBarPtr = GraphToolBarWidget.Get();
908 Объявляет — SSplitter* TopRevisionInfoWidgetPtr = TopRevisionInfoWidget.Get();
910 Если (!GraphToolBarPtr || !TopRevisionInfoWidgetPtr)
912   Завершает вызов без значения
915 Если (InNewViewMode == GraphMode)
917   Вызывает GraphToolBarPtr->SetVisibility(EVisibility::Visible)
918   Вызывает TopRevisionInfoWidgetPtr->SetVisibility(EVisibility::Collapsed)
920 Иначе
922   Вызывает GraphToolBarPtr->SetVisibility(EVisibility::Collapsed)
923   Вызывает TopRevisionInfoWidgetPtr->SetVisibility(EVisibility::HitTestInvisible)
```

<a id="sym-1057360"></a>

## SMaterialDiff::AddMaterialInstanceDetailCustomization

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 927 · function

```
void SMaterialDiff::AddMaterialInstanceDetailCustomization(const TSharedRef<IDetailsView> & DetailsView)
```

AST · строки 927–964

```
929 Если (!PanelOld.EditorProxy && !PanelNew.EditorProxy)
931   Завершает вызов без значения
936 Объявляет — UMaterialEditorInstanceConstant* ProxyForThisView = nullptr;
937 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DetailsView->GetSelectedObjects();
938 Если (SelectedObjects.Num() > 0 && SelectedObjects[0].IsValid())
940   Объявляет — UObject* DisplayedObject = SelectedObjects[0].Get();
941   Если (DisplayedObject == PanelOld.EditorProxy)
943     Записывает в ProxyForThisView значение PanelOld.EditorProxy
945   Иначе
945     Если (DisplayedObject == PanelNew.EditorProxy)
947       Записывает в ProxyForThisView значение PanelNew.EditorProxy
951 Если (!ProxyForThisView)
953   Завершает вызов без значения
956 Объявляет — FOnGetDetailCustomizationInstance LayoutMICDetails = FOnGetDetailCustomizationInstance::CreateStatic( &FMaterialInstanceParameterDetails::MakeInstance, ProxyForThisView, static_cast<SMaterialLayersFunctionsInstanceWrapper*>(nullptr), FGetShowHiddenParameters());
962 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UMaterialEditorInstanceConstant::StaticClass(), LayoutMICDetails)
963 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-1057361"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 966 · function

```
TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(FText WindowTitle,TObjectPtr<UMaterialInstance> OldMaterialInstance,TObjectPtr<UMaterialInstance> NewMaterialInstance,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision)
```

AST · строки 966–991

```
968 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(WindowTitle) .ClientSize(FVector2D(1000, 800));
972 Вызывает Window->SetContent(SNew(SMaterialDiff) .OldMaterialInstance(OldMaterialInstance) .NewMaterialInstance(NewMaterialInstance) .OldRevision(OldRevision) .NewRevision(NewRevision) .ParentWindow(Window))
980 Объявляет — const TSharedPtr<SWindow> ActiveModal = FSlateApplication::Get().GetActiveModalWindow();
981 Если (ActiveModal.IsValid())
983   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(Window.ToSharedRef(), ActiveModal.ToSharedRef())
985 Иначе
987   Вызывает FSlateApplication::Get().AddWindow(Window.ToSharedRef())
990 Возвращает Window
```

<a id="sym-1057362"></a>

## SMaterialDiff::CreateDiffWindow

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialDiff.cpp, строка 993 · function

```
TSharedPtr<SWindow> SMaterialDiff::CreateDiffWindow(TObjectPtr<UMaterialInstance> OldMaterialInstance,TObjectPtr<UMaterialInstance> NewMaterialInstance,const FRevisionInfo & OldRevision,const FRevisionInfo & NewRevision,const UClass * ObjectClass)
```

AST · строки 993–1013

```
995 Вызывает check(OldMaterialInstance || NewMaterialInstance)
999 Объявляет — const bool bIsSingleAsset = !OldMaterialInstance || !NewMaterialInstance || (NewMaterialInstance->GetName() == OldMaterialInstance->GetName());
1003 Объявляет — FText WindowTitle = FText::Format(LOCTEXT("NamelessMaterialInstanceDiff", "{0} Diff"), ObjectClass->GetDisplayNameText());
1005 Если (bIsSingleAsset)
1008   Объявляет — FString MaterialInstanceName = OldMaterialInstance ? OldMaterialInstance->GetName() : NewMaterialInstance->GetName();
1009   Записывает в WindowTitle значение FText::Format(LOCTEXT("NamedMaterialInstanceDiff", "{0} - {1} Diff"), FText::FromString(MaterialInstanceName), ObjectClass->GetDisplayNameText())
1012 Возвращает CreateDiffWindow(WindowTitle, OldMaterialInstance, NewMaterialInstance, OldRevision, NewRevision)
```

<a id="sym-1057363"></a>

## SMaterialRevisionMenu::~SMaterialRevisionMenu

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 43 · function

```
SMaterialRevisionMenu::~SMaterialRevisionMenu()
```

AST · строки 43–54

```
46 Если (SourceControlQueryState == ESourceControlQueryState::QueryInProgress)
48   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
49   Если (SourceControlQueryOp.IsValid() && SourceControlProvider.CanCancelOperation(SourceControlQueryOp.ToSharedRef()))
51     Вызывает SourceControlProvider.CancelOperation(SourceControlQueryOp.ToSharedRef())
```

<a id="sym-1057364"></a>

## SMaterialRevisionMenu::Construct

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 56 · function

```
void SMaterialRevisionMenu::Construct(const FArguments & InArgs,UObject const * MaterialObj)
```

AST · строки 56–119

```
58 Записывает в bIncludeLocalRevision значение InArgs._bIncludeLocalRevision
59 Записывает в OnRevisionSelected значение InArgs._OnRevisionSelected
61 Записывает в SourceControlQueryState значение ESourceControlQueryState::NotQueried
63 Операция — ChildSlot [ SAssignNew(MenuBox, SVerticalBox) +SVerticalBox::Slot() [ SNew(SBorder) .Visibility(this, &SMaterialRevisionMenu::GetInProgressVisibility) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SThrobber) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 4.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("MaterialGraphDiffMenuOperationInProgress", "Updating history...")) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .Visibility(this, &SMaterialRevisionMenu::GetCancelButtonVisibility) .OnClicked(this, &SMaterialRevisionMenu::OnCancelButtonClicked) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Content() [ SNew(STextBlock) .Text(LOCTEXT("MaterialGraphDiffMenuCancelButton", "Cancel")) ] ] ] ] ]
108 Если (MaterialObj)
110   Записывает в Filename значение SourceControlHelpers::PackageFilename(MaterialObj->GetPathName())
113   Записывает в SourceControlQueryOp значение ISourceControlOperation::Create<FUpdateStatus>()
114   Вызывает SourceControlQueryOp->SetUpdateHistory(true)
115   Вызывает ISourceControlModule::Get().GetProvider().Execute(SourceControlQueryOp.ToSharedRef(), Filename, EConcurrency::Asynchronous, FSourceControlOperationComplete::CreateSP(this, &SMaterialRevisionMenu::OnSourceControlQueryComplete))
117   Записывает в SourceControlQueryState значение ESourceControlQueryState::QueryInProgress
```

<a id="sym-1057365"></a>

## OnDiffRevisionPicked

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 121 · function

```
void OnDiffRevisionPicked(const FRevisionInfo & RevisionInfo,TWeakObjectPtr<UObject> MaterialObjWeak)
```

AST · строки 121–168

```
123 Объявляет — UObject* MaterialObj = MaterialObjWeak.Get();
124 Если (!MaterialObj)
126   Завершает вызов без значения
130 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
131 Объявляет — const FString Filename = SourceControlHelpers::PackageFilename(MaterialObj->GetPathName());
132 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use);
134 Если (!SourceControlState.IsValid())
136   Завершает вызов без значения
139 Цикл — for (int32 HistoryIndex = 0; HistoryIndex != SourceControlState->GetHistorySize(); ++HistoryIndex)
141   Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
143   Если (!Revision.IsValid() || Revision->GetRevision() != RevisionInfo.Revision)
145     Переходит к следующей итерации — continue;
149   Если (UPackage* PreviousTempPkg = DiffUtils::LoadPackageForDiff(Revision))
151     Объявляет — FString PreviousAssetName = FPaths::GetBaseFilename(Filename, true);
152     Если (UObject* PreviousMaterial = FindObject<UObject>(PreviousTempPkg, *PreviousAssetName))
154       Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
155       Объявляет — FRevisionInfo OldRevision{ Revision->GetRevision(), Revision->GetCheckInIdentifier(), Revision->GetDate() };
156       Объявляет — FRevisionInfo CurrentRevision{ TEXT(""), Revision->GetCheckInIdentifier(), Revision->GetDate() };
158       Вызывает AssetToolsModule.Get().DiffAssets(PreviousMaterial, MaterialObj, OldRevision, CurrentRevision)
161   Иначе
163     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("SourceControl.HistoryWindow", "UnableToLoadMaterialGraphs", "Unable to load MaterialGraphs to diff. Please retry."))
166   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1057366"></a>

## SMaterialRevisionMenu::MakeDiffMenu

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 170 · function

```
void SMaterialRevisionMenu::MakeDiffMenu(UToolMenu * Menu)
```

AST · строки 170–228

```
172 Объявляет — FToolMenuSection& DiffSection = Menu->AddSection("SourceControl");
173 Вызывает DiffSection.AddDynamicEntry("SourceControlCommands", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { UMaterialEditorMenuContext* SubMenuContext = InSection.FindContext<UMaterialEditorMenuContext>(); if (SubMenuContext && SubMenuContext->MaterialEditor.IsValid()) { TWeakPtr<IMaterialEditor> MaterialEditorWeak = SubMenuContext->MaterialEditor; const auto RevisionMenu = [MaterialEditorWeak]() -> TSharedRef<SWidget> { TSharedPtr<IMaterialEditor> MaterialEditorStrong = MaterialEditorWeak.Pin(); if (MaterialEditorStrong && ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable()) { const TArray<UObject*>* ObjectsBeingEdited = MaterialEditorStrong->GetObjectsCurrentlyBeingEdited(); UObject* MaterialObj = nullptr; if (ObjectsBeingEdited) { for (UObject* Obj : *ObjectsBeingEdited) { if (Obj && !(Obj->HasAnyFlags(RF_Transient) || Obj->GetPackage() == GetTransientPackage()) && (Obj->IsA<UMaterialInterface>() || Obj->IsA<UMaterialFunction>())) { MaterialObj = Obj; break; } } } if (MaterialObj) { TWeakObjectPtr<UObject> WeakMaterialObj = MaterialObj; return SNew(SMaterialRevisionMenu, MaterialObj).OnRevisionSelected_Static(&OnDiffRevisionPicked, WeakMaterialObj); } } FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry(LOCTEXT("SourceControlDisabled", "Revision control is disabled"), FText(), FSlateIcon(), FUIAction()); return MenuBuilder.MakeWidget(); }; FToolMenuEntry& DiffEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Diff", FUIAction(), FOnGetContent::CreateLambda(RevisionMenu), LOCTEXT("Diff", "Diff"), LOCTEXT("MaterialEditorDiffToolTip", "Diff against previous revisions"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDiff.ToolbarIcon") )); DiffEntry.StyleNameOverride = "CalloutToolbar"; } }))
```

<a id="sym-1057367"></a>

## SMaterialRevisionMenu::MakeDiffMenu::__anonde7b118d0102

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 174 · function

```
SMaterialRevisionMenu::MakeDiffMenu::__anonde7b118d0102(FToolMenuSection& InSection)
```

Лямбда AST · строки 174–227

```
173 Захват лямбды — []
175 Объявляет — UMaterialEditorMenuContext* SubMenuContext = InSection.FindContext<UMaterialEditorMenuContext>();
176 Если (SubMenuContext && SubMenuContext->MaterialEditor.IsValid())
178   Объявляет — TWeakPtr<IMaterialEditor> MaterialEditorWeak = SubMenuContext->MaterialEditor;
180   Объявляет — const auto RevisionMenu = [MaterialEditorWeak]() -> TSharedRef<SWidget> { TSharedPtr<IMaterialEditor> MaterialEditorStrong = MaterialEditorWeak.Pin(); if (MaterialEditorStrong && ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable()) { const TArray<UObject*>* ObjectsBeingEdited = MaterialEditorStrong->GetObjectsCurrentlyBeingEdited(); UObject* MaterialObj = nullptr; if (ObjectsBeingEdited) { for (UObject* Obj : *ObjectsBeingEdited) { if (Obj && !(Obj->HasAnyFlags(RF_Transient) || Obj->GetPackage() == GetTransientPackage()) && (Obj->IsA<UMaterialInterface>() || Obj->IsA<UMaterialFunction>())) { MaterialObj = Obj; break; } } } if (MaterialObj) { TWeakObjectPtr<UObject> WeakMaterialObj = MaterialObj; return SNew(SMaterialRevisionMenu, MaterialObj).OnRevisionSelected_Static(&OnDiffRevisionPicked, WeakMaterialObj); } } FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry(LOCTEXT("SourceControlDisabled", "Revision control is disabled"), FText(), FSlateIcon(), FUIAction()); return MenuBuilder.MakeWidget(); };
217   Объявляет — FToolMenuEntry& DiffEntry = InSection.AddEntry(FToolMenuEntry::InitComboButton( "Diff", FUIAction(), FOnGetContent::CreateLambda(RevisionMenu), LOCTEXT("Diff", "Diff"), LOCTEXT("MaterialEditorDiffToolTip", "Diff against previous revisions"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "BlueprintDiff.ToolbarIcon") ));
225   Записывает в DiffEntry.StyleNameOverride значение "CalloutToolbar"
```

<a id="sym-1057368"></a>

## SMaterialRevisionMenu::MakeDiffMenu::__anonde7b118d0102::__anonde7b118d0202

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 181 · function

```
TSharedRef<SWidget> SMaterialRevisionMenu::MakeDiffMenu::__anonde7b118d0102::__anonde7b118d0202()
```

Лямбда AST · строки 181–215

```
180 Захват лямбды — [MaterialEditorWeak]
182 Объявляет — TSharedPtr<IMaterialEditor> MaterialEditorStrong = MaterialEditorWeak.Pin();
183 Если (MaterialEditorStrong && ISourceControlModule::Get().IsEnabled() && ISourceControlModule::Get().GetProvider().IsAvailable())
185   Объявляет — const TArray<UObject*>* ObjectsBeingEdited = MaterialEditorStrong->GetObjectsCurrentlyBeingEdited();
186   Объявляет — UObject* MaterialObj = nullptr;
187   Если (ObjectsBeingEdited)
189     Перебор — for (UObject* Obj : *ObjectsBeingEdited)
191       Если (Obj && !(Obj->HasAnyFlags(RF_Transient) || Obj->GetPackage() == GetTransientPackage()) && (Obj->IsA<UMaterialInterface>() || Obj->IsA<UMaterialFunction>()))
195         Записывает в MaterialObj значение Obj
196         Выходит из ближайшего цикла или switch — break;
201   Если (MaterialObj)
203     Объявляет — TWeakObjectPtr<UObject> WeakMaterialObj = MaterialObj;
204     Возвращает SNew(SMaterialRevisionMenu, MaterialObj).OnRevisionSelected_Static(&OnDiffRevisionPicked, WeakMaterialObj)
208 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
209 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("SourceControlDisabled", "Revision control is disabled"), FText(), FSlateIcon(), FUIAction())
214 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1057369"></a>

## SMaterialRevisionMenu::GetInProgressVisibility

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 230 · function

```
EVisibility SMaterialRevisionMenu::GetInProgressVisibility() const
```

AST · строки 230–233

```
232 Возвращает (SourceControlQueryState == ESourceControlQueryState::QueryInProgress) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1057370"></a>

## SMaterialRevisionMenu::GetCancelButtonVisibility

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 235 · function

```
EVisibility SMaterialRevisionMenu::GetCancelButtonVisibility() const
```

AST · строки 235–239

```
237 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
238 Возвращает SourceControlQueryOp.IsValid() && SourceControlProvider.CanCancelOperation(SourceControlQueryOp.ToSharedRef()) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1057371"></a>

## SMaterialRevisionMenu::OnCancelButtonClicked

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 241 · function

```
FReply SMaterialRevisionMenu::OnCancelButtonClicked() const
```

AST · строки 241–250

```
243 Если (SourceControlQueryOp.IsValid())
245   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
246   Вызывает SourceControlProvider.CancelOperation(SourceControlQueryOp.ToSharedRef())
249 Возвращает FReply::Handled()
```

<a id="sym-1057372"></a>

## SMaterialRevisionMenu::OnSourceControlQueryComplete

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 252 · function

```
void SMaterialRevisionMenu::OnSourceControlQueryComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

AST · строки 252–358

```
254 Вызывает check(SourceControlQueryOp == InOperation)
257 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
259 Вызывает MenuBuilder.BeginSection("AddDiffRevision", LOCTEXT("Revisions", "Revisions"))
260 Если (bIncludeLocalRevision)
262   Объявляет — FText const ToolTipText = LOCTEXT("LocalRevisionToolTip", "The current copy you have saved to disk (locally)");
264   Объявляет — FOnRevisionSelected OnRevisionSelectedDelegate = OnRevisionSelected;
265   Объявляет — auto OnMenuItemSelected = [OnRevisionSelectedDelegate]() { OnRevisionSelectedDelegate.ExecuteIfBound(FRevisionInfo::InvalidRevision()); };
269   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("LocalRevision", "Local"), ToolTipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnMenuItemSelected)))
272 Если (InResult == ECommandResult::Succeeded)
275   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
276   Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(Filename, EStateCacheUsage::Use);
278   Если (SourceControlState.IsValid() && SourceControlState->GetHistorySize() > 0)
281     Объявляет — int32 LatestRevision = 0;
282     Цикл — for (int32 HistoryIndex = 0; HistoryIndex != SourceControlState->GetHistorySize(); ++HistoryIndex)
284       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
285       Если (Revision.IsValid() && Revision->GetRevisionNumber() > LatestRevision)
287         Записывает в LatestRevision значение Revision->GetRevisionNumber()
291     Цикл — for (int32 HistoryIndex = 0; HistoryIndex != SourceControlState->GetHistorySize(); ++HistoryIndex)
293       Объявляет — TSharedPtr<ISourceControlRevision, ESPMode::ThreadSafe> Revision = SourceControlState->GetHistoryItem(HistoryIndex);
294       Если (Revision.IsValid())
296         Объявляет — FInternationalization& I18N = FInternationalization::Get();
298         Объявляет — FText Label = FText::Format(LOCTEXT("RevisionNumber", "Revision {0}"), FText::AsNumber(Revision->GetRevisionNumber(), NULL, I18N.GetInvariantCulture()));
300         Объявляет — FFormatNamedArguments Args;
301         Вызывает Args.Add(TEXT("CheckInNumber"), FText::AsNumber(Revision->GetCheckInIdentifier(), NULL, I18N.GetInvariantCulture()))
302         Вызывает Args.Add(TEXT("Revision"), FText::FromString(Revision->GetRevision()))
303         Вызывает Args.Add(TEXT("UserName"), FText::FromString(Revision->GetUserName()))
304         Вызывает Args.Add(TEXT("DateTime"), FText::AsDate(Revision->GetDate()))
305         Вызывает Args.Add(TEXT("ChangelistDescription"), FText::FromString(Revision->GetDescription()))
306         Объявляет — FText ToolTipText;
307         Если (ISourceControlModule::Get().GetProvider().UsesChangelists())
309           Записывает в ToolTipText значение FText::Format(LOCTEXT("ChangelistToolTip", "CL #{CheckInNumber} {UserName} \n{DateTime} \n{ChangelistDescription}"), Args)
311         Иначе
313           Записывает в ToolTipText значение FText::Format(LOCTEXT("RevisionToolTip", "{Revision} {UserName} \n{DateTime} \n{ChangelistDescription}"), Args)
316         Если (LatestRevision == Revision->GetRevisionNumber())
318           Записывает в Label значение LOCTEXT("Depot", "Depot")
321         Объявляет — FRevisionInfo RevisionInfo{ Revision->GetRevision(), Revision->GetCheckInIdentifier(), Revision->GetDate() };
322         Объявляет — FOnRevisionSelected OnRevisionSelectedDelegate = OnRevisionSelected;
323         Объявляет — auto OnMenuItemSelected = [RevisionInfo, OnRevisionSelectedDelegate]() { OnRevisionSelectedDelegate.ExecuteIfBound(RevisionInfo); };
327         Вызывает MenuBuilder.AddMenuEntry(TAttribute<FText>(Label), ToolTipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda(OnMenuItemSelected)))
331   Иначе
331     Если (!bIncludeLocalRevision)
334       Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoRevisionHistory", "No revisions found"), FText(), FSlateIcon(), FUIAction())
340 Иначе
340   Если (!bIncludeLocalRevision)
343     Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("NoRevisionHistory", "No revisions found"), FText(), FSlateIcon(), FUIAction())
349 Вызывает MenuBuilder.EndSection()
351 Операция — MenuBox->AddSlot() [ MenuBuilder.MakeWidget(nullptr, 500) ]
356 Вызывает SourceControlQueryOp.Reset()
357 Записывает в SourceControlQueryState значение ESourceControlQueryState::Queried
```

<a id="sym-1057373"></a>

## SMaterialRevisionMenu::OnSourceControlQueryComplete::__anonde7b118d0302

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 265 · function

```
SMaterialRevisionMenu::OnSourceControlQueryComplete::__anonde7b118d0302()
```

Лямбда AST · строки 265–267

```
265 Захват лямбды — [OnRevisionSelectedDelegate]
266 Вызывает OnRevisionSelectedDelegate.ExecuteIfBound(FRevisionInfo::InvalidRevision())
```

<a id="sym-1057374"></a>

## SMaterialRevisionMenu::OnSourceControlQueryComplete::__anonde7b118d0402

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.cpp, строка 324 · function

```
SMaterialRevisionMenu::OnSourceControlQueryComplete::__anonde7b118d0402()
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [RevisionInfo, OnRevisionSelectedDelegate]
325 Вызывает OnRevisionSelectedDelegate.ExecuteIfBound(RevisionInfo)
```

<a id="sym-1057375"></a>

## SMaterialRevisionMenu::SLATE_BEGIN_ARGS

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 24 · function

```
SMaterialRevisionMenu::SLATE_BEGIN_ARGS(SMaterialRevisionMenu)
```

AST · строки 24–24

```
24 Инициализирует — : _bIncludeLocalRevision(false)
24 Пустое тело функции.
```

<a id="sym-1057376"></a>

## SMaterialRevisionMenu::SLATE_ARGUMENT

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 25 · prototype

```
SMaterialRevisionMenu::SLATE_ARGUMENT(bool,bIncludeLocalRevision)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1057377"></a>

## SMaterialRevisionMenu::~SMaterialRevisionMenu

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 30 · prototype

```
SMaterialRevisionMenu::~SMaterialRevisionMenu()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057363)

<a id="sym-1057378"></a>

## SMaterialRevisionMenu::MakeDiffMenu

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 33 · prototype

```
void SMaterialRevisionMenu::MakeDiffMenu(UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057366)

Комментарий исходника

```
helper function to add the diff menu to a UToolMenu:
```

<a id="sym-1057379"></a>

## SMaterialRevisionMenu::GetInProgressVisibility

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 37 · prototype

```
EVisibility SMaterialRevisionMenu::GetInProgressVisibility() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057369)

Комментарий исходника

```
Delegate used to determine the visibility 'in progress' widgets
```

<a id="sym-1057380"></a>

## SMaterialRevisionMenu::GetCancelButtonVisibility

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 40 · prototype

```
EVisibility SMaterialRevisionMenu::GetCancelButtonVisibility() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057370)

Комментарий исходника

```
Delegate used to determine the visibility of the cancel button
```

<a id="sym-1057381"></a>

## SMaterialRevisionMenu::OnCancelButtonClicked

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 43 · prototype

```
FReply SMaterialRevisionMenu::OnCancelButtonClicked() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057371)

Комментарий исходника

```
Delegate used to cancel a source control operation in progress
```

<a id="sym-1057382"></a>

## SMaterialRevisionMenu::OnSourceControlQueryComplete

Source/Editor/MaterialEditor/Private/DiffTool/Widgets/SMaterialRevisionMenu.h, строка 46 · prototype

```
void SMaterialRevisionMenu::OnSourceControlQueryComplete(const FSourceControlOperationRef & InOperation,ECommandResult::Type InResult)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057372)

Комментарий исходника

```
Callback for when the source control operation is complete
```

<a id="sym-1057383"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 18 · function

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue)
```

AST · строки 18–21

```
19 Инициализирует — :Value(InValue), DuplicationIndex(0), Class(NULL), Pin(), GraphNode(NULL)
20 Пустое тело функции.
```

<a id="sym-1057384"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 23 · function

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UClass * InClass,int InDuplicationIndex)
```

AST · строки 23–26

```
24 Инициализирует — : Parent(InParent), Value(InValue), DuplicationIndex(InDuplicationIndex), Class(InClass), Pin(), GraphNode(NULL)
25 Пустое тело функции.
```

<a id="sym-1057385"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 28 · function

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UEdGraphPin * InPin)
```

AST · строки 28–31

```
29 Инициализирует — : Parent(InParent), Value(InValue), DuplicationIndex(0), Class(nullptr), Pin(InPin), GraphNode(NULL)
30 Пустое тело функции.
```

<a id="sym-1057386"></a>

## FFindInMaterialResult::FFindInMaterialResult

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 33 · function

```
FFindInMaterialResult::FFindInMaterialResult(const FString & InValue,TSharedPtr<FFindInMaterialResult> & InParent,UEdGraphNode * InNode)
```

AST · строки 33–40

```
34 Инициализирует — : Parent(InParent), Value(InValue), DuplicationIndex(0), Class(InNode->GetClass()), Pin(), GraphNode(InNode)
36 Если (GraphNode.IsValid())
38   Записывает в CommentText значение GraphNode->NodeComment
```

<a id="sym-1057387"></a>

## FFindInMaterialResult::OnClick

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 42 · function

```
FReply FFindInMaterialResult::OnClick(TWeakPtr<class FMaterialEditor> MaterialEditor)
```

AST · строки 42–53

```
44 Если (GraphNode.IsValid())
46   Вызывает MaterialEditor.Pin()->JumpToNode(GraphNode.Get())
48 Иначе
48   Если (UEdGraphPin* ResolvedPin = Pin.Get())
50     Вызывает MaterialEditor.Pin()->JumpToNode(ResolvedPin->GetOwningNode())
52 Возвращает FReply::Handled()
```

<a id="sym-1057388"></a>

## FFindInMaterialResult::GetCategory

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 55 · function

```
FText FFindInMaterialResult::GetCategory() const
```

AST · строки 55–63

```
57 Если (Class == nullptr && Pin.Get())
59   Возвращает LOCTEXT("PinCategory", "Pin")
62 Возвращает LOCTEXT("NodeCategory", "Node")
```

<a id="sym-1057389"></a>

## FFindInMaterialResult::CreateIcon

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 65 · function

```
TSharedRef<SWidget> FFindInMaterialResult::CreateIcon() const
```

AST · строки 65–95

```
67 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
68 Объявляет — const FSlateBrush* Brush = NULL;
69 Если (UEdGraphPin* ResolvedPin = Pin.Get())
71   Если (ResolvedPin->PinType.IsArray())
73     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.ArrayPinIcon"))
75   Иначе
75     Если (ResolvedPin->PinType.bIsReference)
77       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.RefPinIcon"))
79     Иначе
81       Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.PinIcon"))
83   Объявляет — const UEdGraphSchema* Schema = ResolvedPin->GetSchema();
84   Записывает в IconColor значение Schema->GetPinTypeColor(ResolvedPin->PinType)
86 Иначе
86   Если (GraphNode.IsValid())
88     Записывает в Brush значение FAppStyle::GetBrush(TEXT("GraphEditor.NodeGlyph"))
91 Возвращает SNew(SImage) .Image(Brush) .ColorAndOpacity(IconColor) .ToolTipText(GetCategory())
```

<a id="sym-1057390"></a>

## FFindInMaterialResult::GetCommentText

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 97 · function

```
FString FFindInMaterialResult::GetCommentText() const
```

AST · строки 97–100

```
99 Возвращает CommentText
```

<a id="sym-1057391"></a>

## FFindInMaterialResult::GetValueText

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 102 · function

```
FString FFindInMaterialResult::GetValueText() const
```

AST · строки 102–133

```
104 Объявляет — FString DisplayVal;
106 Если (UEdGraphPin* ResolvedPin = Pin.Get())
108   Если ((!ResolvedPin->DefaultValue.IsEmpty() || !ResolvedPin->AutogeneratedDefaultValue.IsEmpty() || ResolvedPin->DefaultObject || !ResolvedPin->DefaultTextValue.IsEmpty()) && (ResolvedPin->Direction == EGPD_Input) && (ResolvedPin->LinkedTo.Num() == 0))
112     Если (ResolvedPin->DefaultObject)
114       Объявляет — const AActor* DefaultActor = Cast<AActor>(ResolvedPin->DefaultObject);
115       Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), DefaultActor ? *DefaultActor->GetActorLabel() : *ResolvedPin->DefaultObject->GetName())
117     Иначе
117       Если (!ResolvedPin->DefaultValue.IsEmpty())
119         Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->DefaultValue)
121       Иначе
121         Если (!ResolvedPin->AutogeneratedDefaultValue.IsEmpty())
123           Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->AutogeneratedDefaultValue)
125         Иначе
125           Если (!ResolvedPin->DefaultTextValue.IsEmpty())
127             Записывает в DisplayVal значение FString::Printf(TEXT("(%s)"), *ResolvedPin->DefaultTextValue.ToString())
132 Возвращает DisplayVal
```

<a id="sym-1057392"></a>

## SFindInMaterial::Construct

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 138 · function

```
void SFindInMaterial::Construct(const FArguments & InArgs,TSharedPtr<FMaterialEditor> InMaterialEditor)
```

AST · строки 138–175

```
140 Записывает в MaterialEditorPtr значение InMaterialEditor
142 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ SAssignNew(SearchTextField, SSearchBox) .HintText(LOCTEXT("GraphSearchHint", "Search")) .OnTextChanged(this, &SFindInMaterial::OnSearchTextChanged) .OnTextCommitted(this, &SFindInMaterial::OnSearchTextCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.f, 4.f, 0.f, 0.f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SAssignNew(TreeView, STreeViewType) .TreeItemsSource(&ItemsFound) .OnGenerateRow(this, &SFindInMaterial::OnGenerateRow) .OnGetChildren(this, &SFindInMaterial::OnGetChildren) .OnSelectionChanged(this, &SFindInMaterial::OnTreeSelectionChanged) .OnMouseButtonDoubleClick(this, &SFindInMaterial::OnTreeSelectionDoubleClick) .SelectionMode(ESelectionMode::Multi) ] ] ]
```

<a id="sym-1057393"></a>

## SFindInMaterial::FocusForUse

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 177 · function

```
void SFindInMaterial::FocusForUse()
```

AST · строки 177–185

```
180 Объявляет — FWidgetPath FilterTextBoxWidgetPath;
181 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchTextField.ToSharedRef(), FilterTextBoxWidgetPath)
184 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBoxWidgetPath, EFocusCause::SetDirectly)
```

<a id="sym-1057394"></a>

## SFindInMaterial::PopulateSearchItems

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 187 · function

```
void SFindInMaterial::PopulateSearchItems(const TArray<UEdGraphNode * > & Nodes)
```

AST · строки 187–214

```
189 Если (Nodes.Num() == 0)
191   Завершает вызов без значения
195 Вызывает SearchTextField->SetText(FText::GetEmpty())
196 Вызывает RootSearchResult.Reset()
197 Записывает в RootSearchResult значение FSearchResult(new FFindInMaterialResult(FString("MaterialTreeRoot")))
198 Вызывает ItemsFound.Empty()
200 Перебор — for (UEdGraphNode* Node : Nodes)
202   Объявляет — const FString NodeName = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString();
203   Объявляет — const FString NodeType = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
204   Вызывает ItemsFound.Add(FSearchResult(new FFindInMaterialResult(NodeName == NodeType ? NodeName : NodeName + " - " + NodeType, RootSearchResult, Node)))
208 Вызывает TreeView->RequestTreeRefresh()
210 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
212   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-1057395"></a>

## SFindInMaterial::OnSearchTextChanged

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 216 · function

```
void SFindInMaterial::OnSearchTextChanged(const FText & Text)
```

AST · строки 216–219

```
218 Записывает в SearchValue значение Text.ToString()
```

<a id="sym-1057396"></a>

## SFindInMaterial::OnSearchTextCommitted

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 221 · function

```
void SFindInMaterial::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 221–227

```
223 Если (CommitType == ETextCommit::OnEnter)
225   Вызывает InitiateSearch()
```

<a id="sym-1057397"></a>

## SFindInMaterial::InitiateSearch

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 229 · function

```
void SFindInMaterial::InitiateSearch()
```

AST · строки 229–282

```
231 Объявляет — TArray<FString> Tokens;
232 Если (SearchValue.Contains("\"") && SearchValue.ParseIntoArray(Tokens, TEXT("\""), true) > 0)
234   Перебор — for (auto &TokenIt : Tokens)
237     Записывает в TokenIt значение TokenIt.TrimQuotes()
239     Записывает в TokenIt значение TokenIt.Replace(TEXT(" "), TEXT(""))
244   Операция — struct FRemoveMatchingStrings { bool operator()(const FString& RemovalCandidate) const { return RemovalCandidate.IsEmpty(); } }
251   Вызывает Tokens.RemoveAll(FRemoveMatchingStrings())
253 Иначе
256   Вызывает SearchValue.ParseIntoArray(Tokens, TEXT(" "), true)
259 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
261   Вызывает TreeView->SetItemExpansion(*It, false)
263 Вызывает ItemsFound.Empty()
264 Если (Tokens.Num() > 0)
266   Записывает в HighlightText значение FText::FromString(SearchValue)
267   Вызывает MatchTokens(Tokens)
271 Если (ItemsFound.Num() == 0)
273   Вызывает ItemsFound.Add(FSearchResult(new FFindInMaterialResult(LOCTEXT("MaterialSearchNoResults", "No Results found").ToString())))
276 Вызывает TreeView->RequestTreeRefresh()
278 Цикл — for (auto It(ItemsFound.CreateIterator()); It; ++It)
280   Вызывает TreeView->SetItemExpansion(*It, true)
```

<a id="sym-1057398"></a>

## SFindInMaterial::InitiateSearch::FRemoveMatchingStrings::operator ()

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 246 · function

```
bool SFindInMaterial::InitiateSearch::FRemoveMatchingStrings::operator ()(const FString & RemovalCandidate) const
```

Возвращает результат RemovalCandidate.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает RemovalCandidate.IsEmpty()
```

<a id="sym-1057399"></a>

## SFindInMaterial::MatchTokens

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 284 · function

```
void SFindInMaterial::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 284–290

```
286 Вызывает RootSearchResult.Reset()
288 Объявляет — UEdGraph* Graph = MaterialEditorPtr.Pin()->Material->MaterialGraph;
289 Вызывает MatchTokensInGraph(Graph, Tokens)
```

<a id="sym-1057400"></a>

## SFindInMaterial::MatchTokensInGraph

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 292 · function

```
void SFindInMaterial::MatchTokensInGraph(const UEdGraph * Graph,const TArray<FString> & Tokens)
```

AST · строки 292–376

```
294 Если (Graph == NULL)
296   Завершает вызов без значения
299 Записывает в RootSearchResult значение FSearchResult(new FFindInMaterialResult(FString("MaterialTreeRoot")))
301 Цикл — for (auto It(Graph->Nodes.CreateConstIterator()); It; ++It)
303   Объявляет — UEdGraphNode* Node = *It;
305   Объявляет — const FString NodeName = Node->GetNodeTitle(ENodeTitleType::FullTitle).ToString();
306   Объявляет — const FString NodeType = Node->GetNodeTitle(ENodeTitleType::ListView).ToString();
307   Объявляет — FSearchResult NodeResult(new FFindInMaterialResult(NodeName == NodeType ? NodeName : NodeName + " - " + NodeType, RootSearchResult, Node));
309   Объявляет — FString NodeSearchString = NodeName + NodeType + Node->NodeComment;
310   Записывает в NodeSearchString значение NodeSearchString.Replace(TEXT(" "), TEXT(""))
312   Объявляет — bool bNodeMatchesSearch = StringMatchesSearchTokens(Tokens, NodeSearchString);
315   Если (!bNodeMatchesSearch)
317     Объявляет — bool bMatchesAllTokens = true;
318     Если (UMaterialGraphNode* MatNode = Cast<UMaterialGraphNode>(Node))
320       Цикл — for (int32 Index = 0; Index < Tokens.Num(); ++Index)
322         Если (!MatNode->MaterialExpression->DeepSearchQuery(*Tokens[Index], NodeResult))
324           Записывает в bMatchesAllTokens значение false
325           Выходит из ближайшего цикла или switch — break;
329     Иначе
329       Если (UMaterialGraphNode_Comment* MatComment = Cast<UMaterialGraphNode_Comment>(Node))
331         Цикл — for (int32 Index = 0; Index < Tokens.Num(); ++Index)
333           Если (!MatComment->MaterialExpressionComment->MatchesSearchQuery(*Tokens[Index]))
335             Записывает в bMatchesAllTokens значение false
336             Выходит из ближайшего цикла или switch — break;
340       Иначе
342         Записывает в bMatchesAllTokens значение false
344     Если (bMatchesAllTokens)
346       Записывает в bNodeMatchesSearch значение true
350   Цикл — for (TArray<UEdGraphPin*>::TIterator PinIt(Node->Pins); PinIt; ++PinIt)
352     Объявляет — UEdGraphPin* Pin = *PinIt;
353     Если (Pin && Pin->PinFriendlyName.CompareTo(FText::FromString(TEXT(" "))) != 0)
355       Объявляет — FText PinName = Pin->GetSchema()->GetPinDisplayName(Pin);
356       Объявляет — FString PinSearchString = Pin->PinName.ToString() + Pin->PinFriendlyName.ToString() + Pin->DefaultValue + Pin->PinType.PinCategory.ToString() + Pin->PinType.PinSubCategory.ToString() + (Pin->PinType.PinSubCategoryObject.IsValid() ? Pin->PinType.PinSubCategoryObject.Get()->GetFullName() : TEXT(""));
357       Записывает в PinSearchString значение PinSearchString.Replace(TEXT(" "), TEXT(""))
358       Если (StringMatchesSearchTokens(Tokens, PinSearchString))
360         Объявляет — FSearchResult PinResult(new FFindInMaterialResult(PinName.ToString(), NodeResult, Pin));
361         Вызывает NodeResult->Children.Add(PinResult)
366   Если ((NodeResult->Children.Num() > 0) || bNodeMatchesSearch)
368     Вызывает ItemsFound.Add(NodeResult)
372 Перебор — for (const UEdGraph* Subgraph : Graph->SubGraphs)
374   Вызывает MatchTokensInGraph(Subgraph, Tokens)
```

<a id="sym-1057401"></a>

## SFindInMaterial::OnGenerateRow

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 378 · function

```
TSharedRef<ITableRow> SFindInMaterial::OnGenerateRow(FSearchResult InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 378–423

```
380 Объявляет — FString CommentText = InItem->GetCommentText();
382 Возвращает SNew(STableRow< TSharedPtr<FFindInMaterialResult> >, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ InItem->CreateIcon() ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(InItem->bEmbeddedViaNode ? FText::Format(LOCTEXT("MaterialResultSearchValueEmbeddedFmt", "Is found inside of {0}"), FText::FromString(InItem->Value)) : FText::FromString(InItem->Value)) .HighlightText(HighlightText) .ToolTipText(FText::Format(LOCTEXT("MaterialResultSearchToolTipFmt", "{0} : {1}"), InItem->GetCategory(), FText::FromString(InItem->Value))) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(FText::FromString(InItem->GetValueText())) .HighlightText(HighlightText) ] + SHorizontalBox::Slot() .FillWidth(1) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(2, 0) [ SNew(STextBlock) .Text(CommentText.IsEmpty() ? FText::GetEmpty() : FText::Format(LOCTEXT("NodeCommentFmt", "Node Comment:[{0}]"), FText::FromString(CommentText))) .ColorAndOpacity(FLinearColor::Yellow) .HighlightText(HighlightText) ] ]
```

<a id="sym-1057402"></a>

## SFindInMaterial::OnGetChildren

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 425 · function

```
void SFindInMaterial::OnGetChildren(FSearchResult InItem,TArray<FSearchResult> & OutChildren)
```

AST · строки 425–428

```
427 Обновляет OutChildren операцией += с InItem->Children
```

<a id="sym-1057403"></a>

## SFindInMaterial::OnTreeSelectionChanged

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 430 · function

```
void SFindInMaterial::OnTreeSelectionChanged(FSearchResult Item,ESelectInfo::Type)
```

AST · строки 430–436

```
432 Если (Item.IsValid())
434   Вызывает Item->OnClick(MaterialEditorPtr)
```

<a id="sym-1057404"></a>

## SFindInMaterial::OnTreeSelectionDoubleClick

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 438 · function

```
void SFindInMaterial::OnTreeSelectionDoubleClick(FSearchResult Item)
```

AST · строки 438–444

```
440 Если (Item.IsValid())
442   Вызывает Item->OnClick(MaterialEditorPtr)
```

<a id="sym-1057405"></a>

## SFindInMaterial::StringMatchesSearchTokens

Source/Editor/MaterialEditor/Private/FindInMaterial.cpp, строка 446 · function

```
bool SFindInMaterial::StringMatchesSearchTokens(const TArray<FString> & Tokens,const FString & ComparisonString)
```

AST · строки 446–460

```
448 Объявляет — bool bFoundAllTokens = true;
450 Цикл — for (auto TokIT(Tokens.CreateConstIterator()); TokIT; ++TokIT)
452   Объявляет — const FString& Token = *TokIT;
453   Если (!ComparisonString.Contains(Token))
455     Записывает в bFoundAllTokens значение false
456     Выходит из ближайшего цикла или switch — break;
459 Возвращает bFoundAllTokens
```

<a id="sym-1057406"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialEditingLibrary,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1057407"></a>

## GetExpressionInputByName

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 46 · function

```
FExpressionInput * GetExpressionInputByName(UMaterialExpression * Expression,const FName InputName)
```

AST · строки 46–79

```
48 Вызывает check(Expression)
49 Объявляет — FExpressionInput* Result = nullptr;
52 Если (InputName.IsNone())
54   Возвращает Expression->GetInput(0)
58 Цикл — for (FExpressionInputIterator It{ Expression }; It; ++It)
60   Объявляет — FName TestName;
61   Если (UMaterialExpressionMaterialFunctionCall* FuncCall = Cast<UMaterialExpressionMaterialFunctionCall>(Expression))
64     Записывает в TestName значение FuncCall->GetInputNameWithType(It.Index, false)
66   Иначе
68     Объявляет — const FName ExpressionInputName = Expression->GetInputName(It.Index);
69     Записывает в TestName значение UMaterialGraphNode::GetShortenPinName(ExpressionInputName)
72   Если (TestName == InputName)
74     Возвращает It.Input
78 Возвращает nullptr
```

<a id="sym-1057408"></a>

## GetExpressionOutputIndexByName

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 81 · function

```
int32 GetExpressionOutputIndexByName(UMaterialExpression * Expression,const FName OutputName)
```

AST · строки 81–143

```
83 Вызывает check(Expression)
85 Объявляет — int32 Result = INDEX_NONE;
87 Если (Expression->Outputs.Num() == 0)
92 Иначе
92   Если (OutputName.IsNone())
94     Записывает в Result значение 0
96   Иначе
99     Цикл — for (int OutIdx = 0; OutIdx < Expression->Outputs.Num(); OutIdx++)
101       Объявляет — bool bFoundMatch = false;
103       Объявляет — FExpressionOutput& Output = Expression->Outputs[OutIdx];
105       Если (!Output.OutputName.IsNone())
107         Если (OutputName == Output.OutputName)
109           Записывает в bFoundMatch значение true
113       Иначе
115         Если (Output.MaskR && !Output.MaskG && !Output.MaskB && !Output.MaskA && OutputName == TEXT("R"))
117           Записывает в bFoundMatch значение true
119         Иначе
119           Если (!Output.MaskR && Output.MaskG && !Output.MaskB && !Output.MaskA && OutputName == TEXT("G"))
121             Записывает в bFoundMatch значение true
123           Иначе
123             Если (!Output.MaskR && !Output.MaskG && Output.MaskB && !Output.MaskA && OutputName == TEXT("B"))
125               Записывает в bFoundMatch значение true
127             Иначе
127               Если (!Output.MaskR && !Output.MaskG && !Output.MaskB && Output.MaskA && OutputName == TEXT("A"))
129                 Записывает в bFoundMatch значение true
134       Если (bFoundMatch)
136         Записывает в Result значение OutIdx
137         Выходит из ближайшего цикла или switch — break;
142 Возвращает Result
```

<a id="sym-1057409"></a>

## MaterialEditingLibraryImpl::LayoutMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 156 · function

```
void MaterialEditingLibraryImpl::LayoutMaterialExpression(UMaterialExpression * MaterialExpression,UMaterialExpression * ConnectedExpression,TMap<UMaterialExpression *,FMaterialExpressionLayoutInfo> & MaterialExpressionsToLayout,int32 Row,int32 Depth)
```

AST · строки 156–185

```
158 Если ( !MaterialExpression )
160   Завершает вызов без значения
163 Объявляет — FMaterialExpressionLayoutInfo LayoutInfo;
165 Если ( MaterialExpressionsToLayout.Contains( MaterialExpression ) )
167   Записывает в LayoutInfo значение MaterialExpressionsToLayout[ MaterialExpression ]
170 Записывает в LayoutInfo.Row значение FMath::Max( LayoutInfo.Row, Row )
172 Если ( Depth > LayoutInfo.Column )
174   Записывает в LayoutInfo.Connected значение ConnectedExpression
177 Записывает в LayoutInfo.Column значение FMath::Max( LayoutInfo.Column, Depth )
179 Записывает в MaterialExpressionsToLayout.Add( MaterialExpression ) значение MoveTemp( LayoutInfo )
181 Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
183   Вызывает LayoutMaterialExpression( It->Expression, MaterialExpression, MaterialExpressionsToLayout, Row, Depth + 1 )
```

<a id="sym-1057410"></a>

## MaterialEditingLibraryImpl::LayoutMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 187 · function

```
void MaterialEditingLibraryImpl::LayoutMaterialExpressions(UObject * MaterialOrMaterialFunction)
```

AST · строки 187–268

```
189 Если ( !MaterialOrMaterialFunction )
191   Завершает вызов без значения
194 Объявляет — TMap< UMaterialExpression*, FMaterialExpressionLayoutInfo > MaterialExpressionsToLayout;
196 Если ( UMaterial* Material = Cast< UMaterial >( MaterialOrMaterialFunction ) )
198   Цикл — for ( int32 MaterialPropertyIndex = 0; MaterialPropertyIndex < MP_MAX; ++MaterialPropertyIndex )
200     Объявляет — FExpressionInput* ExpressionInput = Material->GetExpressionInputForProperty( EMaterialProperty(MaterialPropertyIndex) );
202     Если ( ExpressionInput )
204       Вызывает LayoutMaterialExpression( ExpressionInput->Expression, nullptr, MaterialExpressionsToLayout, MaterialPropertyIndex, 0 )
208 Иначе
208   Если ( UMaterialFunction* MaterialFunction = Cast< UMaterialFunction >( MaterialOrMaterialFunction ) )
210     Объявляет — TArray< FFunctionExpressionInput > Inputs;
211     Объявляет — TArray< FFunctionExpressionOutput > Outputs;
213     Вызывает MaterialFunction->GetInputsAndOutputs( Inputs, Outputs )
215     Объявляет — int32 InputIndex = 0;
217     Если ( Inputs.Num() > 0 )
219       Перебор — for ( FFunctionExpressionInput& FunctionExpressionInput : Inputs )
221         Вызывает LayoutMaterialExpression( FunctionExpressionInput.ExpressionInput, nullptr, MaterialExpressionsToLayout, ++InputIndex, 0 )
224     Иначе
226       Перебор — for ( FFunctionExpressionOutput& FunctionExpressionOutput : Outputs )
228         Вызывает LayoutMaterialExpression( FunctionExpressionOutput.ExpressionOutput, nullptr, MaterialExpressionsToLayout, ++InputIndex, 0 )
233 Объявляет — TMap< int32, TMap< int32, bool > > UsedColumnRows;
235 Объявляет — TMap< int32, int32 > ColumnsHeights;
237 Цикл — for ( TMap< UMaterialExpression*, FMaterialExpressionLayoutInfo >::TIterator It = MaterialExpressionsToLayout.CreateIterator(); It; ++It )
239   Объявляет — UMaterialExpression* MaterialExpression = It->Key;
240   Объявляет — FMaterialExpressionLayoutInfo& LayoutInfo = It->Value;
242   Если ( !UsedColumnRows.Contains( LayoutInfo.Column ) )
244     Вызывает UsedColumnRows.Add( LayoutInfo.Column )
247   Цикл с условием — while ( UsedColumnRows[ LayoutInfo.Column ].Contains( LayoutInfo.Row ) )
249     Операция — ++LayoutInfo.Row
252   Записывает в UsedColumnRows[ LayoutInfo.Column ].Add( LayoutInfo.Row ) значение true
254   Если ( !ColumnsHeights.Contains( LayoutInfo.Column ) )
256     Записывает в ColumnsHeights.Add( LayoutInfo.Column ) значение 0
259   Объявляет — int32& ColumnHeight = ColumnsHeights[ LayoutInfo.Column ];
261   Записывает в MaterialExpression->MaterialExpressionEditorX значение -FMaterialExpressionLayoutInfo::LayoutWidth * ( LayoutInfo.Column + 1 )
263   Объявляет — int32 ConnectedHeight = LayoutInfo.Connected ? LayoutInfo.Connected->MaterialExpressionEditorY : 0;
264   Записывает в MaterialExpression->MaterialExpressionEditorY значение FMath::Max( ColumnHeight, ConnectedHeight )
266   Записывает в ColumnHeight значение MaterialExpression->MaterialExpressionEditorY + MaterialExpression->GetHeight() + ME_STD_HPADDING
```

<a id="sym-1057411"></a>

## MaterialEditingLibraryImpl::FindMaterialEditorForAsset

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 270 · function

```
IMaterialEditor * MaterialEditingLibraryImpl::FindMaterialEditorForAsset(UObject * InAsset)
```

AST · строки 270–282

```
272 Если (IAssetEditorInstance* AssetEditorInstance = (InAsset != nullptr) ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InAsset, false) : nullptr)
275   Если (!InAsset->IsA(UMaterialInstanceDynamic::StaticClass()))
277     Возвращает static_cast<IMaterialEditor*>(AssetEditorInstance)
281 Возвращает nullptr
```

<a id="sym-1057412"></a>

## MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 284 · function

```
void MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(UMaterialInterface * InAsset)
```

AST · строки 284–295

```
286 Если (!InAsset)
288   Завершает вызов без значения
291 Если (IMaterialEditor* MaterialEditor = FindMaterialEditorForAsset(InAsset))
293   Вызывает MaterialEditor->NotifyExternalMaterialChange()
```

<a id="sym-1057413"></a>

## MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 297 · function

```
FMaterialInstanceEditor * MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset(UObject * InAsset)
```

AST · строки 297–309

```
299 Если (IAssetEditorInstance* AssetEditorInstance = (InAsset != nullptr) ? GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->FindEditorForAsset(InAsset, false) : nullptr)
302   Если (!InAsset->IsA(UMaterialInstanceDynamic::StaticClass()))
304     Возвращает static_cast<FMaterialInstanceEditor*>(AssetEditorInstance)
308 Возвращает nullptr
```

<a id="sym-1057414"></a>

## MaterialEditingLibraryImpl::DoesEditedAssetDependOn

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 311 · function

```
bool MaterialEditingLibraryImpl::DoesEditedAssetDependOn(UObject * EditedAsset,UObject * ChangedAsset)
```

AST · строки 311–357

```
313 Если (!EditedAsset || !ChangedAsset)
315   Возвращает false
318 Если (UMaterialInterface* EditedMaterial = Cast<UMaterialInterface>(EditedAsset))
320   Если (UMaterialFunctionInterface* ChangedFunction = Cast<UMaterialFunctionInterface>(ChangedAsset))
322     Объявляет — TArray<UMaterialFunctionInterface*> DependentFunctions;
323     Вызывает EditedMaterial->GetDependentFunctions(DependentFunctions)
324     Возвращает DependentFunctions.Contains(ChangedFunction)
327   Если (UMaterialInterface* ChangedMaterial = Cast<UMaterialInterface>(ChangedAsset))
329     Цикл — for (UMaterialInterface* Current = EditedMaterial; Current; )
331       Объявляет — UMaterialInstance* AsInstance = Cast<UMaterialInstance>(Current);
332       Если (!AsInstance)
334         Выходит из ближайшего цикла или switch — break;
336       Если (AsInstance->Parent == ChangedMaterial)
338         Возвращает true
340       Записывает в Current значение AsInstance->Parent
343   Возвращает false
346 Если (UMaterialFunctionInterface* EditedFunction = Cast<UMaterialFunctionInterface>(EditedAsset))
348   Если (UMaterialFunctionInterface* ChangedFunction = Cast<UMaterialFunctionInterface>(ChangedAsset))
350     Объявляет — TArray<UMaterialFunctionInterface*> DependentFunctions;
351     Вызывает EditedFunction->GetDependentFunctions(DependentFunctions)
352     Возвращает DependentFunctions.Contains(ChangedFunction)
356 Возвращает false
```

<a id="sym-1057415"></a>

## MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 360 · function

```
void MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents(UObject * ChangedAsset)
```

AST · строки 360–403

```
362 Если (!ChangedAsset || !GEditor)
364   Завершает вызов без значения
367 Объявляет — UAssetEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
368 Если (!Subsystem)
370   Завершает вызов без значения
373 Объявляет — TArray<UObject*> AssetsToRefresh;
374 Вызывает AssetsToRefresh.Add(ChangedAsset)
376 Перебор — for (UObject* EditedAsset : Subsystem->GetAllEditedAssets())
378   Если (!EditedAsset || EditedAsset == ChangedAsset)
380     Переходит к следующей итерации — continue;
382   Если (DoesEditedAssetDependOn(EditedAsset, ChangedAsset))
384     Вызывает AssetsToRefresh.Add(EditedAsset)
388 Перебор — for (UObject* Asset : AssetsToRefresh)
390   Если (Asset->IsA(UMaterialInstanceConstant::StaticClass()))
392     Если (FMaterialInstanceEditor* InstanceEditor = FindMaterialInstanceEditorForAsset(Asset))
394       Вызывает InstanceEditor->RebuildMaterialInstanceEditor()
395       Вызывает InstanceEditor->Refresh()
398   Иначе
398     Если (IMaterialEditor* MaterialEditor = FindMaterialEditorForAsset(Asset))
400       Вызывает MaterialEditor->RefreshGraphFromOriginal()
```

<a id="sym-1057416"></a>

## UMaterialEditingLibrary::RebuildMaterialInstanceEditors

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 407 · function

```
void UMaterialEditingLibrary::RebuildMaterialInstanceEditors(UMaterial * BaseMaterial)
```

AST с фрагментами · строки 407–449

```
409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialEditingLibrary::RebuildMaterialInstanceEditors)
411 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
412 Объявляет — TArray<UObject*> EditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
414 Объявляет — TSet<FMaterialInstanceEditor*> InstanceEditorsToUpdate;
416 Цикл — for (int32 AssetIdx = 0; AssetIdx < EditedAssets.Num(); AssetIdx++)
418   Объявляет — UObject* EditedAsset = EditedAssets[AssetIdx];
420   Объявляет — UMaterialInstance* SourceInstance = Cast<UMaterialInstance>(EditedAsset);
421   Если (!SourceInstance)
424     Объявляет — UMaterialEditorInstanceConstant* EditorInstance = Cast<UMaterialEditorInstanceConstant>(EditedAsset);
425     Если (EditorInstance && EditorInstance->SourceInstance)
427       Записывает в SourceInstance значение EditorInstance->SourceInstance
431   Если (SourceInstance != nullptr)
433     Объявляет — UMaterial* MICOriginalMaterial = SourceInstance->GetMaterial();
434     Если (MICOriginalMaterial == BaseMaterial)
436       Если (FMaterialInstanceEditor* MaterialInstanceEditor = MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset(SourceInstance))
438         Вызывает InstanceEditorsToUpdate.Add(MaterialInstanceEditor)
445 Перебор — for (FMaterialInstanceEditor* MaterialInstanceEditor : InstanceEditorsToUpdate)
447   Вызывает MaterialInstanceEditor->RebuildMaterialInstanceEditor()
```

<a id="sym-1057417"></a>

## UMaterialEditingLibrary::RefreshMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 451 · function

```
void UMaterialEditingLibrary::RefreshMaterialEditor(UMaterial * Material)
```

Передаёт управление MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents(Material)
```

<a id="sym-1057418"></a>

## UMaterialEditingLibrary::RefreshMaterialFunctionEditor

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 456 · function

```
void UMaterialEditingLibrary::RefreshMaterialFunctionEditor(UMaterialFunction * MaterialFunction)
```

Передаёт управление MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents с аргументами MaterialFunction. Сам вызов записан как отдельная инструкция.

AST · строки 456–459

```
458 Вызывает MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents(MaterialFunction)
```

<a id="sym-1057419"></a>

## UMaterialEditingLibrary::RefreshMaterialInstanceEditor

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 461 · function

```
void UMaterialEditingLibrary::RefreshMaterialInstanceEditor(UMaterialInstanceConstant * Instance)
```

Передаёт управление MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents с аргументами Instance. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает MaterialEditingLibraryImpl::RefreshAssetEditorAndDependents(Instance)
```

<a id="sym-1057420"></a>

## UMaterialEditingLibrary::RebuildMaterialInstanceEditors

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 466 · function

```
void UMaterialEditingLibrary::RebuildMaterialInstanceEditors(UMaterialFunction * BaseFunction)
```

AST с фрагментами · строки 466–527

```
468 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialEditingLibrary::RebuildMaterialInstanceEditors)
470 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
471 Объявляет — TArray<UObject*> EditedAssets = AssetEditorSubsystem->GetAllEditedAssets();
473 Объявляет — TSet<FMaterialInstanceEditor*> InstanceEditorsToUpdate;
475 Цикл — for (int32 AssetIdx = 0; AssetIdx < EditedAssets.Num(); AssetIdx++)
477   Объявляет — UObject* EditedAsset = EditedAssets[AssetIdx];
479   Объявляет — UMaterialFunctionInstance* FunctionInstance = Cast<UMaterialFunctionInstance>(EditedAsset);
480   Объявляет — UMaterialInstance* SourceInstance = Cast<UMaterialInstance>(EditedAsset);
482   Если (FunctionInstance)
485     Если (BaseFunction && BaseFunction == FunctionInstance->GetBaseFunction())
487       Если (FMaterialInstanceEditor* MaterialInstanceEditor = MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset(EditedAsset))
489         Вызывает InstanceEditorsToUpdate.Add(MaterialInstanceEditor)
493   Иначе
495     Если (!SourceInstance)
498       Объявляет — UMaterialEditorInstanceConstant* EditorInstance = Cast<UMaterialEditorInstanceConstant>(EditedAsset);
499       Если (EditorInstance && EditorInstance->SourceInstance)
501         Записывает в SourceInstance значение EditorInstance->SourceInstance
506     Если (SourceInstance != nullptr && !SourceInstance->IsA(UMaterialInstanceDynamic::StaticClass()))
508       Объявляет — TArray<UMaterialFunctionInterface*> DependentFunctions;
509       Вызывает SourceInstance->GetDependentFunctions(DependentFunctions)
511       Если (BaseFunction && (DependentFunctions.Contains(BaseFunction) || DependentFunctions.Contains(BaseFunction->ParentFunction)))
513         Если (FMaterialInstanceEditor* MaterialInstanceEditor = MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset(EditedAsset))
515           Вызывает InstanceEditorsToUpdate.Add(MaterialInstanceEditor)
523 Перебор — for (FMaterialInstanceEditor* MaterialInstanceEditor : InstanceEditorsToUpdate)
525   Вызывает MaterialInstanceEditor->RebuildMaterialInstanceEditor()
```

<a id="sym-1057421"></a>

## UMaterialEditingLibrary::GetMaterialFunctionExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 529 · function

```
TArray<UMaterialExpression * > UMaterialEditingLibrary::GetMaterialFunctionExpressions(const UMaterialFunction * MaterialFunction)
```

AST · строки 529–537

```
531 Если (MaterialFunction)
533   Возвращает TArray<UMaterialExpression*>(MaterialFunction->GetExpressions())
536 Возвращает {}
```

<a id="sym-1057422"></a>

## UMaterialEditingLibrary::GetMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 539 · function

```
TArray<UMaterialExpression * > UMaterialEditingLibrary::GetMaterialExpressions(const UMaterial * Material)
```

AST · строки 539–547

```
541 Если (Material)
543   Возвращает TArray<UMaterialExpression*>(Material->GetExpressions())
546 Возвращает {}
```

<a id="sym-1057423"></a>

## UMaterialEditingLibrary::GetNumMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 549 · function

```
int32 UMaterialEditingLibrary::GetNumMaterialExpressions(const UMaterial * Material)
```

AST · строки 549–557

```
551 Объявляет — int32 Result = 0;
552 Если (Material)
554   Записывает в Result значение Material->GetExpressions().Num()
556 Возвращает Result
```

<a id="sym-1057424"></a>

## UMaterialEditingLibrary::DeleteAllMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 559 · function

```
void UMaterialEditingLibrary::DeleteAllMaterialExpressions(UMaterial * Material)
```

AST · строки 559–568

```
561 Если (Material)
563   Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
565     Вызывает DeleteMaterialExpression(Material, Expression)
```

<a id="sym-1057425"></a>

## BreakLinksToExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 571 · function

```
void BreakLinksToExpression(TConstArrayView<TObjectPtr<UMaterialExpression>> Expressions,UMaterialExpression * Expression)
```

AST · строки 571–588

```
574 Перебор — for (UMaterialExpression* TestExp : Expressions)
577   Если (TestExp != Expression)
579     Цикл — for (FExpressionInputIterator It{ TestExp }; It; ++It)
581       Если (It->Expression == Expression)
583         Записывает в It->Expression значение nullptr
```

<a id="sym-1057426"></a>

## UMaterialEditingLibrary::DeleteMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 590 · function

```
void UMaterialEditingLibrary::DeleteMaterialExpression(UMaterial * Material,UMaterialExpression * Expression)
```

AST · строки 590–617

```
592 Если (Material && Expression && Expression->GetOuter() == Material)
595   Вызывает BreakLinksToExpression(Material->GetExpressions(), Expression)
598   Цикл — for (int32 InputIndex = 0; InputIndex < MP_MAX; InputIndex++)
600     Объявляет — FExpressionInput* Input = Material->GetExpressionInputForProperty((EMaterialProperty)InputIndex);
601     Если (Input && Input->Expression == Expression)
603       Записывает в Input->Expression значение nullptr
607   Вызывает Material->RemoveExpressionParameter(Expression)
609   Вызывает Material->GetExpressionCollection().RemoveExpression(Expression)
611   Вызывает Expression->MarkAsGarbage()
613   Вызывает Material->MarkPackageDirty()
615   Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
```

<a id="sym-1057427"></a>

## UMaterialEditingLibrary::DeleteUnusedExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 619 · function

```
void UMaterialEditingLibrary::DeleteUnusedExpressions(UMaterial * Material)
```

AST · строки 619–631

```
621 Если (!ensureAsRuntimeWarning(Material != nullptr))
623   Завершает вызов без значения
625 Объявляет — TArray<UMaterialExpression*> Unused;
626 Вызывает UMaterialGraph::GetUnusedMaterialExpressions(Material, Unused)
627 Перебор — for (UMaterialExpression* Expression : Unused)
629   Вызывает DeleteMaterialExpression(Material, Expression)
```

<a id="sym-1057428"></a>

## UMaterialEditingLibrary::CreateMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 634 · function

```
UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpression(UMaterial * Material,TSubclassOf<UMaterialExpression> ExpressionClass,int32 NodePosX,int32 NodePosY)
```

Возвращает результат CreateMaterialExpressionEx с аргументами Material, nullptr, ExpressionClass, nullptr, NodePosX, NodePosY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает CreateMaterialExpressionEx(Material, nullptr, ExpressionClass, nullptr, NodePosX, NodePosY)
```

<a id="sym-1057429"></a>

## UMaterialEditingLibrary::DuplicateMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 639 · function

```
UMaterialExpression * UMaterialEditingLibrary::DuplicateMaterialExpression(UMaterial * Material,UMaterialFunction * MaterialFunction,UMaterialExpression * Expression)
```

AST · строки 639–674

```
641 Объявляет — UMaterialExpression* NewExpression = nullptr;
642 Если (Material || MaterialFunction)
644   Объявляет — UObject* ExpressionOuter = Material;
645   Если (MaterialFunction)
647     Записывает в ExpressionOuter значение MaterialFunction
650   Записывает в NewExpression значение DuplicateObject(Expression, ExpressionOuter)
652   Если (Material)
654     Вызывает Material->GetExpressionCollection().AddExpression(NewExpression)
655     Записывает в NewExpression->Material значение Material
658   Если (MaterialFunction && !Material)
660     Вызывает MaterialFunction->GetExpressionCollection().AddExpression(NewExpression)
664   Вызывает NewExpression->UpdateMaterialExpressionGuid(true, true)
666   Если (Material)
668     Вызывает Material->AddExpressionParameter(NewExpression, Material->EditorParameters)
671   Вызывает NewExpression->MarkPackageDirty()
673 Возвращает NewExpression
```

<a id="sym-1057430"></a>

## UMaterialEditingLibrary::CreateMaterialExpressionInFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 676 · function

```
UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpressionInFunction(UMaterialFunction * MaterialFunction,TSubclassOf<UMaterialExpression> ExpressionClass,int32 NodePosX,int32 NodePosY)
```

Возвращает результат CreateMaterialExpressionEx с аргументами nullptr, MaterialFunction, ExpressionClass, nullptr, NodePosX, NodePosY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает CreateMaterialExpressionEx(nullptr, MaterialFunction, ExpressionClass, nullptr, NodePosX, NodePosY)
```

<a id="sym-1057431"></a>

## UMaterialEditingLibrary::CreateMaterialExpressionEx

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 682 · function

```
UMaterialExpression * UMaterialEditingLibrary::CreateMaterialExpressionEx(UMaterial * Material,UMaterialFunction * MaterialFunction,TSubclassOf<UMaterialExpression> ExpressionClass,UObject * SelectedAsset,int32 NodePosX,int32 NodePosY,bool bAllowMarkingPackageDirty)
```

AST · строки 682–812

```
685 Объявляет — UMaterialExpression* NewExpression = nullptr;
686 Если (Material || MaterialFunction)
688   Объявляет — UObject* ExpressionOuter = Material;
689   Если (MaterialFunction)
691     Записывает в ExpressionOuter значение MaterialFunction
694   Записывает в NewExpression значение NewObject<UMaterialExpression>(ExpressionOuter, ExpressionClass.Get(), NAME_None, RF_Transactional)
696   Если (Material)
698     Вызывает Material->GetExpressionCollection().AddExpression(NewExpression)
699     Записывает в NewExpression->Material значение Material
702   Если (MaterialFunction && !Material)
704     Вызывает MaterialFunction->GetExpressionCollection().AddExpression(NewExpression)
707   Записывает в NewExpression->MaterialExpressionEditorX значение NodePosX
708   Записывает в NewExpression->MaterialExpressionEditorY значение NodePosY
711   Вызывает NewExpression->UpdateMaterialExpressionGuid(true, bAllowMarkingPackageDirty)
713   Если (SelectedAsset)
716     Объявляет — UMaterialExpressionTextureBase* METextureBase = Cast<UMaterialExpressionTextureBase>(NewExpression);
717     Если (METextureBase)
719       Если (UTexture* SelectedTexture = Cast<UTexture>(SelectedAsset))
721         Записывает в METextureBase->Texture значение SelectedTexture
723       Вызывает METextureBase->AutoSetSampleType()
726     Объявляет — UMaterialExpressionMaterialFunctionCall* MEMaterialFunction = Cast<UMaterialExpressionMaterialFunctionCall>(NewExpression);
727     Если (MEMaterialFunction)
729       Вызывает MEMaterialFunction->SetMaterialFunction(Cast<UMaterialFunction>(SelectedAsset))
732     Объявляет — UMaterialExpressionCollectionParameter* MECollectionParameter = Cast<UMaterialExpressionCollectionParameter>(NewExpression);
733     Если (MECollectionParameter)
735       Записывает в MECollectionParameter->Collection значение Cast<UMaterialParameterCollection>(SelectedAsset)
738     Объявляет — UMaterialExpressionCollectionTransform* MECollectionTransform = Cast<UMaterialExpressionCollectionTransform>(NewExpression);
739     Если (MECollectionTransform)
741       Записывает в MECollectionTransform->Collection значение Cast<UMaterialParameterCollection>(SelectedAsset)
745   Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Cast<UMaterialExpressionFunctionInput>(NewExpression);
746   Если (FunctionInput)
748     Вызывает FunctionInput->ConditionallyGenerateId(true)
749     Вызывает FunctionInput->ValidateName()
752   Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(NewExpression);
753   Если (FunctionOutput)
755     Вызывает FunctionOutput->ConditionallyGenerateId(true)
756     Вызывает FunctionOutput->ValidateName()
759   Вызывает NewExpression->UpdateParameterGuid(true, bAllowMarkingPackageDirty)
761   Если (NewExpression->HasAParameterName())
763     Вызывает NewExpression->ValidateParameterName(false)
766   Объявляет — UMaterialExpressionComponentMask* ComponentMaskExpression = Cast<UMaterialExpressionComponentMask>(NewExpression);
769   Если (ComponentMaskExpression)
771     Записывает в ComponentMaskExpression->R значение true
772     Записывает в ComponentMaskExpression->G значение true
775   Объявляет — UMaterialExpressionStaticComponentMaskParameter* StaticComponentMaskExpression = Cast<UMaterialExpressionStaticComponentMaskParameter>(NewExpression);
778   Если (StaticComponentMaskExpression)
780     Записывает в StaticComponentMaskExpression->DefaultR значение true
785   Объявляет — UMaterialExpressionTransformPosition* PositionTransform = Cast<UMaterialExpressionTransformPosition>(NewExpression);
786   Если (PositionTransform)
788     Записывает в PositionTransform->TransformSourceType значение TRANSFORMPOSSOURCE_Local
789     Записывает в PositionTransform->TransformType значение TRANSFORMPOSSOURCE_World
793   Объявляет — UMaterialExpressionDynamicParameter* DynamicExpression = Cast<UMaterialExpressionDynamicParameter>(NewExpression);
794   Если (DynamicExpression)
796     Вызывает DynamicExpression->UpdateDynamicParameterProperties()
799   Если (Material)
801     Вызывает Material->AddExpressionParameter(NewExpression, Material->EditorParameters)
804   Если (bAllowMarkingPackageDirty)
806     Вызывает NewExpression->MarkPackageDirty()
809   Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
811 Возвращает NewExpression
```

<a id="sym-1057432"></a>

## UMaterialEditingLibrary::SetMaterialUsage

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 814 · function

```
bool UMaterialEditingLibrary::SetMaterialUsage(UMaterial * Material,EMaterialUsage Usage,bool & bNeedsRecompile)
```

AST · строки 814–823

```
816 Объявляет — bool bResult = false;
817 Записывает в bNeedsRecompile значение false
818 Если (Material)
820   Записывает в bResult значение Material->SetMaterialUsage(Usage)
822 Возвращает bResult
```

<a id="sym-1057433"></a>

## UMaterialEditingLibrary::HasMaterialUsage

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 825 · function

```
bool UMaterialEditingLibrary::HasMaterialUsage(UMaterialInterface * Material,EMaterialUsage Usage)
```

AST · строки 825–828

```
827 Возвращает Material ? Material->GetUsageByFlag(Usage) : false
```

<a id="sym-1057434"></a>

## UMaterialEditingLibrary::SetBaseMaterialUsage

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 830 · function

```
void UMaterialEditingLibrary::SetBaseMaterialUsage(UMaterial * Material,EMaterialUsage Usage,bool bValue)
```

AST · строки 830–846

```
832 Если (Material == nullptr)
834   Завершает вызов без значения
837 Если (bValue == Material->GetUsageByFlag(Usage))
839   Завершает вызов без значения
842 Вызывает Material->SetUsageByFlag(Usage, bValue)
843 Вызывает RecompileMaterialInternal( { Material }, nullptr)
845 Вызывает FEditorSupportDelegates::MaterialUsageFlagsChanged.Broadcast(Material, Usage)
```

<a id="sym-1057435"></a>

## UMaterialEditingLibrary::HasMaterialUsageOverride

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 848 · function

```
bool UMaterialEditingLibrary::HasMaterialUsageOverride(UMaterialInstanceConstant * MaterialInstance,EMaterialUsage Usage)
```

AST · строки 848–851

```
850 Возвращает MaterialInstance ? (MaterialInstance->BasePropertyOverrides.bOverride_UsageFlags & (1u << Usage)) != 0 : false
```

<a id="sym-1057436"></a>

## UMaterialEditingLibrary::SetMaterialUsageOverride

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 853 · function

```
void UMaterialEditingLibrary::SetMaterialUsageOverride(UMaterialInstanceConstant * MaterialInstance,EMaterialUsage Usage,bool bOverride,bool bValue)
```

AST · строки 853–903

```
855 Если (MaterialInstance == nullptr)
857   Завершает вызов без значения
860 Объявляет — FMaterialInstanceBasePropertyOverrides BasePropertyOverrides = MaterialInstance->BasePropertyOverrides;
862 Если (bOverride)
864   Обновляет BasePropertyOverrides.bOverride_UsageFlags операцией |= с 1u << Usage
866 Иначе
868   Обновляет BasePropertyOverrides.bOverride_UsageFlags операцией &= с ~(1u << Usage)
871   Если (UMaterialInterface* Parent = MaterialInstance->Parent)
873     Записывает в bValue значение Parent->GetUsageByFlag(Usage)
877 Если (bValue)
879   Обновляет BasePropertyOverrides.UsageFlags операцией |= с 1u << Usage
881 Иначе
883   Обновляет BasePropertyOverrides.UsageFlags операцией &= с ~(1u << Usage)
886 Если (BasePropertyOverrides.bOverride_UsageFlags == MaterialInstance->BasePropertyOverrides.bOverride_UsageFlags && BasePropertyOverrides.UsageFlags == MaterialInstance->BasePropertyOverrides.UsageFlags)
889   Завершает вызов без значения
893 Объявляет — FMaterialInstanceParameterUpdateContext UpdateContext(MaterialInstance);
894 Вызывает UpdateContext.SetBasePropertyOverrides(BasePropertyOverrides)
897 Вызывает MaterialInstance->MarkPackageDirty()
899 Если (UMaterial* Material = MaterialInstance->GetMaterial())
901   Вызывает RebuildMaterialInstanceEditors(Material)
```

<a id="sym-1057437"></a>

## UMaterialEditingLibrary::ConnectMaterialProperty

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 905 · function

```
bool UMaterialEditingLibrary::ConnectMaterialProperty(UMaterialExpression * FromExpression,FString FromOutputName,EMaterialProperty Property)
```

AST · строки 905–926

```
907 Объявляет — bool bResult = false;
908 Если (FromExpression)
911   Объявляет — UMaterial* Material = Cast<UMaterial>(FromExpression->GetOuter());
912   Если (Material)
914     Объявляет — FExpressionInput* Input = Material->GetExpressionInputForProperty(Property);
915     Объявляет — int32 FromIndex = GetExpressionOutputIndexByName(FromExpression, *FromOutputName);
916     Если (Input && FromIndex != INDEX_NONE)
918       Вызывает Input->Connect(FromIndex, FromExpression)
919       Записывает в bResult значение true
921       Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
925 Возвращает bResult
```

<a id="sym-1057438"></a>

## UMaterialEditingLibrary::ConnectMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 928 · function

```
bool UMaterialEditingLibrary::ConnectMaterialExpressions(UMaterialExpression * FromExpression,FString FromOutputName,UMaterialExpression * ToExpression,FString ToInputName)
```

AST · строки 928–943

```
930 Объявляет — bool bResult = false;
931 Если (FromExpression && ToExpression)
933   Объявляет — FExpressionInput* Input = GetExpressionInputByName(ToExpression, *ToInputName);
934   Объявляет — int32 FromIndex = GetExpressionOutputIndexByName(FromExpression, *FromOutputName);
935   Если (Input && FromIndex != INDEX_NONE)
937     Вызывает Input->Connect(FromIndex, FromExpression)
938     Записывает в bResult значение true
939     Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Cast<UMaterial>(FromExpression->GetOuter()))
942 Возвращает bResult
```

<a id="sym-1057439"></a>

## UMaterialEditingLibrary::DisconnectMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 945 · function

```
bool UMaterialEditingLibrary::DisconnectMaterialExpressions(UMaterialExpression * ToExpression,FString ToInputName)
```

AST · строки 945–962

```
947 Если (!ToExpression)
949   Возвращает false
951 Объявляет — FExpressionInput* Input = GetExpressionInputByName(ToExpression, *ToInputName);
952 Если (!Input || !Input->IsConnected())
954   Возвращает false
956 Записывает в Input->Expression значение nullptr
957 Записывает в Input->OutputIndex значение 0
959 Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Cast<UMaterial>(ToExpression->GetOuter()))
961 Возвращает true
```

<a id="sym-1057440"></a>

## UMaterialEditingLibrary::DisconnectMaterialProperty

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 964 · function

```
bool UMaterialEditingLibrary::DisconnectMaterialProperty(UMaterial * Material,EMaterialProperty Property)
```

AST · строки 964–981

```
966 Если (!Material)
968   Возвращает false
970 Объявляет — FExpressionInput* Input = Material->GetExpressionInputForProperty(Property);
971 Если (!Input || !Input->IsConnected())
973   Возвращает false
975 Записывает в Input->Expression значение nullptr
976 Записывает в Input->OutputIndex значение 0
978 Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
980 Возвращает true
```

<a id="sym-1057441"></a>

## UMaterialEditingLibrary::RecompileMaterialInternal

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 984 · function

```
void UMaterialEditingLibrary::RecompileMaterialInternal(const TArray<UMaterial * > & Materials,const FOnItemComplete * OnItemComplete)
```

AST · строки 984–1033

```
988 Объявляет — FMaterialUpdateContext UpdateContext;
990 Перебор — for (UMaterial* Material : Materials)
992   Если (ensureAsRuntimeWarning(Material != nullptr))
994     Вызывает UpdateContext.AddMaterial(Material)
997     Вызывает Material->PreEditChange(nullptr)
998     Вызывает Material->PostEditChange()
1000     Вызывает Material->MarkPackageDirty()
1003     Цикл — for (TObjectIterator<UParticleSystemComponent> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
1005       Записывает в It->bIsViewRelevanceDirty значение true
1009     Цикл — for (TObjectIterator<UMaterialInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
1011       Если (It->Parent == Material)
1013         Вызывает It->UpdateParameterNames()
1017     Если (OnItemComplete)
1019       Вызывает OnItemComplete->Execute()
1026 Перебор — for (UMaterial* Material : Materials)
1028   Если (Material)
1030     Вызывает UMaterialEditingLibrary::RebuildMaterialInstanceEditors(Material)
```

<a id="sym-1057442"></a>

## UMaterialEditingLibrary::RecompileMaterial

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1035 · function

```
TArray<FString> UMaterialEditingLibrary::RecompileMaterial(UMaterial * Material)
```

AST · строки 1035–1060

```
1037 Если (!ensureAsRuntimeWarning(Material != nullptr))
1039   Возвращает { TEXT("Cannot compile a null material.") }
1042 Вызывает RecompileMaterialInternal( { Material }, nullptr)
1045 Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
1048 Вызывает FEditorDelegates::RefreshEditor.Broadcast()
1049 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
1052 Вызывает FMaterialEditorUtilities::BuildTextureStreamingData(Material)
1054 Если (const FMaterialResource* Resource = Material->GetMaterialResource(GMaxRHIShaderPlatform))
1056   Возвращает Resource->GetCompileErrors()
1059 Возвращает {}
```

<a id="sym-1057443"></a>

## UMaterialEditingLibrary::RecompileMaterials

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1062 · function

```
void UMaterialEditingLibrary::RecompileMaterials(TArray<UMaterial * > & Materials,const FOnItemComplete & OnItemComplete)
```

AST · строки 1062–1083

```
1064 Если (Materials.Num() == 0)
1066   Завершает вызов без значения
1069 Вызывает RecompileMaterialInternal(Materials, &OnItemComplete)
1072 Вызывает FEditorDelegates::RefreshEditor.Broadcast()
1073 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
1076 Перебор — for (UMaterial* Material : Materials)
1078   Если (Material != nullptr)
1080     Вызывает FMaterialEditorUtilities::BuildTextureStreamingData(Material)
```

<a id="sym-1057444"></a>

## UMaterialEditingLibrary::LayoutMaterialExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1085 · function

```
void UMaterialEditingLibrary::LayoutMaterialExpressions(UMaterial * Material)
```

AST · строки 1085–1089

```
1087 Вызывает MaterialEditingLibraryImpl::LayoutMaterialExpressions( Material )
1088 Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Material)
```

<a id="sym-1057445"></a>

## UMaterialEditingLibrary::GetMaterialDefaultScalarParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1091 · function

```
float UMaterialEditingLibrary::GetMaterialDefaultScalarParameterValue(UMaterial * Material,FName ParameterName)
```

AST · строки 1091–1099

```
1093 Объявляет — float Result = 0.f;
1094 Если (Material)
1096   Вызывает Material->GetScalarParameterDefaultValue(ParameterName, Result)
1098 Возвращает Result
```

<a id="sym-1057446"></a>

## UMaterialEditingLibrary::GetMaterialDefaultTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1101 · function

```
UTexture * UMaterialEditingLibrary::GetMaterialDefaultTextureParameterValue(UMaterial * Material,FName ParameterName)
```

AST · строки 1101–1109

```
1103 Объявляет — UTexture* Result = nullptr;
1104 Если (Material)
1106   Вызывает Material->GetTextureParameterDefaultValue(ParameterName, Result)
1108 Возвращает Result
```

<a id="sym-1057447"></a>

## UMaterialEditingLibrary::GetMaterialDefaultVectorParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1111 · function

```
FLinearColor UMaterialEditingLibrary::GetMaterialDefaultVectorParameterValue(UMaterial * Material,FName ParameterName)
```

AST · строки 1111–1119

```
1113 Объявляет — FLinearColor Result = FLinearColor::Black;
1114 Если (Material)
1116   Вызывает Material->GetVectorParameterDefaultValue(ParameterName, Result)
1118 Возвращает Result
```

<a id="sym-1057448"></a>

## UMaterialEditingLibrary::GetMaterialDefaultStaticSwitchParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1121 · function

```
bool UMaterialEditingLibrary::GetMaterialDefaultStaticSwitchParameterValue(UMaterial * Material,FName ParameterName)
```

AST · строки 1121–1130

```
1123 Объявляет — bool bResult = false;
1124 Если (Material)
1126   Объявляет — FGuid OutGuid;
1127   Вызывает Material->GetStaticSwitchParameterDefaultValue(ParameterName, bResult, OutGuid)
1129 Возвращает bResult
```

<a id="sym-1057449"></a>

## UMaterialEditingLibrary::GetMaterialSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1132 · function

```
TSet<UObject * > UMaterialEditingLibrary::GetMaterialSelectedNodes(UMaterial * Material)
```

AST · строки 1132–1146

```
1134 Если (IMaterialEditor* MaterialEditor = MaterialEditingLibraryImpl::FindMaterialEditorForAsset(Material))
1136   Объявляет — TSet<UObject*> SelectedMaterialObjects;
1137   Перебор — for (const FFieldVariant SelectedNode : MaterialEditor->GetSelectedNodes())
1139     Вызывает check(SelectedNode.IsUObject())
1140     Вызывает SelectedMaterialObjects.Add(SelectedNode.ToUObject())
1142   Возвращает SelectedMaterialObjects
1145 Возвращает TSet<UObject*>()
```

<a id="sym-1057450"></a>

## UMaterialEditingLibrary::GetMaterialPropertyInputNode

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1148 · function

```
UMaterialExpression * UMaterialEditingLibrary::GetMaterialPropertyInputNode(UMaterial * Material,EMaterialProperty Property)
```

AST · строки 1148–1157

```
1150 Если (Material)
1152   Объявляет — FExpressionInput* ExpressionInput = Material->GetExpressionInputForProperty(Property);
1153   Возвращает ExpressionInput->Expression
1156 Возвращает nullptr
```

<a id="sym-1057451"></a>

## GetExpressionOutputName

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1159 · function

```
FString GetExpressionOutputName(const FExpressionOutput & Output)
```

AST · строки 1159–1185

```
1161 Если (!Output.OutputName.IsNone())
1163   Возвращает Output.OutputName.ToString()
1165 Иначе
1165   Если (Output.Mask)
1167     Если (Output.MaskR && !Output.MaskG && !Output.MaskB && !Output.MaskA)
1169       Возвращает TEXT("R")
1171     Иначе
1171       Если (!Output.MaskR && Output.MaskG && !Output.MaskB && !Output.MaskA)
1173         Возвращает TEXT("G")
1175       Иначе
1175         Если (!Output.MaskR && !Output.MaskG && Output.MaskB && !Output.MaskA)
1177           Возвращает TEXT("B")
1179         Иначе
1179           Если (!Output.MaskR && !Output.MaskG && !Output.MaskB && Output.MaskA)
1181             Возвращает TEXT("A")
1184 Возвращает FString()
```

<a id="sym-1057452"></a>

## UMaterialEditingLibrary::GetMaterialPropertyInputNodeOutputName

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1187 · function

```
FString UMaterialEditingLibrary::GetMaterialPropertyInputNodeOutputName(UMaterial * Material,EMaterialProperty Property)
```

AST · строки 1187–1201

```
1189 Если (Material)
1191   Объявляет — FExpressionInput* ExpressionInput = Material->GetExpressionInputForProperty(Property);
1192   Если (ExpressionInput->OutputIndex != INDEX_NONE && ExpressionInput->Expression && ExpressionInput->OutputIndex < ExpressionInput->Expression->Outputs.Num())
1196     Объявляет — FExpressionOutput& Output = ExpressionInput->Expression->Outputs[ExpressionInput->OutputIndex];
1197     Возвращает GetExpressionOutputName(Output)
1200 Возвращает FString()
```

<a id="sym-1057453"></a>

## UMaterialEditingLibrary::GetMaterialExpressionInputNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1203 · function

```
TArray<FString> UMaterialEditingLibrary::GetMaterialExpressionInputNames(UMaterialExpression * MaterialExpression)
```

AST · строки 1203–1226

```
1205 Объявляет — TArray<FString> InputNames;
1207 Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
1209   Объявляет — FName Name;
1210   Если (UMaterialExpressionMaterialFunctionCall* FuncCall = Cast<UMaterialExpressionMaterialFunctionCall>(MaterialExpression))
1213     Записывает в Name значение FuncCall->GetInputNameWithType(It.Index, false)
1215   Иначе
1217     Объявляет — const FName ExpressionInputName = MaterialExpression->GetInputName(It.Index);
1218     Записывает в Name значение UMaterialGraphNode::GetShortenPinName(ExpressionInputName)
1222   Вызывает InputNames.Add(Name.ToString())
1225 Возвращает InputNames
```

<a id="sym-1057454"></a>

## UMaterialEditingLibrary::GetMaterialExpressionInputTypes

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1228 · function

```
TArray<int32> UMaterialEditingLibrary::GetMaterialExpressionInputTypes(UMaterialExpression * MaterialExpression)
```

AST · строки 1228–1245

```
1230 Объявляет — TArray<int32> InputTypes;
1232 Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
1234   Объявляет — UMaterialExpression* Expression = It->Expression;
1235   Если (Expression != nullptr)
1237     Вызывает InputTypes.Add(Expression->GetOutputValueType(It->OutputIndex))
1239   Иначе
1241     Вызывает InputTypes.Add(MaterialExpression->GetInputValueType(It.Index))
1244 Возвращает InputTypes
```

<a id="sym-1057455"></a>

## UMaterialEditingLibrary::GetMaterialExpressionOutputNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1247 · function

```
TArray<FString> UMaterialEditingLibrary::GetMaterialExpressionOutputNames(UMaterialExpression * MaterialExpression)
```

AST · строки 1247–1260

```
1249 Объявляет — TArray<FString> OutputNames;
1251 Если (MaterialExpression)
1253   Перебор — for (const FExpressionOutput& Output : MaterialExpression->GetOutputs())
1255     Вызывает OutputNames.Add(GetExpressionOutputName(Output))
1259 Возвращает OutputNames
```

<a id="sym-1057456"></a>

## UMaterialEditingLibrary::GetInputsForMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1262 · function

```
TArray<UMaterialExpression * > UMaterialEditingLibrary::GetInputsForMaterialExpression(UMaterial * Material,UMaterialExpression * MaterialExpression)
```

AST · строки 1262–1274

```
1264 Объявляет — TArray<UMaterialExpression*> MaterialExpressions;
1265 Если (Material)
1267   Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
1269     Вызывает MaterialExpressions.Add(It->Expression)
1273 Возвращает MaterialExpressions
```

<a id="sym-1057457"></a>

## UMaterialEditingLibrary::GetInputsForMaterialFunctionExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1276 · function

```
TArray<UMaterialExpression * > UMaterialEditingLibrary::GetInputsForMaterialFunctionExpression(UMaterialFunction * MaterialFunction,UMaterialExpression * MaterialExpression)
```

AST · строки 1276–1288

```
1278 Объявляет — TArray<UMaterialExpression*> MaterialExpressions;
1279 Если (MaterialFunction)
1281   Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
1283     Вызывает MaterialExpressions.Add(It->Expression)
1287 Возвращает MaterialExpressions
```

<a id="sym-1057458"></a>

## UMaterialEditingLibrary::GetInputNodeOutputNameForMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1290 · function

```
bool UMaterialEditingLibrary::GetInputNodeOutputNameForMaterialExpression(UMaterialExpression * MaterialExpression,UMaterialExpression * InputNode,FString & OutputName)
```

AST · строки 1290–1306

```
1292 Записывает в OutputName значение TEXT("")
1293 Цикл — for (FExpressionInputIterator It{ MaterialExpression }; It; ++It)
1295   Если (It->Expression == InputNode)
1297     Если (It->OutputIndex != INDEX_NONE && It->OutputIndex < InputNode->Outputs.Num())
1299       Объявляет — FExpressionOutput& Output = InputNode->Outputs[It->OutputIndex];
1300       Записывает в OutputName значение GetExpressionOutputName(Output)
1301       Возвращает true
1305 Возвращает false
```

<a id="sym-1057459"></a>

## UMaterialEditingLibrary::GetMaterialExpressionNodePosition

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1308 · function

```
void UMaterialEditingLibrary::GetMaterialExpressionNodePosition(UMaterialExpression * MaterialExpression,int32 & NodePosX,int32 & NodePosY)
```

AST · строки 1308–1315

```
1310 Если (MaterialExpression)
1312   Записывает в NodePosX значение MaterialExpression->MaterialExpressionEditorX
1313   Записывает в NodePosY значение MaterialExpression->MaterialExpressionEditorY
```

<a id="sym-1057460"></a>

## UMaterialEditingLibrary::GetUsedTextures

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1317 · function

```
TArray<UTexture * > UMaterialEditingLibrary::GetUsedTextures(UMaterial * Material)
```

Возвращает результат UMaterialEditingLibrary::GetMaterialUsedTextures с аргументами Material. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает UMaterialEditingLibrary::GetMaterialUsedTextures(Material)
```

<a id="sym-1057461"></a>

## UMaterialEditingLibrary::GetMaterialUsedTextures

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1322 · function

```
TArray<UTexture * > UMaterialEditingLibrary::GetMaterialUsedTextures(UMaterialInterface * MaterialInterface)
```

AST · строки 1322–1327

```
1324 Объявляет — TArray<UTexture*> OutTextures;
1325 Вызывает MaterialInterface->GetUsedTextures(OutTextures, GetCurrentMaterialQualityLevelChecked())
1326 Возвращает OutTextures
```

<a id="sym-1057462"></a>

## UMaterialEditingLibrary::GetNumMaterialExpressionsInFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1331 · function

```
int32 UMaterialEditingLibrary::GetNumMaterialExpressionsInFunction(const UMaterialFunction * MaterialFunction)
```

AST · строки 1331–1339

```
1333 Объявляет — int32 Result = 0;
1334 Если (MaterialFunction)
1336   Записывает в Result значение MaterialFunction->GetExpressions().Num()
1338 Возвращает Result
```

<a id="sym-1057463"></a>

## UMaterialEditingLibrary::DeleteAllMaterialExpressionsInFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1341 · function

```
void UMaterialEditingLibrary::DeleteAllMaterialExpressionsInFunction(UMaterialFunction * MaterialFunction)
```

AST · строки 1341–1350

```
1343 Если (MaterialFunction)
1345   Перебор — for (UMaterialExpression* Expression : MaterialFunction->GetExpressions())
1347     Вызывает DeleteMaterialExpressionInFunction(MaterialFunction, Expression)
```

<a id="sym-1057464"></a>

## UMaterialEditingLibrary::DeleteMaterialExpressionInFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1353 · function

```
void UMaterialEditingLibrary::DeleteMaterialExpressionInFunction(UMaterialFunction * MaterialFunction,UMaterialExpression * Expression)
```

AST · строки 1353–1366

```
1355 Если (MaterialFunction && Expression && Expression->GetOuter() == MaterialFunction)
1358   Вызывает BreakLinksToExpression(MaterialFunction->GetExpressions(), Expression)
1360   Вызывает MaterialFunction->GetExpressionCollection().RemoveExpression(Expression)
1362   Вызывает Expression->MarkAsGarbage()
1364   Вызывает MaterialFunction->MarkPackageDirty()
```

<a id="sym-1057465"></a>

## UMaterialEditingLibrary::UpdateMaterialFunctionInternal

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1368 · function

```
void UMaterialEditingLibrary::UpdateMaterialFunctionInternal(FMaterialUpdateContext & UpdateContext,UMaterialFunctionInterface * MaterialFunction,UMaterial * PreviewMaterial)
```

AST с фрагментами · строки 1368–1405

```
1370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UMaterialEditingLibrary::UpdateMaterialFunction)
1373 Вызывает MaterialFunction->ForceRecompileForRendering(UpdateContext, PreviewMaterial)
1374 Вызывает MaterialFunction->MarkPackageDirty()
1377 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UpdateAllMaterialInstances)
1380 Цикл — for (TObjectIterator<UMaterialFunctionInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
1382   Объявляет — UMaterialFunctionInstance* FunctionInstance = *It;
1384   Объявляет — TArray<UMaterialFunctionInterface*> Functions;
1385   Вызывает FunctionInstance->GetDependentFunctions(Functions)
1386   Если (Functions.Contains(MaterialFunction))
1388     Вызывает FunctionInstance->UpdateParameterSet()
1389     Вызывает FunctionInstance->ForceRecompileForRendering(UpdateContext, PreviewMaterial)
1392     Вызывает FunctionInstance->MarkPackageDirty()
1398 Перебор — for (UMaterialInterface* CurrentMaterial : UpdateContext.GetUpdatedMaterials())
1400   Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(CurrentMaterial)
1403 Объявляет — UMaterialFunction* BaseFunction = MaterialFunction->GetBaseFunction();
1404 Вызывает UMaterialEditingLibrary::RebuildMaterialInstanceEditors(BaseFunction)
```

<a id="sym-1057466"></a>

## UMaterialEditingLibrary::UpdateMaterialFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1407 · function

```
void UMaterialEditingLibrary::UpdateMaterialFunction(UMaterialFunctionInterface * MaterialFunction,UMaterial * PreviewMaterial)
```

AST · строки 1407–1424

```
1409 Если (MaterialFunction == nullptr)
1411   Завершает вызов без значения
1416 Объявляет — FMaterialUpdateContext UpdateContext;
1418 Вызывает UpdateMaterialFunctionInternal(UpdateContext, MaterialFunction, PreviewMaterial)
1422 Вызывает FEditorDelegates::RefreshEditor.Broadcast()
1423 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1057467"></a>

## UMaterialEditingLibrary::UpdateMaterialFunctions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1426 · function

```
void UMaterialEditingLibrary::UpdateMaterialFunctions(TArray<UMaterialFunctionInterface * > & MaterialFunctions,const FOnItemComplete & OnItemComplete)
```

AST · строки 1426–1450

```
1428 Если (MaterialFunctions.Num() == 0)
1430   Завершает вызов без значения
1435 Объявляет — FMaterialUpdateContext UpdateContext;
1437 Перебор — for (UMaterialFunctionInterface* MaterialFunction : MaterialFunctions)
1439   Если (MaterialFunction != nullptr)
1441     Вызывает UpdateMaterialFunctionInternal(UpdateContext, MaterialFunction, nullptr)
1442     Вызывает OnItemComplete.Execute()
1448 Вызывает FEditorDelegates::RefreshEditor.Broadcast()
1449 Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1057468"></a>

## UMaterialEditingLibrary::LayoutMaterialFunctionExpressions

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1452 · function

```
void UMaterialEditingLibrary::LayoutMaterialFunctionExpressions(UMaterialFunction * MaterialFunction)
```

Передаёт управление MaterialEditingLibraryImpl::LayoutMaterialExpressions с аргументами  MaterialFunction . Сам вызов записан как отдельная инструкция.

AST · строки 1452–1455

```
1454 Вызывает MaterialEditingLibraryImpl::LayoutMaterialExpressions( MaterialFunction )
```

<a id="sym-1057469"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParent

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1457 · function

```
void UMaterialEditingLibrary::SetMaterialInstanceParent(UMaterialInstanceConstant * Instance,UMaterialInterface * NewParent)
```

AST · строки 1457–1464

```
1459 Если (Instance)
1461   Объявляет — FMaterialUpdateContext UpdateContext;
1462   Вызывает Instance->SetParentEditorOnly(NewParent)
```

<a id="sym-1057470"></a>

## UMaterialEditingLibrary::ClearAllMaterialInstanceParameters

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1466 · function

```
void UMaterialEditingLibrary::ClearAllMaterialInstanceParameters(UMaterialInstanceConstant * Instance)
```

AST · строки 1466–1472

```
1468 Если (Instance)
1470   Вызывает Instance->ClearParameterValuesEditorOnly()
```

<a id="sym-1057471"></a>

## UMaterialEditingLibrary::GetMaterialInstanceScalarParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1475 · function

```
float UMaterialEditingLibrary::GetMaterialInstanceScalarParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1475–1483

```
1477 Объявляет — float Result = 0.f;
1478 Если (Instance)
1480   Вызывает Instance->GetScalarParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Result)
1482 Возвращает Result
```

<a id="sym-1057472"></a>

## UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1485 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceScalarParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,float Value,EMaterialParameterAssociation Association)
```

AST · строки 1485–1494

```
1487 Объявляет — bool bResult = false;
1488 Если (Instance)
1490   Вызывает Instance->SetScalarParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1491   Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1493 Возвращает bResult
```

<a id="sym-1057473"></a>

## UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1497 · function

```
UTexture * UMaterialEditingLibrary::GetMaterialInstanceTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1497–1505

```
1499 Объявляет — UTexture* Result = nullptr;
1500 Если (Instance)
1502   Вызывает Instance->GetTextureParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Result)
1504 Возвращает Result
```

<a id="sym-1057474"></a>

## UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1507 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,UTexture * Value,EMaterialParameterAssociation Association)
```

AST · строки 1507–1516

```
1509 Объявляет — bool bResult = false;
1510 Если (Instance)
1512   Вызывает Instance->SetTextureParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1513   Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1515 Возвращает bResult
```

<a id="sym-1057475"></a>

## UMaterialEditingLibrary::GetMaterialInstanceRuntimeVirtualTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1519 · function

```
URuntimeVirtualTexture * UMaterialEditingLibrary::GetMaterialInstanceRuntimeVirtualTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1519–1527

```
1521 Объявляет — URuntimeVirtualTexture* Result = nullptr;
1522 Если (Instance)
1524   Вызывает Instance->GetRuntimeVirtualTextureParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Result)
1526 Возвращает Result
```

<a id="sym-1057476"></a>

## UMaterialEditingLibrary::SetMaterialInstanceRuntimeVirtualTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1529 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceRuntimeVirtualTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,URuntimeVirtualTexture * Value,EMaterialParameterAssociation Association)
```

AST · строки 1529–1538

```
1531 Объявляет — bool bResult = false;
1532 Если (Instance)
1534   Вызывает Instance->SetRuntimeVirtualTextureParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1535   Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1537 Возвращает bResult
```

<a id="sym-1057477"></a>

## UMaterialEditingLibrary::GetMaterialInstanceSparseVolumeTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1541 · function

```
USparseVolumeTexture * UMaterialEditingLibrary::GetMaterialInstanceSparseVolumeTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1541–1549

```
1543 Объявляет — USparseVolumeTexture* Result = nullptr;
1544 Если (Instance)
1546   Вызывает Instance->GetSparseVolumeTextureParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Result)
1548 Возвращает Result
```

<a id="sym-1057478"></a>

## UMaterialEditingLibrary::SetMaterialInstanceSparseVolumeTextureParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1551 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceSparseVolumeTextureParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,USparseVolumeTexture * Value,EMaterialParameterAssociation Association)
```

AST · строки 1551–1560

```
1553 Объявляет — bool bResult = false;
1554 Если (Instance)
1556   Вызывает Instance->SetSparseVolumeTextureParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1557   Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1559 Возвращает bResult
```

<a id="sym-1057479"></a>

## UMaterialEditingLibrary::GetMaterialInstanceVectorParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1563 · function

```
FLinearColor UMaterialEditingLibrary::GetMaterialInstanceVectorParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1563–1571

```
1565 Объявляет — FLinearColor Result = FLinearColor::Black;
1566 Если (Instance)
1568   Вызывает Instance->GetVectorParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Result)
1570 Возвращает Result
```

<a id="sym-1057480"></a>

## UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1573 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceVectorParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,FLinearColor Value,EMaterialParameterAssociation Association)
```

AST · строки 1573–1582

```
1575 Объявляет — bool bResult = false;
1576 Если (Instance)
1578   Вызывает Instance->SetVectorParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1579   Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1581 Возвращает bResult
```

<a id="sym-1057481"></a>

## UMaterialEditingLibrary::GetMaterialInstanceStaticSwitchParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1585 · function

```
bool UMaterialEditingLibrary::GetMaterialInstanceStaticSwitchParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1585–1594

```
1587 Объявляет — bool bResult = false;
1588 Если (Instance)
1590   Объявляет — FGuid OutGuid;
1591   Вызывает Instance->GetStaticSwitchParameterValue(FHashedMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), bResult, OutGuid)
1593 Возвращает bResult
```

<a id="sym-1057482"></a>

## UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1596 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceStaticSwitchParameterValue(UMaterialInstanceConstant * Instance,FName ParameterName,bool Value,EMaterialParameterAssociation Association,bool bUpdateMaterialInstance)
```

AST · строки 1596–1614

```
1598 Объявляет — bool bResult = false;
1599 Если (Instance)
1601   Вызывает Instance->SetStaticSwitchParameterValueEditorOnly(FMaterialParameterInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE), Value)
1605   Объявляет — UMaterialEditorInstanceConstant* MaterialEditorInstance = NewObject<UMaterialEditorInstanceConstant>(GetTransientPackage(), NAME_None, RF_Transactional);
1606   Вызывает MaterialEditorInstance->SetSourceInstance(Instance)
1608   Если (bUpdateMaterialInstance)
1610     Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1613 Возвращает bResult
```

<a id="sym-1057483"></a>

## UMaterialEditingLibrary::IsMaterialInstanceParameterOverridden

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1616 · function

```
bool UMaterialEditingLibrary::IsMaterialInstanceParameterOverridden(UMaterialInstanceConstant * Instance,FName ParameterName,EMaterialParameterAssociation Association)
```

AST · строки 1616–1636

```
1618 Если (!Instance)
1620   Возвращает false
1623 Объявляет — const FMaterialParameterInfo ParamInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE);
1624 Объявляет — FMaterialParameterMetadata OutResult;
1626 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
1628   Объявляет — const EMaterialParameterType Type = static_cast<EMaterialParameterType>(TypeIndex);
1629   Если (Instance->GetParameterOverrideValue(Type, ParamInfo, OutResult))
1631     Возвращает true
1635 Возвращает false
```

<a id="sym-1057484"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParameterOverride

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1638 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceParameterOverride(UMaterialInstanceConstant * Instance,FName ParameterName,bool bOverride,EMaterialParameterAssociation Association)
```

AST · строки 1638–1757

```
1640 Если (!Instance)
1642   Возвращает false
1645 Объявляет — const FMaterialParameterInfo ParamInfo(ParameterName, Association, Association == EMaterialParameterAssociation::LayerParameter ? 0 : INDEX_NONE);
1646 Объявляет — FMaterialParameterMetadata Meta;
1647 Объявляет — EMaterialParameterType FoundType = EMaterialParameterType::None;
1649 Цикл — for (int32 TypeIndex = 0; TypeIndex < NumMaterialParameterTypes; ++TypeIndex)
1651   Объявляет — const EMaterialParameterType Type = static_cast<EMaterialParameterType>(TypeIndex);
1652   Если (Instance->GetParameterValue(Type, ParamInfo, Meta))
1654     Записывает в FoundType значение Type
1655     Выходит из ближайшего цикла или switch — break;
1659 Если (FoundType == EMaterialParameterType::None)
1661   Вызывает UE_LOGF(LogMaterialEditingLibrary, Warning, "SetMaterialInstanceParameterOverride: Parameter '%ls' not found in material hierarchy.", *ParameterName.ToString())
1662   Возвращает false
1666 Если (bOverride == Meta.bOverride)
1668   Возвращает true
1672 Если (bOverride)
1675   Выбор ветви — switch (FoundType)
1677     Ветка EMaterialParameterType::Scalar
1677       Вызывает Instance->SetScalarParameterValueEditorOnly(ParamInfo, Meta.Value.AsScalar())
1677       Выходит из ближайшего цикла или switch — break;
1678     Ветка EMaterialParameterType::Vector
1678       Вызывает Instance->SetVectorParameterValueEditorOnly(ParamInfo, Meta.Value.AsLinearColor())
1678       Выходит из ближайшего цикла или switch — break;
1679     Ветка EMaterialParameterType::DoubleVector
1679       Вызывает Instance->SetDoubleVectorParameterValueEditorOnly(ParamInfo, Meta.Value.AsVector4d())
1679       Выходит из ближайшего цикла или switch — break;
1680     Ветка EMaterialParameterType::Texture
1680       Вызывает Instance->SetTextureParameterValueEditorOnly(ParamInfo, Meta.Value.Texture)
1680       Выходит из ближайшего цикла или switch — break;
1681     Ветка EMaterialParameterType::TextureCollection
1681       Вызывает Instance->SetTextureCollectionParameterValueEditorOnly(ParamInfo, Meta.Value.TextureCollection)
1681       Выходит из ближайшего цикла или switch — break;
1682     Ветка EMaterialParameterType::Font
1682       Вызывает Instance->SetFontParameterValueEditorOnly(ParamInfo, Meta.Value.Font.Value, Meta.Value.Font.Page)
1682       Выходит из ближайшего цикла или switch — break;
1683     Ветка EMaterialParameterType::RuntimeVirtualTexture
1683       Вызывает Instance->SetRuntimeVirtualTextureParameterValueEditorOnly(ParamInfo, Meta.Value.RuntimeVirtualTexture)
1683       Выходит из ближайшего цикла или switch — break;
1684     Ветка EMaterialParameterType::SparseVolumeTexture
1684       Вызывает Instance->SetSparseVolumeTextureParameterValueEditorOnly(ParamInfo, Meta.Value.SparseVolumeTexture)
1684       Выходит из ближайшего цикла или switch — break;
1685     Ветка EMaterialParameterType::StaticSwitch
1685       Вызывает Instance->SetStaticSwitchParameterValueEditorOnly(ParamInfo, Meta.Value.AsStaticSwitch())
1685       Выходит из ближайшего цикла или switch — break;
1686     Ветка EMaterialParameterType::ParameterCollection
1686       Вызывает Instance->SetParameterCollectionParameterValueEditorOnly(ParamInfo, Meta.Value.ParameterCollection)
1686       Выходит из ближайшего цикла или switch — break;
1687     Ветка EMaterialParameterType::StaticComponentMask
1687       Вызывает Instance->SetStaticComponentMaskParameterValueEditorOnly(ParamInfo, Meta.Value.AsStaticComponentMask())
1687       Выходит из ближайшего цикла или switch — break;
1688     Ветка default
1689       Вызывает UE_LOGF(LogMaterialEditingLibrary, Warning, "SetMaterialInstanceParameterOverride: Unsupported parameter type for '%ls'.", *ParameterName.ToString())
1690       Возвращает false
1693 Иначе
1695   Объявляет — bool bRemoved = false;
1698   Объявляет — auto RemoveParameterByInfo = [&ParamInfo](auto& ParameterArray) -> bool { const int32 Index = ParameterArray.IndexOfByPredicate([&ParamInfo](const auto& Param) { return Param.ParameterInfo == ParamInfo; }); if (Index != INDEX_NONE) { ParameterArray.RemoveAt(Index); return true; } return false; };
1713   Объявляет — auto RemoveStaticParameter = [&ParamInfo](auto& StaticParameterArray) -> bool { for (auto& Param : StaticParameterArray) { if (Param.ParameterInfo == ParamInfo) { Param.bOverride = false; return true; } } return false; };
1726   Выбор ветви — switch (FoundType)
1728     Ветка EMaterialParameterType::Scalar
1728       Записывает в bRemoved значение RemoveParameterByInfo(Instance->ScalarParameterValues)
1728       Выходит из ближайшего цикла или switch — break;
1729     Ветка EMaterialParameterType::Vector
1729       Записывает в bRemoved значение RemoveParameterByInfo(Instance->VectorParameterValues)
1729       Выходит из ближайшего цикла или switch — break;
1730     Ветка EMaterialParameterType::DoubleVector
1730       Записывает в bRemoved значение RemoveParameterByInfo(Instance->DoubleVectorParameterValues)
1730       Выходит из ближайшего цикла или switch — break;
1731     Ветка EMaterialParameterType::Texture
1731       Записывает в bRemoved значение RemoveParameterByInfo(Instance->TextureParameterValues)
1731       Выходит из ближайшего цикла или switch — break;
1732     Ветка EMaterialParameterType::TextureCollection
1732       Записывает в bRemoved значение RemoveParameterByInfo(Instance->TextureCollectionParameterValues)
1732       Выходит из ближайшего цикла или switch — break;
1733     Ветка EMaterialParameterType::ParameterCollection
1733       Записывает в bRemoved значение RemoveParameterByInfo(Instance->ParameterCollectionParameterValues)
1733       Выходит из ближайшего цикла или switch — break;
1734     Ветка EMaterialParameterType::Font
1734       Записывает в bRemoved значение RemoveParameterByInfo(Instance->FontParameterValues)
1734       Выходит из ближайшего цикла или switch — break;
1735     Ветка EMaterialParameterType::RuntimeVirtualTexture
1735       Записывает в bRemoved значение RemoveParameterByInfo(Instance->RuntimeVirtualTextureParameterValues)
1735       Выходит из ближайшего цикла или switch — break;
1736     Ветка EMaterialParameterType::SparseVolumeTexture
1736       Записывает в bRemoved значение RemoveParameterByInfo(Instance->SparseVolumeTextureParameterValues)
1736       Выходит из ближайшего цикла или switch — break;
1737     Ветка EMaterialParameterType::StaticSwitch
1737       Записывает в bRemoved значение RemoveStaticParameter(Instance->StaticParametersRuntime.StaticSwitchParameters)
1737       Выходит из ближайшего цикла или switch — break;
1738     Ветка EMaterialParameterType::StaticComponentMask
1738       Записывает в bRemoved значение RemoveStaticParameter(Instance->GetEditorOnlyData()->StaticParameters.StaticComponentMaskParameters)
1738       Выходит из ближайшего цикла или switch — break;
1739     Ветка default
1740       Вызывает UE_LOGF(LogMaterialEditingLibrary, Warning, "SetMaterialInstanceParameterOverride: Unsupported parameter type for '%ls'.", *ParameterName.ToString())
1743   Если (!bRemoved)
1745     Возвращает false
1749 Вызывает UMaterialEditingLibrary::UpdateMaterialInstance(Instance)
1750 Если (FMaterialInstanceEditor* MaterialInstanceEditor = MaterialEditingLibraryImpl::FindMaterialInstanceEditorForAsset(Instance))
1753   Вызывает MaterialInstanceEditor->RebuildMaterialInstanceEditor()
1756 Возвращает true
```

<a id="sym-1057485"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830102

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1699 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830102(auto& ParameterArray)
```

Лямбда AST · строки 1699–1711

```
1698 Захват лямбды — [&ParamInfo]
1700 Объявляет — const int32 Index = ParameterArray.IndexOfByPredicate([&ParamInfo](const auto& Param) { return Param.ParameterInfo == ParamInfo; });
1705 Если (Index != INDEX_NONE)
1707   Вызывает ParameterArray.RemoveAt(Index)
1708   Возвращает true
1710 Возвращает false
```

<a id="sym-1057486"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830102::__anon6b103c830202

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1701 · function

```
UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830102::__anon6b103c830202(const auto& Param)
```

Лямбда AST · строки 1701–1703

```
1700 Захват лямбды — [&ParamInfo]
1702 Возвращает Param.ParameterInfo == ParamInfo
```

<a id="sym-1057487"></a>

## UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830302

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1714 · function

```
bool UMaterialEditingLibrary::SetMaterialInstanceParameterOverride::__anon6b103c830302(auto& StaticParameterArray)
```

Лямбда AST · строки 1714–1724

```
1713 Захват лямбды — [&ParamInfo]
1715 Перебор — for (auto& Param : StaticParameterArray)
1717   Если (Param.ParameterInfo == ParamInfo)
1719     Записывает в Param.bOverride значение false
1720     Возвращает true
1723 Возвращает false
```

<a id="sym-1057488"></a>

## UMaterialEditingLibrary::UpdateMaterialInstance

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1759 · function

```
void UMaterialEditingLibrary::UpdateMaterialInstance(UMaterialInstanceConstant * Instance)
```

AST · строки 1759–1777

```
1761 Если (Instance)
1763   Вызывает Instance->MarkPackageDirty()
1764   Вызывает Instance->PreEditChange(nullptr)
1765   Вызывает Instance->PostEditChange()
1767   Вызывает Instance->UpdateStaticPermutation()
1768   Вызывает Instance->UpdateParameterNames()
1771   Вызывает MaterialEditingLibraryImpl::NotifyMaterialEditorOfChange(Instance)
1774   Вызывает FEditorDelegates::RefreshEditor.Broadcast()
1775   Вызывает FEditorSupportDelegates::RedrawAllViewports.Broadcast()
```

<a id="sym-1057489"></a>

## UMaterialEditingLibrary::GetChildInstances

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1779 · function

```
void UMaterialEditingLibrary::GetChildInstances(UMaterialInterface * Parent,TArray<FAssetData> & ChildInstances)
```

AST · строки 1779–1792

```
1781 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1782 Объявляет — TArray<FAssetData> AssetList;
1783 Объявляет — TMultiMap<FName, FString> TagsAndValues;
1784 Объявляет — const FString ParentNameString = FAssetData(Parent).GetExportTextName();
1785 Вызывает TagsAndValues.Add(GET_MEMBER_NAME_CHECKED(UMaterialInstance, Parent), ParentNameString)
1786 Вызывает AssetRegistryModule.Get().GetAssetsByTagValues(TagsAndValues, AssetList)
1788 Перебор — for (const FAssetData& MatInstRef : AssetList)
1790   Вызывает ChildInstances.Add(MatInstRef)
```

<a id="sym-1057490"></a>

## UMaterialEditingLibrary::GetMaterialsReferencingFunction

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1794 · function

```
void UMaterialEditingLibrary::GetMaterialsReferencingFunction(UMaterialFunction * InFunction,TArray<FAssetData> & OutMaterials)
```

AST · строки 1794–1849

```
1796 Если (InFunction == nullptr)
1798   Завершает вызов без значения
1801 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1802 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1804 Объявляет — const FAssetData FunctionAssetData = AssetRegistry.GetAssetByObjectPath(InFunction->GetPathName());
1805 Если (!FunctionAssetData.IsValid())
1807   Завершает вызов без значения
1810 Объявляет — TArray<FName> Visited;
1811 Объявляет — TArray<FName> ToVisit;
1812 Вызывает ToVisit.Push(FunctionAssetData.PackageName)
1814 Цикл с условием — while (!ToVisit.IsEmpty())
1816   Объявляет — const FName FunctionPackageName = ToVisit.Pop(EAllowShrinking::No);
1818   Объявляет — TArray<FName> ReferencerPackageNames;
1819   Вызывает AssetRegistry.GetReferencers(FunctionPackageName, ReferencerPackageNames)
1821   Перебор — for (const FName& PackageName : ReferencerPackageNames)
1823     Если (Visited.Contains(PackageName))
1825       Переходит к следующей итерации — continue;
1827     Вызывает Visited.Add(PackageName)
1829     Объявляет — TArray<FAssetData> AssetDatas;
1830     Вызывает AssetRegistry.GetAssetsByPackageName(PackageName, AssetDatas, true)
1832     Перебор — for (FAssetData const& AssetData : AssetDatas)
1834       Если (!AssetData.IsValid())
1836         Переходит к следующей итерации — continue;
1838       Иначе
1838         Если (AssetData.IsInstanceOf(UMaterial::StaticClass()))
1840           Вызывает OutMaterials.Add(AssetData)
1842         Иначе
1842           Если (AssetData.IsInstanceOf(UMaterialFunction::StaticClass()))
1844             Вызывает ToVisit.Push(PackageName)
```

<a id="sym-1057491"></a>

## UMaterialEditingLibrary::GetScalarParameterNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1851 · function

```
void UMaterialEditingLibrary::GetScalarParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

AST · строки 1851–1865

```
1853 Вызывает ParameterNames.Empty()
1854 Если (Material)
1856   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1857   Объявляет — TArray<FGuid> MaterialGuids;
1858   Вызывает Material->GetAllScalarParameterInfo(MaterialInfo, MaterialGuids)
1860   Перебор — for (const FMaterialParameterInfo& Info : MaterialInfo)
1862     Вызывает ParameterNames.Add(Info.Name)
```

<a id="sym-1057492"></a>

## UMaterialEditingLibrary::GetVectorParameterNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1867 · function

```
void UMaterialEditingLibrary::GetVectorParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

AST · строки 1867–1881

```
1869 Вызывает ParameterNames.Empty()
1870 Если (Material)
1872   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1873   Объявляет — TArray<FGuid> MaterialGuids;
1874   Вызывает Material->GetAllVectorParameterInfo(MaterialInfo, MaterialGuids)
1876   Перебор — for (const FMaterialParameterInfo& Info : MaterialInfo)
1878     Вызывает ParameterNames.Add(Info.Name)
```

<a id="sym-1057493"></a>

## UMaterialEditingLibrary::GetTextureParameterNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1883 · function

```
void UMaterialEditingLibrary::GetTextureParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

AST · строки 1883–1897

```
1885 Вызывает ParameterNames.Empty()
1886 Если (Material)
1888   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1889   Объявляет — TArray<FGuid> MaterialGuids;
1890   Вызывает Material->GetAllTextureParameterInfo(MaterialInfo, MaterialGuids)
1892   Перебор — for (const FMaterialParameterInfo& Info : MaterialInfo)
1894     Вызывает ParameterNames.Add(Info.Name)
```

<a id="sym-1057494"></a>

## UMaterialEditingLibrary::GetStaticSwitchParameterNames

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1899 · function

```
void UMaterialEditingLibrary::GetStaticSwitchParameterNames(UMaterialInterface * Material,TArray<FName> & ParameterNames)
```

AST · строки 1899–1913

```
1901 Вызывает ParameterNames.Empty()
1902 Если (Material)
1904   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1905   Объявляет — TArray<FGuid> MaterialGuids;
1906   Вызывает Material->GetAllStaticSwitchParameterInfo(MaterialInfo, MaterialGuids)
1908   Перебор — for (const FMaterialParameterInfo& Info : MaterialInfo)
1910     Вызывает ParameterNames.Add(Info.Name)
```

<a id="sym-1057495"></a>

## GetParameterSource

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1915 · function

```
bool GetParameterSource(UMaterialInterface * Material,const TArray<FMaterialParameterInfo> & Info,const TArray<FGuid> & Guids,const FName & ParameterName,FSoftObjectPath & OutParameterSource)
```

AST · строки 1915–1933

```
1917 Объявляет — bool bResult = false;
1918 Цикл — for (int32 Index = 0; Index < Info.Num(); ++Index)
1920   Если (Info[Index].Name == ParameterName)
1922     Объявляет — UMaterial* BaseMaterial = Material->GetBaseMaterial();
1923     Объявляет — UMaterialExpression* Expression = BaseMaterial->FindExpressionByGUID<UMaterialExpression>(Guids[Index]);
1924     Если (Expression)
1926       Записывает в bResult значение true
1927       Записывает в OutParameterSource значение Expression->GetAssetOwner()
1929     Выходит из ближайшего цикла или switch — break;
1932 Возвращает bResult
```

<a id="sym-1057496"></a>

## UMaterialEditingLibrary::GetScalarParameterSource

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1935 · function

```
bool UMaterialEditingLibrary::GetScalarParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

AST · строки 1935–1945

```
1937 Если (Material)
1939   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1940   Объявляет — TArray<FGuid> MaterialGuids;
1941   Вызывает Material->GetAllScalarParameterInfo(MaterialInfo, MaterialGuids)
1942   Возвращает GetParameterSource(Material, MaterialInfo, MaterialGuids, ParameterName, ParameterSource)
1944 Возвращает false
```

<a id="sym-1057497"></a>

## UMaterialEditingLibrary::GetVectorParameterSource

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1947 · function

```
bool UMaterialEditingLibrary::GetVectorParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

AST · строки 1947–1957

```
1949 Если (Material)
1951   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1952   Объявляет — TArray<FGuid> MaterialGuids;
1953   Вызывает Material->GetAllVectorParameterInfo(MaterialInfo, MaterialGuids)
1954   Возвращает GetParameterSource(Material, MaterialInfo, MaterialGuids, ParameterName, ParameterSource)
1956 Возвращает false
```

<a id="sym-1057498"></a>

## UMaterialEditingLibrary::GetTextureParameterSource

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1959 · function

```
bool UMaterialEditingLibrary::GetTextureParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

AST · строки 1959–1969

```
1961 Если (Material)
1963   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
1964   Объявляет — TArray<FGuid> MaterialGuids;
1965   Вызывает Material->GetAllTextureParameterInfo(MaterialInfo, MaterialGuids)
1966   Возвращает GetParameterSource(Material, MaterialInfo, MaterialGuids, ParameterName, ParameterSource)
1968 Возвращает false
```

<a id="sym-1057499"></a>

## RenameInternal

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 1972 · function

```
bool RenameInternal(AssetType * Asset,const FName OldGroupName,const FName NewGroupName)
```

AST · строки 1972–2027

```
1974 Если (!Asset)
1976   Вызывает UE_LOGF(LogMaterialEditingLibrary, Warning, "Invalid asset")
1977   Возвращает false
1980 Если (Asset->HasAnyFlags(RF_ClassDefaultObject))
1982   Вызывает UE_LOGF(LogMaterialEditingLibrary, Warning, "Can't rename groups on a Class Default Object.")
1983   Возвращает false
1986 Если (OldGroupName == NewGroupName)
1988   Вызывает UE_LOGF(LogMaterialEditingLibrary, Log, "Old and new group names are identical: %ls. Nothing to do.", *NewGroupName.ToString())
1989   Возвращает false
1992 Объявляет — int NumModified = 0;
1993 Перебор — for (UMaterialExpression* Expression : Asset->GetExpressions())
1995   Если (!Expression)
1997     Переходит к следующей итерации — continue;
2002   Если (FProperty* Prop = Expression->GetClass()->FindPropertyByName(TEXT("Group")))
2004     Если (FNameProperty* NameProp = CastField<FNameProperty>(Prop))
2006       Объявляет — FName* CurrentGroupName = NameProp->ContainerPtrToValuePtr<FName>(Expression);
2007       Если (CurrentGroupName && *CurrentGroupName == OldGroupName)
2009         Записывает в *CurrentGroupName значение NewGroupName
2010         Вызывает UE_LOGF(LogMaterialEditingLibrary, Verbose, "Moved %ls to %ls.", *Expression->GetClass()->GetName(), *NewGroupName.ToString())
2011         Операция — NumModified++
2017 Если (NumModified > 0)
2019   Вызывает UE_LOGF(LogMaterialEditingLibrary, Log, "Moved %d parameters from %ls into group %ls", NumModified, *OldGroupName.ToString(), *NewGroupName.ToString())
2021 Иначе
2023   Вызывает UE_LOGF(LogMaterialEditingLibrary, Log, "No parameters found with the group name: %ls", *OldGroupName.ToString())
2026 Возвращает NumModified > 0
```

<a id="sym-1057500"></a>

## UMaterialEditingLibrary::RenameMaterialParameterGroup

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2029 · function

```
bool UMaterialEditingLibrary::RenameMaterialParameterGroup(UMaterial * Material,const FName OldGroupName,const FName NewGroupName)
```

AST · строки 2029–2038

```
2031 Если (RenameInternal(Material, OldGroupName, NewGroupName))
2033   Вызывает UMaterialEditingLibrary::RecompileMaterial(Material)
2034   Возвращает true
2037 Возвращает false
```

<a id="sym-1057501"></a>

## UMaterialEditingLibrary::RenameMaterialFunctionParameterGroup

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2040 · function

```
bool UMaterialEditingLibrary::RenameMaterialFunctionParameterGroup(UMaterialFunctionInterface * MaterialFunction,const FName OldGroupName,const FName NewGroupName)
```

AST · строки 2040–2049

```
2042 Если (RenameInternal(MaterialFunction, OldGroupName, NewGroupName))
2044   Вызывает UMaterialEditingLibrary::UpdateMaterialFunction(MaterialFunction, nullptr)
2045   Возвращает true
2048 Возвращает false
```

<a id="sym-1057502"></a>

## UMaterialEditingLibrary::GetStaticSwitchParameterSource

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2051 · function

```
bool UMaterialEditingLibrary::GetStaticSwitchParameterSource(UMaterialInterface * Material,const FName ParameterName,FSoftObjectPath & ParameterSource)
```

AST · строки 2051–2061

```
2053 Если (Material)
2055   Объявляет — TArray<FMaterialParameterInfo> MaterialInfo;
2056   Объявляет — TArray<FGuid> MaterialGuids;
2057   Вызывает Material->GetAllStaticSwitchParameterInfo(MaterialInfo, MaterialGuids)
2058   Возвращает GetParameterSource(Material, MaterialInfo, MaterialGuids, ParameterName, ParameterSource)
2060 Возвращает false
```

<a id="sym-1057503"></a>

## UMaterialEditingLibrary::GetNumShaderTypes

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2063 · function

```
int32 UMaterialEditingLibrary::GetNumShaderTypes(UMaterialInterface * Material)
```

AST · строки 2063–2066

```
2065 Возвращает UMaterialEditingLibrary::ListShaders(Material).Num()
```

<a id="sym-1057504"></a>

## UMaterialEditingLibrary::GetShaderInfoFromTypeInfo

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2068 · function

```
TArray<FDebugShaderInfo> UMaterialEditingLibrary::GetShaderInfoFromTypeInfo(const TArray<FDebugShaderTypeInfo> & InShaderTypeInfos)
```

AST · строки 2068–2101

```
2070 Объявляет — TArray<FDebugShaderInfo> OutShaderInfos;
2072 Перебор — for (FDebugShaderTypeInfo const& ShaderInfo : InShaderTypeInfos)
2074   Перебор — for (FShaderType* ShaderType : ShaderInfo.ShaderTypes)
2076     Если (ShaderType)
2078       Вызывает OutShaderInfos.Add({ ShaderInfo.VFType ? ShaderInfo.VFType->GetFName() : NAME_None, ShaderType->GetFName() })
2085   Перебор — for (FDebugShaderPipelineInfo const& PipelineInfo : ShaderInfo.Pipelines)
2087     Перебор — for (FShaderType* ShaderType : PipelineInfo.ShaderTypes)
2089       Если (ShaderType)
2091         Вызывает OutShaderInfos.Add({ ShaderInfo.VFType ? ShaderInfo.VFType->GetFName() : NAME_None, ShaderType->GetFName() })
2100 Возвращает OutShaderInfos
```

<a id="sym-1057505"></a>

## UMaterialEditingLibrary::ListShaders

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2103 · function

```
TArray<FDebugShaderInfo> UMaterialEditingLibrary::ListShaders(UMaterialInterface * Material)
```

AST · строки 2103–2114

```
2105 Если (!Material)
2107   Возвращает {}
2110 Объявляет — TArray<FDebugShaderTypeInfo> ValidationShaderTypeInfos = GetShadersUsingCompilationParameters_GameThread(Material);
2111 Объявляет — const TArray<FDebugShaderInfo> ValidationShaderDebugInfo = GetShaderInfoFromTypeInfo(ValidationShaderTypeInfos);
2113 Возвращает ValidationShaderDebugInfo
```

<a id="sym-1057506"></a>

## UMaterialEditingLibrary::GetStatistics

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2116 · function

```
FMaterialStatistics UMaterialEditingLibrary::GetStatistics(class UMaterialInterface * Material)
```

AST · строки 2116–2160

```
2118 Объявляет — FMaterialStatistics Result;
2120 Объявляет — FMaterialResource* Resource = Material ? Material->GetMaterialResource(GMaxRHIShaderPlatform) : nullptr;
2121 Если (Resource)
2123   Если (!Resource->IsGameThreadShaderMapComplete())
2125     Вызывает Resource->SubmitCompileJobs_GameThread(EShaderCompileJobPriority::High)
2127   Вызывает Resource->FinishCompilation()
2129   Объявляет — TArray<FMaterialStatsUtils::FShaderInstructionsInfo> InstructionInfos;
2130   Вызывает FMaterialStatsUtils::GetRepresentativeInstructionCounts(InstructionInfos, Resource)
2131   Перебор — for (const FMaterialStatsUtils::FShaderInstructionsInfo& Info : InstructionInfos)
2133     Объявляет — const int32 ShaderType = (int32)Info.ShaderType;
2134     Если (ShaderType >= (int32)ERepresentativeShader::FirstFragmentShader && ShaderType <= (int32)ERepresentativeShader::LastFragmentShader)
2136       Записывает в Result.NumPixelShaderInstructions значение FMath::Max(Result.NumPixelShaderInstructions, Info.InstructionCount)
2138     Иначе
2138       Если (ShaderType >= (int32)ERepresentativeShader::FirstVertexShader && ShaderType <= (int32)ERepresentativeShader::LastVertexShader)
2140         Записывает в Result.NumVertexShaderInstructions значение FMath::Max(Result.NumVertexShaderInstructions, Info.InstructionCount)
2144   Записывает в Result.NumSamplers значение Resource->GetSamplerUsage()
2146   Объявляет — uint32 NumVSTextureSamples = 0, NumPSTextureSamples = 0;
2147   Вызывает Resource->GetEstimatedNumTextureSamples(NumVSTextureSamples, NumPSTextureSamples)
2148   Записывает в Result.NumVertexTextureSamples значение (int32)NumVSTextureSamples
2149   Записывает в Result.NumPixelTextureSamples значение (int32)NumPSTextureSamples
2151   Записывает в Result.NumVirtualTextureSamples значение Resource->GetEstimatedNumVirtualTextureLookups()
2153   Объявляет — uint32 UVScalarsUsed, CustomInterpolatorScalarsUsed;
2154   Вызывает Resource->GetUserInterpolatorUsage(UVScalarsUsed, CustomInterpolatorScalarsUsed)
2155   Записывает в Result.NumUVScalars значение (int32)UVScalarsUsed
2156   Записывает в Result.NumInterpolatorScalars значение (int32)CustomInterpolatorScalarsUsed
2159 Возвращает Result
```

<a id="sym-1057507"></a>

## UMaterialEditingLibrary::GetNaniteOverrideMaterial

Source/Editor/MaterialEditor/Private/MaterialEditingLibrary.cpp, строка 2162 · function

```
UMaterialInterface * UMaterialEditingLibrary::GetNaniteOverrideMaterial(UMaterialInterface * Material)
```

Возвращает результат Material->GetNaniteOverride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2162–2165

```
2164 Возвращает Material->GetNaniteOverride()
```

<a id="sym-1057508"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 199 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMaterialEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1057509"></a>

## InvalidateSubstrateConversionVersion

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 218 · function

```
void InvalidateSubstrateConversionVersion(UMaterial * Material)
```

AST · строки 218–228

```
221 Если (Substrate::IsSubstrateEnabled())
223   Если (UMaterialEditorOnlyData* WritableEditorOnly = Material->GetEditorOnlyData())
225     Вызывает WritableEditorOnly->ResetSubstrateConversionVersion()
```

<a id="sym-1057510"></a>

## DuplicatePreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 231 · function

```
UMaterial * DuplicatePreviewMaterial(UMaterial * Source)
```

AST · строки 231–238

```
233 Объявляет — UMaterial* Preview = (UMaterial*)StaticDuplicateObject(Source, GetTransientPackage(), NAME_None, ~RF_Standalone, UPreviewMaterial::StaticClass());
234 Вызывает Preview->CancelOutstandingCompilation()
235 Записывает в Preview->bAllowDevelopmentShaderCompile значение CVarMaterialEdUseDevShaders.GetValueOnGameThread()
236 Записывает в Preview->bIsPreviewMaterial значение true
237 Возвращает Preview
```

<a id="sym-1057511"></a>

## CopyMaterialUsageFlags

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 241 · function

```
void CopyMaterialUsageFlags(const UMaterial * From,UMaterial * To)
```

AST · строки 241–249

```
243 Цикл — for (int32 Usage = 0; Usage < MATUSAGE_MAX; ++Usage)
245   Объявляет — const EMaterialUsage UsageEnum = (EMaterialUsage)Usage;
246   Вызывает To->SetUsageByFlag(UsageEnum, From->GetUsageByFlag(UsageEnum))
248 Записывает в To->bUsedAsSpecialEngineMaterial значение From->bUsedAsSpecialEngineMaterial
```

<a id="sym-1057512"></a>

## RestoreExpressionBackReferences

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 252 · function

```
void RestoreExpressionBackReferences(UMaterial * Material)
```

AST · строки 252–266

```
254 Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
256   Если (!MaterialExpression)
258     Переходит к следующей итерации — continue;
260   Записывает в MaterialExpression->Material значение Material
261   Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(MaterialExpression->GraphNode))
263     Записывает в GraphNode->MaterialExpression значение MaterialExpression
```

<a id="sym-1057513"></a>

## RebindExpressionsToMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 270 · function

```
void RebindExpressionsToMaterial(UMaterial * Material)
```

AST · строки 270–281

```
272 Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
274   Если (!Expression)
276     Переходит к следующей итерации — continue;
278   Записывает в Expression->Function значение nullptr
279   Записывает в Expression->Material значение Material
```

<a id="sym-1057514"></a>

## IsSubstrateAutoConvertedAndNotSaved

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 283 · function

```
bool IsSubstrateAutoConvertedAndNotSaved(const UMaterial * Material)
```

AST · строки 283–293

```
285 Если (Substrate::IsSubstrateEnabled())
287   Если (const UMaterialEditorOnlyData* EditorOnly = Material->GetEditorOnlyData())
289     Возвращает EditorOnly->IsSubstrateAutoConverted() && EditorOnly->bIsSubsutrateAutoConvertedAndNotSaved
292 Возвращает false
```

<a id="sym-1057515"></a>

## MarkSubstrateAutoConversionSaved

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 295 · function

```
bool MarkSubstrateAutoConversionSaved(UMaterial * Material)
```

AST · строки 295–308

```
297 Если (Substrate::IsSubstrateEnabled())
299   Если (UMaterialEditorOnlyData* EditorOnly = Material->GetEditorOnlyData())
301     Если (EditorOnly->IsSubstrateAutoConverted() && EditorOnly->bIsSubsutrateAutoConvertedAndNotSaved)
303       Записывает в EditorOnly->bIsSubsutrateAutoConvertedAndNotSaved значение false
307 Возвращает false
```

<a id="sym-1057516"></a>

## FMatExpressionPreview::FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 314 · function

```
FMatExpressionPreview::FMatExpressionPreview()
```

AST · строки 314–322

```
315 Инициализирует — : FEditorMaterialResourceBase() , FMaterialRenderProxy(TEXT("FMatExpressionPreview")) , UnrelatedNodesOpacity(1.0f)
320 Вызывает FMaterial::AddEditorLoadedMaterialResource(this)
321 Вызывает SetQualityLevelProperties(GMaxRHIShaderPlatform)
```

<a id="sym-1057517"></a>

## FMatExpressionPreview::FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 324 · function

```
FMatExpressionPreview::FMatExpressionPreview(UMaterialExpression * InExpression)
```

AST · строки 324–339

```
325 Инициализирует — : FEditorMaterialResourceBase() , FMaterialRenderProxy(GetPathNameSafe(InExpression->Material)) , UnrelatedNodesOpacity(1.0f) , Expression(InExpression)
330 Вызывает FMaterial::AddEditorLoadedMaterialResource(this)
331 Вызывает FPlatformMisc::CreateGuid(Id)
333 Вызывает check(InExpression->Material && InExpression->Material->GetExpressions().Contains(InExpression))
334 Вызывает SetQualityLevelProperties(GMaxRHIShaderPlatform)
336 Объявляет — UMaterial* BaseMaterial = InExpression->Material;
337 Записывает в ReferencedTextures значение InExpression->Material->GetDefaultTextures()
338 Записывает в ReferencedTextureCollections значение InExpression->Material->GetReferencedTextureCollections()
```

<a id="sym-1057518"></a>

## FMatExpressionPreview::~FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 341 · function

```
FMatExpressionPreview::~FMatExpressionPreview()
```

AST · строки 341–343

```
342 Пустое тело функции.
```

<a id="sym-1057519"></a>

## FMatExpressionPreview::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 345 · function

```
void FMatExpressionPreview::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 345–349

```
347 Вызывает Collector.AddReferencedObjects(ReferencedTextures)
348 Вызывает Collector.AddReferencedObjects(ReferencedTextureCollections)
```

<a id="sym-1057520"></a>

## FMatExpressionPreview::ShouldCache

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 351 · function

```
bool FMatExpressionPreview::ShouldCache(const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

AST · строки 351–386

```
353 Если (VertexFactoryType == FindVertexFactoryType(FName(TEXT("FLocalVertexFactory"), FNAME_Find)))
358   Если (IsMobilePlatform(GetShaderPlatform()))
360     Если (FCString::Stristr(ShaderType->GetName(), TEXT("BasePassForForwardShadingVSFNoLightMapPolicy")) || FCString::Stristr(ShaderType->GetName(), TEXT("BasePassForForwardShadingPSFNoLightMapPolicy")))
363       Возвращает true
366   Иначе
368     Если (FCString::Stristr(ShaderType->GetName(), TEXT("BasePassVSFNoLightMapPolicy")) || FCString::Stristr(ShaderType->GetName(), TEXT("BasePassHSFNoLightMapPolicy")) || FCString::Stristr(ShaderType->GetName(), TEXT("BasePassDSFNoLightMapPolicy")))
372       Возвращает true
374     Иначе
374       Если (FCString::Stristr(ShaderType->GetName(), TEXT("BasePassPSFNoLightMapPolicy")))
376         Возвращает true
378       Иначе
378         Если (FCString::Stristr(ShaderType->GetName(), TEXT("Simple")))
380           Возвращает true
385 Возвращает false
```

<a id="sym-1057521"></a>

## FMatExpressionPreview::CompilePropertyAndSetMaterialProperty

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 388 · function

```
int32 FMatExpressionPreview::CompilePropertyAndSetMaterialProperty(EMaterialProperty Property,FMaterialCompiler * Compiler,EShaderFrequency OverrideShaderFrequency,bool bUsePreviousFrameTime) const
```

AST · строки 388–456

```
391 Если (Compiler->ShouldStopTranslating())
393   Возвращает INDEX_NONE
397 Вызывает Compiler->SetMaterialProperty(Property, OverrideShaderFrequency, bUsePreviousFrameTime)
399 Если (Substrate::IsSubstrateEnabled())
402   Вызывает Compiler->SetSubstrateMaterialExportType(SME_MaterialPreview, ESubstrateMaterialExportContext::SMEC_Opaque, 0)
405 Объявляет — int32 Ret = INDEX_NONE;
407 Если ( Property == MP_EmissiveColor && Expression.IsValid())
410   Объявляет — const int32 OutputIndex = 0;
411   Объявляет — int32 PreviewCodeChunk = INDEX_NONE;
412   Записывает в PreviewCodeChunk значение Expression->CompilePreview(Compiler, OutputIndex)
414   Если (PreviewCodeChunk != INDEX_NONE)
416     Объявляет — const EMaterialValueType CompiledType = Compiler->GetType(PreviewCodeChunk);
417     Записывает в CompiledPreviewNumChannels значение static_cast<int32>(GetNumComponents(MakeNonLWCType(CompiledType)))
419   Иначе
421     Записывает в CompiledPreviewNumChannels значение 0
425   Записывает в Ret значение Compiler->Power(Compiler->Max(PreviewCodeChunk, Compiler->Constant(0)), Compiler->Constant(1.f / 2.2f))
427 Иначе
427   Если (Property == MP_WorldPositionOffset || Property == MP_Displacement)
430     Записывает в Ret значение Compiler->Constant(0.0f)
432   Иначе
432     Если (Property >= MP_CustomizedUVs0 && Property <= MP_CustomizedUVs7)
434       Объявляет — const int32 TextureCoordinateIndex = Property - MP_CustomizedUVs0;
435       Записывает в Ret значение Compiler->TextureCoordinate(TextureCoordinateIndex, false, false)
437     Иначе
437       Если (Property == MP_ShadingModel)
439         Объявляет — FMaterialShadingModelField ShadingModels = Compiler->GetMaterialShadingModels();
440         Записывает в Ret значение Compiler->ShadingModel(ShadingModels.GetFirstShadingModel())
442       Иначе
442         Если (Property == MP_FrontMaterial)
447           Возвращает Compiler->SubstrateCreateAndRegisterNullMaterial()
449         Иначе
451           Записывает в Ret значение Compiler->Constant(1.0f)
455 Возвращает Compiler->ForceCast(Ret, FMaterialAttributeDefinitionMap::GetValueType(Property), MFCF_ExactMatch)
```

<a id="sym-1057522"></a>

## FMatExpressionPreview::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 458 · function

```
UMaterialInterface * FMatExpressionPreview::GetMaterialInterface() const
```

AST · строки 458–474

```
460 Если (Expression.IsValid())
462   Объявляет — UMaterial* ExprMat = Expression->Material;
463   Если (ExprMat)
465     Объявляет — FMaterialRenderProxy* MatProxy = ExprMat->GetRenderProxy();
466     Если (MatProxy)
468       Возвращает MatProxy->GetMaterialInterface()
473 Возвращает nullptr
```

<a id="sym-1057523"></a>

## FMatExpressionPreview::NotifyCompilationFinished

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 476 · function

```
void FMatExpressionPreview::NotifyCompilationFinished()
```

AST · строки 476–483

```
478 Если (Expression.IsValid() && Expression->GraphNode)
480   Записывает в CastChecked<UMaterialGraphNode>(Expression->GraphNode)->bPreviewNeedsUpdate значение true
482 Вызывает FMaterialRenderProxy::CacheUniformExpressions_GameThread(true)
```

<a id="sym-1057524"></a>

## FMatExpressionPreview::IsUsingNewHLSLGenerator

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 485 · function

```
bool FMatExpressionPreview::IsUsingNewHLSLGenerator() const
```

AST · строки 485–492

```
487 Если (Expression.IsValid() && Expression->Material)
489   Возвращает Expression->Material->IsUsingNewHLSLGenerator()
491 Возвращает false
```

<a id="sym-1057525"></a>

## FMatExpressionPreview::CheckInValidStateForCompilation

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 494 · function

```
bool FMatExpressionPreview::CheckInValidStateForCompilation(FMaterialCompiler * Compiler) const
```

AST · строки 494–497

```
496 Возвращает Expression.IsValid() && Expression->Material && Expression->Material->CheckInValidStateForCompilation(Compiler)
```

<a id="sym-1057526"></a>

## FMaterialEditor::RegisterToolbarTab

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 503 · function

```
void FMaterialEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 503–568

```
505 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
507 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_MaterialEditor", "Material Editor"))
508 Объявляет — auto WorkspaceMenuCategoryRef = WorkspaceMenuCategory.ToSharedRef();
510 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::PreviewTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_Preview) ) .SetDisplayName( LOCTEXT("ViewportTab", "Viewport") ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Viewports"))
515 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::PropertiesTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_MaterialProperties) ) .SetDisplayName( LOCTEXT("DetailsTab", "Details") ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
520 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::PaletteTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_Palette) ) .SetDisplayName( LOCTEXT("PaletteTab", "Palette") ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
525 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::NamedReroutesTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_NamedReroutes)) .SetDisplayName(LOCTEXT("NamedReroutesTab", "Named Reroutes")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
530 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::FindTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_Find)) .SetDisplayName(LOCTEXT("FindTab", "Find Results")) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults"))
535 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::PreviewSettingsTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_PreviewSettings)) .SetDisplayName( LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings") ) .SetGroup( WorkspaceMenuCategoryRef ) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
540 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::ParameterDefaultsTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_ParameterDefaults)) .SetDisplayName(LOCTEXT("ParametersTab", "Parameters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
545 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::CustomPrimitiveTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_CustomPrimitiveData)) .SetDisplayName(LOCTEXT("CustomPrimitiveTab", "Custom Primitive Data")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
550 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::LayerPropertiesTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_LayerProperties)) .SetDisplayName(LOCTEXT("LayerPropertiesTab", "Layer Parameters")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Layers"))
555 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::SubstrateTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_Substrate)) .SetDisplayName(LOCTEXT("SubstrateTab", "Substrate")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.Palette"))
560 Вызывает InTabManager->RegisterTabSpawner(FMaterialEditorTabs::MaterialOverviewTabId, FOnSpawnTab::CreateSP(this, &FMaterialEditor::SpawnTab_MaterialExpressionsOverview)) .SetDisplayName(LOCTEXT("MaterialOverviewTab", "Overview")) .SetGroup(WorkspaceMenuCategoryRef) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
565 Вызывает MaterialStatsManager->RegisterTabs()
567 Вызывает OnRegisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1057527"></a>

## FMaterialEditor::RegisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 570 · function

```
void FMaterialEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 570–574

```
572 Вызывает DocumentManager->SetTabManager(InTabManager)
573 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
```

<a id="sym-1057528"></a>

## FMaterialEditor::UnregisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 576 · function

```
void FMaterialEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 576–595

```
578 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
580 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::PreviewTabId)
581 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::PropertiesTabId)
582 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::PaletteTabId)
583 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::NamedReroutesTabId)
584 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::FindTabId)
585 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::PreviewSettingsTabId)
586 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::ParameterDefaultsTabId)
587 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::CustomPrimitiveTabId)
588 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::LayerPropertiesTabId)
589 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::SubstrateTabId)
590 Вызывает InTabManager->UnregisterTabSpawner(FMaterialEditorTabs::MaterialOverviewTabId)
592 Вызывает MaterialStatsManager->UnregisterTabs()
594 Вызывает OnUnregisterTabSpawners().Broadcast(InTabManager)
```

<a id="sym-1057529"></a>

## FMaterialEditor::InitEditorForMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 597 · function

```
void FMaterialEditor::InitEditorForMaterial(UMaterial * InMaterial)
```

AST · строки 597–614

```
599 Вызывает check(InMaterial)
601 Записывает в OriginalMaterial значение InMaterial
602 Записывает в MaterialFunction значение NULL
603 Записывает в OriginalMaterialObject значение InMaterial
605 Записывает в ExpressionPreviewMaterial значение NULL
607 Записывает в Material значение DuplicatePreviewMaterial(OriginalMaterial)
610 Вызывает check(Material->GetExpressions().Find(nullptr) == INDEX_NONE)
612 Объявляет — TArray<FString> Groups;
613 Вызывает UpdateAndGetMaterialExpressionGroups(&Groups)
```

<a id="sym-1057530"></a>

## FMaterialEditor::InitEditorForMaterialFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 616 · function

```
void FMaterialEditor::InitEditorForMaterialFunction(UMaterialFunction * InMaterialFunction)
```

AST · строки 616–645

```
618 Вызывает check(InMaterialFunction)
620 Записывает в Material значение NULL
621 Записывает в MaterialFunction значение InMaterialFunction
622 Записывает в OriginalMaterialObject значение InMaterialFunction
624 Записывает в ExpressionPreviewMaterial значение NULL
627 Записывает в Material значение NewObject<UMaterial>(GetTransientPackage(), NAME_None, RF_Transactional)
629 Объявляет — FArchiveUObject DummyArchive;
631 Вызывает Material->Serialize(DummyArchive)
633 Вызывает Material->SetShadingModel(MSM_Unlit)
634 Записывает в Material->MaterialDomain значение InMaterialFunction->PreviewMaterialDomain
638 Записывает в MaterialFunction значение (UMaterialFunction*)StaticDuplicateObject(InMaterialFunction, GetTransientPackage(), NAME_None, ~RF_Standalone, UMaterialFunction::StaticClass())
639 Записывает в MaterialFunction->ParentFunction значение InMaterialFunction
641 Записывает в OriginalMaterial значение Material
643 Объявляет — TArray<FString> Groups;
644 Вызывает UpdateAndGetMaterialExpressionGroups(&Groups)
```

<a id="sym-1057531"></a>

## FMaterialEditor::InitMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 647 · function

```
void FMaterialEditor::InitMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

AST · строки 647–943

```
649 Записывает в EditorOptions значение NULL
650 Записывает в bMaterialDirty значение false
651 Записывает в bStatsFromPreviewMaterial значение false
654 Вызывает Material->SetFlags(RF_Transactional)
656 Вызывает GEditor->RegisterForUndo(this)
658 Записывает в MaterialStatsManager значение FMaterialStatsUtils::CreateMaterialStats(this, true, GetDefault<UMaterialEditorSettings>()->bAllowIgnoringCompilationErrors)
659 Вызывает MaterialStatsManager->SetMaterialsDisplayNames({OriginalMaterial->GetName()})
660 Вызывает MaterialStatsManager->GetOldStatsListing()->OnMessageTokenClicked().AddSP(this, &FMaterialEditor::OnMessageLogLinkActivated)
662 Если (!Material->MaterialGraph)
664   Записывает в Material->MaterialGraph значение CastChecked<UMaterialGraph>(FBlueprintEditorUtils::CreateNewGraph(Material, NAME_None, UMaterialGraph::StaticClass(), UMaterialGraphSchema::StaticClass()))
666 Записывает в Material->MaterialGraph->Material значение Material
667 Записывает в Material->MaterialGraph->MaterialFunction значение MaterialFunction
668 Вызывает Material->MaterialGraph->RealtimeDelegate.BindSP(this, &FMaterialEditor::IsToggleRealTimeExpressionsChecked)
669 Вызывает Material->MaterialGraph->MaterialDirtyDelegate.BindSP(this, &FMaterialEditor::SetMaterialDirty)
670 Вызывает Material->MaterialGraph->ToggleCollapsedDelegate.BindSP(this, &FMaterialEditor::ToggleCollapsed)
672 Вызывает CopyMaterialUsageFlags(OriginalMaterial, Material)
674 Записывает в NodeQualityLevel значение EMaterialQualityLevel::Num
675 Записывает в NodeFeatureLevel значение ERHIFeatureLevel::Num
676 Записывает в bPreviewStaticSwitches значение false
677 Записывает в bPreviewFeaturesChanged значение true
680 Вызывает FGraphEditorCommands::Register()
681 Вызывает FMaterialEditorCommands::Register()
682 Вызывает FMaterialEditorSpawnNodeCommands::Register()
684 Вызывает FEditorSupportDelegates::MaterialUsageFlagsChanged.AddRaw(this, &FMaterialEditor::OnMaterialUsageFlagsChanged)
685 Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.AddRaw(this, &FMaterialEditor::OnNumericParameterDefaultChanged)
687 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
689 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP( this, &FMaterialEditor::RenameAssetFromRegistry )
691 Вызывает CreateInternalWidgets()
694 Вызывает SetPreviewMaterial(Material)
695 Записывает в Material->bIsPreviewMaterial значение true
696 Вызывает FMaterialEditorUtilities::InitExpressions(Material)
698 Вызывает UpdatePreviewViewportsVisibility()
700 Вызывает BindCommands()
701 Вызывает RegisterToolBar()
703 Объявляет — TSharedPtr<FMaterialEditor> ThisPtr(SharedThis(this));
704 Вызывает DocumentManager->Initialize(ThisPtr)
708 Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShareable(new FMaterialGraphEditorSummoner(ThisPtr, FMaterialGraphEditorSummoner::FOnCreateGraphEditorWidget::CreateSP(this, &FMaterialEditor::CreateGraphEditorWidget) ));
713 Записывает в GraphEditorTabFactoryPtr значение GraphEditorFactory
714 Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
717 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
718 Объявляет — const bool bCreateDefaultToolbar = true;
721 Объявляет — const TSharedRef<FTabManager::FLayout> DummyLayout = FTabManager::NewLayout("NullLayout")->AddArea(FTabManager::NewPrimaryArea());
722 Объявляет — TArray< UObject* > ObjectsToEdit;
723 Вызывает ObjectsToEdit.Add(ObjectToEdit)
724 Вызывает ObjectsToEdit.Add(Material)
725 Вызывает ObjectsToEdit.Add(MaterialEditorInstance)
726 Вызывает InitAssetEditor( Mode, InitToolkitHost, MaterialEditorAppIdentifier, DummyLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit, false )
727 Вызывает AddMenuExtender(GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
729 Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
730 Вызывает AddMenuExtender(MaterialEditorModule->GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
732 Вызывает ExtendToolbar()
733 Вызывает RegenerateMenusAndToolbars()
736 Вызывает AddApplicationMode( FMaterialEditorApplicationModes::StandardMaterialEditorMode, MakeShareable(new FMaterialEditorApplicationMode(SharedThis(this))))
739 Вызывает SetCurrentMode(FMaterialEditorApplicationModes::StandardMaterialEditorMode)
753 Вызывает LoadEditorSettings()
756 Если (MaterialFunction)
759   Вызывает MaterialFunction->SetFlags(RF_Transactional)
761   Записывает в MaterialFunction->MaterialGraph значение Material->MaterialGraph
762   Записывает в MaterialFunction->EditorMaterial значение Material
764   Вызывает Material->AssignExpressionCollection(MaterialFunction->GetExpressionCollection())
765   Записывает в Material->bEnableNewHLSLGenerator значение MaterialFunction->IsUsingNewHLSLGenerator()
768   Вызывает check(Material->GetExpressions().Find(nullptr) == INDEX_NONE)
770   Если (Material->GetExpressions().Num() == 0)
773     Если (FocusedGraphEdPtr.IsValid())
775       Вызывает check(!bMaterialDirty)
776       Объявляет — FVector2D OutputPlacement = FVector2D(200, 300);
777       Если (GetDefault<UEditorExperimentalSettings>()->bExampleLayersAndBlends)
779         Выбор ветви — switch (MaterialFunction->GetMaterialFunctionUsage())
781           Ветка (EMaterialFunctionUsage::MaterialLayer)
783             Записывает в OutputPlacement значение FVector2D(300, 269)
784             Выходит из ближайшего цикла или switch — break;
786           Ветка (EMaterialFunctionUsage::MaterialLayerBlend)
788             Записывает в OutputPlacement значение FVector2D(275, 269)
789             Выходит из ближайшего цикла или switch — break;
791           Ветка default
792             Выходит из ближайшего цикла или switch — break;
795       Объявляет — UMaterialExpression* Expression;
796       Если (MaterialFunction->GetMaterialFunctionUsage() == EMaterialFunctionUsage::Default)
798         Записывает в Expression значение CreateNewMaterialExpression(UMaterialExpressionFunctionOutput::StaticClass(), OutputPlacement, false, true)
799         Вызывает SetPreviewExpression(Expression)
801         Записывает в bMaterialDirty значение false
803       Иначе
805         Записывает в Expression значение CreateNewMaterialExpression(UMaterialExpressionMaterialLayerOutput::StaticClass(), OutputPlacement, false, true)
806         Записывает в Expression->bCollapsed значение true
807         Вызывает SetPreviewExpression(Expression)
809         Записывает в bMaterialDirty значение false
812       Если (MaterialFunction->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayer)
814         Объявляет — UMaterialExpression* Input = CreateNewMaterialExpression(UMaterialExpressionFunctionInput::StaticClass(), FVector2D(-350, 300), false, true);
815         Если (Input)
817           Объявляет — UMaterialExpressionFunctionInput* BaseAttributesInput = Cast<UMaterialExpressionFunctionInput>(Input);
818           Записывает в BaseAttributesInput->InputType значение FunctionInput_MaterialAttributes
819           Записывает в BaseAttributesInput->InputName значение TEXT("Material Attributes")
820           Записывает в BaseAttributesInput->bUsePreviewValueAsDefault значение true
823         Если (GetDefault<UEditorExperimentalSettings>()->bExampleLayersAndBlends)
825           Объявляет — UMaterialExpression* SetMaterialAttributes = CreateNewMaterialExpression(UMaterialExpressionSetMaterialAttributes::StaticClass(), FVector2D(40, 300), false, true);
826           Если (Input && SetMaterialAttributes)
828             Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(Input, FString(), SetMaterialAttributes, FString())
829             Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(SetMaterialAttributes, FString(), Expression, FString())
830             Записывает в bMaterialDirty значение true
834       Иначе
834         Если (MaterialFunction->GetMaterialFunctionUsage() == EMaterialFunctionUsage::MaterialLayerBlend)
837           Объявляет — UMaterialExpression* InputTop = CreateNewMaterialExpression(UMaterialExpressionFunctionInput::StaticClass(), FVector2D(-300, 400), false, true);
838           Если (InputTop)
840             Объявляет — UMaterialExpressionFunctionInput* BaseAttributesInput = Cast<UMaterialExpressionFunctionInput>(InputTop);
841             Записывает в BaseAttributesInput->InputType значение FunctionInput_MaterialAttributes
842             Записывает в BaseAttributesInput->InputName значение TopMaterialBlendInputName
843             Записывает в BaseAttributesInput->bUsePreviewValueAsDefault значение true
844             Записывает в BaseAttributesInput->BlendInputRelevance значение EBlendInputRelevance::Top
847           Объявляет — UMaterialExpression* InputBottom = CreateNewMaterialExpression(UMaterialExpressionFunctionInput::StaticClass(), FVector2D(-300, 200), false, true);
848           Если (InputBottom)
850             Объявляет — UMaterialExpressionFunctionInput* BaseAttributesInput = Cast<UMaterialExpressionFunctionInput>(InputBottom);
851             Записывает в BaseAttributesInput->InputType значение FunctionInput_MaterialAttributes
852             Записывает в BaseAttributesInput->InputName значение BottomMaterialBlendInputName
853             Записывает в BaseAttributesInput->bUsePreviewValueAsDefault значение true
854             Записывает в BaseAttributesInput->BlendInputRelevance значение EBlendInputRelevance::Bottom
856           Если (GetDefault<UEditorExperimentalSettings>()->bExampleLayersAndBlends)
858             Объявляет — UMaterialExpression* BlendMaterialAttributes = CreateNewMaterialExpression(UMaterialExpressionBlendMaterialAttributes::StaticClass(), FVector2D(40, 300), false, true);
859             Если (InputTop && InputBottom && BlendMaterialAttributes)
861               Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(InputBottom, FString(), BlendMaterialAttributes, FString(TEXT("A")))
862               Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(InputTop, FString(), BlendMaterialAttributes, FString(TEXT("B")))
863               Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(BlendMaterialAttributes, FString(), Expression, FString())
864               Записывает в bMaterialDirty значение true
870   Иначе
872     Объявляет — bool bSetPreviewExpression = false;
873     Объявляет — UMaterialExpressionFunctionOutput* FirstOutput = NULL;
874     Цикл — for (int32 ExpressionIndex = Material->GetExpressions().Num() - 1; ExpressionIndex >= 0; ExpressionIndex--)
876       Объявляет — UMaterialExpression* Expression = Material->GetExpressions()[ExpressionIndex];
879       Записывает в Expression->Function значение NULL
880       Записывает в Expression->Material значение Material
882       Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
883       Если (FunctionOutput)
885         Записывает в FirstOutput значение FunctionOutput
886         Если (FunctionOutput->bLastPreviewed)
888           Записывает в bSetPreviewExpression значение true
891           Вызывает SetPreviewExpression(FunctionOutput)
896     Если (!bSetPreviewExpression && FirstOutput)
898       Вызывает SetPreviewExpression(FirstOutput)
904 Если (OriginalMaterial != nullptr)
906   Записывает в Material->MaterialGraph->OriginalMaterialFullName значение OriginalMaterial->GetName()
908 Вызывает Material->MaterialGraph->RebuildGraph()
909 Вызывает RecenterEditor()
912 Вызывает UpdatePreviewMaterial(true)
913 Вызывает RegenerateCodeView(true)
915 Вызывает ForceRefreshExpressionPreviews()
916 Если (Generator.IsValid() && MaterialEditorInstance)
918   Вызывает UpdateGenerator()
922 Записывает в OnWorldCleanupDelegateHandle значение FWorldDelegates::OnWorldCleanup.AddSP(this, &FMaterialEditor::OnWorldCleanup)
923 Записывает в OnPostWorldCleanupDelegateHandle значение FWorldDelegates::OnPostWorldCleanup.AddSP(this, &FMaterialEditor::OnPostWorldCleanup)
925 Если (OriginalMaterial->bUsedAsSpecialEngineMaterial)
927   Объявляет — FSuppressableWarningDialog::FSetupInfo Info( NSLOCTEXT("UnrealEd", "Warning_EditingDefaultMaterial", "Editing this Default Material is an advanced workflow.\nDefault Materials must be available as a code fallback at all times, compilation errors are not handled gracefully.  Save your work."), NSLOCTEXT("UnrealEd", "Warning_EditingDefaultMaterial_Title", "Warning: Editing Default Material" ), "Warning_EditingDefaultMaterial");
930   Записывает в Info.ConfirmText значение NSLOCTEXT("ModalDialogs", "EditingDefaultMaterialOk", "Ok")
932   Объявляет — FSuppressableWarningDialog EditingDefaultMaterial( Info );
933   Вызывает EditingDefaultMaterial.ShowModal()
936 Если (GetDefault<UEditorExperimentalSettings>()->bExampleLayersAndBlends && bMaterialDirty)
938   Вызывает SaveAsset_Execute()
942 Вызывает NotifyUserSceneTextureLoadOrUnload()
```

<a id="sym-1057532"></a>

## FMaterialEditor::UpdateGenerator

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 945 · function

```
void FMaterialEditor::UpdateGenerator()
```

AST · строки 945–959

```
947 Если (MaterialEditorInstance && Generator.IsValid())
949   Вызывает MaterialEditorInstance->RegenerateArrays()
950   Объявляет — TArray<UObject*> Objects;
951   Вызывает Objects.Add(MaterialEditorInstance)
952   Вызывает Generator->SetObjects(Objects)
954   Если (MaterialLayersFunctionsInstance.IsValid())
956     Вызывает MaterialLayersFunctionsInstance->SetEditorInstance(MaterialEditorInstance)
```

<a id="sym-1057533"></a>

## FMaterialEditor::NavigateTab

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 961 · function

```
void FMaterialEditor::NavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

Передаёт управление OpenDocument с аргументами nullptr, InCause. Сам вызов записан как отдельная инструкция.

AST · строки 961–964

```
963 Вызывает OpenDocument(nullptr, InCause)
```

<a id="sym-1057534"></a>

## FMaterialEditor::FMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 966 · function

```
FMaterialEditor::FMaterialEditor()
```

AST · строки 966–994

```
967 Инициализирует — : bMaterialDirty(false) , bStatsFromPreviewMaterial(false) , Material(nullptr) , OriginalMaterial(nullptr) , ExpressionPreviewMaterial(nullptr) , EmptyMaterial(nullptr) , PreviewExpression(nullptr) , MaterialFunction(nullptr) , OriginalMaterialObject(nullptr) , EditorOptions(nullptr) , ScopedTransaction(nullptr) , bAlwaysRefreshAllPreviews(false) , bHideUnusedConnectors(false) , bLivePreview(true) , bIsRealtime(false) , bShowBuiltinStats(false) , bHideUnrelatedNodes(false) , bLockNodeFadeState(false) , bFocusWholeChain(false) , bSelectFocusedNodes(false) , bFocusSelectionInProgress(false) , bSelectRegularNode(false) , MenuExtensibilityManager(new FExtensibilityManager) , ToolBarExtensibilityManager(new FExtensibilityManager) , MaterialEditorInstance(nullptr)
993 Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
```

<a id="sym-1057535"></a>

## FMaterialEditor::~FMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 996 · function

```
FMaterialEditor::~FMaterialEditor()
```

AST · строки 996–1055

```
998 Записывает в bDestructing значение true
1000 Если (Material != nullptr)
1002   Вызывает Material->SetMarkTextureAsEditorStreamingPool(false)
1005 Если (OnWorldCleanupDelegateHandle.IsValid())
1007   Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupDelegateHandle)
1008   Вызывает OnWorldCleanupDelegateHandle.Reset()
1011 Если (OnPostWorldCleanupDelegateHandle.IsValid())
1013   Вызывает FWorldDelegates::OnPostWorldCleanup.Remove(OnPostWorldCleanupDelegateHandle)
1014   Вызывает OnPostWorldCleanupDelegateHandle.Reset()
1018 Вызывает NotifyUserSceneTextureLoadOrUnload()
1021 Вызывает OnMaterialEditorClosed().Broadcast()
1023 Перебор — for (const auto& It : OverriddenNumericParametersToRevert)
1025   Вызывает ClearNumericParameterDefaultOnDependentMaterials(It.Key, It.Value)
1028 Если (OnGraphChangedDelegateHandle.IsValid() && Material && Material->MaterialGraph)
1030   Вызывает Material->MaterialGraph->RemoveOnGraphChangedHandler(OnGraphChangedDelegateHandle)
1031   Вызывает OnGraphChangedDelegateHandle.Reset()
1035 Вызывает FEditorSupportDelegates::MaterialUsageFlagsChanged.RemoveAll(this)
1036 Вызывает FEditorSupportDelegates::NumericParameterDefaultChanged.RemoveAll(this)
1039 Записывает в ExpressionPreviewMaterial значение NULL
1042 Вызывает SaveEditorSettings()
1044 Вызывает MaterialDetailsView.Reset()
1047 Вызывает FMaterial::DeferredDeleteArray(ExpressionPreviews)
1050 Вызывает check( !ScopedTransaction )
1052 Вызывает GEditor->UnregisterForUndo( this )
1054 Записывает в MaterialEditorInstance значение NULL
```

<a id="sym-1057536"></a>

## FMaterialEditor::UpdateAndGetMaterialExpressionGroups

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1057 · function

```
void FMaterialEditor::UpdateAndGetMaterialExpressionGroups(TArray<FString> * OutGroups)
```

AST · строки 1057–1070

```
1059 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
1060 Если (!EditorOnlyData)
1062   Завершает вызов без значения
1065 Вызывает UpdateMaterialExpressionGroups()
1066 Перебор — for (const FParameterGroupData& GroupData : EditorOnlyData->ParameterGroupData)
1068   Вызывает OutGroups->Add(GroupData.GroupName)
```

<a id="sym-1057537"></a>

## FMaterialEditor::UpdateMaterialExpressionGroups

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1072 · function

```
void FMaterialEditor::UpdateMaterialExpressionGroups()
```

AST с фрагментами · строки 1072–1133

```
1074 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FMaterialInstanceEditor::UpdateMaterialExpressionGroups)
1076 Объявляет — UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
1077 Если (!EditorOnlyData)
1079   Завершает вызов без значения
1082 Объявляет — TArray<UMaterialExpression*> ExpressionsToParse = TArray<UMaterialExpression*>(Material->GetExpressions());
1084 Если (CVarMaterialEdGroupSortIncludeFunctions.GetValueOnGameThread())
1086   Объявляет — TSet<UMaterialExpression*> FunctionsExpressions;
1088   Перебор — for (const UMaterialExpression* MaterialExpression : Material->GetExpressions())
1090     Если (const UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(MaterialExpression))
1092       Если (FunctionCall->MaterialFunction)
1094         Объявляет — TArray<UMaterialExpression*> FunctionExpressions;
1095         Вызывает FunctionCall->MaterialFunction->GetAllExpressionsOfType<UMaterialExpression>(FunctionExpressions)
1096         Вызывает FunctionsExpressions.Append(FunctionExpressions)
1101   Вызывает ExpressionsToParse.Append(FunctionsExpressions.Array())
1104 Объявляет — TSet<FParameterGroupData> UpdatedGroups;
1105 Перебор — for (const UMaterialExpression* MaterialExpression : ExpressionsToParse)
1107   Объявляет — FMaterialParameterMetadata ParameterMeta;
1108   Если (MaterialExpression->GetParameterValue(ParameterMeta))
1110     Если (ParameterMeta.Group.IsNone())
1112       Переходит к следующей итерации — continue;
1115     Объявляет — const FString GroupName = ParameterMeta.Group.ToString();
1117     Если (const FParameterGroupData* GroupData = Material->GetSortingGroup(GroupName))
1119       Вызывает UpdatedGroups.Add(*GroupData)
1121     Иначе
1123       Вызывает UpdatedGroups.Add(FParameterGroupData(GroupName, 0))
1128 Объявляет — TArray<FParameterGroupData> UpdatedGroupsArray = UpdatedGroups.Array();
1129 Вызывает UpdatedGroupsArray.Sort()
1132 Записывает в EditorOnlyData->ParameterGroupData значение UpdatedGroupsArray
```

<a id="sym-1057538"></a>

## FMaterialEditor::UpdatePreviewViewportsVisibility

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1135 · function

```
void FMaterialEditor::UpdatePreviewViewportsVisibility()
```

AST · строки 1135–1147

```
1137 Если ( Material->IsUIMaterial() )
1139   Вызывает PreviewViewport->SetVisibility(EVisibility::Collapsed)
1140   Вызывает PreviewUIViewport->SetVisibility(EVisibility::Visible)
1142 Иначе
1144   Вызывает PreviewViewport->SetVisibility(EVisibility::Visible)
1145   Вызывает PreviewUIViewport->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-1057539"></a>

## FMaterialEditor::NotifyUserSceneTextureLoadOrUnload

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1149 · function

```
void FMaterialEditor::NotifyUserSceneTextureLoadOrUnload()
```

AST · строки 1149–1155

```
1151 Если (Material->IsPostProcessMaterial() && !Material->UserSceneTexture.IsNone())
1153   Вызывает FMaterialEditorUtilities::RefreshPostProcessPreviewMaterials(Material)
```

<a id="sym-1057540"></a>

## AssignPinSourceIndices

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1157 · function

```
void AssignPinSourceIndices(UEdGraphNode * Node)
```

AST · строки 1157–1192

```
1159 Объявляет — int32 NumInputDataPins = 0;
1160 Объявляет — int32 NumOutputDataPins = 0;
1161 Объявляет — int32 NumInputExecPins = 0;
1162 Объявляет — int32 NumOutputExecPins = 0;
1164 Перебор — for (UEdGraphPin* Pin : Node->Pins)
1166   Объявляет — int32 SourceIndex = INDEX_NONE;
1167   Если (Pin->PinType.PinCategory == UMaterialGraphSchema::PC_Exec)
1169     Выбор ветви — switch (Pin->Direction)
1171       Ветка EGPD_Input
1171         Записывает в SourceIndex значение NumInputExecPins++
1171         Выходит из ближайшего цикла или switch — break;
1172       Ветка EGPD_Output
1172         Записывает в SourceIndex значение NumOutputExecPins++
1172         Выходит из ближайшего цикла или switch — break;
1173       Ветка default
1173         Вызывает checkNoEntry()
1173         Выходит из ближайшего цикла или switch — break;
1176   Иначе
1178     Выбор ветви — switch (Pin->Direction)
1180       Ветка EGPD_Input
1180         Записывает в SourceIndex значение NumInputDataPins++
1180         Выходит из ближайшего цикла или switch — break;
1181       Ветка EGPD_Output
1181         Записывает в SourceIndex значение NumOutputDataPins++
1181         Выходит из ближайшего цикла или switch — break;
1182       Ветка default
1182         Вызывает checkNoEntry()
1182         Выходит из ближайшего цикла или switch — break;
1186   Если (Pin->SourceIndex == INDEX_NONE)
1188     Записывает в Pin->SourceIndex значение SourceIndex
1190   Вызывает ensure(Pin->SourceIndex == SourceIndex)
```

<a id="sym-1057541"></a>

## FMaterialEditor::CollapseNodesIntoGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1194 · function

```
void FMaterialEditor::CollapseNodesIntoGraph(UEdGraphNode * InGatewayNode,UMaterialGraphNode * InEntryNode,UMaterialGraphNode * InResultNode,UEdGraph * InSourceGraph,UEdGraph * InDestinationGraph,TSet<UEdGraphNode * > & InCollapsableNodes)
```

AST с фрагментами · строки 1194–1369

```
1196 Объявляет — const UMaterialGraphSchema* MaterialSchema = GetDefault<UMaterialGraphSchema>();
1199 Объявляет — float SumNodeX = 0.0f;
1200 Объявляет — float SumNodeY = 0.0f;
1201 Объявляет — float MinNodeX = 1e9f;
1202 Объявляет — float MinNodeY = 1e9f;
1203 Объявляет — float MaxNodeX = -1e9f;
1204 Объявляет — float MaxNodeY = -1e9f;
1207 Цикл — for (TSet<UEdGraphNode*>::TConstIterator NodeIt(InCollapsableNodes); NodeIt; ++NodeIt)
1209   Объявляет — UEdGraphNode* Node = *NodeIt;
1210   Вызывает Node->Modify()
1213   Обновляет SumNodeX операцией += с Node->NodePosX
1214   Обновляет SumNodeY операцией += с Node->NodePosY
1215   Записывает в MinNodeX значение FMath::Min<float>(MinNodeX, Node->NodePosX)
1216   Записывает в MinNodeY значение FMath::Min<float>(MinNodeY, Node->NodePosY)
1217   Записывает в MaxNodeX значение FMath::Max<float>(MaxNodeX, Node->NodePosX)
1218   Записывает в MaxNodeY значение FMath::Max<float>(MaxNodeY, Node->NodePosY)
1221   Вызывает InSourceGraph->Nodes.Remove(Node)
1222   Вызывает InDestinationGraph->Nodes.Add(Node)
1223   Вызывает Node->Rename(/*NewName=*/ NULL, /*NewOuter=*/ InDestinationGraph)
1226   Если (UMaterialGraphNode_Composite* Composite = Cast<UMaterialGraphNode_Composite>(Node))
1228     Вызывает InSourceGraph->SubGraphs.Remove(Composite->BoundGraph)
1229     Вызывает InDestinationGraph->SubGraphs.Add(Composite->BoundGraph)
1230     Записывает в Composite->BoundGraph->SubgraphExpression значение CastChecked<UMaterialGraphNode_Composite>(InGatewayNode)->MaterialExpression
1234   Объявляет — UMaterialGraphNode* GatewayMaterialNode = CastChecked<UMaterialGraphNode>(InGatewayNode);
1235   Если (UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(Node))
1237     Записывает в MaterialNode->MaterialExpression->SubgraphExpression значение GatewayMaterialNode->MaterialExpression
1239   Иначе
1239     Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(Node))
1241       Записывает в CommentNode->MaterialExpressionComment->SubgraphExpression значение GatewayMaterialNode->MaterialExpression
1244   Объявляет — TArray<UEdGraphPin*> OutputGatewayExecPins;
1247   Цикл — for (int32 PinIndex = 0; PinIndex < Node->Pins.Num(); ++PinIndex)
1249     Объявляет — UEdGraphPin* LocalPin = Node->Pins[PinIndex];
1251     Объявляет — bool bIsGatewayPin = false;
1252     Если (LocalPin->LinkedTo.Num())
1254       Цикл — for (int32 LinkIndex = 0; LinkIndex < LocalPin->LinkedTo.Num(); ++LinkIndex)
1256         Объявляет — UEdGraphPin* TrialPin = LocalPin->LinkedTo[LinkIndex];
1257         Если (!InCollapsableNodes.Contains(TrialPin->GetOwningNode()))
1259           Записывает в bIsGatewayPin значение true
1260           Выходит из ближайшего цикла или switch — break;
1266     Если (bIsGatewayPin)
1270       Объявляет — UMaterialGraphNode* LocalPort = (LocalPin->Direction == EGPD_Input) ? InEntryNode : InResultNode;
1273       Объявляет — UEdGraphPin* LocalPortPin = NULL;
1274       Объявляет — UEdGraphPin* RemotePortPin = NULL;
1276       Если (LocalPin->LinkedTo[0]->GetOwningNode() != InEntryNode)
1278         Объявляет — const FName UniquePortName = InGatewayNode->CreateUniquePinName(LocalPin->PinName);
1280         Если (!RemotePortPin && !LocalPortPin)
1282           Объявляет — FEdGraphPinType PinType = LocalPin->PinType;
1283           Записывает в RemotePortPin значение InGatewayNode->CreatePin(LocalPin->Direction, PinType, UniquePortName)
1284           Записывает в LocalPortPin значение LocalPort->CreatePin((LocalPin->Direction == EGPD_Input) ? EGPD_Output : EGPD_Input, PinType, UniquePortName)
1287           Объявляет — UMaterialGraphNode_Composite* CompositeNode = CastChecked<UMaterialGraphNode_Composite>(InGatewayNode);
1288           Объявляет — UMaterialExpression* GatewayRerouteExpression = UMaterialEditingLibrary::CreateMaterialExpressionEx(Material, MaterialFunction, UMaterialExpressionReroute::StaticClass());
1289           Объявляет — UMaterialExpressionReroute* GatewayReroutePin = CastChecked<UMaterialExpressionReroute>(GatewayRerouteExpression);
1290           Объявляет — UMaterialExpressionPinBase* PinBase = CastChecked<UMaterialExpressionPinBase>(LocalPort->MaterialExpression);
1292           Записывает в GatewayRerouteExpression->SubgraphExpression значение CompositeNode->MaterialExpression
1293           Вызывает PinBase->ReroutePins.Add(FCompositeReroute{UniquePortName, decltype(FCompositeReroute::Expression)(GatewayReroutePin)})
1294           Вызывает PinBase->Modify()
1298       Вызывает check(LocalPortPin)
1299       Вызывает check(RemotePortPin)
1301       Вызывает LocalPin->Modify()
1304       Цикл — for (int32 LinkIndex = 0; LinkIndex < LocalPin->LinkedTo.Num(); ++LinkIndex)
1306         Объявляет — UEdGraphPin* RemotePin = LocalPin->LinkedTo[LinkIndex];
1307         Вызывает RemotePin->Modify()
1309         Если (!InCollapsableNodes.Contains(RemotePin->GetOwningNode()) && RemotePin->GetOwningNode() != InEntryNode && RemotePin->GetOwningNode() != InResultNode)
1312           Вызывает RemotePin->LinkedTo.Remove(LocalPin)
1313           Вызывает RemotePin->MakeLinkTo(RemotePortPin)
1317           Если (LocalPort == InEntryNode)
1319             Вызывает LocalPortPin->BreakAllPinLinks()
1323           Вызывает LocalPin->LinkedTo.Remove(RemotePin)
1324           Операция — --LinkIndex
1325           Вызывает LocalPin->MakeLinkTo(LocalPortPin)
1333 Объявляет — const int32 NumNodes = InCollapsableNodes.Num();
1334 Объявляет — const float CenterX = NumNodes == 0 ? SumNodeX : SumNodeX / NumNodes;
1335 Объявляет — const float CenterY = NumNodes == 0 ? SumNodeY : SumNodeY / NumNodes;
1336 Объявляет — const float MinusOffsetX = 160.0f;
1337 Объявляет — const float PlusOffsetX = 300.0f;
1340 Записывает в InGatewayNode->NodePosX значение CenterX
1341 Записывает в InGatewayNode->NodePosY значение CenterY
1342 Вызывает InGatewayNode->SnapToGrid(SNodePanel::GetSnapGridSize())
1344 Если (UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(InGatewayNode))
1346   Записывает в CompositeNode->MaterialExpression->MaterialExpressionEditorX значение InGatewayNode->NodePosX
1347   Записывает в CompositeNode->MaterialExpression->MaterialExpressionEditorY значение InGatewayNode->NodePosY
1351 Если (NumNodes != 0)
1353   Записывает в InEntryNode->NodePosX значение MinNodeX - MinusOffsetX
1354   Записывает в InEntryNode->NodePosY значение CenterY
1355   Вызывает InEntryNode->SnapToGrid(SNodePanel::GetSnapGridSize())
1356   Записывает в InEntryNode->MaterialExpression->MaterialExpressionEditorX значение InEntryNode->NodePosX
1357   Записывает в InEntryNode->MaterialExpression->MaterialExpressionEditorY значение InEntryNode->NodePosY
1359   Записывает в InResultNode->NodePosX значение MaxNodeX + PlusOffsetX
1360   Записывает в InResultNode->NodePosY значение CenterY
1361   Вызывает InResultNode->SnapToGrid(SNodePanel::GetSnapGridSize())
1362   Записывает в InResultNode->MaterialExpression->MaterialExpressionEditorX значение InResultNode->NodePosX
1363   Записывает в InResultNode->MaterialExpression->MaterialExpressionEditorY значение InResultNode->NodePosY
1366 Вызывает AssignPinSourceIndices(InGatewayNode)
1367 Вызывает AssignPinSourceIndices(InEntryNode)
1368 Вызывает AssignPinSourceIndices(InResultNode)
```

<a id="sym-1057542"></a>

## FMaterialEditor::CollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1371 · function

```
void FMaterialEditor::CollapseNodes(TSet<UEdGraphNode * > & InCollapsableNodes)
```

AST · строки 1371–1408

```
1373 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1374 Если (!FocusedGraphEd.IsValid())
1376   Завершает вызов без значения
1379 Объявляет — UEdGraph* SourceGraph = FocusedGraphEd->GetCurrentGraph();
1380 Вызывает SourceGraph->Modify()
1383 Объявляет — UMaterialGraphNode_Composite* GatewayNode = NULL;
1385 Записывает в GatewayNode значение Cast<UMaterialGraphNode_Composite>(FMaterialGraphSchemaAction_NewComposite::SpawnNode(SourceGraph, FVector2D(0, 0)))
1386 Записывает в GatewayNode->bCanRenameNode значение true
1387 Вызывает check(GatewayNode)
1390 Объявляет — UEdGraph* DestinationGraph = GatewayNode->BoundGraph;
1391 Объявляет — UMaterialExpressionComposite* CompositeExpression = CastChecked<UMaterialExpressionComposite>(GatewayNode->MaterialExpression);
1393 Вызывает CollapseNodesIntoGraph(GatewayNode, Cast<UMaterialGraphNode>(CompositeExpression->InputExpressions->GraphNode), Cast<UMaterialGraphNode>(CompositeExpression->OutputExpressions->GraphNode), SourceGraph, DestinationGraph, InCollapsableNodes)
1399 Вызывает AssignPinSourceIndices(GatewayNode)
1401 Вызывает UpdateMaterialAfterGraphChange()
1405 Вызывает GatewayNode->ReconstructNode()
1406 Вызывает Cast<UMaterialGraphNode>(CompositeExpression->InputExpressions->GraphNode)->ReconstructNode()
1407 Вызывает Cast<UMaterialGraphNode>(CompositeExpression->OutputExpressions->GraphNode)->ReconstructNode()
```

<a id="sym-1057543"></a>

## FMaterialEditor::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1410 · function

```
void FMaterialEditor::ExpandNode(UEdGraphNode * InNodeToExpand,UEdGraph * InSourceGraph,TSet<UEdGraphNode * > & OutExpandedNodes)
```

AST · строки 1410–1473

```
1412 Объявляет — UEdGraph* DestinationGraph = InNodeToExpand->GetGraph();
1413 Объявляет — UEdGraph* SourceGraph = InSourceGraph;
1414 Вызывает check(SourceGraph)
1417 Вызывает DestinationGraph->Modify()
1418 Вызывает SourceGraph->Modify()
1419 Вызывает InNodeToExpand->Modify()
1421 Объявляет — UEdGraphNode* Entry = nullptr;
1422 Объявляет — UEdGraphNode* Result = nullptr;
1424 Объявляет — const bool bIsCollapsedGraph = InNodeToExpand->IsA<UMaterialGraphNode_Composite>();
1426 Вызывает MoveNodesToGraph(MutableView(SourceGraph->Nodes), DestinationGraph, OutExpandedNodes, &Entry, &Result, bIsCollapsedGraph)
1427 Вызывает CollapseGatewayNode(InNodeToExpand, Entry, Result, &OutExpandedNodes)
1429 Объявляет — bool bPreviewExpressionDeleted = false;
1431 Если (Entry)
1433   Объявляет — UMaterialExpressionPinBase* PinBase = Cast<UMaterialExpressionPinBase>(Cast<UMaterialGraphNode>(Entry)->MaterialExpression);
1434   Вызывает PinBase->DeleteReroutePins()
1435   Вызывает Material->GetExpressionCollection().RemoveExpression(PinBase)
1436   Вызывает PinBase->MarkAsGarbage()
1437   Вызывает Entry->DestroyNode()
1438   Обновляет bPreviewExpressionDeleted операцией |= с PinBase == PreviewExpression
1441 Если (Result)
1443   Объявляет — UMaterialExpressionPinBase* PinBase = Cast<UMaterialExpressionPinBase>(Cast<UMaterialGraphNode>(Result)->MaterialExpression);
1444   Вызывает PinBase->DeleteReroutePins()
1445   Вызывает Material->GetExpressionCollection().RemoveExpression(PinBase)
1446   Вызывает PinBase->MarkAsGarbage()
1447   Вызывает Result->DestroyNode()
1448   Обновляет bPreviewExpressionDeleted операцией |= с PinBase == PreviewExpression
1452 Если (SourceGraph->SubGraphs.Num() > 0)
1454   Вызывает DestinationGraph->SubGraphs.Append(SourceGraph->SubGraphs)
1455   Вызывает SourceGraph->SubGraphs.Empty()
1459 Объявляет — UMaterialExpression* CompositeExpression = Cast<UMaterialGraphNode>(InNodeToExpand)->MaterialExpression;
1460 Вызывает CompositeExpression->Modify()
1461 Вызывает Material->GetExpressionCollection().RemoveExpression(CompositeExpression)
1462 Вызывает CompositeExpression->MarkAsGarbage()
1463 Вызывает InNodeToExpand->DestroyNode()
1464 Обновляет bPreviewExpressionDeleted операцией |= с CompositeExpression == PreviewExpression
1466 Если (bPreviewExpressionDeleted)
1469   Вызывает SetPreviewExpression(nullptr)
1470   Вызывает RegenerateCodeView()
1471   Вызывает UpdatePreviewMaterial()
```

<a id="sym-1057544"></a>

## FMaterialEditor::MoveNodesToAveragePos

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1475 · function

```
void FMaterialEditor::MoveNodesToAveragePos(TSet<UEdGraphNode * > & AverageNodes,FVector2D SourcePos,bool bExpandedNodesNeedUniqueGuid) const
```

AST · строки 1475–1510

```
1477 Если (AverageNodes.Num() > 0)
1479   Объявляет — FVector2D AvgNodePosition(0.0f, 0.0f);
1481   Цикл — for (TSet<UEdGraphNode*>::TIterator It(AverageNodes); It; ++It)
1483     Объявляет — UEdGraphNode* Node = *It;
1484     Обновляет AvgNodePosition.X операцией += с Node->NodePosX
1485     Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
1488   Объявляет — float InvNumNodes = 1.0f / float(AverageNodes.Num());
1489   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
1490   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
1492   Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
1494   Перебор — for (UEdGraphNode* ExpandedNode : AverageNodes)
1496     Записывает в ExpandedNode->NodePosX значение (ExpandedNode->NodePosX - AvgNodePosition.X) + SourcePos.X
1497     Записывает в ExpandedNode->NodePosY значение (ExpandedNode->NodePosY - AvgNodePosition.Y) + SourcePos.Y
1499     Вызывает ExpandedNode->SnapToGrid(SNodePanel::GetSnapGridSize())
1501     Если (bExpandedNodesNeedUniqueGuid)
1503       Вызывает ExpandedNode->CreateNewGuid()
1507     Вызывает FocusedGraphEd->SetNodeSelection(ExpandedNode, true)
```

<a id="sym-1057545"></a>

## FMaterialEditor::MoveNodesToGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1512 · function

```
void FMaterialEditor::MoveNodesToGraph(TArray<UEdGraphNode * > & SourceNodes,UEdGraph * DestinationGraph,TSet<UEdGraphNode * > & OutExpandedNodes,UEdGraphNode ** OutEntry,UEdGraphNode ** OutResult,const bool bIsCollapsedGraph)
```

AST · строки 1512–1576

```
1515 Цикл с условием — while (SourceNodes.Num())
1517   Объявляет — UEdGraphNode* Node = SourceNodes.Pop();
1518   Объявляет — UEdGraph* OriginalGraph = Node->GetGraph();
1520   Вызывает Node->Modify()
1521   Вызывает OriginalGraph->Modify()
1522   Вызывает Node->Rename(/*NewName=*/ nullptr, /*NewOuter=*/ DestinationGraph, REN_DontCreateRedirectors)
1525   Вызывает OriginalGraph->RemoveNode(Node, false)
1529   Если (!bIsCollapsedGraph && !Node->CanPasteHere(DestinationGraph))
1531     Вызывает Node->BreakAllNodeLinks()
1532     Переходит к следующей итерации — continue;
1536   Если (Node->HasAllFlags(RF_Transient) && !DestinationGraph->HasAllFlags(RF_Transient))
1538     Вызывает Node->SetFlags(RF_Transactional)
1539     Вызывает Node->ClearFlags(RF_Transient)
1540     Объявляет — TArray<UObject*> Subobjects;
1541     Вызывает GetObjectsWithOuter(Node, Subobjects)
1542     Перебор — for (UObject* Subobject : Subobjects)
1544       Вызывает Subobject->ClearFlags(RF_Transient)
1545       Вызывает Subobject->SetFlags(RF_Transactional)
1549   Вызывает DestinationGraph->AddNode(Node, /* bFromUI */ false, /* bSelectNewNode */ false)
1551   Если (UMaterialGraphNode_Composite* Composite = Cast<UMaterialGraphNode_Composite>(Node))
1553     Вызывает OriginalGraph->SubGraphs.Remove(Composite->BoundGraph)
1554     Вызывает DestinationGraph->SubGraphs.Add(Composite->BoundGraph)
1557   Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(Node);
1558   Если (MaterialNode && MaterialNode->MaterialExpression->IsA(UMaterialExpressionPinBase::StaticClass()))
1560     Объявляет — UMaterialExpressionPinBase* PinBase = Cast<UMaterialExpressionPinBase>(MaterialNode->MaterialExpression);
1562     Если (PinBase && PinBase->PinDirection == EGPD_Output)
1564       Записывает в *OutEntry значение Node
1566     Иначе
1566       Если (PinBase && PinBase->PinDirection == EGPD_Input)
1568         Записывает в *OutResult значение Node
1571   Иначе
1573     Вызывает OutExpandedNodes.Add(Node)
```

<a id="sym-1057546"></a>

## FMaterialEditor::CollapseGatewayNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1578 · function

```
bool FMaterialEditor::CollapseGatewayNode(UEdGraphNode * InNode,UEdGraphNode * InEntryNode,UEdGraphNode * InResultNode,TSet<UEdGraphNode * > * OutExpandedNodes)
```

AST · строки 1578–1640

```
1580 Объявляет — bool bSuccessful = true;
1584 Цикл — for (int32 BoundaryPinIndex = InNode->Pins.Num() - 1; BoundaryPinIndex >= 0; --BoundaryPinIndex)
1586   Объявляет — UEdGraphPin* const BoundaryPin = InNode->Pins[BoundaryPinIndex];
1589   Объявляет — UEdGraphNode* const GatewayNode = (BoundaryPin->Direction == EGPD_Input) ? InEntryNode : InResultNode;
1590   Объявляет — UEdGraphPin* GatewayPin = nullptr;
1591   Если (GatewayNode)
1593     Цикл — for (int32 PinIdx = GatewayNode->Pins.Num() - 1; PinIdx >= 0; --PinIdx)
1595       Объявляет — UEdGraphPin* const Pin = GatewayNode->Pins[PinIdx];
1598       Если ((Pin->PinName == BoundaryPin->PinName) && (Pin->Direction != BoundaryPin->Direction))
1600         Записывает в GatewayPin значение Pin
1601         Выходит из ближайшего цикла или switch — break;
1606   Если (GatewayPin)
1610     Объявляет — auto CombineTwoPinNetsAndRemoveOldPins = [](UEdGraphPin* InPinA, UEdGraphPin* InPinB) { // Make direct connections between the things that connect to A or B, removing A and B from the picture for (int32 IndexA = 0; IndexA < InPinA->LinkedTo.Num(); ++IndexA) { UEdGraphPin* FarA = InPinA->LinkedTo[IndexA]; // TODO: Michael N. says this if check should be unnecessary once the underlying issue is fixed. // (Probably should use a check() instead once it's removed though. See additional cases above. if (FarA != nullptr) { for (int32 IndexB = 0; IndexB < InPinB->LinkedTo.Num(); ++IndexB) { UEdGraphPin* FarB = InPinB->LinkedTo[IndexB]; if (FarB != nullptr) { FarA->Modify(); FarB->Modify(); FarA->MakeLinkTo(FarB); } } } } };
1635     Вызывает CombineTwoPinNetsAndRemoveOldPins(BoundaryPin, GatewayPin)
1639 Возвращает bSuccessful
```

<a id="sym-1057547"></a>

## FMaterialEditor::CollapseGatewayNode::__anonae1c74110102

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1611 · function

```
FMaterialEditor::CollapseGatewayNode::__anonae1c74110102(UEdGraphPin* InPinA, UEdGraphPin* InPinB)
```

Лямбда AST · строки 1611–1634

```
1610 Захват лямбды — []
1613 Цикл — for (int32 IndexA = 0; IndexA < InPinA->LinkedTo.Num(); ++IndexA)
1615   Объявляет — UEdGraphPin* FarA = InPinA->LinkedTo[IndexA];
1618   Если (FarA != nullptr)
1620     Цикл — for (int32 IndexB = 0; IndexB < InPinB->LinkedTo.Num(); ++IndexB)
1622       Объявляет — UEdGraphPin* FarB = InPinB->LinkedTo[IndexB];
1624       Если (FarB != nullptr)
1626         Вызывает FarA->Modify()
1627         Вызывает FarB->Modify()
1628         Вызывает FarA->MakeLinkTo(FarB)
```

<a id="sym-1057548"></a>

## FMaterialEditor::SetQualityPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1642 · function

```
void FMaterialEditor::SetQualityPreview(EMaterialQualityLevel::Type NewQuality)
```

AST · строки 1642–1646

```
1644 Записывает в NodeQualityLevel значение NewQuality
1645 Записывает в bPreviewFeaturesChanged значение true
```

<a id="sym-1057549"></a>

## FMaterialEditor::IsQualityPreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1648 · function

```
bool FMaterialEditor::IsQualityPreviewChecked(EMaterialQualityLevel::Type TestQuality)
```

Результат определяет оператор == для левого операнда NodeQualityLevel и правого операнда TestQuality.

AST · строки 1648–1651

```
1650 Возвращает NodeQualityLevel == TestQuality
```

<a id="sym-1057550"></a>

## FMaterialEditor::GetQualityPreviewLevel

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1653 · function

```
EMaterialQualityLevel::Type FMaterialEditor::GetQualityPreviewLevel() const
```

AST · строки 1653–1656

```
1655 Возвращает NodeQualityLevel == EMaterialQualityLevel::Num ? GetCachedScalabilityCVars().MaterialQualityLevel : NodeQualityLevel
```

<a id="sym-1057551"></a>

## FMaterialEditor::SetFeaturePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1658 · function

```
void FMaterialEditor::SetFeaturePreview(ERHIFeatureLevel::Type NewFeatureLevel)
```

AST · строки 1658–1662

```
1660 Записывает в NodeFeatureLevel значение NewFeatureLevel
1661 Записывает в bPreviewFeaturesChanged значение true
```

<a id="sym-1057552"></a>

## FMaterialEditor::IsFeaturePreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1664 · function

```
bool FMaterialEditor::IsFeaturePreviewChecked(ERHIFeatureLevel::Type TestFeatureLevel) const
```

Результат определяет оператор == для левого операнда NodeFeatureLevel и правого операнда TestFeatureLevel.

AST · строки 1664–1667

```
1666 Возвращает NodeFeatureLevel == TestFeatureLevel
```

<a id="sym-1057553"></a>

## FMaterialEditor::IsFeaturePreviewAvailable

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1669 · function

```
bool FMaterialEditor::IsFeaturePreviewAvailable(ERHIFeatureLevel::Type TestFeatureLevel) const
```

Результат определяет оператор >= для левого операнда GMaxRHIFeatureLevel и правого операнда TestFeatureLevel.

AST · строки 1669–1672

```
1671 Возвращает GMaxRHIFeatureLevel >= TestFeatureLevel
```

<a id="sym-1057554"></a>

## FMaterialEditor::CreateInternalWidgets

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1675 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMaterialEditor::CreateInternalWidgets()
```

AST · строки 1675–1809

```
1677 Записывает в PreviewViewport значение SNew(SMaterialEditor3DPreviewViewport) .MaterialEditor(SharedThis(this))
1680 Записывает в PreviewUIViewport значение SNew(SMaterialEditorUIPreviewViewport, Material)
1682 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
1684 Объявляет — FDetailsViewArgs DetailsViewArgs;
1685 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
1686 Записывает в DetailsViewArgs.bHideSelectionTip значение true
1687 Записывает в DetailsViewArgs.NotifyHook значение this
1688 Записывает в MaterialDetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
1690 Объявляет — FOnGetDetailCustomizationInstance LayoutExpressionParameterDetails = FOnGetDetailCustomizationInstance::CreateStatic( &FMaterialExpressionParameterDetails::MakeInstance, FOnCollectParameterGroups::CreateSP(this, &FMaterialEditor::UpdateAndGetMaterialExpressionGroups) );
1693 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionParameter::StaticClass(), LayoutExpressionParameterDetails )
1698 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionFontSampleParameter::StaticClass(), LayoutExpressionParameterDetails )
1703 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionTextureSampleParameter::StaticClass(), LayoutExpressionParameterDetails )
1708 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionRuntimeVirtualTextureSampleParameter::StaticClass(), LayoutExpressionParameterDetails )
1713 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionSparseVolumeTextureSampleParameter::StaticClass(), LayoutExpressionParameterDetails )
1718 Объявляет — FOnGetDetailCustomizationInstance LayoutLayerExpressionParameterDetails = FOnGetDetailCustomizationInstance::CreateStatic( &FMaterialExpressionLayersParameterDetails::MakeInstance, FOnCollectParameterGroups::CreateSP(this, &FMaterialEditor::UpdateAndGetMaterialExpressionGroups));
1721 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionMaterialAttributeLayers::StaticClass(), LayoutLayerExpressionParameterDetails )
1726 Объявляет — FOnGetDetailCustomizationInstance LayoutCollectionParameterDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionCollectionParameterDetails::MakeInstance, true);
1728 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionCollectionParameter::StaticClass(), LayoutCollectionParameterDetails )
1733 Объявляет — FOnGetDetailCustomizationInstance LayoutCollectionTransformDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionCollectionParameterDetails::MakeInstance, false);
1735 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionCollectionTransform::StaticClass(), LayoutCollectionTransformDetails )
1740 Объявляет — FOnGetDetailCustomizationInstance LayoutCompositeDetails = FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialExpressionCompositeDetails::MakeInstance);
1742 Вызывает MaterialDetailsView->RegisterInstancedCustomPropertyLayout( UMaterialExpressionComposite::StaticClass(), LayoutCompositeDetails )
1747 Вызывает MaterialDetailsView->OnFinishedChangingProperties().AddSP(this, &FMaterialEditor::OnFinishedChangingProperties)
1749 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UMaterial::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialDetailCustomization::MakeInstance ) )
1750 Вызывает PropertyEditorModule.RegisterCustomClassLayout( UMaterialFunction::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FMaterialFunctionDetailCustomization::MakeInstance) )
1752 Записывает в MaterialEditorInstance значение NewObject<UMaterialEditorPreviewParameters>(GetTransientPackage(), NAME_None, RF_Transactional)
1753 Записывает в MaterialEditorInstance->PreviewMaterial значение Material
1754 Записывает в MaterialEditorInstance->OriginalMaterial значение OriginalMaterial
1755 Если (MaterialFunction)
1757   Записывает в MaterialEditorInstance->OriginalFunction значение MaterialFunction->ParentFunction
1759 Объявляет — FPropertyEditorModule& Module = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1760 Если (!Generator.IsValid())
1762   Объявляет — FPropertyRowGeneratorArgs Args;
1763   Записывает в Generator значение Module.CreatePropertyRowGenerator(Args)
1766 Записывает в MaterialParametersOverviewWidget значение SNew(SMaterialParametersOverviewPanel) .InMaterialEditorInstance(MaterialEditorInstance) .InGenerator(Generator) .SelectMaterialNode(this, &FMaterialEditor::JumpToNodeByGuid)
1771 Вызывает Generator->OnFinishedChangingProperties().AddSP(this, &FMaterialEditor::OnFinishedChangingParametersFromOverview)
1772 Вызывает Generator->OnRowsRefreshed().AddSP(this, &FMaterialEditor::GeneratorRowsRefreshed)
1773 Записывает в MaterialCustomPrimitiveDataWidget значение SNew(SMaterialCustomPrimitiveDataPanel, this, MaterialEditorInstance)
1775 Записывает в MaterialExpressionsOverviewWidget значение SNew(SMaterialExpressionsOverviewPanel) .InMaterialEditorInstance(MaterialEditorInstance) .InGenerator(Generator) .InMaterialDetailsView(MaterialDetailsView)
1780 Записывает в MaterialLayersFunctionsInstance значение SNew(SMaterialLayersFunctionsMaterialWrapper) .InMaterialEditorInstance(MaterialEditorInstance) .InGenerator(Generator)
1784 Записывает в Palette значение SNew(SMaterialPalette, SharedThis(this))
1785 Записывает в NamedReroutesPanel значение SNew(SMaterialNamedReroutesPanel, SharedThis(this))
1787 Если (Material && Material->MaterialGraph)
1789   Записывает в OnGraphChangedDelegateHandle значение Material->MaterialGraph->AddOnGraphChangedHandler(FOnGraphChanged::FDelegate::CreateSP(this, &FMaterialEditor::OnGraphChanged))
1792 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
1793 Объявляет — FMessageLogInitializationOptions LogOptions;
1795 Записывает в LogOptions.bShowPages значение false
1796 Записывает в LogOptions.bShowFilters значение false
1797 Записывает в LogOptions.bAllowClear значение false
1798 Записывает в LogOptions.MaxPageCount значение 1
1799 Записывает в StatsListing значение MessageLogModule.CreateLogListing( "MaterialEditorStats", LogOptions )
1801 Записывает в Stats значение MessageLogModule.CreateLogListingWidget( StatsListing.ToSharedRef() )
1803 Записывает в FindResults значение SNew(SFindInMaterial, SharedThis(this))
1806 Записывает в SubstrateWidget значение SNew(SMaterialEditorSubstrateWidget, SharedThis(this))
1808 Вызывает RegenerateCodeView()
```

<a id="sym-1057555"></a>

## FMaterialEditor::OnFinishedChangingProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1812 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FMaterialEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1812–1881

```
1816 Объявляет — bool bIsCommentOnlyChange = true;
1817 Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); ++Index)
1819   Объявляет — const UObject* EditedObject = PropertyChangedEvent.GetObjectBeingEdited(Index);
1820   Если (!EditedObject->IsA<UMaterialExpression>())
1822     Записывает в bIsCommentOnlyChange значение false
1823     Выходит из ближайшего цикла или switch — break;
1826   Если (EditedObject->IsA<UMaterialExpressionComment>())
1828     Переходит к следующей итерации — continue;
1831   Если (PropertyChangedEvent.GetPropertyName() != TEXT("Desc"))
1833     Записывает в bIsCommentOnlyChange значение false
1834     Выходит из ближайшего цикла или switch — break;
1837 Если (bIsCommentOnlyChange)
1839   Завершает вызов без значения
1843 Объявляет — bool bRefreshNodePreviews = false;
1844 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1846   Объявляет — FStructProperty* Property = CastField<FStructProperty>(PropertyChangedEvent.Property);
1847   Если (Property != nullptr)
1849     Если (Property->Struct->GetFName() == TEXT("LinearColor") || Property->Struct->GetFName() == TEXT("Color"))
1851       Записывает в bRefreshNodePreviews значение true
1855   Если (PropertyChangedEvent.Property->GetName() == TEXT("Parameters"))
1857     Записывает в bRefreshNodePreviews значение true
1859   Если (bRefreshNodePreviews)
1861     Вызывает RefreshExpressionPreviews(true)
1864   Вызывает RefreshPreviewViewport()
1865   Вызывает UpdatePreviewMaterial()
1866   Вызывает SetEditorInstanceForWidgets()
1870 Если (NamedReroutesPanel.IsValid())
1872   Цикл — for (int32 Index = 0; Index < PropertyChangedEvent.GetNumObjectsBeingEdited(); ++Index)
1874     Если (PropertyChangedEvent.GetObjectBeingEdited(Index)->IsA<UMaterialExpressionNamedRerouteDeclaration>())
1876       Вызывает NamedReroutesPanel->RequestRefresh()
1877       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1057556"></a>

## FMaterialEditor::OnGraphChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1883 · function

```
void FMaterialEditor::OnGraphChanged(const FEdGraphEditAction & Action)
```

AST · строки 1883–1890

```
1886 Если (NamedReroutesPanel.IsValid())
1888   Вызывает NamedReroutesPanel->RequestRefresh()
```

<a id="sym-1057557"></a>

## FMaterialEditor::OnFinishedChangingParametersFromOverview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1892 · function

```
void FMaterialEditor::OnFinishedChangingParametersFromOverview(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1892–1911

```
1894 Объявляет — bool bRefreshNodePreviews = false;
1895 Если (PropertyChangedEvent.Property != nullptr && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1897   Вызывает RefreshExpressionPreviews(true)
1898   Вызывает RefreshPreviewViewport()
1899   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = MaterialDetailsView->GetSelectedObjects();
1902   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(PropertyChangedEvent.Property);
1903   Если (!StructProperty || StructProperty->Struct->GetFName() != "LinearColor")
1905     Вызывает MaterialDetailsView->SetObjects(SelectedObjects, true)
1908   Вызывает Material->MarkPackageDirty()
1909   Вызывает SetMaterialDirty()
```

<a id="sym-1057558"></a>

## FMaterialEditor::OnChangeBreadCrumbGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1913 · function

```
void FMaterialEditor::OnChangeBreadCrumbGraph(UEdGraph * InGraph)
```

AST · строки 1913–1919

```
1915 Если (InGraph && FocusedGraphEdPtr.IsValid())
1917   Вызывает OpenDocument(InGraph, FDocumentTracker::NavigatingCurrentDocument)
```

<a id="sym-1057559"></a>

## FMaterialEditor::GeneratorRowsRefreshed

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1921 · function

```
void FMaterialEditor::GeneratorRowsRefreshed()
```

AST · строки 1921–1928

```
1923 Вызывает MaterialParametersOverviewWidget->Refresh()
1924 Если (MaterialLayersFunctionsInstance)
1926   Вызывает MaterialLayersFunctionsInstance->Refresh()
```

<a id="sym-1057560"></a>

## FMaterialEditor::GetToolkitFName

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1930 · function

```
FName FMaterialEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "MaterialEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1930–1933

```
1932 Возвращает FName("MaterialEditor")
```

<a id="sym-1057561"></a>

## FMaterialEditor::GetBaseToolkitName

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1935 · function

```
FText FMaterialEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Material Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1935–1938

```
1937 Возвращает LOCTEXT("AppLabel", "Material Editor")
```

<a id="sym-1057562"></a>

## FMaterialEditor::GetToolkitName

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1940 · function

```
FText FMaterialEditor::GetToolkitName() const
```

AST · строки 1940–1946

```
1942 Объявляет — const UObject* EditingObject = GetEditingObjects()[0];
1943 Вызывает check(EditingObject)
1945 Возвращает FText::FromString(EditingObject->GetName())
```

<a id="sym-1057563"></a>

## FMaterialEditor::GetToolkitToolTipText

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1948 · function

```
FText FMaterialEditor::GetToolkitToolTipText() const
```

AST · строки 1948–1954

```
1950 Объявляет — const UObject* EditingObject = GetEditingObjects()[0];
1953 Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
```

<a id="sym-1057564"></a>

## FMaterialEditor::GetWorldCentricTabPrefix

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1956 · function

```
FString FMaterialEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1956–1959

```
1958 Возвращает LOCTEXT("WorldCentricTabPrefix", "Material ").ToString()
```

<a id="sym-1057565"></a>

## FMaterialEditor::GetWorldCentricTabColorScale

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1961 · function

```
FLinearColor FMaterialEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.3f, 0.2f, 0.5f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1961–1964

```
1963 Возвращает FLinearColor( 0.3f, 0.2f, 0.5f, 0.5f )
```

<a id="sym-1057566"></a>

## FMaterialEditor::Tick

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1966 · function

```
void FMaterialEditor::Tick(float InDeltaTime)
```

AST · строки 1966–1971

```
1968 Вызывает UpdateMaterialPlatformStats()
1969 Вызывает UpdateMaterialInfoLog()
1970 Вызывает UpdateGraphNodeStates()
```

<a id="sym-1057567"></a>

## FMaterialEditor::GetStatId

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1973 · function

```
TStatId FMaterialEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FMaterialEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 1973–1976

```
1975 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FMaterialEditor, STATGROUP_Tickables)
```

<a id="sym-1057568"></a>

## FMaterialEditor::UpdateThumbnailInfoPreviewMesh

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1978 · function

```
void FMaterialEditor::UpdateThumbnailInfoPreviewMesh(UMaterialInterface * MatInterface)
```

AST · строки 1978–1994

```
1980 Если ( MatInterface )
1982   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
1983   Объявляет — TWeakPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass( MatInterface->GetClass() );
1984   Если ( AssetTypeActions.IsValid() )
1986     Объявляет — USceneThumbnailInfoWithPrimitive* OriginalThumbnailInfo = Cast<USceneThumbnailInfoWithPrimitive>(AssetTypeActions.Pin()->GetThumbnailInfo(MatInterface));
1987     Если ( OriginalThumbnailInfo )
1989       Записывает в OriginalThumbnailInfo->PreviewMesh значение MatInterface->PreviewMesh
1990       Вызывает MatInterface->PostEditChange()
```

<a id="sym-1057569"></a>

## FMaterialEditor::ExtendToolbar

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 1996 · function

```
void FMaterialEditor::ExtendToolbar()
```

AST · строки 1996–2002

```
1998 Вызывает AddToolbarExtender(GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
2000 Объявляет — IMaterialEditorModule* MaterialEditorModule = &FModuleManager::LoadModuleChecked<IMaterialEditorModule>( "MaterialEditor" );
2001 Вызывает AddToolbarExtender(MaterialEditorModule->GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
```

<a id="sym-1057570"></a>

## FMaterialEditor::InitToolMenuContext

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2004 · function

```
void FMaterialEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

AST · строки 2004–2011

```
2006 Вызывает FAssetEditorToolkit::InitToolMenuContext(MenuContext)
2008 Объявляет — UMaterialEditorMenuContext* Context = NewObject<UMaterialEditorMenuContext>();
2009 Записывает в Context->MaterialEditor значение SharedThis(this)
2010 Вызывает MenuContext.AddObject(Context)
```

<a id="sym-1057571"></a>

## FMaterialEditor::RegisterToolBar

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2013 · function

```
void FMaterialEditor::RegisterToolBar()
```

AST · строки 2013–2130

```
2015 Объявляет — const FName MenuName = FAssetEditorToolkit::GetToolMenuToolbarName();
2016 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
2018   Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(MenuName, "AssetEditor.DefaultToolBar", EMultiBoxType::ToolBar);
2020   Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
2021   Объявляет — FToolMenuSection& MaterialSection = ToolBar->AddSection("MaterialTools", TAttribute<FText>(), InsertAfterAssetSection);
2022   Вызывает MaterialSection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().Apply))
2023   Вызывает MaterialSection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().FindInMaterial))
2024   Вызывает MaterialSection.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().CameraHome))
2025   Объявляет — UMaterialEditorMenuContext* Context = ToolBar->FindContext<UMaterialEditorMenuContext>();
2026   Если (!MaterialFunction)
2028     Вызывает MaterialSection.AddEntry(FToolMenuEntry::InitComboButton( "Hierarchy", FToolUIActionChoice(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>(); if (SubMenuContext && SubMenuContext->MaterialEditor.IsValid()) { SubMenuContext->MaterialEditor.Pin()->GenerateInheritanceMenu(InSubMenu); } }), LOCTEXT("Hierarchy", "Hierarchy"), FText::GetEmpty(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MaterialEditor.Hierarchy"), false ))
2045   Объявляет — FToolMenuEntry LiveUpdateMenu = FToolMenuEntry::InitComboButton( "LiveUpdate", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->FindOrAddSection("LiveUpdateOptions"); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ToggleLivePreview)); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ToggleRealtimeExpressions)); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().AlwaysRefreshAllPreviews)); }), LOCTEXT("LiveUpdate_Label", "Live Update"), LOCTEXT("LiveUpdate_Tooltip", "Set the elements of the Material Editor UI to update in realtime"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "MaterialEditor.LiveUpdate") );
2059   Записывает в LiveUpdateMenu.StyleNameOverride значение "CalloutToolbar"
2060   Вызывает MaterialSection.AddEntry(LiveUpdateMenu)
2063   Объявляет — FToolMenuSection& GraphSection = ToolBar->AddSection("Graph", TAttribute<FText>(), InsertAfterAssetSection);
2065   Объявляет — FToolMenuEntry CleaningMenu = FToolMenuEntry::InitComboButton( "CleanGraph", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { FToolMenuSection& Section = InSubMenu->FindOrAddSection("General"); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().CleanUnusedExpressions)); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ShowHideConnectors)); Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().FixupMismatchedSamplers)); }), LOCTEXT("GraphCleanup_Label", "Clean Graph"), LOCTEXT("GraphCleanup_Tooltip", "Tools to help clean up graph nodes and connections"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GraphEditor.Clean") );
2079   Записывает в CleaningMenu.StyleNameOverride значение "CalloutToolbar"
2080   Вызывает GraphSection.AddEntry(CleaningMenu)
2081   Вызывает GraphSection.AddEntry(FToolMenuEntry::InitComboButton( "NodePreview", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>(); if (SubMenuContext && SubMenuContext->MaterialEditor.IsValid()) { TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(SubMenuContext->MaterialEditor.Pin()); MaterialEditor->GeneratePreviewMenuContent(InSubMenu); } }), LOCTEXT("NodePreview_Label", "Preview State"), LOCTEXT("NodePreviewToolTip", "Preview the graph state for a given feature level, material quality, or static switch value."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "FullBlueprintEditor.SwitchToScriptingMode"), false ))
2098   Вызывает GraphSection.AddEntry(FToolMenuEntry::InitToolBarButton( FMaterialEditorCommands::Get().ToggleHideUnrelatedNodes, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.ToggleHideUnrelatedNodes") ))
2104   Вызывает GraphSection.AddEntry(FToolMenuEntry::InitComboButton( "HideUnrelatedNodesOptions", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>(); if (SubMenuContext && SubMenuContext->MaterialEditor.IsValid()) { TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(SubMenuContext->MaterialEditor.Pin()); MaterialEditor->MakeHideUnrelatedNodesOptionsMenu(InSubMenu); } }), LOCTEXT("HideUnrelatedNodesOptions", "Hide Unrelated Nodes Options"), LOCTEXT("HideUnrelatedNodesOptionsMenu", "Hide Unrelated Nodes options menu"), TAttribute<FSlateIcon>(), true ))
2123   Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Stats", TAttribute<FText>(), InsertAfterAssetSection);
2124   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().ToggleMaterialStats))
2125   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FMaterialEditorCommands::Get().TogglePlatformStats))
2128   Вызывает SMaterialRevisionMenu::MakeDiffMenu(ToolBar)
```

<a id="sym-1057572"></a>

## FMaterialEditor::RegisterToolBar::__anonae1c74110202

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2032 · function

```
FMaterialEditor::RegisterToolBar::__anonae1c74110202(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2032–2038

```
2031 Захват лямбды — []
2033 Объявляет — UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>();
2034 Если (SubMenuContext && SubMenuContext->MaterialEditor.IsValid())
2036   Вызывает SubMenuContext->MaterialEditor.Pin()->GenerateInheritanceMenu(InSubMenu)
```

<a id="sym-1057573"></a>

## FMaterialEditor::RegisterToolBar::__anonae1c74110302

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2049 · function

```
FMaterialEditor::RegisterToolBar::__anonae1c74110302(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2049–2054

```
2048 Захват лямбды — []
2050 Объявляет — FToolMenuSection& Section = InSubMenu->FindOrAddSection("LiveUpdateOptions");
2051 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ToggleLivePreview))
2052 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ToggleRealtimeExpressions))
2053 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().AlwaysRefreshAllPreviews))
```

<a id="sym-1057574"></a>

## FMaterialEditor::RegisterToolBar::__anonae1c74110402

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2069 · function

```
FMaterialEditor::RegisterToolBar::__anonae1c74110402(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2069–2074

```
2068 Захват лямбды — []
2070 Объявляет — FToolMenuSection& Section = InSubMenu->FindOrAddSection("General");
2071 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().CleanUnusedExpressions))
2072 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().ShowHideConnectors))
2073 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry(FMaterialEditorCommands::Get().FixupMismatchedSamplers))
```

<a id="sym-1057575"></a>

## FMaterialEditor::RegisterToolBar::__anonae1c74110502

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2085 · function

```
FMaterialEditor::RegisterToolBar::__anonae1c74110502(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2085–2092

```
2084 Захват лямбды — []
2086 Объявляет — UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>();
2087 Если (SubMenuContext && SubMenuContext->MaterialEditor.IsValid())
2089   Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(SubMenuContext->MaterialEditor.Pin());
2090   Вызывает MaterialEditor->GeneratePreviewMenuContent(InSubMenu)
```

<a id="sym-1057576"></a>

## FMaterialEditor::RegisterToolBar::__anonae1c74110602

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2108 · function

```
FMaterialEditor::RegisterToolBar::__anonae1c74110602(UToolMenu* InSubMenu)
```

Лямбда AST · строки 2108–2115

```
2107 Захват лямбды — []
2109 Объявляет — UMaterialEditorMenuContext* SubMenuContext = InSubMenu->FindContext<UMaterialEditorMenuContext>();
2110 Если (SubMenuContext && SubMenuContext->MaterialEditor.IsValid())
2112   Объявляет — TSharedPtr<FMaterialEditor> MaterialEditor = StaticCastSharedPtr<FMaterialEditor>(SubMenuContext->MaterialEditor.Pin());
2113   Вызывает MaterialEditor->MakeHideUnrelatedNodesOptionsMenu(InSubMenu)
```

<a id="sym-1057577"></a>

## FMaterialEditor::AddInheritanceMenuEntry

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2132 · function

```
void FMaterialEditor::AddInheritanceMenuEntry(FToolMenuSection & Section,const FAssetData & AssetData,bool bIsFunctionPreviewMaterial)
```

AST · строки 2132–2155

```
2134 Объявляет — FExecuteAction OpenAction;
2135 Если (bIsFunctionPreviewMaterial)
2137   Вызывает OpenAction.BindStatic(&FMaterialEditorUtilities::OnOpenFunction, AssetData)
2139 Иначе
2141   Вызывает OpenAction.BindStatic(&FMaterialEditorUtilities::OnOpenMaterial, AssetData)
2144 Объявляет — FFormatNamedArguments Args;
2145 Вызывает Args.Add(TEXT("ParentName"), FText::FromName(AssetData.AssetName))
2146 Объявляет — FText Label = FText::Format(LOCTEXT("InstanceParentName", "{ParentName}"), Args);
2148 Вызывает Section.AddEntry(FToolMenuEntry::InitMenuEntry( NAME_None, Label, LOCTEXT("OpenInEditor", "Open In Editor"), FSlateIcon(), FUIAction(OpenAction) ))
```

<a id="sym-1057578"></a>

## FMaterialEditor::GenerateInheritanceMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2157 · function

```
void FMaterialEditor::GenerateInheritanceMenu(UToolMenu * Menu)
```

AST · строки 2157–2178

```
2159 Вызывает RebuildInheritanceList()
2160 Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
2161 Вызывает Menu->SetMaxHeight(500)
2163 Если (!MaterialFunction)
2165   Объявляет — FToolMenuSection& Section = Menu->AddSection("MaterialInstances", LOCTEXT("MaterialInstances", "Material Instances"));
2166   Если (MaterialChildList.Num() == 0)
2168     Объявляет — const FText NoChildText = LOCTEXT("NoInstancesFound", "No Instances Found");
2169     Объявляет — TSharedRef<SWidget> NoChildWidget = SNew(STextBlock) .Text(NoChildText);
2171     Вызывает Section.AddEntry(FToolMenuEntry::InitWidget("NoInstancesFound", NoChildWidget, FText::GetEmpty()))
2173   Перебор — for (const FAssetData& MaterialChild : MaterialChildList)
2175     Вызывает FMaterialEditor::AddInheritanceMenuEntry(Section, MaterialChild, false)
```

<a id="sym-1057579"></a>

## FMaterialEditor::RefreshStatsMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2180 · function

```
void FMaterialEditor::RefreshStatsMaterials()
```

AST · строки 2180–2187

```
2183 Вызывает CreateDerivedMaterialInstancesPreviews()
2185 Вызывает MaterialStatsManager->SetMaterial(bStatsFromPreviewMaterial ? Material : OriginalMaterial, bStatsFromPreviewMaterial ? DerivedMaterialInstances : OriginalDerivedMaterialInstances)
2186 Вызывает MaterialStatsManager->SignalMaterialChanged()
```

<a id="sym-1057580"></a>

## FMaterialEditor::GeneratePreviewMenuContent

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2189 · function

```
void FMaterialEditor::GeneratePreviewMenuContent(UToolMenu * Menu)
```

AST · строки 2189–2237

```
2191 Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
2193 Объявляет — FToolMenuSection& QualityLevelSection = Menu->AddSection("MaterialEditorQualityPreview", LOCTEXT("MaterialQualityHeading", "Quality Level"));
2195 Вызывает QualityLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().QualityLevel_All)
2196 Вызывает QualityLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().QualityLevel_Epic)
2197 Вызывает QualityLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().QualityLevel_High)
2198 Вызывает QualityLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().QualityLevel_Medium)
2199 Вызывает QualityLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().QualityLevel_Low)
2202 Объявляет — FToolMenuSection& FeatureLevelSection = Menu->AddSection("MaterialEditorFeaturePreview", LOCTEXT("MaterialFeatureHeading", "Feature Level"));
2204 Вызывает FeatureLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().FeatureLevel_All)
2205 Вызывает FeatureLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().FeatureLevel_Mobile)
2206 Вызывает FeatureLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().FeatureLevel_SM5)
2207 Вызывает FeatureLevelSection.AddMenuEntry(FMaterialEditorCommands::Get().FeatureLevel_SM6)
2210 Объявляет — FToolMenuSection& StaticSwitchSection = Menu->AddSection("StaticSwitchPreview", LOCTEXT("StaticSwitchHeading", "Switch Params"));
2211 Объявляет — TSharedRef<SWidget> StaticSwitchCheckbox = SNew(SBox) [ SNew(SCheckBox) .IsChecked(bPreviewStaticSwitches ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged_Lambda( [this](ECheckBoxState NewState) { bPreviewStaticSwitches = (NewState == ECheckBoxState::Checked); bPreviewFeaturesChanged = true; } ) .Style(FAppStyle::Get(), "Menu.CheckBox") .ToolTipText(LOCTEXT("StaticSwitchCheckBoxToolTip", "Hide disabled nodes in the graph, according to switch params.")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("DisableInactiveSwitch", "Hide Disabled")) ] ] ];
2236 Вызывает StaticSwitchSection.AddEntry(FToolMenuEntry::InitMenuEntry("StaticSwitchCheckbox", FUIAction(), StaticSwitchCheckbox))
```

<a id="sym-1057581"></a>

## FMaterialEditor::GeneratePreviewMenuContent::__anonae1c74110702

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2217 · function

```
FMaterialEditor::GeneratePreviewMenuContent::__anonae1c74110702(ECheckBoxState NewState)
```

Лямбда AST · строки 2217–2220

```
2216 Захват лямбды — [this]
2218 Записывает в bPreviewStaticSwitches значение (NewState == ECheckBoxState::Checked)
2219 Записывает в bPreviewFeaturesChanged значение true
```

<a id="sym-1057582"></a>

## FMaterialEditor::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2239 · function

```
UMaterialInterface * FMaterialEditor::GetMaterialInterface() const
```

AST · строки 2239–2242

```
2241 Возвращает Material
```

<a id="sym-1057583"></a>

## FMaterialEditor::ApproveSetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2244 · function

```
bool FMaterialEditor::ApproveSetPreviewAsset(UObject * InAsset)
```

AST · строки 2244–2259

```
2246 Объявляет — bool bApproved = true;
2249 Если (USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(InAsset))
2251   Если (!Material->CheckMaterialUsage(MATUSAGE_SkeletalMesh))
2253     Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "Error_MaterialEditor_CantPreviewOnSkelMesh", "Can't preview on the specified skeletal mesh because the material has not been compiled with SkeletalMesh usage flag."))
2254     Записывает в bApproved значение false
2258 Возвращает bApproved
```

<a id="sym-1057584"></a>

## FMaterialEditor::GetSaveableObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2261 · function

```
void FMaterialEditor::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 2261–2271

```
2263 Если ((MaterialFunction != nullptr) && MaterialFunction->ParentFunction)
2265   Вызывает OutObjects.Add(MaterialFunction->ParentFunction)
2267 Иначе
2269   Вызывает OutObjects.Add(OriginalMaterial)
```

<a id="sym-1057585"></a>

## FMaterialEditor::SaveAsset_Execute

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2273 · function

```
void FMaterialEditor::SaveAsset_Execute()
```

AST · строки 2273–2306

```
2275 Вызывает UE_LOGF(LogMaterialEditor, Log, "Saving and Compiling material %ls", *GetEditingObjects()[0]->GetName())
2279 Объявляет — const bool bSaveSubstrateAutoConversion = OriginalMaterial && Substrate::IsSubstrateEnabled() && IsSubstrateAutoConvertedAndNotSaved(OriginalMaterial);
2280 Если (bSaveSubstrateAutoConversion)
2283   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_MaterialEditorSaveAsset", "This material has been automatically converted to be compatible with Substrate.\nSaving this material will make is no longer works when Substrate is disabled.\nWould you like to apply the changes of the modified material to the original material?\n\n{0}\n\n(Selecting 'No' will cause all changes to be lost!)"), FText::FromString(OriginalMaterialObject->GetPathName())));
2289   Если (YesNoCancelReply != EAppReturnType::Yes)
2291     Завершает вызов без значения
2295 Объявляет — const bool bUpdateSucceeded = (bMaterialDirty ? UpdateOriginalMaterial() : true);
2297 Если (bUpdateSucceeded)
2299   Если (bSaveSubstrateAutoConversion)
2301     Вызывает MarkSubstrateAutoConversionSaved(OriginalMaterial)
2304   Вызывает IMaterialEditor::SaveAsset_Execute()
```

<a id="sym-1057586"></a>

## FMaterialEditor::SaveAssetAs_Execute

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2308 · function

```
void FMaterialEditor::SaveAssetAs_Execute()
```

AST · строки 2308–2318

```
2310 Вызывает UE_LOGF(LogMaterialEditor, Log, "Saving and Compiling material %ls", *GetEditingObjects()[0]->GetName())
2312 Объявляет — const bool bUpdateSucceeded = (bMaterialDirty ? UpdateOriginalMaterial() : true);
2314 Если (bUpdateSucceeded)
2316   Вызывает IMaterialEditor::SaveAssetAs_Execute()
```

<a id="sym-1057587"></a>

## FMaterialEditor::OnRequestClose

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2320 · function

```
bool FMaterialEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 2320–2358

```
2322 Вызывает DestroyColorPicker()
2325 Если (InCloseReason == EAssetEditorCloseReason::AssetForceDeleted)
2327   Записывает в bMaterialDirty значение false
2330 Если (bMaterialDirty)
2333   Объявляет — EAppReturnType::Type YesNoCancelReply = FMessageDialog::Open(EAppMsgType::YesNoCancel, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_MaterialEditorClose", "Would you like to apply the changes of the modified material to the original material?\n{0}\n(Selecting 'No' will cause all changes to be lost!)"), FText::FromString(OriginalMaterialObject->GetPathName()) ));
2339   Выбор ветви — switch (YesNoCancelReply)
2341     Ветка EAppReturnType::Yes
2343       Вызывает UpdateOriginalMaterial()
2344       Выходит из ближайшего цикла или switch — break;
2346     Ветка EAppReturnType::No
2348       Записывает в bMaterialDirty значение false
2349       Выходит из ближайшего цикла или switch — break;
2351     Ветка EAppReturnType::Cancel
2353       Возвращает false
2357 Возвращает true
```

<a id="sym-1057588"></a>

## FMaterialEditor::AddGraphEditorPinActionsToContextMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2360 · function

```
void FMaterialEditor::AddGraphEditorPinActionsToContextMenu(FToolMenuSection & InSection) const
```

AST · строки 2360–2432

```
2364 Объявляет — FToolUIAction PromoteToParameterAction;
2365 Записывает в PromoteToParameterAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &FMaterialEditor::OnPromoteToParameter)
2366 Записывает в PromoteToParameterAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &FMaterialEditor::OnCanPromoteToParameter)
2368 Объявляет — TSharedPtr<FUICommandInfo> PromoteToParameterCommand = FMaterialEditorCommands::Get().PromoteToParameter;
2369 Вызывает InSection.AddMenuEntry( PromoteToParameterCommand->GetCommandName(), PromoteToParameterCommand->GetLabel(), PromoteToParameterCommand->GetDescription(), PromoteToParameterCommand->GetIcon(), PromoteToParameterAction )
2380 Объявляет — FToolUIAction ResetToDefaultAction;
2381 Записывает в ResetToDefaultAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &FMaterialEditor::OnResetToDefault)
2382 Записывает в ResetToDefaultAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &FMaterialEditor::OnCanResetToDefault)
2384 Объявляет — TSharedPtr<FUICommandInfo> ResetToDefaultCommand = FMaterialEditorCommands::Get().ResetToDefault;
2385 Вызывает InSection.AddMenuEntry( ResetToDefaultCommand->GetCommandName(), ResetToDefaultCommand->GetLabel(), ResetToDefaultCommand->GetDescription(), ResetToDefaultCommand->GetIcon(), ResetToDefaultAction )
2396 Объявляет — FToolUIAction DeletePinAction;
2397 Записывает в DeletePinAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &FMaterialEditor::OnDeletePin)
2398 Записывает в DeletePinAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &FMaterialEditor::OnCanDeletePin)
2400 Объявляет — TSharedPtr<FUICommandInfo> DeletePinCommand = FMaterialEditorCommands::Get().DeletePin;
2401 Вызывает InSection.AddMenuEntry( DeletePinCommand->GetCommandName(), DeletePinCommand->GetLabel(), DeletePinCommand->GetDescription(), DeletePinCommand->GetIcon(), DeletePinAction )
2412 Объявляет — auto AddSubstrateContextualMenu = [&](TSharedPtr<FUICommandInfo> CreateNodeCommand, ESubstrateNodeForPin SubstrateNodeForPin) { FToolUIAction CreateNodeAction; CreateNodeAction.ExecuteAction = FToolMenuExecuteAction::CreateSP(this, &FMaterialEditor::OnCreateSubstrateNodeForPin, SubstrateNodeForPin); CreateNodeAction.IsActionVisibleDelegate = FToolMenuIsActionButtonVisible::CreateSP(this, &FMaterialEditor::OnCanCreateSubstrateNodeForPin, SubstrateNodeForPin); InSection.AddMenuEntry( CreateNodeCommand->GetCommandName(), CreateNodeCommand->GetLabel(), CreateNodeCommand->GetDescription(), CreateNodeCommand->GetIcon(), CreateNodeAction ); };
2426 Вызывает AddSubstrateContextualMenu(FMaterialEditorCommands::Get().CreateSlabNode, ESubstrateNodeForPin::Slab)
2427 Вызывает AddSubstrateContextualMenu(FMaterialEditorCommands::Get().CreateHorizontalMixNode, ESubstrateNodeForPin::HorizontalMix)
2428 Вызывает AddSubstrateContextualMenu(FMaterialEditorCommands::Get().CreateVerticalLayerNode, ESubstrateNodeForPin::VerticalLayer)
2429 Вызывает AddSubstrateContextualMenu(FMaterialEditorCommands::Get().CreateWeightNode, ESubstrateNodeForPin::Weight)
2430 Вызывает AddSubstrateContextualMenu(FMaterialEditorCommands::Get().CreateSelectNode, ESubstrateNodeForPin::Select)
```

<a id="sym-1057589"></a>

## FMaterialEditor::AddGraphEditorPinActionsToContextMenu::__anonae1c74110802

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2413 · function

```
FMaterialEditor::AddGraphEditorPinActionsToContextMenu::__anonae1c74110802(TSharedPtr<FUICommandInfo> CreateNodeCommand, ESubstrateNodeForPin SubstrateNodeForPin)
```

Лямбда AST · строки 2413–2425

```
2412 Захват лямбды — [&]
2414 Объявляет — FToolUIAction CreateNodeAction;
2415 Записывает в CreateNodeAction.ExecuteAction значение FToolMenuExecuteAction::CreateSP(this, &FMaterialEditor::OnCreateSubstrateNodeForPin, SubstrateNodeForPin)
2416 Записывает в CreateNodeAction.IsActionVisibleDelegate значение FToolMenuIsActionButtonVisible::CreateSP(this, &FMaterialEditor::OnCanCreateSubstrateNodeForPin, SubstrateNodeForPin)
2418 Вызывает InSection.AddMenuEntry( CreateNodeCommand->GetCommandName(), CreateNodeCommand->GetLabel(), CreateNodeCommand->GetDescription(), CreateNodeCommand->GetIcon(), CreateNodeAction )
```

<a id="sym-1057590"></a>

## FMaterialEditor::MatchesContext

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2434 · function

```
bool FMaterialEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

AST · строки 2434–2462

```
2436 Перебор — for (const TPair<UObject*, FTransactionObjectEvent>& TransactionObjectContext : TransactionObjectContexts)
2438   Объявляет — UObject* Object = TransactionObjectContext.Get<0>();
2441   Объявляет — bool bIsMaterialRelatedObject = Object->IsA<UMaterialInterface>() || Object->IsA<UMaterialEditorOnlyData>() || Object->IsA<UMaterialExpression>() || Object->IsA<UMaterialGraph>() || Object->IsA<UMaterialFunctionInterface>() || Object->IsA<UMaterialEditingLibrary>() || Object->IsA<UMaterialEditorSettings>() || Object->IsA<UMaterialEditorInstanceConstant>() || Object->IsA<UMaterialEditorMenuContext>() || Object->IsA<UMaterialEditorOptions>() || Object->IsA<UMaterialParameterCollection>() || Object->IsA<UMaterialParameterCollectionInstance>();
2455   Если (bIsMaterialRelatedObject)
2457     Возвращает true
2461 Возвращает false
```

<a id="sym-1057591"></a>

## FMaterialEditor::DrawMessages

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2464 · function

```
void FMaterialEditor::DrawMessages(FViewport * InViewport,FCanvas * Canvas)
```

AST · строки 2464–2499

```
2466 Если ( PreviewExpression != NULL )
2468   Вызывает Canvas->PushAbsoluteTransform( FTranslationMatrix(FVector::ZeroVector ) )
2471   Объявляет — FString Name = FString::Printf( TEXT("Previewing: %s"), *PreviewExpression->GetName() );
2474   Объявляет — const FIntPoint TileSize( InViewport->GetSizeXY().X / Canvas->GetDPIScale(), 25);
2476   Объявляет — const FColor PreviewColor( 70,100,200 );
2477   Объявляет — const FColor FontColor( 255,255,128 );
2479   Объявляет — UFont* FontToUse = GEditor->EditorFont;
2481   Вызывает Canvas->DrawTile( 0.0f, 0.0f, TileSize.X, TileSize.Y, 0.0f, 0.0f, 0.0f, 0.0f, PreviewColor )
2483   Объявляет — int32 XL, YL;
2484   Вызывает StringSize( FontToUse, XL, YL, *Name )
2485   Если ( XL > TileSize.X )
2488     Записывает в Name значение TEXT("Previewing")
2489     Вызывает StringSize( FontToUse, XL, YL, *Name )
2493   Объявляет — const FIntPoint StringPos( (TileSize.X-XL)/2, ((TileSize.Y-YL)/2)+1 );
2495   Вызывает Canvas->DrawShadowedString( StringPos.X, StringPos.Y, *Name, FontToUse, FontColor )
2497   Вызывает Canvas->PopTransform()
```

<a id="sym-1057592"></a>

## FMaterialEditor::RecenterEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2501 · function

```
void FMaterialEditor::RecenterEditor()
```

AST · строки 2501–2553

```
2503 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
2504 Если (!FocusedGraphEd)
2506   Завершает вызов без значения
2509 Объявляет — UEdGraphNode* FocusNode = NULL;
2511 Если (MaterialFunction)
2513   Объявляет — bool bSetPreviewExpression = false;
2514   Объявляет — UMaterialExpressionFunctionOutput* FirstOutput = NULL;
2515   Цикл — for (int32 ExpressionIndex = Material->GetExpressions().Num() - 1; ExpressionIndex >= 0; ExpressionIndex--)
2517     Объявляет — UMaterialExpression* Expression = Material->GetExpressions()[ExpressionIndex];
2519     Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression);
2520     Если (FunctionOutput)
2522       Записывает в FirstOutput значение FunctionOutput
2523       Если (FunctionOutput->bLastPreviewed)
2525         Записывает в bSetPreviewExpression значение true
2526         Записывает в FocusNode значение FunctionOutput->GraphNode
2531   Если (!bSetPreviewExpression && FirstOutput)
2533     Записывает в FocusNode значение FirstOutput->GraphNode
2536 Иначе
2538   Записывает в FocusNode значение Material->MaterialGraph->RootNode
2541 Если (FocusNode)
2543   Вызывает JumpToNode(FocusNode)
2545 Иначе
2548   Объявляет — FVector2f CurrLocation;
2549   Объявляет — float CurrZoomLevel;
2550   Вызывает FocusedGraphEd->GetViewLocation(CurrLocation, CurrZoomLevel)
2551   Вызывает FocusedGraphEd->SetViewLocation(FVector2f::ZeroVector, CurrZoomLevel)
```

<a id="sym-1057593"></a>

## FMaterialEditor::SetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2555 · function

```
bool FMaterialEditor::SetPreviewAsset(UObject * InAsset)
```

AST · строки 2555–2562

```
2557 Если (PreviewViewport.IsValid())
2559   Возвращает PreviewViewport->SetPreviewAsset(InAsset)
2561 Возвращает false
```

<a id="sym-1057594"></a>

## FMaterialEditor::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2564 · function

```
bool FMaterialEditor::SetPreviewAssetByName(const TCHAR * InAssetName)
```

AST · строки 2564–2571

```
2566 Если (PreviewViewport.IsValid())
2568   Возвращает PreviewViewport->SetPreviewAssetByName(InAssetName)
2570 Возвращает false
```

<a id="sym-1057595"></a>

## FMaterialEditor::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2573 · function

```
void FMaterialEditor::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

AST · строки 2573–2599

```
2575 Если (Material->IsUIMaterial())
2577   Если (PreviewUIViewport.IsValid())
2579     Вызывает PreviewUIViewport->SetPreviewMaterial(InMaterialInterface)
2582   Если (PreviewViewport.IsValid())
2584     Вызывает PreviewViewport->SetPreviewMaterial(nullptr)
2587 Иначе
2589   Если (PreviewUIViewport.IsValid())
2591     Вызывает PreviewUIViewport->SetPreviewMaterial(nullptr)
2594   Если (PreviewViewport.IsValid())
2596     Вызывает PreviewViewport->SetPreviewMaterial(InMaterialInterface)
```

<a id="sym-1057596"></a>

## FMaterialEditor::RefreshPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2601 · function

```
void FMaterialEditor::RefreshPreviewViewport()
```

AST · строки 2601–2608

```
2603 Если (PreviewViewport.IsValid())
2605   Вызывает UpdatePreviewCustomPrimitiveData()
2606   Вызывает PreviewViewport->RefreshViewport()
```

<a id="sym-1057597"></a>

## FMaterialEditor::UpdatePreviewCustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2610 · function

```
void FMaterialEditor::UpdatePreviewCustomPrimitiveData()
```

AST · строки 2610–2622

```
2612 Если (!PreviewViewport.IsValid() || !PreviewViewport->PreviewMeshComponent || !Material)
2614   Завершает вызов без значения
2617 Объявляет — UPrimitiveComponent* PreviewComponent = PreviewViewport->PreviewMeshComponent;
2619 Вызывает PreviewComponent->ResetCustomPrimitiveData()
2620 Вызывает PreviewComponent->SetCustomPrimitiveDataFloatArray(0, CustomPrimitiveDataFloats)
2621 Вызывает PreviewComponent->MarkRenderStateDirty()
```

<a id="sym-1057598"></a>

## FMaterialEditor::LoadEditorSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2624 · function

```
void FMaterialEditor::LoadEditorSettings()
```

AST · строки 2624–2655

```
2626 Записывает в EditorOptions значение UMaterialEditorOptions::Get()
2628 Если (EditorOptions->bHideUnusedConnectorsSetting)
2628   Вызывает OnHideConnectors()
2629 Если (bLivePreview != EditorOptions->bLivePreviewUpdate)
2631   Вызывает ToggleLivePreview()
2633 Если (EditorOptions->bAlwaysRefreshAllPreviews)
2633   Вызывает OnAlwaysRefreshAllPreviews()
2634 Если (EditorOptions->bRealtimeExpressionViewport)
2634   Вызывает ToggleRealTimeExpressions()
2636 Если ( PreviewViewport.IsValid() )
2638   Если (EditorOptions->bRealtimeMaterialViewport && PreviewViewport->GetViewportClient())
2640     Вызывает PreviewViewport->GetViewportClient()->SetRealtime(true)
2644 Если (EditorOptions->bHideUnrelatedNodes)
2646   Вызывает ToggleHideUnrelatedNodes()
2650 Если (!SetPreviewAssetByName(*Material->PreviewMesh.ToString()))
2653   Вызывает SetPreviewAsset(EditorOptions->GetPreviewMesh())
```

<a id="sym-1057599"></a>

## FMaterialEditor::SaveEditorSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2657 · function

```
void FMaterialEditor::SaveEditorSettings()
```

AST · строки 2657–2672

```
2660 Вызывает check( PreviewViewport.IsValid() )
2662 Если ( EditorOptions )
2664   Записывает в EditorOptions->bRealtimeMaterialViewport значение PreviewViewport->IsRealtime()
2665   Записывает в EditorOptions->bHideUnusedConnectorsSetting значение IsOnHideConnectorsChecked()
2666   Записывает в EditorOptions->bAlwaysRefreshAllPreviews значение IsOnAlwaysRefreshAllPreviews()
2667   Записывает в EditorOptions->bRealtimeExpressionViewport значение IsToggleRealTimeExpressionsChecked()
2668   Записывает в EditorOptions->bLivePreviewUpdate значение IsToggleLivePreviewChecked()
2669   Записывает в EditorOptions->bHideUnrelatedNodes значение bHideUnrelatedNodes
2670   Вызывает EditorOptions->SaveConfig()
```

<a id="sym-1057600"></a>

## FMaterialEditor::RegenerateCodeView

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2674 · function

```
void FMaterialEditor::RegenerateCodeView(bool bForce)
```

AST · строки 2674–2683

```
2676 Если (!bLivePreview && !bForce)
2679   Завершает вызов без значения
2682 Вызывает MaterialStatsManager->SignalMaterialChanged()
```

<a id="sym-1057601"></a>

## FMaterialEditor::UpdatePreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2685 · function

```
void FMaterialEditor::UpdatePreviewMaterial(bool bForce)
```

AST · строки 2685–2762

```
2687 Если (!bLivePreview && !bForce)
2690   Завершает вызов без значения
2693 Записывает в bStatsFromPreviewMaterial значение true
2695 Если (ExpressionPreviewMaterial)
2697   Вызывает ExpressionPreviewMaterial->UpdateCachedExpressionData()
2698   Если (PreviewExpression)
2700     Вызывает PreviewExpression->ConnectToPreviewMaterial(ExpressionPreviewMaterial, 0)
2704 Если (PreviewExpression)
2706   Вызывает check(ExpressionPreviewMaterial)
2710   Вызывает ExpressionPreviewMaterial->AssignExpressionCollection(Material->GetExpressionCollection())
2711   Записывает в ExpressionPreviewMaterial->bEnableNewHLSLGenerator значение Material->IsUsingNewHLSLGenerator()
2713   Если (MaterialFunction)
2715     Записывает в ExpressionPreviewMaterial->BlendMode значение MaterialFunction->PreviewBlendMode
2718   Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
2719   Вызывает UpdateContext.AddMaterial(ExpressionPreviewMaterial)
2722   Вызывает ExpressionPreviewMaterial->PreEditChange( NULL )
2723   Вызывает ExpressionPreviewMaterial->PostEditChange()
2727 Объявляет — FMaterialUpdateContext UpdateContext(FMaterialUpdateContext::EOptions::SyncWithRenderingThread);
2728 Вызывает UpdateContext.AddMaterial(Material)
2731 Вызывает Material->PreEditChange(NULL)
2732 Вызывает Material->PostEditChange()
2735 Вызывает Material->MaterialGraph->UpdatePinTypes()
2737 Если (!PreviewExpression)
2739   Вызывает UpdateStatsMaterials()
2742   Записывает в ExpressionPreviewMaterial значение NULL
2745 Если (DerivedMaterialInstances.IsEmpty())
2747   Вызывает CreateDerivedMaterialInstancesPreviews()
2750 Если (MaterialFunction && ExpressionPreviewMaterial)
2752   Вызывает MaterialStatsManager->SetMaterial(ExpressionPreviewMaterial, bStatsFromPreviewMaterial ? DerivedMaterialInstances : OriginalDerivedMaterialInstances)
2754 Иначе
2756   Вызывает MaterialStatsManager->SetMaterial(bStatsFromPreviewMaterial ? Material : OriginalMaterial, bStatsFromPreviewMaterial ? DerivedMaterialInstances : OriginalDerivedMaterialInstances)
2758 Вызывает MaterialStatsManager->SignalMaterialChanged()
2761 Вызывает RefreshPreviewViewport()
```

<a id="sym-1057602"></a>

## FMaterialEditor::UpdateOriginalMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 2764 · function

```
bool FMaterialEditor::UpdateOriginalMaterial()
```

AST · строки 2764–3019

```
2766 Если (MaterialStatsManager->GetProvideDerivedMIFlag())
2768   Вызывает MaterialStatsManager->CacheAndCompilePendingShaders()
2771 Объявляет — TArray<FText> Errors;
2772 Объявляет — bool bBaseMaterialFailsToCompile = false;
2774 Объявляет — EShaderPlatform EditorPreviewPlatform = GEditor->PreviewPlatform.GetShaderPlatform();
2775 Записывает в EditorPreviewPlatform значение EditorPreviewPlatform == GMaxRHIShaderPlatform ? EShaderPlatform::SP_NumPlatforms : EditorPreviewPlatform
2776 Объявляет — EShaderPlatform ShaderPlatformsToTest[] = {GMaxRHIShaderPlatform, EditorPreviewPlatform};
2779 Перебор — for (EShaderPlatform ShaderPlatform : ShaderPlatformsToTest)
2781   Если (!FDataDrivenShaderPlatformInfo::IsValid(ShaderPlatform))
2783     Переходит к следующей итерации — continue;
2786   Объявляет — FMaterialResource* CurrentResource = Material->GetMaterialResource(ShaderPlatform);
2787   Если (CurrentResource && CurrentResource->GetCompileErrors().Num() > 0 )
2789     Вызывает Errors.Push(FText::Format(NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInMaterial_ListEntryFeatureLevel", "- At Shader Platform {0}."), FText::FromString(*FDataDrivenShaderPlatformInfo::GetName(ShaderPlatform).ToString())))
2790     Записывает в bBaseMaterialFailsToCompile значение true
2795 Объявляет — const auto& PlatformList = MaterialStatsManager->GetPlatformsDB();
2796 Перебор — for (const auto& Pair : PlatformList)
2798   Объявляет — const auto& PlatformPtr = Pair.Value;
2799   Если (PlatformPtr->IsPresentInGrid())
2801     Цикл — for (int32 QualityLevel = 0; QualityLevel < EMaterialQualityLevel::Num; ++QualityLevel)
2803       Объявляет — const auto& PlatformData = PlatformPtr->GetPlatformData((EMaterialQualityLevel::Type)QualityLevel);
2804       Цикл — for (int32 InstanceIndex = 0; InstanceIndex < PlatformData.Instances.Num(); ++InstanceIndex)
2806         Объявляет — const FMaterialResource* CurrentResource = PlatformData.Instances[InstanceIndex].MaterialResourcesStats;
2807         Если (CurrentResource && CurrentResource->GetCompileErrors().Num() > 0)
2809           Объявляет — const auto& PlatformName = MaterialStatsManager->GetPlatformName(Pair.Key);
2810           Объявляет — const auto& AssetName = MaterialStatsManager->GetMaterialName(InstanceIndex);
2811           Объявляет — const FString QualityName = FMaterialStatsUtils::MaterialQualityToShortString((EMaterialQualityLevel::Type)QualityLevel);
2813           Если (InstanceIndex == 0)
2815             Вызывает Errors.Push(FText::Format(NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInMaterial_ListEntryMaterial", "- For platform {0} at quality level {1}."), FText::FromName(PlatformName), FText::FromString(QualityName)))
2817           Иначе
2819             Вызывает Errors.Push(FText::Format(NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInMaterial_ListEntryDerivedMaterial", "- Material instance {0} for platform {1} at quality level {2}."), FText::FromString(*AssetName), FText::FromName(PlatformName), FText::FromString(QualityName)))
2827 Если (Errors.Num() > 0)
2829   Объявляет — const FText JoinedErrors = FText::Join(FText::FromString(TEXT("\n")), Errors);
2830   Если (Material->bUsedAsSpecialEngineMaterial && bBaseMaterialFailsToCompile)
2832     Объявляет — FSuppressableWarningDialog::FSetupInfo Info( FText::Format(NSLOCTEXT("UnrealEd", "Error_CompileErrorsInDefaultMaterial", "The current material has the following compilation errors:\n{0}\nThis material is a Default Material which must be available as a code fallback at all times, compilation errors are not allowed."), JoinedErrors), NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInDefaultMaterial_Title", "Error: Compilation errors in Default Material"), "Error_CompileErrorsInDefaultMaterial");
2835     Записывает в Info.ConfirmText значение NSLOCTEXT("ModalDialogs", "CompileErrorsInDefaultMaterialOk", "Ok")
2836     Записывает в Info.DialogMode значение FSuppressableWarningDialog::EMode::DontPersistSuppressionAcrossSessions
2837     Записывает в Info.WrapMessageAt значение 0.0f
2839     Объявляет — FSuppressableWarningDialog CompileErrors(Info);
2840     Вызывает CompileErrors.ShowModal()
2841     Возвращает false
2843   Иначе
2845     Объявляет — FSuppressableWarningDialog::FSetupInfo Info( FText::Format(NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInMaterial", "The current material has the following compilation errors:\n{0}\nAre you sure you wish to continue?"), JoinedErrors), NSLOCTEXT("UnrealEd", "Warning_CompileErrorsInMaterial_Title", "Warning: Compilation errors in this Material" ), "Warning_CompileErrorsInMaterial");
2848     Записывает в Info.ConfirmText значение NSLOCTEXT("ModalDialogs", "CompileErrorsInMaterialConfirm", "Continue")
2849     Записывает в Info.CancelText значение NSLOCTEXT("ModalDialogs", "CompileErrorsInMaterialCancel", "Abort")
2850     Записывает в Info.DialogMode значение FSuppressableWarningDialog::EMode::DontPersistSuppressionAcrossSessions
2851     Записывает в Info.WrapMessageAt значение 0.0f
2853     Объявляет — FSuppressableWarningDialog CompileErrorsWarning( Info );
2854     Если (CompileErrorsWarning.ShowModal() == FSuppressableWarningDialog::Cancel)
2856       Возвращает false
2862 Вызывает Material->MaterialGraph->LinkMaterialExpressionsFromGraph()
2866 Вызывает FlushShaderFileCache()
2870 Вызывает UpdatePreviewMaterial(true)
2871 Вызывает RegenerateCodeView(true)
2873 Объявляет — const FScopedBusyCursor BusyCursor;
2875 Объявляет — const FText LocalizedMaterialEditorApply = NSLOCTEXT("UnrealEd", "ToolTip_MaterialEditorApply", "Apply changes to original material and its use in the world.");
2876 Вызывает GWarn->BeginSlowTask( LocalizedMaterialEditorApply, true )
2877 Вызывает GWarn->StatusUpdate( 1, 1, LocalizedMaterialEditorApply )
2880 Если (MaterialFunction)
2883   Вызывает MaterialFunction->AssignExpressionCollection(Material->GetExpressionCollection())
2886   Объявляет — UThumbnailInfo* OriginalThumbnailInfo = MaterialFunction->ParentFunction->ThumbnailInfo;
2887   Объявляет — UThumbnailInfo* ThumbnailInfo = MaterialFunction->ThumbnailInfo;
2888   Записывает в MaterialFunction->ParentFunction->ThumbnailInfo значение NULL
2889   Записывает в MaterialFunction->ThumbnailInfo значение NULL
2892   Объявляет — const TMap<FName, FString>* MetaData = FMetaData::GetMapForObject(MaterialFunction->ParentFunction);
2895   Записывает в MaterialFunction->ParentFunction значение (UMaterialFunction*)StaticDuplicateObject( MaterialFunction, MaterialFunction->ParentFunction->GetOuter(), MaterialFunction->ParentFunction->GetFName(), RF_AllFlags, MaterialFunction->ParentFunction->GetClass())
2903   Записывает в MaterialFunction->ParentFunction->ThumbnailInfo значение OriginalThumbnailInfo
2904   Записывает в MaterialFunction->ThumbnailInfo значение ThumbnailInfo
2907   Если (MetaData)
2909     Объявляет — FMetaData& PackageMetaData = MaterialFunction->ParentFunction->GetPackage()->GetMetaData();
2910     Вызывает PackageMetaData.SetObjectValues(MaterialFunction->ParentFunction, *MetaData)
2914   Вызывает MaterialFunction->ParentFunction->SetFlags( RF_Standalone )
2916   Перебор — for (UMaterialExpression* CurrentExpression : MaterialFunction->ParentFunction->GetExpressions())
2918     Вызывает ensureMsgf(CurrentExpression, TEXT("Invalid expression whilst saving material function."))
2921     Если (CurrentExpression)
2923       Записывает в CurrentExpression->Material значение NULL
2924       Записывает в CurrentExpression->Function значение MaterialFunction->ParentFunction
2927   Перебор — for (UMaterialExpressionComment* CurrentExpression : MaterialFunction->ParentFunction->GetEditorComments())
2929     Вызывает ensureMsgf(CurrentExpression, TEXT("Invalid comment whilst saving material function."))
2932     Если (CurrentExpression)
2934       Записывает в CurrentExpression->Material значение NULL
2935       Записывает в CurrentExpression->Function значение MaterialFunction->ParentFunction
2940   Записывает в bMaterialDirty значение false
2941   Записывает в bStatsFromPreviewMaterial значение false
2945   Записывает в MaterialFunction->ParentFunction->bExposeToLibrary значение MaterialFunction->bExposeToLibrary
2947   Вызывает UMaterialEditingLibrary::UpdateMaterialFunction(MaterialFunction->ParentFunction, Material)
2950 Иначе
2952   Объявляет — FNavigationLockContext NavUpdateLock(ENavigationLockReason::MaterialUpdate);
2956   Если ( OriginalMaterial->IsSelected() )
2958     Вызывает GEditor->GetSelectedObjects()->Deselect( OriginalMaterial )
2962   Объявляет — UThumbnailInfo* OriginalThumbnailInfo = OriginalMaterial->ThumbnailInfo;
2963   Объявляет — UThumbnailInfo* ThumbnailInfo = Material->ThumbnailInfo;
2964   Записывает в OriginalMaterial->ThumbnailInfo значение NULL
2965   Записывает в Material->ThumbnailInfo значение NULL
2968   Объявляет — const TMap<FName, FString>* MetaData = FMetaData::GetMapForObject(OriginalMaterial);
2971   Вызывает UMaterial::ForceNoCompilationInPostLoad(true)
2975   Вызывает ResetLoaders(OriginalMaterial->GetPackage())
2980   Объявляет — TGuardValue<ITransaction*> SuppressTransaction(GUndo, nullptr);
2981   Записывает в OriginalMaterial значение (UMaterial*)StaticDuplicateObject( Material, OriginalMaterial->GetOuter(), OriginalMaterial->GetFName(), RF_AllFlags, OriginalMaterial->GetClass())
2987   Вызывает UMaterial::ForceNoCompilationInPostLoad(false)
2990   Записывает в OriginalMaterial->ThumbnailInfo значение OriginalThumbnailInfo
2991   Записывает в Material->ThumbnailInfo значение ThumbnailInfo
2994   Если (MetaData)
2996     Объявляет — FMetaData& PackageMetaData = OriginalMaterial->GetPackage()->GetMetaData();
2997     Вызывает PackageMetaData.SetObjectValues(OriginalMaterial, *MetaData)
3001   Записывает в OriginalMaterialObject значение OriginalMaterial
3004   Вызывает OriginalMaterial->SetFlags( RF_Standalone )
3007   Записывает в OriginalMaterial->bUsedAsSpecialEngineMaterial значение Material->bUsedAsSpecialEngineMaterial
3009   Вызывает UMaterialEditingLibrary::RecompileMaterial(OriginalMaterial)
3012   Записывает в bMaterialDirty значение false
3013   Записывает в bStatsFromPreviewMaterial значение false
3016 Вызывает GWarn->EndSlowTask()
3018 Возвращает true
```

<a id="sym-1057603"></a>

## FMaterialEditor::OnMessageLogLinkActivated

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3021 · function

```
void FMaterialEditor::OnMessageLogLinkActivated(const class TSharedRef<IMessageToken> & Token)
```

AST · строки 3021–3055

```
3023 Объявляет — const TSharedRef<FUObjectToken> UObjectToken = StaticCastSharedRef<FUObjectToken>(Token);
3024 Если (UObjectToken->GetObject().IsValid())
3026   Объявляет — UMaterialExpression* Expression = Cast<UMaterialExpression>(UObjectToken->GetObject().Get());
3027   Если (UObject* MaterialOrFunction = Expression->GetAssetOwner())
3029     Объявляет — UAssetEditorSubsystem* AssetEditor = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
3030     Если (AssetEditor->OpenEditorForAsset(MaterialOrFunction))
3032       Объявляет — FMaterialEditor* TargetEditor = static_cast<FMaterialEditor*>(AssetEditor->FindEditorForAsset(MaterialOrFunction, true));
3033       Вызывает checkf(TargetEditor, TEXT("Could not find Editor for Asset: %s"), *(MaterialOrFunction->GetFName().ToString()))
3035       Объявляет — FMaterialExpressionCollection& Collection = Expression->Function ? TargetEditor->MaterialFunction->GetEditorOnlyData()->ExpressionCollection : TargetEditor->Material->GetEditorOnlyData()->ExpressionCollection;
3038       Перебор — for (const TObjectPtr<UMaterialExpression>& EditorExpression : Collection.Expressions)
3040         Если (EditorExpression->MaterialExpressionGuid == Expression->MaterialExpressionGuid && EditorExpression->MaterialExpressionEditorX == Expression->MaterialExpressionEditorX && EditorExpression->MaterialExpressionEditorY == Expression->MaterialExpressionEditorY && EditorExpression->GetName() == Expression->GetName())
3045           Если (EditorExpression->GraphNode)
3047             Вызывает TargetEditor->JumpToNode(EditorExpression->GraphNode)
3048             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1057604"></a>

## FMaterialEditor::UpdateMaterialInfoLog

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3057 · function

```
void FMaterialEditor::UpdateMaterialInfoLog()
```

AST · строки 3057–3186

```
3059 Объявляет — bool bForceDisplay = false;
3060 Объявляет — TArray< TSharedRef<class FTokenizedMessage> > Messages;
3062 Объявляет — TArray<TSharedPtr<FMaterialInfo>> TempMaterialInfoList;
3064 Объявляет — ERHIFeatureLevel::Type FeatureLevelsToDisplay[2];
3065 Объявляет — int32 NumFeatureLevels = 0;
3067 Записывает в FeatureLevelsToDisplay[NumFeatureLevels++] значение GMaxRHIFeatureLevel
3069 Объявляет — UMaterial* MaterialForStats = bStatsFromPreviewMaterial ? Material : OriginalMaterial;
3071 Цикл — for (int32 i = 0; i < NumFeatureLevels; ++i)
3073   Объявляет — TArray<FString> CompileErrors;
3074   Объявляет — TArray<UMaterialExpression*> FailingExpression;
3076   Объявляет — ERHIFeatureLevel::Type FeatureLevel = FeatureLevelsToDisplay[i];
3077   Объявляет — const FMaterialResource* MaterialResource = MaterialForStats->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(FeatureLevel));
3079   Если (MaterialResource == nullptr)
3081     Переходит к следующей итерации — continue;
3084   Записывает в CompileErrors значение MaterialResource->GetCompileErrors()
3085   Записывает в FailingExpression значение MaterialResource->GetErrorExpressions()
3088   Если (CompileErrors.Num() == 0 && (!MaterialFunction || MaterialFunction->GetMaterialFunctionUsage() != EMaterialFunctionUsage::Default))
3090     Объявляет — TArray<FMaterialStatsUtils::FShaderInstructionsInfo> Results;
3091     Объявляет — TArray<FMaterialStatsUtils::FShaderInstructionsInfo> EmptyMaterialResults;
3092     Вызывает FMaterialStatsUtils::GetRepresentativeInstructionCounts(Results, MaterialResource)
3095     Объявляет — bool bBuiltinStats = false;
3096     Объявляет — const FMaterialResource* EmptyMaterialResource = EmptyMaterial ? EmptyMaterial->GetMaterialResource(GetFeatureLevelShaderPlatform_Checked(FeatureLevel)) : nullptr;
3097     Если (bShowBuiltinStats && bStatsFromPreviewMaterial && EmptyMaterialResource && Results.Num() > 0)
3099       Вызывает FMaterialStatsUtils::GetRepresentativeInstructionCounts(EmptyMaterialResults, EmptyMaterialResource)
3101       Если (EmptyMaterialResults.Num() > 0)
3104         Если (ensure(Results.Num() == EmptyMaterialResults.Num()))
3106           Записывает в bBuiltinStats значение true
3112   Объявляет — FString FeatureLevelName;
3113   Вызывает GetFeatureLevelName(FeatureLevel,FeatureLevelName)
3114   Цикл — for(int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
3116     Объявляет — const FString ErrorString = FString::Printf(TEXT("[%s] %s"), *FeatureLevelName, *CompileErrors[ErrorIndex]);
3117     Вызывает TempMaterialInfoList.Add(MakeShareable(new FMaterialInfo(ErrorString, FLinearColor::Red)))
3118     Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create( EMessageSeverity::Error );
3119     Объявляет — bool bHyperlinkAdded = false;
3121     Если (FailingExpression.Num() && ensure(FailingExpression.Num() == CompileErrors.Num()) && FailingExpression[ErrorIndex])
3123       Вызывает Line->SetMessageLink(FUObjectToken::Create(FailingExpression[ErrorIndex]))
3125       Объявляет — const FString& CompilerError = CompileErrors[ErrorIndex];
3126       Объявляет — int32 NodeNameEndPos = INDEX_NONE;
3129       Если (CompilerError.FindChar(L')', NodeNameEndPos))
3131         Записывает в bHyperlinkAdded значение true
3132         Вызывает Line->AddToken(FTextToken::Create(FText::FromString(FeatureLevelName)))
3134         Объявляет — const FString NodeName = CompilerError.Left(NodeNameEndPos + 1);
3135         Объявляет — const FString ErrorBody = CompilerError.RightChop(NodeNameEndPos + 2);
3137         Вызывает Line->AddToken(FUObjectToken::Create(FailingExpression[ErrorIndex], FText::FromString(NodeName)))
3138         Вызывает Line->AddToken(FTextToken::Create(FText::FromString(ErrorBody)))
3142     Если (!bHyperlinkAdded)
3144       Вызывает Line->AddToken(FTextToken::Create(FText::FromString(ErrorString)))
3147     Вызывает Messages.Add(Line)
3148     Записывает в bForceDisplay значение true
3152 Объявляет — bool bNeedsRefresh = false;
3153 Если (TempMaterialInfoList.Num() != MaterialInfoList.Num())
3155   Записывает в bNeedsRefresh значение true
3158 Цикл — for (int32 Index = 0; !bNeedsRefresh && Index < TempMaterialInfoList.Num(); ++Index)
3160   Если (TempMaterialInfoList[Index]->Color != MaterialInfoList[Index]->Color)
3162     Записывает в bNeedsRefresh значение true
3163     Выходит из ближайшего цикла или switch — break;
3166   Если (TempMaterialInfoList[Index]->Text != MaterialInfoList[Index]->Text)
3168     Записывает в bNeedsRefresh значение true
3169     Выходит из ближайшего цикла или switch — break;
3173 Если (bNeedsRefresh)
3175   Записывает в MaterialInfoList значение TempMaterialInfoList
3177   Объявляет — auto Listing = MaterialStatsManager->GetOldStatsListing();
3178   Вызывает Listing->ClearMessages()
3179   Вызывает Listing->AddMessages(Messages)
3181   Если (bForceDisplay)
3183     Вызывает TabManager->TryInvokeTab(MaterialStatsManager->GetGridOldStatsTabName())
```

<a id="sym-1057605"></a>

## FMaterialEditor::UpdateMaterialPlatformStats

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3188 · function

```
void FMaterialEditor::UpdateMaterialPlatformStats()
```

AST · строки 3188–3291

```
3191 Если (MaterialFunction)
3193   Завершает вызов без значения
3196 Объявляет — UMaterial* MaterialForStats = bStatsFromPreviewMaterial ? Material : OriginalMaterial;
3199 Объявляет — TArray<FString> CompileErrors;
3200 Если (MaterialFunction && ExpressionPreviewMaterial)
3203   Записывает в CompileErrors значение ExpressionPreviewMaterial->GetMaterialResource(GMaxRHIShaderPlatform)->GetCompileErrors()
3205   Объявляет — bool bFoundFunctionOutput = false;
3206   Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
3208     Если (MaterialExpression->IsA(UMaterialExpressionFunctionOutput::StaticClass()))
3210       Записывает в bFoundFunctionOutput значение true
3211       Выходит из ближайшего цикла или switch — break;
3215   Если (!bFoundFunctionOutput)
3217     Вызывает CompileErrors.Add(TEXT("Missing a function output"))
3222 Объявляет — FString NewErrorHash;
3223 Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
3225   Обновляет NewErrorHash операцией += с FMD5::HashAnsiString(*CompileErrors[ErrorIndex])
3228 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
3230   Объявляет — TSharedPtr<SWidget> TitleBar = FocusedGraphEd->GetTitleBar();
3231   Объявляет — TSharedPtr<SMaterialEditorTitleBar> MaterialTitleBar = StaticCastSharedPtr<SMaterialEditorTitleBar>(TitleBar);
3232   Если (NewErrorHash != MaterialErrorHash)
3234     Записывает в MaterialErrorHash значение NewErrorHash
3235     Вызывает MaterialInfoList.Reset()
3237     Объявляет — TArray< TSharedRef<class FTokenizedMessage> > Messages;
3238     Объявляет — FString FeatureLevelName;
3239     Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelName)
3240     Цикл — for (int32 ErrorIndex = 0; ErrorIndex < CompileErrors.Num(); ErrorIndex++)
3242       Объявляет — FString ErrorString = FString::Printf(TEXT("[%s] %s"), *FeatureLevelName, *CompileErrors[ErrorIndex]);
3243       Объявляет — TSharedRef<FTokenizedMessage> Line = FTokenizedMessage::Create(EMessageSeverity::Error);
3244       Вызывает Line->AddToken(FTextToken::Create(FText::FromString(ErrorString)))
3245       Вызывает Messages.Add(Line)
3247       Вызывает MaterialInfoList.Add(MakeShareable(new FMaterialInfo(ErrorString, FLinearColor::Red)))
3250     Вызывает StatsListing->ClearMessages()
3251     Вызывает StatsListing->AddMessages(Messages)
3253     Вызывает MaterialTitleBar->RequestRefresh()
3256   Если (MaterialTitleBar->MaterialInfoList)
3258     Вызывает MaterialTitleBar->MaterialInfoList->SetVisibility(CompileErrors.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible)
3262 Если (DerivedMaterialInstances.IsEmpty())
3264   Вызывает CreateDerivedMaterialInstancesPreviews()
3268 Вызывает MaterialStatsManager->SetMaterial(MaterialForStats, bStatsFromPreviewMaterial ? DerivedMaterialInstances : OriginalDerivedMaterialInstances)
3269 Вызывает MaterialStatsManager->Update()
3272 Если (NumShadersText.IsValid())
3274   Объявляет — EShaderPlatform Platform = GEditor->GetActiveShaderPlatform();
3275   Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform))
3277     Записывает в Platform значение FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(Platform)
3279   Вызывает NumShadersText->SetText(MaterialStatsManager->GetShaderCountText(Platform, GetQualityPreviewLevel(), 0))
3283 Если (MaterialStatsManager->AnyNewCompilationErrors(1))
3286   Если (!MaterialStatsManager->AnyNewCompilationErrors(0))
3288     Вызывает TabManager->TryInvokeTab(MaterialStatsManager->GetGridStatsTabName())
```

<a id="sym-1057606"></a>

## FMaterialEditor::UpdateGraphNodeStates

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3293 · function

```
void FMaterialEditor::UpdateGraphNodeStates()
```

AST · строки 3293–3340

```
3295 Объявляет — const FMaterialResource* ErrorMaterialResource = PreviewExpression ? ExpressionPreviewMaterial->GetMaterialResource(GMaxRHIShaderPlatform) : Material->GetMaterialResource(GMaxRHIShaderPlatform);
3297 Объявляет — bool bUpdatedErrorState = false;
3298 Объявляет — bool bToggledVisibleState = bPreviewFeaturesChanged;
3299 Объявляет — bool bShowAllNodes = true;
3301 Объявляет — TArray<UMaterialExpression*> VisibleExpressions;
3303 Объявляет — FStaticParameterSet StaticSwitchSet;
3304 Если (bPreviewFeaturesChanged && bPreviewStaticSwitches)
3306   Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
3308     Если (UMaterialExpressionStaticSwitchParameter* StaticSwitch = Cast<UMaterialExpressionStaticSwitchParameter>(Expression))
3310       Объявляет — FStaticSwitchParameter SwitchParam;
3311       Записывает в SwitchParam.Value значение StaticSwitch->DefaultValue
3312       Записывает в SwitchParam.ExpressionGUID значение StaticSwitch->ExpressionGUID
3313       Вызывает StaticSwitchSet.StaticSwitchParameters.Add(SwitchParam)
3318 Если (bPreviewFeaturesChanged)
3320   Вызывает Material->GetAllReferencedExpressions(VisibleExpressions, StaticSwitchSet.IsEmpty() ? nullptr : &StaticSwitchSet, NodeFeatureLevel, NodeQualityLevel)
3321   Если (NodeFeatureLevel != ERHIFeatureLevel::Num || NodeQualityLevel != EMaterialQualityLevel::Num || !StaticSwitchSet.IsEmpty())
3323     Записывает в bShowAllNodes значение false
3328 Обновляет bUpdatedErrorState операцией |= с UpdateGraphNodeState(Material->MaterialGraph, ErrorMaterialResource, VisibleExpressions, bShowAllNodes)
3330 Записывает в bPreviewFeaturesChanged значение false
3332 Если (bUpdatedErrorState || bToggledVisibleState)
3335   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
3337     Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1057607"></a>

## FMaterialEditor::UpdateGraphNodeState

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3342 · function

```
bool FMaterialEditor::UpdateGraphNodeState(UEdGraph * Graph,const FMaterialResource * ErrorMaterialResource,TArray<UMaterialExpression * > & VisibleExpressions,bool bShowAllNodes)
```

AST · строки 3342–3391

```
3344 Объявляет — bool bUpdatedErrorState = false;
3346 Объявляет — UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(Graph);
3349 Цикл — for (int32 Index = 0; Index < MaterialGraph->Nodes.Num(); ++Index)
3351   Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(MaterialGraph->Nodes[Index]);
3352   Если (MaterialNode)
3354     Записывает в MaterialNode->bIsPreviewExpression значение (PreviewExpression == MaterialNode->MaterialExpression)
3355     Записывает в MaterialNode->bIsErrorExpression значение (ErrorMaterialResource != nullptr) && (ErrorMaterialResource->GetErrorExpressions().Find(MaterialNode->MaterialExpression) != INDEX_NONE)
3357     Если (MaterialNode->bIsErrorExpression && !MaterialNode->bHasCompilerMessage)
3359       Вызывает check(MaterialNode->MaterialExpression)
3361       Записывает в bUpdatedErrorState значение true
3362       Записывает в MaterialNode->bHasCompilerMessage значение true
3363       Записывает в MaterialNode->ErrorMsg значение MaterialNode->MaterialExpression->LastErrorText
3364       Записывает в MaterialNode->ErrorType значение EMessageSeverity::Error
3366     Иначе
3366       Если (!MaterialNode->bIsErrorExpression && MaterialNode->bHasCompilerMessage)
3368         Записывает в bUpdatedErrorState значение true
3369         Записывает в MaterialNode->bHasCompilerMessage значение false
3371     Если (MaterialNode->MaterialExpression && bPreviewFeaturesChanged)
3373       Если ((bShowAllNodes || VisibleExpressions.Contains(MaterialNode->MaterialExpression)))
3375         Вызывает MaterialNode->SetForceDisplayAsDisabled(false)
3377       Иначе
3377         Если (!bShowAllNodes && !VisibleExpressions.Contains(MaterialNode->MaterialExpression))
3379           Вызывает MaterialNode->SetForceDisplayAsDisabled(true)
3385 Перебор — for (UEdGraph* SubGraph : Graph->SubGraphs)
3387   Обновляет bUpdatedErrorState операцией |= с UpdateGraphNodeState(SubGraph, ErrorMaterialResource, VisibleExpressions, bShowAllNodes)
3390 Возвращает bUpdatedErrorState
```

<a id="sym-1057608"></a>

## FMaterialEditor::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3393 · function

```
void FMaterialEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 3393–3409

```
3395 Вызывает Collector.AddReferencedObject(EditorOptions)
3396 Вызывает Collector.AddReferencedObject(Material)
3397 Вызывает Algo::ForEach(DerivedMaterialInstances, [&Collector](TObjectPtr<UMaterialInstance> MaterialInstance){ Collector.AddReferencedObject(MaterialInstance); })
3398 Вызывает Algo::ForEach(OriginalDerivedMaterialInstances, [&Collector](TObjectPtr<UMaterialInstance> MaterialInstance){ Collector.AddReferencedObject(MaterialInstance); })
3399 Вызывает Collector.AddReferencedObject(OriginalMaterial)
3400 Вызывает Collector.AddReferencedObject(MaterialFunction)
3401 Вызывает Collector.AddReferencedObject(ExpressionPreviewMaterial)
3402 Вызывает Collector.AddReferencedObject(EmptyMaterial)
3403 Вызывает Collector.AddReferencedObject(MaterialEditorInstance)
3404 Вызывает Collector.AddReferencedObject(PreviewExpression)
3405 Перебор — for (FMatExpressionPreview* ExpressionPreview : ExpressionPreviews)
3407   Вызывает ExpressionPreview->AddReferencedObjects(Collector)
```

<a id="sym-1057609"></a>

## FMaterialEditor::AddReferencedObjects::__anonae1c74110902

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3397 · function

```
FMaterialEditor::AddReferencedObjects::__anonae1c74110902(TObjectPtr<UMaterialInstance> MaterialInstance)
```

Лямбда AST · строки 3397–3397

```
3397 Захват лямбды — [&Collector]
3397 Вызывает Collector.AddReferencedObject(MaterialInstance)
```

<a id="sym-1057610"></a>

## FMaterialEditor::AddReferencedObjects::__anonae1c74110a02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3398 · function

```
FMaterialEditor::AddReferencedObjects::__anonae1c74110a02(TObjectPtr<UMaterialInstance> MaterialInstance)
```

Лямбда AST · строки 3398–3398

```
3398 Захват лямбды — [&Collector]
3398 Вызывает Collector.AddReferencedObject(MaterialInstance)
```

<a id="sym-1057611"></a>

## FMaterialEditor::BindCommands

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3411 · function

```
void FMaterialEditor::BindCommands()
```

AST · строки 3411–3612

```
3413 Объявляет — const FMaterialEditorCommands& Commands = FMaterialEditorCommands::Get();
3415 Вызывает ToolkitCommands->MapAction( Commands.Apply, FExecuteAction::CreateSP( this, &FMaterialEditor::OnApply ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::OnApplyEnabled ) )
3420 Вызывает ToolkitCommands->MapAction( FEditorViewportCommands::Get().ToggleRealTime, FExecuteAction::CreateSP( PreviewViewport.ToSharedRef(), &SMaterialEditor3DPreviewViewport::OnToggleRealtime ), FCanExecuteAction(), FIsActionChecked::CreateSP( PreviewViewport.ToSharedRef(), &SMaterialEditor3DPreviewViewport::IsRealtime ) )
3426 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Undo, FExecuteAction::CreateSP(this, &FMaterialEditor::UndoGraphAction))
3430 Вызывает ToolkitCommands->MapAction( FGenericCommands::Get().Redo, FExecuteAction::CreateSP(this, &FMaterialEditor::RedoGraphAction))
3434 Вызывает ToolkitCommands->MapAction( Commands.CameraHome, FExecuteAction::CreateSP(this, &FMaterialEditor::OnCameraHome), FCanExecuteAction() )
3439 Вызывает ToolkitCommands->MapAction( Commands.CleanUnusedExpressions, FExecuteAction::CreateSP(this, &FMaterialEditor::CleanUnusedExpressions), FCanExecuteAction() )
3444 Вызывает ToolkitCommands->MapAction( Commands.FixupMismatchedSamplers, FExecuteAction::CreateSP(this, &FMaterialEditor::FixupMismatchedSamplerExpressions), FCanExecuteAction() )
3449 Вызывает ToolkitCommands->MapAction( Commands.ShowHideConnectors, FExecuteAction::CreateSP(this, &FMaterialEditor::OnHideConnectors), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsOnHideConnectorsChecked))
3455 Вызывает ToolkitCommands->MapAction( Commands.ToggleLivePreview, FExecuteAction::CreateSP(this, &FMaterialEditor::ToggleLivePreview), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsToggleLivePreviewChecked))
3461 Вызывает ToolkitCommands->MapAction( Commands.ToggleHideUnrelatedNodes, FExecuteAction::CreateSP(this, &FMaterialEditor::ToggleHideUnrelatedNodes), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsToggleHideUnrelatedNodesChecked))
3467 Вызывает ToolkitCommands->MapAction( Commands.ToggleRealtimeExpressions, FExecuteAction::CreateSP(this, &FMaterialEditor::ToggleRealTimeExpressions), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsToggleRealTimeExpressionsChecked))
3473 Вызывает ToolkitCommands->MapAction( Commands.AlwaysRefreshAllPreviews, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlwaysRefreshAllPreviews), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsOnAlwaysRefreshAllPreviews))
3479 Вызывает ToolkitCommands->MapAction( Commands.UseCurrentTexture, FExecuteAction::CreateSP(this, &FMaterialEditor::OnUseCurrentTexture))
3483 Вызывает ToolkitCommands->MapAction( Commands.ConvertObjects, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertObjects))
3487 Вызывает ToolkitCommands->MapAction( Commands.PromoteToDouble, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPromoteObjects))
3491 Вызывает ToolkitCommands->MapAction( Commands.PromoteToFloat, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPromoteObjects))
3495 Вызывает ToolkitCommands->MapAction( Commands.ConvertToTextureObjects, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertTextures))
3499 Вызывает ToolkitCommands->MapAction( Commands.ConvertToTextureSamples, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertTextures))
3503 Вызывает ToolkitCommands->MapAction( Commands.ConvertToConstant, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertObjects))
3506 Вызывает ToolkitCommands->MapAction( Commands.SelectNamedRerouteDeclaration, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectNamedRerouteDeclaration))
3510 Вызывает ToolkitCommands->MapAction( Commands.SelectNamedRerouteUsages, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectNamedRerouteUsages))
3514 Вызывает ToolkitCommands->MapAction( Commands.CreateRerouteUsageFromDeclaration, FExecuteAction::CreateSP(this, &FMaterialEditor::OnCreateRerouteUsageFromDeclaration))
3518 Вызывает ToolkitCommands->MapAction( Commands.ConvertRerouteToNamedReroute, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertRerouteToNamedReroute))
3522 Вызывает ToolkitCommands->MapAction( Commands.ConvertNamedRerouteToReroute, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertNamedRerouteToReroute))
3526 Вызывает ToolkitCommands->MapAction( Commands.StopPreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPreviewNode))
3530 Вызывает ToolkitCommands->MapAction( Commands.StartPreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPreviewNode))
3534 Вызывает ToolkitCommands->MapAction( Commands.EnableRealtimePreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnToggleRealtimePreview))
3538 Вызывает ToolkitCommands->MapAction( Commands.DisableRealtimePreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnToggleRealtimePreview))
3542 Вызывает ToolkitCommands->MapAction( Commands.SelectDownstreamNodes, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectDownstreamNodes))
3546 Вызывает ToolkitCommands->MapAction( Commands.SelectUpstreamNodes, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectUpstreamNodes))
3550 Вызывает ToolkitCommands->MapAction( Commands.RemoveFromFavorites, FExecuteAction::CreateSP(this, &FMaterialEditor::RemoveSelectedExpressionFromFavorites))
3554 Вызывает ToolkitCommands->MapAction( Commands.AddToFavorites, FExecuteAction::CreateSP(this, &FMaterialEditor::AddSelectedExpressionToFavorites))
3558 Вызывает ToolkitCommands->MapAction( Commands.ForceRefreshPreviews, FExecuteAction::CreateSP(this, &FMaterialEditor::OnForceRefreshPreviews))
3562 Вызывает ToolkitCommands->MapAction( Commands.FindInMaterial, FExecuteAction::CreateSP(this, &FMaterialEditor::OnFindInMaterial))
3566 Вызывает ToolkitCommands->MapAction( Commands.QualityLevel_All, FExecuteAction::CreateSP(this, &FMaterialEditor::SetQualityPreview, EMaterialQualityLevel::Num), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsQualityPreviewChecked, EMaterialQualityLevel::Num))
3571 Вызывает ToolkitCommands->MapAction( Commands.QualityLevel_Epic, FExecuteAction::CreateSP(this, &FMaterialEditor::SetQualityPreview, EMaterialQualityLevel::Epic), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsQualityPreviewChecked, EMaterialQualityLevel::Epic))
3576 Вызывает ToolkitCommands->MapAction( Commands.QualityLevel_High, FExecuteAction::CreateSP(this, &FMaterialEditor::SetQualityPreview, EMaterialQualityLevel::High), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsQualityPreviewChecked, EMaterialQualityLevel::High))
3581 Вызывает ToolkitCommands->MapAction( Commands.QualityLevel_Medium, FExecuteAction::CreateSP(this, &FMaterialEditor::SetQualityPreview, EMaterialQualityLevel::Medium), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsQualityPreviewChecked, EMaterialQualityLevel::Medium))
3586 Вызывает ToolkitCommands->MapAction( Commands.QualityLevel_Low, FExecuteAction::CreateSP(this, &FMaterialEditor::SetQualityPreview, EMaterialQualityLevel::Low), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsQualityPreviewChecked, EMaterialQualityLevel::Low))
3592 Вызывает ToolkitCommands->MapAction( Commands.FeatureLevel_All, FExecuteAction::CreateSP(this, &FMaterialEditor::SetFeaturePreview, ERHIFeatureLevel::Num), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsFeaturePreviewChecked, ERHIFeatureLevel::Num))
3597 Вызывает ToolkitCommands->MapAction( Commands.FeatureLevel_Mobile, FExecuteAction::CreateSP(this, &FMaterialEditor::SetFeaturePreview, ERHIFeatureLevel::ES3_1), FCanExecuteAction::CreateSP(this, &FMaterialEditor::IsFeaturePreviewAvailable, ERHIFeatureLevel::ES3_1), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsFeaturePreviewChecked, ERHIFeatureLevel::ES3_1))
3602 Вызывает ToolkitCommands->MapAction( Commands.FeatureLevel_SM5, FExecuteAction::CreateSP(this, &FMaterialEditor::SetFeaturePreview, ERHIFeatureLevel::SM5), FCanExecuteAction::CreateSP(this, &FMaterialEditor::IsFeaturePreviewAvailable, ERHIFeatureLevel::SM5), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsFeaturePreviewChecked, ERHIFeatureLevel::SM5))
3607 Вызывает ToolkitCommands->MapAction( Commands.FeatureLevel_SM6, FExecuteAction::CreateSP(this, &FMaterialEditor::SetFeaturePreview, ERHIFeatureLevel::SM6), FCanExecuteAction::CreateSP(this, &FMaterialEditor::IsFeaturePreviewAvailable, ERHIFeatureLevel::SM6), FIsActionChecked::CreateSP(this, &FMaterialEditor::IsFeaturePreviewChecked, ERHIFeatureLevel::SM6))
```

<a id="sym-1057612"></a>

## FMaterialEditor::OnApply

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3614 · function

```
void FMaterialEditor::OnApply()
```

AST · строки 3614–3621

```
3616 Вызывает UE_LOGF(LogMaterialEditor, Log, "Applying material %ls", *GetEditingObjects()[0]->GetName())
3618 Вызывает UpdateOriginalMaterial()
3620 Вызывает GEditor->OnSceneMaterialsModified()
```

<a id="sym-1057613"></a>

## FMaterialEditor::OnApplyEnabled

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3623 · function

```
bool FMaterialEditor::OnApplyEnabled() const
```

Результат определяет оператор == для левого операнда bMaterialDirty и правого операнда true.

AST · строки 3623–3626

```
3625 Возвращает bMaterialDirty == true
```

<a id="sym-1057614"></a>

## FMaterialEditor::OnCameraHome

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3628 · function

```
void FMaterialEditor::OnCameraHome()
```

Передаёт управление RecenterEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3628–3631

```
3630 Вызывает RecenterEditor()
```

<a id="sym-1057615"></a>

## FMaterialEditor::OnHideConnectors

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3633 · function

```
void FMaterialEditor::OnHideConnectors()
```

AST · строки 3633–3641

```
3635 Записывает в bHideUnusedConnectors значение !bHideUnusedConnectors
3637 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
3639   Вызывает FocusedGraphEd->SetPinVisibility(bHideUnusedConnectors ? SGraphEditor::Pin_HideNoConnection : SGraphEditor::Pin_Show)
```

<a id="sym-1057616"></a>

## FMaterialEditor::IsOnHideConnectorsChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3643 · function

```
bool FMaterialEditor::IsOnHideConnectorsChecked() const
```

Результат определяет оператор == для левого операнда bHideUnusedConnectors и правого операнда true.

AST · строки 3643–3646

```
3645 Возвращает bHideUnusedConnectors == true
```

<a id="sym-1057617"></a>

## FMaterialEditor::ToggleLivePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3648 · function

```
void FMaterialEditor::ToggleLivePreview()
```

AST · строки 3648–3656

```
3650 Записывает в bLivePreview значение !bLivePreview
3651 Если (bLivePreview)
3653   Вызывает UpdatePreviewMaterial()
3654   Вызывает RegenerateCodeView()
```

<a id="sym-1057618"></a>

## FMaterialEditor::IsToggleLivePreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3658 · function

```
bool FMaterialEditor::IsToggleLivePreviewChecked() const
```

AST · строки 3658–3661

```
3660 Возвращает bLivePreview
```

<a id="sym-1057619"></a>

## FMaterialEditor::ToggleRealTimeExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3663 · function

```
void FMaterialEditor::ToggleRealTimeExpressions()
```

AST · строки 3663–3666

```
3665 Записывает в bIsRealtime значение !bIsRealtime
```

<a id="sym-1057620"></a>

## FMaterialEditor::IsToggleRealTimeExpressionsChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3668 · function

```
bool FMaterialEditor::IsToggleRealTimeExpressionsChecked() const
```

Результат определяет оператор == для левого операнда bIsRealtime и правого операнда true.

AST · строки 3668–3671

```
3670 Возвращает bIsRealtime == true
```

<a id="sym-1057621"></a>

## FMaterialEditor::OnAlwaysRefreshAllPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3673 · function

```
void FMaterialEditor::OnAlwaysRefreshAllPreviews()
```

AST · строки 3673–3680

```
3675 Записывает в bAlwaysRefreshAllPreviews значение !bAlwaysRefreshAllPreviews
3676 Если ( bAlwaysRefreshAllPreviews )
3678   Вызывает RefreshExpressionPreviews()
```

<a id="sym-1057622"></a>

## FMaterialEditor::IsOnAlwaysRefreshAllPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3682 · function

```
bool FMaterialEditor::IsOnAlwaysRefreshAllPreviews() const
```

Результат определяет оператор == для левого операнда bAlwaysRefreshAllPreviews и правого операнда true.

AST · строки 3682–3685

```
3684 Возвращает bAlwaysRefreshAllPreviews == true
```

<a id="sym-1057623"></a>

## FMaterialEditor::ToggleHideUnrelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3687 · function

```
void FMaterialEditor::ToggleHideUnrelatedNodes()
```

AST · строки 3687–3709

```
3689 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
3690 Если (!FocusedGraphEd)
3692   Завершает вызов без значения
3695 Записывает в bHideUnrelatedNodes значение !bHideUnrelatedNodes
3697 Вызывает FocusedGraphEd->ResetAllNodesUnrelatedStates()
3699 Если (bHideUnrelatedNodes && bSelectRegularNode)
3701   Вызывает HideUnrelatedNodes()
3703 Иначе
3705   Записывает в bLockNodeFadeState значение false
3706   Записывает в bFocusWholeChain значение false
3707   Записывает в bSelectFocusedNodes значение false
```

<a id="sym-1057624"></a>

## FMaterialEditor::IsToggleHideUnrelatedNodesChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3711 · function

```
bool FMaterialEditor::IsToggleHideUnrelatedNodesChecked() const
```

Результат определяет оператор == для левого операнда bHideUnrelatedNodes и правого операнда true.

AST · строки 3711–3714

```
3713 Возвращает bHideUnrelatedNodes == true
```

<a id="sym-1057625"></a>

## FMaterialEditor::IsSelectFocusedNodesEnabled

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3716 · function

```
bool FMaterialEditor::IsSelectFocusedNodesEnabled() const
```

AST · строки 3716–3719

```
3718 Возвращает bFocusWholeChain
```

<a id="sym-1057626"></a>

## FMaterialEditor::CollectDownstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3721 · function

```
void FMaterialEditor::CollectDownstreamNodes(UMaterialGraphNode * CurrentNode,TArray<UMaterialGraphNode * > & CollectedNodes)
```

AST · строки 3721–3743

```
3723 Перебор — for (UEdGraphPin* OutputPin : CurrentNode->Pins)
3725   Если (OutputPin->Direction == EGPD_Output)
3727     Перебор — for (auto& Link : OutputPin->LinkedTo)
3729       Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Link->GetOwningNode());
3730       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
3732         Вызывает CollectedNodes.Add(LinkedNode)
3733         Вызывает CollectDownstreamNodes(LinkedNode, CollectedNodes)
3735         Если (bFocusWholeChain)
3737           Вызывает CollectUpstreamNodes(LinkedNode, CollectedNodes)
```

<a id="sym-1057627"></a>

## FMaterialEditor::CollectUpstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3745 · function

```
void FMaterialEditor::CollectUpstreamNodes(UMaterialGraphNode * CurrentNode,TArray<UMaterialGraphNode * > & CollectedNodes)
```

AST · строки 3745–3762

```
3747 Перебор — for (UEdGraphPin* InputPin : CurrentNode->Pins)
3749   Если (InputPin->Direction == EGPD_Input)
3751     Перебор — for (auto& Link : InputPin->LinkedTo)
3753       Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Link->GetOwningNode());
3754       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
3756         Вызывает CollectedNodes.Add(LinkedNode)
3757         Вызывает CollectUpstreamNodes(LinkedNode, CollectedNodes)
```

<a id="sym-1057628"></a>

## FMaterialEditor::HideUnrelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3764 · function

```
void FMaterialEditor::HideUnrelatedNodes()
```

AST · строки 3764–3806

```
3766 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
3767 Если (!FocusedGraphEd)
3769   Завершает вызов без значения
3772 Объявляет — const TArray<UMaterialGraphNode*> NodesToShow = GetSelectionRelatedNodes();
3774 Объявляет — TArray<class UEdGraphNode*> AllNodes = FocusedGraphEd->GetCurrentGraph()->Nodes;
3776 Объявляет — TArray<UEdGraphNode*> CommentNodes;
3777 Объявляет — TArray<UEdGraphNode*> RelatedNodes;
3779 Перебор — for (auto& Node : AllNodes)
3782   Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(Node))
3784     Если (NodesToShow.Contains(GraphNode))
3786       Вызывает Node->SetNodeUnrelated(false)
3787       Вызывает RelatedNodes.Add(Node)
3789     Иначе
3791       Вызывает Node->SetNodeUnrelated(true)
3794   Иначе
3794     Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(Node))
3796       Вызывает CommentNodes.Add(Node)
3800 Вызывает FocusedGraphEd->FocusCommentNodes(CommentNodes, RelatedNodes)
3802 Если (bFocusWholeChain && bSelectFocusedNodes)
3804   Вызывает SelectMaterialGraphNodes(*FocusedGraphEd, NodesToShow)
```

<a id="sym-1057629"></a>

## FMaterialEditor::SelectMaterialGraphNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3808 · function

```
void FMaterialEditor::SelectMaterialGraphNodes(SGraphEditor & InGraphEd,const TArray<UMaterialGraphNode * > & InNodes)
```

AST · строки 3808–3823

```
3810 Объявляет — TArray<UObject*> SelectedObjects;
3811 Вызывает SelectedObjects.Reserve(InNodes.Num())
3813 Записывает в bFocusSelectionInProgress значение true
3814 Перебор — for (UMaterialGraphNode* Node : InNodes)
3816   Вызывает SelectedObjects.Add(Node->MaterialExpression)
3817   Вызывает InGraphEd.SetNodeSelection(Node, true)
3819 Записывает в bFocusSelectionInProgress значение false
3821 Вызывает GetDetailView()->SetObjects(SelectedObjects, true)
3822 Вызывает FocusDetailsPanel()
```

<a id="sym-1057630"></a>

## FMaterialEditor::MakeHideUnrelatedNodesOptionsMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3825 · function

```
void FMaterialEditor::MakeHideUnrelatedNodesOptionsMenu(UToolMenu * Menu)
```

AST · строки 3825–3897

```
3827 Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
3829 Объявляет — TSharedRef<SWidget> LockNodeStateCheckBox = SNew(SBox) [ SNew(SCheckBox) .IsChecked(bLockNodeFadeState ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FMaterialEditor::OnLockNodeStateCheckStateChanged) .Style(FAppStyle::Get(), "Menu.CheckBox") .ToolTipText(LOCTEXT("LockNodeStateCheckBoxToolTip", "Lock the current state of all nodes.")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("LockNodeState", "Lock Node State")) ] ] ];
3849 Объявляет — TSharedRef<SWidget> FocusWholeChainCheckBox = SNew(SBox) [ SNew(SCheckBox) .IsChecked(bFocusWholeChain ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FMaterialEditor::OnFocusWholeChainCheckStateChanged) .Style(FAppStyle::Get(), "Menu.CheckBox") .ToolTipText(LOCTEXT("FocusWholeChainCheckBoxToolTip", "Focus all nodes in the chain.")) .Content() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("FocusWholeChain", "Focus Whole Chain")) ] ] ];
3869 Объявляет — TSharedRef<SWidget> SelectFocusedNodesCheckBox = SNew(SBox) .IsEnabled(this, &FMaterialEditor::IsSelectFocusedNodesEnabled) [ SNew(SCheckBox) .IsChecked(bSelectFocusedNodes ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .OnCheckStateChanged(this, &FMaterialEditor::OnSelectFocusedNodesCheckStateChanged) .Style(FAppStyle::Get(), "Menu.CheckBox") .ToolTipText( LOCTEXT("SelectFocusedNodesTooltip", "Select focused nodes in the chain. \n" "This only works if Focus Whole Chain is also enabled.")) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("SelectFocusedNodes", "Select Focused Nodes")) ] ] ];
3893 Объявляет — FToolMenuSection& OptionsSection = Menu->AddSection("OptionsSection", LOCTEXT("HideUnrelatedOptions", "Hide Unrelated Options"));
3894 Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry("LockNodeStateCheckBox", FUIAction(), LockNodeStateCheckBox))
3895 Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry("FocusWholeChainCheckBox", FUIAction(), FocusWholeChainCheckBox))
3896 Вызывает OptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry("SelectFocusedNodesCheckBox", FUIAction(), SelectFocusedNodesCheckBox))
```

<a id="sym-1057631"></a>

## FMaterialEditor::OnLockNodeStateCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3899 · function

```
void FMaterialEditor::OnLockNodeStateCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 3899–3902

```
3901 Записывает в bLockNodeFadeState значение (NewCheckedState == ECheckBoxState::Checked) ? true : false
```

<a id="sym-1057632"></a>

## FMaterialEditor::OnFocusWholeChainCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3904 · function

```
void FMaterialEditor::OnFocusWholeChainCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 3904–3920

```
3906 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
3907 Если (!FocusedGraphEd)
3909   Завершает вызов без значения
3912 Записывает в bFocusWholeChain значение (NewCheckedState == ECheckBoxState::Checked) ? true : false
3914 Если (bHideUnrelatedNodes && !bLockNodeFadeState && bSelectRegularNode)
3916   Вызывает FocusedGraphEd->ResetAllNodesUnrelatedStates()
3918   Вызывает HideUnrelatedNodes()
```

<a id="sym-1057633"></a>

## FMaterialEditor::OnSelectFocusedNodesCheckStateChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3922 · function

```
void FMaterialEditor::OnSelectFocusedNodesCheckStateChanged(ECheckBoxState NewCheckedState)
```

AST · строки 3922–3937

```
3924 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
3925 Если (!FocusedGraphEd)
3927   Завершает вызов без значения
3930 Записывает в bSelectFocusedNodes значение NewCheckedState == ECheckBoxState::Checked
3932 Если (bHideUnrelatedNodes && bSelectRegularNode)
3934   Объявляет — const TArray<UMaterialGraphNode*> NodesToSelect = GetSelectionRelatedNodes();
3935   Вызывает SelectMaterialGraphNodes(*FocusedGraphEd, NodesToSelect)
```

<a id="sym-1057634"></a>

## FMaterialEditor::OnUseCurrentTexture

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3939 · function

```
void FMaterialEditor::OnUseCurrentTexture()
```

AST · строки 3939–3976

```
3943 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
3944 Объявляет — UTexture* SelectedTexture = GEditor->GetSelectedObjects()->GetTop<UTexture>();
3945 Объявляет — USparseVolumeTexture* SelectedSparseVolumeTexture = GEditor->GetSelectedObjects()->GetTop<USparseVolumeTexture>();
3946 Если ( SelectedTexture || SelectedSparseVolumeTexture )
3948   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "UseCurrentTexture", "Use Current Texture") );
3949   Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
3951   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
3953     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
3954     Если (SelectedTexture && GraphNode && GraphNode->MaterialExpression->IsA(UMaterialExpressionTextureBase::StaticClass()) )
3956       Объявляет — UMaterialExpressionTextureBase* TextureBase = static_cast<UMaterialExpressionTextureBase*>(GraphNode->MaterialExpression);
3957       Вызывает TextureBase->Modify()
3958       Записывает в TextureBase->Texture значение SelectedTexture
3959       Вызывает TextureBase->AutoSetSampleType()
3961     Иначе
3961       Если (SelectedSparseVolumeTexture && GraphNode && GraphNode->MaterialExpression->IsA(UMaterialExpressionSparseVolumeTextureBase::StaticClass()))
3963         Объявляет — UMaterialExpressionSparseVolumeTextureBase* TextureBase = static_cast<UMaterialExpressionSparseVolumeTextureBase*>(GraphNode->MaterialExpression);
3964         Вызывает TextureBase->Modify()
3965         Записывает в TextureBase->SparseVolumeTexture значение SelectedSparseVolumeTexture
3970   Вызывает UpdatePreviewMaterial()
3971   Вызывает Material->MarkPackageDirty()
3972   Вызывает RegenerateCodeView()
3973   Вызывает RefreshExpressionPreviews()
3974   Вызывает SetMaterialDirty()
```

<a id="sym-1057635"></a>

## FMaterialEditor::OnPromoteObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 3978 · function

```
void FMaterialEditor::OnPromoteObjects()
```

AST · строки 3978–4069

```
3980 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
3981 Если (SelectedNodes.Num() > 0)
3983   Объявляет — const FScopedTransaction Transaction(LOCTEXT("MaterialEditorPromote", "Material Editor: Promote"));
3984   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
3985   Вызывает ModifyMaterial()
3987   Объявляет — TArray<class UEdGraphNode*> NodesToDelete;
3988   Объявляет — TArray<class UEdGraphNode*> NodesToSelect;
3990   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
3992     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
3993     Если (GraphNode)
3996       Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
3997       Объявляет — UMaterialExpressionVectorParameter* VectorParameterExpression = Cast<UMaterialExpressionVectorParameter>(CurrentSelectedExpression);
3998       Объявляет — UMaterialExpressionDoubleVectorParameter* DoubleVectorParameterExpression = Cast<UMaterialExpressionDoubleVectorParameter>(CurrentSelectedExpression);
4001       Объявляет — UClass* ClassToCreate = nullptr;
4002       Если (VectorParameterExpression)
4004         Записывает в ClassToCreate значение UMaterialExpressionDoubleVectorParameter::StaticClass()
4006       Иначе
4006         Если (DoubleVectorParameterExpression)
4008           Записывает в ClassToCreate значение UMaterialExpressionVectorParameter::StaticClass()
4011       Если (ClassToCreate)
4013         Объявляет — UMaterialExpression* NewExpression = CreateNewMaterialExpression(ClassToCreate, FVector2D(GraphNode->NodePosX, GraphNode->NodePosY), true, true);
4014         Если (NewExpression)
4016           Объявляет — UMaterialGraphNode* NewGraphNode = CastChecked<UMaterialGraphNode>(NewExpression->GraphNode);
4017           Вызывает NewGraphNode->ReplaceNode(GraphNode)
4019           Объявляет — bool bNeedsRefresh = false;
4022           Если (GraphNode->NodeComment.Len() > 0)
4024             Записывает в bNeedsRefresh значение true
4025             Записывает в NewGraphNode->NodeComment значение GraphNode->NodeComment
4029           Вызывает NewExpression->SetParameterName(CurrentSelectedExpression->GetParameterName())
4030           Если (VectorParameterExpression)
4032             Записывает в bNeedsRefresh значение true
4033             Записывает в CastChecked<UMaterialExpressionDoubleVectorParameter>(NewExpression)->DefaultValue значение FVector4d(VectorParameterExpression->DefaultValue)
4035           Иначе
4035             Если (DoubleVectorParameterExpression)
4037               Записывает в bNeedsRefresh значение true
4038               Записывает в CastChecked<UMaterialExpressionVectorParameter>(NewExpression)->DefaultValue значение FLinearColor(DoubleVectorParameterExpression->DefaultValue)
4041           Если (bNeedsRefresh)
4044             Записывает в NewExpression->bNeedToUpdatePreview значение true
4045             Вызывает RefreshExpressionPreview(NewExpression, true)
4047             Вызывает UpdateGenerator()
4050           Вызывает NodesToDelete.AddUnique(GraphNode)
4051           Вызывает NodesToSelect.Add(NewGraphNode)
4058   Вызывает DeleteNodes(NodesToDelete)
4061   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4063     Цикл — for (TArray<UEdGraphNode*>::TConstIterator NodeIter(NodesToSelect); NodeIter; ++NodeIter)
4065       Вызывает FocusedGraphEd->SetNodeSelection(*NodeIter, true)
```

<a id="sym-1057636"></a>

## FMaterialEditor::OnConvertObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4071 · function

```
void FMaterialEditor::OnConvertObjects()
```

AST · строки 4071–4324

```
4073 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4074 Если (SelectedNodes.Num() > 0)
4076   Объявляет — const FScopedTransaction Transaction( LOCTEXT("MaterialEditorConvert", "Material Editor: Convert") );
4077   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
4078   Вызывает ModifyMaterial()
4080   Объявляет — TArray<class UEdGraphNode*> NodesToDelete;
4081   Объявляет — TArray<class UEdGraphNode*> NodesToSelect;
4083   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4085     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4086     Если (GraphNode)
4089       Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
4090       Объявляет — UMaterialExpressionConstant* Constant1Expression = Cast<UMaterialExpressionConstant>(CurrentSelectedExpression);
4091       Объявляет — UMaterialExpressionConstant2Vector* Constant2Expression = Cast<UMaterialExpressionConstant2Vector>(CurrentSelectedExpression);
4092       Объявляет — UMaterialExpressionConstant3Vector* Constant3Expression = Cast<UMaterialExpressionConstant3Vector>(CurrentSelectedExpression);
4093       Объявляет — UMaterialExpressionConstant4Vector* Constant4Expression = Cast<UMaterialExpressionConstant4Vector>(CurrentSelectedExpression);
4094       Объявляет — UMaterialExpressionTextureSample* TextureSampleExpression = Cast<UMaterialExpressionTextureSample>(CurrentSelectedExpression);
4095       Объявляет — UMaterialExpressionTextureObject* TextureObjectExpression = Cast<UMaterialExpressionTextureObject>(CurrentSelectedExpression);
4096       Объявляет — UMaterialExpressionComponentMask* ComponentMaskExpression = Cast<UMaterialExpressionComponentMask>(CurrentSelectedExpression);
4097       Объявляет — UMaterialExpressionParticleSubUV* ParticleSubUVExpression = Cast<UMaterialExpressionParticleSubUV>(CurrentSelectedExpression);
4098       Объявляет — UMaterialExpressionScalarParameter* ScalarParameterExpression = Cast<UMaterialExpressionScalarParameter>(CurrentSelectedExpression);
4099       Объявляет — UMaterialExpressionVectorParameter* VectorParameterExpression = Cast<UMaterialExpressionVectorParameter>(CurrentSelectedExpression);
4100       Объявляет — UMaterialExpressionTextureObjectParameter* TextureObjectParameterExpression = Cast<UMaterialExpressionTextureObjectParameter>(CurrentSelectedExpression);
4101       Объявляет — UMaterialExpressionRuntimeVirtualTextureSample* RuntimeVirtualTextureSampleExpression = Cast<UMaterialExpressionRuntimeVirtualTextureSample>(CurrentSelectedExpression);
4102       Объявляет — UMaterialExpressionSparseVolumeTextureSample* SparseVolumeTextureSampleExpression = Cast<UMaterialExpressionSparseVolumeTextureSample>(CurrentSelectedExpression);
4103       Объявляет — UMaterialExpressionSparseVolumeTextureObject* SparseVolumeTextureObjectExpression = Cast<UMaterialExpressionSparseVolumeTextureObject>(CurrentSelectedExpression);
4104       Объявляет — UMaterialExpressionSparseVolumeTextureObjectParameter* SparseVolumeTextureObjectParameterExpression = Cast<UMaterialExpressionSparseVolumeTextureObjectParameter>(CurrentSelectedExpression);
4107       Объявляет — UClass* ClassToCreate = NULL;
4108       Если (Constant1Expression)
4110         Записывает в ClassToCreate значение UMaterialExpressionScalarParameter::StaticClass()
4112       Иначе
4112         Если (Constant2Expression || Constant3Expression || Constant4Expression)
4114           Записывает в ClassToCreate значение UMaterialExpressionVectorParameter::StaticClass()
4116         Иначе
4116           Если (ParticleSubUVExpression)
4118             Записывает в ClassToCreate значение UMaterialExpressionTextureSampleParameterSubUV::StaticClass()
4120           Иначе
4120             Если (TextureSampleExpression && TextureSampleExpression->Texture && TextureSampleExpression->Texture->IsA(UTextureCube::StaticClass()))
4122               Записывает в ClassToCreate значение UMaterialExpressionTextureSampleParameterCube::StaticClass()
4124             Иначе
4124               Если (TextureSampleExpression && TextureSampleExpression->Texture && TextureSampleExpression->Texture->IsA(UTexture2DArray::StaticClass()))
4126                 Записывает в ClassToCreate значение UMaterialExpressionTextureSampleParameter2DArray::StaticClass()
4128               Иначе
4128                 Если (TextureSampleExpression && TextureSampleExpression->Texture && TextureSampleExpression->Texture->IsA(UTextureCubeArray::StaticClass()))
4130                   Записывает в ClassToCreate значение UMaterialExpressionTextureSampleParameterCubeArray::StaticClass()
4132                 Иначе
4132                   Если (TextureObjectExpression)
4134                     Записывает в ClassToCreate значение UMaterialExpressionTextureObjectParameter::StaticClass()
4136                   Иначе
4136                     Если (TextureObjectParameterExpression)
4138                       Записывает в ClassToCreate значение UMaterialExpressionTextureObject::StaticClass()
4140                     Иначе
4140                       Если (TextureSampleExpression)
4142                         Записывает в ClassToCreate значение UMaterialExpressionTextureSampleParameter2D::StaticClass()
4144                       Иначе
4144                         Если (RuntimeVirtualTextureSampleExpression)
4146                           Записывает в ClassToCreate значение UMaterialExpressionRuntimeVirtualTextureSampleParameter::StaticClass()
4148                         Иначе
4148                           Если (SparseVolumeTextureObjectParameterExpression)
4150                             Записывает в ClassToCreate значение UMaterialExpressionSparseVolumeTextureObject::StaticClass()
4152                           Иначе
4152                             Если (SparseVolumeTextureSampleExpression)
4154                               Записывает в ClassToCreate значение UMaterialExpressionSparseVolumeTextureSampleParameter::StaticClass()
4156                             Иначе
4156                               Если (SparseVolumeTextureObjectExpression)
4158                                 Записывает в ClassToCreate значение UMaterialExpressionSparseVolumeTextureObjectParameter::StaticClass()
4160                               Иначе
4160                                 Если (ComponentMaskExpression)
4162                                   Записывает в ClassToCreate значение UMaterialExpressionStaticComponentMaskParameter::StaticClass()
4164                                 Иначе
4164                                   Если (ScalarParameterExpression)
4166                                     Записывает в ClassToCreate значение UMaterialExpressionConstant::StaticClass()
4168                                   Иначе
4168                                     Если (VectorParameterExpression)
4170                                       Записывает в ClassToCreate значение UMaterialExpressionConstant4Vector::StaticClass()
4173       Если (ClassToCreate)
4175         Объявляет — UMaterialExpression* NewExpression = CreateNewMaterialExpression(ClassToCreate, FVector2D(GraphNode->NodePosX, GraphNode->NodePosY), true, true );
4176         Если (NewExpression)
4178           Объявляет — UMaterialGraphNode* NewGraphNode = CastChecked<UMaterialGraphNode>(NewExpression->GraphNode);
4179           Вызывает NewGraphNode->ReplaceNode(GraphNode)
4181           Объявляет — bool bNeedsRefresh = false;
4184           Если (GraphNode->NodeComment.Len() > 0)
4186             Записывает в bNeedsRefresh значение true
4187             Записывает в NewGraphNode->NodeComment значение GraphNode->NodeComment
4191           Если (Constant1Expression)
4193             Записывает в bNeedsRefresh значение true
4194             Записывает в CastChecked<UMaterialExpressionScalarParameter>(NewExpression)->DefaultValue значение Constant1Expression->R
4196           Иначе
4196             Если (Constant2Expression)
4198               Записывает в bNeedsRefresh значение true
4199               Записывает в CastChecked<UMaterialExpressionVectorParameter>(NewExpression)->DefaultValue значение FLinearColor(Constant2Expression->R, Constant2Expression->G, 0)
4201             Иначе
4201               Если (Constant3Expression)
4203                 Записывает в bNeedsRefresh значение true
4204                 Записывает в CastChecked<UMaterialExpressionVectorParameter>(NewExpression)->DefaultValue значение Constant3Expression->Constant
4205                 Записывает в CastChecked<UMaterialExpressionVectorParameter>(NewExpression)->DefaultValue.A значение 1.0f
4207               Иначе
4207                 Если (Constant4Expression)
4209                   Записывает в bNeedsRefresh значение true
4210                   Записывает в CastChecked<UMaterialExpressionVectorParameter>(NewExpression)->DefaultValue значение Constant4Expression->Constant
4212                 Иначе
4212                   Если (TextureSampleExpression && !TextureObjectParameterExpression)
4214                     Записывает в bNeedsRefresh значение true
4215                     Объявляет — UMaterialExpressionTextureSampleParameter* NewTextureExpr = CastChecked<UMaterialExpressionTextureSampleParameter>(NewExpression);
4216                     Записывает в NewTextureExpr->Texture значение TextureSampleExpression->Texture
4217                     Записывает в NewTextureExpr->Coordinates значение TextureSampleExpression->Coordinates
4218                     Вызывает NewTextureExpr->AutoSetSampleType()
4219                     Записывает в NewTextureExpr->IsDefaultMeshpaintTexture значение TextureSampleExpression->IsDefaultMeshpaintTexture
4220                     Записывает в NewTextureExpr->TextureObject значение TextureSampleExpression->TextureObject
4221                     Записывает в NewTextureExpr->MipValue значение TextureSampleExpression->MipValue
4222                     Записывает в NewTextureExpr->CoordinatesDX значение TextureSampleExpression->CoordinatesDX
4223                     Записывает в NewTextureExpr->CoordinatesDY значение TextureSampleExpression->CoordinatesDY
4224                     Записывает в NewTextureExpr->MipValueMode значение TextureSampleExpression->MipValueMode
4225                     Вызывает NewGraphNode->ReconstructNode()
4227                   Иначе
4227                     Если (TextureObjectExpression && !TextureObjectParameterExpression)
4229                       Записывает в bNeedsRefresh значение true
4230                       Объявляет — UMaterialExpressionTextureObjectParameter* NewTextureObjectParameterExpression = CastChecked<UMaterialExpressionTextureObjectParameter>(NewExpression);
4231                       Записывает в NewTextureObjectParameterExpression->Texture значение TextureObjectExpression->Texture
4232                       Вызывает NewTextureObjectParameterExpression->AutoSetSampleType()
4233                       Записывает в NewTextureObjectParameterExpression->IsDefaultMeshpaintTexture значение TextureObjectExpression->IsDefaultMeshpaintTexture
4235                     Иначе
4235                       Если (TextureObjectParameterExpression && (!TextureObjectExpression || !TextureSampleExpression))
4237                         Записывает в bNeedsRefresh значение true
4238                         Объявляет — UMaterialExpressionTextureObject* NewTextureObjectExpression = CastChecked<UMaterialExpressionTextureObject>(NewExpression);
4239                         Записывает в NewTextureObjectExpression->Texture значение TextureObjectParameterExpression->Texture
4240                         Вызывает NewTextureObjectExpression->AutoSetSampleType()
4241                         Записывает в NewTextureObjectExpression->IsDefaultMeshpaintTexture значение TextureObjectParameterExpression->IsDefaultMeshpaintTexture
4243                       Иначе
4243                         Если (RuntimeVirtualTextureSampleExpression)
4245                           Записывает в bNeedsRefresh значение true
4246                           Объявляет — UMaterialExpressionRuntimeVirtualTextureSampleParameter* NewRuntimeVirtualTextureExpression = CastChecked<UMaterialExpressionRuntimeVirtualTextureSampleParameter>(NewExpression);
4247                           Записывает в NewRuntimeVirtualTextureExpression->VirtualTexture значение RuntimeVirtualTextureSampleExpression->VirtualTexture
4248                           Записывает в NewRuntimeVirtualTextureExpression->MaterialType значение RuntimeVirtualTextureSampleExpression->MaterialType
4249                           Записывает в NewRuntimeVirtualTextureExpression->MipValueMode значение RuntimeVirtualTextureSampleExpression->MipValueMode
4250                           Вызывает NewGraphNode->ReconstructNode()
4252                         Иначе
4252                           Если (SparseVolumeTextureSampleExpression && !SparseVolumeTextureObjectParameterExpression)
4254                             Записывает в bNeedsRefresh значение true
4255                             Объявляет — UMaterialExpressionSparseVolumeTextureSampleParameter* NewSparseVolumeTextureExpression = CastChecked<UMaterialExpressionSparseVolumeTextureSampleParameter>(NewExpression);
4256                             Записывает в NewSparseVolumeTextureExpression->SparseVolumeTexture значение SparseVolumeTextureSampleExpression->SparseVolumeTexture
4257                             Вызывает NewGraphNode->ReconstructNode()
4259                           Иначе
4259                             Если (SparseVolumeTextureObjectExpression && !SparseVolumeTextureObjectParameterExpression)
4261                               Записывает в bNeedsRefresh значение true
4262                               Объявляет — UMaterialExpressionSparseVolumeTextureObjectParameter* NewSparseVolumeTextureObjectParameterExpression = CastChecked<UMaterialExpressionSparseVolumeTextureObjectParameter>(NewExpression);
4263                               Записывает в NewSparseVolumeTextureObjectParameterExpression->SparseVolumeTexture значение SparseVolumeTextureObjectExpression->SparseVolumeTexture
4265                             Иначе
4265                               Если (SparseVolumeTextureObjectParameterExpression)
4267                                 Записывает в bNeedsRefresh значение true
4268                                 Объявляет — UMaterialExpressionSparseVolumeTextureObject* NewTextureObjectExpression = CastChecked<UMaterialExpressionSparseVolumeTextureObject>(NewExpression);
4269                                 Записывает в NewTextureObjectExpression->SparseVolumeTexture значение SparseVolumeTextureObjectParameterExpression->SparseVolumeTexture
4271                               Иначе
4271                                 Если (ComponentMaskExpression)
4273                                   Записывает в bNeedsRefresh значение true
4274                                   Объявляет — UMaterialExpressionStaticComponentMaskParameter* ComponentMask = CastChecked<UMaterialExpressionStaticComponentMaskParameter>(NewExpression);
4275                                   Записывает в ComponentMask->DefaultR значение ComponentMaskExpression->R
4276                                   Записывает в ComponentMask->DefaultG значение ComponentMaskExpression->G
4277                                   Записывает в ComponentMask->DefaultB значение ComponentMaskExpression->B
4278                                   Записывает в ComponentMask->DefaultA значение ComponentMaskExpression->A
4280                                 Иначе
4280                                   Если (ParticleSubUVExpression)
4282                                     Записывает в bNeedsRefresh значение true
4283                                     Записывает в CastChecked<UMaterialExpressionTextureSampleParameterSubUV>(NewExpression)->Texture значение ParticleSubUVExpression->Texture
4285                                   Иначе
4285                                     Если (ScalarParameterExpression)
4287                                       Записывает в bNeedsRefresh значение true
4288                                       Записывает в CastChecked<UMaterialExpressionConstant>(NewExpression)->R значение ScalarParameterExpression->DefaultValue
4290                                     Иначе
4290                                       Если (VectorParameterExpression)
4292                                         Записывает в bNeedsRefresh значение true
4293                                         Записывает в CastChecked<UMaterialExpressionConstant4Vector>(NewExpression)->Constant значение VectorParameterExpression->DefaultValue
4296           Если (bNeedsRefresh)
4299             Записывает в NewExpression->bNeedToUpdatePreview значение true
4300             Вызывает RefreshExpressionPreview( NewExpression, true )
4302             Вызывает UpdateGenerator()
4305           Вызывает NodesToDelete.AddUnique(GraphNode)
4306           Вызывает NodesToSelect.Add(NewGraphNode)
4313   Вызывает DeleteNodes(NodesToDelete)
4316   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4318     Цикл — for ( TArray<UEdGraphNode*>::TConstIterator NodeIter(NodesToSelect); NodeIter; ++NodeIter )
4320       Вызывает FocusedGraphEd->SetNodeSelection(*NodeIter, true)
```

<a id="sym-1057637"></a>

## FMaterialEditor::OnConvertTextures

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4326 · function

```
void FMaterialEditor::OnConvertTextures()
```

AST · строки 4326–4434

```
4328 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4329 Если (SelectedNodes.Num() > 0)
4331   Объявляет — const FScopedTransaction Transaction( LOCTEXT("MaterialEditorConvertTexture", "Material Editor: Convert to Texture") );
4332   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
4333   Вызывает ModifyMaterial()
4334   Объявляет — TArray<class UEdGraphNode*> NodesToDelete;
4335   Объявляет — TArray<class UEdGraphNode*> NodesToSelect;
4337   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4339     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4340     Если (GraphNode)
4343       Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
4344       Объявляет — UMaterialExpressionTextureSample* TextureSampleExpression = Cast<UMaterialExpressionTextureSample>(CurrentSelectedExpression);
4345       Объявляет — UMaterialExpressionTextureObject* TextureObjectExpression = Cast<UMaterialExpressionTextureObject>(CurrentSelectedExpression);
4346       Объявляет — UMaterialExpressionSparseVolumeTextureSample* SparseVolumeTextureSampleExpression = Cast<UMaterialExpressionSparseVolumeTextureSample>(CurrentSelectedExpression);
4347       Объявляет — UMaterialExpressionSparseVolumeTextureObject* SparseVolumeTextureObjectExpression = Cast<UMaterialExpressionSparseVolumeTextureObject>(CurrentSelectedExpression);
4350       Объявляет — UClass* ClassToCreate = NULL;
4351       Если (TextureSampleExpression)
4353         Записывает в ClassToCreate значение UMaterialExpressionTextureObject::StaticClass()
4355       Иначе
4355         Если (TextureObjectExpression)
4357           Записывает в ClassToCreate значение UMaterialExpressionTextureSample::StaticClass()
4359         Иначе
4359           Если (SparseVolumeTextureSampleExpression)
4361             Записывает в ClassToCreate значение UMaterialExpressionSparseVolumeTextureObject::StaticClass()
4363           Иначе
4363             Если (SparseVolumeTextureObjectExpression)
4365               Записывает в ClassToCreate значение UMaterialExpressionSparseVolumeTextureSample::StaticClass()
4368       Если (ClassToCreate)
4370         Объявляет — UMaterialExpression* NewExpression = CreateNewMaterialExpression(ClassToCreate, FVector2D(GraphNode->NodePosX, GraphNode->NodePosY), false, true);
4371         Если (NewExpression)
4373           Объявляет — UMaterialGraphNode* NewGraphNode = CastChecked<UMaterialGraphNode>(NewExpression->GraphNode);
4374           Вызывает NewGraphNode->ReplaceNode(GraphNode)
4375           Объявляет — bool bNeedsRefresh = false;
4378           Если (TextureSampleExpression)
4380             Записывает в bNeedsRefresh значение true
4381             Объявляет — UMaterialExpressionTextureObject* NewTextureExpr = CastChecked<UMaterialExpressionTextureObject>(NewExpression);
4382             Записывает в NewTextureExpr->Texture значение TextureSampleExpression->Texture
4383             Вызывает NewTextureExpr->AutoSetSampleType()
4384             Записывает в NewTextureExpr->IsDefaultMeshpaintTexture значение TextureSampleExpression->IsDefaultMeshpaintTexture
4386           Иначе
4386             Если (TextureObjectExpression)
4388               Записывает в bNeedsRefresh значение true
4389               Объявляет — UMaterialExpressionTextureSample* NewTextureExpr = CastChecked<UMaterialExpressionTextureSample>(NewExpression);
4390               Записывает в NewTextureExpr->Texture значение TextureObjectExpression->Texture
4391               Вызывает NewTextureExpr->AutoSetSampleType()
4392               Записывает в NewTextureExpr->IsDefaultMeshpaintTexture значение TextureObjectExpression->IsDefaultMeshpaintTexture
4393               Записывает в NewTextureExpr->MipValueMode значение TMVM_None
4395             Иначе
4395               Если (SparseVolumeTextureSampleExpression)
4397                 Записывает в bNeedsRefresh значение true
4398                 Объявляет — UMaterialExpressionSparseVolumeTextureObject* NewTextureExpr = CastChecked<UMaterialExpressionSparseVolumeTextureObject>(NewExpression);
4399                 Записывает в NewTextureExpr->SparseVolumeTexture значение SparseVolumeTextureSampleExpression->SparseVolumeTexture
4401               Иначе
4401                 Если (SparseVolumeTextureObjectExpression)
4403                   Записывает в bNeedsRefresh значение true
4404                   Объявляет — UMaterialExpressionSparseVolumeTextureSample* NewTextureExpr = CastChecked<UMaterialExpressionSparseVolumeTextureSample>(NewExpression);
4405                   Записывает в NewTextureExpr->SparseVolumeTexture значение SparseVolumeTextureObjectExpression->SparseVolumeTexture
4408           Если (bNeedsRefresh)
4411             Записывает в NewExpression->bNeedToUpdatePreview значение true
4412             Вызывает RefreshExpressionPreview( NewExpression, true )
4415           Вызывает NodesToDelete.AddUnique(GraphNode)
4416           Вызывает NodesToSelect.Add(NewGraphNode)
4423   Вызывает DeleteNodes(NodesToDelete)
4426   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4428     Цикл — for ( TArray<UEdGraphNode*>::TConstIterator NodeIter(NodesToSelect); NodeIter; ++NodeIter )
4430       Вызывает FocusedGraphEd->SetNodeSelection(*NodeIter, true)
```

<a id="sym-1057638"></a>

## FMaterialEditor::OnCollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4436 · function

```
void FMaterialEditor::OnCollapseToFunction()
```

Передаёт управление FMaterialEditorHelpers::CollapseToFunction с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 4436–4439

```
4438 Вызывает FMaterialEditorHelpers::CollapseToFunction(*this)
```

<a id="sym-1057639"></a>

## FMaterialEditor::CanCollapseToFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4441 · function

```
bool FMaterialEditor::CanCollapseToFunction() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4441–4444

```
4443 Возвращает CanCopyNodes()
```

<a id="sym-1057640"></a>

## FMaterialEditor::OnExpandMaterialFunctionNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4446 · function

```
void FMaterialEditor::OnExpandMaterialFunctionNode()
```

Передаёт управление FMaterialEditorHelpers::ExpandNode с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 4446–4449

```
4448 Вызывает FMaterialEditorHelpers::ExpandNode(*this)
```

<a id="sym-1057641"></a>

## FMaterialEditor::CanExpandMaterialFunctionNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4451 · function

```
bool FMaterialEditor::CanExpandMaterialFunctionNode() const
```

AST · строки 4451–4463

```
4454 Перебор — for (UObject* NodeObject : GetSelectedNodes())
4456   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(NodeObject);
4457   Если (Node && Cast<UMaterialExpressionMaterialFunctionCall>(Node->MaterialExpression))
4459     Возвращает true
4462 Возвращает false
```

<a id="sym-1057642"></a>

## FMaterialEditor::OnSelectNamedRerouteDeclaration

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4464 · function

```
void FMaterialEditor::OnSelectNamedRerouteDeclaration()
```

AST · строки 4464–4492

```
4466 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4468   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphEd->GetSelectedNodes();
4469   Если (SelectedNodes.Num() == 1)
4471     Вызывает FocusedGraphEd->ClearSelectionSet()
4472     Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4474       Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4475       Если (GraphNode)
4477         Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
4478         Объявляет — UMaterialExpressionNamedRerouteUsage* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(CurrentSelectedExpression);
4479         Если (Usage && Usage->Declaration)
4481           Объявляет — UEdGraphNode* DeclarationGraphNode = Usage->Declaration->GraphNode;
4482           Если (DeclarationGraphNode)
4484             Вызывает FocusedGraphEd->SetNodeSelection(DeclarationGraphNode, true)
4489     Вызывает FocusedGraphEd->ZoomToFit(true)
```

<a id="sym-1057643"></a>

## FMaterialEditor::SelectNamedRerouteUsages

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4494 · function

```
void FMaterialEditor::SelectNamedRerouteUsages(UMaterialExpressionNamedRerouteDeclaration * Declaration)
```

AST · строки 4494–4522

```
4496 Если (!Declaration)
4498   Завершает вызов без значения
4501 Объявляет — TArray<UEdGraphNode*> FoundGraphNodes;
4502 Перебор — for (UMaterialExpression* Expression : Material->GetExpressions())
4504   Объявляет — UMaterialExpressionNamedRerouteUsage* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(Expression);
4505   Если (Usage && Usage->Declaration == Declaration)
4507     Если (UEdGraphNode* UsageGraphNode = Usage->GraphNode)
4509       Вызывает FoundGraphNodes.Add(UsageGraphNode)
4514 Если (FoundGraphNodes.Num())
4517   Вызывает TabManager->TryInvokeTab(FMaterialEditorTabs::FindTabId)
4519   Вызывает FindResults->PopulateSearchItems(FoundGraphNodes)
4520   Вызывает FindResults->FocusForUse()
```

<a id="sym-1057644"></a>

## FMaterialEditor::OnSelectNamedRerouteUsages

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4524 · function

```
void FMaterialEditor::OnSelectNamedRerouteUsages()
```

AST · строки 4524–4544

```
4526 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4528   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphEd->GetSelectedNodes();
4529   Если (SelectedNodes.Num() == 1)
4531     Вызывает FocusedGraphEd->ClearSelectionSet()
4532     Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4534       Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt))
4536         Если (UMaterialExpressionNamedRerouteDeclaration* Declaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(GraphNode->MaterialExpression))
4538           Вызывает SelectNamedRerouteUsages(Declaration)
```

<a id="sym-1057645"></a>

## FMaterialEditor::OnCreateRerouteUsageFromDeclaration

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4546 · function

```
void FMaterialEditor::OnCreateRerouteUsageFromDeclaration()
```

AST · строки 4546–4578

```
4548 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4550   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphEd->GetSelectedNodes();
4551   Если (SelectedNodes.Num() == 1)
4553     Вызывает FocusedGraphEd->ClearSelectionSet()
4554     Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4556       Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4557       Если (GraphNode)
4559         Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
4560         Объявляет — UMaterialExpressionNamedRerouteDeclaration* Declaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(CurrentSelectedExpression);
4562         Если (Declaration)
4564           Объявляет — UMaterialExpressionNamedRerouteUsage* RerouteUsage = Cast<UMaterialExpressionNamedRerouteUsage>(FMaterialEditorUtilities::CreateNewMaterialExpression( GraphNode->GetGraph(), UMaterialExpressionNamedRerouteUsage::StaticClass(), FVector2D(GraphNode->NodePosX + 150, GraphNode->NodePosY), true, false));
4571           Записывает в RerouteUsage->Declaration значение Declaration
4572           Записывает в RerouteUsage->DeclarationGuid значение Declaration->VariableGuid
```

<a id="sym-1057646"></a>

## FMaterialEditor::OnConvertRerouteToNamedReroute

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4580 · function

```
void FMaterialEditor::OnConvertRerouteToNamedReroute()
```

AST · строки 4580–4653

```
4582 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4584   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphEd->GetSelectedNodes();
4585   Если (SelectedNodes.Num() == 1)
4587     Вызывает FocusedGraphEd->ClearSelectionSet()
4588     Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4590       Объявляет — UMaterialGraphNode_Knot* GraphNode = Cast<UMaterialGraphNode_Knot>(*NodeIt);
4591       Если (GraphNode)
4593         Объявляет — UEdGraph* Graph = GraphNode->GetGraph();
4594         Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertRerouteToNamedReroute", "Convert reroute to named reroute"));
4595         Вызывает Graph->Modify()
4597         Объявляет — auto* Declaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(FMaterialEditorUtilities::CreateNewMaterialExpression( Graph, UMaterialExpressionNamedRerouteDeclaration::StaticClass(), FVector2D(GraphNode->NodePosX - 50, GraphNode->NodePosY), false, true));
4603         Если (!Declaration)
4605           Завершает вызов без значения
4608         Объявляет — UEdGraphPin* DeclarationInputPin = nullptr;
4609         Перебор — for (auto* Pin : Declaration->GraphNode->GetAllPins())
4611           Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
4613             Записывает в DeclarationInputPin значение Pin
4614             Выходит из ближайшего цикла или switch — break;
4617         Если (!ensure(DeclarationInputPin))
4619           Завершает вызов без значения
4622         Перебор — for (auto* InputPin : GraphNode->GetInputPin()->LinkedTo)
4624           Вызывает InputPin->MakeLinkTo(DeclarationInputPin)
4627         Объявляет — TArray<UEdGraphPin*> OutputPins = GraphNode->GetOutputPin()->LinkedTo;
4628         Вызывает OutputPins.Sort([](UEdGraphPin& A, UEdGraphPin& B) { return A.GetOwningNode()->NodePosY < B.GetOwningNode()->NodePosY; })
4630         Объявляет — int Index = -OutputPins.Num() / 2;
4631         Перебор — for (auto* OutputPin : OutputPins)
4633           Объявляет — auto* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(FMaterialEditorUtilities::CreateNewMaterialExpression( Material->MaterialGraph, UMaterialExpressionNamedRerouteUsage::StaticClass(), FVector2D(GraphNode->NodePosX + 50, GraphNode->NodePosY + Index * 50), false, true));
4639           Если (Usage)
4641             Записывает в Usage->Declaration значение Declaration
4642             Записывает в Usage->DeclarationGuid значение Declaration->VariableGuid
4643             Вызывает Usage->GraphNode->GetAllPins()[0]->MakeLinkTo(OutputPin)
4645           Операция — Index++
4647         Вызывает GraphNode->DestroyNode()
4648         Вызывает FocusedGraphEd->SetNodeSelection(Declaration->GraphNode, true)
```

<a id="sym-1057647"></a>

## FMaterialEditor::OnConvertRerouteToNamedReroute::__anonae1c74110b02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4628 · function

```
FMaterialEditor::OnConvertRerouteToNamedReroute::__anonae1c74110b02(UEdGraphPin& A, UEdGraphPin& B)
```

Лямбда AST · строки 4628–4628

```
4628 Захват лямбды — []
4628 Возвращает A.GetOwningNode()->NodePosY < B.GetOwningNode()->NodePosY
```

<a id="sym-1057648"></a>

## FMaterialEditor::OnConvertNamedRerouteToReroute

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4655 · function

```
void FMaterialEditor::OnConvertNamedRerouteToReroute()
```

AST · строки 4655–4731

```
4657 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4659   Объявляет — const FGraphPanelSelectionSet SelectedNodes = FocusedGraphEd->GetSelectedNodes();
4660   Если (SelectedNodes.Num() == 1)
4662     Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4664       Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4665       Если (GraphNode)
4667         Объявляет — UEdGraph* Graph = GraphNode->GetGraph();
4668         Объявляет — const FScopedTransaction Transaction(LOCTEXT("ConvertNamedRerouteToReroute", "Convert named reroute to reroute"));
4669         Вызывает Graph->Modify()
4671         Объявляет — UMaterialExpression* CurrentSelectedExpression = GraphNode->MaterialExpression;
4672         Объявляет — UMaterialExpressionNamedRerouteDeclaration* Declaration = Cast<UMaterialExpressionNamedRerouteDeclaration>(CurrentSelectedExpression);
4673         Если (!Declaration)
4675           Объявляет — UMaterialExpressionNamedRerouteUsage* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(CurrentSelectedExpression);
4676           Если (Usage)
4678             Записывает в Declaration значение Usage->Declaration
4681         Если (!Declaration)
4683           Завершает вызов без значения
4685         Объявляет — UEdGraphNode* DeclarationGraphNode = Declaration->GraphNode;
4686         Объявляет — FVector2D KnotPosition(DeclarationGraphNode->NodePosX + 50, DeclarationGraphNode->NodePosY);
4688         Объявляет — UMaterialExpression* Reroute = FMaterialEditorUtilities::CreateNewMaterialExpression(Graph, UMaterialExpressionReroute::StaticClass(), KnotPosition, false, true);
4689         Объявляет — auto KnotGraphNode = CastChecked<UMaterialGraphNode_Knot>(Reroute->GraphNode);
4691         Перебор — for (UEdGraphPin* Pin : DeclarationGraphNode->GetAllPins())
4693           Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
4695             Перебор — for (UEdGraphPin* InputPin : Pin->LinkedTo)
4697               Вызывает KnotGraphNode->GetInputPin()->MakeLinkTo(InputPin)
4700           Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
4702             Перебор — for (UEdGraphPin* OutputPin : Pin->LinkedTo)
4704               Вызывает KnotGraphNode->GetOutputPin()->MakeLinkTo(OutputPin)
4708         Вызывает DeclarationGraphNode->DestroyNode()
4710         Перебор — for(UMaterialExpression* Expression : Material->GetExpressions())
4712           Объявляет — auto* Usage = Cast<UMaterialExpressionNamedRerouteUsage>(Expression);
4713           Если (Usage && Usage->Declaration == Declaration)
4715             Объявляет — UEdGraphNode* UsageGraphNode = Usage->GraphNode;
4716             Если (UsageGraphNode)
4718               Объявляет — UEdGraphPin* Pin = Usage->GraphNode->GetAllPins()[0];
4719               Перебор — for (UEdGraphPin* OutputPin : Pin->LinkedTo)
4721                 Вызывает KnotGraphNode->GetOutputPin()->MakeLinkTo(OutputPin)
4723               Вызывает UsageGraphNode->DestroyNode()
```

<a id="sym-1057649"></a>

## FMaterialEditor::OnPreviewNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4733 · function

```
void FMaterialEditor::OnPreviewNode()
```

AST · строки 4733–4746

```
4735 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4736 Если (SelectedNodes.Num() == 1)
4738   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4740     Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt))
4742       Вызывает PreviewNode(GraphNode)
```

<a id="sym-1057650"></a>

## FMaterialEditor::OnPreviewHoveredNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4748 · function

```
void FMaterialEditor::OnPreviewHoveredNode()
```

AST · строки 4748–4757

```
4750 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4752   Если (SGraphPanel* GraphPanel = FocusedGraphEd->GetGraphPanel())
4754     Вызывает PreviewNode(Cast<UMaterialGraphNode>(GraphPanel->GetCurrentHoveredNode()))
```

<a id="sym-1057651"></a>

## FMaterialEditor::PreviewNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4759 · function

```
void FMaterialEditor::PreviewNode(UMaterialGraphNode * InGraphNode)
```

AST · строки 4759–4766

```
4761 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4763   Вызывает FocusedGraphEd->NotifyGraphChanged()
4765 Вызывает SetPreviewExpression(InGraphNode ? InGraphNode->MaterialExpression : nullptr)
```

<a id="sym-1057652"></a>

## FMaterialEditor::SetCustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4768 · function

```
void FMaterialEditor::SetCustomPrimitiveData(TConstArrayView<float> CustomFloats)
```

AST · строки 4768–4772

```
4770 Записывает в CustomPrimitiveDataFloats значение CustomFloats
4771 Вызывает UpdatePreviewCustomPrimitiveData()
```

<a id="sym-1057653"></a>

## FMaterialEditor::OnToggleRealtimePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4774 · function

```
void FMaterialEditor::OnToggleRealtimePreview()
```

AST · строки 4774–4797

```
4776 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4777 Если (SelectedNodes.Num() == 1)
4779   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4781     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4782     Если (GraphNode)
4784       Объявляет — UMaterialExpression* SelectedExpression = GraphNode->MaterialExpression;
4785       Записывает в SelectedExpression->bRealtimePreview значение !SelectedExpression->bRealtimePreview
4787       Если (SelectedExpression->bRealtimePreview)
4789         Записывает в SelectedExpression->bCollapsed значение false
4792       Вызывает RefreshExpressionPreviews()
4793       Вызывает SetMaterialDirty()
```

<a id="sym-1057654"></a>

## FMaterialEditor::OnSelectDownstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4799 · function

```
void FMaterialEditor::OnSelectDownstreamNodes()
```

AST · строки 4799–4853

```
4801 Объявляет — TArray<UMaterialGraphNode*> NodesToCheck;
4802 Объявляет — TArray<UMaterialGraphNode*> CheckedNodes;
4803 Объявляет — TArray<UMaterialGraphNode*> NodesToSelect;
4805 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4807 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4809   Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4810   Если (GraphNode)
4812     Вызывает NodesToCheck.Add(GraphNode)
4816 Цикл с условием — while (NodesToCheck.Num() > 0)
4818   Объявляет — UMaterialGraphNode* CurrentNode = NodesToCheck.Last();
4819   Перебор — for (UEdGraphPin* Pin : CurrentNode->Pins)
4821     Если (Pin->Direction == EGPD_Output)
4823       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
4825         Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Pin->LinkedTo[LinkIndex]->GetOwningNode());
4826         Если (LinkedNode)
4828           Объявляет — int32 FoundIndex = -1;
4829           Вызывает CheckedNodes.Find(LinkedNode, FoundIndex)
4831           Если (FoundIndex < 0)
4833             Вызывает NodesToSelect.Add(LinkedNode)
4834             Вызывает NodesToCheck.Add(LinkedNode)
4842   Вызывает CheckedNodes.Add(CurrentNode)
4843   Вызывает NodesToCheck.Remove(CurrentNode)
4846 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4848   Цикл — for (int32 Index = 0; Index < NodesToSelect.Num(); ++Index)
4850     Вызывает FocusedGraphEd->SetNodeSelection(NodesToSelect[Index], true)
```

<a id="sym-1057655"></a>

## FMaterialEditor::OnSelectUpstreamNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4855 · function

```
void FMaterialEditor::OnSelectUpstreamNodes()
```

AST · строки 4855–4909

```
4857 Объявляет — TArray<UMaterialGraphNode*> NodesToCheck;
4858 Объявляет — TArray<UMaterialGraphNode*> CheckedNodes;
4859 Объявляет — TArray<UMaterialGraphNode*> NodesToSelect;
4861 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4863 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
4865   Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt);
4866   Если (GraphNode)
4868     Вызывает NodesToCheck.Add(GraphNode)
4872 Цикл с условием — while (NodesToCheck.Num() > 0)
4874   Объявляет — UMaterialGraphNode* CurrentNode = NodesToCheck.Last();
4875   Перебор — for (UEdGraphPin* Pin : CurrentNode->Pins)
4877     Если (Pin->Direction == EGPD_Input)
4879       Цикл — for (int32 LinkIndex = 0; LinkIndex < Pin->LinkedTo.Num(); ++LinkIndex)
4881         Объявляет — UMaterialGraphNode* LinkedNode = Cast<UMaterialGraphNode>(Pin->LinkedTo[LinkIndex]->GetOwningNode());
4882         Если (LinkedNode)
4884           Объявляет — int32 FoundIndex = -1;
4885           Вызывает CheckedNodes.Find(LinkedNode, FoundIndex)
4887           Если (FoundIndex < 0)
4889             Вызывает NodesToSelect.Add(LinkedNode)
4890             Вызывает NodesToCheck.Add(LinkedNode)
4898   Вызывает CheckedNodes.Add(CurrentNode)
4899   Вызывает NodesToCheck.Remove(CurrentNode)
4902 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4904   Цикл — for (int32 Index = 0; Index < NodesToSelect.Num(); ++Index)
4906     Вызывает FocusedGraphEd->SetNodeSelection(NodesToSelect[Index], true)
```

<a id="sym-1057656"></a>

## FMaterialEditor::OnForceRefreshPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4911 · function

```
void FMaterialEditor::OnForceRefreshPreviews()
```

AST · строки 4911–4915

```
4913 Вызывает ForceRefreshExpressionPreviews()
4914 Вызывает RefreshPreviewViewport()
```

<a id="sym-1057657"></a>

## FMaterialEditor::OnCreateComment

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4917 · function

```
void FMaterialEditor::OnCreateComment()
```

AST · строки 4917–4923

```
4919 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4921   Вызывает CreateNewMaterialExpressionComment(FocusedGraphEd->GetPasteLocation2f())
```

<a id="sym-1057658"></a>

## FMaterialEditor::OnCreateComponentMaskNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4925 · function

```
void FMaterialEditor::OnCreateComponentMaskNode()
```

AST · строки 4925–4931

```
4927 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
4929   Вызывает CreateNewMaterialExpression(UMaterialExpressionComponentMask::StaticClass(), FocusedGraphEd->GetPasteLocation2f(), true, false)
```

<a id="sym-1057659"></a>

## FMaterialEditor::OnFindInMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4933 · function

```
void FMaterialEditor::OnFindInMaterial()
```

AST · строки 4933–4937

```
4935 Вызывает TabManager->TryInvokeTab(FMaterialEditorTabs::FindTabId)
4936 Вызывает FindResults->FocusForUse()
```

<a id="sym-1057660"></a>

## FMaterialEditor::OnGraphEditorFocused

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4939 · function

```
void FMaterialEditor::OnGraphEditorFocused(const TSharedRef<class SGraphEditor> & InGraphEditor)
```

AST · строки 4939–4960

```
4941 Если (FocusedGraphEdPtr == InGraphEditor)
4943   Завершает вызов без значения
4947 Записывает в FocusedGraphEdPtr значение InGraphEditor
4950 Объявляет — TSharedPtr<SWidget> TitleBar = FocusedGraphEdPtr.Pin()->GetTitleBar();
4951 Вызывает StaticCastSharedPtr<SMaterialEditorTitleBar>(TitleBar)->RequestRefresh()
4954 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
4956 Если (bHideUnrelatedNodes && SelectedNodes.Num() <= 0)
4958   Вызывает FocusedGraphEdPtr.Pin()->ResetAllNodesUnrelatedStates()
```

<a id="sym-1057661"></a>

## FMaterialEditor::OnGraphEditorBackgrounded

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4962 · function

```
void FMaterialEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

Выполняет присваивание FocusedGraphEdPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4962–4965

```
4964 Записывает в FocusedGraphEdPtr значение nullptr
```

<a id="sym-1057662"></a>

## FMaterialEditor::GetOnPromoteToParameterClass

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 4967 · function

```
UClass * FMaterialEditor::GetOnPromoteToParameterClass(const UEdGraphPin * TargetPin) const
```

AST · строки 4967–5048

```
4969 Объявляет — UMaterialGraphNode_Root* RootPinNode = Cast<UMaterialGraphNode_Root>(TargetPin->GetOwningNode());
4970 Объявляет — UMaterialGraphNode* OtherPinNode = Cast<UMaterialGraphNode>(TargetPin->GetOwningNode());
4972 Если (RootPinNode != nullptr)
4974   Объявляет — const UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(RootPinNode->GetGraph());
4975   Объявляет — const FMaterialInputInfo& MaterialInput = MaterialGraph->MaterialInputs[TargetPin->SourceIndex];
4976   Объявляет — EMaterialProperty PropertyId = MaterialInput.GetProperty();
4978   Выбор ветви — switch (PropertyId)
4980     Ветка MP_Opacity
4981     Ветка MP_Metallic
4982     Ветка MP_Specular
4983     Ветка MP_Roughness
4984     Ветка MP_Anisotropy
4985     Ветка MP_CustomData0
4986     Ветка MP_CustomData1
4987     Ветка MP_AmbientOcclusion
4988     Ветка MP_Refraction
4989     Ветка MP_PixelDepthOffset
4990     Ветка MP_OpacityMask
4991     Ветка MP_SurfaceThickness
4992     Ветка MP_Displacement
4993       Возвращает UMaterialExpressionScalarParameter::StaticClass()
4995     Ветка MP_WorldPositionOffset
4996     Ветка MP_EmissiveColor
4997     Ветка MP_BaseColor
4998     Ветка MP_SubsurfaceColor
4999     Ветка MP_SpecularColor
5000     Ветка MP_Normal
5001     Ветка MP_Tangent
5002       Возвращает UMaterialExpressionVectorParameter::StaticClass()
5004     Ветка MP_ShadingModel
5005       Возвращает UMaterialExpressionShadingModel::StaticClass()
5007     Ветка MP_FrontMaterial
5008       Возвращает nullptr
5012 Иначе
5012   Если (OtherPinNode)
5014     Объявляет — FName TargetPinName = OtherPinNode->GetShortenPinName(TargetPin->PinName);
5016     Цикл — for (FExpressionInputIterator It{ OtherPinNode->MaterialExpression }; It; ++It)
5018       Объявляет — FName InputName = OtherPinNode->MaterialExpression->GetInputName(It.Index);
5019       Записывает в InputName значение OtherPinNode->GetShortenPinName(InputName)
5021       Если (InputName == TargetPinName)
5023         Выбор ветви — switch (OtherPinNode->MaterialExpression->GetInputValueType(It.Index))
5025           Ветка MCT_Float1
5026           Ветка MCT_Float
5026             Возвращает UMaterialExpressionScalarParameter::StaticClass()
5028           Ветка MCT_Float2
5029           Ветка MCT_Float3
5030           Ветка MCT_Float4
5030             Возвращает UMaterialExpressionVectorParameter::StaticClass()
5032           Ветка MCT_StaticBool
5032             Возвращает UMaterialExpressionStaticBoolParameter::StaticClass()
5034           Ветка MCT_Texture2D
5035           Ветка MCT_TextureCube
5036           Ветка MCT_VolumeTexture
5037           Ветка MCT_Texture
5037             Возвращает UMaterialExpressionTextureObjectParameter::StaticClass()
5039           Ветка MCT_Substrate
5039             Возвращает nullptr
5042         Выходит из ближайшего цикла или switch — break;
5047 Возвращает nullptr
```

<a id="sym-1057663"></a>

## FMaterialEditor::OnPromoteToParameter

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5050 · function

```
void FMaterialEditor::OnPromoteToParameter(const FToolMenuContext & InMenuContext) const
```

AST · строки 5050–5085

```
5052 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5053 Объявляет — const UEdGraphPin* TargetPin = NodeContext->Pin;
5054 Объявляет — UMaterialGraphNode_Base* PinNode = Cast<UMaterialGraphNode_Base>(TargetPin->GetOwningNode());
5056 Объявляет — FMaterialGraphSchemaAction_NewNode Action;
5057 Записывает в Action.MaterialExpressionClass значение GetOnPromoteToParameterClass(TargetPin)
5059 Если (Action.MaterialExpressionClass != nullptr)
5061   Вызывает check(PinNode)
5062   Объявляет — UEdGraph* GraphObj = PinNode->GetGraph();
5063   Вызывает check(GraphObj)
5065   Объявляет — const FScopedTransaction Transaction(LOCTEXT("PromoteToParameter", "Promote To Parameter"));
5066   Вызывает GraphObj->Modify()
5069   Объявляет — FVector2f NewNodePos;
5070   Записывает в NewNodePos.X значение PinNode->NodePosX - 100.0f
5071   Записывает в NewNodePos.Y значение PinNode->NodePosY
5073   Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(Action.PerformAction(GraphObj, const_cast<UEdGraphPin*>(TargetPin), NewNodePos));
5075   Если (MaterialNode->MaterialExpression->HasAParameterName())
5077     Вызывает MaterialNode->MaterialExpression->SetParameterName(TargetPin->PinName)
5078     Вызывает MaterialNode->MaterialExpression->ValidateParameterName(false)
5081 Если (MaterialEditorInstance != nullptr)
5083   Вызывает SetEditorInstanceForWidgets()
```

<a id="sym-1057664"></a>

## FMaterialEditor::OnCanResetToDefault

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5087 · function

```
bool FMaterialEditor::OnCanResetToDefault(const FToolMenuContext & InMenuContext) const
```

AST · строки 5087–5128

```
5089 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5090 Если (!NodeContext)
5092   Возвращает false
5094 Объявляет — const UEdGraphPin* TargetPin = NodeContext->Pin;
5095 Объявляет — const UMaterialGraphNode_Root* RootPinNode = Cast<UMaterialGraphNode_Root>(TargetPin->GetOwningNode());
5096 Если (RootPinNode != nullptr)
5098   Объявляет — const UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(RootPinNode->GetGraph());
5099   Объявляет — const FMaterialInputInfo& MaterialInput = MaterialGraph->MaterialInputs[TargetPin->SourceIndex];
5100   Объявляет — const EMaterialProperty PropertyId = MaterialInput.GetProperty();
5101   Выбор ветви — switch (PropertyId)
5103     Ветка MP_BaseColor
5104     Ветка MP_Opacity
5105     Ветка MP_Metallic
5106     Ветка MP_Specular
5107     Ветка MP_Roughness
5108     Ветка MP_Anisotropy
5109     Ветка MP_CustomData0
5110     Ветка MP_CustomData1
5111     Ветка MP_AmbientOcclusion
5112     Ветка MP_Refraction
5113     Ветка MP_OpacityMask
5114     Ветка MP_SurfaceThickness
5115     Ветка MP_Displacement
5116     Ветка MP_WorldPositionOffset
5117     Ветка MP_EmissiveColor
5118     Ветка MP_SubsurfaceColor
5119     Ветка MP_Normal
5120     Ветка MP_Tangent
5121       Возвращает true
5123     Ветка default
5124       Возвращает false
5127 Возвращает false
```

<a id="sym-1057665"></a>

## FMaterialEditor::OnResetToDefault

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5130 · function

```
void FMaterialEditor::OnResetToDefault(const FToolMenuContext & InMenuContext) const
```

AST · строки 5130–5244

```
5132 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5133 Объявляет — const int32 PinIndex = NodeContext->Pin->SourceIndex;
5134 Объявляет — const UMaterialGraphNode_Root* RootPinNode = Cast<UMaterialGraphNode_Root>(NodeContext->Pin->GetOwningNode());
5136 Если (RootPinNode != nullptr)
5138   Объявляет — UEdGraphPin* TargetPin = RootPinNode->GetPinAt(PinIndex);
5140   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("GraphEditor", "ResetPinToDefault", "Reset Pin Value to its default" ) );
5141   Вызывает TargetPin->Modify()
5143   Объявляет — const UMaterialGraph* MaterialGraph = CastChecked<UMaterialGraph>(RootPinNode->GetGraph());
5144   Объявляет — const FMaterialInputInfo& MaterialInput = MaterialGraph->MaterialInputs[TargetPin->SourceIndex];
5145   Объявляет — const EMaterialProperty PropertyId = MaterialInput.GetProperty();
5146   Объявляет — UMaterialEditorOnlyData* EditorOnlyData = Material->GetEditorOnlyData();
5147   Выбор ветви — switch (PropertyId)
5149     Ветка MP_BaseColor
5150       Записывает в EditorOnlyData->BaseColor.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_BaseColor)
5151       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->BaseColor.GetDefaultValue())
5152       Выходит из ближайшего цикла или switch — break;
5154     Ветка MP_Opacity
5155       Записывает в EditorOnlyData->Opacity.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Opacity).X
5156       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Opacity.GetDefaultValue())
5157       Выходит из ближайшего цикла или switch — break;
5159     Ветка MP_Metallic
5160       Записывает в EditorOnlyData->Metallic.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Metallic).X
5161       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Metallic.GetDefaultValue())
5162       Выходит из ближайшего цикла или switch — break;
5164     Ветка MP_Specular
5165       Записывает в EditorOnlyData->Specular.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Specular).X
5166       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Specular.GetDefaultValue())
5167       Выходит из ближайшего цикла или switch — break;
5169     Ветка MP_Roughness
5170       Записывает в EditorOnlyData->Roughness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Roughness).X
5171       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Roughness.GetDefaultValue())
5172       Выходит из ближайшего цикла или switch — break;
5174     Ветка MP_Anisotropy
5175       Записывает в EditorOnlyData->Anisotropy.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Anisotropy).X
5176       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Anisotropy.GetDefaultValue())
5177       Выходит из ближайшего цикла или switch — break;
5179     Ветка MP_CustomData0
5180       Записывает в EditorOnlyData->ClearCoat.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_CustomData0).X
5181       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->ClearCoat.GetDefaultValue())
5182       Выходит из ближайшего цикла или switch — break;
5184     Ветка MP_CustomData1
5185       Записывает в EditorOnlyData->ClearCoatRoughness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_CustomData1).X
5186       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->ClearCoatRoughness.GetDefaultValue())
5187       Выходит из ближайшего цикла или switch — break;
5189     Ветка MP_AmbientOcclusion
5190       Записывает в EditorOnlyData->AmbientOcclusion.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_AmbientOcclusion).X
5191       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->AmbientOcclusion.GetDefaultValue())
5192       Выходит из ближайшего цикла или switch — break;
5194     Ветка MP_Refraction
5195       Записывает в EditorOnlyData->Refraction.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Refraction).X
5196       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Refraction.GetDefaultValue())
5197       Выходит из ближайшего цикла или switch — break;
5199     Ветка MP_OpacityMask
5200       Записывает в EditorOnlyData->OpacityMask.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_OpacityMask).X
5201       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->OpacityMask.GetDefaultValue())
5202       Выходит из ближайшего цикла или switch — break;
5204     Ветка MP_SurfaceThickness
5205       Записывает в EditorOnlyData->SurfaceThickness.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_SurfaceThickness).X
5206       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->SurfaceThickness.GetDefaultValue())
5207       Выходит из ближайшего цикла или switch — break;
5209     Ветка MP_Displacement
5210       Записывает в EditorOnlyData->Displacement.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Displacement).X
5211       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Displacement.GetDefaultValue())
5212       Выходит из ближайшего цикла или switch — break;
5214     Ветка MP_WorldPositionOffset
5215       Записывает в EditorOnlyData->WorldPositionOffset.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_WorldPositionOffset)
5216       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->WorldPositionOffset.GetDefaultValue())
5217       Выходит из ближайшего цикла или switch — break;
5219     Ветка MP_EmissiveColor
5220       Записывает в EditorOnlyData->EmissiveColor.Constant значение FLinearColor(FMaterialAttributeDefinitionMap::GetDefaultValue(MP_EmissiveColor))
5221       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->EmissiveColor.GetDefaultValue())
5222       Выходит из ближайшего цикла или switch — break;
5224     Ветка MP_SubsurfaceColor
5225       Записывает в EditorOnlyData->SubsurfaceColor.Constant значение FLinearColor(FMaterialAttributeDefinitionMap::GetDefaultValue(MP_SubsurfaceColor))
5226       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->SubsurfaceColor.GetDefaultValue())
5227       Выходит из ближайшего цикла или switch — break;
5229     Ветка MP_Normal
5230       Записывает в EditorOnlyData->Normal.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Normal)
5231       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Normal.GetDefaultValue())
5232       Выходит из ближайшего цикла или switch — break;
5234     Ветка MP_Tangent
5235       Записывает в EditorOnlyData->Tangent.Constant значение FMaterialAttributeDefinitionMap::GetDefaultValue(MP_Tangent)
5236       Вызывает TargetPin->GetSchema()->TrySetDefaultValue(*TargetPin, EditorOnlyData->Tangent.GetDefaultValue())
5237       Выходит из ближайшего цикла или switch — break;
5239     Ветка default
5240       Выходит из ближайшего цикла или switch — break;
5242   Вызывает FMaterialEditorUtilities::UpdateMaterialAfterGraphChange(MaterialGraph)
```

<a id="sym-1057666"></a>

## FMaterialEditor::OnCanDeletePin

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5246 · function

```
bool FMaterialEditor::OnCanDeletePin(const FToolMenuContext & InMenuContext) const
```

AST · строки 5246–5261

```
5248 Если (UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>())
5250   Если (UEdGraphPin* TargetPin = const_cast<UEdGraphPin*>(NodeContext->Pin))
5252     Объявляет — UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(TargetPin->GetOwningNode());
5253     Если (MaterialGraphNode && MaterialGraphNode->MaterialExpression)
5255       Возвращает MaterialGraphNode->MaterialExpression->CanDeletePin(TargetPin->Direction, TargetPin->SourceIndex)
5260 Возвращает false
```

<a id="sym-1057667"></a>

## FMaterialEditor::OnDeletePin

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5263 · function

```
void FMaterialEditor::OnDeletePin(const FToolMenuContext & InMenuContext) const
```

AST · строки 5263–5278

```
5265 Если (UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>())
5267   Если (UEdGraphPin* TargetPin = const_cast<UEdGraphPin*>(NodeContext->Pin))
5269     Объявляет — UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(TargetPin->GetOwningNode());
5270     Если (MaterialGraphNode && MaterialGraphNode->MaterialExpression)
5272       Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeletePin", "Delete Pin"));
5273       Вызывает MaterialGraphNode->MaterialExpression->Modify()
5274       Вызывает MaterialGraphNode->MaterialExpression->DeletePin(TargetPin->Direction, TargetPin->SourceIndex)
```

<a id="sym-1057668"></a>

## FMaterialEditor::OnCanPromoteToParameter

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5280 · function

```
bool FMaterialEditor::OnCanPromoteToParameter(const FToolMenuContext & InMenuContext) const
```

AST · строки 5280–5295

```
5282 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5283 Если (!NodeContext)
5285   Возвращает false
5288 Объявляет — const UEdGraphPin* TargetPin = NodeContext->Pin;
5289 Если (TargetPin && (TargetPin->Direction == EEdGraphPinDirection::EGPD_Input) && (TargetPin->LinkedTo.Num() == 0))
5291   Возвращает GetOnPromoteToParameterClass(TargetPin) != nullptr
5294 Возвращает false
```

<a id="sym-1057669"></a>

## FMaterialEditor::OnCreateSubstrateNodeForPin

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5297 · function

```
void FMaterialEditor::OnCreateSubstrateNodeForPin(const FToolMenuContext & InMenuContext,ESubstrateNodeForPin NodeForPin) const
```

AST · строки 5297–5360

```
5299 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5300 Объявляет — const UEdGraphPin* TargetPin = NodeContext->Pin;
5301 Объявляет — UMaterialGraphNode_Base* PinNode = Cast<UMaterialGraphNode_Base>(TargetPin->GetOwningNode());
5302 Объявляет — const bool bTargetPinIsInput = TargetPin->Direction == EEdGraphPinDirection::EGPD_Input;
5304 Объявляет — FMaterialGraphSchemaAction_NewNode Action;
5305 Записывает в Action.MaterialExpressionClass значение UMaterialExpressionSubstrateSlabBSDF::StaticClass()
5306 Если (NodeForPin == ESubstrateNodeForPin::HorizontalMix)
5308   Записывает в Action.MaterialExpressionClass значение UMaterialExpressionSubstrateHorizontalMixing::StaticClass()
5310 Иначе
5310   Если (NodeForPin == ESubstrateNodeForPin::VerticalLayer)
5312     Записывает в Action.MaterialExpressionClass значение UMaterialExpressionSubstrateVerticalLayering::StaticClass()
5314   Иначе
5314     Если (NodeForPin == ESubstrateNodeForPin::Weight)
5316       Записывает в Action.MaterialExpressionClass значение UMaterialExpressionSubstrateWeight::StaticClass()
5318     Иначе
5318       Если (NodeForPin == ESubstrateNodeForPin::Select)
5320         Записывает в Action.MaterialExpressionClass значение UMaterialExpressionSubstrateSelect::StaticClass()
5323 Вызывает check(PinNode)
5324 Объявляет — UEdGraph* GraphObj = PinNode->GetGraph();
5325 Вызывает check(GraphObj)
5327 Объявляет — const FScopedTransaction Transaction(LOCTEXT("CreateSubstrateNode", "Create Substrate Node"));
5328 Вызывает GraphObj->Modify()
5331 Объявляет — FVector2f NewNodePos;
5332 Записывает в NewNodePos.X значение PinNode->NodePosX + (bTargetPinIsInput ? -300 : 300)
5333 Записывает в NewNodePos.Y значение PinNode->NodePosY
5336 Если (bTargetPinIsInput)
5338   Объявляет — UMaterialGraphNode* NewNode = Cast<UMaterialGraphNode>(Action.PerformAction(GraphObj, const_cast<UEdGraphPin*>(TargetPin), NewNodePos));
5340 Иначе
5343   Объявляет — UMaterialGraphNode* NewNode = Cast<UMaterialGraphNode>(Action.PerformAction(GraphObj, nullptr, NewNodePos));
5346   Объявляет — UMaterialGraphNode* TargetPinNode = Cast<UMaterialGraphNode>(TargetPin->GetOwningNode());
5348   Вызывает check(NewNode->MaterialExpression->GetInput(0) && TargetPin->SourceIndex < TargetPinNode->MaterialExpression->GetOutputs().Num())
5350   Объявляет — FName TargetPinName = TargetPinNode->MaterialExpression->GetOutputs()[TargetPin->SourceIndex].OutputName;
5351   Вызывает UMaterialEditingLibrary::ConnectMaterialExpressions(TargetPinNode->MaterialExpression, TargetPinName.ToString(), NewNode->MaterialExpression, FString())
5353   Вызывает Material->MaterialGraph->RebuildGraph()
5356 Если (MaterialEditorInstance != nullptr)
5358   Вызывает SetEditorInstanceForWidgets()
```

<a id="sym-1057670"></a>

## FMaterialEditor::OnCanCreateSubstrateNodeForPin

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5362 · function

```
bool FMaterialEditor::OnCanCreateSubstrateNodeForPin(const FToolMenuContext & InMenuContext,ESubstrateNodeForPin NodeForPin) const
```

AST · строки 5362–5379

```
5364 Объявляет — UGraphNodeContextMenuContext* NodeContext = InMenuContext.FindContext<UGraphNodeContextMenuContext>();
5365 Объявляет — const UEdGraphPin* TargetPin = NodeContext->Pin;
5366 Объявляет — UMaterialGraphNode_Root* RootPinNode = Cast<UMaterialGraphNode_Root>(TargetPin->GetOwningNode());
5367 Объявляет — UMaterialGraphNode* OtherPinNode = Cast<UMaterialGraphNode>(TargetPin->GetOwningNode());
5369 Если ((TargetPin->Direction == EEdGraphPinDirection::EGPD_Input) && (TargetPin->LinkedTo.Num() == 0))
5371   Возвращает FSubstrateWidget::HasInputSubstrateType(TargetPin)
5373 Иначе
5373   Если ((TargetPin->Direction == EEdGraphPinDirection::EGPD_Output) && (TargetPin->LinkedTo.Num() == 0) && NodeForPin != ESubstrateNodeForPin::Slab)
5375     Возвращает FSubstrateWidget::HasOutputSubstrateType(TargetPin)
5378 Возвращает false
```

<a id="sym-1057671"></a>

## FMaterialEditor::GetDocLinkForSelectedNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5381 · function

```
FString FMaterialEditor::GetDocLinkForSelectedNode()
```

AST · строки 5381–5400

```
5383 Объявляет — FString DocumentationLink;
5385 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5386 Если (SelectedNodes.Num() == 1)
5388   Объявляет — UObject* ObjectInSelection = *SelectedNodes.begin();
5389   Если (ObjectInSelection != NULL)
5391     Объявляет — UMaterialGraphNode* SelectedGraphNode = Cast<UMaterialGraphNode>(ObjectInSelection);
5392     Объявляет — FString DocLink = SelectedGraphNode->GetDocumentationLink();
5393     Объявляет — FString DocExcerpt = SelectedGraphNode->GetDocumentationExcerptName();
5395     Записывает в DocumentationLink значение FEditorClassUtils::GetDocumentationLinkFromExcerpt(DocLink, DocExcerpt)
5399 Возвращает DocumentationLink
```

<a id="sym-1057672"></a>

## FMaterialEditor::GetDocLinkBaseUrlForSelectedNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5402 · function

```
FString FMaterialEditor::GetDocLinkBaseUrlForSelectedNode()
```

AST · строки 5402–5421

```
5404 Объявляет — FString DocumentationLinkBaseUrl;
5406 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
5407 Если (SelectedNodes.Num() == 1)
5409   Объявляет — UObject* ObjectInSelection = *SelectedNodes.begin();
5410   Если (ObjectInSelection != NULL)
5412     Объявляет — UMaterialGraphNode* SelectedGraphNode = Cast<UMaterialGraphNode>(ObjectInSelection);
5413     Объявляет — FString DocLink = SelectedGraphNode->GetDocumentationLink();
5414     Объявляет — FString DocExcerpt = SelectedGraphNode->GetDocumentationExcerptName();
5416     Записывает в DocumentationLinkBaseUrl значение FEditorClassUtils::GetDocumentationLinkBaseUrlFromExcerpt(DocLink, DocExcerpt)
5420 Возвращает DocumentationLinkBaseUrl
```

<a id="sym-1057673"></a>

## FMaterialEditor::OnGoToDocumentation

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5423 · function

```
void FMaterialEditor::OnGoToDocumentation()
```

AST · строки 5423–5431

```
5425 Объявляет — FString DocumentationLink = GetDocLinkForSelectedNode();
5426 Объявляет — FString DocumentationLinkBaseUrl = GetDocLinkBaseUrlForSelectedNode();
5427 Если (!DocumentationLink.IsEmpty())
5429   Вызывает IDocumentation::Get()->Open(DocumentationLink, FDocumentationSourceInfo(TEXT("rightclick_matnode")), DocumentationLinkBaseUrl)
```

<a id="sym-1057674"></a>

## FMaterialEditor::CanGoToDocumentation

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5433 · function

```
bool FMaterialEditor::CanGoToDocumentation()
```

AST · строки 5433–5437

```
5435 Объявляет — FString DocumentationLink = GetDocLinkForSelectedNode();
5436 Возвращает !DocumentationLink.IsEmpty()
```

<a id="sym-1057675"></a>

## FMaterialEditor::OnGoToDefinition

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5439 · function

```
void FMaterialEditor::OnGoToDefinition()
```

AST · строки 5439–5448

```
5441 Если (UMaterialGraphNode* Node = GetFirstSelectedGraphNode())
5443   Если (Node->CanJumpToDefinition())
5445     Вызывает Node->JumpToDefinition()
```

<a id="sym-1057676"></a>

## FMaterialEditor::CanGoToDefinition

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5450 · function

```
bool FMaterialEditor::CanGoToDefinition() const
```

AST · строки 5450–5458

```
5452 Если (UMaterialGraphNode* Node = GetFirstSelectedGraphNode())
5454   Возвращает Node->CanJumpToDefinition()
5457 Возвращает false
```

<a id="sym-1057677"></a>

## FMaterialEditor::RenameAssetFromRegistry

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5460 · function

```
void FMaterialEditor::RenameAssetFromRegistry(const FAssetData & InAddedAssetData,const FString & InNewName)
```

AST · строки 5460–5469

```
5463 Объявляет — UClass* Asset = FindObject<UClass>(InAddedAssetData.AssetClassPath);
5465 Если (Asset->IsChildOf(UMaterialFunction::StaticClass()))
5467   Вызывает ForceRefreshExpressionPreviews()
```

<a id="sym-1057678"></a>

## FMaterialEditor::OnMaterialUsageFlagsChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5471 · function

```
void FMaterialEditor::OnMaterialUsageFlagsChanged(UMaterial * MaterialThatChanged,int32 FlagThatChanged)
```

AST · строки 5471–5483

```
5473 Объявляет — EMaterialUsage Flag = static_cast<EMaterialUsage>(FlagThatChanged);
5478 Если ((MaterialThatChanged == OriginalMaterial) && !MaterialFunction)
5480   Вызывает Material->SetUsageByFlag(Flag, OriginalMaterial->GetUsageByFlag(Flag))
5481   Вызывает UpdatePreviewMaterial()
```

<a id="sym-1057679"></a>

## GatherMaterialsToOverride

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5485 · function

```
void GatherMaterialsToOverride(const TObjectPtr<UMaterialFunction> & MaterialFunction,const TObjectPtr<UMaterial> & Material,TObjectPtr<UMaterial> OriginalMaterial,TArray<UMaterial * > & OutMaterialsToOverride)
```

AST · строки 5485–5520

```
5487 Если (MaterialFunction)
5490   Цикл — for (TObjectIterator<UMaterial> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
5492     Объявляет — UMaterial* CurrentMaterial = *It;
5493     Если (CurrentMaterial != Material)
5495       Объявляет — bool bUpdate = false;
5496       Цикл — for (int32 FunctionIndex = 0; FunctionIndex < CurrentMaterial->GetCachedExpressionData().FunctionInfos.Num(); FunctionIndex++)
5498         Если (CurrentMaterial->GetCachedExpressionData().FunctionInfos[FunctionIndex].Function == MaterialFunction->ParentFunction)
5500           Записывает в bUpdate значение true
5501           Выходит из ближайшего цикла или switch — break;
5505       Если (bUpdate)
5507         Вызывает OutMaterialsToOverride.Add(CurrentMaterial)
5512 Иначе
5516   Вызывает OutMaterialsToOverride.Add(Material)
5518   Вызывает OutMaterialsToOverride.Add(OriginalMaterial)
```

<a id="sym-1057680"></a>

## FMaterialEditor::SetNumericParameterDefaultOnDependentMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5522 · function

```
void FMaterialEditor::SetNumericParameterDefaultOnDependentMaterials(EMaterialParameterType Type,FName ParameterName,const UE::Shader::FValue & Value)
```

AST · строки 5522–5550

```
5524 Объявляет — TArray<UMaterial*> MaterialsToOverride;
5525 Вызывает GatherMaterialsToOverride(MaterialFunction, Material, OriginalMaterial, MaterialsToOverride)
5527 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform_Checked(GEditor->GetEditorWorldContext().World()->GetFeatureLevel());
5528 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialsToOverride.Num(); MaterialIndex++)
5530   Объявляет — UMaterial* CurrentMaterial = MaterialsToOverride[MaterialIndex];
5531   Вызывает CurrentMaterial->SetNumericParameterDefault(Type, ParameterName, Value, ShaderPlatform)
5535 Цикл — for (TObjectIterator<UMaterialInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
5537   Объявляет — UMaterialInstance* CurrentMaterialInstance = *It;
5541   Если (CurrentMaterialInstance->bHasStaticPermutationResource)
5543     Объявляет — UMaterial* BaseMaterial = CurrentMaterialInstance->GetMaterial();
5544     Если (MaterialsToOverride.Contains(BaseMaterial))
5546       Вызывает CurrentMaterialInstance->SetNumericParameterDefault(Type, ParameterName, Value, ShaderPlatform)
```

<a id="sym-1057681"></a>

## FMaterialEditor::ClearNumericParameterDefaultOnDependentMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5552 · function

```
void FMaterialEditor::ClearNumericParameterDefaultOnDependentMaterials(EMaterialParameterType Type,FName ParameterName)
```

AST · строки 5552–5580

```
5554 Объявляет — TArray<UMaterial*> MaterialsToOverride;
5555 Вызывает GatherMaterialsToOverride(MaterialFunction, Material, OriginalMaterial, MaterialsToOverride)
5557 Объявляет — EShaderPlatform ShaderPlatform = GetFeatureLevelShaderPlatform_Checked(GEditor->GetEditorWorldContext().World()->GetFeatureLevel());
5558 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < MaterialsToOverride.Num(); MaterialIndex++)
5560   Объявляет — UMaterial* CurrentMaterial = MaterialsToOverride[MaterialIndex];
5561   Вызывает CurrentMaterial->ClearNumericParameterDefault(Type, ParameterName, ShaderPlatform)
5565 Цикл — for (TObjectIterator<UMaterialInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
5567   Объявляет — UMaterialInstance* CurrentMaterialInstance = *It;
5571   Если (CurrentMaterialInstance->bHasStaticPermutationResource)
5573     Объявляет — UMaterial* BaseMaterial = CurrentMaterialInstance->GetMaterial();
5574     Если (MaterialsToOverride.Contains(BaseMaterial))
5576       Вызывает CurrentMaterialInstance->ClearNumericParameterDefault(Type, ParameterName, ShaderPlatform)
```

<a id="sym-1057682"></a>

## FMaterialEditor::OnNumericParameterDefaultChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5582 · function

```
void FMaterialEditor::OnNumericParameterDefaultChanged(class UMaterialExpression * Expression,EMaterialParameterType Type,FName ParameterName,const UE::Shader::FValue & Value)
```

AST · строки 5582–5593

```
5584 Вызывает check(Expression)
5586 Если (Expression->Material == Material && OriginalMaterial)
5588   Вызывает SetNumericParameterDefaultOnDependentMaterials(Type, ParameterName, Value)
5589   Вызывает OverriddenNumericParametersToRevert.Add(MakeTuple(Type, ParameterName))
5592 Вызывает OnParameterDefaultChanged()
```

<a id="sym-1057683"></a>

## FMaterialEditor::OnParameterDefaultChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5595 · function

```
void FMaterialEditor::OnParameterDefaultChanged()
```

AST · строки 5595–5605

```
5598 Если (Material->WritesToRuntimeVirtualTexture())
5600   Вызывает ENQUEUE_RENDER_COMMAND(FlushVTCommand)([](FRHICommandListImmediate& RHICmdList) { GetRendererModule().FlushVirtualTextureCache(); })
```

<a id="sym-1057684"></a>

## FMaterialEditor::OnParameterDefaultChanged::__anonae1c74110c02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5601 · function

```
FMaterialEditor::OnParameterDefaultChanged::__anonae1c74110c02(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 5601–5603

```
5600 Захват лямбды — []
5602 Вызывает GetRendererModule().FlushVirtualTextureCache()
```

<a id="sym-1057685"></a>

## FMaterialEditor::SpawnTab_Preview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5607 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Preview(const FSpawnTabArgs & Args)
```

AST · строки 5607–5646

```
5609 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("ViewportTabTitle", "Viewport")) [ SNew( SOverlay ) + SOverlay::Slot() [ PreviewViewport.ToSharedRef() ] + SOverlay::Slot() [ PreviewUIViewport.ToSharedRef() ] + SOverlay::Slot() .Padding(8) .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SNotificationBackground) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(6.f) .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(NumShadersText, STextBlock) ] ] ] ];
5641 Вызывает NumShadersText->SetVisibility(MaterialFunction ? EVisibility::Collapsed : EVisibility::Visible)
5643 Вызывает PreviewViewport->OnAddedToTab( SpawnedTab )
5645 Возвращает SpawnedTab
```

<a id="sym-1057686"></a>

## FMaterialEditor::SpawnTab_MaterialProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5648 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_MaterialProperties(const FSpawnTabArgs & Args)
```

AST · строки 5648–5663

```
5650 Объявляет — TSharedPtr<SDockTab> DetailsTab = SNew(SDockTab) .Label( LOCTEXT("MaterialDetailsTitle", "Details") ) [ MaterialDetailsView.ToSharedRef() ];
5656 Если (FocusedGraphEdPtr.IsValid())
5659   Вызывает FocusedGraphEdPtr.Pin()->ClearSelectionSet()
5661 Записывает в SpawnedDetailsTab значение DetailsTab
5662 Возвращает DetailsTab.ToSharedRef()
```

<a id="sym-1057687"></a>

## FMaterialEditor::SpawnTab_Palette

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5665 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Palette(const FSpawnTabArgs & Args)
```

AST · строки 5665–5680

```
5667 Вызывает check( Args.GetTabId() == FMaterialEditorTabs::PaletteTabId )
5669 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialPaletteTitle", "Palette")) [ SNew( SBox ) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MaterialPalette"))) [ Palette.ToSharedRef() ] ];
5679 Возвращает SpawnedTab
```

<a id="sym-1057688"></a>

## FMaterialEditor::SpawnTab_NamedReroutes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5682 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_NamedReroutes(const FSpawnTabArgs & Args)
```

AST · строки 5682–5697

```
5684 Вызывает check(Args.GetTabId() == FMaterialEditorTabs::NamedReroutesTabId)
5686 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialNamedReroutesTitle", "Named Reroutes")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MaterialNamedReroutes"))) [ NamedReroutesPanel.ToSharedRef() ] ];
5696 Возвращает SpawnedTab
```

<a id="sym-1057689"></a>

## FMaterialEditor::SpawnTab_Find

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5699 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Find(const FSpawnTabArgs & Args)
```

AST · строки 5699–5714

```
5701 Вызывает check(Args.GetTabId() == FMaterialEditorTabs::FindTabId)
5703 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialFindTitle", "Find Results")) [ SNew(SBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("MaterialFind"))) [ FindResults.ToSharedRef() ] ];
5713 Возвращает SpawnedTab
```

<a id="sym-1057690"></a>

## FMaterialEditor::SpawnTab_PreviewSettings

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5716 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_PreviewSettings(const FSpawnTabArgs & Args)
```

AST · строки 5716–5737

```
5718 Вызывает check(Args.GetTabId() == FMaterialEditorTabs::PreviewSettingsTabId)
5720 Объявляет — TSharedRef<SWidget> InWidget = SNullWidget::NullWidget;
5721 Если (PreviewViewport.IsValid())
5723   Объявляет — FAdvancedPreviewSceneModule& AdvancedPreviewSceneModule = FModuleManager::LoadModuleChecked<FAdvancedPreviewSceneModule>("AdvancedPreviewScene");
5724   Записывает в InWidget значение AdvancedPreviewSceneModule.CreateAdvancedPreviewSceneSettingsWidget(PreviewViewport->GetPreviewScene())
5727 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("PreviewSceneSettingsTab", "Preview Scene Settings")) [ SNew(SBox) [ InWidget ] ];
5736 Возвращает SpawnedTab
```

<a id="sym-1057691"></a>

## FMaterialEditor::SpawnTab_ParameterDefaults

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5739 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_ParameterDefaults(const FSpawnTabArgs & Args)
```

AST · строки 5739–5751

```
5741 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("Parameters", "Parameters")) [ SNew(SBox) [ MaterialParametersOverviewWidget.ToSharedRef() ] ];
5750 Возвращает SpawnedTab
```

<a id="sym-1057692"></a>

## FMaterialEditor::SpawnTab_CustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5753 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_CustomPrimitiveData(const FSpawnTabArgs & Args)
```

AST · строки 5753–5765

```
5755 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("CustomPrimitiveData", "Custom Primitive Data")) [ SNew(SBox) [ MaterialCustomPrimitiveDataWidget.ToSharedRef() ] ];
5764 Возвращает SpawnedTab
```

<a id="sym-1057693"></a>

## FMaterialEditor::SpawnTab_LayerProperties

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5767 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_LayerProperties(const FSpawnTabArgs & Args)
```

AST · строки 5767–5780

```
5769 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialLayerPropertiesTitle", "Layer Parameter Preview")) [ SNew(SBorder) .Padding(4) [ MaterialLayersFunctionsInstance.ToSharedRef() ] ];
5779 Возвращает SpawnedTab
```

<a id="sym-1057694"></a>

## FMaterialEditor::SpawnTab_Substrate

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5782 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_Substrate(const FSpawnTabArgs & Args)
```

AST · строки 5782–5796

```
5784 Вызывает check(Args.GetTabId() == FMaterialEditorTabs::SubstrateTabId)
5786 Объявляет — TSharedRef<SDockTab> SubstrateTab = SNew(SDockTab) .Label(LOCTEXT("MaterialSubstrateTabTitle", "Substrate")) [ SNew(SBox) [ SubstrateWidget.ToSharedRef() ] ];
5795 Возвращает SubstrateTab
```

<a id="sym-1057695"></a>

## FMaterialEditor::SpawnTab_MaterialExpressionsOverview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5798 · function

```
TSharedRef<SDockTab> FMaterialEditor::SpawnTab_MaterialExpressionsOverview(const FSpawnTabArgs & Args)
```

AST · строки 5798–5812

```
5800 Вызывает check(Args.GetTabId() == FMaterialEditorTabs::MaterialOverviewTabId)
5802 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .Label(LOCTEXT("MaterialOverviewTabTitle", "Nodes Overview")) [ SNew(SBox) [ MaterialExpressionsOverviewWidget.ToSharedRef() ] ];
5811 Возвращает SpawnedTab
```

<a id="sym-1057696"></a>

## FMaterialEditor::SetPreviewExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5814 · function

```
void FMaterialEditor::SetPreviewExpression(UMaterialExpression * NewPreviewExpression)
```

AST · строки 5814–5884

```
5816 Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(NewPreviewExpression);
5819 Если (!NewPreviewExpression || PreviewExpression == NewPreviewExpression)
5821   Если (FunctionOutput)
5823     Записывает в FunctionOutput->bLastPreviewed значение false
5826   Записывает в PreviewExpression значение nullptr
5828   Если (ExpressionPreviewMaterial)
5830     Вызывает ExpressionPreviewMaterial->GetExpressionCollection().Empty()
5834   Вызывает SetPreviewMaterial(Material)
5837   Вызывает UpdatePreviewMaterial()
5839 Иначе
5841   Если (ExpressionPreviewMaterial == nullptr)
5844     Записывает в ExpressionPreviewMaterial значение NewObject<UPreviewMaterial>(GetTransientPackage(), NAME_None, RF_Public | RF_Transactional)
5845     Записывает в ExpressionPreviewMaterial->bIsPreviewMaterial значение true
5846     Записывает в ExpressionPreviewMaterial->bEnableNewHLSLGenerator значение Material->IsUsingNewHLSLGenerator()
5847     Если (Material->IsUIMaterial())
5849       Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_UI
5851     Иначе
5851       Если (Material->IsPostProcessMaterial())
5853         Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_PostProcess
5857   Если (FunctionOutput)
5859     Записывает в FunctionOutput->bLastPreviewed значение true
5861   Иначе
5864     Объявляет — UMaterialExpressionBreakMaterialAttributes* BreakExpr = Cast<UMaterialExpressionBreakMaterialAttributes>(NewPreviewExpression);
5865     Если ( BreakExpr && BreakExpr->GetInput(0) && BreakExpr->GetInput(0)->Expression )
5867       Записывает в NewPreviewExpression значение BreakExpr->GetInput(0)->Expression
5873   Вызывает ExpressionPreviewMaterial->AssignExpressionCollection(Material->GetExpressionCollection())
5876   Вызывает SetPreviewMaterial( ExpressionPreviewMaterial )
5879   Записывает в PreviewExpression значение NewPreviewExpression
5882   Вызывает UpdatePreviewMaterial()
```

<a id="sym-1057697"></a>

## FMaterialEditor::JumpToNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5886 · function

```
void FMaterialEditor::JumpToNode(const UEdGraphNode * Node)
```

AST · строки 5886–5902

```
5888 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
5890   Если (Node->GetGraph() != FocusedGraphEd->GetCurrentGraph())
5892     Вызывает JumpToHyperlink(Node->GetGraph())
5895     Вызывает FocusedGraphEdPtr.Pin()->JumpToNode(Node, false)
5897   Иначе
5899     Вызывает FocusedGraphEd->JumpToNode(Node, false)
```

<a id="sym-1057698"></a>

## FMaterialEditor::FindOpenTabsContainingDocument

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5904 · function

```
bool FMaterialEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

AST · строки 5904–5914

```
5906 Объявляет — int32 StartingCount = Results.Num();
5908 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
5910 Вызывает DocumentManager->FindMatchingTabs(Payload, /*inout*/ Results)
5913 Возвращает (StartingCount != Results.Num())
```

<a id="sym-1057699"></a>

## FMaterialEditor::OpenDocument

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5916 · function

```
TSharedPtr<SDockTab> FMaterialEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

AST · строки 5916–5922

```
5918 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
5919 Объявляет — TSharedPtr<SDockTab> DocumentTab = DocumentManager->OpenDocument(Payload, Cause);
5921 Возвращает DocumentTab
```

<a id="sym-1057700"></a>

## FMaterialEditor::CloseDocumentTab

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5924 · function

```
void FMaterialEditor::CloseDocumentTab(const UObject * DocumentID)
```

AST · строки 5924–5928

```
5926 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(DocumentID);
5927 Вызывает DocumentManager->CloseTab(Payload)
```

<a id="sym-1057701"></a>

## FMaterialEditor::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5930 · function

```
UMaterialExpression * FMaterialEditor::CreateNewMaterialExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const UEdGraph * Graph)
```

AST · строки 5930–5995

```
5932 Объявляет — UMaterialExpression* DefaultExpression = CastChecked<UMaterialExpression>(NewExpressionClass->GetDefaultObject());
5933 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
5934 Объявляет — UMaterialGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UMaterialGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(Material->MaterialGraph);
5935 Вызывает ExpressionGraph->Modify()
5937 Если (!DefaultExpression->IsAllowedIn(OriginalMaterialObject))
5939   Вызывает UE_LOGF(LogMaterialEditor, Warning, "Trying to create a disallowed material expression of type %ls.", *NewExpressionClass->GetName())
5940   Возвращает NULL
5944 Если ( bAutoSelect && FocusedGraphEd )
5946   Вызывает FocusedGraphEd->ClearSelectionSet()
5950 Объявляет — UMaterialExpression* NewExpression = NULL;
5952 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "MaterialEditorNewExpression", "Material Editor: New Expression") );
5953 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
5954 Вызывает ModifyMaterial()
5956 Объявляет — UObject* SelectedAsset = nullptr;
5957 Если (bAutoAssignResource)
5960   Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
5961   Записывает в SelectedAsset значение GEditor->GetSelectedObjects()->GetTop<UObject>()
5964 Записывает в NewExpression значение UMaterialEditingLibrary::CreateMaterialExpressionEx(Material, MaterialFunction, NewExpressionClass, SelectedAsset, NodePos.X, NodePos.Y)
5966 Если (NewExpression)
5968   Вызывает ExpressionGraph->AddExpression(NewExpression, bAutoSelect)
5970   Вызывает NewExpression->GraphNode->SnapToGrid(SNodePanel::GetSnapGridSize())
5971   Записывает в NewExpression->MaterialExpressionEditorX значение NewExpression->GraphNode->NodePosX
5972   Записывает в NewExpression->MaterialExpressionEditorY значение NewExpression->GraphNode->NodePosY
5975   Если ( bAutoSelect && FocusedGraphEd )
5977     Вызывает FocusedGraphEd->SetNodeSelection(NewExpression->GraphNode, true)
5982 Вызывает RegenerateCodeView()
5985 Вызывает UpdatePreviewMaterial()
5986 Вызывает Material->MarkPackageDirty()
5988 Вызывает RefreshExpressionPreviews()
5989 Если (FocusedGraphEd)
5991   Вызывает FocusedGraphEd->NotifyGraphChanged()
5993 Вызывает SetMaterialDirty()
5994 Возвращает NewExpression
```

<a id="sym-1057702"></a>

## FMaterialEditor::CreateNewMaterialExpressionComposite

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 5997 · function

```
UMaterialExpressionComposite * FMaterialEditor::CreateNewMaterialExpressionComposite(const FVector2D & NodePos,const UEdGraph * Graph)
```

AST · строки 5997–6058

```
5999 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6000 Объявляет — UMaterialGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UMaterialGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(Material->MaterialGraph);
6001 Вызывает ExpressionGraph->Modify()
6003 Объявляет — UMaterialExpressionComposite* NewComposite = nullptr;
6005 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MaterialEditorNewComposite", "Material Editor: New Composite"));
6006 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
6008 Вызывает ModifyMaterial()
6010 Объявляет — UObject* ExpressionOuter = Material;
6011 Если (MaterialFunction)
6013   Записывает в ExpressionOuter значение MaterialFunction
6016 Объявляет — UMaterialExpression* NewExpression = UMaterialEditingLibrary::CreateMaterialExpressionEx(Material, MaterialFunction, UMaterialExpressionComposite::StaticClass(), nullptr, NodePos.X, NodePos.Y);
6017 Записывает в NewComposite значение Cast<UMaterialExpressionComposite>(NewExpression)
6019 Если (NewComposite)
6021   Объявляет — UMaterialExpression* InputPinBase = UMaterialEditingLibrary::CreateMaterialExpressionEx(Material, MaterialFunction, UMaterialExpressionPinBase::StaticClass());
6022   Записывает в NewComposite->InputExpressions значение Cast<UMaterialExpressionPinBase>(InputPinBase)
6023   Записывает в NewComposite->InputExpressions->PinDirection значение EGPD_Output
6024   Записывает в NewComposite->InputExpressions->SubgraphExpression значение NewComposite
6026   Объявляет — UMaterialExpression* OutputPinBase = UMaterialEditingLibrary::CreateMaterialExpressionEx(Material, MaterialFunction, UMaterialExpressionPinBase::StaticClass());
6027   Записывает в NewComposite->OutputExpressions значение Cast<UMaterialExpressionPinBase>(OutputPinBase)
6028   Записывает в NewComposite->OutputExpressions->PinDirection значение EGPD_Input
6029   Записывает в NewComposite->OutputExpressions->SubgraphExpression значение NewComposite
6033   Вызывает ExpressionGraph->AddExpression(NewComposite, true)
6035   Объявляет — UMaterialGraphNode_Composite* CompositeNode = CastChecked<UMaterialGraphNode_Composite>(NewComposite->GraphNode);
6036   Записывает в CompositeNode->BoundGraph значение ExpressionGraph->AddSubGraph(NewComposite)
6037   Вызывает CompositeNode->BoundGraph->Rename(*CastChecked<UMaterialExpressionComposite>(CompositeNode->MaterialExpression)->SubgraphName)
6039   Вызывает CompositeNode->BoundGraph->AddExpression(InputPinBase, false)
6040   Вызывает CompositeNode->BoundGraph->AddExpression(OutputPinBase, false)
6043   Если (FocusedGraphEd)
6045     Вызывает FocusedGraphEd->ClearSelectionSet()
6046     Вызывает FocusedGraphEd->SetNodeSelection(NewComposite->GraphNode, true)
6051 Вызывает RefreshExpressionPreviews()
6052 Если (FocusedGraphEd)
6054   Вызывает FocusedGraphEd->NotifyGraphChanged()
6056 Вызывает SetMaterialDirty()
6057 Возвращает NewComposite
```

<a id="sym-1057703"></a>

## FMaterialEditor::CreateNewMaterialExpressionComment

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6060 · function

```
UMaterialExpressionComment * FMaterialEditor::CreateNewMaterialExpressionComment(const FVector2D & NodePos,const UEdGraph * Graph)
```

AST · строки 6060–6126

```
6062 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6063 Объявляет — UMaterialGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UMaterialGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(Material->MaterialGraph);
6064 Вызывает ExpressionGraph->Modify()
6066 Объявляет — UMaterialExpressionComment* NewComment = NULL;
6068 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MaterialEditorCreateComment", "Material Editor: Create comment"));
6069 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
6070 Вызывает ModifyMaterial()
6072 Объявляет — UObject* ExpressionOuter = Material;
6073 Если (MaterialFunction)
6075   Записывает в ExpressionOuter значение MaterialFunction
6078 Записывает в NewComment значение NewObject<UMaterialExpressionComment>(ExpressionOuter, NAME_None, RF_Transactional)
6081 Вызывает Material->GetExpressionCollection().AddComment( NewComment )
6083 Объявляет — FSlateRect Bounds;
6084 Если (FocusedGraphEd && FocusedGraphEd->GetBoundsForSelectedNodes(Bounds, 50.0f))
6086   Записывает в NewComment->MaterialExpressionEditorX значение Bounds.Left
6087   Записывает в NewComment->MaterialExpressionEditorY значение Bounds.Top
6089   Объявляет — FVector2D Size = Bounds.GetSize();
6090   Записывает в NewComment->SizeX значение Size.X
6091   Записывает в NewComment->SizeY значение Size.Y
6093 Иначе
6096   Записывает в NewComment->MaterialExpressionEditorX значение NodePos.X
6097   Записывает в NewComment->MaterialExpressionEditorY значение NodePos.Y
6098   Записывает в NewComment->SizeX значение 400
6099   Записывает в NewComment->SizeY значение 100
6102 Записывает в NewComment->Text значение NSLOCTEXT("K2Node", "CommentBlock_NewEmptyComment", "Comment").ToString()
6103 Записывает в NewComment->CommentColor значение GetDefault<UGraphEditorSettings>()->DefaultCommentNodeTitleColor
6105 Вызывает ExpressionGraph->AddComment(NewComment, true)
6107 Вызывает NewComment->GraphNode->SnapToGrid(SNodePanel::GetSnapGridSize())
6108 Записывает в NewComment->MaterialExpressionEditorX значение NewComment->GraphNode->NodePosX
6109 Записывает в NewComment->MaterialExpressionEditorY значение NewComment->GraphNode->NodePosY
6112 Если (FocusedGraphEd)
6114   Вызывает FocusedGraphEd->ClearSelectionSet()
6115   Вызывает FocusedGraphEd->SetNodeSelection(NewComment->GraphNode, true)
6119 Вызывает Material->MarkPackageDirty()
6120 Если (FocusedGraphEd)
6122   Вызывает FocusedGraphEd->NotifyGraphChanged()
6124 Вызывает SetMaterialDirty()
6125 Возвращает NewComment
```

<a id="sym-1057704"></a>

## FMaterialEditor::ForceRefreshExpressionPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6128 · function

```
void FMaterialEditor::ForceRefreshExpressionPreviews()
```

AST · строки 6128–6135

```
6131 Объявляет — const bool bOldAlwaysRefreshAllPreviews = bAlwaysRefreshAllPreviews;
6132 Записывает в bAlwaysRefreshAllPreviews значение true
6133 Вызывает RefreshExpressionPreviews()
6134 Записывает в bAlwaysRefreshAllPreviews значение bOldAlwaysRefreshAllPreviews
```

<a id="sym-1057705"></a>

## FMaterialEditor::AddToSelection

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6137 · function

```
void FMaterialEditor::AddToSelection(UMaterialExpression * Expression)
```

AST · строки 6137–6143

```
6139 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6141   Вызывает FocusedGraphEd->SetNodeSelection(Expression->GraphNode, true)
```

<a id="sym-1057706"></a>

## FMaterialEditor::JumpToExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6145 · function

```
void FMaterialEditor::JumpToExpression(UMaterialExpression * Expression)
```

AST · строки 6145–6184

```
6147 Вызывает check(Expression)
6148 Объявляет — UEdGraphNode* ExpressionNode = nullptr;
6151 Если (Expression->GraphNode)
6153   Записывает в ExpressionNode значение Expression->GraphNode
6155 Иначе
6155   Если (Expression->bIsParameterExpression)
6157     Объявляет — TArray<UMaterialExpression*>* GraphExpressions = Material->EditorParameters.Find(Expression->GetParameterName());
6158     Если (GraphExpressions && GraphExpressions->Num() == 1)
6160       Записывает в ExpressionNode значение GraphExpressions->Last()->GraphNode
6162     Иначе
6164       Объявляет — UMaterialExpressionParameter* GraphExpression = Material->FindExpressionByGUID<UMaterialExpressionParameter>(Expression->GetParameterExpressionId());
6165       Записывает в ExpressionNode значение GraphExpression ? ToRawPtr(GraphExpression->GraphNode) : nullptr
6168   Иначе
6168     Если (UMaterialExpressionFunctionOutput* ExpressionOutput = Cast<UMaterialExpressionFunctionOutput>(Expression))
6170       Объявляет — TArray<UMaterialExpressionFunctionOutput*> FunctionOutputExpressions;
6171       Вызывает Material->GetAllFunctionOutputExpressions(FunctionOutputExpressions)
6172       Объявляет — UMaterialExpressionFunctionOutput** GraphExpression = FunctionOutputExpressions.FindByPredicate( [&](const UMaterialExpressionFunctionOutput* GraphExpressionOutput) { return GraphExpressionOutput->Id == ExpressionOutput->Id; });
6177       Записывает в ExpressionNode значение GraphExpression ? ToRawPtr((*GraphExpression)->GraphNode) : nullptr
6180 Если (ExpressionNode)
6182   Вызывает JumpToNode(ExpressionNode)
```

<a id="sym-1057707"></a>

## FMaterialEditor::JumpToExpression::__anonae1c74110d02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6174 · function

```
FMaterialEditor::JumpToExpression::__anonae1c74110d02(const UMaterialExpressionFunctionOutput* GraphExpressionOutput)
```

Лямбда AST · строки 6174–6176

```
6173 Захват лямбды — [&]
6175 Возвращает GraphExpressionOutput->Id == ExpressionOutput->Id
```

<a id="sym-1057708"></a>

## FMaterialEditor::ModifyMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6186 · function

```
void FMaterialEditor::ModifyMaterial()
```

AST · строки 6186–6198

```
6188 Вызывает Material->MaterialGraph->Modify()
6190 Вызывает Material->Modify()
6191 Вызывает Material->GetEditorOnlyData()->Modify()
6193 Если (MaterialFunction)
6195   Вызывает MaterialFunction->Modify()
6196   Вызывает MaterialFunction->GetEditorOnlyData()->Modify()
```

<a id="sym-1057709"></a>

## FMaterialEditor::SelectAllNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6200 · function

```
void FMaterialEditor::SelectAllNodes()
```

AST · строки 6200–6206

```
6202 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6204   Вызывает FocusedGraphEd->SelectAllNodes()
```

<a id="sym-1057710"></a>

## FMaterialEditor::CanSelectAllNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6208 · function

```
bool FMaterialEditor::CanSelectAllNodes() const
```

Возвращает результат FocusedGraphEdPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6208–6211

```
6210 Возвращает FocusedGraphEdPtr.IsValid()
```

<a id="sym-1057711"></a>

## FMaterialEditor::DeleteSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6213 · function

```
void FMaterialEditor::DeleteSelectedNodes()
```

Передаёт управление DeleteSelectedNodes с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 6213–6216

```
6215 Вызывает DeleteSelectedNodes(true)
```

<a id="sym-1057712"></a>

## FMaterialEditor::DeleteSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6218 · function

```
void FMaterialEditor::DeleteSelectedNodes(bool bShowConfirmation)
```

AST · строки 6218–6229

```
6220 Объявляет — TArray<UEdGraphNode*> NodesToDelete;
6221 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6223 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6225   Вызывает NodesToDelete.Add(CastChecked<UEdGraphNode>(*NodeIt))
6228 Вызывает DeleteNodes(NodesToDelete, bShowConfirmation)
```

<a id="sym-1057713"></a>

## FMaterialEditor::DeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6231 · function

```
void FMaterialEditor::DeleteNodes(const TArray<UEdGraphNode * > & NodesToDelete)
```

Передаёт управление DeleteNodes с аргументами NodesToDelete, true. Сам вызов записан как отдельная инструкция.

AST · строки 6231–6234

```
6233 Вызывает DeleteNodes(NodesToDelete, true)
```

<a id="sym-1057714"></a>

## FMaterialEditor::DeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6236 · function

```
void FMaterialEditor::DeleteNodes(const TArray<UEdGraphNode * > & NodesToDelete,bool bShowConfirmation)
```

AST · строки 6236–6282

```
6238 Если (NodesToDelete.Num() > 0)
6240   Если (bShowConfirmation && !CheckExpressionRemovalWarnings(NodesToDelete))
6242     Завершает вызов без значения
6246   Объявляет — bool bHaveExpressionsToDelete = false;
6247   Объявляет — bool bPreviewExpressionDeleted = false;
6250   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "MaterialEditorDelete", "Material Editor: Delete") );
6251   Вызывает DeleteNodesInternal(NodesToDelete, bHaveExpressionsToDelete, bPreviewExpressionDeleted)
6252   Вызывает Material->MaterialGraph->LinkMaterialExpressionsFromGraph()
6256   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6258     Вызывает FocusedGraphEd->ClearSelectionSet()
6259     Вызывает FocusedGraphEd->NotifyGraphChanged()
6262   Если ( bHaveExpressionsToDelete )
6264     Если ( bPreviewExpressionDeleted )
6267       Вызывает SetPreviewExpression(nullptr)
6269     Вызывает RegenerateCodeView()
6272   Вызывает InvalidateSubstrateConversionVersion(Material)
6273   Вызывает UpdatePreviewMaterial()
6274   Вызывает Material->MarkPackageDirty()
6275   Вызывает SetMaterialDirty()
6277   Если ( bHaveExpressionsToDelete )
6279     Вызывает RefreshExpressionPreviews()
```

<a id="sym-1057715"></a>

## FMaterialEditor::CanDeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6284 · function

```
bool FMaterialEditor::CanDeleteNodes() const
```

AST · строки 6284–6299

```
6286 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6287 Объявляет — bool bDeletableNodeExists = false;
6289 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6291   Объявляет — UEdGraphNode* GraphNode = Cast<UEdGraphNode>(*NodeIt);
6292   Если (GraphNode && GraphNode->CanUserDeleteNode())
6294     Записывает в bDeletableNodeExists значение true
6298 Возвращает SelectedNodes.Num() > 0 && bDeletableNodeExists
```

<a id="sym-1057716"></a>

## FMaterialEditor::DeleteSelectedDuplicatableNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6301 · function

```
void FMaterialEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 6301–6342

```
6303 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
6304 Если (!FocusedGraphEd)
6306   Завершает вызов без значения
6310 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = GetSelectedNodes();
6313 Объявляет — FGraphPanelSelectionSet RemainingNodes;
6314 Вызывает FocusedGraphEd->ClearSelectionSet()
6316 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
6318   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
6319   Если ((Node != NULL) && Node->CanDuplicateNode())
6321     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
6323   Иначе
6325     Вызывает RemainingNodes.Add(Node)
6330 Вызывает DeleteSelectedNodes()
6333 Вызывает FocusedGraphEd->ClearSelectionSet()
6335 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(RemainingNodes); SelectedIter; ++SelectedIter)
6337   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
6339     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
```

<a id="sym-1057717"></a>

## FMaterialEditor::DeleteNodesInternal

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6344 · function

```
void FMaterialEditor::DeleteNodesInternal(const TArray<class UEdGraphNode * > & NodesToDelete,bool & bHaveExpressionsToDelete,bool & bPreviewExpressionDeleted,bool bForceDeletion)
```

AST · строки 6344–6411

```
6346 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
6347 Вызывает ModifyMaterial()
6349 Цикл — for (int32 Index = 0; Index < NodesToDelete.Num(); ++Index)
6351   Если (bForceDeletion || NodesToDelete[Index]->CanUserDeleteNode())
6353     Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(NodesToDelete[Index]))
6356       Вызывает GraphNode->Modify()
6357       Вызывает GraphNode->BreakAllNodeLinks()
6359       Объявляет — UMaterialExpression* MaterialExpression = GraphNode->MaterialExpression;
6361       Записывает в bHaveExpressionsToDelete значение true
6363       Вызывает DestroyColorPicker()
6365       Если ( PreviewExpression == MaterialExpression )
6368         Записывает в bPreviewExpressionDeleted значение true
6371       Если (UMaterialGraphNode_PinBase* PinBaseNode = Cast<UMaterialGraphNode_PinBase>(GraphNode))
6373         Объявляет — UMaterialExpressionPinBase* PinBase = CastChecked<UMaterialExpressionPinBase>(MaterialExpression);
6374         Вызывает PinBase->DeleteReroutePins()
6377       Если (UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(GraphNode))
6379         Вызывает CloseDocumentTab(CompositeNode->BoundGraph)
6381         Объявляет — UMaterialExpressionComposite* SubgraphComposite = CastChecked<UMaterialExpressionComposite>(MaterialExpression);
6382         Вызывает SubgraphComposite->Modify()
6385         Объявляет — const TArray<UEdGraphNode*> SubgraphNodesToDelete = CompositeNode->BoundGraph->Nodes;
6386         Вызывает DeleteNodesInternal(SubgraphNodesToDelete, bHaveExpressionsToDelete, bPreviewExpressionDeleted, true)
6388       Если (MaterialExpression)
6390         Вызывает MaterialExpression->Modify()
6391         Вызывает Material->GetExpressionCollection().RemoveExpression( MaterialExpression )
6392         Вызывает Material->RemoveExpressionParameter(MaterialExpression)
6394         Вызывает MaterialExpression->MarkAsGarbage()
6397     Иначе
6397       Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(NodesToDelete[Index]))
6399         Вызывает CommentNode->Modify()
6400         Вызывает CommentNode->BreakAllNodeLinks()
6401         Вызывает CommentNode->MaterialExpressionComment->Modify()
6402         Вызывает Material->GetExpressionCollection().RemoveComment( CommentNode->MaterialExpressionComment )
6406     Вызывает FBlueprintEditorUtils::RemoveNode(NULL, NodesToDelete[Index], true)
6410 Вызывает SetEditorInstanceForWidgets()
```

<a id="sym-1057718"></a>

## FMaterialEditor::CopySelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6413 · function

```
void FMaterialEditor::CopySelectedNodes()
```

AST · строки 6413–6418

```
6416 Объявляет — const FString Buffer = CopyNodesToBuffer(GetSelectedNodes());
6417 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Buffer)
```

<a id="sym-1057719"></a>

## FMaterialEditor::CopyNodesToBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6420 · function

```
FString FMaterialEditor::CopyNodesToBuffer(const FGraphPanelSelectionSet & Nodes)
```

AST · строки 6420–6449

```
6423 Объявляет — FString ExportedText;
6425 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(Nodes); SelectedIter; ++SelectedIter)
6427   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
6429     Вызывает Node->PrepareForCopying()
6433 Вызывает FEdGraphUtilities::ExportNodesToText(Nodes, /*out*/ ExportedText)
6436 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(Nodes); SelectedIter; ++SelectedIter)
6438   Если (UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(*SelectedIter))
6440     Вызывает Node->PostCopyNode()
6442   Иначе
6442     Если (UMaterialGraphNode_Comment* Comment = Cast<UMaterialGraphNode_Comment>(*SelectedIter))
6444       Вызывает Comment->PostCopyNode()
6448 Возвращает ExportedText
```

<a id="sym-1057720"></a>

## FMaterialEditor::CopyNodesToBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6451 · function

```
FString FMaterialEditor::CopyNodesToBuffer(const TSet<UEdGraphNode * > & Nodes)
```

AST · строки 6451–6457

```
6453 Операция — static_assert(std::is_convertible<UEdGraphNode*, UObject*>::value, "UEdGraphNode must be derived from UObject");
6454 Операция — static_assert(std::is_same_v<FGraphPanelSelectionSet, TSet<UObject*>>, "FGraphPanelSelectionSet is expected to be defined as TSet<UObject*>");
6456 Возвращает CopyNodesToBuffer(reinterpret_cast<const FGraphPanelSelectionSet&>(Nodes))
```

<a id="sym-1057721"></a>

## FMaterialEditor::CanCopyNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6459 · function

```
bool FMaterialEditor::CanCopyNodes() const
```

AST · строки 6459–6472

```
6462 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6463 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
6465   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
6466   Если ((Node != NULL) && Node->CanDuplicateNode())
6468     Возвращает true
6471 Возвращает false
```

<a id="sym-1057722"></a>

## FMaterialEditor::PasteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6474 · function

```
void FMaterialEditor::PasteNodes()
```

AST · строки 6474–6480

```
6476 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6478   Вызывает PasteNodesHere(FocusedGraphEd->GetPasteLocation2f(), FocusedGraphEd->GetCurrentGraph())
```

<a id="sym-1057723"></a>

## FMaterialEditor::PostPasteMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6482 · function

```
void FMaterialEditor::PostPasteMaterialExpression(UMaterialExpression * NewExpression)
```

AST · строки 6482–6565

```
6485 Если (UMaterialExpressionComposite* Composite = Cast<UMaterialExpressionComposite>(NewExpression))
6487   Объявляет — UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(Composite->GraphNode);
6488   Вызывает DeepCopyExpressions(CompositeNode->BoundGraph, Composite)
6491   Вызывает Composite->GraphNode->ReconstructNode()
6493 Иначе
6496   Вызывает NewExpression->UpdateMaterialExpressionGuid(true, true)
6500 Объявляет — UMaterialExpressionTextureBase* TextureSample = Cast<UMaterialExpressionTextureBase>(NewExpression);
6501 Если (TextureSample)
6503   Записывает в TextureSample->IsDefaultMeshpaintTexture значение false
6506 Вызывает NewExpression->UpdateParameterGuid(true, true)
6507 Вызывает Material->AddExpressionParameter(NewExpression, Material->EditorParameters)
6509 Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Cast<UMaterialExpressionFunctionInput>(NewExpression);
6510 Если (FunctionInput)
6512   Вызывает FunctionInput->ConditionallyGenerateId(true)
6513   Вызывает FunctionInput->ValidateName()
6516 Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(NewExpression);
6517 Если (FunctionOutput)
6519   Вызывает FunctionOutput->ConditionallyGenerateId(true)
6520   Вызывает FunctionOutput->ValidateName()
6523 Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCall = Cast<UMaterialExpressionMaterialFunctionCall>(NewExpression);
6524 Если (FunctionCall)
6529   Объявляет — const bool bRecreateAndLinkNode = false;
6530   Вызывает FunctionCall->UpdateFromFunctionResource(bRecreateAndLinkNode)
6535   Если (UMaterialGraphNode* MaterialGraphNode = Cast<UMaterialGraphNode>(FunctionCall->GraphNode))
6537     Перебор — for (UEdGraphPin* Pin : MaterialGraphNode->Pins)
6539       Если (Pin->Direction == EGPD_Input)
6541         Объявляет — const int32 InputIndex = Pin->SourceIndex;
6542         Если (InputIndex >= 0 && InputIndex < FunctionCall->FunctionInputs.Num())
6544           Записывает в Pin->PinType.PinCategory значение FunctionCall->IsInputConnectionRequired(InputIndex) ? UMaterialGraphSchema::PC_Required : UMaterialGraphSchema::PC_Optional
6546           Объявляет — const FName NewPinName = UMaterialGraphNode::GetShortenPinName(FunctionCall->GetInputName(InputIndex));
6547           Если (!NewPinName.IsNone())
6549             Записывает в Pin->PinName значение NewPinName
6558   Если (FunctionCall->MaterialFunction == nullptr && FunctionCall->FunctionInputs.Num() == 0 && FunctionCall->FunctionOutputs.Num() == 0)
6562     Вызывает NewExpression->GraphNode->Pins.Empty()
```

<a id="sym-1057724"></a>

## FMaterialEditor::PasteNodesHere

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6567 · function

```
void FMaterialEditor::PasteNodesHere(const FVector2D & Location,const class UEdGraph * Graph)
```

AST · строки 6567–6574

```
6570 Объявляет — FString TextToImport;
6571 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
6573 Вызывает PasteNodesHereFromBuffer(Location, Graph, TextToImport, nullptr)
```

<a id="sym-1057725"></a>

## FMaterialEditor::PasteNodesHereFromBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6576 · function

```
void FMaterialEditor::PasteNodesHereFromBuffer(const FVector2D & Location,const class UEdGraph * Graph,const FString & TextToImport,TMap<FGuid,FGuid> * OutOldToNewGuids)
```

AST · строки 6576–6687

```
6579 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "MaterialEditorPaste", "Material Editor: Paste") );
6580 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
6581 Вызывает ModifyMaterial()
6583 Объявляет — UMaterialGraph* ExpressionGraph = Graph ? ToRawPtr(CastChecked<UMaterialGraph>(const_cast<UEdGraph*>(Graph))) : ToRawPtr(Material->MaterialGraph);
6584 Вызывает ExpressionGraph->Modify()
6587 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6589   Вызывает FocusedGraphEd->ClearSelectionSet()
6593 Объявляет — TSet<UEdGraphNode*> PastedNodes;
6594 Вызывает FEdGraphUtilities::ImportNodesFromText(ExpressionGraph, TextToImport, /*out*/ PastedNodes)
6597 Объявляет — FVector2D AvgNodePosition(0.0f,0.0f);
6599 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
6601   Объявляет — UEdGraphNode* Node = *It;
6602   Обновляет AvgNodePosition.X операцией += с Node->NodePosX
6603   Обновляет AvgNodePosition.Y операцией += с Node->NodePosY
6606 Если ( PastedNodes.Num() > 0 )
6608   Объявляет — float InvNumNodes = 1.0f/float(PastedNodes.Num());
6609   Обновляет AvgNodePosition.X операцией *= с InvNumNodes
6610   Обновляет AvgNodePosition.Y операцией *= с InvNumNodes
6613 Объявляет — TArray<UMaterialExpression*> NewMaterialExpressions;
6614 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
6616   Объявляет — UEdGraphNode* Node = *It;
6617   Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(Node))
6620     Записывает в GraphNode->RealtimeDelegate значение Material->MaterialGraph->RealtimeDelegate
6621     Записывает в GraphNode->MaterialDirtyDelegate значение Material->MaterialGraph->MaterialDirtyDelegate
6622     Записывает в GraphNode->bPreviewNeedsUpdate значение false
6624     Объявляет — UMaterialExpression* NewExpression = GraphNode->MaterialExpression;
6625     Записывает в NewExpression->Material значение Material
6626     Записывает в NewExpression->Function значение MaterialFunction
6627     Записывает в NewExpression->SubgraphExpression значение ExpressionGraph->SubgraphExpression
6630     Если (NewExpression->HasAParameterName())
6632       Вызывает NewExpression->ValidateParameterName()
6635     Вызывает NewMaterialExpressions.Add(NewExpression)
6636     Вызывает Material->GetExpressionCollection().AddExpression(NewExpression)
6638     Вызывает ensure(NewExpression->GraphNode == GraphNode)
6639     Вызывает PostPasteMaterialExpression(NewExpression)
6641   Иначе
6641     Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(Node))
6643       Если (CommentNode->MaterialExpressionComment)
6645         Записывает в CommentNode->MaterialDirtyDelegate значение Material->MaterialGraph->MaterialDirtyDelegate
6646         Записывает в CommentNode->MaterialExpressionComment->Material значение Material
6647         Записывает в CommentNode->MaterialExpressionComment->Function значение MaterialFunction
6648         Записывает в CommentNode->MaterialExpressionComment->SubgraphExpression значение ExpressionGraph->SubgraphExpression
6649         Вызывает Material->GetExpressionCollection().AddComment(CommentNode->MaterialExpressionComment)
6654   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6656     Вызывает FocusedGraphEd->SetNodeSelection(Node, true)
6659   Записывает в Node->NodePosX значение (Node->NodePosX - AvgNodePosition.X) + Location.X
6660   Записывает в Node->NodePosY значение (Node->NodePosY - AvgNodePosition.Y) + Location.Y
6662   Вызывает Node->SnapToGrid(SNodePanel::GetSnapGridSize())
6664   Объявляет — const FGuid OldNodeGuid = Node->NodeGuid;
6667   Вызывает Node->CreateNewGuid()
6668   Если (OutOldToNewGuids)
6670     Вызывает OutOldToNewGuids->Add(OldNodeGuid, Node->NodeGuid)
6674 Перебор — for (auto* NewExpression : NewMaterialExpressions)
6677   Вызывает NewExpression->PostCopyNode(NewMaterialExpressions)
6680 Вызывает UpdateMaterialAfterGraphChange()
6683 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6685   Вызывает FocusedGraphEd->NotifyGraphChanged()
```

<a id="sym-1057726"></a>

## FMaterialEditor::CanPasteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6689 · function

```
bool FMaterialEditor::CanPasteNodes() const
```

AST · строки 6689–6695

```
6691 Объявляет — FString ClipboardContent;
6692 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
6694 Возвращает FEdGraphUtilities::CanImportNodesFromText(Material->MaterialGraph, ClipboardContent)
```

<a id="sym-1057727"></a>

## FMaterialEditor::CutSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6697 · function

```
void FMaterialEditor::CutSelectedNodes()
```

AST · строки 6697–6702

```
6699 Вызывает CopySelectedNodes()
6701 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-1057728"></a>

## FMaterialEditor::CanCutNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6704 · function

```
bool FMaterialEditor::CanCutNodes() const
```

AST · строки 6704–6707

```
6706 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-1057729"></a>

## FMaterialEditor::DuplicateNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6709 · function

```
void FMaterialEditor::DuplicateNodes()
```

AST · строки 6709–6714

```
6712 Вызывает CopySelectedNodes()
6713 Вызывает PasteNodes()
```

<a id="sym-1057730"></a>

## FMaterialEditor::CanDuplicateNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6716 · function

```
bool FMaterialEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6716–6719

```
6718 Возвращает CanCopyNodes()
```

<a id="sym-1057731"></a>

## FMaterialEditor::GetOriginalObjectName

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6721 · function

```
FText FMaterialEditor::GetOriginalObjectName() const
```

AST · строки 6721–6724

```
6723 Возвращает FText::FromString(GetEditingObjects()[0]->GetName())
```

<a id="sym-1057732"></a>

## FMaterialEditor::MakeAssetReferenceFilter

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6726 · function

```
TSharedPtr<IAssetReferenceFilter> FMaterialEditor::MakeAssetReferenceFilter() const
```

AST · строки 6726–6736

```
6728 Если (GEditor)
6730   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
6731   Вызывает AssetReferenceFilterContext.AddReferencingAssets(GetEditingObjects())
6732   Возвращает GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
6735 Возвращает {}
```

<a id="sym-1057733"></a>

## FMaterialEditor::UpdateSubstrateTopologyPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6738 · function

```
void FMaterialEditor::UpdateSubstrateTopologyPreview()
```

AST · строки 6738–6756

```
6740 Если (Substrate::IsSubstrateEnabled())
6743   Цикл — for (int32 Index = 0; Index < Material->MaterialGraph->Nodes.Num(); ++Index)
6745     Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(Material->MaterialGraph->Nodes[Index]);
6746     Если (MaterialNode && MaterialNode->MaterialExpression && MaterialNode->MaterialExpression->IsA(UMaterialExpressionSubstrateBSDF::StaticClass()))
6748       Объявляет — UEdGraph* Graph = MaterialNode->GetGraph();
6749       Если (Graph)
6751         Вызывает Graph->NotifyGraphChanged()
```

<a id="sym-1057734"></a>

## FMaterialEditor::CreateDerivedMaterialInstancesPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6758 · function

```
void FMaterialEditor::CreateDerivedMaterialInstancesPreviews()
```

AST · строки 6758–6890

```
6760 Вызывает DerivedMaterialInstances.Empty()
6761 Вызывает OriginalDerivedMaterialInstances.Empty()
6763 Объявляет — TArray<FString> DisplayNames;
6764 Если (OriginalMaterial)
6766   Вызывает DisplayNames.Push(OriginalMaterial->GetName())
6768 Иначе
6773   Объявляет — const FString MissingEntry = "NULL";
6774   Вызывает UE_LOGF(LogMaterialEditor, Warning, "MaterialEditor missing valid OriginalMaterial.")
6775   Вызывает UE_LOGF(LogMaterialEditor, Warning, "OriginalMaterialObject = %ls", *(OriginalMaterialObject ? OriginalMaterialObject->GetPathName() : MissingEntry))
6776   Вызывает UE_LOGF(LogMaterialEditor, Warning, "Material = %ls", *(Material ? Material->GetPathName() : MissingEntry))
6777   Вызывает UE_LOGF(LogMaterialEditor, Warning, "ExpressionPreviewMaterial = %ls", *(ExpressionPreviewMaterial ? ExpressionPreviewMaterial->GetPathName() : MissingEntry))
6778   Вызывает UE_LOGF(LogMaterialEditor, Warning, "PreviewExpression = %ls", *(PreviewExpression ? PreviewExpression->GetPathName() : MissingEntry))
6779   Вызывает UE_LOGF(LogMaterialEditor, Warning, "MaterialFunction = %ls", *(MaterialFunction ? MaterialFunction->GetPathName() : MissingEntry))
6780   Вызывает UE_LOGF(LogMaterialEditor, Warning, "bMaterialDirty = %ls", *LexToString(bMaterialDirty))
6781   Вызывает UE_LOGF(LogMaterialEditor, Warning, "bStatsFromPreviewMaterial = %ls", *LexToString(bStatsFromPreviewMaterial))
6782   Вызывает UE_LOGF(LogMaterialEditor, Warning, "bDestructing = %ls", *LexToString(bDestructing))
6784   Вызывает UE_LOGF(LogMaterialEditor, Fatal, "OriginalMaterial is invalid in the material editor, with no deterministic repro of the problem. This message is to highlight the crash/callstack via the crash reporter with further Log info for Epic to investigate.")
6787 Объявляет — const int32 MaxCount = CVarMaterialEdMaxDerivedMaterialInstances.GetValueOnGameThread();
6788 Если (MaterialStatsManager->GetProvideDerivedMIFlag() && MaxCount != 0)
6792   Цикл — for (TObjectIterator<UMaterialInstance> It(/*AdditionalExclusionFlags = */RF_ClassDefaultObject, /*bIncludeDerivedClasses = */true, /*InInternalExclusionFlags = */EInternalObjectFlags::Garbage); It; ++It)
6794     Объявляет — UMaterialInstance* Instance = *It;
6795     Если (!Instance->HasStaticParameters())
6797       Переходит к следующей итерации — continue;
6800     Объявляет — FMaterialInheritanceChain Chain;
6801     Вызывает Instance->GetMaterialInheritanceChain(Chain)
6802     Если (Chain.GetBaseMaterial() != OriginalMaterial)
6804       Переходит к следующей итерации — continue;
6807     Если (Instance->IsEditorOnly())
6809       Переходит к следующей итерации — continue;
6812     Объявляет — bool bSkip = false;
6813     Цикл — for (int32 i = 1; i < Chain.MaterialInstances.Num(); ++i)
6815       Объявляет — auto NestedMaterialInstance = Chain.MaterialInstances[i];
6816       Если (NestedMaterialInstance->HasStaticParameters())
6818         Записывает в bSkip значение true
6822     Если (bSkip)
6824       Вызывает UE_LOGF(LogMaterialEditor, Display, "Skipping material instance '%ls' with static parameters due to depending on other material instances with static parameters", *Instance->GetName())
6825       Переходит к следующей итерации — continue;
6828     Объявляет — const UMaterial* InstanceBaseMaterial = Instance->GetBaseMaterial();
6829     Объявляет — const FStaticParameterSet& InstanceStaticParameters = Instance->GetStaticParameters();
6830     Цикл — for(int32_t i = 0; i < OriginalDerivedMaterialInstances.Num(); ++i)
6832       Объявляет — auto ExistingInstance = OriginalDerivedMaterialInstances[i];
6833       Если (ExistingInstance->GetStaticParameters().Equivalent(InstanceStaticParameters))
6835         Записывает в bSkip значение true
6839     Если (bSkip)
6841       Вызывает UE_LOGF(LogMaterialEditor, Display, "Skipping material instance '%ls' because instance with same static parameters and base material is already present", *Instance->GetName())
6842       Переходит к следующей итерации — continue;
6845     Объявляет — const bool bIsLandscapeMaterial = Instance->IsA<ULandscapeMaterialInstanceConstant>();
6847     Объявляет — FString DisplayName;
6848     Если (bIsLandscapeMaterial)
6850       Объявляет — const auto LandscapeMaterial = Cast<ULandscapeMaterialInstanceConstant>(Instance);
6851       Если (LandscapeMaterial->bEditorToolUsage)
6853         Вызывает UE_LOGF(LogMaterialEditor, Display, "Skipping material instance '%ls' because it's used by landscape editor", *Instance->GetName())
6854         Переходит к следующей итерации — continue;
6858       Объявляет — FString BaseMaterialName = Instance->Parent ? Instance->Parent->GetName() : Instance->GetName();
6859       Объявляет — FString LayerNames = FString::JoinBy(LandscapeMaterial->GetEditorOnlyStaticParameters().TerrainLayerWeightParameters, TEXT(","), [](const FStaticTerrainLayerWeightParameter& x) -> FString { return x.LayerName.ToString(); });
6863       Записывает в DisplayName значение FString::Format(TEXT("{0}({1})"), {*BaseMaterialName, *LayerNames})
6865     Иначе
6867       Записывает в DisplayName значение Instance->GetName()
6870     Объявляет — UMaterialInstance* DerivedInstance = Cast<UMaterialInstance>(StaticDuplicateObject(Instance, GetTransientPackage(), NAME_None, ~RF_Standalone, Instance->GetClass()));
6876     Записывает в DerivedInstance->Parent значение Material
6878     Вызывает DerivedMaterialInstances.Add(DerivedInstance)
6879     Вызывает OriginalDerivedMaterialInstances.Add(Instance)
6880     Вызывает DisplayNames.Push(DisplayName)
6882     Если (MaxCount >= 0 && OriginalDerivedMaterialInstances.Num() >= MaxCount)
6884       Выходит из ближайшего цикла или switch — break;
6889 Вызывает MaterialStatsManager->SetMaterialsDisplayNames(DisplayNames)
```

<a id="sym-1057735"></a>

## FMaterialEditor::CreateDerivedMaterialInstancesPreviews::__anonae1c74110e02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6861 · function

```
FString FMaterialEditor::CreateDerivedMaterialInstancesPreviews::__anonae1c74110e02(const FStaticTerrainLayerWeightParameter& x)
```

Лямбда AST · строки 6861–6861

```
6861 Захват лямбды — []
6861 Возвращает x.LayerName.ToString()
```

<a id="sym-1057736"></a>

## FMaterialEditor::GetFirstSelectedGraphNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6892 · function

```
UMaterialGraphNode * FMaterialEditor::GetFirstSelectedGraphNode() const
```

AST · строки 6892–6904

```
6894 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
6895 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
6897   Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt))
6899     Возвращает GraphNode
6903 Возвращает nullptr
```

<a id="sym-1057737"></a>

## FMaterialEditor::UpdateMaterialAfterGraphChange

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6906 · function

```
void FMaterialEditor::UpdateMaterialAfterGraphChange()
```

AST · строки 6906–6954

```
6908 Вызывает FlushRenderingCommands()
6909 Вызывает InvalidateSubstrateConversionVersion(Material)
6910 Вызывает Material->MaterialGraph->LinkMaterialExpressionsFromGraph()
6913 Вызывает UpdatePreviewMaterial()
6915 Вызывает Material->MarkPackageDirty()
6916 Вызывает RegenerateCodeView()
6917 Вызывает RefreshExpressionPreviews()
6918 Вызывает SetMaterialDirty()
6919 Вызывает UpdateGenerator()
6921 Если (NodeFeatureLevel != ERHIFeatureLevel::Num || NodeQualityLevel != EMaterialQualityLevel::Num || bPreviewStaticSwitches)
6923   Записывает в bPreviewFeaturesChanged значение true
6926 Если (bHideUnrelatedNodes && !bLockNodeFadeState && bSelectRegularNode)
6928   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
6930     Вызывает FocusedGraphEd->ResetAllNodesUnrelatedStates()
6933   Вызывает HideUnrelatedNodes()
6936 Вызывает Material->MaterialGraph->UpdatePinTypes()
6938 Вызывает UpdateSubstrateTopologyPreview()
6940 Если (Substrate::IsSubstrateEnabled())
6944   Если (ExpressionPreviewMaterial)
6946     Вызывает SetPreviewMaterial(ExpressionPreviewMaterial)
6948   Иначе
6950     Вызывает SetPreviewMaterial(Material)
6952   Вызывает UpdatePreviewViewportsVisibility()
```

<a id="sym-1057738"></a>

## FMaterialEditor::MarkMaterialDirty

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6956 · function

```
void FMaterialEditor::MarkMaterialDirty()
```

Передаёт управление SetMaterialDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6956–6959

```
6958 Вызывает SetMaterialDirty()
```

<a id="sym-1057739"></a>

## FMaterialEditor::JumpToHyperlink

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 6961 · function

```
void FMaterialEditor::JumpToHyperlink(const UObject * ObjectReference)
```

AST · строки 6961–7032

```
6963 Если (const UEdGraphNode* Node = Cast<const UEdGraphNode>(ObjectReference))
6965   Вызывает JumpToNode(Node)
6967 Иначе
6967   Если (const UEdGraph* Graph = Cast<const UEdGraph>(ObjectReference))
6970     Объявляет — FDocumentTracker::EOpenDocumentCause OpenMode = FDocumentTracker::OpenNewDocument;
6971     Если ((Graph == Material->MaterialGraph) || Cast<UMaterialGraphNode_Composite>(Graph->GetOuter()))
6973       Записывает в OpenMode значение FDocumentTracker::NavigatingCurrentDocument
6975     Иначе
6979       Цикл — for (UObject* WalkPtr = const_cast<UEdGraph*>(Graph); WalkPtr != nullptr; WalkPtr = WalkPtr->GetOuter())
6981         Объявляет — TArray< TSharedPtr<SDockTab> > TabResults;
6982         Если (FindOpenTabsContainingDocument(WalkPtr, /*out*/ TabResults))
6985           Объявляет — bool bIsActive = false;
6986           Перебор — for (TSharedPtr<SDockTab> Tab : TabResults)
6988             Если (Tab->IsActive())
6990               Записывает в bIsActive значение true
6991               Выходит из ближайшего цикла или switch — break;
6995           Если (bIsActive)
6997             Записывает в OpenMode значение FDocumentTracker::NavigatingCurrentDocument
6998             Выходит из ближайшего цикла или switch — break;
7005     Объявляет — const bool bIsShiftPressed = FSlateApplication::Get().GetModifierKeys().IsShiftDown();
7006     Если (bIsShiftPressed)
7008       Объявляет — auto PayloadAlreadyOpened = [&]() { TArray< TSharedPtr<SDockTab> > GraphEditorTabs; DocumentManager->FindAllTabsForFactory(GraphEditorTabFactoryPtr, /*out*/ GraphEditorTabs); for (TSharedPtr<SDockTab>& GraphEditorTab : GraphEditorTabs) { TSharedRef<SGraphEditor> Editor = StaticCastSharedRef<SGraphEditor>((GraphEditorTab)->GetContent()); if (Editor->GetCurrentGraph() == Graph) { return true; } } return false; };
7026       Записывает в OpenMode значение PayloadAlreadyOpened() ? FDocumentTracker::RestorePreviousDocument : FDocumentTracker::ForceOpenNewDocument
7030     Вызывает OpenDocument(Graph, OpenMode)
```

<a id="sym-1057740"></a>

## FMaterialEditor::JumpToHyperlink::__anonae1c74110f02

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7009 · function

```
FMaterialEditor::JumpToHyperlink::__anonae1c74110f02()
```

Лямбда AST · строки 7009–7024

```
7008 Захват лямбды — [&]
7010 Объявляет — TArray< TSharedPtr<SDockTab> > GraphEditorTabs;
7011 Вызывает DocumentManager->FindAllTabsForFactory(GraphEditorTabFactoryPtr, /*out*/ GraphEditorTabs)
7013 Перебор — for (TSharedPtr<SDockTab>& GraphEditorTab : GraphEditorTabs)
7015   Объявляет — TSharedRef<SGraphEditor> Editor = StaticCastSharedRef<SGraphEditor>((GraphEditorTab)->GetContent());
7017   Если (Editor->GetCurrentGraph() == Graph)
7019     Возвращает true
7023 Возвращает false
```

<a id="sym-1057741"></a>

## FMaterialEditor::GetNumberOfSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7034 · function

```
int32 FMaterialEditor::GetNumberOfSelectedNodes() const
```

AST · строки 7034–7042

```
7036 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
7038   Возвращает FocusedGraphEd->GetSelectedNodes().Num()
7041 Возвращает 0
```

<a id="sym-1057742"></a>

## FMaterialEditor::GetSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7044 · function

```
FGraphPanelSelectionSet FMaterialEditor::GetSelectedNodes() const
```

AST · строки 7044–7052

```
7046 Объявляет — FGraphPanelSelectionSet CurrentSelection;
7047 Если (FocusedGraphEdPtr.IsValid())
7049   Записывает в CurrentSelection значение FocusedGraphEdPtr.Pin()->GetSelectedNodes()
7051 Возвращает CurrentSelection
```

<a id="sym-1057743"></a>

## FMaterialEditor::GetBoundsForNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7054 · function

```
void FMaterialEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & OutRect,float InPadding) const
```

AST · строки 7054–7060

```
7056 Если (FocusedGraphEdPtr.IsValid())
7058   Вызывает FocusedGraphEdPtr.Pin()->GetBoundsForNode(InNode, OutRect, InPadding)
```

<a id="sym-1057744"></a>

## FMaterialEditor::GetExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7063 · function

```
FMatExpressionPreview * FMaterialEditor::GetExpressionPreview(UMaterialExpression * InExpression)
```

AST · строки 7063–7067

```
7065 Объявляет — bool bNewlyCreated;
7066 Возвращает GetExpressionPreview(InExpression, bNewlyCreated)
```

<a id="sym-1057745"></a>

## FMaterialEditor::UndoGraphAction

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7069 · function

```
void FMaterialEditor::UndoGraphAction()
```

AST · строки 7069–7080

```
7071 Вызывает FlushRenderingCommands()
7073 Объявляет — int32 NumExpressions = Material->GetExpressions().Num();
7074 Вызывает GEditor->UndoTransaction()
7076 Если (NumExpressions != Material->GetExpressions().Num())
7078   Вызывает Material->BuildEditorParameterList()
```

<a id="sym-1057746"></a>

## FMaterialEditor::RedoGraphAction

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7082 · function

```
void FMaterialEditor::RedoGraphAction()
```

AST · строки 7082–7111

```
7084 Вызывает FlushRenderingCommands()
7086 Объявляет — int32 NumExpressions = Material->GetExpressions().Num();
7087 Вызывает GEditor->RedoTransaction()
7089 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
7093   Если (!IsValidChecked(FocusedGraphEd->GetCurrentGraph()))
7095     Вызывает CloseDocumentTab(FocusedGraphEd->GetCurrentGraph())
7096     Вызывает DocumentManager->CleanInvalidTabs()
7097     Вызывает DocumentManager->RefreshAllTabs()
7098     Вызывает GetTabManager()->TryInvokeTab(FMaterialEditorTabs::GraphEditor)
7102   Вызывает FocusedGraphEdPtr.Pin()->NotifyGraphChanged()
7105 Если (NumExpressions != Material->GetExpressions().Num())
7107   Вызывает Material->BuildEditorParameterList()
7110 Вызывает UpdateGenerator()
```

<a id="sym-1057747"></a>

## FMaterialEditor::OnCollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7113 · function

```
void FMaterialEditor::OnCollapseNodes()
```

AST · строки 7113–7150

```
7115 Объявляет — const UMaterialGraphSchema* Schema = GetDefault<UMaterialGraphSchema>();
7118 Объявляет — TSet<UEdGraphNode*> CollapsableNodes;
7119 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7120 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7122   Если (UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt))
7124     Если (Schema->CanEncapuslateNode(*SelectedNode))
7126       Вызывает CollapsableNodes.Add(SelectedNode)
7132 Вызывает CollapsableNodes.StableSort([](const UEdGraphNode& A, const UEdGraphNode& B) { if (A.NodePosY == B.NodePosY) { return A.NodePosX > B.NodePosX; } return A.NodePosY < B.NodePosY; })
7142 Если (CollapsableNodes.Num())
7144   Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().CollapseNodes->GetDescription());
7145   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
7146   Вызывает ModifyMaterial()
7148   Вызывает CollapseNodes(CollapsableNodes)
```

<a id="sym-1057748"></a>

## FMaterialEditor::OnCollapseNodes::__anonae1c74111002

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7133 · function

```
FMaterialEditor::OnCollapseNodes::__anonae1c74111002(const UEdGraphNode& A, const UEdGraphNode& B)
```

Лямбда AST · строки 7133–7139

```
7132 Захват лямбды — []
7134 Если (A.NodePosY == B.NodePosY)
7136   Возвращает A.NodePosX > B.NodePosX
7138 Возвращает A.NodePosY < B.NodePosY
```

<a id="sym-1057749"></a>

## FMaterialEditor::CanCollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7152 · function

```
bool FMaterialEditor::CanCollapseNodes() const
```

AST · строки 7152–7169

```
7155 Объявляет — const UMaterialGraphSchema* Schema = GetDefault<UMaterialGraphSchema>();
7156 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7157 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7159   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
7161     Если (Schema->CanEncapuslateNode(*Node))
7163       Возвращает true
7168 Возвращает false
```

<a id="sym-1057750"></a>

## FMaterialEditor::OnExpandNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7171 · function

```
void FMaterialEditor::OnExpandNodes()
```

AST · строки 7171–7249

```
7173 Объявляет — const FScopedTransaction Transaction(FGraphEditorCommands::Get().ExpandNodes->GetLabel());
7174 Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
7175 Вызывает ModifyMaterial()
7177 Объявляет — TSet<UEdGraphNode*> ExpandedNodes;
7178 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
7181 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7183 Если (FocusedGraphEd)
7185   Вызывает FocusedGraphEd->ClearSelectionSet()
7187 Объявляет — TMap<UMaterialGraphNode*, FMaterialEditor*> FunctionCalls;
7189 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7191   Вызывает ExpandedNodes.Empty()
7192   Объявляет — bool bExpandedNodesNeedUniqueGuid = true;
7194   Вызывает DocumentManager->CleanInvalidTabs()
7195   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(*NodeIt);
7197   Если (UMaterialGraphNode_Composite* SelectedCompositeNode = Cast<UMaterialGraphNode_Composite>(*NodeIt))
7200     Записывает в bExpandedNodesNeedUniqueGuid значение false
7203     Объявляет — UEdGraph* SourceGraph = SelectedCompositeNode->BoundGraph;
7204     Вызывает ExpandNode(SelectedCompositeNode, SourceGraph, /*inout*/ ExpandedNodes)
7206     Вызывает FBlueprintEditorUtils::RemoveGraph(nullptr, SourceGraph, EGraphRemoveFlags::None)
7207     Вызывает SourceGraph->MarkAsGarbage()
7209   Иначе
7209     Если (Node)
7211       Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionCallExpression = Cast<UMaterialExpressionMaterialFunctionCall>(Node->MaterialExpression);
7212       Если (FunctionCallExpression && FunctionCallExpression->MaterialFunction)
7214         Объявляет — FMaterialEditor* FunctionMaterialEditor = FMaterialEditorHelpers::OpenMaterialEditorForAsset(FunctionCallExpression->MaterialFunction);
7215         Если (!ensure(FunctionMaterialEditor))
7217           Переходит к следующей итерации — continue;
7220         Вызывает FMaterialEditorHelpers::ExpandNode(*this, *FunctionMaterialEditor, Node)
7222         Вызывает this->FocusWindow()
7227   Объявляет — UEdGraphNode* SourceNode = CastChecked<UEdGraphNode>(*NodeIt);
7228   Вызывает check(SourceNode)
7229   Вызывает MoveNodesToAveragePos(ExpandedNodes, FVector2D(SourceNode->NodePosX, SourceNode->NodePosY), bExpandedNodesNeedUniqueGuid)
7232 Объявляет — UMaterialExpression* SubgraphExpression = FocusedGraphEd ? ToRawPtr(Cast<UMaterialGraph>(FocusedGraphEd->GetCurrentGraph())->SubgraphExpression) : ToRawPtr(Material->MaterialGraph->SubgraphExpression);
7234 Перебор — for (UEdGraphNode* ExpandedNode : ExpandedNodes)
7236   Если (UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(ExpandedNode))
7238     Вызывает MaterialNode->MaterialExpression->Modify()
7239     Записывает в MaterialNode->MaterialExpression->SubgraphExpression значение SubgraphExpression
7241   Иначе
7241     Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(ExpandedNode))
7243       Вызывает CommentNode->MaterialExpressionComment->Modify()
7244       Записывает в CommentNode->MaterialExpressionComment->SubgraphExpression значение SubgraphExpression
7248 Вызывает UpdateMaterialAfterGraphChange()
```

<a id="sym-1057751"></a>

## FMaterialEditor::CanExpandNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7251 · function

```
bool FMaterialEditor::CanExpandNodes() const
```

AST · строки 7251–7269

```
7254 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7255 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7257   Объявляет — UMaterialGraphNode* Node = Cast<UMaterialGraphNode>(*NodeIt);
7258   Если (Cast<UMaterialGraphNode_Composite>(Node))
7260     Возвращает true
7262   Иначе
7262     Если (Node && Cast<UMaterialExpressionMaterialFunctionCall>(Node->MaterialExpression))
7264       Возвращает true
7268 Возвращает false
```

<a id="sym-1057752"></a>

## FMaterialEditor::OnOpenSelectedNodesInNewTab

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7271 · function

```
void FMaterialEditor::OnOpenSelectedNodesInNewTab()
```

AST · строки 7271–7284

```
7273 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7274 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7276   Если (const UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(*NodeIt))
7278     Если (CompositeNode->BoundGraph)
7280       Вызывает OpenDocument(CompositeNode->BoundGraph, FDocumentTracker::ForceOpenNewDocument)
```

<a id="sym-1057753"></a>

## FMaterialEditor::CanOpenSelectedNodesInNewTab

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7286 · function

```
bool FMaterialEditor::CanOpenSelectedNodesInNewTab() const
```

AST · строки 7286–7301

```
7288 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7289 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7291   Если (const UMaterialGraphNode_Composite* CompositeNode = Cast<UMaterialGraphNode_Composite>(*NodeIt))
7293     Если (CompositeNode->BoundGraph)
7295       Возвращает true
7300 Возвращает false
```

<a id="sym-1057754"></a>

## FMaterialEditor::OnAlignTop

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7303 · function

```
void FMaterialEditor::OnAlignTop()
```

AST · строки 7303–7309

```
7305 Если (FocusedGraphEdPtr.IsValid())
7307   Вызывает FocusedGraphEdPtr.Pin()->OnAlignTop()
```

<a id="sym-1057755"></a>

## FMaterialEditor::OnAlignMiddle

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7311 · function

```
void FMaterialEditor::OnAlignMiddle()
```

AST · строки 7311–7317

```
7313 Если (FocusedGraphEdPtr.IsValid())
7315   Вызывает FocusedGraphEdPtr.Pin()->OnAlignMiddle()
```

<a id="sym-1057756"></a>

## FMaterialEditor::OnAlignBottom

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7319 · function

```
void FMaterialEditor::OnAlignBottom()
```

AST · строки 7319–7325

```
7321 Если (FocusedGraphEdPtr.IsValid())
7323   Вызывает FocusedGraphEdPtr.Pin()->OnAlignBottom()
```

<a id="sym-1057757"></a>

## FMaterialEditor::OnAlignLeft

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7327 · function

```
void FMaterialEditor::OnAlignLeft()
```

AST · строки 7327–7333

```
7329 Если (FocusedGraphEdPtr.IsValid())
7331   Вызывает FocusedGraphEdPtr.Pin()->OnAlignLeft()
```

<a id="sym-1057758"></a>

## FMaterialEditor::OnAlignCenter

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7335 · function

```
void FMaterialEditor::OnAlignCenter()
```

AST · строки 7335–7341

```
7337 Если (FocusedGraphEdPtr.IsValid())
7339   Вызывает FocusedGraphEdPtr.Pin()->OnAlignCenter()
```

<a id="sym-1057759"></a>

## FMaterialEditor::OnAlignRight

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7343 · function

```
void FMaterialEditor::OnAlignRight()
```

AST · строки 7343–7349

```
7345 Если (FocusedGraphEdPtr.IsValid())
7347   Вызывает FocusedGraphEdPtr.Pin()->OnAlignRight()
```

<a id="sym-1057760"></a>

## FMaterialEditor::OnStraightenConnections

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7351 · function

```
void FMaterialEditor::OnStraightenConnections()
```

AST · строки 7351–7357

```
7353 Если (FocusedGraphEdPtr.IsValid())
7355   Вызывает FocusedGraphEdPtr.Pin()->OnStraightenConnections()
```

<a id="sym-1057761"></a>

## FMaterialEditor::OnDistributeNodesH

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7359 · function

```
void FMaterialEditor::OnDistributeNodesH()
```

AST · строки 7359–7365

```
7361 Если (FocusedGraphEdPtr.IsValid())
7363   Вызывает FocusedGraphEdPtr.Pin()->OnDistributeNodesH()
```

<a id="sym-1057762"></a>

## FMaterialEditor::OnDistributeNodesV

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7367 · function

```
void FMaterialEditor::OnDistributeNodesV()
```

AST · строки 7367–7373

```
7369 Если (FocusedGraphEdPtr.IsValid())
7371   Вызывает FocusedGraphEdPtr.Pin()->OnDistributeNodesV()
```

<a id="sym-1057763"></a>

## FMaterialEditor::PostUndo

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7376 · function

```
void FMaterialEditor::PostUndo(bool bSuccess)
```

AST · строки 7376–7429

```
7378 Если (bSuccess)
7380   Вызывает checkf(Material, TEXT("Unknown material during material Undo operation"))
7381   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
7383   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
7385     Вызывает FocusedGraphEd->ClearSelectionSet()
7388   Вызывает RestoreExpressionBackReferences(Material)
7390   Вызывает Material->BuildEditorParameterList()
7393   Вызывает UpdatePreviewMaterial()
7394   Вызывает UpdatePreviewViewportsVisibility()
7395   Вызывает RefreshExpressionPreviews()
7396   Вызывает UpdateOriginalMaterial()
7399   Объявляет — bool bNeedOpenGraphEditor = false;
7401   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
7403     Вызывает checkf(FocusedGraphEd->GetCurrentGraph(), TEXT("Null FocusedGraphEd->GetCurrentGraph() during Undo operation in material '%s'"), *Material->GetName())
7407     Если (!FocusedGraphEd->GetCurrentGraph()->GetSchema())
7409       Вызывает checkf(DocumentManager, TEXT("Null DocumentManager during Undo operation in material '%s'"), *Material->GetName())
7411       Вызывает CloseDocumentTab(FocusedGraphEd->GetCurrentGraph())
7412       Вызывает DocumentManager->CleanInvalidTabs()
7413       Вызывает DocumentManager->RefreshAllTabs()
7414       Вызывает GetTabManager()->TryInvokeTab(FMaterialEditorTabs::GraphEditor)
7418     Вызывает FocusedGraphEd->NotifyGraphChanged()
7421   Вызывает SetEditorInstanceForWidgets()
7423   Вызывает SetMaterialDirty()
7425   Вызывает UpdateGenerator()
7427   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-1057764"></a>

## FMaterialEditor::NotifyPreChange

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7431 · function

```
void FMaterialEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 7431–7436

```
7433 Вызывает check( !ScopedTransaction )
7434 Записывает в ScopedTransaction значение new FScopedTransaction( NSLOCTEXT("UnrealEd", "MaterialEditorEditProperties", "Material Editor: Edit Properties") )
7435 Вызывает FlushRenderingCommands()
```

<a id="sym-1057765"></a>

## FMaterialEditor::NotifyPostChange

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7438 · function

```
void FMaterialEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST с фрагментами · строки 7438–7557

```
7440 Вызывает check( ScopedTransaction )
7442 Если ( PropertyThatChanged )
7444   Вызывает SetEditorInstanceForWidgets()
7446   Объявляет — const FName NameOfPropertyThatChanged( *PropertyThatChanged->GetName() );
7447   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ((NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterialInterface, PreviewMesh)) || (NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterial, bUsedWithSkeletalMesh)))
7450   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // Revert to editor preview mesh when usage isn't supported. if (!SetPreviewAssetByName(*Material->PreviewMesh.ToString())) { if (EditorOptions) { SetPreviewAsset(EditorOptions->GetPreviewMesh()); } } }
7461   Объявляет — else if( NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterial, MaterialDomain) || NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterial, ShadingModel) || NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterialFunction, PreviewMaterialDomain))
7465   Если (MaterialFunction)
7467     Записывает в Material->MaterialDomain значение MaterialFunction->PreviewMaterialDomain
7470   Вызывает Material->MaterialGraph->RebuildGraph()
7471   Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = MaterialDetailsView->GetSelectedObjects();
7472   Вызывает MaterialDetailsView->SetObjects( SelectedObjects, true )
7473   Вызывает SetPreviewMaterial(Material)
7475   Если (ExpressionPreviewMaterial)
7477     Если (Material->IsUIMaterial())
7479       Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_UI
7481     Иначе
7483       Записывает в ExpressionPreviewMaterial->MaterialDomain значение MD_Surface
7486     Вызывает SetPreviewMaterial(ExpressionPreviewMaterial)
7489   Вызывает UpdatePreviewViewportsVisibility()
7491   Объявляет — else if (bPreviewStaticSwitches && PropertyThatChanged->GetOwnerClass() == UMaterialExpressionStaticBoolParameter::StaticClass() && NameOfPropertyThatChanged == GET_MEMBER_NAME_CHECKED(UMaterialExpressionStaticBoolParameter, DefaultValue))
7495   Записывает в bPreviewFeaturesChanged значение true
7498   Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
7500   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
7502     Объявляет — UMaterialGraphNode* SelectedNode = Cast<UMaterialGraphNode>(*NodeIt);
7504     Если (SelectedNode && SelectedNode->MaterialExpression)
7506       Если (NameOfPropertyThatChanged == FName(TEXT("ParameterName")))
7508         Вызывает Material->UpdateExpressionParameterName(SelectedNode->MaterialExpression)
7510       Иначе
7510         Если (SelectedNode->MaterialExpression->IsA(UMaterialExpressionDynamicParameter::StaticClass()))
7512           Вызывает Material->UpdateExpressionDynamicParameters(SelectedNode->MaterialExpression)
7514         Иначе
7514           Если (PropertyThatChanged->IsA<FTextProperty>())
7518           Иначе
7520             Вызывает Material->PropagateExpressionParameterChanges(SelectedNode->MaterialExpression)
7527 Если ( PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive )
7530   Объявляет — const FName PropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
7531   Если (PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionComment, Text) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionComment, CommentColor) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionComment, bColorCommentBubble) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionComment, bGroupMode) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionComment, bCommentBubbleVisible_InDetailsPanel) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpression, Desc) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionVectorParameter, ChannelNames) && PropertyName != GET_MEMBER_NAME_CHECKED(UMaterialExpressionTextureSampleParameter, ChannelNames))
7541     Вызывает InvalidateSubstrateConversionVersion(Material)
7542     Вызывает UpdatePreviewMaterial()
7543     Вызывает RefreshExpressionPreviews()
7544     Вызывает RegenerateCodeView()
7547   Вызывает GetDefault<UMaterialGraphSchema>()->ForceVisualizationCacheClear()
7550 Операция — delete ScopedTransaction
7551 Записывает в ScopedTransaction значение NULL
7553 Вызывает Material->MarkPackageDirty()
7554 Вызывает SetMaterialDirty()
7556 Вызывает UpdateGenerator()
```

<a id="sym-1057766"></a>

## FMaterialEditor::ToggleCollapsed

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7559 · function

```
void FMaterialEditor::ToggleCollapsed(UMaterialExpression * MaterialExpression)
```

AST · строки 7559–7575

```
7561 Вызывает check( MaterialExpression )
7563 Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "MaterialEditorToggleCollapsed", "Material Editor: Toggle Collapsed") );
7564 Вызывает MaterialExpression->Modify()
7565 Записывает в MaterialExpression->bCollapsed значение !MaterialExpression->bCollapsed
7567 Вызывает MaterialExpression->PreEditChange( NULL )
7568 Вызывает MaterialExpression->PostEditChange()
7569 Вызывает MaterialExpression->MarkPackageDirty()
7570 Вызывает SetMaterialDirty()
7573 Вызывает RefreshExpressionPreview( MaterialExpression, true )
7574 Вызывает RefreshPreviewViewport()
```

<a id="sym-1057767"></a>

## FMaterialEditor::RefreshExpressionPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7577 · function

```
void FMaterialEditor::RefreshExpressionPreviews(bool bForceRefreshAll)
```

AST · строки 7577–7632

```
7579 Объявляет — const FScopedBusyCursor BusyCursor;
7581 Вызывает Material->UpdateCachedExpressionData()
7588 Если (Material->GetEditorOnlyData()->ExpressionCollection.Expressions.Remove(nullptr) > 0)
7590   Вызывает UE_LOGF(LogMaterialEditor, Warning, "Null expressions found in expressions list during expression previews refresh in material '%ls'.", *GetEditingObjects()[0]->GetName())
7593 Если ( bAlwaysRefreshAllPreviews || bForceRefreshAll)
7596   Вызывает FMaterial::DeferredDeleteArray(ExpressionPreviews)
7598   Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
7600     Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(MaterialExpression->GraphNode);
7601     Если (GraphNode)
7603       Вызывает GraphNode->InvalidatePreviewMaterialDelegate.ExecuteIfBound()
7607 Иначе
7610   Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
7612     Вызывает RefreshExpressionPreview(MaterialExpression, false)
7616 Объявляет — TArray<FMatExpressionPreview*> ExpressionPreviewsBeingCompiled;
7617 Вызывает ExpressionPreviewsBeingCompiled.Empty(50)
7620 Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
7622   Если (!MaterialExpression->IsA(UMaterialExpressionComment::StaticClass()))
7624     Объявляет — bool bNewlyCreated;
7625     Объявляет — FMatExpressionPreview* Preview = GetExpressionPreview( MaterialExpression, bNewlyCreated );
7626     Если (bNewlyCreated && Preview)
7628       Вызывает ExpressionPreviewsBeingCompiled.Add(Preview)
```

<a id="sym-1057768"></a>

## FMaterialEditor::RefreshExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7634 · function

```
void FMaterialEditor::RefreshExpressionPreview(UMaterialExpression * MaterialExpression,bool bRecompile)
```

AST · строки 7634–7668

```
7636 Вызывает check(MaterialExpression)
7638 Если ( (MaterialExpression->bRealtimePreview || MaterialExpression->bNeedToUpdatePreview) && !MaterialExpression->bCollapsed )
7640   Цикл — for( int32 PreviewIndex = 0 ; PreviewIndex < ExpressionPreviews.Num() ; ++PreviewIndex )
7642     Объявляет — FMatExpressionPreview* ExpressionPreview = ExpressionPreviews[PreviewIndex];
7643     Если (ensure(ExpressionPreview) && ExpressionPreview->GetExpression() == MaterialExpression)
7647       Вызывает ExpressionPreviews.RemoveAt(PreviewIndex)
7648       Вызывает FMaterial::DeferredDelete(ExpressionPreview)
7649       Записывает в ExpressionPreview значение nullptr
7650       Записывает в MaterialExpression->bNeedToUpdatePreview значение false
7652       Если (bRecompile)
7654         Объявляет — bool bNewlyCreated;
7655         Вызывает GetExpressionPreview(MaterialExpression, bNewlyCreated)
7658       Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(MaterialExpression->GraphNode);
7659       Если (GraphNode)
7661         Вызывает GraphNode->InvalidatePreviewMaterialDelegate.ExecuteIfBound()
7664       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1057769"></a>

## FMaterialEditor::GetExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7670 · function

```
FMatExpressionPreview * FMaterialEditor::GetExpressionPreview(UMaterialExpression * MaterialExpression,bool & bNewlyCreated)
```

AST · строки 7670–7698

```
7672 Записывает в bNewlyCreated значение false
7673 Если (MaterialExpression->ShouldShowPreview() && !MaterialExpression->IsA<UMaterialExpressionCustomOutput>())
7675   Объявляет — FMatExpressionPreview* Preview = NULL;
7676   Цикл — for( int32 PreviewIndex = 0 ; PreviewIndex < ExpressionPreviews.Num() ; ++PreviewIndex )
7678     Объявляет — FMatExpressionPreview* ExpressionPreview = ExpressionPreviews[PreviewIndex];
7679     Если ( ExpressionPreview->GetExpression() == MaterialExpression )
7681       Записывает в Preview значение ExpressionPreviews[PreviewIndex]
7682       Выходит из ближайшего цикла или switch — break;
7686   Если (!Preview && MaterialExpression->Material->GetExpressions().Contains(MaterialExpression))
7688     Записывает в bNewlyCreated значение true
7689     Записывает в Preview значение new FMatExpressionPreview(MaterialExpression)
7690     Вызывает ExpressionPreviews.Add(Preview)
7691     Вызывает Preview->CacheShaders(EMaterialShaderPrecompileMode::None)
7694   Возвращает Preview
7697 Возвращает NULL
```

<a id="sym-1057770"></a>

## FMaterialEditor::OnColorPickerCommitted

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7700 · function

```
void FMaterialEditor::OnColorPickerCommitted(FLinearColor LinearColor,TWeakObjectPtr<UObject> ColorPickerObject)
```

AST · строки 7700–7755

```
7702 Если (UObject* Object = ColorPickerObject.Get())
7705   Если (GEditor)
7707     Вызывает GEditor->BeginTransaction(LOCTEXT("ModifyColorPicker", "Modify Color Picker Value"))
7710   Вызывает NotifyPreChange(NULL)
7712   Вызывает Object->PreEditChange(NULL)
7714   Объявляет — FName PropertyName;
7715   Если (UMaterialExpressionConstant3Vector* Constant3Expression = Cast<UMaterialExpressionConstant3Vector>(Object))
7717     Записывает в Constant3Expression->Constant значение LinearColor
7718     Записывает в PropertyName значение TEXT("Constant")
7720   Иначе
7720     Если (UMaterialExpressionConstant4Vector* Constant4Expression = Cast<UMaterialExpressionConstant4Vector>(Object))
7722       Записывает в Constant4Expression->Constant значение LinearColor
7723       Записывает в PropertyName значение TEXT("Constant")
7725     Иначе
7725       Если (UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(Object))
7727         Записывает в InputExpression->PreviewValue значение LinearColor
7729       Иначе
7729         Если (UMaterialExpressionVectorParameter* VectorExpression = Cast<UMaterialExpressionVectorParameter>(Object))
7731           Записывает в VectorExpression->DefaultValue значение LinearColor
7732           Записывает в PropertyName значение TEXT("DefaultValue")
7734         Иначе
7736           Вызывает checkf(false, TEXT("The expression type is supported in OnNodeDoubleClicked but not in OnColorPickerCommitted"))
7739   Вызывает Object->MarkPackageDirty()
7741   Объявляет — FProperty* ColorPickerProperty = PropertyName.IsNone() ? nullptr : Object->GetClass()->FindPropertyByName(PropertyName);
7742   Объявляет — FPropertyChangedEvent Event(ColorPickerProperty);
7743   Вызывает Object->PostEditChangeProperty(Event)
7745   Вызывает NotifyPostChange(NULL, NULL)
7747   Если (GEditor)
7749     Вызывает GEditor->EndTransaction()
7752   Вызывает RefreshExpressionPreviews()
7753   Вызывает SetEditorInstanceForWidgets()
```

<a id="sym-1057771"></a>

## FMaterialEditor::CreateGraphEditorWidget

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 7758 · function

```
TSharedRef<SGraphEditor> FMaterialEditor::CreateGraphEditorWidget(TSharedRef<class FTabInfo> InTabInfo,class UEdGraph * InGraph)
```

AST · строки 7758–7999

```
7760 Вызывает check((InGraph != nullptr) && Cast<UMaterialGraph>(InGraph))
7762 Если (!GraphEditorCommands)
7764   Записывает в GraphEditorCommands значение MakeShareable( new FUICommandList )
7767   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP( this, &FMaterialEditor::SelectAllNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanSelectAllNodes ) )
7772   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP( this, &FMaterialEditor::DeleteSelectedNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanDeleteNodes ) )
7777   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateSP( this, &FMaterialEditor::CopySelectedNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanCopyNodes ) )
7782   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateSP( this, &FMaterialEditor::PasteNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanPasteNodes ) )
7787   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateSP( this, &FMaterialEditor::CutSelectedNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanCutNodes ) )
7792   Вызывает GraphEditorCommands->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP( this, &FMaterialEditor::DuplicateNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanDuplicateNodes ) )
7796   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &FMaterialEditor::OnRenameNode), FCanExecuteAction::CreateSP(this, &FMaterialEditor::CanRenameNodes) )
7802   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CreateComment, FExecuteAction::CreateSP( this, &FMaterialEditor::OnCreateComment ) )
7807   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().UseCurrentTexture, FExecuteAction::CreateSP(this, &FMaterialEditor::OnUseCurrentTexture) )
7811   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertObjects, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertObjects) )
7815   Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().PromoteToDouble, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPromoteObjects) )
7819   Вызывает GraphEditorCommands->MapAction(FMaterialEditorCommands::Get().PromoteToFloat, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPromoteObjects) )
7823   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertToTextureObjects, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertTextures) )
7827   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertToTextureSamples, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertTextures) )
7831   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertToConstant, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertObjects) )
7835   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().SelectNamedRerouteDeclaration, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectNamedRerouteDeclaration) )
7839   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().SelectNamedRerouteUsages, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectNamedRerouteUsages) )
7843   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().CreateRerouteUsageFromDeclaration, FExecuteAction::CreateSP(this, &FMaterialEditor::OnCreateRerouteUsageFromDeclaration) )
7847   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertRerouteToNamedReroute, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertRerouteToNamedReroute) )
7851   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ConvertNamedRerouteToReroute, FExecuteAction::CreateSP(this, &FMaterialEditor::OnConvertNamedRerouteToReroute) )
7855   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().StopPreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPreviewNode) )
7859   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().StartPreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPreviewNode) )
7863   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().PreviewHoveredNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnPreviewHoveredNode) )
7867   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().EnableRealtimePreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnToggleRealtimePreview) )
7871   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().DisableRealtimePreviewNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnToggleRealtimePreview) )
7875   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().SelectDownstreamNodes, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectDownstreamNodes) )
7879   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().SelectUpstreamNodes, FExecuteAction::CreateSP(this, &FMaterialEditor::OnSelectUpstreamNodes) )
7883   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().RemoveFromFavorites, FExecuteAction::CreateSP(this, &FMaterialEditor::RemoveSelectedExpressionFromFavorites) )
7887   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().AddToFavorites, FExecuteAction::CreateSP(this, &FMaterialEditor::AddSelectedExpressionToFavorites) )
7891   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().ForceRefreshPreviews, FExecuteAction::CreateSP(this, &FMaterialEditor::OnForceRefreshPreviews) )
7895   Вызывает GraphEditorCommands->MapAction( FMaterialEditorCommands::Get().CreateComponentMaskNode, FExecuteAction::CreateSP(this, &FMaterialEditor::OnCreateComponentMaskNode) )
7899   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().GoToDefinition, FExecuteAction::CreateSP(this, &FMaterialEditor::OnGoToDefinition), FCanExecuteAction::CreateSP(this, &FMaterialEditor::CanGoToDefinition) )
7904   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().GoToDocumentation, FExecuteAction::CreateSP(this, &FMaterialEditor::OnGoToDocumentation), FCanExecuteAction::CreateSP(this, &FMaterialEditor::CanGoToDocumentation) )
7909   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().OpenInNewTab, FExecuteAction::CreateSP(this, &FMaterialEditor::OnOpenSelectedNodesInNewTab), FCanExecuteAction::CreateSP(this, &FMaterialEditor::CanOpenSelectedNodesInNewTab), FIsActionButtonVisible::CreateSP(this, &FMaterialEditor::CanOpenSelectedNodesInNewTab) )
7916   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CollapseNodes, FExecuteAction::CreateSP( this, &FMaterialEditor::OnCollapseNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanCollapseNodes ) )
7921   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().CollapseSelectionToFunction, FExecuteAction::CreateSP( this, &FMaterialEditor::OnCollapseToFunction ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanCollapseToFunction ) )
7925   Вызывает GraphEditorCommands->MapAction( FGraphEditorCommands::Get().ExpandNodes, FExecuteAction::CreateSP( this, &FMaterialEditor::OnExpandNodes ), FCanExecuteAction::CreateSP( this, &FMaterialEditor::CanExpandNodes ), FIsActionChecked(), FIsActionButtonVisible::CreateSP( this, &FMaterialEditor::CanExpandNodes ) )
7933   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesTop, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignTop) )
7937   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesMiddle, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignMiddle) )
7941   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesBottom, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignBottom) )
7945   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesLeft, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignLeft) )
7949   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesCenter, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignCenter) )
7953   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().AlignNodesRight, FExecuteAction::CreateSP(this, &FMaterialEditor::OnAlignRight) )
7957   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().StraightenConnections, FExecuteAction::CreateSP(this, &FMaterialEditor::OnStraightenConnections) )
7962   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesHorizontally, FExecuteAction::CreateSP(this, &FMaterialEditor::OnDistributeNodesH) )
7966   Вызывает GraphEditorCommands->MapAction(FGraphEditorCommands::Get().DistributeNodesVertically, FExecuteAction::CreateSP(this, &FMaterialEditor::OnDistributeNodesV) )
7972 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
7973 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FMaterialEditor::OnSelectedNodesChanged)
7974 Записывает в InEvents.OnNodeDoubleClicked значение FSingleNodeEvent::CreateSP(this, &FMaterialEditor::OnNodeDoubleClicked)
7975 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FMaterialEditor::OnNodeTitleCommitted)
7976 Записывает в InEvents.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &FMaterialEditor::OnVerifyNodeTextCommit)
7977 Записывает в InEvents.OnSpawnNodeByShortcutAtLocation значение SGraphEditor::FOnSpawnNodeByShortcutAtLocation::CreateSP(this, &FMaterialEditor::OnSpawnGraphNodeByShortcut, static_cast<UEdGraph*>(InGraph))
7980 Объявляет — TSharedPtr<SWidget> TitleBarWidget = SNew(SMaterialEditorTitleBar) .EdGraphObj(InGraph) .TitleText(this, &FMaterialEditor::GetOriginalObjectName) .OnDifferentGraphCrumbClicked(this, &FMaterialEditor::OnChangeBreadCrumbGraph) .HistoryNavigationWidget(InTabInfo->CreateHistoryNavigationWidget()) .MaterialInfoList(&MaterialInfoList);
7987 Возвращает SNew(SGraphEditor) .GraphSupportsInvalidation(true) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .TitleBar(TitleBarWidget) .Appearance(this, &FMaterialEditor::GetGraphAppearance) .GraphToEdit(InGraph) .GraphEvents(InEvents) .ShowGraphStateOverlay(false) .OnNavigateHistoryBack(FSimpleDelegate::CreateSP(this, &FMaterialEditor::NavigateTab, FDocumentTracker::NavigateBackwards)) .OnNavigateHistoryForward(FSimpleDelegate::CreateSP(this, &FMaterialEditor::NavigateTab, FDocumentTracker::NavigateForwards)) .AssetEditorToolkit(this->AsShared())
```

<a id="sym-1057772"></a>

## FMaterialEditor::GetGraphAppearance

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8001 · function

```
FGraphAppearanceInfo FMaterialEditor::GetGraphAppearance() const
```

AST · строки 8001–8046

```
8003 Объявляет — FGraphAppearanceInfo AppearanceInfo;
8005 Если (MaterialFunction)
8007   Выбор ветви — switch (MaterialFunction->GetMaterialFunctionUsage())
8009     Ветка EMaterialFunctionUsage::MaterialLayer
8010       Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_MaterialLayer", "MATERIAL LAYER")
8011       Выходит из ближайшего цикла или switch — break;
8012     Ветка EMaterialFunctionUsage::MaterialLayerBlend
8013       Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_MaterialLayerBlend", "MATERIAL LAYER BLEND")
8014       Выходит из ближайшего цикла или switch — break;
8015     Ветка default
8016       Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_MaterialFunction", "MATERIAL FUNCTION")
8019 Иначе
8021   Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Material", "MATERIAL")
8024 Если (Substrate::IsSubstrateEnabled())
8026   Объявляет — UMaterial* MaterialForStats = this->bStatsFromPreviewMaterial ? this->Material : this->OriginalMaterial;
8027   Объявляет — const FMaterialResource* MaterialResource = MaterialForStats->GetMaterialResource(GMaxRHIShaderPlatform);
8028   Если (MaterialResource)
8030     Объявляет — FString MaterialDescription;
8032     Объявляет — FMaterialShaderMap* ShaderMap = MaterialResource->GetGameThreadShaderMap();
8033     Если (ShaderMap)
8035       Объявляет — const FSubstrateMaterialCompilationOutput& CompilationOutput = ShaderMap->GetSubstrateMaterialCompilationOutput();
8036       Если (CompilationOutput.bMaterialOutOfBudgetHasBeenSimplified)
8038         Записывает в AppearanceInfo.WarningText значение LOCTEXT("AppearanceWarningText_Material", "Substrate material was out of budget and has been simplified.")
8045 Возвращает AppearanceInfo
```

<a id="sym-1057773"></a>

## FMaterialEditor::GetSelectionRelatedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8048 · function

```
TArray<UMaterialGraphNode * > FMaterialEditor::GetSelectionRelatedNodes()
```

AST · строки 8048–8066

```
8050 Объявляет — TArray<UMaterialGraphNode*> RelatedNodes;
8051 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8053 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8055   Объявляет — UMaterialGraphNode* SelectedNode = Cast<UMaterialGraphNode>(*NodeIt);
8057   Если (SelectedNode)
8059     Вызывает RelatedNodes.Add(SelectedNode)
8060     Вызывает CollectDownstreamNodes(SelectedNode, RelatedNodes)
8061     Вызывает CollectUpstreamNodes(SelectedNode, RelatedNodes)
8065 Возвращает RelatedNodes
```

<a id="sym-1057774"></a>

## FMaterialEditor::DeepCopyExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8068 · function

```
void FMaterialEditor::DeepCopyExpressions(UMaterialGraph * CopyGraph,UMaterialExpression * NewSubgraphExpression)
```

AST с фрагментами · строки 8068–8138

```
8070 Если (!CopyGraph || !NewSubgraphExpression)
8072   Завершает вызов без значения
8075 Вызывает CopyGraph->Modify()
8076 Записывает в CopyGraph->SubgraphExpression значение NewSubgraphExpression
8079 Объявляет — auto DuplicateExpression = [&](auto* Expression) { using ExpressionType = typename std::remove_pointer<decltype(Expression)>::type; return Cast<ExpressionType>(UMaterialEditingLibrary::DuplicateMaterialExpression(Material, MaterialFunction, Expression)); };
8085 Перебор — for (UEdGraphNode* Node : CopyGraph->Nodes)
8087   Если (UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(Node))
8089     Вызывает MaterialNode->Modify()
8090     Вызывает MaterialNode->Rename(/*NewName=*/ NULL, /*NewOuter=*/ CopyGraph)
8091     Если (UMaterialExpressionPinBase* PinBase = Cast<UMaterialExpressionPinBase>(MaterialNode->MaterialExpression))
8093       Объявляет — UMaterialExpressionPinBase* OldPinBase = PinBase;
8094       Объявляет — UMaterialExpressionPinBase* NewPinBase = DuplicateExpression(OldPinBase);
8095       Записывает в MaterialNode->MaterialExpression значение NewPinBase
8097       Записывает в NewPinBase->SubgraphExpression значение NewSubgraphExpression
8098       Вызывает NewPinBase->ReroutePins.Empty()
8099       Перебор — for (FCompositeReroute& Reroute : OldPinBase->ReroutePins)
8101         Объявляет — UMaterialExpressionReroute* DupReroute = DuplicateExpression(ToRawPtr(Reroute.Expression));
8102         Записывает в DupReroute->SubgraphExpression значение NewSubgraphExpression
8103         Вызывает NewPinBase->ReroutePins.Add({ Reroute.Name, decltype(FCompositeReroute::Expression)(DupReroute) })
8106       Объявляет — UMaterialExpressionComposite* SubGraphComposite = CastChecked<UMaterialExpressionComposite>(NewSubgraphExpression);
8107       Если (NewPinBase->PinDirection == EGPD_Output)
8109         Записывает в SubGraphComposite->InputExpressions значение NewPinBase
8111       Иначе
8113         Записывает в SubGraphComposite->OutputExpressions значение NewPinBase
8116     Иначе
8118       Записывает в MaterialNode->MaterialExpression значение DuplicateExpression(ToRawPtr(MaterialNode->MaterialExpression))
8119       Записывает в MaterialNode->MaterialExpression->SubgraphExpression значение NewSubgraphExpression
8123     Записывает в MaterialNode->MaterialExpression->GraphNode значение MaterialNode
8124     Вызывает PostPasteMaterialExpression(MaterialNode->MaterialExpression)
8127   Иначе
8127     Если (UMaterialGraphNode_Comment* Comment = Cast<UMaterialGraphNode_Comment>(Node))
8129       Вызывает Comment->Modify()
8130       Вызывает Comment->Rename(/*NewName=*/ NULL, /*NewOuter=*/ CopyGraph)
8131       Записывает в Comment->MaterialExpressionComment значение DuplicateExpression(ToRawPtr(Comment->MaterialExpressionComment))
8132       Записывает в Comment->MaterialExpressionComment->SubgraphExpression значение NewSubgraphExpression
8135       Записывает в Comment->MaterialExpressionComment->GraphNode значение Comment
```

<a id="sym-1057775"></a>

## FMaterialEditor::DeepCopyExpressions::__anonae1c74111102

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8080 · function

```
FMaterialEditor::DeepCopyExpressions::__anonae1c74111102(auto* Expression)
```

Лямбда AST · строки 8080–8083

```
8079 Захват лямбды — [&]
8081 Операция — using ExpressionType = typename std::remove_pointer<decltype(Expression)>::type;
8082 Возвращает Cast<ExpressionType>(UMaterialEditingLibrary::DuplicateMaterialExpression(Material, MaterialFunction, Expression))
```

<a id="sym-1057776"></a>

## FMaterialEditor::CleanUnusedExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8140 · function

```
void FMaterialEditor::CleanUnusedExpressions()
```

AST · строки 8140–8185

```
8142 Объявляет — TArray<UEdGraphNode*> UnusedNodes;
8144 Вызывает Material->MaterialGraph->GetUnusedExpressions(UnusedNodes)
8146 Если (UnusedNodes.Num() > 0 && CheckExpressionRemovalWarnings(UnusedNodes))
8150   Объявляет — const FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "MaterialEditorCleanUnusedExpressions", "Material Editor: Clean Unused Expressions") );
8152   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
8153   Вызывает ModifyMaterial()
8155   Цикл — for (int32 Index = 0; Index < UnusedNodes.Num(); ++Index)
8157     Объявляет — UMaterialGraphNode* GraphNode = CastChecked<UMaterialGraphNode>(UnusedNodes[Index]);
8158     Объявляет — UMaterialExpression* MaterialExpression = GraphNode->MaterialExpression;
8160     Вызывает FBlueprintEditorUtils::RemoveNode(NULL, GraphNode, true)
8162     Если (PreviewExpression == MaterialExpression)
8164       Вызывает SetPreviewExpression(NULL)
8167     Вызывает MaterialExpression->Modify()
8168     Вызывает Material->GetExpressionCollection().RemoveExpression(MaterialExpression)
8169     Вызывает Material->RemoveExpressionParameter(MaterialExpression)
8171     Вызывает MaterialExpression->MarkAsGarbage()
8174   Вызывает Material->MaterialGraph->LinkMaterialExpressionsFromGraph()
8177   Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
8179     Вызывает FocusedGraphEd->ClearSelectionSet()
8180     Вызывает FocusedGraphEd->NotifyGraphChanged()
8183   Вызывает SetMaterialDirty()
```

<a id="sym-1057777"></a>

## FMaterialEditor::FixupMismatchedSamplerExpressions

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8187 · function

```
void FMaterialEditor::FixupMismatchedSamplerExpressions()
```

AST · строки 8187–8228

```
8190 Объявляет — TArray<UMaterialExpressionTextureBase*> ExpressionsToFix;
8191 Перебор — for (UMaterialExpression* MaterialExpression : Material->GetExpressions())
8193   Если (UMaterialExpressionTextureBase* TextureBase = Cast<UMaterialExpressionTextureBase>(MaterialExpression))
8195     Объявляет — FString SamplerTypeError;
8196     Если (!MaterialExpressionUtils::VerifySamplerType(GEditor->PreviewPlatform.GetShaderPlatform(), nullptr, TextureBase->Texture, TextureBase->SamplerType, SamplerTypeError))
8198       Вызывает ExpressionsToFix.Add(TextureBase)
8203 Если (ExpressionsToFix.Num() > 0)
8205   Если (EAppReturnType::Yes != FMessageDialog::Open(EAppMsgType::YesNo, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_MaterialEditorFixupTextureSamplers", "There are \"{0}\" texture sampler(s) with the incorrect sampler picked for their texture.\nWould you like to automatically fix them up?"), ExpressionsToFix.Num())))
8210     Завершает вызов без значения
8213   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "MaterialEditorFixupSamplerExpressions", "Material Editor: Fixup Sampler Expressions"));
8216   Объявляет — FScopedMaterialChecker Checker{ this, __FUNCTION__ };
8217   Вызывает ModifyMaterial()
8219   Перебор — for (UMaterialExpressionTextureBase* TextureBase : ExpressionsToFix)
8221     Вызывает TextureBase->Modify()
8222     Вызывает TextureBase->AutoSetSampleType()
8226   Вызывает UpdateMaterialAfterGraphChange()
```

<a id="sym-1057778"></a>

## FMaterialEditor::OnWorldCleanup

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8230 · function

```
void FMaterialEditor::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 8230–8242

```
8233 Если (DerivedMaterialInstances.Num() == 0 && OriginalDerivedMaterialInstances.Num() == 0)
8235   Завершает вызов без значения
8238 Вызывает DerivedMaterialInstances.Empty()
8239 Вызывает OriginalDerivedMaterialInstances.Empty()
8241 Вызывает MaterialStatsManager->SetMaterial(bStatsFromPreviewMaterial ? Material : OriginalMaterial, {})
```

<a id="sym-1057779"></a>

## FMaterialEditor::OnPostWorldCleanup

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8244 · function

```
void FMaterialEditor::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

Передаёт управление MaterialStatsManager->SignalMaterialChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8244–8247

```
8246 Вызывает MaterialStatsManager->SignalMaterialChanged()
```

<a id="sym-1057780"></a>

## FMaterialEditor::CheckExpressionRemovalWarnings

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8249 · function

```
bool FMaterialEditor::CheckExpressionRemovalWarnings(const TArray<UEdGraphNode * > & NodesToRemove)
```

AST · строки 8249–8295

```
8251 Объявляет — FString FunctionWarningString;
8252 Объявляет — bool bFirstExpression = true;
8253 Цикл — for (int32 Index = 0; Index < NodesToRemove.Num(); ++Index)
8255   Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(NodesToRemove[Index]))
8257     Объявляет — UMaterialExpressionFunctionInput* FunctionInput = Cast<UMaterialExpressionFunctionInput>(GraphNode->MaterialExpression);
8258     Объявляет — UMaterialExpressionFunctionOutput* FunctionOutput = Cast<UMaterialExpressionFunctionOutput>(GraphNode->MaterialExpression);
8260     Если (FunctionInput)
8262       Если (!bFirstExpression)
8264         Обновляет FunctionWarningString операцией += с TEXT(", ")
8266       Записывает в bFirstExpression значение false
8267       Обновляет FunctionWarningString операцией += с FunctionInput->InputName.ToString()
8270     Если (FunctionOutput && MaterialFunction && MaterialFunction->GetMaterialFunctionUsage() == EMaterialFunctionUsage::Default)
8272       Если (!bFirstExpression)
8274         Обновляет FunctionWarningString операцией += с TEXT(", ")
8276       Записывает в bFirstExpression значение false
8277       Обновляет FunctionWarningString операцией += с FunctionOutput->OutputName.ToString()
8282 Если (FunctionWarningString.Len() > 0)
8284   Если (EAppReturnType::Yes != FMessageDialog::Open( EAppMsgType::YesNo, FText::Format( NSLOCTEXT("UnrealEd", "Prompt_MaterialEditorDeleteFunctionInputs", "Delete function inputs or outputs \"{0}\"?\nAny materials which use this function will lose their connections to these function inputs or outputs once deleted."), FText::FromString(FunctionWarningString) )))
8290     Возвращает false
8294 Возвращает true
```

<a id="sym-1057781"></a>

## FMaterialEditor::RemoveSelectedExpressionFromFavorites

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8297 · function

```
void FMaterialEditor::RemoveSelectedExpressionFromFavorites()
```

AST · строки 8297–8313

```
8299 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8301 Если (SelectedNodes.Num() == 1)
8303   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8305     Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt))
8307       Вызывает MaterialExpressionClasses::Get()->RemoveMaterialExpressionFromFavorites(GraphNode->MaterialExpression->GetClass())
8308       Вызывает EditorOptions->FavoriteExpressions.Remove(GraphNode->MaterialExpression->GetClass()->GetName())
8309       Вызывает EditorOptions->SaveConfig()
```

<a id="sym-1057782"></a>

## FMaterialEditor::AddSelectedExpressionToFavorites

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8315 · function

```
void FMaterialEditor::AddSelectedExpressionToFavorites()
```

AST · строки 8315–8331

```
8317 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8319 Если (SelectedNodes.Num() == 1)
8321   Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8323     Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*NodeIt))
8325       Вызывает MaterialExpressionClasses::Get()->AddMaterialExpressionToFavorites(GraphNode->MaterialExpression->GetClass())
8326       Вызывает EditorOptions->FavoriteExpressions.AddUnique(GraphNode->MaterialExpression->GetClass()->GetName())
8327       Вызывает EditorOptions->SaveConfig()
```

<a id="sym-1057783"></a>

## FMaterialEditor::SetEditorInstanceForWidgets

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8333 · function

```
void FMaterialEditor::SetEditorInstanceForWidgets() const
```

AST · строки 8333–8337

```
8335 Вызывает MaterialCustomPrimitiveDataWidget->SetEditorInstance(MaterialEditorInstance)
8336 Вызывает MaterialExpressionsOverviewWidget->SetEditorInstance(MaterialEditorInstance)
```

<a id="sym-1057784"></a>

## FMaterialEditor::JumpToNodeByGuid

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8339 · function

```
void FMaterialEditor::JumpToNodeByGuid(const FGuid & InGuid)
```

AST · строки 8339–8432

```
8341 Если (!InGuid.IsValid() || !IsValid(Material))
8343   Завершает вызов без значения
8346 Объявляет — UMaterialExpression* Expression = Material->FindExpressionByGUID<UMaterialExpression>(InGuid);
8348 Если (!Expression)
8350   Завершает вызов без значения
8354 Если (IsValid(Expression->GraphNode))
8356   Вызывает JumpToExpression(Expression)
8357   Завершает вызов без значения
8360 Если (!GEngine)
8362   Завершает вызов без значения
8365 Объявляет — UMaterial* ParentMaterial = Cast<UMaterial>(Expression->GetOuter());
8366 Объявляет — UMaterialFunction* ParentFunction = Cast<UMaterialFunction>(Expression->GetOuter());
8367 Объявляет — UObject* AssetToOpen = nullptr;
8369 Если (ParentMaterial && ParentMaterial != OriginalMaterial)
8371   Записывает в AssetToOpen значение ParentMaterial
8373 Иначе
8373   Если (ParentFunction && ParentFunction != MaterialFunction)
8375     Записывает в AssetToOpen значение ParentFunction
8378 Если (!AssetToOpen)
8380   Завершает вызов без значения
8383 Объявляет — UAssetEditorSubsystem* AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
8385 Если (!AssetEditorSubsystem)
8387   Завершает вызов без значения
8390 Объявляет — IAssetEditorInstance* CurrentInstance = AssetEditorSubsystem->FindEditorForAsset(AssetToOpen, /* Focus */ true);
8392 Если (!CurrentInstance || CurrentInstance->GetEditorName() != GetEditorName())
8394   Объявляет — IMaterialEditorModule& MaterialEditorModule = FModuleManager::LoadModuleChecked<IMaterialEditorModule>("MaterialEditor");
8396   Если (ParentMaterial)
8398     Если (TSharedPtr<IMaterialEditor> NewEditor = MaterialEditorModule.CreateMaterialEditor(EToolkitMode::Standalone, nullptr, ParentMaterial))
8400       Записывает в CurrentInstance значение NewEditor.Get()
8403   Иначе
8403     Если (ParentFunction)
8405       Если (TSharedPtr<IMaterialEditor> NewEditor = MaterialEditorModule.CreateMaterialEditor(EToolkitMode::Standalone, nullptr, ParentFunction))
8407         Записывает в CurrentInstance значение NewEditor.Get()
8411   Если (!CurrentInstance)
8413     Завершает вызов без значения
8418 Объявляет — IMaterialEditor* MaterialAssetEditor = static_cast<IMaterialEditor*>(CurrentInstance);
8419 Объявляет — UMaterial* PreviewMaterial = Cast<UMaterial>(MaterialAssetEditor->GetMaterialInterface());
8421 Если (!PreviewMaterial)
8423   Завершает вызов без значения
8426 Записывает в Expression значение PreviewMaterial->FindExpressionByGUID<UMaterialExpression>(InGuid)
8428 Если (Expression)
8430   Вызывает MaterialAssetEditor->JumpToExpression(Expression)
```

<a id="sym-1057785"></a>

## FMaterialEditor::UpdateDetailView

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8434 · function

```
void FMaterialEditor::UpdateDetailView()
```

AST · строки 8434–8437

```
8436 Вызывает GetDetailView()->InvalidateCachedState()
```

<a id="sym-1057786"></a>

## FMaterialEditor::OnSelectedNodesChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8439 · function

```
void FMaterialEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

AST · строки 8439–8512

```
8441 Если (bFocusSelectionInProgress)
8443   Завершает вызов без значения
8446 Объявляет — TArray<UObject*> SelectedObjects;
8448 Объявляет — UObject* EditObject = Material;
8449 Если (MaterialFunction)
8451   Записывает в EditObject значение MaterialFunction
8454 Записывает в bSelectRegularNode значение false
8455 Если ( NewSelection.Num() == 0 )
8457   Вызывает SelectedObjects.Add(EditObject)
8459 Иначе
8461   Цикл — for(TSet<class UObject*>::TConstIterator SetIt(NewSelection);SetIt;++SetIt)
8463     Если (UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(*SetIt))
8465       Записывает в bSelectRegularNode значение true
8466       Вызывает SelectedObjects.Add(GraphNode->MaterialExpression)
8468     Иначе
8468       Если (UMaterialGraphNode_Comment* CommentNode = Cast<UMaterialGraphNode_Comment>(*SetIt))
8470         Вызывает SelectedObjects.Add(CommentNode->MaterialExpressionComment)
8472       Иначе
8474         Вызывает SelectedObjects.Add(EditObject)
8479 Вызывает GetDetailView()->SetObjects( SelectedObjects, true )
8480 Вызывает FocusDetailsPanel()
8482 Если (SelectedObjects.Num() == 1 && SelectedObjects[0] == Material)
8485   Вызывает UpdateMaterialExpressionGroups()
8488 Если (bHideUnrelatedNodes)
8490   Если (!bLockNodeFadeState)
8492     Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
8494       Вызывает FocusedGraphEd->ResetAllNodesUnrelatedStates()
8497     Если (bSelectRegularNode)
8499       Вызывает HideUnrelatedNodes()
8502   Иначе
8502     Если (bSelectFocusedNodes)
8505       Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
8507         Объявляет — const TArray<UMaterialGraphNode*> NodesToSelect = GetSelectionRelatedNodes();
8508         Вызывает SelectMaterialGraphNodes(*FocusedGraphEd, NodesToSelect)
```

<a id="sym-1057787"></a>

## FMaterialEditor::OnNodeDoubleClicked

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8514 · function

```
void FMaterialEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

AST · строки 8514–8618

```
8516 Объявляет — UMaterialGraphNode* GraphNode = Cast<UMaterialGraphNode>(Node);
8518 Если (GraphNode && GraphNode->MaterialExpression)
8520   Объявляет — TOptional<FLinearColor> InitialColor;
8521   Объявляет — bool bCanEditAlpha = true;
8522   Если (UMaterialExpressionConstant3Vector* Constant3Expression = Cast<UMaterialExpressionConstant3Vector>(GraphNode->MaterialExpression))
8524     Записывает в InitialColor значение Constant3Expression->Constant
8525     Записывает в bCanEditAlpha значение false
8527   Иначе
8527     Если (UMaterialExpressionConstant4Vector* Constant4Expression = Cast<UMaterialExpressionConstant4Vector>(GraphNode->MaterialExpression))
8529       Записывает в InitialColor значение Constant4Expression->Constant
8531     Иначе
8531       Если (UMaterialExpressionFunctionInput* InputExpression = Cast<UMaterialExpressionFunctionInput>(GraphNode->MaterialExpression))
8533         Записывает в InitialColor значение InputExpression->PreviewValue
8535       Иначе
8535         Если (UMaterialExpressionVectorParameter* VectorExpression = Cast<UMaterialExpressionVectorParameter>(GraphNode->MaterialExpression))
8537           Записывает в InitialColor значение VectorExpression->DefaultValue
8540   Если (InitialColor.IsSet())
8542     Объявляет — TWeakObjectPtr<UObject> ColorPickerObject = GraphNode->MaterialExpression;
8545     Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(InitialColor.GetValue(), FOnLinearColorValueChanged::CreateSP(this, &FMaterialEditor::OnColorPickerCommitted, ColorPickerObject));
8546     Записывает в PickerArgs.ParentWidget значение FocusedGraphEdPtr.Pin()
8547     Записывает в PickerArgs.bUseAlpha значение bCanEditAlpha
8548     Записывает в PickerArgs.bOnlyRefreshOnOk значение false
8549     Записывает в PickerArgs.bOnlyRefreshOnMouseUp значение true
8550     Записывает в PickerArgs.bExpandAdvancedSection значение true
8551     Записывает в PickerArgs.DisplayGamma значение TAttribute<float>::Create( TAttribute<float>::FGetter::CreateUObject(GEngine, &UEngine::GetDisplayGamma) )
8552     Записывает в PickerArgs.OptionalOwningDetailsView значение MaterialDetailsView
8553     Вызывает OpenColorPicker(PickerArgs)
8556   Объявляет — UMaterialExpressionTextureSample* TextureExpression = Cast<UMaterialExpressionTextureSample>(GraphNode->MaterialExpression);
8557   Объявляет — UMaterialExpressionTextureSampleParameter* TextureParameterExpression = Cast<UMaterialExpressionTextureSampleParameter>(GraphNode->MaterialExpression);
8558   Объявляет — UMaterialExpressionMaterialFunctionCall* FunctionExpression = Cast<UMaterialExpressionMaterialFunctionCall>(GraphNode->MaterialExpression);
8559   Объявляет — UMaterialExpressionCollectionParameter* CollectionParameter = Cast<UMaterialExpressionCollectionParameter>(GraphNode->MaterialExpression);
8560   Объявляет — UMaterialExpressionCollectionTransform* CollectionTransform = Cast<UMaterialExpressionCollectionTransform>(GraphNode->MaterialExpression);
8562   Объявляет — TArray<UObject*> ObjectsToView;
8563   Объявляет — UObject* ObjectToEdit = NULL;
8565   Если (TextureExpression && TextureExpression->Texture)
8567     Вызывает ObjectsToView.Add(TextureExpression->Texture)
8569   Иначе
8569     Если (TextureParameterExpression && TextureParameterExpression->Texture)
8571       Вызывает ObjectsToView.Add(TextureParameterExpression->Texture)
8573     Иначе
8573       Если (FunctionExpression && FunctionExpression->MaterialFunction)
8575         Записывает в ObjectToEdit значение FunctionExpression->MaterialFunction
8577       Иначе
8577         Если (CollectionParameter && CollectionParameter->Collection)
8579           Записывает в ObjectToEdit значение CollectionParameter->Collection
8581         Иначе
8581           Если (CollectionTransform && CollectionTransform->Collection)
8583             Записывает в ObjectToEdit значение CollectionTransform->Collection
8586   Если (ObjectsToView.Num() > 0)
8588     Вызывает GEditor->SyncBrowserToObjects(ObjectsToView)
8590   Если (ObjectToEdit)
8592     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(ObjectToEdit)
8596   Если (GraphNode->MaterialExpression->IsA<UMaterialExpressionNamedRerouteDeclaration>())
8598     Вызывает OnSelectNamedRerouteUsages()
8600   Иначе
8600     Если (GraphNode->MaterialExpression->IsA<UMaterialExpressionNamedRerouteUsage>())
8602       Вызывает OnSelectNamedRerouteDeclaration()
8604     Иначе
8604       Если (GraphNode->MaterialExpression->IsA<UMaterialExpressionComposite>())
8606         Если (UMaterialGraphNode_Composite* CompositeGraphNode = Cast<UMaterialGraphNode_Composite>(GraphNode))
8608           Если (CompositeGraphNode->GetJumpTargetForDoubleClick())
8610             Если (UObject* HyperlinkTarget = CompositeGraphNode->GetJumpTargetForDoubleClick())
8612               Вызывает FMaterialEditorUtilities::BringFocusAttentionOnObject(HyperlinkTarget)
```

<a id="sym-1057788"></a>

## FMaterialEditor::OnRenameNode

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8620 · function

```
void FMaterialEditor::OnRenameNode()
```

AST · строки 8620–8639

```
8622 Объявляет — TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin();
8623 Если (!FocusedGraphEd)
8625   Завершает вызов без значения
8628 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8629 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
8631   Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt);
8632   Если (SelectedNode != nullptr && SelectedNode->GetCanRenameNode())
8634     Объявляет — bool ToRename = true;
8635     Вызывает FocusedGraphEd->IsNodeTitleVisible(SelectedNode, ToRename)
8636     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1057789"></a>

## FMaterialEditor::CanRenameNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8641 · function

```
bool FMaterialEditor::CanRenameNodes() const
```

AST · строки 8641–8653

```
8643 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
8644 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(SelectedNodes); SelectedIter; ++SelectedIter)
8646   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
8647   Если ((Node != nullptr) && Node->GetCanRenameNode())
8649     Возвращает true
8652 Возвращает false
```

<a id="sym-1057790"></a>

## FMaterialEditor::OnNodeTitleCommitted

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8655 · function

```
void FMaterialEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 8655–8681

```
8657 Если (NodeBeingChanged)
8659   Объявляет — FString NewName = NewText.ToString().TrimStartAndEnd();
8660   Если (NewName.IsEmpty())
8663     Завершает вызов без значения
8665   Иначе
8665     Если (NewName.Len() >= NAME_SIZE)
8666       Вызывает UE_LOGF(LogMaterialEditor, Warning, "New material graph node name '%ls...' exceeds maximum length of %d and thus was truncated.", *NewName.Left(8), NAME_SIZE - 1)
8667       Записывает в NewName значение NewName.Left(NAME_SIZE - 1)
8670   Объявляет — const FScopedTransaction Transaction( LOCTEXT( "RenameNode", "Rename Node" ) );
8671   Вызывает NodeBeingChanged->Modify()
8672   Вызывает NodeBeingChanged->OnRenameNode(NewName)
8673   Вызывает UpdateGenerator()
8674   Вызывает SetEditorInstanceForWidgets()
8676   Если (NamedReroutesPanel.IsValid())
8678     Вызывает NamedReroutesPanel->RequestRefresh()
```

<a id="sym-1057791"></a>

## FMaterialEditor::OnVerifyNodeTextCommit

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8683 · function

```
bool FMaterialEditor::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 8683–8698

```
8685 Объявляет — bool bValid = true;
8687 Объявляет — UMaterialGraphNode* MaterialNode = Cast<UMaterialGraphNode>(NodeBeingChanged);
8688 Если ( MaterialNode && MaterialNode->MaterialExpression && MaterialNode->MaterialExpression->IsA<UMaterialExpressionParameter>() )
8690   Если ( NewText.ToString().Len() >= NAME_SIZE )
8692     Записывает в OutErrorMessage значение FText::Format( LOCTEXT("MaterialEditorExpressionError_NameTooLong", "Parameter names must be less than {0} characters"), FText::AsNumber(NAME_SIZE))
8693     Записывает в bValid значение false
8697 Возвращает bValid
```

<a id="sym-1057792"></a>

## FMaterialEditor::OnSpawnGraphNodeByShortcut

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8700 · function

```
FReply FMaterialEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

AST · строки 8700–8715

```
8702 Объявляет — UEdGraph* Graph = InGraph;
8703 Если (FMaterialEditorSpawnNodeCommands::IsRegistered())
8705   Объявляет — TSharedPtr< FEdGraphSchemaAction > Action = FMaterialEditorSpawnNodeCommands::Get().GetGraphActionByChord(InChord, InGraph);
8707   Если (Action.IsValid())
8709     Объявляет — TArray<UEdGraphPin*> DummyPins;
8710     Вызывает Action->PerformAction(Graph, DummyPins, InPosition)
8711     Возвращает FReply::Handled()
8714 Возвращает FReply::Unhandled()
```

<a id="sym-1057793"></a>

## FMaterialEditor::UpdateStatsMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8717 · function

```
void FMaterialEditor::UpdateStatsMaterials()
```

AST · строки 8717–8743

```
8719 Если (bShowBuiltinStats && bStatsFromPreviewMaterial)
8721   Объявляет — UMaterial* StatsMaterial = Material;
8722   Объявляет — FString EmptyMaterialName = FString(TEXT("MEStatsMaterial_Empty_")) + Material->GetName();
8723   Записывает в EmptyMaterial значение (UMaterial*)StaticDuplicateObject(Material, GetTransientPackage(), *EmptyMaterialName, ~RF_Standalone, UPreviewMaterial::StaticClass())
8725   Вызывает EmptyMaterial->GetExpressionCollection().Empty()
8728   Цикл — for (int32 PropIdx = 0; PropIdx < MP_MAX; ++PropIdx)
8730     Объявляет — FExpressionInput* ExpInput = EmptyMaterial->GetExpressionInputForProperty((EMaterialProperty)PropIdx);
8731     Если (ExpInput)
8733       Записывает в ExpInput->Expression значение NULL
8736   Записывает в EmptyMaterial->bAllowDevelopmentShaderCompile значение Material->bAllowDevelopmentShaderCompile
8737   Вызывает EmptyMaterial->PreEditChange(NULL)
8738   Вызывает EmptyMaterial->PostEditChange()
8742 Вызывает SubstrateWidget->UpdateFromMaterial()
```

<a id="sym-1057794"></a>

## FMaterialEditor::NotifyExternalMaterialChange

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8745 · function

```
void FMaterialEditor::NotifyExternalMaterialChange()
```

Передаёт управление MaterialStatsManager->SignalMaterialChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8745–8748

```
8747 Вызывает MaterialStatsManager->SignalMaterialChanged()
```

<a id="sym-1057795"></a>

## FMaterialEditor::RefreshGraphFromOriginal

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8750 · function

```
void FMaterialEditor::RefreshGraphFromOriginal()
```

AST · строки 8750–8889

```
8753 Если (GIsTransacting)
8755   Завершает вызов без значения
8758 Объявляет — const bool bIsFunctionEditor = (MaterialFunction != nullptr);
8760 Если (bIsFunctionEditor)
8762   Если (!MaterialFunction->ParentFunction || !Material)
8764     Завершает вызов без значения
8767 Иначе
8767   Если (!OriginalMaterial)
8769     Завершает вызов без значения
8775 Объявляет — const bool bDiscardingDirty = bMaterialDirty;
8776 Если (bDiscardingDirty || !ExternalRefreshNotificationPtr.IsValid())
8778   Объявляет — FNotificationInfo Info(NSLOCTEXT("MaterialEditor", "ExternalRefreshToast", "Material refreshed from external edit."));
8779   Записывает в Info.ExpireDuration значение 4.0f
8780   Записывает в Info.bFireAndForget значение true
8781   Если (bDiscardingDirty)
8783     Записывает в Info.SubText значение NSLOCTEXT("MaterialEditor", "ExternalRefreshToastDirty", "Pending in-editor changes were discarded.")
8785   Записывает в ExternalRefreshNotificationPtr значение FSlateNotificationManager::Get().AddNotification(Info)
8789 Если (PreviewExpression)
8791   Вызывает SetPreviewExpression(nullptr)
8795 Записывает в ExpressionPreviewMaterial значение nullptr
8797 Если (bIsFunctionEditor)
8799   Объявляет — UMaterialFunction* SourceFunction = MaterialFunction->ParentFunction;
8801   Объявляет — UMaterialFunction* NewPreview = (UMaterialFunction*)StaticDuplicateObject(SourceFunction, GetTransientPackage(), NAME_None, ~RF_Standalone, UMaterialFunction::StaticClass());
8802   Записывает в NewPreview->ParentFunction значение SourceFunction
8803   Вызывает NewPreview->SetFlags(RF_Transactional)
8806   Записывает в NewPreview->MaterialGraph значение Material->MaterialGraph
8807   Записывает в NewPreview->EditorMaterial значение Material
8808   Вызывает Material->AssignExpressionCollection(NewPreview->GetExpressionCollection())
8809   Записывает в Material->bEnableNewHLSLGenerator значение NewPreview->bEnableNewHLSLGenerator
8811   Записывает в Material->MaterialGraph->MaterialFunction значение NewPreview
8812   Записывает в MaterialFunction значение NewPreview
8814   Вызывает RestoreExpressionBackReferences(Material)
8815   Вызывает RebindExpressionsToMaterial(Material)
8817 Иначе
8819   Если (OriginalMaterial->IsSelected())
8821     Вызывает GEditor->GetSelectedObjects()->Deselect(OriginalMaterial)
8824   Объявляет — UMaterial* OldMaterial = Material;
8825   Объявляет — UMaterialGraph* ExistingGraph = Material ? Material->MaterialGraph : nullptr;
8827   Объявляет — UMaterial* NewPreview = DuplicatePreviewMaterial(OriginalMaterial);
8828   Вызывает CopyMaterialUsageFlags(OriginalMaterial, NewPreview)
8831   Если (ExistingGraph)
8833     Вызывает ExistingGraph->Rename(nullptr, NewPreview, REN_DontCreateRedirectors | REN_DoNotDirty)
8834     Записывает в ExistingGraph->Material значение NewPreview
8835     Записывает в NewPreview->MaterialGraph значение ExistingGraph
8838   Записывает в Material значение NewPreview
8840   Если (OldMaterial)
8842     Вызывает RemoveEditingObject(OldMaterial)
8844   Вызывает AddEditingObject(NewPreview)
8845   Вызывает SetPreviewMaterial(Material)
8846   Вызывает FMaterialEditorUtilities::InitExpressions(Material)
8849 Вызывает Material->BuildEditorParameterList()
8852 Вызывает Material->MaterialGraph->SubGraphs.Empty()
8853 Вызывает Material->MaterialGraph->RebuildGraph()
8855 Если (MaterialEditorInstance)
8857   Если (!bIsFunctionEditor)
8859     Записывает в MaterialEditorInstance->PreviewMaterial значение Material
8861   Вызывает SetEditorInstanceForWidgets()
8862   Вызывает UpdateGenerator()
8865 Если (TSharedPtr<SGraphEditor> FocusedGraphEd = FocusedGraphEdPtr.Pin())
8869   Объявляет — UEdGraph* CurrentGraph = FocusedGraphEd->GetCurrentGraph();
8870   Если (CurrentGraph && CurrentGraph != Material->MaterialGraph)
8872     Вызывает CloseDocumentTab(CurrentGraph)
8873     Вызывает DocumentManager->CleanInvalidTabs()
8874     Вызывает DocumentManager->RefreshAllTabs()
8875     Вызывает GetTabManager()->TryInvokeTab(FMaterialEditorTabs::GraphEditor)
8879   Если (TSharedPtr<SGraphEditor> RefocusedGraphEd = FocusedGraphEdPtr.Pin())
8881     Вызывает RefocusedGraphEd->ClearSelectionSet()
8882     Вызывает RefocusedGraphEd->NotifyGraphChanged()
8886 Вызывает UpdatePreviewMaterial(/*bForce=*/true)
8887 Вызывает ForceRefreshExpressionPreviews()
8888 Записывает в bMaterialDirty значение false
```

<a id="sym-1057796"></a>

## FMaterialEditor::FocusDetailsPanel

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8891 · function

```
void FMaterialEditor::FocusDetailsPanel()
```

AST · строки 8891–8897

```
8893 Если (SpawnedDetailsTab.IsValid() && !SpawnedDetailsTab.Pin()->IsForeground())
8895   Вызывает SpawnedDetailsTab.Pin()->DrawAttention()
```

<a id="sym-1057797"></a>

## FMaterialEditor::RebuildInheritanceList

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8899 · function

```
void FMaterialEditor::RebuildInheritanceList()
```

AST · строки 8899–8907

```
8901 Если (!MaterialFunction)
8903   Вызывает MaterialChildList.Empty()
8905   Вызывает UMaterialEditingLibrary::GetChildInstances(OriginalMaterial, MaterialChildList)
```

<a id="sym-1057798"></a>

## FMaterialEditor::FScopedMaterialChecker::FScopedMaterialChecker

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8909 · function

```
FMaterialEditor::FScopedMaterialChecker::FScopedMaterialChecker(FMaterialEditor * InEditor,const char * InDebugEditName)
```

Границы Ctags · строки 8909–8913

```
8912 Пустое тело функции.
```

<a id="sym-1057799"></a>

## FMaterialEditor::FScopedMaterialChecker::~FScopedMaterialChecker

Source/Editor/MaterialEditor/Private/MaterialEditor.cpp, строка 8915 · function

```
FMaterialEditor::FScopedMaterialChecker::~FScopedMaterialChecker()
```

Границы Ctags · строки 8915–8923

```
8917 Если (Editor->Material->GetEditorOnlyData()->ExpressionCollection.Expressions.Remove(nullptr) > 0)
8919   Вызывает UE_LOGF(LogMaterialEditor, Warning, "Material Editor internal error after operation '%s': null expressions found in material '%ls' expressions list.", DebugEditName, *Editor->Material->GetName())
```

<a id="sym-1057800"></a>

## FMatExpressionPreview::FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 60 · prototype

```
FMatExpressionPreview::FMatExpressionPreview()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057516)

<a id="sym-1057801"></a>

## FMatExpressionPreview::FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 61 · prototype

```
FMatExpressionPreview::FMatExpressionPreview(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057517)

<a id="sym-1057802"></a>

## FMatExpressionPreview::~FMatExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 63 · prototype

```
FMatExpressionPreview::~FMatExpressionPreview()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057518)

<a id="sym-1057803"></a>

## FMatExpressionPreview::PrepareDestroy_GameThread

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 65 · function

```
bool FMatExpressionPreview::PrepareDestroy_GameThread()
```

AST · строки 65–69

```
67 Вызывает FMaterial::PrepareDestroy_GameThread()
68 Возвращает true
```

<a id="sym-1057804"></a>

## FMatExpressionPreview::PrepareDestroy_RenderThread

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 71 · function

```
void FMatExpressionPreview::PrepareDestroy_RenderThread()
```

AST · строки 71–75

```
73 Вызывает FMaterial::PrepareDestroy_RenderThread()
74 Вызывает ReleaseResource()
```

<a id="sym-1057805"></a>

## FMatExpressionPreview::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 77 · prototype

```
void FMatExpressionPreview::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057519)

<a id="sym-1057806"></a>

## FMatExpressionPreview::ShouldCache

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 88 · prototype

```
bool FMatExpressionPreview::ShouldCache(const FShaderType * ShaderType,const FVertexFactoryType * VertexFactoryType) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057520)

Комментарий исходника

```
Should the shader for this material with the given platform, shader type and vertex 
factory type combination be compiled

@param ShaderType	Which shader is being compiled
@param VertexFactory	Which vertex factory is being compiled (can be NULL)

@return true if the shader should be compiled
```

<a id="sym-1057807"></a>

## FMatExpressionPreview::GetMaterialNoFallback

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 92 · function

```
const FMaterial * FMatExpressionPreview::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 92–99

```
94 Если (GetRenderingThreadShaderMap())
96   Возвращает this
98 Возвращает nullptr
```

<a id="sym-1057808"></a>

## FMatExpressionPreview::GetFallback

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 101 · function

```
const FMaterialRenderProxy * FMatExpressionPreview::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 101–104

```
103 Возвращает UMaterial::GetDefaultMaterial(MD_Surface)->GetRenderProxy()
```

<a id="sym-1057809"></a>

## FMatExpressionPreview::GetParameterValue

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 106 · function

```
bool FMatExpressionPreview::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 106–113

```
108 Если (Expression.IsValid() && Expression->Material)
110   Возвращает Expression->Material->GetRenderProxy()->GetParameterValue(Type, ParameterInfo, OutValue, Context)
112 Возвращает false
```

<a id="sym-1057810"></a>

## FMatExpressionPreview::CompilePropertyAndSetMaterialProperty

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 117 · prototype

```
int32 FMatExpressionPreview::CompilePropertyAndSetMaterialProperty(EMaterialProperty Property,FMaterialCompiler * Compiler,EShaderFrequency OverrideShaderFrequency,bool bUsePreviousFrameTime) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057521)

Комментарий исходника

```
Entry point for compiling a specific material property.  This must call SetMaterialProperty.
```

<a id="sym-1057811"></a>

## FMatExpressionPreview::GetMaterialGraphNodePreviewExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 119 · function

```
UMaterialExpression * FMatExpressionPreview::GetMaterialGraphNodePreviewExpression() const
```

Возвращает результат Expression.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает Expression.Get()
```

<a id="sym-1057812"></a>

## FMatExpressionPreview::GetMaterialDomain

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 121 · function

```
EMaterialDomain FMatExpressionPreview::GetMaterialDomain() const
```

AST · строки 121–121

```
121 Возвращает MD_Surface
```

<a id="sym-1057813"></a>

## FMatExpressionPreview::GetMaterialUsageDescription

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 122 · function

```
FString FMatExpressionPreview::GetMaterialUsageDescription() const
```

AST · строки 122–122

```
122 Возвращает FString::Printf(TEXT("FMatExpressionPreview %s"), Expression.IsValid() ? *Expression->GetName() : TEXT("NULL"))
```

<a id="sym-1057814"></a>

## FMatExpressionPreview::IsPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 123 · function

```
bool FMatExpressionPreview::IsPreview() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-1057815"></a>

## FMatExpressionPreview::IsTwoSided

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 124 · function

```
bool FMatExpressionPreview::IsTwoSided() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1057816"></a>

## FMatExpressionPreview::IsThinSurface

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 125 · function

```
bool FMatExpressionPreview::IsThinSurface() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–125

```
125 Возвращает false
```

<a id="sym-1057817"></a>

## FMatExpressionPreview::IsDitheredLODTransition

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 126 · function

```
bool FMatExpressionPreview::IsDitheredLODTransition() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 126–126

```
126 Возвращает false
```

<a id="sym-1057818"></a>

## FMatExpressionPreview::IsLightFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 127 · function

```
bool FMatExpressionPreview::IsLightFunction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-1057819"></a>

## FMatExpressionPreview::IsDeferredDecal

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 128 · function

```
bool FMatExpressionPreview::IsDeferredDecal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1057820"></a>

## FMatExpressionPreview::IsUIMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 129 · function

```
bool FMatExpressionPreview::IsUIMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 129–129

```
129 Возвращает false
```

<a id="sym-1057821"></a>

## FMatExpressionPreview::IsPostProcessMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 130 · function

```
bool FMatExpressionPreview::IsPostProcessMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–130

```
130 Возвращает false
```

<a id="sym-1057822"></a>

## FMatExpressionPreview::IsVolumetricPrimitive

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 131 · function

```
bool FMatExpressionPreview::IsVolumetricPrimitive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1057823"></a>

## FMatExpressionPreview::IsSpecialEngineMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 132 · function

```
bool FMatExpressionPreview::IsSpecialEngineMaterial() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 132–132

```
132 Возвращает false
```

<a id="sym-1057824"></a>

## FMatExpressionPreview::IsWireframe

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 133 · function

```
bool FMatExpressionPreview::IsWireframe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1057825"></a>

## FMatExpressionPreview::IsMasked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 134 · function

```
bool FMatExpressionPreview::IsMasked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-1057826"></a>

## FMatExpressionPreview::GetBlendMode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 135 · function

```
enum:EBlendMode FMatExpressionPreview::GetBlendMode() const
```

AST · строки 135–135

```
135 Возвращает BLEND_Translucent
```

<a id="sym-1057827"></a>

## FMatExpressionPreview::GetRootNodeOverridesDefaultRefraction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 136 · function

```
bool FMatExpressionPreview::GetRootNodeOverridesDefaultRefraction() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 136–136

```
136 Возвращает false
```

<a id="sym-1057828"></a>

## FMatExpressionPreview::GetShadingModels

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 137 · function

```
FMaterialShadingModelField FMatExpressionPreview::GetShadingModels() const
```

AST · строки 137–137

```
137 Возвращает MSM_Unlit
```

<a id="sym-1057829"></a>

## FMatExpressionPreview::IsShadingModelFromMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 138 · function

```
bool FMatExpressionPreview::IsShadingModelFromMaterialExpression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1057830"></a>

## FMatExpressionPreview::GetOpacityMaskClipValue

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 139 · function

```
float FMatExpressionPreview::GetOpacityMaskClipValue() const
```

AST · строки 139–139

```
139 Возвращает 0.5f
```

<a id="sym-1057831"></a>

## FMatExpressionPreview::GetCastDynamicShadowAsMasked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 140 · function

```
bool FMatExpressionPreview::GetCastDynamicShadowAsMasked() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-1057832"></a>

## FMatExpressionPreview::GetFriendlyName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 141 · function

```
FString FMatExpressionPreview::GetFriendlyName() const
```

AST · строки 141–141

```
141 Возвращает FString::Printf(TEXT("FMatExpressionPreview %s"), Expression.IsValid() ? *Expression->GetName() : TEXT("NULL"))
```

<a id="sym-1057833"></a>

## FMatExpressionPreview::IsPersistent

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 145 · function

```
bool FMatExpressionPreview::IsPersistent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-1057834"></a>

## FMatExpressionPreview::GetMaterialId

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 146 · function

```
FGuid FMatExpressionPreview::GetMaterialId() const
```

AST · строки 146–146

```
146 Возвращает Id
```

<a id="sym-1057835"></a>

## FMatExpressionPreview::GetExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 147 · function

```
const UMaterialExpression * FMatExpressionPreview::GetExpression() const
```

Возвращает результат Expression.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Expression.Get()
```

<a id="sym-1057836"></a>

## FMatExpressionPreview::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 153 · prototype

```
UMaterialInterface * FMatExpressionPreview::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057522)

Комментарий исходника

```
This material interface is solely needed for the translator to be able to parse the graph for the Substrate tree.
```

<a id="sym-1057837"></a>

## FMatExpressionPreview::NotifyCompilationFinished

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 155 · prototype

```
void FMatExpressionPreview::NotifyCompilationFinished()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057523)

<a id="sym-1057838"></a>

## FMatExpressionPreview::IsUsingNewHLSLGenerator

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 156 · prototype

```
bool FMatExpressionPreview::IsUsingNewHLSLGenerator() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057524)

<a id="sym-1057839"></a>

## operator <<

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 158 · function

```
FArchive & operator <<(FArchive & Ar,FMatExpressionPreview & V)
```

Границы Ctags · строки 158–161

```
160 Возвращает Ar << V.Expression
```

<a id="sym-1057840"></a>

## FMatExpressionPreview::GatherExpressionsForCustomInterpolators

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 163 · function

```
void FMatExpressionPreview::GatherExpressionsForCustomInterpolators(TArray<UMaterialExpression * > & OutExpressions) const
```

AST · строки 163–169

```
165 Если (Expression.IsValid() && Expression->Material)
167   Вызывает Expression->Material->GetAllExpressionsForCustomInterpolators(OutExpressions)
```

<a id="sym-1057841"></a>

## FMatExpressionPreview::CheckInValidStateForCompilation

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 175 · prototype

```
bool FMatExpressionPreview::CheckInValidStateForCompilation(class FMaterialCompiler * Compiler) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057525)

Комментарий исходника

```
Checks that no pre-compilation errors have been detected and if so it reports them using specified compiler.
@return whether no errors occurred.
```

<a id="sym-1057842"></a>

## FMatExpressionPreview::GetCompiledPreviewNumChannels

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 179 · function

```
int32 FMatExpressionPreview::GetCompiledPreviewNumChannels() const
```

AST · строки 179–179

```
179 Возвращает CompiledPreviewNumChannels
```

<a id="sym-1057843"></a>

## operator ==

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 195 · function

```
bool operator ==(const FMaterialExpression & A,const FMaterialExpression & B)
```

Результат определяет оператор == для левого операнда A.MaterialClass и правого операнда B.MaterialClass.

AST · строки 195–198

```
197 Возвращает A.MaterialClass == B.MaterialClass
```

<a id="sym-1057844"></a>

## FMaterialInfo::FMaterialInfo

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 214 · function

```
FMaterialInfo::FMaterialInfo(const FString & InText,const FLinearColor & InColor)
```

AST · строки 214–217

```
215 Инициализирует — : Text(InText) , Color(InColor)
217 Пустое тело функции.
```

<a id="sym-1057845"></a>

## FMaterialEditor::RegisterToolbarTab

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 227 · prototype

```
void FMaterialEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057526)

Комментарий исходника

```
@todo This is a hack for now until we reconcile the default toolbar with application modes
```

<a id="sym-1057846"></a>

## FMaterialEditor::RegisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 228 · prototype

```
void FMaterialEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057527)

<a id="sym-1057847"></a>

## FMaterialEditor::UnregisterTabSpawners

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 229 · prototype

```
void FMaterialEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057528)

<a id="sym-1057848"></a>

## FMaterialEditor::InitEditorForMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 232 · prototype

```
void FMaterialEditor::InitEditorForMaterial(UMaterial * InMaterial)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057529)

Комментарий исходника

```
Initializes the editor to use a material. Should be the first thing called.
```

<a id="sym-1057849"></a>

## FMaterialEditor::InitEditorForMaterialFunction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 235 · prototype

```
void FMaterialEditor::InitEditorForMaterialFunction(UMaterialFunction * InMaterialFunction)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057530)

Комментарий исходника

```
Initializes the editor to use a material function. Should be the first thing called.
```

<a id="sym-1057850"></a>

## FMaterialEditor::InitMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 244 · prototype

```
void FMaterialEditor::InitMaterialEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057531)

Комментарий исходника

```
Edits the specified material object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectToEdit			The material or material function to edit
```

<a id="sym-1057851"></a>

## FMaterialEditor::FMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 247 · prototype

```
FMaterialEditor::FMaterialEditor()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057534)

Комментарий исходника

```
Constructor
```

<a id="sym-1057852"></a>

## FMaterialEditor::~FMaterialEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 249 · prototype

```
FMaterialEditor::~FMaterialEditor()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057535)

<a id="sym-1057853"></a>

## FMaterialEditor::AddReferencedObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 252 · prototype

```
void FMaterialEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057608)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-1057854"></a>

## FMaterialEditor::GetReferencerName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 253 · function

```
FString FMaterialEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMaterialEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает TEXT("FMaterialEditor")
```

<a id="sym-1057855"></a>

## FMaterialEditor::GetToolkitFName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 259 · prototype

```
FName FMaterialEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057560)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-1057856"></a>

## FMaterialEditor::GetBaseToolkitName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 260 · prototype

```
FText FMaterialEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057561)

<a id="sym-1057857"></a>

## FMaterialEditor::GetToolkitName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 261 · prototype

```
FText FMaterialEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057562)

<a id="sym-1057858"></a>

## FMaterialEditor::GetToolkitToolTipText

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 262 · prototype

```
FText FMaterialEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057563)

<a id="sym-1057859"></a>

## FMaterialEditor::GetWorldCentricTabPrefix

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 263 · prototype

```
FString FMaterialEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057564)

<a id="sym-1057860"></a>

## FMaterialEditor::InitToolMenuContext

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 264 · prototype

```
void FMaterialEditor::InitToolMenuContext(struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057570)

<a id="sym-1057861"></a>

## FMaterialEditor::GetDocumentationLink

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 268 · function

```
FString FMaterialEditor::GetDocumentationLink() const
```

AST · строки 268–271

```
270 Возвращает FString(TEXT("Engine/Rendering/Materials"))
```

<a id="sym-1057862"></a>

## FMaterialEditor::GetWorldCentricTabColorScale

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 274 · prototype

```
FLinearColor FMaterialEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057565)

Комментарий исходника

```
@return Returns the color and opacity to use for the color that appears behind the tab text for this toolkit's tab in world-centric mode.
```

<a id="sym-1057863"></a>

## FMaterialEditor::GetMaterialInterface

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 277 · prototype

```
UMaterialInterface * FMaterialEditor::GetMaterialInterface() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057582)

Комментарий исходника

```
The material instance applied to the preview mesh.
```

<a id="sym-1057864"></a>

## FMaterialEditor::DrawMessages

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 282 · prototype

```
void FMaterialEditor::DrawMessages(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057591)

Комментарий исходника

```
Draws messages on the specified viewport and canvas.
```

<a id="sym-1057865"></a>

## FMaterialEditor::RecenterEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 287 · prototype

```
void FMaterialEditor::RecenterEditor()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057592)

Комментарий исходника

```
Recenter the editor to either the material inputs or the first material function output
```

<a id="sym-1057866"></a>

## FMaterialEditor::SetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 290 · prototype

```
bool FMaterialEditor::SetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057593)

Комментарий исходника

```
Passes instructions to the preview viewport
```

<a id="sym-1057867"></a>

## FMaterialEditor::SetPreviewAssetByName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 291 · prototype

```
bool FMaterialEditor::SetPreviewAssetByName(const TCHAR * InAssetName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057594)

<a id="sym-1057868"></a>

## FMaterialEditor::SetPreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 292 · prototype

```
void FMaterialEditor::SetPreviewMaterial(UMaterialInterface * InMaterialInterface)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057595)

<a id="sym-1057869"></a>

## FMaterialEditor::RefreshPreviewViewport

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 297 · prototype

```
void FMaterialEditor::RefreshPreviewViewport()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057596)

Комментарий исходника

```
Refreshes the viewport containing the preview mesh.
```

<a id="sym-1057870"></a>

## FMaterialEditor::UpdatePreviewCustomPrimitiveData

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 300 · prototype

```
void FMaterialEditor::UpdatePreviewCustomPrimitiveData()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057597)

Комментарий исходника

```
Pushes the currently set custom primitive data to the preview mesh component.
```

<a id="sym-1057871"></a>

## FMaterialEditor::RegenerateCodeView

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 303 · prototype

```
void FMaterialEditor::RegenerateCodeView(bool bForce=false)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057600)

Комментарий исходника

```
Regenerates the code view widget with new text
```

<a id="sym-1057872"></a>

## FMaterialEditor::UpdatePreviewMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 308 · prototype

```
void FMaterialEditor::UpdatePreviewMaterial(bool bForce=false)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057601)

Комментарий исходника

```
Recompiles the material used in the preview window.
```

<a id="sym-1057873"></a>

## FMaterialEditor::UpdateOriginalMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 314 · prototype

```
bool FMaterialEditor::UpdateOriginalMaterial()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057602)

Комментарий исходника

```
Updates the original material with the changes made in the editor
@return true if the update was successful.  False if update was canceled (eg attempted to update Default Material with errors, which would cause a crash).
```

<a id="sym-1057874"></a>

## FMaterialEditor::UpdateMaterialInfoLog

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 319 · prototype

```
void FMaterialEditor::UpdateMaterialInfoLog()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057604)

Комментарий исходника

```
Updates list of Material Info used to show stats
```

<a id="sym-1057875"></a>

## FMaterialEditor::UpdateMaterialPlatformStats

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 320 · prototype

```
void FMaterialEditor::UpdateMaterialPlatformStats()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057605)

<a id="sym-1057876"></a>

## FMaterialEditor::UpdateGraphNodeStates

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 325 · prototype

```
void FMaterialEditor::UpdateGraphNodeStates()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057606)

Комментарий исходника

```
Updates flags on the Material Nodes to avoid expensive look up calls when rendering
```

<a id="sym-1057877"></a>

## FMaterialEditor::UpdateGraphNodeState

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 336 · prototype

```
bool FMaterialEditor::UpdateGraphNodeState(UEdGraph * Graph,const FMaterialResource * ErrorMaterialResource,TArray<UMaterialExpression * > & VisibleExpressions,bool bShowAllNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057607)

Комментарий исходника

```
Updates flags on the Material Nodes for a single graph and it's subgraphs.

@param	Graph					Material graph to update
@param	ErrorMaterialResource	Material Resource containing known errors to draw for graph
@param	VisibleExpressions		List of expressions that should be visible (As in not grayed out / disabled).
@param	bShowAllNodes           True implies all nodes should be visible.
@return	True if we updated the error state of this material during graph update.
```

<a id="sym-1057878"></a>

## FMaterialEditor::GetDetailView

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 339 · function

```
TSharedRef<class IDetailsView> FMaterialEditor::GetDetailView() const
```

Возвращает результат MaterialDetailsView.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–339

```
339 Возвращает MaterialDetailsView.ToSharedRef()
```

<a id="sym-1057879"></a>

## FMaterialEditor::UpdateDetailView

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 341 · prototype

```
void FMaterialEditor::UpdateDetailView()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057785)

<a id="sym-1057880"></a>

## FMaterialEditor::Tick

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 344 · prototype

```
void FMaterialEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057566)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-1057881"></a>

## FMaterialEditor::GetTickableTickType

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 346 · function

```
ETickableTickType FMaterialEditor::GetTickableTickType() const
```

AST · строки 346–349

```
348 Возвращает ETickableTickType::Always
```

<a id="sym-1057882"></a>

## FMaterialEditor::IsTickableWhenPaused

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 351 · function

```
bool FMaterialEditor::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 351–354

```
353 Возвращает true
```

<a id="sym-1057883"></a>

## FMaterialEditor::IsTickableInEditor

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 356 · function

```
bool FMaterialEditor::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 356–359

```
358 Возвращает true
```

<a id="sym-1057884"></a>

## FMaterialEditor::GetStatId

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 361 · prototype

```
TStatId FMaterialEditor::GetStatId() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057567)

<a id="sym-1057885"></a>

## FMaterialEditor::UpdateThumbnailInfoPreviewMesh

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 364 · prototype

```
void FMaterialEditor::UpdateThumbnailInfoPreviewMesh(UMaterialInterface * MatInterface)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057568)

Комментарий исходника

```
Pushes the PreviewMesh assigned the the material instance to the thumbnail info
```

<a id="sym-1057886"></a>

## FMaterialEditor::SetPreviewExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 367 · prototype

```
void FMaterialEditor::SetPreviewExpression(UMaterialExpression * NewPreviewExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057696)

Комментарий исходника

```
Sets the expression to be previewed.
```

<a id="sym-1057887"></a>

## FMaterialEditor::JumpToNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 370 · prototype

```
void FMaterialEditor::JumpToNode(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057697)

Комментарий исходника

```
Pan the view to center on a particular node
```

<a id="sym-1057888"></a>

## FMaterialEditor::OnGraphEditorFocused

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 373 · prototype

```
void FMaterialEditor::OnGraphEditorFocused(const TSharedRef<class SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057660)

Комментарий исходника

```
Called when graph editor focus is changed
```

<a id="sym-1057889"></a>

## FMaterialEditor::OnGraphEditorBackgrounded

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 376 · prototype

```
void FMaterialEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057661)

Комментарий исходника

```
Called when the graph editor tab is backgrounded
```

<a id="sym-1057890"></a>

## FMaterialEditor::FindOpenTabsContainingDocument

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 379 · prototype

```
bool FMaterialEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057698)

Комментарий исходника

```
Finds any open tabs containing the specified document and adds them to the specified array; returns true if at least one is found
```

<a id="sym-1057891"></a>

## FMaterialEditor::OpenDocument

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 382 · prototype

```
TSharedPtr<SDockTab> FMaterialEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057699)

Комментарий исходника

```
Open workflow document tab
```

<a id="sym-1057892"></a>

## FMaterialEditor::CloseDocumentTab

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 385 · prototype

```
void FMaterialEditor::CloseDocumentTab(const UObject * DocumentID)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057700)

Комментарий исходника

```
Close workflow document tab
```

<a id="sym-1057893"></a>

## FMaterialEditor::CreateNewMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 388 · prototype

```
UMaterialExpression * FMaterialEditor::CreateNewMaterialExpression(UClass * NewExpressionClass,const FVector2D & NodePos,bool bAutoSelect,bool bAutoAssignResource,const class UEdGraph * Graph=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057701)

Комментарий исходника

```
IMaterial Editor Interface
```

<a id="sym-1057894"></a>

## FMaterialEditor::CreateNewMaterialExpressionComposite

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 389 · prototype

```
UMaterialExpressionComposite * FMaterialEditor::CreateNewMaterialExpressionComposite(const FVector2D & NodePos,const class UEdGraph * Graph=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057702)

<a id="sym-1057895"></a>

## FMaterialEditor::CreateNewMaterialExpressionComment

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 390 · prototype

```
UMaterialExpressionComment * FMaterialEditor::CreateNewMaterialExpressionComment(const FVector2D & NodePos,const class UEdGraph * Graph=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057703)

<a id="sym-1057896"></a>

## FMaterialEditor::ForceRefreshExpressionPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 391 · prototype

```
void FMaterialEditor::ForceRefreshExpressionPreviews()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057704)

<a id="sym-1057897"></a>

## FMaterialEditor::AddToSelection

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 392 · prototype

```
void FMaterialEditor::AddToSelection(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057705)

<a id="sym-1057898"></a>

## FMaterialEditor::JumpToExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 393 · prototype

```
void FMaterialEditor::JumpToExpression(UMaterialExpression * Expression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057706)

<a id="sym-1057899"></a>

## FMaterialEditor::DeleteSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 394 · prototype

```
void FMaterialEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057711)

<a id="sym-1057900"></a>

## FMaterialEditor::GetOriginalObjectName

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 395 · prototype

```
FText FMaterialEditor::GetOriginalObjectName() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057731)

<a id="sym-1057901"></a>

## FMaterialEditor::MakeAssetReferenceFilter

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 396 · prototype

```
TSharedPtr<IAssetReferenceFilter> FMaterialEditor::MakeAssetReferenceFilter() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057732)

<a id="sym-1057902"></a>

## FMaterialEditor::UpdateMaterialAfterGraphChange

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 397 · prototype

```
void FMaterialEditor::UpdateMaterialAfterGraphChange()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057737)

<a id="sym-1057903"></a>

## FMaterialEditor::MarkMaterialDirty

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 398 · prototype

```
void FMaterialEditor::MarkMaterialDirty()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057738)

<a id="sym-1057904"></a>

## FMaterialEditor::JumpToHyperlink

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 399 · prototype

```
void FMaterialEditor::JumpToHyperlink(const UObject * ObjectReference)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057739)

<a id="sym-1057905"></a>

## FMaterialEditor::CanPasteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 400 · prototype

```
bool FMaterialEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057726)

<a id="sym-1057906"></a>

## FMaterialEditor::PasteNodesHere

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 401 · prototype

```
void FMaterialEditor::PasteNodesHere(const FVector2D & Location,const class UEdGraph * Graph=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057724)

<a id="sym-1057907"></a>

## FMaterialEditor::GetNumberOfSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 402 · prototype

```
int32 FMaterialEditor::GetNumberOfSelectedNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057741)

<a id="sym-1057908"></a>

## FMaterialEditor::GetSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 403 · prototype

```
TSet<UObject * > FMaterialEditor::GetSelectedNodes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1057909"></a>

## FMaterialEditor::GetBoundsForNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 404 · prototype

```
void FMaterialEditor::GetBoundsForNode(const UEdGraphNode * InNode,class FSlateRect & OutRect,float InPadding) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057743)

<a id="sym-1057910"></a>

## FMaterialEditor::GetExpressionPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 405 · prototype

```
FMatExpressionPreview * FMaterialEditor::GetExpressionPreview(UMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057744)

<a id="sym-1057911"></a>

## FMaterialEditor::DeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 406 · prototype

```
void FMaterialEditor::DeleteNodes(const TArray<class UEdGraphNode * > & NodesToDelete)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057713)

<a id="sym-1057912"></a>

## FMaterialEditor::GenerateInheritanceMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 407 · prototype

```
void FMaterialEditor::GenerateInheritanceMenu(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057578)

<a id="sym-1057913"></a>

## FMaterialEditor::RefreshStatsMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 408 · prototype

```
void FMaterialEditor::RefreshStatsMaterials()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057579)

<a id="sym-1057914"></a>

## FMaterialEditor::DeleteSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 410 · prototype

```
void FMaterialEditor::DeleteSelectedNodes(bool bShowConfirmation)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057712)

<a id="sym-1057915"></a>

## FMaterialEditor::DeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 411 · prototype

```
void FMaterialEditor::DeleteNodes(const TArray<class UEdGraphNode * > & NodesToDelete,bool bShowConfirmation)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057714)

<a id="sym-1057916"></a>

## FMaterialEditor::CopyNodesToBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 412 · prototype

```
FString FMaterialEditor::CopyNodesToBuffer(const FGraphPanelSelectionSet & Nodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057719)

<a id="sym-1057917"></a>

## FMaterialEditor::CopyNodesToBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 413 · prototype

```
FString FMaterialEditor::CopyNodesToBuffer(const TSet<UEdGraphNode * > & Nodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057720)

<a id="sym-1057918"></a>

## FMaterialEditor::PasteNodesHereFromBuffer

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 414 · prototype

```
void FMaterialEditor::PasteNodesHereFromBuffer(const FVector2D & Location,const class UEdGraph * Graph,const FString & TextToImport,TMap<FGuid,FGuid> * OutOldToNewGuids)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057725)

<a id="sym-1057919"></a>

## FMaterialEditor::UpdateStatsMaterials

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 415 · prototype

```
void FMaterialEditor::UpdateStatsMaterials()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057793)

<a id="sym-1057920"></a>

## FMaterialEditor::GetMenuExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 418 · function

```
TSharedPtr<FExtensibilityManager> FMaterialEditor::GetMenuExtensibilityManager()
```

AST · строки 418–418

```
418 Возвращает MenuExtensibilityManager
```

<a id="sym-1057921"></a>

## FMaterialEditor::GetToolBarExtensibilityManager

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 419 · function

```
TSharedPtr<FExtensibilityManager> FMaterialEditor::GetToolBarExtensibilityManager()
```

AST · строки 419–419

```
419 Возвращает ToolBarExtensibilityManager
```

<a id="sym-1057922"></a>

## FMaterialEditor::IsShowingBuiltinStats

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 421 · function

```
bool FMaterialEditor::IsShowingBuiltinStats()
```

AST · строки 421–424

```
423 Возвращает bShowBuiltinStats
```

<a id="sym-1057923"></a>

## FMaterialEditor::NotifyExternalMaterialChange

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 427 · prototype

```
void FMaterialEditor::NotifyExternalMaterialChange()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057794)

Комментарий исходника

```
call this to notify the editor that the edited material changed from outside
```

<a id="sym-1057924"></a>

## FMaterialEditor::FocusDetailsPanel

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 430 · prototype

```
void FMaterialEditor::FocusDetailsPanel()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057796)

Комментарий исходника

```
Called to bring focus to the details panel
```

<a id="sym-1057925"></a>

## FMaterialEditor::RebuildInheritanceList

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 433 · prototype

```
void FMaterialEditor::RebuildInheritanceList()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057797)

Комментарий исходника

```
Rebuilds the inheritance list for this material.
```

<a id="sym-1057926"></a>

## FMaterialEditor::AddInheritanceMenuEntry

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 436 · prototype

```
void FMaterialEditor::AddInheritanceMenuEntry(FToolMenuSection & Section,const FAssetData & AssetData,bool bIsFunctionPreviewMaterial)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057577)

Комментарий исходника

```
Add entry to hierarchy menu
```

<a id="sym-1057927"></a>

## FMaterialEditor::AddGraphEditorPinActionsToContextMenu

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 438 · prototype

```
void FMaterialEditor::AddGraphEditorPinActionsToContextMenu(FToolMenuSection & InSection) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057588)

<a id="sym-1057928"></a>

## FMaterialEditor::MatchesContext

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 441 · prototype

```
bool FMaterialEditor::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057590)

Комментарий исходника

```
Overrides function in FEditorUndoClient. Called to see if the context of the current undo/redo operation is a match for the client.
```

<a id="sym-1057929"></a>

## FMaterialEditor::NotifyAllUserSceneTextureLoadOrUnload

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 447 · prototype

```
void FMaterialEditor::NotifyAllUserSceneTextureLoadOrUnload(UMaterialInterface * MaterialInterface)
```

Комментарий исходника

```
Notifies all other editors that the given material with a UserSceneTexture output was loaded or unloaded, so they can refresh their preview window
if needed.  Utility function shared between UMaterial and UMaterialInstance editors.
```

<a id="sym-1057930"></a>

## FMaterialEditor::SelectNamedRerouteUsages

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 451 · prototype

```
void FMaterialEditor::SelectNamedRerouteUsages(UMaterialExpressionNamedRerouteDeclaration * Declaration)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057643)

Комментарий исходника

```
Find all usages of the given Named Reroute Declaration and show them in the Find Results tab
```

<a id="sym-1057931"></a>

## FMaterialEditor::FScopedMaterialChecker::UE_NONCOPYABLE

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 505 · prototype

```
FMaterialEditor::FScopedMaterialChecker::UE_NONCOPYABLE(FScopedMaterialChecker)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1057932"></a>

## FMaterialEditor::FScopedMaterialChecker::FScopedMaterialChecker

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 513 · prototype

```
FMaterialEditor::FScopedMaterialChecker::FScopedMaterialChecker(FMaterialEditor * Editor,const char * DebugEditName)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057798)

<a id="sym-1057933"></a>

## FMaterialEditor::FScopedMaterialChecker::~FScopedMaterialChecker

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 514 · prototype

```
FMaterialEditor::FScopedMaterialChecker::~FScopedMaterialChecker()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057799)

<a id="sym-1057934"></a>

## FMaterialEditor::GetSaveableObjects

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 519 · prototype

```
void FMaterialEditor::GetSaveableObjects(TArray<UObject * > & OutObjects) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057584)

Комментарий исходника

```
~ FAssetEditorToolkit interface
```

<a id="sym-1057935"></a>

## FMaterialEditor::SaveAsset_Execute

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 520 · prototype

```
void FMaterialEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057585)

<a id="sym-1057936"></a>

## FMaterialEditor::SaveAssetAs_Execute

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 521 · prototype

```
void FMaterialEditor::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057586)

<a id="sym-1057937"></a>

## FMaterialEditor::OnRequestClose

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 522 · prototype

```
bool FMaterialEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057587)

<a id="sym-1057938"></a>

## FMaterialEditor::OnSelectedNodesChanged

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 526 · prototype

```
void FMaterialEditor::OnSelectedNodesChanged(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057786)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-1057939"></a>

## FMaterialEditor::OnNodeDoubleClicked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 533 · prototype

```
void FMaterialEditor::OnNodeDoubleClicked(class UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057787)

Комментарий исходника

```
Called when a node is double clicked

@param	Node	The Node that was clicked
```

<a id="sym-1057940"></a>

## FMaterialEditor::OnNodeTitleCommitted

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 542 · prototype

```
void FMaterialEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057790)

Комментарий исходника

```
Called when a node's title is committed for a rename

@param	NewText				New title text
@param	CommitInfo			How text was committed
@param	NodeBeingChanged	The node being changed
```

<a id="sym-1057941"></a>

## FMaterialEditor::OnVerifyNodeTextCommit

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 552 · prototype

```
bool FMaterialEditor::OnVerifyNodeTextCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057791)

Комментарий исходника

```
Verifies that the node text entered is valid for the node

@param	NewText			New node text
@param	NodeBeingChanged	The node being changed
@param	OutErrorMessage		Error message to display if text is invalid
@return	True if the text is valid, false otherwise
```

<a id="sym-1057942"></a>

## FMaterialEditor::OnSpawnGraphNodeByShortcut

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 563 · prototype

```
FReply FMaterialEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057792)

Комментарий исходника

```
Handles spawning a graph node in the current graph using the passed in chord

@param	InChord		Chord that was just performed
@param	InPosition	Current cursor position
@param	InGraph		Graph that chord was performed in

@return	FReply	Whether chord was handled
```

<a id="sym-1057943"></a>

## FMaterialEditor::ModifyMaterial

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 566 · prototype

```
void FMaterialEditor::ModifyMaterial()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057708)

Комментарий исходника

```
Calls Modify() on the Material and its editor only data, as well as MaterialFunction (and its editor only data) if present
```

<a id="sym-1057944"></a>

## FMaterialEditor::SelectAllNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 569 · prototype

```
void FMaterialEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057709)

Комментарий исходника

```
Select every node in the graph
```

<a id="sym-1057945"></a>

## FMaterialEditor::CanSelectAllNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 571 · prototype

```
bool FMaterialEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057710)

Комментарий исходника

```
Whether we can select every node
```

<a id="sym-1057946"></a>

## FMaterialEditor::CanDeleteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 574 · prototype

```
bool FMaterialEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057715)

Комментарий исходника

```
Whether we are able to delete the currently selected nodes
```

<a id="sym-1057947"></a>

## FMaterialEditor::DeleteSelectedDuplicatableNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 576 · prototype

```
void FMaterialEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057716)

Комментарий исходника

```
Delete only the currently selected nodes that can be duplicated
```

<a id="sym-1057948"></a>

## FMaterialEditor::DeleteNodesInternal

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 578 · prototype

```
void FMaterialEditor::DeleteNodesInternal(const TArray<class UEdGraphNode * > & NodesToDelete,bool & bHaveExpressionsToDelete,bool & bPreviewExpressionDeleted,bool bForceDeletion=false)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057717)

Комментарий исходника

```
Recursively deletes nodes if needed
```

<a id="sym-1057949"></a>

## FMaterialEditor::CopySelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 581 · prototype

```
void FMaterialEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057718)

Комментарий исходника

```
Copy the currently selected nodes
```

<a id="sym-1057950"></a>

## FMaterialEditor::CanCopyNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 583 · prototype

```
bool FMaterialEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057721)

Комментарий исходника

```
Whether we are able to copy the currently selected nodes
```

<a id="sym-1057951"></a>

## FMaterialEditor::PasteNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 586 · prototype

```
void FMaterialEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057722)

Комментарий исходника

```
Paste the contents of the clipboard
```

<a id="sym-1057952"></a>

## FMaterialEditor::PostPasteMaterialExpression

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 589 · prototype

```
void FMaterialEditor::PostPasteMaterialExpression(UMaterialExpression * NewExpression)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057723)

Комментарий исходника

```
Handle transient properties, and other things that can't be done in PostPasteNode
```

<a id="sym-1057953"></a>

## FMaterialEditor::CutSelectedNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 592 · prototype

```
void FMaterialEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057727)

Комментарий исходника

```
Cut the currently selected nodes
```

<a id="sym-1057954"></a>

## FMaterialEditor::CanCutNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 594 · prototype

```
bool FMaterialEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057728)

Комментарий исходника

```
Whether we are able to cut the currently selected nodes
```

<a id="sym-1057955"></a>

## FMaterialEditor::DuplicateNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 597 · prototype

```
void FMaterialEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057729)

Комментарий исходника

```
Duplicate the currently selected nodes
```

<a id="sym-1057956"></a>

## FMaterialEditor::CanDuplicateNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 599 · prototype

```
bool FMaterialEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057730)

Комментарий исходника

```
Whether we are able to duplicate the currently selected nodes
```

<a id="sym-1057957"></a>

## FMaterialEditor::UndoGraphAction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 602 · prototype

```
void FMaterialEditor::UndoGraphAction()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057745)

Комментарий исходника

```
Called to undo the last action
```

<a id="sym-1057958"></a>

## FMaterialEditor::RedoGraphAction

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 605 · prototype

```
void FMaterialEditor::RedoGraphAction()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057746)

Комментарий исходника

```
Called to redo the last undone action
```

<a id="sym-1057959"></a>

## FMaterialEditor::OnRenameNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 608 · prototype

```
void FMaterialEditor::OnRenameNode()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057788)

Комментарий исходника

```
On starting to rename node
```

<a id="sym-1057960"></a>

## FMaterialEditor::CanRenameNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 611 · prototype

```
bool FMaterialEditor::CanRenameNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057789)

Комментарий исходника

```
Check if node can be renamed
```

<a id="sym-1057961"></a>

## FMaterialEditor::OnCollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 614 · prototype

```
void FMaterialEditor::OnCollapseNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057747)

Комментарий исходника

```
Collapse node group
```

<a id="sym-1057962"></a>

## FMaterialEditor::CanCollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 616 · prototype

```
bool FMaterialEditor::CanCollapseNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057749)

Комментарий исходника

```
Check if nodes can be collapsed
```

<a id="sym-1057963"></a>

## FMaterialEditor::OnExpandNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 619 · prototype

```
void FMaterialEditor::OnExpandNodes()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057750)

Комментарий исходника

```
Expand node group
```

<a id="sym-1057964"></a>

## FMaterialEditor::CanExpandNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 621 · prototype

```
bool FMaterialEditor::CanExpandNodes() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057751)

Комментарий исходника

```
Check if node can be expanded
```

<a id="sym-1057965"></a>

## FMaterialEditor::OnOpenSelectedNodesInNewTab

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 624 · prototype

```
void FMaterialEditor::OnOpenSelectedNodesInNewTab()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057752)

Комментарий исходника

```
Opens collapsed nodes in a new tab
```

<a id="sym-1057966"></a>

## FMaterialEditor::CanOpenSelectedNodesInNewTab

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 626 · prototype

```
bool FMaterialEditor::CanOpenSelectedNodesInNewTab() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057753)

Комментарий исходника

```
Check if selected nodes can be opened in a new tab
```

<a id="sym-1057967"></a>

## FMaterialEditor::OnAlignTop

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 628 · prototype

```
void FMaterialEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057754)

<a id="sym-1057968"></a>

## FMaterialEditor::OnAlignMiddle

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 629 · prototype

```
void FMaterialEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057755)

<a id="sym-1057969"></a>

## FMaterialEditor::OnAlignBottom

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 630 · prototype

```
void FMaterialEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057756)

<a id="sym-1057970"></a>

## FMaterialEditor::OnAlignLeft

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 631 · prototype

```
void FMaterialEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057757)

<a id="sym-1057971"></a>

## FMaterialEditor::OnAlignCenter

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 632 · prototype

```
void FMaterialEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057758)

<a id="sym-1057972"></a>

## FMaterialEditor::OnAlignRight

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 633 · prototype

```
void FMaterialEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057759)

<a id="sym-1057973"></a>

## FMaterialEditor::OnStraightenConnections

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 635 · prototype

```
void FMaterialEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057760)

<a id="sym-1057974"></a>

## FMaterialEditor::OnDistributeNodesH

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 637 · prototype

```
void FMaterialEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057761)

<a id="sym-1057975"></a>

## FMaterialEditor::OnDistributeNodesV

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 638 · prototype

```
void FMaterialEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057762)

<a id="sym-1057976"></a>

## FMaterialEditor::OnMessageLogLinkActivated

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 641 · prototype

```
void FMaterialEditor::OnMessageLogLinkActivated(const class TSharedRef<IMessageToken> & Token)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057603)

<a id="sym-1057977"></a>

## FMaterialEditor::ExtendToolbar

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 644 · prototype

```
void FMaterialEditor::ExtendToolbar()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057569)

Комментарий исходника

```
Builds the toolbar widget for the material editor
```

<a id="sym-1057978"></a>

## FMaterialEditor::RegisterToolBar

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 645 · prototype

```
void FMaterialEditor::RegisterToolBar()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057571)

<a id="sym-1057979"></a>

## FMaterialEditor::FillToolbar

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 648 · prototype

```
void FMaterialEditor::FillToolbar(FToolBarBuilder & ToolbarBuilder)
```

Комментарий исходника

```
Creates the toolbar buttons. Bound by ExtendToolbar
```

<a id="sym-1057980"></a>

## FMaterialEditor::GeneratePreviewMenuContent

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 650 · prototype

```
void FMaterialEditor::GeneratePreviewMenuContent(class UToolMenu * Menu)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057580)

<a id="sym-1057981"></a>

## FMaterialEditor::ApproveSetPreviewAsset

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 653 · prototype

```
bool FMaterialEditor::ApproveSetPreviewAsset(UObject * InAsset)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057583)

Комментарий исходника

```
Allows editor to veto the setting of a preview asset
```

<a id="sym-1057982"></a>

## FMaterialEditor::CreateInternalWidgets

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 656 · prototype

```
void FMaterialEditor::CreateInternalWidgets()
```

Комментарий исходника

```
Creates all internal widgets for the tabs to point at
```

<a id="sym-1057983"></a>

## FMaterialEditor::UpdateAndGetMaterialExpressionGroups

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 659 · prototype

```
void FMaterialEditor::UpdateAndGetMaterialExpressionGroups(TArray<FString> * OutGroups)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057536)

Комментарий исходника

```
Updates and returns all groups for all material expressions
```

<a id="sym-1057984"></a>

## FMaterialEditor::UpdateMaterialExpressionGroups

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 662 · prototype

```
void FMaterialEditor::UpdateMaterialExpressionGroups()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057537)

Комментарий исходника

```
Updates all groups for all material expressions
```

<a id="sym-1057985"></a>

## FMaterialEditor::UpdatePreviewViewportsVisibility

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 665 · prototype

```
void FMaterialEditor::UpdatePreviewViewportsVisibility()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057538)

Комментарий исходника

```
Updates the 3D and UI preview viewport visibility based on material domain
```

<a id="sym-1057986"></a>

## FMaterialEditor::NotifyUserSceneTextureLoadOrUnload

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 668 · prototype

```
void FMaterialEditor::NotifyUserSceneTextureLoadOrUnload()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057539)

Комментарий исходника

```
Called to notify other material editors when a post process material with a UserSceneTexture output is loaded or unloaded, as the material may be used in their preview
```

<a id="sym-1057987"></a>

## FMaterialEditor::CollapseNodesIntoGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 688 · prototype

```
void FMaterialEditor::CollapseNodesIntoGraph(UEdGraphNode * InGatewayNode,UMaterialGraphNode * InEntryNode,UMaterialGraphNode * InResultNode,UEdGraph * InSourceGraph,UEdGraph * InDestinationGraph,TSet<UEdGraphNode * > & InCollapsableNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057541)

Комментарий исходника

```
Collapses a selection of nodes into a graph for composite.

@param InGatewayNode				The node replacing the selection of nodes
@param InEntryNode				The entry node in the graph
@param InResultNode				The result node in the graph
@param InSourceGraph				The graph the selection is from
@param InDestinationGraph		The destination graph to move the selected nodes to
@param InCollapsableNodes		The selection of nodes being collapsed
```

<a id="sym-1057988"></a>

## FMaterialEditor::CollapseNodes

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 691 · prototype

```
void FMaterialEditor::CollapseNodes(TSet<class UEdGraphNode * > & InCollapsableNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057542)

Комментарий исходника

```
Called when a selection of nodes are being collapsed into a sub-graph
```

<a id="sym-1057989"></a>

## FMaterialEditor::ExpandNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 700 · prototype

```
void FMaterialEditor::ExpandNode(UEdGraphNode * InNodeToExpand,UEdGraph * InSourceGraph,TSet<UEdGraphNode * > & OutExpandedNodes)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057543)

Комментарий исходника

```
Expands passed in node 

@param InNodeToExpand			The node containing the selection of nodes that ill be removed
@param InSourceGraph				The graph containing the original node, 
@param OutExpandedNodes			The nodes expanded into the source graph
```

<a id="sym-1057990"></a>

## FMaterialEditor::MoveNodesToAveragePos

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 709 · prototype

```
void FMaterialEditor::MoveNodesToAveragePos(TSet<UEdGraphNode * > & AverageNodes,FVector2D SourcePos,bool bExpandedNodesNeedUniqueGuid=false) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057544)

Комментарий исходника

```
Move the given set of nodes to an average spot near the Source position

@param AverageNodes					The nodes to move
@param SourcePos						The source position used to average the nodes around
@param bExpandedNodesNeedUniqueGuid	If true then a new Guid will be generated for each node in the set
```

<a id="sym-1057991"></a>

## FMaterialEditor::MoveNodesToGraph

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 722 · prototype

```
void FMaterialEditor::MoveNodesToGraph(TArray<UEdGraphNode * > & SourceNodes,UEdGraph * DestinationGraph,TSet<UEdGraphNode * > & OutExpandedNodes,UEdGraphNode ** OutEntry,UEdGraphNode ** OutResult,const bool bIsCollapsedGraph=false)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057545)

Комментарий исходника

```
Move every node from the source graph to the destination graph. Add Each node that is moved to the OutExpandedNodes set.
If the source graph is a function graph, keep track of the entry and result nodes in the given Out Parameters.

@param SourceNodes		Nodes to move
@param DestinationGraph	Graph to move nodes to
@param OutExpandedNodes	Set of each node that was moved from the source to destination graph
@param OutEntry			Pointer to the function entry node
@param OutResult			Pointer to the function result node
@param bIsCollapsedGraph	Whether or not the source graph is collapsed
```

<a id="sym-1057992"></a>

## FMaterialEditor::CollapseGatewayNode

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 735 · prototype

```
bool FMaterialEditor::CollapseGatewayNode(UEdGraphNode * InNode,UEdGraphNode * InEntryNode,UEdGraphNode * InResultNode,TSet<UEdGraphNode * > * OutExpandedNodes=nullptr)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057546)

Комментарий исходника

```
Makes connections into/or out of the gateway node, connect directly to the associated networks on the opposite side of the tunnel
When done, none of the pins on the gateway node will be connected to anything.
Requires both this gateway node and it's associated node to be in the same graph already (post-merging)

@param InGatewayNode			The function or tunnel node
@param InEntryNode			The entry node in the inner graph
@param InResultNode			The result node in the inner graph

@return						Returns TRUE if successful
```

<a id="sym-1057993"></a>

## FMaterialEditor::SetQualityPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 738 · prototype

```
void FMaterialEditor::SetQualityPreview(EMaterialQualityLevel::Type NewQuality)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057548)

Комментарий исходника

```
Helper functions for the quality level node display toggling
```

<a id="sym-1057994"></a>

## FMaterialEditor::IsQualityPreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 739 · prototype

```
bool FMaterialEditor::IsQualityPreviewChecked(EMaterialQualityLevel::Type TestQuality)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057549)

<a id="sym-1057995"></a>

## FMaterialEditor::GetQualityPreviewLevel

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 740 · prototype

```
EMaterialQualityLevel::Type FMaterialEditor::GetQualityPreviewLevel() const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057550)

<a id="sym-1057996"></a>

## FMaterialEditor::SetFeaturePreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 743 · prototype

```
void FMaterialEditor::SetFeaturePreview(ERHIFeatureLevel::Type NewFeatureLevel)
```

[Разбор связанной реализации](symbols-1058.md#sym-1057551)

Комментарий исходника

```
Helper functions for the feature level node display toggling
```

<a id="sym-1057997"></a>

## FMaterialEditor::IsFeaturePreviewChecked

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 744 · prototype

```
bool FMaterialEditor::IsFeaturePreviewChecked(ERHIFeatureLevel::Type TestFeatureLevel) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057552)

<a id="sym-1057998"></a>

## FMaterialEditor::IsFeaturePreviewAvailable

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 745 · prototype

```
bool FMaterialEditor::IsFeaturePreviewAvailable(ERHIFeatureLevel::Type TestFeatureLevel) const
```

[Разбор связанной реализации](symbols-1058.md#sym-1057553)

<a id="sym-1057999"></a>

## FMaterialEditor::UpdateSubstrateTopologyPreview

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 748 · prototype

```
void FMaterialEditor::UpdateSubstrateTopologyPreview()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057733)

Комментарий исходника

```
Update Substrate topology preview
```

<a id="sym-1058000"></a>

## FMaterialEditor::CreateDerivedMaterialInstancesPreviews

Source/Editor/MaterialEditor/Private/MaterialEditor.h, строка 751 · prototype

```
void FMaterialEditor::CreateDerivedMaterialInstancesPreviews()
```

[Разбор связанной реализации](symbols-1058.md#sym-1057734)

Комментарий исходника

```
Create array of derived material instances used in conjunction with preview material in material stats
```

