# Записи 1077001–1078000

[По модулям](README.md) · [Предыдущий том](symbols-1077.md) · [Следующий том](symbols-1079.md)

<a id="sym-1077001"></a>

## SCommand::GetPinnableCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 180 · function

```
TWeakPtr<const FUICommandList_Pinnable> SCommand::GetPinnableCommandList() const
```

AST · строки 180–183

```
182 Возвращает CommandListPinnable
```

<a id="sym-1077002"></a>

## SCommand::SetPinnableCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 185 · function

```
void SCommand::SetPinnableCommandList(const TSharedRef<const FUICommandList_Pinnable> & InUICommandList)
```

Выполняет присваивание CommandListPinnable из InUICommandList. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в CommandListPinnable значение InUICommandList
```

<a id="sym-1077003"></a>

## SCommand::GetCommandIdentifier

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 190 · function

```
FName SCommand::GetCommandIdentifier() const
```

AST · строки 190–193

```
192 Возвращает CommandInfo.IsValid() ? CommandInfo.Pin()->GetCommandName() : CustomWidgetIdentifier
```

<a id="sym-1077004"></a>

## SCommand::IsCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 195 · function

```
bool SCommand::IsCustomWidget() const
```

Возвращает результат CustomWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает CustomWidget.IsValid()
```

<a id="sym-1077005"></a>

## SCommand::OnMouseButtonDown

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 202 · function

```
FReply SCommand::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 202–247

```
204 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
206   Объявляет — const bool bInShouldCloseWindowAfterMenuSelection = true;
207   Объявляет — FMenuBuilder MenuBuilder(bInShouldCloseWindowAfterMenuSelection, nullptr);
209   Вызывает MenuBuilder.BeginSection("CommandOptions", LOCTEXT("CommandOptionsHeading", "Command Options"))
211   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RemoveCommand", "Remove: {0}"), GetCommandName()), LOCTEXT("RemoveCommandTooltip", "Remove this command from the list (Shift-click)"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SCommand::RemoveCommand)) )
218   Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("RemoveAllButThis", "Remove All But: {0}"), GetCommandName()), LOCTEXT("RemoveAllButThisTooltip", "Removes all commands apart from this one from the list."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SCommand::RemoveAllCommandsButThis)) )
225   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveAllCommands", "Remove All Commands"), LOCTEXT("RemoveAllCommandsTooltip", "Removes all commands from the list."), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SCommand::RemoveAllCommands)) )
232   Вызывает MenuBuilder.EndSection()
234   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
235   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, MenuBuilder.MakeWidget(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
243   Возвращает FReply::Handled()
246 Возвращает FReply::Unhandled()
```

<a id="sym-1077006"></a>

## SCommand::OnMouseButtonUp

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 249 · function

```
FReply SCommand::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 249–259

```
251 Если (HasMouseCapture() && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
254   Вызывает RemoveCommand()
255   Возвращает FReply::Handled().ReleaseMouseCapture()
258 Возвращает FReply::Unhandled()
```

<a id="sym-1077007"></a>

## SCommand::OnPreviewMouseButtonDown

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 261 · function

```
FReply SCommand::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 261–270

```
264 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && MouseEvent.IsShiftDown())
266   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
269 Возвращает FReply::Unhandled()
```

<a id="sym-1077008"></a>

## SCommand::RemoveCommand

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 273 · function

```
void SCommand::RemoveCommand()
```

AST · строки 273–276

```
275 Вызывает OnRequestRemove.ExecuteIfBound(SharedThis(this))
```

<a id="sym-1077009"></a>

## SCommand::RemoveAllCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 279 · function

```
void SCommand::RemoveAllCommands()
```

Передаёт управление OnRequestRemoveAll.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает OnRequestRemoveAll.ExecuteIfBound()
```

<a id="sym-1077010"></a>

## SCommand::RemoveAllCommandsButThis

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 285 · function

```
void SCommand::RemoveAllCommandsButThis()
```

AST · строки 285–288

```
287 Вызывает OnRequestRemoveAllButThis.ExecuteIfBound(SharedThis(this))
```

<a id="sym-1077011"></a>

## SCommand::GetCommandName

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 291 · function

```
FText SCommand::GetCommandName() const
```

AST · строки 291–294

```
293 Возвращает CommandInfo.IsValid() ? CommandInfo.Pin()->GetLabel() : CustomWidgetDisplayName.Get()
```

<a id="sym-1077012"></a>

## SPinnedCommandList::SPinnedCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 325 · function

```
SPinnedCommandList::SPinnedCommandList()
```

AST · строки 325–329

```
326 Инициализирует — : StyleSet(&FAppStyle::Get()) , StyleName(TEXT("PinnedCommandList"))
328 Пустое тело функции.
```

<a id="sym-1077013"></a>

## SPinnedCommandList::~SPinnedCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 331 · function

```
SPinnedCommandList::~SPinnedCommandList()
```

AST · строки 331–337

```
333 Если (UObjectInitialized())
335   Вызывает SaveSettings()
```

<a id="sym-1077014"></a>

## SPinnedCommandList::Construct

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 339 · function

```
void SPinnedCommandList::Construct(const FArguments & InArgs,const FName & InContextName)
```

AST · строки 339–351

```
341 Записывает в ContextName значение InContextName
342 Записывает в OnGetContextMenu значение InArgs._OnGetContextMenu
343 Записывает в OnCommandsChanged значение InArgs._OnCommandsChanged
345 Операция — ChildSlot [ SAssignNew(CommandBox, SWrapBox) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(0.0f, 0.0f)) ]
```

<a id="sym-1077015"></a>

## SPinnedCommandList::OnMouseButtonUp

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 353 · function

```
FReply SPinnedCommandList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 353–376

```
355 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
357   Если ( OnGetContextMenu.IsBound() )
359     Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
362     Объявляет — TSharedPtr<SWidget> MenuContent = OnGetContextMenu.Execute();
364     Если ( MenuContent.IsValid() )
366       Объявляет — FVector2D SummonLocation = MouseEvent.GetScreenSpacePosition();
367       Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
368       Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MenuContent.ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
371     Возвращает Reply
375 Возвращает FReply::Unhandled()
```

<a id="sym-1077016"></a>

## SPinnedCommandList::HasAnyCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 378 · function

```
bool SPinnedCommandList::HasAnyCommands() const
```

AST · строки 378–381

```
380 Возвращает Commands.Num() > 0
```

<a id="sym-1077017"></a>

## SPinnedCommandList::RemoveAllCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 383 · function

```
void SPinnedCommandList::RemoveAllCommands()
```

AST · строки 383–393

```
385 Если (HasAnyCommands())
387   Вызывает CommandBox->ClearChildren()
388   Вызывает Commands.Empty()
391   Вызывает OnCommandsChanged.ExecuteIfBound()
```

<a id="sym-1077018"></a>

## SPinnedCommandList::RemoveAllCommandsButThis

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 395 · function

```
void SPinnedCommandList::RemoveAllCommandsButThis(const TSharedRef<SCommand> & CommandToRemove)
```

AST · строки 395–411

```
397 Если (HasAnyCommands())
399   Цикл — for(int32 ChildIndex = Commands.Num() - 1; ChildIndex >= 0; --ChildIndex)
401     Если (Commands[ChildIndex] != CommandToRemove)
403       Вызывает CommandBox->RemoveSlot(Commands[ChildIndex])
404       Вызывает Commands.RemoveAt(ChildIndex)
409   Вызывает OnCommandsChanged.ExecuteIfBound()
```

<a id="sym-1077019"></a>

## SPinnedCommandList::SetStyle

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 413 · function

```
void SPinnedCommandList::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

AST · строки 413–417

```
415 Записывает в StyleSet значение InStyleSet
416 Записывает в StyleName значение InStyleName
```

<a id="sym-1077020"></a>

## SPinnedCommandList::SaveSettings

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 419 · function

```
void SPinnedCommandList::SaveSettings() const
```

AST · строки 419–460

```
421 Если (ContextName != NAME_None)
423   Объявляет — UPinnedCommandListSettings* Settings = GetMutableDefault<UPinnedCommandListSettings>();
425   Объявляет — FPinnedCommandListContext* FoundContext = Settings->Contexts.FindByPredicate([this](const FPinnedCommandListContext& Context) { return Context.Name == ContextName; });
430   Если (FoundContext == nullptr)
432     Записывает в FoundContext значение &Settings->Contexts[Settings->Contexts.AddDefaulted()]
433     Записывает в FoundContext->Name значение ContextName
436   Вызывает FoundContext->Commands.Reset()
438   Перебор — for (const TSharedRef<SCommand>& Command : Commands)
440     Объявляет — TWeakPtr<const FUICommandInfo> CommandInfo = Command->GetCommandInfo();
441     Если (CommandInfo.IsValid())
443       Объявляет — FPinnedCommandListCommand PersistedCommand;
444       Записывает в PersistedCommand.Name значение CommandInfo.Pin()->GetCommandName()
445       Записывает в PersistedCommand.Binding значение CommandInfo.Pin()->GetBindingContext()
446       Записывает в PersistedCommand.Type значение EPinnedCommandListType::Command
447       Вызывает FoundContext->Commands.Add(PersistedCommand)
449     Иначе
449       Если (Command->IsCustomWidget())
451         Объявляет — FPinnedCommandListCommand PersistedCommand;
452         Записывает в PersistedCommand.Name значение Command->GetCommandIdentifier()
453         Записывает в PersistedCommand.Type значение EPinnedCommandListType::CustomWidget
454         Вызывает FoundContext->Commands.Add(PersistedCommand)
458   Вызывает Settings->SaveConfig()
```

<a id="sym-1077021"></a>

## SPinnedCommandList::SaveSettings::__anonc27c248a0102

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 426 · function

```
SPinnedCommandList::SaveSettings::__anonc27c248a0102(const FPinnedCommandListContext& Context)
```

Лямбда AST · строки 426–428

```
425 Захват лямбды — [this]
427 Возвращает Context.Name == ContextName
```

<a id="sym-1077022"></a>

## SPinnedCommandList::LoadSettings

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 462 · function

```
void SPinnedCommandList::LoadSettings()
```

AST · строки 462–509

```
464 Если (ContextName != NAME_None)
466   Вызывает GetMutableDefault<UPinnedCommandListSettings>()->LoadConfig()
468   Объявляет — const UPinnedCommandListSettings* Settings = GetDefault<UPinnedCommandListSettings>();
470   Объявляет — const FPinnedCommandListContext* FoundContext = Settings->Contexts.FindByPredicate([this](const FPinnedCommandListContext& Context) { return Context.Name == ContextName; });
475   Если (FoundContext)
477     Перебор — for(const FPinnedCommandListCommand& Command : FoundContext->Commands)
479       Если (Command.Type == EPinnedCommandListType::Command)
481         Объявляет — TSharedPtr<FUICommandInfo> CommandInfo = FInputBindingManager::Get().FindCommandInContext(Command.Binding, Command.Name);
482         Если (CommandInfo.IsValid())
485           Перебор — for(TWeakPtr<const FUICommandList>& CommandList : BoundCommandLists)
487             Если (CommandList.IsValid() && CommandList.Pin()->IsActionMapped(CommandInfo))
489               Вызывает AddCommand_Internal(CommandInfo.ToSharedRef(), CommandList.Pin().ToSharedRef())
493           Перебор — for(TWeakPtr<const FUICommandList_Pinnable>& PinnableCommandList : BoundPinnableCommandLists)
495             Если (PinnableCommandList.IsValid() && PinnableCommandList.Pin()->IsActionMapped(CommandInfo))
497               Вызывает AddCommand_Internal(CommandInfo.ToSharedRef(), PinnableCommandList.Pin().ToSharedRef(), PinnableCommandList.Pin().ToSharedRef())
502       Иначе
502         Если (Command.Type == EPinnedCommandListType::CustomWidget)
504           Вызывает AddCustomWidget_Internal(Command.Name)
```

<a id="sym-1077023"></a>

## SPinnedCommandList::LoadSettings::__anonc27c248a0202

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 471 · function

```
SPinnedCommandList::LoadSettings::__anonc27c248a0202(const FPinnedCommandListContext& Context)
```

Лямбда AST · строки 471–473

```
470 Захват лямбды — [this]
472 Возвращает Context.Name == ContextName
```

<a id="sym-1077024"></a>

## SPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 511 · function

```
void SPinnedCommandList::BindCommandList(const TSharedRef<const FUICommandList> & InUICommandList)
```

AST · строки 511–520

```
513 Объявляет — int32 Index = INDEX_NONE;
514 Если (!BoundCommandLists.Find(InUICommandList, Index))
516   Вызывает BoundCommandLists.Add(InUICommandList)
518   Вызывает LoadSettings()
```

<a id="sym-1077025"></a>

## SPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 522 · function

```
void SPinnedCommandList::BindCommandList(const TSharedRef<FUICommandList_Pinnable> & InUICommandList_Pinnable)
```

AST · строки 522–534

```
524 Объявляет — int32 Index = INDEX_NONE;
525 Если (!BoundPinnableCommandLists.Find(InUICommandList_Pinnable, Index))
527   Вызывает BoundPinnableCommandLists.Add(InUICommandList_Pinnable)
529   Вызывает LoadSettings()
532 Вызывает InUICommandList_Pinnable->OnExecuteAction().AddSP(this, &SPinnedCommandList::HandleExecuteAction)
533 Вызывает InUICommandList_Pinnable->OnCustomWidgetInteraction().AddSP(this, &SPinnedCommandList::HandleCustomWidgetInteraction)
```

<a id="sym-1077026"></a>

## SPinnedCommandList::RegisterCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 536 · function

```
void SPinnedCommandList::RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget InOnGenerateCustomWidget,FName InCustomWidgetIdentifier,TAttribute<FText> InCustomWidgetDisplayName,FMargin InCustomWidgetPadding,bool bInShowLabel)
```

AST · строки 536–558

```
539 Объявляет — FRegisteredCustomWidget* RegisteredWidget = CustomWidgets.FindByPredicate([InCustomWidgetIdentifier](const FRegisteredCustomWidget& InRegisteredWidget) { return InCustomWidgetIdentifier == InRegisteredWidget.CustomWidgetIdentifier; });
544 Если (RegisteredWidget == nullptr)
546   Вызывает check(InOnGenerateCustomWidget.IsBound())
548   Объявляет — FRegisteredCustomWidget NewCustomWidget;
549   Записывает в NewCustomWidget.CustomWidgetIdentifier значение InCustomWidgetIdentifier
550   Записывает в NewCustomWidget.CustomWidgetDisplayName значение InCustomWidgetDisplayName
551   Записывает в NewCustomWidget.OnGenerateCustomWidget значение InOnGenerateCustomWidget
552   Записывает в NewCustomWidget.CustomWidgetPadding значение InCustomWidgetPadding
553   Записывает в NewCustomWidget.bShowLabel значение bInShowLabel
555   Вызывает CustomWidgets.Add(NewCustomWidget)
556   Вызывает LoadSettings()
```

<a id="sym-1077027"></a>

## SPinnedCommandList::RegisterCustomWidget::__anonc27c248a0302

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 540 · function

```
SPinnedCommandList::RegisterCustomWidget::__anonc27c248a0302(const FRegisteredCustomWidget& InRegisteredWidget)
```

Лямбда AST · строки 540–542

```
539 Захват лямбды — [InCustomWidgetIdentifier]
541 Возвращает InCustomWidgetIdentifier == InRegisteredWidget.CustomWidgetIdentifier
```

<a id="sym-1077028"></a>

## SPinnedCommandList::HandleExecuteAction

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 560 · function

```
void SPinnedCommandList::HandleExecuteAction(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList_Pinnable> & InUICommandList)
```

AST · строки 560–566

```
562 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift))
564   Вызывает AddCommand_Internal(InCommandInfo, InUICommandList, InUICommandList)
```

<a id="sym-1077029"></a>

## SPinnedCommandList::AddCommand

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 568 · function

```
void SPinnedCommandList::AddCommand(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList> & InUICommandList)
```

Передаёт управление AddCommand_Internal с аргументами InCommandInfo, InUICommandList. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает AddCommand_Internal(InCommandInfo, InUICommandList)
```

<a id="sym-1077030"></a>

## SPinnedCommandList::AddCommand_Internal

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 573 · function

```
TSharedRef<SCommand> SPinnedCommandList::AddCommand_Internal(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList> & InUICommandList,const TSharedPtr<const FUICommandList_Pinnable> & InUICommandListPinnable)
```

AST · строки 573–600

```
576 Объявляет — TSharedRef<SCommand>* ExistingCommand = Commands.FindByPredicate([InCommandInfo](TSharedRef<SCommand>& InCommand) { return InCommand->GetCommandIdentifier() == InCommandInfo->GetCommandName(); });
581 Если (ExistingCommand == nullptr)
583   Объявляет — TSharedRef<SCommand> NewCommand = SNew(SCommand) .OnRequestRemove(this, &SPinnedCommandList::RemoveCommandWidget) .OnRequestRemoveAll(this, &SPinnedCommandList::RemoveAllCommands) .OnRequestRemoveAllButThis(this, &SPinnedCommandList::RemoveAllCommandsButThis) .StyleSet(StyleSet) .StyleName(StyleName) .CommandInfo(InCommandInfo) .CommandList(InUICommandList) .CommandListPinnable(InUICommandListPinnable);
594   Вызывает AddCommandWidget(NewCommand)
596   Возвращает NewCommand
599 Возвращает *ExistingCommand
```

<a id="sym-1077031"></a>

## SPinnedCommandList::AddCommand_Internal::__anonc27c248a0402

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 577 · function

```
SPinnedCommandList::AddCommand_Internal::__anonc27c248a0402(TSharedRef<SCommand>& InCommand)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [InCommandInfo]
578 Возвращает InCommand->GetCommandIdentifier() == InCommandInfo->GetCommandName()
```

<a id="sym-1077032"></a>

## SPinnedCommandList::HandleCustomWidgetInteraction

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 602 · function

```
void SPinnedCommandList::HandleCustomWidgetInteraction(FName InCustomWidgetIdentifier,const TSharedRef<const FUICommandList_Pinnable> & InUICommandList)
```

AST · строки 602–608

```
604 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift))
606   Вызывает AddCustomWidget_Internal(InCustomWidgetIdentifier, InUICommandList)
```

<a id="sym-1077033"></a>

## SPinnedCommandList::AddCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 610 · function

```
void SPinnedCommandList::AddCustomWidget(FName InCustomWidgetIdentifier)
```

AST · строки 610–616

```
612 Если (FSlateApplication::Get().GetModifierKeys().AreModifersDown(EModifierKey::Shift))
614   Вызывает AddCustomWidget_Internal(InCustomWidgetIdentifier)
```

<a id="sym-1077034"></a>

## SPinnedCommandList::AddCustomWidget_Internal

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 618 · function

```
TSharedPtr<SCommand> SPinnedCommandList::AddCustomWidget_Internal(FName InCustomWidgetIdentifier,const TSharedPtr<const FUICommandList_Pinnable> & InUICommandListPinnable)
```

AST · строки 618–659

```
621 Объявляет — FRegisteredCustomWidget* RegisteredWidget = CustomWidgets.FindByPredicate([InCustomWidgetIdentifier](const FRegisteredCustomWidget& InRegisteredWidget) { return InCustomWidgetIdentifier == InRegisteredWidget.CustomWidgetIdentifier; });
626 Если (RegisteredWidget)
629   Объявляет — TSharedRef<SCommand>* ExistingCommand = Commands.FindByPredicate([InCustomWidgetIdentifier](TSharedRef<SCommand>& InCommand) { return InCommand->GetCommandIdentifier() == InCustomWidgetIdentifier; });
634   Если (ExistingCommand == nullptr)
636     Объявляет — TSharedRef<SCommand> NewCommand = SNew(SCommand) .OnRequestRemove(this, &SPinnedCommandList::RemoveCommandWidget) .OnRequestRemoveAll(this, &SPinnedCommandList::RemoveAllCommands) .OnRequestRemoveAllButThis(this, &SPinnedCommandList::RemoveAllCommandsButThis) .StyleSet(StyleSet) .StyleName(StyleName) .CustomWidget(RegisteredWidget->OnGenerateCustomWidget.Execute()) .CustomWidgetIdentifier(RegisteredWidget->CustomWidgetIdentifier) .CustomWidgetDisplayName(RegisteredWidget->CustomWidgetDisplayName) .CustomWidgetPadding(RegisteredWidget->CustomWidgetPadding) .CommandListPinnable(InUICommandListPinnable) .ShowCustomWidgetLabel(RegisteredWidget->bShowLabel);
650     Вызывает AddCommandWidget(NewCommand)
652     Возвращает NewCommand
655   Возвращает *ExistingCommand
658 Возвращает nullptr
```

<a id="sym-1077035"></a>

## SPinnedCommandList::AddCustomWidget_Internal::__anonc27c248a0502

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 622 · function

```
SPinnedCommandList::AddCustomWidget_Internal::__anonc27c248a0502(const FRegisteredCustomWidget& InRegisteredWidget)
```

Лямбда AST · строки 622–624

```
621 Захват лямбды — [InCustomWidgetIdentifier]
623 Возвращает InCustomWidgetIdentifier == InRegisteredWidget.CustomWidgetIdentifier
```

<a id="sym-1077036"></a>

## SPinnedCommandList::AddCustomWidget_Internal::__anonc27c248a0602

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 630 · function

```
SPinnedCommandList::AddCustomWidget_Internal::__anonc27c248a0602(TSharedRef<SCommand>& InCommand)
```

Лямбда AST · строки 630–632

```
629 Захват лямбды — [InCustomWidgetIdentifier]
631 Возвращает InCommand->GetCommandIdentifier() == InCustomWidgetIdentifier
```

<a id="sym-1077037"></a>

## SPinnedCommandList::AddCommandWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 661 · function

```
void SPinnedCommandList::AddCommandWidget(const TSharedRef<SCommand> & CommandToAdd)
```

AST · строки 661–667

```
663 Вызывает Commands.Add(CommandToAdd)
666 Вызывает SortCommands()
```

<a id="sym-1077038"></a>

## SPinnedCommandList::RemoveCommand

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 669 · function

```
void SPinnedCommandList::RemoveCommand(const TSharedRef<const FUICommandInfo> & InCommandInfo)
```

AST · строки 669–686

```
671 Объявляет — TSharedPtr<SCommand> ComandToRemove;
672 Перебор — for (TSharedRef<SCommand>& Command : Commands)
674   Объявляет — const TWeakPtr<const FUICommandInfo>& CommandInfo = Command->GetCommandInfo();
675   Если (CommandInfo.IsValid() && CommandInfo.Pin().ToSharedRef() == InCommandInfo)
677     Записывает в ComandToRemove значение Command
678     Выходит из ближайшего цикла или switch — break;
682 Если (ComandToRemove.IsValid())
684   Вызывает RemoveCommandWidget(ComandToRemove.ToSharedRef())
```

<a id="sym-1077039"></a>

## SPinnedCommandList::RemoveCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 688 · function

```
void SPinnedCommandList::RemoveCustomWidget(FName InCustomWidgetIdentifier)
```

AST · строки 688–704

```
690 Объявляет — TSharedPtr<SCommand> ComandToRemove;
691 Перебор — for (TSharedRef<SCommand>& Command : Commands)
693   Если (Command->GetCommandIdentifier() == InCustomWidgetIdentifier)
695     Записывает в ComandToRemove значение Command
696     Выходит из ближайшего цикла или switch — break;
700 Если (ComandToRemove.IsValid())
702   Вызывает RemoveCommandWidget(ComandToRemove.ToSharedRef())
```

<a id="sym-1077040"></a>

## SPinnedCommandList::RemoveCommandWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 706 · function

```
void SPinnedCommandList::RemoveCommandWidget(const TSharedRef<SCommand> & CommandToRemove)
```

AST · строки 706–715

```
708 Вызывает CommandBox->RemoveSlot(CommandToRemove)
709 Вызывает Commands.Remove(CommandToRemove)
711 Вызывает RefreshCommandWidgets()
714 Вызывает OnCommandsChanged.ExecuteIfBound()
```

<a id="sym-1077041"></a>

## SPinnedCommandList::OnResetCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 717 · function

```
void SPinnedCommandList::OnResetCommands()
```

Передаёт управление RemoveAllCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 717–720

```
719 Вызывает RemoveAllCommands()
```

<a id="sym-1077042"></a>

## SPinnedCommandList::SortCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 722 · function

```
void SPinnedCommandList::SortCommands()
```

AST · строки 722–747

```
725 Вызывает Commands.Sort([](const TSharedRef<SCommand>& InCommand0, const TSharedRef<SCommand>& InCommand1) { // Sort via index if we are using pinnable command lists for both commands FName CommandIdentifier0 = InCommand0->GetCommandIdentifier(); TSharedPtr<const FUICommandList_Pinnable> CommandList0 = InCommand0->GetPinnableCommandList().Pin(); FName CommandIdentifier1 = InCommand1->GetCommandIdentifier(); TSharedPtr<const FUICommandList_Pinnable> CommandList1 = InCommand1->GetPinnableCommandList().Pin(); if(CommandList0.IsValid() && CommandList1.IsValid()) { const int32 Index0 = CommandList0->GetMappedCommandIndex(CommandIdentifier0); const int32 Index1 = CommandList1->GetMappedCommandIndex(CommandIdentifier1); return Index0 < Index1; } // fallback to lexical sort return CommandIdentifier0.LexicalLess(CommandIdentifier1); })
746 Вызывает RefreshCommandWidgets()
```

<a id="sym-1077043"></a>

## SPinnedCommandList::SortCommands::__anonc27c248a0702

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 726 · function

```
SPinnedCommandList::SortCommands::__anonc27c248a0702(const TSharedRef<SCommand>& InCommand0, const TSharedRef<SCommand>& InCommand1)
```

Лямбда AST · строки 726–744

```
725 Захват лямбды — []
728 Объявляет — FName CommandIdentifier0 = InCommand0->GetCommandIdentifier();
729 Объявляет — TSharedPtr<const FUICommandList_Pinnable> CommandList0 = InCommand0->GetPinnableCommandList().Pin();
731 Объявляет — FName CommandIdentifier1 = InCommand1->GetCommandIdentifier();
732 Объявляет — TSharedPtr<const FUICommandList_Pinnable> CommandList1 = InCommand1->GetPinnableCommandList().Pin();
734 Если (CommandList0.IsValid() && CommandList1.IsValid())
736   Объявляет — const int32 Index0 = CommandList0->GetMappedCommandIndex(CommandIdentifier0);
737   Объявляет — const int32 Index1 = CommandList1->GetMappedCommandIndex(CommandIdentifier1);
739   Возвращает Index0 < Index1
743 Возвращает CommandIdentifier0.LexicalLess(CommandIdentifier1)
```

<a id="sym-1077044"></a>

## SPinnedCommandList::RefreshCommandWidgets

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.cpp, строка 749 · function

```
void SPinnedCommandList::RefreshCommandWidgets()
```

AST · строки 749–791

```
752 Вызывает CommandBox->ClearChildren()
755 Цикл — for (int32 CommandIndex = 0; CommandIndex < Commands.Num(); ++CommandIndex)
758   Объявляет — FMargin Padding(0.0f, 2.0f, 4.0f, 2.0f);
759   Объявляет — TSharedRef<SCommand>& Command = Commands[CommandIndex];
760   Объявляет — TSharedPtr<const FUICommandList_Pinnable> CommandList = Command->GetPinnableCommandList().Pin();
761   Объявляет — FName Group = CommandList.IsValid() ? CommandList->GetMappedCommandGroup(Command->GetCommandIdentifier()) : NAME_None;
764   Если (CommandIndex < Commands.Num() - 1)
766     Если (Group != NAME_None)
768       Объявляет — TSharedRef<SCommand>& NextCommand = Commands[CommandIndex + 1];
769       Объявляет — TSharedPtr<const FUICommandList_Pinnable> NextCommandList = NextCommand->GetPinnableCommandList().Pin();
770       Если (NextCommandList.IsValid())
772         Объявляет — FName NextGroup = NextCommandList->GetMappedCommandGroup(NextCommand->GetCommandIdentifier());
773         Если (NextGroup == Group)
775           Записывает в Padding.Right значение 0.0f
780   Иначе
780     Если (CommandIndex == Commands.Num() - 1)
782       Записывает в Padding.Right значение 0.0f
785   Операция — CommandBox->AddSlot() .Padding(Padding) [ Command ]
```

<a id="sym-1077045"></a>

## SPinnedCommandList::DECLARE_DELEGATE

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 52 · prototype

```
SPinnedCommandList::DECLARE_DELEGATE(FOnCommandsChanged)
```

Явное объявление · строки 52–52

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCommandsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1077046"></a>

## SPinnedCommandList::DECLARE_DELEGATE_RetVal

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 54 · prototype

```
SPinnedCommandList::DECLARE_DELEGATE_RetVal(TSharedPtr<SWidget>,FOnGetContextMenu)
```

Явное объявление · строки 54–54

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnGetContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1077047"></a>

## SPinnedCommandList::SLATE_BEGIN_ARGS

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 56 · function

```
SPinnedCommandList::SLATE_BEGIN_ARGS(SPinnedCommandList)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1077048"></a>

## SPinnedCommandList::SLATE_EVENT

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 59 · prototype

```
SPinnedCommandList::SLATE_EVENT(FOnGetContextMenu,OnGetContextMenu)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when a command is right clicked
```

<a id="sym-1077049"></a>

## SPinnedCommandList::~SPinnedCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 67 · prototype

```
SPinnedCommandList::~SPinnedCommandList()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077013)

<a id="sym-1077050"></a>

## SPinnedCommandList::Construct

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 70 · prototype

```
void SPinnedCommandList::Construct(const FArguments & InArgs,const FName & InContextName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077014)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-1077051"></a>

## SPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 73 · prototype

```
void SPinnedCommandList::BindCommandList(const TSharedRef<const FUICommandList> & InUICommandList)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077024)

Комментарий исходника

```
IPinnedCommandList interface
```

<a id="sym-1077052"></a>

## SPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 74 · prototype

```
void SPinnedCommandList::BindCommandList(const TSharedRef<FUICommandList_Pinnable> & InUICommandList_Pinnable)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077025)

<a id="sym-1077053"></a>

## SPinnedCommandList::RegisterCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 75 · prototype

```
void SPinnedCommandList::RegisterCustomWidget(IPinnedCommandList::FOnGenerateCustomWidget InOnGenerateCustomWidget,FName InCustomWidgetIdentifier,TAttribute<FText> InCustomWidgetDisplayName,FMargin InCustomWidgetPadding=FMargin (2.0f,1.0f),bool bShowLabel=true)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077026)

<a id="sym-1077054"></a>

## SPinnedCommandList::AddCommand

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 76 · prototype

```
void SPinnedCommandList::AddCommand(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList> & InUICommandList)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077029)

<a id="sym-1077055"></a>

## SPinnedCommandList::AddCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 77 · prototype

```
void SPinnedCommandList::AddCustomWidget(FName InCustomWidgetIdentifier)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077033)

<a id="sym-1077056"></a>

## SPinnedCommandList::RemoveCommand

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 78 · prototype

```
void SPinnedCommandList::RemoveCommand(const TSharedRef<const FUICommandInfo> & InCommandInfo)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077038)

<a id="sym-1077057"></a>

## SPinnedCommandList::RemoveCustomWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 79 · prototype

```
void SPinnedCommandList::RemoveCustomWidget(FName InCustomWidgetIdentifier)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077039)

<a id="sym-1077058"></a>

## SPinnedCommandList::HasAnyCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 80 · prototype

```
bool SPinnedCommandList::HasAnyCommands() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077016)

<a id="sym-1077059"></a>

## SPinnedCommandList::RemoveAllCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 81 · prototype

```
void SPinnedCommandList::RemoveAllCommands()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077017)

<a id="sym-1077060"></a>

## SPinnedCommandList::SetStyle

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 82 · prototype

```
void SPinnedCommandList::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077019)

<a id="sym-1077061"></a>

## SPinnedCommandList::SaveSettings

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 85 · prototype

```
void SPinnedCommandList::SaveSettings() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077020)

Комментарий исходника

```
Saves any settings to config that should be persistent between editor sessions
```

<a id="sym-1077062"></a>

## SPinnedCommandList::LoadSettings

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 88 · prototype

```
void SPinnedCommandList::LoadSettings()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077022)

Комментарий исходника

```
Loads any settings to config that should be persistent between editor sessions
```

<a id="sym-1077063"></a>

## SPinnedCommandList::OnMouseButtonUp

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 91 · prototype

```
FReply SPinnedCommandList::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077015)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1077064"></a>

## SPinnedCommandList::AddCommand_Internal

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 96 · prototype

```
TSharedRef<SCommand> SPinnedCommandList::AddCommand_Internal(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList> & InUICommandList,const TSharedPtr<const FUICommandList_Pinnable> & InUICommandListPinnable=nullptr)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077030)

Комментарий исходника

```
Adds a command and returns its widget. Creates a new widget if one does not already exist
```

<a id="sym-1077065"></a>

## SPinnedCommandList::AddCustomWidget_Internal

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 99 · prototype

```
TSharedPtr<SCommand> SPinnedCommandList::AddCustomWidget_Internal(FName InCustomWidgetIdentifier,const TSharedPtr<const FUICommandList_Pinnable> & InUICommandListPinnable=nullptr)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077034)

Комментарий исходника

```
Adds a custom widget and returns its widget. Creates a new widget if one does not already exist
```

<a id="sym-1077066"></a>

## SPinnedCommandList::AddCommandWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 102 · prototype

```
void SPinnedCommandList::AddCommandWidget(const TSharedRef<SCommand> & CommandToAdd)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077037)

Комментарий исходника

```
Adds a command to the end of the pinned commands box.
```

<a id="sym-1077067"></a>

## SPinnedCommandList::RemoveCommandWidget

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 105 · prototype

```
void SPinnedCommandList::RemoveCommandWidget(const TSharedRef<SCommand> & CommandToRemove)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077040)

Комментарий исходника

```
Removes a command from the pinned commands box.
```

<a id="sym-1077068"></a>

## SPinnedCommandList::OnResetCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 108 · prototype

```
void SPinnedCommandList::OnResetCommands()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077041)

Комментарий исходника

```
Called when reset commands option is pressed
```

<a id="sym-1077069"></a>

## SPinnedCommandList::RemoveAllCommandsButThis

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 111 · prototype

```
void SPinnedCommandList::RemoveAllCommandsButThis(const TSharedRef<SCommand> & CommandToRemove)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077018)

Комментарий исходника

```
Remove all commands but the one specified
```

<a id="sym-1077070"></a>

## SPinnedCommandList::HandleExecuteAction

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 114 · prototype

```
void SPinnedCommandList::HandleExecuteAction(const TSharedRef<const FUICommandInfo> & InCommandInfo,const TSharedRef<const FUICommandList_Pinnable> & InUICommandList)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077028)

Комментарий исходника

```
Filter action execution
```

<a id="sym-1077071"></a>

## SPinnedCommandList::HandleCustomWidgetInteraction

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 117 · prototype

```
void SPinnedCommandList::HandleCustomWidgetInteraction(FName InCustomWidgetIdentifier,const TSharedRef<const FUICommandList_Pinnable> & InUICommandList)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077032)

Комментарий исходника

```
Filter custom widget interactions
```

<a id="sym-1077072"></a>

## SPinnedCommandList::SortCommands

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 120 · prototype

```
void SPinnedCommandList::SortCommands()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077042)

Комментарий исходника

```
Sort commands
```

<a id="sym-1077073"></a>

## SPinnedCommandList::RefreshCommandWidgets

Source/Editor/PinnedCommandList/Private/SPinnedCommandList.h, строка 123 · prototype

```
void SPinnedCommandList::RefreshCommandWidgets()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077044)

Комментарий исходника

```
Clear and re-add all widgets to slots
```

<a id="sym-1077074"></a>

## FUICommandList_Pinnable::FUICommandList_Pinnable

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 12 · function

```
FUICommandList_Pinnable::FUICommandList_Pinnable()
```

AST · строки 12–15

```
13 Инициализирует — : CurrentActionIndex(0)
14 Пустое тело функции.
```

<a id="sym-1077075"></a>

## FUICommandList_Pinnable::ExecuteAction

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 17 · function

```
bool FUICommandList_Pinnable::ExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

AST · строки 17–24

```
19 Объявляет — bool bResult = FUICommandList::ExecuteAction(InUICommandInfo);
21 Вызывает OnExecuteActionDelegate.Broadcast(InUICommandInfo, SharedThis(this))
23 Возвращает bResult
```

<a id="sym-1077076"></a>

## FUICommandList_Pinnable::WidgetInteraction

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 26 · function

```
void FUICommandList_Pinnable::WidgetInteraction(FName InCustomWidgetIdentifier) const
```

AST · строки 26–29

```
28 Вызывает OnCustomWidgetInteractionDelegate.Broadcast(InCustomWidgetIdentifier, SharedThis(this))
```

<a id="sym-1077077"></a>

## FUICommandList_Pinnable::MapAction

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 31 · function

```
void FUICommandList_Pinnable::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction)
```

AST · строки 31–44

```
33 Вызывает FUICommandList::MapAction(InUICommandInfo, InUIAction)
36 Объявляет — int32 ActionIndex = InUICommandInfo->GetBindingContext().GetComparisonIndex().ToUnstableInt() + CurrentActionIndex;
37 Операция — CurrentActionIndex++
39 Вызывает CommandIndexMap.Add(InUICommandInfo->GetCommandName(), ActionIndex)
40 Если (CurrentGroupName != NAME_None)
42   Вызывает CommandGroupMap.Add(InUICommandInfo->GetCommandName(), CurrentGroupName)
```

<a id="sym-1077078"></a>

## FUICommandList_Pinnable::GetMappedCommandIndex

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 46 · function

```
int32 FUICommandList_Pinnable::GetMappedCommandIndex(FName InCommandName) const
```

AST · строки 46–55

```
48 Объявляет — const int32* FoundIndex = CommandIndexMap.Find(InCommandName);
49 Если (FoundIndex != nullptr)
51   Возвращает *FoundIndex
54 Возвращает INDEX_NONE
```

<a id="sym-1077079"></a>

## FUICommandList_Pinnable::GetMappedCommandGroup

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 57 · function

```
FName FUICommandList_Pinnable::GetMappedCommandGroup(FName InCommandName) const
```

AST · строки 57–66

```
59 Объявляет — const FName* FoundGroup = CommandGroupMap.Find(InCommandName);
60 Если (FoundGroup != nullptr)
62   Возвращает *FoundGroup
65 Возвращает NAME_None
```

<a id="sym-1077080"></a>

## FUICommandList_Pinnable::BeginGroup

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 68 · function

```
void FUICommandList_Pinnable::BeginGroup(FName InGroupName)
```

AST · строки 68–73

```
70 Вызывает check(CurrentGroupName == NAME_None)
72 Записывает в CurrentGroupName значение InGroupName
```

<a id="sym-1077081"></a>

## FUICommandList_Pinnable::EndGroup

Source/Editor/PinnedCommandList/Private/UICommandList_Pinnable.cpp, строка 75 · function

```
void FUICommandList_Pinnable::EndGroup()
```

AST · строки 75–80

```
77 Вызывает check(CurrentGroupName != NAME_None)
79 Записывает в CurrentGroupName значение NAME_None
```

<a id="sym-1077082"></a>

## IPinnedCommandList::DECLARE_DELEGATE_RetVal

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 39 · prototype

```
IPinnedCommandList::DECLARE_DELEGATE_RetVal(TSharedRef<SWidget>,FOnGenerateCustomWidget)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateCustomWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1077083"></a>

## IPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 45 · prototype

```
void IPinnedCommandList::BindCommandList(const TSharedRef<const FUICommandList> & InUICommandList)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077084"></a>

## IPinnedCommandList::BindCommandList

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 52 · prototype

```
void IPinnedCommandList::BindCommandList(const TSharedRef<FUICommandList_Pinnable> & InUICommandList)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077085"></a>

## IPinnedCommandList::RegisterCustomWidget

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 62 · prototype

```
void IPinnedCommandList::RegisterCustomWidget(FOnGenerateCustomWidget InOnGenerateCustomWidget,FName InCustomWidgetIdentifier,TAttribute<FText> InCustomWidgetDisplayName,FMargin InCustomWidgetPadding=FMargin (2.0f,1.0f),bool bInShowLabel=true)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077086"></a>

## IPinnedCommandList::AddCommand

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 69 · prototype

```
void IPinnedCommandList::AddCommand(const TSharedRef<const FUICommandInfo> & InUICommandInfo,const TSharedRef<const FUICommandList> & InUICommandList)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077087"></a>

## IPinnedCommandList::AddCustomWidget

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 75 · prototype

```
void IPinnedCommandList::AddCustomWidget(FName InCustomWidgetIdentifier)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077088"></a>

## IPinnedCommandList::RemoveCommand

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 81 · prototype

```
void IPinnedCommandList::RemoveCommand(const TSharedRef<const FUICommandInfo> & InUICommandInfo)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077089"></a>

## IPinnedCommandList::RemoveCustomWidget

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 87 · prototype

```
void IPinnedCommandList::RemoveCustomWidget(FName InCustomWidgetIdentifier)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077090"></a>

## IPinnedCommandList::HasAnyCommands

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 90 · prototype

```
bool IPinnedCommandList::HasAnyCommands() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077091"></a>

## IPinnedCommandList::RemoveAllCommands

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 93 · prototype

```
void IPinnedCommandList::RemoveAllCommands()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077092"></a>

## IPinnedCommandList::SetStyle

Source/Editor/PinnedCommandList/Public/IPinnedCommandList.h, строка 100 · prototype

```
void IPinnedCommandList::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077093"></a>

## IPinnedCommandListModule::CreatePinnedCommandList

Source/Editor/PinnedCommandList/Public/IPinnedCommandListModule.h, строка 18 · prototype

```
TSharedRef<IPinnedCommandList> IPinnedCommandListModule::CreatePinnedCommandList(const FName & InContextName)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077094"></a>

## FUICommandList_Pinnable::FUICommandList_Pinnable

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 26 · prototype

```
UE_API FUICommandList_Pinnable::FUICommandList_Pinnable()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077074)

<a id="sym-1077095"></a>

## FUICommandList_Pinnable::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 31 · prototype

```
FUICommandList_Pinnable::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnExecuteAction,const TSharedRef<const FUICommandInfo> &,const TSharedRef<const FUICommandList_Pinnable> &)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExecuteAction,const TSharedRef<const FUICommandInfo> &,const TSharedRef<const FUICommandList_Pinnable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1077096"></a>

## FUICommandList_Pinnable::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 34 · prototype

```
FUICommandList_Pinnable::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCustomWidgetInteraction,FName,const TSharedRef<const FUICommandList_Pinnable> &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCustomWidgetInteraction,FName,const TSharedRef<const FUICommandList_Pinnable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1077097"></a>

## FUICommandList_Pinnable::ExecuteAction

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 37 · prototype

```
UE_API bool FUICommandList_Pinnable::ExecuteAction(const TSharedRef<const FUICommandInfo> InUICommandInfo) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077075)

Комментарий исходника

```
FUICommandList interface
```

<a id="sym-1077098"></a>

## FUICommandList_Pinnable::MapAction

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 38 · prototype

```
UE_API void FUICommandList_Pinnable::MapAction(const TSharedPtr<const FUICommandInfo> InUICommandInfo,const FUIAction & InUIAction)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077077)

<a id="sym-1077099"></a>

## FUICommandList_Pinnable::WidgetInteraction

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 41 · prototype

```
UE_API void FUICommandList_Pinnable::WidgetInteraction(FName InCustomWidgetIdentifier) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077076)

Комментарий исходника

```
Mark that a custom widget was interacted with
```

<a id="sym-1077100"></a>

## FUICommandList_Pinnable::OnExecuteAction

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 44 · function

```
FOnExecuteAction & FUICommandList_Pinnable::OnExecuteAction()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnExecuteActionDelegate
```

<a id="sym-1077101"></a>

## FUICommandList_Pinnable::OnCustomWidgetInteraction

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 47 · function

```
FOnCustomWidgetInteraction & FUICommandList_Pinnable::OnCustomWidgetInteraction()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnCustomWidgetInteractionDelegate
```

<a id="sym-1077102"></a>

## FUICommandList_Pinnable::GetMappedCommandIndex

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 54 · prototype

```
UE_API int32 FUICommandList_Pinnable::GetMappedCommandIndex(FName InCommandName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077078)

Комментарий исходника

```
Get the index this command was mapped to.
@param	InCommandName		The command name to check
@return the mapped index, or INDEX_NONE if the command is not mapped to this command list
```

<a id="sym-1077103"></a>

## FUICommandList_Pinnable::GetMappedCommandGroup

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 61 · prototype

```
UE_API FName FUICommandList_Pinnable::GetMappedCommandGroup(FName InCommandName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077079)

Комментарий исходника

```
Get the group this command was mapped into.
@param	InUICommandInfo		The command to check
@return the command's group, or NAME_None if the command is not grouped
```

<a id="sym-1077104"></a>

## FUICommandList_Pinnable::BeginGroup

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 67 · prototype

```
UE_API void FUICommandList_Pinnable::BeginGroup(FName InGroupName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077080)

Комментарий исходника

```
Start a group scope. All calls to MapAction will be grouped into the specified group.
Should be paired with EndGroup()
```

<a id="sym-1077105"></a>

## FUICommandList_Pinnable::EndGroup

Source/Editor/PinnedCommandList/Public/UICommandList_Pinnable.h, строка 70 · prototype

```
UE_API void FUICommandList_Pinnable::EndGroup()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077081)

Комментарий исходника

```
End a group scope. Should be paired with BeginGroup().
```

<a id="sym-1077106"></a>

## PixelInspector::SPixelInspector::SPixelInspector

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 45 · function

```
PixelInspector::SPixelInspector::SPixelInspector()
```

AST · строки 45–83

```
47 Записывает в DisplayResult значение nullptr
48 Записывает в LastViewportInspectionPosition значение FIntPoint(-1, -1)
49 Записывает в LastViewportId значение 0
50 Записывает в LastViewportInspectionSize значение FIntPoint(1, 1)
52 Записывает в Buffer_FinalColor_AnyFormat[0] значение nullptr
53 Записывает в Buffer_FinalColor_AnyFormat[1] значение nullptr
54 Записывает в Buffer_SceneColorBeforePost_Float[0] значение nullptr
55 Записывает в Buffer_SceneColorBeforePost_Float[1] значение nullptr
56 Записывает в Buffer_SceneColorBeforeToneMap_Float[0] значение nullptr
57 Записывает в Buffer_SceneColorBeforeToneMap_Float[1] значение nullptr
58 Записывает в Buffer_Depth_Float[0] значение nullptr
59 Записывает в Buffer_Depth_Float[1] значение nullptr
60 Записывает в Buffer_A_Float[0] значение nullptr
61 Записывает в Buffer_A_Float[1] значение nullptr
62 Записывает в Buffer_A_RGB8[0] значение nullptr
63 Записывает в Buffer_A_RGB8[1] значение nullptr
64 Записывает в Buffer_A_RGB10[0] значение nullptr
65 Записывает в Buffer_A_RGB10[1] значение nullptr
66 Записывает в Buffer_BCDEF_Float[0] значение nullptr
67 Записывает в Buffer_BCDEF_Float[1] значение nullptr
68 Записывает в Buffer_BCDEF_RGB8[0] значение nullptr
69 Записывает в Buffer_BCDEF_RGB8[1] значение nullptr
71 Записывает в TickSinceLastCreateRequest значение 0
72 Записывает в LastBufferIndex значение 0
74 Записывает в OnLevelActorDeletedDelegateHandle значение GEngine->OnLevelActorDeleted().AddRaw(this, &SPixelInspector::OnLevelActorDeleted)
75 Записывает в OnEditorCloseHandle значение GEditor->OnEditorClose().AddRaw(this, &SPixelInspector::ReleaseRessource)
77 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(FName(TEXT("LevelEditor")));
78 Записывает в OnRedrawViewportHandle значение LevelEditor.OnRedrawLevelEditingViewports().AddRaw(this, &SPixelInspector::OnRedrawViewport)
80 Записывает в OnApplicationPreInputKeyDownListenerHandle значение FSlateApplication::Get().OnApplicationPreInputKeyDownListener().AddRaw(this, &SPixelInspector::OnApplicationPreInputKeyDownListener)
82 Вызывает SetPixelInspectorState(false)
```

<a id="sym-1077107"></a>

## PixelInspector::SPixelInspector::~SPixelInspector

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 85 · function

```
PixelInspector::SPixelInspector::~SPixelInspector()
```

Передаёт управление ReleaseRessource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ReleaseRessource()
```

<a id="sym-1077108"></a>

## PixelInspector::SPixelInspector::OnApplicationPreInputKeyDownListener

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 90 · function

```
void PixelInspector::SPixelInspector::OnApplicationPreInputKeyDownListener(const FKeyEvent & InKeyEvent)
```

AST · строки 90–97

```
92 Если (InKeyEvent.GetKey() == EKeys::Escape && (bIsPixelInspectorEnable))
95   Вызывает SetPixelInspectorState(false)
```

<a id="sym-1077109"></a>

## PixelInspector::SPixelInspector::OnWindowClosed

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 99 · function

```
void PixelInspector::SPixelInspector::OnWindowClosed()
```

AST · строки 99–108

```
101 Если (bIsPixelInspectorEnable)
103   Вызывает SetPixelInspectorState(false)
106   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-1077110"></a>

## PixelInspector::SPixelInspector::ReleaseRessource

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 110 · function

```
void PixelInspector::SPixelInspector::ReleaseRessource()
```

AST · строки 110–153

```
112 Вызывает SetPixelInspectorState(false)
114 Если (DisplayResult != nullptr)
116   Вызывает DisplayResult->RemoveFromRoot()
117   Вызывает DisplayResult->ClearFlags(RF_Standalone)
118   Записывает в DisplayResult значение nullptr
121 Вызывает ReleaseAllRequests()
123 Если (OnLevelActorDeletedDelegateHandle.IsValid())
125   Вызывает GEngine->OnLevelActorDeleted().Remove(OnLevelActorDeletedDelegateHandle)
126   Записывает в OnLevelActorDeletedDelegateHandle значение FDelegateHandle()
129 Если (OnEditorCloseHandle.IsValid())
131   Вызывает GEditor->OnEditorClose().Remove(OnEditorCloseHandle)
132   Записывает в OnEditorCloseHandle значение FDelegateHandle()
135 Если (OnRedrawViewportHandle.IsValid())
137   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::GetModuleChecked<FLevelEditorModule>(FName(TEXT("LevelEditor")));
138   Вызывает LevelEditor.OnRedrawLevelEditingViewports().Remove(OnRedrawViewportHandle)
139   Записывает в OnRedrawViewportHandle значение FDelegateHandle()
142 Если (OnApplicationPreInputKeyDownListenerHandle.IsValid())
144   Вызывает FSlateApplication::Get().OnApplicationPreInputKeyDownListener().Remove(OnApplicationPreInputKeyDownListenerHandle)
145   Записывает в OnApplicationPreInputKeyDownListenerHandle значение FDelegateHandle()
148 Если (DisplayDetailsView.IsValid())
150   Вызывает DisplayDetailsView->SetObject(nullptr)
151   Записывает в DisplayDetailsView значение nullptr
```

<a id="sym-1077111"></a>

## PixelInspector::SPixelInspector::ReleaseAllRequests

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 155 · function

```
void PixelInspector::SPixelInspector::ReleaseAllRequests()
```

AST · строки 155–170

```
158 Цикл — for (int i = 0; i < 2; ++i)
160   Записывает в Requests[i].RenderingCommandSend значение true
161   Записывает в Requests[i].RequestComplete значение true
162   Вызывает ReleaseBuffers(i)
164 Если (DisplayResult != nullptr)
166   Вызывает DisplayResult->RemoveFromRoot()
167   Вызывает DisplayResult->ClearFlags(RF_Standalone)
168   Записывает в DisplayResult значение nullptr
```

<a id="sym-1077112"></a>

## PixelInspector::SPixelInspector::OnLevelActorDeleted

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 172 · function

```
void PixelInspector::SPixelInspector::OnLevelActorDeleted(AActor * Actor)
```

Передаёт управление ReleaseAllRequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает ReleaseAllRequests()
```

<a id="sym-1077113"></a>

## PixelInspector::SPixelInspector::OnRedrawViewport

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 177 · function

```
void PixelInspector::SPixelInspector::OnRedrawViewport(bool bInvalidateHitProxies)
```

Передаёт управление ReleaseAllRequests без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает ReleaseAllRequests()
```

<a id="sym-1077114"></a>

## PixelInspector::SPixelInspector::Construct

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 183 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void PixelInspector::SPixelInspector::Construct(const FArguments & InArgs)
```

AST · строки 183–343

```
186 Объявляет — FViewport *ActiveViewport = GEditor->GetActiveViewport();
187 Перебор — for (FEditorViewportClient *EditorViewport : GEditor->GetAllViewportClients())
189   Если (ActiveViewport == EditorViewport->Viewport && EditorViewport->ViewState.GetReference() != nullptr)
191     Записывает в LastViewportId значение EditorViewport->ViewState.GetReference()->GetViewKey()
195 Объявляет — TSharedPtr<SBox> InspectorBox;
197 Объявляет — TSharedPtr<SVerticalBox> VerticalBox = SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 3.0f, 0.0f, 3.0f) .AutoWidth() [ SNew(SButton) .HAlign(HAlign_Center) .ToolTipText(this, &SPixelInspector::GetPixelInspectorEnableButtonTooltipText) .OnClicked(this, &SPixelInspector::HandleTogglePixelInspectorEnableButton) [ SNew(SImage) .Image(this, &SPixelInspector::GetPixelInspectorEnableButtonBrush) ] ] + SHorizontalBox::Slot() .Padding(6.0f, 3.0f, 0.0f, 3.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .MinDesiredWidth(75) .Text(this, &SPixelInspector::GetPixelInspectorEnableButtonText) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 16.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(75) .Text(LOCTEXT("PixelInspector_ViewportIdValue", "Viewport Id")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 0.0f, 3.0f) [ SNew(SNumericEntryBox<uint32>) .IsEnabled(false) .MinDesiredValueWidth(75) .Value(this, &SPixelInspector::GetCurrentViewportId) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 16.0f, 3.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .MinDesiredWidth(75) .Text(LOCTEXT("PixelInspector_ViewportCoordinate", "Coordinate")) .ToolTipText(LOCTEXT("PixelInspector_ViewportCoordinateTooltip", "Coordinate relative to the inspected viewport")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 3.0f, 8.0f, 3.0f) [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &SPixelInspector::IsPixelInspectorEnable) .Value(this, &SPixelInspector::GetCurrentCoordinateX) .OnValueChanged(this, &SPixelInspector::SetCurrentCoordinateX) .OnValueCommitted(this, &SPixelInspector::SetCurrentCoordinateXCommit) .AllowSpin(true) .MinValue(0) .MaxSliderValue(this, &SPixelInspector::GetMaxCoordinateX) .MinDesiredValueWidth(75) .Label() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CoordinateViewport_X", "X")) ] ] ] + SHorizontalBox::Slot() .Padding(0.0f, 3.0f, 8.0f, 3.0f) .AutoWidth() [ SNew(SNumericEntryBox<int32>) .IsEnabled(this, &SPixelInspector::IsPixelInspectorEnable) .Value(this, &SPixelInspector::GetCurrentCoordinateY) .OnValueChanged(this, &SPixelInspector::SetCurrentCoordinateY) .OnValueCommitted(this, &SPixelInspector::SetCurrentCoordinateYCommit) .AllowSpin(true) .MinValue(0) .MaxSliderValue(this, &SPixelInspector::GetMaxCoordinateY) .MinDesiredValueWidth(75) .Label() [ SNew(SBox) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CoordinateViewport_Y", "Y")) ] ] ] ] + SVerticalBox::Slot() .Padding(0.0f, 12.0f, 0.0f, 3.0f) .FillHeight(1.0f) [ SAssignNew(InspectorBox, SBox) ];
316 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
317 Объявляет — FDetailsViewArgs DetailsViewArgs;
318 Записывает в DetailsViewArgs.bAllowSearch значение false
319 Записывает в DetailsViewArgs.bLockable значение false
320 Записывает в DetailsViewArgs.bShowOptions значение false
321 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
322 Записывает в DetailsViewArgs.bHideSelectionTip значение true
323 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение false
324 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
325 Записывает в DisplayDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
326 Вызывает InspectorBox->SetContent(DisplayDetailsView->AsShared())
328 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SNew(SOverlay) // Overlay slot for the main HLOD window area + SOverlay::Slot() [ VerticalBox.ToSharedRef() ] ] ]
```

<a id="sym-1077115"></a>

## PixelInspector::SPixelInspector::HandleTogglePixelInspectorEnableButton

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 347 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply PixelInspector::SPixelInspector::HandleTogglePixelInspectorEnableButton()
```

AST · строки 347–361

```
349 Вызывает SetPixelInspectorState(!bIsPixelInspectorEnable)
350 Если (bIsPixelInspectorEnable)
352   Если (LastViewportInspectionPosition == FIntPoint(-1, -1))
355     Записывает в LastViewportInspectionPosition значение FIntPoint(0, 0)
358   Вызывает SetCurrentViewportInRealtime()
360 Возвращает FReply::Handled()
```

<a id="sym-1077116"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonText

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 363 · function

```
FText PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonText() const
```

AST · строки 363–371

```
365 Если (bIsPixelInspectorEnable)
367   Возвращает LOCTEXT("PixelInspector_EnableCheckbox_Inspecting", "Inspecting")
370 Возвращает LOCTEXT("PixelInspectorMouseHover_EnableCheckbox", "Start Pixel Inspector")
```

<a id="sym-1077117"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonTooltipText

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 373 · function

```
FText PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonTooltipText() const
```

AST · строки 373–381

```
375 Если (bIsPixelInspectorEnable)
377   Возвращает LOCTEXT("PixelInspector_EnableCheckbox_ESC", "Inspecting (ESC to stop)")
380 Возвращает LOCTEXT("PixelInspectorMouseHover_EnableCheckbox", "Start Pixel Inspector")
```

<a id="sym-1077118"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonBrush

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 383 · function

```
const FSlateBrush * PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonBrush() const
```

AST · строки 383–386

```
385 Возвращает bIsPixelInspectorEnable ? FPixelInspectorStyle::Get()->GetBrush("PixelInspector.Enabled") : FPixelInspectorStyle::Get()->GetBrush("PixelInspector.Disabled")
```

<a id="sym-1077119"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateXCommit

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 388 · function

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateXCommit(int32 NewValue,ETextCommit::Type)
```

AST · строки 388–392

```
390 Вызывает ReleaseAllRequests()
391 Вызывает SetCurrentCoordinateX(NewValue)
```

<a id="sym-1077120"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateX

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 394 · function

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateX(int32 NewValue)
```

Выполняет присваивание LastViewportInspectionPosition.X из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 394–397

```
396 Записывает в LastViewportInspectionPosition.X значение NewValue
```

<a id="sym-1077121"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateYCommit

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 399 · function

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateYCommit(int32 NewValue,ETextCommit::Type)
```

AST · строки 399–403

```
401 Вызывает ReleaseAllRequests()
402 Вызывает SetCurrentCoordinateY(NewValue)
```

<a id="sym-1077122"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateY

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 404 · function

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateY(int32 NewValue)
```

Выполняет присваивание LastViewportInspectionPosition.Y из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–407

```
406 Записывает в LastViewportInspectionPosition.Y значение NewValue
```

<a id="sym-1077123"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinate

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 409 · function

```
void PixelInspector::SPixelInspector::SetCurrentCoordinate(FIntPoint NewCoordinate,bool ReleaseAllRequest)
```

AST · строки 409–417

```
411 Если (ReleaseAllRequest)
413   Вызывает ReleaseAllRequests()
415 Записывает в LastViewportInspectionPosition.X значение NewCoordinate.X
416 Записывает в LastViewportInspectionPosition.Y значение NewCoordinate.Y
```

<a id="sym-1077124"></a>

## PixelInspector::SPixelInspector::GetMaxCoordinateX

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 419 · function

```
TOptional<int32> PixelInspector::SPixelInspector::GetMaxCoordinateX() const
```

AST · строки 419–422

```
421 Возвращает LastViewportInspectionSize.X - 1
```

<a id="sym-1077125"></a>

## PixelInspector::SPixelInspector::GetMaxCoordinateY

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 424 · function

```
TOptional<int32> PixelInspector::SPixelInspector::GetMaxCoordinateY() const
```

AST · строки 424–427

```
426 Возвращает LastViewportInspectionSize.Y - 1
```

<a id="sym-1077126"></a>

## PixelInspector::SPixelInspector::SetCurrentViewportInRealtime

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 429 · function

```
void PixelInspector::SPixelInspector::SetCurrentViewportInRealtime()
```

AST · строки 429–446

```
432 Перебор — for (FEditorViewportClient *EditorViewport : GEditor->GetAllViewportClients())
434   Если (EditorViewport->ViewState.GetReference() != nullptr)
436     Если (EditorViewport->ViewState.GetReference()->GetViewKey() == LastViewportId)
438       Если (!EditorViewport->IsRealtime())
440         Объявляет — const bool bShouldBeRealtime = true;
441         Вызывает EditorViewport->AddRealtimeOverride(bShouldBeRealtime, LOCTEXT("RealtimeOverrideMessage_PixelInspector", "Pixel Inspector"))
```

<a id="sym-1077127"></a>

## PixelInspector::SPixelInspector::SetPixelInspectorState

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 448 · function

```
void PixelInspector::SPixelInspector::SetPixelInspectorState(bool bInIsPixelInspectorEnabled)
```

AST · строки 448–468

```
450 Записывает в bIsPixelInspectorEnable значение bInIsPixelInspectorEnabled
451 Если (bIsPixelInspectorEnable)
453   Если (!PixelInspectorSceneViewExtension.IsValid())
456     Записывает в PixelInspectorSceneViewExtension значение FSceneViewExtensions::NewExtension<FPixelInspectorSceneViewExtension>()
459 Иначе
461   Если (PixelInspectorSceneViewExtension.IsValid())
464     Вызывает PixelInspectorSceneViewExtension.Reset()
465     Записывает в PixelInspectorSceneViewExtension значение nullptr
```

<a id="sym-1077128"></a>

## PixelInspector::SPixelInspector::Tick

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 470 · function

```
void PixelInspector::SPixelInspector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 470–474

```
472 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
473 Операция — TickSinceLastCreateRequest++
```

<a id="sym-1077129"></a>

## PixelInspector::SPixelInspector::CreatePixelInspectorRequest

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 476 · function

```
void PixelInspector::SPixelInspector::CreatePixelInspectorRequest(FVector2D InspectViewportUV,int32 viewportUniqueId,FSceneInterface * SceneInterface,bool bInGameViewMode,float InPreExposure)
```

AST · строки 476–504

```
478 Если (TickSinceLastCreateRequest < MINIMUM_TICK_BETWEEN_CREATE_REQUEST)
479   Завершает вызов без значения
482 Если ( InspectViewportUV.X >= 1.0f || InspectViewportUV.Y >= 1.0f || InspectViewportUV.X <= 0.0f || InspectViewportUV.Y <= 0.0f )
484   Завершает вызов без значения
487 Записывает в TickSinceLastCreateRequest значение 0
489 Объявляет — const auto CVarGBufferFormat = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GBufferFormat"));
493 Объявляет — const int32 GBufferFormat = CVarGBufferFormat != nullptr ? CVarGBufferFormat->GetValueOnGameThread() : 1;
495 Объявляет — const bool AllowStaticLighting = IsStaticLightingAllowed();
498 Объявляет — int32 BufferIndex = CreateRequestBuffer(SceneInterface, GBufferFormat, bInGameViewMode);
499 Если (BufferIndex == -1)
500   Завершает вызов без значения
502 Вызывает Requests[BufferIndex].SetRequestData(FVector2f(InspectViewportUV), BufferIndex, viewportUniqueId, GBufferFormat, AllowStaticLighting, InPreExposure)
503 Вызывает SceneInterface->AddPixelInspectorRequest(&(Requests[BufferIndex]))
```

<a id="sym-1077130"></a>

## PixelInspector::SPixelInspector::ReleaseBuffers

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 506 · function

```
void PixelInspector::SPixelInspector::ReleaseBuffers(int32 BufferIndex)
```

AST · строки 506–563

```
508 Вызывает check(BufferIndex >= 0 && BufferIndex < 2)
509 Если (Buffer_FinalColor_AnyFormat[BufferIndex] != nullptr)
511   Вызывает Buffer_FinalColor_AnyFormat[BufferIndex]->ClearFlags(RF_Standalone)
512   Вызывает Buffer_FinalColor_AnyFormat[BufferIndex]->RemoveFromRoot()
513   Записывает в Buffer_FinalColor_AnyFormat[BufferIndex] значение nullptr
515 Если (Buffer_SceneColorBeforePost_Float[BufferIndex] != nullptr)
517   Вызывает Buffer_SceneColorBeforePost_Float[BufferIndex]->ClearFlags(RF_Standalone)
518   Вызывает Buffer_SceneColorBeforePost_Float[BufferIndex]->RemoveFromRoot()
519   Записывает в Buffer_SceneColorBeforePost_Float[BufferIndex] значение nullptr
521 Если (Buffer_SceneColorBeforeToneMap_Float[BufferIndex] != nullptr)
523   Вызывает Buffer_SceneColorBeforeToneMap_Float[BufferIndex]->ClearFlags(RF_Standalone)
524   Вызывает Buffer_SceneColorBeforeToneMap_Float[BufferIndex]->RemoveFromRoot()
525   Записывает в Buffer_SceneColorBeforeToneMap_Float[BufferIndex] значение nullptr
527 Если (Buffer_Depth_Float[BufferIndex] != nullptr)
529   Вызывает Buffer_Depth_Float[BufferIndex]->ClearFlags(RF_Standalone)
530   Вызывает Buffer_Depth_Float[BufferIndex]->RemoveFromRoot()
531   Записывает в Buffer_Depth_Float[BufferIndex] значение nullptr
533 Если (Buffer_A_Float[BufferIndex] != nullptr)
535   Вызывает Buffer_A_Float[BufferIndex]->ClearFlags(RF_Standalone)
536   Вызывает Buffer_A_Float[BufferIndex]->RemoveFromRoot()
537   Записывает в Buffer_A_Float[BufferIndex] значение nullptr
539 Если (Buffer_A_RGB8[BufferIndex] != nullptr)
541   Вызывает Buffer_A_RGB8[BufferIndex]->ClearFlags(RF_Standalone)
542   Вызывает Buffer_A_RGB8[BufferIndex]->RemoveFromRoot()
543   Записывает в Buffer_A_RGB8[BufferIndex] значение nullptr
545 Если (Buffer_A_RGB10[BufferIndex] != nullptr)
547   Вызывает Buffer_A_RGB10[BufferIndex]->ClearFlags(RF_Standalone)
548   Вызывает Buffer_A_RGB10[BufferIndex]->RemoveFromRoot()
549   Записывает в Buffer_A_RGB10[BufferIndex] значение nullptr
551 Если (Buffer_BCDEF_Float[BufferIndex] != nullptr)
553   Вызывает Buffer_BCDEF_Float[BufferIndex]->ClearFlags(RF_Standalone)
554   Вызывает Buffer_BCDEF_Float[BufferIndex]->RemoveFromRoot()
555   Записывает в Buffer_BCDEF_Float[BufferIndex] значение nullptr
557 Если (Buffer_BCDEF_RGB8[BufferIndex] != nullptr)
559   Вызывает Buffer_BCDEF_RGB8[BufferIndex]->ClearFlags(RF_Standalone)
560   Вызывает Buffer_BCDEF_RGB8[BufferIndex]->RemoveFromRoot()
561   Записывает в Buffer_BCDEF_RGB8[BufferIndex] значение nullptr
```

<a id="sym-1077131"></a>

## PixelInspector::SPixelInspector::CreateRequestBuffer

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 565 · function

```
int32 PixelInspector::SPixelInspector::CreateRequestBuffer(FSceneInterface * SceneInterface,const int32 GBufferFormat,bool bInGameViewMode)
```

AST · строки 565–680

```
568 Записывает в LastBufferIndex значение (LastBufferIndex + 1) % 2
571 Если (Requests[LastBufferIndex].RequestComplete == false)
574   Записывает в LastBufferIndex значение (LastBufferIndex - 1) % 2
575   Возвращает -1
579 Вызывает ReleaseBuffers(LastBufferIndex)
581 Объявляет — FTextureRenderTargetResource* FinalColorResource = nullptr;
582 Объявляет — FTextureRenderTargetResource* SceneColorBeforePostResource = nullptr;
583 Объявляет — FTextureRenderTargetResource* SceneColorBeforeToneMapResource = nullptr;
584 Объявляет — FTextureRenderTargetResource* DepthResource = nullptr;
585 Объявляет — FTextureRenderTargetResource* BufferAResource = nullptr;
586 Объявляет — FTextureRenderTargetResource* BufferBCDEFResource = nullptr;
589 Записывает в Buffer_FinalColor_AnyFormat[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferFinalColorTarget"), RF_Standalone)
590 Вызывает Buffer_FinalColor_AnyFormat[LastBufferIndex]->AddToRoot()
591 Вызывает Buffer_FinalColor_AnyFormat[LastBufferIndex]->InitCustomFormat(FinalColorContextGridSize, FinalColorContextGridSize, PixelInspectorSceneViewExtension->GetFinalColorPixelFormat(), true)
592 Записывает в Buffer_FinalColor_AnyFormat[LastBufferIndex]->ClearColor значение FLinearColor::Black
593 Вызывает Buffer_FinalColor_AnyFormat[LastBufferIndex]->UpdateResourceImmediate(true)
594 Записывает в FinalColorResource значение Buffer_FinalColor_AnyFormat[LastBufferIndex]->GameThread_GetRenderTargetResource()
596 Записывает в Buffer_SceneColorBeforePost_Float[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferSceneColorBeforePostTarget"), RF_Standalone)
597 Вызывает Buffer_SceneColorBeforePost_Float[LastBufferIndex]->AddToRoot()
598 Вызывает Buffer_SceneColorBeforePost_Float[LastBufferIndex]->InitCustomFormat(1, 1, PF_FloatRGBA, true)
599 Записывает в Buffer_SceneColorBeforePost_Float[LastBufferIndex]->ClearColor значение FLinearColor::Black
600 Вызывает Buffer_SceneColorBeforePost_Float[LastBufferIndex]->UpdateResourceImmediate(true)
601 Записывает в SceneColorBeforePostResource значение Buffer_SceneColorBeforePost_Float[LastBufferIndex]->GameThread_GetRenderTargetResource()
603 Записывает в Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferSceneColorBeforeTonemapTarget"), RF_Standalone)
604 Вызывает Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex]->AddToRoot()
605 Вызывает Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex]->InitCustomFormat(1, 1, PixelInspectorSceneViewExtension->GetHDRPixelFormat(), true)
606 Записывает в Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex]->ClearColor значение FLinearColor::Black
607 Вызывает Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex]->UpdateResourceImmediate(true)
608 Записывает в SceneColorBeforeToneMapResource значение Buffer_SceneColorBeforeToneMap_Float[LastBufferIndex]->GameThread_GetRenderTargetResource()
620 Если (GBufferFormat == EGBufferFormat::Force8BitsPerChannel)
623   Записывает в Buffer_A_RGB8[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferATarget"), RF_Standalone )
624   Вызывает Buffer_A_RGB8[LastBufferIndex]->AddToRoot()
625   Вызывает Buffer_A_RGB8[LastBufferIndex]->InitCustomFormat(1, 1, PF_B8G8R8A8, true)
626   Записывает в Buffer_A_RGB8[LastBufferIndex]->ClearColor значение FLinearColor::Black
627   Вызывает Buffer_A_RGB8[LastBufferIndex]->UpdateResourceImmediate(true)
628   Записывает в BufferAResource значение Buffer_A_RGB8[LastBufferIndex]->GameThread_GetRenderTargetResource()
630   Записывает в Buffer_BCDEF_RGB8[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferBTarget"), RF_Standalone )
631   Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->AddToRoot()
632   Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->InitCustomFormat(4, 1, PF_B8G8R8A8, true)
633   Записывает в Buffer_BCDEF_RGB8[LastBufferIndex]->ClearColor значение FLinearColor::Black
634   Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->UpdateResourceImmediate(true)
635   Записывает в BufferBCDEFResource значение Buffer_BCDEF_RGB8[LastBufferIndex]->GameThread_GetRenderTargetResource()
637 Иначе
637   Если (GBufferFormat == EGBufferFormat::Default)
640     Записывает в Buffer_A_RGB10[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferATarget"), RF_Standalone )
641     Вызывает Buffer_A_RGB10[LastBufferIndex]->AddToRoot()
642     Вызывает Buffer_A_RGB10[LastBufferIndex]->InitCustomFormat(1, 1, PF_A2B10G10R10, true)
643     Записывает в Buffer_A_RGB10[LastBufferIndex]->ClearColor значение FLinearColor::Black
644     Вызывает Buffer_A_RGB10[LastBufferIndex]->UpdateResourceImmediate(true)
645     Записывает в BufferAResource значение Buffer_A_RGB10[LastBufferIndex]->GameThread_GetRenderTargetResource()
648     Записывает в Buffer_BCDEF_RGB8[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferBTarget"), RF_Standalone )
649     Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->AddToRoot()
650     Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->InitCustomFormat(4, 1, PF_B8G8R8A8, true)
651     Записывает в Buffer_BCDEF_RGB8[LastBufferIndex]->ClearColor значение FLinearColor::Black
652     Вызывает Buffer_BCDEF_RGB8[LastBufferIndex]->UpdateResourceImmediate(true)
653     Записывает в BufferBCDEFResource значение Buffer_BCDEF_RGB8[LastBufferIndex]->GameThread_GetRenderTargetResource()
655   Иначе
655     Если (GBufferFormat == EGBufferFormat::HighPrecisionNormals || GBufferFormat == EGBufferFormat::Force16BitsPerChannel)
658       Записывает в Buffer_A_Float[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferATarget"), RF_Standalone )
659       Вызывает Buffer_A_Float[LastBufferIndex]->AddToRoot()
660       Вызывает Buffer_A_Float[LastBufferIndex]->InitCustomFormat(1, 1, PF_FloatRGBA, true)
661       Записывает в Buffer_A_Float[LastBufferIndex]->ClearColor значение FLinearColor::Black
662       Вызывает Buffer_A_Float[LastBufferIndex]->UpdateResourceImmediate(true)
663       Записывает в BufferAResource значение Buffer_A_Float[LastBufferIndex]->GameThread_GetRenderTargetResource()
665       Записывает в Buffer_BCDEF_Float[LastBufferIndex] значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), TEXT("PixelInspectorBufferBTarget"), RF_Standalone )
666       Вызывает Buffer_BCDEF_Float[LastBufferIndex]->AddToRoot()
667       Вызывает Buffer_BCDEF_Float[LastBufferIndex]->InitCustomFormat(4, 1, PF_FloatRGBA, true)
668       Записывает в Buffer_BCDEF_Float[LastBufferIndex]->ClearColor значение FLinearColor::Black
669       Вызывает Buffer_BCDEF_Float[LastBufferIndex]->UpdateResourceImmediate(true)
670       Записывает в BufferBCDEFResource значение Buffer_BCDEF_Float[LastBufferIndex]->GameThread_GetRenderTargetResource()
672     Иначе
674       Вызывает checkf(0, TEXT("Unhandled gbuffer format (%i) during pixel inspector initializtion."), GBufferFormat)
677 Вызывает SceneInterface->InitializePixelInspector(FinalColorResource, SceneColorBeforePostResource, DepthResource, SceneColorBeforeToneMapResource, BufferAResource, BufferBCDEFResource, LastBufferIndex)
679 Возвращает LastBufferIndex
```

<a id="sym-1077132"></a>

## PixelInspector::SPixelInspector::ReadBackRequestData

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 682 · function

```
void PixelInspector::SPixelInspector::ReadBackRequestData()
```

AST · строки 682–847

```
684 Цикл — for (int RequestIndex = 0; RequestIndex < UE_ARRAY_COUNT(Requests); ++RequestIndex)
686   Объявляет — FPixelInspectorRequest& Request = Requests[RequestIndex];
687   Если (Request.RequestComplete == false && Request.RenderingCommandSend == true)
689     Если (Request.FrameCountAfterRenderingCommandSend >= WAIT_FRAMENUMBER_BEFOREREADING)
691       Если (Request.SourceViewportUV == FVector2f(-1, -1))
693         Переходит к следующей итерации — continue;
697       Объявляет — PixelInspectorResult PixelResult;
698       Записывает в PixelResult.ViewportUV значение FVector2D(Request.SourceViewportUV)
699       Записывает в PixelResult.ViewUniqueId значение Request.ViewId
700       Записывает в PixelResult.PreExposure значение Request.PreExposure
701       Записывает в PixelResult.OneOverPreExposure значение Request.PreExposure > 0.f ? (1.f / Request.PreExposure) : 1.f
701       Операция — ;
703       Объявляет — FTextureRenderTargetResource* RTResourceFinalColor = Buffer_FinalColor_AnyFormat[Request.BufferIndex]->GameThread_GetRenderTargetResource();
704       Объявляет — const EPixelFormat FinalColorPixelFormat = PixelInspectorSceneViewExtension->GetFinalColorPixelFormat();
705       Объявляет — const float Gamma = (FinalColorPixelFormat == PF_B8G8R8A8) ? 1.0f : PixelInspectorSceneViewExtension->GetGamma();
706       Объявляет — EPixelFormatChannelFlags ValidPixelChannels = GetPixelFormatValidChannels(FinalColorPixelFormat);
707       Объявляет — bool bHasAlphaChannel = EnumHasAnyFlags(ValidPixelChannels, EPixelFormatChannelFlags::A);
709       Объявляет — TArray<FLinearColor> BufferFinalColorValueLinear;
710       Если (RTResourceFinalColor->ReadLinearColorPixels(BufferFinalColorValueLinear) == false)
712         Вызывает BufferFinalColorValueLinear.Empty()
715       Вызывает PixelResult.DecodeFinalColor(BufferFinalColorValueLinear, Gamma, bHasAlphaChannel)
718       Объявляет — TArray<FLinearColor> BufferSceneColorValue;
719       Объявляет — FTextureRenderTargetResource* RTResourceSceneColor = Buffer_SceneColorBeforePost_Float[Request.BufferIndex]->GameThread_GetRenderTargetResource();
720       Если (RTResourceSceneColor->ReadLinearColorPixels(BufferSceneColorValue) == false)
722         Вызывает BufferSceneColorValue.Empty()
724       Вызывает PixelResult.DecodeSceneColorBeforePostProcessing(BufferSceneColorValue)
726       Если (Buffer_Depth_Float[Request.BufferIndex] != nullptr)
728         Объявляет — TArray<FLinearColor> BufferDepthValue;
729         Объявляет — FTextureRenderTargetResource* RTResourceDepth = Buffer_Depth_Float[Request.BufferIndex]->GameThread_GetRenderTargetResource();
730         Если (RTResourceDepth->ReadLinearColorPixels(BufferDepthValue) == false)
732           Вызывает BufferDepthValue.Empty()
734         Вызывает PixelResult.DecodeDepth(BufferDepthValue)
737       Объявляет — TArray<FLinearColor> BufferSceneColorBeforeToneMapValue;
738       Объявляет — FTextureRenderTargetResource* RTResourceSceneColorBeforeTonemap = Buffer_SceneColorBeforeToneMap_Float[Request.BufferIndex]->GameThread_GetRenderTargetResource();
739       Если (RTResourceSceneColorBeforeTonemap->ReadLinearColorPixels(BufferSceneColorBeforeToneMapValue) == false)
741         Вызывает BufferSceneColorBeforeToneMapValue.Empty()
744       Объявляет — const EPixelFormat HDRPixelFormat = PixelInspectorSceneViewExtension->GetHDRPixelFormat();
745       Записывает в ValidPixelChannels значение GetPixelFormatValidChannels(HDRPixelFormat)
746       Записывает в bHasAlphaChannel значение EnumHasAnyFlags(ValidPixelChannels, EPixelFormatChannelFlags::A)
747       Вызывает PixelResult.DecodeSceneColorBeforeToneMap(BufferSceneColorBeforeToneMapValue, bHasAlphaChannel)
749       Если (Request.GBufferPrecision == EGBufferFormat::Force8BitsPerChannel)
751         Объявляет — TArray<FColor> BufferAValue;
752         Объявляет — FTextureRenderTargetResource* RTResourceA = Buffer_A_RGB8[Request.BufferIndex]->GameThread_GetRenderTargetResource();
753         Если (RTResourceA->ReadPixels(BufferAValue) == false)
755           Вызывает BufferAValue.Empty()
758         Объявляет — TArray<FColor> BufferBCDEFValue;
759         Объявляет — FTextureRenderTargetResource* RTResourceBCDEF = Buffer_BCDEF_RGB8[Request.BufferIndex]->GameThread_GetRenderTargetResource();
760         Если (RTResourceA->ReadPixels(BufferBCDEFValue) == false)
762           Вызывает BufferBCDEFValue.Empty()
765         Вызывает PixelResult.DecodeBufferData(BufferAValue, BufferBCDEFValue, Request.AllowStaticLighting)
767       Иначе
767         Если (Request.GBufferPrecision == EGBufferFormat::Default)
770           Объявляет — TArray<FLinearColor> BufferAValue;
771           Объявляет — FTextureRenderTargetResource* RTResourceA = Buffer_A_RGB10[Request.BufferIndex]->GameThread_GetRenderTargetResource();
772           Если (RTResourceA->ReadLinearColorPixels(BufferAValue) == false)
774             Вызывает BufferAValue.Empty()
777           Объявляет — TArray<FColor> BufferBCDEFValue;
778           Объявляет — FTextureRenderTargetResource* RTResourceBCDEF = Buffer_BCDEF_RGB8[Request.BufferIndex]->GameThread_GetRenderTargetResource();
779           Если (RTResourceBCDEF->ReadPixels(BufferBCDEFValue) == false)
781             Вызывает BufferBCDEFValue.Empty()
783           Вызывает PixelResult.DecodeBufferData(BufferAValue, BufferBCDEFValue, Request.AllowStaticLighting)
785         Иначе
785           Если (Request.GBufferPrecision == EGBufferFormat::HighPrecisionNormals || Request.GBufferPrecision == EGBufferFormat::Force16BitsPerChannel)
788             Объявляет — TArray<FFloat16Color> BufferAValue;
789             Объявляет — FTextureRenderTargetResource* RTResourceA = Buffer_A_Float[Request.BufferIndex]->GameThread_GetRenderTargetResource();
790             Если (RTResourceA->ReadFloat16Pixels(BufferAValue) == false)
792               Вызывает BufferAValue.Empty()
795             Объявляет — TArray<FFloat16Color> BufferBCDEFValue;
796             Объявляет — FTextureRenderTargetResource* RTResourceBCDEF = Buffer_BCDEF_Float[Request.BufferIndex]->GameThread_GetRenderTargetResource();
797             Если (RTResourceA->ReadFloat16Pixels(BufferBCDEFValue) == false)
799               Вызывает BufferBCDEFValue.Empty()
801             Вызывает PixelResult.DecodeBufferData(BufferAValue, BufferBCDEFValue, Request.AllowStaticLighting)
803           Иначе
805             Вызывает checkf(0, TEXT("Unhandled gbuffer format (%i) during pixel inspector readback."), Request.GBufferPrecision)
808       Вызывает AccumulationResult.Add(PixelResult)
809       Вызывает ReleaseBuffers(RequestIndex)
810       Записывает в Request.RequestComplete значение true
811       Записывает в Request.RenderingCommandSend значение true
812       Записывает в Request.FrameCountAfterRenderingCommandSend значение 0
813       Записывает в Request.RequestTickSinceCreation значение 0
815     Иначе
817       Операция — Requests[RequestIndex].FrameCountAfterRenderingCommandSend++
820   Иначе
820     Если (Requests[RequestIndex].RequestComplete == false)
822       Операция — Requests[RequestIndex].RequestTickSinceCreation++
823       Если (Requests[RequestIndex].RequestTickSinceCreation > PIXEL_INSPECTOR_REQUEST_TIMEOUT)
825         Вызывает ReleaseBuffers(RequestIndex)
826         Записывает в Requests[RequestIndex].RequestComplete значение true
827         Записывает в Requests[RequestIndex].RenderingCommandSend значение true
828         Записывает в Requests[RequestIndex].FrameCountAfterRenderingCommandSend значение 0
829         Записывает в Requests[RequestIndex].RequestTickSinceCreation значение 0
833 Если (AccumulationResult.Num() > 0)
835   Если (DisplayResult == nullptr)
837     Записывает в DisplayResult значение NewObject<UPixelInspectorView>(GetTransientPackage(), FName(TEXT("PixelInspectorDisplay")), RF_Standalone)
838     Вызывает DisplayResult->AddToRoot()
840   Вызывает DisplayResult->SetFromResult(AccumulationResult[0])
841   Вызывает DisplayDetailsView->SetObject(DisplayResult, true)
842   Записывает в LastViewportInspectionPosition.X значение AccumulationResult[0].ViewportUV.X * LastViewportInspectionSize.X
843   Записывает в LastViewportInspectionPosition.Y значение AccumulationResult[0].ViewportUV.Y * LastViewportInspectionSize.Y
844   Записывает в LastViewportId значение AccumulationResult[0].ViewUniqueId
845   Вызывает AccumulationResult.RemoveAt(0)
```

<a id="sym-1077133"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::FPixelInspectorSceneViewExtension

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 849 · function

```
PixelInspector::FPixelInspectorSceneViewExtension::FPixelInspectorSceneViewExtension(const FAutoRegister & AutoRegister)
```

AST · строки 849–857

```
850 Инициализирует — : FSceneViewExtensionBase(AutoRegister)
852 Записывает в FinalColorPixelFormat значение PF_B8G8R8A8
853 Записывает в HDRPixelFormat значение PF_FloatRGBA
856 Записывает в FinalColorGamma значение DEFAULT_DISPLAY_GAMMA
```

<a id="sym-1077134"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::BeginRenderViewFamily

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 859 · function

```
void PixelInspector::FPixelInspectorSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

AST · строки 859–877

```
861 Объявляет — bool bAnyUsePixelInspector = false;
862 Перебор — for (const FSceneView* View : InViewFamily.Views)
864   Если (View->bUsePixelInspector)
866     Записывает в bAnyUsePixelInspector значение true
867     Выходит из ближайшего цикла или switch — break;
871 Если (bAnyUsePixelInspector)
873   Объявляет — const float DisplayGamma = InViewFamily.RenderTarget->GetDisplayGamma();
875   Записывает в FinalColorGamma значение (InViewFamily.EngineShowFlags.Tonemapper == 0) ? DEFAULT_DISPLAY_GAMMA : DisplayGamma
```

<a id="sym-1077135"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::SubscribeToPostProcessingPass

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 879 · function

```
void PixelInspector::FPixelInspectorSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 879–893

```
881 Если (View.bUsePixelInspector)
883   Если (PassId == EPostProcessingPass::FXAA)
885     Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FPixelInspectorSceneViewExtension::PostProcessPassAfterFxaa_RenderThread))
888   Если (PassId == EPostProcessingPass::MotionBlur)
890     Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FPixelInspectorSceneViewExtension::PostProcessPassAfterMotionBlur_RenderThread))
```

<a id="sym-1077136"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterFxaa_RenderThread

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 895 · function

```
FScreenPassTexture PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterFxaa_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 895–900

```
897 Записывает в FinalColorPixelFormat значение InOutInputs.Textures[(uint32)EPostProcessMaterialInput::SceneColor].TextureSRV->Desc.Texture->Desc.Format
899 Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-1077137"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterMotionBlur_RenderThread

Source/Editor/PixelInspector/Private/PixelInspector.cpp, строка 902 · function

```
FScreenPassTexture PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterMotionBlur_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 902–907

```
904 Записывает в HDRPixelFormat значение InOutInputs.Textures[(uint32)EPostProcessMaterialInput::SceneColor].TextureSRV->Desc.Texture->Desc.Format
906 Возвращает InOutInputs.ReturnUntouchedSceneColorForPostProcessing(GraphBuilder)
```

<a id="sym-1077138"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::FPixelInspectorSceneViewExtension

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 29 · prototype

```
PixelInspector::FPixelInspectorSceneViewExtension::FPixelInspectorSceneViewExtension(const FAutoRegister & AutoRegister)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077133)

<a id="sym-1077139"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::BeginRenderViewFamily

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 33 · prototype

```
void PixelInspector::FPixelInspectorSceneViewExtension::BeginRenderViewFamily(FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077134)

<a id="sym-1077140"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::SubscribeToPostProcessingPass

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 34 · prototype

```
void PixelInspector::FPixelInspectorSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077135)

<a id="sym-1077141"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterFxaa_RenderThread

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 37 · prototype

```
FScreenPassTexture PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterFxaa_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077136)

<a id="sym-1077142"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterMotionBlur_RenderThread

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 38 · prototype

```
FScreenPassTexture PixelInspector::FPixelInspectorSceneViewExtension::PostProcessPassAfterMotionBlur_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077137)

<a id="sym-1077143"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::GetFinalColorPixelFormat

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 39 · function

```
const EPixelFormat PixelInspector::FPixelInspectorSceneViewExtension::GetFinalColorPixelFormat() const
```

AST · строки 39–39

```
39 Возвращает FinalColorPixelFormat
```

<a id="sym-1077144"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::GetHDRPixelFormat

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 40 · function

```
const EPixelFormat PixelInspector::FPixelInspectorSceneViewExtension::GetHDRPixelFormat() const
```

AST · строки 40–40

```
40 Возвращает HDRPixelFormat
```

<a id="sym-1077145"></a>

## PixelInspector::FPixelInspectorSceneViewExtension::GetGamma

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 41 · function

```
const float PixelInspector::FPixelInspectorSceneViewExtension::GetGamma() const
```

AST · строки 41–41

```
41 Возвращает FinalColorGamma
```

<a id="sym-1077146"></a>

## PixelInspector::SPixelInspector::SPixelInspector

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 58 · prototype

```
PixelInspector::SPixelInspector::SPixelInspector()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077106)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1077147"></a>

## PixelInspector::SPixelInspector::~SPixelInspector

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 61 · prototype

```
PixelInspector::SPixelInspector::~SPixelInspector()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077107)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1077148"></a>

## PixelInspector::SPixelInspector::ReleaseRessource

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 64 · prototype

```
void PixelInspector::SPixelInspector::ReleaseRessource()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077110)

Комментарий исходника

```
Release all the ressource
```

<a id="sym-1077149"></a>

## PixelInspector::SPixelInspector::SLATE_BEGIN_ARGS

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 66 · function

```
PixelInspector::SPixelInspector::SLATE_BEGIN_ARGS(SPixelInspector)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1077150"></a>

## PixelInspector::SPixelInspector::SLATE_END_ARGS

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 67 · prototype

```
PixelInspector::SPixelInspector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1077151"></a>

## PixelInspector::SPixelInspector::Tick

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 75 · prototype

```
void PixelInspector::SPixelInspector::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077128)

Комментарий исходника

```
~ Begin SCompoundWidget Interface
```

<a id="sym-1077152"></a>

## PixelInspector::SPixelInspector::OnApplicationPreInputKeyDownListener

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 78 · prototype

```
void PixelInspector::SPixelInspector::OnApplicationPreInputKeyDownListener(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077108)

<a id="sym-1077153"></a>

## PixelInspector::SPixelInspector::OnWindowClosed

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 79 · prototype

```
void PixelInspector::SPixelInspector::OnWindowClosed()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077109)

<a id="sym-1077154"></a>

## PixelInspector::SPixelInspector::HandleTogglePixelInspectorEnableButton

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 82 · prototype

```
FReply PixelInspector::SPixelInspector::HandleTogglePixelInspectorEnableButton()
```

Комментарий исходника

```
Button handlers
```

<a id="sym-1077155"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonText

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 83 · prototype

```
FText PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonText() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077116)

<a id="sym-1077156"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonTooltipText

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 84 · prototype

```
FText PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonTooltipText() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077117)

<a id="sym-1077157"></a>

## PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonBrush

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 85 · prototype

```
const FSlateBrush * PixelInspector::SPixelInspector::GetPixelInspectorEnableButtonBrush() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077118)

<a id="sym-1077158"></a>

## PixelInspector::SPixelInspector::GetCurrentViewportId

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 88 · function

```
TOptional<uint32> PixelInspector::SPixelInspector::GetCurrentViewportId() const
```

AST · строки 88–88

```
88 Возвращает LastViewportId
```

<a id="sym-1077159"></a>

## PixelInspector::SPixelInspector::GetCurrentCoordinate

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 89 · function

```
FIntPoint PixelInspector::SPixelInspector::GetCurrentCoordinate() const
```

AST · строки 89–89

```
89 Возвращает LastViewportInspectionPosition
```

<a id="sym-1077160"></a>

## PixelInspector::SPixelInspector::GetCurrentCoordinateX

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 90 · function

```
TOptional<int32> PixelInspector::SPixelInspector::GetCurrentCoordinateX() const
```

AST · строки 90–90

```
90 Возвращает LastViewportInspectionPosition.X
```

<a id="sym-1077161"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateX

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 91 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateX(int32 NewValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077120)

<a id="sym-1077162"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateXCommit

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 92 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateXCommit(int32 NewValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077119)

<a id="sym-1077163"></a>

## PixelInspector::SPixelInspector::GetCurrentCoordinateY

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 93 · function

```
TOptional<int32> PixelInspector::SPixelInspector::GetCurrentCoordinateY() const
```

AST · строки 93–93

```
93 Возвращает LastViewportInspectionPosition.Y
```

<a id="sym-1077164"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateY

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 94 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateY(int32 NewValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077122)

<a id="sym-1077165"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinateYCommit

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 95 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentCoordinateYCommit(int32 NewValue,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077121)

<a id="sym-1077166"></a>

## PixelInspector::SPixelInspector::GetMaxCoordinateX

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 96 · prototype

```
TOptional<int32> PixelInspector::SPixelInspector::GetMaxCoordinateX() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077124)

<a id="sym-1077167"></a>

## PixelInspector::SPixelInspector::GetMaxCoordinateY

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 97 · prototype

```
TOptional<int32> PixelInspector::SPixelInspector::GetMaxCoordinateY() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077125)

<a id="sym-1077168"></a>

## PixelInspector::SPixelInspector::IsPixelInspectorEnable

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 101 · function

```
bool PixelInspector::SPixelInspector::IsPixelInspectorEnable() const
```

AST · строки 101–101

```
101 Возвращает bIsPixelInspectorEnable
```

<a id="sym-1077169"></a>

## PixelInspector::SPixelInspector::SetCurrentCoordinate

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 103 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentCoordinate(FIntPoint NewCoordinate,bool ReleaseAllRequest)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077123)

<a id="sym-1077170"></a>

## PixelInspector::SPixelInspector::SetViewportInformation

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 105 · function

```
void PixelInspector::SPixelInspector::SetViewportInformation(int32 ViewportUniqueId,FIntPoint ViewportSize)
```

AST · строки 105–105

```
105 Записывает в LastViewportId значение ViewportUniqueId
105 Записывает в LastViewportInspectionSize значение ViewportSize
```

<a id="sym-1077171"></a>

## PixelInspector::SPixelInspector::CreatePixelInspectorRequest

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 116 · prototype

```
void PixelInspector::SPixelInspector::CreatePixelInspectorRequest(FVector2D InspectViewportUV,int32 viewportUniqueId,FSceneInterface * SceneInterface,bool bInGameViewMode,float InPreExposure)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077129)

Комментарий исходника

```
Create a request and the associate buffers

ScreenPosition: This is the viewport coordinate in 2D of the pixel to analyze
viewportUniqueId: The id of the view (FSceneView::State::GetViewKey) we want to capture the pixel, ScreenPosition has to come from this viewport
SceneInterface: The interface to set the data for the next render frame.
bInGameViewMode: Whether the next render frame is a game view.
InPreExposure: The preexposure for the next render frame.
```

<a id="sym-1077172"></a>

## PixelInspector::SPixelInspector::ReadBackRequestData

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 124 · prototype

```
void PixelInspector::SPixelInspector::ReadBackRequestData()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077132)

Комментарий исходника

```
Look if there is some request ready to be read and retrieve the value.
If there is a request that are ready it will read the gpu buffer to get the value
and store the result.
The request will be configure to be available again and the buffers will be release.
```

<a id="sym-1077173"></a>

## PixelInspector::SPixelInspector::CreateRequestBuffer

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 137 · prototype

```
int32 PixelInspector::SPixelInspector::CreateRequestBuffer(FSceneInterface * SceneInterface,const int32 GBufferFormat,bool bInGameViewMode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077131)

Комментарий исходника

```
Create the necessary rendertarget buffers for a request and set the render scene data.
First created buffer (1x1) is for the normal (GBufferA) which can be of the following format: PF_FloatRGBA PF_B8G8R8A8 or PF_A2B10G10R10, depending on the precision settings
Second created buffer (1x4) is for the other data (GBuffer B, C, D and E) which can be of the following format: PF_FloatRGBA or PF_B8G8R8A8, depending on the precision settings

GBufferFormat: 0(Low RGB8), 1 (default), 5(float)

Return a unique Index to allow the request to know how to find them in the FPixelInspectorData at the post process time when sending the read buffer graphic commands.
```

<a id="sym-1077174"></a>

## PixelInspector::SPixelInspector::ReleaseBuffers

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 142 · prototype

```
void PixelInspector::SPixelInspector::ReleaseBuffers(int32 BufferIndex)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077130)

Комментарий исходника

```
Release all Ubuffer with the BufferIndex so the garbage collector will destroy them.
```

<a id="sym-1077175"></a>

## PixelInspector::SPixelInspector::OnLevelActorDeleted

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 144 · prototype

```
void PixelInspector::SPixelInspector::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077112)

<a id="sym-1077176"></a>

## PixelInspector::SPixelInspector::OnRedrawViewport

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 146 · prototype

```
void PixelInspector::SPixelInspector::OnRedrawViewport(bool bInvalidateHitProxies)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077113)

<a id="sym-1077177"></a>

## PixelInspector::SPixelInspector::SetCurrentViewportInRealtime

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 151 · prototype

```
void PixelInspector::SPixelInspector::SetCurrentViewportInRealtime()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077126)

Комментарий исходника

```
Use by the Coordinate mode only, this change the realtime state of the viewport if the state is not true
```

<a id="sym-1077178"></a>

## PixelInspector::SPixelInspector::SetPixelInspectorState

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 153 · prototype

```
void PixelInspector::SPixelInspector::SetPixelInspectorState(bool bInIsPixelInspectorEnabled)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077127)

<a id="sym-1077179"></a>

## PixelInspector::SPixelInspector::ReleaseAllRequests

Source/Editor/PixelInspector/Private/PixelInspector.h, строка 157 · prototype

```
void PixelInspector::SPixelInspector::ReleaseAllRequests()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077111)

<a id="sym-1077180"></a>

## FPixelInspectorDetailsCustomization::FPixelInspectorDetailsCustomization

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 38 · function

```
FPixelInspectorDetailsCustomization::FPixelInspectorDetailsCustomization()
```

Выполняет присваивание CachedDetailBuilder из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в CachedDetailBuilder значение nullptr
```

<a id="sym-1077181"></a>

## FPixelInspectorDetailsCustomization::MakeInstance

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 43 · function

```
TSharedRef<IDetailCustomization> FPixelInspectorDetailsCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FPixelInspectorDetailsCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает MakeShareable(new FPixelInspectorDetailsCustomization)
```

<a id="sym-1077182"></a>

## FPixelInspectorDetailsCustomization::GetGridColorContext

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 48 · function

```
TSharedRef<SHorizontalBox> FPixelInspectorDetailsCustomization::GetGridColorContext()
```

AST · строки 48–75

```
50 Объявляет — TSharedRef<SHorizontalBox> HorizontalMainGrid = SNew(SHorizontalBox);
51 Цикл — for (int32 ColumnIndex = 0; ColumnIndex < FinalColorContextGridSize; ++ColumnIndex)
53   Объявляет — TSharedRef<SVerticalBox> VerticalColumn = SNew(SVerticalBox);
54   Цикл — for (int32 RowIndex = 0; RowIndex < FinalColorContextGridSize; ++RowIndex)
56     Операция — VerticalColumn->AddSlot() .AutoHeight() .Padding(0.0f, 2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ CreateColorCell(RowIndex, ColumnIndex, PixelInspectorView->FinalColorContext[ColumnIndex + RowIndex*FinalColorContextGridSize]) ]
65   Операция — HorizontalMainGrid->AddSlot() .AutoWidth() .Padding(2.0f, 2.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ VerticalColumn ]
74 Возвращает HorizontalMainGrid
```

<a id="sym-1077183"></a>

## FPixelInspectorDetailsCustomization::HandleColorCellMouseButtonDown

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 77 · function

```
FReply FPixelInspectorDetailsCustomization::HandleColorCellMouseButtonDown(const FGeometry &,const FPointerEvent &,int32 RowIndex,int32 ColumnIndex)
```

AST · строки 77–109

```
80 Если (RowIndex < 0 || RowIndex > FinalColorContextGridSize || ColumnIndex < 0 || ColumnIndex > FinalColorContextGridSize)
82   Возвращает FReply::Handled()
84 Объявляет — int32 DeltaX = ColumnIndex - FMath::FloorToInt((float)FinalColorContextGridSize / 2.0f);
85 Объявляет — int32 DeltaY = RowIndex - FMath::FloorToInt((float)FinalColorContextGridSize / 2.0f);
87 Если (DeltaX == 0 && DeltaY == 0)
88   Возвращает FReply::Handled()
90 Объявляет — FPixelInspectorModule& PixelInspectorModule = FModuleManager::LoadModuleChecked<FPixelInspectorModule>(TEXT("PixelInspectorModule"));
91 Объявляет — FIntPoint InspectViewportPos = FIntPoint(-1, -1);
92 Объявляет — uint32 CoordinateViewportId = 0;
93 Вызывает PixelInspectorModule.GetCoordinatePosition(InspectViewportPos, CoordinateViewportId)
94 Если (InspectViewportPos == FIntPoint(-1, -1))
95   Возвращает FReply::Handled()
97 Обновляет InspectViewportPos.X операцией += с DeltaX
98 Обновляет InspectViewportPos.Y операцией += с DeltaY
99 Если (InspectViewportPos.X < 0 || InspectViewportPos.Y < 0)
100   Возвращает FReply::Handled()
102 Объявляет — bool IsInspectorActive = PixelInspectorModule.IsPixelInspectorEnable();
103 Если (!IsInspectorActive)
105   Вызывает PixelInspectorModule.ActivateCoordinateMode()
107 Вызывает PixelInspectorModule.SetCoordinatePosition(InspectViewportPos, true)
108 Возвращает FReply::Handled()
```

<a id="sym-1077184"></a>

## FPixelInspectorDetailsCustomization::CreateColorCell

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 111 · function

```
TSharedRef<SColorBlock> FPixelInspectorDetailsCustomization::CreateColorCell(int32 RowIndex,int32 ColumnIndex,const FLinearColor & CellColor)
```

AST · строки 111–119

```
113 Объявляет — int32 SquareSize = FMath::FloorToInt(80.0f / (float)FinalColorContextGridSize);
114 Возвращает SNew(SColorBlock) .Color(CellColor) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .Size(FVector2D(SquareSize, SquareSize)) .OnMouseButtonDown(this, &FPixelInspectorDetailsCustomization::HandleColorCellMouseButtonDown, RowIndex, ColumnIndex)
```

<a id="sym-1077185"></a>

## FPixelInspectorDetailsCustomization::CustomizeDetails

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.cpp, строка 121 · function

```
void FPixelInspectorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 121–261

```
123 Записывает в CachedDetailBuilder значение &DetailBuilder
124 Объявляет — TArray<TWeakObjectPtr<UObject>> EditingObjects;
125 Вызывает DetailBuilder.GetObjectsBeingCustomized(EditingObjects)
126 Вызывает check(EditingObjects.Num() == 1)
128 Записывает в PixelInspectorView значение Cast<UPixelInspectorView>(EditingObjects[0].Get())
130 Объявляет — IDetailCategoryBuilder& FinalColorCategory = DetailBuilder.EditCategory("FinalColor", FText::GetEmpty());
131 Если (PixelInspectorView.IsValid() )
133   Объявляет — FDetailWidgetRow& MergeRow = FinalColorCategory.AddCustomRow(LOCTEXT("FinalColorContextArray", "Context Color")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ContextColorRowTitle", "Context Colors")) ];
140   Операция — MergeRow.ValueContent() [ GetGridColorContext() ]
148 Объявляет — TSharedRef<IPropertyHandle> SubSurfaceColorProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, SubSurfaceColor));
149 Объявляет — TSharedRef<IPropertyHandle> SubSurfaceProfileProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, SubsurfaceProfile));
150 Объявляет — TSharedRef<IPropertyHandle> OpacityProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, Opacity));
151 Объявляет — TSharedRef<IPropertyHandle> ClearCoatProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, ClearCoat));
152 Объявляет — TSharedRef<IPropertyHandle> ClearCoatRoughnessProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, ClearCoatRoughness));
153 Объявляет — TSharedRef<IPropertyHandle> WorldNormalProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, WorldNormal));
154 Объявляет — TSharedRef<IPropertyHandle> BackLitProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, BackLit));
155 Объявляет — TSharedRef<IPropertyHandle> ClothProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, Cloth));
156 Объявляет — TSharedRef<IPropertyHandle> EyeTangentProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, EyeTangent));
157 Объявляет — TSharedRef<IPropertyHandle> IrisMaskProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, IrisMask));
158 Объявляет — TSharedRef<IPropertyHandle> IrisDistanceProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPixelInspectorView, IrisDistance));
160 Объявляет — EMaterialShadingModel MaterialShadingModel = PixelInspectorView->MaterialShadingModel;
161 Выбор ветви — switch (MaterialShadingModel)
163   Ветка MSM_DefaultLit
164   Ветка MSM_SingleLayerWater
165   Ветка MSM_ThinTranslucent
166   Ветка MSM_Unlit
168     Вызывает DetailBuilder.HideProperty(SubSurfaceColorProp)
169     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
170     Вызывает DetailBuilder.HideProperty(OpacityProp)
171     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
172     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
173     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
174     Вызывает DetailBuilder.HideProperty(BackLitProp)
175     Вызывает DetailBuilder.HideProperty(ClothProp)
176     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
177     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
178     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка MSM_Subsurface
182   Ветка MSM_PreintegratedSkin
183   Ветка MSM_TwoSidedFoliage
185     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
186     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
187     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
188     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
189     Вызывает DetailBuilder.HideProperty(BackLitProp)
190     Вызывает DetailBuilder.HideProperty(ClothProp)
191     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
192     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
193     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка MSM_SubsurfaceProfile
198     Вызывает DetailBuilder.HideProperty(SubSurfaceColorProp)
199     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
200     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
201     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
202     Вызывает DetailBuilder.HideProperty(BackLitProp)
203     Вызывает DetailBuilder.HideProperty(ClothProp)
204     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
205     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
206     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
208     Выходит из ближайшего цикла или switch — break;
209   Ветка MSM_ClearCoat
211     Вызывает DetailBuilder.HideProperty(SubSurfaceColorProp)
212     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
213     Вызывает DetailBuilder.HideProperty(OpacityProp)
214     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
215     Вызывает DetailBuilder.HideProperty(BackLitProp)
216     Вызывает DetailBuilder.HideProperty(ClothProp)
217     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
218     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
219     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
221     Выходит из ближайшего цикла или switch — break;
222   Ветка MSM_Hair
224     Вызывает DetailBuilder.HideProperty(SubSurfaceColorProp)
225     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
226     Вызывает DetailBuilder.HideProperty(OpacityProp)
227     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
228     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
229     Вызывает DetailBuilder.HideProperty(ClothProp)
230     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
231     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
232     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
234     Выходит из ближайшего цикла или switch — break;
235   Ветка MSM_Cloth
237     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
238     Вызывает DetailBuilder.HideProperty(OpacityProp)
239     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
240     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
241     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
242     Вызывает DetailBuilder.HideProperty(BackLitProp)
243     Вызывает DetailBuilder.HideProperty(EyeTangentProp)
244     Вызывает DetailBuilder.HideProperty(IrisMaskProp)
245     Вызывает DetailBuilder.HideProperty(IrisDistanceProp)
247     Выходит из ближайшего цикла или switch — break;
248   Ветка MSM_Eye
250     Вызывает DetailBuilder.HideProperty(SubSurfaceColorProp)
251     Вызывает DetailBuilder.HideProperty(SubSurfaceProfileProp)
252     Вызывает DetailBuilder.HideProperty(OpacityProp)
253     Вызывает DetailBuilder.HideProperty(ClearCoatProp)
254     Вызывает DetailBuilder.HideProperty(ClearCoatRoughnessProp)
255     Вызывает DetailBuilder.HideProperty(WorldNormalProp)
256     Вызывает DetailBuilder.HideProperty(BackLitProp)
257     Вызывает DetailBuilder.HideProperty(ClothProp)
259     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1077186"></a>

## FPixelInspectorDetailsCustomization::MakeInstance

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> FPixelInspectorDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077181)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1077187"></a>

## FPixelInspectorDetailsCustomization::CustomizeDetails

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 26 · prototype

```
void FPixelInspectorDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077185)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1077188"></a>

## FPixelInspectorDetailsCustomization::HandleColorCellMouseButtonDown

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 34 · prototype

```
FReply FPixelInspectorDetailsCustomization::HandleColorCellMouseButtonDown(const FGeometry &,const FPointerEvent &,int32 RowIndex,int32 ColumnIndex)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077183)

<a id="sym-1077189"></a>

## FPixelInspectorDetailsCustomization::GetGridColorContext

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 36 · prototype

```
TSharedRef<SHorizontalBox> FPixelInspectorDetailsCustomization::GetGridColorContext()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077182)

<a id="sym-1077190"></a>

## FPixelInspectorDetailsCustomization::CreateColorCell

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 37 · prototype

```
TSharedRef<SColorBlock> FPixelInspectorDetailsCustomization::CreateColorCell(int32 RowIndex,int32 ColumnIndex,const FLinearColor & CellColor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077184)

<a id="sym-1077191"></a>

## FPixelInspectorDetailsCustomization::FPixelInspectorDetailsCustomization

Source/Editor/PixelInspector/Private/PixelInspectorDetailsCustomization.h, строка 40 · prototype

```
FPixelInspectorDetailsCustomization::FPixelInspectorDetailsCustomization()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077180)

Комментарий исходника

```
Use MakeInstance to create an instance of this class
```

<a id="sym-1077192"></a>

## FPixelInspectorModule::StartupModule

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 16 · function

```
void FPixelInspectorModule::StartupModule()
```

AST · строки 16–20

```
18 Записывает в HPixelInspectorWindow значение nullptr
19 Записывает в bHasRegisteredTabSpawners значение false
```

<a id="sym-1077193"></a>

## FPixelInspectorModule::ShutdownModule

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 22 · function

```
void FPixelInspectorModule::ShutdownModule()
```

Передаёт управление FPixelInspectorStyle::Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FPixelInspectorStyle::Shutdown()
```

<a id="sym-1077194"></a>

## FPixelInspectorModule::CreatePixelInspectorWidget

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 27 · function

```
TSharedRef<SWidget> FPixelInspectorModule::CreatePixelInspectorWidget()
```

AST · строки 27–31

```
29 Вызывает SAssignNew(HPixelInspectorWindow, PixelInspector::SPixelInspector)
30 Возвращает HPixelInspectorWindow->AsShared()
```

<a id="sym-1077195"></a>

## FPixelInspectorModule::ActivateCoordinateMode

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 33 · function

```
void FPixelInspectorModule::ActivateCoordinateMode()
```

AST · строки 33–38

```
35 Если (!HPixelInspectorWindow.IsValid())
36   Завершает вызов без значения
37 Вызывает HPixelInspectorWindow->HandleTogglePixelInspectorEnableButton()
```

<a id="sym-1077196"></a>

## FPixelInspectorModule::IsPixelInspectorEnable

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 40 · function

```
bool FPixelInspectorModule::IsPixelInspectorEnable()
```

AST · строки 40–45

```
42 Если (!HPixelInspectorWindow.IsValid())
43   Возвращает false
44 Возвращает HPixelInspectorWindow->IsPixelInspectorEnable()
```

<a id="sym-1077197"></a>

## FPixelInspectorModule::GetCoordinatePosition

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 47 · function

```
void FPixelInspectorModule::GetCoordinatePosition(FIntPoint & InspectViewportCoordinate,uint32 & InspectViewportId)
```

AST · строки 47–54

```
49 Записывает в InspectViewportCoordinate значение FIntPoint(-1, -1)
50 Если (!HPixelInspectorWindow.IsValid())
51   Завершает вызов без значения
52 Записывает в InspectViewportId значение HPixelInspectorWindow->GetCurrentViewportId().GetValue()
53 Записывает в InspectViewportCoordinate значение HPixelInspectorWindow->GetCurrentCoordinate()
```

<a id="sym-1077198"></a>

## FPixelInspectorModule::SetCoordinatePosition

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 56 · function

```
void FPixelInspectorModule::SetCoordinatePosition(FIntPoint & InspectViewportCoordinate,bool ReleaseAllRequest)
```

AST · строки 56–61

```
58 Если (!HPixelInspectorWindow.IsValid())
59   Завершает вызов без значения
60 Вызывает HPixelInspectorWindow->SetCurrentCoordinate(InspectViewportCoordinate, ReleaseAllRequest)
```

<a id="sym-1077199"></a>

## FPixelInspectorModule::GetViewportRealtime

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 63 · function

```
bool FPixelInspectorModule::GetViewportRealtime(int32 ViewportUid,bool IsCurrentlyRealtime,bool IsMouseInsideViewport)
```

AST · строки 63–87

```
65 Объявляет — bool bContainsOriginalValue = OriginalViewportStates.Contains(ViewportUid);
66 Если (IsMouseInsideViewport)
68   Объявляет — bool bIsPixelInspectorEnable = IsPixelInspectorEnable();
69   Если (!bContainsOriginalValue && bIsPixelInspectorEnable)
71     Вызывает OriginalViewportStates.Add(ViewportUid, IsCurrentlyRealtime)
73   Иначе
73     Если (bContainsOriginalValue && !bIsPixelInspectorEnable)
75       Возвращает OriginalViewportStates.FindAndRemoveChecked(ViewportUid)
77   Возвращает bIsPixelInspectorEnable ? true : IsCurrentlyRealtime
79 Иначе
81   Если (bContainsOriginalValue)
83     Возвращает OriginalViewportStates.FindAndRemoveChecked(ViewportUid)
86 Возвращает IsCurrentlyRealtime
```

<a id="sym-1077200"></a>

## FPixelInspectorModule::CreatePixelInspectorRequest

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 89 · function

```
void FPixelInspectorModule::CreatePixelInspectorRequest(FVector2D InspectViewportUV,int32 ViewportUniqueId,FSceneInterface * SceneInterface,bool bInGameViewMode,float InPreExposure)
```

AST · строки 89–96

```
91 Если (HPixelInspectorWindow.IsValid() == false)
93   Завершает вызов без значения
95 Вызывает HPixelInspectorWindow->CreatePixelInspectorRequest(InspectViewportUV, ViewportUniqueId, SceneInterface, bInGameViewMode, InPreExposure)
```

<a id="sym-1077201"></a>

## FPixelInspectorModule::SetViewportInformation

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 98 · function

```
void FPixelInspectorModule::SetViewportInformation(int32 ViewportUniqueId,FIntPoint ViewportSize)
```

AST · строки 98–105

```
100 Если (HPixelInspectorWindow.IsValid() == false)
102   Завершает вызов без значения
104 Вызывает HPixelInspectorWindow->SetViewportInformation(ViewportUniqueId, ViewportSize)
```

<a id="sym-1077202"></a>

## FPixelInspectorModule::ReadBackSync

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 107 · function

```
void FPixelInspectorModule::ReadBackSync()
```

AST · строки 107–114

```
109 Если (HPixelInspectorWindow.IsValid() == false)
111   Завершает вызов без значения
113 Вызывает HPixelInspectorWindow->ReadBackRequestData()
```

<a id="sym-1077203"></a>

## FPixelInspectorModule::OnTabClosed

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 116 · function

```
void FPixelInspectorModule::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 116–122

```
118 Если (HPixelInspectorWindow.IsValid())
120   Вызывает HPixelInspectorWindow->OnWindowClosed()
```

<a id="sym-1077204"></a>

## FPixelInspectorModule::RegisterTabSpawner

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 124 · function

```
void FPixelInspectorModule::RegisterTabSpawner(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

AST · строки 124–154

```
126 Вызывает LLM_SCOPE_BYNAME(TEXT("PixelInspector"))
127 Если (bHasRegisteredTabSpawners)
129   Вызывает UnregisterTabSpawner()
132 Записывает в bHasRegisteredTabSpawners значение true
134 Вызывает FPixelInspectorStyle::Initialize()
138 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
139 Вызывает PropertyModule.RegisterCustomClassLayout(UPixelInspectorView::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FPixelInspectorDetailsCustomization::MakeInstance))
140 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
144 Объявляет — FTabSpawnerEntry& SpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner("LevelEditorPixelInspector", FOnSpawnTab::CreateRaw(this, &FPixelInspectorModule::MakePixelInspectorTab)) .SetDisplayName(NSLOCTEXT("LevelEditorTabs", "LevelEditorPixelInspector", "Pixel Inspector")) .SetTooltipText(NSLOCTEXT("LevelEditorTabs", "LevelEditorPixelInspectorTooltipText", "Open the viewport pixel inspector tool.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "PixelInspector.TabIcon"));
149 Если (WorkspaceGroup.IsValid())
151   Вызывает SpawnerEntry.SetGroup(WorkspaceGroup.ToSharedRef())
```

<a id="sym-1077205"></a>

## FPixelInspectorModule::UnregisterTabSpawner

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 156 · function

```
void FPixelInspectorModule::UnregisterTabSpawner()
```

AST · строки 156–165

```
158 Записывает в bHasRegisteredTabSpawners значение false
161 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
162 Вызывает PropertyModule.UnregisterCustomClassLayout(UPixelInspectorView::StaticClass()->GetFName())
164 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner("LevelEditorPixelInspector")
```

<a id="sym-1077206"></a>

## FPixelInspectorModule::MakePixelInspectorTab

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 167 · function

```
TSharedRef<SDockTab> FPixelInspectorModule::MakePixelInspectorTab(const FSpawnTabArgs &)
```

AST · строки 167–176

```
169 Объявляет — TSharedRef<SDockTab> PixelInspectorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
172 Вызывает PixelInspectorTab->SetContent(CreatePixelInspectorWidget())
173 Вызывает PixelInspectorTab->SetOnTabClosed( SDockTab::FOnTabClosedCallback::CreateRaw( this, &FPixelInspectorModule::OnTabClosed ) )
175 Возвращает PixelInspectorTab
```

<a id="sym-1077207"></a>

## IMPLEMENT_MODULE

Source/Editor/PixelInspector/Private/PixelInspectorModule.cpp, строка 178 · prototype

```
IMPLEMENT_MODULE(FPixelInspectorModule,PixelInspectorModule)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1077208"></a>

## PixelInspector::PixelInspectorResult::DecodeFinalColor

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 16 · function

```
void PixelInspector::PixelInspectorResult::DecodeFinalColor(TArray<FLinearColor> & BufferFinalColorValue,float InGamma,bool bHasAlphaChannel)
```

AST · строки 16–47

```
18 Вызывает FinalColor.Empty()
19 Если (BufferFinalColorValue.Num() <= 0)
22   Цикл — for (int i = 0; i < FinalColorContextGridSize * FinalColorContextGridSize; ++i)
24     Вызывает FinalColor.Add(FColor::Green)
26   Завершает вызов без значения
28 Перебор — for (FLinearColor ReadBackColor : BufferFinalColorValue)
31   Объявляет — FLinearColor FinalColorTemp;
32   Записывает в FinalColorTemp.R значение FMath::Sign(ReadBackColor.R) * FMath::Pow(FMath::Abs(ReadBackColor.R), InGamma)
33   Записывает в FinalColorTemp.G значение FMath::Sign(ReadBackColor.G) * FMath::Pow(FMath::Abs(ReadBackColor.G), InGamma)
34   Записывает в FinalColorTemp.B значение FMath::Sign(ReadBackColor.B) * FMath::Pow(FMath::Abs(ReadBackColor.B), InGamma)
36   Если (bHasAlphaChannel)
39     Записывает в FinalColorTemp.A значение 1. - FMath::Pow(ReadBackColor.A, InGamma)
41   Иначе
43     Записывает в FinalColorTemp.A значение 1.
45   Вызывает FinalColor.Add(FinalColorTemp)
```

<a id="sym-1077209"></a>

## PixelInspector::PixelInspectorResult::DecodeSceneColorBeforePostProcessing

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 48 · function

```
void PixelInspector::PixelInspectorResult::DecodeSceneColorBeforePostProcessing(TArray<FLinearColor> & BufferSceneColorValue)
```

AST · строки 48–57

```
50 Если (BufferSceneColorValue.Num() <= 0)
52   Записывает в SceneColorBeforePostProcessing значение FLinearColor::Transparent
53   Завершает вызов без значения
55 Записывает в SceneColorBeforePostProcessing значение BufferSceneColorValue[0] * OneOverPreExposure
56 Записывает в SceneColorBeforePostProcessing.A значение 1.0 - BufferSceneColorValue[0].A
```

<a id="sym-1077210"></a>

## PixelInspector::PixelInspectorResult::DecodeDepth

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 58 · function

```
void PixelInspector::PixelInspectorResult::DecodeDepth(TArray<FLinearColor> & BufferDepthValue)
```

AST · строки 58–67

```
60 Если (BufferDepthValue.Num() <= 0)
62   Записывает в Depth значение 0.0f
63   Записывает в WorldPosition значение FVector(0.0f)
64   Завершает вызов без значения
66 Записывает в Depth значение BufferDepthValue[0].R
```

<a id="sym-1077211"></a>

## PixelInspector::PixelInspectorResult::DecodeSceneColorBeforeToneMap

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 68 · function

```
void PixelInspector::PixelInspectorResult::DecodeSceneColorBeforeToneMap(TArray<FLinearColor> & BufferSceneColorValue,bool bHasAlphaChannel)
```

AST · строки 68–90

```
70 Если (BufferSceneColorValue.Num() <= 0)
72   Записывает в SceneColorBeforeTonemap значение FLinearColor::Transparent
73   Записывает в LuminanceBeforeTonemap значение 0.0f
74   Завершает вызов без значения
77 Записывает в SceneColorBeforeTonemap значение BufferSceneColorValue[0] * OneOverPreExposure
79 Если (bHasAlphaChannel)
82   Записывает в SceneColorBeforeTonemap.A значение 1. - BufferSceneColorValue[0].A
84 Иначе
86   Записывает в SceneColorBeforeTonemap.A значение 1.
89 Записывает в LuminanceBeforeTonemap значение UE::Color::FColorSpace::GetWorking().GetLuminance(SceneColorBeforeTonemap)
```

<a id="sym-1077212"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 92 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FColor> & BufferAValue,TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

AST · строки 92–96

```
94 Вызывает DecodeBufferA(BufferAValue)
95 Вызывает DecodeBufferBCDE(BufferBCDEValue, AllowStaticLighting)
```

<a id="sym-1077213"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 98 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FLinearColor> & BufferAValue,TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

AST · строки 98–102

```
100 Вызывает DecodeBufferA(BufferAValue)
101 Вызывает DecodeBufferBCDE(BufferBCDEValue, AllowStaticLighting)
```

<a id="sym-1077214"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 104 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FFloat16Color> & BufferAValue,TArray<FFloat16Color> & BufferBCDEValue,bool AllowStaticLighting)
```

AST · строки 104–108

```
106 Вызывает DecodeBufferA(BufferAValue)
107 Вызывает DecodeBufferBCDE(BufferBCDEValue, AllowStaticLighting)
```

<a id="sym-1077215"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 110 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FColor> & BufferAValue)
```

AST · строки 110–117

```
112 Если (BufferAValue.Num() > 0)
114   Записывает в Normal значение DecodeNormalFromBuffer(ConvertLinearRGBToFloat(BufferAValue[0]))
115   Записывает в PerObjectGBufferData значение (float)(BufferAValue[0].A) / 255.0f
```

<a id="sym-1077216"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 119 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FLinearColor> & BufferAValue)
```

AST · строки 119–126

```
121 Если (BufferAValue.Num() > 0)
123   Записывает в Normal значение DecodeNormalFromBuffer(FVector(BufferAValue[0].R, BufferAValue[0].G, BufferAValue[0].B))
124   Записывает в PerObjectGBufferData значение BufferAValue[0].A
```

<a id="sym-1077217"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 128 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FFloat16Color> & BufferAValue)
```

AST · строки 128–135

```
130 Если (BufferAValue.Num() > 0)
132   Записывает в Normal значение DecodeNormalFromBuffer(FVector(BufferAValue[0].R.GetFloat(), BufferAValue[0].G.GetFloat(), BufferAValue[0].B.GetFloat()))
133   Записывает в PerObjectGBufferData значение BufferAValue[0].A.GetFloat()
```

<a id="sym-1077218"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferBCDE

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 137 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferBCDE(TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

AST · строки 137–172

```
139 Если (BufferBCDEValue.Num() > 0)
141   Объявляет — FVector BufferBFloat = ConvertLinearRGBToFloat(BufferBCDEValue[0]);
142   Записывает в Metallic значение BufferBFloat.X
143   Записывает в Specular значение BufferBFloat.Y
144   Записывает в Roughness значение BufferBFloat.Z
145   Объявляет — float EncodedChannel = (float)(BufferBCDEValue[0].A) / 255.0f;
146   Записывает в ShadingModel значение DecodeShadingModel(EncodedChannel)
147   Записывает в SelectiveOutputMask значение DecodeSelectiveOutputMask(EncodedChannel)
149 Если (BufferBCDEValue.Num() > 1)
152   Объявляет — FColor BaseColorSRGB(BufferBCDEValue[1].R, BufferBCDEValue[1].G, BufferBCDEValue[1].B);
153   Записывает в BaseColor значение FLinearColor(BaseColorSRGB)
154   Объявляет — float EncodedChannel = (float)(BufferBCDEValue[1].A) / 255.0f;
155   Если (AllowStaticLighting)
157     Записывает в IndirectIrradiance значение DecodeIndirectIrradiance(EncodedChannel)
158     Записывает в AmbientOcclusion значение 1.0f
160   Иначе
162     Записывает в IndirectIrradiance значение 1.0f
163     Записывает в AmbientOcclusion значение EncodedChannel
167 Если (BufferBCDEValue.Num() > 2)
170   Вызывает DecodeCustomData(FVector4(ConvertLinearRGBToFloat(BufferBCDEValue[2]), (float)(BufferBCDEValue[2].A) / 255.0f))
```

<a id="sym-1077219"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferBCDE

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 174 · function

```
void PixelInspector::PixelInspectorResult::DecodeBufferBCDE(TArray<FFloat16Color> & BufferBCDEValue,bool AllowStaticLighting)
```

AST · строки 174–207

```
176 Если (BufferBCDEValue.Num() > 0)
178   Объявляет — FVector BufferBFloat = FVector(BufferBCDEValue[0].R.GetFloat(), BufferBCDEValue[0].G.GetFloat(), BufferBCDEValue[0].B.GetFloat());
179   Записывает в Metallic значение BufferBFloat.X
180   Записывает в Specular значение BufferBFloat.Y
181   Записывает в Roughness значение BufferBFloat.Z
182   Объявляет — float EncodedChannel = BufferBCDEValue[0].A.GetFloat();
183   Записывает в ShadingModel значение DecodeShadingModel(EncodedChannel)
184   Записывает в SelectiveOutputMask значение DecodeSelectiveOutputMask(EncodedChannel)
186 Если (BufferBCDEValue.Num() > 1)
189   Записывает в BaseColor значение FLinearColor(BufferBCDEValue[1].R.GetFloat(), BufferBCDEValue[1].G.GetFloat(), BufferBCDEValue[1].B.GetFloat())
190   Объявляет — float EncodedChannel = BufferBCDEValue[1].A.GetFloat();
191   Если (AllowStaticLighting)
193     Записывает в IndirectIrradiance значение DecodeIndirectIrradiance(EncodedChannel)
194     Записывает в AmbientOcclusion значение 1.0f
196   Иначе
198     Записывает в IndirectIrradiance значение 1.0f
199     Записывает в AmbientOcclusion значение EncodedChannel
202 Если (BufferBCDEValue.Num() > 2)
205   Вызывает DecodeCustomData(FVector4(BufferBCDEValue[2].R.GetFloat(), BufferBCDEValue[2].G.GetFloat(), BufferBCDEValue[2].B.GetFloat(), BufferBCDEValue[2].A.GetFloat()))
```

<a id="sym-1077220"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBAToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 209 · function

```
FVector4 PixelInspector::PixelInspectorResult::ConvertLinearRGBAToFloat(FColor LinearRGBColor)
```

AST · строки 209–213

```
211 Объявляет — FVector VectorRGB = ConvertLinearRGBToFloat(LinearRGBColor.R, LinearRGBColor.G, LinearRGBColor.B);
212 Возвращает FVector4(VectorRGB, (float)(LinearRGBColor.A) / 255.0f)
```

<a id="sym-1077221"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 215 · function

```
FVector PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat(FColor LinearRGBColor)
```

Возвращает результат ConvertLinearRGBToFloat с аргументами LinearRGBColor.R, LinearRGBColor.G, LinearRGBColor.B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает ConvertLinearRGBToFloat(LinearRGBColor.R, LinearRGBColor.G, LinearRGBColor.B)
```

<a id="sym-1077222"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 220 · function

```
FVector PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat(uint8 Red,uint8 Green,uint8 Blue)
```

AST · строки 220–227

```
222 Объявляет — FVector ResultFloat;
223 Записывает в ResultFloat.X значение (float)Red / 255.0f
224 Записывает в ResultFloat.Y значение (float)Green / 255.0f
225 Записывает в ResultFloat.Z значение (float)Blue / 255.0f
226 Возвращает ResultFloat
```

<a id="sym-1077223"></a>

## PixelInspector::PixelInspectorResult::DecodeSubSurfaceColor

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 229 · function

```
FLinearColor PixelInspector::PixelInspectorResult::DecodeSubSurfaceColor(FVector EncodeColor)
```

Возвращает результат FLinearColor с аргументами EncodeColor.X * EncodeColor.X, EncodeColor.Y * EncodeColor.Y, EncodeColor.Z * EncodeColor.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FLinearColor(EncodeColor.X * EncodeColor.X, EncodeColor.Y * EncodeColor.Y, EncodeColor.Z * EncodeColor.Z)
```

<a id="sym-1077224"></a>

## PixelInspector::PixelInspectorResult::DecodeNormalFromBuffer

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 234 · function

```
FVector PixelInspector::PixelInspectorResult::DecodeNormalFromBuffer(FVector NormalEncoded)
```

AST · строки 234–237

```
236 Возвращает (NormalEncoded * 2.0f) - FVector(1.0f)
```

<a id="sym-1077225"></a>

## PixelInspector::PixelInspectorResult::DecodeShadingModel

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 239 · function

```
EMaterialShadingModel PixelInspector::PixelInspectorResult::DecodeShadingModel(float InPackedChannel)
```

AST · строки 239–272

```
241 Объявляет — int32 ShadingModelId = ((uint32)FMath::RoundToInt(InPackedChannel * (float)0xFF)) & PIXEL_INSPECTOR_SHADINGMODELID_MASK;
242 Выбор ветви — switch (ShadingModelId)
244   Ветка PIXEL_INSPECTOR_SHADINGMODELID_UNLIT
245     Возвращает EMaterialShadingModel::MSM_Unlit
246   Ветка PIXEL_INSPECTOR_SHADINGMODELID_DEFAULT_LIT
247     Возвращает EMaterialShadingModel::MSM_DefaultLit
248   Ветка PIXEL_INSPECTOR_SHADINGMODELID_SUBSURFACE
249     Возвращает EMaterialShadingModel::MSM_Subsurface
250   Ветка PIXEL_INSPECTOR_SHADINGMODELID_PREINTEGRATED_SKIN
251     Возвращает EMaterialShadingModel::MSM_PreintegratedSkin
252   Ветка PIXEL_INSPECTOR_SHADINGMODELID_CLEAR_COAT
253     Возвращает EMaterialShadingModel::MSM_ClearCoat
254   Ветка PIXEL_INSPECTOR_SHADINGMODELID_SUBSURFACE_PROFILE
255     Возвращает EMaterialShadingModel::MSM_SubsurfaceProfile
256   Ветка PIXEL_INSPECTOR_SHADINGMODELID_TWOSIDED_FOLIAGE
257     Возвращает EMaterialShadingModel::MSM_TwoSidedFoliage
258   Ветка PIXEL_INSPECTOR_SHADINGMODELID_HAIR
259     Возвращает EMaterialShadingModel::MSM_Hair
260   Ветка PIXEL_INSPECTOR_SHADINGMODELID_CLOTH
261     Возвращает EMaterialShadingModel::MSM_Cloth
262   Ветка PIXEL_INSPECTOR_SHADINGMODELID_EYE
263     Возвращает EMaterialShadingModel::MSM_Eye
264   Ветка PIXEL_INSPECTOR_SHADINGMODELID_SINGLELAYERWATER
265     Возвращает EMaterialShadingModel::MSM_SingleLayerWater
266   Ветка PIXEL_INSPECTOR_SHADINGMODELID_THIN_TRANSLUCENT
267     Возвращает EMaterialShadingModel::MSM_ThinTranslucent
268   Ветка PIXEL_INSPECTOR_SHADINGMODELID_SUBSTRATE
269     Возвращает EMaterialShadingModel::MSM_Strata
270 Операция — ;
271 Возвращает EMaterialShadingModel::MSM_DefaultLit
```

<a id="sym-1077226"></a>

## PixelInspector::PixelInspectorResult::DecodeSelectiveOutputMask

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 274 · function

```
uint32 PixelInspector::PixelInspectorResult::DecodeSelectiveOutputMask(float InPackedChannel)
```

AST · строки 274–277

```
276 Возвращает ((uint32)FMath::RoundToInt(InPackedChannel * (float)0xFF)) & ~PIXEL_INSPECTOR_SHADINGMODELID_MASK
```

<a id="sym-1077227"></a>

## PixelInspector::PixelInspectorResult::DecodeIndirectIrradiance

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 279 · function

```
float PixelInspector::PixelInspectorResult::DecodeIndirectIrradiance(float IndirectIrradianceEncoded)
```

AST · строки 279–285

```
282 Объявляет — float LogL = IndirectIrradianceEncoded;
283 Объявляет — const float LogBlackPoint = 0.00390625;
284 Возвращает exp2(LogL * 16 - 8) - LogBlackPoint
```

<a id="sym-1077228"></a>

## PixelInspector::PixelInspectorResult::OctahedronToUnitVector

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 287 · function

```
FVector PixelInspector::PixelInspectorResult::OctahedronToUnitVector(FVector2D Oct)
```

AST · строки 287–305

```
289 Объявляет — float ResultDot = FMath::Abs(Oct.X) + FMath::Abs(Oct.Y);
291 Объявляет — FVector N = FVector(Oct.X, Oct.Y, 1 - ResultDot);
292 Если (N.Z < 0)
294   Объявляет — FVector2D N_yx_abs = FVector2D(FMath::Abs(N.Y), FMath::Abs(N.X));
295   Объявляет — FVector2D Unit(1.0f, 1.0f);
296   Объявляет — FVector2D NegativeUnit(-1.0f, -1.0f);
297   Объявляет — FVector2D Temp_1 = FVector2D(Unit.X - N_yx_abs.X, Unit.Y - N_yx_abs.Y);
298   Объявляет — FVector2D Temp_2 = (N.X > 0 && N.Y > 0) ? Unit : NegativeUnit;
299   Записывает в N.X значение Temp_1.X * Temp_2.X
300   Записывает в N.Y значение Temp_1.Y * Temp_2.Y
303 Вызывает N.Normalize()
304 Возвращает N
```

<a id="sym-1077229"></a>

## PixelInspector::PixelInspectorResult::DecodeCustomData

Source/Editor/PixelInspector/Private/PixelInspectorResult.cpp, строка 307 · function

```
void PixelInspector::PixelInspectorResult::DecodeCustomData(FVector4 InCustomData)
```

AST · строки 307–365

```
309 Выбор ветви — switch (ShadingModel)
311   Ветка EMaterialShadingModel::MSM_Unlit
312   Ветка EMaterialShadingModel::MSM_DefaultLit
313   Ветка EMaterialShadingModel::MSM_SingleLayerWater
314   Ветка EMaterialShadingModel::MSM_ThinTranslucent
315   Ветка EMaterialShadingModel::MSM_Strata
317     Записывает в SubSurfaceColor значение FVector3f(0.0f)
318     Записывает в Opacity значение 0.0f
320     Выходит из ближайшего цикла или switch — break;
321   Ветка EMaterialShadingModel::MSM_Subsurface
322   Ветка EMaterialShadingModel::MSM_PreintegratedSkin
323   Ветка EMaterialShadingModel::MSM_TwoSidedFoliage
325     Объявляет — FVector EncodedSubSurfaceColor = FVector(InCustomData.X, InCustomData.Y, InCustomData.Z);
326     Записывает в SubSurfaceColor значение DecodeSubSurfaceColor(EncodedSubSurfaceColor)
327     Записывает в Opacity значение InCustomData.W
329     Выходит из ближайшего цикла или switch — break;
330   Ветка EMaterialShadingModel::MSM_SubsurfaceProfile
332     Записывает в SubsurfaceProfile значение FVector(InCustomData.X, InCustomData.Y, InCustomData.Z)
334     Выходит из ближайшего цикла или switch — break;
335   Ветка EMaterialShadingModel::MSM_ClearCoat
337     Записывает в ClearCoat значение InCustomData.X
338     Записывает в ClearCoatRoughness значение InCustomData.Y
340     Выходит из ближайшего цикла или switch — break;
341   Ветка EMaterialShadingModel::MSM_Hair
343     Объявляет — FVector2D MinusHalf(-0.5f, -0.5f);
344     Объявляет — FVector2D Octahedron(InCustomData.X, InCustomData.Y);
345     Записывает в Octahedron значение Octahedron + MinusHalf
346     Обновляет Octahedron операцией *= с 2.0f
347     Записывает в WorldNormal значение OctahedronToUnitVector(Octahedron)
348     Записывает в BackLit значение InCustomData.Z
350     Выходит из ближайшего цикла или switch — break;
351   Ветка EMaterialShadingModel::MSM_Cloth
353     Записывает в SubSurfaceColor значение FVector3f(InCustomData.X, InCustomData.Y, InCustomData.Z)
354     Записывает в Cloth значение InCustomData.W
356     Выходит из ближайшего цикла или switch — break;
357   Ветка EMaterialShadingModel::MSM_Eye
359     Записывает в EyeTangent значение FVector(0.0f)
360     Записывает в IrisMask значение InCustomData.Z
361     Записывает в IrisDistance значение InCustomData.W
363     Выходит из ближайшего цикла или switch — break;
364 Операция — ;
```

<a id="sym-1077230"></a>

## PixelInspector::PixelInspectorResult::PixelInspectorResult

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 35 · function

```
PixelInspector::PixelInspectorResult::PixelInspectorResult()
```

AST · строки 35–69

```
37 Записывает в ViewUniqueId значение -1
38 Записывает в ViewportUV значение FVector2D(-1, -1)
40 Записывает в PreExposure значение 1.f
42 Записывает в Depth значение 0.0f
43 Записывает в WorldPosition значение FVector(0.0f)
45 Записывает в LuminanceBeforeTonemap значение 0.0f
47 Записывает в Normal значение FVector(0.0f)
48 Записывает в PerObjectGBufferData значение 0.0f
49 Записывает в Metallic значение 0.0f
50 Записывает в Specular значение 0.0f
51 Записывает в Roughness значение 0.0f
52 Записывает в ShadingModel значение MSM_DefaultLit
53 Записывает в SelectiveOutputMask значение 0
54 Записывает в BaseColor значение FLinearColor::Black
55 Записывает в IndirectIrradiance значение 0.0f
56 Записывает в AmbientOcclusion значение 0.0f
59 Записывает в SubSurfaceColor значение FVector3f(0.0f)
60 Записывает в Opacity значение 0.0f
61 Записывает в ClearCoat значение 0.0f
62 Записывает в ClearCoatRoughness значение 0.0f
63 Записывает в WorldNormal значение FVector(0.0f)
64 Записывает в BackLit значение 0.0f
65 Записывает в Cloth значение 0.0f
66 Записывает в EyeTangent значение FVector(0.0f)
67 Записывает в IrisMask значение 0.0f
68 Записывает в IrisDistance значение 0.0f
```

<a id="sym-1077231"></a>

## PixelInspector::PixelInspectorResult::DecodeFinalColor

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 139 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeFinalColor(TArray<FLinearColor> & BufferFinalColorValue,float InGamma,bool bHasAlphaChannel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077208)

Комментарий исходника

```
Decodes final color from HDR input.
```

<a id="sym-1077232"></a>

## PixelInspector::PixelInspectorResult::DecodeSceneColorBeforePostProcessing

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 140 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeSceneColorBeforePostProcessing(TArray<FLinearColor> & BufferSceneColorValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077209)

<a id="sym-1077233"></a>

## PixelInspector::PixelInspectorResult::DecodeDepth

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 141 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeDepth(TArray<FLinearColor> & BufferDepthValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077210)

<a id="sym-1077234"></a>

## PixelInspector::PixelInspectorResult::DecodeSceneColorBeforeToneMap

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 142 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeSceneColorBeforeToneMap(TArray<FLinearColor> & BufferSceneColorValue,bool bHasAlphaChannel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077211)

<a id="sym-1077235"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 144 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FColor> & BufferAValue,TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077212)

<a id="sym-1077236"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 145 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FLinearColor> & BufferAValue,TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077213)

<a id="sym-1077237"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferData

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 146 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferData(TArray<FFloat16Color> & BufferAValue,TArray<FFloat16Color> & BufferBCDEValue,bool AllowStaticLighting)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077214)

<a id="sym-1077238"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 150 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FColor> & BufferAValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077215)

<a id="sym-1077239"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 151 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FLinearColor> & BufferAValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077216)

<a id="sym-1077240"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferA

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 152 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferA(TArray<FFloat16Color> & BufferAValue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077217)

<a id="sym-1077241"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferBCDE

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 154 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferBCDE(TArray<FColor> & BufferBCDEValue,bool AllowStaticLighting)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077218)

<a id="sym-1077242"></a>

## PixelInspector::PixelInspectorResult::DecodeBufferBCDE

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 155 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeBufferBCDE(TArray<FFloat16Color> & BufferBCDEValue,bool AllowStaticLighting)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077219)

<a id="sym-1077243"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBAToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 157 · prototype

```
FVector4 PixelInspector::PixelInspectorResult::ConvertLinearRGBAToFloat(FColor LinearRGBColor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077220)

<a id="sym-1077244"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 158 · prototype

```
FVector PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat(FColor LinearRGBColor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077221)

<a id="sym-1077245"></a>

## PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 159 · prototype

```
FVector PixelInspector::PixelInspectorResult::ConvertLinearRGBToFloat(uint8 Red,uint8 Green,uint8 Blue)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077222)

<a id="sym-1077246"></a>

## PixelInspector::PixelInspectorResult::DecodeSubSurfaceColor

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 160 · prototype

```
FLinearColor PixelInspector::PixelInspectorResult::DecodeSubSurfaceColor(FVector EncodeColor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077223)

<a id="sym-1077247"></a>

## PixelInspector::PixelInspectorResult::DecodeNormalFromBuffer

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 161 · prototype

```
FVector PixelInspector::PixelInspectorResult::DecodeNormalFromBuffer(FVector NormalEncoded)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077224)

<a id="sym-1077248"></a>

## PixelInspector::PixelInspectorResult::DecodeShadingModel

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 162 · prototype

```
EMaterialShadingModel PixelInspector::PixelInspectorResult::DecodeShadingModel(float InPackedChannel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077225)

<a id="sym-1077249"></a>

## PixelInspector::PixelInspectorResult::DecodeSelectiveOutputMask

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 163 · prototype

```
uint32 PixelInspector::PixelInspectorResult::DecodeSelectiveOutputMask(float InPackedChannel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077226)

<a id="sym-1077250"></a>

## PixelInspector::PixelInspectorResult::DecodeIndirectIrradiance

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 164 · prototype

```
float PixelInspector::PixelInspectorResult::DecodeIndirectIrradiance(float IndirectIrradiance)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077227)

<a id="sym-1077251"></a>

## PixelInspector::PixelInspectorResult::OctahedronToUnitVector

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 165 · prototype

```
FVector PixelInspector::PixelInspectorResult::OctahedronToUnitVector(FVector2D Oct)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077228)

<a id="sym-1077252"></a>

## PixelInspector::PixelInspectorResult::DecodeCustomData

Source/Editor/PixelInspector/Private/PixelInspectorResult.h, строка 166 · prototype

```
void PixelInspector::PixelInspectorResult::DecodeCustomData(FVector4 InCustomData)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077229)

<a id="sym-1077253"></a>

## FPixelInspectorStyle::Get

Source/Editor/PixelInspector/Private/PixelInspectorStyle.cpp, строка 19 · function

```
TSharedPtr<class ISlateStyle> FPixelInspectorStyle::Get()
```

AST · строки 19–19

```
19 Возвращает StyleSet
```

<a id="sym-1077254"></a>

## FPixelInspectorStyle::GetStyleSetName

Source/Editor/PixelInspector/Private/PixelInspectorStyle.cpp, строка 21 · function

```
FName FPixelInspectorStyle::GetStyleSetName()
```

AST · строки 21–25

```
23 Объявляет — static FName PixelInspectorStyleName(TEXT("PixelInspectorStyle"));
24 Возвращает PixelInspectorStyleName
```

<a id="sym-1077255"></a>

## FPixelInspectorStyle::Initialize

Source/Editor/PixelInspector/Private/PixelInspectorStyle.cpp, строка 27 · function

```
void FPixelInspectorStyle::Initialize()
```

AST · строки 27–66

```
30 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
31 Объявляет — const FVector2D Icon9x19(9.0f, 19.0f);
32 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
33 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
34 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
35 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
36 Объявляет — const FVector2D Icon22x22(22.0f, 22.0f);
37 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
38 Объявляет — const FVector2D Icon27x31(27.0f, 31.0f);
39 Объявляет — const FVector2D Icon26x26(26.0f, 26.0f);
40 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
41 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
42 Объявляет — const FVector2D Icon75x82(75.0f, 82.0f);
43 Объявляет — const FVector2D Icon360x32(360.0f, 32.0f);
44 Объявляет — const FVector2D Icon171x39(171.0f, 39.0f);
45 Объявляет — const FVector2D Icon170x50(170.0f, 50.0f);
46 Объявляет — const FVector2D Icon267x140(170.0f, 50.0f);
49 Если ( StyleSet.IsValid() )
51   Завершает вызов без значения
54 Записывает в StyleSet значение MakeShareable( new FSlateStyleSet(FPixelInspectorStyle::GetStyleSetName()) )
55 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
56 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
60 Вызывает StyleSet->Set( "PixelInspector.TabIcon", new IMAGE_BRUSH( "Icons/PixelInspector/icon_PixelInspector_tab_16x", Icon16x16 ) )
61 Вызывает StyleSet->Set( "PixelInspector.Enabled", new IMAGE_BRUSH( "Icons/PixelInspector/icon_PixelInspector_Stop_16x", Icon16x16 ) )
62 Вызывает StyleSet->Set( "PixelInspector.Disabled", new IMAGE_BRUSH( "Icons/PixelInspector/icon_PixelInspector_Start_16x", Icon16x16 ) )
65 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-1077256"></a>

## FPixelInspectorStyle::Shutdown

Source/Editor/PixelInspector/Private/PixelInspectorStyle.cpp, строка 72 · function

```
void FPixelInspectorStyle::Shutdown()
```

AST · строки 72–80

```
74 Если ( StyleSet.IsValid() )
76   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
77   Вызывает ensure( StyleSet.IsUnique() )
78   Вызывает StyleSet.Reset()
```

<a id="sym-1077257"></a>

## FPixelInspectorStyle::Initialize

Source/Editor/PixelInspector/Private/PixelInspectorStyle.h, строка 12 · prototype

```
void FPixelInspectorStyle::Initialize()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077255)

<a id="sym-1077258"></a>

## FPixelInspectorStyle::Shutdown

Source/Editor/PixelInspector/Private/PixelInspectorStyle.h, строка 13 · prototype

```
void FPixelInspectorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077256)

<a id="sym-1077259"></a>

## FPixelInspectorStyle::Get

Source/Editor/PixelInspector/Private/PixelInspectorStyle.h, строка 15 · prototype

```
TSharedPtr<class ISlateStyle> FPixelInspectorStyle::Get()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077253)

<a id="sym-1077260"></a>

## FPixelInspectorStyle::GetStyleSetName

Source/Editor/PixelInspector/Private/PixelInspectorStyle.h, строка 17 · prototype

```
FName FPixelInspectorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077254)

<a id="sym-1077261"></a>

## UPixelInspectorView::UPixelInspectorView

Source/Editor/PixelInspector/Private/PixelInspectorView.cpp, строка 11 · function

```
UPixelInspectorView::UPixelInspectorView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–46

```
12 Инициализирует — : Super(ObjectInitializer)
14 Цикл — for (int i = 0; i < FinalColorContextGridSize*FinalColorContextGridSize; ++i)
16   Записывает в FinalColorContext[i] значение FLinearColor::Green
18 Записывает в FinalColor значение FLinearColor::Green
19 Записывает в PreExposure значение 1.f
20 Записывает в SceneColorBeforePostProcessing значение FLinearColor::Green
21 Записывает в SceneColorBeforeTonemap значение FLinearColor::Black
22 Записывает в LuminanceBeforeTonemap значение 0.0f
23 Записывает в Normal значение FVector(0.0f)
24 Записывает в PerObjectGBufferData значение 0.0f
25 Записывает в Metallic значение 0.0f
26 Записывает в Specular значение 0.0f
27 Записывает в Roughness значение 0.0f
28 Записывает в MaterialShadingModel значение EMaterialShadingModel::MSM_DefaultLit
29 Записывает в SelectiveOutputMask значение 0
30 Записывает в BaseColor значение FLinearColor::Black
31 Записывает в IndirectIrradiance значение 0.0f
32 Записывает в AmbientOcclusion значение 0.0f
35 Записывает в SubSurfaceColor значение FLinearColor::Black
36 Записывает в SubsurfaceProfile значение FVector(0.0f)
37 Записывает в Opacity значение 0.0f
38 Записывает в ClearCoat значение 0.0f
39 Записывает в ClearCoatRoughness значение 0.0f
40 Записывает в WorldNormal значение FVector(0.0f)
41 Записывает в BackLit значение 0.0f
42 Записывает в Cloth значение 0.0f
43 Записывает в EyeTangent значение FVector(0.0f)
44 Записывает в IrisMask значение 0.0f
45 Записывает в IrisDistance значение 0.0f
```

<a id="sym-1077262"></a>

## UPixelInspectorView::SetFromResult

Source/Editor/PixelInspector/Private/PixelInspectorView.cpp, строка 48 · function

```
void UPixelInspectorView::SetFromResult(PixelInspector::PixelInspectorResult & Result)
```

AST · строки 48–95

```
50 Записывает в FinalColor значение FLinearColor::Green
52 Цикл — for (int i = 0; i < FinalColorContextGridSize*FinalColorContextGridSize; ++i)
54   Если (Result.FinalColor.Num() > i)
56     Записывает в FinalColorContext[i] значение Result.FinalColor[i]
57     Если (i == FMath::FloorToInt((FinalColorContextGridSize*FinalColorContextGridSize)/2.0f))
59       Записывает в FinalColor значение Result.FinalColor[i]
62   Иначе
64     Записывает в FinalColorContext[i] значение FLinearColor::Green
68 Записывает в PreExposure значение Result.PreExposure
69 Записывает в SceneColorBeforePostProcessing значение Result.SceneColorBeforePostProcessing
70 Записывает в SceneColorBeforeTonemap значение Result.SceneColorBeforeTonemap
71 Записывает в LuminanceBeforeTonemap значение Result.LuminanceBeforeTonemap
72 Записывает в Normal значение Result.Normal
73 Записывает в PerObjectGBufferData значение Result.PerObjectGBufferData
74 Записывает в Metallic значение Result.Metallic
75 Записывает в Specular значение Result.Specular
76 Записывает в Roughness значение Result.Roughness
77 Записывает в MaterialShadingModel значение Result.ShadingModel
78 Записывает в SelectiveOutputMask значение Result.SelectiveOutputMask
79 Записывает в BaseColor значение Result.BaseColor
80 Записывает в IndirectIrradiance значение Result.IndirectIrradiance
81 Записывает в AmbientOcclusion значение Result.AmbientOcclusion
84 Записывает в SubSurfaceColor значение Result.SubSurfaceColor
85 Записывает в SubsurfaceProfile значение Result.SubsurfaceProfile
86 Записывает в Opacity значение Result.Opacity
87 Записывает в ClearCoat значение Result.ClearCoat
88 Записывает в ClearCoatRoughness значение Result.ClearCoatRoughness
89 Записывает в WorldNormal значение Result.WorldNormal
90 Записывает в BackLit значение Result.BackLit
91 Записывает в Cloth значение Result.Cloth
92 Записывает в EyeTangent значение Result.EyeTangent
93 Записывает в IrisMask значение Result.IrisMask
94 Записывает в IrisDistance значение Result.IrisDistance
```

<a id="sym-1077263"></a>

## UPixelInspectorView::SetFromResult

Source/Editor/PixelInspector/Private/PixelInspectorView.h, строка 134 · prototype

```
void UPixelInspectorView::SetFromResult(PixelInspector::PixelInspectorResult & Result)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077262)

<a id="sym-1077264"></a>

## FPixelInspectorModule::StartupModule

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 26 · prototype

```
void FPixelInspectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077192)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1077265"></a>

## FPixelInspectorModule::ShutdownModule

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 31 · prototype

```
void FPixelInspectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077193)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1077266"></a>

## FPixelInspectorModule::CreatePixelInspectorWidget

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 34 · prototype

```
TSharedRef<SWidget> FPixelInspectorModule::CreatePixelInspectorWidget()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077194)

Комментарий исходника

```
Creates the HLOD Outliner widget
```

<a id="sym-1077267"></a>

## FPixelInspectorModule::ActivateCoordinateMode

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 36 · prototype

```
void FPixelInspectorModule::ActivateCoordinateMode()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077195)

<a id="sym-1077268"></a>

## FPixelInspectorModule::IsPixelInspectorEnable

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 38 · prototype

```
bool FPixelInspectorModule::IsPixelInspectorEnable()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077196)

<a id="sym-1077269"></a>

## FPixelInspectorModule::GetCoordinatePosition

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 40 · prototype

```
void FPixelInspectorModule::GetCoordinatePosition(FIntPoint & InspectViewportCoordinate,uint32 & InspectViewportId)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077197)

<a id="sym-1077270"></a>

## FPixelInspectorModule::SetCoordinatePosition

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 42 · prototype

```
void FPixelInspectorModule::SetCoordinatePosition(FIntPoint & InspectViewportCoordinate,bool ReleaseAllRequest)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077198)

<a id="sym-1077271"></a>

## FPixelInspectorModule::GetViewportRealtime

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 44 · prototype

```
bool FPixelInspectorModule::GetViewportRealtime(int32 ViewportUid,bool IsCurrentlyRealtime,bool IsMouseInsideViewport)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077199)

<a id="sym-1077272"></a>

## FPixelInspectorModule::CreatePixelInspectorRequest

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 46 · prototype

```
void FPixelInspectorModule::CreatePixelInspectorRequest(FVector2D InspectViewportUV,int32 ViewportUniqueId,FSceneInterface * SceneInterface,bool bInGameViewMode,float InPreExposure)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077200)

<a id="sym-1077273"></a>

## FPixelInspectorModule::SetViewportInformation

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 48 · prototype

```
void FPixelInspectorModule::SetViewportInformation(int32 ViewportUniqueId,FIntPoint ViewportSize)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077201)

<a id="sym-1077274"></a>

## FPixelInspectorModule::ReadBackSync

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 50 · prototype

```
void FPixelInspectorModule::ReadBackSync()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077202)

<a id="sym-1077275"></a>

## FPixelInspectorModule::RegisterTabSpawner

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 52 · prototype

```
void FPixelInspectorModule::RegisterTabSpawner(const TSharedPtr<FWorkspaceItem> & WorkspaceGroup)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077204)

<a id="sym-1077276"></a>

## FPixelInspectorModule::UnregisterTabSpawner

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 54 · prototype

```
void FPixelInspectorModule::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077205)

<a id="sym-1077277"></a>

## FPixelInspectorModule::OnTabClosed

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 58 · prototype

```
void FPixelInspectorModule::OnTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077203)

<a id="sym-1077278"></a>

## FPixelInspectorModule::MakePixelInspectorTab

Source/Editor/PixelInspector/Public/PixelInspectorModule.h, строка 61 · prototype

```
TSharedRef<SDockTab> FPixelInspectorModule::MakePixelInspectorTab(const FSpawnTabArgs &)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077206)

<a id="sym-1077279"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PlacementMode/Private/PlacementModeLog.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogPlacementMode)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1077280"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PlacementMode/Private/PlacementModeLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlacementMode,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1077281"></a>

## IMPLEMENT_MODULE

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 62 · prototype

```
IMPLEMENT_MODULE(FPlacementModeModule,PlacementMode)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1077282"></a>

## PlacementModeModuleLocals::MakePlacementInfo

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 66 · function

```
FActorPlacementInfo PlacementModeModuleLocals::MakePlacementInfo(const FPlaceableItem & Item)
```

AST · строки 66–71

```
68 Объявляет — FString ObjectString = Item.AssetData.IsValid() ? Item.AssetData.GetObjectPathString() : FString();
69 Объявляет — FString FactoryString = Item.AssetFactory ? Item.AssetFactory.GetObject()->GetPathName() : FString();
70 Возвращает FActorPlacementInfo(ObjectString, FactoryString)
```

<a id="sym-1077283"></a>

## GetBasicShapeColorOverride

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 74 · function

```
TOptional<FLinearColor> GetBasicShapeColorOverride()
```

AST · строки 74–90

```
77 Объявляет — static TOptional<FLinearColor> BasicShapeColorOverride;
79 Если (!BasicShapeColorOverride.IsSet())
81   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools"));
82   Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions;
83   Записывает в AssetTypeActions значение AssetToolsModule.Get().GetAssetTypeActionsForClass(UClass::StaticClass()).Pin()
84   Если (AssetTypeActions.IsValid())
86     Записывает в BasicShapeColorOverride значение TOptional<FLinearColor>(AssetTypeActions->GetTypeColor())
89 Возвращает BasicShapeColorOverride
```

<a id="sym-1077284"></a>

## FPlacementModeModule::FPlacementModeModule

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 92 · function

```
FPlacementModeModule::FPlacementModeModule()
```

AST · строки 92–96

```
93 Инициализирует — : CategoryPermissionList(MakeShared<FNamePermissionList>())
95 Вызывает CategoryPermissionList->OnFilterChanged().AddRaw(this, &FPlacementModeModule::OnCategoryPermissionListChanged)
```

<a id="sym-1077285"></a>

## FPlacementModeModule::StartupModule

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 98 · function

```
void FPlacementModeModule::StartupModule()
```

AST · строки 98–400

```
100 Объявляет — using namespace PlacementModeModuleLocals;
102 Объявляет — TArray< FString > RecentlyPlacedAsStrings;
103 Вызывает GConfig->GetArray(TEXT("PlacementMode"), TEXT("RecentlyPlaced"), RecentlyPlacedAsStrings, GEditorPerProjectIni)
105 Цикл — for (int Index = 0; Index < RecentlyPlacedAsStrings.Num(); Index++)
107   Вызывает RecentlyPlaced.Add(FActorPlacementInfo(RecentlyPlacedAsStrings[Index]))
110 Если (!IsRunningCommandlet())
112   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
113   Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FPlacementModeModule::OnAssetRemoved)
114   Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FPlacementModeModule::OnAssetRenamed)
115   Если (AssetRegistry.IsLoadingAssets())
117     Вызывает AssetRegistry.OnFilesLoaded().AddRaw(this, &FPlacementModeModule::OnInitialAssetsScanComplete)
119   Иначе
121     Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FPlacementModeModule::OnAssetAdded)
125 Объявляет — TOptional<FLinearColor> BasicShapeColorOverride = GetBasicShapeColorOverride();
128 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("Favorites", "Favorites"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Favorites.Small"), FBuiltInPlacementCategories::Favorites(), TEXT("Favorites"), TNumericLimits<int32>::Lowest(), false ))
138 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("RecentlyPlaced", "Recent"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Recent"), FBuiltInPlacementCategories::RecentlyPlaced(), TEXT("PMRecentlyPlaced"), TNumericLimits<int32>::Lowest() + 1, false ) )
150 Объявляет — int32 SortOrder = 0;
151 Объявляет — FName CategoryName = FBuiltInPlacementCategories::Basic();
152 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("Basic", "Basic"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Basic"), CategoryName, TEXT("PMBasic"), 10 ) )
162 Объявляет — FPlacementCategory* Category = Categories.Find(CategoryName);
163 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryEmptyActor::StaticClass(), SortOrder += 10))
164 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryCharacter::StaticClass(), SortOrder += 10))
165 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPawn::StaticClass(), SortOrder += 10))
166 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPointLight::StaticClass(), SortOrder += 10))
167 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPlayerStart::StaticClass(), SortOrder += 10))
169 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryTriggerBox::StaticClass(), SortOrder += 10))
170 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryTriggerSphere::StaticClass(), SortOrder += 10))
174 Объявляет — int32 SortOrder = 0;
175 Объявляет — FName CategoryName = FBuiltInPlacementCategories::Lights();
176 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("Lights", "Lights"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Lights"), CategoryName, TEXT("PMLights"), 20 ) )
186 Объявляет — FPlacementCategory* Category = Categories.Find(CategoryName);
187 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryDirectionalLight::StaticClass(), SortOrder += 10))
188 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPointLight::StaticClass(), SortOrder += 10))
189 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactorySpotLight::StaticClass(), SortOrder += 10))
190 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryRectLight::StaticClass(), SortOrder += 10))
191 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactorySkyLight::StaticClass(), SortOrder += 10))
196 Объявляет — int32 SortOrder = 0;
197 Объявляет — FName CategoryName = FBuiltInPlacementCategories::Shapes();
198 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("Shapes", "Shapes"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Shapes"), CategoryName, TEXT("PMShapes"), 25 ) )
208 Объявляет — static const FText CubeText = LOCTEXT("Cube", "Cube");
209 Объявляет — static const FText SphereText = LOCTEXT("Sphere", "Sphere");
210 Объявляет — static const FText CylinderText = LOCTEXT("Cylinder", "Cylinder");
211 Объявляет — static const FText ConeText = LOCTEXT("Cone", "Cone");
212 Объявляет — static const FText PlaneText = LOCTEXT("Plane", "Plane");
214 Объявляет — FPlacementCategory* Category = Categories.Find(CategoryName);
217 Объявляет — TSharedPtr<FPlaceableItem> Cube = MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCube.ToString())), FName("ClassThumbnail.Cube"), FName("ClassIcon.Cube"), BasicShapeColorOverride, SortOrder += 10, CubeText);
218 Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*Cube), Cube)
219 Вызывает Category->Items.Add(CreateID(), Cube)
223 Объявляет — TSharedPtr<FPlaceableItem> Sphere = MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicSphere.ToString())), FName("ClassThumbnail.Sphere"), FName("ClassIcon.Sphere"), BasicShapeColorOverride, SortOrder += 10, SphereText);
224 Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*Sphere), Sphere)
225 Вызывает Category->Items.Add(CreateID(), Sphere)
229 Объявляет — TSharedPtr<FPlaceableItem> Cylinder = MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCylinder.ToString())), FName("ClassThumbnail.Cylinder"), FName("ClassIcon.Cylinder"), BasicShapeColorOverride, SortOrder += 10, CylinderText);
230 Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*Cylinder), Cylinder)
231 Вызывает Category->Items.Add(CreateID(), Cylinder)
235 Объявляет — TSharedPtr<FPlaceableItem> Cone = MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCone.ToString())), FName("ClassThumbnail.Cone"), FName("ClassIcon.Cone"), BasicShapeColorOverride, SortOrder += 10, ConeText);
236 Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*Cone), Cone)
237 Вызывает Category->Items.Add(CreateID(), Cone)
241 Объявляет — TSharedPtr<FPlaceableItem> Plane = MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicPlane.ToString())), FName("ClassThumbnail.Plane"), FName("ClassIcon.Plane"), BasicShapeColorOverride, SortOrder += 10, PlaneText);
242 Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*Plane), Plane)
243 Вызывает Category->Items.Add(CreateID(), Plane)
248 Объявляет — int32 SortOrder = 0;
249 Объявляет — FName CategoryName = FBuiltInPlacementCategories::Visual();
251 Объявляет — FPlacementCategoryInfo VfxCategoryInfo = FPlacementCategoryInfo( LOCTEXT("VisualEffects", "Visual Effects"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.VisualEffects"), CategoryName, TEXT("PMVisual"), 30 );
258 Записывает в VfxCategoryInfo.ShortDisplayName значение LOCTEXT("VisualEffectsShortCategoryName", "VFX")
259 Вызывает RegisterPlacementCategory(MoveTemp(VfxCategoryInfo))
261 Объявляет — UActorFactory* PPFactory = GEditor->FindActorFactoryByClassForActorClass(UActorFactoryBoxVolume::StaticClass(), APostProcessVolume::StaticClass());
263 Объявляет — FPlacementCategory* Category = Categories.Find(CategoryName);
264 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(PPFactory, FAssetData(APostProcessVolume::StaticClass()), SortOrder += 10))
265 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactorySkyAtmosphere::StaticClass(), SortOrder += 10))
266 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryVolumetricCloud::StaticClass(), SortOrder += 10))
267 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryExponentialHeightFog::StaticClass(), SortOrder += 10))
268 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryLocalFogVolume::StaticClass(), SortOrder += 10))
269 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactorySphereReflectionCapture::StaticClass(), SortOrder += 10))
270 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBoxReflectionCapture::StaticClass(), SortOrder += 10))
271 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPlanarReflection::StaticClass(), SortOrder += 10))
272 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryDeferredDecal::StaticClass(), SortOrder += 10))
275 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("Volumes", "Volumes"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Volumes"), FBuiltInPlacementCategories::Volumes(), TEXT("PMVolumes"), 40 ) )
285 Вызывает RegisterPlacementCategory( FPlacementCategoryInfo( LOCTEXT("AllClasses", "All"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.All"), FBuiltInPlacementCategories::AllClasses(), TEXT("PMAllClasses"), 50 ) )
295 Если (FSlateApplication::IsInitialized())
298   Объявляет — auto GenerateQuickCreateSection = [this](const FName& SectionName, UToolMenu* InMenu, int MaxItems = 20) { FPlacementCategory* Category = Categories.Find(SectionName); FToolMenuSection& Section = InMenu->AddSection(SectionName, Category->DisplayName); int count = 1; for (auto& Pair : Category->Items) { TSharedPtr<const FPlaceableItem> Item = Pair.Value; // Use NativeName instead of AssetName to allow for multiple item to be registered otherwise can't have different item sharing same FAssetData FToolMenuEntry& NewEntry = Section.AddEntry( FToolMenuEntry::InitWidget(FName(Item->NativeName), SNew(SPlacementAssetMenuEntry, Item), FText(), true, true) ); if (++count > MaxItems) break; } };
318   Объявляет — auto GenerateCategorySubMenu = [this](UToolMenu* InMenu, const FName& InSectionName, const FText& InSectionDisplayName, const FName& PlacementCategory) { RegenerateItemsForCategory(PlacementCategory); FPlacementCategory* Category = Categories.Find(PlacementCategory); if (!Category->Items.IsEmpty()) { FToolMenuSection* InSection = InMenu->FindSection(InSectionName); if (InSection == nullptr) { InSection = &(InMenu->AddSection(InSectionName, InSectionDisplayName)); } FToolMenuEntry& AllSubMenu = InSection->AddSubMenu(PlacementCategory, Category->DisplayName, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([this, PlacementCategory](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection(PlacementCategory); RegenerateItemsForCategory(PlacementCategory); FPlacementCategory* Category = Categories.Find(PlacementCategory); for (auto& Pair : Category->Items) { TSharedPtr<const FPlaceableItem> Item = Pair.Value; // Use NativeName instead of AssetName to allow for multiple item to be registered otherwise can't have different item sharing same FAssetData FToolMenuEntry& NewEntry = Section.AddEntry( FToolMenuEntry::InitWidget(FName(Item->NativeName), SNew(SPlacementAssetMenuEntry, Item), FText(), true, true) ); } }) ); AllSubMenu.Icon = Category->DisplayIcon; } };
354   Объявляет — UToolMenu* ContentMenu = UToolMenus::Get()->ExtendMenu("LevelEditor.LevelEditorToolBar.AddQuickMenu");
355   Объявляет — FName CreateSectionName = TEXT("PMQCreateMenu");
356   Объявляет — FText CreateSectionDisplayName = LOCTEXT("PMQCreateMenu", "Place Actors");
358   Вызывает GenerateCategorySubMenu(ContentMenu, CreateSectionName, CreateSectionDisplayName, FBuiltInPlacementCategories::Basic())
361   Объявляет — FName CategoriesSectionName = TEXT("CreateAllCategories");
362   Вызывает ContentMenu->AddDynamicSection(CategoriesSectionName, FNewToolMenuDelegate::CreateLambda([this, CreateSectionName, CreateSectionDisplayName, GenerateCategorySubMenu](UToolMenu* InMenu) { TArray<FPlacementCategoryInfo> SortedCategories; GetSortedCategories(SortedCategories); for (auto CategoryInfo : SortedCategories) { // Skip Basic and Recent since we add those later if (CategoryInfo.UniqueHandle == FBuiltInPlacementCategories::Basic() || CategoryInfo.UniqueHandle == FBuiltInPlacementCategories::RecentlyPlaced()) continue; GenerateCategorySubMenu(InMenu, CreateSectionName, CreateSectionDisplayName, CategoryInfo.UniqueHandle); } } ), FToolMenuInsert(NAME_None, EToolMenuInsertType::First))
381   Объявляет — const FName& RecentName = FBuiltInPlacementCategories::RecentlyPlaced();
383   Вызывает ContentMenu->AddDynamicSection(RecentName, FNewToolMenuDelegate::CreateLambda([this, GenerateQuickCreateSection, GenerateCategorySubMenu, CreateSectionName, CreateSectionDisplayName](UToolMenu* InMenu) { const FName& RecentName = FBuiltInPlacementCategories::RecentlyPlaced(); FPlacementCategory* RecentCategory = Categories.Find(RecentName); RefreshRecentlyPlaced(); GenerateQuickCreateSection(RecentName, InMenu, 5); } ))
394   Объявляет — FToolMenuSection& BrowserSection = ContentMenu->AddSection(TEXT("PlacementBrowserMenuSection"), FText::GetEmpty(), FToolMenuInsert(RecentName, EToolMenuInsertType::Before));
396   Вызывает BrowserSection.AddMenuEntry(FLevelEditorCommands::Get().OpenPlaceActors)
```

<a id="sym-1077286"></a>

## FPlacementModeModule::StartupModule::__anon13b2ca470102

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 299 · function

```
FPlacementModeModule::StartupModule::__anon13b2ca470102(const FName& SectionName, UToolMenu* InMenu, int MaxItems = 20)
```

Лямбда AST · строки 299–316

```
298 Захват лямбды — [this]
300 Объявляет — FPlacementCategory* Category = Categories.Find(SectionName);
301 Объявляет — FToolMenuSection& Section = InMenu->AddSection(SectionName, Category->DisplayName);
303 Объявляет — int count = 1;
304 Перебор — for (auto& Pair : Category->Items)
306   Объявляет — TSharedPtr<const FPlaceableItem> Item = Pair.Value;
309   Объявляет — FToolMenuEntry& NewEntry = Section.AddEntry( FToolMenuEntry::InitWidget(FName(Item->NativeName), SNew(SPlacementAssetMenuEntry, Item), FText(), true, true) );
313   Если (++count > MaxItems)
314     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1077287"></a>

## FPlacementModeModule::StartupModule::__anon13b2ca470202

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 319 · function

```
FPlacementModeModule::StartupModule::__anon13b2ca470202(UToolMenu* InMenu, const FName& InSectionName, const FText& InSectionDisplayName, const FName& PlacementCategory)
```

Лямбда AST · строки 319–351

```
318 Захват лямбды — [this]
321 Вызывает RegenerateItemsForCategory(PlacementCategory)
322 Объявляет — FPlacementCategory* Category = Categories.Find(PlacementCategory);
323 Если (!Category->Items.IsEmpty())
325   Объявляет — FToolMenuSection* InSection = InMenu->FindSection(InSectionName);
326   Если (InSection == nullptr)
328     Записывает в InSection значение &(InMenu->AddSection(InSectionName, InSectionDisplayName))
331   Объявляет — FToolMenuEntry& AllSubMenu = InSection->AddSubMenu(PlacementCategory, Category->DisplayName, FText::GetEmpty(), FNewToolMenuDelegate::CreateLambda([this, PlacementCategory](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection(PlacementCategory); RegenerateItemsForCategory(PlacementCategory); FPlacementCategory* Category = Categories.Find(PlacementCategory); for (auto& Pair : Category->Items) { TSharedPtr<const FPlaceableItem> Item = Pair.Value; // Use NativeName instead of AssetName to allow for multiple item to be registered otherwise can't have different item sharing same FAssetData FToolMenuEntry& NewEntry = Section.AddEntry( FToolMenuEntry::InitWidget(FName(Item->NativeName), SNew(SPlacementAssetMenuEntry, Item), FText(), true, true) ); } }) );
349   Записывает в AllSubMenu.Icon значение Category->DisplayIcon
```

<a id="sym-1077288"></a>

## FPlacementModeModule::StartupModule::__anon13b2ca470202::__anon13b2ca470302

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 335 · function

```
FPlacementModeModule::StartupModule::__anon13b2ca470202::__anon13b2ca470302(UToolMenu* InMenu)
```

Лямбда AST · строки 335–347

```
334 Захват лямбды — [this, PlacementCategory]
336 Объявляет — FToolMenuSection& Section = InMenu->AddSection(PlacementCategory);
337 Вызывает RegenerateItemsForCategory(PlacementCategory)
338 Объявляет — FPlacementCategory* Category = Categories.Find(PlacementCategory);
339 Перебор — for (auto& Pair : Category->Items)
341   Объявляет — TSharedPtr<const FPlaceableItem> Item = Pair.Value;
343   Объявляет — FToolMenuEntry& NewEntry = Section.AddEntry( FToolMenuEntry::InitWidget(FName(Item->NativeName), SNew(SPlacementAssetMenuEntry, Item), FText(), true, true) );
```

<a id="sym-1077289"></a>

## FPlacementModeModule::StartupModule::__anon13b2ca470402

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 364 · function

```
FPlacementModeModule::StartupModule::__anon13b2ca470402(UToolMenu* InMenu)
```

Лямбда AST · строки 364–376

```
363 Захват лямбды — [this, CreateSectionName, CreateSectionDisplayName, GenerateCategorySubMenu]
365 Объявляет — TArray<FPlacementCategoryInfo> SortedCategories;
366 Вызывает GetSortedCategories(SortedCategories)
367 Перебор — for (auto CategoryInfo : SortedCategories)
370   Если (CategoryInfo.UniqueHandle == FBuiltInPlacementCategories::Basic() || CategoryInfo.UniqueHandle == FBuiltInPlacementCategories::RecentlyPlaced())
372     Переходит к следующей итерации — continue;
374   Вызывает GenerateCategorySubMenu(InMenu, CreateSectionName, CreateSectionDisplayName, CategoryInfo.UniqueHandle)
```

<a id="sym-1077290"></a>

## FPlacementModeModule::StartupModule::__anon13b2ca470502

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 385 · function

```
FPlacementModeModule::StartupModule::__anon13b2ca470502(UToolMenu* InMenu)
```

Лямбда AST · строки 385–390

```
384 Захват лямбды — [this, GenerateQuickCreateSection, GenerateCategorySubMenu, CreateSectionName, CreateSectionDisplayName]
386 Объявляет — const FName& RecentName = FBuiltInPlacementCategories::RecentlyPlaced();
387 Объявляет — FPlacementCategory* RecentCategory = Categories.Find(RecentName);
388 Вызывает RefreshRecentlyPlaced()
389 Вызывает GenerateQuickCreateSection(RecentName, InMenu, 5)
```

<a id="sym-1077291"></a>

## FPlacementModeModule::PreUnloadCallback

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 402 · function

```
void FPlacementModeModule::PreUnloadCallback()
```

AST · строки 402–416

```
404 Объявляет — FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry");
405 Если (AssetRegistryModule)
407   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
408   Если (AssetRegistry)
410     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
411     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
412     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
413     Вызывает AssetRegistry->OnFilesLoaded().RemoveAll(this)
```

<a id="sym-1077292"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 418 · function

```
void FPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & PlacedObjects,UActorFactory * FactoryUsed)
```

AST · строки 418–421

```
420 Вызывает AddToRecentlyPlaced(PlacedObjects, TScriptInterface<IAssetFactoryInterface>(FactoryUsed))
```

<a id="sym-1077293"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 423 · function

```
void FPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & PlacedObjects,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

AST · строки 423–487

```
425 Объявляет — FString FactoryPath;
426 Если (FactoryUsed != NULL)
428   Записывает в FactoryPath значение FactoryUsed.GetObject()->GetPathName()
431 Объявляет — TArray< UObject* > FilteredPlacedObjects;
432 Перебор — for (UObject* PlacedObject : PlacedObjects)
435   Если (PlacedObject == NULL)
437     Переходит к следующей итерации — continue;
441   Если (PlacedObject->IsA(UBrushBuilder::StaticClass()))
443     Переходит к следующей итерации — continue;
446   Вызывает FilteredPlacedObjects.Add(PlacedObject)
450 Если (FilteredPlacedObjects.Num() == 0)
452   Завершает вызов без значения
455 Объявляет — bool Changed = false;
456 Цикл — for (int Index = 0; Index < FilteredPlacedObjects.Num(); Index++)
458   Обновляет Changed операцией |= с RecentlyPlaced.Remove(FActorPlacementInfo(FilteredPlacedObjects[Index]->GetPathName(), FactoryPath)) > 0
461 Цикл — for (int Index = 0; Index < FilteredPlacedObjects.Num(); Index++)
463   Если (FilteredPlacedObjects[Index] != NULL)
465     Вызывает RecentlyPlaced.Insert(FActorPlacementInfo(FilteredPlacedObjects[Index]->GetPathName(), FactoryPath), 0)
466     Записывает в Changed значение true
470 Цикл — for (int Index = RecentlyPlaced.Num() - 1; Index >= 20; Index--)
472   Вызывает RecentlyPlaced.RemoveAt(Index)
473   Записывает в Changed значение true
476 Если (Changed)
478   Объявляет — TArray< FString > RecentlyPlacedAsStrings;
479   Цикл — for (int Index = 0; Index < RecentlyPlaced.Num(); Index++)
481     Вызывает RecentlyPlacedAsStrings.Add(RecentlyPlaced[Index].ToString())
484   Вызывает GConfig->SetArray(TEXT("PlacementMode"), TEXT("RecentlyPlaced"), RecentlyPlacedAsStrings, GEditorPerProjectIni)
485   Вызывает RecentlyPlacedChanged.Broadcast(RecentlyPlaced)
```

<a id="sym-1077294"></a>

## FPlacementModeModule::OnAssetRemoved

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 489 · function

```
void FPlacementModeModule::OnAssetRemoved(const FAssetData &)
```

AST · строки 489–493

```
491 Вызывает RecentlyPlacedChanged.Broadcast(RecentlyPlaced)
492 Вызывает AllPlaceableAssetsChanged.Broadcast()
```

<a id="sym-1077295"></a>

## FPlacementModeModule::OnAssetRenamed

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 495 · function

```
void FPlacementModeModule::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

AST · строки 495–508

```
497 Перебор — for (auto& RecentlyPlacedItem : RecentlyPlaced)
499   Если (RecentlyPlacedItem.ObjectPath == OldObjectPath)
501     Записывает в RecentlyPlacedItem.ObjectPath значение AssetData.GetObjectPathString()
502     Выходит из ближайшего цикла или switch — break;
506 Вызывает RecentlyPlacedChanged.Broadcast(RecentlyPlaced)
507 Вызывает AllPlaceableAssetsChanged.Broadcast()
```

<a id="sym-1077296"></a>

## FPlacementModeModule::OnAssetAdded

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 510 · function

```
void FPlacementModeModule::OnAssetAdded(const FAssetData & AssetData)
```

Передаёт управление AllPlaceableAssetsChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–513

```
512 Вызывает AllPlaceableAssetsChanged.Broadcast()
```

<a id="sym-1077297"></a>

## FPlacementModeModule::OnInitialAssetsScanComplete

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 515 · function

```
void FPlacementModeModule::OnInitialAssetsScanComplete()
```

AST с фрагментами · строки 515–524

```
517 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
518 Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FPlacementModeModule::OnAssetAdded)
519 Вызывает AssetRegistry.OnFilesLoaded().RemoveAll(this)
521 Вызывает RegenerateItemsForCategory(FBuiltInPlacementCategories::AllClasses())
522 Вызывает UE_LOGF(LogPlacementMode, Display, "The Asset Registry is done with its initial scan, the list of placeable classes has been updated.")
523 Вызывает AllPlaceableAssetsChanged.Broadcast()
```

<a id="sym-1077298"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 526 · function

```
void FPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,UActorFactory * FactoryUsed)
```

AST · строки 526–529

```
528 Вызывает AddToRecentlyPlaced(Asset, TScriptInterface<IAssetFactoryInterface>(FactoryUsed))
```

<a id="sym-1077299"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 531 · function

```
void FPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

AST · строки 531–536

```
533 Объявляет — TArray< UObject* > Assets;
534 Вызывает Assets.Add(Asset)
535 Вызывает AddToRecentlyPlaced(Assets, FactoryUsed)
```

<a id="sym-1077300"></a>

## FPlacementModeModule::CreatePlacementModeBrowser

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 538 · function

```
TSharedRef<SWidget> FPlacementModeModule::CreatePlacementModeBrowser(TSharedRef<SDockTab> ParentTab)
```

Возвращает результат SNew с аргументами SPlacementModeTools, ParentTab. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 538–541

```
540 Возвращает SNew(SPlacementModeTools, ParentTab)
```

<a id="sym-1077301"></a>

## FPlacementModeModule::RegisterPlacementCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 543 · function

```
bool FPlacementModeModule::RegisterPlacementCategory(const FPlacementCategoryInfo & Info)
```

AST · строки 543–553

```
545 Если (Categories.Contains(Info.UniqueHandle))
547   Возвращает false
550 Вызывает Categories.Add(Info.UniqueHandle, Info)
551 Вызывает PlacementModeCategoryListChanged.Broadcast()
552 Возвращает true
```

<a id="sym-1077302"></a>

## FPlacementModeModule::UnregisterPlacementCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 555 · function

```
void FPlacementModeModule::UnregisterPlacementCategory(FName Handle)
```

AST · строки 555–561

```
557 Если (Categories.Remove(Handle) && !IsEngineExitRequested())
559   Вызывает PlacementModeCategoryListChanged.Broadcast()
```

<a id="sym-1077303"></a>

## FPlacementModeModule::GetSortedCategories

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 563 · function

```
void FPlacementModeModule::GetSortedCategories(TArray<FPlacementCategoryInfo> & OutCategories) const
```

AST · строки 563–580

```
565 Объявляет — TArray<FName> SortedNames;
566 Вызывает Categories.GenerateKeyArray(SortedNames)
568 Вызывает SortedNames.Sort([&](const FName& A, const FName& B) { return Categories[A].SortOrder < Categories[B].SortOrder; })
572 Вызывает OutCategories.Reset(Categories.Num())
573 Перебор — for (const FName& Name : SortedNames)
575   Если (CategoryPermissionList->PassesFilter(Name))
577     Вызывает OutCategories.Add(Categories[Name])
```

<a id="sym-1077304"></a>

## FPlacementModeModule::GetSortedCategories::__anon13b2ca470602

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 568 · function

```
FPlacementModeModule::GetSortedCategories::__anon13b2ca470602(const FName& A, const FName& B)
```

Лямбда AST · строки 568–570

```
568 Захват лямбды — [&]
569 Возвращает Categories[A].SortOrder < Categories[B].SortOrder
```

<a id="sym-1077305"></a>

## FPlacementModeModule::RegisterPlaceableItem

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 582 · function

```
TOptional<FPlacementModeID> FPlacementModeModule::RegisterPlaceableItem(FName CategoryName,const TSharedRef<FPlaceableItem> & InItem)
```

AST · строки 582–604

```
584 Объявляет — using namespace PlacementModeModuleLocals;
586 Объявляет — FPlacementCategory* Category = Categories.Find(CategoryName);
587 Если (Category )
589   Если ( InItem->DragHandler.IsValid() )
591     Вызывает Category->CustomDraggableItems.Add( InItem )
593   Если (!Category->CustomGenerator)
595     Объявляет — FPlacementModeID ID = CreateID(CategoryName);
596     Вызывает Category->Items.Add(ID.UniqueID, InItem)
598     Вызывает ManuallyCreatedPlaceableItems.Add(MakePlacementInfo(*InItem), InItem)
600     Возвращает ID
603 Возвращает TOptional<FPlacementModeID>()
```

<a id="sym-1077306"></a>

## FPlacementModeModule::UnregisterPlaceableItem

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 606 · function

```
void FPlacementModeModule::UnregisterPlaceableItem(FPlacementModeID ID)
```

AST · строки 606–621

```
608 Объявляет — using namespace PlacementModeModuleLocals;
610 Объявляет — FPlacementCategory* Category = Categories.Find(ID.Category);
611 Если (Category)
613   Объявляет — TSharedPtr<FPlaceableItem> Item;
614   Вызывает Category->Items.RemoveAndCopyValue(ID.UniqueID, Item)
615   Если (Item)
617     Вызывает Category->CustomDraggableItems.Remove(Item.ToSharedRef())
618     Вызывает ManuallyCreatedPlaceableItems.Remove(MakePlacementInfo(*Item))
```

<a id="sym-1077307"></a>

## FPlacementModeModule::RegisterPlaceableItemFilter

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 623 · function

```
bool FPlacementModeModule::RegisterPlaceableItemFilter(TPlaceableItemPredicate Predicate,FName OwnerName)
```

AST · строки 623–633

```
625 Объявляет — TPlaceableItemPredicate& ExistingPredicate = PlaceableItemPredicates.FindOrAdd(OwnerName);
626 Если (!ExistingPredicate)
628   Записывает в ExistingPredicate значение MoveTemp(Predicate)
629   Вызывает PlaceableItemFilteringChanged.Broadcast()
630   Возвращает true
632 Возвращает false
```

<a id="sym-1077308"></a>

## FPlacementModeModule::UnregisterPlaceableItemFilter

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 635 · function

```
void FPlacementModeModule::UnregisterPlaceableItemFilter(FName OwnerName)
```

AST · строки 635–641

```
637 Если (PlaceableItemPredicates.Remove(OwnerName))
639   Вызывает PlaceableItemFilteringChanged.Broadcast()
```

<a id="sym-1077309"></a>

## FPlacementModeModule::GetItemsForCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 643 · function

```
void FPlacementModeModule::GetItemsForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems) const
```

AST · строки 643–656

```
645 Объявляет — const FPlacementCategory* Category = Categories.Find(CategoryName);
646 Если (Category)
648   Перебор — for (auto& Pair : Category->Items)
650     Если (PassesFilters(Pair.Value))
652       Вызывает OutItems.Add(Pair.Value)
```

<a id="sym-1077310"></a>

## FPlacementModeModule::GetFilteredItemsForCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 658 · function

```
void FPlacementModeModule::GetFilteredItemsForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems,TFunctionRef<bool (const TSharedPtr<FPlaceableItem> &)> Filter) const
```

AST · строки 658–674

```
660 Объявляет — const FPlacementCategory* Category = Categories.Find(CategoryName);
661 Если (Category)
663   Перебор — for (auto& Pair : Category->Items)
665     Если (PassesFilters(Pair.Value))
667       Если (Filter(Pair.Value))
669         Вызывает OutItems.Add(Pair.Value)
```

<a id="sym-1077311"></a>

## FPlacementModeModule::GetItemsWithNamesForCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 676 · function

```
void FPlacementModeModule::GetItemsWithNamesForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems,const TArray<FName> & ItemNames) const
```

AST · строки 676–692

```
678 Объявляет — const FPlacementCategory* Category = Categories.Find(CategoryName);
679 Если (Category)
681   Перебор — for (const TTuple<FGuid, TSharedPtr<FPlaceableItem>>& Pair : Category->Items)
683     Объявляет — TSharedPtr<FPlaceableItem> Item = Pair.Value;
684     Объявляет — FName Name = FName( Item->NativeName );
686     Если ( ItemNames.Contains( Name ) )
688       Вызывает OutItems.Add(Pair.Value)
```

<a id="sym-1077312"></a>

## FPlacementModeModule::RegenerateItemsForCategory

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 694 · function

```
void FPlacementModeModule::RegenerateItemsForCategory(FName Category)
```

AST · строки 694–710

```
696 Если (Category == FBuiltInPlacementCategories::RecentlyPlaced())
698   Вызывает RefreshRecentlyPlaced()
700 Иначе
700   Если (Category == FBuiltInPlacementCategories::Volumes())
702     Вызывает RefreshVolumes()
704   Иначе
704     Если (Category == FBuiltInPlacementCategories::AllClasses() || Category == FBuiltInPlacementCategories::Favorites())
706       Вызывает RefreshAllPlaceableClasses()
709 Вызывает PlacementModeCategoryRefreshed.Broadcast(Category)
```

<a id="sym-1077313"></a>

## FPlacementModeModule::RefreshRecentlyPlaced

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 712 · function

```
void FPlacementModeModule::RefreshRecentlyPlaced()
```

AST · строки 712–783

```
714 Объявляет — FPlacementCategory* Category = Categories.Find(FBuiltInPlacementCategories::RecentlyPlaced());
715 Если (!Category)
717   Завершает вызов без значения
720 Вызывает Category->Items.Reset()
723 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
725 Перебор — for (const FActorPlacementInfo& RecentlyPlacedItem : RecentlyPlaced)
728   Объявляет — TWeakPtr<FPlaceableItem>* ManualItem = ManuallyCreatedPlaceableItems.Find(RecentlyPlacedItem);
729   Если (ManualItem)
731     Если (ManualItem->IsValid())
733       Вызывает Category->Items.Add(CreateID(), ManualItem->Pin())
734       Переходит к следующей итерации — continue;
740     Вызывает ManuallyCreatedPlaceableItems.Remove(RecentlyPlacedItem)
743   Объявляет — UObject* Asset = FindObject<UObject>(nullptr, *RecentlyPlacedItem.ObjectPath);
746   Если (Asset == nullptr || !Asset->HasAnyFlags(RF_Standalone))
748     Переходит к следующей итерации — continue;
751   Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(RecentlyPlacedItem.ObjectPath));
753   Если (!AssetData.IsValid())
755     Переходит к следующей итерации — continue;
758   Объявляет — TScriptInterface<IAssetFactoryInterface> Factory;
759   Если (RecentlyPlacedItem.Factory.IsEmpty())
765     Если (UPlacementSubsystem* PlacementSubsystem = GEditor->GetEditorSubsystem<UPlacementSubsystem>())
767       Записывает в Factory значение PlacementSubsystem->FindAssetFactoryFromAssetData(AssetData)
770   Иначе
772     Записывает в Factory значение FindObject<UObject>(nullptr, *RecentlyPlacedItem.Factory)
775   Если (!Factory)
777     Переходит к следующей итерации — continue;
780   Объявляет — TSharedPtr<FPlaceableItem> Ptr = MakeShared<FPlaceableItem>(Factory, AssetData);
781   Вызывает Category->Items.Add(CreateID(), Ptr)
```

<a id="sym-1077314"></a>

## FPlacementModeModule::RefreshVolumes

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 785 · function

```
void FPlacementModeModule::RefreshVolumes()
```

AST · строки 785–809

```
787 Объявляет — FPlacementCategory* Category = Categories.Find(FBuiltInPlacementCategories::Volumes());
788 Если (!Category)
790   Завершает вызов без значения
793 Вызывает Category->Items.Reset()
796 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
798   Объявляет — const UClass* Class = *ClassIt;
800   Если (!Class->HasAllClassFlags(CLASS_NotPlaceable) && !Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists) && Class->IsChildOf(AVolume::StaticClass()) && Class->ClassGeneratedBy == nullptr)
805     Объявляет — UActorFactory* Factory = GEditor->FindActorFactoryByClassForActorClass(UActorFactoryBoxVolume::StaticClass(), Class);
806     Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(Factory, FAssetData(Class)))
```

<a id="sym-1077315"></a>

## FPlacementModeModule::RefreshAllPlaceableClasses

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 811 · function

```
void FPlacementModeModule::RefreshAllPlaceableClasses()
```

AST с фрагментами · строки 811–968

```
814 Объявляет — FPlacementCategory* Category = Categories.Find(FBuiltInPlacementCategories::AllClasses());
815 Если (!Category)
817   Завершает вызов без значения
820 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FPlacementModeModule::RefreshAllPlaceableClasses")
821 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
822 Если (AssetRegistry.IsLoadingAssets())
824   Вызывает UE_LOGF(LogPlacementMode, Display, "The Asset Registry is not yet fully loaded so some placeable classes might be missing.")
827 Вызывает Category->Items.Reset()
830 Перебор — for ( TTuple<FName, FPlacementCategory>& Pair : Categories )
832   Перебор — for ( const TSharedRef<FPlaceableItem>& Draggable : Pair.Value.CustomDraggableItems )
834     Вызывает Category->Items.Add( CreateID(), Draggable.ToSharedPtr() )
839 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryEmptyActor::StaticClass()))
840 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryCharacter::StaticClass()))
841 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryPawn::StaticClass()))
842 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCube.ToString())), FName("ClassThumbnail.Cube"), FName("ClassIcon.Cube"), GetBasicShapeColorOverride(), TOptional<int32>(), LOCTEXT("Cube", "Cube")))
843 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicSphere.ToString())), FName("ClassThumbnail.Sphere"), FName("ClassIcon.Sphere"), GetBasicShapeColorOverride(), TOptional<int32>(), LOCTEXT("Sphere", "Sphere")))
844 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCylinder.ToString())), FName("ClassThumbnail.Cylinder"), FName("ClassIcon.Cylinder"), GetBasicShapeColorOverride(), TOptional<int32>(), LOCTEXT("Cylinder", "Cylinder")))
845 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicCone.ToString())), FName("ClassThumbnail.Cone"), FName("ClassIcon.Cone"), GetBasicShapeColorOverride(), TOptional<int32>(), LOCTEXT("Cone", "Cone")))
846 Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(*UActorFactoryBasicShape::StaticClass(), FAssetData(LoadObject<UStaticMesh>(nullptr, *UActorFactoryBasicShape::BasicPlane.ToString())), FName("ClassThumbnail.Plane"), FName("ClassIcon.Plane"), GetBasicShapeColorOverride(), TOptional<int32>(), LOCTEXT("Plane", "Plane")))
850 Объявляет — TSet<FTopLevelAssetPath> DerivedActorClassNames, DerivedVolumeClassNames, DerivedBrushClassNames;
851 Вызывает AssetRegistry.GetDerivedClassNames({ AActor::StaticClass()->GetClassPathName() }, {}, DerivedActorClassNames)
852 Вызывает AssetRegistry.GetDerivedClassNames({ AVolume::StaticClass()->GetClassPathName() }, {}, DerivedVolumeClassNames)
853 Вызывает AssetRegistry.GetDerivedClassNames({ ABrush::StaticClass()->GetClassPathName() }, {}, DerivedBrushClassNames)
856 Объявляет — const TArray< UActorFactory *>& ActorFactories = GEditor->ActorFactories;
857 Объявляет — TMap<FTopLevelAssetPath, UActorFactory*> ActorFactoryPathMap;
858 Объявляет — FAssetData NoAssetData;
859 Объявляет — FText UnusedErrorMessage;
860 Цикл — for (int32 FactoryIdx = 0; FactoryIdx < ActorFactories.Num(); ++FactoryIdx)
862   Объявляет — UActorFactory* ActorFactory = ActorFactories[FactoryIdx];
863   Если (!ActorFactory)
865     Переходит к следующей итерации — continue;
868   Объявляет — FTopLevelAssetPath ActorClassPath{};
869   Если (ActorFactory->NewActorClass)
871     Записывает в ActorClassPath значение ActorFactory->NewActorClass->GetClassPathName()
873   Иначе
873     Если (!ActorFactory->NewActorClassName.IsEmpty())
875       Если (FPackageName::IsShortPackageName(ActorFactory->NewActorClassName))
879         Объявляет — UObject* OuterPackage = nullptr;
880         Объявляет — FString ResolvedName = ActorFactory->NewActorClassName;
881         Если (ResolveName(OuterPackage, ResolvedName, true, false, LOAD_NoWarn))
883           Записывает в ActorClassPath значение FTopLevelAssetPath{ OuterPackage->GetFName(), FName{ResolvedName} }
886       Иначе
888         Записывает в ActorClassPath значение FTopLevelAssetPath{ ActorFactory->NewActorClassName }
894   Если (!DerivedActorClassNames.Contains(ActorClassPath) || (DerivedBrushClassNames.Contains(ActorClassPath) && !DerivedVolumeClassNames.Contains(ActorClassPath)))
897     Переходит к следующей итерации — continue;
900   Объявляет — const bool bSkipARFilteredAssets = false;
901   Объявляет — FAssetData ActorClassAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath{ActorClassPath}, false, bSkipARFilteredAssets);
904   Объявляет — int32 BPClassFlagsInt;
905   Если (!ActorClassAssetData.GetTagValue(FBlueprintTags::ClassFlags, BPClassFlagsInt) || ActorClassAssetData.IsAssetLoaded())
908     Вызывает ActorFactoryPathMap.Add(ActorClassPath, ActorFactory)
909     Переходит к следующей итерации — continue;
912   Объявляет — const EClassFlags BPClassFlags = static_cast<EClassFlags>(BPClassFlagsInt);
913   Если (EnumHasAllFlags(BPClassFlags, CLASS_NotPlaceable) || EnumHasAnyFlags(BPClassFlags, CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
916     Переходит к следующей итерации — continue;
919   Объявляет — const bool bIsVolume = DerivedVolumeClassNames.Contains(ActorClassPath);
920   Если (bIsVolume)
925     Объявляет — const UClass* AssetClass = Cast<UClass>(ActorClassAssetData.GetAsset());
926     Вызывает ActorFactoryPathMap.Add(ActorClassPath, ActorFactory)
927     Переходит к следующей итерации — continue;
929   Иначе
929     Если (ActorFactory && !ActorFactory->CanCreateActorFrom(NoAssetData, UnusedErrorMessage))
931       Переходит к следующей итерации — continue;
934   Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(ActorFactory, ActorClassAssetData))
938 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
941   Объявляет — const bool bIsSkeletonClass = FKismetEditorUtilities::IsClassABlueprintSkeleton(*ClassIt);
943   Если (!ClassIt->HasAllClassFlags(CLASS_NotPlaceable) && !ClassIt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists) && ClassIt->IsChildOf(AActor::StaticClass()) && (!ClassIt->IsChildOf(ABrush::StaticClass()) || ClassIt->IsChildOf(AVolume::StaticClass())) && !bIsSkeletonClass)
949     Объявляет — UActorFactory* ActorFactory = ActorFactoryPathMap.FindRef(ClassIt->GetClassPathName());
951     Объявляет — const bool bIsVolume = ClassIt->IsChildOf(AVolume::StaticClass());
952     Если (bIsVolume)
954       Записывает в ActorFactory значение GEditor->FindActorFactoryByClassForActorClass(UActorFactoryBoxVolume::StaticClass(), *ClassIt)
956     Иначе
956       Если (ActorFactory && !ActorFactory->CanCreateActorFrom(NoAssetData, UnusedErrorMessage))
958         Переходит к следующей итерации — continue;
961     Вызывает Category->Items.Add(CreateID(), MakeShared<FPlaceableItem>(ActorFactory, FAssetData(*ClassIt)))
965 Вызывает Category->Items.ValueSort([&](const TSharedPtr<FPlaceableItem>& A, const TSharedPtr<FPlaceableItem>& B) { return A->DisplayName.CompareTo(B->DisplayName) < 0; })
```

<a id="sym-1077316"></a>

## FPlacementModeModule::RefreshAllPlaceableClasses::__anon13b2ca470702

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 965 · function

```
FPlacementModeModule::RefreshAllPlaceableClasses::__anon13b2ca470702(const TSharedPtr<FPlaceableItem>& A, const TSharedPtr<FPlaceableItem>& B)
```

Лямбда AST · строки 965–967

```
965 Захват лямбды — [&]
966 Возвращает A->DisplayName.CompareTo(B->DisplayName) < 0
```

<a id="sym-1077317"></a>

## FPlacementModeModule::CreateID

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 970 · function

```
FGuid FPlacementModeModule::CreateID()
```

Возвращает результат FGuid::NewGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–973

```
972 Возвращает FGuid::NewGuid()
```

<a id="sym-1077318"></a>

## FPlacementModeModule::CreateID

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 975 · function

```
FPlacementModeID FPlacementModeModule::CreateID(FName InCategory)
```

AST · строки 975–981

```
977 Объявляет — FPlacementModeID NewID;
978 Записывает в NewID.UniqueID значение CreateID()
979 Записывает в NewID.Category значение InCategory
980 Возвращает NewID
```

<a id="sym-1077319"></a>

## FPlacementModeModule::PassesFilters

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 983 · function

```
bool FPlacementModeModule::PassesFilters(const TSharedPtr<FPlaceableItem> & Item) const
```

AST · строки 983–1030

```
985 Если (PlaceableItemPredicates.Num() == 0)
987   Возвращает true
990 Перебор — for (auto& PredicatePair : PlaceableItemPredicates)
992   Если (PredicatePair.Value(Item))
994     Объявляет — bool bPlaceable = true;
995     Объявляет — UClass* AssetClass = Item->AssetData.GetClass();
996     Если (AssetClass == UClass::StaticClass())
998       Объявляет — UClass* Class = Cast<UClass>(Item->AssetData.GetAsset());
1000       Записывает в bPlaceable значение AssetSelectionUtils::IsClassPlaceable(Class)
1002     Иначе
1002       Если (AssetClass && AssetClass->IsChildOf<UBlueprint>())
1006         Объявляет — FString TagValue;
1008         Если (Item->AssetData.GetTagValue(FBlueprintTags::NativeParentClassPath, TagValue) && !TagValue.IsEmpty())
1011           Объявляет — UClass* NativeParentClass = UClass::TryFindTypeSlow<UClass>(FPackageName::ExportTextPathToObjectPath(TagValue));
1013           Записывает в bPlaceable значение AssetSelectionUtils::IsChildBlueprintPlaceable(NativeParentClass)
1016         Если (bPlaceable && Item->AssetData.GetTagValue(FBlueprintTags::ClassFlags, TagValue) && !TagValue.IsEmpty())
1020           Объявляет — const int32 NotPlaceableFlags = CLASS_NotPlaceable | CLASS_Deprecated | CLASS_Abstract;
1021           Объявляет — uint32 ClassFlags = FCString::Atoi(*TagValue);
1023           Записывает в bPlaceable значение (ClassFlags & NotPlaceableFlags) == CLASS_None
1026     Возвращает bPlaceable
1029 Возвращает false
```

<a id="sym-1077320"></a>

## FPlacementModeModule::OnCategoryPermissionListChanged

Source/Editor/PlacementMode/Private/PlacementModeModule.cpp, строка 1032 · function

```
void FPlacementModeModule::OnCategoryPermissionListChanged()
```

Передаёт управление PlacementModeCategoryListChanged.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает PlacementModeCategoryListChanged.Broadcast()
```

<a id="sym-1077321"></a>

## FSortPlaceableItems::SortItemsByOrderThenName

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 57 · function

```
bool FSortPlaceableItems::SortItemsByOrderThenName(const TSharedPtr<FPlaceableItem> & A,const TSharedPtr<FPlaceableItem> & B)
```

AST · строки 57–78

```
59 Если (A->SortOrder.IsSet())
61   Если (B->SortOrder.IsSet())
63     Возвращает A->SortOrder.GetValue() < B->SortOrder.GetValue()
65   Иначе
67     Возвращает true
70 Иначе
70   Если (B->SortOrder.IsSet())
72     Возвращает false
74   Иначе
76     Возвращает SortItemsByName(A, B)
```

<a id="sym-1077322"></a>

## FSortPlaceableItems::SortItemsByName

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 80 · function

```
bool FSortPlaceableItems::SortItemsByName(const TSharedPtr<FPlaceableItem> & A,const TSharedPtr<FPlaceableItem> & B)
```

AST · строки 80–83

```
82 Возвращает A->DisplayName.CompareTo(B->DisplayName) < 0
```

<a id="sym-1077323"></a>

## PlacementViewFilter::GetBasicStrings

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 88 · function

```
void PlacementViewFilter::GetBasicStrings(const FPlaceableItem & InPlaceableItem,TArray<FString> & OutBasicStrings)
```

AST · строки 88–102

```
90 Вызывает OutBasicStrings.Add(InPlaceableItem.DisplayName.ToString())
92 Если (!InPlaceableItem.NativeName.IsEmpty())
94   Вызывает OutBasicStrings.Add(InPlaceableItem.NativeName)
97 Объявляет — const FString* SourceString = FTextInspector::GetSourceString(InPlaceableItem.DisplayName);
98 Если (SourceString)
100   Вызывает OutBasicStrings.Add(*SourceString)
```

<a id="sym-1077324"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 109 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1077325"></a>

## SPlacementAssetThumbnail::SLATE_BEGIN_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 118 · function

```
SPlacementAssetThumbnail::SLATE_BEGIN_ARGS(SPlacementAssetThumbnail)
```

AST · строки 118–124

```
119 Инициализирует — : _Width( 32 ) , _Height( 32 ) , _AlwaysUseGenericThumbnail( false ) , _AssetTypeColorOverride() , _CustomIconBrush( nullptr )
124 Пустое тело функции.
```

<a id="sym-1077326"></a>

## SPlacementAssetThumbnail::SLATE_ARGUMENT

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 126 · function

```
SPlacementAssetThumbnail::SLATE_ARGUMENT(uint32,Width)
```

Границы Ctags · строки 126–164

```
142 Записывает в Asset значение InAsset
144 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = UThumbnailManager::Get().GetSharedThumbnailPool();
146 Записывает в Thumbnail значение MakeShareable(new FAssetThumbnail(Asset, InArgs._Width, InArgs._Height, ThumbnailPool))
148 Объявляет — TSharedPtr<SImage> ThumbnailImage;
151 Объявляет — TWeakObjectPtr<UClass> ThumbnailClass = MakeWeakObjectPtr( const_cast<UClass*>( FClassIconFinder::GetIconClassForAssetData( Asset, &bIsClassType ) ) );
152 Объявляет — const FName AssetClassName = Asset.AssetClassPath.GetAssetName();
153 Объявляет — const FName DefaultThumbnail = bIsClassType ? NAME_None : FName( *FString::Printf( TEXT("ClassThumbnail.%s"), *AssetClassName.ToString() ) );
154 Объявляет — const FSlateBrush* ThumbnailBrush = !InArgs._ClassThumbnailBrushOverride.IsNone() ? FClassIconFinder::FindThumbnailForClass( nullptr, InArgs._ClassThumbnailBrushOverride ) : FClassIconFinder::FindThumbnailForClass( ThumbnailClass.Get(), DefaultThumbnail );
158 Если ( InArgs._CustomIconBrush )
160   Записывает в ThumbnailBrush значение InArgs._CustomIconBrush
163 Операция — ChildSlot[ SAssignNew( ThumbnailImage, SImage ).Image( ThumbnailBrush ) ]
```

<a id="sym-1077327"></a>

## SPlacementAssetEntry::Construct

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 175 · function

```
void SPlacementAssetEntry::Construct(const FArguments & InArgs,const TSharedPtr<const FPlaceableItem> & InItem)
```

AST · строки 175–325

```
177 Записывает в OnGetMenuContent значение InArgs._OnGetMenuContent
178 Записывает в bIsPressed значение false
180 Записывает в Item значение InItem
182 Объявляет — TSharedPtr< SHorizontalBox > ActorType = SNew( SHorizontalBox );
184 Объявляет — const bool bIsClass = Item->AssetData.GetClass() == UClass::StaticClass();
185 Объявляет — const bool bIsActor = bIsClass ? CastChecked<UClass>(Item->AssetData.GetAsset())->IsChildOf(AActor::StaticClass()) : false;
187 Объявляет — AActor* DefaultActor = nullptr;
188 Если (Item->Factory != nullptr)
190   Записывает в DefaultActor значение Item->Factory->GetDefaultActor(Item->AssetData)
192 Иначе
192   Если (bIsActor)
194     Записывает в DefaultActor значение CastChecked<AActor>(CastChecked<UClass>(Item->AssetData.GetAsset())->GetDefaultObject(false))
197 Объявляет — TSharedPtr<IToolTip> AssetEntryToolTip;
198 Если (PlacementModeTools::bItemInternalsInTooltip)
200   Записывает в AssetEntryToolTip значение FSlateApplicationBase::Get().MakeToolTip( FText::Format(LOCTEXT("ItemInternalsTooltip", "Native Name: {0}\nAsset Path: {1}\nFactory Class: {2}"), FText::FromString(Item->NativeName), FText::FromString(Item->AssetData.GetObjectPathString()), FText::FromString(Item->Factory ? Item->Factory->GetClass()->GetName() : TEXT("None"))))
207 Объявляет — UClass* DocClass = nullptr;
208 Если (DefaultActor != nullptr)
210   Записывает в DocClass значение DefaultActor->GetClass()
211   Если (!AssetEntryToolTip)
213     Записывает в AssetEntryToolTip значение FEditorClassUtils::GetTooltip(DefaultActor->GetClass())
217 Если (!AssetEntryToolTip)
219   Записывает в AssetEntryToolTip значение IDocumentation::Get()->CreateToolTip(Item->DisplayName, nullptr, "Shared/Types/AssetEntries", Item->DisplayName.ToString())
222 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::GetWidgetStyle<FButtonStyle>( "PlacementBrowser.Asset" );
224 Записывает в NormalImage значение &ButtonStyle.Normal
225 Записывает в HoverImage значение &ButtonStyle.Hovered
226 Записывает в PressedImage значение &ButtonStyle.Pressed
227 Объявляет — float ThumbnailBoxWidth = 40;
229 Объявляет — float TextFillWidth = 0.99f;
230 Объявляет — const FMargin DragHandlePadding{ 0.f,0.f,8.f, 0.f };
232 Объявляет — FMargin WholeAssetPadding{ 8.f, 2.f, 12.f, 2.f };
233 Объявляет — const FSlateBrush* WholeAssetBackgroundBrush{ FAppStyle::Get().GetBrush( "PlacementBrowser.Asset.Background" ) };
234 Объявляет — FMargin ThumbnailBoxPadding{ 8.f ,4.f,8.f, 4.f };
235 Объявляет — FMargin AssetTextPadding{ 9, 0, 0, 1 };
236 Объявляет — TSharedRef<SWidget> DraggableAssetEndWidget = SNullWidget::NullWidget;
238 Записывает в WholeAssetPadding значение 0
239 Записывает в WholeAssetBackgroundBrush значение FAppStyle::Get().GetBrush("PlacementBrowser.Asset.ThumbnailBackground")
240 Записывает в ThumbnailBoxPadding значение FMargin{ 4.f,4.f,0.f, 4.f }
241 Записывает в AssetTextPadding значение FMargin{ 4, 0, 8, 1 }
242 Записывает в DraggableAssetEndWidget значение SNew(SBox ) .Padding( DragHandlePadding ) [ SNew(SImage).Image( FAppStyle::GetBrush("VerticalBoxDragIndicatorShort") ) ]
245 Записывает в ThumbnailBoxWidth значение 20
247 Объявляет — const FSlateBrush* CustomIconBrush = nullptr;
248 Если ( Item->DragHandler.IsValid() && Item->DragHandler->IconBrush )
250   Записывает в CustomIconBrush значение Item->DragHandler->IconBrush
253 Операция — ChildSlot .Padding( WholeAssetPadding ) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .BorderImage( WholeAssetBackgroundBrush) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) .Padding(0) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding( ThumbnailBoxPadding ) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( SBox ) .WidthOverride( ThumbnailBoxWidth ) .HeightOverride(40) [ SNew( SPlacementAssetThumbnail, Item->AssetData ) .ClassThumbnailBrushOverride( Item->ClassThumbnailBrushOverride ) .AlwaysUseGenericThumbnail( Item->bAlwaysUseGenericThumbnail ) .AssetTypeColorOverride( FLinearColor::Transparent ) .CustomIconBrush( CustomIconBrush ) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("PlacementBrowser.Asset.LabelBack")) [ SNew( SHorizontalBox) +SHorizontalBox::Slot() .FillContentWidth( TextFillWidth ) .Padding( AssetTextPadding ) .VAlign(VAlign_Center) [ SNew( STextBlock ) .TextStyle( FAppStyle::Get(), "PlacementBrowser.Asset.Name" ) .Text( Item->DisplayName ) .OverflowPolicy( ETextOverflowPolicy::Ellipsis ) .HighlightText( InArgs._HighlightText ) ] + SHorizontalBox::Slot() .VAlign( VAlign_Center ) .AutoWidth() [ DraggableAssetEndWidget ] ] ] ] ] +SOverlay::Slot() [ SNew(SBorder) .BorderImage( this, &SPlacementAssetEntry::GetBorder ) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) ] ]
```

<a id="sym-1077328"></a>

## SPlacementAssetEntry::OnMouseButtonDown

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 327 · function

```
FReply SPlacementAssetEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 327–353

```
329 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
331   Записывает в bIsPressed значение true
333   Возвращает FReply::Handled().DetectDrag( SharedThis( this ), MouseEvent.GetEffectingButton() )
337 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
339   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
341   Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, OnGetMenuContent.IsBound() ? OnGetMenuContent.Execute() : SNullWidget::NullWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect( FPopupTransitionEffect::ContextMenu ) )
349   Возвращает FReply::Handled()
352 Возвращает FReply::Unhandled()
```

<a id="sym-1077329"></a>

## SPlacementAssetEntry::OnMouseButtonUp

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 355 · function

```
FReply SPlacementAssetEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 355–363

```
357 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
359   Записывает в bIsPressed значение false
362 Возвращает FReply::Unhandled()
```

<a id="sym-1077330"></a>

## SPlacementAssetEntry::OnDragDetected

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 365 · function

```
FReply SPlacementAssetEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 365–390

```
367 Записывает в bIsPressed значение false
369 Если (FEditorDelegates::OnAssetDragStarted.IsBound())
371   Объявляет — TArray<FAssetData> DraggedAssetDatas;
372   Вызывает DraggedAssetDatas.Add( Item->AssetData )
373   Вызывает FEditorDelegates::OnAssetDragStarted.Broadcast( DraggedAssetDatas, Item->Factory )
374   Возвращает FReply::Handled()
377 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
379   Если ( Item->DragHandler.IsValid() && Item->DragHandler->GetContentToDrag.IsBound() )
381     Возвращает FReply::Handled().BeginDragDrop( Item->DragHandler->GetContentToDrag.Execute() )
384   Возвращает FReply::Handled().BeginDragDrop(FAssetDragDropOp::New(Item->AssetData, Item->AssetFactory))
386 Иначе
388   Возвращает FReply::Handled()
```

<a id="sym-1077331"></a>

## SPlacementAssetEntry::IsPressed

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 392 · function

```
bool SPlacementAssetEntry::IsPressed() const
```

AST · строки 392–395

```
394 Возвращает bIsPressed
```

<a id="sym-1077332"></a>

## SPlacementAssetEntry::GetBorder

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 397 · function

```
const FSlateBrush * SPlacementAssetEntry::GetBorder() const
```

AST · строки 397–411

```
399 Если ( IsPressed() )
401   Возвращает PressedImage
403 Иначе
403   Если ( IsHovered() )
405     Возвращает HoverImage
407   Иначе
409     Возвращает NormalImage
```

<a id="sym-1077333"></a>

## SPlacementAssetMenuEntry::Construct

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 414 · function

```
void SPlacementAssetMenuEntry::Construct(const FArguments & InArgs,const TSharedPtr<const FPlaceableItem> & InItem)
```

AST · строки 414–517

```
416 Записывает в bIsPressed значение false
418 Вызывает check(InItem.IsValid())
420 Записывает в Item значение InItem
422 Записывает в AssetImage значение nullptr
424 Объявляет — TSharedPtr< SHorizontalBox > ActorType = SNew( SHorizontalBox );
426 Объявляет — const bool bIsClass = Item->AssetData.GetClass() == UClass::StaticClass();
427 Объявляет — const bool bIsActor = bIsClass ? CastChecked<UClass>(Item->AssetData.GetAsset())->IsChildOf(AActor::StaticClass()) : false;
429 Объявляет — AActor* DefaultActor = nullptr;
430 Если (Item->Factory != nullptr)
432   Записывает в DefaultActor значение Item->Factory->GetDefaultActor(Item->AssetData)
434 Иначе
434   Если (bIsActor)
436     Записывает в DefaultActor значение CastChecked<AActor>(CastChecked<UClass>(Item->AssetData.GetAsset())->GetDefaultObject(false))
439 Объявляет — UClass* DocClass = nullptr;
440 Объявляет — TSharedPtr<IToolTip> AssetEntryToolTip;
441 Если (DefaultActor != nullptr)
443   Записывает в DocClass значение DefaultActor->GetClass()
444   Записывает в AssetEntryToolTip значение FEditorClassUtils::GetTooltip(DefaultActor->GetClass())
447 Если (!AssetEntryToolTip.IsValid())
449   Записывает в AssetEntryToolTip значение IDocumentation::Get()->CreateToolTip(Item->DisplayName, nullptr, "Shared/Types/AssetEntries", Item->DisplayName.ToString())
452 Объявляет — const FButtonStyle& ButtonStyle = FAppStyle::Get().GetWidgetStyle<FButtonStyle>( "Menu.Button" );
453 Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat("Menu.MenuIconSize");
455 Записывает в Style значение &ButtonStyle
458 Объявляет — TSharedRef<SWidget> DocWidget = SNew(SSpacer);
459 Если (DocClass != NULL)
461   Записывает в DocWidget значение FEditorClassUtils::GetDocumentationLinkWidget(DocClass)
462   Вызывает DocWidget->SetCursor( EMouseCursor::Default )
465 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SBorder) .BorderImage( this, &SPlacementAssetMenuEntry::GetBorder ) .Cursor( EMouseCursor::GrabHand ) .ToolTip( AssetEntryToolTip ) .Padding(FMargin(10.f, 3.f, 5.f, 3.f)) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding(14.0f, 0.f, 10.f, 0.0f) .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image(this, &SPlacementAssetMenuEntry::GetIcon) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(1.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew( STextBlock ) .ColorAndOpacity(FSlateColor::UseForeground()) .Text( Item->DisplayName ) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::Get().GetBrush("Icons.DragHandle")) ] ] ]
```

<a id="sym-1077334"></a>

## SPlacementAssetMenuEntry::GetIcon

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 520 · function

```
const FSlateBrush * SPlacementAssetMenuEntry::GetIcon() const
```

AST · строки 520–541

```
522 Если (AssetImage != nullptr)
524   Возвращает AssetImage
527 Если (Item->DragHandler && Item->DragHandler->IconBrush)
529   Записывает в AssetImage значение Item->DragHandler->IconBrush
531 Иначе
531   Если (Item->ClassIconBrushOverride != NAME_None)
533     Записывает в AssetImage значение FSlateIconFinder::FindCustomIconBrushForClass(nullptr, TEXT("ClassIcon"), Item->ClassIconBrushOverride)
535   Иначе
537     Записывает в AssetImage значение FSlateIconFinder::FindIconBrushForClass(FClassIconFinder::GetIconClassForAssetData(Item->AssetData))
540 Возвращает AssetImage
```

<a id="sym-1077335"></a>

## SPlacementAssetMenuEntry::TryPlacingItemInLevel

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 543 · function

```
bool SPlacementAssetMenuEntry::TryPlacingItemInLevel(TNotNull<ULevel * > DesiredLevel,AActor * & OutPlacedActor)
```

AST · строки 543–580

```
545 Объявляет — bool bPlacementHandled = false;
546 Если (TScriptInterface<IAssetFactoryInterface> AssetFactory = Item->AssetFactory)
548   Если (UObject* LoadedAsset = Item->AssetData.GetAsset())
550     Объявляет — UE::AssetPlacementUtil::FExtraPlaceAssetOptions PlacementOptions;
551     Записывает в PlacementOptions.bSelectOutput значение true
552     Записывает в PlacementOptions.ObjectFlags значение RF_Transactional
553     Записывает в PlacementOptions.FactoryToUse значение AssetFactory
554     Записывает в PlacementOptions.Name значение NAME_None
556     Объявляет — TArray<FTypedElementHandle> PlacedItemsHandles = FLevelEditorViewportClient::TryPlacingAssetObject(DesiredLevel, LoadedAsset, PlacementOptions);
557     Записывает в bPlacementHandled значение !PlacedItemsHandles.IsEmpty()
560     Если (bPlacementHandled)
562       Перебор — for (const FTypedElementHandle& Element : PlacedItemsHandles)
564         Если (AActor* Actor = ActorElementDataUtil::GetActorFromHandle(Element))
566           Записывает в OutPlacedActor значение Actor
567           Выходит из ближайшего цикла или switch — break;
571       Если (IPlacementModeModule::IsAvailable())
573         Вызывает IPlacementModeModule::Get().AddToRecentlyPlaced(LoadedAsset, AssetFactory)
579 Возвращает bPlacementHandled
```

<a id="sym-1077336"></a>

## SPlacementAssetMenuEntry::OnMouseButtonDown

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 583 · function

```
FReply SPlacementAssetMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 583–593

```
585 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
587   Записывает в bIsPressed значение true
589   Возвращает FReply::Handled().DetectDrag( SharedThis( this ), MouseEvent.GetEffectingButton() )
592 Возвращает FReply::Unhandled()
```

<a id="sym-1077337"></a>

## SPlacementAssetMenuEntry::OnMouseButtonUp

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 595 · function

```
FReply SPlacementAssetMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 595–642

```
597 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
599   Записывает в bIsPressed значение false
603   Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "CreateActor", "Create Actor"));
605   Объявляет — AActor* NewActor = nullptr;
606   Объявляет — bool bPlacementHandled = false;
607   Если (PlacementModeTools::bAllowAssetFactoryInterfaceWorkflowForItems)
609     Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
611       Если (ULevel* DesiredLevel = LevelEditorSubsystem->GetCurrentLevel())
613         Записывает в bPlacementHandled значение TryPlacingItemInLevel(DesiredLevel, NewActor)
619   Если (!bPlacementHandled)
621     Записывает в NewActor значение FLevelEditorActionCallbacks::AddActor(Item->Factory, Item->AssetData, nullptr)
624   Если (NewActor && GCurrentLevelEditingViewportClient)
626     Вызывает GEditor->MoveActorInFrontOfCamera(*NewActor, GCurrentLevelEditingViewportClient->GetViewLocation(), GCurrentLevelEditingViewportClient->GetViewRotation().Vector() )
633   Если (!MouseEvent.IsControlDown())
635     Вызывает FSlateApplication::Get().DismissAllMenus()
638   Возвращает FReply::Handled()
641 Возвращает FReply::Unhandled()
```

<a id="sym-1077338"></a>

## SPlacementAssetMenuEntry::OnDragDetected

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 644 · function

```
FReply SPlacementAssetMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 644–669

```
646 Записывает в bIsPressed значение false
648 Если (FEditorDelegates::OnAssetDragStarted.IsBound())
650   Объявляет — TArray<FAssetData> DraggedAssetDatas;
651   Вызывает DraggedAssetDatas.Add( Item->AssetData )
652   Вызывает FEditorDelegates::OnAssetDragStarted.Broadcast( DraggedAssetDatas, Item->Factory )
653   Возвращает FReply::Handled()
656 Если ( MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ) )
658   Если (Item->DragHandler.IsValid() && Item->DragHandler->GetContentToDrag.IsBound())
660     Возвращает FReply::Handled().BeginDragDrop( Item->DragHandler->GetContentToDrag.Execute() )
663   Возвращает FReply::Handled().BeginDragDrop(FAssetDragDropOp::New(Item->AssetData, Item->AssetFactory))
665 Иначе
667   Возвращает FReply::Handled()
```

<a id="sym-1077339"></a>

## SPlacementAssetMenuEntry::IsPressed

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 671 · function

```
bool SPlacementAssetMenuEntry::IsPressed() const
```

AST · строки 671–674

```
673 Возвращает bIsPressed
```

<a id="sym-1077340"></a>

## SPlacementAssetMenuEntry::GetBorder

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 676 · function

```
const FSlateBrush * SPlacementAssetMenuEntry::GetBorder() const
```

AST · строки 676–690

```
678 Если ( IsPressed() )
680   Возвращает &(Style->Pressed)
682 Иначе
682   Если ( IsHovered() )
684     Возвращает &(Style->Hovered)
686   Иначе
688     Возвращает &(Style->Normal)
```

<a id="sym-1077341"></a>

## SPlacementAssetMenuEntry::GetForegroundColor

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 692 · function

```
FSlateColor SPlacementAssetMenuEntry::GetForegroundColor() const
```

AST · строки 692–706

```
694 Если (IsPressed())
696   Возвращает Style->PressedForeground
698 Иначе
698   Если (IsHovered())
700     Возвращает Style->HoveredForeground
702   Иначе
704     Возвращает Style->NormalForeground
```

<a id="sym-1077342"></a>

## SPlacementModeTools::~SPlacementModeTools

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 709 · function

```
SPlacementModeTools::~SPlacementModeTools()
```

AST · строки 709–719

```
711 Если ( IPlacementModeModule::IsAvailable() )
713   Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
714   Вызывает PlacementModeModule.OnRecentlyPlacedChanged().RemoveAll(this)
715   Вызывает PlacementModeModule.OnAllPlaceableAssetsChanged().RemoveAll(this)
716   Вызывает PlacementModeModule.OnPlacementModeCategoryListChanged().RemoveAll(this)
717   Вызывает PlacementModeModule.OnPlaceableItemFilteringChanged().RemoveAll(this)
```

<a id="sym-1077343"></a>

## SPlacementModeTools::Construct

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 721 · function

```
void SPlacementModeTools::Construct(const FArguments & InArgs,TSharedRef<SDockTab> ParentTab)
```

AST · строки 721–783

```
723 Записывает в bRefreshAllClasses значение false
724 Записывает в bRefreshRecentlyPlaced значение false
725 Записывает в bUpdateShownItems значение true
726 Записывает в bIsRawSearchChange значение false
728 Объявляет — FCategoryDrivenContentBuilderArgs Args( "PlacementModes", UE::DisplayBuilders::FBuilderKeys::Get().PlaceActors() );
729 Записывает в Args.FavoritesCommandName значение FBuiltInPlacementCategories::Favorites()
730 Записывает в Args.ActiveCategoryName значение FBuiltInPlacementCategories::Basic()
732 Записывает в CategoryContentBuilder значение MakeShared<FCategoryDrivenContentBuilder>( Args )
733 Вызывает CategoryContentBuilder->UpdateContentForCategoryDelegate.BindSP( SharedThis( this ), &SPlacementModeTools::UpdateContentForCategory )
735 Записывает в ActiveTabName значение FBuiltInPlacementCategories::Basic()
737 Вызывает ParentTab->SetOnTabDrawerOpened(FSimpleDelegate::CreateSP(this, &SPlacementModeTools::OnTabDrawerOpened))
739 Записывает в SearchTextFilter значение MakeShareable(new FPlacementAssetEntryTextFilter( FPlacementAssetEntryTextFilter::FItemToStringArray::CreateStatic(&PlacementViewFilter::GetBasicStrings) ))
743 Вызывает UpdatePlacementCategories()
745 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar) .Thickness(FVector2D(9.0f, 9.0f));
748 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(8) [ SAssignNew( SearchBoxPtr, SSearchBox ) .HintText(LOCTEXT("SearchPlaceables", "Search Classes")) .OnTextChanged(this, &SPlacementModeTools::OnSearchChanged) .OnTextCommitted(this, &SPlacementModeTools::OnSearchCommitted) ] ] + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Brushes.Panel") ) .Padding(0) [ CategoryContentBuilder->GenerateWidgetSharedRef() ] ] ]
777 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
778 Вызывает PlacementModeModule.OnRecentlyPlacedChanged().AddSP(this, &SPlacementModeTools::RequestRefreshRecentlyPlaced)
779 Вызывает PlacementModeModule.OnAllPlaceableAssetsChanged().AddSP(this, &SPlacementModeTools::RequestRefreshAllClasses)
780 Вызывает PlacementModeModule.OnPlaceableItemFilteringChanged().AddSP(this, &SPlacementModeTools::RequestUpdateShownItems)
781 Вызывает PlacementModeModule.OnPlacementModeCategoryListChanged().AddSP(this, &SPlacementModeTools::UpdatePlacementCategories)
782 Вызывает PlacementModeModule.OnPlacementModeCategoryRefreshed().AddSP(this, &SPlacementModeTools::OnCategoryRefresh)
```

<a id="sym-1077344"></a>

## SPlacementModeTools::GetActiveTab

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 785 · function

```
FName SPlacementModeTools::GetActiveTab() const
```

AST · строки 785–788

```
787 Возвращает IsSearchActive() ? FBuiltInPlacementCategories::AllClasses() : ActiveTabName
```

<a id="sym-1077345"></a>

## SPlacementModeTools::SetActiveTab

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 790 · function

```
void SPlacementModeTools::SetActiveTab(FName TabName)
```

AST · строки 790–797

```
792 Если (TabName != ActiveTabName)
794   Записывает в ActiveTabName значение TabName
795   Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(ActiveTabName)
```

<a id="sym-1077346"></a>

## SPlacementModeTools::UpdateShownItems

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 799 · function

```
void SPlacementModeTools::UpdateShownItems()
```

AST · строки 799–861

```
801 Записывает в bUpdateShownItems значение false
803 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
805 Объявляет — const FPlacementCategoryInfo* Category = PlacementModeModule.GetRegisteredPlacementCategory(GetActiveTab());
806 Если (!Category)
808   Завершает вызов без значения
810 Иначе
810   Если (Category->CustomGenerator && Category->CustomDraggableItems.IsEmpty())
812     Вызывает CategoryContentBuilder->FillWithBuilder( Category->CustomGenerator() )
814   Иначе
814     Если ( IsFavoritesCategorySelected() )
816       Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory( FBuiltInPlacementCategories::AllClasses() )
817       Вызывает PlacementModeModule.GetItemsWithNamesForCategory( FBuiltInPlacementCategories::AllClasses(), FavoriteItems, CategoryContentBuilder->GetFavorites() )
819     Иначе
821       Вызывает FilteredItems.Reset()
823       Если (IsSearchActive())
825         Объявляет — auto Filter = [&](const TSharedPtr<FPlaceableItem>& Item) { return SearchTextFilter->PassesFilter(*Item); };
826         Вызывает PlacementModeModule.GetFilteredItemsForCategory(Category->UniqueHandle, FilteredItems, Filter)
828         Если (Category->bSortable)
830           Вызывает FilteredItems.Sort(&FSortPlaceableItems::SortItemsByName)
833       Иначе
835         Если ( !Category->CustomDraggableItems.IsEmpty() )
837           Перебор — for (TSharedRef<FPlaceableItem> Item : Category->CustomDraggableItems)
839             Вызывает FilteredItems.Add( Item.ToSharedPtr() )
842         Иначе
844           Вызывает PlacementModeModule.GetItemsForCategory(Category->UniqueHandle, FilteredItems)
847         Если (Category->bSortable)
850           Если (Category->UniqueHandle == FBuiltInPlacementCategories::AllClasses())
852             Вызывает FilteredItems.Sort(&FSortPlaceableItems::SortItemsByName)
854           Иначе
856             Вызывает FilteredItems.Sort(&FSortPlaceableItems::SortItemsByOrderThenName)
```

<a id="sym-1077347"></a>

## SPlacementModeTools::UpdateShownItems::__anoncaadc1450102

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 825 · function

```
SPlacementModeTools::UpdateShownItems::__anoncaadc1450102(const TSharedPtr<FPlaceableItem>& Item)
```

Лямбда AST · строки 825–825

```
825 Захват лямбды — [&]
825 Возвращает SearchTextFilter->PassesFilter(*Item)
```

<a id="sym-1077348"></a>

## SPlacementModeTools::IsSearchActive

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 863 · function

```
bool SPlacementModeTools::IsSearchActive() const
```

AST · строки 863–866

```
865 Возвращает !SearchTextFilter->GetRawFilterText().IsEmpty()
```

<a id="sym-1077349"></a>

## SPlacementModeTools::GetPlacementTabCheckedState

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 868 · function

```
ECheckBoxState SPlacementModeTools::GetPlacementTabCheckedState(FName CategoryName) const
```

AST · строки 868–871

```
870 Возвращает ActiveTabName == CategoryName ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1077350"></a>

## SPlacementModeTools::GetPlacementAssetWidget

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 873 · function

```
TSharedRef<SWidget> SPlacementModeTools::GetPlacementAssetWidget(const TSharedPtr<FPlaceableItem> & InItem) const
```

AST · строки 873–883

```
875 Объявляет — TSharedRef<SPlacementAssetEntry> Entry = SNew( SPlacementAssetEntry, InItem.ToSharedRef() ) .HighlightText(this, &SPlacementModeTools::GetHighlightText) .Clipping( EWidgetClipping::ClipToBounds ) .OnGetMenuContent_Lambda( [this, &InItem] () { return CategoryContentBuilder.IsValid() ? CategoryContentBuilder->CreateFavoritesContextMenu( InItem->NativeName ) : SNullWidget::NullWidget; });
882 Возвращает Entry
```

<a id="sym-1077351"></a>

## SPlacementModeTools::GetPlacementAssetWidget::__anoncaadc1450202

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 879 · function

```
SPlacementModeTools::GetPlacementAssetWidget::__anoncaadc1450202()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [this, &InItem]
880 Возвращает CategoryContentBuilder.IsValid() ? CategoryContentBuilder->CreateFavoritesContextMenu( InItem->NativeName ) : SNullWidget::NullWidget
```

<a id="sym-1077352"></a>

## SPlacementModeTools::UpdateContentForCategory

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 885 · function

```
void SPlacementModeTools::UpdateContentForCategory(FName CategoryName,FText CategoryLabel)
```

AST · строки 885–923

```
887 Вызывает SetActiveTab( CategoryName )
888 Вызывает FavoriteItems.Empty()
890 Вызывает CategoryContentBuilder->ClearCategoryContent()
894 Если ( !CategoryName.IsNone() )
896   Объявляет — TGuardValue<bool> IsRawSearchChangeGuard(bIsRawSearchChange, true);
897   Вызывает SearchBoxPtr->SetText( FText::GetEmpty() )
900 Вызывает UpdateShownItems()
902 Объявляет — const FPlacementCategoryInfo* Category = IPlacementModeModule::Get().GetRegisteredPlacementCategory( CategoryName );
903 Если ( Category && Category->CustomGenerator && Category->CustomDraggableItems.IsEmpty() )
905   Вызывает CategoryContentBuilder->FillWithBuilder( Category->CustomGenerator() )
906   Завершает вызов без значения
909 Если ( IsFavoritesCategorySelected() )
911   Перебор — for ( const TSharedPtr<FPlaceableItem>& Item : FavoriteItems )
913     Вызывает CategoryContentBuilder->AddBuilder( GetPlacementAssetWidget( Item ) )
916 Иначе
918   Перебор — for (const TSharedPtr<FPlaceableItem>& Item : FilteredItems)
920     Вызывает CategoryContentBuilder->AddBuilder( GetPlacementAssetWidget(Item) )
```

<a id="sym-1077353"></a>

## SPlacementModeTools::IsFavoritesCategorySelected

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 925 · function

```
bool SPlacementModeTools::IsFavoritesCategorySelected() const
```

AST · строки 925–928

```
927 Возвращает ActiveTabName == FBuiltInPlacementCategories::Favorites() && !IsSearchActive()
```

<a id="sym-1077354"></a>

## SPlacementModeTools::OnCategoryChanged

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 930 · function

```
void SPlacementModeTools::OnCategoryChanged(const ECheckBoxState NewState,FName InCategory)
```

AST · строки 930–936

```
932 Если (NewState == ECheckBoxState::Checked)
934   Вызывает SetActiveTab(InCategory)
```

<a id="sym-1077355"></a>

## SPlacementModeTools::OnTabDrawerOpened

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 938 · function

```
void SPlacementModeTools::OnTabDrawerOpened()
```

AST · строки 938–941

```
940 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBoxPtr, EFocusCause::SetDirectly)
```

<a id="sym-1077356"></a>

## SPlacementModeTools::RequestUpdateShownItems

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 943 · function

```
void SPlacementModeTools::RequestUpdateShownItems()
```

Выполняет присваивание bUpdateShownItems из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 943–946

```
945 Записывает в bUpdateShownItems значение true
```

<a id="sym-1077357"></a>

## SPlacementModeTools::RequestRefreshRecentlyPlaced

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 948 · function

```
void SPlacementModeTools::RequestRefreshRecentlyPlaced(const TArray<FActorPlacementInfo> & RecentlyPlaced)
```

AST · строки 948–954

```
950 Если (GetActiveTab() == FBuiltInPlacementCategories::RecentlyPlaced())
952   Записывает в bRefreshRecentlyPlaced значение true
```

<a id="sym-1077358"></a>

## SPlacementModeTools::RequestRefreshAllClasses

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 956 · function

```
void SPlacementModeTools::RequestRefreshAllClasses()
```

AST · строки 956–962

```
958 Если (GetActiveTab() == FBuiltInPlacementCategories::AllClasses())
960   Записывает в bRefreshAllClasses значение true
```

<a id="sym-1077359"></a>

## SPlacementModeTools::OnCategoryRefresh

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 964 · function

```
void SPlacementModeTools::OnCategoryRefresh(FName CategoryName)
```

AST · строки 964–970

```
966 Если (GetActiveTab() == CategoryName)
968   Вызывает RequestUpdateShownItems()
```

<a id="sym-1077360"></a>

## SPlacementModeTools::UpdatePlacementCategories

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 972 · function

```
void SPlacementModeTools::UpdatePlacementCategories()
```

AST · строки 972–1019

```
974 Объявляет — bool bBasicTabExists = false;
975 Объявляет — FName TabToActivate;
977 Объявляет — TArray<FPlacementCategoryInfo> Categories;
978 Вызывает IPlacementModeModule::Get().GetSortedCategories(Categories)
980 Объявляет — TArray<UE::DisplayBuilders::FBuilderInput> BuilderInputArray;
982 Перебор — for (const FPlacementCategoryInfo& Category : Categories)
984   Объявляет — UE::DisplayBuilders::FBuilderInput InputInfo = UE::DisplayBuilders::FBuilderInput( Category.UniqueHandle, Category.DisplayName, Category.DisplayIcon, EUserInterfaceActionType::ToggleButton );
987   Если (!Category.ShortDisplayName.IsEmpty())
989     Записывает в InputInfo.ButtonArgs.LabelOverride значение Category.ShortDisplayName
992   Вызывает BuilderInputArray.Add( InputInfo )
994   Если (Category.UniqueHandle == FBuiltInPlacementCategories::Basic())
996     Записывает в bBasicTabExists значение true
999   Если (Category.UniqueHandle == ActiveTabName)
1001     Записывает в TabToActivate значение ActiveTabName
1004 Вызывает CategoryContentBuilder->InitializeCategoryButtons( BuilderInputArray )
1006 Если (TabToActivate.IsNone())
1008   Если (bBasicTabExists)
1010     Записывает в TabToActivate значение FBuiltInPlacementCategories::Basic()
1012   Иначе
1012     Если (Categories.Num() > 0)
1014       Записывает в TabToActivate значение Categories[0].UniqueHandle
1018 Вызывает SetActiveTab(TabToActivate)
```

<a id="sym-1077361"></a>

## SPlacementModeTools::Tick

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 1021 · function

```
void SPlacementModeTools::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 1021–1039

```
1023 Если (bRefreshAllClasses)
1025   Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(FBuiltInPlacementCategories::AllClasses())
1026   Записывает в bRefreshAllClasses значение false
1029 Если (bRefreshRecentlyPlaced)
1031   Вызывает IPlacementModeModule::Get().RegenerateItemsForCategory(FBuiltInPlacementCategories::RecentlyPlaced())
1032   Записывает в bRefreshRecentlyPlaced значение false
1035 Если (bUpdateShownItems)
1037   Вызывает UpdateShownItems()
```

<a id="sym-1077362"></a>

## SPlacementModeTools::OnSearchChanged

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 1041 · function

```
void SPlacementModeTools::OnSearchChanged(const FText & InFilterText)
```

AST · строки 1041–1063

```
1045 Если ( !IsSearchActive() )
1047   Записывает в bRefreshAllClasses значение true
1049 Иначе
1051   Записывает в bUpdateShownItems значение true
1054 Объявляет — const FText OldText = SearchTextFilter->GetRawFilterText();
1055 Вызывает SearchTextFilter->SetRawFilterText( InFilterText )
1056 Вызывает SearchBoxPtr->SetError( SearchTextFilter->GetFilterErrorText() )
1058 Если ( !OldText.EqualToCaseIgnored( InFilterText ) && !bIsRawSearchChange )
1060   Вызывает CategoryContentBuilder->SetShowNoCategorySelection( IsSearchActive() )
1061   Вызывает CategoryContentBuilder->UpdateWidget()
```

<a id="sym-1077363"></a>

## SPlacementModeTools::OnSearchCommitted

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 1065 · function

```
void SPlacementModeTools::OnSearchCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

Передаёт управление OnSearchChanged с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 1065–1068

```
1067 Вызывает OnSearchChanged(InFilterText)
```

<a id="sym-1077364"></a>

## SPlacementModeTools::GetHighlightText

Source/Editor/PlacementMode/Private/SPlacementModeTools.cpp, строка 1070 · function

```
FText SPlacementModeTools::GetHighlightText() const
```

Возвращает результат SearchTextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает SearchTextFilter->GetRawFilterText()
```

<a id="sym-1077365"></a>

## TWidgetTypeTraits::SupportsInvalidation

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 24 · function

```
bool TWidgetTypeTraits::SupportsInvalidation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1077366"></a>

## SPlacementAssetEntry::SLATE_BEGIN_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 34 · function

```
SPlacementAssetEntry::SLATE_BEGIN_ARGS(SPlacementAssetEntry)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1077367"></a>

## SPlacementAssetEntry::SLATE_ATTRIBUTE

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 37 · prototype

```
SPlacementAssetEntry::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Highlight this text in the text block
```

<a id="sym-1077368"></a>

## SPlacementAssetEntry::OnMouseButtonDown

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 44 · prototype

```
FReply SPlacementAssetEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077328)

<a id="sym-1077369"></a>

## SPlacementAssetEntry::OnMouseButtonUp

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 45 · prototype

```
FReply SPlacementAssetEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077329)

<a id="sym-1077370"></a>

## SPlacementAssetEntry::OnDragDetected

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 46 · prototype

```
FReply SPlacementAssetEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077330)

<a id="sym-1077371"></a>

## SPlacementAssetEntry::IsPressed

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 48 · prototype

```
bool SPlacementAssetEntry::IsPressed() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077331)

<a id="sym-1077372"></a>

## SPlacementAssetEntry::GetBorder

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 58 · prototype

```
const FSlateBrush * SPlacementAssetEntry::GetBorder() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077332)

<a id="sym-1077373"></a>

## SPlacementAssetMenuEntry::SLATE_BEGIN_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 73 · function

```
SPlacementAssetMenuEntry::SLATE_BEGIN_ARGS(SPlacementAssetMenuEntry)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1077374"></a>

## SPlacementAssetMenuEntry::SLATE_END_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 74 · prototype

```
SPlacementAssetMenuEntry::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1077375"></a>

## SPlacementAssetMenuEntry::OnMouseButtonDown

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 78 · prototype

```
FReply SPlacementAssetMenuEntry::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077336)

<a id="sym-1077376"></a>

## SPlacementAssetMenuEntry::OnMouseButtonUp

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 79 · prototype

```
FReply SPlacementAssetMenuEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077337)

<a id="sym-1077377"></a>

## SPlacementAssetMenuEntry::OnDragDetected

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 80 · prototype

```
FReply SPlacementAssetMenuEntry::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077338)

<a id="sym-1077378"></a>

## SPlacementAssetMenuEntry::IsPressed

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 82 · prototype

```
bool SPlacementAssetMenuEntry::IsPressed() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077339)

<a id="sym-1077379"></a>

## SPlacementAssetMenuEntry::GetForegroundColor

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 86 · prototype

```
FSlateColor SPlacementAssetMenuEntry::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077341)

<a id="sym-1077380"></a>

## SPlacementAssetMenuEntry::TryPlacingItemInLevel

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 88 · prototype

```
bool SPlacementAssetMenuEntry::TryPlacingItemInLevel(TNotNull<ULevel * > DesiredLevel,AActor * & OutPlacedActor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077335)

<a id="sym-1077381"></a>

## SPlacementAssetMenuEntry::GetBorder

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 91 · prototype

```
const FSlateBrush * SPlacementAssetMenuEntry::GetBorder() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077340)

<a id="sym-1077382"></a>

## SPlacementAssetMenuEntry::GetIcon

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 92 · prototype

```
const FSlateBrush * SPlacementAssetMenuEntry::GetIcon() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077334)

<a id="sym-1077383"></a>

## SPlacementModeTools::SLATE_BEGIN_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 105 · function

```
SPlacementModeTools::SLATE_BEGIN_ARGS(SPlacementModeTools)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1077384"></a>

## SPlacementModeTools::SLATE_END_ARGS

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 106 · prototype

```
SPlacementModeTools::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1077385"></a>

## SPlacementModeTools::Construct

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 108 · prototype

```
void SPlacementModeTools::Construct(const FArguments & InArgs,TSharedRef<SDockTab> ParentTab)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077343)

<a id="sym-1077386"></a>

## SPlacementModeTools::~SPlacementModeTools

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 110 · prototype

```
SPlacementModeTools::~SPlacementModeTools()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077342)

<a id="sym-1077387"></a>

## SPlacementModeTools::GetPlacementAssetWidget

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 117 · prototype

```
TSharedRef<SWidget> SPlacementModeTools::GetPlacementAssetWidget(const TSharedPtr<FPlaceableItem> & InItem) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077350)

Комментарий исходника

```
Creates and returns the TSharedRef<SPlacementAssetEntry>for the given TSharedPtr<SPlacementAssetEntry>

@param InItem the FPlaceableItem for which  the TSharedRef<SPlacementAssetEntry> will be created and returned
```

<a id="sym-1077388"></a>

## SPlacementModeTools::UpdateContentForCategory

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 125 · prototype

```
void SPlacementModeTools::UpdateContentForCategory(FName CategoryName,FText CategoryLabel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077352)

Комментарий исходника

```
Given FName CategoryName as the Category that has been clicked, update the FCategoryDrivenContentBuilder with the proper content for the category

@param CategoryName the name of the currently chosen Category
@param CategoryLabel the label for the currently chosen Category
```

<a id="sym-1077389"></a>

## SPlacementModeTools::Tick

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 130 · prototype

```
void SPlacementModeTools::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077361)

Комментарий исходника

```
Begin SWidget
```

<a id="sym-1077390"></a>

## SPlacementModeTools::GetActiveTab

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 135 · prototype

```
FName SPlacementModeTools::GetActiveTab() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077344)

Комментарий исходника

```
Get the identifier of the currently active tab
```

<a id="sym-1077391"></a>

## SPlacementModeTools::SetActiveTab

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 138 · prototype

```
void SPlacementModeTools::SetActiveTab(FName TabName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077345)

Комментарий исходника

```
Changes the active tab
```

<a id="sym-1077392"></a>

## SPlacementModeTools::IsSearchActive

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 141 · prototype

```
bool SPlacementModeTools::IsSearchActive() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077348)

Комментарий исходника

```
Check if a search is active
```

<a id="sym-1077393"></a>

## SPlacementModeTools::IsFavoritesCategorySelected

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 146 · prototype

```
bool SPlacementModeTools::IsFavoritesCategorySelected() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077353)

Комментарий исходника

```
returns true is the favorites category is selected, else it returns false
```

<a id="sym-1077394"></a>

## SPlacementModeTools::UpdateShownItems

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 149 · prototype

```
void SPlacementModeTools::UpdateShownItems()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077346)

Комментарий исходника

```
Update the list of shown items
```

<a id="sym-1077395"></a>

## SPlacementModeTools::RequestUpdateShownItems

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 152 · prototype

```
void SPlacementModeTools::RequestUpdateShownItems()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077356)

Комментарий исходника

```
Requests an update of the shown items
```

<a id="sym-1077396"></a>

## SPlacementModeTools::RequestRefreshRecentlyPlaced

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 155 · prototype

```
void SPlacementModeTools::RequestRefreshRecentlyPlaced(const TArray<FActorPlacementInfo> & RecentlyPlaced)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077357)

Комментарий исходника

```
Requests a refresh of the list of recently placed assets
```

<a id="sym-1077397"></a>

## SPlacementModeTools::RequestRefreshAllClasses

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 158 · prototype

```
void SPlacementModeTools::RequestRefreshAllClasses()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077358)

Комментарий исходника

```
Requests a refresh of placeable assets in the All Classes category
```

<a id="sym-1077398"></a>

## SPlacementModeTools::OnCategoryRefresh

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 161 · prototype

```
void SPlacementModeTools::OnCategoryRefresh(FName CategoryName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077359)

Комментарий исходника

```
Called when the placement module performs a category refresh
```

<a id="sym-1077399"></a>

## SPlacementModeTools::UpdatePlacementCategories

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 164 · prototype

```
void SPlacementModeTools::UpdatePlacementCategories()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077360)

Комментарий исходника

```
Refreshes the list of placement categories
```

<a id="sym-1077400"></a>

## SPlacementModeTools::OnCategoryChanged

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 167 · prototype

```
void SPlacementModeTools::OnCategoryChanged(const ECheckBoxState NewState,FName InCategory)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077354)

Комментарий исходника

```
When the tab is clicked we adjust the check state, so that the right style is displayed.
```

<a id="sym-1077401"></a>

## SPlacementModeTools::OnTabDrawerOpened

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 170 · prototype

```
void SPlacementModeTools::OnTabDrawerOpened()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077355)

Комментарий исходника

```
Called when the placement mode tools are opened from a tab drawer
```

<a id="sym-1077402"></a>

## SPlacementModeTools::GetPlacementTabCheckedState

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 173 · prototype

```
ECheckBoxState SPlacementModeTools::GetPlacementTabCheckedState(FName CategoryName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077349)

Комментарий исходника

```
Gets the tab 'active' state, so that we can show the active style
```

<a id="sym-1077403"></a>

## SPlacementModeTools::OnSearchChanged

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 178 · prototype

```
void SPlacementModeTools::OnSearchChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077362)

Комментарий исходника

```
Called when the search text changes
```

<a id="sym-1077404"></a>

## SPlacementModeTools::OnSearchCommitted

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 179 · prototype

```
void SPlacementModeTools::OnSearchCommitted(const FText & InFilterText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077363)

<a id="sym-1077405"></a>

## SPlacementModeTools::GetHighlightText

Source/Editor/PlacementMode/Private/SPlacementModeTools.h, строка 182 · prototype

```
FText SPlacementModeTools::GetHighlightText() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077364)

Комментарий исходника

```
Get the text that should be highlighted on any items
```

<a id="sym-1077406"></a>

## FActorPlacementInfo::FActorPlacementInfo

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 12 · function

```
FActorPlacementInfo::FActorPlacementInfo(const FString & InObjectPath,const FString & InFactory)
```

AST · строки 12–16

```
13 Инициализирует — : ObjectPath( InObjectPath ) , Factory( InFactory )
15 Пустое тело функции.
```

<a id="sym-1077407"></a>

## FActorPlacementInfo::FActorPlacementInfo

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 18 · function

```
FActorPlacementInfo::FActorPlacementInfo(const FString & String)
```

AST · строки 18–24

```
20 Если ( !String.Split( FString( TEXT(";") ), &ObjectPath, &Factory ) )
22   Записывает в ObjectPath значение String
```

<a id="sym-1077408"></a>

## FActorPlacementInfo::operator ==

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 26 · function

```
bool FActorPlacementInfo::operator ==(const FActorPlacementInfo & Other) const
```

Результат определяет оператор == для левого операнда ObjectPath и правого операнда Other.ObjectPath.

AST · строки 26–29

```
28 Возвращает ObjectPath == Other.ObjectPath
```

<a id="sym-1077409"></a>

## FActorPlacementInfo::operator !=

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 31 · function

```
bool FActorPlacementInfo::operator !=(const FActorPlacementInfo & Other) const
```

Результат определяет оператор != для левого операнда ObjectPath и правого операнда Other.ObjectPath.

AST · строки 31–34

```
33 Возвращает ObjectPath != Other.ObjectPath
```

<a id="sym-1077410"></a>

## FActorPlacementInfo::ToString

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 36 · function

```
FString FActorPlacementInfo::ToString() const
```

AST · строки 36–39

```
38 Возвращает ObjectPath + TEXT(";") + Factory
```

<a id="sym-1077411"></a>

## GetTypeHash

Source/Editor/PlacementMode/Public/ActorPlacementInfo.h, строка 48 · function

```
uint32 GetTypeHash(const FActorPlacementInfo & Object)
```

AST · строки 48–51

```
50 Возвращает HashCombine(GetTypeHash(Object.ObjectPath), GetTypeHash(Object.Factory))
```

<a id="sym-1077412"></a>

## FPlacementModeID::FPlacementModeID

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 29 · prototype

```
FPlacementModeID::FPlacementModeID(const FPlacementModeID &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1077413"></a>

## FPlacementModeID::operator =

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 30 · prototype

```
FPlacementModeID & FPlacementModeID::operator =(const FPlacementModeID &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1077414"></a>

## FPlacementModeID::FPlacementModeID

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 35 · function

```
FPlacementModeID::FPlacementModeID()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1077415"></a>

## FPlacementCategoryInfo::FPlacementCategoryInfo

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 49 · function

```
FPlacementCategoryInfo::FPlacementCategoryInfo(FText InDisplayName,FSlateIcon InDisplayIcon,FName InHandle,FString InTag,int32 InSortOrder=0,bool bInSortable=true)
```

AST · строки 49–52

```
50 Инициализирует — : DisplayName(InDisplayName), DisplayIcon(InDisplayIcon), UniqueHandle(InHandle), SortOrder(InSortOrder), TagMetaData(MoveTemp(InTag)), bSortable(bInSortable)
51 Пустое тело функции.
```

<a id="sym-1077416"></a>

## FPlacementCategoryInfo::FPlacementCategoryInfo

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 54 · function

```
FPlacementCategoryInfo::FPlacementCategoryInfo(FText InDisplayName,FName InHandle,FString InTag,int32 InSortOrder=0,bool bInSortable=true)
```

AST · строки 54–57

```
55 Инициализирует — : DisplayName(InDisplayName), DisplayIcon(), UniqueHandle(InHandle), SortOrder(InSortOrder), TagMetaData(MoveTemp(InTag)), bSortable(bInSortable)
56 Пустое тело функции.
```

<a id="sym-1077417"></a>

## FPlaceableItem::FDragHandler::DECLARE_DELEGATE_RetVal

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 101 · prototype

```
FPlaceableItem::FDragHandler::DECLARE_DELEGATE_RetVal(TSharedRef<FDragDropOperation>,FGetContentToDrag)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<FDragDropOperation>,FGetContentToDrag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1077418"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 114 · function

```
FPlaceableItem::FPlaceableItem()
```

AST · строки 114–116

```
115 Инициализирует — : Factory(nullptr)
116 Пустое тело функции.
```

<a id="sym-1077419"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 119 · function

```
FPlaceableItem::FPlaceableItem(TScriptInterface<IAssetFactoryInterface> InAssetFactory,const FAssetData & InAssetData,TOptional<int32> InSortOrder=TOptional<int32> ())
```

AST · строки 119–128

```
121 Инициализирует — : Factory(Cast<UActorFactory>(InAssetFactory.GetObject())) , AssetFactory(InAssetFactory) , AssetData(InAssetData) , bAlwaysUseGenericThumbnail(false) , SortOrder(InSortOrder)
127 Вызывает AutoSetNativeAndDisplayName()
```

<a id="sym-1077420"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 136 · function

```
FPlaceableItem::FPlaceableItem(UActorFactory * InFactory,const FAssetData & InAssetData,TOptional<int32> InSortOrder=TOptional<int32> ())
```

AST · строки 136–145

```
138 Инициализирует — : Factory(InFactory) , AssetFactory(InFactory) , AssetData(InAssetData) , bAlwaysUseGenericThumbnail(false) , SortOrder(InSortOrder)
144 Вызывает AutoSetNativeAndDisplayName()
```

<a id="sym-1077421"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 149 · function

```
FPlaceableItem::FPlaceableItem(UClass & InActorFactoryClass,TOptional<int32> InSortOrder=TOptional<int32> ())
```

AST · строки 149–157

```
150 Инициализирует — : Factory(GEditor->FindActorFactoryByClass(&InActorFactoryClass)) , AssetFactory(Factory) , AssetData(Factory ? Factory->GetDefaultActorClass(FAssetData()) : FAssetData()) , bAlwaysUseGenericThumbnail(false) , SortOrder(InSortOrder)
156 Вызывает AutoSetNativeAndDisplayName()
```

<a id="sym-1077422"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 160 · function

```
FPlaceableItem::FPlaceableItem(TScriptInterface<IAssetFactoryInterface> InAssetFactory,const FAssetData & InAssetData,FName InClassThumbnailBrushOverride,FName InClassIconBrushOverride,TOptional<FLinearColor> InAssetTypeColorOverride=TOptional<FLinearColor> (),TOptional<int32> InSortOrder=TOptional<int32> (),TOptional<FText> InDisplayName=TOptional<FText> ())
```

AST · строки 160–182

```
168 Инициализирует — : Factory(Cast<UActorFactory>(InAssetFactory.GetObject())) , AssetFactory(InAssetFactory) , AssetData(InAssetData) , ClassThumbnailBrushOverride(InClassThumbnailBrushOverride) , ClassIconBrushOverride(InClassIconBrushOverride) , bAlwaysUseGenericThumbnail(true) , AssetTypeColorOverride(InAssetTypeColorOverride) , SortOrder(InSortOrder)
177 Вызывает AutoSetNativeAndDisplayName()
178 Если (InDisplayName.IsSet())
180   Записывает в DisplayName значение InDisplayName.GetValue()
```

<a id="sym-1077423"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 184 · function

```
FPlaceableItem::FPlaceableItem(TSharedPtr<FPlaceableItem::FDragHandler> InDragHandler,TOptional<int32> InSortOrder,FText InLabel,FString InName)
```

AST · строки 184–195

```
188 Инициализирует — : NativeName( InName ) , DisplayName( InLabel ) , bAlwaysUseGenericThumbnail(false) , SortOrder(InSortOrder) , DragHandler(InDragHandler)
194 Пустое тело функции.
```

<a id="sym-1077424"></a>

## FPlaceableItem::FPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 198 · function

```
FPlaceableItem::FPlaceableItem(UClass & InActorFactoryClass,const FAssetData & InAssetData,FName InClassThumbnailBrushOverride=NAME_None,FName InClassIconBrushOverride=NAME_None,TOptional<FLinearColor> InAssetTypeColorOverride=TOptional<FLinearColor> (),TOptional<int32> InSortOrder=TOptional<int32> (),TOptional<FText> InDisplayName=TOptional<FText> ())
```

AST · строки 198–221

```
207 Инициализирует — : Factory(GEditor->FindActorFactoryByClass(&InActorFactoryClass)) , AssetFactory(Factory) , AssetData(InAssetData) , ClassThumbnailBrushOverride(InClassThumbnailBrushOverride) , ClassIconBrushOverride(InClassIconBrushOverride) , bAlwaysUseGenericThumbnail(true) , AssetTypeColorOverride(InAssetTypeColorOverride) , SortOrder(InSortOrder)
216 Вызывает AutoSetNativeAndDisplayName()
217 Если (InDisplayName.IsSet())
219   Записывает в DisplayName значение InDisplayName.GetValue()
```

<a id="sym-1077425"></a>

## FPlaceableItem::AutoSetNativeAndDisplayName

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 224 · function

```
void FPlaceableItem::AutoSetNativeAndDisplayName()
```

AST · строки 224–243

```
226 Объявляет — UClass* Class = AssetData.GetClass() == UClass::StaticClass() ? Cast<UClass>(AssetData.GetAsset()) : nullptr;
228 Если (Class)
230   Вызывает Class->GetName(NativeName)
231   Записывает в DisplayName значение Class->GetDisplayNameText()
233 Иначе
235   Записывает в NativeName значение AssetData.AssetName.ToString()
236   Если (AssetData.AssetClassPath == UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
239     Вызывает NativeName.RemoveFromEnd(TEXT("_C"))
241   Записывает в DisplayName значение FText::FromString(NativeName)
```

<a id="sym-1077426"></a>

## FPlaceableItem::AutoSetDisplayName

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 246 · function

```
void FPlaceableItem::AutoSetDisplayName()
```

Передаёт управление AutoSetNativeAndDisplayName без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–246

```
246 Вызывает AutoSetNativeAndDisplayName()
```

<a id="sym-1077427"></a>

## FPlaceableItem::GetNativeFName

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 249 · function

```
FName FPlaceableItem::GetNativeFName() const
```

AST · строки 249–256

```
251 Если (NativeFName.IsNone() && !NativeName.IsEmpty())
253   Записывает в NativeFName значение FName(*NativeName)
255 Возвращает NativeFName
```

<a id="sym-1077428"></a>

## FBuiltInPlacementCategories::Favorites

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 302 · function

```
FName FBuiltInPlacementCategories::Favorites()
```

AST · строки 302–302

```
302 Объявляет — static FName Name("Favorites");
302 Возвращает Name
```

<a id="sym-1077429"></a>

## FBuiltInPlacementCategories::RecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 303 · function

```
FName FBuiltInPlacementCategories::RecentlyPlaced()
```

AST · строки 303–303

```
303 Объявляет — static FName Name("RecentlyPlaced");
303 Возвращает Name
```

<a id="sym-1077430"></a>

## FBuiltInPlacementCategories::Basic

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 304 · function

```
FName FBuiltInPlacementCategories::Basic()
```

AST · строки 304–304

```
304 Объявляет — static FName Name("Basic");
304 Возвращает Name
```

<a id="sym-1077431"></a>

## FBuiltInPlacementCategories::Lights

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 305 · function

```
FName FBuiltInPlacementCategories::Lights()
```

AST · строки 305–305

```
305 Объявляет — static FName Name("Lights");
305 Возвращает Name
```

<a id="sym-1077432"></a>

## FBuiltInPlacementCategories::Shapes

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 306 · function

```
FName FBuiltInPlacementCategories::Shapes()
```

AST · строки 306–306

```
306 Объявляет — static FName Name("Shapes");
306 Возвращает Name
```

<a id="sym-1077433"></a>

## FBuiltInPlacementCategories::Visual

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 307 · function

```
FName FBuiltInPlacementCategories::Visual()
```

AST · строки 307–307

```
307 Объявляет — static FName Name("Visual");
307 Возвращает Name
```

<a id="sym-1077434"></a>

## FBuiltInPlacementCategories::Volumes

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 308 · function

```
FName FBuiltInPlacementCategories::Volumes()
```

AST · строки 308–308

```
308 Объявляет — static FName Name("Volumes");
308 Возвращает Name
```

<a id="sym-1077435"></a>

## FBuiltInPlacementCategories::AllClasses

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 309 · function

```
FName FBuiltInPlacementCategories::AllClasses()
```

AST · строки 309–309

```
309 Объявляет — static FName Name("AllClasses");
309 Возвращает Name
```

<a id="sym-1077436"></a>

## IPlacementModeModule::Get

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 322 · function

```
IPlacementModeModule & IPlacementModeModule::Get()
```

Границы Ctags · строки 322–325

```
324 Возвращает FModuleManager::LoadModuleChecked< IPlacementModeModule >( "PlacementMode" )
```

<a id="sym-1077437"></a>

## IPlacementModeModule::IsAvailable

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 332 · function

```
bool IPlacementModeModule::IsAvailable()
```

AST · строки 332–335

```
334 Возвращает FModuleManager::Get().IsModuleLoaded( "PlacementMode" )
```

<a id="sym-1077438"></a>

## IPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 340 · prototype

```
void IPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & Assets,UActorFactory * FactoryUsed=NULL)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077439"></a>

## IPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 341 · function

```
void IPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & Assets,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

AST · строки 341–346

```
345 Вызывает AddToRecentlyPlaced(Assets, Cast<UActorFactory>(FactoryUsed.GetObject()))
```

<a id="sym-1077440"></a>

## IPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 351 · prototype

```
void IPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,UActorFactory * FactoryUsed=NULL)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077441"></a>

## IPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 352 · function

```
void IPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

AST · строки 352–357

```
356 Вызывает AddToRecentlyPlaced(Asset, Cast<UActorFactory>(FactoryUsed.GetObject()))
```

<a id="sym-1077442"></a>

## IPlacementModeModule::GetRecentlyPlaced

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 362 · prototype

```
const TArray<FActorPlacementInfo> & IPlacementModeModule::GetRecentlyPlaced() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077443"></a>

## IPlacementModeModule::DECLARE_EVENT

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 367 · prototype

```
IPlacementModeModule::DECLARE_EVENT(IPlacementModeModule,FOnPlacementModeCategoryListChanged)
```

Явное объявление · строки 367–367

```
Объявляет событие. Аргументы объявления — (IPlacementModeModule,FOnPlacementModeCategoryListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1077444"></a>

## IPlacementModeModule::OnPlacementModeCategoryListChanged

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 368 · prototype

```
FOnPlacementModeCategoryListChanged & IPlacementModeModule::OnPlacementModeCategoryListChanged()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077445"></a>

## IPlacementModeModule::DECLARE_EVENT_OneParam

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 373 · prototype

```
IPlacementModeModule::DECLARE_EVENT_OneParam(IPlacementModeModule,FOnPlacementModeCategoryRefreshed,FName)
```

Явное объявление · строки 373–373

```
Объявляет событие. Аргументы объявления — (IPlacementModeModule,FOnPlacementModeCategoryRefreshed,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1077446"></a>

## IPlacementModeModule::OnPlacementModeCategoryRefreshed

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 374 · prototype

```
FOnPlacementModeCategoryRefreshed & IPlacementModeModule::OnPlacementModeCategoryRefreshed()
```

Явное объявление · строки 374–374

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077447"></a>

## IPlacementModeModule::DECLARE_EVENT_OneParam

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 379 · prototype

```
IPlacementModeModule::DECLARE_EVENT_OneParam(IPlacementModeModule,FOnRecentlyPlacedChanged,const TArray<FActorPlacementInfo> &)
```

Явное объявление · строки 379–379

```
Объявляет событие. Аргументы объявления — (IPlacementModeModule,FOnRecentlyPlacedChanged,const TArray<FActorPlacementInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1077448"></a>

## IPlacementModeModule::OnRecentlyPlacedChanged

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 380 · prototype

```
FOnRecentlyPlacedChanged & IPlacementModeModule::OnRecentlyPlacedChanged()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077449"></a>

## IPlacementModeModule::DECLARE_EVENT

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 385 · prototype

```
IPlacementModeModule::DECLARE_EVENT(IPlacementModeModule,FOnAllPlaceableAssetsChanged)
```

Явное объявление · строки 385–385

```
Объявляет событие. Аргументы объявления — (IPlacementModeModule,FOnAllPlaceableAssetsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1077450"></a>

## IPlacementModeModule::OnAllPlaceableAssetsChanged

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 386 · prototype

```
FOnAllPlaceableAssetsChanged & IPlacementModeModule::OnAllPlaceableAssetsChanged()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077451"></a>

## IPlacementModeModule::DECLARE_EVENT

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 391 · prototype

```
IPlacementModeModule::DECLARE_EVENT(IPlacementModeModule,FOnPlaceableItemFilteringChanged)
```

Явное объявление · строки 391–391

```
Объявляет событие. Аргументы объявления — (IPlacementModeModule,FOnPlaceableItemFilteringChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1077452"></a>

## IPlacementModeModule::OnPlaceableItemFilteringChanged

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 392 · prototype

```
FOnPlaceableItemFilteringChanged & IPlacementModeModule::OnPlaceableItemFilteringChanged()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077453"></a>

## IPlacementModeModule::CreatePlacementModeBrowser

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 397 · prototype

```
TSharedRef<SWidget> IPlacementModeModule::CreatePlacementModeBrowser(TSharedRef<SDockTab> ParentTab)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077454"></a>

## IPlacementModeModule::RegisterPlacementCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 407 · prototype

```
bool IPlacementModeModule::RegisterPlacementCategory(const FPlacementCategoryInfo & Info)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077455"></a>

## IPlacementModeModule::UnregisterPlacementCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 414 · prototype

```
void IPlacementModeModule::UnregisterPlacementCategory(FName Handle)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077456"></a>

## IPlacementModeModule::GetRegisteredPlacementCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 422 · prototype

```
const FPlacementCategoryInfo * IPlacementModeModule::GetRegisteredPlacementCategory(FName UniqueHandle) const
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077457"></a>

## IPlacementModeModule::GetCategoryPermissionList

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 425 · prototype

```
TSharedRef<FNamePermissionList> & IPlacementModeModule::GetCategoryPermissionList()
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077458"></a>

## IPlacementModeModule::GetSortedCategories

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 432 · prototype

```
void IPlacementModeModule::GetSortedCategories(TArray<FPlacementCategoryInfo> & OutCategories) const
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077459"></a>

## IPlacementModeModule::RegisterPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 441 · prototype

```
TOptional<FPlacementModeID> IPlacementModeModule::RegisterPlaceableItem(FName CategoryName,const TSharedRef<FPlaceableItem> & Item)
```

Явное объявление · строки 441–441

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077460"></a>

## IPlacementModeModule::UnregisterPlaceableItem

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 448 · prototype

```
void IPlacementModeModule::UnregisterPlaceableItem(FPlacementModeID ID)
```

Явное объявление · строки 448–448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077461"></a>

## IPlacementModeModule::RegisterPlaceableItemFilter

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 459 · prototype

```
bool IPlacementModeModule::RegisterPlaceableItemFilter(TPlaceableItemPredicate Predicate,FName OwnerName)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077462"></a>

## IPlacementModeModule::UnregisterPlaceableItemFilter

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 465 · prototype

```
void IPlacementModeModule::UnregisterPlaceableItemFilter(FName OwnerName)
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077463"></a>

## IPlacementModeModule::GetItemsForCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 473 · prototype

```
void IPlacementModeModule::GetItemsForCategory(FName Category,TArray<TSharedPtr<FPlaceableItem>> & OutItems) const
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077464"></a>

## IPlacementModeModule::GetFilteredItemsForCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 482 · prototype

```
void IPlacementModeModule::GetFilteredItemsForCategory(FName Category,TArray<TSharedPtr<FPlaceableItem>> & OutItems,TFunctionRef<bool (const TSharedPtr<FPlaceableItem> &)> Filter) const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077465"></a>

## IPlacementModeModule::GetItemsWithNamesForCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 491 · prototype

```
void IPlacementModeModule::GetItemsWithNamesForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems,const TArray<FName> & ItemNames) const
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077466"></a>

## IPlacementModeModule::RegenerateItemsForCategory

Source/Editor/PlacementMode/Public/IPlacementModeModule.h, строка 498 · prototype

```
void IPlacementModeModule::RegenerateItemsForCategory(FName Category)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077467"></a>

## FPlacementCategory::FPlacementCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 11 · function

```
FPlacementCategory::FPlacementCategory(const FPlacementCategoryInfo & SourceInfo)
```

AST · строки 11–15

```
12 Инициализирует — : FPlacementCategoryInfo(SourceInfo)
13 Пустое тело функции.
```

<a id="sym-1077468"></a>

## FPlacementCategory::FPlacementCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 17 · function

```
FPlacementCategory::FPlacementCategory(FPlacementCategory && In)
```

AST · строки 17–20

```
18 Инициализирует — : FPlacementCategoryInfo(MoveTemp(In)) , Items(MoveTemp(In.Items))
20 Пустое тело функции.
```

<a id="sym-1077469"></a>

## FPlacementCategory::operator =

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 22 · function

```
FPlacementCategory & FPlacementCategory::operator =(FPlacementCategory && In)
```

Границы Ctags · строки 22–27

```
24 Вызывает FPlacementCategoryInfo::operator=(MoveTemp(In))
25 Записывает в Items значение MoveTemp(In.Items)
26 Возвращает *this
```

<a id="sym-1077470"></a>

## GetBasicShapeColorOverride

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 32 · prototype

```
TOptional<FLinearColor> GetBasicShapeColorOverride()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077283)

<a id="sym-1077471"></a>

## FPlacementModeModule::FPlacementModeModule

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 38 · prototype

```
FPlacementModeModule::FPlacementModeModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077284)

<a id="sym-1077472"></a>

## FPlacementModeModule::StartupModule

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 43 · prototype

```
void FPlacementModeModule::StartupModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077285)

Комментарий исходника

```
Called right after the module's DLL has been loaded and the module object has been created
```

<a id="sym-1077473"></a>

## FPlacementModeModule::PreUnloadCallback

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 48 · prototype

```
void FPlacementModeModule::PreUnloadCallback()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077291)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1077474"></a>

## FPlacementModeModule::DECLARE_DERIVED_EVENT

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 50 · prototype

```
FPlacementModeModule::DECLARE_DERIVED_EVENT(FPlacementModeModule,IPlacementModeModule::FOnPlacementModeCategoryListChanged,FOnPlacementModeCategoryListChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1077475"></a>

## FPlacementModeModule::OnPlacementModeCategoryListChanged

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 51 · function

```
FOnPlacementModeCategoryListChanged & FPlacementModeModule::OnPlacementModeCategoryListChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает PlacementModeCategoryListChanged
```

<a id="sym-1077476"></a>

## FPlacementModeModule::DECLARE_DERIVED_EVENT

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 53 · prototype

```
FPlacementModeModule::DECLARE_DERIVED_EVENT(FPlacementModeModule,IPlacementModeModule::FOnPlacementModeCategoryRefreshed,FOnPlacementModeCategoryRefreshed)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1077477"></a>

## FPlacementModeModule::OnPlacementModeCategoryRefreshed

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 54 · function

```
FOnPlacementModeCategoryRefreshed & FPlacementModeModule::OnPlacementModeCategoryRefreshed()
```

Границы Ctags · строки 54–54

```
54 Возвращает PlacementModeCategoryRefreshed
```

<a id="sym-1077478"></a>

## FPlacementModeModule::DECLARE_DERIVED_EVENT

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 56 · prototype

```
FPlacementModeModule::DECLARE_DERIVED_EVENT(FPlacementModeModule,IPlacementModeModule::FOnRecentlyPlacedChanged,FOnRecentlyPlacedChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1077479"></a>

## FPlacementModeModule::OnRecentlyPlacedChanged

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 57 · function

```
FOnRecentlyPlacedChanged & FPlacementModeModule::OnRecentlyPlacedChanged()
```

Границы Ctags · строки 57–57

```
57 Возвращает RecentlyPlacedChanged
```

<a id="sym-1077480"></a>

## FPlacementModeModule::DECLARE_DERIVED_EVENT

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 59 · prototype

```
FPlacementModeModule::DECLARE_DERIVED_EVENT(FPlacementModeModule,IPlacementModeModule::FOnAllPlaceableAssetsChanged,FOnAllPlaceableAssetsChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1077481"></a>

## FPlacementModeModule::OnAllPlaceableAssetsChanged

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 60 · function

```
FOnAllPlaceableAssetsChanged & FPlacementModeModule::OnAllPlaceableAssetsChanged()
```

Границы Ctags · строки 60–60

```
60 Возвращает AllPlaceableAssetsChanged
```

<a id="sym-1077482"></a>

## FPlacementModeModule::DECLARE_DERIVED_EVENT

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 62 · prototype

```
FPlacementModeModule::DECLARE_DERIVED_EVENT(FPlacementModeModule,IPlacementModeModule::FOnPlaceableItemFilteringChanged,FOnPlaceableItemFilteringChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1077483"></a>

## FPlacementModeModule::OnPlaceableItemFilteringChanged

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 63 · function

```
FOnPlaceableItemFilteringChanged & FPlacementModeModule::OnPlaceableItemFilteringChanged()
```

Границы Ctags · строки 63–63

```
63 Возвращает PlaceableItemFilteringChanged
```

<a id="sym-1077484"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 68 · prototype

```
void FPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & PlacedObjects,UActorFactory * FactoryUsed=NULL)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077292)

Комментарий исходника

```
Add the specified assets to the recently placed items list
```

<a id="sym-1077485"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 69 · prototype

```
void FPlacementModeModule::AddToRecentlyPlaced(const TArray<UObject * > & Assets,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077293)

<a id="sym-1077486"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 74 · prototype

```
void FPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,UActorFactory * FactoryUsed=NULL)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077298)

Комментарий исходника

```
Add the specified asset to the recently placed items list
```

<a id="sym-1077487"></a>

## FPlacementModeModule::AddToRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 75 · prototype

```
void FPlacementModeModule::AddToRecentlyPlaced(UObject * Asset,TScriptInterface<IAssetFactoryInterface> FactoryUsed)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077299)

<a id="sym-1077488"></a>

## FPlacementModeModule::GetRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 80 · function

```
const TArray<FActorPlacementInfo> & FPlacementModeModule::GetRecentlyPlaced() const
```

Границы Ctags · строки 80–83

```
82 Возвращает RecentlyPlaced
```

<a id="sym-1077489"></a>

## FPlacementModeModule::CreatePlacementModeBrowser

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 85 · prototype

```
TSharedRef<SWidget> FPlacementModeModule::CreatePlacementModeBrowser(TSharedRef<SDockTab> ParentTab)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077300)

<a id="sym-1077490"></a>

## FPlacementModeModule::RegisterPlacementCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 87 · prototype

```
bool FPlacementModeModule::RegisterPlacementCategory(const FPlacementCategoryInfo & Info)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077301)

<a id="sym-1077491"></a>

## FPlacementModeModule::GetRegisteredPlacementCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 89 · function

```
const FPlacementCategoryInfo * FPlacementModeModule::GetRegisteredPlacementCategory(FName CategoryName) const
```

Возвращает результат Categories.Find с аргументами CategoryName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Categories.Find(CategoryName)
```

<a id="sym-1077492"></a>

## FPlacementModeModule::UnregisterPlacementCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 94 · prototype

```
void FPlacementModeModule::UnregisterPlacementCategory(FName Handle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077302)

<a id="sym-1077493"></a>

## FPlacementModeModule::GetCategoryPermissionList

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 96 · function

```
TSharedRef<FNamePermissionList> & FPlacementModeModule::GetCategoryPermissionList()
```

Границы Ctags · строки 96–96

```
96 Возвращает CategoryPermissionList
```

<a id="sym-1077494"></a>

## FPlacementModeModule::GetSortedCategories

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 98 · prototype

```
void FPlacementModeModule::GetSortedCategories(TArray<FPlacementCategoryInfo> & OutCategories) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077303)

<a id="sym-1077495"></a>

## FPlacementModeModule::RegisterPlaceableItem

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 100 · prototype

```
TOptional<FPlacementModeID> FPlacementModeModule::RegisterPlaceableItem(FName CategoryName,const TSharedRef<FPlaceableItem> & InItem)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077305)

<a id="sym-1077496"></a>

## FPlacementModeModule::UnregisterPlaceableItem

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 102 · prototype

```
void FPlacementModeModule::UnregisterPlaceableItem(FPlacementModeID ID)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077306)

<a id="sym-1077497"></a>

## FPlacementModeModule::RegisterPlaceableItemFilter

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 104 · prototype

```
bool FPlacementModeModule::RegisterPlaceableItemFilter(TPlaceableItemPredicate Predicate,FName OwnerName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077307)

<a id="sym-1077498"></a>

## FPlacementModeModule::UnregisterPlaceableItemFilter

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 106 · prototype

```
void FPlacementModeModule::UnregisterPlaceableItemFilter(FName OwnerName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077308)

<a id="sym-1077499"></a>

## FPlacementModeModule::GetItemsForCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 108 · prototype

```
void FPlacementModeModule::GetItemsForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077309)

<a id="sym-1077500"></a>

## FPlacementModeModule::GetFilteredItemsForCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 110 · prototype

```
void FPlacementModeModule::GetFilteredItemsForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems,TFunctionRef<bool (const TSharedPtr<FPlaceableItem> &)> Filter) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077310)

<a id="sym-1077501"></a>

## FPlacementModeModule::GetItemsWithNamesForCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 119 · prototype

```
void FPlacementModeModule::GetItemsWithNamesForCategory(FName CategoryName,TArray<TSharedPtr<FPlaceableItem>> & OutItems,const TArray<FName> & ItemNames) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077311)

Комментарий исходника

```
Puts the FPlaceableItem instances with names matching the FNames in ItemNames for the placement category CategoryName in the OutItems TArray

@param CategoryName the name of the Placement category that contains the FPlaceableItems
@param OutItems  the TArray to fill with the Items that match the names in ItemNames
@param ItemNames the names of the FPlaceableItem instances to put in OutItems
```

<a id="sym-1077502"></a>

## FPlacementModeModule::RegenerateItemsForCategory

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 121 · prototype

```
void FPlacementModeModule::RegenerateItemsForCategory(FName Category)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077312)

<a id="sym-1077503"></a>

## FPlacementModeModule::OnAssetRemoved

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 125 · prototype

```
void FPlacementModeModule::OnAssetRemoved(const FAssetData &)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077294)

<a id="sym-1077504"></a>

## FPlacementModeModule::OnAssetRenamed

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 126 · prototype

```
void FPlacementModeModule::OnAssetRenamed(const FAssetData & AssetData,const FString & OldObjectPath)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077295)

<a id="sym-1077505"></a>

## FPlacementModeModule::OnAssetAdded

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 127 · prototype

```
void FPlacementModeModule::OnAssetAdded(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077296)

<a id="sym-1077506"></a>

## FPlacementModeModule::OnInitialAssetsScanComplete

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 128 · prototype

```
void FPlacementModeModule::OnInitialAssetsScanComplete()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077297)

<a id="sym-1077507"></a>

## FPlacementModeModule::RefreshRecentlyPlaced

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 130 · prototype

```
void FPlacementModeModule::RefreshRecentlyPlaced()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077313)

<a id="sym-1077508"></a>

## FPlacementModeModule::RefreshVolumes

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 131 · prototype

```
void FPlacementModeModule::RefreshVolumes()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077314)

<a id="sym-1077509"></a>

## FPlacementModeModule::RefreshAllPlaceableClasses

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 132 · prototype

```
void FPlacementModeModule::RefreshAllPlaceableClasses()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077315)

<a id="sym-1077510"></a>

## FPlacementModeModule::CreateID

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 134 · prototype

```
FGuid FPlacementModeModule::CreateID()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077317)

<a id="sym-1077511"></a>

## FPlacementModeModule::CreateID

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 135 · prototype

```
FPlacementModeID FPlacementModeModule::CreateID(FName InCategory)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077318)

<a id="sym-1077512"></a>

## FPlacementModeModule::PassesFilters

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 137 · prototype

```
bool FPlacementModeModule::PassesFilters(const TSharedPtr<FPlaceableItem> & Item) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077319)

<a id="sym-1077513"></a>

## FPlacementModeModule::OnCategoryPermissionListChanged

Source/Editor/PlacementMode/Public/PlacementModeModule.h, строка 139 · prototype

```
void FPlacementModeModule::OnCategoryPermissionListChanged()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077320)

<a id="sym-1077514"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(PluginWarden)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1077515"></a>

## FPluginWardenAuthorizer::FPluginWardenAuthorizer

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.cpp, строка 35 · function

```
FPluginWardenAuthorizer::FPluginWardenAuthorizer(const FText & InPluginFriendlyName,const FString & InPluginItemId,const FString & InPluginOfferId,const EEntitlementCacheLevelRequest InCacheLevel)
```

AST · строки 35–51

```
36 Инициализирует — : CurrentState(EPluginAuthorizationState::Initializing) , CacheLevel(InCacheLevel) , WaitingTime(0) , PluginFriendlyName(InPluginFriendlyName) , PluginItemId(InPluginItemId) , PluginOfferId(InPluginOfferId) , NumAuthorizationRetries(0) , NumSignInRetries(0) , NumLauncherRetries(0) , CurrentWaitLoopNumber(0)
47 Объявляет — TSharedRef<IPortalServiceLocator> ServiceLocator = GEditor->GetServiceLocator();
48 Записывает в PortalWindowService значение ServiceLocator->GetServiceRef<IPortalApplicationWindow>()
49 Записывает в PortalUserService значение ServiceLocator->GetServiceRef<IPortalUser>()
50 Записывает в PortalUserLoginService значение ServiceLocator->GetServiceRef<IPortalUserLogin>()
```

<a id="sym-1077516"></a>

## FPluginWardenAuthorizer::UpdateAuthorizationState

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.cpp, строка 53 · function

```
EPluginAuthorizationState FPluginWardenAuthorizer::UpdateAuthorizationState(float DeltaTime)
```

AST · строки 53–311

```
55 Объявляет — EPluginAuthorizationState NewState = CurrentState;
57 Выбор ветви — switch ( CurrentState )
59   Ветка EPluginAuthorizationState::Initializing
61     Записывает в WaitingTime значение 0
62     Если ( PortalWindowService->IsAvailable() && PortalUserService->IsAvailable() )
64       Записывает в NewState значение EPluginAuthorizationState::AuthorizePlugin
66     Иначе
68       Записывает в NewState значение EPluginAuthorizationState::StartLauncher
70     Выходит из ближайшего цикла или switch — break;
72   Ветка EPluginAuthorizationState::StartLauncher
74     Записывает в WaitingTime значение 0
75     Объявляет — ILauncherPlatform* LauncherPlatform = FLauncherPlatformModule::Get();
77     Если (LauncherPlatform != nullptr )
79       Если ( !FPlatformProcess::IsApplicationRunning(TEXT("EpicGamesLauncher")) && !FPlatformProcess::IsApplicationRunning(TEXT("EpicGamesLauncher-Mac-Shipping")) )
82         Объявляет — FOpenLauncherOptions SilentOpen;
83         Если (LauncherPlatform->OpenLauncher(SilentOpen) )
85           Записывает в NewState значение EPluginAuthorizationState::StartLauncher_Waiting
87         Иначе
89           Записывает в NewState значение EPluginAuthorizationState::LauncherStartFailed
92       Иначе
95         Записывает в NewState значение EPluginAuthorizationState::StartLauncher_Waiting
98     Иначе
100       Записывает в NewState значение EPluginAuthorizationState::LauncherStartFailed
102     Выходит из ближайшего цикла или switch — break;
104   Ветка EPluginAuthorizationState::StartLauncher_Waiting
106     Вызывает UE_LOGF(PluginWarden, Log, "Waiting for launcher to run for the past %f seconds", WaitingTime)
107     Если ( FPlatformProcess::IsApplicationRunning(TEXT("EpicGamesLauncher")) && PortalWindowService->IsAvailable() && PortalUserService->IsAvailable() )
109       Записывает в NewState значение EPluginAuthorizationState::AuthorizePlugin
111     Иначе
113       Обновляет WaitingTime операцией += с DeltaTime
115     Выходит из ближайшего цикла или switch — break;
117   Ветка EPluginAuthorizationState::AuthorizePlugin
119     Записывает в WaitingTime значение 0
120     Записывает в EntitlementResult значение PortalUserService->IsEntitledToItem(PluginItemId, CacheLevel)
121     Записывает в NewState значение EPluginAuthorizationState::AuthorizePlugin_Waiting
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EPluginAuthorizationState::AuthorizePlugin_Waiting
126     Обновляет WaitingTime операцией += с DeltaTime
128     Вызывает check(EntitlementResult.GetFuture().IsValid())
129     Если ( EntitlementResult.GetFuture().IsReady() )
131       Объявляет — FPortalUserIsEntitledToItemResult Entitlement = EntitlementResult.GetFuture().Get();
132       Если ( Entitlement.IsEntitled )
134         Записывает в NewState значение EPluginAuthorizationState::Authorized
136       Иначе
138         Записывает в NewState значение EPluginAuthorizationState::IsUserSignedIn
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EPluginAuthorizationState::IsUserSignedIn
146     Записывает в WaitingTime значение 0
147     Записывает в UserDetailsResult значение PortalUserService->GetUserDetails()
148     Записывает в NewState значение EPluginAuthorizationState::IsUserSignedIn_Waiting
149     Выходит из ближайшего цикла или switch — break;
151   Ветка EPluginAuthorizationState::IsUserSignedIn_Waiting
153     Обновляет WaitingTime операцией += с DeltaTime
155     Вызывает check(UserDetailsResult.GetFuture().IsValid())
156     Если ( UserDetailsResult.GetFuture().IsReady() )
158       Объявляет — FPortalUserDetails UserDetails = UserDetailsResult.GetFuture().Get();
160       Если ( UserDetails.IsSignedIn )
162         Объявляет — FPortalUserIsEntitledToItemResult Entitlement = EntitlementResult.GetFuture().Get();
163         Если ( Entitlement.RetrievedFromCacheLevel == EEntitlementCacheLevelRetrieved::None )
167           Если ( ++NumAuthorizationRetries < MaxAuthorizationRetries )
169             Записывает в NewState значение EPluginAuthorizationState::AuthorizePlugin
171           Иначе
174             Записывает в NewState значение EPluginAuthorizationState::Unauthorized
177         Иначе
180           Записывает в NewState значение EPluginAuthorizationState::Unauthorized
183       Иначе
187         Если ( PortalUserLoginService->IsAvailable() )
189           Записывает в NewState значение EPluginAuthorizationState::SigninRequired
191         Иначе
191           Если ( ++NumLauncherRetries < MaxLauncherRetries )
195             Записывает в NewState значение EPluginAuthorizationState::StartLauncher
197           Иначе
200             Записывает в NewState значение EPluginAuthorizationState::SigninFailed
205     Выходит из ближайшего цикла или switch — break;
207   Ветка EPluginAuthorizationState::SigninRequired
209     Записывает в WaitingTime значение 0
210     Записывает в UserSigninResult значение PortalUserLoginService->PromptUserForSignIn()
211     Записывает в NewState значение EPluginAuthorizationState::SigninRequired_Waiting
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EPluginAuthorizationState::SigninRequired_Waiting
218     Вызывает check(UserSigninResult.GetFuture().IsValid())
219     Если ( UserSigninResult.GetFuture().IsReady() )
223       Объявляет — bool IsUserPromptHandled = UserSigninResult.GetFuture().Get();
224       Если ( IsUserPromptHandled )
227         Записывает в UserDetailsResult значение PortalUserService->GetUserDetails()
228         Записывает в NewState значение EPluginAuthorizationState::Signin_Waiting
229         Записывает в WaitingTime значение 0
231       Иначе
235         Если ( ++NumSignInRetries < MaxSigninRetries )
237           Если (PortalUserLoginService->IsAvailable())
239             Записывает в NewState значение EPluginAuthorizationState::SigninRequired
241           Иначе
243             Записывает в NewState значение EPluginAuthorizationState::StartLauncher
246         Иначе
249           Записывает в NewState значение EPluginAuthorizationState::SigninFailed
254     Выходит из ближайшего цикла или switch — break;
257   Ветка EPluginAuthorizationState::Signin_Waiting
259     Обновляет WaitingTime операцией += с DeltaTime
260     Вызывает UE_LOGF(PluginWarden, Log, "Waiting for sign in for the past %f seconds", WaitingTime)
262     Вызывает check(UserDetailsResult.GetFuture().IsValid())
263     Если ( UserDetailsResult.GetFuture().IsReady() )
265       Объявляет — FPortalUserDetails UserDetails = UserDetailsResult.GetFuture().Get();
266       Объявляет — int CurrentWaitSec = ((int)WaitingTime);
268       Если ( UserDetails.IsSignedIn )
271         Записывает в NewState значение EPluginAuthorizationState::AuthorizePlugin
273       Иначе
273         Если ( ( CurrentWaitSec % UserDetailsCheckPeriod ) == 0 && CurrentWaitSec != CurrentWaitLoopNumber )
276           Записывает в UserDetailsResult значение PortalUserService->GetUserDetails()
280     Выходит из ближайшего цикла или switch — break;
285 Выбор ветви — switch ( NewState )
287   Ветка EPluginAuthorizationState::StartLauncher_Waiting
288   Ветка EPluginAuthorizationState::AuthorizePlugin_Waiting
289   Ветка EPluginAuthorizationState::IsUserSignedIn_Waiting
290   Ветка EPluginAuthorizationState::SigninRequired_Waiting
292     Если ( WaitingTime > (float)GeneralWaitingTimeout)
294       Записывает в NewState значение EPluginAuthorizationState::Timeout
296     Выходит из ближайшего цикла или switch — break;
298   Ветка EPluginAuthorizationState::Signin_Waiting
300     Если ( WaitingTime > (float)SigninWaitingTimeout )
302       Записывает в NewState значение EPluginAuthorizationState::SigninFailed
305     Выходит из ближайшего цикла или switch — break;
308 Записывает в CurrentState значение NewState
310 Возвращает CurrentState
```

<a id="sym-1077517"></a>

## FPluginWardenAuthorizer::FPluginWardenAuthorizer

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.h, строка 37 · prototype

```
FPluginWardenAuthorizer::FPluginWardenAuthorizer(const FText & InPluginFriendlyName,const FString & InPluginItemId,const FString & InPluginOfferId,const EEntitlementCacheLevelRequest InCacheLevel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077515)

<a id="sym-1077518"></a>

## FPluginWardenAuthorizer::UpdateAuthorizationState

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.h, строка 40 · prototype

```
EPluginAuthorizationState FPluginWardenAuthorizer::UpdateAuthorizationState(float DeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077516)

Комментарий исходника

```
Returns new state after elapsed time
```

<a id="sym-1077519"></a>

## FPluginWardenAuthorizer::GetPluginFriendlyName

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.h, строка 42 · function

```
const FText & FPluginWardenAuthorizer::GetPluginFriendlyName()
```

Границы Ctags · строки 42–42

```
42 Возвращает PluginFriendlyName
```

<a id="sym-1077520"></a>

## FPluginWardenAuthorizer::GetPluginItemId

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.h, строка 43 · function

```
const FString & FPluginWardenAuthorizer::GetPluginItemId()
```

Границы Ctags · строки 43–43

```
43 Возвращает PluginItemId
```

<a id="sym-1077521"></a>

## FPluginWardenAuthorizer::GetPluginOfferId

Source/Editor/PluginWarden/Private/PluginWardenAuthorizer.h, строка 44 · function

```
const FString & FPluginWardenAuthorizer::GetPluginOfferId()
```

Границы Ctags · строки 44–44

```
44 Возвращает PluginOfferId
```

<a id="sym-1077522"></a>

## IMPLEMENT_MODULE

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FPluginWardenModule,PluginWarden)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1077523"></a>

## FPluginWardenModule::StartupModule

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 34 · function

```
void FPluginWardenModule::StartupModule()
```

AST · строки 34–37

```
35 Пустое тело функции.
```

<a id="sym-1077524"></a>

## FPluginWardenModule::ShutdownModule

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 39 · function

```
void FPluginWardenModule::ShutdownModule()
```

AST · строки 39–42

```
40 Пустое тело функции.
```

<a id="sym-1077525"></a>

## FPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 44 · function

```
void FPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const EEntitlementCacheLevelRequest CacheLevel,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

AST · строки 44–79

```
48 Если ( AuthorizedPlugins.Contains(PluginItemId) )
50   Вызывает AuthorizedCallback()
51   Завершает вызов без значения
54 Если (IsRunningCommandlet() || GIsRunningUnattendedScript)
56   Если (RunAuthorizationPipeline(PluginFriendlyName, PluginItemId, PluginOfferId, CacheLevel))
58     Вызывает AuthorizedPlugins.Add(PluginItemId)
59     Вызывает AuthorizedCallback()
62 Иначе
65   Объявляет — TSharedRef<SWindow> AuthorizingPluginWindow = SNew(SWindow) .SupportsMaximize(false) .SupportsMinimize(false) .HasCloseButton(true) .SizingRule(ESizingRule::Autosized) .Title(FText::Format(LOCTEXT("EntitlementCheckFormat", "{0} - Entitlement Check"), PluginFriendlyName));
72   Объявляет — TSharedRef<SAuthorizingPlugin> PluginAuthPanel = SNew(SAuthorizingPlugin, AuthorizingPluginWindow, SAuthorizingPlugin::FPluginInfo( PluginFriendlyName, PluginItemId, PluginOfferId ), CacheLevel, AuthorizedCallback);
73   Вызывает PluginAuthPanel->SetUnauthorizedOverride(UnauthorizedMessageOverride, UnauthorizedErrorHandling)
75   Вызывает AuthorizingPluginWindow->SetContent(PluginAuthPanel)
77   Вызывает FSlateApplication::Get().AddModalWindow(AuthorizingPluginWindow, nullptr)
```

<a id="sym-1077526"></a>

## FPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 81 · function

```
void FPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

Передаёт управление CheckEntitlementForPlugin с аргументами PluginFriendlyName, PluginItemId, PluginOfferId, EEntitlementCacheLevelRequest::Memory, UnauthorizedMessageOverride, UnauthorizedErrorHandling, AuthorizedCallback. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает CheckEntitlementForPlugin(PluginFriendlyName, PluginItemId, PluginOfferId, EEntitlementCacheLevelRequest::Memory, UnauthorizedMessageOverride, UnauthorizedErrorHandling, AuthorizedCallback)
```

<a id="sym-1077527"></a>

## FPluginWardenModule::RunAuthorizationPipeline

Source/Editor/PluginWarden/Private/PluginWardenModule.cpp, строка 86 · function

```
bool FPluginWardenModule::RunAuthorizationPipeline(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const EEntitlementCacheLevelRequest CacheLevel)
```

AST · строки 86–201

```
88 Объявляет — FPluginWardenAuthorizer Authorizer(PluginFriendlyName, PluginItemId, PluginOfferId, CacheLevel);
90 Объявляет — EPluginAuthorizationState AuthorizationState = EPluginAuthorizationState::Initializing;
91 Объявляет — EPluginAuthorizationState PreviousState = AuthorizationState;
93 Объявляет — bool bAuthorizationCompleted = false;
95 Объявляет — double LastLoopTime = FPlatformTime::Seconds();
96 Объявляет — double LastTickTime = FPlatformTime::Seconds();
97 Объявляет — const float MinThrottlePeriod = (1.0f / 60.0f);
99 Цикл с условием — while (!bAuthorizationCompleted)
102   Объявляет — const double CurrentLoopTime = FPlatformTime::Seconds();
103   Объявляет — const float SleepTime = MinThrottlePeriod - (float)(CurrentLoopTime-LastLoopTime);
104   Записывает в LastLoopTime значение CurrentLoopTime
105   Если (SleepTime > 0.0f)
108     Вызывает FPlatformProcess::Sleep(SleepTime)
111   Объявляет — const double CurrentTickTime = FPlatformTime::Seconds();
112   Объявляет — float DeltaTime = (float)(CurrentTickTime - LastTickTime);
113   Записывает в LastTickTime значение CurrentTickTime
115   Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
116   Вызывает FTSTicker::GetCoreTicker().Tick(DeltaTime)
118   Записывает в PreviousState значение AuthorizationState
119   Записывает в AuthorizationState значение Authorizer.UpdateAuthorizationState(DeltaTime)
121   Выбор ветви — switch ( AuthorizationState )
123     Ветка EPluginAuthorizationState::Canceled
124     Ветка EPluginAuthorizationState::Authorized
125     Ветка EPluginAuthorizationState::Unauthorized
126     Ветка EPluginAuthorizationState::Timeout
127     Ветка EPluginAuthorizationState::LauncherStartFailed
128     Ветка EPluginAuthorizationState::SigninFailed
130       Записывает в bAuthorizationCompleted значение true
131       Выходит из ближайшего цикла или switch — break;
135   Если (PreviousState != AuthorizationState)
137     Выбор ветви — switch ( AuthorizationState )
139       Ветка EPluginAuthorizationState::StartLauncher_Waiting
141         Вызывает UE_LOGF(PluginWarden, Log, "Waiting for launcher ...")
142         Выходит из ближайшего цикла или switch — break;
144       Ветка EPluginAuthorizationState::SigninRequired_Waiting
146         Вызывает UE_LOGF(PluginWarden, Log, "Sign-in required ...")
147         Выходит из ближайшего цикла или switch — break;
149       Ветка EPluginAuthorizationState::Signin_Waiting
151         Вызывает UE_LOGF(PluginWarden, Log, "Signing in ...")
152         Выходит из ближайшего цикла или switch — break;
154       Ветка EPluginAuthorizationState::AuthorizePlugin_Waiting
156         Вызывает UE_LOGF(PluginWarden, Log, "Waiting for authorization on plug-in ...")
157         Выходит из ближайшего цикла или switch — break;
163 Выбор ветви — switch (AuthorizationState)
165   Ветка EPluginAuthorizationState::Authorized
167     Возвращает true
169   Ветка EPluginAuthorizationState::Unauthorized
171     Вызывает UE_LOGF(PluginWarden, Warning, "It looks like your Epic Games account doesn't have entitlements for %ls.", *PluginFriendlyName.ToString())
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EPluginAuthorizationState::Timeout
176     Вызывает UE_LOGF(PluginWarden, Error, "We were unable to verify your access to the plugin before timing out.")
177     Выходит из ближайшего цикла или switch — break;
179   Ветка EPluginAuthorizationState::LauncherStartFailed
181     Вызывает UE_LOGF(PluginWarden, Error, "Cannot start the launcher. Please open the launcher and sign in manually.")
182     Выходит из ближайшего цикла или switch — break;
184   Ветка EPluginAuthorizationState::SigninFailed
186     Вызывает UE_LOGF(PluginWarden, Error, "Sign-in failed. Please sign in manually through the launcher.")
187     Выходит из ближайшего цикла или switch — break;
191 Объявляет — TArray< FAnalyticsEventAttribute > EventAttributes;
192 Вызывает EventAttributes.Emplace( TEXT("State"), (int32)AuthorizationState )
193 Вызывает EventAttributes.Emplace( TEXT("PreviousState"), (int32)PreviousState )
194 Вызывает EventAttributes.Emplace( TEXT("UnauthorizedErrorHandling"), (int32)IPluginWardenModule::EUnauthorizedErrorHandling::Silent )
195 Вызывает EventAttributes.Emplace( TEXT("ItemId"), PluginItemId )
196 Вызывает EventAttributes.Emplace( TEXT("OfferId"), PluginOfferId )
198 Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("PluginWarden.AuthorizationFailure"), EventAttributes )
200 Возвращает false
```

<a id="sym-1077528"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(PluginWarden,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1077529"></a>

## FPluginWardenModule::StartupModule

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 27 · prototype

```
void FPluginWardenModule::StartupModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077523)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1077530"></a>

## FPluginWardenModule::ShutdownModule

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 32 · prototype

```
void FPluginWardenModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077524)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1077531"></a>

## FPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 51 · prototype

```
void FPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const EEntitlementCacheLevelRequest CacheLevel,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077525)

Комментарий исходника

```
Ask the launcher if the user has authorization to use the given plug-in. The authorized
callback will only be called if the user is authorized to use the plug-in.

FPluginWardenModule& PluginWarden = FModuleManager::LoadModuleChecked<FPluginWardenModule>("PluginWarden");
PluginWarden.CheckEntitlementForPlugin(LOCTEXT("AwesomePluginName", "My Awesome Plugin"), TEXT("PLUGIN_MARKETPLACE_GUID"), [&] () {
	// Authorized Code Here
});

@param PluginFriendlyName The localized friendly name of the plug-in.
@param PluginItemId The unique identifier of the item plug-in on the marketplace.
@param PluginOfferId The unique identifier of the offer for the plug-in on the marketplace.
@param CacheLevel Where to check for the entitlements. Defaults to memory.
@param UnauthorizedMessageOverride The error message to display for unauthorized plugins, overriding the default message if not empty.
@param UnauthorizedErrorHandling How to handle the unauthorized error.
@param AuthorizedCallback This function will be called after the user has been given entitlement.
```

<a id="sym-1077532"></a>

## FPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 54 · prototype

```
void FPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077526)

<a id="sym-1077533"></a>

## FPluginWardenModule::RunAuthorizationPipeline

Source/Editor/PluginWarden/Private/PluginWardenModule.h, строка 58 · prototype

```
bool FPluginWardenModule::RunAuthorizationPipeline(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const EEntitlementCacheLevelRequest CacheLevel)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077527)

<a id="sym-1077534"></a>

## SAuthorizingPlugin::Construct

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 24 · function

```
void SAuthorizingPlugin::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InParentWindow,const FPluginInfo & InPluginInfo,const EEntitlementCacheLevelRequest InCacheLevel,TFunction<void ()> InAuthorizedCallback)
```

AST · строки 24–86

```
26 Записывает в ParentWindow значение InParentWindow
27 Записывает в AuthorizedCallback значение InAuthorizedCallback
28 Записывает в UnauthorizedErrorHandling значение IPluginWardenModule::EUnauthorizedErrorHandling::ShowMessageOpenStore
30 Записывает в Authorizer значение MakeShared<FPluginWardenAuthorizer>(InPluginInfo.FriendlyName, InPluginInfo.ItemId, InPluginInfo.OfferId, InCacheLevel)
32 Вызывает InParentWindow->SetOnWindowClosed(FOnWindowClosed::CreateSP(this, &SAuthorizingPlugin::OnWindowClosed))
33 Записывает в bUserInterrupted значение true
35 Записывает в AuthorizationState значение EPluginAuthorizationState::Initializing
36 Записывает в PreviousAuthorizationState значение AuthorizationState
38 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SAuthorizingPlugin::RefreshStatus))
40 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(500) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(10, 30, 10, 20) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SThrobber) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(10, 0) [ SNew(STextBlock) .Text(this, &SAuthorizingPlugin::GetWaitingText) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 12)) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(10) [ SNew(SButton) .Text(LOCTEXT("CancelText", "Cancel")) .OnClicked(this, &SAuthorizingPlugin::OnCancel) ] ] ] ]
```

<a id="sym-1077535"></a>

## SAuthorizingPlugin::SetUnauthorizedOverride

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 88 · function

```
void SAuthorizingPlugin::SetUnauthorizedOverride(const FText & InUnauthorizedMessageOverride,IPluginWardenModule::EUnauthorizedErrorHandling InUnauthorizedErrorHandling)
```

AST · строки 88–92

```
90 Записывает в UnauthorizedMessageOverride значение InUnauthorizedMessageOverride
91 Записывает в UnauthorizedErrorHandling значение InUnauthorizedErrorHandling
```

<a id="sym-1077536"></a>

## SAuthorizingPlugin::GetWaitingText

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 94 · function

```
FText SAuthorizingPlugin::GetWaitingText() const
```

AST · строки 94–119

```
96 Выбор ветви — switch ( AuthorizationState )
98   Ветка EPluginAuthorizationState::Initializing
99   Ветка EPluginAuthorizationState::StartLauncher
100     Возвращает LOCTEXT("StartingLauncher", "Starting Epic Games Launcher...")
101   Ветка EPluginAuthorizationState::StartLauncher_Waiting
102     Возвращает LOCTEXT("ConnectingToLauncher", "Connecting...")
103   Ветка EPluginAuthorizationState::AuthorizePlugin
104   Ветка EPluginAuthorizationState::AuthorizePlugin_Waiting
105     Возвращает FText::Format(LOCTEXT("CheckingIfYouCanUseFormat", "Checking license for {0}..."), Authorizer->GetPluginFriendlyName())
106   Ветка EPluginAuthorizationState::IsUserSignedIn
107   Ветка EPluginAuthorizationState::IsUserSignedIn_Waiting
108     Возвращает LOCTEXT("CheckingIfUserSignedIn", "Authorization failed, checking user information...")
109   Ветка EPluginAuthorizationState::SigninRequired
110   Ветка EPluginAuthorizationState::SigninRequired_Waiting
111     Возвращает LOCTEXT("NeedUserToLoginToCheck", "Authorization failed, sign-in required...")
112   Ветка EPluginAuthorizationState::Signin_Waiting
113     Возвращает LOCTEXT("WaitingForSignin", "Epic Games Launcher started. Waiting for you to sign in...")
114   Ветка EPluginAuthorizationState::SigninFailed
115     Возвращает LOCTEXT("SigninFailed", "Sign-in failed. Cancel and sign in manually through the launcher.")
118 Возвращает LOCTEXT("Processing", "Processing...")
```

<a id="sym-1077537"></a>

## SAuthorizingPlugin::RefreshStatus

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 121 · function

```
EActiveTimerReturnType SAuthorizingPlugin::RefreshStatus(double InCurrentTime,float InDeltaTime)
```

AST · строки 121–151

```
125 Вызывает FTaskGraphInterface::Get().ProcessThreadUntilIdle(ENamedThreads::GameThread)
126 Вызывает FTSTicker::GetCoreTicker().Tick(InDeltaTime)
128 Записывает в PreviousAuthorizationState значение AuthorizationState
129 Записывает в AuthorizationState значение Authorizer->UpdateAuthorizationState(InDeltaTime)
131 Выбор ветви — switch ( AuthorizationState )
133   Ветка EPluginAuthorizationState::Authorized
134   Ветка EPluginAuthorizationState::Unauthorized
135   Ветка EPluginAuthorizationState::Timeout
136   Ветка EPluginAuthorizationState::LauncherStartFailed
138     Записывает в bUserInterrupted значение false
139     Вызывает ParentWindow.Pin()->RequestDestroyWindow()
140     Выходит из ближайшего цикла или switch — break;
142   Ветка EPluginAuthorizationState::Canceled
144     Записывает в bUserInterrupted значение true
145     Вызывает ParentWindow.Pin()->RequestDestroyWindow()
146     Выходит из ближайшего цикла или switch — break;
150 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1077538"></a>

## SAuthorizingPlugin::OnCancel

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 153 · function

```
FReply SAuthorizingPlugin::OnCancel()
```

AST · строки 153–159

```
155 Записывает в bUserInterrupted значение true
156 Вызывает ParentWindow.Pin()->RequestDestroyWindow()
158 Возвращает FReply::Handled()
```

<a id="sym-1077539"></a>

## SAuthorizingPlugin::OnWindowClosed

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 161 · function

```
void SAuthorizingPlugin::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

AST · строки 161–235

```
163 Если ( bUserInterrupted || AuthorizationState == EPluginAuthorizationState::Canceled )
167 Иначе
169   Выбор ветви — switch ( AuthorizationState )
171     Ветка EPluginAuthorizationState::Authorized
173       Вызывает AuthorizedPlugins.Add(Authorizer->GetPluginItemId())
174       Вызывает AuthorizedCallback()
175       Завершает вызов без значения
177     Ветка EPluginAuthorizationState::Timeout
179       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("TimeoutFailure", "Something went wrong.  We were unable to verify your access to the plugin before timing out."))
180       Выходит из ближайшего цикла или switch — break;
182     Ветка EPluginAuthorizationState::LauncherStartFailed
184       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("LauncherStartFailure", "Something went wrong starting the launcher.  We were unable to verify your access to the plugin."))
185       Выходит из ближайшего цикла или switch — break;
187     Ветка EPluginAuthorizationState::Unauthorized
189       Объявляет — FText FailureMessage = UnauthorizedMessageOverride;
190       Если (FailureMessage.IsEmpty())
192         Записывает в FailureMessage значение FText::Format(LOCTEXT("UnauthorizedFailure", "It doesn't look like you've purchased {0}.\n\nWould you like to see the store page?"), Authorizer->GetPluginFriendlyName())
195       Выбор ветви — switch (UnauthorizedErrorHandling)
197         Ветка IPluginWardenModule::EUnauthorizedErrorHandling::ShowMessageOpenStore
199           Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, FailureMessage);
200           Если (Response == EAppReturnType::Yes)
202             Вызывает ShowStorePageForPlugin()
204           Выходит из ближайшего цикла или switch — break;
206         Ветка IPluginWardenModule::EUnauthorizedErrorHandling::ShowMessage
208           Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureMessage)
209           Выходит из ближайшего цикла или switch — break;
211         Ветка IPluginWardenModule::EUnauthorizedErrorHandling::Silent
212         Ветка default
214           Выходит из ближайшего цикла или switch — break;
216       Выходит из ближайшего цикла или switch — break;
218     Ветка default
221       Вызывает check(false)
222       Выходит из ближайшего цикла или switch — break;
226   Объявляет — TArray< FAnalyticsEventAttribute > EventAttributes;
227   Вызывает EventAttributes.Emplace( TEXT("State"), (int32)AuthorizationState )
228   Вызывает EventAttributes.Emplace( TEXT("PreviousState"), (int32)PreviousAuthorizationState )
229   Вызывает EventAttributes.Emplace( TEXT("UnauthorizedErrorHandling"), (int32)UnauthorizedErrorHandling )
230   Вызывает EventAttributes.Emplace( TEXT("ItemId"), Authorizer->GetPluginItemId() )
231   Вызывает EventAttributes.Emplace( TEXT("OfferId"), Authorizer->GetPluginOfferId() )
233   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("PluginWarden.AuthorizationFailure"), EventAttributes )
```

<a id="sym-1077540"></a>

## SAuthorizingPlugin::ShowStorePageForPlugin

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.cpp, строка 237 · function

```
void SAuthorizingPlugin::ShowStorePageForPlugin()
```

AST · строки 237–246

```
239 Объявляет — ILauncherPlatform* LauncherPlatform = FLauncherPlatformModule::Get();
241 Если (LauncherPlatform != nullptr )
243   Объявляет — FOpenLauncherOptions StorePageOpen(FString(TEXT("/ue/marketplace/content/")) + Authorizer->GetPluginOfferId());
244   Вызывает LauncherPlatform->OpenLauncher(StorePageOpen)
```

<a id="sym-1077541"></a>

## SAuthorizingPlugin::SLATE_BEGIN_ARGS

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 24 · function

```
SAuthorizingPlugin::SLATE_BEGIN_ARGS(SAuthorizingPlugin)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1077542"></a>

## SAuthorizingPlugin::FPluginInfo::FPluginInfo

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 30 · function

```
SAuthorizingPlugin::FPluginInfo::FPluginInfo(const FText & InFriendlyName,const FString & InItemId,const FString & InOfferId)
```

AST · строки 30–35

```
31 Инициализирует — : FriendlyName( InFriendlyName ) , ItemId( InItemId ) , OfferId( InOfferId )
34 Пустое тело функции.
```

<a id="sym-1077543"></a>

## SAuthorizingPlugin::Construct

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 42 · prototype

```
void SAuthorizingPlugin::Construct(const FArguments & InArgs,const TSharedRef<SWindow> & InParentWindow,const FPluginInfo & PluginInfo,const EEntitlementCacheLevelRequest CacheLevel,TFunction<void ()> InAuthorizedCallback)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077534)

<a id="sym-1077544"></a>

## SAuthorizingPlugin::SetUnauthorizedOverride

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 50 · prototype

```
void SAuthorizingPlugin::SetUnauthorizedOverride(const FText & InUnauthorizedMessageOverride,IPluginWardenModule::EUnauthorizedErrorHandling UnauthorizedErrorHandling)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077535)

Комментарий исходника

```
Override the default message and behavior in the case where the plugin is unauthorized.

@param UnauthorizedMessageOverride The error message to display for unauthorized plugins, overriding the default message if not empty.
@param UnauthorizedErrorHandling How to handle the unauthorized error.
```

<a id="sym-1077545"></a>

## SAuthorizingPlugin::GetWaitingText

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 54 · prototype

```
FText SAuthorizingPlugin::GetWaitingText() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077536)

<a id="sym-1077546"></a>

## SAuthorizingPlugin::RefreshStatus

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 56 · prototype

```
EActiveTimerReturnType SAuthorizingPlugin::RefreshStatus(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077537)

<a id="sym-1077547"></a>

## SAuthorizingPlugin::OnCancel

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 59 · prototype

```
FReply SAuthorizingPlugin::OnCancel()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077538)

Комментарий исходника

```
Called when the user presses the Cancel button.
```

<a id="sym-1077548"></a>

## SAuthorizingPlugin::OnWindowClosed

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 61 · prototype

```
void SAuthorizingPlugin::OnWindowClosed(const TSharedRef<SWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077539)

<a id="sym-1077549"></a>

## SAuthorizingPlugin::ShowStorePageForPlugin

Source/Editor/PluginWarden/Private/SAuthorizingPlugin.h, строка 64 · prototype

```
void SAuthorizingPlugin::ShowStorePageForPlugin()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077540)

Комментарий исходника

```
Show the store page for the plug-in, happens in response to the user asking to see the store page when license detection fails.
```

<a id="sym-1077550"></a>

## IPluginWardenModule::Get

Source/Editor/PluginWarden/Public/IPluginWardenModule.h, строка 26 · function

```
IPluginWardenModule & IPluginWardenModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IPluginWardenModule >( "PluginWarden" )
```

<a id="sym-1077551"></a>

## IPluginWardenModule::IsAvailable

Source/Editor/PluginWarden/Public/IPluginWardenModule.h, строка 36 · function

```
bool IPluginWardenModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "PluginWarden" )
```

<a id="sym-1077552"></a>

## IPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Public/IPluginWardenModule.h, строка 79 · prototype

```
void IPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const EEntitlementCacheLevelRequest CacheLevel,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077553"></a>

## IPluginWardenModule::CheckEntitlementForPlugin

Source/Editor/PluginWarden/Public/IPluginWardenModule.h, строка 82 · prototype

```
void IPluginWardenModule::CheckEntitlementForPlugin(const FText & PluginFriendlyName,const FString & PluginItemId,const FString & PluginOfferId,const FText & UnauthorizedMessageOverride,EUnauthorizedErrorHandling UnauthorizedErrorHandling,TFunction<void ()> AuthorizedCallback)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077554"></a>

## FProjectSettingsViewerModule::ShowSettings

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 65 · function

```
void FProjectSettingsViewerModule::ShowSettings(const FName & CategoryName,const FName & SectionName)
```

AST · строки 65–79

```
67 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(ProjectSettingsTabName)
68 Объявляет — ISettingsEditorModelPtr SettingsEditorModel = SettingsEditorModelPtr.Pin();
70 Если (SettingsEditorModel.IsValid())
72   Объявляет — ISettingsCategoryPtr Category = SettingsEditorModel->GetSettingsContainer()->GetCategory(CategoryName);
74   Если (Category.IsValid())
76     Вызывает SettingsEditorModel->SelectSection(Category->GetSection(SectionName))
```

<a id="sym-1077555"></a>

## FProjectSettingsViewerModule::StartupModule

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 85 · function

```
void FProjectSettingsViewerModule::StartupModule()
```

AST · строки 85–101

```
87 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
89 Если (SettingsModule != nullptr)
91   Вызывает RegisterEngineSettings(*SettingsModule)
92   Вызывает RegisterProjectSettings(*SettingsModule)
94   Вызывает SettingsModule->RegisterViewer("Project", *this)
97 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(ProjectSettingsTabName, FOnSpawnTab::CreateRaw(this, &FProjectSettingsViewerModule::HandleSpawnSettingsTab)) .SetDisplayName(LOCTEXT("ProjectSettingsTabTitle", "Project Settings")) .SetMenuType(ETabSpawnerMenuType::Hidden) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ProjectSettings.TabIcon"))
```

<a id="sym-1077556"></a>

## FProjectSettingsViewerModule::ShutdownModule

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 103 · function

```
void FProjectSettingsViewerModule::ShutdownModule()
```

AST · строки 103–107

```
105 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(ProjectSettingsTabName)
106 Вызывает UnregisterSettings()
```

<a id="sym-1077557"></a>

## FProjectSettingsViewerModule::SupportsDynamicReloading

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 109 · function

```
bool FProjectSettingsViewerModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–112

```
111 Возвращает true
```

<a id="sym-1077558"></a>

## FProjectSettingsViewerModule::RegisterEngineSettings

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 121 · function

```
void FProjectSettingsViewerModule::RegisterEngineSettings(ISettingsModule & SettingsModule)
```

AST · строки 121–180

```
124 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "General", LOCTEXT("GeneralEngineSettingsName", "General Settings"), LOCTEXT("ProjectGeneralSettingsDescription", "General options and defaults for the game engine."), GetMutableDefault<UEngine>() )
131 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "Console", LOCTEXT("ProjectConsoleSettingsName", "Console"), LOCTEXT("ProjectConsoleSettingsDescription", "Configure the in-game input console."), GetMutableDefault<UConsoleSettings>() )
138 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "Input", LOCTEXT("EngineInputSettingsName", "Input"), LOCTEXT("ProjectInputSettingsDescription", "Input settings, including default input action and axis bindings."), GetMutableDefault<UInputSettings>() )
145 Объявляет — UNavigationSystemBase* NavSysCDO = (*GEngine->NavigationSystemClass != nullptr) ? GetMutableDefault<UNavigationSystemBase>(GEngine->NavigationSystemClass) : GetMutableDefault<UNavigationSystemBase>();
148 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "NavigationSystem", LOCTEXT("NavigationSystemSettingsName", "Navigation System"), LOCTEXT("NavigationSystemSettingsDescription", "Settings for the navigation system."), NavSysCDO )
155 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "NavigationMesh", LOCTEXT("NavigationMeshSettingsName", "Navigation Mesh"), LOCTEXT("NavigationMeshSettingsDescription", "Settings for the navigation mesh."), GetMutableDefault<ARecastNavMesh>() )
162 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "AISystem", LOCTEXT("AISystemSettingsName", "AI System"), LOCTEXT("AISystemSettingsDescription", "Settings for the AI System."), GetMutableDefault<UAISystem>() )
169 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "CrowdManager", LOCTEXT("CrowdManagerSettingsName", "Crowd Manager"), LOCTEXT("CrowdManagerSettingsDescription", "Settings for the AI Crowd Manager."), GetMutableDefault<UCrowdManager>() )
175 Вызывает SettingsModule.RegisterSettings("Project", "Engine", "Slate", LOCTEXT("SlateSettingsName", "Slate Settings"), LOCTEXT("SlateSettingsDescription", "Settings for Slate."), GetMutableDefault<USlateSettings>() )
```

<a id="sym-1077559"></a>

## FProjectSettingsViewerModule::RegisterProjectSettings

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 187 · function

```
void FProjectSettingsViewerModule::RegisterProjectSettings(ISettingsModule & SettingsModule)
```

AST · строки 187–226

```
190 Вызывает SettingsModule.RegisterSettings("Project", "Project", "General", LOCTEXT("GeneralGameSettingsName", "Description"), LOCTEXT("GeneralGameSettingsDescription", "Descriptions and other information about your project."), GetMutableDefault<UGeneralProjectSettings>() )
197 Вызывает SettingsModule.RegisterSettings("Project", "Project", "Maps", LOCTEXT("GameMapsSettingsName", "Maps & Modes"), LOCTEXT("GameMapsSettingsDescription", "Default maps, game modes and other map related settings."), GetMutableDefault<UGameMapsSettings>() )
204 Вызывает SettingsModule.RegisterSettings("Project", "Project", "Packaging", LOCTEXT("ProjectPackagingSettingsName", "Packaging"), LOCTEXT("ProjectPackagingSettingsDescription", "Fine tune how your project is packaged for release."), GetMutableDefault<UProjectPackagingSettings>() )
210 Ветка препроцессора — #if WITH_UNREAL_TARGET_DEVELOPER_TOOLS
212   Объявляет — TWeakPtr<SWidget> ProjectTargetPlatformEditorPanel = FModuleManager::LoadModuleChecked<IProjectTargetPlatformEditorModule>("ProjectTargetPlatformEditor").CreateProjectTargetPlatformEditorPanel();
213   Вызывает SettingsModule.RegisterSettings("Project", "Project", "SupportedPlatforms", LOCTEXT("ProjectSupportedPlatformsSettingsName", "Supported Platforms"), LOCTEXT("ProjectSupportedPlatformsSettingsDescription", "Specify which platforms your project supports."), ProjectTargetPlatformEditorPanel.Pin().ToSharedRef() )
221 Вызывает SettingsModule.RegisterSettings("Project", "Project", "Movies", LOCTEXT("MovieSettingsName", "Movies"), LOCTEXT("MovieSettingsDescription", "Movie player settings"), GetMutableDefault<UMoviePlayerSettings>() )
```

<a id="sym-1077560"></a>

## FProjectSettingsViewerModule::UnregisterSettings

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 229 · function

```
void FProjectSettingsViewerModule::UnregisterSettings()
```

AST · строки 229–257

```
231 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
233 Если (SettingsModule != nullptr)
235   Вызывает SettingsModule->UnregisterViewer("Project")
238   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "General")
239   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "CrowdManager")
240   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "NavigationSystem")
241   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "NavigationMesh")
242   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Input")
243   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Collision")
244   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Physics")
245   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Rendering")
248   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "General")
249   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "Maps")
250   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "Packaging")
251   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "SupportedPlatforms")
252   Вызывает SettingsModule->UnregisterSettings("Project", "Project", "Movies")
255   Вызывает SettingsModule->UnregisterSettings("Editor", "Editor", "Appearance")
```

<a id="sym-1077561"></a>

## FProjectSettingsViewerModule::HandleSpawnSettingsTab

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 262 · function

```
TSharedRef<SDockTab> FProjectSettingsViewerModule::HandleSpawnSettingsTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 262–286

```
264 Объявляет — TSharedRef<SWidget> SettingsEditor = SNullWidget::NullWidget;
265 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
267 Если (SettingsModule != nullptr)
269   Объявляет — ISettingsContainerPtr SettingsContainer = SettingsModule->GetContainer("Project");
271   Если (SettingsContainer.IsValid())
273     Объявляет — ISettingsEditorModule& SettingsEditorModule = FModuleManager::GetModuleChecked<ISettingsEditorModule>("SettingsEditor");
274     Объявляет — ISettingsEditorModelRef SettingsEditorModel = SettingsEditorModule.CreateModel(SettingsContainer.ToSharedRef());
276     Записывает в SettingsEditor значение SettingsEditorModule.CreateEditor(SettingsEditorModel)
277     Записывает в SettingsEditorModelPtr значение SettingsEditorModel
281 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SettingsEditor ]
```

<a id="sym-1077562"></a>

## IMPLEMENT_MODULE

Source/Editor/ProjectSettingsViewer/Private/ProjectSettingsViewerModule.cpp, строка 295 · prototype

```
IMPLEMENT_MODULE(FProjectSettingsViewerModule,ProjectSettingsViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1077563"></a>

## FProjectTargetPlatformEditorModule::CreateProjectTargetPlatformEditorPanel

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 56 · function

```
TWeakPtr<SWidget> FProjectTargetPlatformEditorModule::CreateProjectTargetPlatformEditorPanel()
```

AST · строки 56–62

```
58 Объявляет — TSharedPtr<SWidget> Panel = SNew(SProjectTargetPlatformSettings);
59 Вызывает EditorPanels.Add(Panel)
61 Возвращает Panel
```

<a id="sym-1077564"></a>

## FProjectTargetPlatformEditorModule::DestroyProjectTargetPlatformEditorPanel

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 64 · function

```
void FProjectTargetPlatformEditorModule::DestroyProjectTargetPlatformEditorPanel(const TWeakPtr<SWidget> & Panel)
```

AST · строки 64–67

```
66 Вызывает EditorPanels.Remove(Panel.Pin())
```

<a id="sym-1077565"></a>

## FProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 69 · function

```
void FProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem(FMenuBuilder & MenuBuilder) const
```

AST · строки 69–85

```
71 Операция — struct Local { static void OpenSettings( FName ContainerName, FName CategoryName, FName SectionName ) { FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ContainerName, CategoryName, SectionName); } }
79 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SupportedPlatformsMenuLabel", "Supported Platforms..."), LOCTEXT("SupportedPlatformsMenuToolTip", "Change which platforms this project supports"), FSlateIcon(), FUIAction(FExecuteAction::CreateStatic(&Local::OpenSettings, FName("Project"), FName("Project"), FName("SupportedPlatforms"))) )
```

<a id="sym-1077566"></a>

## FProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem::Local::OpenSettings

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 73 · function

```
void FProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem::Local::OpenSettings(FName ContainerName,FName CategoryName,FName SectionName)
```

AST · строки 73–76

```
75 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer(ContainerName, CategoryName, SectionName)
```

<a id="sym-1077567"></a>

## FProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 87 · function

```
TSharedRef<SWidget> FProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget(const PlatformInfo::FTargetPlatformInfo & PlatformInfo,const bool bForCheckBox=false,const FText & DisplayNameOverride=FText ()) const
```

AST · строки 87–145

```
89 Операция — struct Local { static EVisibility IsUnsupportedPlatformWarningVisible(const FName PlatformName) { FProjectStatus ProjectStatus; return (!IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) || ProjectStatus.IsTargetPlatformSupported(PlatformName)) ? EVisibility::Hidden : EVisibility::Visible; } }
98 Объявляет — const float MenuIconSize = FCoreStyle::Get().GetFloat("Menu.MenuIconSize", nullptr, 16.f);
100 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin((bForCheckBox) ? 2 : 13, 0, 2, 0)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Image(FAppStyle::GetBrush(PlatformInfo.GetIconStyleName(EPlatformIconSize::Normal))) ] ] +SOverlay::Slot() .Padding(FMargin(MenuIconSize * 0.5f, 0, 0, 0)) .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ SNew(SImage) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateStatic(&Local::IsUnsupportedPlatformWarningVisible, PlatformInfo.VanillaInfo->Name))) .Image(FAppStyle::GetBrush("Launcher.Platform.Warning")) ] ] ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin((bForCheckBox) ? 2 : 7, 0, 6, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Menu.Label") .Text((DisplayNameOverride.IsEmpty()) ? PlatformInfo.DisplayName : DisplayNameOverride) ]
```

<a id="sym-1077568"></a>

## FProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget::Local::IsUnsupportedPlatformWarningVisible

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 91 · function

```
EVisibility FProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget::Local::IsUnsupportedPlatformWarningVisible(const FName PlatformName)
```

AST · строки 91–95

```
93 Объявляет — FProjectStatus ProjectStatus;
94 Возвращает (!IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) || ProjectStatus.IsTargetPlatformSupported(PlatformName)) ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-1077569"></a>

## FProjectTargetPlatformEditorModule::ShowUnsupportedTargetWarning

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 147 · function

```
bool FProjectTargetPlatformEditorModule::ShowUnsupportedTargetWarning(const FName PlatformName) const
```

AST · строки 147–173

```
149 Объявляет — const PlatformInfo::FTargetPlatformInfo* const PlatformInfo = PlatformInfo::FindPlatformInfo(PlatformName);
150 Вызывает check(PlatformInfo)
153 Объявляет — FProjectStatus ProjectStatus;
154 Если (!GIsAutomationTesting && IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) && !ProjectStatus.IsTargetPlatformSupported(PlatformInfo->VanillaInfo->Name))
156   Объявляет — FFormatNamedArguments Args;
157   Вызывает Args.Add(TEXT("DisplayName"), PlatformInfo->DisplayName)
158   Объявляет — FText WarningText = FText::Format(LOCTEXT("ShowUnsupportedPlatformWarning_Message", "{DisplayName} is not listed as a supported platform for this project, so may not run as expected.\n\nDo you wish to continue?"), Args);
160   Объявляет — FSuppressableWarningDialog::FSetupInfo Info( WarningText, LOCTEXT("ShowUnsupportedPlatformWarning_Title", "Unsupported Platform"), TEXT("SuppressUnsupportedPlatformWarningDialog") );
165   Записывает в Info.ConfirmText значение LOCTEXT("ShowUnsupportedPlatformWarning_Confirm", "Continue")
166   Записывает в Info.CancelText значение LOCTEXT("ShowUnsupportedPlatformWarning_Cancel", "Cancel")
167   Объявляет — FSuppressableWarningDialog UnsupportedPlatformWarningDialog(Info);
169   Возвращает UnsupportedPlatformWarningDialog.ShowModal() != FSuppressableWarningDialog::EResult::Cancel
172 Возвращает true
```

<a id="sym-1077570"></a>

## IMPLEMENT_MODULE

Source/Editor/ProjectTargetPlatformEditor/Private/ProjectTargetPlatformEditorModule.cpp, строка 184 · prototype

```
IMPLEMENT_MODULE(FProjectTargetPlatformEditorModule,ProjectTargetPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1077571"></a>

## SProjectTargetPlatformSettings::Construct

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.cpp, строка 33 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SProjectTargetPlatformSettings::Construct(const FArguments & InArgs)
```

AST · строки 33–94

```
35 Объявляет — TSharedRef<SVerticalBox> PlatformsListBox = SNew(SVerticalBox);
37 Перебор — for (const FDataDrivenPlatformInfo* DDPI : FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly))
39   Операция — PlatformsListBox->AddSlot() .AutoHeight() [ MakePlatformRow(FText::FromName(DDPI->IniPlatformName), DDPI->IniPlatformName, FAppStyle::GetBrush(DDPI->GetIconStyleName(EPlatformIconSize::Normal))) ]
46 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(5.0f) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ MakePlatformRow(LOCTEXT("AllPlatforms", "All Platforms"), NAME_None, FAppStyle::GetBrush("Launcher.Platform.AllPlatforms")) ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 1.0f)) [ SNew(SSeparator) ] +SVerticalBox::Slot() .AutoHeight() [ PlatformsListBox ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f)) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(5.0f) [ SNew(STextBlock) .AutoWrapText(true) .Text(LOCTEXT("PlatformsListDescription", "Select the supported platforms for your project. Attempting to package, run, or cook your project on an unsupported platform will result in a warning.")) ] ] ]
```

<a id="sym-1077572"></a>

## SProjectTargetPlatformSettings::MakePlatformRow

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.cpp, строка 97 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SProjectTargetPlatformSettings::MakePlatformRow(const FText & DisplayName,const FName PlatformName,const FSlateBrush * Icon) const
```

AST · строки 97–134

```
99 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f, 0.0f)) [ SNew(SCheckBox) .IsChecked(this, &SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsChecked, PlatformName) .IsEnabled(this, &SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsEnabled, PlatformName) .OnCheckStateChanged(this, &SProjectTargetPlatformSettings::HandlePlatformCheckBoxStateChanged, PlatformName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f, 2.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) [ SNew(SImage) .Image(Icon) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(5.0f, 0.0f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(DisplayName) ]
```

<a id="sym-1077573"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsChecked

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.cpp, строка 136 · function

```
ECheckBoxState SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsChecked(const FName PlatformName) const
```

AST · строки 136–153

```
138 Объявляет — FProjectStatus ProjectStatus;
139 Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus))
141   Если (PlatformName.IsNone())
144     Возвращает (ProjectStatus.SupportsAllPlatforms()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
146   Иначе
148     Возвращает (ProjectStatus.IsTargetPlatformSupported(PlatformName)) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
152 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1077574"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsEnabled

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.cpp, строка 155 · function

```
bool SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsEnabled(const FName PlatformName) const
```

AST · строки 155–173

```
157 Объявляет — FProjectStatus ProjectStatus;
158 Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus))
160   Если (PlatformName.IsNone())
163     Возвращает true
165   Иначе
168     Возвращает !ProjectStatus.SupportsAllPlatforms()
172 Возвращает false
```

<a id="sym-1077575"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxStateChanged

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.cpp, строка 175 · function

```
void SProjectTargetPlatformSettings::HandlePlatformCheckBoxStateChanged(ECheckBoxState InState,const FName PlatformName) const
```

AST · строки 175–197

```
177 Если (PlatformName.IsNone())
180   Если (InState == ECheckBoxState::Checked)
182     Вызывает FGameProjectGenerationModule::Get().ClearSupportedTargetPlatforms()
184   Иначе
187     Перебор — for (const FDataDrivenPlatformInfo* DDPI : FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly))
189       Вызывает FGameProjectGenerationModule::Get().UpdateSupportedTargetPlatforms(DDPI->IniPlatformName, true)
193 Иначе
195   Вызывает FGameProjectGenerationModule::Get().UpdateSupportedTargetPlatforms(PlatformName, InState == ECheckBoxState::Checked)
```

<a id="sym-1077576"></a>

## SProjectTargetPlatformSettings::SLATE_BEGIN_ARGS

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 22 · function

```
SProjectTargetPlatformSettings::SLATE_BEGIN_ARGS(SProjectTargetPlatformSettings)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1077577"></a>

## SProjectTargetPlatformSettings::SLATE_END_ARGS

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 24 · prototype

```
SProjectTargetPlatformSettings::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1077578"></a>

## SProjectTargetPlatformSettings::MakePlatformRow

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 31 · prototype

```
TSharedRef<SWidget> SProjectTargetPlatformSettings::MakePlatformRow(const FText & DisplayName,const FName PlatformName,const FSlateBrush * Icon) const
```

Комментарий исходника

```
Generate an entry for the given platform information
```

<a id="sym-1077579"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsChecked

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 34 · prototype

```
ECheckBoxState SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsChecked(const FName PlatformName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077573)

Комментарий исходника

```
Check to see if the "enabled" checkbox should be checked for this platform
```

<a id="sym-1077580"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsEnabled

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 37 · prototype

```
bool SProjectTargetPlatformSettings::HandlePlatformCheckBoxIsEnabled(const FName PlatformName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077574)

Комментарий исходника

```
Check to see if the "enabled" checkbox should be enabled for this platform
```

<a id="sym-1077581"></a>

## SProjectTargetPlatformSettings::HandlePlatformCheckBoxStateChanged

Source/Editor/ProjectTargetPlatformEditor/Private/Widgets/SProjectTargetPlatformSettings.h, строка 40 · prototype

```
void SProjectTargetPlatformSettings::HandlePlatformCheckBoxStateChanged(ECheckBoxState InState,const FName PlatformName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077575)

Комментарий исходника

```
Handle the "enabled" checkbox state being changed for this platform
```

<a id="sym-1077582"></a>

## IProjectTargetPlatformEditorModule::CreateProjectTargetPlatformEditorPanel

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 29 · prototype

```
TWeakPtr<SWidget> IProjectTargetPlatformEditorModule::CreateProjectTargetPlatformEditorPanel()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077583"></a>

## IProjectTargetPlatformEditorModule::DestroyProjectTargetPlatformEditorPanel

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 36 · prototype

```
void IProjectTargetPlatformEditorModule::DestroyProjectTargetPlatformEditorPanel(const TWeakPtr<SWidget> & Panel)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077584"></a>

## IProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 43 · prototype

```
void IProjectTargetPlatformEditorModule::AddOpenProjectTargetPlatformEditorMenuItem(FMenuBuilder & MenuBuilder) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077585"></a>

## IProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 52 · prototype

```
TSharedRef<SWidget> IProjectTargetPlatformEditorModule::MakePlatformMenuItemWidget(const PlatformInfo::FTargetPlatformInfo & PlatformInfo,const bool bForCheckBox=false,const FText & DisplayNameOverride=FText ()) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077586"></a>

## IProjectTargetPlatformEditorModule::ShowUnsupportedTargetWarning

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 61 · prototype

```
bool IProjectTargetPlatformEditorModule::ShowUnsupportedTargetWarning(const FName PlatformName) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1077587"></a>

## IProjectTargetPlatformEditorModule::~IProjectTargetPlatformEditorModule

Source/Editor/ProjectTargetPlatformEditor/Public/Interfaces/IProjectTargetPlatformEditorModule.h, строка 68 · prototype

```
IProjectTargetPlatformEditorModule::~IProjectTargetPlatformEditorModule()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1077588"></a>

## AsyncDetailViewDiffHelpers::GetObjects

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 11 · function

```
TArray<TWeakObjectPtr<UObject>> AsyncDetailViewDiffHelpers::GetObjects(const TSharedPtr<FDetailTreeNode> & TreeNode)
```

AST · строки 11–19

```
13 Объявляет — TArray<UObject*> Result;
14 Если (TSharedPtr<const IDetailsViewPrivate> DetailsView = TreeNode->GetDetailsViewSharedPtr())
16   Возвращает DetailsView->GetSelectedObjects()
18 Возвращает {}
```

<a id="sym-1077589"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 23 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB,TArray<FPropertySoftPath> *) const
```

Возвращает результат AreValuesEqual с аргументами TreeNodeA, TreeNodeB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает AreValuesEqual(TreeNodeA, TreeNodeB)
```

<a id="sym-1077590"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 28 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

AST · строки 28–70

```
30 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeA = TreeNodeA.Pin();
31 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeB = TreeNodeB.Pin();
32 Если (!PinnedTreeNodeA || !PinnedTreeNodeB)
34   Возвращает PinnedTreeNodeA == PinnedTreeNodeB
37 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleA = PinnedTreeNodeA->CreatePropertyHandle();
38 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleB = PinnedTreeNodeB->CreatePropertyHandle();
39 Если (!PropertyHandleA || !PropertyHandleB)
42   Возвращает PinnedTreeNodeA->GetNodeName() == PinnedTreeNodeB->GetNodeName()
44 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNodeA = StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandleA)->GetPropertyNode();
45 Объявляет — const TSharedPtr<FPropertyNode>& PropertyNodeB = StaticCastSharedPtr<FPropertyHandleBase>(PropertyHandleB)->GetPropertyNode();
46 Если (!PropertyNodeA || !PropertyNodeB)
48   Возвращает PinnedTreeNodeA->GetNodeName() == PinnedTreeNodeB->GetNodeName()
51 Объявляет — TArray<void*> DataValuesA;
52 Объявляет — TArray<void*> DataValuesB;
53 Вызывает PropertyHandleA->AccessRawData(DataValuesA)
54 Вызывает PropertyHandleB->AccessRawData(DataValuesB)
56 Если (DataValuesA.IsEmpty() || DataValuesB.IsEmpty())
58   Возвращает true
61 Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsA = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeA);
62 Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsB = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeB);
64 Если (!ensure(OwningObjectsA.Num() == DataValuesA.Num() && OwningObjectsB.Num() == DataValuesB.Num()))
66   Возвращает true
69 Возвращает DiffUtils::Identical(PropertyHandleA, PropertyHandleB, OwningObjectsA, OwningObjectsB)
```

<a id="sym-1077591"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 72 · function

```
bool TTreeDiffSpecification::AreMatching(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB,TArray<FPropertySoftPath> *) const
```

Возвращает результат AreMatching с аргументами TreeNodeA, TreeNodeB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает AreMatching(TreeNodeA, TreeNodeB)
```

<a id="sym-1077592"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 77 · function

```
bool TTreeDiffSpecification::AreMatching(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

AST · строки 77–122

```
79 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeA = TreeNodeA.Pin();
80 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNodeB = TreeNodeB.Pin();
81 Если (!PinnedTreeNodeA || !PinnedTreeNodeB)
83   Возвращает PinnedTreeNodeA == PinnedTreeNodeB
86 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleA = PinnedTreeNodeA->CreatePropertyHandle();
87 Объявляет — const TSharedPtr<IPropertyHandle> PropertyHandleB = PinnedTreeNodeB->CreatePropertyHandle();
88 Если (!PropertyHandleA || !PropertyHandleB)
91   Возвращает PinnedTreeNodeA->GetNodeName() == PinnedTreeNodeB->GetNodeName()
94 Объявляет — const int32 ArrayIndexA = PropertyHandleA->GetArrayIndex();
95 Объявляет — const int32 ArrayIndexB = PropertyHandleB->GetArrayIndex();
96 Если (ArrayIndexA != INDEX_NONE && ArrayIndexB != INDEX_NONE)
98   Объявляет — const TSharedPtr<IPropertyHandle> KeyHandleA = PropertyHandleA->GetKeyHandle();
99   Объявляет — const TSharedPtr<IPropertyHandle> KeyHandleB = PropertyHandleB->GetKeyHandle();
100   Если (PropertyHandleA->GetKeyHandle() && PropertyHandleB->GetKeyHandle())
102     Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsA = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeA);
103     Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsB = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeB);
105     Возвращает DiffUtils::Identical(KeyHandleA, KeyHandleB, OwningObjectsA, OwningObjectsB)
108   Объявляет — const TSharedPtr<IPropertyHandleSet> SetHandleA = PropertyHandleA->GetParentHandle()->AsSet();
109   Объявляет — const TSharedPtr<IPropertyHandleSet> SetHandleB = PropertyHandleB->GetParentHandle()->AsSet();
110   Если (SetHandleA && SetHandleB)
113     Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsA = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeA);
114     Объявляет — const TArray<TWeakObjectPtr<UObject>> OwningObjectsB = AsyncDetailViewDiffHelpers::GetObjects(PinnedTreeNodeB);
116     Возвращает DiffUtils::Identical(PropertyHandleA, PropertyHandleB, OwningObjectsA, OwningObjectsB)
119   Возвращает ArrayIndexA == ArrayIndexB
121 Возвращает true
```

<a id="sym-1077593"></a>

## TTreeDiffSpecification::GetChildren

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 124 · function

```
void TTreeDiffSpecification::GetChildren(const TWeakPtr<FDetailTreeNode> & InParent,TArray<TWeakPtr<FDetailTreeNode>> & OutChildren) const
```

AST · строки 124–136

```
126 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedParent = InParent.Pin();
127 Если (PinnedParent)
129   Объявляет — TArray<TSharedRef<FDetailTreeNode>> Children;
130   Вызывает PinnedParent->GetChildren(Children)
131   Перебор — for (TSharedRef<FDetailTreeNode> Child : Children)
133     Вызывает OutChildren.Add(Child)
```

<a id="sym-1077594"></a>

## TTreeDiffSpecification::ShouldMatchByValue

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 138 · function

```
bool TTreeDiffSpecification::ShouldMatchByValue(const TWeakPtr<FDetailTreeNode> & TreeNode) const
```

AST · строки 138–156

```
140 Объявляет — const TSharedPtr<FDetailTreeNode> PinnedTreeNode = TreeNode.Pin();
141 Если (!PinnedTreeNode)
143   Возвращает false
145 Объявляет — const TSharedPtr<FPropertyNode> PropertyNodeA = PinnedTreeNode->GetPropertyNode();
146 Если (!PropertyNodeA || !PropertyNodeA->GetParentNode())
148   Возвращает false
151 Объявляет — const int32 ArrayIndex = PropertyNodeA->GetArrayIndex();
152 Объявляет — const FArrayProperty* ParentArrayProperty = CastField<FArrayProperty>(PropertyNodeA->GetParentNode()->GetProperty());
155 Возвращает ParentArrayProperty && ArrayIndex != INDEX_NONE
```

<a id="sym-1077595"></a>

## TTreeDiffSpecification::ThreadSafe::ShouldInheritEqualFromChildren

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 158 · function

```
bool TTreeDiffSpecification::ThreadSafe::ShouldInheritEqualFromChildren(const TWeakPtr<FDetailTreeNode> & TreeNodeA,const TWeakPtr<FDetailTreeNode> & TreeNodeB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–162

```
161 Возвращает false
```

<a id="sym-1077596"></a>

## FAsyncDetailViewDiff::FAsyncDetailViewDiff

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 164 · function

```
FAsyncDetailViewDiff::FAsyncDetailViewDiff(TSharedRef<IDetailsView> InLeftView,TSharedRef<IDetailsView> InRightView)
```

AST · строки 164–168

```
165 Инициализирует — : TAsyncTreeDifferences(RootNodesAttribute(InLeftView), RootNodesAttribute(InRightView)) , LeftView(InLeftView) , RightView(InRightView)
168 Пустое тело функции.
```

<a id="sym-1077597"></a>

## FAsyncDetailViewDiff::GetPropertyDifferences

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 170 · function

```
void FAsyncDetailViewDiff::GetPropertyDifferences(TArray<FSingleObjectDiffEntry> & OutDiffEntries) const
```

AST · строки 170–213

```
172 Вызывает ForEach(ETreeTraverseOrder::PreOrder, [&](const TUniquePtr<DiffNodeType>& Node)->ETreeTraverseControl { FPropertyPath PropertyPath; FPropertyPath RightPropertyPath; if (const TSharedPtr<FDetailTreeNode> LeftTreeNode = Node->ValueA.Pin()) { PropertyPath = LeftTreeNode->GetPropertyPath(); } else if (const TSharedPtr<FDetailTreeNode> RightTreeNode = Node->ValueB.Pin()) { PropertyPath = RightTreeNode->GetPropertyPath(); } // only include tree nodes with properties if (!PropertyPath.IsValid()) { return ETreeTraverseControl::Continue; } EPropertyDiffType::Type PropertyDiffType; switch (Node->DiffResult) { case ETreeDiffResult::MissingFromTree1: PropertyDiffType = EPropertyDiffType::PropertyAddedToB; break; case ETreeDiffResult::MissingFromTree2: PropertyDiffType = EPropertyDiffType::PropertyAddedToA; break; case ETreeDiffResult::DifferentValues: PropertyDiffType = EPropertyDiffType::PropertyValueChanged; break; default: // only include changes return ETreeTraverseControl::Continue; } OutDiffEntries.Add(FSingleObjectDiffEntry(FPropertySoftPath(PropertyPath), PropertyDiffType)); // only include top-most properties for adds and removes return (Node->DiffResult == ETreeDiffResult::DifferentValues) ? ETreeTraverseControl::Continue : ETreeTraverseControl::SkipChildren; })
```

<a id="sym-1077598"></a>

## FAsyncDetailViewDiff::GetPropertyDifferences::__anone19b71160102

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 173 · function

```
ETreeTraverseControl FAsyncDetailViewDiff::GetPropertyDifferences::__anone19b71160102(const TUniquePtr<DiffNodeType>& Node)
```

Лямбда AST · строки 173–212

```
172 Захват лямбды — [&]
174 Объявляет — FPropertyPath PropertyPath;
175 Объявляет — FPropertyPath RightPropertyPath;
176 Если (const TSharedPtr<FDetailTreeNode> LeftTreeNode = Node->ValueA.Pin())
178   Записывает в PropertyPath значение LeftTreeNode->GetPropertyPath()
180 Иначе
180   Если (const TSharedPtr<FDetailTreeNode> RightTreeNode = Node->ValueB.Pin())
182     Записывает в PropertyPath значение RightTreeNode->GetPropertyPath()
186 Если (!PropertyPath.IsValid())
188   Возвращает ETreeTraverseControl::Continue
191 Объявляет — EPropertyDiffType::Type PropertyDiffType;
192 Выбор ветви — switch (Node->DiffResult)
194   Ветка ETreeDiffResult::MissingFromTree1
195     Записывает в PropertyDiffType значение EPropertyDiffType::PropertyAddedToB
196     Выходит из ближайшего цикла или switch — break;
197   Ветка ETreeDiffResult::MissingFromTree2
198     Записывает в PropertyDiffType значение EPropertyDiffType::PropertyAddedToA
199     Выходит из ближайшего цикла или switch — break;
200   Ветка ETreeDiffResult::DifferentValues
201     Записывает в PropertyDiffType значение EPropertyDiffType::PropertyValueChanged
202     Выходит из ближайшего цикла или switch — break;
203   Ветка default
205     Возвращает ETreeTraverseControl::Continue
208 Вызывает OutDiffEntries.Add(FSingleObjectDiffEntry(FPropertySoftPath(PropertyPath), PropertyDiffType))
211 Возвращает (Node->DiffResult == ETreeDiffResult::DifferentValues) ? ETreeTraverseControl::Continue : ETreeTraverseControl::SkipChildren
```

<a id="sym-1077599"></a>

## FAsyncDetailViewDiff::ForEachRow

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 215 · function

```
TPair<int32,int32> FAsyncDetailViewDiff::ForEachRow(const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &,int32,int32)> & Method) const
```

AST · строки 215–267

```
217 Объявляет — const TSharedPtr<IDetailsView> LeftDetailsView = LeftView.Pin();
218 Объявляет — const TSharedPtr<IDetailsView> RightDetailsView = RightView.Pin();
219 Если (!LeftDetailsView || !RightDetailsView)
221   Возвращает {0,0}
224 Объявляет — int32 LeftRowNum = 0;
225 Объявляет — int32 RightRowNum = 0;
226 Вызывает ForEach( ETreeTraverseOrder::PreOrder, [&LeftDetailsView,&RightDetailsView,&Method,&LeftRowNum,&RightRowNum](const TUniquePtr<DiffNodeType>& DiffNode)->ETreeTraverseControl { bool bFoundLeftRow = false; if (const TSharedPtr<FDetailTreeNode> LeftTreeNode = DiffNode->ValueA.Pin()) { if (!LeftDetailsView->IsAncestorCollapsed(LeftTreeNode.ToSharedRef())) { bFoundLeftRow = true; } } bool bFoundRightRow = false; if (const TSharedPtr<FDetailTreeNode> RightTreeNode = DiffNode->ValueB.Pin()) { if (!RightDetailsView->IsAncestorCollapsed(RightTreeNode.ToSharedRef())) { bFoundRightRow = true; } } ETreeTraverseControl Control = ETreeTraverseControl::SkipChildren; if (bFoundRightRow || bFoundLeftRow) { Control = Method(DiffNode, LeftRowNum, RightRowNum); } if (bFoundLeftRow) { ++LeftRowNum; } if (bFoundRightRow) { ++RightRowNum; } return Control; } )
266 Возвращает {LeftRowNum, RightRowNum}
```

<a id="sym-1077600"></a>

## FAsyncDetailViewDiff::ForEachRow::__anone19b71160202

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 229 · function

```
ETreeTraverseControl FAsyncDetailViewDiff::ForEachRow::__anone19b71160202(const TUniquePtr<DiffNodeType>& DiffNode)
```

Лямбда AST · строки 229–264

```
228 Захват лямбды — [&LeftDetailsView,&RightDetailsView,&Method,&LeftRowNum,&RightRowNum]
230 Объявляет — bool bFoundLeftRow = false;
231 Если (const TSharedPtr<FDetailTreeNode> LeftTreeNode = DiffNode->ValueA.Pin())
233   Если (!LeftDetailsView->IsAncestorCollapsed(LeftTreeNode.ToSharedRef()))
235     Записывает в bFoundLeftRow значение true
239 Объявляет — bool bFoundRightRow = false;
240 Если (const TSharedPtr<FDetailTreeNode> RightTreeNode = DiffNode->ValueB.Pin())
242   Если (!RightDetailsView->IsAncestorCollapsed(RightTreeNode.ToSharedRef()))
244     Записывает в bFoundRightRow значение true
248 Объявляет — ETreeTraverseControl Control = ETreeTraverseControl::SkipChildren;
249 Если (bFoundRightRow || bFoundLeftRow)
251   Записывает в Control значение Method(DiffNode, LeftRowNum, RightRowNum)
254 Если (bFoundLeftRow)
256   Операция — ++LeftRowNum
258 Если (bFoundRightRow)
260   Операция — ++RightRowNum
263 Возвращает Control
```

<a id="sym-1077601"></a>

## FAsyncDetailViewDiff::GenerateScrollSyncRate

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 269 · function

```
TArray<FVector2f> FAsyncDetailViewDiff::GenerateScrollSyncRate() const
```

AST · строки 269–303

```
271 Объявляет — TArray<FIntVector2> MatchingRows;
274 Объявляет — auto [LeftRowCount, RightRowCount] = ForEachRow( [&MatchingRows](const TUniquePtr<DiffNodeType>& DiffNode, int32 LeftRow, int32 RightRow)->ETreeTraverseControl { // if both trees share this row, sync scrolling here if (DiffNode->ValueA.IsValid() && DiffNode->ValueB.IsValid()) { if (MatchingRows.IsEmpty() || (MatchingRows.Last().X != LeftRow && MatchingRows.Last().Y != RightRow)) { MatchingRows.Emplace(LeftRow, RightRow); } } return ETreeTraverseControl::Continue; } );
289 Объявляет — TArray<FVector2f> FixedPoints;
290 Вызывает FixedPoints.Emplace(0.f, 0.f)
293 Перебор — for (FIntVector2& MatchingRow : MatchingRows)
295   Вызывает FixedPoints.Emplace( StaticCast<float>(MatchingRow.X) / LeftRowCount, StaticCast<float>(MatchingRow.Y) / RightRowCount )
300 Вызывает FixedPoints.Emplace(1.f, 1.f)
302 Возвращает FixedPoints
```

<a id="sym-1077602"></a>

## FAsyncDetailViewDiff::GenerateScrollSyncRate::__anone19b71160302

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 276 · function

```
ETreeTraverseControl FAsyncDetailViewDiff::GenerateScrollSyncRate::__anone19b71160302(const TUniquePtr<DiffNodeType>& DiffNode, int32 LeftRow, int32 RightRow)
```

Лямбда AST · строки 276–286

```
275 Захват лямбды — [&MatchingRows]
278 Если (DiffNode->ValueA.IsValid() && DiffNode->ValueB.IsValid())
280   Если (MatchingRows.IsEmpty() || (MatchingRows.Last().X != LeftRow && MatchingRows.Last().Y != RightRow))
282     Вызывает MatchingRows.Emplace(LeftRow, RightRow)
285 Возвращает ETreeTraverseControl::Continue
```

<a id="sym-1077603"></a>

## FAsyncDetailViewDiff::RootNodesAttribute

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 305 · function

```
TAttribute<TArray<TWeakPtr<FDetailTreeNode>>> FAsyncDetailViewDiff::RootNodesAttribute(TWeakPtr<IDetailsView> DetailsView)
```

AST · строки 305–316

```
307 Возвращает TAttribute<TArray<TWeakPtr<FDetailTreeNode>>>::CreateLambda([DetailsView]() { TArray<TWeakPtr<FDetailTreeNode>> Result; if (const TSharedPtr<IDetailsViewPrivate> Details = StaticCastSharedPtr<IDetailsViewPrivate>(DetailsView.Pin())) { Details->GetHeadNodes(Result); } return Result; })
```

<a id="sym-1077604"></a>

## FAsyncDetailViewDiff::RootNodesAttribute::__anone19b71160402

Source/Editor/PropertyEditor/Private/AsyncDetailViewDiff.cpp, строка 308 · function

```
FAsyncDetailViewDiff::RootNodesAttribute::__anone19b71160402()
```

Лямбда AST · строки 308–315

```
307 Захват лямбды — [DetailsView]
309 Объявляет — TArray<TWeakPtr<FDetailTreeNode>> Result;
310 Если (const TSharedPtr<IDetailsViewPrivate> Details = StaticCastSharedPtr<IDetailsViewPrivate>(DetailsView.Pin()))
312   Вызывает Details->GetHeadNodes(Result)
314 Возвращает Result
```

<a id="sym-1077605"></a>

## FCategoryPropertyNode::FCategoryPropertyNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 11 · function

```
FCategoryPropertyNode::FCategoryPropertyNode(void)
```

AST · строки 11–14

```
12 Инициализирует — : FPropertyNode()
13 Пустое тело функции.
```

<a id="sym-1077606"></a>

## FCategoryPropertyNode::~FCategoryPropertyNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 16 · function

```
FCategoryPropertyNode::~FCategoryPropertyNode(void)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1077607"></a>

## FCategoryPropertyNode::IsSubcategory

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 20 · function

```
bool FCategoryPropertyNode::IsSubcategory() const
```

AST · строки 20–23

```
22 Возвращает GetParentNode() != nullptr && GetParentNode()->AsCategoryNode() != nullptr
```

<a id="sym-1077608"></a>

## FCategoryPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 25 · function

```
FText FCategoryPropertyNode::GetDisplayName() const
```

AST · строки 25–43

```
27 Объявляет — FText DisplayName = FObjectEditorUtils::GetCategoryText(CategoryName);
28 Если (IsSubcategory())
32   Объявляет — const FString& CategoryPath = DisplayName.ToString();
33   Если (int32 LastDelimiterCharIndex = INDEX_NONE; CategoryPath.FindLastChar(FPropertyNodeConstants::CategoryDelimiterChar, LastDelimiterCharIndex))
37     Объявляет — FStringView SubCategoryName = FStringView(CategoryPath).Mid(LastDelimiterCharIndex + 1);
38     Вызывает SubCategoryName.TrimStartAndEndInline()
39     Записывает в DisplayName значение FText::AsCultureInvariant(SubCategoryName)
42 Возвращает DisplayName
```

<a id="sym-1077609"></a>

## FCategoryPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 48 · function

```
void FCategoryPropertyNode::InitBeforeNodeFlags()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1077610"></a>

## FCategoryPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 55 · function

```
void FCategoryPropertyNode::InitChildNodes()
```

AST · строки 55–125

```
57 Объявляет — const bool bShowHiddenProperties = !!HasNodeFlags( EPropertyNodeFlags::ShouldShowHiddenProperties );
58 Объявляет — const bool bShouldShowDisableEditOnInstance = !!HasNodeFlags(EPropertyNodeFlags::ShouldShowDisableEditOnInstance);
60 Объявляет — TArray<FProperty*> Properties;
61 Объявляет — TSet<FProperty*> SparseProperties;
63 Объявляет — FComplexPropertyNode* ComplexNode = FindComplexParent();
64 Если (ComplexNode)
66   Объявляет — FObjectPropertyNode* ObjectNode = FindObjectItemParent();
69   Перебор — for (const UStruct* Structure : ComplexNode->GetAllStructures())
71     Объявляет — const bool bIsSparseStruct = (ObjectNode && ObjectNode->IsSparseDataStruct(Cast<const UScriptStruct>(Structure)));
72     Цикл — for (TFieldIterator<FProperty> It(Structure); It; ++It)
74       Объявляет — bool bMetaDataAllowVisible = true;
75       Если (!bShowHiddenProperties)
77         Объявляет — static const FName Name_bShowOnlyWhenTrue("bShowOnlyWhenTrue");
78         Объявляет — const FString& MetaDataVisibilityCheckString = It->GetMetaData(Name_bShowOnlyWhenTrue);
79         Если (MetaDataVisibilityCheckString.Len())
83           Вызывает GConfig->GetBool(TEXT("UnrealEd.PropertyFilters"), *MetaDataVisibilityCheckString, bMetaDataAllowVisible, GEditorPerProjectIni)
87       Если (bMetaDataAllowVisible)
91         Если (FObjectEditorUtils::GetCategoryFName(*It) == CategoryName && PropertyEditorHelpers::ShouldBeVisible(*this, *It))
93           Если (bIsSparseStruct)
95             Вызывает SparseProperties.Add(*It)
98           Вызывает Properties.Add(*It)
105 Вызывает PropertyEditorHelpers::OrderPropertiesFromMetadata(Properties)
107 Цикл — for( int32 PropertyIndex = 0 ; PropertyIndex < Properties.Num() ; ++PropertyIndex )
109   Объявляет — TSharedPtr<FItemPropertyNode> NewItemNode( new FItemPropertyNode );
111   Объявляет — FPropertyNodeInitParams InitParams;
112   Записывает в InitParams.ParentNode значение SharedThis(this)
113   Записывает в InitParams.Property значение Properties[PropertyIndex]
114   Записывает в InitParams.ArrayOffset значение 0
115   Записывает в InitParams.ArrayIndex значение INDEX_NONE
116   Записывает в InitParams.bAllowChildren значение true
117   Записывает в InitParams.bForceHiddenPropertyVisibility значение bShowHiddenProperties
118   Записывает в InitParams.bCreateDisableEditOnInstanceNodes значение bShouldShowDisableEditOnInstance
119   Записывает в InitParams.IsSparseProperty значение SparseProperties.Contains(Properties[PropertyIndex]) ? FPropertyNodeInitParams::EIsSparseDataProperty::True : FPropertyNodeInitParams::EIsSparseDataProperty::Inherit
121   Вызывает NewItemNode->InitNode( InitParams )
123   Вызывает AddChildNode(NewItemNode)
```

<a id="sym-1077611"></a>

## FCategoryPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.cpp, строка 131 · function

```
bool FCategoryPropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent,bool bIgnoreCategories) const
```

AST · строки 131–153

```
133 Объявляет — bool bAddedAnything = false;
135 Объявляет — const TSharedPtr<FPropertyNode> ParentNode = ParentNodeWeakPtr.Pin();
136 Если (ParentNode && StopParent != ParentNode.Get())
138   Записывает в bAddedAnything значение ParentNode->GetQualifiedName(PathPlusIndex, bWithArrayIndex, StopParent, bIgnoreCategories )
141 Если (!bIgnoreCategories)
143   Если (bAddedAnything)
145     Обновляет PathPlusIndex операцией += с TEXT(".")
148   Вызывает GetCategoryName().AppendString(PathPlusIndex)
149   Записывает в bAddedAnything значение true
152 Возвращает bAddedAnything
```

<a id="sym-1077612"></a>

## FCategoryPropertyNode::FCategoryPropertyNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 11 · prototype

```
FCategoryPropertyNode::FCategoryPropertyNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1077613"></a>

## FCategoryPropertyNode::~FCategoryPropertyNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 12 · prototype

```
FCategoryPropertyNode::~FCategoryPropertyNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1077614"></a>

## FCategoryPropertyNode::AsCategoryNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 17 · function

```
FCategoryPropertyNode * FCategoryPropertyNode::AsCategoryNode()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 17–17

```
17 Возвращает this
```

<a id="sym-1077615"></a>

## FCategoryPropertyNode::AsCategoryNode

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 18 · function

```
const FCategoryPropertyNode * FCategoryPropertyNode::AsCategoryNode() const
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 18–18

```
18 Возвращает this
```

<a id="sym-1077616"></a>

## FCategoryPropertyNode::SetCategoryName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 23 · function

```
void FCategoryPropertyNode::SetCategoryName(const FName & InCategoryName)
```

Выполняет присваивание CategoryName из InCategoryName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в CategoryName значение InCategoryName
```

<a id="sym-1077617"></a>

## FCategoryPropertyNode::GetCategoryName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 24 · function

```
const FName & FCategoryPropertyNode::GetCategoryName(void) const
```

Границы Ctags · строки 24–24

```
24 Возвращает CategoryName
```

<a id="sym-1077618"></a>

## FCategoryPropertyNode::IsSubcategory

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 31 · prototype

```
bool FCategoryPropertyNode::IsSubcategory() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077607)

Комментарий исходника

```
Checks to see if this category is a 'sub-category'

@return	True if this category node is a sub-category, otherwise false
```

<a id="sym-1077619"></a>

## FCategoryPropertyNode::GetDisplayName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 33 · prototype

```
FText FCategoryPropertyNode::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077608)

<a id="sym-1077620"></a>

## FCategoryPropertyNode::InitBeforeNodeFlags

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 39 · prototype

```
void FCategoryPropertyNode::InitBeforeNodeFlags()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077609)

Комментарий исходника

```
Overridden function for special setup
```

<a id="sym-1077621"></a>

## FCategoryPropertyNode::InitChildNodes

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 43 · prototype

```
void FCategoryPropertyNode::InitChildNodes()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077610)

Комментарий исходника

```
Overridden function for Creating Child Nodes
```

<a id="sym-1077622"></a>

## FCategoryPropertyNode::GetQualifiedName

Source/Editor/PropertyEditor/Private/CategoryPropertyNode.h, строка 48 · prototype

```
bool FCategoryPropertyNode::GetQualifiedName(FString & PathPlusIndex,const bool bWithArrayIndex,const FPropertyNode * StopParent=nullptr,bool bIgnoreCategories=false) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077611)

Комментарий исходника

```
Appends my path, including an array index (where appropriate)
```

<a id="sym-1077623"></a>

## FCustomChildrenBuilder::AddCustomBuilder

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 11 · function

```
IDetailChildrenBuilder & FCustomChildrenBuilder::AddCustomBuilder(TSharedRef<class IDetailCustomNodeBuilder> InCustomBuilder)
```

Границы Ctags · строки 11–18

```
13 Объявляет — FDetailLayoutCustomization NewCustomization;
14 Записывает в NewCustomization.CustomBuilderRow значение MakeShareable( new FDetailCustomBuilderRow( InCustomBuilder ) )
16 Вызывает ChildCustomizations.Add( NewCustomization )
17 Возвращает *this
```

<a id="sym-1077624"></a>

## FCustomChildrenBuilder::AddGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 20 · function

```
IDetailGroup & FCustomChildrenBuilder::AddGroup(FName GroupName,const FText & LocalizedDisplayName,const bool bStartExpanded)
```

Границы Ctags · строки 20–28

```
22 Объявляет — FDetailLayoutCustomization NewCustomization;
23 Записывает в NewCustomization.DetailGroup значение MakeShareable( new FDetailGroup( GroupName, ParentCategory.Pin().ToSharedRef(), LocalizedDisplayName, bStartExpanded ) )
25 Вызывает ChildCustomizations.Add( NewCustomization )
27 Возвращает *NewCustomization.DetailGroup
```

<a id="sym-1077625"></a>

## FCustomChildrenBuilder::GetGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 30 · function

```
IDetailGroup * FCustomChildrenBuilder::GetGroup(FName GroupName)
```

AST · строки 30–44

```
32 Перебор — for (const FDetailLayoutCustomization& ChildCustomization : ChildCustomizations)
34   Если (FDetailGroup* DetailGroup = ChildCustomization.DetailGroup.Get())
36     Если (DetailGroup->GetGroupName() == GroupName)
38       Возвращает ChildCustomization.DetailGroup.Get()
43 Возвращает nullptr
```

<a id="sym-1077626"></a>

## FCustomChildrenBuilder::AddCustomRow

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 46 · function

```
FDetailWidgetRow & FCustomChildrenBuilder::AddCustomRow(const FText & SearchString)
```

Границы Ctags · строки 46–68

```
48 Объявляет — const TSharedRef<FDetailWidgetRow> NewRow = MakeShared<FDetailWidgetRow>();
49 Объявляет — FDetailLayoutCustomization NewCustomization;
51 Вызывает NewRow->FilterString( SearchString )
54 Если (const TSharedPtr<FOnPasteFromText> PasteFromTextDelegate = GetParentCategory().OnPasteFromText())
56   Записывает в NewRow->OnPasteFromTextDelegate значение PasteFromTextDelegate
59 Если (const TSharedPtr<FOnCopyToText> CopyToTextDelegate = GetParentCategory().OnCopyToText())
61   Записывает в NewRow->OnCopyToTextDelegate значение CopyToTextDelegate
64 Записывает в NewCustomization.WidgetDecl значение NewRow
66 Вызывает ChildCustomizations.Add( NewCustomization )
67 Возвращает *NewRow
```

<a id="sym-1077627"></a>

## FCustomChildrenBuilder::AddProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 70 · function

```
IDetailPropertyRow & FCustomChildrenBuilder::AddProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

Границы Ctags с фрагментами · строки 70–85

```
72 Вызывает check( PropertyHandle->IsValidHandle() )
74 Объявляет — FDetailLayoutCustomization NewCustomization;
75 Записывает в NewCustomization.PropertyRow значение MakeShareable( new FDetailPropertyRow( StaticCastSharedRef<FPropertyHandleBase>( PropertyHandle )->GetPropertyNode(), ParentCategory.Pin().ToSharedRef() ) )
77 Если (CustomResetChildToDefault.IsSet())
79   Вызывает NewCustomization.PropertyRow->OverrideResetToDefault(CustomResetChildToDefault.GetValue())
82 Вызывает ChildCustomizations.Add( NewCustomization )
84 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077628"></a>

## FCustomChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 87 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructure(TSharedRef<FStructOnScope> ChildStructure,FName UniqueIdName)
```

AST · строки 87–90

```
89 Возвращает AddExternalStructureProperty(ChildStructure, NAME_None, FAddPropertyParams().UniqueId(UniqueIdName))
```

<a id="sym-1077629"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 92 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(TSharedRef<FStructOnScope> ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

AST · строки 92–95

```
94 Возвращает AddExternalStructureProperty<>(ChildStructure, PropertyName, Params)
```

<a id="sym-1077630"></a>

## FCustomChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 97 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructure(TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName)
```

AST · строки 97–100

```
99 Возвращает AddExternalStructureProperty(ChildStructure, NAME_None, FAddPropertyParams().UniqueId(UniqueIdName))
```

<a id="sym-1077631"></a>

## FCustomChildrenBuilder::AddChildStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 102 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddChildStructure(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName,const FText & DisplayNameOverride)
```

AST · строки 102–105

```
104 Возвращает AddChildStructureProperty(PropertyHandle, ChildStructure, NAME_None, FAddPropertyParams().UniqueId(UniqueIdName), DisplayNameOverride)
```

<a id="sym-1077632"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 107 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

AST · строки 107–110

```
109 Возвращает AddExternalStructureProperty<>(ChildStructure, PropertyName, Params)
```

<a id="sym-1077633"></a>

## FCustomChildrenBuilder::AddStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 112 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddStructureProperty(const FAddPropertyParams & Params,TFunctionRef<void (FDetailLayoutCustomization &)> MakePropertyRowCustomization)
```

AST · строки 112–136

```
114 Объявляет — FDetailLayoutCustomization NewCustomization;
116 Вызывает MakePropertyRowCustomization(NewCustomization)
118 Если (Params.ShouldHideRootObjectNode() && NewCustomization.HasPropertyNode() && NewCustomization.GetPropertyNode()->AsComplexNode())
120   Вызывает NewCustomization.PropertyRow->SetForceShowOnlyChildren(true)
123 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
125 Если (NewRow.IsValid())
127   Вызывает NewRow->SetCustomExpansionId(Params.GetUniqueId())
129   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = NewRow->GetPropertyNode();
130   Объявляет — TSharedPtr<FComplexPropertyNode> RootNode = StaticCastSharedRef<FComplexPropertyNode>(PropertyNode->FindComplexParent()->AsShared());
132   Вызывает ChildCustomizations.Add(NewCustomization)
135 Возвращает NewRow.Get()
```

<a id="sym-1077634"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 139 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(const T & ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

AST · строки 139–147

```
141 Возвращает AddStructureProperty(Params, [&](FDetailLayoutCustomization& NewCustomization) { FDetailPropertyRow::MakeExternalPropertyRowCustomization( ChildStructure, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params ); })
```

<a id="sym-1077635"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty::__anon34b9f7170102

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 142 · function

```
FCustomChildrenBuilder::AddExternalStructureProperty::__anon34b9f7170102(FDetailLayoutCustomization& NewCustomization)
```

Лямбда AST · строки 142–146

```
141 Захват лямбды — [&]
143 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization( ChildStructure, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params )
```

<a id="sym-1077636"></a>

## FCustomChildrenBuilder::AddChildStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 149 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddChildStructureProperty(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params,const FText & DisplayNameOverride)
```

AST · строки 149–158

```
152 Возвращает AddStructureProperty(Params, [&](FDetailLayoutCustomization& NewCustomization) { FDetailPropertyRow::MakeChildPropertyRowCustomization( PropertyHandle, ChildStructure, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params, DisplayNameOverride ); })
```

<a id="sym-1077637"></a>

## FCustomChildrenBuilder::AddChildStructureProperty::__anon34b9f7170202

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 153 · function

```
FCustomChildrenBuilder::AddChildStructureProperty::__anon34b9f7170202(FDetailLayoutCustomization& NewCustomization)
```

Лямбда AST · строки 153–157

```
152 Захват лямбды — [&]
154 Вызывает FDetailPropertyRow::MakeChildPropertyRowCustomization( PropertyHandle, ChildStructure, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params, DisplayNameOverride )
```

<a id="sym-1077638"></a>

## FCustomChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 160 · function

```
TArray<TSharedPtr<IPropertyHandle>> FCustomChildrenBuilder::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> ChildStructure)
```

AST · строки 160–164

```
162 Объявляет — const TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
163 Возвращает ParentCategoryPinned ? ParentCategoryPinned->AddAllExternalStructureProperties(ChildStructure) : TArray<TSharedPtr<IPropertyHandle>>()
```

<a id="sym-1077639"></a>

## FCustomChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 166 · function

```
TArray<TSharedPtr<IPropertyHandle>> FCustomChildrenBuilder::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> ChildStructure)
```

AST · строки 166–170

```
168 Объявляет — const TSharedPtr<FDetailCategoryImpl> ParentCategoryPinned = ParentCategory.Pin();
169 Возвращает ParentCategoryPinned ? ParentCategoryPinned->AddAllExternalStructureProperties(ChildStructure) : TArray<TSharedPtr<IPropertyHandle>>()
```

<a id="sym-1077640"></a>

## FCustomChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 172 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,FName UniqueIdName)
```

AST · строки 172–179

```
174 Объявляет — FAddPropertyParams Params = FAddPropertyParams() .UniqueId(UniqueIdName) .AllowChildren(true);
178 Возвращает AddExternalObjects(Objects, Params)
```

<a id="sym-1077641"></a>

## FCustomChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 181 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,const FAddPropertyParams & Params)
```

Возвращает результат AddExternalObjectProperty с аргументами Objects, NAME_None, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает AddExternalObjectProperty(Objects, NAME_None, Params)
```

<a id="sym-1077642"></a>

## FCustomChildrenBuilder::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 186 · function

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,const FAddPropertyParams & Params)
```

AST · строки 186–207

```
188 Объявляет — TSharedRef<FDetailCategoryImpl> ParentCategoryRef = ParentCategory.Pin().ToSharedRef();
190 Объявляет — FDetailLayoutCustomization NewCustomization;
191 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(Objects, PropertyName, ParentCategoryRef, NewCustomization, Params)
193 Если (Params.ShouldHideRootObjectNode() && NewCustomization.HasPropertyNode() && NewCustomization.GetPropertyNode()->AsObjectNode())
195   Вызывает NewCustomization.PropertyRow->SetForceShowOnlyChildren(true)
198 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
199 Если (NewRow.IsValid())
201   Вызывает NewRow->SetCustomExpansionId(Params.GetUniqueId())
203   Вызывает ChildCustomizations.Add(NewCustomization)
206 Возвращает NewRow.Get()
```

<a id="sym-1077643"></a>

## FCustomChildrenBuilder::GenerateStructValueWidget

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 209 · function

```
TSharedRef<SWidget> FCustomChildrenBuilder::GenerateStructValueWidget(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

AST · строки 209–229

```
211 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>( StructPropertyHandle->GetProperty() );
213 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
215 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = ParentCategory.Pin()->GetDetailsViewSharedPtr();
217 Объявляет — FPropertyTypeLayoutCallback LayoutCallback = PropertyEditorModule.GetPropertyTypeCustomization(StructProperty, *StructPropertyHandle, DetailsView ? DetailsView->GetCustomPropertyTypeLayoutMap() : FCustomPropertyTypeLayoutMap() );
218 Если (LayoutCallback.IsValid())
220   Объявляет — TSharedRef<IPropertyTypeCustomization> CustomStructInterface = LayoutCallback.GetCustomizationInstance();
222   Возвращает SNew( SStandaloneCustomizedValueWidget, CustomStructInterface, StructPropertyHandle).ParentCategory(ParentCategory.Pin().ToSharedRef())
224 Иначе
227   Возвращает SNullWidget::NullWidget
```

<a id="sym-1077644"></a>

## FCustomChildrenBuilder::GetParentCategory

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 231 · function

```
IDetailCategoryBuilder & FCustomChildrenBuilder::GetParentCategory() const
```

Границы Ctags · строки 231–234

```
233 Возвращает *ParentCategory.Pin()
```

<a id="sym-1077645"></a>

## FCustomChildrenBuilder::OverrideResetChildrenToDefault

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 236 · function

```
FCustomChildrenBuilder & FCustomChildrenBuilder::OverrideResetChildrenToDefault(const FResetToDefaultOverride & ResetToDefault)
```

Границы Ctags · строки 236–240

```
238 Записывает в CustomResetChildToDefault значение ResetToDefault
239 Возвращает *this
```

<a id="sym-1077646"></a>

## FCustomChildrenBuilder::GetParentGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.cpp, строка 242 · function

```
IDetailGroup * FCustomChildrenBuilder::GetParentGroup() const
```

AST · строки 242–245

```
244 Возвращает ParentGroup.IsValid() ? ParentGroup.Pin().Get() : nullptr
```

<a id="sym-1077647"></a>

## FCustomChildrenBuilder::FCustomChildrenBuilder

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 18 · function

```
FCustomChildrenBuilder::FCustomChildrenBuilder(TSharedRef<FDetailCategoryImpl> InParentCategory,TSharedPtr<IDetailGroup> InParentGroup=nullptr)
```

AST · строки 18–21

```
19 Инициализирует — : ParentCategory(InParentCategory) , ParentGroup(InParentGroup)
21 Пустое тело функции.
```

<a id="sym-1077648"></a>

## FCustomChildrenBuilder::AddCustomBuilder

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 23 · prototype

```
IDetailChildrenBuilder & FCustomChildrenBuilder::AddCustomBuilder(TSharedRef<class IDetailCustomNodeBuilder> InCustomBuilder)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077623)

<a id="sym-1077649"></a>

## FCustomChildrenBuilder::AddGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 24 · prototype

```
IDetailGroup & FCustomChildrenBuilder::AddGroup(FName GroupName,const FText & LocalizedDisplayName,const bool bStartExpanded=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077624)

<a id="sym-1077650"></a>

## FCustomChildrenBuilder::GetGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 25 · prototype

```
IDetailGroup * FCustomChildrenBuilder::GetGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077625)

<a id="sym-1077651"></a>

## FCustomChildrenBuilder::AddCustomRow

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 26 · prototype

```
FDetailWidgetRow & FCustomChildrenBuilder::AddCustomRow(const FText & SearchString)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077626)

<a id="sym-1077652"></a>

## FCustomChildrenBuilder::AddProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 27 · prototype

```
IDetailPropertyRow & FCustomChildrenBuilder::AddProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077627)

<a id="sym-1077653"></a>

## FCustomChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 29 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,FName UniqueIdName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077640)

<a id="sym-1077654"></a>

## FCustomChildrenBuilder::AddExternalObjects

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 30 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjects(const TArray<UObject * > & Objects,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077641)

<a id="sym-1077655"></a>

## FCustomChildrenBuilder::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 31 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077642)

<a id="sym-1077656"></a>

## FCustomChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 32 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructure(TSharedRef<FStructOnScope> ChildStructure,FName UniqueIdName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077628)

<a id="sym-1077657"></a>

## FCustomChildrenBuilder::AddExternalStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 33 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructure(TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077630)

<a id="sym-1077658"></a>

## FCustomChildrenBuilder::AddChildStructure

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 34 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddChildStructure(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName UniqueIdName,const FText & DisplayNameOverride=FText ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077631)

<a id="sym-1077659"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 35 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(TSharedRef<FStructOnScope> ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077629)

<a id="sym-1077660"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 36 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077632)

<a id="sym-1077661"></a>

## FCustomChildrenBuilder::AddChildStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 37 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddChildStructureProperty(TSharedRef<IPropertyHandle> PropertyHandle,TSharedPtr<IStructureDataProvider> ChildStructure,FName PropertyName,const FAddPropertyParams & Params=FAddPropertyParams (),const FText & DisplayNameOverride=FText ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077636)

<a id="sym-1077662"></a>

## FCustomChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 38 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FCustomChildrenBuilder::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> ChildStructure)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077638)

<a id="sym-1077663"></a>

## FCustomChildrenBuilder::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 39 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FCustomChildrenBuilder::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> ChildStructure)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077639)

<a id="sym-1077664"></a>

## FCustomChildrenBuilder::GenerateStructValueWidget

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 40 · prototype

```
TSharedRef<SWidget> FCustomChildrenBuilder::GenerateStructValueWidget(TSharedRef<IPropertyHandle> StructPropertyHandle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077643)

<a id="sym-1077665"></a>

## FCustomChildrenBuilder::GetParentCategory

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 41 · prototype

```
IDetailCategoryBuilder & FCustomChildrenBuilder::GetParentCategory() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077644)

<a id="sym-1077666"></a>

## FCustomChildrenBuilder::GetParentGroup

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 42 · prototype

```
IDetailGroup * FCustomChildrenBuilder::GetParentGroup() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077646)

<a id="sym-1077667"></a>

## FCustomChildrenBuilder::GetChildCustomizations

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 44 · function

```
const TArray<FDetailLayoutCustomization> & FCustomChildrenBuilder::GetChildCustomizations() const
```

Границы Ctags · строки 44–44

```
44 Возвращает ChildCustomizations
```

<a id="sym-1077668"></a>

## FCustomChildrenBuilder::OverrideResetChildrenToDefault

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 47 · prototype

```
FCustomChildrenBuilder & FCustomChildrenBuilder::OverrideResetChildrenToDefault(const FResetToDefaultOverride & ResetToDefault)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077645)

Комментарий исходника

```
Set the user customized reset to default for the children of this builder
```

<a id="sym-1077669"></a>

## FCustomChildrenBuilder::AddStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 57 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddStructureProperty(const FAddPropertyParams & Params,TFunctionRef<void (FDetailLayoutCustomization &)> MakePropertyRowCustomization)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077633)

<a id="sym-1077670"></a>

## FCustomChildrenBuilder::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/CustomChildBuilder.h, строка 58 · prototype

```
IDetailPropertyRow * FCustomChildrenBuilder::AddExternalStructureProperty(const T & ChildStructure,FName PropertyName,const FAddPropertyParams & Params)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077634)

<a id="sym-1077671"></a>

## SAdvancedDropdownRow::SLATE_BEGIN_ARGS

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 18 · function

```
SAdvancedDropdownRow::SLATE_BEGIN_ARGS(SAdvancedDropdownRow)
```

AST · строки 18–22

```
19 Инициализирует — : _IsExpanded(false) , _IsButtonEnabled(true) , _IsVisible(true)
22 Пустое тело функции.
```

<a id="sym-1077672"></a>

## SAdvancedDropdownRow::SLATE_ATTRIBUTE

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 23 · function

```
SAdvancedDropdownRow::SLATE_ATTRIBUTE(bool,IsExpanded)
```

Границы Ctags · строки 23–133

```
36 Записывает в IsExpanded значение InArgs._IsExpanded
37 Записывает в OnClicked значение InArgs._OnClicked
39 Объявляет — TAttribute<bool> IsVisibleBool = InArgs._IsVisible;
40 Объявляет — TAttribute<EVisibility> IsVisible = TAttribute<EVisibility>::CreateLambda([IsVisibleBool]() { return IsVisibleBool.Get(true) ? EVisibility::Visible : EVisibility::Collapsed; });
42 Объявляет — TSharedPtr<SWidget> ContentWidget = SNew(SHorizontalBox) .Visibility(IsVisible) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .AutoWidth() [ SNew(SDetailRowIndent, SharedThis(this)) ] + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 0.0f, 0.0f) .AutoWidth() [ SAssignNew(ExpanderButton, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder") .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(InArgs._OnClicked) .IsEnabled(InArgs._IsButtonEnabled) .ContentPadding(0.0f) .IsFocusable(false) .ToolTipText(this, &SAdvancedDropdownRow::GetAdvancedPulldownToolTipText ) [ SNew(SImage) .Image(this, &SAdvancedDropdownRow::GetExpanderImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBox) .VAlign(VAlign_Center) .HeightOverride(PropertyEditorConstants::PropertyRowHeight) [ SNew(STextBlock) .Text(NSLOCTEXT("PropertyEditor", "Advanced", "Advanced")) .Font(FAppStyle::Get().GetFontStyle(PropertyEditorConstants::PropertyFontStyle)) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") ] ];
89 Записывает в OwnerTableViewWeak значение InOwnerTableView
90 Объявляет — auto GetScrollbarWellBrush = [this]() { return SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FAppStyle::Get().GetBrush("DetailsView.GridLine") : FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle"); };
97 Объявляет — auto GetScrollbarWellTint = [this]() { return IsScrollBarVisible(OwnerTableViewWeak) ? FStyleColors::White : this->GetRowBackgroundColor(); };
104 Объявляет — FDetailsViewStyle ViewStyle = InDetailsView ? InDetailsView->GetStyleKey() : SDetailsView::GetPrimaryDetailsViewStyleKey();
106 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.GridLine")) .Padding( 0.0f, 0.0f, 0.0f, 1.0f ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")) .BorderBackgroundColor(this, &SAdvancedDropdownRow::GetRowBackgroundColor) .Padding(0.0f) [ ContentWidget.ToSharedRef() ] ] ] ]
127 Вызывает STableRow< TSharedPtr< FDetailTreeNode > >::ConstructInternal( STableRow::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
```

<a id="sym-1077673"></a>

## SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0102

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 40 · function

```
SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0102()
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [IsVisibleBool]
40 Возвращает IsVisibleBool.Get(true) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1077674"></a>

## SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0202

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 91 · function

```
SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0202()
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [this]
92 Возвращает SDetailTableRowBase::IsScrollBarVisible(OwnerTableViewWeak) ? FAppStyle::Get().GetBrush("DetailsView.GridLine") : FAppStyle::Get().GetBrush("DetailsView.CategoryMiddle")
```

<a id="sym-1077675"></a>

## SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0302

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 98 · function

```
SAdvancedDropdownRow::SLATE_ATTRIBUTE::__anon5182c6ed0302()
```

Лямбда AST · строки 98–102

```
97 Захват лямбды — [this]
99 Возвращает IsScrollBarVisible(OwnerTableViewWeak) ? FStyleColors::White : this->GetRowBackgroundColor()
```

<a id="sym-1077676"></a>

## SAdvancedDropdownRow::GetAdvancedPulldownToolTipText

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 137 · function

```
FText SAdvancedDropdownRow::GetAdvancedPulldownToolTipText() const
```

AST · строки 137–140

```
139 Возвращает IsExpanded.Get() ? NSLOCTEXT("DetailsView", "HideAdvanced", "Hide Advanced") : NSLOCTEXT("DetailsView", "ShowAdvanced", "Show Advanced")
```

<a id="sym-1077677"></a>

## SAdvancedDropdownRow::GetExpanderImage

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 142 · function

```
const FSlateBrush * SAdvancedDropdownRow::GetExpanderImage() const
```

AST · строки 142–175

```
144 Объявляет — const bool bIsItemExpanded = IsExpanded.Get();
146 Объявляет — FName ResourceName;
147 Если (bIsItemExpanded)
149   Если (ExpanderButton->IsHovered())
151     Объявляет — static const FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
152     Записывает в ResourceName значение ExpandedHoveredName
154   Иначе
156     Объявляет — static const FName ExpandedName = "TreeArrow_Expanded";
157     Записывает в ResourceName значение ExpandedName
160 Иначе
162   Если (ExpanderButton->IsHovered())
164     Объявляет — static const FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
165     Записывает в ResourceName значение CollapsedHoveredName
167   Иначе
169     Объявляет — static const FName CollapsedName = "TreeArrow_Collapsed";
170     Записывает в ResourceName значение CollapsedName
174 Возвращает FAppStyle::Get().GetBrush(ResourceName)
```

<a id="sym-1077678"></a>

## SAdvancedDropdownRow::GetRowBackgroundColor

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 177 · function

```
FSlateColor SAdvancedDropdownRow::GetRowBackgroundColor() const
```

AST · строки 177–180

```
179 Возвращает PropertyEditorConstants::GetRowBackgroundColor(0, this->IsHovered())
```

<a id="sym-1077679"></a>

## SAdvancedDropdownRow::OnMouseButtonDown

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 182 · function

```
FReply SAdvancedDropdownRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 182–193

```
184 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
186   Если (OnClicked.IsBound())
188     Возвращает OnClicked.Execute()
192 Возвращает FReply::Unhandled()
```

<a id="sym-1077680"></a>

## FAdvancedDropdownNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 202 · function

```
TSharedRef<ITableRow> FAdvancedDropdownNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

AST · строки 202–209

```
204 Возвращает SNew(SAdvancedDropdownRow, ParentCategory.GetDetailsViewSharedPtr().Get(), OwnerTable) .OnClicked(this, &FAdvancedDropdownNode::OnAdvancedDropDownClicked) .IsButtonEnabled(IsEnabled) .IsExpanded(IsExpanded) .IsVisible(IsVisible)
```

<a id="sym-1077681"></a>

## FAdvancedDropdownNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 211 · function

```
bool FAdvancedDropdownNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–215

```
214 Возвращает false
```

<a id="sym-1077682"></a>

## FAdvancedDropdownNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 217 · function

```
void FAdvancedDropdownNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

AST · строки 217–224

```
220 Если (bIsExpanded != IsExpanded.Get())
222   Вызывает OnAdvancedDropDownClicked()
```

<a id="sym-1077683"></a>

## FAdvancedDropdownNode::OnAdvancedDropDownClicked

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 226 · function

```
FReply FAdvancedDropdownNode::OnAdvancedDropDownClicked()
```

AST · строки 226–231

```
228 Вызывает ParentCategory.OnAdvancedDropdownClicked()
230 Возвращает FReply::Handled()
```

<a id="sym-1077684"></a>

## FAdvancedDropdownNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.cpp, строка 233 · function

```
ENodeVisibility FAdvancedDropdownNode::GetVisibility() const
```

AST · строки 233–241

```
235 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr();
236 Если (!DetailsView || DetailsView->IsCustomRowVisible(FName(NAME_None), FName(*GetParentCategory()->GetDisplayName().ToString())))
238   Возвращает ENodeVisibility::Visible
240 Возвращает ENodeVisibility::ForcedHidden
```

<a id="sym-1077685"></a>

## FAdvancedDropdownNode::FAdvancedDropdownNode

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 17 · function

```
FAdvancedDropdownNode::FAdvancedDropdownNode(TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InExpanded,const TAttribute<bool> & InEnabled,TAttribute<bool> InVisible)
```

AST · строки 17–24

```
18 Инициализирует — : ParentCategory(InParentCategory.Get()) , IsEnabled(InEnabled) , IsExpanded(InExpanded) , IsVisible(InVisible)
23 Вызывает SetParentNode(InParentCategory)
```

<a id="sym-1077686"></a>

## FAdvancedDropdownNode::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 28 · function

```
TSharedPtr<IDetailsView> FAdvancedDropdownNode::GetNodeDetailsViewSharedPtr() const
```

Возвращает результат ParentCategory.GetNodeDetailsViewSharedPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ParentCategory.GetNodeDetailsViewSharedPtr()
```

<a id="sym-1077687"></a>

## FAdvancedDropdownNode::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 29 · function

```
TSharedPtr<IDetailsViewPrivate> FAdvancedDropdownNode::GetDetailsViewSharedPtr() const
```

Возвращает результат ParentCategory.GetDetailsViewSharedPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает ParentCategory.GetDetailsViewSharedPtr()
```

<a id="sym-1077688"></a>

## FAdvancedDropdownNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 30 · prototype

```
TSharedRef<ITableRow> FAdvancedDropdownNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077680)

<a id="sym-1077689"></a>

## FAdvancedDropdownNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 31 · prototype

```
bool FAdvancedDropdownNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077681)

<a id="sym-1077690"></a>

## FAdvancedDropdownNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 32 · function

```
void FAdvancedDropdownNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1077691"></a>

## FAdvancedDropdownNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 33 · prototype

```
void FAdvancedDropdownNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077682)

<a id="sym-1077692"></a>

## FAdvancedDropdownNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 34 · function

```
bool FAdvancedDropdownNode::ShouldBeExpanded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1077693"></a>

## FAdvancedDropdownNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 35 · prototype

```
ENodeVisibility FAdvancedDropdownNode::GetVisibility() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077684)

<a id="sym-1077694"></a>

## FAdvancedDropdownNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 36 · function

```
void FAdvancedDropdownNode::FilterNode(const FDetailFilter & InFilter)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1077695"></a>

## FAdvancedDropdownNode::Tick

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 37 · function

```
void FAdvancedDropdownNode::Tick(float DeltaTime)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1077696"></a>

## FAdvancedDropdownNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 38 · function

```
bool FAdvancedDropdownNode::ShouldShowOnlyChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1077697"></a>

## FAdvancedDropdownNode::GetNodeName

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 39 · function

```
FName FAdvancedDropdownNode::GetNodeName() const
```

AST · строки 39–39

```
39 Возвращает NAME_None
```

<a id="sym-1077698"></a>

## FAdvancedDropdownNode::GetNodeType

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 40 · function

```
EDetailNodeType FAdvancedDropdownNode::GetNodeType() const
```

AST · строки 40–40

```
40 Возвращает EDetailNodeType::Advanced
```

<a id="sym-1077699"></a>

## FAdvancedDropdownNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 41 · function

```
TSharedPtr<IPropertyHandle> FAdvancedDropdownNode::CreatePropertyHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-1077700"></a>

## FAdvancedDropdownNode::OnAdvancedDropDownClicked

Source/Editor/PropertyEditor/Private/DetailAdvancedDropdownNode.h, строка 45 · prototype

```
FReply FAdvancedDropdownNode::OnAdvancedDropDownClicked()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077683)

Комментарий исходника

```
Called when the advanced drop down arrow is clicked
```

<a id="sym-1077701"></a>

## AddLayoutToList

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 27 · function

```
void AddLayoutToList(const FDetailLayoutCustomization & Layout,TArray<FDetailLayoutCustomization> & List)
```

AST · строки 27–46

```
29 Если (Layout.bCustom)
31   Объявляет — int32 Index = 0;
32   Цикл — for (; Index < List.Num(); ++Index)
34     Если (!List[Index].bCustom)
36       Выходит из ближайшего цикла или switch — break;
40   Вызывает List.Insert(Layout, Index)
42 Иначе
44   Вызывает List.Add(Layout)
```

<a id="sym-1077702"></a>

## FDetailLayout::AddLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 48 · function

```
void FDetailLayout::AddLayout(const FDetailLayoutCustomization & Layout)
```

AST · строки 48–58

```
50 Если (Layout.bAdvanced)
52   Вызывает AddLayoutToList(Layout, AdvancedLayouts)
54 Иначе
56   Вызывает AddLayoutToList(Layout, SimpleLayouts)
```

<a id="sym-1077703"></a>

## FDetailLayout::GetDefaultLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 60 · function

```
FDetailLayoutCustomization * FDetailLayout::GetDefaultLayout(const TSharedRef<FPropertyNode> & PropertyNode)
```

AST · строки 60–84

```
62 Объявляет — FDetailLayoutCustomization* Customization = SimpleLayouts.FindByPredicate([&PropertyNode](const FDetailLayoutCustomization& TestCustomization) { return TestCustomization.GetPropertyNode() == PropertyNode; });
69 Если (Customization == nullptr)
71   Записывает в Customization значение AdvancedLayouts.FindByPredicate([&PropertyNode](const FDetailLayoutCustomization& TestCustomization) { return TestCustomization.GetPropertyNode() == PropertyNode; })
78 Если (Customization != nullptr && Customization->bCustom)
80   Возвращает nullptr
83 Возвращает Customization
```

<a id="sym-1077704"></a>

## FDetailLayout::GetDefaultLayout::__anon9220709b0102

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 64 · function

```
FDetailLayout::GetDefaultLayout::__anon9220709b0102(const FDetailLayoutCustomization& TestCustomization)
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [&PropertyNode]
65 Возвращает TestCustomization.GetPropertyNode() == PropertyNode
```

<a id="sym-1077705"></a>

## FDetailLayout::GetDefaultLayout::__anon9220709b0202

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 73 · function

```
FDetailLayout::GetDefaultLayout::__anon9220709b0202(const FDetailLayoutCustomization& TestCustomization)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — [&PropertyNode]
74 Возвращает TestCustomization.GetPropertyNode() == PropertyNode
```

<a id="sym-1077706"></a>

## FDetailLayoutCustomization::FDetailLayoutCustomization

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 86 · function

```
FDetailLayoutCustomization::FDetailLayoutCustomization()
```

AST · строки 86–92

```
87 Инициализирует — : PropertyRow(nullptr) , WidgetDecl(nullptr) , CustomBuilderRow(nullptr)
90 Пустое тело функции.
```

<a id="sym-1077707"></a>

## FDetailLayoutCustomization::HasExternalPropertyRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 94 · function

```
bool FDetailLayoutCustomization::HasExternalPropertyRow() const
```

AST · строки 94–97

```
96 Возвращает HasPropertyNode() && PropertyRow->HasExternalProperty()
```

<a id="sym-1077708"></a>

## FDetailLayoutCustomization::IsHidden

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 99 · function

```
bool FDetailLayoutCustomization::IsHidden() const
```

AST · строки 99–104

```
101 Возвращает !IsValidCustomization() || (HasCustomWidget() && WidgetDecl->VisibilityAttr.Get() != EVisibility::Visible) || (HasPropertyNode() && PropertyRow->GetPropertyVisibility() != EVisibility::Visible)
```

<a id="sym-1077709"></a>

## FDetailLayoutCustomization::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 106 · function

```
TSharedPtr<FPropertyNode> FDetailLayoutCustomization::GetPropertyNode() const
```

AST · строки 106–109

```
108 Возвращает PropertyRow.IsValid() ? PropertyRow->GetPropertyNode() : nullptr
```

<a id="sym-1077710"></a>

## FDetailLayoutCustomization::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 111 · function

```
FDetailWidgetRow FDetailLayoutCustomization::GetWidgetRow() const
```

AST · строки 111–129

```
113 Если (HasCustomWidget())
115   Возвращает *WidgetDecl
117 Иначе
117   Если (HasCustomBuilder())
119     Возвращает *CustomBuilderRow->GetWidgetRow()
121   Иначе
121     Если (HasPropertyNode())
123       Возвращает PropertyRow->GetWidgetRow()
125     Иначе
127       Возвращает DetailGroup->GetWidgetRow()
```

<a id="sym-1077711"></a>

## FDetailLayoutCustomization::GetPropertyHandles

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 131 · function

```
TArrayView<TSharedPtr<IPropertyHandle>> FDetailLayoutCustomization::GetPropertyHandles() const
```

AST · строки 131–150

```
133 Если (HasCustomWidget())
135   Возвращает WidgetDecl->PropertyHandles
137 Иначе
137   Если (HasCustomBuilder())
139     Возвращает CustomBuilderRow->GetWidgetRow()->PropertyHandles
141   Иначе
141     Если (HasPropertyNode())
143       Возвращает PropertyRow->GetPropertyHandles()
145     Иначе
145       Если (DetailGroup->GetHeaderPropertyRow())
147         Возвращает DetailGroup->GetHeaderPropertyRow()->GetPropertyHandles()
149 Возвращает TArrayView<TSharedPtr<IPropertyHandle>>()
```

<a id="sym-1077712"></a>

## FDetailLayoutCustomization::GetFilterTextString

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 152 · function

```
FText FDetailLayoutCustomization::GetFilterTextString() const
```

AST · строки 152–171

```
154 Если (HasCustomWidget())
156   Возвращает WidgetDecl->FilterTextString
158 Иначе
158   Если (HasCustomBuilder() && CustomBuilderRow->GetWidgetRow())
160     Возвращает CustomBuilderRow->GetWidgetRow()->FilterTextString
162   Иначе
162     Если (HasPropertyNode())
164       Возвращает PropertyRow->GetFilterTextString()
166     Иначе
166       Если (DetailGroup->GetHeaderPropertyRow())
168         Возвращает DetailGroup->GetHeaderPropertyRow()->GetFilterTextString()
170 Возвращает {}
```

<a id="sym-1077713"></a>

## FDetailLayoutCustomization::GetDetailLayoutRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 173 · function

```
const IDetailLayoutRow * FDetailLayoutCustomization::GetDetailLayoutRow() const
```

AST · строки 173–192

```
175 Если (HasCustomWidget())
177   Возвращает WidgetDecl.Get()
179 Иначе
179   Если (HasCustomBuilder())
181     Возвращает CustomBuilderRow.Get()
183   Иначе
183     Если (HasGroup())
185       Возвращает DetailGroup.Get()
187     Иначе
187       Если (PropertyRow.IsValid())
189         Возвращает PropertyRow.Get()
191 Возвращает nullptr
```

<a id="sym-1077714"></a>

## FDetailLayoutCustomization::GetName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 194 · function

```
FName FDetailLayoutCustomization::GetName() const
```

AST · строки 194–201

```
196 Если (const IDetailLayoutRow* LayoutRow = GetDetailLayoutRow())
198   Возвращает LayoutRow->GetRowName()
200 Возвращает NAME_None
```

<a id="sym-1077715"></a>

## FDetailLayoutCustomization::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 203 · function

```
TOptional<FResetToDefaultOverride> FDetailLayoutCustomization::GetCustomResetToDefault() const
```

AST · строки 203–210

```
205 Если (const IDetailLayoutRow* LayoutRow = GetDetailLayoutRow())
207   Возвращает LayoutRow->GetCustomResetToDefault()
209 Возвращает TOptional<FResetToDefaultOverride>()
```

<a id="sym-1077716"></a>

## FDetailCategoryImpl::FDetailCategoryImpl

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 212 · function

```
FDetailCategoryImpl::FDetailCategoryImpl(FName InCategoryName,TSharedRef<FDetailLayoutBuilderImpl> InDetailLayout)
```

AST · строки 212–251

```
213 Инициализирует — : HeaderContentWidget(nullptr) , DetailLayoutBuilder(InDetailLayout) , PasteFromTextDelegate(MakeShared<FOnPasteFromText>()) , CopyToTextDelegate(MakeShared<FOnCopyToText>()) , CategoryName(InCategoryName) , SortOrder(0) , bRestoreExpansionState(!ContainsOnlyAdvanced()) , bShouldBeInitiallyCollapsed(false) , bUserShowAdvanced(false) , bForceAdvanced(false) , bHasFilterStrings(false) , bHasVisibleDetails(true) , bIsCategoryVisible(true) , bFavoriteCategory(false) , bShowOnlyChildren(false) , bHasVisibleAdvanced(false) , bPendingRefresh(false) , bPendingRefreshNeedsRefilter(false) , bIsEmpty(false)
233 Объявляет — const UStruct* BaseStruct = InDetailLayout->GetRootNode()->GetBaseStructure();
235 Объявляет — static const FName NoCategoryName = TEXT("NoCategory");
236 Записывает в bShowOnlyChildren значение (InDetailLayout->IsLayoutForExternalRoot() && !InDetailLayout->GetRootNode()->HasNodeFlags(EPropertyNodeFlags::ShowCategories)) || CategoryName == NoCategoryName
239 Объявляет — FName BaseStructName = BaseStruct ? BaseStruct->GetFName() : FName("Generic");
242 Объявляет — FString CategoryDelimiterString;
243 Вызывает CategoryDelimiterString.AppendChar(FPropertyNodeConstants::CategoryDelimiterChar)
244 Объявляет — FString CategoryPathDelimiterString;
245 Вызывает CategoryPathDelimiterString.AppendChar(TCHAR('.'))
246 Записывает в CategoryPathName значение BaseStructName.ToString() + TEXT(".") + CategoryName.ToString().Replace(*CategoryDelimiterString, *CategoryPathDelimiterString)
247 Объявляет — bool bUserShowAdvancedConfigValue = false;
248 Вызывает GConfig->GetBool(TEXT("DetailCategoriesAdvanced"), *CategoryPathName, bUserShowAdvancedConfigValue, GEditorPerProjectIni)
250 Записывает в bUserShowAdvanced значение bUserShowAdvancedConfigValue
```

<a id="sym-1077717"></a>

## FDetailCategoryImpl::~FDetailCategoryImpl

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 253 · function

```
FDetailCategoryImpl::~FDetailCategoryImpl()
```

AST · строки 253–267

```
258 Перебор — for (TSharedRef<FDetailTreeNode>& SimpleChildNode : SimpleChildNodes)
260   Вызывает RemoveTickableNode(*SimpleChildNode)
262 Перебор — for (TSharedRef<FDetailTreeNode>& AdvancedChildNode : AdvancedChildNodes)
264   Вызывает RemoveTickableNode(*AdvancedChildNode)
266 Вызывает RemoveTickableNode(*this)
```

<a id="sym-1077718"></a>

## FDetailCategoryImpl::AddCustomRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 270 · function

```
FDetailWidgetRow & FDetailCategoryImpl::AddCustomRow(const FText & FilterString,bool bForAdvanced)
```

Границы Ctags · строки 270–281

```
272 Объявляет — FDetailLayoutCustomization NewCustomization;
273 Записывает в NewCustomization.bCustom значение true
274 Записывает в NewCustomization.bAdvanced значение bForAdvanced
275 Записывает в NewCustomization.WidgetDecl значение MakeShareable(new FDetailWidgetRow)
276 Вызывает NewCustomization.WidgetDecl->FilterString(FilterString)
278 Вызывает AddCustomLayout(NewCustomization)
280 Возвращает *NewCustomization.WidgetDecl
```

<a id="sym-1077719"></a>

## FDetailCategoryImpl::AddCustomBuilder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 284 · function

```
void FDetailCategoryImpl::AddCustomBuilder(TSharedRef<IDetailCustomNodeBuilder> InCustomBuilder,bool bForAdvanced)
```

AST · строки 284–324

```
286 Объявляет — FDetailLayoutCustomization NewCustomization;
287 Записывает в NewCustomization.bCustom значение true
288 Записывает в NewCustomization.bAdvanced значение bForAdvanced
289 Записывает в NewCustomization.CustomBuilderRow значение MakeShareable(new FDetailCustomBuilderRow(InCustomBuilder))
291 Если (!InCustomBuilder->GetName().IsNone())
293   Объявляет — TStringBuilder<256> PathToNode;
294   Вызывает PathToNode.Append(GetCategoryPathName())
295   Вызывает PathToNode.Append(TEXT("."))
296   Вызывает PathToNode.Append(InCustomBuilder->GetName().ToString())
297   Вызывает NewCustomization.CustomBuilderRow->SetOriginalPath(PathToNode.ToString())
300 Если (!bFavoriteCategory)
302   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
304     Если (DetailsView->IsCustomBuilderFavorite(NewCustomization.CustomBuilderRow->GetOriginalPath()))
306       Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
307       Если (ParentLayout.IsValid())
309         Объявляет — static const FName FavoritesCategoryName(TEXT("Favorites"));
310         Объявляет — FDetailCategoryImpl& FavoritesCategory = ParentLayout->DefaultCategory(FavoritesCategoryName);
312         Объявляет — FDetailLayoutCustomization FavoritesCustomization;
313         Записывает в FavoritesCustomization.bCustom значение true
314         Записывает в FavoritesCustomization.bAdvanced значение false
315         Записывает в FavoritesCustomization.CustomBuilderRow значение MakeShareable(new FDetailCustomBuilderRow(InCustomBuilder))
316         Вызывает FavoritesCustomization.CustomBuilderRow->SetOriginalPath(NewCustomization.CustomBuilderRow->GetOriginalPath())
317         Вызывает FavoritesCategory.AddCustomLayout(FavoritesCustomization)
323 Вызывает AddCustomLayout(NewCustomization)
```

<a id="sym-1077720"></a>

## FDetailCategoryImpl::AddGroup

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 326 · function

```
IDetailGroup & FDetailCategoryImpl::AddGroup(FName GroupName,const FText & LocalizedDisplayName,bool bForAdvanced,bool bStartExpanded)
```

Границы Ctags · строки 326–336

```
328 Объявляет — FDetailLayoutCustomization NewCustomization;
329 Записывает в NewCustomization.bCustom значение true
330 Записывает в NewCustomization.bAdvanced значение bForAdvanced
331 Записывает в NewCustomization.DetailGroup значение MakeShareable(new FDetailGroup(GroupName, AsShared(), LocalizedDisplayName, bStartExpanded))
333 Вызывает AddCustomLayout(NewCustomization)
335 Возвращает *NewCustomization.DetailGroup
```

<a id="sym-1077721"></a>

## FDetailCategoryImpl::GetNumCustomizations

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 338 · function

```
int32 FDetailCategoryImpl::GetNumCustomizations() const
```

AST · строки 338–349

```
340 Объявляет — int32 NumCustomizations = 0;
342 Перебор — for (const FDetailLayout& Layout : LayoutMap)
344   Обновляет NumCustomizations операцией += с Layout.GetSimpleLayouts().Num()
345   Обновляет NumCustomizations операцией += с Layout.GetAdvancedLayouts().Num()
348 Возвращает NumCustomizations
```

<a id="sym-1077722"></a>

## FDetailCategoryImpl::GetDefaultProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 351 · function

```
void FDetailCategoryImpl::GetDefaultProperties(TArray<TSharedRef<IPropertyHandle>> & OutDefaultProperties,bool bSimpleProperties,bool bAdvancedProperties)
```

AST · строки 351–389

```
353 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
354 Перебор — for (const FDetailLayout& Layout : LayoutMap)
356   Если (bSimpleProperties)
358     Перебор — for (const FDetailLayoutCustomization& Customization : Layout.GetSimpleLayouts())
360       Если (Customization.HasPropertyNode())
362         Объявляет — const TSharedPtr<FPropertyNode>& Node = Customization.GetPropertyNode();
364         Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = ParentLayout->GetPropertyHandle(Node);
365         Если (PropertyHandle->IsValidHandle())
367           Вызывает OutDefaultProperties.Add(PropertyHandle)
373   Если (bAdvancedProperties)
375     Перебор — for (const FDetailLayoutCustomization& Customization : Layout.GetAdvancedLayouts())
377       Если (Customization.HasPropertyNode())
379         Объявляет — const TSharedPtr<FPropertyNode>& Node = Customization.GetPropertyNode();
380         Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = ParentLayout->GetPropertyHandle(Node);
381         Если (PropertyHandle->IsValidHandle())
383           Вызывает OutDefaultProperties.Add(PropertyHandle)
```

<a id="sym-1077723"></a>

## FDetailCategoryImpl::SetCategoryVisibility

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 391 · function

```
void FDetailCategoryImpl::SetCategoryVisibility(bool bIsVisible)
```

AST · строки 391–408

```
393 Если (bIsVisible != bIsCategoryVisible)
395   Записывает в bIsCategoryVisible значение bIsVisible
397   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
399     Вызывает DetailsView->RerunCurrentFilter()
402   Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
403   Если (ParentLayout.IsValid())
405     Вызывает ParentLayout->NotifyNodeVisibilityChanged()
```

<a id="sym-1077724"></a>

## FDetailCategoryImpl::InitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 410 · function

```
IDetailCategoryBuilder & FDetailCategoryImpl::InitiallyCollapsed(bool bInShouldBeInitiallyCollapsed)
```

Границы Ctags · строки 410–414

```
412 Записывает в this->bShouldBeInitiallyCollapsed значение bInShouldBeInitiallyCollapsed
413 Возвращает *this
```

<a id="sym-1077725"></a>

## FDetailCategoryImpl::OnExpansionChanged

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 416 · function

```
IDetailCategoryBuilder & FDetailCategoryImpl::OnExpansionChanged(FOnBooleanValueChanged InOnExpansionChanged)
```

Границы Ctags · строки 416–420

```
418 Записывает в this->OnExpansionChangedDelegate значение InOnExpansionChanged
419 Возвращает *this
```

<a id="sym-1077726"></a>

## FDetailCategoryImpl::RestoreExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 422 · function

```
IDetailCategoryBuilder & FDetailCategoryImpl::RestoreExpansionState(bool bRestore)
```

Границы Ctags · строки 422–426

```
424 Записывает в this->bRestoreExpansionState значение bRestore
425 Возвращает *this
```

<a id="sym-1077727"></a>

## FDetailCategoryImpl::HeaderContent

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 428 · function

```
IDetailCategoryBuilder & FDetailCategoryImpl::HeaderContent(TSharedRef<SWidget> InHeaderContent,bool bWholeRowContent)
```

Границы Ctags · строки 428–434

```
430 Вызывает ensureMsgf(!this->HeaderContentWidget.IsValid(), TEXT("Category already has a header content widget defined!"))
431 Записывает в this->HeaderContentWidget значение InHeaderContent
432 Записывает в this->bHeaderContentWholeRowContent значение bWholeRowContent
433 Возвращает *this
```

<a id="sym-1077728"></a>

## FDetailCategoryImpl::AddProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 436 · function

```
IDetailPropertyRow & FDetailCategoryImpl::AddProperty(FName PropertyPath,UClass * ClassOutermost,FName InstanceName,EPropertyLocation::Type Location)
```

Границы Ctags · строки 436–454

```
438 Объявляет — FDetailLayoutCustomization NewCustomization;
439 Записывает в NewCustomization.bCustom значение true
441 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
442 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ParentLayout->GetPropertyNode(PropertyPath, ClassOutermost, InstanceName);
443 Если (PropertyNode.IsValid())
445   Вызывает ParentLayout->SetCustomProperty(PropertyNode)
448 Записывает в NewCustomization.PropertyRow значение MakeShareable(new FDetailPropertyRow(PropertyNode, AsShared()))
449 Записывает в NewCustomization.bAdvanced значение (Location == EPropertyLocation::Default) ? IsAdvancedLayout(NewCustomization) : (Location == EPropertyLocation::Advanced)
451 Вызывает AddCustomLayout(NewCustomization)
453 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077729"></a>

## FDetailCategoryImpl::AddProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 456 · function

```
IDetailPropertyRow & FDetailCategoryImpl::AddProperty(TSharedPtr<IPropertyHandle> PropertyHandle,EPropertyLocation::Type Location)
```

Границы Ctags · строки 456–474

```
458 Объявляет — FDetailLayoutCustomization NewCustomization;
459 Записывает в NewCustomization.bCustom значение true
461 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
462 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ParentLayout->GetPropertyNode(PropertyHandle);
463 Если (PropertyNode.IsValid())
465   Вызывает ParentLayout->SetCustomProperty(PropertyNode)
468 Записывает в NewCustomization.PropertyRow значение MakeShareable(new FDetailPropertyRow(PropertyNode, AsShared()))
469 Записывает в NewCustomization.bAdvanced значение (Location == EPropertyLocation::Default) ? IsAdvancedLayout(NewCustomization) : (Location == EPropertyLocation::Advanced)
471 Вызывает AddCustomLayout(NewCustomization)
473 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077730"></a>

## FDetailCategoryImpl::AddExternalObjects

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 476 · function

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalObjects(const TArray<UObject * > & Objects,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

AST · строки 476–500

```
478 Объявляет — FDetailLayoutCustomization NewCustomization;
479 Записывает в NewCustomization.bCustom значение true
480 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
482 Объявляет — FAddPropertyParams AddPropertyParams = Params;
483 Вызывает AddPropertyParams.AllowChildren(true)
485 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(Objects, NAME_None, AsShared(), NewCustomization, AddPropertyParams)
487 Если (Params.ShouldHideRootObjectNode() && NewCustomization.HasPropertyNode() && NewCustomization.GetPropertyNode()->AsObjectNode())
489   Вызывает NewCustomization.PropertyRow->SetForceShowOnlyChildren(true)
492 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
494 Если (NewRow.IsValid())
496   Вызывает AddCustomLayout(NewCustomization)
499 Возвращает NewRow.Get()
```

<a id="sym-1077731"></a>

## FDetailCategoryImpl::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 502 · function

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

AST · строки 502–519

```
504 Объявляет — FDetailLayoutCustomization NewCustomization;
505 Записывает в NewCustomization.bCustom значение true
506 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
508 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(Objects, PropertyName, AsShared(), NewCustomization, Params)
510 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
512 Если (NewRow.IsValid())
514   Вызывает AddCustomLayout(NewCustomization)
518 Возвращает NewRow.Get()
```

<a id="sym-1077732"></a>

## FDetailCategoryImpl::AddExternalStructure

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 521 · function

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructure(TSharedPtr<FStructOnScope> StructData,EPropertyLocation::Type Location)
```

Возвращает результат AddExternalStructureProperty с аргументами StructData, NAME_None, Location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает AddExternalStructureProperty(StructData, NAME_None, Location)
```

<a id="sym-1077733"></a>

## FDetailCategoryImpl::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 526 · function

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructureProperty(TSharedPtr<FStructOnScope> StructData,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

AST · строки 526–550

```
528 Объявляет — FDetailLayoutCustomization NewCustomization;
529 Записывает в NewCustomization.bCustom значение true
530 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
532 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(StructData, PropertyName, AsShared(), NewCustomization, Params)
534 Если (Params.ShouldHideRootObjectNode() && NewCustomization.HasPropertyNode() && NewCustomization.GetPropertyNode()->AsComplexNode())
536   Вызывает NewCustomization.PropertyRow->SetForceShowOnlyChildren(true)
539 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
541 Если (NewRow.IsValid())
543   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = NewRow->GetPropertyNode();
544   Объявляет — TSharedPtr<FComplexPropertyNode> RootNode = StaticCastSharedRef<FComplexPropertyNode>(PropertyNode->FindComplexParent()->AsShared());
546   Вызывает AddCustomLayout(NewCustomization)
549 Возвращает NewRow.Get()
```

<a id="sym-1077734"></a>

## FDetailCategoryImpl::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 552 · function

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

AST · строки 552–576

```
554 Объявляет — FDetailLayoutCustomization NewCustomization;
555 Записывает в NewCustomization.bCustom значение true
556 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
558 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(StructDataProvider, PropertyName, AsShared(), NewCustomization, Params)
560 Если (Params.ShouldHideRootObjectNode() && NewCustomization.HasPropertyNode() && NewCustomization.GetPropertyNode()->AsComplexNode())
562   Вызывает NewCustomization.PropertyRow->SetForceShowOnlyChildren(true)
565 Объявляет — TSharedPtr<FDetailPropertyRow> NewRow = NewCustomization.PropertyRow;
567 Если (NewRow.IsValid())
569   Объявляет — TSharedPtr<FPropertyNode> PropertyNode = NewRow->GetPropertyNode();
570   Объявляет — TSharedPtr<FComplexPropertyNode> RootNode = StaticCastSharedRef<FComplexPropertyNode>(PropertyNode->FindComplexParent()->AsShared());
572   Вызывает AddCustomLayout(NewCustomization)
575 Возвращает NewRow.Get()
```

<a id="sym-1077735"></a>

## FDetailCategoryImpl::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 578 · function

```
TArray<TSharedPtr<IPropertyHandle>> FDetailCategoryImpl::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> StructData,EPropertyLocation::Type Location,TArray<IDetailPropertyRow * > * OutPropertiesRow)
```

AST · строки 578–581

```
580 Возвращает AddAllExternalStructureProperties(MakeShared<FStructOnScopeStructureDataProvider>(StructData), Location, OutPropertiesRow)
```

<a id="sym-1077736"></a>

## FDetailCategoryImpl::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 583 · function

```
TArray<TSharedPtr<IPropertyHandle>> FDetailCategoryImpl::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> StructProvider,EPropertyLocation::Type Location,TArray<IDetailPropertyRow * > * OutPropertiesRow)
```

AST · строки 583–631

```
587 Объявляет — TSharedPtr<FStructurePropertyNode> RootPropertyNode(new FStructurePropertyNode);
588 Вызывает RootPropertyNode->SetStructure(StructProvider)
590 Объявляет — FPropertyNodeInitParams InitParams;
591 Записывает в InitParams.ParentNode значение nullptr
592 Записывает в InitParams.Property значение nullptr
593 Записывает в InitParams.ArrayOffset значение 0
594 Записывает в InitParams.ArrayIndex значение INDEX_NONE
595 Записывает в InitParams.bAllowChildren значение false
596 Записывает в InitParams.bForceHiddenPropertyVisibility значение FPropertySettings::Get().ShowHiddenProperties()
597 Записывает в InitParams.bCreateCategoryNodes значение false
599 Вызывает RootPropertyNode->InitNode(InitParams)
601 Объявляет — TArray<TSharedPtr<IPropertyHandle>> Handles;
604 Если (RootPropertyNode.IsValid())
606   Вызывает RootPropertyNode->RebuildChildren()
608   Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
609   Вызывает ParentLayout->AddExternalRootPropertyNode(RootPropertyNode.ToSharedRef())
611   Цикл — for (int32 ChildIdx = 0; ChildIdx < RootPropertyNode->GetNumChildNodes(); ++ChildIdx)
613     Объявляет — TSharedPtr< FPropertyNode > PropertyNode = RootPropertyNode->GetChildNode(ChildIdx);
614     Если (FProperty* Property = PropertyNode->GetProperty())
616       Объявляет — FDetailLayoutCustomization NewCustomization;
617       Записывает в NewCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(PropertyNode, AsShared(), RootPropertyNode)
618       Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
619       Вызывает AddDefaultLayout(NewCustomization, NAME_None)
621       Вызывает Handles.Add(ParentLayout->GetPropertyHandle(PropertyNode))
622       Если (OutPropertiesRow)
624         Вызывает OutPropertiesRow->Add(NewCustomization.PropertyRow.Get())
630 Возвращает Handles
```

<a id="sym-1077737"></a>

## FDetailCategoryImpl::AddPropertyNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 633 · function

```
void FDetailCategoryImpl::AddPropertyNode(TSharedRef<FPropertyNode> PropertyNode,FName InstanceName)
```

AST · строки 633–639

```
635 Объявляет — FDetailLayoutCustomization NewCustomization;
636 Записывает в NewCustomization.PropertyRow значение MakeShared<FDetailPropertyRow>(PropertyNode, AsShared())
637 Записывает в NewCustomization.bAdvanced значение IsAdvancedLayout(NewCustomization)
638 Вызывает AddDefaultLayout(NewCustomization, InstanceName)
```

<a id="sym-1077738"></a>

## FDetailCategoryImpl::IsAdvancedLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 641 · function

```
bool FDetailCategoryImpl::IsAdvancedLayout(const FDetailLayoutCustomization & LayoutInfo)
```

AST · строки 641–650

```
643 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = LayoutInfo.GetPropertyNode();
644 Если (PropertyNode.IsValid() && PropertyNode->HasNodeFlags(EPropertyNodeFlags::IsAdvanced))
646   Возвращает true
649 Возвращает false
```

<a id="sym-1077739"></a>

## FDetailCategoryImpl::AddCustomLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 652 · function

```
void FDetailCategoryImpl::AddCustomLayout(const FDetailLayoutCustomization & LayoutInfo)
```

AST · строки 652–656

```
654 Вызывает ensure(LayoutInfo.bCustom == true)
655 Вызывает GetLayoutForInstance(GetParentLayoutImpl()->GetCurrentCustomizationVariableName()).AddLayout(LayoutInfo)
```

<a id="sym-1077740"></a>

## FDetailCategoryImpl::AddDefaultLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 658 · function

```
void FDetailCategoryImpl::AddDefaultLayout(const FDetailLayoutCustomization & LayoutInfo,FName InstanceName)
```

AST · строки 658–662

```
660 Вызывает ensure(LayoutInfo.bCustom == false)
661 Вызывает GetLayoutForInstance(InstanceName).AddLayout(LayoutInfo)
```

<a id="sym-1077741"></a>

## FDetailCategoryImpl::GetLayoutForInstance

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 664 · function

```
FDetailLayout & FDetailCategoryImpl::GetLayoutForInstance(FName InstanceName)
```

Возвращает результат LayoutMap.FindOrAdd с аргументами InstanceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 664–667

```
666 Возвращает LayoutMap.FindOrAdd(InstanceName)
```

<a id="sym-1077742"></a>

## FDetailCategoryImpl::OnAdvancedDropdownClicked

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 669 · function

```
void FDetailCategoryImpl::OnAdvancedDropdownClicked()
```

AST · строки 669–677

```
671 Записывает в bUserShowAdvanced значение !bUserShowAdvanced
673 Вызывает GConfig->SetBool(TEXT("DetailCategoriesAdvanced"), *CategoryPathName, bUserShowAdvanced, GEditorPerProjectIni)
675 Объявляет — const bool bRefilterCategory = true;
676 Вызывает RefreshTree(bRefilterCategory)
```

<a id="sym-1077743"></a>

## FDetailCategoryImpl::GetDefaultCustomization

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 679 · function

```
FDetailLayoutCustomization * FDetailCategoryImpl::GetDefaultCustomization(TSharedRef<FPropertyNode> PropertyNode)
```

AST · строки 679–685

```
681 Объявляет — FDetailLayout& Layout = GetLayoutForInstance(GetParentLayoutImpl()->GetCurrentCustomizationVariableName());
683 Объявляет — FDetailLayoutCustomization* Customization = Layout.GetDefaultLayout(PropertyNode);
684 Возвращает Customization
```

<a id="sym-1077744"></a>

## FDetailCategoryImpl::IsEmpty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 687 · function

```
bool FDetailCategoryImpl::IsEmpty() const
```

AST · строки 687–690

```
689 Возвращает bIsEmpty
```

<a id="sym-1077745"></a>

## FDetailCategoryImpl::SetIsEmpty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 692 · function

```
void FDetailCategoryImpl::SetIsEmpty(bool bInIsEmpty)
```

Выполняет присваивание bIsEmpty из bInIsEmpty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 692–695

```
694 Записывает в bIsEmpty значение bInIsEmpty
```

<a id="sym-1077746"></a>

## FDetailCategoryImpl::GetColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 697 · function

```
TOptional<FLinearColor> FDetailCategoryImpl::GetColor() const
```

AST · строки 697–700

```
699 Возвращает Color
```

<a id="sym-1077747"></a>

## FDetailCategoryImpl::SetColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 702 · function

```
void FDetailCategoryImpl::SetColor(FLinearColor InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 702–705

```
704 Записывает в Color значение InColor
```

<a id="sym-1077748"></a>

## FDetailCategoryImpl::ClearColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 707 · function

```
void FDetailCategoryImpl::ClearColor()
```

AST · строки 707–710

```
709 Записывает в Color значение TOptional<FLinearColor>()
```

<a id="sym-1077749"></a>

## FDetailCategoryImpl::ShouldAdvancedBeExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 712 · function

```
bool FDetailCategoryImpl::ShouldAdvancedBeExpanded() const
```

AST · строки 712–715

```
714 Возвращает bUserShowAdvanced || bForceAdvanced
```

<a id="sym-1077750"></a>

## FDetailCategoryImpl::SetShowAdvanced

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 717 · function

```
void FDetailCategoryImpl::SetShowAdvanced(bool bShowAdvanced)
```

Выполняет присваивание bUserShowAdvanced из bShowAdvanced. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 717–720

```
719 Записывает в bUserShowAdvanced значение bShowAdvanced
```

<a id="sym-1077751"></a>

## FDetailCategoryImpl::GetSortOrder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 722 · function

```
int32 FDetailCategoryImpl::GetSortOrder() const
```

AST · строки 722–725

```
724 Возвращает SortOrder
```

<a id="sym-1077752"></a>

## FDetailCategoryImpl::SetSortOrder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 727 · function

```
void FDetailCategoryImpl::SetSortOrder(int32 InSortOrder)
```

Выполняет присваивание SortOrder из InSortOrder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 727–730

```
729 Записывает в SortOrder значение InSortOrder
```

<a id="sym-1077753"></a>

## FDetailCategoryImpl::AddPropertyDisableInstancedReference

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 732 · function

```
void FDetailCategoryImpl::AddPropertyDisableInstancedReference(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 732–749

```
734 Объявляет — FDetailLayoutCustomization NewCustomization;
735 Записывает в NewCustomization.bCustom значение true
737 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
738 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = ParentLayout->GetPropertyNode(PropertyHandle);
739 Если (PropertyNode.IsValid())
741   Вызывает ParentLayout->SetCustomProperty(PropertyNode)
742   Вызывает PropertyNode->SetIgnoreInstancedReference()
745 Записывает в NewCustomization.PropertyRow значение MakeShareable(new FDetailPropertyRow(PropertyNode, AsShared()))
746 Записывает в NewCustomization.bAdvanced значение IsAdvancedLayout(NewCustomization)
748 Вызывает AddCustomLayout(NewCustomization)
```

<a id="sym-1077754"></a>

## FDetailCategoryImpl::IsAdvancedDropdownEnabled

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 751 · function

```
bool FDetailCategoryImpl::IsAdvancedDropdownEnabled() const
```

Возвращает результат применения оператора ! к bForceAdvanced.

AST · строки 751–754

```
753 Возвращает !bForceAdvanced
```

<a id="sym-1077755"></a>

## FDetailCategoryImpl::ShouldAdvancedBeVisible

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 756 · function

```
bool FDetailCategoryImpl::ShouldAdvancedBeVisible() const
```

AST · строки 756–759

```
758 Возвращает bHasVisibleAdvanced
```

<a id="sym-1077756"></a>

## FDetailCategoryImpl::RequestItemExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 761 · function

```
void FDetailCategoryImpl::RequestItemExpanded(TSharedRef<FDetailTreeNode> TreeNode,bool bShouldBeExpanded)
```

AST · строки 761–767

```
763 Если (TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
765   Вызывает DetailsView->RequestItemExpanded(TreeNode, bShouldBeExpanded)
```

<a id="sym-1077757"></a>

## FDetailCategoryImpl::Tick

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 769 · function

```
void FDetailCategoryImpl::Tick(float DeltaTime)
```

AST · строки 769–775

```
771 Вызывает ensure(bPendingRefresh)
772 Вызывает RefreshTreeInternal(bPendingRefreshNeedsRefilter)
773 Записывает в bPendingRefresh значение false
774 Вызывает RemoveTickableNode(*this)
```

<a id="sym-1077758"></a>

## FDetailCategoryImpl::RefreshTree

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 777 · function

```
void FDetailCategoryImpl::RefreshTree(bool bRefilterCategory)
```

AST · строки 777–792

```
779 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
782 Если (ParentLayout.IsValid() && ParentLayout->IsLayoutForExternalRoot())
784   Вызывает RefreshTreeInternal(bRefilterCategory)
786 Иначе
788   Записывает в bPendingRefresh значение true
789   Записывает в bPendingRefreshNeedsRefilter значение bRefilterCategory
790   Вызывает AddTickableNode(*this)
```

<a id="sym-1077759"></a>

## FDetailCategoryImpl::RefreshTreeInternal

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 794 · function

```
void FDetailCategoryImpl::RefreshTreeInternal(bool bRefilterCategory)
```

AST · строки 794–813

```
796 Если (bRefilterCategory)
798   Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
799   Если (ParentLayout.IsValid())
801     Вызывает ParentLayout->RefreshNodeVisbility()
802     Вызывает FilterNode(ParentLayout->GetCurrentFilter())
803     Вызывает ParentLayout->GetPropertyGenerationUtilities().RebuildTreeNodes()
806 Иначе
808   Если (TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
810     Вызывает DetailsView->RefreshTree()
```

<a id="sym-1077760"></a>

## FDetailCategoryImpl::AddTickableNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 815 · function

```
void FDetailCategoryImpl::AddTickableNode(FDetailTreeNode & TickableNode)
```

AST · строки 815–822

```
817 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
818 Если (ParentLayout.IsValid())
820   Вызывает ParentLayout->AddTickableNode(TickableNode)
```

<a id="sym-1077761"></a>

## FDetailCategoryImpl::RemoveTickableNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 824 · function

```
void FDetailCategoryImpl::RemoveTickableNode(FDetailTreeNode & TickableNode)
```

AST · строки 824–831

```
826 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
827 Если (ParentLayout.IsValid())
829   Вызывает ParentLayout->RemoveTickableNode(TickableNode)
```

<a id="sym-1077762"></a>

## FDetailCategoryImpl::SaveExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 833 · function

```
void FDetailCategoryImpl::SaveExpansionState(FDetailTreeNode & InTreeNode)
```

AST · строки 833–846

```
835 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
836 Если (ParentLayout.IsValid())
838   Объявляет — bool bIsExpanded = InTreeNode.ShouldBeExpanded();
840   Объявляет — FString Key = CategoryPathName;
841   Обновляет Key операцией += с TEXT(".")
842   Обновляет Key операцией += с InTreeNode.GetNodeName().ToString()
844   Вызывает ParentLayout->SaveExpansionState(Key, bIsExpanded)
```

<a id="sym-1077763"></a>

## FDetailCategoryImpl::GetSavedExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 848 · function

```
bool FDetailCategoryImpl::GetSavedExpansionState(FDetailTreeNode & InTreeNode) const
```

AST · строки 848–861

```
850 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
851 Если (ParentLayout.IsValid())
853   Объявляет — FString Key = CategoryPathName;
854   Обновляет Key операцией += с TEXT(".")
855   Обновляет Key операцией += с InTreeNode.GetNodeName().ToString()
857   Возвращает ParentLayout->GetSavedExpansionState(Key)
860 Возвращает false
```

<a id="sym-1077764"></a>

## FDetailCategoryImpl::ContainsOnlyAdvanced

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 863 · function

```
bool FDetailCategoryImpl::ContainsOnlyAdvanced() const
```

AST · строки 863–866

```
865 Возвращает !bFavoriteCategory && SimpleChildNodes.Num() == 0 && AdvancedChildNodes.Num() > 0
```

<a id="sym-1077765"></a>

## FDetailCategoryImpl::SetDisplayName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 868 · function

```
void FDetailCategoryImpl::SetDisplayName(const FText & InDisplayName)
```

Передаёт управление SetDisplayName с аргументами CategoryName, InDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 868–871

```
870 Вызывает SetDisplayName(CategoryName, InDisplayName)
```

<a id="sym-1077766"></a>

## FDetailCategoryImpl::GetToolTip

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 873 · function

```
const TOptional<FText> & FDetailCategoryImpl::GetToolTip() const
```

Границы Ctags · строки 873–876

```
875 Возвращает ToolTip
```

<a id="sym-1077767"></a>

## FDetailCategoryImpl::SetToolTip

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 878 · function

```
void FDetailCategoryImpl::SetToolTip(const FText & InToolTip)
```

Выполняет присваивание ToolTip из InToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 878–881

```
880 Записывает в ToolTip значение InToolTip
```

<a id="sym-1077768"></a>

## FDetailCategoryImpl::SetDisplayName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 883 · function

```
void FDetailCategoryImpl::SetDisplayName(FName InCategoryName,const FText & LocalizedNameOverride)
```

AST · строки 883–906

```
885 Если (!LocalizedNameOverride.IsEmpty())
887   Записывает в DisplayName значение LocalizedNameOverride
889 Иначе
889   Если (InCategoryName != NAME_None)
891     Записывает в DisplayName значение FObjectEditorUtils::GetCategoryText(InCategoryName)
893   Иначе
896     Объявляет — const UStruct* BaseStruct = GetParentLayoutImpl()->GetRootNode()->GetBaseStructure();
897     Если (BaseStruct)
899       Записывает в DisplayName значение BaseStruct->GetDisplayNameText()
901     Иначе
903       Записывает в DisplayName значение NSLOCTEXT("DetailCategory", "GenericCategory", "Generic")
```

<a id="sym-1077769"></a>

## FDetailCategoryImpl::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 908 · function

```
TSharedPtr<IDetailsViewPrivate> FDetailCategoryImpl::GetDetailsViewSharedPtr() const
```

AST · строки 908–917

```
910 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
911 Если (ParentLayout.IsValid())
913   Возвращает StaticCastSharedPtr<IDetailsViewPrivate>(ParentLayout->GetDetailsViewSharedPtr())
916 Возвращает nullptr
```

<a id="sym-1077770"></a>

## FDetailCategoryImpl::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 919 · function

```
TSharedRef<ITableRow> FDetailCategoryImpl::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

AST · строки 919–966

```
921 Объявляет — TSharedPtr<SWidget> HeaderContent = HeaderContentWidget;
922 Если (InlinePropertyNode.IsValid())
924   Объявляет — FDetailWidgetRow Row;
925   Вызывает InlinePropertyNode->GenerateStandaloneWidget(Row)
926   Записывает в HeaderContent значение Row.ValueWidget.Widget
929 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
931 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
932 Объявляет — TSharedPtr<FComplexPropertyNode> Node = DetailLayoutBuilder.Pin()->GetRootNode();
933 Если (Node.IsValid())
935   Если (FObjectPropertyNode* Object = Node->AsObjectNode())
937     Вызывает Objects.Reserve(Object->GetNumObjects())
938     Цикл — for(int32 Index = 0, End = Object->GetNumObjects(); Index < End; ++Index)
940       Если (UObject* CategoryObject = Object->GetUObject(Index))
942         Вызывает Objects.Add(CategoryObject)
948 Объявляет — TSharedRef<SDetailCategoryTableRow> RowWidget = SNew(SDetailCategoryTableRow, AsShared(), OwnerTable) .PasteFromText(OnPasteFromText()) .CopyToText(OnCopyToText()) .Objects(&Objects) .IsEmpty( bIsEmpty ) .InnerCategory(ParentLayout.IsValid() ? ParentLayout->IsLayoutForExternalRoot() : false) .DisplayName(GetDisplayName()) .HeaderContent(HeaderContent) .WholeRowHeaderContent(bHeaderContentWholeRowContent) .ShowHeader(ParentLayout.IsValid() ? ParentLayout->GetCurrentFilter().bShowHeaders : true);
960 Если (ToolTip.IsSet() && !ToolTip->IsEmpty())
962   Вызывает RowWidget->SetToolTipText(ToolTip.GetValue())
965 Возвращает RowWidget
```

<a id="sym-1077771"></a>

## FDetailCategoryImpl::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 968 · function

```
bool FDetailCategoryImpl::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

AST · строки 968–1008

```
970 Объявляет — TSharedPtr<SWidget> HeaderContent = HeaderContentWidget;
971 Если (InlinePropertyNode.IsValid())
973   Объявляет — FDetailWidgetRow Row;
974   Вызывает InlinePropertyNode->GenerateStandaloneWidget(Row)
975   Записывает в HeaderContent значение Row.ValueWidget.Widget
978 Объявляет — const bool bIsInnerCategory = GetParentLayoutImpl()->IsLayoutForExternalRoot();
979 Объявляет — FTextBlockStyle NameStyle = bIsInnerCategory ? FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText") : FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("DetailsView.CategoryTextStyle");
981 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Text(GetDisplayName()) .TextStyle(&NameStyle) .ShadowOffset(FVector2D::ZeroVector);
987 Если (ToolTip.IsSet() && !ToolTip->IsEmpty())
989   Вызывает TextBlock->SetToolTipText(ToolTip.GetValue())
992 Операция — OutRow.NameContent() [ TextBlock ]
997 Если (HeaderContentWidget.IsValid())
999   Операция — OutRow .ValueContent() .HAlign(HAlign_Fill) [ HeaderContent.ToSharedRef() ]
1007 Возвращает true
```

<a id="sym-1077772"></a>

## FDetailCategoryImpl::GetFilterStrings

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1010 · function

```
void FDetailCategoryImpl::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

AST · строки 1010–1013

```
1012 Вызывает OutFilterStrings.Add(GetDisplayName().ToString())
```

<a id="sym-1077773"></a>

## FDetailCategoryImpl::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1015 · function

```
bool FDetailCategoryImpl::GetInitiallyCollapsed() const
```

AST · строки 1015–1018

```
1017 Возвращает bShouldBeInitiallyCollapsed
```

<a id="sym-1077774"></a>

## FDetailCategoryImpl::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1020 · function

```
void FDetailCategoryImpl::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

AST · строки 1020–1030

```
1022 Если (bRestoreExpansionState && bShouldSaveState)
1026   Вызывает GConfig->SetBool(*GetDetailCategoriesExpansionSection(), *GetCategoryPathConfigKey(CategoryPathName), bIsExpanded, GEditorPerProjectIni)
1029 Вызывает OnExpansionChangedDelegate.ExecuteIfBound(bIsExpanded)
```

<a id="sym-1077775"></a>

## FDetailCategoryImpl::GetDetailCategoriesExpansionSection

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1032 · function

```
const FString & FDetailCategoryImpl::GetDetailCategoriesExpansionSection() const
```

Границы Ctags · строки 1032–1047

```
1034 Если (const TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
1036   Если (DetailsView->GetExpansionPersistenceMethod() == FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier)
1038     Возвращает TransientPerViewDetailCategories
1040   Иначе
1040     Если (DetailsView->GetExpansionPersistenceMethod() == FDetailsViewArgs::EExpansionPersistenceMethod::PersistentPerViewIdentifier)
1042       Возвращает PersistentPerViewDetailCategories
1046 Возвращает DetailCategories
```

<a id="sym-1077776"></a>

## FDetailCategoryImpl::GetCategoryPathConfigKey

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1049 · function

```
FString FDetailCategoryImpl::GetCategoryPathConfigKey(const FString & InPath) const
```

AST · строки 1049–1069

```
1051 Если (const TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr())
1053   Если (DetailsView->GetExpansionPersistenceMethod() == FDetailsViewArgs::EExpansionPersistenceMethod::TransientPerViewIdentifier || DetailsView->GetExpansionPersistenceMethod() == FDetailsViewArgs::EExpansionPersistenceMethod::PersistentPerViewIdentifier)
1056     Если (ensure(!DetailsView->GetViewIdentifier().IsNone()))
1058       Объявляет — TStringBuilder<128> ViewIdentifierString;
1059       Вызывает ViewIdentifierString.Append(DetailsView->GetViewIdentifier().ToString())
1060       Вызывает ViewIdentifierString.Append(".")
1061       Вызывает ViewIdentifierString.Append(InPath)
1062       Возвращает ViewIdentifierString.ToString()
1068 Возвращает InPath
```

<a id="sym-1077777"></a>

## FDetailCategoryImpl::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1071 · function

```
bool FDetailCategoryImpl::ShouldBeExpanded() const
```

AST · строки 1071–1089

```
1073 Если (bHasFilterStrings)
1075   Возвращает true
1077 Иначе
1077   Если (bRestoreExpansionState)
1080     Объявляет — bool bShouldBeExpanded = !ContainsOnlyAdvanced() && !bShouldBeInitiallyCollapsed;
1082     Вызывает GConfig->GetBool(*GetDetailCategoriesExpansionSection(), *GetCategoryPathConfigKey(CategoryPathName), bShouldBeExpanded, GEditorPerProjectIni)
1083     Возвращает bShouldBeExpanded
1085   Иначе
1087     Возвращает !bShouldBeInitiallyCollapsed
```

<a id="sym-1077778"></a>

## FDetailCategoryImpl::GetVisibility

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1091 · function

```
ENodeVisibility FDetailCategoryImpl::GetVisibility() const
```

AST · строки 1091–1095

```
1093 Возвращает bHasVisibleDetails && bIsCategoryVisible ? ENodeVisibility::Visible : ENodeVisibility::ForcedHidden
```

<a id="sym-1077779"></a>

## IsCustomProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1097 · function

```
bool IsCustomProperty(const TSharedPtr<FPropertyNode> & PropertyNode)
```

AST · строки 1097–1103

```
1100 Объявляет — bool bIsCustom = !PropertyNode.IsValid() || PropertyNode->HasNodeFlags(EPropertyNodeFlags::IsCustomized) != 0;
1102 Возвращает bIsCustom
```

<a id="sym-1077780"></a>

## ShouldBeInlineNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1105 · function

```
bool ShouldBeInlineNode(const TSharedRef<FDetailItemNode> & Node)
```

AST · строки 1105–1131

```
1107 Объявляет — TSharedPtr<FPropertyNode> PropertyNode = Node->GetPropertyNode();
1108 Если (PropertyNode.IsValid())
1110   Объявляет — const FProperty* Property = PropertyNode->GetProperty();
1111   Если (Property != nullptr)
1113     Объявляет — const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property);
1114     Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property);
1115     Объявляет — const FByteProperty* ByteProperty = CastField<FByteProperty>(Property);
1118     Если (BoolProperty != nullptr || EnumProperty != nullptr || (ByteProperty != nullptr && ByteProperty->IsEnum()))
1121       Объявляет — static const FName Name_InlineCategoryProperty("InlineCategoryProperty");
1122       Если (Property->HasMetaData(Name_InlineCategoryProperty))
1124         Возвращает true
1130 Возвращает false
```

<a id="sym-1077781"></a>

## PassesInlineFilters

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1133 · function

```
bool PassesInlineFilters(FDetailItemNode & Node)
```

AST · строки 1133–1182

```
1135 Если (TSharedPtr<FPropertyNode> PropertyNode = Node.GetPropertyNode())
1137   Если (FPropertyNode* ParentNode = PropertyNode->GetParentNode())
1139     Если (FProperty* ParentProperty = ParentNode->GetProperty())
1143       Если (ParentProperty->GetClass() == FStructProperty::StaticClass()/* && ParentProperty->HasMetaData("ShowOnlyInnerProperties")*/)
1145         Если (TSharedPtr<FDetailTreeNode> DetailNodeParent = Node.GetParentNode().Pin())
1150           Если (ParentNode != DetailNodeParent->GetPropertyNode().Get())
1152             Возвращает FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(FDetailTreeNode::GetPropertyNodeBaseStructure(ParentNode->GetParentNode()), ParentProperty->GetFName())
1157     Иначе
1157       Если (FPropertyNode* GrandparentNode = ParentNode->GetParentNode())
1162         Если (FObjectPropertyNode* GrandparentAsObjectNode = GrandparentNode->AsObjectNode())
1167           Если (!GrandparentAsObjectNode->GetBaseStructure()->IsChildOf(UActorComponent::StaticClass()))
1169             Если (FProperty* GrandparentProperty = GrandparentAsObjectNode->GetStoredProperty())
1171               Если (GrandparentProperty->HasMetaData("EditInline"))
1173                 Возвращает FPropertyEditorPermissionList::Get().DoesPropertyPassFilter(GrandparentProperty->GetOwnerClass(), GrandparentProperty->GetFName())
1181 Возвращает true
```

<a id="sym-1077782"></a>

## FDetailCategoryImpl::GenerateNodesFromCustomizations

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1184 · function

```
void FDetailCategoryImpl::GenerateNodesFromCustomizations(const TArray<FDetailLayoutCustomization> & InCustomizationList,FDetailNodeList & OutNodeList)
```

AST · строки 1184–1222

```
1186 Объявляет — TAttribute<bool> IsParentEnabled(this, &FDetailCategoryImpl::IsParentEnabled);
1187 Объявляет — TArray<FDetailLayoutCustomization> CustomizationList = InCustomizationList;
1188 Перебор — for (const FDetailLayoutCustomization& Customization : CustomizationList)
1190   Если (Customization.IsValidCustomization())
1193     Если (!IsCustomProperty(Customization.GetPropertyNode()) || Customization.bCustom || bFavoriteCategory)
1195       Объявляет — TSharedRef<FDetailItemNode> NewNode = MakeShareable(new FDetailItemNode(Customization, AsShared(), IsParentEnabled));
1198       Если (FPropertyEditorPermissionList::Get().IsEnabled() && (NewNode->GetNodeType() == EDetailNodeType::Object || NewNode->GetNodeType() == EDetailNodeType::Item))
1200         Если (!FPropertyEditorPermissionList::Get().DoesDetailTreeNodePassFilter(NewNode->GetParentBaseStructure(), NewNode) || !PassesInlineFilters(NewNode.Get()))
1202           Переходит к следующей итерации — continue;
1205       Вызывает NewNode->Initialize()
1207       Если (ShouldBeInlineNode(NewNode))
1209         Вызывает ensureMsgf(!InlinePropertyNode.IsValid(), TEXT("Multiple properties marked InlineCategoryProperty detected in category %s."), *DisplayName.ToString())
1210         Записывает в InlinePropertyNode значение NewNode
1211         Переходит к следующей итерации — continue;
1215       Если (!NewNode->ShouldShowOnlyChildren() || NewNode->HasGeneratedChildren() || Customization.HasCustomBuilder())
1217         Вызывает OutNodeList.Add(NewNode)
```

<a id="sym-1077783"></a>

## FDetailCategoryImpl::GenerateChildrenForSingleLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1224 · function

```
void FDetailCategoryImpl::GenerateChildrenForSingleLayout(const FDetailLayout & Layout,const TArray<FDetailLayoutCustomization> & Customizations,FDetailNodeList & OutChildren)
```

AST · строки 1224–1241

```
1226 Объявляет — FDetailNodeList GeneratedChildren;
1227 Вызывает GenerateNodesFromCustomizations(Customizations, GeneratedChildren)
1230 Объявляет — const FName InstanceName = Layout.GetInstanceName();
1231 Если (bFavoriteCategory || LayoutMap.ShouldShowGroup(InstanceName))
1233   Объявляет — TSharedRef<FDetailCategoryGroupNode> GroupNode = MakeShareable(new FDetailCategoryGroupNode(InstanceName, AsShared()));
1234   Вызывает GroupNode->SetChildren(GeneratedChildren)
1235   Вызывает OutChildren.Add(GroupNode)
1237 Иначе
1239   Вызывает OutChildren.Append(GeneratedChildren)
```

<a id="sym-1077784"></a>

## FDetailCategoryImpl::GenerateChildrenForLayouts

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1243 · function

```
void FDetailCategoryImpl::GenerateChildrenForLayouts()
```

AST · строки 1243–1281

```
1245 Если (bFavoriteCategory)
1249   Перебор — for (const FDetailLayout& Layout : LayoutMap)
1251     Объявляет — TArray<FDetailLayoutCustomization> Customizations;
1252     Вызывает Customizations.Append(Layout.GetSimpleLayouts())
1253     Вызывает Customizations.Append(Layout.GetAdvancedLayouts())
1254     Вызывает GenerateChildrenForSingleLayout(Layout, Customizations, SimpleChildNodes)
1256   Завершает вызов без значения
1260 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < LayoutMap.Num(); ++LayoutIndex)
1262   Объявляет — const FDetailLayout& Layout = LayoutMap[LayoutIndex];
1263   Вызывает GenerateChildrenForSingleLayout(Layout, Layout.GetSimpleLayouts(), SimpleChildNodes)
1266 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < LayoutMap.Num(); ++LayoutIndex)
1268   Объявляет — const FDetailLayout& Layout = LayoutMap[LayoutIndex];
1269   Вызывает GenerateChildrenForSingleLayout(Layout, Layout.GetAdvancedLayouts(), AdvancedChildNodes)
1273 Если (AdvancedChildNodes.Num() > 0)
1275   Объявляет — TAttribute<bool> IsExpanded(this, &FDetailCategoryImpl::ShouldAdvancedBeExpanded);
1276   Объявляет — TAttribute<bool> IsEnabled(this, &FDetailCategoryImpl::IsAdvancedDropdownEnabled);
1277   Объявляет — TAttribute<bool> IsVisible(this, &FDetailCategoryImpl::ShouldAdvancedBeVisible);
1279   Записывает в AdvancedDropdownNode значение MakeShared<FAdvancedDropdownNode>(AsShared(), IsExpanded, IsEnabled, IsVisible)
```

<a id="sym-1077785"></a>

## FDetailCategoryImpl::GetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1283 · function

```
void FDetailCategoryImpl::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

Передаёт управление GetGeneratedChildren с аргументами OutChildren, bInIgnoreVisibility, false. Сам вызов записан как отдельная инструкция.

AST · строки 1283–1286

```
1285 Вызывает GetGeneratedChildren(OutChildren, bInIgnoreVisibility, false)
```

<a id="sym-1077786"></a>

## FDetailCategoryImpl::GetGeneratedChildren

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1288 · function

```
void FDetailCategoryImpl::GetGeneratedChildren(FDetailNodeList & OutChildren,bool bIgnoreVisibility,bool bIgnoreAdvanced)
```

AST · строки 1288–1331

```
1290 Перебор — for (TSharedRef<FDetailTreeNode>& Child : SimpleChildNodes)
1292   Если (bIgnoreVisibility || Child->GetVisibility() == ENodeVisibility::Visible)
1294     Если (Child->ShouldShowOnlyChildren())
1296       Вызывает Child->GetChildren(OutChildren, bIgnoreVisibility)
1298     Иначе
1300       Вызывает OutChildren.Add(Child)
1305 Если (!bIgnoreAdvanced)
1307   Если (AdvancedChildNodes.Num() > 0 && AdvancedDropdownNode.IsValid())
1309     Вызывает OutChildren.Add(AdvancedDropdownNode.ToSharedRef())
1313   Если (bIgnoreVisibility || ShouldAdvancedBeExpanded())
1315     Перебор — for (TSharedRef<FDetailTreeNode>& Child : AdvancedChildNodes)
1317       Если (bIgnoreVisibility || Child->GetVisibility() == ENodeVisibility::Visible)
1319         Если (Child->ShouldShowOnlyChildren())
1321           Вызывает Child->GetChildren(OutChildren, bIgnoreVisibility)
1323         Иначе
1325           Вызывает OutChildren.Add(Child)
```

<a id="sym-1077787"></a>

## FDetailCategoryImpl::FilterNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1333 · function

```
void FDetailCategoryImpl::FilterNode(const FDetailFilter & InFilter)
```

AST · строки 1333–1408

```
1335 Записывает в bHasFilterStrings значение InFilter.FilterStrings.Num() > 0
1336 Записывает в bForceAdvanced значение bFavoriteCategory || InFilter.bShowAllAdvanced == true || bHasFilterStrings || ContainsOnlyAdvanced()
1338 Записывает в bHasVisibleDetails значение false
1339 Записывает в bHasVisibleAdvanced значение false
1341 Если (bFavoriteCategory && !InFilter.bShowFavoritesCategory)
1343   Завершает вызов без значения
1347 Если (InFilter.FilterStrings.IsEmpty() && !InFilter.VisibleSections.IsEmpty() && !bFavoriteCategory)
1349   Объявляет — const UStruct* BaseStruct = GetParentBaseStructure();
1350   Если (BaseStruct != nullptr)
1352     Объявляет — static FName PropertyEditor("PropertyEditor");
1353     Объявляет — const FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(PropertyEditor);
1355     Объявляет — TArray<TSharedPtr<FPropertySection>> PropertySections = PropertyModule.FindSectionsForCategory(BaseStruct, CategoryName);
1356     Если (PropertySections.IsEmpty())
1359       Завершает вызов без значения
1363     Объявляет — bool bFound = false;
1364     Перебор — for (const TSharedPtr<FPropertySection>& Section : PropertySections)
1366       Если (Section->HasAddedCategory(CategoryName) && InFilter.VisibleSections.Contains(Section->GetName()))
1369         Записывает в bFound значение true
1370         Выходит из ближайшего цикла или switch — break;
1374     Если (!bFound)
1376       Завершает вызов без значения
1381 Если (InlinePropertyNode.IsValid())
1383   Записывает в bHasVisibleDetails значение true
1386 Перебор — for (TSharedRef<FDetailTreeNode>& Child : SimpleChildNodes)
1388   Вызывает Child->FilterNode(InFilter)
1390   Если (Child->GetVisibility() == ENodeVisibility::Visible)
1392     Записывает в bHasVisibleDetails значение true
1393     Вызывает RequestItemExpanded(Child, Child->ShouldBeExpanded())
1397 Перебор — for (TSharedRef<FDetailTreeNode>& Child : AdvancedChildNodes)
1399   Вызывает Child->FilterNode(InFilter)
1401   Если (Child->GetVisibility() == ENodeVisibility::Visible)
1403     Записывает в bHasVisibleDetails значение true
1404     Записывает в bHasVisibleAdvanced значение true
1405     Вызывает RequestItemExpanded(Child, Child->ShouldBeExpanded())
```

<a id="sym-1077788"></a>

## FDetailCategoryImpl::GetCustomPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1410 · function

```
FCustomPropertyTypeLayoutMap FDetailCategoryImpl::GetCustomPropertyTypeLayoutMap() const
```

AST · строки 1410–1419

```
1412 Объявляет — TSharedPtr<FDetailLayoutBuilderImpl> ParentLayout = GetParentLayoutImpl();
1413 Если (ParentLayout.IsValid())
1415   Возвращает ParentLayout->GetInstancedPropertyTypeLayoutMap()
1418 Возвращает FCustomPropertyTypeLayoutMap()
```

<a id="sym-1077789"></a>

## FDetailCategoryImpl::GenerateLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1421 · function

```
void FDetailCategoryImpl::GenerateLayout()
```

AST · строки 1421–1432

```
1424 Вызывает SimpleChildNodes.Empty()
1425 Вызывает AdvancedChildNodes.Empty()
1426 Вызывает AdvancedDropdownNode.Reset()
1427 Вызывает InlinePropertyNode.Reset()
1429 Вызывает GenerateChildrenForLayouts()
1431 Записывает в bHasVisibleDetails значение SimpleChildNodes.Num() + AdvancedChildNodes.Num() > 0
```

<a id="sym-1077790"></a>

## FDetailCategoryImpl::IsParentEnabled

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1434 · function

```
bool FDetailCategoryImpl::IsParentEnabled() const
```

AST · строки 1434–1438

```
1436 Объявляет — TSharedPtr<IDetailsViewPrivate> DetailsView = GetDetailsViewSharedPtr();
1437 Возвращает !DetailsView || DetailsView->IsPropertyEditingEnabled()
```

<a id="sym-1077791"></a>

## FDetailLayoutMap::ShouldShowGroup

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1440 · function

```
bool FDetailLayoutMap::ShouldShowGroup(FName RequiredGroupName) const
```

AST · строки 1440–1474

```
1442 Объявляет — auto HasInnerPropertiesOnly = [](const TArray<FDetailLayoutCustomization>& CustomizationLayouts) -> bool { static const FName Name_ShowOnlyInnerProperties("ShowOnlyInnerProperties"); for (const FDetailLayoutCustomization& Customization : CustomizationLayouts) { if (const TSharedPtr<FPropertyNode> PropertyNode = Customization.GetPropertyNode()) { if (const TSharedPtr<FPropertyNode> ParentNode = PropertyNode->GetParentNodeSharedPtr()) { if (const FProperty* ParentNodeProperty = ParentNode->GetProperty()) { if (ParentNodeProperty->HasMetaData(Name_ShowOnlyInnerProperties)) { return true; } } } } } return false; };
1465 Объявляет — bool bInnerPropertiesOnly = false;
1467 Если (const FDetailLayout* FoundLayout = Layouts.FindByPredicate([RequiredGroupName](const FDetailLayout& Layout) { return Layout.GetInstanceName() == RequiredGroupName; }))
1469   Записывает в bInnerPropertiesOnly значение HasInnerPropertiesOnly(FoundLayout->GetSimpleLayouts()) || HasInnerPropertiesOnly(FoundLayout->GetAdvancedLayouts())
1473 Возвращает !bInnerPropertiesOnly && RequiredGroupName != NAME_None && Layouts.Num() > 1 && (Layouts.Num() > 2 || !bContainsBaseInstance)
```

<a id="sym-1077792"></a>

## FDetailLayoutMap::ShouldShowGroup::__anon9220709b0302

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1443 · function

```
bool FDetailLayoutMap::ShouldShowGroup::__anon9220709b0302(const TArray<FDetailLayoutCustomization>& CustomizationLayouts)
```

Лямбда AST · строки 1443–1463

```
1442 Захват лямбды — []
1444 Объявляет — static const FName Name_ShowOnlyInnerProperties("ShowOnlyInnerProperties");
1446 Перебор — for (const FDetailLayoutCustomization& Customization : CustomizationLayouts)
1448   Если (const TSharedPtr<FPropertyNode> PropertyNode = Customization.GetPropertyNode())
1450     Если (const TSharedPtr<FPropertyNode> ParentNode = PropertyNode->GetParentNodeSharedPtr())
1452       Если (const FProperty* ParentNodeProperty = ParentNode->GetProperty())
1454         Если (ParentNodeProperty->HasMetaData(Name_ShowOnlyInnerProperties))
1456           Возвращает true
1462 Возвращает false
```

<a id="sym-1077793"></a>

## FDetailLayoutMap::ShouldShowGroup::__anon9220709b0402

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.cpp, строка 1467 · function

```
FDetailLayoutMap::ShouldShowGroup::__anon9220709b0402(const FDetailLayout& Layout)
```

Лямбда AST · строки 1467–1467

```
1467 Захват лямбды — [RequiredGroupName]
1467 Возвращает Layout.GetInstanceName() == RequiredGroupName
```

<a id="sym-1077794"></a>

## FDetailLayoutCustomization::FDetailLayoutCustomization

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 32 · prototype

```
FDetailLayoutCustomization::FDetailLayoutCustomization()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077706)

<a id="sym-1077795"></a>

## FDetailLayoutCustomization::HasPropertyNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 42 · function

```
bool FDetailLayoutCustomization::HasPropertyNode() const
```

AST · строки 42–42

```
42 Возвращает GetPropertyNode().IsValid()
```

<a id="sym-1077796"></a>

## FDetailLayoutCustomization::HasCustomWidget

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 44 · function

```
bool FDetailLayoutCustomization::HasCustomWidget() const
```

Возвращает результат WidgetDecl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает WidgetDecl.IsValid()
```

<a id="sym-1077797"></a>

## FDetailLayoutCustomization::HasCustomBuilder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 46 · function

```
bool FDetailLayoutCustomization::HasCustomBuilder() const
```

Возвращает результат CustomBuilderRow.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает CustomBuilderRow.IsValid()
```

<a id="sym-1077798"></a>

## FDetailLayoutCustomization::HasGroup

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 48 · function

```
bool FDetailLayoutCustomization::HasGroup() const
```

Возвращает результат DetailGroup.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает DetailGroup.IsValid()
```

<a id="sym-1077799"></a>

## FDetailLayoutCustomization::HasExternalPropertyRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 50 · prototype

```
bool FDetailLayoutCustomization::HasExternalPropertyRow() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077707)

Комментарий исходника

```
@return true if this has a customization for an external property row
```

<a id="sym-1077800"></a>

## FDetailLayoutCustomization::IsValidCustomization

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 52 · function

```
bool FDetailLayoutCustomization::IsValidCustomization() const
```

AST · строки 52–52

```
52 Возвращает HasPropertyNode() || HasCustomWidget() || HasCustomBuilder() || HasGroup()
```

<a id="sym-1077801"></a>

## FDetailLayoutCustomization::IsHidden

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 54 · prototype

```
bool FDetailLayoutCustomization::IsHidden() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077708)

Комментарий исходника

```
@return true if the customized item is hidden
```

<a id="sym-1077802"></a>

## FDetailLayoutCustomization::GetPropertyNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 56 · prototype

```
TSharedPtr<FPropertyNode> FDetailLayoutCustomization::GetPropertyNode() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077709)

Комментарий исходника

```
@return the property node for this customization (if any )
```

<a id="sym-1077803"></a>

## FDetailLayoutCustomization::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 58 · prototype

```
FDetailWidgetRow FDetailLayoutCustomization::GetWidgetRow() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077710)

Комментарий исходника

```
@return The row to display from this customization
```

<a id="sym-1077804"></a>

## FDetailLayoutCustomization::GetPropertyHandles

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 60 · prototype

```
TArrayView<TSharedPtr<IPropertyHandle>> FDetailLayoutCustomization::GetPropertyHandles() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077711)

Комментарий исходника

```
@return properties being customized
```

<a id="sym-1077805"></a>

## FDetailLayoutCustomization::GetFilterTextString

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 62 · prototype

```
FText FDetailLayoutCustomization::GetFilterTextString() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077712)

Комментарий исходника

```
@return the filter text associated with this row, if any
```

<a id="sym-1077806"></a>

## FDetailLayoutCustomization::GetDetailLayoutRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 68 · prototype

```
const IDetailLayoutRow * FDetailLayoutCustomization::GetDetailLayoutRow() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077713)

Комментарий исходника

```
@return The current layout row that this customization represents. May be null if IsValidCustomization() is false.
```

<a id="sym-1077807"></a>

## FDetailLayoutCustomization::GetName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 70 · prototype

```
FName FDetailLayoutCustomization::GetName() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077714)

Комментарий исходника

```
@return The name of the row depending on which type of customization this is, then the name of the property node, then NAME_None.
```

<a id="sym-1077808"></a>

## FDetailLayoutCustomization::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 72 · prototype

```
TOptional<FResetToDefaultOverride> FDetailLayoutCustomization::GetCustomResetToDefault() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077715)

Комментарий исходника

```
@return The custom reset to default if one is available.
```

<a id="sym-1077809"></a>

## FDetailLayout::FDetailLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 78 · function

```
FDetailLayout::FDetailLayout(FName InInstanceName)
```

AST · строки 78–80

```
79 Инициализирует — : InstanceName(InInstanceName)
80 Пустое тело функции.
```

<a id="sym-1077810"></a>

## FDetailLayout::AddLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 82 · prototype

```
void FDetailLayout::AddLayout(const FDetailLayoutCustomization & Layout)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077702)

<a id="sym-1077811"></a>

## FDetailLayout::GetSimpleLayouts

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 84 · function

```
const TArray<FDetailLayoutCustomization> & FDetailLayout::GetSimpleLayouts() const
```

Границы Ctags · строки 84–84

```
84 Возвращает SimpleLayouts
```

<a id="sym-1077812"></a>

## FDetailLayout::GetAdvancedLayouts

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 85 · function

```
const TArray<FDetailLayoutCustomization> & FDetailLayout::GetAdvancedLayouts() const
```

Границы Ctags · строки 85–85

```
85 Возвращает AdvancedLayouts
```

<a id="sym-1077813"></a>

## FDetailLayout::GetDefaultLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 87 · prototype

```
FDetailLayoutCustomization * FDetailLayout::GetDefaultLayout(const TSharedRef<FPropertyNode> & PropertyNode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077703)

<a id="sym-1077814"></a>

## FDetailLayout::HasAdvancedLayouts

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 89 · function

```
bool FDetailLayout::HasAdvancedLayouts() const
```

AST · строки 89–89

```
89 Возвращает AdvancedLayouts.Num() > 0
```

<a id="sym-1077815"></a>

## FDetailLayout::GetInstanceName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 95 · function

```
FName FDetailLayout::GetInstanceName() const
```

AST · строки 95–95

```
95 Возвращает InstanceName
```

<a id="sym-1077816"></a>

## FDetailLayoutMap::FDetailLayoutMap

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 110 · function

```
FDetailLayoutMap::FDetailLayoutMap()
```

AST · строки 110–112

```
111 Инициализирует — : bContainsBaseInstance(false)
112 Пустое тело функции.
```

<a id="sym-1077817"></a>

## FDetailLayoutMap::FindOrAdd

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 114 · function

```
FDetailLayout & FDetailLayoutMap::FindOrAdd(FName InstanceName)
```

Границы Ctags · строки 114–130

```
116 Цикл — for (int32 LayoutIndex = 0; LayoutIndex < Layouts.Num(); ++LayoutIndex)
118   Объявляет — FDetailLayout& Layout = Layouts[LayoutIndex];
119   Если (Layout.GetInstanceName() == InstanceName)
121     Возвращает Layout
125 Обновляет bContainsBaseInstance операцией |= с (InstanceName == NAME_None)
127 Объявляет — int32 Index = Layouts.Add(FDetailLayout(InstanceName));
129 Возвращает Layouts[Index]
```

<a id="sym-1077818"></a>

## FDetailLayoutMap::begin

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 135 · function

```
RangedForIteratorType FDetailLayoutMap::begin()
```

Возвращает результат Layouts.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает Layouts.begin()
```

<a id="sym-1077819"></a>

## FDetailLayoutMap::begin

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 136 · function

```
RangedForConstIteratorType FDetailLayoutMap::begin() const
```

Возвращает результат Layouts.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает Layouts.begin()
```

<a id="sym-1077820"></a>

## FDetailLayoutMap::end

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 137 · function

```
RangedForIteratorType FDetailLayoutMap::end()
```

Возвращает результат Layouts.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает Layouts.end()
```

<a id="sym-1077821"></a>

## FDetailLayoutMap::end

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 138 · function

```
RangedForConstIteratorType FDetailLayoutMap::end() const
```

Возвращает результат Layouts.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает Layouts.end()
```

<a id="sym-1077822"></a>

## FDetailLayoutMap::operator []

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 140 · function

```
FDetailLayout & FDetailLayoutMap::operator [](int32 Index)
```

Возвращает результат индексирования Layouts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Layouts.

Границы Ctags · строки 140–140

```
140 Возвращает Layouts[Index]
```

<a id="sym-1077823"></a>

## FDetailLayoutMap::operator []

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 141 · function

```
const FDetailLayout & FDetailLayoutMap::operator [](int32 Index) const
```

Возвращает результат индексирования Layouts значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Layouts.

Границы Ctags · строки 141–141

```
141 Возвращает Layouts[Index]
```

<a id="sym-1077824"></a>

## FDetailLayoutMap::Num

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 143 · function

```
int32 FDetailLayoutMap::Num() const
```

Возвращает результат Layouts.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает Layouts.Num()
```

<a id="sym-1077825"></a>

## FDetailLayoutMap::ShouldShowGroup

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 148 · prototype

```
bool FDetailLayoutMap::ShouldShowGroup(FName RequiredGroupName) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077791)

Комментарий исходника

```
@return Whether or not we need to display a group border around a list of details.
```

<a id="sym-1077826"></a>

## FDetailCategoryImpl::FDetailCategoryImpl

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 168 · prototype

```
FDetailCategoryImpl::FDetailCategoryImpl(FName InCategoryName,TSharedRef<FDetailLayoutBuilderImpl> InDetailLayout)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077716)

<a id="sym-1077827"></a>

## FDetailCategoryImpl::~FDetailCategoryImpl

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 169 · prototype

```
FDetailCategoryImpl::~FDetailCategoryImpl()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077717)

<a id="sym-1077828"></a>

## FDetailCategoryImpl::InitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 172 · prototype

```
IDetailCategoryBuilder & FDetailCategoryImpl::InitiallyCollapsed(bool bShouldBeInitiallyCollapsed)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077724)

Комментарий исходника

```
IDetailCategoryBuilder interface
```

<a id="sym-1077829"></a>

## FDetailCategoryImpl::OnExpansionChanged

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 173 · prototype

```
IDetailCategoryBuilder & FDetailCategoryImpl::OnExpansionChanged(FOnBooleanValueChanged InOnExpansionChanged)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077725)

<a id="sym-1077830"></a>

## FDetailCategoryImpl::RestoreExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 174 · prototype

```
IDetailCategoryBuilder & FDetailCategoryImpl::RestoreExpansionState(bool bRestore)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077726)

<a id="sym-1077831"></a>

## FDetailCategoryImpl::HeaderContent

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 175 · prototype

```
IDetailCategoryBuilder & FDetailCategoryImpl::HeaderContent(TSharedRef<SWidget> InHeaderContent,bool bWholeRowContent=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077727)

<a id="sym-1077832"></a>

## FDetailCategoryImpl::AddProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 176 · prototype

```
IDetailPropertyRow & FDetailCategoryImpl::AddProperty(FName PropertyPath,UClass * ClassOuter=nullptr,FName InstanceName=NAME_None,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077728)

<a id="sym-1077833"></a>

## FDetailCategoryImpl::AddProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 177 · prototype

```
IDetailPropertyRow & FDetailCategoryImpl::AddProperty(TSharedPtr<IPropertyHandle> PropertyHandle,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077729)

<a id="sym-1077834"></a>

## FDetailCategoryImpl::AddExternalObjects

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 178 · prototype

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalObjects(const TArray<UObject * > & Objects,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077730)

<a id="sym-1077835"></a>

## FDetailCategoryImpl::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 179 · prototype

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077731)

<a id="sym-1077836"></a>

## FDetailCategoryImpl::AddExternalStructure

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 180 · prototype

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructure(TSharedPtr<FStructOnScope> StructData,EPropertyLocation::Type Location=EPropertyLocation::Default)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077732)

<a id="sym-1077837"></a>

## FDetailCategoryImpl::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 181 · prototype

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructureProperty(TSharedPtr<FStructOnScope> StructData,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077733)

<a id="sym-1077838"></a>

## FDetailCategoryImpl::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 182 · prototype

```
IDetailPropertyRow * FDetailCategoryImpl::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructData,FName PropertyName,EPropertyLocation::Type Location=EPropertyLocation::Default,const FAddPropertyParams & Params=FAddPropertyParams ())
```

[Разбор связанной реализации](symbols-1078.md#sym-1077734)

<a id="sym-1077839"></a>

## FDetailCategoryImpl::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 183 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FDetailCategoryImpl::AddAllExternalStructureProperties(TSharedRef<FStructOnScope> StructData,EPropertyLocation::Type Location=EPropertyLocation::Default,TArray<IDetailPropertyRow * > * OutPropertiesRow=nullptr)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077735)

<a id="sym-1077840"></a>

## FDetailCategoryImpl::AddAllExternalStructureProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 184 · prototype

```
TArray<TSharedPtr<IPropertyHandle>> FDetailCategoryImpl::AddAllExternalStructureProperties(TSharedPtr<IStructureDataProvider> StructProvider,EPropertyLocation::Type Location=EPropertyLocation::Default,TArray<IDetailPropertyRow * > * OutPropertiesRow=nullptr)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077736)

<a id="sym-1077841"></a>

## FDetailCategoryImpl::IsParentLayoutValid

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 185 · function

```
bool FDetailCategoryImpl::IsParentLayoutValid() const
```

Возвращает результат DetailLayoutBuilder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает DetailLayoutBuilder.IsValid()
```

<a id="sym-1077842"></a>

## FDetailCategoryImpl::GetParentLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 186 · function

```
IDetailLayoutBuilder & FDetailCategoryImpl::GetParentLayout() const
```

Границы Ctags · строки 186–186

```
186 Возвращает *DetailLayoutBuilder.Pin()
```

<a id="sym-1077843"></a>

## FDetailCategoryImpl::AddCustomRow

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 187 · prototype

```
FDetailWidgetRow & FDetailCategoryImpl::AddCustomRow(const FText & FilterString,bool bForAdvanced=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077718)

<a id="sym-1077844"></a>

## FDetailCategoryImpl::AddCustomBuilder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 188 · prototype

```
void FDetailCategoryImpl::AddCustomBuilder(TSharedRef<IDetailCustomNodeBuilder> InCustomBuilder,bool bForAdvanced=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077719)

<a id="sym-1077845"></a>

## FDetailCategoryImpl::AddGroup

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 189 · prototype

```
IDetailGroup & FDetailCategoryImpl::AddGroup(FName GroupName,const FText & LocalizedDisplayName,bool bForAdvanced=false,bool bStartExpanded=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077720)

<a id="sym-1077846"></a>

## FDetailCategoryImpl::GetDefaultProperties

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 190 · prototype

```
void FDetailCategoryImpl::GetDefaultProperties(TArray<TSharedRef<IPropertyHandle>> & OutAllProperties,bool bSimpleProperties=true,bool bAdvancedProperties=true)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077722)

<a id="sym-1077847"></a>

## FDetailCategoryImpl::GetDisplayName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 191 · function

```
const FText & FDetailCategoryImpl::GetDisplayName() const
```

Границы Ctags · строки 191–191

```
191 Возвращает DisplayName
```

<a id="sym-1077848"></a>

## FDetailCategoryImpl::SetDisplayName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 192 · prototype

```
void FDetailCategoryImpl::SetDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077765)

<a id="sym-1077849"></a>

## FDetailCategoryImpl::GetToolTip

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 193 · prototype

```
const TOptional<FText> & FDetailCategoryImpl::GetToolTip() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077766)

<a id="sym-1077850"></a>

## FDetailCategoryImpl::SetToolTip

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 194 · prototype

```
void FDetailCategoryImpl::SetToolTip(const FText & ToolTip)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077767)

<a id="sym-1077851"></a>

## FDetailCategoryImpl::SetCategoryVisibility

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 195 · prototype

```
void FDetailCategoryImpl::SetCategoryVisibility(bool bIsVisible)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077723)

<a id="sym-1077852"></a>

## FDetailCategoryImpl::SetShowAdvanced

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 196 · prototype

```
void FDetailCategoryImpl::SetShowAdvanced(bool bShowAdvanced)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077750)

<a id="sym-1077853"></a>

## FDetailCategoryImpl::GetSortOrder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 197 · prototype

```
int32 FDetailCategoryImpl::GetSortOrder() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077751)

<a id="sym-1077854"></a>

## FDetailCategoryImpl::SetSortOrder

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 198 · prototype

```
void FDetailCategoryImpl::SetSortOrder(int32 InSortOrder)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077752)

<a id="sym-1077855"></a>

## FDetailCategoryImpl::AddPropertyDisableInstancedReference

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 199 · prototype

```
void FDetailCategoryImpl::AddPropertyDisableInstancedReference(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077753)

<a id="sym-1077856"></a>

## FDetailCategoryImpl::OnPasteFromText

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 202 · function

```
TSharedPtr<FOnPasteFromText> FDetailCategoryImpl::OnPasteFromText() const
```

AST · строки 202–202

```
202 Возвращает PasteFromTextDelegate
```

<a id="sym-1077857"></a>

## FDetailCategoryImpl::OnCopyToText

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 206 · function

```
TSharedPtr<FOnCopyToText> FDetailCategoryImpl::OnCopyToText() const
```

AST · строки 206–206

```
206 Возвращает CopyToTextDelegate
```

<a id="sym-1077858"></a>

## FDetailCategoryImpl::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 209 · function

```
TSharedPtr<IDetailsView> FDetailCategoryImpl::GetNodeDetailsViewSharedPtr() const
```

Возвращает результат GetDetailsViewSharedPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает GetDetailsViewSharedPtr()
```

<a id="sym-1077859"></a>

## FDetailCategoryImpl::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 210 · prototype

```
TSharedPtr<IDetailsViewPrivate> FDetailCategoryImpl::GetDetailsViewSharedPtr() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077769)

<a id="sym-1077860"></a>

## FDetailCategoryImpl::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 211 · prototype

```
TSharedRef<ITableRow> FDetailCategoryImpl::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077770)

<a id="sym-1077861"></a>

## FDetailCategoryImpl::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 212 · prototype

```
bool FDetailCategoryImpl::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077771)

<a id="sym-1077862"></a>

## FDetailCategoryImpl::GetNodeType

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 215 · function

```
EDetailNodeType FDetailCategoryImpl::GetNodeType() const
```

AST · строки 215–215

```
215 Возвращает EDetailNodeType::Category
```

<a id="sym-1077863"></a>

## FDetailCategoryImpl::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 216 · function

```
TSharedPtr<IPropertyHandle> FDetailCategoryImpl::CreatePropertyHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 216–216

```
216 Возвращает nullptr
```

<a id="sym-1077864"></a>

## FDetailCategoryImpl::GetFilterStrings

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 217 · prototype

```
void FDetailCategoryImpl::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077772)

<a id="sym-1077865"></a>

## FDetailCategoryImpl::GetInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 218 · prototype

```
bool FDetailCategoryImpl::GetInitiallyCollapsed() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077773)

<a id="sym-1077866"></a>

## FDetailCategoryImpl::GetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 220 · prototype

```
void FDetailCategoryImpl::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility=false)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077785)

<a id="sym-1077867"></a>

## FDetailCategoryImpl::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 221 · prototype

```
bool FDetailCategoryImpl::ShouldBeExpanded() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077777)

<a id="sym-1077868"></a>

## FDetailCategoryImpl::GetVisibility

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 222 · prototype

```
ENodeVisibility FDetailCategoryImpl::GetVisibility() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077778)

<a id="sym-1077869"></a>

## FDetailCategoryImpl::FilterNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 223 · prototype

```
void FDetailCategoryImpl::FilterNode(const FDetailFilter & DetailFilter)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077787)

<a id="sym-1077870"></a>

## FDetailCategoryImpl::Tick

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 224 · prototype

```
void FDetailCategoryImpl::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077757)

<a id="sym-1077871"></a>

## FDetailCategoryImpl::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 225 · function

```
bool FDetailCategoryImpl::ShouldShowOnlyChildren() const
```

AST · строки 225–225

```
225 Возвращает bShowOnlyChildren
```

<a id="sym-1077872"></a>

## FDetailCategoryImpl::GetNodeName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 226 · function

```
FName FDetailCategoryImpl::GetNodeName() const
```

Возвращает результат GetCategoryName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает GetCategoryName()
```

<a id="sym-1077873"></a>

## FDetailCategoryImpl::GetGeneratedChildren

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 231 · prototype

```
void FDetailCategoryImpl::GetGeneratedChildren(FDetailNodeList & OutChildren,bool bIgnoreVisibility,bool bIgnoreAdvancedDropdown)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077786)

Комментарий исходника

```
Gets all generated children with options for ignoring current child visibility or advanced dropdowns
```

<a id="sym-1077874"></a>

## FDetailCategoryImpl::GetCustomPropertyTypeLayoutMap

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 233 · prototype

```
FCustomPropertyTypeLayoutMap FDetailCategoryImpl::GetCustomPropertyTypeLayoutMap() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077788)

<a id="sym-1077875"></a>

## FDetailCategoryImpl::GetCategoryName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 238 · function

```
FName FDetailCategoryImpl::GetCategoryName() const
```

AST · строки 238–238

```
238 Возвращает CategoryName
```

<a id="sym-1077876"></a>

## FDetailCategoryImpl::GetParentLayoutImpl

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 243 · function

```
TSharedPtr<FDetailLayoutBuilderImpl> FDetailCategoryImpl::GetParentLayoutImpl() const
```

Возвращает результат DetailLayoutBuilder.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает DetailLayoutBuilder.Pin()
```

<a id="sym-1077877"></a>

## FDetailCategoryImpl::GenerateLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 248 · prototype

```
void FDetailCategoryImpl::GenerateLayout()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077789)

Комментарий исходника

```
Generates the children for this category
```

<a id="sym-1077878"></a>

## FDetailCategoryImpl::AddPropertyNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 256 · prototype

```
void FDetailCategoryImpl::AddPropertyNode(TSharedRef<FPropertyNode> PropertyNode,FName InstanceName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077737)

Комментарий исходника

```
Adds a property node to the default category layout

@param PropertyNode			The property node to add
@param InstanceName			The name of the property instance (for duplicate properties of the same type)
```

<a id="sym-1077879"></a>

## FDetailCategoryImpl::SetDisplayName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 264 · prototype

```
void FDetailCategoryImpl::SetDisplayName(FName CategoryName,const FText & LocalizedNameOverride)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077768)

Комментарий исходника

```
Sets the display name of the category string

@param CategoryName			Base category name to use if no localized override is set
@param LocalizedNameOverride	The localized name override to use (can be empty)
```

<a id="sym-1077880"></a>

## FDetailCategoryImpl::RequestItemExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 272 · prototype

```
void FDetailCategoryImpl::RequestItemExpanded(TSharedRef<FDetailTreeNode> TreeNode,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077756)

Комментарий исходника

```
Request that a child node of this category be expanded or collapsed

@param TreeNode				The node to expand or collapse
@param bShouldBeExpanded		True if the node should be expanded, false to collapse it
```

<a id="sym-1077881"></a>

## FDetailCategoryImpl::RefreshTree

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 279 · prototype

```
void FDetailCategoryImpl::RefreshTree(bool bRefilterCategory)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077758)

Комментарий исходника

```
Notifies the tree view that it needs to be refreshed

@param bRefilterCategory True if the category should be refiltered
```

<a id="sym-1077882"></a>

## FDetailCategoryImpl::AddTickableNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 286 · prototype

```
void FDetailCategoryImpl::AddTickableNode(FDetailTreeNode & TickableNode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077760)

Комментарий исходника

```
Adds a node that needs to be ticked

@param TickableNode	The node that needs to be ticked
```

<a id="sym-1077883"></a>

## FDetailCategoryImpl::RemoveTickableNode

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 293 · prototype

```
void FDetailCategoryImpl::RemoveTickableNode(FDetailTreeNode & TickableNode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077761)

Комментарий исходника

```
Removes a node that no longer needs to be ticked

@param TickableNode	The node that no longer needs to be ticked
```

<a id="sym-1077884"></a>

## FDetailCategoryImpl::GetCategoryPathName

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 296 · function

```
const FString & FDetailCategoryImpl::GetCategoryPathName() const
```

Границы Ctags · строки 296–296

```
296 Возвращает CategoryPathName
```

<a id="sym-1077885"></a>

## FDetailCategoryImpl::SaveExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 303 · prototype

```
void FDetailCategoryImpl::SaveExpansionState(FDetailTreeNode & InTreeNode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077762)

Комментарий исходника

```
Saves the expansion state of a tree node in this category

@param InTreeNode	The node to save expansion state from
```

<a id="sym-1077886"></a>

## FDetailCategoryImpl::GetSavedExpansionState

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 311 · prototype

```
bool FDetailCategoryImpl::GetSavedExpansionState(FDetailTreeNode & InTreeNode) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077763)

Комментарий исходника

```
Gets the saved expansion state of a tree node in this category

@param InTreeNode	The node to get expansion state for
@return true if the node should be expanded, false otherwise
```

<a id="sym-1077887"></a>

## FDetailCategoryImpl::ContainsOnlyAdvanced

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 314 · prototype

```
bool FDetailCategoryImpl::ContainsOnlyAdvanced() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077764)

Комментарий исходника

```
@return true if this category only contains advanced properties
```

<a id="sym-1077888"></a>

## FDetailCategoryImpl::GetNumCustomizations

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 319 · prototype

```
int32 FDetailCategoryImpl::GetNumCustomizations() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077721)

Комментарий исходника

```
Get the number of customizations in this category.
```

<a id="sym-1077889"></a>

## FDetailCategoryImpl::OnAdvancedDropdownClicked

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 324 · prototype

```
void FDetailCategoryImpl::OnAdvancedDropdownClicked()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077742)

Комментарий исходника

```
Called when the advanced dropdown button is clicked
```

<a id="sym-1077890"></a>

## FDetailCategoryImpl::SetCategoryAsSpecialFavorite

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 329 · function

```
void FDetailCategoryImpl::SetCategoryAsSpecialFavorite()
```

AST · строки 329–329

```
329 Записывает в bFavoriteCategory значение true
329 Записывает в bForceAdvanced значение true
```

<a id="sym-1077891"></a>

## FDetailCategoryImpl::IsFavoriteCategory

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 332 · function

```
bool FDetailCategoryImpl::IsFavoriteCategory() const
```

AST · строки 332–332

```
332 Возвращает bFavoriteCategory
```

<a id="sym-1077892"></a>

## FDetailCategoryImpl::GetShouldBeInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 335 · function

```
bool FDetailCategoryImpl::GetShouldBeInitiallyCollapsed() const
```

AST · строки 335–335

```
335 Возвращает bShouldBeInitiallyCollapsed
```

<a id="sym-1077893"></a>

## FDetailCategoryImpl::GetDefaultCustomization

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 337 · prototype

```
FDetailLayoutCustomization * FDetailCategoryImpl::GetDefaultCustomization(TSharedRef<FPropertyNode> PropertyNode)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077743)

<a id="sym-1077894"></a>

## FDetailCategoryImpl::IsEmpty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 343 · prototype

```
bool FDetailCategoryImpl::IsEmpty() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077744)

Комментарий исходника

```
If true, this Category should have no UProperty data associated with it, and will be shown as an empty stub
with no expansion arrow
```

<a id="sym-1077895"></a>

## FDetailCategoryImpl::SetIsEmpty

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 349 · prototype

```
void FDetailCategoryImpl::SetIsEmpty(bool bInIsEmpty)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077745)

Комментарий исходника

```
Sets whether this Category is "Empty" ~ that is, should have no UProperty data associated with it, and will be shown
as an empty stub with no expansion arrow
```

<a id="sym-1077896"></a>

## FDetailCategoryImpl::GetColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 351 · prototype

```
TOptional<FLinearColor> FDetailCategoryImpl::GetColor() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077746)

<a id="sym-1077897"></a>

## FDetailCategoryImpl::SetColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 353 · prototype

```
void FDetailCategoryImpl::SetColor(FLinearColor InColor)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077747)

<a id="sym-1077898"></a>

## FDetailCategoryImpl::ClearColor

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 355 · prototype

```
void FDetailCategoryImpl::ClearColor()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077748)

<a id="sym-1077899"></a>

## FDetailCategoryImpl::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 359 · prototype

```
void FDetailCategoryImpl::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077774)

<a id="sym-1077900"></a>

## FDetailCategoryImpl::GetDetailCategoriesExpansionSection

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 362 · prototype

```
const FString & FDetailCategoryImpl::GetDetailCategoriesExpansionSection() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077775)

Комментарий исходника

```
Return string key for the given struct in config .ini for this details view's categories
```

<a id="sym-1077901"></a>

## FDetailCategoryImpl::GetCategoryPathConfigKey

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 365 · prototype

```
FString FDetailCategoryImpl::GetCategoryPathConfigKey(const FString & InPath) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077776)

Комментарий исходника

```
Return string key for the given struct in config .ini for this details view
```

<a id="sym-1077902"></a>

## FDetailCategoryImpl::GenerateChildrenForLayouts

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 370 · prototype

```
void FDetailCategoryImpl::GenerateChildrenForLayouts()
```

[Разбор связанной реализации](symbols-1078.md#sym-1077784)

Комментарий исходника

```
Generates children for all layouts.
```

<a id="sym-1077903"></a>

## FDetailCategoryImpl::GenerateChildrenForSingleLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 375 · prototype

```
void FDetailCategoryImpl::GenerateChildrenForSingleLayout(const FDetailLayout & Layout,const TArray<FDetailLayoutCustomization> & Customizations,FDetailNodeList & OutChildren)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077783)

Комментарий исходника

```
Generate children for the single given layout and append them to OutChildren.
```

<a id="sym-1077904"></a>

## FDetailCategoryImpl::GenerateNodesFromCustomizations

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 383 · prototype

```
void FDetailCategoryImpl::GenerateNodesFromCustomizations(const TArray<FDetailLayoutCustomization> & InCustomizationList,FDetailNodeList & OutNodeList)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077782)

Комментарий исходника

```
Generates nodes from a list of customization in a single layout

@param InCustomizationList	The list of customizations to generate nodes from
@param OutNodeList			The generated nodes
```

<a id="sym-1077905"></a>

## FDetailCategoryImpl::IsAdvancedLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 388 · prototype

```
bool FDetailCategoryImpl::IsAdvancedLayout(const FDetailLayoutCustomization & LayoutInfo)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077738)

Комментарий исходника

```
@return Whether or not a customization should appear in the advanced section of the category by default
```

<a id="sym-1077906"></a>

## FDetailCategoryImpl::AddCustomLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 396 · prototype

```
void FDetailCategoryImpl::AddCustomLayout(const FDetailLayoutCustomization & LayoutInfo)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077739)

Комментарий исходника

```
Adds a custom layout to this category

@param LayoutInfo	The custom layout information
@param bForAdvanced	Whether or not the custom layout should appear in the advanced section of the category
```

<a id="sym-1077907"></a>

## FDetailCategoryImpl::AddDefaultLayout

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 404 · prototype

```
void FDetailCategoryImpl::AddDefaultLayout(const FDetailLayoutCustomization & DefaultLayoutInfo,FName InstanceName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077740)

Комментарий исходника

```
Adds a default layout to this category

@param DefaultLayoutInfo		The layout information
@param bForAdvanced			Whether or not the layout should appear in the advanced section of the category
```

<a id="sym-1077908"></a>

## FDetailCategoryImpl::GetLayoutForInstance

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 411 · prototype

```
FDetailLayout & FDetailCategoryImpl::GetLayoutForInstance(FName InstanceName)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077741)

Комментарий исходника

```
Returns the layout for a given object instance name

@param InstanceName the name of the instance to get the layout for
```

<a id="sym-1077909"></a>

## FDetailCategoryImpl::ShouldAdvancedBeExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 416 · prototype

```
bool FDetailCategoryImpl::ShouldAdvancedBeExpanded() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077749)

Комментарий исходника

```
@return True of we should show the advanced button
```

<a id="sym-1077910"></a>

## FDetailCategoryImpl::IsAdvancedDropdownEnabled

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 421 · prototype

```
bool FDetailCategoryImpl::IsAdvancedDropdownEnabled() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077754)

Комментарий исходника

```
@return true if the advaned dropdown button is enabled
```

<a id="sym-1077911"></a>

## FDetailCategoryImpl::ShouldAdvancedBeVisible

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 426 · prototype

```
bool FDetailCategoryImpl::ShouldAdvancedBeVisible() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077755)

Комментарий исходника

```
@return the visibility of the advanced help text drop down (it is visible in a category if there are no simple properties)
```

<a id="sym-1077912"></a>

## FDetailCategoryImpl::IsParentEnabled

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 431 · prototype

```
bool FDetailCategoryImpl::IsParentEnabled() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077790)

Комментарий исходника

```
@return true if the parent that hosts us is enabled
```

<a id="sym-1077913"></a>

## FDetailCategoryImpl::RefreshTreeInternal

Source/Editor/PropertyEditor/Private/DetailCategoryBuilderImpl.h, строка 438 · prototype

```
void FDetailCategoryImpl::RefreshTreeInternal(bool bRefilterCategory)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077759)

Комментарий исходника

```
Does the work of refreshing the tree (this is triggered from RefreshTree)

@param bRefilterCategory True if the category should be refiltered
```

<a id="sym-1077914"></a>

## FDetailCategoryGroupNode::FDetailCategoryGroupNode

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 7 · function

```
FDetailCategoryGroupNode::FDetailCategoryGroupNode(FName InGroupName,TSharedRef<FDetailCategoryImpl> InParentCategory)
```

AST · строки 7–15

```
8 Инициализирует — : ParentCategory(InParentCategory.Get()) , GroupName( InGroupName ) , bShouldBeVisible( false ) , bShowBorder(true) , bHasSplitter(false)
14 Вызывает SetParentNode(InParentCategory)
```

<a id="sym-1077915"></a>

## FDetailCategoryGroupNode::SetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 17 · function

```
void FDetailCategoryGroupNode::SetChildren(const FDetailNodeList & InChildNodes)
```

AST · строки 17–24

```
19 Записывает в ChildNodes значение InChildNodes
20 Перебор — for (TSharedRef<FDetailTreeNode> Child : ChildNodes)
22   Вызывает Child->SetParentNode(AsShared())
```

<a id="sym-1077916"></a>

## FDetailCategoryGroupNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 26 · function

```
TSharedRef<ITableRow> FDetailCategoryGroupNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

AST · строки 26–32

```
28 Возвращает SNew( SDetailCategoryTableRow, AsShared(), OwnerTable ) .DisplayName( FText::FromName(GroupName) ) .InnerCategory( true ) .ShowBorder( bShowBorder )
```

<a id="sym-1077917"></a>

## FDetailCategoryGroupNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 34 · function

```
bool FDetailCategoryGroupNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

AST · строки 34–44

```
36 Операция — OutRow.NameContent() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("PropertyWindow.NormalFont")) .Text(FText::FromName(GroupName)) ]
43 Возвращает true
```

<a id="sym-1077918"></a>

## FDetailCategoryGroupNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 46 · function

```
void FDetailCategoryGroupNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

AST · строки 46–63

```
48 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex )
50   Объявляет — TSharedRef<FDetailTreeNode>& Child = ChildNodes[ChildIndex];
51   Если ( Child->GetVisibility() == ENodeVisibility::Visible )
53     Если ( Child->ShouldShowOnlyChildren() )
55       Вызывает Child->GetChildren( OutChildren, bInIgnoreVisibility )
57     Иначе
59       Вызывает OutChildren.Add( Child )
```

<a id="sym-1077919"></a>

## FDetailCategoryGroupNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.cpp, строка 65 · function

```
void FDetailCategoryGroupNode::FilterNode(const FDetailFilter & InFilter)
```

AST · строки 65–81

```
67 Записывает в bShouldBeVisible значение false
68 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildNodes.Num(); ++ChildIndex )
70   Объявляет — TSharedRef<FDetailTreeNode>& Child = ChildNodes[ChildIndex];
72   Вызывает Child->FilterNode( InFilter )
74   Если ( Child->GetVisibility() == ENodeVisibility::Visible )
76     Записывает в bShouldBeVisible значение true
78     Вызывает ParentCategory.RequestItemExpanded( Child, Child->ShouldBeExpanded() )
```

<a id="sym-1077920"></a>

## FDetailCategoryGroupNode::FDetailCategoryGroupNode

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 16 · prototype

```
FDetailCategoryGroupNode::FDetailCategoryGroupNode(FName InGroupName,TSharedRef<FDetailCategoryImpl> InParentCategory)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077914)

<a id="sym-1077921"></a>

## FDetailCategoryGroupNode::SetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 19 · prototype

```
void FDetailCategoryGroupNode::SetChildren(const FDetailNodeList & InChildNodes)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077915)

<a id="sym-1077922"></a>

## FDetailCategoryGroupNode::SetShowBorder

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 21 · function

```
void FDetailCategoryGroupNode::SetShowBorder(bool bInShowBorder)
```

Выполняет присваивание bShowBorder из bInShowBorder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в bShowBorder значение bInShowBorder
```

<a id="sym-1077923"></a>

## FDetailCategoryGroupNode::GetShowBorder

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 22 · function

```
bool FDetailCategoryGroupNode::GetShowBorder() const
```

AST · строки 22–22

```
22 Возвращает bShowBorder
```

<a id="sym-1077924"></a>

## FDetailCategoryGroupNode::SetHasSplitter

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 24 · function

```
void FDetailCategoryGroupNode::SetHasSplitter(bool bInHasSplitter)
```

Выполняет присваивание bHasSplitter из bInHasSplitter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–24

```
24 Записывает в bHasSplitter значение bInHasSplitter
```

<a id="sym-1077925"></a>

## FDetailCategoryGroupNode::GetHasSplitter

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 25 · function

```
bool FDetailCategoryGroupNode::GetHasSplitter() const
```

AST · строки 25–25

```
25 Возвращает bHasSplitter
```

<a id="sym-1077926"></a>

## FDetailCategoryGroupNode::GetNodeDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 28 · function

```
TSharedPtr<IDetailsView> FDetailCategoryGroupNode::GetNodeDetailsViewSharedPtr() const
```

Возвращает результат ParentCategory.GetNodeDetailsViewSharedPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ParentCategory.GetNodeDetailsViewSharedPtr()
```

<a id="sym-1077927"></a>

## FDetailCategoryGroupNode::GetDetailsViewSharedPtr

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 29 · function

```
TSharedPtr<IDetailsViewPrivate> FDetailCategoryGroupNode::GetDetailsViewSharedPtr() const
```

Возвращает результат ParentCategory.GetDetailsViewSharedPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает ParentCategory.GetDetailsViewSharedPtr()
```

<a id="sym-1077928"></a>

## FDetailCategoryGroupNode::OnItemExpansionChanged

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 30 · function

```
void FDetailCategoryGroupNode::OnItemExpansionChanged(bool bIsExpanded,bool bShouldSaveState)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1077929"></a>

## FDetailCategoryGroupNode::ShouldBeExpanded

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 31 · function

```
bool FDetailCategoryGroupNode::ShouldBeExpanded() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1077930"></a>

## FDetailCategoryGroupNode::GetVisibility

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 32 · function

```
ENodeVisibility FDetailCategoryGroupNode::GetVisibility() const
```

Выбирает возвращаемое выражение по условию bShouldBeVisible. При истинном условии вычисляется ENodeVisibility::Visible, при ложном — ENodeVisibility::HiddenDueToFiltering.

AST · строки 32–32

```
32 Возвращает bShouldBeVisible ? ENodeVisibility::Visible : ENodeVisibility::HiddenDueToFiltering
```

<a id="sym-1077931"></a>

## FDetailCategoryGroupNode::GenerateWidgetForTableView

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 33 · prototype

```
TSharedRef<ITableRow> FDetailCategoryGroupNode::GenerateWidgetForTableView(const TSharedRef<STableViewBase> & OwnerTable,bool bAllowFavoriteSystem)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077916)

<a id="sym-1077932"></a>

## FDetailCategoryGroupNode::GenerateStandaloneWidget

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 34 · prototype

```
bool FDetailCategoryGroupNode::GenerateStandaloneWidget(FDetailWidgetRow & OutRow) const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077917)

<a id="sym-1077933"></a>

## FDetailCategoryGroupNode::GetNodeType

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 36 · function

```
EDetailNodeType FDetailCategoryGroupNode::GetNodeType() const
```

AST · строки 36–36

```
36 Возвращает EDetailNodeType::Category
```

<a id="sym-1077934"></a>

## FDetailCategoryGroupNode::CreatePropertyHandle

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 37 · function

```
TSharedPtr<IPropertyHandle> FDetailCategoryGroupNode::CreatePropertyHandle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 37–37

```
37 Возвращает nullptr
```

<a id="sym-1077935"></a>

## FDetailCategoryGroupNode::GetFilterStrings

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 38 · function

```
void FDetailCategoryGroupNode::GetFilterStrings(TArray<FString> & OutFilterStrings) const
```

AST · строки 38–38

```
38 Вызывает OutFilterStrings.Add(GroupName.ToString())
```

<a id="sym-1077936"></a>

## FDetailCategoryGroupNode::GetChildren

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 40 · prototype

```
void FDetailCategoryGroupNode::GetChildren(FDetailNodeList & OutChildren,const bool & bInIgnoreVisibility)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077918)

<a id="sym-1077937"></a>

## FDetailCategoryGroupNode::FilterNode

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 41 · prototype

```
void FDetailCategoryGroupNode::FilterNode(const FDetailFilter & InFilter)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077919)

<a id="sym-1077938"></a>

## FDetailCategoryGroupNode::Tick

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 42 · function

```
void FDetailCategoryGroupNode::Tick(float DeltaTime)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1077939"></a>

## FDetailCategoryGroupNode::ShouldShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 43 · function

```
bool FDetailCategoryGroupNode::ShouldShowOnlyChildren() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1077940"></a>

## FDetailCategoryGroupNode::GetNodeName

Source/Editor/PropertyEditor/Private/DetailCategoryGroupNode.h, строка 44 · function

```
FName FDetailCategoryGroupNode::GetNodeName() const
```

AST · строки 44–44

```
44 Возвращает GroupName
```

<a id="sym-1077941"></a>

## FDetailCustomBuilderRow::FDetailCustomBuilderRow

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 9 · function

```
FDetailCustomBuilderRow::FDetailCustomBuilderRow(TSharedRef<IDetailCustomNodeBuilder> CustomBuilder)
```

AST · строки 9–12

```
10 Инициализирует — : CustomNodeBuilder( CustomBuilder )
11 Пустое тело функции.
```

<a id="sym-1077942"></a>

## FDetailCustomBuilderRow::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 14 · function

```
TOptional<FResetToDefaultOverride> FDetailCustomBuilderRow::GetCustomResetToDefault() const
```

AST · строки 14–21

```
16 Если (HeaderRow.IsValid())
18   Возвращает HeaderRow->GetCustomResetToDefault()
20 Возвращает TOptional<FResetToDefaultOverride>()
```

<a id="sym-1077943"></a>

## FDetailCustomBuilderRow::Tick

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 23 · function

```
void FDetailCustomBuilderRow::Tick(float DeltaTime)
```

Возвращает результат CustomNodeBuilder->Tick с аргументами  DeltaTime . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает CustomNodeBuilder->Tick( DeltaTime )
```

<a id="sym-1077944"></a>

## FDetailCustomBuilderRow::RequiresTick

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 28 · function

```
bool FDetailCustomBuilderRow::RequiresTick() const
```

Возвращает результат CustomNodeBuilder->RequiresTick без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает CustomNodeBuilder->RequiresTick()
```

<a id="sym-1077945"></a>

## FDetailCustomBuilderRow::HasColumns

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 33 · function

```
bool FDetailCustomBuilderRow::HasColumns() const
```

Возвращает результат HeaderRow->HasColumns без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает HeaderRow->HasColumns()
```

<a id="sym-1077946"></a>

## FDetailCustomBuilderRow::ShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 38 · function

```
bool FDetailCustomBuilderRow::ShowOnlyChildren() const
```

AST · строки 38–41

```
40 Возвращает !HeaderRow->HasAnyContent()
```

<a id="sym-1077947"></a>

## FDetailCustomBuilderRow::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 43 · function

```
void FDetailCustomBuilderRow::OnItemNodeInitialized(TSharedRef<FDetailItemNode> InTreeNode,TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled)
```

AST · строки 43–58

```
45 Записывает в ParentCategory значение InParentCategory
46 Записывает в IsParentEnabled значение InIsParentEnabled
48 Объявляет — const bool bUpdateFilteredNodes = true;
51 Вызывает CustomNodeBuilder->SetOnRebuildChildren(FSimpleDelegate::CreateSP(InTreeNode, &FDetailItemNode::GenerateChildren, bUpdateFilteredNodes))
53 Вызывает CustomNodeBuilder->SetOnToggleExpansion(FOnToggleNodeExpansion::CreateSP(InTreeNode, &FDetailItemNode::SetExpansionState))
55 Записывает в HeaderRow значение MakeShared<FDetailWidgetRow>()
57 Вызывает CustomNodeBuilder->GenerateHeaderRowContent(*HeaderRow)
```

<a id="sym-1077948"></a>

## FDetailCustomBuilderRow::GetCustomBuilderName

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 60 · function

```
FName FDetailCustomBuilderRow::GetCustomBuilderName() const
```

Возвращает результат CustomNodeBuilder->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает CustomNodeBuilder->GetName()
```

<a id="sym-1077949"></a>

## FDetailCustomBuilderRow::GetPropertyHandle

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 65 · function

```
TSharedPtr<IPropertyHandle> FDetailCustomBuilderRow::GetPropertyHandle() const
```

Возвращает результат CustomNodeBuilder->GetPropertyHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает CustomNodeBuilder->GetPropertyHandle()
```

<a id="sym-1077950"></a>

## FDetailCustomBuilderRow::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 70 · function

```
void FDetailCustomBuilderRow::OnGenerateChildren(FDetailNodeList & OutChildren)
```

AST · строки 70–84

```
72 Записывает в ChildrenBuilder значение MakeShared<FCustomChildrenBuilder>(ParentCategory.Pin().ToSharedRef())
74 Вызывает CustomNodeBuilder->GenerateChildContent( *ChildrenBuilder )
76 Объявляет — const TArray< FDetailLayoutCustomization >& ChildRows = ChildrenBuilder->GetChildCustomizations();
78 Цикл — for( int32 ChildIndex = 0; ChildIndex < ChildRows.Num(); ++ChildIndex )
80   Объявляет — TSharedRef<FDetailItemNode> ChildNodeItem = MakeShareable( new FDetailItemNode( ChildRows[ChildIndex], ParentCategory.Pin().ToSharedRef(), IsParentEnabled ) );
81   Вызывает ChildNodeItem->Initialize()
82   Вызывает OutChildren.Add( ChildNodeItem )
```

<a id="sym-1077951"></a>

## FDetailCustomBuilderRow::IsInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 86 · function

```
bool FDetailCustomBuilderRow::IsInitiallyCollapsed() const
```

Возвращает результат CustomNodeBuilder->InitiallyCollapsed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает CustomNodeBuilder->InitiallyCollapsed()
```

<a id="sym-1077952"></a>

## FDetailCustomBuilderRow::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 91 · function

```
TSharedPtr<FDetailWidgetRow> FDetailCustomBuilderRow::GetWidgetRow() const
```

AST · строки 91–94

```
93 Возвращает HeaderRow
```

<a id="sym-1077953"></a>

## FDetailCustomBuilderRow::AreChildCustomizationsHidden

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.cpp, строка 96 · function

```
bool FDetailCustomBuilderRow::AreChildCustomizationsHidden() const
```

AST · строки 96–110

```
98 Если (ChildrenBuilder && ChildrenBuilder->GetChildCustomizations().Num() > 0)
100   Перебор — for (const FDetailLayoutCustomization& ChildCustomizations : ChildrenBuilder->GetChildCustomizations())
102     Если (!ChildCustomizations.IsHidden())
104       Возвращает false
107   Возвращает true
109 Возвращает false
```

<a id="sym-1077954"></a>

## FDetailCustomBuilderRow::FDetailCustomBuilderRow

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 19 · prototype

```
FDetailCustomBuilderRow::FDetailCustomBuilderRow(TSharedRef<IDetailCustomNodeBuilder> CustomBuilder)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077941)

<a id="sym-1077955"></a>

## FDetailCustomBuilderRow::~FDetailCustomBuilderRow

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 20 · prototype

```
FDetailCustomBuilderRow::~FDetailCustomBuilderRow()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1077956"></a>

## FDetailCustomBuilderRow::GetRowName

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 23 · function

```
FName FDetailCustomBuilderRow::GetRowName() const
```

Возвращает результат GetCustomBuilderName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetCustomBuilderName()
```

<a id="sym-1077957"></a>

## FDetailCustomBuilderRow::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 24 · prototype

```
TOptional<FResetToDefaultOverride> FDetailCustomBuilderRow::GetCustomResetToDefault() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077942)

<a id="sym-1077958"></a>

## FDetailCustomBuilderRow::Tick

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 26 · prototype

```
void FDetailCustomBuilderRow::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077943)

<a id="sym-1077959"></a>

## FDetailCustomBuilderRow::RequiresTick

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 27 · prototype

```
bool FDetailCustomBuilderRow::RequiresTick() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077944)

<a id="sym-1077960"></a>

## FDetailCustomBuilderRow::HasColumns

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 28 · prototype

```
bool FDetailCustomBuilderRow::HasColumns() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077945)

<a id="sym-1077961"></a>

## FDetailCustomBuilderRow::ShowOnlyChildren

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 29 · prototype

```
bool FDetailCustomBuilderRow::ShowOnlyChildren() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077946)

<a id="sym-1077962"></a>

## FDetailCustomBuilderRow::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 30 · prototype

```
void FDetailCustomBuilderRow::OnItemNodeInitialized(TSharedRef<FDetailItemNode> InTreeNode,TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077947)

<a id="sym-1077963"></a>

## FDetailCustomBuilderRow::GetCustomBuilder

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 31 · function

```
TSharedRef<IDetailCustomNodeBuilder> FDetailCustomBuilderRow::GetCustomBuilder() const
```

AST · строки 31–31

```
31 Возвращает CustomNodeBuilder
```

<a id="sym-1077964"></a>

## FDetailCustomBuilderRow::GetCustomBuilderName

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 32 · prototype

```
FName FDetailCustomBuilderRow::GetCustomBuilderName() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077948)

<a id="sym-1077965"></a>

## FDetailCustomBuilderRow::GetPropertyHandle

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 33 · prototype

```
TSharedPtr<IPropertyHandle> FDetailCustomBuilderRow::GetPropertyHandle() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077949)

<a id="sym-1077966"></a>

## FDetailCustomBuilderRow::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 34 · prototype

```
void FDetailCustomBuilderRow::OnGenerateChildren(FDetailNodeList & OutChildren)
```

[Разбор связанной реализации](symbols-1078.md#sym-1077950)

<a id="sym-1077967"></a>

## FDetailCustomBuilderRow::IsInitiallyCollapsed

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 35 · prototype

```
bool FDetailCustomBuilderRow::IsInitiallyCollapsed() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077951)

<a id="sym-1077968"></a>

## FDetailCustomBuilderRow::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 36 · prototype

```
TSharedPtr<FDetailWidgetRow> FDetailCustomBuilderRow::GetWidgetRow() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077952)

<a id="sym-1077969"></a>

## FDetailCustomBuilderRow::AreChildCustomizationsHidden

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 37 · prototype

```
bool FDetailCustomBuilderRow::AreChildCustomizationsHidden() const
```

[Разбор связанной реализации](symbols-1078.md#sym-1077953)

<a id="sym-1077970"></a>

## FDetailCustomBuilderRow::SetOriginalPath

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 38 · function

```
void FDetailCustomBuilderRow::SetOriginalPath(FStringView Path)
```

Выполняет присваивание OriginalPath из Path. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в OriginalPath значение Path
```

<a id="sym-1077971"></a>

## FDetailCustomBuilderRow::GetOriginalPath

Source/Editor/PropertyEditor/Private/DetailCustomBuilderRow.h, строка 39 · function

```
const FString & FDetailCustomBuilderRow::GetOriginalPath() const
```

Границы Ctags · строки 39–39

```
39 Возвращает OriginalPath
```

<a id="sym-1077972"></a>

## FDetailFilter::FDetailFilter

Source/Editor/PropertyEditor/Private/DetailFilter.h, строка 11 · function

```
FDetailFilter::FDetailFilter()
```

AST · строки 11–21

```
11 Инициализирует — : bShowOnlyModified(false) , bShowAllAdvanced(false) , bShowAllChildrenIfCategoryMatches(true) , bShowOnlyKeyable(false) , bShowOnlyAnimated(false) , bShowFavoritesCategory(false) , bShowOnlyAllowed(false) , bShowLooseProperties(false) , bShowHeaders(true)
21 Пустое тело функции.
```

<a id="sym-1077973"></a>

## FDetailFilter::IsEmptyFilter

Source/Editor/PropertyEditor/Private/DetailFilter.h, строка 23 · function

```
bool FDetailFilter::IsEmptyFilter() const
```

AST · строки 23–36

```
25 Возвращает FilterStrings.Num() == 0 && VisibleSections.Num() == 0 && VisibleCategories.Num() == 0 && bShowOnlyModified == false && bShowAllAdvanced == false && bShowOnlyAllowed == false && bShowAllChildrenIfCategoryMatches == false && bShowOnlyKeyable == false && bShowOnlyAnimated == false && bShowLooseProperties == false && bShowHeaders == true
```

<a id="sym-1077974"></a>

## FDetailFilter::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/PropertyEditor/Private/DetailFilter.h, строка 66 · prototype

```
FDetailFilter::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldForceHideProperty,const TSharedRef<class IPropertyHandle> &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldForceHideProperty,const TSharedRef<class IPropertyHandle> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1077975"></a>

## FDetailGroup::FDetailGroup

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 11 · function

```
FDetailGroup::FDetailGroup(const FName InGroupName,TSharedRef<FDetailCategoryImpl> InParentCategory,const FText & InLocalizedDisplayName,const bool bInStartExpanded)
```

AST · строки 11–21

```
12 Инициализирует — : ParentCategory( InParentCategory ) , LocalizedDisplayName( InLocalizedDisplayName ) , GroupName( InGroupName ) , bStartExpanded( bInStartExpanded ) , bResetEnabled( false ) , DisplayMode( EDetailGroupDisplayMode::Group ) , PasteFromTextDelegate(MakeShared<FOnPasteFromText>()) , CopyToTextDelegate(MakeShared<FOnCopyToText>())
20 Пустое тело функции.
```

<a id="sym-1077976"></a>

## FDetailGroup::HeaderRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 23 · function

```
FDetailWidgetRow & FDetailGroup::HeaderRow()
```

Границы Ctags · строки 23–29

```
25 Записывает в HeaderCustomization значение MakeShareable( new FDetailLayoutCustomization )
26 Записывает в HeaderCustomization->WidgetDecl значение MakeShareable( new FDetailWidgetRow )
28 Возвращает *HeaderCustomization->WidgetDecl
```

<a id="sym-1077977"></a>

## FDetailGroup::HeaderProperty

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 31 · function

```
IDetailPropertyRow & FDetailGroup::HeaderProperty(TSharedRef<IPropertyHandle> PropertyHandle)
```

Границы Ctags · строки 31–41

```
33 Вызывает check( PropertyHandle->IsValidHandle() )
35 Вызывает PropertyHandle->MarkHiddenByCustomization()
37 Записывает в HeaderCustomization значение MakeShareable( new FDetailLayoutCustomization )
38 Записывает в HeaderCustomization->PropertyRow значение MakeShareable( new FDetailPropertyRow( StaticCastSharedRef<FPropertyHandleBase>( PropertyHandle )->GetPropertyNode(), ParentCategory.Pin().ToSharedRef() ) )
40 Возвращает *HeaderCustomization->PropertyRow
```

<a id="sym-1077978"></a>

## FDetailGroup::AddWidgetRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 43 · function

```
FDetailWidgetRow & FDetailGroup::AddWidgetRow()
```

Границы Ctags · строки 43–51

```
45 Объявляет — FDetailLayoutCustomization NewCustomization;
46 Записывает в NewCustomization.WidgetDecl значение MakeShareable( new FDetailWidgetRow )
48 Вызывает GroupChildren.Add( NewCustomization )
50 Возвращает *NewCustomization.WidgetDecl
```

<a id="sym-1077979"></a>

## FDetailGroup::AddPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 53 · function

```
IDetailPropertyRow & FDetailGroup::AddPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle)
```

Границы Ctags · строки 53–65

```
55 Вызывает check( PropertyHandle->IsValidHandle() )
57 Вызывает PropertyHandle->MarkHiddenByCustomization()
59 Объявляет — FDetailLayoutCustomization NewCustomization;
60 Записывает в NewCustomization.PropertyRow значение MakeShareable( new FDetailPropertyRow( StaticCastSharedRef<FPropertyHandleBase>( PropertyHandle )->GetPropertyNode(), ParentCategory.Pin().ToSharedRef() ) )
62 Вызывает GroupChildren.Add( NewCustomization )
64 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077980"></a>

## FDetailGroup::AddExternalStructureProperty

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 67 · function

```
IDetailPropertyRow & FDetailGroup::AddExternalStructureProperty(TSharedPtr<IStructureDataProvider> StructDataProvider,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

Границы Ctags · строки 67–78

```
69 Объявляет — FDetailLayoutCustomization NewCustomization;
70 Записывает в NewCustomization.bCustom значение true
71 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
73 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(StructDataProvider, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params)
75 Вызывает GroupChildren.Add( NewCustomization )
77 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077981"></a>

## FDetailGroup::AddExternalObjectProperty

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 80 · function

```
IDetailPropertyRow & FDetailGroup::AddExternalObjectProperty(const TArray<UObject * > & Objects,FName PropertyName,EPropertyLocation::Type Location,const FAddPropertyParams & Params)
```

Границы Ctags · строки 80–91

```
82 Объявляет — FDetailLayoutCustomization NewCustomization;
83 Записывает в NewCustomization.bCustom значение true
84 Записывает в NewCustomization.bAdvanced значение Location == EPropertyLocation::Advanced
86 Вызывает FDetailPropertyRow::MakeExternalPropertyRowCustomization(Objects, PropertyName, ParentCategory.Pin().ToSharedRef(), NewCustomization, Params)
88 Вызывает GroupChildren.Add( NewCustomization )
90 Возвращает *NewCustomization.PropertyRow
```

<a id="sym-1077982"></a>

## FDetailGroup::FindPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 93 · function

```
TSharedPtr<IDetailPropertyRow> FDetailGroup::FindPropertyRow(TSharedRef<IPropertyHandle> PropertyHandle) const
```

AST · строки 93–104

```
95 Перебор — for (const FDetailLayoutCustomization& Customization : GroupChildren)
97   Если (Customization.PropertyRow.IsValid() && Customization.PropertyRow->GetPropertyHandle() == PropertyHandle)
99     Возвращает Customization.PropertyRow
103 Возвращает nullptr
```

<a id="sym-1077983"></a>

## FDetailGroup::AddGroup

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 106 · function

```
IDetailGroup & FDetailGroup::AddGroup(FName NewGroupName,const FText & InLocalizedDisplayName,bool bInStartExpanded)
```

Границы Ctags · строки 106–114

```
108 Объявляет — FDetailLayoutCustomization NewCustomization;
109 Записывает в NewCustomization.DetailGroup значение MakeShareable(new FDetailGroup(NewGroupName, ParentCategory.Pin().ToSharedRef(), InLocalizedDisplayName, bStartExpanded))
111 Вызывает GroupChildren.Add(NewCustomization)
113 Возвращает *NewCustomization.DetailGroup
```

<a id="sym-1077984"></a>

## FDetailGroup::GetToolTip

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 116 · function

```
const TOptional<FText> & FDetailGroup::GetToolTip() const
```

Границы Ctags · строки 116–119

```
118 Возвращает LocalizedToolTip
```

<a id="sym-1077985"></a>

## FDetailGroup::SetToolTip

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 121 · function

```
void FDetailGroup::SetToolTip(const FText & ToolTip)
```

Выполняет присваивание LocalizedToolTip из ToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в LocalizedToolTip значение ToolTip
```

<a id="sym-1077986"></a>

## FDetailGroup::ToggleExpansion

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 126 · function

```
void FDetailGroup::ToggleExpansion(bool bExpand)
```

AST · строки 126–132

```
128 Если ( ParentCategory.IsValid() && OwnerTreeNode.IsValid() )
130   Вызывает ParentCategory.Pin()->RequestItemExpanded( OwnerTreeNode.Pin().ToSharedRef(), bExpand )
```

<a id="sym-1077987"></a>

## FDetailGroup::GetExpansionState

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 134 · function

```
bool FDetailGroup::GetExpansionState() const
```

AST · строки 134–141

```
136 Если (ParentCategory.IsValid() && OwnerTreeNode.IsValid())
138   Возвращает ParentCategory.Pin()->GetSavedExpansionState(*OwnerTreeNode.Pin().Get())
140 Возвращает false
```

<a id="sym-1077988"></a>

## FDetailGroup::GetCustomResetToDefault

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 143 · function

```
TOptional<FResetToDefaultOverride> FDetailGroup::GetCustomResetToDefault() const
```

AST · строки 143–150

```
145 Если (HeaderCustomization.IsValid())
147   Возвращает HeaderCustomization->PropertyRow->GetCustomResetToDefault()
149 Возвращает TOptional<FResetToDefaultOverride>()
```

<a id="sym-1077989"></a>

## FDetailGroup::SetDisplayMode

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 152 · function

```
void FDetailGroup::SetDisplayMode(EDetailGroupDisplayMode Mode)
```

Выполняет присваивание DisplayMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в DisplayMode значение Mode
```

<a id="sym-1077990"></a>

## FDetailGroup::GetHeaderPropertyRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 157 · function

```
TSharedPtr<FDetailPropertyRow> FDetailGroup::GetHeaderPropertyRow() const
```

AST · строки 157–160

```
159 Возвращает HeaderCustomization.IsValid() ? HeaderCustomization->PropertyRow : nullptr
```

<a id="sym-1077991"></a>

## FDetailGroup::GetHeaderPropertyNode

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 162 · function

```
TSharedPtr<FPropertyNode> FDetailGroup::GetHeaderPropertyNode() const
```

AST · строки 162–165

```
164 Возвращает HeaderCustomization.IsValid() ? HeaderCustomization->GetPropertyNode() : nullptr
```

<a id="sym-1077992"></a>

## FDetailGroup::HasColumns

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 167 · function

```
bool FDetailGroup::HasColumns() const
```

AST · строки 167–179

```
169 Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasPropertyNode() && HeaderCustomization->PropertyRow->HasColumns() )
171   Возвращает HeaderCustomization->PropertyRow->HasColumns()
173 Иначе
173   Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasCustomWidget() )
175     Возвращает HeaderCustomization->WidgetDecl->HasColumns()
178 Возвращает true
```

<a id="sym-1077993"></a>

## FDetailGroup::RequiresTick

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 181 · function

```
bool FDetailGroup::RequiresTick() const
```

AST · строки 181–194

```
183 Объявляет — bool bRequiresTick = false;
184 Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasPropertyNode() )
186   Записывает в bRequiresTick значение HeaderCustomization->PropertyRow->RequiresTick()
188 Иначе
188   Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasCustomWidget() )
190     Записывает в bRequiresTick значение HeaderCustomization->WidgetDecl->VisibilityAttr.IsBound()
193 Возвращает bRequiresTick
```

<a id="sym-1077994"></a>

## FDetailGroup::GetGroupVisibility

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 196 · function

```
EVisibility FDetailGroup::GetGroupVisibility() const
```

AST · строки 196–209

```
198 Объявляет — EVisibility Visibility = EVisibility::Visible;
199 Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasPropertyNode() )
201   Записывает в Visibility значение HeaderCustomization->PropertyRow->GetPropertyVisibility()
203 Иначе
203   Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasCustomWidget() )
205     Записывает в Visibility значение HeaderCustomization->WidgetDecl->VisibilityAttr.Get()
208 Возвращает Visibility
```

<a id="sym-1077995"></a>

## FDetailGroup::GetWidgetRow

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 211 · function

```
FDetailWidgetRow FDetailGroup::GetWidgetRow()
```

AST · строки 211–234

```
213 Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasPropertyNode() )
215   Возвращает HeaderCustomization->PropertyRow->GetWidgetRow()
217 Иначе
217   Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasCustomWidget() )
219     Возвращает *HeaderCustomization->WidgetDecl
221   Иначе
223     Объявляет — FDetailWidgetRow Row;
225     Операция — Row.NameContent() [ MakeNameWidget() ]
230     Вызывает Row.OverrideResetToDefault(FResetToDefaultOverride::Create(TAttribute<bool>(this, &FDetailGroup::IsResetVisible), FSimpleDelegate::CreateSP(this, &FDetailGroup::OnResetClicked)))
232     Возвращает Row
```

<a id="sym-1077996"></a>

## FDetailGroup::OnItemNodeInitialized

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 236 · function

```
void FDetailGroup::OnItemNodeInitialized(TSharedRef<FDetailItemNode> InTreeNode,TSharedRef<FDetailCategoryImpl> InParentCategory,const TAttribute<bool> & InIsParentEnabled)
```

AST · строки 236–246

```
238 Записывает в OwnerTreeNode значение InTreeNode
239 Записывает в ParentCategory значение InParentCategory
240 Записывает в IsParentEnabled значение InIsParentEnabled
242 Если ( HeaderCustomization.IsValid() && HeaderCustomization->HasPropertyNode() )
244   Вызывает HeaderCustomization->PropertyRow->OnItemNodeInitialized( InParentCategory, InIsParentEnabled, AsShared() )
```

<a id="sym-1077997"></a>

## FDetailGroup::OnGenerateChildren

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 248 · function

```
void FDetailGroup::OnGenerateChildren(FDetailNodeList & OutChildren)
```

AST · строки 248–256

```
250 Цикл — for( int32 ChildIndex = 0; ChildIndex < GroupChildren.Num(); ++ChildIndex )
252   Объявляет — TSharedRef<FDetailItemNode> NewNode = MakeShareable( new FDetailItemNode( GroupChildren[ChildIndex], ParentCategory.Pin().ToSharedRef(), IsParentEnabled, AsShared()) );
253   Вызывает NewNode->Initialize()
254   Вызывает OutChildren.Add( NewNode )
```

<a id="sym-1077998"></a>

## FDetailGroup::OnNameClicked

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 258 · function

```
FReply FDetailGroup::OnNameClicked()
```

AST · строки 258–263

```
260 Вызывает OwnerTreeNode.Pin()->ToggleExpansion()
262 Возвращает FReply::Handled()
```

<a id="sym-1077999"></a>

## FDetailGroup::MakeNameWidget

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 265 · function

```
TSharedRef<SWidget> FDetailGroup::MakeNameWidget()
```

AST · строки 265–286

```
267 Объявляет — TSharedRef<STextBlock> TextBlock = SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LocalizedDisplayName);
271 Если (LocalizedToolTip.IsSet() && !LocalizedToolTip->IsEmpty())
273   Вызывает TextBlock->SetToolTipText(LocalizedToolTip.GetValue())
276 Возвращает SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .ContentPadding(FMargin(0,2,0,2)) .OnClicked( this, &FDetailGroup::OnNameClicked ) .ForegroundColor( FSlateColor::UseForeground() ) .Content() [ TextBlock ]
```

<a id="sym-1078000"></a>

## FDetailGroup::OnResetClicked

Source/Editor/PropertyEditor/Private/DetailGroup.cpp, строка 288 · function

```
void FDetailGroup::OnResetClicked()
```

AST · строки 288–304

```
290 Если (bResetEnabled)
292   Объявляет — TArray<TSharedPtr<IPropertyHandle>> PropertyHandles;
294   Если (GetAllChildrenPropertyHandles(PropertyHandles))
296     Перебор — for (TSharedPtr<IPropertyHandle> PropertyHandle : PropertyHandles)
298       Вызывает PropertyHandle->ResetToDefault()
301     Вызывает OnDetailGroupReset.Broadcast()
```

