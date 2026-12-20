# Записи 839001–840000

[По модулям](README.md) · [Предыдущий том](symbols-0839.md) · [Следующий том](symbols-0841.md)

<a id="sym-839001"></a>

## SAvaBroadcastChannel::GetChannelNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 598 · function

```
FText SAvaBroadcastChannel::GetChannelNameText() const
```

Возвращает результат FText::FromName с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает FText::FromName(ChannelName)
```

<a id="sym-839002"></a>

## SAvaBroadcastChannel::OnVerifyChannelNameTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 603 · function

```
bool SAvaBroadcastChannel::OnVerifyChannelNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 603–606

```
605 Возвращает UAvaBroadcast::Get().CanRenameChannel(ChannelName, FName(InText.ToString()), OutErrorMessage)
```

<a id="sym-839003"></a>

## SAvaBroadcastChannel::OnChannelNameTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 608 · function

```
void SAvaBroadcastChannel::OnChannelNameTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 608–624

```
610 Объявляет — const FName NewChannelName(InText.ToString());
612 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameChannel", "Rename Channel"));
613 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
614 Вызывает Broadcast.Modify()
616 Если (Broadcast.RenameChannel(ChannelName, NewChannelName))
618   Записывает в ChannelName значение NewChannelName
620 Иначе
622   Вызывает Transaction.Cancel()
```

<a id="sym-839004"></a>

## SAvaBroadcastChannel::OnChannelStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 626 · function

```
FReply SAvaBroadcastChannel::OnChannelStatusButtonClicked()
```

AST · строки 626–634

```
628 Если (ChannelStatusOptions.IsValid() && !ChannelStatusOptions->IsOpen())
630   Вызывает ChannelStatusOptions->SetIsOpen(true)
631   Возвращает FReply::Handled()
633 Возвращает FReply::Unhandled()
```

<a id="sym-839005"></a>

## SAvaBroadcastChannel::OnChannelPinButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 636 · function

```
FReply SAvaBroadcastChannel::OnChannelPinButtonClicked()
```

AST · строки 636–655

```
638 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleChannelPin", "Toggle Channel Pin"));
640 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
641 Вызывает Broadcast.Modify()
642 Если (!Broadcast.IsChannelPinned(ChannelName))
644   Вызывает Broadcast.PinChannel(ChannelName, Broadcast.GetCurrentProfileName())
646 Иначе
648   Вызывает Broadcast.UnpinChannel(ChannelName)
650 Вызывает Broadcast.RebuildProfiles()
651 Вызывает Broadcast.QueueNotifyChange(EAvaBroadcastChange::ChannelGrid)
652 Вызывает Broadcast.GetOnChannelsListChanged().Broadcast(Broadcast.GetCurrentProfile())
654 Возвращает FReply::Handled()
```

<a id="sym-839006"></a>

## SAvaBroadcastChannel::OnChannelTypeToggleButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 657 · function

```
FReply SAvaBroadcastChannel::OnChannelTypeToggleButtonClicked()
```

AST · строки 657–671

```
659 Объявляет — FScopedTransaction Transaction(LOCTEXT("ToggleChannelType", "Toggle Channel Type"));
661 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
662 Вызывает Broadcast.Modify()
664 Объявляет — const EAvaBroadcastChannelType NewChannelType = (Broadcast.GetChannelType(ChannelName) == EAvaBroadcastChannelType::Preview) ? EAvaBroadcastChannelType::Program : EAvaBroadcastChannelType::Preview;
666 Вызывает Broadcast.SetChannelType(ChannelName, NewChannelType)
667 Вызывает Broadcast.QueueNotifyChange(EAvaBroadcastChange::ChannelType)
668 Вызывает Broadcast.GetOnChannelsListChanged().Broadcast(Broadcast.GetCurrentProfile())
670 Возвращает FReply::Handled()
```

<a id="sym-839007"></a>

## SAvaBroadcastChannel::OnChannelMaximizeButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 673 · function

```
FReply SAvaBroadcastChannel::OnChannelMaximizeButtonClicked()
```

AST · строки 673–681

```
675 Если (OnMaximizeClicked.IsBound())
677   Вызывает OnMaximizeClicked.Execute(SharedThis(this))
678   Возвращает FReply::Handled()
680 Возвращает FReply::Unhandled()
```

<a id="sym-839008"></a>

## SAvaBroadcastChannel::OnChannelRemoveButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 683 · function

```
FReply SAvaBroadcastChannel::OnChannelRemoveButtonClicked()
```

AST · строки 683–697

```
685 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveChannel", "Remove Channel"));
687 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
688 Вызывает Broadcast.Modify()
690 Если (Broadcast.GetCurrentProfile().RemoveChannel(ChannelName))
692   Возвращает FReply::Handled()
695 Вызывает Transaction.Cancel()
696 Возвращает FReply::Unhandled()
```

<a id="sym-839009"></a>

## SAvaBroadcastChannel::OnChannelStatusSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 699 · function

```
void SAvaBroadcastChannel::OnChannelStatusSelected(EAvaBroadcastChannelState State)
```

AST · строки 699–714

```
701 Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(ChannelName);
702 Если (Channel.IsValidChannel())
704   Выбор ветви — switch (State)
706     Ветка EAvaBroadcastChannelState::Idle
707       Вызывает Channel.StopChannelBroadcast()
708       Выходит из ближайшего цикла или switch — break;
709     Ветка EAvaBroadcastChannelState::Live
710       Вызывает Channel.StartChannelBroadcast()
711       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-839010"></a>

## SAvaBroadcastChannel::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 716 · function

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelStatusBrush() const
```

AST · строки 716–719

```
718 Возвращает ChannelStatusBrush
```

<a id="sym-839011"></a>

## SAvaBroadcastChannel::GetChannelPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 721 · function

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelPreviewBrush() const
```

Возвращает результат ChannelPreviewBrush.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает ChannelPreviewBrush.Get()
```

<a id="sym-839012"></a>

## SAvaBroadcastChannel::GetChannelPinBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 726 · function

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelPinBrush() const
```

AST · строки 726–730

```
728 Возвращает UAvaBroadcast::Get().IsChannelPinned(ChannelName) ? FAppStyle::Get().GetBrush("Icons.Pinned") : FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-839013"></a>

## SAvaBroadcastChannel::GetChannelMaximizeRestoreBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 732 · function

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelMaximizeRestoreBrush() const
```

AST · строки 732–740

```
734 Объявляет — FName BrushName = TEXT("EditorViewport.Front");
735 Если (CanMaximize.IsBound() && !CanMaximize.Get())
737   Записывает в BrushName значение TEXT("LevelEditor.Tabs.Viewports")
739 Возвращает FAppStyle::Get().GetBrush(BrushName)
```

<a id="sym-839014"></a>

## SAvaBroadcastChannel::GetChannelTypeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 742 · function

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelTypeBrush() const
```

AST · строки 742–747

```
744 Возвращает UAvaBroadcast::Get().GetChannelType(ChannelName) == EAvaBroadcastChannelType::Preview ? FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.ChannelTypePreview") : FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.ChannelTypeProgram")
```

<a id="sym-839015"></a>

## SAvaBroadcastChannel::GetMediaOutputEmptyTextVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 749 · function

```
EVisibility SAvaBroadcastChannel::GetMediaOutputEmptyTextVisibility() const
```

AST · строки 749–754

```
751 Возвращает OutputTileItems.IsEmpty() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-839016"></a>

## SAvaBroadcastChannel::GetChannelPreviewVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 756 · function

```
EVisibility SAvaBroadcastChannel::GetChannelPreviewVisibility() const
```

AST · строки 756–761

```
758 Возвращает UAvaBroadcast::Get().CanShowPreview() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-839017"></a>

## SAvaBroadcastChannel::GetChannelDragVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 763 · function

```
EVisibility SAvaBroadcastChannel::GetChannelDragVisibility() const
```

AST · строки 763–766

```
765 Возвращает DragVisibility
```

<a id="sym-839018"></a>

## SAvaBroadcastChannel::ShouldInvertAlpha

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 768 · function

```
bool SAvaBroadcastChannel::ShouldInvertAlpha() const
```

AST · строки 768–771

```
770 Возвращает bShouldInvertAlpha
```

<a id="sym-839019"></a>

## SAvaBroadcastChannel::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 773 · function

```
bool SAvaBroadcastChannel::IsReadOnly() const
```

Результат определяет оператор == для левого операнда ChannelState и правого операнда EAvaBroadcastChannelState::Live.

AST · строки 773–776

```
775 Возвращает ChannelState == EAvaBroadcastChannelState::Live
```

<a id="sym-839020"></a>

## SAvaBroadcastChannel::CanEditChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 778 · function

```
bool SAvaBroadcastChannel::CanEditChanges() const
```

AST · строки 778–781

```
780 Возвращает !IsReadOnly()
```

<a id="sym-839021"></a>

## SAvaBroadcastChannel::GetChannelMaximizeRestoreTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 783 · function

```
FText SAvaBroadcastChannel::GetChannelMaximizeRestoreTooltipText() const
```

AST · строки 783–791

```
785 Объявляет — FText TooltipText = LOCTEXT("ChannelMaximizeToolTip", "Maximize this channel in the view. All other channels will be hidden.");
786 Если (CanMaximize.IsBound() && !CanMaximize.Get())
788   Записывает в TooltipText значение LOCTEXT("ChannelRestoreToolTip", "Restore this channel in the view. All other channels will be visible.")
790 Возвращает TooltipText
```

<a id="sym-839022"></a>

## SAvaBroadcastChannel::CreateQualitySettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 793 · function

```
void SAvaBroadcastChannel::CreateQualitySettingsDetails()
```

AST · строки 793–804

```
795 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
797 Объявляет — FDetailsViewArgs DetailsViewArgs;
798 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
799 Записывает в DetailsViewArgs.bAllowSearch значение false
800 Записывает в DetailsViewArgs.bShowOptions значение false
802 Записывает в QualitySettingsDetails значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, FStructureDetailsViewArgs(), QualitySettingsStruct)
803 Вызывает QualitySettingsDetails->GetOnFinishedChangingPropertiesDelegate().AddSP(this, &SAvaBroadcastChannel::OnChannelQualitySettingsChanged)
```

<a id="sym-839023"></a>

## SAvaBroadcastChannel::OnChannelQualitySettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 806 · function

```
void SAvaBroadcastChannel::OnChannelQualitySettingsChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 806–813

```
808 Если (QualitySettingsStruct.IsValid())
810   Объявляет — const FAvaBroadcastOutputChannel& Channel = *reinterpret_cast<const FAvaBroadcastOutputChannel*>(QualitySettingsStruct->GetStructMemory());
811   Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().Broadcast(Channel, EAvaBroadcastChannelChange::Settings)
```

<a id="sym-839024"></a>

## SAvaBroadcastChannel::GetQualitySettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 815 · function

```
TSharedRef<SWidget> SAvaBroadcastChannel::GetQualitySettingsDetails()
```

AST · строки 815–830

```
818 Вызывает CreateQualitySettingsDetails()
820 Возвращает SNew(SBox) .MaxDesiredHeight(500.f) .MinDesiredWidth(120.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ QualitySettingsDetails->GetWidget().ToSharedRef() ] ]
```

<a id="sym-839025"></a>

## DECLARE_DELEGATE_RetVal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 35 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FAvaBroadcastCanMaximizeChannel)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAvaBroadcastCanMaximizeChannel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-839026"></a>

## DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FAvaBroadcastOnChannelMaximizeClicked,const TSharedRef<SAvaBroadcastChannel> &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FAvaBroadcastOnChannelMaximizeClicked,const TSharedRef<SAvaBroadcastChannel> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-839027"></a>

## SAvaBroadcastChannel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 41 · function

```
SAvaBroadcastChannel::SLATE_BEGIN_ARGS(SAvaBroadcastChannel)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-839028"></a>

## SAvaBroadcastChannel::SLATE_ARGUMENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 42 · prototype

```
SAvaBroadcastChannel::SLATE_ARGUMENT(FName,ChannelName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-839029"></a>

## SAvaBroadcastChannel::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 51 · prototype

```
void SAvaBroadcastChannel::RegisterCommands()
```

[Разбор связанной реализации](symbols-0839.md#sym-838981)

<a id="sym-839030"></a>

## SAvaBroadcastChannel::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 52 · function

```
FName SAvaBroadcastChannel::GetChannelName() const
```

AST · строки 52–52

```
52 Возвращает ChannelName
```

<a id="sym-839031"></a>

## SAvaBroadcastChannel::SetPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 54 · prototype

```
void SAvaBroadcastChannel::SetPosition(int32 InColumnIndex,int32 InRowIndex)
```

[Разбор связанной реализации](symbols-0839.md#sym-838982)

<a id="sym-839032"></a>

## SAvaBroadcastChannel::GetRowIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 55 · function

```
int32 SAvaBroadcastChannel::GetRowIndex() const
```

AST · строки 55–55

```
55 Возвращает RowIndex
```

<a id="sym-839033"></a>

## SAvaBroadcastChannel::GetColumnIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 56 · function

```
int32 SAvaBroadcastChannel::GetColumnIndex() const
```

AST · строки 56–56

```
56 Возвращает ColumnIndex
```

<a id="sym-839034"></a>

## SAvaBroadcastChannel::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 58 · prototype

```
void SAvaBroadcastChannel::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0839.md#sym-838983)

<a id="sym-839035"></a>

## SAvaBroadcastChannel::OnChannelBroadcastStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 60 · prototype

```
void SAvaBroadcastChannel::OnChannelBroadcastStateChanged(const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0839.md#sym-838984)

<a id="sym-839036"></a>

## SAvaBroadcastChannel::OnChannelRenderTargetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 61 · prototype

```
void SAvaBroadcastChannel::OnChannelRenderTargetChanged(const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0839.md#sym-838985)

<a id="sym-839037"></a>

## SAvaBroadcastChannel::OnChannelMediaOutputsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 62 · prototype

```
void SAvaBroadcastChannel::OnChannelMediaOutputsChanged(const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0839.md#sym-838986)

<a id="sym-839038"></a>

## SAvaBroadcastChannel::OnOutputTileSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 64 · prototype

```
void SAvaBroadcastChannel::OnOutputTileSelectionChanged(const TSharedPtr<FAvaBroadcastOutputTileItem> & InMediaOutputItem)
```

[Разбор связанной реализации](symbols-0839.md#sym-838987)

<a id="sym-839039"></a>

## SAvaBroadcastChannel::DeleteSelectedOutputTiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 66 · prototype

```
void SAvaBroadcastChannel::DeleteSelectedOutputTiles()
```

[Разбор связанной реализации](symbols-0839.md#sym-838988)

<a id="sym-839040"></a>

## SAvaBroadcastChannel::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 68 · prototype

```
FText SAvaBroadcastChannel::GetChannelStatusText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838989)

<a id="sym-839041"></a>

## SAvaBroadcastChannel::GetChannelStatusOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 70 · prototype

```
TSharedRef<SWidget> SAvaBroadcastChannel::GetChannelStatusOptions()
```

[Разбор связанной реализации](symbols-0839.md#sym-838990)

<a id="sym-839042"></a>

## SAvaBroadcastChannel::MakeChannelVerticalBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 71 · prototype

```
TSharedRef<SWidget> SAvaBroadcastChannel::MakeChannelVerticalBox()
```

[Разбор связанной реализации](symbols-0839.md#sym-838991)

<a id="sym-839043"></a>

## SAvaBroadcastChannel::MakeMediaOutputsTileView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 72 · prototype

```
TSharedRef<SWidget> SAvaBroadcastChannel::MakeMediaOutputsTileView()
```

[Разбор связанной реализации](symbols-0839.md#sym-838992)

<a id="sym-839044"></a>

## SAvaBroadcastChannel::OnGenerateMediaOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 74 · prototype

```
TSharedRef<ITableRow> SAvaBroadcastChannel::OnGenerateMediaOutputTile(FAvaBroadcastOutputTileItemPtr Item,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838993)

<a id="sym-839045"></a>

## SAvaBroadcastChannel::OnMediaOutputTileSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 75 · prototype

```
void SAvaBroadcastChannel::OnMediaOutputTileSelectionChanged(FAvaBroadcastOutputTileItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0839.md#sym-838994)

<a id="sym-839046"></a>

## SAvaBroadcastChannel::OnMediaOutputTileContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 76 · prototype

```
TSharedPtr<SWidget> SAvaBroadcastChannel::OnMediaOutputTileContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838995)

<a id="sym-839047"></a>

## SAvaBroadcastChannel::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 78 · prototype

```
void SAvaBroadcastChannel::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838996)

<a id="sym-839048"></a>

## SAvaBroadcastChannel::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 79 · prototype

```
void SAvaBroadcastChannel::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838997)

<a id="sym-839049"></a>

## SAvaBroadcastChannel::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 80 · prototype

```
FReply SAvaBroadcastChannel::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838998)

<a id="sym-839050"></a>

## SAvaBroadcastChannel::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 82 · prototype

```
FReply SAvaBroadcastChannel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838999)

<a id="sym-839051"></a>

## SAvaBroadcastChannel::SetDragging

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 84 · prototype

```
void SAvaBroadcastChannel::SetDragging(bool bIsDragging)
```

[Разбор связанной реализации](symbols-0839.md#sym-839000)

<a id="sym-839052"></a>

## SAvaBroadcastChannel::GetChannelNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 86 · prototype

```
FText SAvaBroadcastChannel::GetChannelNameText() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839001)

<a id="sym-839053"></a>

## SAvaBroadcastChannel::OnVerifyChannelNameTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 87 · prototype

```
bool SAvaBroadcastChannel::OnVerifyChannelNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0840.md#sym-839002)

<a id="sym-839054"></a>

## SAvaBroadcastChannel::OnChannelNameTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 88 · prototype

```
void SAvaBroadcastChannel::OnChannelNameTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0840.md#sym-839003)

<a id="sym-839055"></a>

## SAvaBroadcastChannel::OnChannelStatusButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 90 · prototype

```
FReply SAvaBroadcastChannel::OnChannelStatusButtonClicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839004)

<a id="sym-839056"></a>

## SAvaBroadcastChannel::OnChannelPinButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 91 · prototype

```
FReply SAvaBroadcastChannel::OnChannelPinButtonClicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839005)

<a id="sym-839057"></a>

## SAvaBroadcastChannel::OnChannelTypeToggleButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 92 · prototype

```
FReply SAvaBroadcastChannel::OnChannelTypeToggleButtonClicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839006)

<a id="sym-839058"></a>

## SAvaBroadcastChannel::OnChannelMaximizeButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 93 · prototype

```
FReply SAvaBroadcastChannel::OnChannelMaximizeButtonClicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839007)

<a id="sym-839059"></a>

## SAvaBroadcastChannel::OnChannelRemoveButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 94 · prototype

```
FReply SAvaBroadcastChannel::OnChannelRemoveButtonClicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839008)

<a id="sym-839060"></a>

## SAvaBroadcastChannel::OnChannelStatusSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 96 · prototype

```
void SAvaBroadcastChannel::OnChannelStatusSelected(EAvaBroadcastChannelState State)
```

[Разбор связанной реализации](symbols-0840.md#sym-839009)

<a id="sym-839061"></a>

## SAvaBroadcastChannel::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 98 · prototype

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelStatusBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839010)

<a id="sym-839062"></a>

## SAvaBroadcastChannel::GetChannelPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 99 · prototype

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelPreviewBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839011)

<a id="sym-839063"></a>

## SAvaBroadcastChannel::GetChannelPinBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 100 · prototype

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelPinBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839012)

<a id="sym-839064"></a>

## SAvaBroadcastChannel::GetChannelMaximizeRestoreBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 101 · prototype

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelMaximizeRestoreBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839013)

<a id="sym-839065"></a>

## SAvaBroadcastChannel::GetChannelTypeBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 102 · prototype

```
const FSlateBrush * SAvaBroadcastChannel::GetChannelTypeBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839014)

<a id="sym-839066"></a>

## SAvaBroadcastChannel::GetMediaOutputEmptyTextVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 104 · prototype

```
EVisibility SAvaBroadcastChannel::GetMediaOutputEmptyTextVisibility() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839015)

<a id="sym-839067"></a>

## SAvaBroadcastChannel::GetChannelPreviewVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 105 · prototype

```
EVisibility SAvaBroadcastChannel::GetChannelPreviewVisibility() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839016)

<a id="sym-839068"></a>

## SAvaBroadcastChannel::GetChannelDragVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 106 · prototype

```
EVisibility SAvaBroadcastChannel::GetChannelDragVisibility() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839017)

<a id="sym-839069"></a>

## SAvaBroadcastChannel::ShouldInvertAlpha

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 108 · prototype

```
bool SAvaBroadcastChannel::ShouldInvertAlpha() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839018)

<a id="sym-839070"></a>

## SAvaBroadcastChannel::IsReadOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 110 · prototype

```
bool SAvaBroadcastChannel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839019)

<a id="sym-839071"></a>

## SAvaBroadcastChannel::CanEditChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 111 · prototype

```
bool SAvaBroadcastChannel::CanEditChanges() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839020)

<a id="sym-839072"></a>

## SAvaBroadcastChannel::GetChannelMaximizeRestoreTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 114 · prototype

```
FText SAvaBroadcastChannel::GetChannelMaximizeRestoreTooltipText() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839021)

<a id="sym-839073"></a>

## SAvaBroadcastChannel::CreateQualitySettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 116 · prototype

```
void SAvaBroadcastChannel::CreateQualitySettingsDetails()
```

[Разбор связанной реализации](symbols-0840.md#sym-839022)

<a id="sym-839074"></a>

## SAvaBroadcastChannel::OnChannelQualitySettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 118 · prototype

```
void SAvaBroadcastChannel::OnChannelQualitySettingsChanged(const FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839023)

<a id="sym-839075"></a>

## SAvaBroadcastChannel::GetQualitySettingsDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.h, строка 120 · prototype

```
TSharedRef<SWidget> SAvaBroadcastChannel::GetQualitySettingsDetails()
```

[Разбор связанной реализации](symbols-0840.md#sym-839024)

<a id="sym-839076"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::FAvaChannelMaximizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 16 · function

```
SAvaBroadcastChannels::FAvaChannelMaximizer::FAvaChannelMaximizer()
```

Передаёт управление MaximizeSequence.AddCurve с аргументами 0.f, 0.25f, ECurveEaseFunction::CubicInOut. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 16–19

```
18 Вызывает MaximizeSequence.AddCurve(0.f, 0.25f, ECurveEaseFunction::CubicInOut)
```

<a id="sym-839077"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 21 · function

```
void SAvaBroadcastChannels::FAvaChannelMaximizer::Reset()
```

Границы Ctags · строки 21–25

```
23 Вызывает ChannelWidgetWeak.Reset()
24 Записывает в bMaximizing значение false
```

<a id="sym-839078"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::ToggleMaximize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 27 · function

```
void SAvaBroadcastChannels::FAvaChannelMaximizer::ToggleMaximize(const TSharedRef<SAvaBroadcastChannel> & InChannelWidget)
```

Границы Ctags · строки 27–41

```
29 Записывает в ChannelWidgetWeak значение InChannelWidget
30 Записывает в bMaximizing значение !bMaximizing
33 Если (bMaximizing)
35   Вызывает MaximizeSequence.PlayReverse(InChannelWidget)
37 Иначе
39   Вызывает MaximizeSequence.Play(InChannelWidget)
```

<a id="sym-839079"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::GetRowFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 43 · function

```
float SAvaBroadcastChannels::FAvaChannelMaximizer::GetRowFill(int32 InRowIndex) const
```

Границы Ctags · строки 43–56

```
45 Если (!ChannelWidgetWeak.IsValid() || ChannelWidgetWeak.Pin()->GetRowIndex() == InRowIndex)
47   Возвращает 1.f
50 Если (MaximizeSequence.IsPlaying())
52   Возвращает FMath::Max(KINDA_SMALL_NUMBER, MaximizeSequence.GetLerp())
55 Возвращает bMaximizing ? KINDA_SMALL_NUMBER : 1.f
```

<a id="sym-839080"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::GetColumnFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 58 · function

```
float SAvaBroadcastChannels::FAvaChannelMaximizer::GetColumnFill(int32 InColumnIndex) const
```

Границы Ctags · строки 58–71

```
60 Если (!ChannelWidgetWeak.IsValid() || ChannelWidgetWeak.Pin()->GetColumnIndex() == InColumnIndex)
62   Возвращает 1.f
65 Если (MaximizeSequence.IsPlaying())
67   Возвращает FMath::Max(KINDA_SMALL_NUMBER, MaximizeSequence.GetLerp())
70 Возвращает bMaximizing ? KINDA_SMALL_NUMBER : 1.f
```

<a id="sym-839081"></a>

## SAvaBroadcastChannels::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 73 · function

```
void SAvaBroadcastChannels::Construct(const FArguments & InArgs,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 73–95

```
75 Записывает в BroadcastEditorWeak значение InBroadcastEditor
76 Вызывает check(InBroadcastEditor.IsValid())
78 Объявляет — UAvaBroadcast* const Broadcast = InBroadcastEditor->GetBroadcastObject();
79 Записывает в BroadcastWeak значение Broadcast
80 Вызывает check(IsValid(Broadcast))
82 Вызывает Broadcast->AddChangeListener(FOnAvaBroadcastChanged::FDelegate::CreateSP(this , &SAvaBroadcastChannels::OnBroadcastChanged))
85 Записывает в ChannelGrid значение SNew(SGridPanel)
87 Операция — ChildSlot .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ ChannelGrid.ToSharedRef() ]
94 Вызывает RefreshChannelGrid()
```

<a id="sym-839082"></a>

## SAvaBroadcastChannels::~SAvaBroadcastChannels

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 97 · function

```
SAvaBroadcastChannels::~SAvaBroadcastChannels()
```

AST · строки 97–103

```
99 Если (BroadcastWeak.IsValid())
101   Вызывает BroadcastWeak->RemoveChangeListener(this)
```

<a id="sym-839083"></a>

## SAvaBroadcastChannels::GetRowFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 105 · function

```
float SAvaBroadcastChannels::GetRowFill(int32 RowId) const
```

Возвращает результат ChannelMaximizer.GetRowFill с аргументами RowId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает ChannelMaximizer.GetRowFill(RowId)
```

<a id="sym-839084"></a>

## SAvaBroadcastChannels::GetColumnFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 110 · function

```
float SAvaBroadcastChannels::GetColumnFill(int32 ColumnId) const
```

Возвращает результат ChannelMaximizer.GetColumnFill с аргументами ColumnId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает ChannelMaximizer.GetColumnFill(ColumnId)
```

<a id="sym-839085"></a>

## SAvaBroadcastChannels::CanMaximizeChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 115 · function

```
bool SAvaBroadcastChannels::CanMaximizeChannel() const
```

AST · строки 115–119

```
117 Объявляет — const int32 ChannelCount = Channels.Num();
118 Возвращает ChannelCount == 1 || (ChannelCount > 1 && !ChannelMaximizer.bMaximizing)
```

<a id="sym-839086"></a>

## SAvaBroadcastChannels::ToggleMaximizeChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 121 · function

```
void SAvaBroadcastChannels::ToggleMaximizeChannel(const TSharedRef<SAvaBroadcastChannel> & InWidget)
```

AST · строки 121–127

```
123 Если (Channels.Num() > 1)
125   Вызывает ChannelMaximizer.ToggleMaximize(InWidget)
```

<a id="sym-839087"></a>

## SAvaBroadcastChannels::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 129 · function

```
void SAvaBroadcastChannels::OnBroadcastChanged(EAvaBroadcastChange ChangedEvent)
```

AST · строки 129–138

```
131 Если (EnumHasAnyFlags(ChangedEvent, EAvaBroadcastChange::CurrentProfile))
133   Вызывает Channels.Reset()
134   Вызывает ChannelGrid->ClearChildren()
135   Вызывает ChannelMaximizer.Reset()
137 Вызывает RefreshChannelGrid()
```

<a id="sym-839088"></a>

## SAvaBroadcastChannels::RefreshChannelGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 140 · function

```
void SAvaBroadcastChannels::RefreshChannelGrid()
```

AST · строки 140–235

```
142 Если (BroadcastWeak.IsValid())
144   Объявляет — const FAvaBroadcastProfile& Profile = BroadcastWeak->GetCurrentProfile();
147   Цикл — for (TMap<FName, TSharedPtr<SAvaBroadcastChannel>>::TIterator Iter = Channels.CreateIterator(); Iter; ++Iter)
150     Если (!Iter->Value.IsValid())
152       Вызывает Iter.RemoveCurrent()
153       Переходит к следующей итерации — continue;
157     Вызывает ChannelGrid->RemoveSlot(Iter->Value.ToSharedRef())
159     Объявляет — const FAvaBroadcastOutputChannel& Channel = Profile.GetChannel(Iter->Key);
162     Вызывает Iter->Value->OnChannelMediaOutputsChanged(Channel)
164     Объявляет — const bool bInvalidChannel = !Channel.IsValidChannel();
165     Объявляет — const bool bMismatchChannelName = Iter->Key != Iter->Value->GetChannelName();
167     Если (bInvalidChannel || bMismatchChannelName)
170       Если (Iter->Value == ChannelMaximizer.ChannelWidgetWeak)
172         Вызывает ChannelMaximizer.Reset()
174       Вызывает Iter.RemoveCurrent()
178   Объявляет — int32 ItemCount = 0;
180   Объявляет — const TArray<FAvaBroadcastOutputChannel*>& BroadcastChannels = Profile.GetChannels();
182   Объявляет — const int32 ItemsPerRow = FMath::RoundHalfToZero(FMath::Sqrt(static_cast<float>(BroadcastChannels.Num())));
184   Объявляет — TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin();
186   Вызывает ChannelGrid->ClearFill()
189   Перебор — for (const FAvaBroadcastOutputChannel* InChannel : BroadcastChannels)
191     Объявляет — const FName ChannelName = InChannel->GetChannelName();
192     Если (!Channels.Contains(ChannelName))
194       Объявляет — TSharedRef<SAvaBroadcastChannel> NewChannel = SNew(SAvaBroadcastChannel, BroadcastEditor) .ChannelName(ChannelName) .CanMaximize(this, &SAvaBroadcastChannels::CanMaximizeChannel) .OnMaximizeClicked(this, &SAvaBroadcastChannels::ToggleMaximizeChannel);
199       Вызывает Channels.Add(ChannelName, NewChannel)
202     Объявляет — const int32 Row = ItemCount / ItemsPerRow;
203     Объявляет — const int32 Column = ItemCount % ItemsPerRow;
205     Объявляет — TSharedRef<SAvaBroadcastChannel> Channel = Channels.Find(ChannelName)->ToSharedRef();
206     Вызывает Channel->SetPosition(Column, Row)
208     Операция — ChannelGrid->AddSlot(Column, Row) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) [ Channel ]
215     Операция — ++ItemCount
219   Если (ItemsPerRow > 0)
221     Объявляет — const int32 ColumnCount = ItemsPerRow;
222     Объявляет — const int32 RowCount = FMath::CeilToInt(static_cast<float>(ItemCount) / static_cast<float>(ItemsPerRow));
224     Цикл — for (int32 Index = 0; Index < ColumnCount; ++Index)
226       Вызывает ChannelGrid->SetColumnFill(Index, TAttribute<float>::CreateSP(this, &SAvaBroadcastChannels::GetColumnFill, Index))
229     Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
231       Вызывает ChannelGrid->SetRowFill(Index, TAttribute<float>::CreateSP(this, &SAvaBroadcastChannels::GetRowFill, Index))
```

<a id="sym-839089"></a>

## SAvaBroadcastChannels::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.cpp, строка 237 · function

```
FReply SAvaBroadcastChannels::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 237–244

```
239 Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton) && BroadcastEditorWeak.IsValid())
241   Вызывает BroadcastEditorWeak.Pin()->SelectOutputTile(nullptr)
243 Возвращает FReply::Unhandled()
```

<a id="sym-839090"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::FAvaChannelMaximizer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 22 · prototype

```
SAvaBroadcastChannels::FAvaChannelMaximizer::FAvaChannelMaximizer()
```

[Разбор связанной реализации](symbols-0840.md#sym-839076)

<a id="sym-839091"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 24 · prototype

```
void SAvaBroadcastChannels::FAvaChannelMaximizer::Reset()
```

[Разбор связанной реализации](symbols-0840.md#sym-839077)

<a id="sym-839092"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::ToggleMaximize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 25 · prototype

```
void SAvaBroadcastChannels::FAvaChannelMaximizer::ToggleMaximize(const TSharedRef<SAvaBroadcastChannel> & InChannelWidget)
```

[Разбор связанной реализации](symbols-0840.md#sym-839078)

<a id="sym-839093"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::GetRowFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 27 · prototype

```
float SAvaBroadcastChannels::FAvaChannelMaximizer::GetRowFill(int32 InRowIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839079)

<a id="sym-839094"></a>

## SAvaBroadcastChannels::FAvaChannelMaximizer::GetColumnFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 28 · prototype

```
float SAvaBroadcastChannels::FAvaChannelMaximizer::GetColumnFill(int32 InColumnIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839080)

<a id="sym-839095"></a>

## SAvaBroadcastChannels::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 36 · function

```
SAvaBroadcastChannels::SLATE_BEGIN_ARGS(SAvaBroadcastChannels)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-839096"></a>

## SAvaBroadcastChannels::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 37 · prototype

```
SAvaBroadcastChannels::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839097"></a>

## SAvaBroadcastChannels::GetRowFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 44 · prototype

```
float SAvaBroadcastChannels::GetRowFill(int32 RowId) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839083)

<a id="sym-839098"></a>

## SAvaBroadcastChannels::GetColumnFill

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 45 · prototype

```
float SAvaBroadcastChannels::GetColumnFill(int32 ColumnId) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839084)

<a id="sym-839099"></a>

## SAvaBroadcastChannels::CanMaximizeChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 47 · prototype

```
bool SAvaBroadcastChannels::CanMaximizeChannel() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839085)

<a id="sym-839100"></a>

## SAvaBroadcastChannels::ToggleMaximizeChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 48 · prototype

```
void SAvaBroadcastChannels::ToggleMaximizeChannel(const TSharedRef<SAvaBroadcastChannel> & InWidget)
```

[Разбор связанной реализации](symbols-0840.md#sym-839086)

<a id="sym-839101"></a>

## SAvaBroadcastChannels::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 50 · prototype

```
void SAvaBroadcastChannels::OnBroadcastChanged(EAvaBroadcastChange ChangedEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839087)

<a id="sym-839102"></a>

## SAvaBroadcastChannels::RefreshChannelGrid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 51 · prototype

```
void SAvaBroadcastChannels::RefreshChannelGrid()
```

[Разбор связанной реализации](symbols-0840.md#sym-839088)

<a id="sym-839103"></a>

## SAvaBroadcastChannels::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannels.h, строка 53 · prototype

```
FReply SAvaBroadcastChannels::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839089)

<a id="sym-839104"></a>

## SAvaBroadcastProfileEntry::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 26 · function

```
void SAvaBroadcastProfileEntry::Construct(const FArguments & InArgs,FName InProfileName)
```

AST · строки 26–103

```
28 Вызывает UpdateProfileName(InProfileName)
29 Записывает в OnProfileEntrySelected значение InArgs._OnProfileEntrySelected
31 Если (MenuButtonStyle == nullptr)
33   Записывает в MenuButtonStyle значение &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Menu.Button")
36 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(120.f) .MinDesiredHeight(24.f) [ SNew(SBorder) .BorderImage(this, &SAvaBroadcastProfileEntry::GetBorderImage) .Padding(FMargin(12.f, 1.f, 12.f, 1.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(ProfileTextBlock, SInlineEditableTextBlock) .Text(this, &SAvaBroadcastProfileEntry::GetProfileNameText) .Style(&FCoreStyle::Get().GetWidgetStyle<FInlineEditableTextBlockStyle>("InlineEditableTextBlockStyle")) .OnTextCommitted(this, &SAvaBroadcastProfileEntry::OnProfileTextCommitted) .OnVerifyTextChanged(this, &SAvaBroadcastProfileEntry::OnVerifyProfileTextChanged) .OnEnterEditingMode(this, &SAvaBroadcastProfileEntry::OnEnterEditingMode) .OnExitEditingMode(this, &SAvaBroadcastProfileEntry::OnExitEditingMode) .IsReadOnly(false) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(5.f, 1.f)) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("RenameProfileToolTip", "Rename Profile")) .OnClicked(this, &SAvaBroadcastProfileEntry::RenameProfile) .ClickMethod(EButtonClickMethod::Type::MouseUp) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Rename")) .DesiredSizeOverride(FVector2D(12.f)) ] ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DeleteProfileToolTip", "Delete Profile")) .OnClicked(this, &SAvaBroadcastProfileEntry::DeleteProfile) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericCommands.Delete")) .DesiredSizeOverride(FVector2D(12.f)) ] ] ] ] ] ]
```

<a id="sym-839105"></a>

## SAvaBroadcastProfileEntry::UpdateProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 105 · function

```
void SAvaBroadcastProfileEntry::UpdateProfileName(FName InProfileName)
```

AST · строки 105–109

```
107 Записывает в ProfileName значение InProfileName
108 Записывает в ProfileNameText значение FText::FromName(InProfileName)
```

<a id="sym-839106"></a>

## SAvaBroadcastProfileEntry::OnProfileTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 111 · function

```
void SAvaBroadcastProfileEntry::OnProfileTextCommitted(const FText & InProfileText,ETextCommit::Type InCommitType)
```

AST · строки 111–128

```
113 Объявляет — const FName DesiredProfileName(*InProfileText.ToString());
115 Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameProfile", "Rename Profile"));
117 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
118 Вызывает Broadcast.Modify()
120 Если (Broadcast.RenameProfile(ProfileName, DesiredProfileName))
122   Вызывает UpdateProfileName(DesiredProfileName)
124 Иначе
126   Вызывает Transaction.Cancel()
```

<a id="sym-839107"></a>

## SAvaBroadcastProfileEntry::OnVerifyProfileTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 130 · function

```
bool SAvaBroadcastProfileEntry::OnVerifyProfileTextChanged(const FText & InProfileText,FText & OutErrorMessage)
```

AST · строки 130–147

```
132 Если (InProfileText.IsEmpty())
134   Записывает в OutErrorMessage значение LOCTEXT("EmptyProfileName", "Profile name entry is empty.")
135   Возвращает false
138 Объявляет — const FName DesiredProfileName(*InProfileText.ToString());
140 Если (!UAvaBroadcast::Get().CanRenameProfile(ProfileName, DesiredProfileName))
142   Записывает в OutErrorMessage значение LOCTEXT("BroadcastCannotRename", "Broadcast cannot rename the Profile to the given name")
143   Возвращает false
146 Возвращает true
```

<a id="sym-839108"></a>

## SAvaBroadcastProfileEntry::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 149 · function

```
void SAvaBroadcastProfileEntry::OnEnterEditingMode()
```

Выполняет присваивание bInEditingMode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в bInEditingMode значение true
```

<a id="sym-839109"></a>

## SAvaBroadcastProfileEntry::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 154 · function

```
void SAvaBroadcastProfileEntry::OnExitEditingMode()
```

Выполняет присваивание bInEditingMode из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в bInEditingMode значение false
```

<a id="sym-839110"></a>

## SAvaBroadcastProfileEntry::RenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 159 · function

```
FReply SAvaBroadcastProfileEntry::RenameProfile()
```

AST · строки 159–167

```
161 Если (ProfileTextBlock.IsValid() && !ProfileTextBlock->IsInEditMode())
163   Записывает в bRenameRequested значение true
164   Возвращает FReply::Handled()
166 Возвращает FReply::Unhandled()
```

<a id="sym-839111"></a>

## SAvaBroadcastProfileEntry::DeleteProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 169 · function

```
FReply SAvaBroadcastProfileEntry::DeleteProfile()
```

AST · строки 169–185

```
171 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveProfile", "Remove Profile"));
173 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
174 Вызывает Broadcast.Modify()
176 Объявляет — const bool bResult = Broadcast.RemoveProfile(ProfileName);
178 Если (!bResult)
180   Вызывает Transaction.Cancel()
183 Вызывает FSlateApplication::Get().DismissAllMenus()
184 Возвращает FReply::Handled()
```

<a id="sym-839112"></a>

## SAvaBroadcastProfileEntry::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 187 · function

```
void SAvaBroadcastProfileEntry::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 187–195

```
190 Если (bRenameRequested)
192   Записывает в bRenameRequested значение false
193   Вызывает ProfileTextBlock->EnterEditingMode()
```

<a id="sym-839113"></a>

## SAvaBroadcastProfileEntry::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 197 · function

```
FReply SAvaBroadcastProfileEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 197–204

```
199 Если (OnProfileEntrySelected.IsBound())
201   Возвращает OnProfileEntrySelected.Execute(ProfileName)
203 Возвращает FReply::Handled()
```

<a id="sym-839114"></a>

## SAvaBroadcastProfileEntry::GetBorderImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.cpp, строка 206 · function

```
const FSlateBrush * SAvaBroadcastProfileEntry::GetBorderImage() const
```

AST · строки 206–213

```
208 Если (IsHovered())
210   Возвращает &MenuButtonStyle->Hovered
212 Возвращает &MenuButtonStyle->Normal
```

<a id="sym-839115"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnAvaBroadcastProfileEntrySelected,FName ProfileName)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnAvaBroadcastProfileEntrySelected,FName ProfileName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-839116"></a>

## SAvaBroadcastProfileEntry::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 24 · function

```
SAvaBroadcastProfileEntry::SLATE_BEGIN_ARGS(SAvaBroadcastProfileEntry)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-839117"></a>

## SAvaBroadcastProfileEntry::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 25 · prototype

```
SAvaBroadcastProfileEntry::SLATE_EVENT(FOnAvaBroadcastProfileEntrySelected,OnProfileEntrySelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-839118"></a>

## SAvaBroadcastProfileEntry::UpdateProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 31 · prototype

```
void SAvaBroadcastProfileEntry::UpdateProfileName(FName InProfileName)
```

[Разбор связанной реализации](symbols-0840.md#sym-839105)

<a id="sym-839119"></a>

## SAvaBroadcastProfileEntry::GetProfileNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 32 · function

```
FText SAvaBroadcastProfileEntry::GetProfileNameText() const
```

AST · строки 32–32

```
32 Возвращает ProfileNameText
```

<a id="sym-839120"></a>

## SAvaBroadcastProfileEntry::OnProfileTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 34 · prototype

```
void SAvaBroadcastProfileEntry::OnProfileTextCommitted(const FText & InProfileText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0840.md#sym-839106)

<a id="sym-839121"></a>

## SAvaBroadcastProfileEntry::OnVerifyProfileTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 35 · prototype

```
bool SAvaBroadcastProfileEntry::OnVerifyProfileTextChanged(const FText & InProfileText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0840.md#sym-839107)

<a id="sym-839122"></a>

## SAvaBroadcastProfileEntry::OnEnterEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 37 · prototype

```
void SAvaBroadcastProfileEntry::OnEnterEditingMode()
```

[Разбор связанной реализации](symbols-0840.md#sym-839108)

<a id="sym-839123"></a>

## SAvaBroadcastProfileEntry::OnExitEditingMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 38 · prototype

```
void SAvaBroadcastProfileEntry::OnExitEditingMode()
```

[Разбор связанной реализации](symbols-0840.md#sym-839109)

<a id="sym-839124"></a>

## SAvaBroadcastProfileEntry::RenameProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 40 · prototype

```
FReply SAvaBroadcastProfileEntry::RenameProfile()
```

[Разбор связанной реализации](symbols-0840.md#sym-839110)

<a id="sym-839125"></a>

## SAvaBroadcastProfileEntry::DeleteProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 41 · prototype

```
FReply SAvaBroadcastProfileEntry::DeleteProfile()
```

[Разбор связанной реализации](symbols-0840.md#sym-839111)

<a id="sym-839126"></a>

## SAvaBroadcastProfileEntry::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 43 · prototype

```
void SAvaBroadcastProfileEntry::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0840.md#sym-839112)

<a id="sym-839127"></a>

## SAvaBroadcastProfileEntry::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 44 · prototype

```
FReply SAvaBroadcastProfileEntry::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839113)

<a id="sym-839128"></a>

## SAvaBroadcastProfileEntry::GetBorderImage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastProfileEntry.h, строка 46 · prototype

```
const FSlateBrush * SAvaBroadcastProfileEntry::GetBorderImage() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839114)

<a id="sym-839129"></a>

## SAvaBroadcastDetailsView::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.cpp, строка 17 · function

```
void SAvaBroadcastDetailsView::Construct(const FArguments & InArgs,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 17–53

```
19 Записывает в BroadcastEditorWeak значение InBroadcastEditor
21 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
23 Объявляет — FDetailsViewArgs DetailsViewArgs;
24 Записывает в DetailsViewArgs.bAllowSearch значение false
25 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
27 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
29 Вызывает InBroadcastEditor->OnOutputTileSelectionChanged.AddRaw(this, &SAvaBroadcastDetailsView::OnMediaOutputSelectionChanged)
31 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateRaw(this , &SAvaBroadcastDetailsView::IsMediaOutputEditingEnabled))
34 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() [ DetailsView.ToSharedRef() ] +SOverlay::Slot() .Padding(2.0f, 24.0f, 2.0f, 2.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Visibility(this, &SAvaBroadcastDetailsView::GetEmptySelectionTextVisibility) .Text(LOCTEXT("NoMediaOutputsSelected", "Select a Channel Media Output to view its details.")) .TextStyle(FAppStyle::Get(), "HintText") ] ]
52 Вызывает OnMediaOutputSelectionChanged(nullptr)
```

<a id="sym-839130"></a>

## SAvaBroadcastDetailsView::~SAvaBroadcastDetailsView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.cpp, строка 55 · function

```
SAvaBroadcastDetailsView::~SAvaBroadcastDetailsView()
```

AST · строки 55–61

```
57 Если (TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin())
59   Вызывает BroadcastEditor->OnOutputTileSelectionChanged.RemoveAll(this)
```

<a id="sym-839131"></a>

## SAvaBroadcastDetailsView::IsMediaOutputEditingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.cpp, строка 63 · function

```
bool SAvaBroadcastDetailsView::IsMediaOutputEditingEnabled() const
```

AST · строки 63–74

```
65 Если (TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin())
67   Если (TSharedPtr<FAvaBroadcastOutputTileItem> MediaOutputItem = BroadcastEditor->GetSelectedOutputTile())
69     Объявляет — const FAvaBroadcastOutputChannel& Channel = MediaOutputItem->GetChannel();
70     Возвращает Channel.IsValidChannel() && Channel.IsEditingEnabled()
73 Возвращает false
```

<a id="sym-839132"></a>

## SAvaBroadcastDetailsView::OnMediaOutputSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.cpp, строка 76 · function

```
void SAvaBroadcastDetailsView::OnMediaOutputSelectionChanged(const TSharedPtr<FAvaBroadcastOutputTileItem> & InSelectedItem)
```

AST · строки 76–90

```
78 Вызывает check(DetailsView.IsValid())
80 Объявляет — TArray<UObject*> SelectedObjects;
81 Вызывает SelectedObjects.Reserve(1)
83 Если (InSelectedItem.IsValid())
85   Вызывает SelectedObjects.Add(InSelectedItem->GetMediaOutput())
89 Вызывает DetailsView->SetObjects(SelectedObjects)
```

<a id="sym-839133"></a>

## SAvaBroadcastDetailsView::GetEmptySelectionTextVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.cpp, строка 92 · function

```
EVisibility SAvaBroadcastDetailsView::GetEmptySelectionTextVisibility() const
```

AST · строки 92–97

```
94 Возвращает DetailsView->GetSelectedObjects().IsEmpty() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-839134"></a>

## SAvaBroadcastDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.h, строка 16 · function

```
SAvaBroadcastDetailsView::SLATE_BEGIN_ARGS(SAvaBroadcastDetailsView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-839135"></a>

## SAvaBroadcastDetailsView::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.h, строка 17 · prototype

```
SAvaBroadcastDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839136"></a>

## SAvaBroadcastDetailsView::IsMediaOutputEditingEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.h, строка 22 · prototype

```
bool SAvaBroadcastDetailsView::IsMediaOutputEditingEnabled() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839131)

<a id="sym-839137"></a>

## SAvaBroadcastDetailsView::OnMediaOutputSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.h, строка 23 · prototype

```
void SAvaBroadcastDetailsView::OnMediaOutputSelectionChanged(const TSharedPtr<FAvaBroadcastOutputTileItem> & InSelectedItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839132)

<a id="sym-839138"></a>

## SAvaBroadcastDetailsView::GetEmptySelectionTextVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/DetailsView/SAvaBroadcastDetailsView.h, строка 25 · prototype

```
EVisibility SAvaBroadcastDetailsView::GetEmptySelectionTextVisibility() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839133)

<a id="sym-839139"></a>

## UAvaBroadcastDisplayMediaOutputFactory::UAvaBroadcastDisplayMediaOutputFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.cpp, строка 11 · function

```
UAvaBroadcastDisplayMediaOutputFactory::UAvaBroadcastDisplayMediaOutputFactory()
```

AST · строки 11–16

```
13 Записывает в SupportedClass значение UAvaBroadcastDisplayMediaOutput::StaticClass()
14 Записывает в bCreateNew значение true
15 Записывает в bEditAfterNew значение true
```

<a id="sym-839140"></a>

## UAvaBroadcastDisplayMediaOutputFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.cpp, строка 18 · function

```
UObject * UAvaBroadcastDisplayMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–22

```
21 Возвращает NewObject<UAvaBroadcastDisplayMediaOutput>(InParent, InClass, InName, Flags)
```

<a id="sym-839141"></a>

## UAvaBroadcastDisplayMediaOutputFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.cpp, строка 24 · function

```
uint32 UAvaBroadcastDisplayMediaOutputFactory::GetMenuCategories() const
```

AST · строки 24–27

```
26 Возвращает EAssetTypeCategories::Media
```

<a id="sym-839142"></a>

## UAvaBroadcastDisplayMediaOutputFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.cpp, строка 29 · function

```
bool UAvaBroadcastDisplayMediaOutputFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-839143"></a>

## UAvaBroadcastDisplayMediaOutputFactory::UAvaBroadcastDisplayMediaOutputFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.h, строка 23 · prototype

```
UAvaBroadcastDisplayMediaOutputFactory::UAvaBroadcastDisplayMediaOutputFactory()
```

[Разбор связанной реализации](symbols-0840.md#sym-839139)

<a id="sym-839144"></a>

## UAvaBroadcastDisplayMediaOutputFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.h, строка 25 · prototype

```
UObject * UAvaBroadcastDisplayMediaOutputFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0840.md#sym-839140)

<a id="sym-839145"></a>

## UAvaBroadcastDisplayMediaOutputFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.h, строка 26 · prototype

```
uint32 UAvaBroadcastDisplayMediaOutputFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839141)

<a id="sym-839146"></a>

## UAvaBroadcastDisplayMediaOutputFactory::ShouldShowInNewMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastDisplayMediaOutputFactory.h, строка 27 · prototype

```
bool UAvaBroadcastDisplayMediaOutputFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839142)

<a id="sym-839147"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 18 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaBroadcastMediaIOOutputConfigurationCustomization::MakeInstance()
```

AST · строки 18–21

```
20 Возвращает MakeShared<FAvaBroadcastMediaIOOutputConfigurationCustomization>()
```

<a id="sym-839148"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 23 · function

```
TAttribute<FText> FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText()
```

AST · строки 23–42

```
25 Объявляет — TWeakPtr<FAvaBroadcastMediaIOOutputConfigurationCustomization> WeakThisPtr = StaticCastSharedRef<FAvaBroadcastMediaIOOutputConfigurationCustomization>(AsShared());
27 Возвращает MakeAttributeLambda([WeakThisPtr] { const TSharedPtr<FAvaBroadcastMediaIOOutputConfigurationCustomization> ThisSharedPtr = WeakThisPtr.Pin(); if (ThisSharedPtr.IsValid()) { // Remark: we need to fetch the device provider within the lambda because it may change, i.e. // if a server disconnects, it's device provider proxy will be removed. const FMediaIOOutputConfiguration* Value = ThisSharedPtr->GetPropertyValueFromPropertyHandle<FMediaIOOutputConfiguration>(); if (const IMediaIOCoreDeviceProvider* DeviceProviderPtr = IAvaMediaModule::Get().GetDeviceProvider(ThisSharedPtr->DeviceProviderName, Value)) { return DeviceProviderPtr->ToText(*Value); } } return FText::GetEmpty(); })
```

<a id="sym-839149"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText::__anone17ce1630102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 28 · function

```
FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText::__anone17ce1630102
```

Лямбда AST · строки 28–41

```
27 Захват лямбды — [WeakThisPtr]
29 Объявляет — const TSharedPtr<FAvaBroadcastMediaIOOutputConfigurationCustomization> ThisSharedPtr = WeakThisPtr.Pin();
30 Если (ThisSharedPtr.IsValid())
34   Объявляет — const FMediaIOOutputConfiguration* Value = ThisSharedPtr->GetPropertyValueFromPropertyHandle<FMediaIOOutputConfiguration>();
35   Если (const IMediaIOCoreDeviceProvider* DeviceProviderPtr = IAvaMediaModule::Get().GetDeviceProvider(ThisSharedPtr->DeviceProviderName, Value))
37     Возвращает DeviceProviderPtr->ToText(*Value)
40 Возвращает FText::GetEmpty()
```

<a id="sym-839150"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 44 · function

```
TSharedRef<SWidget> FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent()
```

AST · строки 44–151

```
46 Вызывает PermutationSelector.Reset()
48 Объявляет — const FMediaIOOutputConfiguration* Value = GetPropertyValueFromPropertyHandle<FMediaIOOutputConfiguration>();
49 Объявляет — const IMediaIOCoreDeviceProvider* DeviceProviderPtr = IAvaMediaModule::Get().GetDeviceProvider(DeviceProviderName, Value);
50 Если (DeviceProviderPtr == nullptr)
52   Возвращает SNew(STextBlock) .Text(LOCTEXT("NoDeviceProviderFound", "No provider found"))
56 Записывает в SelectedConfiguration значение *GetPropertyValueFromPropertyHandle<FMediaIOOutputConfiguration>()
57 Если (!SelectedConfiguration.IsValid())
59   Записывает в SelectedConfiguration значение DeviceProviderPtr->GetDefaultOutputConfiguration()
63 Объявляет — TArray<FMediaIOOutputConfiguration> MediaConfigurations = DeviceProviderPtr->GetOutputConfigurations();
64 Если (MediaConfigurations.Num() == 0)
66   Возвращает SNew(STextBlock) .Text(LOCTEXT("NoConfigurationFound", "No configuration found"))
71 Объявляет — auto QuadTypeVisible = [](FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn) { if (UniquePermutationsForThisColumn.Num() > 0) { return UniquePermutationsForThisColumn[0].MediaConfiguration.MediaConnection.TransportType == EMediaIOTransportType::QuadLink; } return false; };
80 Объявляет — auto KeyVisible = [](FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn) { if (UniquePermutationsForThisColumn.Num() > 0) { return UniquePermutationsForThisColumn[0].OutputType == EMediaIOOutputType::FillAndKey; } return false; };
89 Объявляет — auto SyncVisible = [](FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn) { if (UniquePermutationsForThisColumn.Num() > 0) { return UniquePermutationsForThisColumn[0].OutputReference == EMediaIOReferenceType::Input; } return false; };
98 Операция — using TSelection = SMediaPermutationsSelector<FMediaIOOutputConfiguration, FMediaIOPermutationsSelectorBuilder>;
99 Объявляет — TSelection::FArguments Arguments;
100 Операция — Arguments .PermutationsSource(MoveTemp(MediaConfigurations)) .SelectedPermutation(SelectedConfiguration) .OnSelectionChanged(this, &FAvaBroadcastMediaIOOutputConfigurationCustomization::OnSelectionChanged) .OnButtonClicked(this, &FAvaBroadcastMediaIOOutputConfigurationCustomization::OnButtonClicked) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_OutputType) .Label(LOCTEXT("OutputTypeeLabel", "Output Type")) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_DeviceIdentifier) .Label(LOCTEXT("DeviceLabel", "Device"))
110 Если (DeviceProviderPtr->ShowOutputTransportInSelector())
112   Операция — Arguments + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_TransportType) .Label(LOCTEXT("DestinationTypeLabel", "Destination")) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_QuadType) .Label(LOCTEXT("QuadTypeLabel", "Quad")) .IsColumnVisible_Lambda(QuadTypeVisible)
120 Операция — Arguments + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_Resolution) .Label(LOCTEXT("ResolutionLabel", "Resolution")) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_Standard) .Label(LOCTEXT("StandardLabel", "Standard")) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_FrameRate) .Label(LOCTEXT("FrameRateLabel", "Frame Rate"))
128 Если (DeviceProviderPtr->ShowOutputKeyInSelector())
130   Операция — Arguments + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_KeyPortSource) .Label(LOCTEXT("KeyDestinationTypeLabel", "Key Destination")) .IsColumnVisible_Lambda(KeyVisible)
136 Если (DeviceProviderPtr->ShowReferenceInSelector())
138   Операция — Arguments + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_OutputReference) .Label(LOCTEXT("ReferenceLabel", "Reference")) + TSelection::Column(FMediaIOPermutationsSelectorBuilder::NAME_SyncPortSource) .Label(LOCTEXT("SyncSourceTypeLabel", "Sync Source")) .IsColumnVisible_Lambda(SyncVisible)
146 Объявляет — TSharedRef<TSelection> Selector = SNew(TSelection) = Arguments;
147 Записывает в PermutationSelector значение Selector
148 Записывает в SelectedConfiguration значение Selector->GetSelectedItem()
150 Возвращает Selector
```

<a id="sym-839151"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 72 · function

```
FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630202(FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn)
```

Лямбда AST · строки 72–78

```
71 Захват лямбды — []
73 Если (UniquePermutationsForThisColumn.Num() > 0)
75   Возвращает UniquePermutationsForThisColumn[0].MediaConfiguration.MediaConnection.TransportType == EMediaIOTransportType::QuadLink
77 Возвращает false
```

<a id="sym-839152"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 81 · function

```
FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630302(FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn)
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — []
82 Если (UniquePermutationsForThisColumn.Num() > 0)
84   Возвращает UniquePermutationsForThisColumn[0].OutputType == EMediaIOOutputType::FillAndKey
86 Возвращает false
```

<a id="sym-839153"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 90 · function

```
FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent::__anone17ce1630402(FName ColumnName, const TArray<FMediaIOOutputConfiguration>& UniquePermutationsForThisColumn)
```

Лямбда AST · строки 90–96

```
89 Захват лямбды — []
91 Если (UniquePermutationsForThisColumn.Num() > 0)
93   Возвращает UniquePermutationsForThisColumn[0].OutputReference == EMediaIOReferenceType::Input
95 Возвращает false
```

<a id="sym-839154"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 153 · function

```
void FAvaBroadcastMediaIOOutputConfigurationCustomization::OnSelectionChanged(FMediaIOOutputConfiguration SelectedItem)
```

Выполняет присваивание SelectedConfiguration из SelectedItem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в SelectedConfiguration значение SelectedItem
```

<a id="sym-839155"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.cpp, строка 158 · function

```
FReply FAvaBroadcastMediaIOOutputConfigurationCustomization::OnButtonClicked() const
```

AST · строки 158–170

```
160 Вызывает AssignValue(SelectedConfiguration)
162 Объявляет — TSharedPtr<SWidget> SharedPermutationSelector = PermutationSelector.Pin();
163 Если (SharedPermutationSelector.IsValid())
165   Объявляет — TSharedRef<SWindow> ParentContextMenuWindow = FSlateApplication::Get().FindWidgetWindow(SharedPermutationSelector.ToSharedRef()).ToSharedRef();
166   Вызывает FSlateApplication::Get().RequestDestroyWindow(ParentContextMenuWindow)
169 Возвращает FReply::Handled()
```

<a id="sym-839156"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaBroadcastMediaIOOutputConfigurationCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0840.md#sym-839147)

<a id="sym-839157"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.h, строка 18 · prototype

```
TAttribute<FText> FAvaBroadcastMediaIOOutputConfigurationCustomization::GetContentText()
```

[Разбор связанной реализации](symbols-0840.md#sym-839148)

<a id="sym-839158"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.h, строка 19 · prototype

```
TSharedRef<SWidget> FAvaBroadcastMediaIOOutputConfigurationCustomization::HandleSourceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0840.md#sym-839150)

<a id="sym-839159"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.h, строка 21 · prototype

```
void FAvaBroadcastMediaIOOutputConfigurationCustomization::OnSelectionChanged(FMediaIOOutputConfiguration SelectedItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839154)

<a id="sym-839160"></a>

## FAvaBroadcastMediaIOOutputConfigurationCustomization::OnButtonClicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/AvaBroadcastMediaIOOutputConfigurationCustomization.h, строка 22 · prototype

```
FReply FAvaBroadcastMediaIOOutputConfigurationCustomization::OnButtonClicked() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839155)

<a id="sym-839161"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.cpp, строка 12 · function

```
TSharedRef<FAvaBroadcastOutputTreeItemDragDropOp> FAvaBroadcastOutputTreeItemDragDropOp::New(const TSharedPtr<IAvaBroadcastOutputTreeItem> & InOutputTreeItem)
```

AST · строки 12–17

```
14 Объявляет — TSharedRef<FAvaBroadcastOutputTreeItemDragDropOp> DragDropOp = MakeShared<FAvaBroadcastOutputTreeItemDragDropOp>();
15 Вызывает DragDropOp->Init(InOutputTreeItem)
16 Возвращает DragDropOp
```

<a id="sym-839162"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.cpp, строка 19 · function

```
bool FAvaBroadcastOutputTreeItemDragDropOp::IsValidToDropInChannel(FName InTargetChannelName) const
```

AST · строки 19–22

```
21 Возвращает OutputTreeItem.IsValid() && OutputTreeItem->IsValidToDropInChannel(InTargetChannelName)
```

<a id="sym-839163"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::OnChannelDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.cpp, строка 24 · function

```
FReply FAvaBroadcastOutputTreeItemDragDropOp::OnChannelDrop(FName InTargetChannelName)
```

AST · строки 24–44

```
26 Если (const TSharedPtr<IAvaBroadcastOutputTreeItem> Item = GetOutputTreeItem())
28   Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
30   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnChannelDrop", "Drop Media Output"));
31   Вызывает Broadcast.Modify()
33   Объявляет — const UMediaOutput* const MediaOutput = Item->AddMediaOutputToChannel(InTargetChannelName, FAvaBroadcastMediaOutputInfo());
34   Если (IsValid(MediaOutput))
36     Возвращает FReply::Handled()
38   Иначе
40     Вызывает Transaction.Cancel()
43 Возвращает FReply::Unhandled()
```

<a id="sym-839164"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.cpp, строка 46 · function

```
void FAvaBroadcastOutputTreeItemDragDropOp::Init(const TSharedPtr<IAvaBroadcastOutputTreeItem> & InOutputTreeItem)
```

AST · строки 46–56

```
48 Записывает в OutputTreeItem значение InOutputTreeItem
49 Записывает в CurrentHoverText значение InOutputTreeItem->GetDisplayName()
50 Записывает в CurrentIconBrush значение InOutputTreeItem->GetIconBrush()
51 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
52 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
54 Вызывает SetupDefaults()
55 Вызывает Construct()
```

<a id="sym-839165"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.h, строка 12 · prototype

```
FAvaBroadcastOutputTreeItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaBroadcastOutputTreeItemDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-839166"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.h, строка 16 · prototype

```
bool FAvaBroadcastOutputTreeItemDragDropOp::IsValidToDropInChannel(FName InTargetChannelName) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839162)

<a id="sym-839167"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::GetOutputTreeItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.h, строка 18 · function

```
TSharedPtr<IAvaBroadcastOutputTreeItem> FAvaBroadcastOutputTreeItemDragDropOp::GetOutputTreeItem() const
```

AST · строки 18–18

```
18 Возвращает OutputTreeItem
```

<a id="sym-839168"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::OnChannelDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.h, строка 20 · prototype

```
FReply FAvaBroadcastOutputTreeItemDragDropOp::OnChannelDrop(FName InTargetChannelName)
```

[Разбор связанной реализации](symbols-0840.md#sym-839163)

<a id="sym-839169"></a>

## FAvaBroadcastOutputTreeItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/DragDropOps/AvaBroadcastOutputTreeItemDragDropOp.h, строка 23 · prototype

```
void FAvaBroadcastOutputTreeItemDragDropOp::Init(const TSharedPtr<IAvaBroadcastOutputTreeItem> & InOutputClassItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839164)

<a id="sym-839170"></a>

## SAvaBroadcastOutputDevices::~SAvaBroadcastOutputDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 13 · function

```
SAvaBroadcastOutputDevices::~SAvaBroadcastOutputDevices()
```

AST · строки 13–19

```
15 Если (UObjectInitialized())
17   Вызывает UAvaMediaEditorSettings::GetMutable().OnSettingChanged().RemoveAll(this)
```

<a id="sym-839171"></a>

## SAvaBroadcastOutputDevices::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 21 · function

```
void SAvaBroadcastOutputDevices::Construct(const FArguments & InArgs,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 21–42

```
23 Записывает в RootItem значение MakeShared<FAvaBroadcastOutputRootItem>()
25 Вызывает SAssignNew(OutputTree, STreeView<FAvaOutputTreeItemPtr>) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SAvaBroadcastOutputDevices::OnGenerateItemRow) .OnGetChildren(this, &SAvaBroadcastOutputDevices::OnGetRowChildren) .OnExpansionChanged(this, &SAvaBroadcastOutputDevices::OnRowExpansionChanged) .TreeItemsSource(&TopLevelItems)
32 Операция — ChildSlot [ OutputTree.ToSharedRef() ]
37 Вызывает RefreshOutputDevices()
39 Записывает в BroadcastChangedHandle значение UAvaBroadcast::Get().AddChangeListener( FOnAvaBroadcastChanged::FDelegate::CreateSP(this, &SAvaBroadcastOutputDevices::OnBroadcastChanged))
41 Вызывает UAvaMediaEditorSettings::GetMutable().OnSettingChanged().AddSP(this, &SAvaBroadcastOutputDevices::OnAvaMediaSettingsChanged)
```

<a id="sym-839172"></a>

## SAvaBroadcastOutputDevices::OnGenerateItemRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 44 · function

```
TSharedRef<ITableRow> SAvaBroadcastOutputDevices::OnGenerateItemRow(FAvaOutputTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 44–61

```
47 Вызывает check(InItem.IsValid())
49 Вызывает InItem->OnCreateDragDropOperation().BindLambda([](const FAvaOutputTreeItemPtr& InItem) { return FAvaBroadcastOutputTreeItemDragDropOp::New(InItem); })
54 Возвращает SNew(STableRow<FAvaOutputTreeItemPtr>, InOwnerTable) .ShowWires(false) .Padding(FMargin(5.f, 5.f)) .OnDragDetected(InItem.ToSharedRef(), &IAvaBroadcastOutputTreeItem::OnDragDetected) [ InItem->GenerateRowWidget().ToSharedRef() ]
```

<a id="sym-839173"></a>

## SAvaBroadcastOutputDevices::OnGenerateItemRow::__anona67d2c980102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 50 · function

```
SAvaBroadcastOutputDevices::OnGenerateItemRow::__anona67d2c980102(const FAvaOutputTreeItemPtr& InItem)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — []
51 Возвращает FAvaBroadcastOutputTreeItemDragDropOp::New(InItem)
```

<a id="sym-839174"></a>

## SAvaBroadcastOutputDevices::OnGetRowChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 63 · function

```
void SAvaBroadcastOutputDevices::OnGetRowChildren(FAvaOutputTreeItemPtr InItem,TArray<FAvaOutputTreeItemPtr> & OutChildren) const
```

AST · строки 63–69

```
65 Если (InItem.IsValid())
67   Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-839175"></a>

## SAvaBroadcastOutputDevices::OnRowExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 71 · function

```
void SAvaBroadcastOutputDevices::OnRowExpansionChanged(FAvaOutputTreeItemPtr InItem,const bool bInIsExpanded)
```

AST · строки 71–83

```
73 Объявляет — const uint32 Hash = ItemHashRecursive(InItem);
75 Если (ItemExpansionStates.Contains(Hash))
77   Записывает в ItemExpansionStates[Hash] значение bInIsExpanded
79 Иначе
81   Вызывает ItemExpansionStates.Add(Hash, bInIsExpanded)
```

<a id="sym-839176"></a>

## SAvaBroadcastOutputDevices::ItemHashRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 85 · function

```
uint32 SAvaBroadcastOutputDevices::ItemHashRecursive(const FAvaOutputTreeItemPtr & InItem) const
```

AST · строки 85–105

```
87 Если (!InItem.IsValid() || InItem->IsA<FAvaBroadcastOutputRootItem>())
89   Возвращает 0
92 Объявляет — const uint32 Hash = GetTypeHash(InItem->GetDisplayName().ToString());
94 Если (const TSharedPtr<FAvaBroadcastOutputTreeItem>& Parent = InItem->GetParent().Pin())
96   Объявляет — const uint32 ParentHash = ItemHashRecursive(Parent);
97   Если (ParentHash != 0)
99     Объявляет — const uint32 CombinedHash = HashCombine(ParentHash, Hash);
100     Возвращает CombinedHash
104 Возвращает Hash
```

<a id="sym-839177"></a>

## SAvaBroadcastOutputDevices::RefreshOutputDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 107 · function

```
void SAvaBroadcastOutputDevices::RefreshOutputDevices()
```

AST · строки 107–119

```
109 Вызывает check(RootItem.IsValid())
112 Объявляет — IAvaBroadcastOutputTreeItem::FRefreshChildrenParams RefreshDevicesParams;
113 Записывает в RefreshDevicesParams.bShowAllMediaOutputClasses значение UAvaMediaEditorSettings::Get().bBroadcastShowAllMediaOutputClasses
114 Вызывает FAvaBroadcastOutputTreeItem::RefreshTree(RootItem, RefreshDevicesParams)
115 Записывает в TopLevelItems значение RootItem->GetChildren()
116 Вызывает OutputTree->RequestTreeRefresh()
118 Вызывает SetExpansionStatesRecursive(RootItem)
```

<a id="sym-839178"></a>

## SAvaBroadcastOutputDevices::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 121 · function

```
void SAvaBroadcastOutputDevices::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

AST · строки 121–127

```
123 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChange::OutputDevices))
125   Вызывает RefreshOutputDevices()
```

<a id="sym-839179"></a>

## SAvaBroadcastOutputDevices::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 129 · function

```
void SAvaBroadcastOutputDevices::OnAvaMediaSettingsChanged(UObject *,FPropertyChangedEvent & InPropertyChangeEvent)
```

AST · строки 129–136

```
131 Объявляет — static const FName BroadcastShowAllMediaOutputClassesName = GET_MEMBER_NAME_CHECKED(UAvaMediaEditorSettings, bBroadcastShowAllMediaOutputClasses);
132 Если (InPropertyChangeEvent.GetPropertyName() == BroadcastShowAllMediaOutputClassesName)
134   Вызывает RefreshOutputDevices()
```

<a id="sym-839180"></a>

## SAvaBroadcastOutputDevices::SetExpansionStatesRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.cpp, строка 138 · function

```
void SAvaBroadcastOutputDevices::SetExpansionStatesRecursive(const FAvaOutputTreeItemPtr & InRootItem)
```

AST · строки 138–158

```
140 Если (!InRootItem.IsValid())
142   Завершает вызов без значения
145 Перебор — for (const FAvaOutputTreeItemPtr& Child : InRootItem->GetChildren())
147   Если (Child.IsValid())
149     Объявляет — const uint32 ChildHash = ItemHashRecursive(Child);
150     Если (ItemExpansionStates.Contains(ChildHash))
152       Вызывает OutputTree->SetItemExpansion(Child, ItemExpansionStates[ChildHash])
155     Вызывает SetExpansionStatesRecursive(Child)
```

<a id="sym-839181"></a>

## SAvaBroadcastOutputDevices::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 18 · function

```
SAvaBroadcastOutputDevices::SLATE_BEGIN_ARGS(SAvaBroadcastOutputDevices)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-839182"></a>

## SAvaBroadcastOutputDevices::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 19 · prototype

```
SAvaBroadcastOutputDevices::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839183"></a>

## SAvaBroadcastOutputDevices::OnGenerateItemRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 24 · prototype

```
TSharedRef<ITableRow> SAvaBroadcastOutputDevices::OnGenerateItemRow(FAvaOutputTreeItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0840.md#sym-839172)

<a id="sym-839184"></a>

## SAvaBroadcastOutputDevices::OnGetRowChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 26 · prototype

```
void SAvaBroadcastOutputDevices::OnGetRowChildren(FAvaOutputTreeItemPtr InItem,TArray<FAvaOutputTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839174)

<a id="sym-839185"></a>

## SAvaBroadcastOutputDevices::OnRowExpansionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 27 · prototype

```
void SAvaBroadcastOutputDevices::OnRowExpansionChanged(FAvaOutputTreeItemPtr InItem,const bool bInIsExpanded)
```

[Разбор связанной реализации](symbols-0840.md#sym-839175)

<a id="sym-839186"></a>

## SAvaBroadcastOutputDevices::RefreshOutputDevices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 29 · prototype

```
void SAvaBroadcastOutputDevices::RefreshOutputDevices()
```

[Разбор связанной реализации](symbols-0840.md#sym-839177)

<a id="sym-839187"></a>

## SAvaBroadcastOutputDevices::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 32 · prototype

```
void SAvaBroadcastOutputDevices::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0840.md#sym-839178)

<a id="sym-839188"></a>

## SAvaBroadcastOutputDevices::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 33 · prototype

```
void SAvaBroadcastOutputDevices::OnAvaMediaSettingsChanged(UObject *,FPropertyChangedEvent & InPropertyChangeEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839179)

<a id="sym-839189"></a>

## SAvaBroadcastOutputDevices::ItemHashRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 35 · prototype

```
uint32 SAvaBroadcastOutputDevices::ItemHashRecursive(const FAvaOutputTreeItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839176)

<a id="sym-839190"></a>

## SAvaBroadcastOutputDevices::SetExpansionStatesRecursive

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/OutputDevices/Slate/SAvaBroadcastOutputDevices.h, строка 36 · prototype

```
void SAvaBroadcastOutputDevices::SetExpansionStatesRecursive(const FAvaOutputTreeItemPtr & InRootItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839180)

<a id="sym-839191"></a>

## FAvaBroadcastChannelsTabFactory::FAvaBroadcastChannelsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.cpp, строка 14 · function

```
FAvaBroadcastChannelsTabFactory::FAvaBroadcastChannelsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 14–24

```
15 Инициализирует — : FAvaBroadcastTabFactory(TabID, InBroadcastEditor)
17 Записывает в TabLabel значение LOCTEXT("BroadcastChannels_TabLabel", "Channels")
18 Записывает в TabIcon значение FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), "AvaMediaEditor.BroadcastIcon")
20 Записывает в bIsSingleton значение true
22 Записывает в ViewMenuDescription значение LOCTEXT("BroadcastChannels_ViewMenu_Desc", "Grid View of the Broadcast Channels")
23 Записывает в ViewMenuTooltip значение LOCTEXT("BroadcastChannels_ViewMenu_ToolTip", "Grid View of the Broadcast Channels")
```

<a id="sym-839192"></a>

## FAvaBroadcastChannelsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.cpp, строка 26 · function

```
TSharedRef<SWidget> FAvaBroadcastChannelsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 26–31

```
28 Объявляет — TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin();
29 Вызывает check(BroadcastEditor.IsValid())
30 Возвращает SNew(SAvaBroadcastChannels, BroadcastEditor)
```

<a id="sym-839193"></a>

## FAvaBroadcastChannelsTabFactory::GetTabIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.cpp, строка 33 · function

```
const FSlateBrush * FAvaBroadcastChannelsTabFactory::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 33–36

```
35 Возвращает IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon().GetIcon()
```

<a id="sym-839194"></a>

## FAvaBroadcastChannelsTabFactory::FAvaBroadcastChannelsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.h, строка 12 · prototype

```
FAvaBroadcastChannelsTabFactory::FAvaBroadcastChannelsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839191)

<a id="sym-839195"></a>

## FAvaBroadcastChannelsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.h, строка 15 · prototype

```
TSharedRef<SWidget> FAvaBroadcastChannelsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839192)

Комментарий исходника

```
~ Begin FWorkflowTabFactory Interface
```

<a id="sym-839196"></a>

## FAvaBroadcastChannelsTabFactory::GetTabIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastChannelsTabFactory.h, строка 16 · prototype

```
const FSlateBrush * FAvaBroadcastChannelsTabFactory::GetTabIcon(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839193)

<a id="sym-839197"></a>

## FAvaBroadcastDetailsTabFactory::FAvaBroadcastDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastDetailsTabFactory.cpp, строка 12 · function

```
FAvaBroadcastDetailsTabFactory::FAvaBroadcastDetailsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaBroadcastTabFactory(TabID, InBroadcastEditor)
15 Записывает в TabLabel значение LOCTEXT("BroadcastDetails_TabLabel", "Details")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("BroadcastDetails_ViewMenu_Desc", "Broadcast Details")
21 Записывает в ViewMenuTooltip значение LOCTEXT("BroadcastDetails_ViewMenu_ToolTip", "Broadcast Details")
```

<a id="sym-839198"></a>

## FAvaBroadcastDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastDetailsTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaBroadcastDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin();
27 Вызывает check(BroadcastEditor.IsValid())
28 Возвращает SNew(SAvaBroadcastDetailsView, BroadcastEditor)
```

<a id="sym-839199"></a>

## FAvaBroadcastDetailsTabFactory::FAvaBroadcastDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastDetailsTabFactory.h, строка 12 · prototype

```
FAvaBroadcastDetailsTabFactory::FAvaBroadcastDetailsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839197)

<a id="sym-839200"></a>

## FAvaBroadcastDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastDetailsTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaBroadcastDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839198)

<a id="sym-839201"></a>

## FAvaBroadcastOutputsTabFactory::FAvaBroadcastOutputsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastOutputsTabFactory.cpp, строка 12 · function

```
FAvaBroadcastOutputsTabFactory::FAvaBroadcastOutputsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaBroadcastTabFactory(TabID, InBroadcastEditor)
15 Записывает в TabLabel значение LOCTEXT("BroadcastOutputList_TabLabel", "Output Devices")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.VirtualProduction")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("BroadcastOutputList_ViewMenu_Desc", "A list of found Media Outputs")
21 Записывает в ViewMenuTooltip значение LOCTEXT("BroadcastOutputList_ViewMenu_ToolTip", "A list of found Media Outputs")
```

<a id="sym-839202"></a>

## FAvaBroadcastOutputsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastOutputsTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaBroadcastOutputsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin();
27 Вызывает check(BroadcastEditor.IsValid())
28 Возвращает SNew(SAvaBroadcastOutputDevices, BroadcastEditor)
```

<a id="sym-839203"></a>

## FAvaBroadcastOutputsTabFactory::FAvaBroadcastOutputsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastOutputsTabFactory.h, строка 12 · prototype

```
FAvaBroadcastOutputsTabFactory::FAvaBroadcastOutputsTabFactory(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839201)

<a id="sym-839204"></a>

## FAvaBroadcastOutputsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastOutputsTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaBroadcastOutputsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839202)

<a id="sym-839205"></a>

## FAvaBroadcastTabFactory::FAvaBroadcastTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastTabFactory.cpp, строка 7 · function

```
FAvaBroadcastTabFactory::FAvaBroadcastTabFactory(const FName & InTabID,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 7–11

```
8 Инициализирует — : FWorkflowTabFactory(InTabID, InBroadcastEditor) , BroadcastEditorWeak(InBroadcastEditor)
10 Пустое тело функции.
```

<a id="sym-839206"></a>

## FAvaBroadcastTabFactory::FAvaBroadcastTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/TabFactories/AvaBroadcastTabFactory.h, строка 14 · prototype

```
FAvaBroadcastTabFactory::FAvaBroadcastTabFactory(const FName & InTabID,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839205)

<a id="sym-839207"></a>

## FAvaPlaybackServerLoggingEntryCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaPlaybackServerLoggingEntryCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FAvaPlaybackServerLoggingEntryCustomization>()
```

<a id="sym-839208"></a>

## FAvaPlaybackServerLoggingEntryCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.cpp, строка 17 · function

```
void FAvaPlaybackServerLoggingEntryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 17–55

```
19 Объявляет — const TSharedPtr<IPropertyHandle> CategoryHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaPlaybackServerLoggingEntry, Category));
20 Объявляет — const TSharedPtr<IPropertyHandle> VerbosityHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaPlaybackServerLoggingEntry, VerbosityLevel));
22 Объявляет — const FMargin PropertyPadding(2.0f, 0.0f, 2.0f, 0.0f);
24 Операция — InHeaderRow .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Center) .MinDesiredWidth(200.f) // Note: Minimum size enough for most log categories so the verbosity is visually aligned. [ CategoryHandle->CreatePropertyValueWidget() ] ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ VerbosityHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-839209"></a>

## FAvaPlaybackServerLoggingEntryCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.cpp, строка 57 · function

```
void FAvaPlaybackServerLoggingEntryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-839210"></a>

## FAvaPlaybackServerLoggingEntryCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.h, строка 10 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaPlaybackServerLoggingEntryCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0840.md#sym-839207)

<a id="sym-839211"></a>

## FAvaPlaybackServerLoggingEntryCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.h, строка 13 · prototype

```
void FAvaPlaybackServerLoggingEntryCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839208)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-839212"></a>

## FAvaPlaybackServerLoggingEntryCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaPlaybackServerLoggingEntryCustomization.h, строка 14 · prototype

```
void FAvaPlaybackServerLoggingEntryCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839209)

<a id="sym-839213"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaSynchronizedEventsFeatureSelectionCustomization::MakeInstance()
```

AST · строки 10–13

```
12 Возвращает MakeShared<FAvaSynchronizedEventsFeatureSelectionCustomization>()
```

<a id="sym-839214"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.cpp, строка 15 · function

```
void FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-839215"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.cpp, строка 20 · function

```
void FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 20–36

```
22 Объявляет — const TSharedPtr<IPropertyHandle> ImplementationHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSynchronizedEventsFeatureSelection, Implementation));
24 Если (ImplementationHandle.IsValid())
26   Операция — InStructBuilder.AddProperty(ImplementationHandle.ToSharedRef()).CustomWidget() .NameContent() [ InStructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SAvaSynchronizedEventsImplementationSelector, ImplementationHandle.ToSharedRef()) ]
```

<a id="sym-839216"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaSynchronizedEventsFeatureSelectionCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0840.md#sym-839213)

<a id="sym-839217"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.h, строка 16 · prototype

```
void FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839214)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-839218"></a>

## FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/AvaSynchronizedEventsFeatureSelectionCustomization.h, строка 17 · prototype

```
void FAvaSynchronizedEventsFeatureSelectionCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839215)

<a id="sym-839219"></a>

## SAvaSynchronizedEventsImplementationSelector::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 10 · function

```
void SAvaSynchronizedEventsImplementationSelector::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 10–29

```
12 Вызывает UpdateItems()
13 Записывает в PropertyHandle значение InPropertyHandle
15 Операция — ChildSlot [ SAssignNew(Combo, SComboBox<FName>) .InitiallySelectedItem(GetItemFromProperty()) .OptionsSource(&Items) .OnGenerateWidget(this, &SAvaSynchronizedEventsImplementationSelector::GenerateWidget) .OnSelectionChanged(this, &SAvaSynchronizedEventsImplementationSelector::HandleSelectionChanged) .OnComboBoxOpening(this, &SAvaSynchronizedEventsImplementationSelector::OnComboBoxOpening) [ SNew(STextBlock) .Text(this, &SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-839220"></a>

## SAvaSynchronizedEventsImplementationSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 31 · function

```
TSharedRef<SWidget> SAvaSynchronizedEventsImplementationSelector::GenerateWidget(FName InItem)
```

AST · строки 31–37

```
33 Возвращает SNew(STextBlock) .Text(GetDisplayTextFromItem(InItem)) .ToolTipText(GetDisplayDescriptionFromItem(InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-839221"></a>

## SAvaSynchronizedEventsImplementationSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 39 · function

```
void SAvaSynchronizedEventsImplementationSelector::HandleSelectionChanged(FName InProposedSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 39–45

```
41 Если (PropertyHandle)
43   Вызывает PropertyHandle->SetValue(InProposedSelection.ToString())
```

<a id="sym-839222"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 47 · function

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromProperty() const
```

AST · строки 47–50

```
49 Возвращает GetDisplayTextFromItem(GetItemFromProperty())
```

<a id="sym-839223"></a>

## SAvaSynchronizedEventsImplementationSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 52 · function

```
void SAvaSynchronizedEventsImplementationSelector::OnComboBoxOpening()
```

AST · строки 52–56

```
54 Вызывает check(Combo.IsValid())
55 Вызывает Combo->SetSelectedItem(GetItemFromProperty())
```

<a id="sym-839224"></a>

## SAvaSynchronizedEventsImplementationSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 58 · function

```
FName SAvaSynchronizedEventsImplementationSelector::GetItemFromProperty() const
```

AST · строки 58–67

```
60 Если (PropertyHandle)
62   Объявляет — FString Value;
63   Вызывает PropertyHandle->GetValue(Value)
64   Возвращает FName(*Value)
66 Возвращает FName()
```

<a id="sym-839225"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 69 · function

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromItem(FName InItem) const
```

AST · строки 69–83

```
71 Если (const IAvaMediaSynchronizedEventsFeature* Implementation = FAvaMediaSynchronizedEventsFeature::FindImplementation(InItem))
73   Если (InItem == UAvaMediaSettings::SynchronizedEventsFeatureSelection_Default)
75     Возвращает FText::Format(INVTEXT("{0} ({1})"), FText::FromName(InItem), Implementation->GetDisplayName())
77   Иначе
79     Возвращает Implementation->GetDisplayName()
82 Возвращает FText::FromName(InItem)
```

<a id="sym-839226"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayDescriptionFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 85 · function

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayDescriptionFromItem(FName InItem) const
```

AST · строки 85–92

```
87 Если (const IAvaMediaSynchronizedEventsFeature* Implementation = FAvaMediaSynchronizedEventsFeature::FindImplementation(InItem))
89   Возвращает Implementation->GetDisplayDescription()
91 Возвращает FText::FromName(InItem)
```

<a id="sym-839227"></a>

## SAvaSynchronizedEventsImplementationSelector::UpdateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 94 · function

```
void SAvaSynchronizedEventsImplementationSelector::UpdateItems()
```

AST · строки 94–104

```
96 Вызывает Items.Reset()
98 Вызывает FAvaMediaSynchronizedEventsFeature::EnumerateImplementations([this](const IAvaMediaSynchronizedEventsFeature* InFeature) { Items.Add(InFeature->GetName()); })
103 Вызывает Items.Add(UAvaMediaSettings::SynchronizedEventsFeatureSelection_Default)
```

<a id="sym-839228"></a>

## SAvaSynchronizedEventsImplementationSelector::UpdateItems::__anonb80400e80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.cpp, строка 99 · function

```
SAvaSynchronizedEventsImplementationSelector::UpdateItems::__anonb80400e80102(const IAvaMediaSynchronizedEventsFeature* InFeature)
```

Лямбда AST · строки 99–101

```
98 Захват лямбды — [this]
100 Вызывает Items.Add(InFeature->GetName())
```

<a id="sym-839229"></a>

## SAvaSynchronizedEventsImplementationSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 13 · function

```
SAvaSynchronizedEventsImplementationSelector::SLATE_BEGIN_ARGS(SAvaSynchronizedEventsImplementationSelector)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-839230"></a>

## SAvaSynchronizedEventsImplementationSelector::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 14 · prototype

```
SAvaSynchronizedEventsImplementationSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839231"></a>

## SAvaSynchronizedEventsImplementationSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 19 · prototype

```
TSharedRef<SWidget> SAvaSynchronizedEventsImplementationSelector::GenerateWidget(FName InItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839220)

<a id="sym-839232"></a>

## SAvaSynchronizedEventsImplementationSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 21 · prototype

```
void SAvaSynchronizedEventsImplementationSelector::HandleSelectionChanged(FName InProposedSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0840.md#sym-839221)

<a id="sym-839233"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 23 · prototype

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromProperty() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839222)

<a id="sym-839234"></a>

## SAvaSynchronizedEventsImplementationSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 25 · prototype

```
void SAvaSynchronizedEventsImplementationSelector::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0840.md#sym-839223)

<a id="sym-839235"></a>

## SAvaSynchronizedEventsImplementationSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 28 · prototype

```
FName SAvaSynchronizedEventsImplementationSelector::GetItemFromProperty() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839224)

<a id="sym-839236"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 30 · prototype

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayTextFromItem(FName InItem) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839225)

<a id="sym-839237"></a>

## SAvaSynchronizedEventsImplementationSelector::GetDisplayDescriptionFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 31 · prototype

```
FText SAvaSynchronizedEventsImplementationSelector::GetDisplayDescriptionFromItem(FName InItem) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839226)

<a id="sym-839238"></a>

## SAvaSynchronizedEventsImplementationSelector::UpdateItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Customization/SAvaSynchronizedEventsImplementationSelector.h, строка 33 · prototype

```
void SAvaSynchronizedEventsImplementationSelector::UpdateItems()
```

[Разбор связанной реализации](symbols-0840.md#sym-839227)

<a id="sym-839239"></a>

## FAvaPlaybackAppMode::FAvaPlaybackAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.cpp, строка 11 · function

```
FAvaPlaybackAppMode::FAvaPlaybackAppMode(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor,const FName & InModeName)
```

AST · строки 11–15

```
12 Инициализирует — : FApplicationMode(InModeName, FAvaPlaybackAppMode::GetLocalizedMode) , PlaybackEditorWeak(InPlaybackEditor)
14 Пустое тело функции.
```

<a id="sym-839240"></a>

## FAvaPlaybackAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.cpp, строка 17 · function

```
void FAvaPlaybackAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 17–21

```
19 Объявляет — TSharedPtr<FAvaPlaybackGraphEditor> PlaybackEditor = PlaybackEditorWeak.Pin();
20 Вызывает PlaybackEditor->PushTabFactories(TabFactories)
```

<a id="sym-839241"></a>

## FAvaPlaybackAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.cpp, строка 23 · function

```
FText FAvaPlaybackAppMode::GetLocalizedMode(const FName InMode)
```

AST · строки 23–37

```
25 Объявляет — static TMap<FName, FText> LocModes;
27 Если (LocModes.Num() == 0)
29   Вызывает LocModes.Add(DefaultMode, LOCTEXT("Playback_DefaultMode", "Default"))
32 Вызывает check(InMode != NAME_None)
33 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
34 Вызывает check(OutDesc)
36 Возвращает *OutDesc
```

<a id="sym-839242"></a>

## FAvaPlaybackAppMode::FAvaPlaybackAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.h, строка 18 · prototype

```
FAvaPlaybackAppMode::FAvaPlaybackAppMode(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor,const FName & InModeName)
```

[Разбор связанной реализации](symbols-0840.md#sym-839239)

<a id="sym-839243"></a>

## FAvaPlaybackAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.h, строка 19 · prototype

```
void FAvaPlaybackAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0840.md#sym-839240)

<a id="sym-839244"></a>

## FAvaPlaybackAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackAppMode.h, строка 23 · prototype

```
FText FAvaPlaybackAppMode::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839241)

<a id="sym-839245"></a>

## FAvaPlaybackDefaultMode::FAvaPlaybackDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackDefaultMode.cpp, строка 12 · function

```
FAvaPlaybackDefaultMode::FAvaPlaybackDefaultMode(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

AST · строки 12–51

```
13 Инициализирует — : FAvaPlaybackAppMode(InPlaybackEditor, FAvaPlaybackAppMode::DefaultMode)
15 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_AvaPlayback", "Motion Design Playback"))
17 Вызывает check(InPlaybackEditor.IsValid())
18 Записывает в TabLayout значение FTabManager::NewLayout("MotionDesignPlaybackEditor_Default_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(FAvaPlaybackEditorGraphTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaPlaybackEditorGraphTabFactory::TabID) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(FAvaPlaybackDetailsTabFactory::TabID, ETabState::OpenedTab) ) ) )
44 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaPlaybackEditorGraphTabFactory>(InPlaybackEditor))
45 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaPlaybackDetailsTabFactory>(InPlaybackEditor))
48 Объявляет — IAvaMediaEditorModule& AvaMediaEditorModule = IAvaMediaEditorModule::Get();
49 Записывает в ToolbarExtender значение AvaMediaEditorModule.GetPlaybackToolBarExtensibilityManager()->GetAllExtenders()
50 Вызывает InPlaybackEditor->ExtendToolBar(ToolbarExtender)
```

<a id="sym-839246"></a>

## FAvaPlaybackDefaultMode::FAvaPlaybackDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AppModes/AvaPlaybackDefaultMode.h, строка 10 · prototype

```
FAvaPlaybackDefaultMode::FAvaPlaybackDefaultMode(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839245)

<a id="sym-839247"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 13 · function

```
FText UAssetDefinition_AvaPlaybackGraph::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AvaMediaEditorPlaybackAction_Name", "Motion Design Playback Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AvaMediaEditorPlaybackAction_Name", "Motion Design Playback Graph")
```

<a id="sym-839248"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 18 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AvaPlaybackGraph::GetAssetClass() const
```

Возвращает результат UAvaPlaybackGraph::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UAvaPlaybackGraph::StaticClass()
```

<a id="sym-839249"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 23 · function

```
FLinearColor UAssetDefinition_AvaPlaybackGraph::GetAssetColor() const
```

AST · строки 23–27

```
25 Объявляет — static const FName PlaybackAssetColorName(TEXT("AvaMediaEditor.AssetColors.Playback"));
26 Возвращает FAvaMediaEditorStyle::Get().GetColor(PlaybackAssetColorName)
```

<a id="sym-839250"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 29 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AvaPlaybackGraph::GetAssetCategories() const
```

AST · строки 29–33

```
31 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Blueprint};
32 Возвращает Categories
```

<a id="sym-839251"></a>

## UAssetDefinition_AvaPlaybackGraph::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 35 · function

```
EAssetCommandResult UAssetDefinition_AvaPlaybackGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 35–51

```
37 Объявляет — EAssetCommandResult CommandResult = EAssetCommandResult::Unhandled;
38 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
40   Перебор — for (UAvaPlaybackGraph* Playback : OpenArgs.LoadObjects<UAvaPlaybackGraph>())
42     Если (Playback)
44       Объявляет — const TSharedRef<FAvaPlaybackGraphEditor> PlaybackEditor = MakeShared<FAvaPlaybackGraphEditor>();
45       Вызывает PlaybackEditor->InitPlaybackEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Playback)
46       Записывает в CommandResult значение EAssetCommandResult::Handled
50 Возвращает CommandResult
```

<a id="sym-839252"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::GetNumSelectedAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 57 · function

```
int32 UE::AvaMediaEditor::PlaybackGraph::Private::GetNumSelectedAssets(const UContentBrowserAssetContextMenuContext * Context)
```

AST · строки 57–68

```
59 Объявляет — int32 NumSelectedAssets = 0;
60 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
62   Если (Asset.IsInstanceOf(ExpectedAssetType::StaticClass()))
64     Операция — ++NumSelectedAssets
67 Возвращает NumSelectedAssets
```

<a id="sym-839253"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::GetNumSelectedPlaybackPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 71 · function

```
int32 UE::AvaMediaEditor::PlaybackGraph::Private::GetNumSelectedPlaybackPlaying(const UContentBrowserAssetContextMenuContext * Context)
```

AST · строки 71–88

```
73 Объявляет — int32 NumPlaying = 0;
74 Перебор — for (const FAssetData& Asset : Context->SelectedAssets)
76   Если (Asset.IsInstanceOf(UAvaPlaybackGraph::StaticClass()))
78     Если (const UAvaPlaybackGraph* Playback = Cast<UAvaPlaybackGraph>(Asset.FastGetAsset(false)))
80       Если (Playback->IsPlaying())
82         Операция — ++NumPlaying
87 Возвращает NumPlaying
```

<a id="sym-839254"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::CanExecutePlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 90 · function

```
bool UE::AvaMediaEditor::PlaybackGraph::Private::CanExecutePlay(const FToolMenuContext & InContext)
```

AST · строки 90–94

```
92 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
93 Возвращает GetNumSelectedAssets<UAvaPlaybackGraph>(Context) > GetNumSelectedPlaybackPlaying(Context)
```

<a id="sym-839255"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::ExecutePlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 96 · function

```
void UE::AvaMediaEditor::PlaybackGraph::Private::ExecutePlay(const FToolMenuContext & InContext)
```

AST · строки 96–107

```
98 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
100 Перебор — for (UAvaPlaybackGraph* Playback : Context->LoadSelectedObjects<UAvaPlaybackGraph>())
102   Если (Playback && !Playback->IsPlaying())
104     Вызывает Playback->Play()
```

<a id="sym-839256"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::CanExecuteStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 109 · function

```
bool UE::AvaMediaEditor::PlaybackGraph::Private::CanExecuteStop(const FToolMenuContext & InContext)
```

AST · строки 109–113

```
111 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
112 Возвращает GetNumSelectedPlaybackPlaying(Context) > 0
```

<a id="sym-839257"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::ExecuteStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 115 · function

```
void UE::AvaMediaEditor::PlaybackGraph::Private::ExecuteStop(const FToolMenuContext & InContext)
```

AST · строки 115–126

```
117 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
119 Перебор — for (UAvaPlaybackGraph* Playback : Context->LoadSelectedObjects<UAvaPlaybackGraph>())
121   Если (Playback && Playback->IsPlaying())
123     Вызывает Playback->Stop(EAvaPlaybackStopOptions::Default)
```

<a id="sym-839258"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 129 · function

```
UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102
```

Лямбда AST · строки 129–160

```
128 Захват лямбды — []
130 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAvaPlaybackGraph::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Play", "Play"); const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_PlayTooltip", "Play"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPlay"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlay); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlay); InSection.AddMenuEntry("MotionDesignPlayback_Play", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Stop", "Stop"); const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_Stop", "Stop"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPause"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStop); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteStop); InSection.AddMenuEntry("MotionDesignPlayback_Stop", Label, ToolTip, Icon, UIAction); } })); }))
```

<a id="sym-839259"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102::__anonfb42d1480202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 131 · function

```
UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102::__anonfb42d1480202()
```

Лямбда AST · строки 131–159

```
130 Захват лямбды — []
132 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
133 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAvaPlaybackGraph::StaticClass());
135 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
136 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Play", "Play"); const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_PlayTooltip", "Play"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPlay"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecutePlay); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlay); InSection.AddMenuEntry("MotionDesignPlayback_Play", Label, ToolTip, Icon, UIAction); } { const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Stop", "Stop"); const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_Stop", "Stop"); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPause"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExecuteStop); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExecuteStop); InSection.AddMenuEntry("MotionDesignPlayback_Stop", Label, ToolTip, Icon, UIAction); } }))
```

<a id="sym-839260"></a>

## UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102::__anonfb42d1480202::__anonfb42d1480302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.cpp, строка 137 · function

```
UE::AvaMediaEditor::PlaybackGraph::Private::__anonfb42d1480102::__anonfb42d1480202::__anonfb42d1480302(FToolMenuSection& InSection)
```

Лямбда AST · строки 137–158

```
136 Захват лямбды — []
139 Объявляет — const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Play", "Play");
140 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_PlayTooltip", "Play");
141 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPlay");
143 Объявляет — FToolUIAction UIAction;
144 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecutePlay)
145 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecutePlay)
146 Вызывает InSection.AddMenuEntry("MotionDesignPlayback_Play", Label, ToolTip, Icon, UIAction)
149 Объявляет — const TAttribute<FText> Label = LOCTEXT("MotionDesignPlayback_Stop", "Stop");
150 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("MotionDesignPlayback_Stop", "Stop");
151 Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "GenericPause");
153 Объявляет — FToolUIAction UIAction;
154 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExecuteStop)
155 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExecuteStop)
156 Вызывает InSection.AddMenuEntry("MotionDesignPlayback_Stop", Label, ToolTip, Icon, UIAction)
```

<a id="sym-839261"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.h, строка 15 · prototype

```
FText UAssetDefinition_AvaPlaybackGraph::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839247)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-839262"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AvaPlaybackGraph::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839248)

<a id="sym-839263"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AvaPlaybackGraph::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839249)

<a id="sym-839264"></a>

## UAssetDefinition_AvaPlaybackGraph::GetAssetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AvaPlaybackGraph::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839250)

<a id="sym-839265"></a>

## UAssetDefinition_AvaPlaybackGraph::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AssetDefinition_AvaPlaybackGraph.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AvaPlaybackGraph::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839251)

<a id="sym-839266"></a>

## FAvaPlaybackCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackCommands.cpp, строка 7 · function

```
void FAvaPlaybackCommands::RegisterCommands()
```

AST · строки 7–19

```
9 Вызывает UI_COMMAND(AddInputPin , "Add Input Pin", "Adds an input pin to the node" , EUserInterfaceActionType::Button , FInputChord())
14 Вызывает UI_COMMAND(RemoveInputPin , "Remove Input Pin" , "Removes an input pin from the node" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-839267"></a>

## FAvaPlaybackCommands::FAvaPlaybackCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackCommands.h, строка 12 · function

```
FAvaPlaybackCommands::FAvaPlaybackCommands()
```

AST · строки 12–17

```
12 Инициализирует — : TCommands<FAvaPlaybackCommands>(TEXT("AvaPlayback") , NSLOCTEXT("MotionDesignPlaybackCommands", "MotionDesignPlaybackCommands", "Motion Design Playback") , NAME_None , FAppStyle::GetAppStyleSetName())
16 Пустое тело функции.
```

<a id="sym-839268"></a>

## FAvaPlaybackCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackCommands.h, строка 20 · prototype

```
void FAvaPlaybackCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839266)

Комментарий исходника

```
Initialize commands
```

<a id="sym-839269"></a>

## FAvaPlaybackGraphEditor::InitPlaybackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 39 · function

```
void FAvaPlaybackGraphEditor::InitPlaybackEditor(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAvaPlaybackGraph * InPlayback)
```

AST · строки 39–66

```
43 Вызывает CacheOverrideNodeClasses()
45 Записывает в PlaybackGraphWeak значение InPlayback
46 Вызывает PlaybackGraphWeak->SetGraphEditor(SharedThis(this))
47 Вызывает PlaybackGraphWeak->CreateGraph()
49 Вызывает CreateDefaultCommands()
50 Вызывает CreateGraphCommands()
52 Объявляет — const FName PlaybackEditorAppName(TEXT("MotionDesignPlaybackEditorApp"));
53 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
54 Объявляет — constexpr bool bCreateDefaultToolbar = true;
56 Вызывает InitAssetEditor(InMode , InitToolkitHost , PlaybackEditorAppName , FTabManager::FLayout::NullLayout , bCreateDefaultStandaloneMenu , bCreateDefaultToolbar , InPlayback)
64 Вызывает RegisterApplicationModes()
65 Вызывает PlaybackGraphWeak->DryRunGraph()
```

<a id="sym-839270"></a>

## FAvaPlaybackGraphEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 68 · function

```
FName FAvaPlaybackGraphEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "AvaPlaybackGraphEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("AvaPlaybackGraphEditor")
```

<a id="sym-839271"></a>

## FAvaPlaybackGraphEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 73 · function

```
FText FAvaPlaybackGraphEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "PlaybackAppLabel", "Motion Design Playback Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает LOCTEXT("PlaybackAppLabel", "Motion Design Playback Editor")
```

<a id="sym-839272"></a>

## FAvaPlaybackGraphEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 78 · function

```
FString FAvaPlaybackGraphEditor::GetWorldCentricTabPrefix() const
```

AST · строки 78–81

```
80 Возвращает LOCTEXT("PlaybackScriptPrefix", "Script ").ToString()
```

<a id="sym-839273"></a>

## FAvaPlaybackGraphEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 83 · function

```
FLinearColor FAvaPlaybackGraphEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.3f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FLinearColor(0.0f, 0.0f, 0.3f, 0.5f)
```

<a id="sym-839274"></a>

## FAvaPlaybackGraphEditor::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 88 · function

```
UAvaPlaybackGraph * FAvaPlaybackGraphEditor::GetPlaybackObject() const
```

Возвращает результат PlaybackGraphWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает PlaybackGraphWeak.Get()
```

<a id="sym-839275"></a>

## FAvaPlaybackGraphEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 93 · function

```
void FAvaPlaybackGraphEditor::ExtendToolBar(TSharedPtr<FExtender> Extender)
```

AST · строки 93–99

```
95 Вызывает Extender->AddToolBarExtension("Asset" , EExtensionHook::After , ToolkitCommands , FToolBarExtensionDelegate::CreateSP(this, &FAvaPlaybackGraphEditor::FillPlayToolBar))
```

<a id="sym-839276"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 101 · function

```
void FAvaPlaybackGraphEditor::FillPlayToolBar(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 101–152

```
103 Объявляет — TWeakObjectPtr<UAvaPlaybackGraph> Playback = GetPlaybackObject();
105 Вызывает ToolBarBuilder.BeginSection(TEXT("Player"))
107 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([Playback] { if (Playback.IsValid()) { Playback->Play(); } }), FCanExecuteAction::CreateLambda([Playback] { return Playback.IsValid() && !Playback->IsPlaying(); })) , NAME_None , LOCTEXT("Play_Label", "Play") , LOCTEXT("Play_ToolTip", "Play") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play") )
124 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([Playback] { if (Playback.IsValid()) { Playback->Stop(EAvaPlaybackStopOptions::ForceImmediate | EAvaPlaybackStopOptions::Unload); } }), FCanExecuteAction::CreateLambda([Playback] { return Playback.IsValid() && Playback->IsPlaying(); })) , NAME_None , LOCTEXT("Stop_Label", "Stop") , LOCTEXT("Stop_ToolTip", "Stop") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
141 Вызывает ToolBarBuilder.EndSection()
143 Вызывает ToolBarBuilder.BeginSection(TEXT("Broadcast"))
145 Вызывает ToolBarBuilder.AddToolBarButton(FExecuteAction::CreateStatic(&FAvaBroadcastEditor::OpenBroadcastEditor) , NAME_None , LOCTEXT("Broadcast_Label", "Broadcast") , LOCTEXT("Broadcast_ToolTip", "Opens the Motion Design Broadcast Editor Window") , TAttribute<FSlateIcon>::Create([]() { return IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon(); }))
151 Вызывает ToolBarBuilder.EndSection()
```

<a id="sym-839277"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 108 · function

```
FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70102
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — [Playback]
109 Если (Playback.IsValid())
111   Вызывает Playback->Play()
```

<a id="sym-839278"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 115 · function

```
FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70202
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [Playback]
116 Возвращает Playback.IsValid() && !Playback->IsPlaying()
```

<a id="sym-839279"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 125 · function

```
FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70302
```

Лямбда AST · строки 125–130

```
124 Захват лямбды — [Playback]
126 Если (Playback.IsValid())
128   Вызывает Playback->Stop(EAvaPlaybackStopOptions::ForceImmediate | EAvaPlaybackStopOptions::Unload)
```

<a id="sym-839280"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 132 · function

```
FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70402
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [Playback]
133 Возвращает Playback.IsValid() && Playback->IsPlaying()
```

<a id="sym-839281"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 149 · function

```
FAvaPlaybackGraphEditor::FillPlayToolBar::__anon5afa32e70502()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — []
149 Возвращает IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon()
```

<a id="sym-839282"></a>

## FAvaPlaybackGraphEditor::CacheOverrideNodeClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 154 · function

```
void FAvaPlaybackGraphEditor::CacheOverrideNodeClasses()
```

AST · строки 154–170

```
156 Если (OverrideNodeClasses.IsEmpty())
158   Перебор — for (UClass* Class : TObjectRange<UClass>())
160     Если (Class->IsChildOf(UAvaPlaybackEditorGraphNode::StaticClass()))
162       Объявляет — const UAvaPlaybackEditorGraphNode* const GraphNode = Cast<UAvaPlaybackEditorGraphNode>(Class->GetDefaultObject());
163       Если (TSubclassOf<UAvaPlaybackNode> PlaybackNodeClass = GraphNode->GetPlaybackNodeClass())
165         Вызывает OverrideNodeClasses.Add(PlaybackNodeClass, Class)
```

<a id="sym-839283"></a>

## FAvaPlaybackGraphEditor::CreateGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 172 · function

```
TSharedRef<SGraphEditor> FAvaPlaybackGraphEditor::CreateGraphEditor()
```

AST · строки 172–194

```
174 Объявляет — UAvaPlaybackGraph* const Playback = GetPlaybackObject();
175 Вызывает check(Playback)
177 Объявляет — FGraphAppearanceInfo AppearanceInfo;
178 Записывает в AppearanceInfo.CornerText значение LOCTEXT("AppearanceCornerText_Playback", "Motion Design PLAYBACK")
180 Объявляет — SGraphEditor::FGraphEditorEvents InEvents;
181 Записывает в InEvents.OnSelectionChanged значение SGraphEditor::FOnSelectionChanged::CreateSP(this, &FAvaPlaybackGraphEditor::OnSelectedNodesChanged)
182 Записывает в InEvents.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &FAvaPlaybackGraphEditor::OnNodeTitleCommitted)
184 Записывает в GraphEditor значение SNew(SGraphEditor) .AdditionalCommands(GraphEditorCommands) .IsEditable(true) .Appearance(AppearanceInfo) .GraphToEdit(Playback->GetGraph()) .GraphEvents(InEvents) .AutoExpandActionMenu(true) .ShowGraphStateOverlay(false)
193 Возвращает GraphEditor.ToSharedRef()
```

<a id="sym-839284"></a>

## FAvaPlaybackGraphEditor::CreatePlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 196 · function

```
UEdGraph * FAvaPlaybackGraphEditor::CreatePlaybackGraph(UAvaPlaybackGraph * InPlayback)
```

AST · строки 196–204

```
198 Объявляет — UAvaPlaybackEditorGraph* NewPlaybackGraph = CastChecked<UAvaPlaybackEditorGraph>(FBlueprintEditorUtils::CreateNewGraph(InPlayback , NAME_None , UAvaPlaybackEditorGraph::StaticClass() , UAvaPlaybackEditorGraphSchema::StaticClass()));
203 Возвращает NewPlaybackGraph
```

<a id="sym-839285"></a>

## FAvaPlaybackGraphEditor::SetupPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 206 · function

```
void FAvaPlaybackGraphEditor::SetupPlaybackNode(UEdGraph * InGraph,UAvaPlaybackNode * InPlaybackNode,bool bSelectNewNode)
```

AST · строки 206–245

```
210 Объявляет — TSubclassOf<UAvaPlaybackEditorGraphNode> NodeClass = UAvaPlaybackEditorGraphNode::StaticClass();
214 Объявляет — UClass* StartingClass = InPlaybackNode->GetClass();
215 Цикл с условием — while (StartingClass && StartingClass->IsChildOf(UAvaPlaybackNode::StaticClass()))
217   Если (TSubclassOf<UAvaPlaybackEditorGraphNode>* const OverrideClass = OverrideNodeClasses.Find(StartingClass))
219     Записывает в NodeClass значение *OverrideClass
220     Выходит из ближайшего цикла или switch — break;
222   Записывает в StartingClass значение StartingClass->GetSuperClass()
225 Если (!NodeClass)
227   Записывает в NodeClass значение UAvaPlaybackEditorGraphNode::StaticClass()
231 Объявляет — UAvaPlaybackEditorGraph* const PlaybackGraph = Cast<UAvaPlaybackEditorGraph>(InGraph);
232 Вызывает check(PlaybackGraph && NodeClass)
234 Объявляет — UAvaPlaybackEditorGraphNode* const Node = PlaybackGraph->CreatePlaybackEditorGraphNode(NodeClass, bSelectNewNode);
235 Вызывает check(Node)
237 Вызывает Node->SetPlaybackNode(InPlaybackNode)
238 Вызывает Node->CreateNewGuid()
239 Вызывает Node->PostPlacedNewNode()
241 Если (Node->Pins.Num() == 0)
243   Вызывает Node->AllocateDefaultPins()
```

<a id="sym-839286"></a>

## FAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 247 · function

```
void FAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes(UAvaPlaybackGraph * InPlayback)
```

AST · строки 247–296

```
249 Объявляет — UEdGraph* const PlaybackGraph = InPlayback->GetGraph();
250 Вызывает check(PlaybackGraph)
252 Объявляет — TArray<UAvaPlaybackNode*> PlaybackNodes;
253 Вызывает PlaybackNodes.Reserve(PlaybackGraph->Nodes.Num())
255 Перебор — for (UEdGraphNode* const EdGraphNode : PlaybackGraph->Nodes)
257   Объявляет — UAvaPlaybackEditorGraphNode* const GraphNode = Cast<UAvaPlaybackEditorGraphNode>(EdGraphNode);
258   Если (GraphNode && GraphNode->GetPlaybackNode())
260     Объявляет — UAvaPlaybackNode* const PlaybackNode = GraphNode->GetPlaybackNode();
263     Объявляет — TArray<UEdGraphPin*> InputPins = GraphNode->GetInputPins();
265     Объявляет — TArray<UAvaPlaybackNode*> ChildNodes;
266     Вызывает ChildNodes.Reserve(InputPins.Num())
268     Перебор — for (UEdGraphPin* const InputPin : InputPins)
270       Если (InputPin->LinkedTo.Num() > 0)
273         Объявляет — UAvaPlaybackEditorGraphNode* GraphChildNode = CastChecked<UAvaPlaybackEditorGraphNode>(InputPin->LinkedTo[0]->GetOwningNode());
274         Вызывает ChildNodes.Add(GraphChildNode->GetPlaybackNode())
276       Иначе
278         Вызывает ChildNodes.AddZeroed()
282     Вызывает PlaybackNode->SetFlags(RF_Transactional)
283     Вызывает PlaybackNode->Modify()
284     Вызывает PlaybackNode->SetChildNodes(MoveTemp(ChildNodes))
286     Вызывает PlaybackNodes.Emplace(PlaybackNode)
290 Вызывает InPlayback->DryRunGraph()
292 Перебор — for (UAvaPlaybackNode* const PlaybackNode : PlaybackNodes)
294   Вызывает PlaybackNode->PostEditChange()
```

<a id="sym-839287"></a>

## FAvaPlaybackGraphEditor::CreateInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 298 · function

```
void FAvaPlaybackGraphEditor::CreateInputPin(UEdGraphNode * InGraphNode)
```

AST · строки 298–301

```
300 Вызывает CastChecked<UAvaPlaybackEditorGraphNode>(InGraphNode)->CreateInputPin()
```

<a id="sym-839288"></a>

## FAvaPlaybackGraphEditor::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 303 · function

```
void FAvaPlaybackGraphEditor::RefreshNode(UEdGraphNode & InNode)
```

AST · строки 303–309

```
305 Если (GraphEditor.IsValid())
307   Вызывает GraphEditor->RefreshNode(InNode)
```

<a id="sym-839289"></a>

## FAvaPlaybackGraphEditor::GetBoundsForSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 311 · function

```
bool FAvaPlaybackGraphEditor::GetBoundsForSelectedNodes(FSlateRect & Rect,float Padding)
```

AST · строки 311–318

```
313 Если (GraphEditor.IsValid())
315   Возвращает GraphEditor->GetBoundsForSelectedNodes(Rect, Padding)
317 Возвращает false
```

<a id="sym-839290"></a>

## FAvaPlaybackGraphEditor::GetSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 320 · function

```
TSet<UObject * > FAvaPlaybackGraphEditor::GetSelectedNodes() const
```

AST · строки 320–327

```
322 Если (GraphEditor.IsValid())
324   Возвращает GraphEditor->GetSelectedNodes()
326 Возвращает TSet<UObject*>()
```

<a id="sym-839291"></a>

## FAvaPlaybackGraphEditor::OnSelectedNodesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 329 · function

```
void FAvaPlaybackGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

AST · строки 329–347

```
331 Объявляет — TArray<UObject*> Selection;
332 Если (NewSelection.Num())
334   Цикл — for (TSet<UObject*>::TConstIterator Iter(NewSelection); Iter; ++Iter)
336     Если (UAvaPlaybackEditorGraphNode* const GraphNode = Cast<UAvaPlaybackEditorGraphNode>(*Iter))
338       Вызывает Selection.Add(GraphNode->GetPlaybackNode())
340     Иначе
342       Вызывает Selection.Add(*Iter)
346 Вызывает OnPlaybackSelectionChanged.Broadcast(Selection)
```

<a id="sym-839292"></a>

## FAvaPlaybackGraphEditor::OnNodeTitleCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 349 · function

```
void FAvaPlaybackGraphEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 349–359

```
353 Если (NodeBeingChanged)
355   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameNode", "Rename Node"));
356   Вызывает NodeBeingChanged->Modify()
357   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-839293"></a>

## FAvaPlaybackGraphEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 361 · function

```
void FAvaPlaybackGraphEditor::RegisterApplicationModes()
```

AST · строки 361–375

```
363 Объявляет — TArray<TSharedRef<FApplicationMode>> ApplicationModes;
364 Объявляет — TSharedPtr<FAvaPlaybackGraphEditor> This = SharedThis(this);
366 Вызывает ApplicationModes.Add(MakeShared<FAvaPlaybackDefaultMode>(This))
369 Перебор — for (const TSharedRef<FApplicationMode>& AppMode : ApplicationModes)
371   Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
374 Вызывает SetCurrentMode(FAvaPlaybackAppMode::DefaultMode)
```

<a id="sym-839294"></a>

## FAvaPlaybackGraphEditor::CreateDefaultCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 377 · function

```
void FAvaPlaybackGraphEditor::CreateDefaultCommands()
```

AST · строки 377–379

```
378 Пустое тело функции.
```

<a id="sym-839295"></a>

## FAvaPlaybackGraphEditor::CreateGraphCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 381 · function

```
void FAvaPlaybackGraphEditor::CreateGraphCommands()
```

AST · строки 381–471

```
383 Записывает в GraphEditorCommands значение MakeShared<FUICommandList>()
385 Объявляет — const FGraphEditorCommandsImpl& GraphCommands = FGraphEditorCommands::Get();
386 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
387 Объявляет — const FAvaPlaybackCommands& PlaybackCommands = FAvaPlaybackCommands::Get();
390 Вызывает GraphEditorCommands->MapAction(PlaybackCommands.AddInputPin, FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::AddInputPin), FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanAddInputPin))
394 Вызывает GraphEditorCommands->MapAction(PlaybackCommands.RemoveInputPin, FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::RemoveInputPin), FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanRemoveInputPin))
399 Вызывает GraphEditorCommands->MapAction(GraphCommands.CreateComment , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CreateComment))
403 Вызывает GraphEditorCommands->MapAction(GenericCommands.SelectAll , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::SelectAllNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanSelectAllNodes) )
408 Вызывает GraphEditorCommands->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::DeleteSelectedNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanDeleteSelectedNodes) )
413 Вызывает GraphEditorCommands->MapAction(GenericCommands.Copy , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CopySelectedNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanCopySelectedNodes) )
418 Вызывает GraphEditorCommands->MapAction(GenericCommands.Cut , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CutSelectedNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanCutSelectedNodes) )
423 Вызывает GraphEditorCommands->MapAction(GenericCommands.Paste , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::PasteNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanPasteNodes) )
428 Вызывает GraphEditorCommands->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::DuplicateSelectedNodes) , FCanExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::CanDuplicateSelectedNodes) )
434 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesTop , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignTop) )
438 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesMiddle , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignMiddle) )
442 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesBottom , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignBottom) )
446 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesLeft , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignLeft) )
450 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesCenter , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignCenter) )
454 Вызывает GraphEditorCommands->MapAction(GraphCommands.AlignNodesRight , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnAlignRight) )
458 Вызывает GraphEditorCommands->MapAction(GraphCommands.StraightenConnections , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnStraightenConnections) )
463 Вызывает GraphEditorCommands->MapAction(GraphCommands.DistributeNodesHorizontally , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnDistributeNodesH) )
467 Вызывает GraphEditorCommands->MapAction(GraphCommands.DistributeNodesVertically , FExecuteAction::CreateSP(this, &FAvaPlaybackGraphEditor::OnDistributeNodesV) )
```

<a id="sym-839296"></a>

## FAvaPlaybackGraphEditor::CanAddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 473 · function

```
bool FAvaPlaybackGraphEditor::CanAddInputPin() const
```

AST · строки 473–476

```
475 Возвращает GetSelectedNodes().Num() == 1
```

<a id="sym-839297"></a>

## FAvaPlaybackGraphEditor::AddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 478 · function

```
void FAvaPlaybackGraphEditor::AddInputPin()
```

AST · строки 478–490

```
480 Объявляет — const TSet<UObject*> SelectedNodes = GetSelectedNodes();
482 Цикл — for (TSet<UObject*>::TConstIterator It(SelectedNodes); It; ++It)
484   Если (UAvaPlaybackEditorGraphNode* SelectedNode = Cast<UAvaPlaybackEditorGraphNode>(*It))
486     Вызывает SelectedNode->AddInputPin()
487     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-839298"></a>

## FAvaPlaybackGraphEditor::CanRemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 492 · function

```
bool FAvaPlaybackGraphEditor::CanRemoveInputPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 492–495

```
494 Возвращает true
```

<a id="sym-839299"></a>

## FAvaPlaybackGraphEditor::RemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 497 · function

```
void FAvaPlaybackGraphEditor::RemoveInputPin()
```

AST · строки 497–510

```
499 Если (GraphEditor.IsValid())
501   Если (UEdGraphPin* const SelectedPin = GraphEditor->GetGraphPinForMenu())
503     Объявляет — UAvaPlaybackEditorGraphNode* const SelectedNode = Cast<UAvaPlaybackEditorGraphNode>(SelectedPin->GetOwningNode());
504     Если (SelectedNode && SelectedNode == SelectedPin->GetOwningNode())
506       Вызывает SelectedNode->RemoveInputPin(SelectedPin)
```

<a id="sym-839300"></a>

## FAvaPlaybackGraphEditor::CreateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 512 · function

```
void FAvaPlaybackGraphEditor::CreateComment()
```

AST · строки 512–519

```
514 Если (GraphEditor.IsValid())
516   Объявляет — FAvaPlaybackAction_NewComment CommentAction;
517   Вызывает CommentAction.PerformAction(GraphEditor->GetCurrentGraph(), nullptr, GraphEditor->GetPasteLocation2f())
```

<a id="sym-839301"></a>

## FAvaPlaybackGraphEditor::SelectAllNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 521 · function

```
void FAvaPlaybackGraphEditor::SelectAllNodes()
```

AST · строки 521–527

```
523 Если (GraphEditor.IsValid())
525   Вызывает GraphEditor->SelectAllNodes()
```

<a id="sym-839302"></a>

## FAvaPlaybackGraphEditor::CanDeleteSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 529 · function

```
bool FAvaPlaybackGraphEditor::CanDeleteSelectedNodes() const
```

AST · строки 529–544

```
531 Объявляет — const TSet<UObject*> SelectedNodes = GetSelectedNodes();
532 Если (SelectedNodes.Num() == 1)
534   Цикл — for (TSet<UObject*>::TConstIterator It(SelectedNodes); It; ++It)
536     Если (Cast<UAvaPlaybackEditorGraphNode_Root>(*It))
539       Возвращает false
543 Возвращает SelectedNodes.Num() > 0
```

<a id="sym-839303"></a>

## FAvaPlaybackGraphEditor::DeleteSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 546 · function

```
void FAvaPlaybackGraphEditor::DeleteSelectedNodes()
```

AST · строки 546–583

```
548 Если (!GraphEditor.IsValid() || !GraphEditor->GetCurrentGraph())
550   Завершает вызов без значения
553 Объявляет — const FScopedTransaction Transaction(LOCTEXT("DeleteSelectedNodes", "Delete Selected Nodes"));
554 Вызывает GraphEditor->GetCurrentGraph()->Modify()
556 Объявляет — const TSet<UObject*> SelectedNodes = GetSelectedNodes();
557 Вызывает GraphEditor->ClearSelectionSet()
559 Вызывает check(PlaybackGraphWeak.IsValid())
560 Цикл — for (TSet<UObject*>::TConstIterator It(SelectedNodes); It; ++It)
562   Объявляет — UEdGraphNode* const Node = CastChecked<UEdGraphNode>(*It);
563   Если (Node->CanUserDeleteNode())
565     Если (UAvaPlaybackEditorGraphNode* const PlaybackGraphNode = Cast<UAvaPlaybackEditorGraphNode>(Node))
567       Объявляет — UAvaPlaybackNode* const NodeToDelete = PlaybackGraphNode->GetPlaybackNode();
568       Вызывает FBlueprintEditorUtils::RemoveNode(nullptr, PlaybackGraphNode, true)
571       Вызывает PlaybackGraphWeak->CompilePlaybackNodesFromGraphNodes()
574       Вызывает PlaybackGraphWeak->RemovePlaybackNode(NodeToDelete)
575       Вызывает PlaybackGraphWeak->MarkPackageDirty()
577     Иначе
579       Вызывает FBlueprintEditorUtils::RemoveNode(nullptr, Node, true)
```

<a id="sym-839304"></a>

## FAvaPlaybackGraphEditor::DeleteSelectedDuplicatableNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 585 · function

```
void FAvaPlaybackGraphEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 585–625

```
587 Если (!GraphEditor.IsValid())
589   Завершает вызов без значения
593 Объявляет — const TSet<UObject*> OldSelectedNodes = GetSelectedNodes();
596 Объявляет — TSet<UObject*> RemainingNodes;
597 Вызывает GraphEditor->ClearSelectionSet()
599 Цикл — for (TSet<UObject*>::TConstIterator Iter(OldSelectedNodes); Iter; ++Iter)
601   Объявляет — UEdGraphNode* const Node = Cast<UEdGraphNode>(*Iter);
602   Если (Node && Node->CanDuplicateNode())
604     Вызывает GraphEditor->SetNodeSelection(Node, true)
606   Иначе
608     Вызывает RemainingNodes.Add(Node)
613 Вызывает DeleteSelectedNodes()
616 Вызывает GraphEditor->ClearSelectionSet()
618 Цикл — for (TSet<UObject*>::TConstIterator Iter(RemainingNodes); Iter; ++Iter)
620   Если (UEdGraphNode* const Node = Cast<UEdGraphNode>(*Iter))
622     Вызывает GraphEditor->SetNodeSelection(Node, true)
```

<a id="sym-839305"></a>

## FAvaPlaybackGraphEditor::CanCopySelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 627 · function

```
bool FAvaPlaybackGraphEditor::CanCopySelectedNodes() const
```

AST · строки 627–643

```
629 Объявляет — const TSet<UObject*> SelectedNodes = GetSelectedNodes();
631 Цикл — for (TSet<UObject*>::TConstIterator Iter(SelectedNodes); Iter; ++Iter)
633   Объявляет — UEdGraphNode* const Node = Cast<UEdGraphNode>(*Iter);
636   Если (Node && Node->CanDuplicateNode())
638     Возвращает true
642 Возвращает false
```

<a id="sym-839306"></a>

## FAvaPlaybackGraphEditor::CopySelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 645 · function

```
void FAvaPlaybackGraphEditor::CopySelectedNodes()
```

AST · строки 645–669

```
648 Объявляет — const TSet<UObject*> SelectedNodes = GetSelectedNodes();
650 Цикл — for (TSet<UObject*>::TConstIterator Iter(SelectedNodes); Iter; ++Iter)
652   Если (UAvaPlaybackEditorGraphNode* const Node = Cast<UAvaPlaybackEditorGraphNode>(*Iter))
654     Вызывает Node->PrepareForCopying()
658 Объявляет — FString ExportedText;
659 Вызывает FEdGraphUtilities::ExportNodesToText(SelectedNodes, ExportedText)
660 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
662 Цикл — for (TSet<UObject*>::TConstIterator Iter(SelectedNodes); Iter; ++Iter)
664   Если (UAvaPlaybackEditorGraphNode* const Node = Cast<UAvaPlaybackEditorGraphNode>(*Iter))
666     Вызывает Node->PostCopyNode()
```

<a id="sym-839307"></a>

## FAvaPlaybackGraphEditor::CanCutSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 671 · function

```
bool FAvaPlaybackGraphEditor::CanCutSelectedNodes() const
```

AST · строки 671–674

```
673 Возвращает CanCopySelectedNodes() && CanDeleteSelectedNodes()
```

<a id="sym-839308"></a>

## FAvaPlaybackGraphEditor::CutSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 676 · function

```
void FAvaPlaybackGraphEditor::CutSelectedNodes()
```

AST · строки 676–681

```
678 Вызывает CopySelectedNodes()
680 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-839309"></a>

## FAvaPlaybackGraphEditor::CanPasteNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 683 · function

```
bool FAvaPlaybackGraphEditor::CanPasteNodes() const
```

AST · строки 683–692

```
685 Если (PlaybackGraphWeak.IsValid() && PlaybackGraphWeak->GetGraph())
687   Объявляет — FString ClipboardContent;
688   Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
689   Возвращает FEdGraphUtilities::CanImportNodesFromText(PlaybackGraphWeak->GetGraph(), ClipboardContent)
691 Возвращает false
```

<a id="sym-839310"></a>

## FAvaPlaybackGraphEditor::PasteNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 694 · function

```
void FAvaPlaybackGraphEditor::PasteNodes()
```

AST · строки 694–700

```
696 Если (GraphEditor.IsValid())
698   Вызывает PasteNodesHere(GraphEditor->GetPasteLocation2f())
```

<a id="sym-839311"></a>

## FAvaPlaybackGraphEditor::PasteNodesHere

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 702 · function

```
void FAvaPlaybackGraphEditor::PasteNodesHere(const FVector2D & Location)
```

AST · строки 702–770

```
704 Если (!GraphEditor.IsValid() || !PlaybackGraphWeak.IsValid() || !PlaybackGraphWeak->GetGraph())
706   Завершает вызов без значения
710 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PasteNodes", "Paste Playback Nodes"));
711 Вызывает PlaybackGraphWeak->GetGraph()->Modify()
712 Вызывает PlaybackGraphWeak->Modify()
715 Вызывает GraphEditor->ClearSelectionSet()
718 Объявляет — FString TextToImport;
719 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
722 Объявляет — TSet<UEdGraphNode*> PastedNodes;
723 Вызывает FEdGraphUtilities::ImportNodesFromText(PlaybackGraphWeak->GetGraph(), TextToImport, /*out*/ PastedNodes)
726 Объявляет — FVector2D AverageNodePosition(0.0f,0.0f);
728 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
730   Объявляет — UEdGraphNode* Node = *It;
731   Обновляет AverageNodePosition.X операцией += с Node->NodePosX
732   Обновляет AverageNodePosition.Y операцией += с Node->NodePosY
735 Если (PastedNodes.Num() > 0)
737   Объявляет — FVector2D::FReal InverseNumNodes = 1.0 / static_cast<FVector2D::FReal>(PastedNodes.Num());
738   Обновляет AverageNodePosition.X операцией *= с InverseNumNodes
739   Обновляет AverageNodePosition.Y операцией *= с InverseNumNodes
742 Цикл — for (TSet<UEdGraphNode*>::TIterator It(PastedNodes); It; ++It)
744   Объявляет — UEdGraphNode* const Node = *It;
745   Если (UAvaPlaybackEditorGraphNode* PlaybackGraphNode = Cast<UAvaPlaybackEditorGraphNode>(Node))
747     Вызывает PlaybackGraphWeak->AddPlaybackNode(PlaybackGraphNode->GetPlaybackNode())
751   Вызывает GraphEditor->SetNodeSelection(Node, true)
753   Записывает в Node->NodePosX значение (Node->NodePosX - AverageNodePosition.X) + Location.X
754   Записывает в Node->NodePosY значение (Node->NodePosY - AverageNodePosition.Y) + Location.Y
756   Вызывает Node->SnapToGrid(SNodePanel::GetSnapGridSize())
759   Вызывает Node->CreateNewGuid()
763 Вызывает PlaybackGraphWeak->CompilePlaybackNodesFromGraphNodes()
766 Вызывает GraphEditor->NotifyGraphChanged()
768 Вызывает PlaybackGraphWeak->PostEditChange()
769 Вызывает PlaybackGraphWeak->MarkPackageDirty()
```

<a id="sym-839312"></a>

## FAvaPlaybackGraphEditor::CanDuplicateSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 772 · function

```
bool FAvaPlaybackGraphEditor::CanDuplicateSelectedNodes() const
```

Возвращает результат CanCopySelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 772–775

```
774 Возвращает CanCopySelectedNodes()
```

<a id="sym-839313"></a>

## FAvaPlaybackGraphEditor::DuplicateSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 777 · function

```
void FAvaPlaybackGraphEditor::DuplicateSelectedNodes()
```

AST · строки 777–781

```
779 Вызывает CopySelectedNodes()
780 Вызывает PasteNodes()
```

<a id="sym-839314"></a>

## FAvaPlaybackGraphEditor::OnAlignTop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 783 · function

```
void FAvaPlaybackGraphEditor::OnAlignTop()
```

AST · строки 783–789

```
785 Если (GraphEditor.IsValid())
787   Вызывает GraphEditor->OnAlignTop()
```

<a id="sym-839315"></a>

## FAvaPlaybackGraphEditor::OnAlignMiddle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 791 · function

```
void FAvaPlaybackGraphEditor::OnAlignMiddle()
```

AST · строки 791–797

```
793 Если (GraphEditor.IsValid())
795   Вызывает GraphEditor->OnAlignMiddle()
```

<a id="sym-839316"></a>

## FAvaPlaybackGraphEditor::OnAlignBottom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 799 · function

```
void FAvaPlaybackGraphEditor::OnAlignBottom()
```

AST · строки 799–805

```
801 Если (GraphEditor.IsValid())
803   Вызывает GraphEditor->OnAlignBottom()
```

<a id="sym-839317"></a>

## FAvaPlaybackGraphEditor::OnAlignLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 807 · function

```
void FAvaPlaybackGraphEditor::OnAlignLeft()
```

AST · строки 807–813

```
809 Если (GraphEditor.IsValid())
811   Вызывает GraphEditor->OnAlignLeft()
```

<a id="sym-839318"></a>

## FAvaPlaybackGraphEditor::OnAlignCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 815 · function

```
void FAvaPlaybackGraphEditor::OnAlignCenter()
```

AST · строки 815–821

```
817 Если (GraphEditor.IsValid())
819   Вызывает GraphEditor->OnAlignCenter()
```

<a id="sym-839319"></a>

## FAvaPlaybackGraphEditor::OnAlignRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 823 · function

```
void FAvaPlaybackGraphEditor::OnAlignRight()
```

AST · строки 823–829

```
825 Если (GraphEditor.IsValid())
827   Вызывает GraphEditor->OnAlignRight()
```

<a id="sym-839320"></a>

## FAvaPlaybackGraphEditor::OnStraightenConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 831 · function

```
void FAvaPlaybackGraphEditor::OnStraightenConnections()
```

AST · строки 831–837

```
833 Если (GraphEditor.IsValid())
835   Вызывает GraphEditor->OnStraightenConnections()
```

<a id="sym-839321"></a>

## FAvaPlaybackGraphEditor::OnDistributeNodesH

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 839 · function

```
void FAvaPlaybackGraphEditor::OnDistributeNodesH()
```

AST · строки 839–845

```
841 Если (GraphEditor.IsValid())
843   Вызывает GraphEditor->OnDistributeNodesH()
```

<a id="sym-839322"></a>

## FAvaPlaybackGraphEditor::OnDistributeNodesV

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.cpp, строка 847 · function

```
void FAvaPlaybackGraphEditor::OnDistributeNodesV()
```

AST · строки 847–853

```
849 Если (GraphEditor.IsValid())
851   Вызывает GraphEditor->OnDistributeNodesV()
```

<a id="sym-839323"></a>

## FAvaPlaybackGraphEditor::InitPlaybackEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 39 · prototype

```
void FAvaPlaybackGraphEditor::InitPlaybackEditor(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UAvaPlaybackGraph * InPlayback)
```

[Разбор связанной реализации](symbols-0840.md#sym-839269)

<a id="sym-839324"></a>

## FAvaPlaybackGraphEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 44 · prototype

```
FName FAvaPlaybackGraphEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839270)

Комментарий исходника

```
~ Begin IToolkit
```

<a id="sym-839325"></a>

## FAvaPlaybackGraphEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 45 · prototype

```
FText FAvaPlaybackGraphEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839271)

<a id="sym-839326"></a>

## FAvaPlaybackGraphEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 46 · prototype

```
FString FAvaPlaybackGraphEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839272)

<a id="sym-839327"></a>

## FAvaPlaybackGraphEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 47 · prototype

```
FLinearColor FAvaPlaybackGraphEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839273)

<a id="sym-839328"></a>

## FAvaPlaybackGraphEditor::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 50 · prototype

```
UAvaPlaybackGraph * FAvaPlaybackGraphEditor::GetPlaybackObject() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839274)

<a id="sym-839329"></a>

## FAvaPlaybackGraphEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 52 · prototype

```
void FAvaPlaybackGraphEditor::ExtendToolBar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0840.md#sym-839275)

<a id="sym-839330"></a>

## FAvaPlaybackGraphEditor::FillPlayToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 53 · prototype

```
void FAvaPlaybackGraphEditor::FillPlayToolBar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0840.md#sym-839276)

<a id="sym-839331"></a>

## FAvaPlaybackGraphEditor::CacheOverrideNodeClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 56 · prototype

```
void FAvaPlaybackGraphEditor::CacheOverrideNodeClasses()
```

[Разбор связанной реализации](symbols-0840.md#sym-839282)

<a id="sym-839332"></a>

## FAvaPlaybackGraphEditor::CreateGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 58 · prototype

```
TSharedRef<SGraphEditor> FAvaPlaybackGraphEditor::CreateGraphEditor()
```

[Разбор связанной реализации](symbols-0840.md#sym-839283)

<a id="sym-839333"></a>

## FAvaPlaybackGraphEditor::CreatePlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 61 · prototype

```
UEdGraph * FAvaPlaybackGraphEditor::CreatePlaybackGraph(UAvaPlaybackGraph * InPlayback)
```

[Разбор связанной реализации](symbols-0840.md#sym-839284)

Комментарий исходника

```
~ Begin IAvaPlaybackGraphEditor
```

<a id="sym-839334"></a>

## FAvaPlaybackGraphEditor::SetupPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 62 · prototype

```
void FAvaPlaybackGraphEditor::SetupPlaybackNode(UEdGraph * InGraph,UAvaPlaybackNode * InPlaybackNode,bool bSelectNewNode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839285)

<a id="sym-839335"></a>

## FAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 63 · prototype

```
void FAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes(UAvaPlaybackGraph * InPlayback)
```

[Разбор связанной реализации](symbols-0840.md#sym-839286)

<a id="sym-839336"></a>

## FAvaPlaybackGraphEditor::CreateInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 64 · prototype

```
void FAvaPlaybackGraphEditor::CreateInputPin(UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839287)

<a id="sym-839337"></a>

## FAvaPlaybackGraphEditor::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 65 · prototype

```
void FAvaPlaybackGraphEditor::RefreshNode(UEdGraphNode & InGraphNode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839288)

<a id="sym-839338"></a>

## FAvaPlaybackGraphEditor::GetBoundsForSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 66 · prototype

```
bool FAvaPlaybackGraphEditor::GetBoundsForSelectedNodes(FSlateRect & Rect,float Padding)
```

[Разбор связанной реализации](symbols-0840.md#sym-839289)

<a id="sym-839339"></a>

## FAvaPlaybackGraphEditor::GetSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 67 · prototype

```
TSet<UObject * > FAvaPlaybackGraphEditor::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839290)

<a id="sym-839340"></a>

## FAvaPlaybackGraphEditor::OnSelectedNodesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 71 · prototype

```
void FAvaPlaybackGraphEditor::OnSelectedNodesChanged(const TSet<UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0840.md#sym-839291)

Комментарий исходника

```
Called when the selection changes in the GraphEditor
```

<a id="sym-839341"></a>

## FAvaPlaybackGraphEditor::OnNodeTitleCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 80 · prototype

```
void FAvaPlaybackGraphEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0840.md#sym-839292)

Комментарий исходника

```
Called when a node's title is committed for a rename

@param	NewText				New title text
@param	CommitInfo			How text was committed
@param	NodeBeingChanged	The node being changed
```

<a id="sym-839342"></a>

## FAvaPlaybackGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 82 · prototype

```
FAvaPlaybackGraphEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlaybackSelectionChanged,const TArray<UObject * > &)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackSelectionChanged,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-839343"></a>

## FAvaPlaybackGraphEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 86 · prototype

```
void FAvaPlaybackGraphEditor::RegisterApplicationModes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839293)

<a id="sym-839344"></a>

## FAvaPlaybackGraphEditor::CreateDefaultCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 88 · prototype

```
void FAvaPlaybackGraphEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839294)

<a id="sym-839345"></a>

## FAvaPlaybackGraphEditor::CreateGraphCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 89 · prototype

```
void FAvaPlaybackGraphEditor::CreateGraphCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839295)

<a id="sym-839346"></a>

## FAvaPlaybackGraphEditor::CanAddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 92 · prototype

```
bool FAvaPlaybackGraphEditor::CanAddInputPin() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839296)

<a id="sym-839347"></a>

## FAvaPlaybackGraphEditor::AddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 93 · prototype

```
void FAvaPlaybackGraphEditor::AddInputPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839297)

<a id="sym-839348"></a>

## FAvaPlaybackGraphEditor::CanRemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 95 · prototype

```
bool FAvaPlaybackGraphEditor::CanRemoveInputPin() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839298)

<a id="sym-839349"></a>

## FAvaPlaybackGraphEditor::RemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 96 · prototype

```
void FAvaPlaybackGraphEditor::RemoveInputPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839299)

<a id="sym-839350"></a>

## FAvaPlaybackGraphEditor::CreateComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 98 · prototype

```
void FAvaPlaybackGraphEditor::CreateComment()
```

[Разбор связанной реализации](symbols-0840.md#sym-839300)

<a id="sym-839351"></a>

## FAvaPlaybackGraphEditor::CanSelectAllNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 100 · function

```
bool FAvaPlaybackGraphEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-839352"></a>

## FAvaPlaybackGraphEditor::SelectAllNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 101 · prototype

```
void FAvaPlaybackGraphEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839301)

<a id="sym-839353"></a>

## FAvaPlaybackGraphEditor::CanDeleteSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 103 · prototype

```
bool FAvaPlaybackGraphEditor::CanDeleteSelectedNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839302)

<a id="sym-839354"></a>

## FAvaPlaybackGraphEditor::DeleteSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 104 · prototype

```
void FAvaPlaybackGraphEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839303)

<a id="sym-839355"></a>

## FAvaPlaybackGraphEditor::DeleteSelectedDuplicatableNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 105 · prototype

```
void FAvaPlaybackGraphEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839304)

<a id="sym-839356"></a>

## FAvaPlaybackGraphEditor::CanCopySelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 107 · prototype

```
bool FAvaPlaybackGraphEditor::CanCopySelectedNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839305)

<a id="sym-839357"></a>

## FAvaPlaybackGraphEditor::CopySelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 108 · prototype

```
void FAvaPlaybackGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839306)

<a id="sym-839358"></a>

## FAvaPlaybackGraphEditor::CanCutSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 110 · prototype

```
bool FAvaPlaybackGraphEditor::CanCutSelectedNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839307)

<a id="sym-839359"></a>

## FAvaPlaybackGraphEditor::CutSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 111 · prototype

```
void FAvaPlaybackGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839308)

<a id="sym-839360"></a>

## FAvaPlaybackGraphEditor::CanPasteNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 113 · prototype

```
bool FAvaPlaybackGraphEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839309)

<a id="sym-839361"></a>

## FAvaPlaybackGraphEditor::PasteNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 114 · prototype

```
void FAvaPlaybackGraphEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839310)

<a id="sym-839362"></a>

## FAvaPlaybackGraphEditor::PasteNodesHere

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 115 · prototype

```
void FAvaPlaybackGraphEditor::PasteNodesHere(const FVector2D & Location)
```

[Разбор связанной реализации](symbols-0840.md#sym-839311)

<a id="sym-839363"></a>

## FAvaPlaybackGraphEditor::CanDuplicateSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 117 · prototype

```
bool FAvaPlaybackGraphEditor::CanDuplicateSelectedNodes() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839312)

<a id="sym-839364"></a>

## FAvaPlaybackGraphEditor::DuplicateSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 118 · prototype

```
void FAvaPlaybackGraphEditor::DuplicateSelectedNodes()
```

[Разбор связанной реализации](symbols-0840.md#sym-839313)

<a id="sym-839365"></a>

## FAvaPlaybackGraphEditor::OnAlignTop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 120 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-0840.md#sym-839314)

<a id="sym-839366"></a>

## FAvaPlaybackGraphEditor::OnAlignMiddle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 121 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0840.md#sym-839315)

<a id="sym-839367"></a>

## FAvaPlaybackGraphEditor::OnAlignBottom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 122 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0840.md#sym-839316)

<a id="sym-839368"></a>

## FAvaPlaybackGraphEditor::OnAlignLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 123 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0840.md#sym-839317)

<a id="sym-839369"></a>

## FAvaPlaybackGraphEditor::OnAlignCenter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 124 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0840.md#sym-839318)

<a id="sym-839370"></a>

## FAvaPlaybackGraphEditor::OnAlignRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 125 · prototype

```
void FAvaPlaybackGraphEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-0840.md#sym-839319)

<a id="sym-839371"></a>

## FAvaPlaybackGraphEditor::OnStraightenConnections

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 127 · prototype

```
void FAvaPlaybackGraphEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0840.md#sym-839320)

<a id="sym-839372"></a>

## FAvaPlaybackGraphEditor::OnDistributeNodesH

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 128 · prototype

```
void FAvaPlaybackGraphEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0840.md#sym-839321)

<a id="sym-839373"></a>

## FAvaPlaybackGraphEditor::OnDistributeNodesV

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphEditor.h, строка 129 · prototype

```
void FAvaPlaybackGraphEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0840.md#sym-839322)

<a id="sym-839374"></a>

## UAvaPlaybackGraphFactory::UAvaPlaybackGraphFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 26 · function

```
UAvaPlaybackGraphFactory::UAvaPlaybackGraphFactory()
```

AST · строки 26–32

```
29 Записывает в bCreateNew значение true
30 Записывает в bEditAfterNew значение true
31 Записывает в SupportedClass значение UAvaPlaybackGraph::StaticClass()
```

<a id="sym-839375"></a>

## UAvaPlaybackGraphFactory::~UAvaPlaybackGraphFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 34 · function

```
UAvaPlaybackGraphFactory::~UAvaPlaybackGraphFactory()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-839376"></a>

## UAvaPlaybackGraphFactory::CanCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 38 · function

```
bool UAvaPlaybackGraphFactory::CanCreateNew() const
```

AST · строки 38–41

```
40 Возвращает UE::AvaMediaEditor::PlaybackGraphFactory::Private::bEnableCreateNewPlaybackGraph
```

<a id="sym-839377"></a>

## UAvaPlaybackGraphFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 43 · function

```
uint32 UAvaPlaybackGraphFactory::GetMenuCategories() const
```

AST · строки 43–47

```
45 Объявляет — const IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
46 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-839378"></a>

## UAvaPlaybackGraphFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 49 · function

```
UObject * UAvaPlaybackGraphFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 49–58

```
52 Объявляет — UAvaPlaybackGraph* Playback = nullptr;
53 Если (ensure(SupportedClass == Class))
55   Записывает в Playback значение NewObject<UAvaPlaybackGraph>(InParent, Name, Flags)
57 Возвращает Playback
```

<a id="sym-839379"></a>

## UAvaPlaybackGraphFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.cpp, строка 60 · function

```
FString UAvaPlaybackGraphFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewPlaybackGraph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("NewPlaybackGraph")
```

<a id="sym-839380"></a>

## UAvaPlaybackGraphFactory::UAvaPlaybackGraphFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.h, строка 15 · prototype

```
UAvaPlaybackGraphFactory::UAvaPlaybackGraphFactory()
```

[Разбор связанной реализации](symbols-0840.md#sym-839374)

<a id="sym-839381"></a>

## UAvaPlaybackGraphFactory::CanCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.h, строка 21 · prototype

```
bool UAvaPlaybackGraphFactory::CanCreateNew() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839376)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-839382"></a>

## UAvaPlaybackGraphFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.h, строка 22 · prototype

```
uint32 UAvaPlaybackGraphFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839377)

<a id="sym-839383"></a>

## UAvaPlaybackGraphFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.h, строка 23 · prototype

```
UObject * UAvaPlaybackGraphFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0840.md#sym-839378)

<a id="sym-839384"></a>

## UAvaPlaybackGraphFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/AvaPlaybackGraphFactory.h, строка 24 · prototype

```
FString UAvaPlaybackGraphFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839379)

<a id="sym-839385"></a>

## SAvaPlaybackDetailsView::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.cpp, строка 9 · function

```
void SAvaPlaybackDetailsView::Construct(const FArguments & InArgs,const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

AST · строки 9–29

```
11 Записывает в PlaybackEditorWeak значение InPlaybackEditor
13 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
15 Объявляет — FDetailsViewArgs DetailsViewArgs;
16 Записывает в DetailsViewArgs.bAllowSearch значение false
17 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
19 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
21 Вызывает InPlaybackEditor->OnPlaybackSelectionChanged.AddRaw(this, &SAvaPlaybackDetailsView::OnPlaybackNodeSelectionChanged)
23 Операция — ChildSlot [ DetailsView.ToSharedRef() ]
28 Вызывает OnPlaybackNodeSelectionChanged({})
```

<a id="sym-839386"></a>

## SAvaPlaybackDetailsView::~SAvaPlaybackDetailsView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.cpp, строка 31 · function

```
SAvaPlaybackDetailsView::~SAvaPlaybackDetailsView()
```

AST · строки 31–37

```
33 Если (TSharedPtr<FAvaPlaybackGraphEditor> PlaybackEditor = PlaybackEditorWeak.Pin())
35   Вызывает PlaybackEditor->OnPlaybackSelectionChanged.RemoveAll(this)
```

<a id="sym-839387"></a>

## SAvaPlaybackDetailsView::OnPlaybackNodeSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.cpp, строка 39 · function

```
void SAvaPlaybackDetailsView::OnPlaybackNodeSelectionChanged(const TArray<UObject * > & InSelectedObjects)
```

Передаёт управление DetailsView->SetObjects с аргументами InSelectedObjects. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает DetailsView->SetObjects(InSelectedObjects)
```

<a id="sym-839388"></a>

## SAvaPlaybackDetailsView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.h, строка 16 · function

```
SAvaPlaybackDetailsView::SLATE_BEGIN_ARGS(SAvaPlaybackDetailsView)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-839389"></a>

## SAvaPlaybackDetailsView::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.h, строка 17 · prototype

```
SAvaPlaybackDetailsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839390"></a>

## SAvaPlaybackDetailsView::OnPlaybackNodeSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/DetailsView/SAvaPlaybackDetailsView.h, строка 22 · prototype

```
void SAvaPlaybackDetailsView::OnPlaybackNodeSelectionChanged(const TArray<UObject * > & InSelectedObjects)
```

[Разбор связанной реализации](symbols-0840.md#sym-839387)

<a id="sym-839391"></a>

## FAvaPlaybackConnectionDrawingPolicyFactory::CreateConnectionPolicy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.cpp, строка 10 · function

```
FConnectionDrawingPolicy * FAvaPlaybackConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

AST · строки 10–28

```
18 Если (Schema->IsA(UAvaPlaybackEditorGraphSchema::StaticClass()))
20   Возвращает new FAvaPlaybackConnectionDrawingPolicy(InBackLayerID , InFrontLayerID , ZoomFactor , InClippingRect , InDrawElements , InGraphObj)
27 Возвращает nullptr
```

<a id="sym-839392"></a>

## FAvaPlaybackConnectionDrawingPolicy::FAvaPlaybackConnectionDrawingPolicy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.cpp, строка 30 · function

```
FAvaPlaybackConnectionDrawingPolicy::FAvaPlaybackConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObject)
```

AST · строки 30–50

```
37 Инициализирует — : FConnectionDrawingPolicy(InBackLayerID, InFrontLayerID, ZoomFactor, InClippingRect, InDrawElements) , GraphObject(InGraphObject)
41 Записывает в ActiveColor значение Settings->TraceAttackColor
42 Записывает в InactiveColor значение Settings->TraceReleaseColor
44 Записывает в ActiveWireThickness значение Settings->TraceAttackWireThickness
45 Записывает в InactiveWireThickness значение Settings->TraceReleaseWireThickness
48 Записывает в ArrowImage значение nullptr
49 Записывает в ArrowRadius значение FVector2D::ZeroVector
```

<a id="sym-839393"></a>

## FAvaPlaybackConnectionDrawingPolicy::DetermineWiringStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.cpp, строка 52 · function

```
void FAvaPlaybackConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

AST · строки 52–106

```
56 Записывает в Params.AssociatedPin1 значение OutputPin
57 Записывает в Params.AssociatedPin2 значение InputPin
60 Вызывает check(OutputPin)
61 Вызывает check(GraphObject)
62 Объявляет — const UEdGraphSchema* const Schema = GraphObject->GetSchema();
64 Записывает в Params.WireColor значение Schema->GetPinTypeColor(OutputPin->PinType)
65 Объявляет — UAvaPlaybackEditorGraph* const Graph = Cast<UAvaPlaybackEditorGraph>(GraphObject);
67 Если (!InputPin || !Graph)
69   Завершает вызов без значения
72 Объявляет — bool bExecuted = false;
74 Объявляет — const UAvaPlaybackGraph* const Playback = Graph->GetPlaybackGraph();
75 Объявляет — const bool bIsPlaying = Playback ? Playback->IsPlaying() : false;
77 Объявляет — UAvaPlaybackEditorGraphNode* const InputNode = Cast<UAvaPlaybackEditorGraphNode>(InputPin->GetOwningNode());
78 Объявляет — UAvaPlaybackEditorGraphNode* const OutputNode = Cast<UAvaPlaybackEditorGraphNode>(OutputPin->GetOwningNode());
80 Если (bIsPlaying && InputNode && OutputNode)
82   Объявляет — const int32 InputIndex = InputNode->GetInputPinIndex(InputPin);
84   Объявляет — const double ChildTickedTime = OutputNode->GetLastTimeTicked();
85   Объявляет — const double ChildTickedTimeFromParent = InputNode->GetChildLastTimeTicked(InputIndex);
86   Объявляет — const double RootTickedTime = Playback->GetRootNode()->GetLastTimeTicked();
87   Объявляет — constexpr float GracePeriod = 0.25f;
89   Если (ChildTickedTime > 0.f && FMath::IsNearlyEqual(ChildTickedTime, RootTickedTime, GracePeriod) // Child Ticked Recently && FMath::IsNearlyEqual(ChildTickedTime, ChildTickedTimeFromParent, GracePeriod))
93     Записывает в bExecuted значение true
94     Записывает в Params.WireThickness значение ActiveWireThickness
95     Записывает в Params.WireColor значение ActiveColor
96     Записывает в Params.bDrawBubbles значение true
100 Если (!bExecuted)
103   Записывает в Params.WireColor значение InactiveColor
104   Записывает в Params.WireThickness значение InactiveWireThickness
```

<a id="sym-839394"></a>

## FAvaPlaybackConnectionDrawingPolicyFactory::~FAvaPlaybackConnectionDrawingPolicyFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.h, строка 12 · function

```
FAvaPlaybackConnectionDrawingPolicyFactory::~FAvaPlaybackConnectionDrawingPolicyFactory()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-839395"></a>

## FAvaPlaybackConnectionDrawingPolicyFactory::CreateConnectionPolicy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.h, строка 17 · prototype

```
FConnectionDrawingPolicy * FAvaPlaybackConnectionDrawingPolicyFactory::CreateConnectionPolicy(const UEdGraphSchema * Schema,int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObj) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839391)

Комментарий исходника

```
FGraphPanelPinConnectionFactory
```

<a id="sym-839396"></a>

## FAvaPlaybackConnectionDrawingPolicy::FTimePair::FTimePair

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.h, строка 37 · function

```
FAvaPlaybackConnectionDrawingPolicy::FTimePair::FTimePair()
```

AST · строки 37–41

```
38 Инициализирует — : PredExecTime(0.0) , ThisExecTime(0.0)
40 Пустое тело функции.
```

<a id="sym-839397"></a>

## FAvaPlaybackConnectionDrawingPolicy::FAvaPlaybackConnectionDrawingPolicy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.h, строка 60 · prototype

```
FAvaPlaybackConnectionDrawingPolicy::FAvaPlaybackConnectionDrawingPolicy(int32 InBackLayerID,int32 InFrontLayerID,float ZoomFactor,const FSlateRect & InClippingRect,FSlateWindowElementList & InDrawElements,UEdGraph * InGraphObject)
```

[Разбор связанной реализации](symbols-0840.md#sym-839392)

<a id="sym-839398"></a>

## FAvaPlaybackConnectionDrawingPolicy::DetermineWiringStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackConnectionDrawingPolicy.h, строка 68 · prototype

```
void FAvaPlaybackConnectionDrawingPolicy::DetermineWiringStyle(UEdGraphPin * OutputPin,UEdGraphPin * InputPin,FConnectionParams & Params)
```

[Разбор связанной реализации](symbols-0840.md#sym-839393)

Комментарий исходника

```
FConnectionDrawingPolicy interface
```

<a id="sym-839399"></a>

## UAvaPlaybackEditorGraph::GetPlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraph.cpp, строка 7 · function

```
UAvaPlaybackGraph * UAvaPlaybackEditorGraph::GetPlaybackGraph() const
```

AST · строки 7–10

```
9 Возвращает CastChecked<UAvaPlaybackGraph>(GetOuter())
```

<a id="sym-839400"></a>

## UAvaPlaybackEditorGraph::CreatePlaybackEditorGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraph.cpp, строка 12 · function

```
UAvaPlaybackEditorGraphNode * UAvaPlaybackEditorGraph::CreatePlaybackEditorGraphNode(TSubclassOf<UAvaPlaybackEditorGraphNode> NewNodeClass,bool bSelectNewNode)
```

AST · строки 12–15

```
14 Возвращает CastChecked<UAvaPlaybackEditorGraphNode>(CreateNode(NewNodeClass, false, bSelectNewNode))
```

<a id="sym-839401"></a>

## UAvaPlaybackEditorGraph::GetPlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraph.h, строка 18 · prototype

```
UAvaPlaybackGraph * UAvaPlaybackEditorGraph::GetPlaybackGraph() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839399)

<a id="sym-839402"></a>

## UAvaPlaybackEditorGraph::CreatePlaybackEditorGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraph.h, строка 20 · prototype

```
UAvaPlaybackEditorGraphNode * UAvaPlaybackEditorGraph::CreatePlaybackEditorGraphNode(TSubclassOf<UAvaPlaybackEditorGraphNode> NewNodeClass,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0840.md#sym-839400)

<a id="sym-839403"></a>

## UAvaPlaybackEditorGraphSchema::GetPlaybackGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 35 · function

```
TSharedPtr<IAvaPlaybackGraphEditor> UAvaPlaybackEditorGraphSchema::GetPlaybackGraphEditor(const UEdGraph * Graph) const
```

AST · строки 35–45

```
37 Если (Graph && Cast<UAvaPlaybackEditorGraph>(Graph))
39   Если (UAvaPlaybackGraph* const Playback = Cast<UAvaPlaybackEditorGraph>(Graph)->GetPlaybackGraph())
41     Возвращает Playback->GetGraphEditor()
44 Возвращает nullptr
```

<a id="sym-839404"></a>

## UAvaPlaybackEditorGraphSchema::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 47 · function

```
void UAvaPlaybackEditorGraphSchema::CompilePlaybackNodesFromGraphNodes(UEdGraphNode & Node) const
```

AST · строки 47–50

```
49 Вызывает CastChecked<UAvaPlaybackEditorGraph>(Node.GetGraph())->GetPlaybackGraph()->CompilePlaybackNodesFromGraphNodes()
```

<a id="sym-839405"></a>

## UAvaPlaybackEditorGraphSchema::ConnectionCausesLoop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 52 · function

```
bool UAvaPlaybackEditorGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

AST · строки 52–75

```
54 Объявляет — UAvaPlaybackEditorGraphNode* const InputNode = Cast<UAvaPlaybackEditorGraphNode>(InputPin->GetOwningNode());
56 Если (InputNode)
59   Объявляет — UAvaPlaybackEditorGraphNode* const OutputNode = CastChecked<UAvaPlaybackEditorGraphNode>(OutputPin->GetOwningNode());
61   Если (OutputNode->GetPlaybackNode())
65     Объявляет — TArray<UAvaPlaybackNode*> Nodes;
66     Вызывает OutputNode->GetPlaybackNode()->GetAllNodes(Nodes)
69     Возвращает Nodes.Contains(InputNode->GetPlaybackNode())
74 Возвращает false
```

<a id="sym-839406"></a>

## UAvaPlaybackEditorGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 77 · function

```
void UAvaPlaybackEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

AST · строки 77–97

```
79 Вызывает GetPlaybackNodeActions(ContextMenuBuilder, true)
80 Вызывает GetCommentAction(ContextMenuBuilder, ContextMenuBuilder.CurrentGraph)
82 Объявляет — bool bCanPasteNodes = false;
83 Если (TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = GetPlaybackGraphEditor(ContextMenuBuilder.CurrentGraph))
85   Записывает в bCanPasteNodes значение GraphEditor->CanPasteNodes()
88 Если (!ContextMenuBuilder.FromPin && bCanPasteNodes)
90   Объявляет — TSharedPtr<FAvaPlaybackAction_PasteNode> NewAction = MakeShared<FAvaPlaybackAction_PasteNode>(FText::GetEmpty() , LOCTEXT("PasteHereAction", "Paste here") , FText::GetEmpty() , 0);
95   Вызывает ContextMenuBuilder.AddAction(NewAction)
```

<a id="sym-839407"></a>

## UAvaPlaybackEditorGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 99 · function

```
void UAvaPlaybackEditorGraphSchema::GetContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 99–110

```
101 Если (Context->Node)
103   Объявляет — const UAvaPlaybackEditorGraphNode* const GraphNode = Cast<const UAvaPlaybackEditorGraphNode>(Context->Node);
105   Объявляет — FToolMenuSection& Section = Menu->AddSection("AvaGraphSchemaNodeActions", LOCTEXT("NodeActionsMenuHeader", "Node Actions"));
106   Вызывает Section.AddMenuEntry(FGraphEditorCommands::Get().BreakNodeLinks)
109 Вызывает Super::GetContextMenuActions(Menu, Context)
```

<a id="sym-839408"></a>

## UAvaPlaybackEditorGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 112 · function

```
void UAvaPlaybackEditorGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

AST · строки 112–119

```
114 Объявляет — UAvaPlaybackGraph* const Playback = CastChecked<UAvaPlaybackEditorGraph>(&Graph)->GetPlaybackGraph();
115 Объявляет — UAvaPlaybackNodeRoot* const RootNode = Playback->ConstructPlaybackNode<UAvaPlaybackNodeRoot>();
116 Вызывает check(RootNode)
118 Вызывает SetNodeMetaData(RootNode->GetGraphNode(), FNodeMetadata::DefaultGraphNode)
```

<a id="sym-839409"></a>

## UAvaPlaybackEditorGraphSchema::CanCreateConnection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 121 · function

```
const FPinConnectionResponse UAvaPlaybackEditorGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

AST · строки 121–167

```
125 Если (PinA->GetOwningNode() == PinB->GetOwningNode())
127   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionSameNode", "Both are on the same node"))
131 Если (PinA->PinType.PinCategory != PinB->PinType.PinCategory)
133   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("IncompatibleCategories", "Pin Types are not Compatible"))
137 Объявляет — const UEdGraphPin* InputPin = nullptr;
138 Объявляет — const UEdGraphPin* OutputPin = nullptr;
140 Если (!CategorizePinsByDirection(PinA, PinB, InputPin, OutputPin))
142   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("IncompatibleDirections", "Directions are not compatible"))
145 Если (ConnectionCausesLoop(InputPin, OutputPin))
147   Возвращает FPinConnectionResponse(CONNECT_RESPONSE_DISALLOW, LOCTEXT("ConnectionLoop", "Connection would cause loop"))
152 Если (InputPin->LinkedTo.Num() > 0)
154   Объявляет — ECanCreateConnectionResponse ReplyBreakOutputs;
155   Если (InputPin == PinA)
157     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_A
159   Иначе
161     Записывает в ReplyBreakOutputs значение CONNECT_RESPONSE_BREAK_OTHERS_B
163   Возвращает FPinConnectionResponse(ReplyBreakOutputs, LOCTEXT("ConnectionReplace", "Replace existing connections"))
166 Возвращает FPinConnectionResponse(CONNECT_RESPONSE_MAKE, TEXT(""))
```

<a id="sym-839410"></a>

## UAvaPlaybackEditorGraphSchema::TryCreateConnection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 169 · function

```
bool UAvaPlaybackEditorGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

AST · строки 169–177

```
171 Если (UEdGraphSchema::TryCreateConnection(PinA, PinB))
173   Вызывает CompilePlaybackNodesFromGraphNodes(*PinA->GetOwningNode())
174   Возвращает true
176 Возвращает false
```

<a id="sym-839411"></a>

## UAvaPlaybackEditorGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 179 · function

```
FLinearColor UAvaPlaybackEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

AST · строки 179–192

```
181 Если (PinType.PinCategory == PC_ChannelFeed)
183   Возвращает FLinearColor::White
186 Если (PinType.PinCategory == PC_Event)
188   Возвращает FLinearColor::White
191 Возвращает Super::GetPinTypeColor(PinType)
```

<a id="sym-839412"></a>

## UAvaPlaybackEditorGraphSchema::ShouldHidePinDefaultValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 194 · function

```
bool UAvaPlaybackEditorGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

Возвращает результат Super::ShouldHidePinDefaultValue с аргументами Pin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает Super::ShouldHidePinDefaultValue(Pin)
```

<a id="sym-839413"></a>

## UAvaPlaybackEditorGraphSchema::BreakNodeLinks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 199 · function

```
void UAvaPlaybackEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

AST · строки 199–203

```
201 Вызывает Super::BreakNodeLinks(TargetNode)
202 Вызывает CompilePlaybackNodesFromGraphNodes(TargetNode)
```

<a id="sym-839414"></a>

## UAvaPlaybackEditorGraphSchema::BreakPinLinks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 205 · function

```
void UAvaPlaybackEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

AST · строки 205–215

```
207 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PlaybackGraph_BreakPinLinks", "Break Pin Links"));
208 Вызывает Super::BreakPinLinks(TargetPin, bSendsNodeNotifcation)
211 Если (bSendsNodeNotifcation)
213   Вызывает CompilePlaybackNodesFromGraphNodes(*TargetPin.GetOwningNode())
```

<a id="sym-839415"></a>

## UAvaPlaybackEditorGraphSchema::GetNodeSelectionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 217 · function

```
int32 UAvaPlaybackEditorGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

Возвращает результат Super::GetNodeSelectionCount с аргументами Graph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает Super::GetNodeSelectionCount(Graph)
```

<a id="sym-839416"></a>

## UAvaPlaybackEditorGraphSchema::GetCreateCommentAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 222 · function

```
TSharedPtr<FEdGraphSchemaAction> UAvaPlaybackEditorGraphSchema::GetCreateCommentAction() const
```

AST · строки 222–225

```
224 Возвращает MakeShared<FAvaPlaybackAction_NewComment>()
```

<a id="sym-839417"></a>

## UAvaPlaybackEditorGraphSchema::CachePlaybackNodeClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 227 · function

```
void UAvaPlaybackEditorGraphSchema::CachePlaybackNodeClasses()
```

AST · строки 227–240

```
229 Если (PlaybackNodeClasses.IsEmpty())
232   Перебор — for (UClass* Class : TObjectRange<UClass>())
234     Если (Class->IsChildOf(UAvaPlaybackNode::StaticClass()) && !Class->HasAnyClassFlags(CLASS_Abstract))
236       Вызывает PlaybackNodeClasses.Add(Class)
```

<a id="sym-839418"></a>

## UAvaPlaybackEditorGraphSchema::GetPlaybackNodeActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 242 · function

```
void UAvaPlaybackEditorGraphSchema::GetPlaybackNodeActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bShowSelectedActions) const
```

AST · строки 242–273

```
244 Вызывает CachePlaybackNodeClasses()
246 Перебор — for (TSubclassOf<UAvaPlaybackNode> PlaybackNodeClass : PlaybackNodeClasses)
248   Объявляет — UAvaPlaybackNode* PlaybackNode = PlaybackNodeClass->GetDefaultObject<UAvaPlaybackNode>();
250   Если (!ActionMenuBuilder.FromPin || ActionMenuBuilder.FromPin->Direction == EGPD_Input || PlaybackNode->GetMaxChildNodes() > 0)
254     Объявляет — const FText NodeTitle = PlaybackNode->GetNodeDisplayNameText();
255     Объявляет — const FText NodeCategory = PlaybackNode->GetNodeCategoryText();
258     Если (!PlaybackNodeClass->IsChildOf(UAvaPlaybackNodeRoot::StaticClass()))
260       Объявляет — FFormatNamedArguments Arguments;
261       Вызывает Arguments.Add(TEXT("Desc"), NodeTitle)
263       Объявляет — TSharedPtr<FAvaPlaybackAction_NewNode> NewNodeAction = MakeShared<FAvaPlaybackAction_NewNode>(NodeCategory , NodeTitle , FText::Format(LOCTEXT("NewPlaybackNodeTooltip", "Adds {Desc} node here"), Arguments) , 0);
268       Вызывает ActionMenuBuilder.AddAction(NewNodeAction)
269       Вызывает NewNodeAction->SetPlaybackNodeClass(PlaybackNodeClass)
```

<a id="sym-839419"></a>

## UAvaPlaybackEditorGraphSchema::GetCommentAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.cpp, строка 275 · function

```
void UAvaPlaybackEditorGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph) const
```

AST · строки 275–286

```
277 Если (!ActionMenuBuilder.FromPin)
279   Объявляет — TSharedPtr<FAvaPlaybackAction_NewComment> NewAction = MakeShared<FAvaPlaybackAction_NewComment>(FText::GetEmpty() , LOCTEXT("AddCommentAction", "Add Comment...") , LOCTEXT("CreateCommentToolTip", "Creates a comment.") , 0);
284   Вызывает ActionMenuBuilder.AddAction(NewAction)
```

<a id="sym-839420"></a>

## UAvaPlaybackEditorGraphSchema::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 41 · prototype

```
void UAvaPlaybackEditorGraphSchema::CompilePlaybackNodesFromGraphNodes(UEdGraphNode & Node) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839404)

<a id="sym-839421"></a>

## UAvaPlaybackEditorGraphSchema::ConnectionCausesLoop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 44 · prototype

```
bool UAvaPlaybackEditorGraphSchema::ConnectionCausesLoop(const UEdGraphPin * InputPin,const UEdGraphPin * OutputPin) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839405)

Комментарий исходника

```
Check whether connecting these pins would cause a loop
```

<a id="sym-839422"></a>

## UAvaPlaybackEditorGraphSchema::GetGraphContextActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 47 · prototype

```
void UAvaPlaybackEditorGraphSchema::GetGraphContextActions(FGraphContextMenuBuilder & ContextMenuBuilder) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839406)

Комментарий исходника

```
~ Begin UEdGraphSchema
```

<a id="sym-839423"></a>

## UAvaPlaybackEditorGraphSchema::GetContextMenuActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 48 · prototype

```
void UAvaPlaybackEditorGraphSchema::GetContextMenuActions(UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839407)

<a id="sym-839424"></a>

## UAvaPlaybackEditorGraphSchema::CreateDefaultNodesForGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 49 · prototype

```
void UAvaPlaybackEditorGraphSchema::CreateDefaultNodesForGraph(UEdGraph & Graph) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839408)

<a id="sym-839425"></a>

## UAvaPlaybackEditorGraphSchema::CanDuplicateGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 50 · function

```
bool UAvaPlaybackEditorGraphSchema::CanDuplicateGraph(UEdGraph * InSourceGraph) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-839426"></a>

## UAvaPlaybackEditorGraphSchema::ShouldAlwaysPurgeOnModification

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 51 · function

```
bool UAvaPlaybackEditorGraphSchema::ShouldAlwaysPurgeOnModification() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-839427"></a>

## UAvaPlaybackEditorGraphSchema::CanCreateConnection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 52 · prototype

```
const FPinConnectionResponse UAvaPlaybackEditorGraphSchema::CanCreateConnection(const UEdGraphPin * PinA,const UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839409)

<a id="sym-839428"></a>

## UAvaPlaybackEditorGraphSchema::TryCreateConnection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 53 · prototype

```
bool UAvaPlaybackEditorGraphSchema::TryCreateConnection(UEdGraphPin * PinA,UEdGraphPin * PinB) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839410)

<a id="sym-839429"></a>

## UAvaPlaybackEditorGraphSchema::GetPinTypeColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 54 · prototype

```
FLinearColor UAvaPlaybackEditorGraphSchema::GetPinTypeColor(const FEdGraphPinType & PinType) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839411)

<a id="sym-839430"></a>

## UAvaPlaybackEditorGraphSchema::ShouldHidePinDefaultValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 55 · prototype

```
bool UAvaPlaybackEditorGraphSchema::ShouldHidePinDefaultValue(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839412)

<a id="sym-839431"></a>

## UAvaPlaybackEditorGraphSchema::BreakNodeLinks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 56 · prototype

```
void UAvaPlaybackEditorGraphSchema::BreakNodeLinks(UEdGraphNode & TargetNode) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839413)

<a id="sym-839432"></a>

## UAvaPlaybackEditorGraphSchema::BreakPinLinks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 57 · prototype

```
void UAvaPlaybackEditorGraphSchema::BreakPinLinks(UEdGraphPin & TargetPin,bool bSendsNodeNotifcation) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839414)

<a id="sym-839433"></a>

## UAvaPlaybackEditorGraphSchema::GetNodeSelectionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 58 · prototype

```
int32 UAvaPlaybackEditorGraphSchema::GetNodeSelectionCount(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839415)

<a id="sym-839434"></a>

## UAvaPlaybackEditorGraphSchema::GetCreateCommentAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 59 · prototype

```
TSharedPtr<FEdGraphSchemaAction> UAvaPlaybackEditorGraphSchema::GetCreateCommentAction() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839416)

<a id="sym-839435"></a>

## UAvaPlaybackEditorGraphSchema::CachePlaybackNodeClasses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 62 · prototype

```
void UAvaPlaybackEditorGraphSchema::CachePlaybackNodeClasses()
```

[Разбор связанной реализации](symbols-0840.md#sym-839417)

<a id="sym-839436"></a>

## UAvaPlaybackEditorGraphSchema::GetPlaybackNodeActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 65 · prototype

```
void UAvaPlaybackEditorGraphSchema::GetPlaybackNodeActions(FGraphActionMenuBuilder & ActionMenuBuilder,bool bShowSelectedActions) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839418)

Комментарий исходника

```
Adds actions for creating every type of Playback Node
```

<a id="sym-839437"></a>

## UAvaPlaybackEditorGraphSchema::GetCommentAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 66 · prototype

```
void UAvaPlaybackEditorGraphSchema::GetCommentAction(FGraphActionMenuBuilder & ActionMenuBuilder,const UEdGraph * CurrentGraph=nullptr) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839419)

<a id="sym-839438"></a>

## UAvaPlaybackEditorGraphSchema::GetPlaybackGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/AvaPlaybackEditorGraphSchema.h, строка 71 · prototype

```
TSharedPtr<IAvaPlaybackGraphEditor> UAvaPlaybackEditorGraphSchema::GetPlaybackGraphEditor(const UEdGraph * Graph) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839403)

<a id="sym-839439"></a>

## UAvaPlaybackEditorGraphNode::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 26 · function

```
UAvaPlaybackGraph * UAvaPlaybackEditorGraphNode::GetPlayback() const
```

AST · строки 26–29

```
28 Возвращает CastChecked<UAvaPlaybackEditorGraph>(GetGraph())->GetPlaybackGraph()
```

<a id="sym-839440"></a>

## UAvaPlaybackEditorGraphNode::SetPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 31 · function

```
void UAvaPlaybackEditorGraphNode::SetPlaybackNode(UAvaPlaybackNode * InPlaybackNode)
```

AST · строки 31–35

```
33 Записывает в PlaybackNode значение InPlaybackNode
34 Вызывает PlaybackNode->SetGraphNode(this)
```

<a id="sym-839441"></a>

## UAvaPlaybackEditorGraphNode::GetLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 37 · function

```
double UAvaPlaybackEditorGraphNode::GetLastTimeTicked()
```

AST · строки 37–40

```
39 Возвращает PlaybackNode ? PlaybackNode->GetLastTimeTicked() : -1.0
```

<a id="sym-839442"></a>

## UAvaPlaybackEditorGraphNode::GetChildLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 42 · function

```
double UAvaPlaybackEditorGraphNode::GetChildLastTimeTicked(int32 ChildIndex) const
```

AST · строки 42–45

```
44 Возвращает PlaybackNode ? PlaybackNode->GetChildLastTimeTicked(ChildIndex) : -1.0
```

<a id="sym-839443"></a>

## UAvaPlaybackEditorGraphNode::CanAddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 47 · function

```
bool UAvaPlaybackEditorGraphNode::CanAddInputPin() const
```

AST · строки 47–58

```
49 Если (PlaybackNode)
52   Возвращает PlaybackNode->GetChildNodes().Num() < PlaybackNode->GetMaxChildNodes()
54 Иначе
56   Возвращает false
```

<a id="sym-839444"></a>

## UAvaPlaybackEditorGraphNode::AddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 60 · function

```
void UAvaPlaybackEditorGraphNode::AddInputPin()
```

AST · строки 60–72

```
62 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PlaybackGraphNodeAddInput", "Add Playback Input"));
63 Вызывает Modify()
64 Вызывает CreateInputPin()
66 Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
67 Вызывает Playback->CompilePlaybackNodesFromGraphNodes()
68 Вызывает Playback->MarkPackageDirty()
71 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-839445"></a>

## UAvaPlaybackEditorGraphNode::CreateInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 74 · function

```
void UAvaPlaybackEditorGraphNode::CreateInputPin()
```

AST · строки 74–92

```
76 Объявляет — const int32 InputIndex = GetInputPinCount();
78 Объявляет — UEdGraphPin* const Pin = CreatePin(EGPD_Input , GetInputPinCategory(InputIndex) , GetInputPinSubCategory(InputIndex) , GetInputPinSubCategoryObject(InputIndex) , GetInputPinName(InputIndex));
84 Вызывает check(Pin)
86 Если (Pin->PinName.IsNone())
89   Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Input"))
90   Записывает в Pin->PinFriendlyName значение FText::FromString(TEXT(" "))
```

<a id="sym-839446"></a>

## UAvaPlaybackEditorGraphNode::RemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 94 · function

```
void UAvaPlaybackEditorGraphNode::RemoveInputPin(UEdGraphPin * InGraphPin)
```

AST · строки 94–121

```
96 Объявляет — const FScopedTransaction Transaction(LOCTEXT("PlaybackGraphNodeRemoveInput", "Remove Playback Input") );
97 Вызывает Modify()
99 Объявляет — const TArray<UEdGraphPin*> InputPins = GetInputPins();
101 Цикл — for (int32 InputIndex = 0; InputIndex < InputPins.Num(); InputIndex++)
103   Если (InGraphPin == InputPins[InputIndex])
105     Вызывает InGraphPin->MarkAsGarbage()
106     Вызывает Pins.Remove(InGraphPin)
109     Вызывает PlaybackNode->Modify()
110     Вызывает PlaybackNode->RemoveChildNode(InputIndex)
111     Выходит из ближайшего цикла или switch — break;
115 Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
116 Вызывает Playback->CompilePlaybackNodesFromGraphNodes()
117 Вызывает Playback->MarkPackageDirty()
120 Вызывает GetGraph()->NotifyGraphChanged()
```

<a id="sym-839447"></a>

## UAvaPlaybackEditorGraphNode::PrepareForCopying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 123 · function

```
void UAvaPlaybackEditorGraphNode::PrepareForCopying()
```

AST · строки 123–130

```
125 Если (PlaybackNode)
128   Вызывает PlaybackNode->Rename(nullptr, this, REN_DontCreateRedirectors)
```

<a id="sym-839448"></a>

## UAvaPlaybackEditorGraphNode::PostPasteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 132 · function

```
void UAvaPlaybackEditorGraphNode::PostPasteNode()
```

AST · строки 132–138

```
134 Если (PlaybackNode)
136   Вызывает PlaybackNode->PostAllocateNode()
```

<a id="sym-839449"></a>

## UAvaPlaybackEditorGraphNode::PostCopyNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 140 · function

```
void UAvaPlaybackEditorGraphNode::PostCopyNode()
```

Передаёт управление ResetPlaybackNodeOwner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает ResetPlaybackNodeOwner()
```

<a id="sym-839450"></a>

## UAvaPlaybackEditorGraphNode::ResetPlaybackNodeOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 145 · function

```
void UAvaPlaybackEditorGraphNode::ResetPlaybackNodeOwner()
```

AST · строки 145–159

```
147 Если (PlaybackNode)
149   Объявляет — UAvaPlaybackGraph* const Playback = GetPlayback();
150   Если (PlaybackNode->GetOuter() != Playback)
153     Вызывает PlaybackNode->Rename(nullptr, Playback, REN_DontCreateRedirectors)
157   Вызывает PlaybackNode->SetGraphNode(this)
```

<a id="sym-839451"></a>

## UAvaPlaybackEditorGraphNode::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 161 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNode::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает UAvaPlaybackNode::StaticClass()
```

<a id="sym-839452"></a>

## UAvaPlaybackEditorGraphNode::CreateInputPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 166 · function

```
void UAvaPlaybackEditorGraphNode::CreateInputPins()
```

AST · строки 166–175

```
168 Если (PlaybackNode)
170   Цикл — for (int32 ChildIndex = 0; ChildIndex < PlaybackNode->GetChildNodes().Num(); ++ChildIndex)
172     Вызывает CreateInputPin()
```

<a id="sym-839453"></a>

## UAvaPlaybackEditorGraphNode::CreateOutputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 177 · function

```
void UAvaPlaybackEditorGraphNode::CreateOutputPin()
```

AST · строки 177–192

```
179 Если (!IsRootNode())
181   Объявляет — UEdGraphPin* const Pin = CreatePin(EGPD_Output , GetOutputPinCategory() , NAME_None);
185   Если (Pin->PinName.IsNone())
188     Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Output"))
189     Записывает в Pin->PinFriendlyName значение FText::FromString(TEXT(" "))
189     Операция — ;
```

<a id="sym-839454"></a>

## UAvaPlaybackEditorGraphNode::IsRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 194 · function

```
bool UAvaPlaybackEditorGraphNode::IsRootNode() const
```

AST · строки 194–197

```
196 Возвращает !!Cast<UAvaPlaybackEditorGraphNode_Root>(this)
```

<a id="sym-839455"></a>

## UAvaPlaybackEditorGraphNode::GetOutputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 199 · function

```
UEdGraphPin * UAvaPlaybackEditorGraphNode::GetOutputPin() const
```

AST · строки 199–209

```
201 Перебор — for (UEdGraphPin* const Pin : Pins)
203   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Output)
205     Возвращает Pin
208 Возвращает nullptr
```

<a id="sym-839456"></a>

## UAvaPlaybackEditorGraphNode::GetInputPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 211 · function

```
TArray<UEdGraphPin * > UAvaPlaybackEditorGraphNode::GetInputPins() const
```

AST · строки 211–227

```
213 Объявляет — TArray<UEdGraphPin*> InputPins;
216 Вызывает InputPins.Reserve(FMath::Max(0, Pins.Num() - 1))
218 Перебор — for (UEdGraphPin* const Pin : Pins)
220   Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
222     Вызывает InputPins.Add(Pin)
226 Возвращает InputPins
```

<a id="sym-839457"></a>

## UAvaPlaybackEditorGraphNode::GetInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 229 · function

```
UEdGraphPin * UAvaPlaybackEditorGraphNode::GetInputPin(int32 InputIndex) const
```

AST · строки 229–240

```
231 Объявляет — TArray<UEdGraphPin*> InputPins = GetInputPins();
233 Если (InputPins.IsValidIndex(InputIndex))
235   Возвращает InputPins[InputIndex]
238 Вызывает checkf(0, TEXT("PlaybackGraphNode::GetInputPin. Index out of Bounds"))
239 Возвращает nullptr
```

<a id="sym-839458"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 242 · function

```
int32 UAvaPlaybackEditorGraphNode::GetInputPinIndex(UEdGraphPin * InInputPin) const
```

AST · строки 242–260

```
244 Если (InInputPin && InInputPin->Direction == EGPD_Input)
246   Объявляет — int32 Index = 0;
247   Перебор — for (const UEdGraphPin* const Pin : Pins)
249     Если (Pin && Pin->Direction == EGPD_Input)
251       Если (Pin == InInputPin)
253         Возвращает Index
255       Операция — ++Index
259 Возвращает INDEX_NONE
```

<a id="sym-839459"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 262 · function

```
int32 UAvaPlaybackEditorGraphNode::GetInputPinCount() const
```

AST · строки 262–265

```
264 Возвращает GetInputPins().Num()
```

<a id="sym-839460"></a>

## UAvaPlaybackEditorGraphNode::InsertNewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 267 · function

```
void UAvaPlaybackEditorGraphNode::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

AST · строки 267–299

```
269 Объявляет — const UAvaPlaybackEditorGraphSchema* const Schema = CastChecked<UAvaPlaybackEditorGraphSchema>(GetSchema());
272 Объявляет — UEdGraphPin* OldLinkedPin = FromPin->LinkedTo[0];
273 Вызывает check(OldLinkedPin)
275 Вызывает FromPin->BreakAllPinLinks()
278 Цикл — for (int32 OutputPinIndex=0; OutputPinIndex < Pins.Num(); OutputPinIndex++)
280   Объявляет — UEdGraphPin* OutputPin = Pins[OutputPinIndex];
281   Вызывает check(OutputPin)
283   Если (Schema->CanCreateConnection(OldLinkedPin, OutputPin).Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE)
285     Если (Schema->TryCreateConnection(OldLinkedPin, OutputPin))
287       Вызывает OutNodeList.Add(OldLinkedPin->GetOwningNode())
288       Вызывает OutNodeList.Add(this)
290     Выходит из ближайшего цикла или switch — break;
294 Если (Schema->TryCreateConnection(FromPin, NewLinkPin))
296   Вызывает OutNodeList.Add(FromPin->GetOwningNode())
297   Вызывает OutNodeList.Add(this)
```

<a id="sym-839461"></a>

## UAvaPlaybackEditorGraphNode::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 301 · function

```
void UAvaPlaybackEditorGraphNode::PostLoad()
```

AST · строки 301–327

```
303 Вызывает Super::PostLoad()
306 Если (PlaybackNode)
308   Вызывает PlaybackNode->SetGraphNode(this)
311 Перебор — for (UEdGraphPin* const Pin : Pins)
313   Если (Pin && Pin->PinName.IsNone())
316     Если (Pin->Direction == EGPD_Input)
318       Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Input"))
320     Иначе
322       Записывает в Pin->PinName значение CreateUniquePinName(TEXT("Output"))
324     Записывает в Pin->PinFriendlyName значение FText::FromString(TEXT(" "))
```

<a id="sym-839462"></a>

## UAvaPlaybackEditorGraphNode::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 329 · function

```
void UAvaPlaybackEditorGraphNode::PostEditImport()
```

AST · строки 329–333

```
331 Вызывает Super::PostEditImport()
332 Вызывает ResetPlaybackNodeOwner()
```

<a id="sym-839463"></a>

## UAvaPlaybackEditorGraphNode::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 335 · function

```
void UAvaPlaybackEditorGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 335–342

```
337 Вызывает Super::PostDuplicate(bDuplicateForPIE)
338 Если (!bDuplicateForPIE)
340   Вызывает CreateNewGuid()
```

<a id="sym-839464"></a>

## UAvaPlaybackEditorGraphNode::GetNodeTitle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 344 · function

```
FText UAvaPlaybackEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 344–351

```
346 Если (PlaybackNode)
348   Возвращает PlaybackNode->GetNodeDisplayNameText()
350 Возвращает Super::GetNodeTitle(TitleType)
```

<a id="sym-839465"></a>

## UAvaPlaybackEditorGraphNode::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 353 · function

```
FText UAvaPlaybackEditorGraphNode::GetTooltipText() const
```

AST · строки 353–360

```
355 Если (PlaybackNode)
357   Возвращает PlaybackNode->GetNodeTooltipText()
359 Возвращает Super::GetTooltipText()
```

<a id="sym-839466"></a>

## UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 362 · function

```
void UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 362–415

```
364 Если (Context->Pin)
367   Если (Context->Pin->Direction == EGPD_Input && PlaybackNode->GetChildNodes().Num() > PlaybackNode->GetMinChildNodes())
369     Объявляет — FToolMenuSection& Section = Menu->AddSection("PlaybackGraphRemovePin" , LOCTEXT("PlaybackGraphRemovePin", "Input Pin Actions"));
371     Вызывает Section.AddMenuEntry(FAvaPlaybackCommands::Get().AddInputPin)
372     Вызывает Section.AddMenuEntry(FAvaPlaybackCommands::Get().RemoveInputPin)
375 Иначе
375   Если (Context->Node)
378     Объявляет — FToolMenuSection& Section = Menu->AddSection("PlaybackGraphNodeEdit");
379     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Delete)
380     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Cut)
381     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Copy)
382     Вызывает Section.AddMenuEntry(FGenericCommands::Get().Duplicate)
383     Вызывает Section.AddSeparator(NAME_None)
387     Объявляет — FToolMenuSection& Section = Menu->AddSection("PlaybackGraphNodeOrganization", LOCTEXT("PlaybackGraphNodeOrganization", "Organization"));
389     Вызывает Section.AddSubMenu("Alignment" , LOCTEXT("AlignmentHeader", "Alignment") , FText::GetEmpty() , FNewToolMenuDelegate::CreateLambda([](UToolMenu* SubMenu) { { FToolMenuSection& SubMenuSection = SubMenu->AddSection("PlaybackGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections); } { FToolMenuSection& SubMenuSection = SubMenu->AddSection("PlaybackGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution")); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally); SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically); } }))
412     Вызывает Section.AddSeparator(NAME_None)
```

<a id="sym-839467"></a>

## UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions::__anon09c106b60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 393 · function

```
UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions::__anon09c106b60102(UToolMenu* SubMenu)
```

Лямбда AST · строки 393–410

```
392 Захват лямбды — []
395 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("PlaybackGraphSchemaAlignment", LOCTEXT("AlignHeader", "Align"));
396 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesTop)
397 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesMiddle)
398 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesBottom)
399 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesLeft)
400 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesCenter)
401 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().AlignNodesRight)
402 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().StraightenConnections)
406 Объявляет — FToolMenuSection& SubMenuSection = SubMenu->AddSection("PlaybackGraphSchemaDistribution", LOCTEXT("DistributionHeader", "Distribution"));
407 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesHorizontally)
408 Вызывает SubMenuSection.AddMenuEntry(FGraphEditorCommands::Get().DistributeNodesVertically)
```

<a id="sym-839468"></a>

## UAvaPlaybackEditorGraphNode::AllocateDefaultPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 417 · function

```
void UAvaPlaybackEditorGraphNode::AllocateDefaultPins()
```

AST · строки 417–422

```
419 Вызывает check(Pins.Num() == 0)
420 Вызывает CreateInputPins()
421 Вызывает CreateOutputPin()
```

<a id="sym-839469"></a>

## UAvaPlaybackEditorGraphNode::ReconstructNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 424 · function

```
void UAvaPlaybackEditorGraphNode::ReconstructNode()
```

AST · строки 424–476

```
427 Цикл — for (int32 PinIndex = 0; PinIndex < Pins.Num(); ++PinIndex)
429   Объявляет — UEdGraphPin* Pin = Pins[PinIndex];
430   Объявляет — TArray<class UEdGraphPin*>& LinkedToRef = Pin->LinkedTo;
431   Цикл — for (int32 LinkIdx=0; LinkIdx < LinkedToRef.Num(); LinkIdx++)
433     Объявляет — UEdGraphPin* OtherPin = LinkedToRef[LinkIdx];
435     Если (!OtherPin->GetOwningNode()->Pins.Contains(OtherPin))
437       Вызывает Pin->LinkedTo.Remove(OtherPin)
443 Объявляет — TArray<UEdGraphPin*> OldInputPins = GetInputPins();
444 Объявляет — UEdGraphPin* OldOutputPin = GetOutputPin();
447 Объявляет — TArray OldPins(Pins);
448 Вызывает Pins.Reset()
451 Вызывает AllocateDefaultPins()
454 Объявляет — TArray<UEdGraphPin*> NewInputPins = GetInputPins();
455 Объявляет — UEdGraphPin* NewOutputPin = GetOutputPin();
457 Цикл — for (int32 PinIndex = 0; PinIndex < OldInputPins.Num(); ++PinIndex)
459   Если (PinIndex < NewInputPins.Num())
461     Вызывает NewInputPins[PinIndex]->MovePersistentDataFromOldPin(*OldInputPins[PinIndex])
465 Если (OldOutputPin)
467   Вызывает NewOutputPin->MovePersistentDataFromOldPin(*OldOutputPin)
471 Перебор — for (UEdGraphPin* OldPin : OldPins)
473   Вызывает OldPin->Modify()
474   Вызывает UEdGraphNode::DestroyPin(OldPin)
```

<a id="sym-839470"></a>

## UAvaPlaybackEditorGraphNode::AutowireNewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 478 · function

```
void UAvaPlaybackEditorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

AST · строки 478–517

```
480 Если (FromPin)
482   Объявляет — const UAvaPlaybackEditorGraphSchema* const Schema = CastChecked<UAvaPlaybackEditorGraphSchema>(GetSchema());
483   Объявляет — TSet<UEdGraphNode*> NodeList;
486   Цикл — for (int32 Index = 0; Index < Pins.Num(); ++Index)
488     Объявляет — UEdGraphPin* Pin = Pins[Index];
489     Вызывает check(Pin)
491     Объявляет — FPinConnectionResponse Response = Schema->CanCreateConnection(FromPin, Pin);
493     Если (Response.Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_MAKE)
495       Если (Schema->TryCreateConnection(FromPin, Pin))
497         Вызывает NodeList.Add(FromPin->GetOwningNode())
498         Вызывает NodeList.Add(this)
500       Выходит из ближайшего цикла или switch — break;
503     Если (Response.Response == ECanCreateConnectionResponse::CONNECT_RESPONSE_BREAK_OTHERS_A)
505       Вызывает InsertNewNode(FromPin, Pin, NodeList)
506       Выходит из ближайшего цикла или switch — break;
511   Цикл — for (TSet<UEdGraphNode*>::TConstIterator It = NodeList.CreateConstIterator(); It; ++It)
513     Объявляет — UEdGraphNode* Node = *It;
514     Вызывает Node->NodeConnectionListChanged()
```

<a id="sym-839471"></a>

## UAvaPlaybackEditorGraphNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 519 · function

```
bool UAvaPlaybackEditorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

AST · строки 519–522

```
521 Возвращает Schema->IsA(UAvaPlaybackEditorGraphSchema::StaticClass())
```

<a id="sym-839472"></a>

## UAvaPlaybackEditorGraphNode::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 524 · function

```
FLinearColor UAvaPlaybackEditorGraphNode::GetNodeTitleColor() const
```

AST · строки 524–527

```
526 Возвращает UAvaMediaEditorSettings::Get().PlaybackDefaultNodeColor
```

<a id="sym-839473"></a>

## UAvaPlaybackEditorGraphNode::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 529 · function

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SAvaPlaybackEditorGraphNode, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–532

```
531 Возвращает SNew(SAvaPlaybackEditorGraphNode, this)
```

<a id="sym-839474"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 534 · function

```
FName UAvaPlaybackEditorGraphNode::GetInputPinName(int32 InputPinIndex) const
```

AST · строки 534–541

```
536 Если (PlaybackNode)
538   Возвращает PlaybackNode->GetInputPinName(InputPinIndex)
540 Возвращает NAME_None
```

<a id="sym-839475"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 543 · function

```
FName UAvaPlaybackEditorGraphNode::GetInputPinCategory(int32 InputPinIndex) const
```

AST · строки 543–546

```
545 Возвращает UAvaPlaybackEditorGraphSchema::PC_ChannelFeed
```

<a id="sym-839476"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinSubCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 548 · function

```
FName UAvaPlaybackEditorGraphNode::GetInputPinSubCategory(int32 InputPinIndex) const
```

AST · строки 548–551

```
550 Возвращает NAME_None
```

<a id="sym-839477"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinSubCategoryObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 553 · function

```
UObject * UAvaPlaybackEditorGraphNode::GetInputPinSubCategoryObject(int32 InputPinIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 553–556

```
555 Возвращает nullptr
```

<a id="sym-839478"></a>

## UAvaPlaybackEditorGraphNode::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.cpp, строка 558 · function

```
FName UAvaPlaybackEditorGraphNode::GetOutputPinCategory() const
```

AST · строки 558–561

```
560 Возвращает UAvaPlaybackEditorGraphSchema::PC_ChannelFeed
```

<a id="sym-839479"></a>

## UAvaPlaybackEditorGraphNode::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 30 · prototype

```
UAvaPlaybackGraph * UAvaPlaybackEditorGraphNode::GetPlayback() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839439)

<a id="sym-839480"></a>

## UAvaPlaybackEditorGraphNode::SetPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 32 · prototype

```
void UAvaPlaybackEditorGraphNode::SetPlaybackNode(UAvaPlaybackNode * InPlaybackNode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839440)

<a id="sym-839481"></a>

## UAvaPlaybackEditorGraphNode::GetLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 34 · prototype

```
double UAvaPlaybackEditorGraphNode::GetLastTimeTicked()
```

[Разбор связанной реализации](symbols-0840.md#sym-839441)

<a id="sym-839482"></a>

## UAvaPlaybackEditorGraphNode::GetChildLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 35 · prototype

```
double UAvaPlaybackEditorGraphNode::GetChildLastTimeTicked(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839442)

<a id="sym-839483"></a>

## UAvaPlaybackEditorGraphNode::CanAddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 37 · prototype

```
bool UAvaPlaybackEditorGraphNode::CanAddInputPin() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839443)

<a id="sym-839484"></a>

## UAvaPlaybackEditorGraphNode::AddInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 38 · prototype

```
void UAvaPlaybackEditorGraphNode::AddInputPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839444)

<a id="sym-839485"></a>

## UAvaPlaybackEditorGraphNode::CreateInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 39 · prototype

```
void UAvaPlaybackEditorGraphNode::CreateInputPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839445)

<a id="sym-839486"></a>

## UAvaPlaybackEditorGraphNode::RemoveInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 41 · prototype

```
void UAvaPlaybackEditorGraphNode::RemoveInputPin(UEdGraphPin * InGraphPin)
```

[Разбор связанной реализации](symbols-0840.md#sym-839446)

<a id="sym-839487"></a>

## UAvaPlaybackEditorGraphNode::PrepareForCopying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 44 · prototype

```
void UAvaPlaybackEditorGraphNode::PrepareForCopying()
```

[Разбор связанной реализации](symbols-0840.md#sym-839447)

Комментарий исходника

```
~ Begin UEdGraphNode interface
```

<a id="sym-839488"></a>

## UAvaPlaybackEditorGraphNode::PostPasteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 45 · prototype

```
void UAvaPlaybackEditorGraphNode::PostPasteNode()
```

[Разбор связанной реализации](symbols-0840.md#sym-839448)

<a id="sym-839489"></a>

## UAvaPlaybackEditorGraphNode::PostCopyNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 48 · prototype

```
void UAvaPlaybackEditorGraphNode::PostCopyNode()
```

[Разбор связанной реализации](symbols-0840.md#sym-839449)

<a id="sym-839490"></a>

## UAvaPlaybackEditorGraphNode::ResetPlaybackNodeOwner

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 51 · prototype

```
void UAvaPlaybackEditorGraphNode::ResetPlaybackNodeOwner()
```

[Разбор связанной реализации](symbols-0840.md#sym-839450)

Комментарий исходника

```
Make sure the PlaybackNode is owned by the Playback Object
```

<a id="sym-839491"></a>

## UAvaPlaybackEditorGraphNode::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 54 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839451)

Комментарий исходника

```
Return which Playback Node this Graph Node should Represent
```

<a id="sym-839492"></a>

## UAvaPlaybackEditorGraphNode::GetPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 56 · function

```
UAvaPlaybackNode * UAvaPlaybackEditorGraphNode::GetPlaybackNode() const
```

AST · строки 56–59

```
58 Возвращает PlaybackNode
```

<a id="sym-839493"></a>

## UAvaPlaybackEditorGraphNode::CreateInputPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 63 · prototype

```
void UAvaPlaybackEditorGraphNode::CreateInputPins()
```

[Разбор связанной реализации](symbols-0840.md#sym-839452)

Комментарий исходника

```
Create all of the input pins required
```

<a id="sym-839494"></a>

## UAvaPlaybackEditorGraphNode::CreateOutputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 64 · prototype

```
void UAvaPlaybackEditorGraphNode::CreateOutputPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839453)

<a id="sym-839495"></a>

## UAvaPlaybackEditorGraphNode::IsRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 68 · prototype

```
bool UAvaPlaybackEditorGraphNode::IsRootNode() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839454)

Комментарий исходника

```
Is this the non-deletable root node
```

<a id="sym-839496"></a>

## UAvaPlaybackEditorGraphNode::GetOutputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 70 · prototype

```
UEdGraphPin * UAvaPlaybackEditorGraphNode::GetOutputPin() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839455)

<a id="sym-839497"></a>

## UAvaPlaybackEditorGraphNode::GetInputPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 71 · prototype

```
TArray<UEdGraphPin * > UAvaPlaybackEditorGraphNode::GetInputPins() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839456)

<a id="sym-839498"></a>

## UAvaPlaybackEditorGraphNode::GetInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 73 · prototype

```
UEdGraphPin * UAvaPlaybackEditorGraphNode::GetInputPin(int32 InputIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839457)

<a id="sym-839499"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 74 · prototype

```
int32 UAvaPlaybackEditorGraphNode::GetInputPinIndex(UEdGraphPin * InInputPin) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839458)

<a id="sym-839500"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 75 · prototype

```
int32 UAvaPlaybackEditorGraphNode::GetInputPinCount() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839459)

<a id="sym-839501"></a>

## UAvaPlaybackEditorGraphNode::InsertNewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 84 · prototype

```
void UAvaPlaybackEditorGraphNode::InsertNewNode(UEdGraphPin * FromPin,UEdGraphPin * NewLinkPin,TSet<UEdGraphNode * > & OutNodeList)
```

[Разбор связанной реализации](symbols-0840.md#sym-839460)

Комментарий исходника

```
Handles inserting the node between the FromPin and what the FromPin was original connected to

@param FromPin			The pin this node is being spawned from
@param NewLinkPin		The new pin the FromPin will connect to
@param OutNodeList		Any nodes that are modified will get added to this list for notification purposes
```

<a id="sym-839502"></a>

## UAvaPlaybackEditorGraphNode::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 87 · prototype

```
void UAvaPlaybackEditorGraphNode::PostLoad()
```

[Разбор связанной реализации](symbols-0840.md#sym-839461)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-839503"></a>

## UAvaPlaybackEditorGraphNode::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 88 · prototype

```
void UAvaPlaybackEditorGraphNode::PostEditImport()
```

[Разбор связанной реализации](symbols-0840.md#sym-839462)

<a id="sym-839504"></a>

## UAvaPlaybackEditorGraphNode::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 89 · prototype

```
void UAvaPlaybackEditorGraphNode::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0840.md#sym-839463)

<a id="sym-839505"></a>

## UAvaPlaybackEditorGraphNode::GetNodeTitle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 93 · prototype

```
FText UAvaPlaybackEditorGraphNode::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839464)

Комментарий исходника

```
~ Begin UEdGraphNode
```

<a id="sym-839506"></a>

## UAvaPlaybackEditorGraphNode::GetTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 94 · prototype

```
FText UAvaPlaybackEditorGraphNode::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839465)

<a id="sym-839507"></a>

## UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 95 · prototype

```
void UAvaPlaybackEditorGraphNode::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839466)

<a id="sym-839508"></a>

## UAvaPlaybackEditorGraphNode::AllocateDefaultPins

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 96 · prototype

```
void UAvaPlaybackEditorGraphNode::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0840.md#sym-839468)

<a id="sym-839509"></a>

## UAvaPlaybackEditorGraphNode::ReconstructNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 97 · prototype

```
void UAvaPlaybackEditorGraphNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0840.md#sym-839469)

<a id="sym-839510"></a>

## UAvaPlaybackEditorGraphNode::AutowireNewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 98 · prototype

```
void UAvaPlaybackEditorGraphNode::AutowireNewNode(UEdGraphPin * FromPin)
```

[Разбор связанной реализации](symbols-0840.md#sym-839470)

<a id="sym-839511"></a>

## UAvaPlaybackEditorGraphNode::CanCreateUnderSpecifiedSchema

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 99 · prototype

```
bool UAvaPlaybackEditorGraphNode::CanCreateUnderSpecifiedSchema(const UEdGraphSchema * Schema) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839471)

<a id="sym-839512"></a>

## UAvaPlaybackEditorGraphNode::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 100 · prototype

```
FLinearColor UAvaPlaybackEditorGraphNode::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839472)

<a id="sym-839513"></a>

## UAvaPlaybackEditorGraphNode::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 101 · prototype

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839473)

<a id="sym-839514"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 104 · prototype

```
FName UAvaPlaybackEditorGraphNode::GetInputPinName(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839474)

<a id="sym-839515"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 105 · prototype

```
FName UAvaPlaybackEditorGraphNode::GetInputPinCategory(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839475)

<a id="sym-839516"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinSubCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 106 · prototype

```
FName UAvaPlaybackEditorGraphNode::GetInputPinSubCategory(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839476)

<a id="sym-839517"></a>

## UAvaPlaybackEditorGraphNode::GetInputPinSubCategoryObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 107 · prototype

```
UObject * UAvaPlaybackEditorGraphNode::GetInputPinSubCategoryObject(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839477)

<a id="sym-839518"></a>

## UAvaPlaybackEditorGraphNode::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode.h, строка 109 · prototype

```
FName UAvaPlaybackEditorGraphNode::GetOutputPinCategory() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839478)

<a id="sym-839519"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.cpp, строка 9 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventAction::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNodeAction::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UAvaPlaybackNodeAction::StaticClass()
```

<a id="sym-839520"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.cpp, строка 14 · function

```
FName UAvaPlaybackEditorGraphNode_EventAction::GetInputPinCategory(int32 InputPinIndex) const
```

AST · строки 14–17

```
16 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839521"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.cpp, строка 19 · function

```
FName UAvaPlaybackEditorGraphNode_EventAction::GetOutputPinCategory() const
```

AST · строки 19–22

```
21 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839522"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.cpp, строка 24 · function

```
FLinearColor UAvaPlaybackEditorGraphNode_EventAction::GetNodeTitleColor() const
```

AST · строки 24–27

```
26 Возвращает UAvaMediaEditorSettings::Get().PlaybackActionNodeColor
```

<a id="sym-839523"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.h, строка 15 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventAction::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839519)

<a id="sym-839524"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.h, строка 17 · prototype

```
FName UAvaPlaybackEditorGraphNode_EventAction::GetInputPinCategory(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839520)

<a id="sym-839525"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.h, строка 18 · prototype

```
FName UAvaPlaybackEditorGraphNode_EventAction::GetOutputPinCategory() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839521)

<a id="sym-839526"></a>

## UAvaPlaybackEditorGraphNode_EventAction::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventAction.h, строка 21 · prototype

```
FLinearColor UAvaPlaybackEditorGraphNode_EventAction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839522)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-839527"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.cpp, строка 8 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventFlow::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNodeFlow::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает UAvaPlaybackNodeFlow::StaticClass()
```

<a id="sym-839528"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.cpp, строка 13 · function

```
FName UAvaPlaybackEditorGraphNode_EventFlow::GetInputPinCategory(int32 InputPinIndex) const
```

AST · строки 13–16

```
15 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839529"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.cpp, строка 18 · function

```
FName UAvaPlaybackEditorGraphNode_EventFlow::GetOutputPinCategory() const
```

AST · строки 18–21

```
20 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839530"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.h, строка 15 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventFlow::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839527)

<a id="sym-839531"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.h, строка 17 · prototype

```
FName UAvaPlaybackEditorGraphNode_EventFlow::GetInputPinCategory(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839528)

<a id="sym-839532"></a>

## UAvaPlaybackEditorGraphNode_EventFlow::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventFlow.h, строка 18 · prototype

```
FName UAvaPlaybackEditorGraphNode_EventFlow::GetOutputPinCategory() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839529)

<a id="sym-839533"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.cpp, строка 9 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventTrigger::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNodeTrigger::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UAvaPlaybackNodeTrigger::StaticClass()
```

<a id="sym-839534"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.cpp, строка 14 · function

```
FName UAvaPlaybackEditorGraphNode_EventTrigger::GetOutputPinCategory() const
```

AST · строки 14–17

```
16 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839535"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.cpp, строка 19 · function

```
FLinearColor UAvaPlaybackEditorGraphNode_EventTrigger::GetNodeTitleColor() const
```

AST · строки 19–22

```
21 Возвращает UAvaMediaEditorSettings::Get().PlaybackEventNodeColor
```

<a id="sym-839536"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.h, строка 15 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_EventTrigger::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839533)

<a id="sym-839537"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetOutputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.h, строка 16 · prototype

```
FName UAvaPlaybackEditorGraphNode_EventTrigger::GetOutputPinCategory() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839534)

<a id="sym-839538"></a>

## UAvaPlaybackEditorGraphNode_EventTrigger::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_EventTrigger.h, строка 19 · prototype

```
FLinearColor UAvaPlaybackEditorGraphNode_EventTrigger::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839535)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-839539"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.cpp, строка 10 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_LevelPlayer::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNodeLevelPlayer::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UAvaPlaybackNodeLevelPlayer::StaticClass()
```

<a id="sym-839540"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.cpp, строка 15 · function

```
FName UAvaPlaybackEditorGraphNode_LevelPlayer::GetInputPinCategory(int32 InputPinIndex) const
```

AST · строки 15–18

```
17 Возвращает UAvaPlaybackEditorGraphSchema::PC_Event
```

<a id="sym-839541"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.cpp, строка 20 · function

```
FLinearColor UAvaPlaybackEditorGraphNode_LevelPlayer::GetNodeTitleColor() const
```

AST · строки 20–23

```
22 Возвращает UAvaMediaEditorSettings::Get().PlaybackPlayerNodeColor
```

<a id="sym-839542"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.cpp, строка 25 · function

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode_LevelPlayer::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SAvaPlaybackEditorGraphNode_Player, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает SNew(SAvaPlaybackEditorGraphNode_Player, this)
```

<a id="sym-839543"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.h, строка 13 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_LevelPlayer::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839539)

<a id="sym-839544"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetInputPinCategory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.h, строка 14 · prototype

```
FName UAvaPlaybackEditorGraphNode_LevelPlayer::GetInputPinCategory(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839540)

<a id="sym-839545"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.h, строка 17 · prototype

```
FLinearColor UAvaPlaybackEditorGraphNode_LevelPlayer::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839541)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-839546"></a>

## UAvaPlaybackEditorGraphNode_LevelPlayer::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_LevelPlayer.h, строка 18 · prototype

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode_LevelPlayer::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839542)

<a id="sym-839547"></a>

## UAvaPlaybackEditorGraphNode_Root::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.cpp, строка 11 · function

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_Root::GetPlaybackNodeClass() const
```

Возвращает результат UAvaPlaybackNodeRoot::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает UAvaPlaybackNodeRoot::StaticClass()
```

<a id="sym-839548"></a>

## UAvaPlaybackEditorGraphNode_Root::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.cpp, строка 16 · function

```
FLinearColor UAvaPlaybackEditorGraphNode_Root::GetNodeTitleColor() const
```

AST · строки 16–19

```
18 Возвращает UAvaMediaEditorSettings::Get().PlaybackChannelsNodeColor
```

<a id="sym-839549"></a>

## UAvaPlaybackEditorGraphNode_Root::CanUserDeleteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.cpp, строка 21 · function

```
bool UAvaPlaybackEditorGraphNode_Root::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-839550"></a>

## UAvaPlaybackEditorGraphNode_Root::CanDuplicateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.cpp, строка 26 · function

```
bool UAvaPlaybackEditorGraphNode_Root::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-839551"></a>

## UAvaPlaybackEditorGraphNode_Root::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.cpp, строка 31 · function

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode_Root::CreateVisualWidget()
```

Возвращает результат SNew с аргументами SAvaPlaybackEditorGraphNode_Root, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает SNew(SAvaPlaybackEditorGraphNode_Root, this)
```

<a id="sym-839552"></a>

## UAvaPlaybackEditorGraphNode_Root::GetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.h, строка 13 · prototype

```
TSubclassOf<UAvaPlaybackNode> UAvaPlaybackEditorGraphNode_Root::GetPlaybackNodeClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839547)

<a id="sym-839553"></a>

## UAvaPlaybackEditorGraphNode_Root::GetNodeTitleColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.h, строка 16 · prototype

```
FLinearColor UAvaPlaybackEditorGraphNode_Root::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839548)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-839554"></a>

## UAvaPlaybackEditorGraphNode_Root::CanUserDeleteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.h, строка 17 · prototype

```
bool UAvaPlaybackEditorGraphNode_Root::CanUserDeleteNode() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839549)

<a id="sym-839555"></a>

## UAvaPlaybackEditorGraphNode_Root::CanDuplicateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.h, строка 18 · prototype

```
bool UAvaPlaybackEditorGraphNode_Root::CanDuplicateNode() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839550)

<a id="sym-839556"></a>

## UAvaPlaybackEditorGraphNode_Root::CreateVisualWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/AvaPlaybackEditorGraphNode_Root.h, строка 19 · prototype

```
TSharedPtr<SGraphNode> UAvaPlaybackEditorGraphNode_Root::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839551)

<a id="sym-839557"></a>

## SAvaPlaybackEditorGraphNode::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.cpp, строка 17 · function

```
void SAvaPlaybackEditorGraphNode::Construct(const FArguments & InArgs,UAvaPlaybackEditorGraphNode * InGraphNode)
```

AST · строки 17–26

```
19 Записывает в PlaybackGraphNode значение InGraphNode
20 Записывает в GraphNode значение InGraphNode
22 Вызывает SetCursor(EMouseCursor::CardinalCross)
23 Вызывает UpdateGraphNode()
25 Вызывает PostConstruct()
```

<a id="sym-839558"></a>

## SAvaPlaybackEditorGraphNode::CreateOutputSideAddButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.cpp, строка 28 · function

```
void SAvaPlaybackEditorGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

AST · строки 28–43

```
30 Объявляет — TSharedRef<SWidget> AddPinButton = AddPinButtonContent(LOCTEXT("AvaPlaybackNodeAddPinButton", "Add Input") , LOCTEXT("AvaPlaybackNodeAddPinButton_Tooltip", "Adds an input to the Playback node"));
33 Объявляет — FMargin AddPinPadding = Settings->GetOutputPinPadding();
34 Обновляет AddPinPadding.Top операцией += с 6.0f
36 Операция — OutputBox->AddSlot() .AutoHeight() .VAlign(VAlign_Center) .Padding(AddPinPadding) [ AddPinButton ]
```

<a id="sym-839559"></a>

## SAvaPlaybackEditorGraphNode::IsAddPinButtonVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.cpp, строка 45 · function

```
EVisibility SAvaPlaybackEditorGraphNode::IsAddPinButtonVisible() const
```

AST · строки 45–56

```
47 Объявляет — EVisibility ButtonVisibility = SGraphNode::IsAddPinButtonVisible();
48 Если (ButtonVisibility == EVisibility::Visible)
50   Если (PlaybackGraphNode.IsValid() && !PlaybackGraphNode->CanAddInputPin())
52     Записывает в ButtonVisibility значение EVisibility::Collapsed
55 Возвращает ButtonVisibility
```

<a id="sym-839560"></a>

## SAvaPlaybackEditorGraphNode::OnAddPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.cpp, строка 58 · function

```
FReply SAvaPlaybackEditorGraphNode::OnAddPin()
```

AST · строки 58–67

```
60 Если (PlaybackGraphNode.IsValid())
62   Вызывает PlaybackGraphNode->AddInputPin()
63   Возвращает FReply::Handled()
66 Возвращает FReply::Unhandled()
```

<a id="sym-839561"></a>

## SAvaPlaybackEditorGraphNode::CreatePinWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.cpp, строка 69 · function

```
TSharedPtr<SGraphPin> SAvaPlaybackEditorGraphNode::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 69–76

```
71 Если (Pin->PinType.PinCategory == UAvaPlaybackEditorGraphSchema::PC_Event)
73   Возвращает SNew(SGraphPinExec, Pin)
75 Возвращает SGraphNode::CreatePinWidget(Pin)
```

<a id="sym-839562"></a>

## SAvaPlaybackEditorGraphNode::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 19 · function

```
SAvaPlaybackEditorGraphNode::SLATE_BEGIN_ARGS(SAvaPlaybackEditorGraphNode)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-839563"></a>

## SAvaPlaybackEditorGraphNode::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 20 · prototype

```
SAvaPlaybackEditorGraphNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839564"></a>

## SAvaPlaybackEditorGraphNode::PostConstruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 24 · function

```
void SAvaPlaybackEditorGraphNode::PostConstruct()
```

Границы Ctags · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-839565"></a>

## SAvaPlaybackEditorGraphNode::CreateOutputSideAddButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 28 · prototype

```
void SAvaPlaybackEditorGraphNode::CreateOutputSideAddButton(TSharedPtr<SVerticalBox> OutputBox)
```

[Разбор связанной реализации](symbols-0840.md#sym-839558)

Комментарий исходника

```
~ Begin SGraphNode
```

<a id="sym-839566"></a>

## SAvaPlaybackEditorGraphNode::IsAddPinButtonVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 29 · prototype

```
EVisibility SAvaPlaybackEditorGraphNode::IsAddPinButtonVisible() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839559)

<a id="sym-839567"></a>

## SAvaPlaybackEditorGraphNode::OnAddPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 30 · prototype

```
FReply SAvaPlaybackEditorGraphNode::OnAddPin()
```

[Разбор связанной реализации](symbols-0840.md#sym-839560)

<a id="sym-839568"></a>

## SAvaPlaybackEditorGraphNode::CreatePinWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode.h, строка 31 · prototype

```
TSharedPtr<SGraphPin> SAvaPlaybackEditorGraphNode::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839561)

<a id="sym-839569"></a>

## SAvaPlaybackEditorGraphNode_Player::FPreviewBrush::FPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 25 · function

```
SAvaPlaybackEditorGraphNode_Player::FPreviewBrush::FPreviewBrush(const FVector2D & InRenderTargetSize)
```

AST · строки 25–30

```
26 Инициализирует — : Brush(NAME_None, InRenderTargetSize, FLinearColor::Black) , RenderTargetSize(InRenderTargetSize)
28 Пустое тело функции.
```

<a id="sym-839570"></a>

## SAvaPlaybackEditorGraphNode_Player::FPreviewBrush::Update

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 32 · function

```
void SAvaPlaybackEditorGraphNode_Player::FPreviewBrush::Update(UTextureRenderTarget2D * InRenderTarget)
```

AST · строки 32–54

```
34 Если (InRenderTarget)
36   Записывает в RenderTargetSize значение FVector2D(InRenderTarget->SizeX, InRenderTarget->SizeY)
39   Если (Brush.GetResourceObject() != InRenderTarget)
41     Записывает в Brush значение FSlateImageBrush(InRenderTarget, RenderTargetSize)
44   Иначе
44     Если (Brush.GetImageSize() != RenderTargetSize)
46       Вызывает Brush.SetImageSize(RenderTargetSize)
49 Иначе
49   Если (Brush.GetResourceObject() != nullptr)
52     Записывает в Brush значение FSlateImageBrush(NAME_None, RenderTargetSize, FLinearColor::Black)
```

<a id="sym-839571"></a>

## SAvaPlaybackEditorGraphNode_Player::SAvaPlaybackEditorGraphNode_Player

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 57 · prototype

```
SAvaPlaybackEditorGraphNode_Player::SAvaPlaybackEditorGraphNode_Player()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839572"></a>

## SAvaPlaybackEditorGraphNode_Player::~SAvaPlaybackEditorGraphNode_Player

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 58 · prototype

```
SAvaPlaybackEditorGraphNode_Player::~SAvaPlaybackEditorGraphNode_Player()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839573"></a>

## SAvaPlaybackEditorGraphNode_Player::PostConstruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 60 · function

```
void SAvaPlaybackEditorGraphNode_Player::PostConstruct()
```

AST · строки 60–76

```
62 Вызывает check(PlaybackGraphNode.IsValid())
63 Записывает в PlayerNode значение Cast<UAvaPlaybackNodePlayer>(PlaybackGraphNode->GetPlaybackNode())
64 Вызывает check(PlayerNode.IsValid())
66 Объявляет — FIntPoint RenderTargetSize;
67 Если (const UTextureRenderTarget2D* RenderTarget = PlayerNode->GetPreviewRenderTarget())
69   Записывает в RenderTargetSize значение FIntPoint(RenderTarget->SizeX, RenderTarget->SizeY)
71 Иначе
73   Записывает в RenderTargetSize значение FAvaBroadcastOutputChannel::GetDefaultMediaOutputSize(EAvaBroadcastChannelType::Program)
75 Записывает в PlayerPreviewBrush значение MakeUnique<FPreviewBrush>(FVector2d(RenderTargetSize.X, RenderTargetSize.Y))
```

<a id="sym-839574"></a>

## SAvaPlaybackEditorGraphNode_Player::CreatePreviewWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 78 · function

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphNode_Player::CreatePreviewWidget()
```

AST · строки 78–100

```
80 Возвращает SNew(SBox) .WidthOverride(106.f) .HeightOverride(106.f) [ SNew(SBorder) .Padding(5.0f) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFitY) [ SNew(SAvaBroadcastCaptureImage) .ImageArgs(SImage::FArguments() .Image(this, &SAvaPlaybackEditorGraphNode_Player::GetPlayerPreviewBrush)) .ShouldInvertAlpha(true) .EnableGammaCorrection(false) .EnableBlending(false) ] ] ]
```

<a id="sym-839575"></a>

## SAvaPlaybackEditorGraphNode_Player::GetPlayerPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 102 · function

```
const FSlateBrush * SAvaPlaybackEditorGraphNode_Player::GetPlayerPreviewBrush() const
```

AST · строки 102–107

```
105 Вызывает PlayerPreviewBrush->Update(PlayerNode.IsValid() ? PlayerNode->GetPreviewRenderTarget() : nullptr)
106 Возвращает &PlayerPreviewBrush->Brush
```

<a id="sym-839576"></a>

## SAvaPlaybackEditorGraphNode_Player::CreateBelowPinControls

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 109 · function

```
void SAvaPlaybackEditorGraphNode_Player::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

AST · строки 109–155

```
111 Если (GraphNode && MainBox.IsValid())
113   Объявляет — int32 LeftPinCount = InputPins.Num();
114   Объявляет — int32 RightPinCount = OutputPins.Num();
116   Объявляет — const float NegativeHPad = FMath::Max<float>(-Settings->PaddingTowardsNodeEdge, 0.0f);
117   Объявляет — const float ExtraPad = 0.0f;
120   Если (LeftPinCount < RightPinCount || RightPinCount == 0)
122     Операция — LeftNodeBox->AddSlot() .Padding(FMargin(NegativeHPad + ExtraPad, 0.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Left) [ CreatePreviewWidget() ]
130   Иначе
130     Если (LeftPinCount > RightPinCount)
132       Операция — RightNodeBox->AddSlot() .Padding(FMargin(NegativeHPad + ExtraPad, 0.0f, 0.0f, 0.0f)) .AutoHeight() .HAlign(HAlign_Right) [ CreatePreviewWidget() ]
140     Иначе
142       Операция — MainBox->AddSlot() .Padding(Settings->GetNonPinNodeBodyPadding()) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ CreatePreviewWidget() ] ]
```

<a id="sym-839577"></a>

## SAvaPlaybackEditorGraphNode_Player::CreateNodeContentArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.cpp, строка 157 · function

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphNode_Player::CreateNodeContentArea()
```

AST · строки 157–181

```
160 Возвращает SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .FillWidth(1.0f) [ // LEFT SAssignNew(LeftNodeBox, SVerticalBox) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) [ // RIGHT SAssignNew(RightNodeBox, SVerticalBox) ] ]
```

<a id="sym-839578"></a>

## SAvaPlaybackEditorGraphNode_Player::SAvaPlaybackEditorGraphNode_Player

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 18 · prototype

```
SAvaPlaybackEditorGraphNode_Player::SAvaPlaybackEditorGraphNode_Player()
```

[Разбор связанной реализации](symbols-0840.md#sym-839571)

<a id="sym-839579"></a>

## SAvaPlaybackEditorGraphNode_Player::PostConstruct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 21 · prototype

```
void SAvaPlaybackEditorGraphNode_Player::PostConstruct()
```

[Разбор связанной реализации](symbols-0840.md#sym-839573)

<a id="sym-839580"></a>

## SAvaPlaybackEditorGraphNode_Player::CreatePreviewWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 24 · prototype

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphNode_Player::CreatePreviewWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839574)

Комментарий исходника

```
Creates a preview viewport if necessary
```

<a id="sym-839581"></a>

## SAvaPlaybackEditorGraphNode_Player::GetPlayerPreviewBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 26 · prototype

```
const FSlateBrush * SAvaPlaybackEditorGraphNode_Player::GetPlayerPreviewBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839575)

<a id="sym-839582"></a>

## SAvaPlaybackEditorGraphNode_Player::CreateBelowPinControls

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 29 · prototype

```
void SAvaPlaybackEditorGraphNode_Player::CreateBelowPinControls(TSharedPtr<SVerticalBox> MainBox)
```

[Разбор связанной реализации](symbols-0840.md#sym-839576)

Комментарий исходника

```
SGraphNode Interface
```

<a id="sym-839583"></a>

## SAvaPlaybackEditorGraphNode_Player::CreateNodeContentArea

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Player.h, строка 30 · prototype

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphNode_Player::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0840.md#sym-839577)

<a id="sym-839584"></a>

## SAvaPlaybackEditorGraphNode_Root::CreatePinWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Root.cpp, строка 10 · function

```
TSharedPtr<SGraphPin> SAvaPlaybackEditorGraphNode_Root::CreatePinWidget(UEdGraphPin * Pin) const
```

AST · строки 10–17

```
12 Если (Pin->PinType.PinCategory == UAvaPlaybackEditorGraphSchema::PC_ChannelFeed)
14   Возвращает SNew(SAvaPlaybackEditorGraphPin_Channel, Pin)
16 Возвращает SGraphNode::CreatePinWidget(Pin)
```

<a id="sym-839585"></a>

## SAvaPlaybackEditorGraphNode_Root::CreatePinWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Nodes/Slate/SAvaPlaybackEditorGraphNode_Root.h, строка 16 · prototype

```
TSharedPtr<SGraphPin> SAvaPlaybackEditorGraphNode_Root::CreatePinWidget(UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839584)

Комментарий исходника

```
Hook that allows derived classes to supply their own SGraphPin derivatives for any pin.
```

<a id="sym-839586"></a>

## SAvaPlaybackEditorGraphPin_Channel::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 18 · function

```
void SAvaPlaybackEditorGraphPin_Channel::Construct(const FArguments & InArgs,UEdGraphPin * InPin)
```

AST · строки 18–25

```
20 Вызывает SGraphPin::Construct(SGraphPin::FArguments() .UsePinColorForText(true) , InPin)
24 Вызывает UpdateChannelState()
```

<a id="sym-839587"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 27 · function

```
const FAvaBroadcastOutputChannel * SAvaPlaybackEditorGraphPin_Channel::GetChannel() const
```

AST · строки 27–38

```
29 Если (const UEdGraphPin* const ChannelPin = GetPinObj())
31   Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(ChannelPin->GetFName());
32   Если (Channel.IsValidChannel())
34     Возвращает &Channel
37 Возвращает nullptr
```

<a id="sym-839588"></a>

## SAvaPlaybackEditorGraphPin_Channel::UpdateChannelState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 40 · function

```
void SAvaPlaybackEditorGraphPin_Channel::UpdateChannelState()
```

AST · строки 40–50

```
42 Записывает в bPinEnabled значение false
44 Если (const FAvaBroadcastOutputChannel* const Channel = GetChannel())
46   Записывает в bPinEnabled значение true
47   Записывает в ChannelStateText значение FAvaMediaEditorUtils::GetChannelStatusText(Channel->GetState(), Channel->GetIssueSeverity())
48   Записывает в ChannelStateBrush значение FAvaMediaEditorUtils::GetChannelStatusBrush(Channel->GetState(), Channel->GetIssueSeverity())
```

<a id="sym-839589"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetDefaultValueWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 52 · function

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphPin_Channel::GetDefaultValueWidget()
```

AST · строки 52–70

```
54 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(this, &SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusBrush) ] + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusText) ]
```

<a id="sym-839590"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 72 · function

```
FText SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusText() const
```

AST · строки 72–75

```
74 Возвращает ChannelStateText
```

<a id="sym-839591"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 77 · function

```
const FSlateBrush * SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusBrush() const
```

AST · строки 77–80

```
79 Возвращает ChannelStateBrush
```

<a id="sym-839592"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetPinColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.cpp, строка 82 · function

```
FSlateColor SAvaPlaybackEditorGraphPin_Channel::GetPinColor() const
```

Выбирает возвращаемое выражение по условию bPinEnabled. При истинном условии вычисляется UAvaPlaybackEditorGraphSchema::ActivePinColor, при ложном — UAvaPlaybackEditorGraphSchema::InactivePinColor.

AST · строки 82–87

```
84 Возвращает bPinEnabled ? UAvaPlaybackEditorGraphSchema::ActivePinColor : UAvaPlaybackEditorGraphSchema::InactivePinColor
```

<a id="sym-839593"></a>

## SAvaPlaybackEditorGraphPin_Channel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 18 · function

```
SAvaPlaybackEditorGraphPin_Channel::SLATE_BEGIN_ARGS(SAvaPlaybackEditorGraphPin_Channel)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-839594"></a>

## SAvaPlaybackEditorGraphPin_Channel::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 19 · prototype

```
SAvaPlaybackEditorGraphPin_Channel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839595"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 23 · prototype

```
const FAvaBroadcastOutputChannel * SAvaPlaybackEditorGraphPin_Channel::GetChannel() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839587)

<a id="sym-839596"></a>

## SAvaPlaybackEditorGraphPin_Channel::UpdateChannelState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 25 · prototype

```
void SAvaPlaybackEditorGraphPin_Channel::UpdateChannelState()
```

[Разбор связанной реализации](symbols-0840.md#sym-839588)

<a id="sym-839597"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetDefaultValueWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 28 · prototype

```
TSharedRef<SWidget> SAvaPlaybackEditorGraphPin_Channel::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0840.md#sym-839589)

Комментарий исходника

```
Build the widget we should put into the 'default value' space, shown when nothing connected
```

<a id="sym-839598"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 30 · prototype

```
FText SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusText() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839590)

<a id="sym-839599"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 32 · prototype

```
const FSlateBrush * SAvaPlaybackEditorGraphPin_Channel::GetChannelStatusBrush() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839591)

<a id="sym-839600"></a>

## SAvaPlaybackEditorGraphPin_Channel::GetPinColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/Pins/Slate/SAvaPlaybackEditorGraphPin_Channel.h, строка 34 · prototype

```
FSlateColor SAvaPlaybackEditorGraphPin_Channel::GetPinColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839592)

<a id="sym-839601"></a>

## FAvaPlaybackAction_NewComment::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewComment.cpp, строка 10 · function

```
UEdGraphNode * FAvaPlaybackAction_NewComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 10–32

```
14 Объявляет — UEdGraphNode_Comment* const CommentTemplate = NewObject<UEdGraphNode_Comment>();
16 Объявляет — FVector2f SpawnLocation = Location;
18 Объявляет — UAvaPlaybackGraph* const Playback = CastChecked<UAvaPlaybackEditorGraph>(ParentGraph)->GetPlaybackGraph();
19 Вызывает check(Playback)
21 Объявляет — TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = Playback->GetGraphEditor();
23 Объявляет — FSlateRect Bounds;
24 Если (GraphEditor && GraphEditor->GetBoundsForSelectedNodes(Bounds, 50.f))
26   Вызывает CommentTemplate->SetBounds(Bounds)
27   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
28   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
31 Возвращает FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation)
```

<a id="sym-839602"></a>

## FAvaPlaybackAction_NewComment::FAvaPlaybackAction_NewComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewComment.h, строка 13 · prototype

```
FAvaPlaybackAction_NewComment::FAvaPlaybackAction_NewComment()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839603"></a>

## FAvaPlaybackAction_NewComment::FAvaPlaybackAction_NewComment

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewComment.h, строка 15 · function

```
FAvaPlaybackAction_NewComment::FAvaPlaybackAction_NewComment(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 15–18

```
16 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
17 Пустое тело функции.
```

<a id="sym-839604"></a>

## FAvaPlaybackAction_NewComment::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewComment.h, строка 22 · prototype

```
UEdGraphNode * FAvaPlaybackAction_NewComment::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0840.md#sym-839601)

<a id="sym-839605"></a>

## FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.cpp, строка 13 · function

```
FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 13–16

```
14 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
15 Пустое тело функции.
```

<a id="sym-839606"></a>

## FAvaPlaybackAction_NewNode::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.cpp, строка 18 · function

```
UEdGraphNode * FAvaPlaybackAction_NewNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 18–49

```
23 Вызывает check(IsValid(PlaybackNodeClass))
25 Объявляет — UAvaPlaybackGraph* Playback = CastChecked<UAvaPlaybackEditorGraph>(ParentGraph)->GetPlaybackGraph();
26 Вызывает check(Playback)
28 Объявляет — const FScopedTransaction Transaction(LOCTEXT("NewPlaybackNode", "Motion Design Playback: New Node"));
29 Вызывает ParentGraph->Modify()
30 Вызывает Playback->Modify()
32 Объявляет — UAvaPlaybackNode* NewNode = Playback->ConstructPlaybackNode<UAvaPlaybackNode>(PlaybackNodeClass, bSelectNewNode);
35 Если (FromPin == nullptr || FromPin->Direction == EGPD_Input)
37   Вызывает ConnectToSelectedNodes(NewNode, ParentGraph)
40 Объявляет — UEdGraphNode* GraphNode = NewNode->GetGraphNode();
41 Записывает в GraphNode->NodePosX значение Location.X
42 Записывает в GraphNode->NodePosY значение Location.Y
43 Вызывает GraphNode->AutowireNewNode(FromPin)
45 Вызывает Playback->PostEditChange()
46 Вызывает Playback->MarkPackageDirty()
48 Возвращает GraphNode
```

<a id="sym-839607"></a>

## FAvaPlaybackAction_NewNode::SetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.cpp, строка 51 · function

```
void FAvaPlaybackAction_NewNode::SetPlaybackNodeClass(TSubclassOf<UAvaPlaybackNode> InPlaybackNodeClass)
```

Выполняет присваивание PlaybackNodeClass из InPlaybackNodeClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в PlaybackNodeClass значение InPlaybackNodeClass
```

<a id="sym-839608"></a>

## FAvaPlaybackAction_NewNode::ConnectToSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.cpp, строка 56 · function

```
void FAvaPlaybackAction_NewNode::ConnectToSelectedNodes(UAvaPlaybackNode * NewNode,UEdGraph * ParentGraph) const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-839609"></a>

## FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.h, строка 22 · prototype

```
FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839610"></a>

## FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.h, строка 24 · prototype

```
FAvaPlaybackAction_NewNode::FAvaPlaybackAction_NewNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

[Разбор связанной реализации](symbols-0840.md#sym-839605)

<a id="sym-839611"></a>

## FAvaPlaybackAction_NewNode::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.h, строка 27 · prototype

```
UEdGraphNode * FAvaPlaybackAction_NewNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0840.md#sym-839606)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-839612"></a>

## FAvaPlaybackAction_NewNode::SetPlaybackNodeClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.h, строка 33 · prototype

```
void FAvaPlaybackAction_NewNode::SetPlaybackNodeClass(TSubclassOf<UAvaPlaybackNode> InPlaybackNodeClass)
```

[Разбор связанной реализации](symbols-0840.md#sym-839607)

<a id="sym-839613"></a>

## FAvaPlaybackAction_NewNode::ConnectToSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_NewNode.h, строка 37 · prototype

```
void FAvaPlaybackAction_NewNode::ConnectToSelectedNodes(UAvaPlaybackNode * NewNode,UEdGraph * ParentGraph) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839608)

Комментарий исходника

```
Connects new node to output of selected nodes
```

<a id="sym-839614"></a>

## FAvaPlaybackAction_PasteNode::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_PasteNode.cpp, строка 9 · function

```
UEdGraphNode * FAvaPlaybackAction_PasteNode::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 9–21

```
12 Объявляет — UAvaPlaybackGraph* const Playback = CastChecked<UAvaPlaybackEditorGraph>(ParentGraph)->GetPlaybackGraph();
13 Вызывает check(Playback)
15 Если (TSharedPtr<IAvaPlaybackGraphEditor> GraphEditor = Playback->GetGraphEditor())
17   Вызывает GraphEditor->PasteNodesHere(FDeprecateSlateVector2D(Location))
20 Возвращает nullptr
```

<a id="sym-839615"></a>

## FAvaPlaybackAction_PasteNode::FAvaPlaybackAction_PasteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_PasteNode.h, строка 13 · prototype

```
FAvaPlaybackAction_PasteNode::FAvaPlaybackAction_PasteNode()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839616"></a>

## FAvaPlaybackAction_PasteNode::FAvaPlaybackAction_PasteNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_PasteNode.h, строка 15 · function

```
FAvaPlaybackAction_PasteNode::FAvaPlaybackAction_PasteNode(FText InNodeCategory,FText InMenuDesc,FText InToolTip,const int32 InGrouping)
```

AST · строки 15–18

```
16 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), InGrouping)
17 Пустое тело функции.
```

<a id="sym-839617"></a>

## FAvaPlaybackAction_PasteNode::PerformAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/Graph/SchemaActions/AvaPlaybackAction_PasteNode.h, строка 21 · prototype

```
UEdGraphNode * FAvaPlaybackAction_PasteNode::PerformAction(class UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0840.md#sym-839614)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-839618"></a>

## FAvaPlaybackDetailsTabFactory::FAvaPlaybackDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackDetailsTabFactory.cpp, строка 12 · function

```
FAvaPlaybackDetailsTabFactory::FAvaPlaybackDetailsTabFactory(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaPlaybackTabFactory(TabID, InPlaybackEditor)
15 Записывает в TabLabel значение LOCTEXT("PlaybackDetails_TabLabel", "Details")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("PlaybackDetails_ViewMenu_Desc", "Playback Node Details")
21 Записывает в ViewMenuTooltip значение LOCTEXT("PlaybackDetails_ViewMenu_ToolTip", "Playback Node Details")
```

<a id="sym-839619"></a>

## FAvaPlaybackDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackDetailsTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaPlaybackDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–29

```
26 Объявляет — TSharedPtr<FAvaPlaybackGraphEditor> PlaybackEditor = PlaybackEditorWeak.Pin();
27 Вызывает check(PlaybackEditor.IsValid())
28 Возвращает SNew(SAvaPlaybackDetailsView, PlaybackEditor)
```

<a id="sym-839620"></a>

## FAvaPlaybackDetailsTabFactory::FAvaPlaybackDetailsTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackDetailsTabFactory.h, строка 12 · prototype

```
FAvaPlaybackDetailsTabFactory::FAvaPlaybackDetailsTabFactory(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839618)

<a id="sym-839621"></a>

## FAvaPlaybackDetailsTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackDetailsTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaPlaybackDetailsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839619)

<a id="sym-839622"></a>

## FAvaPlaybackEditorGraphTabFactory::FAvaPlaybackEditorGraphTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackEditorGraphTabFactory.cpp, строка 12 · function

```
FAvaPlaybackEditorGraphTabFactory::FAvaPlaybackEditorGraphTabFactory(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

AST · строки 12–22

```
13 Инициализирует — : FAvaPlaybackTabFactory(TabID, InPlaybackEditor)
15 Записывает в TabLabel значение LOCTEXT("PlaybackGraph_TabLabel", "Playback Graph")
16 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.EventGraph_16x")
18 Записывает в bIsSingleton значение true
20 Записывает в ViewMenuDescription значение LOCTEXT("PlaybackGraph_ViewMenu_Desc", "Playback Graph")
21 Записывает в ViewMenuTooltip значение LOCTEXT("PlaybackGraph_ViewMenu_ToolTip", "Playback Graph")
```

<a id="sym-839623"></a>

## FAvaPlaybackEditorGraphTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackEditorGraphTabFactory.cpp, строка 24 · function

```
TSharedRef<SWidget> FAvaPlaybackEditorGraphTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 24–28

```
26 Объявляет — TSharedRef<FAvaPlaybackGraphEditor> PlaybackEditor = PlaybackEditorWeak.Pin().ToSharedRef();
27 Возвращает PlaybackEditor->CreateGraphEditor()
```

<a id="sym-839624"></a>

## FAvaPlaybackEditorGraphTabFactory::FAvaPlaybackEditorGraphTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackEditorGraphTabFactory.h, строка 12 · prototype

```
FAvaPlaybackEditorGraphTabFactory::FAvaPlaybackEditorGraphTabFactory(const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839622)

<a id="sym-839625"></a>

## FAvaPlaybackEditorGraphTabFactory::CreateTabBody

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackEditorGraphTabFactory.h, строка 14 · prototype

```
TSharedRef<SWidget> FAvaPlaybackEditorGraphTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839623)

<a id="sym-839626"></a>

## FAvaPlaybackTabFactory::FAvaPlaybackTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackTabFactory.cpp, строка 7 · function

```
FAvaPlaybackTabFactory::FAvaPlaybackTabFactory(const FName & InTabID,const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

AST · строки 7–11

```
8 Инициализирует — : FWorkflowTabFactory(InTabID, InPlaybackEditor) , PlaybackEditorWeak(InPlaybackEditor)
10 Пустое тело функции.
```

<a id="sym-839627"></a>

## FAvaPlaybackTabFactory::FAvaPlaybackTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Playback/TabFactories/AvaPlaybackTabFactory.h, строка 14 · prototype

```
FAvaPlaybackTabFactory::FAvaPlaybackTabFactory(const FName & InTabID,const TSharedPtr<FAvaPlaybackGraphEditor> & InPlaybackEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839626)

<a id="sym-839628"></a>

## FAvaRundownAppMode::FAvaRundownAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 11 · function

```
FAvaRundownAppMode::FAvaRundownAppMode(const TSharedPtr<FAvaRundownEditor> & InRundownEditor,const FName & InModeName)
```

AST · строки 11–15

```
12 Инициализирует — : FApplicationMode(InModeName, FAvaRundownAppMode::GetLocalizedMode) , RundownEditorWeak(InRundownEditor)
14 Пустое тело функции.
```

<a id="sym-839629"></a>

## FAvaRundownAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 17 · function

```
void FAvaRundownAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 17–21

```
19 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
20 Вызывает RundownEditor->PushTabFactories(TabFactories)
```

<a id="sym-839630"></a>

## FAvaRundownAppMode::GetDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 23 · function

```
TSharedPtr<FDocumentTabFactory> FAvaRundownAppMode::GetDocumentTabFactory(const FName & InName) const
```

AST · строки 23–30

```
25 Если (const TSharedRef<FDocumentTabFactory>* DocFactory = DocumentTabFactories.Find(InName))
27   Возвращает *DocFactory
29 Возвращает nullptr
```

<a id="sym-839631"></a>

## FAvaRundownAppMode::RegisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 32 · function

```
void FAvaRundownAppMode::RegisterDocumentTabFactory(const TSharedPtr<FDocumentTabFactory> & InDocumentTabFactory,const TSharedPtr<FTabManager> & InTabManager)
```

AST · строки 32–58

```
34 Если (!InDocumentTabFactory)
36   Завершает вызов без значения
40 Вызывает DocumentTabFactories.Add(InDocumentTabFactory->GetIdentifier(), InDocumentTabFactory.ToSharedRef())
43 Если (InTabManager)
45   Если (InTabManager->HasTabSpawner(InDocumentTabFactory->GetIdentifier()))
47     Вызывает InTabManager->UnregisterTabSpawner(InDocumentTabFactory->GetIdentifier())
50   Вызывает InDocumentTabFactory->RegisterTabSpawner(InTabManager.ToSharedRef(), this)
54 Если (!TabFactories.GetFactory(InDocumentTabFactory->GetIdentifier()).IsValid())
56   Вызывает TabFactories.RegisterFactory(InDocumentTabFactory)
```

<a id="sym-839632"></a>

## FAvaRundownAppMode::UnregisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 60 · function

```
void FAvaRundownAppMode::UnregisterDocumentTabFactory(const FName & InTabId,const TSharedPtr<FTabManager> & InTabManager)
```

AST · строки 60–73

```
62 Если (InTabManager && InTabManager->HasTabSpawner(InTabId))
64   Вызывает InTabManager->UnregisterTabSpawner(InTabId)
67 Если (TabFactories.GetFactory(InTabId).IsValid())
69   Вызывает TabFactories.UnregisterFactory(InTabId)
72 Вызывает DocumentTabFactories.Remove(InTabId)
```

<a id="sym-839633"></a>

## FAvaRundownAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.cpp, строка 75 · function

```
FText FAvaRundownAppMode::GetLocalizedMode(const FName InMode)
```

AST · строки 75–89

```
77 Объявляет — static TMap<FName, FText> LocModes;
79 Если (LocModes.Num() == 0)
81   Вызывает LocModes.Add(DefaultMode, LOCTEXT("Rundown_DefaultMode", "Default"))
84 Вызывает check(InMode != NAME_None)
85 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
86 Вызывает check(OutDesc)
88 Возвращает *OutDesc
```

<a id="sym-839634"></a>

## FAvaRundownAppMode::FAvaRundownAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 18 · prototype

```
FAvaRundownAppMode::FAvaRundownAppMode(const TSharedPtr<FAvaRundownEditor> & InRundownEditor,const FName & InModeName)
```

[Разбор связанной реализации](symbols-0840.md#sym-839628)

<a id="sym-839635"></a>

## FAvaRundownAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 19 · prototype

```
void FAvaRundownAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0840.md#sym-839629)

<a id="sym-839636"></a>

## FAvaRundownAppMode::GetDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 21 · prototype

```
TSharedPtr<FDocumentTabFactory> FAvaRundownAppMode::GetDocumentTabFactory(const FName & InName) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839630)

<a id="sym-839637"></a>

## FAvaRundownAppMode::RegisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 23 · prototype

```
void FAvaRundownAppMode::RegisterDocumentTabFactory(const TSharedPtr<FDocumentTabFactory> & InDocumentTabFactory,const TSharedPtr<FTabManager> & InTabManager=nullptr)
```

[Разбор связанной реализации](symbols-0840.md#sym-839631)

<a id="sym-839638"></a>

## FAvaRundownAppMode::UnregisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 24 · prototype

```
void FAvaRundownAppMode::UnregisterDocumentTabFactory(const FName & InTabId,const TSharedPtr<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0840.md#sym-839632)

<a id="sym-839639"></a>

## FAvaRundownAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownAppMode.h, строка 28 · prototype

```
FText FAvaRundownAppMode::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-0840.md#sym-839633)

<a id="sym-839640"></a>

## FAvaRundownDefaultMode::FAvaRundownDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownDefaultMode.cpp, строка 19 · function

```
FAvaRundownDefaultMode::FAvaRundownDefaultMode(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 19–143

```
20 Инициализирует — : FAvaRundownAppMode(InRundownEditor, FAvaRundownAppMode::DefaultMode)
22 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_AvaRundown", "Motion Design Rundown"))
24 Вызывает check(InRundownEditor.IsValid())
25 Записывает в TabLayout значение FTabManager::NewLayout("MotionDesignRundownEditor_Default_Layout_V2.4") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.5f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.25f) ->AddTab(FAvaRundownTemplatePageListTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownTemplatePageListTabFactory::TabID) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.05f) ->AddTab(FAvaRundownShowControlTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownShowControlTabFactory::TabID) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FAvaRundownInstancedPageListTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownInstancedPageListTabFactory::TabID) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FAvaRundownSubListTabFactory::TabID, ETabState::ClosedTab) ->SetForegroundTab(FAvaRundownSubListTabFactory::TabID) ->SetHideTabWell(false) ) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.60f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab(FAvaRundownPageDetailsTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownPageDetailsTabFactory::TabID) ->SetHideTabWell(false) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(FAvaRundownChannelLayerStatusListTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownChannelLayerStatusListTabFactory::TabID) ->SetHideTabWell(false) ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.02f) ->AddTab(FAvaRundownChannelStatusListTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownChannelStatusListTabFactory::TabID) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.6f) ->AddTab(FAvaRundownPageViewerTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaRundownPageViewerTabFactory::TabID) ->SetHideTabWell(false) ) ) )
115 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownTemplatePageListTabFactory>(InRundownEditor))
116 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownInstancedPageListTabFactory>(InRundownEditor))
117 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownPageDetailsTabFactory>(InRundownEditor))
118 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownShowControlTabFactory>(InRundownEditor))
119 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownSubListTabFactory>(InRundownEditor))
120 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownPageViewerTabFactory>(InRundownEditor))
121 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownChannelStatusListTabFactory>(InRundownEditor))
122 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaRundownChannelLayerStatusListTabFactory>(InRundownEditor))
125 Если (const UAvaRundown* Rundown = InRundownEditor->GetRundown())
127   Перебор — for (const FAvaRundownSubList& SubList : Rundown->GetSubLists())
129     Объявляет — TSharedPtr<FAvaRundownSubListDocumentTabFactory> PageViewDocumentFactory = MakeShared<FAvaRundownSubListDocumentTabFactory>(UAvaRundown::CreateSubListReference(SubList), InRundownEditor);
132     Вызывает RegisterDocumentTabFactory(PageViewDocumentFactory)
137 Объявляет — IAvaMediaEditorModule& AvaMediaEditorModule = IAvaMediaEditorModule::Get();
138 Записывает в ToolbarExtender значение AvaMediaEditorModule.GetRundownToolBarExtensibilityManager()->GetAllExtenders( InRundownEditor->GetToolkitCommands(), *InRundownEditor->GetObjectsCurrentlyBeingEdited() )
142 Вызывает InRundownEditor->ExtendToolBar(ToolbarExtender)
```

<a id="sym-839641"></a>

## FAvaRundownDefaultMode::FAvaRundownDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AppModes/AvaRundownDefaultMode.h, строка 10 · prototype

```
FAvaRundownDefaultMode::FAvaRundownDefaultMode(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839640)

<a id="sym-839642"></a>

## UAssetDefinition_AvaRundown::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 19 · function

```
FText UAssetDefinition_AvaRundown::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AvaRundownAction_Name", "Motion Design Rundown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает LOCTEXT("AvaRundownAction_Name", "Motion Design Rundown")
```

<a id="sym-839643"></a>

## UAssetDefinition_AvaRundown::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 24 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AvaRundown::GetAssetClass() const
```

Возвращает результат UAvaRundown::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает UAvaRundown::StaticClass()
```

<a id="sym-839644"></a>

## UAssetDefinition_AvaRundown::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 29 · function

```
FLinearColor UAssetDefinition_AvaRundown::GetAssetColor() const
```

AST · строки 29–33

```
31 Объявляет — static const FName RundownAssetColorName(TEXT("AvaMediaEditor.AssetColors.Rundown"));
32 Возвращает FAvaMediaEditorStyle::Get().GetColor(RundownAssetColorName)
```

<a id="sym-839645"></a>

## UAssetDefinition_AvaRundown::GetAssetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 35 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AvaRundown::GetAssetCategories() const
```

AST · строки 35–39

```
37 Объявляет — static const TArray<FAssetCategoryPath> Categories = {EAssetCategoryPaths::Blueprint};
38 Возвращает Categories
```

<a id="sym-839646"></a>

## UAssetDefinition_AvaRundown::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 41 · function

```
EAssetCommandResult UAssetDefinition_AvaRundown::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 41–57

```
43 Объявляет — EAssetCommandResult CommandResult = EAssetCommandResult::Unhandled;
44 Если (OpenArgs.OpenMethod == EAssetOpenMethod::Edit)
46   Перебор — for (UAvaRundown* Rundown : OpenArgs.LoadObjects<UAvaRundown>())
48     Если (Rundown)
50       Объявляет — const TSharedRef<FAvaRundownEditor> RundownEditor = MakeShared<FAvaRundownEditor>();
51       Вызывает RundownEditor->InitRundownEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, Rundown)
52       Записывает в CommandResult значение EAssetCommandResult::Handled
56 Возвращает CommandResult
```

<a id="sym-839647"></a>

## UE::AvaMediaEditor::Rundown::Private::CanExportToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 61 · function

```
bool UE::AvaMediaEditor::Rundown::Private::CanExportToJson(const FToolMenuContext & InContext)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-839648"></a>

## UE::AvaMediaEditor::Rundown::Private::ExportToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 66 · function

```
void UE::AvaMediaEditor::Rundown::Private::ExportToJson(const FToolMenuContext & InContext)
```

AST · строки 66–95

```
68 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
70 Перебор — for (UAvaRundown* Rundown : Context->LoadSelectedObjects<UAvaRundown>())
72   Если (Rundown)
74     Если (Rundown->GetOutermost() && Rundown->GetOutermost()->HasAnyPackageFlags(PKG_DisallowExport))
76       Вызывает UE_LOGF(LogAvaRundown, Error, "Package disallow export.")
77       Переходит к следующей итерации — continue;
80     Объявляет — using namespace UE::AvaRundownEditor::Utils;
81     Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
82     Объявляет — FString ExportFilename = GetExportFilepath(Rundown, TEXT("json file"), TEXT("json"));
83     Если (!ExportFilename.IsEmpty())
85       Объявляет — FText ErrorMessage;
86       Если (!SaveRundownToJson(Rundown, *ExportFilename, ErrorMessage))
88         Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to export rundown \"%ls\" to file \"%ls\". Reason: %ls", *Rundown->GetFullName(), *ExportFilename, *ErrorMessage.ToString())
```

<a id="sym-839649"></a>

## UE::AvaMediaEditor::Rundown::Private::CanImportFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 97 · function

```
bool UE::AvaMediaEditor::Rundown::Private::CanImportFromJson(const FToolMenuContext & InContext)
```

AST · строки 97–108

```
99 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
100 Перебор — for (const UAvaRundown* Rundown : Context->GetSelectedObjectsInMemory<UAvaRundown>())
102   Если (Rundown && Rundown->IsPlaying())
104     Возвращает false
107 Возвращает true
```

<a id="sym-839650"></a>

## UE::AvaMediaEditor::Rundown::Private::ImportFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 110 · function

```
void UE::AvaMediaEditor::Rundown::Private::ImportFromJson(const FToolMenuContext & InContext)
```

AST · строки 110–175

```
112 Объявляет — const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
114 Перебор — for (UAvaRundown* Rundown : Context->LoadSelectedObjects<UAvaRundown>())
116   Если (Rundown)
119     Если (Rundown->IsPlaying())
121       Объявляет — const FText MessageText = LOCTEXT("StopPagesOnImportQuestion", "All pages must be stopped before importing. Some pages are still playing, do you want to stop all pages?");
124       Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::Yes, MessageText);
126       Если (Reply == EAppReturnType::Cancel)
128         Завершает вызов без значения
131       Если (Reply == EAppReturnType::No)
133         Вызывает UE_LOGF(LogAvaRundown, Warning, "Skipping import of rundown \"%ls\"", *Rundown->GetFullName())
134         Переходит к следующей итерации — continue;
137       Если (Reply == EAppReturnType::Yes)
139         Вызывает Rundown->ClosePlaybackContext(true)
144     Если (!Rundown->IsEmpty())
146       Объявляет — const FText MessageText = LOCTEXT("ClearRundownOnImportQuestion", "The rundown is not empty, all existing content will be overwritten. Are you sure?");
149       Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::Yes, MessageText);
150       Если (Reply == EAppReturnType::Cancel)
152         Завершает вызов без значения
154       Если (Reply == EAppReturnType::No)
156         Переходит к следующей итерации — continue;
160     Объявляет — using namespace UE::AvaRundownEditor::Utils;
161     Объявляет — using namespace UE::AvaMedia::RundownSerializationUtils;
162     Объявляет — FString ImportFilename = GetImportFilepath(TEXT("json file"), TEXT("json"));
163     Если (!ImportFilename.IsEmpty())
165       Объявляет — FText ErrorMessage;
166       Если (!LoadRundownFromJson(Rundown, *ImportFilename, ErrorMessage))
168         Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to import rundown \"%ls\" from file \"%ls\". Reason: %ls", *Rundown->GetFullName(), *ImportFilename, *ErrorMessage.ToString())
```

<a id="sym-839651"></a>

## UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 178 · function

```
UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102
```

Лямбда AST · строки 178–207

```
177 Захват лямбды — []
179 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAvaRundown::StaticClass()); FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions"); Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("AvaRundown_ExportToJson", "Export to Json"); const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ExportToJsonTooltip", "Export To Json"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExportToJson); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExportToJson); InSection.AddMenuEntry("AvaRundown_ExportToJson", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("AvaRundown_ImportFromJson", "Import from Json"); const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ImportFromJsonTooltip", "Import from Json"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ImportFromJson); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanImportFromJson); InSection.AddMenuEntry("AvaRundown_ImportFromJson", Label, ToolTip, FSlateIcon(), UIAction); } })); }))
```

<a id="sym-839652"></a>

## UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102::__anon00bfb4420202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 180 · function

```
UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102::__anon00bfb4420202()
```

Лямбда AST · строки 180–206

```
179 Захват лямбды — []
181 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
182 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UAvaRundown::StaticClass());
184 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
185 Вызывает Section.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { { const TAttribute<FText> Label = LOCTEXT("AvaRundown_ExportToJson", "Export to Json"); const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ExportToJsonTooltip", "Export To Json"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ExportToJson); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanExportToJson); InSection.AddMenuEntry("AvaRundown_ExportToJson", Label, ToolTip, FSlateIcon(), UIAction); } { const TAttribute<FText> Label = LOCTEXT("AvaRundown_ImportFromJson", "Import from Json"); const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ImportFromJsonTooltip", "Import from Json"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&ImportFromJson); UIAction.CanExecuteAction = FToolMenuCanExecuteAction::CreateStatic(&CanImportFromJson); InSection.AddMenuEntry("AvaRundown_ImportFromJson", Label, ToolTip, FSlateIcon(), UIAction); } }))
```

<a id="sym-839653"></a>

## UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102::__anon00bfb4420202::__anon00bfb4420302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.cpp, строка 186 · function

```
UE::AvaMediaEditor::Rundown::Private::__anon00bfb4420102::__anon00bfb4420202::__anon00bfb4420302(FToolMenuSection& InSection)
```

Лямбда AST · строки 186–205

```
185 Захват лямбды — []
188 Объявляет — const TAttribute<FText> Label = LOCTEXT("AvaRundown_ExportToJson", "Export to Json");
189 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ExportToJsonTooltip", "Export To Json");
191 Объявляет — FToolUIAction UIAction;
192 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ExportToJson)
193 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanExportToJson)
194 Вызывает InSection.AddMenuEntry("AvaRundown_ExportToJson", Label, ToolTip, FSlateIcon(), UIAction)
197 Объявляет — const TAttribute<FText> Label = LOCTEXT("AvaRundown_ImportFromJson", "Import from Json");
198 Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("AvaRundown_ImportFromJsonTooltip", "Import from Json");
200 Объявляет — FToolUIAction UIAction;
201 Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&ImportFromJson)
202 Записывает в UIAction.CanExecuteAction значение FToolMenuCanExecuteAction::CreateStatic(&CanImportFromJson)
203 Вызывает InSection.AddMenuEntry("AvaRundown_ImportFromJson", Label, ToolTip, FSlateIcon(), UIAction)
```

<a id="sym-839654"></a>

## UAssetDefinition_AvaRundown::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.h, строка 15 · prototype

```
FText UAssetDefinition_AvaRundown::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839642)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-839655"></a>

## UAssetDefinition_AvaRundown::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AvaRundown::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839643)

<a id="sym-839656"></a>

## UAssetDefinition_AvaRundown::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AvaRundown::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839644)

<a id="sym-839657"></a>

## UAssetDefinition_AvaRundown::GetAssetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AvaRundown::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839645)

<a id="sym-839658"></a>

## UAssetDefinition_AvaRundown::OpenAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundown.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_AvaRundown::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839646)

<a id="sym-839659"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.cpp, строка 10 · function

```
FText UAssetDefinition_AvaRundownMacroCollection::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AvaRundownMacroCollectionAction_Name", "Motion Design Rundown Macros". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("AvaRundownMacroCollectionAction_Name", "Motion Design Rundown Macros")
```

<a id="sym-839660"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AvaRundownMacroCollection::GetAssetClass() const
```

Возвращает результат UAvaRundownMacroCollection::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UAvaRundownMacroCollection::StaticClass()
```

<a id="sym-839661"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.cpp, строка 20 · function

```
FLinearColor UAssetDefinition_AvaRundownMacroCollection::GetAssetColor() const
```

AST · строки 20–24

```
22 Объявляет — static const FName RundownMacroCollectionAssetColorName(TEXT("AvaMediaEditor.AssetColors.RundownMacroCollection"));
23 Возвращает FAvaMediaEditorStyle::Get().GetColor(RundownMacroCollectionAssetColorName)
```

<a id="sym-839662"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.h, строка 15 · prototype

```
FText UAssetDefinition_AvaRundownMacroCollection::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839659)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-839663"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_AvaRundownMacroCollection::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839660)

<a id="sym-839664"></a>

## UAssetDefinition_AvaRundownMacroCollection::GetAssetColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AssetDefinition_AvaRundownMacroCollection.h, строка 17 · prototype

```
FLinearColor UAssetDefinition_AvaRundownMacroCollection::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839661)

<a id="sym-839665"></a>

## FAvaRundownCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownCommands.cpp, строка 7 · function

```
void FAvaRundownCommands::RegisterCommands()
```

AST · строки 7–176

```
9 Вызывает UI_COMMAND(AddTemplate , "Add Template" , "Adds a new Template to the Template List" , EUserInterfaceActionType::Button , FInputChord(EKeys::Insert))
15 Вызывает UI_COMMAND(CreatePageInstanceFromTemplate , "Create Page(s)" , "Adds a new copy of a Template into the main Page List" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Insert))
21 Вызывает UI_COMMAND(CreateComboTemplate , "Create Combo Template" , "Create a combination template that contains all selected templates. This is only relevant for transition logic templates. All templates that are to be merged into Combination Templates must be in different transition logic layers" , EUserInterfaceActionType::Button , FInputChord())
27 Вызывает UI_COMMAND(RemovePage , "Remove Pages" , "Removes the Selected Pages from the Page List" , EUserInterfaceActionType::Button , FInputChord(EKeys::Delete))
33 Вызывает UI_COMMAND(RenumberPage , "Renumber Pages" , "Renumbers the Id of the Selected Pages" , EUserInterfaceActionType::Button , FInputChord(EKeys::F3))
39 Вызывает UI_COMMAND(ReimportPage , "Reimport Page" , "Re-imports the selected page" , EUserInterfaceActionType::Button , FInputChord())
45 Вызывает UI_COMMAND(EditPageSource , "Edit Scene" , "Edit source Motion Design Asset of the selected page" , EUserInterfaceActionType::Button , FInputChord())
51 Вызывает UI_COMMAND(ExportPagesToRundown , "Export To Rundown" , "Export selected pages to a Rundown asset" , EUserInterfaceActionType::Button , FInputChord())
57 Вызывает UI_COMMAND(ExportPagesToJson , "Export To Json" , "Export selected pages to an external json file" , EUserInterfaceActionType::Button , FInputChord())
63 Вызывает UI_COMMAND(ExportPagesToXml , "Export To Xml" , "Export selected pages to an external xml file" , EUserInterfaceActionType::Button , FInputChord())
69 Вызывает UI_COMMAND(PreviewFrame , "Preview Frame" , "Runs the Selected Page without playing animations, but jumping to the Preview Frame set in each animation" , EUserInterfaceActionType::Button , FInputChord())
75 Вызывает UI_COMMAND(PreviewPlay , "Preview In" , "Runs the Selected Page displayed in the Page Preview" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Enter))
81 Вызывает UI_COMMAND(PreviewStop , "Preview Out" , "Stops the Page displayed in the Page Preview" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Multiply))
87 Вызывает UI_COMMAND(PreviewForceStop , "Force Preview Out" , "Forcibly stops the Page displayed in the Page Preview regardless of it's current state." , EUserInterfaceActionType::Button , FInputChord())
93 Вызывает UI_COMMAND(PreviewContinue , "Continue" , "Continues to play the Animation in the Current Page being Played if it has stopped" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Divide))
99 Вызывает UI_COMMAND(PreviewPlayNext , "Preview Next" , "Previews the Next Page in the Page List" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Control, EKeys::Subtract))
105 Вызывает UI_COMMAND(TakeToProgram , "Take To Program" , "Runs the current previewed page in the selected channel" , EUserInterfaceActionType::Button , FInputChord(EKeys::Enter))
111 Вызывает UI_COMMAND(Play , "Take In" , "Runs the Selected Page displayed in the selected channel" , EUserInterfaceActionType::Button , FInputChord(EModifierKey::Shift, EKeys::Enter))
117 Вызывает UI_COMMAND(UpdateValues , "Update Values" , "Update Values of the Selected Page displayed in the selected channel" , EUserInterfaceActionType::Button , FInputChord(EKeys::F5))
123 Вызывает UI_COMMAND(Stop , "Take Out" , "Stops the Page displayed in the selected channel" , EUserInterfaceActionType::Button , FInputChord(EKeys::Multiply))
129 Вызывает UI_COMMAND(ForceStop , "Force Take Out" , "Forcibly stops the Page displayed in the selected channel regardless of it's current state." , EUserInterfaceActionType::Button , FInputChord())
135 Вызывает UI_COMMAND(Continue , "Continue" , "Continues to play the Animation in the Current Page being Played if it has stopped" , EUserInterfaceActionType::Button , FInputChord(EKeys::Divide))
141 Вызывает UI_COMMAND(PlayNext , "Take Next" , "Takes the Next Page in the Page List" , EUserInterfaceActionType::Button , FInputChord(EKeys::Subtract))
147 Вызывает UI_COMMAND(LoadAllPages , "Load All Pages" , "Loads all the pages for play in their set channels" , EUserInterfaceActionType::Button , FInputChord(EKeys::L, EModifierKey::Control | EModifierKey::Shift | EModifierKey::Alt))
153 Вызывает UI_COMMAND(LoadNextPages , "Load Next Pages" , "Loads the next pages in program for play in its set channels" , EUserInterfaceActionType::Button , FInputChord(EKeys::L, EModifierKey::Control | EModifierKey::Shift))
159 Вызывает UI_COMMAND(LoadSelectedPages , "Load Selected Pages" , "Loads the selected pages for play in their set channels" , EUserInterfaceActionType::Button , FInputChord(EKeys::L, EModifierKey::Control))
165 Вызывает UI_COMMAND(ResetValuesToDefaults , "Reset To Defaults" , "Reset selected values to default values" , EUserInterfaceActionType::Button , FInputChord())
171 Вызывает UI_COMMAND(ResetValuesToTemplate , "Reset To Template" , "Reset selected values to template values" , EUserInterfaceActionType::Button , FInputChord())
```

<a id="sym-839666"></a>

## FAvaRundownCommands::FAvaRundownCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownCommands.h, строка 15 · function

```
FAvaRundownCommands::FAvaRundownCommands()
```

AST · строки 15–21

```
16 Инициализирует — : TCommands<FAvaRundownCommands>(TEXT("AvaRundown") , LOCTEXT("MotionDesignRundownCommands", "Motion Design Rundown") , NAME_None , FAvaMediaEditorStyle::Get().GetStyleSetName())
20 Пустое тело функции.
```

<a id="sym-839667"></a>

## FAvaRundownCommands::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownCommands.h, строка 24 · prototype

```
void FAvaRundownCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839665)

Комментарий исходника

```
Initialize commands
```

<a id="sym-839668"></a>

## UE::AvaRundownEditor::Private::IsActiveTabPartOfEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 41 · function

```
bool UE::AvaRundownEditor::Private::IsActiveTabPartOfEditor(FAvaRundownEditor & InRundownEditor)
```

AST · строки 41–45

```
43 Объявляет — const TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab();
44 Возвращает ActiveTab.IsValid() && InRundownEditor.GetAssociatedTabManager() == ActiveTab->GetTabManagerPtr()
```

<a id="sym-839669"></a>

## UE::AvaRundownEditor::Private::ShouldStopPagesOnClose

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 47 · function

```
bool UE::AvaRundownEditor::Private::ShouldStopPagesOnClose()
```

AST · строки 47–51

```
49 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
50 Возвращает RundownEditorSettings ? RundownEditorSettings->bShouldStopPagesOnClose : false
```

<a id="sym-839670"></a>

## UE::AvaRundownEditor::Private::GetMacroCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 53 · function

```
const UAvaRundownMacroCollection * UE::AvaRundownEditor::Private::GetMacroCollection()
```

AST · строки 53–62

```
55 Объявляет — const UAvaRundownEditorSettings* RundownEditorSettings = UAvaRundownEditorSettings::Get();
56 Если (!RundownEditorSettings || RundownEditorSettings->MacroCollection.IsNull())
58   Возвращает nullptr
61 Возвращает RundownEditorSettings->MacroCollection.LoadSynchronous()
```

<a id="sym-839671"></a>

## UE::AvaRundownEditor::Private::MakeInputChord

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 64 · function

```
FInputChord UE::AvaRundownEditor::Private::MakeInputChord(const FKeyEvent & InKeyEvent)
```

AST · строки 64–67

```
66 Возвращает FInputChord(InKeyEvent.GetKey(),InKeyEvent.IsShiftDown(), InKeyEvent.IsControlDown(), InKeyEvent.IsAltDown(), InKeyEvent.IsCommandDown())
```

<a id="sym-839672"></a>

## UE::AvaRundownEditor::Private::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 69 · function

```
FName UE::AvaRundownEditor::Private::GetName(EAvaRundownEditorMacroCommand InCommand)
```

Возвращает результат FAvaRundownEditorMacroCommands::GetShortCommandName с аргументами InCommand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FAvaRundownEditorMacroCommands::GetShortCommandName(InCommand)
```

<a id="sym-839673"></a>

## FAvaRundownEditorInputProcessor::FAvaRundownEditorInputProcessor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 78 · function

```
FAvaRundownEditorInputProcessor::FAvaRundownEditorInputProcessor(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak)
```

AST · строки 78–81

```
79 Инициализирует — : RundownEditorWeak(InRundownEditorWeak)
80 Пустое тело функции.
```

<a id="sym-839674"></a>

## FAvaRundownEditorInputProcessor::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 83 · function

```
void FAvaRundownEditorInputProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-839675"></a>

## FAvaRundownEditorInputProcessor::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 85 · function

```
bool FAvaRundownEditorInputProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 85–113

```
87 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
89   Если (!UE::AvaRundownEditor::Private::IsActiveTabPartOfEditor(*RundownEditor))
91     Возвращает false
95   Если (!RundownEditor->IsKeyRelevant(InKeyEvent))
97     Возвращает false
101   Объявляет — const TSharedPtr<SWidget> FocusedWidget = FSlateApplicationBase::Get().GetKeyboardFocusedWidget();
103   Если (FocusedWidget.IsValid() && FocusedWidget->OnKeyDown(FocusedWidget->GetTickSpaceGeometry(), InKeyEvent).IsEventHandled())
106     Возвращает true
110   Возвращает RundownEditor->HandleKeyDownEvent(InKeyEvent)
112 Возвращает false
```

<a id="sym-839676"></a>

## FAvaRundownEditor::FSharedConsoleCommands::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 125 · prototype

```
FAvaRundownEditor::FSharedConsoleCommands::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-839677"></a>

## FAvaRundownEditor::FSharedConsoleCommands::RegisterEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 127 · prototype

```
void FAvaRundownEditor::FSharedConsoleCommands::RegisterEditor(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839821)

<a id="sym-839678"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 128 · prototype

```
void FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor(FAvaRundownEditor * InRundownEditor)
```

[Разбор связанной реализации](symbols-0840.md#sym-839822)

<a id="sym-839679"></a>

## FAvaRundownEditor::FSharedConsoleCommands::GetSharedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 130 · prototype

```
TSharedPtr<FSharedConsoleCommands> FAvaRundownEditor::FSharedConsoleCommands::GetSharedInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-839680"></a>

## FAvaRundownEditor::FSharedConsoleCommands::FSharedConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 132 · function

```
FAvaRundownEditor::FSharedConsoleCommands::FSharedConsoleCommands(FPrivateToken)
```

Передаёт управление RegisterConsoleCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает RegisterConsoleCommands()
```

<a id="sym-839681"></a>

## FAvaRundownEditor::FSharedConsoleCommands::~FSharedConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 137 · function

```
FAvaRundownEditor::FSharedConsoleCommands::~FSharedConsoleCommands()
```

Передаёт управление UnregisterConsoleCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает UnregisterConsoleCommands()
```

<a id="sym-839682"></a>

## FAvaRundownEditor::FSharedConsoleCommands::RegisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 143 · prototype

```
void FAvaRundownEditor::FSharedConsoleCommands::RegisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839825)

<a id="sym-839683"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnregisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 144 · prototype

```
void FAvaRundownEditor::FSharedConsoleCommands::UnregisterConsoleCommands()
```

[Разбор связанной реализации](symbols-0840.md#sym-839826)

<a id="sym-839684"></a>

## FAvaRundownEditor::FSharedConsoleCommands::GetActiveRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 146 · prototype

```
TSharedPtr<FAvaRundownEditor> FAvaRundownEditor::FSharedConsoleCommands::GetActiveRundownEditor() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839827)

<a id="sym-839685"></a>

## FAvaRundownEditor::FSharedConsoleCommands::InvokeOnActiveEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 149 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::InvokeOnActiveEditor(InFunctionType InFunctionToInvoke) const
```

AST · строки 149–155

```
151 Если (const TSharedPtr<FAvaRundownEditor> ActiveRundownEditor = GetActiveRundownEditor())
153   Вызывает ::Invoke(InFunctionToInvoke, ActiveRundownEditor)
```

<a id="sym-839686"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StartAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 157 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::StartAutoPlayCommand(const TArray<FString> & InArgs) const
```

AST · строки 157–160

```
159 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StartAutoPlayCommand(InArgs);})
```

<a id="sym-839687"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StartAutoPlayCommand::__anon37deab610102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 159 · function

```
FAvaRundownEditor::FSharedConsoleCommands::StartAutoPlayCommand::__anon37deab610102(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [&InArgs]
159 Вызывает InRundownEditor->StartAutoPlayCommand(InArgs)
```

<a id="sym-839688"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 162 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::StopAutoPlayCommand(const TArray<FString> & InArgs) const
```

AST · строки 162–165

```
164 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StopAutoPlayCommand(InArgs);})
```

<a id="sym-839689"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopAutoPlayCommand::__anon37deab610202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 164 · function

```
FAvaRundownEditor::FSharedConsoleCommands::StopAutoPlayCommand::__anon37deab610202(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&InArgs]
164 Вызывает InRundownEditor->StopAutoPlayCommand(InArgs)
```

<a id="sym-839690"></a>

## FAvaRundownEditor::FSharedConsoleCommands::LoadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 167 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::LoadPageCommand(const TArray<FString> & InArgs) const
```

AST · строки 167–170

```
169 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->LoadPageCommand(InArgs);})
```

<a id="sym-839691"></a>

## FAvaRundownEditor::FSharedConsoleCommands::LoadPageCommand::__anon37deab610302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 169 · function

```
FAvaRundownEditor::FSharedConsoleCommands::LoadPageCommand::__anon37deab610302(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [&InArgs]
169 Вызывает InRundownEditor->LoadPageCommand(InArgs)
```

<a id="sym-839692"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnloadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 172 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::UnloadPageCommand(const TArray<FString> & InArgs) const
```

AST · строки 172–175

```
174 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->UnloadPageCommand(InArgs);})
```

<a id="sym-839693"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnloadPageCommand::__anon37deab610402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 174 · function

```
FAvaRundownEditor::FSharedConsoleCommands::UnloadPageCommand::__anon37deab610402(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [&InArgs]
174 Вызывает InRundownEditor->UnloadPageCommand(InArgs)
```

<a id="sym-839694"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopLayersPreviewCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 177 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::StopLayersPreviewCommand(const TArray<FString> & InArgs) const
```

AST · строки 177–180

```
179 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ false);})
```

<a id="sym-839695"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopLayersPreviewCommand::__anon37deab610502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 179 · function

```
FAvaRundownEditor::FSharedConsoleCommands::StopLayersPreviewCommand::__anon37deab610502(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [&InArgs]
179 Вызывает InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ false)
```

<a id="sym-839696"></a>

## FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersPreviewCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 182 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersPreviewCommand(const TArray<FString> & InArgs) const
```

AST · строки 182–185

```
184 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ true);})
```

<a id="sym-839697"></a>

## FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersPreviewCommand::__anon37deab610602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 184 · function

```
FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersPreviewCommand::__anon37deab610602(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [&InArgs]
184 Вызывает InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ true)
```

<a id="sym-839698"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopLayersProgramCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 187 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::StopLayersProgramCommand(const TArray<FString> & InArgs) const
```

AST · строки 187–190

```
189 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ false);})
```

<a id="sym-839699"></a>

## FAvaRundownEditor::FSharedConsoleCommands::StopLayersProgramCommand::__anon37deab610702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 189 · function

```
FAvaRundownEditor::FSharedConsoleCommands::StopLayersProgramCommand::__anon37deab610702(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [&InArgs]
189 Вызывает InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ false)
```

<a id="sym-839700"></a>

## FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersProgramCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 192 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersProgramCommand(const TArray<FString> & InArgs) const
```

AST · строки 192–195

```
194 Вызывает InvokeOnActiveEditor([&InArgs](const TSharedPtr<FAvaRundownEditor>& InRundownEditor){InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ true);})
```

<a id="sym-839701"></a>

## FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersProgramCommand::__anon37deab610802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 194 · function

```
FAvaRundownEditor::FSharedConsoleCommands::ForceStopLayersProgramCommand::__anon37deab610802(const TSharedPtr<FAvaRundownEditor>& InRundownEditor)
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [&InArgs]
194 Вызывает InRundownEditor->StopLayersCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ true)
```

<a id="sym-839702"></a>

## FAvaRundownEditor::FAvaRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 203 · function

```
FAvaRundownEditor::FAvaRundownEditor()
```

AST · строки 203–204

```
204 Пустое тело функции.
```

<a id="sym-839703"></a>

## FAvaRundownEditor::~FAvaRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 206 · function

```
FAvaRundownEditor::~FAvaRundownEditor()
```

AST · строки 206–239

```
208 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
210 Если (IsValid(Rundown))
212   Вызывает Rundown->GetOnActiveListChanged().RemoveAll(this)
213   Вызывает Rundown->GetOnPageListChanged().RemoveAll(this)
214   Вызывает Rundown->GetOnPagePlayerAdded().RemoveAll(this)
215   Вызывает Rundown->GetOnCanClosePlaybackContext().RemoveAll(this)
217   Если (Rundown->CanClosePlaybackContext())
219     Объявляет — const bool bStopPages = bStopPagesOnCloseOverride.IsSet() ? bStopPagesOnCloseOverride.GetValue() : UE::AvaRundownEditor::Private::ShouldStopPagesOnClose();
222     Вызывает Rundown->ClosePlaybackContext(bStopPages)
226 Если (InputProcessor.IsValid() && FSlateApplication::IsInitialized())
228   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputProcessor)
231 Если (IAvaMediaModule::IsModuleLoaded())
235   Вызывает IAvaMediaModule::Get().GetManagedInstanceCache().Flush()
238 Вызывает FSharedConsoleCommands::UnregisterEditor(this)
```

<a id="sym-839704"></a>

## FAvaRundownEditor::InitRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 241 · function

```
void FAvaRundownEditor::InitRundownEditor(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InInitToolkitHost,UAvaRundown * InRundown)
```

AST · строки 241–278

```
245 Если (FSlateApplication::IsInitialized())
247   Записывает в InputProcessor значение MakeShared<FAvaRundownEditorInputProcessor>(SharedThis(this))
248   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputProcessor)
251 Записывает в AvaRundown значение InRundown
253 Вызывает CreateRundownCommands()
255 Если (IsValid(InRundown))
257   Вызывает InRundown->GetOnActiveListChanged().AddSP(this, &FAvaRundownEditor::OnActiveListChanged)
258   Вызывает InRundown->GetOnPageListChanged().AddSP(this, &FAvaRundownEditor::OnPageListChanged)
259   Вызывает InRundown->GetOnPagePlayerAdded().AddSP(this, &FAvaRundownEditor::HandleOnPagePlayerAdded)
260   Вызывает InRundown->GetOnCanClosePlaybackContext().AddSP(this, &FAvaRundownEditor::OnCanClosePlaybackContext)
261   Вызывает InRundown->InitializePlaybackContext()
264 Объявляет — const FName RundownEditorAppName(TEXT("MotionDesignRundownEditorApp"));
265 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
266 Объявляет — constexpr bool bCreateDefaultToolbar = true;
268 Вызывает InitAssetEditor(InMode , InInitToolkitHost , RundownEditorAppName , FTabManager::FLayout::NullLayout , bCreateDefaultStandaloneMenu , bCreateDefaultToolbar , InRundown)
276 Вызывает RegisterApplicationModes()
277 Вызывает FSharedConsoleCommands::RegisterEditor(SharedThis(this))
```

<a id="sym-839705"></a>

## FAvaRundownEditor::IsKeyRelevant

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 280 · function

```
bool FAvaRundownEditor::IsKeyRelevant(const FKeyEvent & InKeyEvent) const
```

AST · строки 280–295

```
282 Если (ReadPageWidget.IsValid() && ReadPageWidget->IsKeyRelevant(InKeyEvent))
284   Возвращает true
287 Объявляет — using namespace UE::AvaRundownEditor::Private;
288 Объявляет — const UAvaRundownMacroCollection* MacroCollection = GetMacroCollection();
289 Если (MacroCollection && MacroCollection->HasBindingFor(MakeInputChord(InKeyEvent)))
291   Возвращает true
294 Возвращает false
```

<a id="sym-839706"></a>

## FAvaRundownEditor::HandleKeyDownEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 297 · function

```
bool FAvaRundownEditor::HandleKeyDownEvent(const FKeyEvent & InKeyEvent)
```

AST · строки 297–326

```
299 Если (ReadPageWidget.IsValid() && ReadPageWidget->ProcessRundownKeyDown(InKeyEvent))
301   Возвращает true
305 Объявляет — using namespace UE::AvaRundownEditor::Private;
306 Объявляет — const UAvaRundownMacroCollection* MacroCollection = GetMacroCollection();
307 Если (!MacroCollection)
309   Возвращает false
312 Объявляет — const FInputChord InputChord = MakeInputChord(InKeyEvent);
313 Объявляет — const int32 NumCommandsFound = MacroCollection->ForEachCommand(InputChord, [this](const FAvaRundownMacroCommand& InCommand) { if (const FMacroCommandFunction* CommandFunction = GetBindableMacroCommands().Find(InCommand.Name)) { TArray<FString> Args; InCommand.Arguments.ParseIntoArrayWS(Args, TEXT(",")); (*CommandFunction)(Args); return true; } return false; });
325 Возвращает NumCommandsFound > 0
```

<a id="sym-839707"></a>

## FAvaRundownEditor::HandleKeyDownEvent::__anon37deab610902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 314 · function

```
FAvaRundownEditor::HandleKeyDownEvent::__anon37deab610902(const FAvaRundownMacroCommand& InCommand)
```

Лямбда AST · строки 314–323

```
313 Захват лямбды — [this]
315 Если (const FMacroCommandFunction* CommandFunction = GetBindableMacroCommands().Find(InCommand.Name))
317   Объявляет — TArray<FString> Args;
318   Вызывает InCommand.Arguments.ParseIntoArrayWS(Args, TEXT(","))
319   Вызывает (*CommandFunction)(Args)
320   Возвращает true
322 Возвращает false
```

<a id="sym-839708"></a>

## FAvaRundownEditor::GetTemplateListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 328 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetTemplateListWidget() const
```

Возвращает результат GetListWidget с аргументами FAvaRundownTemplatePageListTabFactory::TabID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–331

```
330 Возвращает GetListWidget(FAvaRundownTemplatePageListTabFactory::TabID)
```

<a id="sym-839709"></a>

## FAvaRundownEditor::GetInstanceListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 333 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetInstanceListWidget() const
```

Возвращает результат GetListWidget с аргументами FAvaRundownInstancedPageListTabFactory::TabID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает GetListWidget(FAvaRundownInstancedPageListTabFactory::TabID)
```

<a id="sym-839710"></a>

## FAvaRundownEditor::GetListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 338 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetListWidget(const FAvaRundownPageListReference & InPageListReference) const
```

AST · строки 338–351

```
340 Если (InPageListReference.Type == EAvaRundownPageListType::Template)
342   Возвращает GetListWidget(FAvaRundownTemplatePageListTabFactory::TabID)
345 Если (InPageListReference.Type == EAvaRundownPageListType::Instance)
347   Возвращает GetListWidget(FAvaRundownInstancedPageListTabFactory::TabID)
350 Возвращает GetListWidget(FAvaRundownSubListDocumentTabFactory::GetTabId(InPageListReference))
```

<a id="sym-839711"></a>

## FAvaRundownEditor::GetListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 353 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetListWidget(const FName & InTabId) const
```

AST · строки 353–373

```
355 Если (TabManager.IsValid())
357   Объявляет — TSharedPtr<SDockTab> FoundTab = TabManager->FindExistingLiveTab(InTabId);
359   Если (FoundTab.IsValid())
361     Объявляет — TSharedPtr<SWidget> Content = FoundTab->GetContent();
363     Если (Content->GetWidgetClass().GetWidgetType() == SAvaRundownPageList::StaticWidgetClass().GetWidgetType() || Content->GetWidgetClass().GetWidgetType() == SAvaRundownInstancedPageList::StaticWidgetClass().GetWidgetType() || Content->GetWidgetClass().GetWidgetType() == SAvaRundownTemplatePageList::StaticWidgetClass().GetWidgetType())
367       Возвращает StaticCastSharedPtr<SAvaRundownPageList>(Content)
372 Возвращает nullptr
```

<a id="sym-839712"></a>

## FAvaRundownEditor::GetActiveListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 375 · function

```
TSharedPtr<SAvaRundownInstancedPageList> FAvaRundownEditor::GetActiveListWidget() const
```

AST · строки 375–408

```
377 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
379 Если (!IsValid(Rundown))
381   Возвращает nullptr
384 Объявляет — const FAvaRundownPageListReference& ActiveList = Rundown->GetActivePageListReference();
386 Если (ActiveList.Type == EAvaRundownPageListType::Template)
388   Возвращает nullptr
391 Объявляет — TSharedPtr<SAvaRundownPageList> PageList;
393 Если (ActiveList.Type == EAvaRundownPageListType::Instance)
395   Записывает в PageList значение GetListWidget(FAvaRundownInstancedPageListTabFactory::TabID)
397 Иначе
397   Если (ActiveList.Type == EAvaRundownPageListType::View)
399     Записывает в PageList значение GetListWidget(FAvaRundownSubListDocumentTabFactory::GetTabId(ActiveList))
402 Если (PageList.IsValid() && PageList->GetWidgetClass().GetWidgetType() == SAvaRundownInstancedPageList::StaticWidgetClass().GetWidgetType())
404   Возвращает StaticCastSharedPtr<SAvaRundownInstancedPageList>(PageList)
407 Возвращает nullptr
```

<a id="sym-839713"></a>

## FAvaRundownEditor::GetFocusedListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 410 · function

```
TSharedPtr<SAvaRundownPageList> FAvaRundownEditor::GetFocusedListWidget() const
```

AST · строки 410–429

```
412 Если (TabManager.IsValid())
414   Объявляет — const TSharedPtr<SDockTab> ActiveTab = FGlobalTabmanager::Get()->GetActiveTab();
416   Если (ActiveTab.IsValid() && const_cast<FAvaRundownEditor*>(this)->GetAssociatedTabManager() == ActiveTab->GetTabManagerPtr())
418     Объявляет — const TSharedPtr<SWidget> Content = ActiveTab->GetContent();
420     Если (Content->GetWidgetClass().GetWidgetType() == SAvaRundownPageList::StaticWidgetClass().GetWidgetType() || Content->GetWidgetClass().GetWidgetType() == SAvaRundownInstancedPageList::StaticWidgetClass().GetWidgetType() || Content->GetWidgetClass().GetWidgetType() == SAvaRundownTemplatePageList::StaticWidgetClass().GetWidgetType())
424       Возвращает StaticCastSharedPtr<SAvaRundownPageList>(Content)
428 Возвращает nullptr
```

<a id="sym-839714"></a>

## FAvaRundownEditor::GetFirstSelectedPageOnActiveSubListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 431 · function

```
int32 FAvaRundownEditor::GetFirstSelectedPageOnActiveSubListWidget() const
```

AST · строки 431–441

```
433 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
435 Если (ActiveWidget.IsValid())
437   Возвращает ActiveWidget->GetFirstSelectedPageId()
440 Возвращает FAvaRundownPage::InvalidPageId
```

<a id="sym-839715"></a>

## FAvaRundownEditor::GetSelectedPagesOnActiveSubListWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 443 · function

```
TConstArrayView<int32> FAvaRundownEditor::GetSelectedPagesOnActiveSubListWidget() const
```

AST · строки 443–453

```
445 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
447 Если (ActiveWidget.IsValid())
449   Возвращает ActiveWidget->GetSelectedPageIds()
452 Возвращает {}
```

<a id="sym-839716"></a>

## FAvaRundownEditor::GetSelectedPagesOnFocusedWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 455 · function

```
TConstArrayView<int32> FAvaRundownEditor::GetSelectedPagesOnFocusedWidget() const
```

AST · строки 455–464

```
457 Объявляет — const TSharedPtr<SAvaRundownPageList> FocusedWidget = GetFocusedListWidget();
458 Если (FocusedWidget.IsValid())
460   Возвращает FocusedWidget->GetSelectedPageIds()
463 Возвращает {}
```

<a id="sym-839717"></a>

## FAvaRundownEditor::CanAddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 466 · function

```
bool FAvaRundownEditor::CanAddTemplate() const
```

AST · строки 466–474

```
468 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
469 Если (IsValid(Rundown))
471   Возвращает Rundown->CanAddPage()
473 Возвращает false
```

<a id="sym-839718"></a>

## FAvaRundownEditor::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 476 · function

```
void FAvaRundownEditor::AddTemplate()
```

AST · строки 476–490

```
478 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
480 Если (IsValid(Rundown))
482   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddTemplate", "Add Template"));
483   Вызывает Rundown->Modify()
485   Если (Rundown->AddTemplate() == FAvaRundownPage::InvalidPageId)
487     Вызывает Transaction.Cancel()
```

<a id="sym-839719"></a>

## FAvaRundownEditor::CanPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 492 · function

```
bool FAvaRundownEditor::CanPlaySelectedPage() const
```

AST · строки 492–502

```
494 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
496 Если (ActiveWidget.IsValid())
498   Возвращает ActiveWidget->CanPlaySelectedPage()
501 Возвращает false
```

<a id="sym-839720"></a>

## FAvaRundownEditor::PlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 504 · function

```
void FAvaRundownEditor::PlaySelectedPage()
```

AST · строки 504–512

```
506 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
508 Если (ActiveWidget.IsValid())
510   Вызывает ActiveWidget->PlaySelectedPage()
```

<a id="sym-839721"></a>

## FAvaRundownEditor::CanUpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 514 · function

```
bool FAvaRundownEditor::CanUpdateValuesOnSelectedPage() const
```

AST · строки 514–518

```
516 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
517 Возвращает ActiveWidget.IsValid() ? ActiveWidget->CanUpdateValuesOnSelectedPage() : false
```

<a id="sym-839722"></a>

## FAvaRundownEditor::UpdateValuesOnSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 520 · function

```
void FAvaRundownEditor::UpdateValuesOnSelectedPage()
```

AST · строки 520–528

```
522 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
524 Если (ActiveWidget.IsValid())
526   Вызывает ActiveWidget->UpdateValuesOnSelectedPage()
```

<a id="sym-839723"></a>

## FAvaRundownEditor::CanStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 530 · function

```
bool FAvaRundownEditor::CanStopSelectedPage(bool bInForce) const
```

AST · строки 530–540

```
532 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
534 Если (ActiveWidget.IsValid())
536   Возвращает ActiveWidget->CanStopSelectedPage(bInForce)
539 Возвращает false
```

<a id="sym-839724"></a>

## FAvaRundownEditor::StopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 542 · function

```
void FAvaRundownEditor::StopSelectedPage(bool bInForce)
```

AST · строки 542–550

```
544 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
546 Если (ActiveWidget.IsValid())
548   Вызывает ActiveWidget->StopSelectedPage(bInForce)
```

<a id="sym-839725"></a>

## FAvaRundownEditor::CanContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 552 · function

```
bool FAvaRundownEditor::CanContinueSelectedPage() const
```

AST · строки 552–562

```
554 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
556 Если (ActiveWidget.IsValid())
558   Возвращает ActiveWidget->CanContinueSelectedPage()
561 Возвращает false
```

<a id="sym-839726"></a>

## FAvaRundownEditor::ContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 564 · function

```
void FAvaRundownEditor::ContinueSelectedPage()
```

AST · строки 564–572

```
566 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
568 Если (ActiveWidget.IsValid())
570   Вызывает ActiveWidget->ContinueSelectedPage()
```

<a id="sym-839727"></a>

## FAvaRundownEditor::CanPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 574 · function

```
bool FAvaRundownEditor::CanPlayNextPage() const
```

AST · строки 574–584

```
576 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
578 Если (ActiveWidget.IsValid())
580   Возвращает ActiveWidget->CanPlayNextPage()
583 Возвращает false
```

<a id="sym-839728"></a>

## FAvaRundownEditor::PlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 586 · function

```
void FAvaRundownEditor::PlayNextPage()
```

AST · строки 586–594

```
588 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
590 Если (ActiveWidget.IsValid())
592   Вызывает ActiveWidget->PlayNextPage()
```

<a id="sym-839729"></a>

## FAvaRundownEditor::CanLoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 596 · function

```
bool FAvaRundownEditor::CanLoadAllPages() const
```

AST · строки 596–600

```
598 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget();
599 Возвращает ActivePageList && ActivePageList->CanLoadAllPages()
```

<a id="sym-839730"></a>

## FAvaRundownEditor::LoadAllPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 602 · function

```
void FAvaRundownEditor::LoadAllPages()
```

AST · строки 602–608

```
604 Если (const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget())
606   Вызывает ActivePageList->LoadAllPages()
```

<a id="sym-839731"></a>

## FAvaRundownEditor::CanLoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 610 · function

```
bool FAvaRundownEditor::CanLoadNextPages() const
```

AST · строки 610–614

```
612 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget();
613 Возвращает ActivePageList && ActivePageList->CanLoadNextPages()
```

<a id="sym-839732"></a>

## FAvaRundownEditor::LoadNextPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 616 · function

```
void FAvaRundownEditor::LoadNextPages()
```

AST · строки 616–622

```
618 Если (const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget())
620   Вызывает ActivePageList->LoadNextPages()
```

<a id="sym-839733"></a>

## FAvaRundownEditor::CanLoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 624 · function

```
bool FAvaRundownEditor::CanLoadSelectedPages() const
```

AST · строки 624–628

```
626 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget();
627 Возвращает ActivePageList && ActivePageList->CanLoadSelectedPages()
```

<a id="sym-839734"></a>

## FAvaRundownEditor::LoadSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 630 · function

```
void FAvaRundownEditor::LoadSelectedPages()
```

AST · строки 630–636

```
632 Если (const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = GetActiveListWidget())
634   Вызывает ActivePageList->LoadSelectedPages()
```

<a id="sym-839735"></a>

## FAvaRundownEditor::CanPreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 638 · function

```
bool FAvaRundownEditor::CanPreviewPlaySelectedPage() const
```

AST · строки 638–657

```
640 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
642 Если (ActiveWidget.IsValid())
644   Если (ActiveWidget->CanPreviewPlaySelectedPage())
646     Возвращает true
650   Если (const TSharedPtr<SAvaRundownPageList> TemplateWidget = GetTemplateListWidget())
652     Возвращает TemplateWidget->CanPreviewPlaySelectedPage()
656 Возвращает false
```

<a id="sym-839736"></a>

## FAvaRundownEditor::PreviewPlaySelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 659 · function

```
void FAvaRundownEditor::PreviewPlaySelectedPage(bool bInToMark)
```

AST · строки 659–675

```
661 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
663 Если (ActiveWidget.IsValid())
666   Если (ActiveWidget->CanPreviewPlaySelectedPage())
668     Вызывает ActiveWidget->PreviewPlaySelectedPage(bInToMark)
670   Иначе
670     Если (const TSharedPtr<SAvaRundownPageList> TemplateWidget = GetTemplateListWidget())
672       Вызывает TemplateWidget->PreviewPlaySelectedPage(bInToMark)
```

<a id="sym-839737"></a>

## FAvaRundownEditor::CanPreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 677 · function

```
bool FAvaRundownEditor::CanPreviewStopSelectedPage(bool bInForce) const
```

AST · строки 677–687

```
679 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
681 Если (ActiveWidget.IsValid())
683   Возвращает ActiveWidget->CanPreviewStopSelectedPage(bInForce)
686 Возвращает false
```

<a id="sym-839738"></a>

## FAvaRundownEditor::PreviewStopSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 689 · function

```
void FAvaRundownEditor::PreviewStopSelectedPage(bool bInForce)
```

AST · строки 689–697

```
691 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
693 Если (ActiveWidget.IsValid())
695   Вызывает ActiveWidget->PreviewStopSelectedPage(bInForce)
```

<a id="sym-839739"></a>

## FAvaRundownEditor::CanPreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 699 · function

```
bool FAvaRundownEditor::CanPreviewContinueSelectedPage() const
```

AST · строки 699–709

```
701 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
703 Если (ActiveWidget.IsValid())
705   Возвращает ActiveWidget->CanPreviewContinueSelectedPage()
708 Возвращает false
```

<a id="sym-839740"></a>

## FAvaRundownEditor::PreviewContinueSelectedPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 711 · function

```
void FAvaRundownEditor::PreviewContinueSelectedPage()
```

AST · строки 711–719

```
713 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
715 Если (ActiveWidget.IsValid())
717   Вызывает ActiveWidget->PreviewContinueSelectedPage()
```

<a id="sym-839741"></a>

## FAvaRundownEditor::CanPreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 721 · function

```
bool FAvaRundownEditor::CanPreviewPlayNextPage() const
```

AST · строки 721–731

```
723 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
725 Если (ActiveWidget.IsValid())
727   Возвращает ActiveWidget->CanPreviewPlayNextPage()
730 Возвращает false
```

<a id="sym-839742"></a>

## FAvaRundownEditor::PreviewPlayNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 733 · function

```
void FAvaRundownEditor::PreviewPlayNextPage()
```

AST · строки 733–741

```
735 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
737 Если (ActiveWidget.IsValid())
739   Вызывает ActiveWidget->PreviewPlayNextPage()
```

<a id="sym-839743"></a>

## FAvaRundownEditor::CanTakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 743 · function

```
bool FAvaRundownEditor::CanTakeToProgram() const
```

AST · строки 743–753

```
745 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
747 Если (ActiveWidget.IsValid())
749   Возвращает ActiveWidget->CanTakeToProgram()
752 Возвращает false
```

<a id="sym-839744"></a>

## FAvaRundownEditor::TakeToProgram

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 755 · function

```
void FAvaRundownEditor::TakeToProgram() const
```

AST · строки 755–763

```
757 Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> ActiveWidget = GetActiveListWidget();
759 Если (ActiveWidget.IsValid())
761   Вызывает ActiveWidget->TakeToProgram()
```

<a id="sym-839745"></a>

## FAvaRundownEditor::CanCreateInstancesFromSelectedTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 765 · function

```
bool FAvaRundownEditor::CanCreateInstancesFromSelectedTemplates() const
```

AST · строки 765–785

```
767 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
769 Если (!IsValid(Rundown))
771   Возвращает false
774 Объявляет — const TSharedPtr<SAvaRundownPageList> TemplateListWidget = GetTemplateListWidget();
776 Если (!TemplateListWidget)
778   Возвращает false
781 Объявляет — const bool bHasSelectedPages = TemplateListWidget.IsValid() && (TemplateListWidget->GetSelectedPageIds().IsEmpty() == false);
782 Объявляет — const bool bCanAddPage = Rundown->CanAddPage();
784 Возвращает bHasSelectedPages && bCanAddPage
```

<a id="sym-839746"></a>

## FAvaRundownEditor::CreateInstancesFromSelectedTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 787 · function

```
void FAvaRundownEditor::CreateInstancesFromSelectedTemplates()
```

AST · строки 787–821

```
789 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
791 Если (!IsValid(Rundown))
793   Завершает вызов без значения
796 Объявляет — const TSharedPtr<SAvaRundownPageList> TemplateListWidget = GetTemplateListWidget();
798 Если (!TemplateListWidget)
800   Завершает вызов без значения
803 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateInstancesFromSelectedTemplates", "Create Instances From Selected Templates"));
804 Вызывает Rundown->Modify()
806 Объявляет — const TArray<int32> AddedPages = Rundown->AddPagesFromTemplates(TemplateListWidget->GetSelectedPageIds());
808 Если (!AddedPages.IsEmpty())
810   Объявляет — const TSharedPtr<SAvaRundownInstancedPageList> PageListWidget = GetActiveListWidget();
812   Если (PageListWidget.IsValid() && PageListWidget->GetPageListReference().Type == EAvaRundownPageListType::View)
814     Вызывает Rundown->AddPagesToSubList(PageListWidget->GetPageListReference(), AddedPages)
817 Иначе
819   Вызывает Transaction.Cancel()
```

<a id="sym-839747"></a>

## FAvaRundownEditor::CanRemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 823 · function

```
bool FAvaRundownEditor::CanRemoveSelectedPages() const
```

AST · строки 823–836

```
825 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
827 Если (!IsValid(Rundown))
829   Возвращает false
832 Объявляет — const TSharedPtr<SAvaRundownPageList> PageListWidget = GetFocusedListWidget();
834 Возвращает PageListWidget.IsValid() && (PageListWidget->GetSelectedPageIds().IsEmpty() == false) && Rundown->CanRemovePages(PageListWidget->GetSelectedPageIds())
```

<a id="sym-839748"></a>

## FAvaRundownEditor::RemoveSelectedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 838 · function

```
void FAvaRundownEditor::RemoveSelectedPages()
```

AST · строки 838–860

```
840 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
842 Если (!IsValid(Rundown))
844   Завершает вызов без значения
847 Объявляет — const TSharedPtr<SAvaRundownPageList> PageListWidget = GetFocusedListWidget();
848 Если (PageListWidget.IsValid())
850   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveSelectedPages", "Remove Selected Pages"));
851   Вызывает Rundown->Modify()
853   Объявляет — const int32 RemovedCount = Rundown->RemovePages(PageListWidget->GetSelectedPageIds());
855   Если (RemovedCount == 0)
857     Вызывает Transaction.Cancel()
```

<a id="sym-839749"></a>

## FAvaRundownEditor::RefreshSubListTabs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 862 · function

```
void FAvaRundownEditor::RefreshSubListTabs()
```

AST · строки 862–872

```
864 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
865 Если (IsValid(Rundown))
867   Перебор — for (const FAvaRundownSubList& SubList : Rundown->GetSubLists())
869     Вызывает RefreshSubListTab(UAvaRundown::CreateSubListReference(SubList), /*bInSetActive*/false)
```

<a id="sym-839750"></a>

## FAvaRundownEditor::RequestCloseDocumentTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 874 · function

```
bool FAvaRundownEditor::RequestCloseDocumentTab(const FName & InDocumentTabId)
```

AST · строки 874–884

```
876 Если (TabManager)
878   Если (const TSharedPtr<SDockTab> DocumentTab = TabManager->FindExistingLiveTab(InDocumentTabId))
880     Возвращает DocumentTab->RequestCloseTab()
883 Возвращает false
```

<a id="sym-839751"></a>

## FAvaRundownEditor::UnregisterDocumentTabFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 886 · function

```
void FAvaRundownEditor::UnregisterDocumentTabFactory(const FName & InDocumentTabId)
```

AST · строки 886–894

```
888 Объявляет — const TSharedPtr<FApplicationMode> AppMode = GetCurrentModePtr();
889 Если (AppMode.IsValid())
891   Объявляет — const TSharedRef<FAvaRundownAppMode> RundownAppMode = StaticCastSharedRef<FAvaRundownAppMode>(AppMode.ToSharedRef());
892   Вызывает RundownAppMode->UnregisterDocumentTabFactory(InDocumentTabId, TabManager)
```

<a id="sym-839752"></a>

## FAvaRundownEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 896 · function

```
FName FAvaRundownEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "AvaRundownEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 896–899

```
898 Возвращает TEXT("AvaRundownEditor")
```

<a id="sym-839753"></a>

## FAvaRundownEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 901 · function

```
FText FAvaRundownEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "RundownAppLabel", "Motion Design Rundown Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает LOCTEXT("RundownAppLabel", "Motion Design Rundown Editor")
```

<a id="sym-839754"></a>

## FAvaRundownEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 906 · function

```
FString FAvaRundownEditor::GetWorldCentricTabPrefix() const
```

AST · строки 906–909

```
908 Возвращает LOCTEXT("RundownScriptPrefix", "Script ").ToString()
```

<a id="sym-839755"></a>

## FAvaRundownEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 911 · function

```
FLinearColor FAvaRundownEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.3f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 911–914

```
913 Возвращает FLinearColor(0.0f, 0.0f, 0.3f, 0.5f)
```

<a id="sym-839756"></a>

## FAvaRundownEditor::OnRequestClose

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 916 · function

```
bool FAvaRundownEditor::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 916–942

```
918 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
922 Если (IsValid(Rundown) && InCloseReason == EAssetEditorCloseReason::AssetEditorHostClosed)
924   Если (Rundown->IsPlaying())
927     Объявляет — const FText MessageText = LOCTEXT("StopPagesOnExitQuestion", "The editor is closing and some pages are still playing, do you want to stop all pages?");
930     Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNoCancel, EAppReturnType::Yes, MessageText);
932     Если (Reply == EAppReturnType::Cancel)
934       Возвращает false
937     Записывает в bStopPagesOnCloseOverride значение (Reply == EAppReturnType::Yes)
941 Возвращает FWorkflowCentricApplication::OnRequestClose(InCloseReason)
```

<a id="sym-839757"></a>

## FAvaRundownEditor::MakeReadPageWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 944 · function

```
TSharedRef<SWidget> FAvaRundownEditor::MakeReadPageWidget()
```

AST · строки 944–947

```
946 Возвращает SAssignNew(ReadPageWidget, SAvaRundownReadPage, SharedThis(this))
```

<a id="sym-839758"></a>

## FAvaRundownEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 949 · function

```
void FAvaRundownEditor::ExtendToolBar(TSharedPtr<FExtender> InExtender)
```

AST · строки 949–955

```
951 Вызывает InExtender->AddToolBarExtension("Asset" , EExtensionHook::After , ToolkitCommands , FToolBarExtensionDelegate::CreateSP(this, &FAvaRundownEditor::FillPageToolBar))
```

<a id="sym-839759"></a>

## FAvaRundownEditor::FillPageToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 957 · function

```
void FAvaRundownEditor::FillPageToolBar(FToolBarBuilder & OutToolBarBuilder)
```

AST · строки 957–1002

```
959 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
961 Вызывает OutToolBarBuilder.BeginSection(TEXT("Pages"))
963 Вызывает OutToolBarBuilder.AddToolBarButton(RundownCommands.AddTemplate)
964 Вызывает OutToolBarBuilder.AddToolBarButton(RundownCommands.CreatePageInstanceFromTemplate)
965 Вызывает OutToolBarBuilder.AddToolBarButton(RundownCommands.RemovePage)
967 Вызывает OutToolBarBuilder.EndSection()
969 Вызывает OutToolBarBuilder.AddSeparator()
971 Вызывает OutToolBarBuilder.BeginSection(TEXT("Broadcast"))
973 Вызывает OutToolBarBuilder.AddToolBarButton(FExecuteAction::CreateStatic(&FAvaBroadcastEditor::OpenBroadcastEditor) , NAME_None , LOCTEXT("Broadcast_Label", "Broadcast") , LOCTEXT("Broadcast_ToolTip", "Opens the Motion Design Broadcast Editor Window") , TAttribute<FSlateIcon>::Create([]() { return IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon(); }))
978 Вызывает OutToolBarBuilder.AddComboButton( FUIAction(FExecuteAction() , FCanExecuteAction::CreateLambda([](){ return !UAvaBroadcast::Get().IsBroadcastingAnyChannel();})) , FOnGetContent::CreateSP(this, &FAvaRundownEditor::MakeProfileComboButton) , TAttribute<FText>(this, &FAvaRundownEditor::GetCurrentProfileName) , LOCTEXT("Profile_ToolTip", "Pick between different Profiles") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Profile") , false)
986 Вызывает OutToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([]{ UAvaBroadcast::Get().StartBroadcast();}) , FCanExecuteAction::CreateLambda([]{ return !UAvaBroadcast::Get().IsBroadcastingAllChannels();})) , NAME_None , LOCTEXT("Play_Label", "Start All Channels") , LOCTEXT("Play_ToolTip", "Starts Broadcast on all Idle Channels") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play"))
993 Вызывает OutToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateLambda([]{ UAvaBroadcast::Get().StopBroadcast();}) , FCanExecuteAction::CreateLambda([]{ return UAvaBroadcast::Get().IsBroadcastingAnyChannel();})) , NAME_None , LOCTEXT("Stop_Label", "Stop All Channels") , LOCTEXT("Stop_ToolTip", "Stops Broadcast on all Live Channels") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop"))
1001 Вызывает OutToolBarBuilder.EndSection()
```

<a id="sym-839760"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 977 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610a02()
```

Лямбда AST · строки 977–977

```
977 Захват лямбды — []
977 Возвращает IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon()
```

<a id="sym-839761"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 980 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610b02()
```

Лямбда AST · строки 980–980

```
980 Захват лямбды — []
980 Возвращает !UAvaBroadcast::Get().IsBroadcastingAnyChannel()
```

<a id="sym-839762"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 987 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610c02
```

Лямбда AST · строки 987–987

```
987 Захват лямбды — []
987 Вызывает UAvaBroadcast::Get().StartBroadcast()
```

<a id="sym-839763"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 988 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610d02
```

Лямбда AST · строки 988–988

```
988 Захват лямбды — []
988 Возвращает !UAvaBroadcast::Get().IsBroadcastingAllChannels()
```

<a id="sym-839764"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 994 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610e02
```

Лямбда AST · строки 994–994

```
994 Захват лямбды — []
994 Вызывает UAvaBroadcast::Get().StopBroadcast()
```

<a id="sym-839765"></a>

## FAvaRundownEditor::FillPageToolBar::__anon37deab610f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 995 · function

```
FAvaRundownEditor::FillPageToolBar::__anon37deab610f02
```

Лямбда AST · строки 995–995

```
995 Захват лямбды — []
995 Возвращает UAvaBroadcast::Get().IsBroadcastingAnyChannel()
```

<a id="sym-839766"></a>

## FAvaRundownEditor::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1004 · function

```
UAvaRundown * FAvaRundownEditor::GetRundown() const
```

Возвращает результат AvaRundown.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1004–1007

```
1006 Возвращает AvaRundown.Get()
```

<a id="sym-839767"></a>

## FAvaRundownEditor::BeginModify

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1009 · function

```
void FAvaRundownEditor::BeginModify()
```

AST · строки 1009–1015

```
1011 Если (AvaRundown.IsValid())
1013   Вызывает AvaRundown->Modify(/*bAlwaysMarkDirty*/false)
```

<a id="sym-839768"></a>

## FAvaRundownEditor::MarkAsModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1017 · function

```
void FAvaRundownEditor::MarkAsModified()
```

AST · строки 1017–1023

```
1019 Если (AvaRundown.IsValid() && AvaRundown->CanModify())
1021   Вызывает AvaRundown->MarkPackageDirty()
```

<a id="sym-839769"></a>

## FAvaRundownEditor::OnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1025 · function

```
void FAvaRundownEditor::OnPageListChanged(const FAvaRundownPageListChangeParams & InParams)
```

Передаёт управление RefreshSubListTab с аргументами InParams.PageListReference. Сам вызов записан как отдельная инструкция.

AST · строки 1025–1029

```
1028 Вызывает RefreshSubListTab(InParams.PageListReference)
```

<a id="sym-839770"></a>

## FAvaRundownEditor::OnActiveListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1031 · function

```
void FAvaRundownEditor::OnActiveListChanged()
```

AST · строки 1031–1041

```
1033 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
1034 Если (!IsValid(Rundown))
1036   Завершает вызов без значения
1039 Объявляет — const FAvaRundownPageListReference& ActiveList = Rundown->GetActivePageListReference();
1040 Вызывает RefreshSubListTab(ActiveList, /*bInSetActive*/true)
```

<a id="sym-839771"></a>

## FAvaRundownEditor::HandleOnPagePlayerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1043 · function

```
void FAvaRundownEditor::HandleOnPagePlayerAdded(UAvaRundown * InRundown,UAvaRundownPagePlayer * InPagePlayer)
```

AST · строки 1043–1071

```
1045 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1047 Если (!IsValid(Rundown) || InRundown != Rundown || !IsValid(InPagePlayer))
1049   Завершает вызов без значения
1053 Если (InPagePlayer->bIsPreview)
1055   Объявляет — const UAvaRundownEditorSettings* Settings = UAvaRundownEditorSettings::Get();
1056   Если (Settings && Settings->bAutoStartPreviewBroadcastChannel)
1058     Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1059     Если (Broadcast.GetCurrentProfile().GetChannel(InPagePlayer->ChannelFName).IsValidChannel())
1061       Вызывает Broadcast.ConditionalStartBroadcastChannel(InPagePlayer->ChannelFName)
1063     Иначе
1063       Если (InPagePlayer->ChannelFName != UE::AvaMedia::Playback::DefaultPreviewChannelName)
1065         Вызывает UE_LOGF(LogAvaBroadcast, Warning, "Start Broadcast failed: Channel \"%ls\" of Profile \"%ls\" is not valid.", *InPagePlayer->ChannelFName.ToString(), *GetCurrentProfileName().ToString())
```

<a id="sym-839772"></a>

## FAvaRundownEditor::OnCanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1073 · function

```
void FAvaRundownEditor::OnCanClosePlaybackContext(const UAvaRundown * InRundown,bool & bOutResult) const
```

AST · строки 1073–1080

```
1075 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
1076 Если (Rundown != nullptr && InRundown == Rundown)
1078   Записывает в bOutResult значение false
```

<a id="sym-839773"></a>

## FAvaRundownEditor::CreateSubListTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1082 · function

```
TSharedPtr<SDockTab> FAvaRundownEditor::CreateSubListTab(const FAvaRundownPageListReference & InSubListReference)
```

AST · строки 1082–1102

```
1084 Объявляет — const TSharedPtr<FApplicationMode> AppMode = GetCurrentModePtr();
1086 Если (AppMode.IsValid())
1088   Объявляет — const FName TabId = FAvaRundownSubListDocumentTabFactory::GetTabId(InSubListReference);
1089   Объявляет — const TSharedRef<FAvaRundownAppMode> RundownAppMode = StaticCastSharedRef<FAvaRundownAppMode>(AppMode.ToSharedRef());
1090   Объявляет — TSharedPtr<FDocumentTabFactory> DocTabFactory = RundownAppMode->GetDocumentTabFactory(TabId);
1092   Если (!DocTabFactory.IsValid())
1094     Записывает в DocTabFactory значение MakeShared<FAvaRundownSubListDocumentTabFactory>(InSubListReference, SharedThis(this))
1095     Вызывает RundownAppMode->RegisterDocumentTabFactory(DocTabFactory, TabManager)
1098   Возвращает TabManager->TryInvokeTab(TabId)
1101 Возвращает nullptr
```

<a id="sym-839774"></a>

## FAvaRundownEditor::RefreshSubListTab

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1104 · function

```
void FAvaRundownEditor::RefreshSubListTab(const FAvaRundownPageListReference & InSubListReference,bool bInSetActive)
```

AST · строки 1104–1142

```
1106 Если (InSubListReference.Type != EAvaRundownPageListType::View)
1108   Завершает вызов без значения
1111 Объявляет — const UAvaRundown* Rundown = AvaRundown.Get();
1112 Если (!IsValid(Rundown))
1114   Завершает вызов без значения
1117 Объявляет — const FName TabId = FAvaRundownSubListDocumentTabFactory::GetTabId(InSubListReference);
1119 Объявляет — TSharedPtr<SDockTab> SubListTab = TabManager->FindExistingLiveTab(TabId);
1121 Если (Rundown->IsValidSubList(InSubListReference))
1123   Если (!SubListTab.IsValid())
1125     Записывает в SubListTab значение CreateSubListTab(InSubListReference)
1128   Если (SubListTab.IsValid() && bInSetActive)
1130     Вызывает SubListTab->ActivateInParent(ETabActivationCause::SetDirectly)
1131     Вызывает SubListTab->DrawAttention()
1134 Иначе
1136   Если (SubListTab.IsValid())
1138     Вызывает SubListTab->RequestCloseTab()
1139     Вызывает UnregisterDocumentTabFactory(TabId)
```

<a id="sym-839775"></a>

## FAvaRundownEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1144 · function

```
void FAvaRundownEditor::RegisterApplicationModes()
```

AST · строки 1144–1158

```
1146 Объявляет — TArray<TSharedRef<FApplicationMode>> ApplicationModes;
1147 Объявляет — TSharedPtr<FAvaRundownEditor> This = SharedThis(this);
1149 Вызывает ApplicationModes.Add(MakeShared<FAvaRundownDefaultMode>(This))
1152 Перебор — for (const TSharedRef<FApplicationMode>& AppMode : ApplicationModes)
1154   Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
1157 Вызывает SetCurrentMode(FAvaRundownDefaultMode::DefaultMode)
```

<a id="sym-839776"></a>

## FAvaRundownEditor::CreateRundownCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1160 · function

```
void FAvaRundownEditor::CreateRundownCommands()
```

AST · строки 1160–1242

```
1164 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
1166 Вызывает ToolkitCommands->MapAction(RundownCommands.Play, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PlaySelectedPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPlaySelectedPage))
1170 Вызывает ToolkitCommands->MapAction(RundownCommands.UpdateValues, FExecuteAction::CreateSP(this, &FAvaRundownEditor::UpdateValuesOnSelectedPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanUpdateValuesOnSelectedPage))
1174 Вызывает ToolkitCommands->MapAction(RundownCommands.Stop, FExecuteAction::CreateSP(this, &FAvaRundownEditor::StopSelectedPage, false), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanStopSelectedPage, false))
1178 Вызывает ToolkitCommands->MapAction(RundownCommands.ForceStop, FExecuteAction::CreateSP(this, &FAvaRundownEditor::StopSelectedPage, true), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanStopSelectedPage, true))
1182 Вызывает ToolkitCommands->MapAction(RundownCommands.Continue, FExecuteAction::CreateSP(this, &FAvaRundownEditor::ContinueSelectedPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanContinueSelectedPage))
1186 Вызывает ToolkitCommands->MapAction(RundownCommands.PlayNext, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PlayNextPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPlayNextPage))
1190 Вызывает ToolkitCommands->MapAction(RundownCommands.LoadAllPages, FExecuteAction::CreateSP(this, &FAvaRundownEditor::LoadAllPages), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanLoadAllPages))
1194 Вызывает ToolkitCommands->MapAction(RundownCommands.LoadNextPages, FExecuteAction::CreateSP(this, &FAvaRundownEditor::LoadNextPages), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanLoadNextPages))
1198 Вызывает ToolkitCommands->MapAction(RundownCommands.LoadSelectedPages, FExecuteAction::CreateSP(this, &FAvaRundownEditor::LoadSelectedPages), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanLoadSelectedPages))
1202 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewFrame, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewPlaySelectedPage, true), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewPlaySelectedPage))
1206 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewPlay, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewPlaySelectedPage, false), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewPlaySelectedPage))
1210 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewContinue, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewContinueSelectedPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewContinueSelectedPage))
1214 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewStop, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewStopSelectedPage, false), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewStopSelectedPage, false))
1218 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewForceStop, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewStopSelectedPage, true), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewStopSelectedPage, true))
1222 Вызывает ToolkitCommands->MapAction(RundownCommands.PreviewPlayNext, FExecuteAction::CreateSP(this, &FAvaRundownEditor::PreviewPlayNextPage), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanPreviewPlayNextPage))
1226 Вызывает ToolkitCommands->MapAction(RundownCommands.TakeToProgram, FExecuteAction::CreateSP(this, &FAvaRundownEditor::TakeToProgram), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanTakeToProgram))
1230 Вызывает ToolkitCommands->MapAction(RundownCommands.AddTemplate, FExecuteAction::CreateSP(this, &FAvaRundownEditor::AddTemplate), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanAddTemplate))
1234 Вызывает ToolkitCommands->MapAction(RundownCommands.CreatePageInstanceFromTemplate, FExecuteAction::CreateSP(this, &FAvaRundownEditor::CreateInstancesFromSelectedTemplates), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanCreateInstancesFromSelectedTemplates))
1238 Вызывает ToolkitCommands->MapAction(RundownCommands.RemovePage, FExecuteAction::CreateSP(this, &FAvaRundownEditor::RemoveSelectedPages), FCanExecuteAction::CreateSP(this, &FAvaRundownEditor::CanRemoveSelectedPages))
```

<a id="sym-839777"></a>

## FAvaRundownEditor::GetCurrentProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1244 · function

```
FText FAvaRundownEditor::GetCurrentProfileName() const
```

AST · строки 1244–1247

```
1246 Возвращает FText::FromName(UAvaBroadcast::Get().GetCurrentProfileName())
```

<a id="sym-839778"></a>

## FAvaRundownEditor::MakeProfileComboButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1249 · function

```
TSharedRef<SWidget> FAvaRundownEditor::MakeProfileComboButton()
```

AST · строки 1249–1264

```
1251 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1253 Объявляет — TArray<FName> ProfileNames = UAvaBroadcast::Get().GetProfileNames();
1254 Перебор — for (FName ProfileName : ProfileNames)
1256   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(ProfileName) , FText::GetEmpty() , FSlateIcon() , FUIAction(FExecuteAction::CreateLambda([ProfileName](){ UAvaBroadcast::Get().SetCurrentProfile(ProfileName);})) )
1263 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-839779"></a>

## FAvaRundownEditor::MakeProfileComboButton::__anon37deab611002

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1259 · function

```
FAvaRundownEditor::MakeProfileComboButton::__anon37deab611002()
```

Лямбда AST · строки 1259–1259

```
1259 Захват лямбды — [ProfileName]
1259 Вызывает UAvaBroadcast::Get().SetCurrentProfile(ProfileName)
```

<a id="sym-839780"></a>

## FAvaRundownEditor::StartAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1266 · function

```
void FAvaRundownEditor::StartAutoPlayCommand(const TArray<FString> & InArgs)
```

AST · строки 1266–1271

```
1268 Объявляет — const double PlayInterval = (InArgs.Num() > 0) ? FCString::Atod(*InArgs[0]) : FAutoPlayTicker::DefaultPlayInterval;
1269 Вызывает UE_LOGF(LogAvaRundown, Log, "Rundown auto play started, interval: %f seconds.", PlayInterval)
1270 Записывает в AutoPlayTicker значение MakeUnique<FAutoPlayTicker>(SharedThis(this), PlayInterval)
```

<a id="sym-839781"></a>

## FAvaRundownEditor::StopAutoPlayCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1273 · function

```
void FAvaRundownEditor::StopAutoPlayCommand(const TArray<FString> & InArgs)
```

Передаёт управление CancelAutoPlay без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1276

```
1275 Вызывает CancelAutoPlay()
```

<a id="sym-839782"></a>

## FAvaRundownEditor::CancelAutoPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1278 · function

```
void FAvaRundownEditor::CancelAutoPlay()
```

AST · строки 1278–1294

```
1280 Если (AutoPlayTicker && !AutoPlayTicker->bIsCancelled)
1283   Записывает в AutoPlayTicker->bIsCancelled значение true
1285   Объявляет — TWeakPtr<FAvaRundownEditor> RundownEditorWeak(SharedThis(this));
1286   Вызывает AsyncTask(ENamedThreads::GameThread, [RundownEditorWeak]() { if (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin()) { RundownEditor->AutoPlayTicker.Reset(); } })
```

<a id="sym-839783"></a>

## FAvaRundownEditor::CancelAutoPlay::__anon37deab611102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1287 · function

```
FAvaRundownEditor::CancelAutoPlay::__anon37deab611102()
```

Лямбда AST · строки 1287–1292

```
1286 Захват лямбды — [RundownEditorWeak]
1288 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
1290   Вызывает RundownEditor->AutoPlayTicker.Reset()
```

<a id="sym-839784"></a>

## FAvaRundownEditor::LoadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1296 · function

```
void FAvaRundownEditor::LoadPageCommand(const TArray<FString> & InArgs)
```

AST · строки 1296–1331

```
1298 Объявляет — FString Errors;
1299 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, /*bInPreview*/ false, Errors);
1301 Если (!Errors.IsEmpty())
1303   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in Load Page command: %ls", *Errors)
1306 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1309 Объявляет — auto LoadPage = [Rundown](int32 InPageId, bool bInIsPreview, FName InChannelName) { if (Rundown->GetPageLoadingManager().RequestLoadPage(InPageId, bInIsPreview, InChannelName)) { UE_LOGF(LogAvaRundown, Display, "Loaded page %d for channel \"%ls\".", InPageId, *InChannelName.ToString()); } };
1317 Объявляет — const FName PreviewChannelName = UAvaRundown::GetDefaultPreviewChannelName();
1319 Перебор — for (const int32 PageId : PageIds)
1321   Объявляет — const FAvaRundownPage& Page = AvaRundown->GetPage(PageId);
1322   Если (Page.IsValidPage())
1324     Если (!Page.IsTemplate())
1326       Вызывает LoadPage(PageId, false, Page.GetChannelName())
1328     Вызывает LoadPage(PageId, true, PreviewChannelName)
```

<a id="sym-839785"></a>

## FAvaRundownEditor::LoadPageCommand::__anon37deab611202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1310 · function

```
FAvaRundownEditor::LoadPageCommand::__anon37deab611202(int32 InPageId, bool bInIsPreview, FName InChannelName)
```

Лямбда AST · строки 1310–1315

```
1309 Захват лямбды — [Rundown]
1311 Если (Rundown->GetPageLoadingManager().RequestLoadPage(InPageId, bInIsPreview, InChannelName))
1313   Вызывает UE_LOGF(LogAvaRundown, Display, "Loaded page %d for channel \"%ls\".", InPageId, *InChannelName.ToString())
```

<a id="sym-839786"></a>

## FAvaRundownEditor::UnloadPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1333 · function

```
void FAvaRundownEditor::UnloadPageCommand(const TArray<FString> & InArgs)
```

AST · строки 1333–1368

```
1335 Объявляет — FString Errors;
1336 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, /*bInPreview*/ false, Errors);
1338 Если (!Errors.IsEmpty())
1340   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in Unload Page command: %ls", *Errors)
1343 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1346 Объявляет — auto UnloadPage = [Rundown](int32 InPageId, const FName& InChannelName) { if (Rundown->UnloadPage(InPageId, InChannelName.ToString())) { UE_LOGF(LogAvaRundown, Display, "Unloaded page %d for channel \"%ls\".", InPageId, *InChannelName.ToString()); } };
1354 Объявляет — const FName PreviewChannelName = UAvaRundown::GetDefaultPreviewChannelName();
1356 Перебор — for (const int32 PageId : PageIds)
1358   Объявляет — const FAvaRundownPage& Page = AvaRundown->GetPage(PageId);
1359   Если (Page.IsValidPage())
1361     Если (!Page.IsTemplate())
1363       Вызывает UnloadPage(PageId, Page.GetChannelName())
1365     Вызывает UnloadPage(PageId, PreviewChannelName)
```

<a id="sym-839787"></a>

## FAvaRundownEditor::UnloadPageCommand::__anon37deab611302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1347 · function

```
FAvaRundownEditor::UnloadPageCommand::__anon37deab611302(int32 InPageId, const FName& InChannelName)
```

Лямбда AST · строки 1347–1352

```
1346 Захват лямбды — [Rundown]
1348 Если (Rundown->UnloadPage(InPageId, InChannelName.ToString()))
1350   Вызывает UE_LOGF(LogAvaRundown, Display, "Unloaded page %d for channel \"%ls\".", InPageId, *InChannelName.ToString())
```

<a id="sym-839788"></a>

## FAvaRundownEditor::PlayPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1370 · function

```
void FAvaRundownEditor::PlayPageCommand(const TArray<FString> & InArgs,EAvaRundownPagePlayType InPlayType)
```

AST · строки 1370–1388

```
1372 Объявляет — const bool bPreview = UE::AvaRundown::IsPreviewPlayType(InPlayType);
1374 Объявляет — FString Errors;
1375 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, bPreview, Errors);
1377 Если (!Errors.IsEmpty())
1379   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in Play Page command: %ls", *Errors)
1382 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1384 Если (Rundown && !PageIds.IsEmpty())
1386   Вызывает Rundown->PlayPages(PageIds, InPlayType, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-839789"></a>

## FAvaRundownEditor::ContinuePageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1390 · function

```
void FAvaRundownEditor::ContinuePageCommand(const TArray<FString> & InArgs,bool bInPreview)
```

AST · строки 1390–1409

```
1392 Объявляет — FString Errors;
1393 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, bInPreview, Errors);
1395 Если (!Errors.IsEmpty())
1397   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in Continue Page command: %ls", *Errors)
1400 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1402 Перебор — for (const int32 PageId : PageIds)
1404   Если (Rundown->CanContinuePage(PageId, bInPreview))
1406     Вызывает Rundown->ContinuePage(PageId, bInPreview)
```

<a id="sym-839790"></a>

## FAvaRundownEditor::PlayNextPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1411 · function

```
void FAvaRundownEditor::PlayNextPageCommand(const TArray<FString> & InArgs,bool bInPreview)
```

AST · строки 1411–1427

```
1413 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1414 Если (!AvaRundown.IsValid())
1416   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in Continue Page command: invalid rundown.")
1417   Завершает вызов без значения
1420 Объявляет — const int32 NextPageId = FAvaRundownPlaybackUtils::GetPageIdToPlayNext( Rundown, UAvaRundown::InstancePageList, bInPreview, bInPreview ? UAvaRundown::GetDefaultPreviewChannelName() : NAME_None);
1423 Если (FAvaRundownPlaybackUtils::IsPageIdValid(NextPageId))
1425   Вызывает Rundown->PlayPage(NextPageId, bInPreview ? EAvaRundownPagePlayType::PreviewFromFrame : EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-839791"></a>

## FAvaRundownEditor::StopPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1429 · function

```
void FAvaRundownEditor::StopPageCommand(const TArray<FString> & InArgs,bool bInPreview,bool bInForce)
```

AST · строки 1429–1449

```
1431 Объявляет — FString Errors;
1432 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, bInPreview, Errors);
1434 Если (!Errors.IsEmpty())
1436   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in \"Stop Page\" command: %ls", *Errors)
1439 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1440 Если (!Rundown)
1442   Завершает вызов без значения
1445 Если (Rundown && !PageIds.IsEmpty())
1447   Вызывает Rundown->StopPages(PageIds, bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default, bInPreview)
```

<a id="sym-839792"></a>

## FAvaRundownEditor::StopLayersCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1451 · function

```
void FAvaRundownEditor::StopLayersCommand(const TArray<FString> & InArgs,bool bInPreview,bool bInForce)
```

AST · строки 1451–1513

```
1454 Если (InArgs.Num() < 2)
1456   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in \"Stop Layers\" command: Too few arguments, need at least ChannelName and one layer name")
1457   Завершает вызов без значения
1460 Объявляет — const FName ChannelName(*InArgs[0]);
1462 Объявляет — bool bAnyChannel = false;
1463 Если (InArgs[0] == TEXT("all") || InArgs[0] == TEXT("any"))
1465   Записывает в bAnyChannel значение true
1468 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1469 Если (!Rundown)
1471   Завершает вызов без значения
1474 Объявляет — TArray<FName> LayerNames;
1475 Вызывает LayerNames.Reserve(InArgs.Num())
1476 Перебор — for (const FString& Arg : InArgs)
1478   Вызывает LayerNames.Add(FName(*Arg))
1480 Вызывает LayerNames.RemoveAtSwap(0)
1483 Объявляет — TMap<FName, TArray<FAvaTagHandle>> AllLayers;
1486 Перебор — for (const UAvaRundownPagePlayer* PagePlayer : Rundown->GetPagePlayers())
1488   Если (!PagePlayer || PagePlayer->bIsPreview != bInPreview || (!bAnyChannel && PagePlayer->ChannelFName != ChannelName))
1492     Переходит к следующей итерации — continue;
1495   Объявляет — TArray<FAvaTagHandle>& Layers = AllLayers.FindOrAdd(PagePlayer->ChannelFName);
1497   Вызывает PagePlayer->ForEachInstancePlayer([&Layers, &LayerNames](const UAvaRundownPlaybackInstancePlayer* InInstancePlayer) { if (LayerNames.Contains(InInstancePlayer->TransitionLayer.ToName())) { FAvaRundownPlaybackUtils::AddTagHandleUnique(Layers, InInstancePlayer->TransitionLayer); } })
1506 Объявляет — const EAvaRundownPageStopOptions StopOptions = bInForce ? EAvaRundownPageStopOptions::ForceNoTransition : EAvaRundownPageStopOptions::Default;
1508 Перебор — for (TPair<FName, TArray<FAvaTagHandle>>& Layers : AllLayers)
1510   Вызывает UE_LOGF(LogAvaRundown, Log, "Stopping layers: %ls in channel %ls.", *FString::JoinBy(Layers.Value, TEXT(", "), [](const FAvaTagHandle& InTag){return InTag.ToString();}), *Layers.Key.ToString())
1511   Вызывает Rundown->StopLayers(Layers.Key, Layers.Value, StopOptions)
```

<a id="sym-839793"></a>

## FAvaRundownEditor::StopLayersCommand::__anon37deab611402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1498 · function

```
FAvaRundownEditor::StopLayersCommand::__anon37deab611402(const UAvaRundownPlaybackInstancePlayer* InInstancePlayer)
```

Лямбда AST · строки 1498–1503

```
1497 Захват лямбды — [&Layers, &LayerNames]
1499 Если (LayerNames.Contains(InInstancePlayer->TransitionLayer.ToName()))
1501   Вызывает FAvaRundownPlaybackUtils::AddTagHandleUnique(Layers, InInstancePlayer->TransitionLayer)
```

<a id="sym-839794"></a>

## FAvaRundownEditor::StopLayersCommand::__anon37deab611502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1510 · function

```
FAvaRundownEditor::StopLayersCommand::__anon37deab611502(const FAvaTagHandle& InTag)
```

Лямбда AST · строки 1510–1510

```
1510 Захват лямбды — []
1510 Возвращает InTag.ToString()
```

<a id="sym-839795"></a>

## FAvaRundownEditor::TakeToProgramCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1515 · function

```
void FAvaRundownEditor::TakeToProgramCommand(const TArray<FString> & InArgs)
```

AST · строки 1515–1537

```
1517 Объявляет — FString Errors;
1518 Объявляет — const TArray<int32> PageIds = ArgumentsToPageIds(InArgs, /*bInPreview*/ true, Errors);
1520 Если (!Errors.IsEmpty())
1522   Вызывает UE_LOGF(LogAvaRundown, Error, "Errors in \"Take To Program\" command: %ls", *Errors)
1525 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1526 Если (!Rundown)
1528   Завершает вызов без значения
1531 Объявляет — const TArray<int32> PageIdsToPlay = FAvaRundownPlaybackUtils::GetPagesToTakeToProgram(Rundown, PageIds);
1533 Если (!PageIdsToPlay.IsEmpty())
1535   Вызывает Rundown->PlayPages(PageIdsToPlay, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-839796"></a>

## FAvaRundownEditor::StopPageTransitionCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1539 · function

```
void FAvaRundownEditor::StopPageTransitionCommand(const TArray<FString> & InArgs)
```

AST · строки 1539–1571

```
1541 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1542 Если (!Rundown)
1544   Вызывает UE_LOGF(LogAvaRundown, Error, "No valid rundown available.")
1545   Завершает вызов без значения
1548 Объявляет — const UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1549 Объявляет — TArray<FString> ChannelNames;
1550 Вызывает ChannelNames.Reserve(Broadcast.GetChannelNameCount())
1551 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Broadcast.GetChannelNameCount(); ++ChannelIndex)
1553   Вызывает ChannelNames.Add(Broadcast.GetChannelName(ChannelIndex).ToString())
1557 Перебор — for (const FString& Argument : InArgs)
1559   Перебор — for (const FString& ChannelName : ChannelNames)
1561     Если (ChannelName == Argument || ChannelName.Contains(Argument))
1563       Объявляет — const int32 NumTransitionsStopped = Rundown->StopPageTransitionsForChannel(FName(*ChannelName));
1564       Если (NumTransitionsStopped > 0)
1566         Вызывает UE_LOGF(LogAvaRundown, Log, "Stopped %d transition(s) on channel %ls.", NumTransitionsStopped, *ChannelName)
```

<a id="sym-839797"></a>

## FAvaRundownEditor::StartChannelCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1573 · function

```
void FAvaRundownEditor::StartChannelCommand(const TArray<FString> & InArgs)
```

AST · строки 1573–1594

```
1575 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1576 Если (InArgs.IsEmpty() || InArgs[0] == TEXT("all"))
1578   Вызывает Broadcast.StartBroadcast()
1579   Завершает вызов без значения
1582 Перебор — for (const FString& Argument : InArgs)
1584   Объявляет — FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannelMutable(FName(Argument));
1585   Если (Channel.IsValidChannel())
1587     Вызывает Channel.StartChannelBroadcast()
1589   Иначе
1591     Вызывает UE_LOGF(LogAvaRundown, Error, "Argument \"%ls\" is not a valid channel name.", *Argument)
```

<a id="sym-839798"></a>

## FAvaRundownEditor::StopChannelCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1596 · function

```
void FAvaRundownEditor::StopChannelCommand(const TArray<FString> & InArgs)
```

AST · строки 1596–1617

```
1598 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
1599 Если (InArgs.IsEmpty() || InArgs[0] == TEXT("all"))
1601   Вызывает Broadcast.StopBroadcast()
1602   Завершает вызов без значения
1605 Перебор — for (const FString& Argument : InArgs)
1607   Объявляет — FAvaBroadcastOutputChannel& Channel = Broadcast.GetCurrentProfile().GetChannelMutable(FName(Argument));
1608   Если (Channel.IsValidChannel())
1610     Вызывает Channel.StopChannelBroadcast()
1612   Иначе
1614     Вызывает UE_LOGF(LogAvaRundown, Error, "Argument \"%ls\" is not a valid channel name.", *Argument)
```

<a id="sym-839799"></a>

## FAvaRundownEditor::ArgumentsToPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1619 · function

```
TArray<int32> FAvaRundownEditor::ArgumentsToPageIds(const TArray<FString> & InArgs,bool bInPreview,FString & OutErrors) const
```

AST · строки 1619–1688

```
1621 Если (!AvaRundown.IsValid())
1623   Записывает в OutErrors значение TEXT("invalid rundown.")
1624   Возвращает {}
1627 Объявляет — UAvaRundown* Rundown = AvaRundown.Get();
1629 Объявляет — TSet<int32> PageIds;
1631 Перебор — for (const FString& Arg : InArgs)
1633   Если (Arg.IsNumeric())
1635     Объявляет — const int32 PageId = FCString::Atoi(*Arg);
1636     Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
1637     Если (!Page.IsValidPage())
1639       Обновляет OutErrors операцией += с FString::Printf(TEXT("argument \"%s\" is not a valid page Id. "), *Arg)
1640       Переходит к следующей итерации — continue;
1642     Вызывает PageIds.Add(PageId)
1644   Иначе
1644     Если (Arg == TEXT("all"))
1646       Перебор — for (const FAvaRundownPage& Page : Rundown->GetInstancedPages().Pages)
1648         Вызывает PageIds.Add(Page.GetPageId())
1650       Перебор — for (const FAvaRundownPage& Page : Rundown->GetTemplatePages().Pages)
1652         Вызывает PageIds.Add(Page.GetPageId())
1655     Иначе
1655       Если (Arg == TEXT("any"))
1657         Если (bInPreview)
1659           Вызывает PageIds.Append(Rundown->GetPreviewingPageIds())
1661         Иначе
1663           Вызывает PageIds.Append(Rundown->GetPlayingPageIds())
1666       Иначе
1666         Если (Arg == TEXT("selected"))
1668           Вызывает PageIds.Append(GetSelectedPagesOnFocusedWidget())
1670         Иначе
1670           Если (UAvaBroadcast::Get().GetChannelIndex(FName(Arg)) != INDEX_NONE)
1673             Если (bInPreview)
1675               Вызывает PageIds.Append(Rundown->GetPreviewingPageIds(FName(Arg)))
1677             Иначе
1679               Вызывает PageIds.Append(Rundown->GetPlayingPageIds(FName(Arg)))
1682           Иначе
1684             Обновляет OutErrors операцией += с FString::Printf(TEXT("argument \"%s\" is not recognized. Supported arguments: pageId, channelName, \"all\" or \"any\". "), *Arg)
1687 Возвращает PageIds.Array()
```

<a id="sym-839800"></a>

## FAvaRundownEditor::GetBindableMacroCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1690 · function

```
const FAvaRundownEditor::FBindableMacroCommands & FAvaRundownEditor::GetBindableMacroCommands()
```

Границы Ctags · строки 1690–1714

```
1692 Если (BindableMacroCommands.IsEmpty())
1694   Объявляет — using namespace UE::AvaRundownEditor::Private;
1695   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::LoadPage), [this](const TArray<FString>& InArgs){LoadPageCommand(InArgs);})
1696   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::UnloadPage), [this](const TArray<FString>& InArgs){UnloadPageCommand(InArgs);})
1697   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::TakeIn), [this](const TArray<FString>& InArgs){PlayPageCommand(InArgs, EAvaRundownPagePlayType::PlayFromStart);})
1698   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::TakeOut), [this](const TArray<FString>& InArgs){StopPageCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ false);})
1699   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::ForceTakeOut), [this](const TArray<FString>& InArgs){StopPageCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ true);})
1700   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::TakeNext), [this](const TArray<FString>& InArgs){PlayNextPageCommand(InArgs, /*bInPreview*/ false);})
1701   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::Continue), [this](const TArray<FString>& InArgs){ContinuePageCommand(InArgs, /*bInPreview*/ false);})
1702   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::PreviewIn), [this](const TArray<FString>& InArgs){PlayPageCommand(InArgs, EAvaRundownPagePlayType::PreviewFromStart);})
1703   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::PreviewOut), [this](const TArray<FString>& InArgs){StopPageCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ false);})
1704   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::ForcePreviewOut), [this](const TArray<FString>& InArgs){StopPageCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ true);})
1705   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::PreviewNext), [this](const TArray<FString>& InArgs){PlayNextPageCommand(InArgs, /*bInPreview*/ true);})
1706   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::ContinuePreview), [this](const TArray<FString>& InArgs){ContinuePageCommand(InArgs, /*bInPreview*/ true);})
1707   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::TakeToProgram), [this](const TArray<FString>& InArgs){TakeToProgramCommand(InArgs);})
1708   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::StopPageTransition), [this](const TArray<FString>& InArgs){StopPageTransitionCommand(InArgs);})
1709   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::StartChannel), [this](const TArray<FString>& InArgs){StartChannelCommand(InArgs);})
1710   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::StopChannel), [this](const TArray<FString>& InArgs){StopChannelCommand(InArgs);})
1711   Вызывает BindableMacroCommands.Add(GetName(EAvaRundownEditorMacroCommand::PreviewFrame), [this](const TArray<FString>& InArgs){PlayPageCommand(InArgs, EAvaRundownPagePlayType::PreviewFromFrame);})
1713 Возвращает BindableMacroCommands
```

<a id="sym-839801"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1695 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611602(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1695–1695

```
1695 Захват лямбды — [this]
1695 Вызывает LoadPageCommand(InArgs)
```

<a id="sym-839802"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1696 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611702(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1696–1696

```
1696 Захват лямбды — [this]
1696 Вызывает UnloadPageCommand(InArgs)
```

<a id="sym-839803"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1697 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611802(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1697–1697

```
1697 Захват лямбды — [this]
1697 Вызывает PlayPageCommand(InArgs, EAvaRundownPagePlayType::PlayFromStart)
```

<a id="sym-839804"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1698 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611902(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1698–1698

```
1698 Захват лямбды — [this]
1698 Вызывает StopPageCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ false)
```

<a id="sym-839805"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1699 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611a02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1699–1699

```
1699 Захват лямбды — [this]
1699 Вызывает StopPageCommand(InArgs, /*bInPreview*/ false, /*bInForce*/ true)
```

<a id="sym-839806"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1700 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611b02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1700–1700

```
1700 Захват лямбды — [this]
1700 Вызывает PlayNextPageCommand(InArgs, /*bInPreview*/ false)
```

<a id="sym-839807"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1701 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611c02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1701–1701

```
1701 Захват лямбды — [this]
1701 Вызывает ContinuePageCommand(InArgs, /*bInPreview*/ false)
```

<a id="sym-839808"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1702 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611d02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1702–1702

```
1702 Захват лямбды — [this]
1702 Вызывает PlayPageCommand(InArgs, EAvaRundownPagePlayType::PreviewFromStart)
```

<a id="sym-839809"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1703 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611e02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1703–1703

```
1703 Захват лямбды — [this]
1703 Вызывает StopPageCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ false)
```

<a id="sym-839810"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1704 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab611f02(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1704–1704

```
1704 Захват лямбды — [this]
1704 Вызывает StopPageCommand(InArgs, /*bInPreview*/ true, /*bInForce*/ true)
```

<a id="sym-839811"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612002

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1705 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612002(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1705–1705

```
1705 Захват лямбды — [this]
1705 Вызывает PlayNextPageCommand(InArgs, /*bInPreview*/ true)
```

<a id="sym-839812"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1706 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612102(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1706–1706

```
1706 Захват лямбды — [this]
1706 Вызывает ContinuePageCommand(InArgs, /*bInPreview*/ true)
```

<a id="sym-839813"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1707 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612202(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1707–1707

```
1707 Захват лямбды — [this]
1707 Вызывает TakeToProgramCommand(InArgs)
```

<a id="sym-839814"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1708 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612302(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1708–1708

```
1708 Захват лямбды — [this]
1708 Вызывает StopPageTransitionCommand(InArgs)
```

<a id="sym-839815"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1709 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612402(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1709–1709

```
1709 Захват лямбды — [this]
1709 Вызывает StartChannelCommand(InArgs)
```

<a id="sym-839816"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1710 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612502(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1710–1710

```
1710 Захват лямбды — [this]
1710 Вызывает StopChannelCommand(InArgs)
```

<a id="sym-839817"></a>

## FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1711 · function

```
FAvaRundownEditor::GetBindableMacroCommands::__anon37deab612602(const TArray<FString>& InArgs)
```

Лямбда AST · строки 1711–1711

```
1711 Захват лямбды — [this]
1711 Вызывает PlayPageCommand(InArgs, EAvaRundownPagePlayType::PreviewFromFrame)
```

<a id="sym-839818"></a>

## FAvaRundownEditor::FAutoPlayTicker::FAutoPlayTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1716 · function

```
FAvaRundownEditor::FAutoPlayTicker::FAutoPlayTicker(TWeakPtr<FAvaRundownEditor> InRundownEditorWeak,double InTickInterval)
```

Границы Ctags · строки 1716–1786

```
1721 Если (const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin())
1723   Объявляет — UAvaRundown* Rundown = RundownEditor->GetRundown();
1725   Если (Rundown && Rundown->GetInstancedPages().Pages.Num() > 0)
1727     Объявляет — TMap<FName, int32> PageIdsToPlay = TMap<FName, int32>();
1729     Если (const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = RundownEditor->GetActiveListWidget())
1731       Если (ActivePageList->GetPageViews().IsEmpty() == false)
1733         Если (ActivePageList->GetSelectedPageIds().IsEmpty())
1735           Объявляет — const FAvaRundownPageViewPtr& FirstPage = ActivePageList->GetPageViews()[0];
1736           Вызывает PageIdsToPlay.Add(Rundown->GetPage(FirstPage->GetPageId()).GetChannelName(), FirstPage->GetPageId())
1737           Вызывает ActivePageList->SelectPage(FirstPage->GetPageId())
1739         Иначе
1741           Перебор — for (const int32 PageId : ActivePageList->GetSelectedPageIds())
1743             Если (PageIdsToPlay.Find(Rundown->GetPage(PageId).GetChannelName()) == nullptr)
1745               Вызывает PageIdsToPlay.Add(Rundown->GetPage(PageId).GetChannelName(), PageId)
1752     Если (PageIdsToPlay.IsEmpty())
1755       Вызывает PageIdsToPlay.Add(Rundown->GetInstancedPages().Pages[0].GetChannelName(), Rundown->GetInstancedPages().Pages[0].GetPageId())
1758       Если (TSharedPtr<SAvaRundownPageList> MainPageList = RundownEditor->GetInstanceListWidget())
1760         Если (MainPageList->GetPageViews().IsEmpty() == false)
1762           Если (MainPageList->GetSelectedPageIds().IsEmpty())
1764             Вызывает MainPageList->SelectPage(Rundown->GetInstancedPages().Pages[0].GetPageId())
1766           Иначе
1768             Перебор — for (const int32 PageId : MainPageList->GetSelectedPageIds())
1770               Если (PageIdsToPlay.Find(Rundown->GetPage(PageId).GetChannelName()) == nullptr)
1772                 Вызывает PageIdsToPlay.Add(Rundown->GetPage(PageId).GetChannelName(), PageId)
1780     Перебор — for (const TPair<FName, int32> PageId : PageIdsToPlay)
1782       Вызывает Rundown->PlayPage(PageId.Value, EAvaRundownPagePlayType::PlayFromStart, EAvaRundownPagePlaySource::Editor)
```

<a id="sym-839819"></a>

## FAvaRundownEditor::FAutoPlayTicker::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1788 · function

```
void FAvaRundownEditor::FAutoPlayTicker::Tick(float DeltaTime)
```

Границы Ctags · строки 1788–1865

```
1790 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
1791 Если (!RundownEditor || bIsCancelled)
1793   Завершает вызов без значения
1796 Объявляет — const UAvaRundown* Rundown = RundownEditor->GetRundown();
1797 Если (!Rundown)
1799   Вызывает UE_LOGF(LogAvaRundown, Error, "Invalid rundown. Cancelling auto play.")
1800   Вызывает RundownEditor->CancelAutoPlay()
1801   Завершает вызов без значения
1804 Если (!bIsPagePlaying)
1807   Объявляет — const TArray<int32> SelectedPagesId = RundownEditor->GetRundown()->GetPlayingPageIds();
1808   Если (SelectedPagesId.IsEmpty())
1810     Завершает вызов без значения
1813   Объявляет — int32 NumberOfPagesPlaying = 0;
1814   Перебор — for (const int32 SelectedPageId : SelectedPagesId)
1816     Объявляет — const FAvaRundownPage* SelectedPage = (SelectedPageId != FAvaRundownPage::InvalidPageId) ? &Rundown->GetPage(SelectedPageId) : nullptr;
1818     Если (SelectedPage && SelectedPage->IsValidPage())
1820       Объявляет — const TArray<FAvaRundownChannelPageStatus> Statuses = SelectedPage->GetPageContextualStatuses(Rundown);
1822       Перебор — for (const FAvaRundownChannelPageStatus& Status : Statuses)
1824         Если (Status.Status == EAvaRundownPageStatus::Playing)
1827           Операция — NumberOfPagesPlaying++
1828           Записывает в NextPageStartTime значение FApp::GetCurrentTime() + PlayInterval
1829           Выходит из ближайшего цикла или switch — break;
1831         Иначе
1831           Если (Status.Status == EAvaRundownPageStatus::Error)
1833             Вызывает UE_LOGF(LogAvaRundown, Error, "Playback error. Cancelling auto play.")
1834             Вызывает RundownEditor->CancelAutoPlay()
1835             Завершает вызов без значения
1839     Иначе
1841       Вызывает UE_LOGF(LogAvaRundown, Error, "Current Page is Invalid. Cancelling auto play.")
1842       Вызывает RundownEditor->CancelAutoPlay()
1843       Завершает вызов без значения
1846   Записывает в bIsPagePlaying значение (NumberOfPagesPlaying == SelectedPagesId.Num())
1849 Если (bIsPagePlaying && FApp::GetCurrentTime() > NextPageStartTime)
1852   Если (const TSharedPtr<SAvaRundownInstancedPageList> ActivePageList = RundownEditor->GetActiveListWidget())
1854     Объявляет — const TArray<int32> NextPages = ActivePageList->PlayNextPage();
1855     Если (NextPages.Num() > 0)
1857       Вызывает ActivePageList->DeselectPages()
1858       Вызывает ActivePageList->SelectPages(NextPages)
1863   Записывает в bIsPagePlaying значение false
```

<a id="sym-839820"></a>

## FAvaRundownEditor::FAutoPlayTicker::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1867 · function

```
TStatId FAvaRundownEditor::FAutoPlayTicker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FAutoPlayTicker, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1867–1870

```
1869 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FAutoPlayTicker, STATGROUP_Tickables)
```

<a id="sym-839821"></a>

## FAvaRundownEditor::FSharedConsoleCommands::RegisterEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1872 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::RegisterEditor(const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

Границы Ctags · строки 1872–1879

```
1874 Если (InRundownEditor.IsValid() && !InRundownEditor->SharedConsoleCommands.IsValid())
1876   Записывает в InRundownEditor->SharedConsoleCommands значение GetSharedInstance()
1877   Вызывает InRundownEditor->SharedConsoleCommands->RundownEditors.Add(InRundownEditor)
```

<a id="sym-839822"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1881 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor(FAvaRundownEditor * InRundownEditor)
```

Границы Ctags · строки 1881–1891

```
1883 Если (InRundownEditor && InRundownEditor->SharedConsoleCommands.IsValid())
1885   Вызывает InRundownEditor->SharedConsoleCommands->RundownEditors.RemoveAll([InRundownEditor](const TWeakPtr<FAvaRundownEditor>& Element) { return !Element.IsValid() || Element.HasSameObject(InRundownEditor); })
1889   Вызывает InRundownEditor->SharedConsoleCommands.Reset()
```

<a id="sym-839823"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor::__anon37deab612702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1886 · function

```
FAvaRundownEditor::FSharedConsoleCommands::UnregisterEditor::__anon37deab612702(const TWeakPtr<FAvaRundownEditor>& Element)
```

Лямбда AST · строки 1886–1888

```
1885 Захват лямбды — [InRundownEditor]
1887 Возвращает !Element.IsValid() || Element.HasSameObject(InRundownEditor)
```

<a id="sym-839824"></a>

## FAvaRundownEditor::FSharedConsoleCommands::GetSharedInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1893 · function

```
TSharedPtr<FAvaRundownEditor::FSharedConsoleCommands> FAvaRundownEditor::FSharedConsoleCommands::GetSharedInstance()
```

Границы Ctags · строки 1893–1903

```
1895 Объявляет — static TWeakPtr<FSharedConsoleCommands> GlobalInstanceWeak;
1896 Если (GlobalInstanceWeak.IsValid())
1898   Возвращает GlobalInstanceWeak.Pin()
1900 Объявляет — TSharedPtr<FSharedConsoleCommands> NewInstance = MakeShared<FSharedConsoleCommands>(FPrivateToken());
1901 Записывает в GlobalInstanceWeak значение NewInstance
1902 Возвращает NewInstance
```

<a id="sym-839825"></a>

## FAvaRundownEditor::FSharedConsoleCommands::RegisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1905 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::RegisterConsoleCommands()
```

Границы Ctags · строки 1905–1955

```
1907 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.StartAutoPlay"), TEXT("Starts auto play of the currently active rundown editor."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::StartAutoPlayCommand), ECVF_Default ))
1913 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.StopAutoPlay"), TEXT("Stops auto play of the currently active rundown editor."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::StopAutoPlayCommand), ECVF_Default ))
1919 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.LoadPage"), TEXT("Preload the specified page from the current rundown to memory."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::LoadPageCommand), ECVF_Default ))
1925 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.UnloadPage"), TEXT("Unload the specified page from the current rundown."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::UnloadPageCommand), ECVF_Default ))
1931 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.StopLayersPreview"), TEXT("Stops currently previewing layers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::StopLayersPreviewCommand), ECVF_Default ))
1937 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.ForceStopLayersPreview"), TEXT("Stops currently previewing layers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::ForceStopLayersPreviewCommand), ECVF_Default ))
1943 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.StopLayersProgram"), TEXT("Stops currently playing layers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::StopLayersProgramCommand), ECVF_Default ))
1949 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("MotionDesignRundown.ForceStopLayersProgram"), TEXT("Stops currently playing layers."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FSharedConsoleCommands::ForceStopLayersProgramCommand), ECVF_Default ))
```

<a id="sym-839826"></a>

## FAvaRundownEditor::FSharedConsoleCommands::UnregisterConsoleCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1957 · function

```
void FAvaRundownEditor::FSharedConsoleCommands::UnregisterConsoleCommands()
```

Границы Ctags · строки 1957–1964

```
1959 Перебор — for (IConsoleObject* ConsoleCmd : ConsoleCommands)
1961   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCmd)
1963 Вызывает ConsoleCommands.Empty()
```

<a id="sym-839827"></a>

## FAvaRundownEditor::FSharedConsoleCommands::GetActiveRundownEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditor.cpp, строка 1966 · function

```
TSharedPtr<FAvaRundownEditor> FAvaRundownEditor::FSharedConsoleCommands::GetActiveRundownEditor() const
```

Границы Ctags · строки 1966–1977

```
1968 Перебор — for (const TWeakPtr<FAvaRundownEditor>& RundownEditorWeak : RundownEditors)
1970   Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
1971   Если (RundownEditor && UE::AvaRundownEditor::Private::IsActiveTabPartOfEditor(*RundownEditor))
1973     Возвращает RundownEditor
1976 Возвращает TSharedPtr<FAvaRundownEditor>()
```

<a id="sym-839828"></a>

## FAvaRundownEditorMacroCommands::GetCommandName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorMacroCommands.cpp, строка 7 · function

```
FName FAvaRundownEditorMacroCommands::GetCommandName(EAvaRundownEditorMacroCommand InCommand)
```

AST · строки 7–10

```
9 Возвращает StaticEnum<EAvaRundownEditorMacroCommand>()->GetNameByValue(static_cast<int64>(InCommand))
```

<a id="sym-839829"></a>

## FAvaRundownEditorMacroCommands::GetShortCommandName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorMacroCommands.cpp, строка 12 · function

```
FName FAvaRundownEditorMacroCommands::GetShortCommandName(EAvaRundownEditorMacroCommand InCommand)
```

AST · строки 12–15

```
14 Возвращает FName(StaticEnum<EAvaRundownEditorMacroCommand>()->GetNameStringByValue(static_cast<int64>(InCommand)))
```

<a id="sym-839830"></a>

## FAvaRundownEditorMacroCommands::GetCommandName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorMacroCommands.h, строка 34 · prototype

```
FName FAvaRundownEditorMacroCommands::GetCommandName(EAvaRundownEditorMacroCommand InCommand)
```

[Разбор связанной реализации](symbols-0840.md#sym-839828)

<a id="sym-839831"></a>

## FAvaRundownEditorMacroCommands::GetShortCommandName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorMacroCommands.h, строка 35 · prototype

```
FName FAvaRundownEditorMacroCommands::GetShortCommandName(EAvaRundownEditorMacroCommand InCommand)
```

[Разбор связанной реализации](symbols-0840.md#sym-839829)

<a id="sym-839832"></a>

## UAvaRundownEditorSettings::UAvaRundownEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.cpp, строка 9 · function

```
UAvaRundownEditorSettings::UAvaRundownEditorSettings()
```

AST · строки 9–13

```
11 Записывает в CategoryName значение TEXT("Motion Design")
12 Записывает в SectionName значение TEXT("Rundown Editor")
```

<a id="sym-839833"></a>

## UAvaRundownEditorSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.cpp, строка 15 · function

```
const UAvaRundownEditorSettings * UAvaRundownEditorSettings::Get()
```

Возвращает результат GetMutable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает GetMutable()
```

<a id="sym-839834"></a>

## UAvaRundownEditorSettings::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.cpp, строка 20 · function

```
UAvaRundownEditorSettings * UAvaRundownEditorSettings::GetMutable()
```

AST · строки 20–30

```
22 Объявляет — UAvaRundownEditorSettings* const DefaultSettings = GetMutableDefault<UAvaRundownEditorSettings>();
23 Объявляет — static bool bInitialized = false;
24 Если (!bInitialized)
26   Записывает в bInitialized значение true
27   Вызывает DefaultSettings->SetFlags(RF_Transactional)
29 Возвращает DefaultSettings
```

<a id="sym-839835"></a>

## UAvaRundownEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.cpp, строка 32 · function

```
void UAvaRundownEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 32–63

```
34 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
37 Объявляет — static const FName AutoStartRundownServerPropertyName = GET_MEMBER_NAME_CHECKED(UAvaRundownEditorSettings, bAutoStartRundownServer);
39 Если (InPropertyChangedEvent.MemberProperty->GetFName() == AutoStartRundownServerPropertyName)
41   Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
42   Если (bAutoStartRundownServer && !AvaMediaModule.IsRundownServerStarted())
44     Объявляет — const FText MessageText = LOCTEXT("StartRundownServerQuestion", "Do you want to start rundown server now?");
45     Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, MessageText);
47     Если (Reply == EAppReturnType::Yes)
49       Вызывает AvaMediaModule.StartRundownServer(RundownServerName)
52   Иначе
52     Если (!bAutoStartRundownServer && AvaMediaModule.IsRundownServerStarted())
54       Объявляет — const FText MessageText = LOCTEXT("StopRundownServerQuestion", "Rundown Server is currently running. Do you want to stop it now?");
55       Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, MessageText);
57       Если (Reply == EAppReturnType::Yes)
59         Вызывает AvaMediaModule.StopRundownServer()
```

<a id="sym-839836"></a>

## UAvaRundownEditorSettings::UAvaRundownEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.h, строка 17 · prototype

```
UAvaRundownEditorSettings::UAvaRundownEditorSettings()
```

[Разбор связанной реализации](symbols-0840.md#sym-839832)

<a id="sym-839837"></a>

## UAvaRundownEditorSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.h, строка 19 · prototype

```
const UAvaRundownEditorSettings * UAvaRundownEditorSettings::Get()
```

[Разбор связанной реализации](symbols-0840.md#sym-839833)

<a id="sym-839838"></a>

## UAvaRundownEditorSettings::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.h, строка 20 · prototype

```
UAvaRundownEditorSettings * UAvaRundownEditorSettings::GetMutable()
```

[Разбор связанной реализации](symbols-0840.md#sym-839834)

<a id="sym-839839"></a>

## UAvaRundownEditorSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorSettings.h, строка 23 · prototype

```
void UAvaRundownEditorSettings::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0840.md#sym-839835)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-839840"></a>

## UE::AvaRundownEditor::Utils::Private::__anonea69edb20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 32 · function

```
UE::AvaRundownEditor::Utils::Private::__anonea69edb20102(const FProperty* InCurrentProp, const FProperty* InParentProp)
```

Лямбда AST · строки 32–35

```
31 Захват лямбды — []
33 Объявляет — const bool bIsTransient = InCurrentProp && InCurrentProp->HasAnyPropertyFlags(CPF_Transient);
34 Возвращает !bIsTransient
```

<a id="sym-839841"></a>

## UE::AvaRundownEditor::Utils::Private::FRundownSerializerPolicies::FRundownSerializerPolicies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 39 · function

```
UE::AvaRundownEditor::Utils::Private::FRundownSerializerPolicies::FRundownSerializerPolicies()
```

Выполняет присваивание PropertyFilter из TransientPropertyFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в PropertyFilter значение TransientPropertyFilter
```

<a id="sym-839842"></a>

## UE::AvaRundownEditor::Utils::Private::FRundownDeserializerPolicies::FRundownDeserializerPolicies

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 47 · function

```
UE::AvaRundownEditor::Utils::Private::FRundownDeserializerPolicies::FRundownDeserializerPolicies()
```

Выполняет присваивание PropertyFilter из TransientPropertyFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в PropertyFilter значение TransientPropertyFilter
```

<a id="sym-839843"></a>

## UE::AvaRundownEditor::Utils::Private::PagesToJsonObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 53 · function

```
TArray<TSharedPtr<FJsonValue>> UE::AvaRundownEditor::Utils::Private::PagesToJsonObjects(UAvaRundown * InRundown,const TArray<int32> & InPageIds)
```

AST · строки 53–72

```
55 Вызывает check(InRundown)
56 Объявляет — TArray<TSharedPtr<FJsonValue>> PageEntries;
57 Вызывает PageEntries.Reserve(InPageIds.Num())
59 Перебор — for (const int32 PageId : InPageIds)
61   Объявляет — const FAvaRundownPage& Page = InRundown->GetPage(PageId);
63   Если (Page.IsValidPage())
65     Объявляет — TSharedRef<FJsonObject> PageObject = MakeShared<FJsonObject>();
66     Вызывает FJsonObjectConverter::UStructToJsonObject(FAvaRundownPage::StaticStruct(), &Page, PageObject, 0 /* CheckFlags */, 0 /* SkipFlags */)
67     Вызывает PageEntries.Add(MakeShared<FJsonValueObject>(PageObject))
71 Возвращает PageEntries
```

<a id="sym-839844"></a>

## UE::AvaRundownEditor::Utils::Private::FindPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 74 · function

```
const FAvaRundownPage & UE::AvaRundownEditor::Utils::Private::FindPage(const TArray<FAvaRundownPage> & InPages,int32 InPageIdToFind)
```

Границы Ctags · строки 74–84

```
76 Перебор — for (const FAvaRundownPage& Page : InPages)
78   Если (Page.GetPageId() == InPageIdToFind)
80     Возвращает Page
83 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-839845"></a>

## UE::AvaRundownEditor::Utils::Private::FindTemplateForSourcePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 86 · function

```
const FAvaRundownPage & UE::AvaRundownEditor::Utils::Private::FindTemplateForSourcePage(const UAvaRundown * InRundown,const FAvaRundownPage & InSourcePage,const TArray<FAvaRundownPage> & InSourceTemplates,FImportTemplateMap & InOutImportedTemplateIds)
```

Границы Ctags · строки 86–116

```
91 Объявляет — const FAvaRundownPage& ExistingTemplate = InRundown->GetPage(InOutImportedTemplateIds.GetTemplateId(InSourcePage.GetTemplateId()));
92 Если (ExistingTemplate.IsValidPage() && ExistingTemplate.IsTemplate() && ExistingTemplate.GetAssetPathDirect() == InSourcePage.GetAssetPathDirect())
94   Возвращает ExistingTemplate
99 Объявляет — const FAvaRundownPage& SourceTemplate = FindPage(InSourceTemplates, InSourcePage.GetTemplateId());
100 Если (SourceTemplate.IsValidPage())
103   Объявляет — const FAvaRundownPageCollection& PageCollection = InRundown->GetTemplatePages();
104   Перебор — for (const FAvaRundownPage& ExistingTemplate : PageCollection.Pages)
106     Если (ExistingTemplate.IsTemplateMatchingByValue(SourceTemplate))
109       Вызывает InOutImportedTemplateIds.Add(InSourcePage.GetTemplateId(), ExistingTemplate.GetPageId())
110       Возвращает ExistingTemplate
115 Возвращает FAvaRundownPage::NullPage
```

<a id="sym-839846"></a>

## UE::AvaRundownEditor::Utils::Private::CopyPageInPlace

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 118 · function

```
bool UE::AvaRundownEditor::Utils::Private::CopyPageInPlace(UAvaRundown * InRundown,int32 InPageId,const FAvaRundownPage & InSourcePage,int32 InTemplateId)
```

AST · строки 118–130

```
120 Объявляет — FAvaRundownPage& DestinationPage = InRundown->GetPage(InPageId);
121 Если (DestinationPage.IsValidPage())
123   Записывает в DestinationPage значение InSourcePage
124   Вызывает DestinationPage.SetPageId(InPageId)
125   Вызывает DestinationPage.SetTemplateId(InTemplateId)
126   Возвращает true
128 Вызывает UE_LOGF(LogAvaRundown, Error, "Failed to copy page in place: page id %d is not found in destination rundown.", InPageId)
129 Возвращает false
```

<a id="sym-839847"></a>

## UE::AvaRundownEditor::Utils::GetImportFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 133 · function

```
FString UE::AvaRundownEditor::Utils::GetImportFilepath(const TCHAR * InFileDescription,const TCHAR * InExtension)
```

Границы Ctags · строки 133–164

```
136 Объявляет — TArray<FString> OpenFilenames;
137 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
138 Объявляет — bool bOpened = false;
139 Если (DesktopPlatform)
141   Если (Private::LastImportPath.IsEmpty())
143     Записывает в Private::LastImportPath значение FPaths::ProjectSavedDir()
146   Объявляет — const FString FileType = FString::Printf(TEXT("%s (*.%s)|*.%s"), InFileDescription, InExtension, InExtension);
148   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), FText::Format(LOCTEXT("Import_F", "Import {0}"), FText::FromString(InFileDescription)).ToString(), *Private::LastImportPath, TEXT(""), *FileType, EFileDialogFlags::None, OpenFilenames )
158 Если (bOpened && OpenFilenames.Num() > 0 && OpenFilenames[0].IsEmpty() == false)
160   Записывает в Private::LastImportPath значение OpenFilenames[0]
161   Возвращает OpenFilenames[0]
163 Возвращает FString()
```

<a id="sym-839848"></a>

## UE::AvaRundownEditor::Utils::GetExportFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 166 · function

```
FString UE::AvaRundownEditor::Utils::GetExportFilepath(const UObject * InObjectToExport,const TCHAR * InFileDescription,const TCHAR * InExtension)
```

Границы Ctags · строки 166–197

```
169 Объявляет — TArray<FString> SaveFilenames;
170 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
171 Объявляет — bool bSave = false;
172 Если (DesktopPlatform)
174   Если (Private::LastExportPath.IsEmpty())
176     Записывает в Private::LastExportPath значение FPaths::ProjectSavedDir()
179   Объявляет — const FString FileType = FString::Printf(TEXT("%s (*.%s)|*.%s"), InFileDescription, InExtension, InExtension);
181   Записывает в bSave значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), FText::Format(LOCTEXT("Export_F", "Export: {0}"), FText::FromString(InObjectToExport->GetName())).ToString(), *Private::LastExportPath, *InObjectToExport->GetName(), *FileType, EFileDialogFlags::None, SaveFilenames )
191 Если (bSave && SaveFilenames.Num() > 0)
193   Записывает в Private::LastExportPath значение SaveFilenames[0]
194   Возвращает SaveFilenames[0]
196 Возвращает FString()
```

<a id="sym-839849"></a>

## UE::AvaRundownEditor::Utils::GetSaveAssetAsPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 199 · function

```
FString UE::AvaRundownEditor::Utils::GetSaveAssetAsPath(const FString & InDefaultPath,const FString & InDefaultAssetName)
```

Границы Ctags · строки 199–212

```
201 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
203 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
204 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InDefaultAssetName
205 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(UAvaRundown::StaticClass()->GetClassPathName())
206 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
207 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogTitle", "Save Asset As")
210 Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
211 Возвращает ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig)
```

<a id="sym-839850"></a>

## UE::AvaRundownEditor::Utils::SerializePagesToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 214 · function

```
FString UE::AvaRundownEditor::Utils::SerializePagesToJson(UAvaRundown * InRundown,const TArray<int32> & InPageIds)
```

Границы Ctags · строки 214–237

```
216 Если (!IsValid(InRundown))
218   Возвращает FString()
221 Объявляет — const TArray<TSharedPtr<FJsonValue>> PageEntries = Private::PagesToJsonObjects(InRundown, InPageIds);
223 Если (PageEntries.IsEmpty())
225   Возвращает FString()
228 Объявляет — const TSharedRef<FJsonObject> RootJsonObject = MakeShared<FJsonObject>();
229 Вызывает RootJsonObject->SetArrayField(Private::PageEntriesName, PageEntries)
231 Объявляет — FString SerializedString;
232 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&SerializedString);
234 Вызывает FJsonSerializer::Serialize(RootJsonObject, Writer)
236 Возвращает SerializedString
```

<a id="sym-839851"></a>

## UE::AvaRundownEditor::Utils::DeserializePagesFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 239 · function

```
TArray<FAvaRundownPage> UE::AvaRundownEditor::Utils::DeserializePagesFromJson(const FString & InJsonString)
```

Границы Ctags · строки 239–281

```
241 Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
242 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(InJsonString);
244 Если (!FJsonSerializer::Deserialize(Reader, RootJsonObject))
246   Вызывает UE_LOGF(LogAvaRundown, Warning, "Unable to serialize the pasted text into Json format")
247   Возвращает {}
250 Объявляет — const TArray<TSharedPtr<FJsonValue>>* PageEntries;
251 Если (!RootJsonObject->TryGetArrayField(Private::PageEntriesName, PageEntries))
253   Вызывает UE_LOGF(LogAvaRundown, Warning, "Missing %ls entry field in pasted text", *Private::PageEntriesName)
254   Возвращает {}
257 Объявляет — TArray<FAvaRundownPage> Pages;
258 Вызывает Pages.Reserve(PageEntries->Num())
259 Перебор — for (const TSharedPtr<FJsonValue>& PageEntry : *PageEntries)
261   Если (!PageEntry.IsValid() || PageEntry->Type != EJson::Object)
263     Вызывает UE_LOGF(LogAvaRundown, Warning, "Invalid page entry. Not an object")
264     Переходит к следующей итерации — continue;
267   Объявляет — const TSharedPtr<FJsonObject>& PageObject = PageEntry->AsObject();
268   Вызывает check(PageObject.IsValid())
270   Объявляет — FAvaRundownPage Page;
271   Если (FJsonObjectConverter::JsonObjectToUStruct(PageObject.ToSharedRef(), FAvaRundownPage::StaticStruct(), &Page, 0 /* CheckFlags */, 0 /* SkipFlags */))
273     Вызывает Pages.Emplace(MoveTemp(Page))
275   Иначе
277     Вызывает UE_LOGF(LogAvaRundown, Warning, "Unable to convert Page Entry Json Object to Motion Design Page Struct")
280 Возвращает Pages
```

<a id="sym-839852"></a>

## UE::AvaRundownEditor::Utils::ExportPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 283 · function

```
TStrongObjectPtr<UAvaRundown> UE::AvaRundownEditor::Utils::ExportPagesToRundown(const UAvaRundown * InRundown,const TArray<int32> & InPageIds)
```

Границы Ctags · строки 283–338

```
285 Если (!InRundown || InPageIds.IsEmpty())
287   Возвращает nullptr
290 Объявляет — TSet<int32> AddedTemplates;
291 Объявляет — TArray<FAvaRundownPage> SourcePages;
292 Объявляет — TArray<FAvaRundownPage> SourceTemplates;
293 Объявляет — bool bExportTemplates = false;
295 Перебор — for (const int32 PageId : InPageIds)
297   Объявляет — const FAvaRundownPage& Page = InRundown->GetPage(PageId);
298   Если (!Page.IsValidPage())
300     Переходит к следующей итерации — continue;
303   Если (Page.IsTemplate() && !AddedTemplates.Contains(Page.GetPageId()))
305     Вызывает SourceTemplates.Add(Page)
306     Вызывает AddedTemplates.Add(Page.GetTemplateId())
307     Записывает в bExportTemplates значение true
308     Переходит к следующей итерации — continue;
311   Вызывает SourcePages.Add(Page)
312   Если (!AddedTemplates.Contains(Page.GetTemplateId()))
314     Объявляет — const FAvaRundownPage& Template = InRundown->GetPage(Page.GetTemplateId());
315     Если (Template.IsValidPage())
317       Вызывает SourceTemplates.Add(Template)
318       Вызывает AddedTemplates.Add(Template.GetPageId())
323 Если (!SourcePages.IsEmpty())
325   Объявляет — const TStrongObjectPtr<UAvaRundown> NewRundown(NewObject<UAvaRundown>());
326   Объявляет — FImportTemplateMap ImportedTemplateIds;
328   Если (bExportTemplates)
330     Вызывает ImportTemplatePages(NewRundown.Get(), SourceTemplates, ImportedTemplateIds)
333   Вызывает ImportInstancedPages(NewRundown.Get(), UAvaRundown::InstancePageList, SourcePages, SourceTemplates, ImportedTemplateIds)
334   Возвращает NewRundown
337 Возвращает nullptr
```

<a id="sym-839853"></a>

## UE::AvaRundownEditor::Utils::SaveRundownToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 340 · function

```
bool UE::AvaRundownEditor::Utils::SaveRundownToXml(const UAvaRundown * InRundown,FArchive & InArchive,EXmlSerializationEncoding InXmlEncoding)
```

Границы Ctags · строки 340–353

```
342 Если (IsValid(InRundown))
347   Объявляет — FXmlStructSerializerBackend Backend(InArchive, EStructSerializerBackendFlags::Default);
348   Вызывает FStructSerializer::Serialize(InRundown, *InRundown->GetClass(), Backend, Private::FRundownSerializerPolicies())
349   Вызывает Backend.SaveDocument(InXmlEncoding)
350   Возвращает true
352 Возвращает false
```

<a id="sym-839854"></a>

## UE::AvaRundownEditor::Utils::SaveRundownToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 355 · function

```
bool UE::AvaRundownEditor::Utils::SaveRundownToXml(const UAvaRundown * InRundown,const TCHAR * InFilepath,EXmlSerializationEncoding InXmlEncoding)
```

Границы Ctags · строки 355–368

```
357 Если (IsValid(InRundown))
359   Объявляет — const TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(InFilepath));
360   Если (FileWriter)
362     Объявляет — const bool bSaved = SaveRundownToXml(InRundown, *FileWriter, InXmlEncoding);
363     Вызывает FileWriter->Close()
364     Возвращает bSaved
367 Возвращает false
```

<a id="sym-839855"></a>

## UE::AvaRundownEditor::Utils::CanLoadRundownFromFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 370 · function

```
bool UE::AvaRundownEditor::Utils::CanLoadRundownFromFile(const TCHAR * InFilepath)
```

Границы Ctags · строки 370–376

```
372 Объявляет — const FStringView Extension = FPathViews::GetExtension(InFilepath);
375 Возвращает Extension.Equals(TEXT("json"), ESearchCase::IgnoreCase)
```

<a id="sym-839856"></a>

## UE::AvaRundownEditor::Utils::ImportTemplatePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 378 · function

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportTemplatePages(UAvaRundown * InRundown,const TArray<FAvaRundownPage> & InSourceTemplates,FImportTemplateMap & OutImportedTemplateIds)
```

Границы Ctags · строки 378–403

```
380 Если (!IsValid(InRundown))
382   Возвращает {}
385 Объявляет — TArray<int32> OutTemplateIds;
386 Вызывает OutTemplateIds.Reserve(InSourceTemplates.Num())
388 Перебор — for (const FAvaRundownPage& SourceTemplate : InSourceTemplates)
390   Объявляет — const int32 SourceTemplateId = SourceTemplate.IsTemplate() ? SourceTemplate.GetPageId() : SourceTemplate.GetTemplateId();
392   Объявляет — int32 ImportedTemplateId = InRundown->AddTemplate(FAvaRundownPageIdGeneratorParams(SourceTemplateId));
394   Если (ImportedTemplateId != FAvaRundownPage::InvalidPageId)
396     Вызывает OutImportedTemplateIds.Add(SourceTemplateId, ImportedTemplateId)
397     Вызывает ensure(Private::CopyPageInPlace(InRundown, ImportedTemplateId, SourceTemplate, FAvaRundownPage::InvalidPageId))
398     Вызывает InRundown->GetPage(ImportedTemplateId).ResetInstancedIds()
399     Вызывает OutTemplateIds.Add(ImportedTemplateId)
402 Возвращает OutTemplateIds
```

<a id="sym-839857"></a>

## UE::AvaRundownEditor::Utils::ImportInstancedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 405 · function

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportInstancedPages(UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference,const TArray<FAvaRundownPage> & InSourcePages,const TArray<FAvaRundownPage> & InSourceTemplates,FImportTemplateMap & InOutImportedTemplateIds,const FAvaRundownPageInsertPosition & InInsertPosition)
```

Границы Ctags · строки 405–544

```
413 Если (!IsValid(InRundown))
415   Возвращает {}
418 Объявляет — TArray<int32> OutPageIds;
420 Объявляет — FAvaRundownPageInsertPosition InsertPosition = InInsertPosition;
424 Объявляет — const bool bReverseIteration = InsertPosition.IsValid() && !InsertPosition.bAddBelow;
426 Цикл — for (int32 PageIndex = 0; PageIndex < InSourcePages.Num(); ++PageIndex)
428   Объявляет — const FAvaRundownPage& SourcePage = InSourcePages[bReverseIteration ? InSourcePages.Num() - PageIndex - 1 : PageIndex];
430   Если (!SourcePage.IsValidPage())
432     Переходит к следующей итерации — continue;
436   Объявляет — int32 ImportedTemplateId = FAvaRundownPage::InvalidPageId;
438   Если (SourcePage.IsTemplate())
443     Записывает в ImportedTemplateId значение SourcePage.GetPageId()
445   Иначе
450     Объявляет — const FAvaRundownPage& ExistingTemplate = Private::FindTemplateForSourcePage(InRundown, SourcePage, InSourceTemplates, InOutImportedTemplateIds);
452     Если (ExistingTemplate.IsValidPage())
454       Записывает в ImportedTemplateId значение ExistingTemplate.GetPageId()
456     Иначе
459       Записывает в ImportedTemplateId значение InRundown->AddTemplate(FAvaRundownPageIdGeneratorParams(SourcePage.GetTemplateId()))
461       Если (ImportedTemplateId != FAvaRundownPage::InvalidPageId)
464         Вызывает InOutImportedTemplateIds.Add(SourcePage.GetTemplateId(), ImportedTemplateId)
467         Объявляет — const FAvaRundownPage& SourceTemplate = Private::FindPage(InSourceTemplates, SourcePage.GetTemplateId());
469         Вызывает ensure(Private::CopyPageInPlace(InRundown, ImportedTemplateId, SourceTemplate.IsValidPage() ? SourceTemplate : SourcePage, FAvaRundownPage::InvalidPageId))
470         Вызывает InRundown->GetPage(ImportedTemplateId).ResetInstancedIds()
472       Иначе
475         Переходит к следующей итерации — continue;
481   Вызывает check(ImportedTemplateId != FAvaRundownPage::InvalidPageId)
484   Если (InPageListReference.Type == EAvaRundownPageListType::Instance)
487     Объявляет — const FAvaRundownPageIdGeneratorParams NewPageIdParams = FAvaRundownPageIdGeneratorParams::FromInsertPositionOrSourceId(SourcePage.GetPageId(), InsertPosition);
490     Объявляет — int32 ImportedPageId = InRundown->AddPageFromTemplate(ImportedTemplateId, NewPageIdParams, InsertPosition);
492     Если (ImportedPageId != FAvaRundownPage::InvalidPageId)
494       Вызывает ensure(Private::CopyPageInPlace(InRundown, ImportedPageId, SourcePage, ImportedTemplateId))
495       Вызывает OutPageIds.Add(ImportedPageId)
496       Вызывает InsertPosition.ConditionalUpdateAdjacentId(ImportedPageId)
499     Переходит к следующей итерации — continue;
503   Объявляет — const FAvaRundownPage& InstancedPage = InRundown->GetPage(SourcePage.GetPageId());
504   Объявляет — int32 InstancedPageId = InstancedPage.GetPageId();
507   Если (!InstancedPage.IsValidPage() || InstancedPage.IsTemplate())
510     Объявляет — const FAvaRundownPageIdGeneratorParams NewPageIdParams = FAvaRundownPageIdGeneratorParams::FromInsertPositionOrSourceId(!InstancedPage.IsTemplate() ? SourcePage.GetPageId() : FAvaRundownPage::InvalidPageId, InsertPosition);
514     Записывает в InstancedPageId значение InRundown->AddPageFromTemplate(ImportedTemplateId, NewPageIdParams, InsertPosition)
516     Если (InstancedPageId != FAvaRundownPage::InvalidPageId)
518       Вызывает ensure(Private::CopyPageInPlace(InRundown, InstancedPageId, SourcePage, ImportedTemplateId))
519       Вызывает InsertPosition.ConditionalUpdateAdjacentId(InstancedPageId)
521     Иначе
524       Переходит к следующей итерации — continue;
529   Вызывает check(InstancedPageId != FAvaRundownPage::InvalidPageId)
532   Если (InRundown->AddPageToSubList(InPageListReference, InstancedPageId))
534     Вызывает OutPageIds.Add(InstancedPageId)
538 Если (bReverseIteration)
540   Вызывает Algo::Reverse(OutPageIds)
543 Возвращает OutPageIds
```

<a id="sym-839858"></a>

## UE::AvaRundownEditor::Utils::ImportInstancedPagesFromRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 546 · function

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportInstancedPagesFromRundown(UAvaRundown * InRundown,const UAvaRundown * InSourceRundown,const FAvaRundownPageInsertPosition & InInsertPosition)
```

Границы Ctags · строки 546–558

```
548 Если (!IsValid(InRundown) || !IsValid(InSourceRundown))
550   Возвращает {}
553 Объявляет — const FAvaRundownPageCollection& SourceTemplates = InSourceRundown->GetTemplatePages();
554 Объявляет — const FAvaRundownPageCollection& SourcePages = InSourceRundown->GetInstancedPages();
555 Объявляет — FImportTemplateMap ImportedTemplateIds;
557 Возвращает ImportInstancedPages(InRundown, UAvaRundown::InstancePageList, SourcePages.Pages, SourceTemplates.Pages, ImportedTemplateIds, InInsertPosition)
```

<a id="sym-839859"></a>

## UE::AvaRundownEditor::Utils::SaveDuplicateRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 560 · function

```
UAvaRundown * UE::AvaRundownEditor::Utils::SaveDuplicateRundown(UAvaRundown * InSourceRundown,const FString & InAssetName,const FString & InPackagePath)
```

Границы Ctags · строки 560–563

```
562 Возвращает Cast<UAvaRundown>(IAssetTools::Get().DuplicateAsset(InAssetName, InPackagePath, InSourceRundown))
```

<a id="sym-839860"></a>

## UE::AvaRundownEditor::Utils::MergeDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 565 · function

```
bool UE::AvaRundownEditor::Utils::MergeDefaultRemoteControlValues(const TArray<TSharedPtr<FAvaRundownManagedInstance>> & InManagedInstances,FAvaPlayableRemoteControlValues & OutMergedValues)
```

Границы Ctags · строки 565–578

```
567 Объявляет — bool bAllUniqueIds = true;
569 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& ManagedInstance : InManagedInstances)
571   Если (ManagedInstance.IsValid())
573     Обновляет bAllUniqueIds операцией &= с OutMergedValues.Merge(ManagedInstance->GetDefaultRemoteControlValues())
577 Возвращает bAllUniqueIds
```

<a id="sym-839861"></a>

## UE::AvaRundownEditor::Utils::UpdateDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 580 · function

```
EAvaPlayableRemoteControlChanges UE::AvaRundownEditor::Utils::UpdateDefaultRemoteControlValues(UAvaRundown * InRundown,const TArray<int32> & InSelectedPageIds)
```

Границы Ctags · строки 580–617

```
582 Объявляет — EAvaPlayableRemoteControlChanges Changes = EAvaPlayableRemoteControlChanges::None;
584 Если (!InRundown)
586   Возвращает Changes
589 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
591 Перебор — for (const int32 PageId : InSelectedPageIds)
593   Объявляет — FAvaRundownPage& Page = InRundown->GetPage(PageId);
595   Если (Page.IsValidPage())
597     Объявляет — TArray<TSharedPtr<FAvaRundownManagedInstance>> ManagedInstances = ManagedInstanceCache.GetManagedInstancesForPage(InRundown, Page);
599     Если (!ManagedInstances.IsEmpty())
601       Объявляет — FAvaPlayableRemoteControlValues MergedDefaultRCValues;
602       Вызывает MergeDefaultRemoteControlValues(ManagedInstances, MergedDefaultRCValues)
605       Объявляет — constexpr bool bUpdateDefaults = true;
606       Обновляет Changes операцией |= с InRundown->UpdateRemoteControlValues(PageId, MergedDefaultRCValues, bUpdateDefaults)
610     Если (Page.IsComboTemplate())
612       Обновляет Changes операцией |= с UpdateDefaultRemoteControlValues(InRundown, Page.GetCombinedTemplateIds())
616 Возвращает Changes
```

<a id="sym-839862"></a>

## UE::AvaRundownEditor::Utils::ForceUpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.cpp, строка 622 · function

```
bool UE::AvaRundownEditor::Utils::ForceUpdatePageSummary(int32 InPageId,UAvaRundown * InRundown)
```

Границы Ctags · строки 622–674

```
624 Объявляет — FAvaRundownPage& Page = InRundown ? InRundown->GetPage(InPageId) : FAvaRundownPage::NullPage;
625 Если (!Page.IsValidPage())
627   Возвращает false
633 Объявляет — FAvaRundownManagedInstanceCache& ManagedInstanceCache = IAvaMediaModule::Get().GetManagedInstanceCache();
634 Объявляет — TArray<TSharedPtr<FAvaRundownManagedInstance>> ManagedInstances = ManagedInstanceCache.GetManagedInstancesForPage(InRundown, Page);
635 Объявляет — TArray<const URemoteControlPreset*> Presets;
636 Вызывает Presets.Reserve(ManagedInstances.Num())
638 Объявляет — FAvaPlayableRemoteControlValues AllControllerValuesBackup;
640 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& Instance : ManagedInstances)
642   Если (URemoteControlPreset* Preset = Instance->GetRemoteControlPreset())
645     Перебор — for (const URCVirtualPropertyBase* Controller : Preset->GetControllers())
647       Если (!AllControllerValuesBackup.SetControllerValue(Controller->Id, Preset, /*bInIsDefault*/ false))
650         Вызывает UE_LOGF(LogAvaRundown, Error, "Unable to backup preset controllers. Aborting page summary update.")
651         Возвращает false
656     Вызывает Page.GetRemoteControlValues().ApplyControllerValuesToRemoteControlPreset(Preset, /*bInForceDisableBehaviors*/ true)
658     Вызывает Presets.Add(Preset)
662 Объявляет — const bool bSummaryUpdated = Page.UpdatePageSummary(InRundown, Presets, /*bInForceUpdate*/ true);
665 Перебор — for (const TSharedPtr<FAvaRundownManagedInstance>& Instance : ManagedInstances)
667   Если (URemoteControlPreset* Preset = Instance->GetRemoteControlPreset())
669     Вызывает AllControllerValuesBackup.ApplyControllerValuesToRemoteControlPreset(Preset, /*bInForceDisableBehaviors*/ true)
673 Возвращает bSummaryUpdated
```

<a id="sym-839863"></a>

## UE::AvaRundownEditor::Utils::GetImportFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 17 · prototype

```
FString UE::AvaRundownEditor::Utils::GetImportFilepath(const TCHAR * InFileDescription,const TCHAR * InExtension)
```

[Разбор связанной реализации](symbols-0840.md#sym-839847)

<a id="sym-839864"></a>

## UE::AvaRundownEditor::Utils::GetExportFilepath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 18 · prototype

```
FString UE::AvaRundownEditor::Utils::GetExportFilepath(const UObject * InObjectToExport,const TCHAR * InFileDescription,const TCHAR * InExtension)
```

[Разбор связанной реализации](symbols-0840.md#sym-839848)

<a id="sym-839865"></a>

## UE::AvaRundownEditor::Utils::GetSaveAssetAsPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 19 · prototype

```
FString UE::AvaRundownEditor::Utils::GetSaveAssetAsPath(const FString & InDefaultPath,const FString & InDefaultAssetName)
```

[Разбор связанной реализации](symbols-0840.md#sym-839849)

<a id="sym-839866"></a>

## UE::AvaRundownEditor::Utils::SerializePagesToJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 21 · prototype

```
FString UE::AvaRundownEditor::Utils::SerializePagesToJson(UAvaRundown * InRundown,const TArray<int32> & InPageIds)
```

[Разбор связанной реализации](symbols-0840.md#sym-839850)

<a id="sym-839867"></a>

## UE::AvaRundownEditor::Utils::DeserializePagesFromJson

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 22 · prototype

```
TArray<FAvaRundownPage> UE::AvaRundownEditor::Utils::DeserializePagesFromJson(const FString & InJsonString)
```

[Разбор связанной реализации](symbols-0840.md#sym-839851)

<a id="sym-839868"></a>

## UE::AvaRundownEditor::Utils::ExportPagesToRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 30 · prototype

```
TStrongObjectPtr<UAvaRundown> UE::AvaRundownEditor::Utils::ExportPagesToRundown(const UAvaRundown * InRundown,const TArray<int32> & InPageIds)
```

[Разбор связанной реализации](symbols-0840.md#sym-839852)

Комментарий исходника

```
@brief Creates a transient rundown with only the specified pages.
@param InRundown Source Rundown.
@param InPageIds Pages to copy to the new rundown.
@return Created rundown.
```

<a id="sym-839869"></a>

## UE::AvaRundownEditor::Utils::SaveRundownToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 32 · prototype

```
bool UE::AvaRundownEditor::Utils::SaveRundownToXml(const UAvaRundown * InRundown,FArchive & InArchive,EXmlSerializationEncoding InXmlEncoding)
```

[Разбор связанной реализации](symbols-0840.md#sym-839853)

<a id="sym-839870"></a>

## UE::AvaRundownEditor::Utils::SaveRundownToXml

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 33 · prototype

```
bool UE::AvaRundownEditor::Utils::SaveRundownToXml(const UAvaRundown * InRundown,const TCHAR * InFilepath,EXmlSerializationEncoding InXmlEncoding)
```

[Разбор связанной реализации](symbols-0840.md#sym-839854)

<a id="sym-839871"></a>

## UE::AvaRundownEditor::Utils::CanLoadRundownFromFile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 39 · prototype

```
bool UE::AvaRundownEditor::Utils::CanLoadRundownFromFile(const TCHAR * InFilepath)
```

[Разбор связанной реализации](symbols-0840.md#sym-839855)

Комментарий исходника

```
Check the file extenstion to see if it is a supported format to use 
with the deserializing functions (LoadRundownFrom...).
```

<a id="sym-839872"></a>

## UE::AvaRundownEditor::Utils::FImportTemplateMap::Add

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 51 · function

```
void UE::AvaRundownEditor::Utils::FImportTemplateMap::Add(int32 InSourceTemplateId,int32 InDestinationTemplateId)
```

Передаёт управление TemplateIds.Add с аргументами InSourceTemplateId, InDestinationTemplateId. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает TemplateIds.Add(InSourceTemplateId, InDestinationTemplateId)
```

<a id="sym-839873"></a>

## UE::AvaRundownEditor::Utils::FImportTemplateMap::HasSourceTemplateId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 56 · function

```
bool UE::AvaRundownEditor::Utils::FImportTemplateMap::HasSourceTemplateId(int32 InSourceTemplateId) const
```

Возвращает результат TemplateIds.Contains с аргументами InSourceTemplateId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает TemplateIds.Contains(InSourceTemplateId)
```

<a id="sym-839874"></a>

## UE::AvaRundownEditor::Utils::FImportTemplateMap::GetTemplateId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 61 · function

```
int32 UE::AvaRundownEditor::Utils::FImportTemplateMap::GetTemplateId(int32 InSourceTemplateId) const
```

AST · строки 61–65

```
63 Объявляет — const int32* FoundId = TemplateIds.Find(InSourceTemplateId);
64 Возвращает FoundId ? *FoundId : InSourceTemplateId
```

<a id="sym-839875"></a>

## UE::AvaRundownEditor::Utils::ImportTemplatePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 68 · prototype

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportTemplatePages(UAvaRundown * InRundown,const TArray<FAvaRundownPage> & InSourceTemplates,FImportTemplateMap & OutImportedTemplateIds)
```

[Разбор связанной реализации](symbols-0840.md#sym-839856)

<a id="sym-839876"></a>

## UE::AvaRundownEditor::Utils::ImportInstancedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 85 · prototype

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportInstancedPages(UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference,const TArray<FAvaRundownPage> & InSourcePages,const TArray<FAvaRundownPage> & InSourceTemplates,FImportTemplateMap & InOutImportedTemplateIds,const FAvaRundownPageInsertPosition & InInsertPosition=FAvaRundownPageInsertPosition ())
```

[Разбор связанной реализации](symbols-0840.md#sym-839857)

Комментарий исходника

```
@brief Import the given pages to the rundown.
@param InRundown Rundown that receives the new pages. 
@param InPageListReference Reference to the page list to which the pages will be added.
@param InSourcePages Source pages
@param InSourceTemplates Source templates, if available, for the source pages. 
@param InOutImportedTemplateIds Imported template ids to make the correspondence between the source page template id and what was imported.
@param InInsertPosition Indicate where in the page list to insert the new pages.
@return Array of added page ids.

Importing pages is a non-trivial operation. It includes adding missing templates. The biggest issue
is maintaining the link between the page's template id and the imported templates. If available, the
source templates can be used to reconstruct this relationship by finding an exact match with the templates
of the destination rundown.
```

<a id="sym-839877"></a>

## UE::AvaRundownEditor::Utils::ImportInstancedPagesFromRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 100 · prototype

```
TArray<int32> UE::AvaRundownEditor::Utils::ImportInstancedPagesFromRundown(UAvaRundown * InRundown,const UAvaRundown * InSourceRundown,const FAvaRundownPageInsertPosition & InInsertPosition=FAvaRundownPageInsertPosition ())
```

[Разбор связанной реализации](symbols-0840.md#sym-839858)

Комментарий исходника

```
@brief Import/Merge a rundown into another rundown.
@param InRundown Destination rundown.
@param InSourceRundown Source rundown to merge in the destination.
@param InInsertPosition Indicate where in the page list to insert the new pages.
@return Array of added page ids.
```

<a id="sym-839878"></a>

## UE::AvaRundownEditor::Utils::SaveDuplicateRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 105 · prototype

```
UAvaRundown * UE::AvaRundownEditor::Utils::SaveDuplicateRundown(UAvaRundown * InSourceRundown,const FString & InAssetName,const FString & InPackagePath)
```

[Разбор связанной реализации](symbols-0840.md#sym-839859)

<a id="sym-839879"></a>

## UE::AvaRundownEditor::Utils::MergeDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 107 · prototype

```
bool UE::AvaRundownEditor::Utils::MergeDefaultRemoteControlValues(const TArray<TSharedPtr<FAvaRundownManagedInstance>> & InManagedInstances,FAvaPlayableRemoteControlValues & OutMergedValues)
```

[Разбор связанной реализации](symbols-0840.md#sym-839860)

<a id="sym-839880"></a>

## UE::AvaRundownEditor::Utils::UpdateDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 108 · prototype

```
EAvaPlayableRemoteControlChanges UE::AvaRundownEditor::Utils::UpdateDefaultRemoteControlValues(UAvaRundown * InRundown,const TArray<int32> & InSelectedPageIds)
```

[Разбор связанной реализации](symbols-0840.md#sym-839861)

<a id="sym-839881"></a>

## UE::AvaRundownEditor::Utils::ForceUpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownEditorUtils.h, строка 113 · prototype

```
bool UE::AvaRundownEditor::Utils::ForceUpdatePageSummary(int32 InPageId,UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0840.md#sym-839862)

Комментарий исходника

```
Utility function to force update the page summary from the controller values.
```

<a id="sym-839882"></a>

## UAvaRundownExporter::UAvaRundownExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownExporter.cpp, строка 12 · function

```
UAvaRundownExporter::UAvaRundownExporter()
```

AST · строки 12–20

```
14 Вызывает FormatExtension.Add(TEXT("json"))
15 Вызывает FormatDescription.Add(TEXT("JavaScript Object Notation file"))
16 Вызывает FormatExtension.Add(TEXT("xml"))
17 Вызывает FormatDescription.Add(TEXT("eXtensible Markup Language file"))
18 Записывает в SupportedClass значение UAvaRundown::StaticClass()
19 Записывает в bText значение true
```

<a id="sym-839883"></a>

## UAvaRundownExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownExporter.cpp, строка 22 · function

```
bool UAvaRundownExporter::ExportText(const FExportObjectInnerContext * InContext,UObject * InObject,const TCHAR * InType,FOutputDevice & InAr,FFeedbackContext * InWarn,uint32 InPortFlags)
```

AST · строки 22–61

```
24 Объявляет — const UAvaRundown* Rundown = Cast<UAvaRundown>(InObject);
25 Если (!Rundown)
27   Возвращает false
30 Объявляет — TArray<uint8> OutputBytes;
31 Объявляет — FMemoryWriter Writer(OutputBytes);
32 Объявляет — bool bSavedToBytes = false;
34 Если ( FCString::Stricmp(InType, TEXT("json")) == 0 )
36   Объявляет — FText ErrorMessage;
37   Записывает в bSavedToBytes значение UE::AvaMedia::RundownSerializationUtils::SaveRundownToJson(Rundown, Writer, ErrorMessage)
39   Если (!bSavedToBytes && InWarn)
41     Вызывает InWarn->CategorizedLogf(LogAvaRundown.GetCategoryName(), ELogVerbosity::Error, TEXT("Failed to export rundown \"%s\". Reason: %s"), *Rundown->GetFullName(), *ErrorMessage.ToString())
46 Иначе
46   Если (FCString::Stricmp(InType, TEXT("xml")) == 0 )
49     Записывает в bSavedToBytes значение UE::AvaRundownEditor::Utils::SaveRundownToXml(Rundown, Writer, EXmlSerializationEncoding::WChar)
52 Если (bSavedToBytes)
54   Объявляет — FString OutputString;
55   Вызывает UE::AvaMediaSerializationUtils::JsonValueConversion::BytesToString(OutputBytes, OutputString)
56   Вызывает InAr.Log(OutputString)
57   Возвращает true
60 Возвращает false
```

<a id="sym-839884"></a>

## UAvaRundownExporter::UAvaRundownExporter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownExporter.h, строка 14 · prototype

```
UAvaRundownExporter::UAvaRundownExporter()
```

[Разбор связанной реализации](symbols-0840.md#sym-839882)

<a id="sym-839885"></a>

## UAvaRundownExporter::ExportText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownExporter.h, строка 17 · prototype

```
bool UAvaRundownExporter::ExportText(const FExportObjectInnerContext * InContext,UObject * InObject,const TCHAR * InType,FOutputDevice & InAr,FFeedbackContext * InWarn,uint32 InPortFlags)
```

[Разбор связанной реализации](symbols-0840.md#sym-839883)

Комментарий исходника

```
~ Begin UExporter Interface
```

<a id="sym-839886"></a>

## UAvaRundownFactory::UAvaRundownFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.cpp, строка 9 · function

```
UAvaRundownFactory::UAvaRundownFactory()
```

AST · строки 9–15

```
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в SupportedClass значение UAvaRundown::StaticClass()
```

<a id="sym-839887"></a>

## UAvaRundownFactory::~UAvaRundownFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.cpp, строка 17 · function

```
UAvaRundownFactory::~UAvaRundownFactory()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-839888"></a>

## UAvaRundownFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.cpp, строка 21 · function

```
uint32 UAvaRundownFactory::GetMenuCategories() const
```

AST · строки 21–25

```
23 Объявляет — const IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
24 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-839889"></a>

## UAvaRundownFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.cpp, строка 27 · function

```
UObject * UAvaRundownFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 27–36

```
30 Объявляет — UAvaRundown* Rundown = nullptr;
31 Если (ensure(SupportedClass == Class))
33   Записывает в Rundown значение NewObject<UAvaRundown>(InParent, Name, Flags)
35 Возвращает Rundown
```

<a id="sym-839890"></a>

## UAvaRundownFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.cpp, строка 38 · function

```
FString UAvaRundownFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewRundown". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TEXT("NewRundown")
```

<a id="sym-839891"></a>

## UAvaRundownFactory::UAvaRundownFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.h, строка 15 · prototype

```
UAvaRundownFactory::UAvaRundownFactory()
```

[Разбор связанной реализации](symbols-0840.md#sym-839886)

<a id="sym-839892"></a>

## UAvaRundownFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.h, строка 21 · prototype

```
uint32 UAvaRundownFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839888)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-839893"></a>

## UAvaRundownFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.h, строка 22 · prototype

```
UObject * UAvaRundownFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0840.md#sym-839889)

<a id="sym-839894"></a>

## UAvaRundownFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownFactory.h, строка 23 · prototype

```
FString UAvaRundownFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839890)

<a id="sym-839895"></a>

## UAvaRundownMacroCollectionFactory::UAvaRundownMacroCollectionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.cpp, строка 9 · function

```
UAvaRundownMacroCollectionFactory::UAvaRundownMacroCollectionFactory()
```

AST · строки 9–15

```
11 Записывает в SupportedClass значение UAvaRundownMacroCollection::StaticClass()
12 Записывает в bCreateNew значение true
13 Записывает в bEditAfterNew значение true
14 Записывает в bEditorImport значение false
```

<a id="sym-839896"></a>

## UAvaRundownMacroCollectionFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.cpp, строка 17 · function

```
uint32 UAvaRundownMacroCollectionFactory::GetMenuCategories() const
```

AST · строки 17–21

```
19 Объявляет — const IAssetTools& AssetTools = FAssetToolsModule::GetModule().Get();
20 Возвращает AssetTools.FindAdvancedAssetCategory("MotionDesignCategory")
```

<a id="sym-839897"></a>

## UAvaRundownMacroCollectionFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.cpp, строка 23 · function

```
UObject * UAvaRundownMacroCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 23–31

```
26 Если (ensure(SupportedClass == Class))
28   Возвращает NewObject<UAvaRundownMacroCollection>(InParent, Name, Flags)
30 Возвращает nullptr
```

<a id="sym-839898"></a>

## UAvaRundownMacroCollectionFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.cpp, строка 33 · function

```
FString UAvaRundownMacroCollectionFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "NewRundownMacros". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("NewRundownMacros")
```

<a id="sym-839899"></a>

## UAvaRundownMacroCollectionFactory::UAvaRundownMacroCollectionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.h, строка 13 · prototype

```
UAvaRundownMacroCollectionFactory::UAvaRundownMacroCollectionFactory()
```

[Разбор связанной реализации](symbols-0840.md#sym-839895)

<a id="sym-839900"></a>

## UAvaRundownMacroCollectionFactory::GetMenuCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.h, строка 16 · prototype

```
uint32 UAvaRundownMacroCollectionFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839896)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-839901"></a>

## UAvaRundownMacroCollectionFactory::FactoryCreateNew

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.h, строка 17 · prototype

```
UObject * UAvaRundownMacroCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0840.md#sym-839897)

<a id="sym-839902"></a>

## UAvaRundownMacroCollectionFactory::GetDefaultNewAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/AvaRundownMacroCollectionFactory.h, строка 18 · prototype

```
FString UAvaRundownMacroCollectionFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839898)

<a id="sym-839903"></a>

## SAvaRundownChannelLayerStatusList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 34 · function

```
void SAvaRundownChannelLayerStatusList::Construct(const FArguments & InArgs,const TSharedPtr<FAvaRundownEditor> & InRundownEditor)
```

AST · строки 34–62

```
36 Записывает в RundownEditorWeak значение InRundownEditor
38 Операция — ChildSlot [ SNew(SScrollBox) .Orientation(EOrientation::Orient_Vertical) + SScrollBox::Slot() .FillSize(1) [ SAssignNew(Container, SWrapBox) .UseAllottedSize(true) .HAlign(HAlign_Left) .Orientation(EOrientation::Orient_Horizontal) .InnerSlotPadding(FVector2D(5.f)) ] ]
53 Вызывает RefreshList()
55 Записывает в UpdateHandle значение FCoreDelegates::OnEndFrame.AddSPLambda(this, [this]() { RefreshList(); })
57 Если (UAvaRundown* Rundown = InRundownEditor->GetRundown())
```

<a id="sym-839904"></a>

## SAvaRundownChannelLayerStatusList::Construct::__anon03f90aec0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 55 · function

```
SAvaRundownChannelLayerStatusList::Construct::__anon03f90aec0102()
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [this]
55 Вызывает RefreshList()
```

<a id="sym-839905"></a>

## SAvaRundownChannelLayerStatusList::RefreshList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 64 · function

```
void SAvaRundownChannelLayerStatusList::RefreshList()
```

AST · строки 64–393

```
66 Вызывает Container->ClearChildren()
67 Вызывает ChannelLayerStatusList.Empty()
69 Объявляет — TSharedPtr<FAvaRundownEditor> RundownEditor = RundownEditorWeak.Pin();
71 Если (!RundownEditor.IsValid())
73   Завершает вызов без значения
76 Объявляет — UAvaRundown* Rundown = RundownEditor->GetRundown();
78 Если (!IsValid(Rundown))
80   Завершает вызов без значения
84 Объявляет — TMap<FName, TMap<FName, TSet<int32>>> LayerPageRequest;
87 Перебор — for (const TObjectPtr<UAvaRundownPagePlayer>& PagePlayer : Rundown->GetPagePlayers())
89   Если (!PagePlayer->IsPlaying())
91     Переходит к следующей итерации — continue;
94   Объявляет — const int32 PageId = PagePlayer->PageId;
95   Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(PageId);
97   Если (!Page.IsValidPage())
99     Переходит к следующей итерации — continue;
102   Объявляет — const FName& ChannelName = PagePlayer->ChannelFName;
104   Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : PagePlayer->InstancePlayers)
106     Если (!InstancePlayer->IsPlaying())
108       Переходит к следующей итерации — continue;
111     Если (!InstancePlayer->TransitionLayer.IsValid())
113       Переходит к следующей итерации — continue;
116     Объявляет — const FName LayerName = InstancePlayer->TransitionLayer.ToName();
117     Если (LayerName.IsNone())
119       Переходит к следующей итерации — continue;
122     Объявляет — const FAvaRundownPage& TemplatePage = Rundown->GetPage(Page.GetTemplateId());
124     Если (!TemplatePage.IsValidPage())
126       Переходит к следующей итерации — continue;
129     Объявляет — const FText LayerDescription = FText::FromName(LayerName);
130     Объявляет — FLinearColor ComboPageColor = FLinearColor::Transparent;
133     Если (!TemplatePage.IsComboTemplate())
136       Вызывает LayerPageRequest.FindOrAdd(ChannelName).FindOrAdd(LayerName).Add(PageId)
143     Иначе
146       Перебор — for (const FAvaTagHandle& TemplateTag : TemplatePage.GetTransitionLayers(Rundown))
148         Если (!TemplateTag.IsValid())
150           Переходит к следующей итерации — continue;
153         Объявляет — const FName TemplateLayerName = TemplateTag.ToName();
155         Если (TemplateLayerName == NAME_None)
157           Переходит к следующей итерации — continue;
161         Вызывает LayerPageRequest.FindOrAdd(ChannelName).FindOrAdd(TemplateLayerName).Add(PageId)
165     Записывает в ChannelLayerStatusList.FindOrAdd(ChannelName).FindOrAdd(LayerName) значение { ChannelName, LayerName, PageId, LayerDescription, ComboPageColor, false }
176 Объявляет — int32 ColorIndex = 0;
179 Объявляет — TMap<int32, FLinearColor> ComboPageColors;
181 Вызывает LayerPageRequest.KeySort( [](const FName& InA, const FName& InB) { return InA.Compare(InB) < 0; })
188 Перебор — for (TPair<FName, TMap<FName, TSet<int32>>>& ChannelPair : LayerPageRequest)
190   Объявляет — const FName& ChannelName = ChannelPair.Key;
192   Вызывает ChannelPair.Value.KeySort( [](const FName& InA, const FName& InB) { return InA.Compare(InB) < 0; })
198   Перебор — for (const TPair<FName, TSet<int32>>& LayerPair : ChannelPair.Value)
200     Объявляет — const FName& ValueName = LayerPair.Key;
202     Если (TMap<FName, FAvaRundownChannelLayerEntry>* LiveChannelMap = ChannelLayerStatusList.Find(ChannelName))
204       Если (FAvaRundownChannelLayerEntry* LiveLayerEntry = LiveChannelMap->Find(ValueName))
206         Если (LayerPair.Value.IsEmpty())
208           Переходит к следующей итерации — continue;
212         Если (LayerPair.Value.Num() == 1)
214           Объявляет — const int32 PageId = *LayerPair.Value.FindArbitraryElement();
216           Если (const FLinearColor* CurrentColor = ComboPageColors.Find(PageId))
218             Записывает в LiveLayerEntry->ComboPageColor значение *CurrentColor
220           Иначе
222             Объявляет — using namespace UE::AvaMediaEditor::Private;
224             Записывает в LiveLayerEntry->ComboPageColor значение ComboPageColorPalette[ColorIndex]
226             Операция — ++ColorIndex
229             Если (ColorIndex >= ComboPageColorPalette.Num())
231               Записывает в ColorIndex значение 0
234             Вызывает ComboPageColors.Add(PageId, LiveLayerEntry->ComboPageColor)
238         Иначе
240           Записывает в LiveLayerEntry->bOverridden значение true
247 Объявляет — constexpr float Padding = 5.f;
249 Вызывает ChannelLayerStatusList.KeySort( [](const FName& InA, const FName& InB) { return InA.Compare(InB) < 0; })
256 Перебор — for (const TPair<FName, TMap<FName, FAvaRundownChannelLayerEntry>>& ChannelPair : ChannelLayerStatusList)
258   Объявляет — const FName& ChannelName = ChannelPair.Key;
260   Объявляет — constexpr int32 ColumnStatus = 0;
261   Объявляет — constexpr int32 ColumnLayer = 1;
262   Объявляет — constexpr int32 ColumnPageId = 2;
263   Объявляет — constexpr int32 ColumnCount = 3;
265   Объявляет — const FName PreviewChannelName = UE::AvaMedia::Playback::DefaultPreviewChannelName;
266   Объявляет — static const FText PreviewChannelDescription = LOCTEXT("Preview", "Preview");
268   Объявляет — int32 RowIndex = 0;
270   Объявляет — TSharedRef<SGridPanel> ChannelInfo = SNew(SGridPanel) + SGridPanel::Slot(ColumnStatus, RowIndex) .ColumnSpan(ColumnCount) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FSlateColor(EStyleColor::Primary).GetSpecifiedColor()) ] + SOverlay::Slot() .Padding(Padding) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(ChannelName == PreviewChannelName ? PreviewChannelDescription : FText::FromName(ChannelName)) .ColorAndOpacity(FSlateColor(EStyleColor::ForegroundHeader)) ] ];
291   Операция — ++RowIndex
293   Операция — ChannelInfo->AddSlot(ColumnStatus, RowIndex) .Padding(0.f) [ SNew(SColorBlock) .Color(FSlateColor(EStyleColor::Header).GetSpecifiedColor()) ]
300   Операция — ChannelInfo->AddSlot(ColumnLayer, RowIndex) .Padding(1.f, 0.f, 0.f, 0.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FSlateColor(EStyleColor::Header).GetSpecifiedColor()) ] + SOverlay::Slot() .Padding(Padding) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Layer", "Layer")) ] ]
318   Операция — ChannelInfo->AddSlot(ColumnPageId, RowIndex) .Padding(1.f, 0.f, 0.f, 0.f) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SColorBlock) .Color(FSlateColor(EStyleColor::Header).GetSpecifiedColor()) ] + SOverlay::Slot() .Padding(Padding) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PageId", "Page ID")) .MinDesiredWidth(50.f) ] ]
337   Перебор — for (const TPair<FName, FAvaRundownChannelLayerEntry>& LayerPair : ChannelPair.Value)
339     Операция — ++RowIndex
341     Объявляет — const FAvaRundownChannelLayerEntry& LayerEntry = LayerPair.Value;
343     Если (LayerEntry.bOverridden)
345       Операция — ChannelInfo->AddSlot(ColumnStatus, RowIndex) .Padding(Padding, Padding, 0.f, Padding) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Next")) ]
352     Иначе
354       Операция — ChannelInfo->AddSlot(ColumnStatus, RowIndex) .Padding(Padding) [ SNew(SColorBlock) .Color(LayerEntry.ComboPageColor) .Size(FVector2D(16.0)) .Visibility(LayerEntry.ComboPageColor != FLinearColor::Transparent ? EVisibility::Visible : EVisibility::Hidden) ]
364     Операция — ChannelInfo->AddSlot(ColumnLayer, RowIndex) .Padding(Padding, Padding, 0.f, Padding) [ SNew(STextBlock) .Text(LayerEntry.LayerDescription) ]
371     Операция — ChannelInfo->AddSlot(ColumnPageId, RowIndex) .Padding(Padding, Padding, 0.f, Padding) [ SNew(STextBlock) .Text(FText::AsNumber(LayerEntry.PageId, &UE::AvaRundown::FEditorMetrics::PageIdFormattingOptions)) ]
379   Операция — Container->AddSlot() [ ChannelInfo ]
```

<a id="sym-839906"></a>

## SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 183 · function

```
SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0202(const FName& InA, const FName& InB)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает InA.Compare(InB) < 0
```

<a id="sym-839907"></a>

## SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 194 · function

```
SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0302(const FName& InA, const FName& InB)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — []
195 Возвращает InA.Compare(InB) < 0
```

<a id="sym-839908"></a>

## SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 251 · function

```
SAvaRundownChannelLayerStatusList::RefreshList::__anon03f90aec0402(const FName& InA, const FName& InB)
```

Лямбда AST · строки 251–253

```
250 Захват лямбды — []
252 Возвращает InA.Compare(InB) < 0
```

<a id="sym-839909"></a>

## SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 395 · function

```
void SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

AST · строки 395–403

```
397 Если (UpdateHandle.IsValid())
399   Завершает вызов без значения
402 Записывает в UpdateHandle значение FCoreDelegates::OnEndFrame.AddSPLambda(this, [this]() { RefreshList(); })
```

<a id="sym-839910"></a>

## SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged::__anon03f90aec0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.cpp, строка 402 · function

```
SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged::__anon03f90aec0502()
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [this]
402 Вызывает RefreshList()
```

<a id="sym-839911"></a>

## SAvaRundownChannelLayerStatusList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.h, строка 31 · function

```
SAvaRundownChannelLayerStatusList::SLATE_BEGIN_ARGS(SAvaRundownChannelLayerStatusList)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-839912"></a>

## SAvaRundownChannelLayerStatusList::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.h, строка 32 · prototype

```
SAvaRundownChannelLayerStatusList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839913"></a>

## SAvaRundownChannelLayerStatusList::RefreshList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.h, строка 45 · prototype

```
void SAvaRundownChannelLayerStatusList::RefreshList()
```

[Разбор связанной реализации](symbols-0840.md#sym-839905)

<a id="sym-839914"></a>

## SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelLayerStatus/SAvaRundownChannelLayerStatusList.h, строка 47 · prototype

```
void SAvaRundownChannelLayerStatusList::OnPlaybackInstanceStatusChanged(const FAvaPlaybackInstance & InPlaybackInstance)
```

[Разбор связанной реализации](symbols-0840.md#sym-839909)

<a id="sym-839915"></a>

## SAvaRundownChannelStatus::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.cpp, строка 15 · function

```
void SAvaRundownChannelStatus::Construct(const FArguments & InArgs,const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 15–39

```
17 Записывает в ChannelName значение InChannel.GetChannelName()
18 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddSP(this, &SAvaRundownChannelStatus::OnChannelChanged)
20 Операция — ChildSlot .Padding(FMargin(10.f, 3.f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(ChannelStatusIcon, SImage) .DesiredSizeOverride(FVector2D(16.f)) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromName(ChannelName)) ] ]
38 Вызывает OnChannelChanged(InChannel, EAvaBroadcastChannelChange::State)
```

<a id="sym-839916"></a>

## SAvaRundownChannelStatus::~SAvaRundownChannelStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.cpp, строка 41 · function

```
SAvaRundownChannelStatus::~SAvaRundownChannelStatus()
```

AST · строки 41–44

```
43 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
```

<a id="sym-839917"></a>

## SAvaRundownChannelStatus::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.cpp, строка 46 · function

```
void SAvaRundownChannelStatus::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 46–57

```
48 Объявляет — const bool bMatchingChannels = InChannel.GetChannelName() == ChannelName;
49 Объявляет — const bool bStateChanged = EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State);
51 Если (!bMatchingChannels || !bStateChanged)
53   Завершает вызов без значения
56 Вызывает ChannelStatusIcon->SetImage(FAvaMediaEditorUtils::GetChannelStatusBrush(InChannel.GetState(), InChannel.GetIssueSeverity()))
```

<a id="sym-839918"></a>

## SAvaRundownChannelStatus::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.h, строка 21 · function

```
SAvaRundownChannelStatus::SLATE_BEGIN_ARGS(SAvaRundownChannelStatus)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-839919"></a>

## SAvaRundownChannelStatus::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.h, строка 22 · prototype

```
SAvaRundownChannelStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839920"></a>

## SAvaRundownChannelStatus::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatus.h, строка 28 · prototype

```
void SAvaRundownChannelStatus::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0840.md#sym-839917)

<a id="sym-839921"></a>

## SAvaRundownChannelStatusList::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.cpp, строка 12 · function

```
void SAvaRundownChannelStatusList::Construct(const FArguments & InArgs)
```

AST · строки 12–29

```
14 Записывает в BroadcastWeak значение UAvaBroadcast::GetBroadcast()
16 Вызывает check(BroadcastWeak.IsValid())
18 Вызывает BroadcastWeak->AddChangeListener(FOnAvaBroadcastChanged::FDelegate::CreateSP(this , &SAvaRundownChannelStatusList::OnBroadcastChanged))
21 Операция — ChildSlot [ SAssignNew(WrapBox, SWrapBox) .UseAllottedSize(true) .HAlign(EHorizontalAlignment::HAlign_Center) ]
28 Вызывает RefreshList()
```

<a id="sym-839922"></a>

## SAvaRundownChannelStatusList::~SAvaRundownChannelStatusList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.cpp, строка 31 · function

```
SAvaRundownChannelStatusList::~SAvaRundownChannelStatusList()
```

AST · строки 31–37

```
33 Если (BroadcastWeak.IsValid())
35   Вызывает BroadcastWeak->RemoveChangeListener(this)
```

<a id="sym-839923"></a>

## SAvaRundownChannelStatusList::RefreshList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.cpp, строка 39 · function

```
void SAvaRundownChannelStatusList::RefreshList()
```

AST · строки 39–59

```
41 Объявляет — UAvaBroadcast* const Broadcast = BroadcastWeak.Get();
43 Если (!Broadcast || !WrapBox.IsValid())
45   Завершает вызов без значения
48 Вызывает WrapBox->ClearChildren()
50 Объявляет — const TArray<FAvaBroadcastOutputChannel*>& Channels = Broadcast->GetCurrentProfile().GetChannels();
52 Перебор — for (const FAvaBroadcastOutputChannel* Channel : Channels)
54   Операция — WrapBox->AddSlot() [ SNew(SAvaRundownChannelStatus, *Channel) ]
```

<a id="sym-839924"></a>

## SAvaRundownChannelStatusList::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.cpp, строка 61 · function

```
void SAvaRundownChannelStatusList::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

AST · строки 61–69

```
63 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChange::CurrentProfile | EAvaBroadcastChange::ChannelGrid | EAvaBroadcastChange::ChannelRename))
67   Вызывает RefreshList()
```

<a id="sym-839925"></a>

## SAvaRundownChannelStatusList::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.h, строка 22 · function

```
SAvaRundownChannelStatusList::SLATE_BEGIN_ARGS(SAvaRundownChannelStatusList)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-839926"></a>

## SAvaRundownChannelStatusList::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.h, строка 23 · prototype

```
SAvaRundownChannelStatusList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839927"></a>

## SAvaRundownChannelStatusList::RefreshList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.h, строка 30 · prototype

```
void SAvaRundownChannelStatusList::RefreshList()
```

[Разбор связанной реализации](symbols-0840.md#sym-839923)

<a id="sym-839928"></a>

## SAvaRundownChannelStatusList::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/ChannelStatus/SAvaRundownChannelStatusList.h, строка 32 · prototype

```
void SAvaRundownChannelStatusList::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0840.md#sym-839924)

<a id="sym-839929"></a>

## FAvaRundownMacroCommandCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaRundownMacroCommandCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FAvaRundownMacroCommandCustomization>()
```

<a id="sym-839930"></a>

## FAvaRundownMacroCommandCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.cpp, строка 17 · function

```
void FAvaRundownMacroCommandCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

Выполняет присваивание MacroCommandHandle из InStructPropertyHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в MacroCommandHandle значение InStructPropertyHandle
```

<a id="sym-839931"></a>

## FAvaRundownMacroCommandCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.cpp, строка 22 · function

```
void FAvaRundownMacroCommandCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 22–70

```
24 Объявляет — const TSharedPtr<IPropertyHandle> NameHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRundownMacroCommand, Name));
25 Объявляет — const TSharedPtr<IPropertyHandle> ArgumentsHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRundownMacroCommand, Arguments));
27 Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = InStructPropertyHandle->GetParentHandle()->AsArray();
29 Объявляет — const TSharedRef<SWidget> RemoveButton = (ParentArrayHandle.IsValid() ? PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FAvaRundownMacroCommandCustomization::RemoveMacroCommandButton_OnClick), LOCTEXT("RemoveMacroCommandToolTip", "Removes Macro Command")) : SNullWidget::NullWidget);
32 Объявляет — const FMargin PropertyPadding(2.0f, 0.0f, 2.0f, 0.0f);
34 Операция — InStructBuilder.AddCustomRow(LOCTEXT("MacroCommandName", "Name")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SAvaRundownMacroCommandSelector, NameHandle) ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ArgumentsHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ArgumentsHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] ]
```

<a id="sym-839932"></a>

## FAvaRundownMacroCommandCustomization::RemoveMacroCommandButton_OnClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.cpp, строка 72 · function

```
void FAvaRundownMacroCommandCustomization::RemoveMacroCommandButton_OnClick()
```

AST · строки 72–81

```
74 Если (MacroCommandHandle->IsValidHandle())
76   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = MacroCommandHandle->GetParentHandle();
77   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
79   Вызывает ParentArrayHandle->DeleteItem(MacroCommandHandle->GetIndexInArray())
```

<a id="sym-839933"></a>

## FAvaRundownMacroCommandCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaRundownMacroCommandCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0840.md#sym-839929)

<a id="sym-839934"></a>

## FAvaRundownMacroCommandCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.h, строка 16 · prototype

```
void FAvaRundownMacroCommandCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839930)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-839935"></a>

## FAvaRundownMacroCommandCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.h, строка 17 · prototype

```
void FAvaRundownMacroCommandCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & PropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839931)

<a id="sym-839936"></a>

## FAvaRundownMacroCommandCustomization::RemoveMacroCommandButton_OnClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroCommandCustomization.h, строка 21 · prototype

```
void FAvaRundownMacroCommandCustomization::RemoveMacroCommandButton_OnClick()
```

[Разбор связанной реализации](symbols-0840.md#sym-839932)

<a id="sym-839937"></a>

## FAvaRundownMacroKeyBindingCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FAvaRundownMacroKeyBindingCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FAvaRundownMacroKeyBindingCustomization>()
```

<a id="sym-839938"></a>

## FAvaRundownMacroKeyBindingCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.cpp, строка 17 · function

```
void FAvaRundownMacroKeyBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InStructPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 17–43

```
19 Объявляет — const TSharedPtr<IPropertyHandle> DescriptionHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRundownMacroKeyBinding, Description));
21 Объявляет — const FMargin PropertyPadding(2.0f, 0.0f, 2.0f, 0.0f);
23 Операция — InHeaderRow.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ DescriptionHandle->CreatePropertyNameWidget(FText::FromString(TEXT("Name"))) ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ DescriptionHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-839939"></a>

## FAvaRundownMacroKeyBindingCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.cpp, строка 45 · function

```
void FAvaRundownMacroKeyBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InStructPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InStructCustomizationUtils)
```

AST · строки 45–59

```
47 Объявляет — const TSharedPtr<IPropertyHandle> InputChordHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRundownMacroKeyBinding, InputChord));
48 Объявляет — const TSharedPtr<IPropertyHandle> CommandsHandle = InStructPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaRundownMacroKeyBinding, Commands));
50 Если (InputChordHandle.IsValid())
52   Вызывает AddInputChord(InputChordHandle.ToSharedRef(), InStructBuilder)
55 Если (CommandsHandle.IsValid())
57   Вызывает InStructBuilder.AddProperty(CommandsHandle.ToSharedRef())
```

<a id="sym-839940"></a>

## FAvaRundownMacroKeyBindingCustomization::AddInputChord

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.cpp, строка 61 · function

```
void FAvaRundownMacroKeyBindingCustomization::AddInputChord(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InStructBuilder)
```

AST · строки 61–150

```
63 Объявляет — const TSharedPtr<IPropertyHandle> KeyHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputChord, Key));
64 Объявляет — const TSharedPtr<IPropertyHandle> ShiftHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputChord, bShift));
65 Объявляет — const TSharedPtr<IPropertyHandle> CtrlHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputChord, bCtrl));
66 Объявляет — const TSharedPtr<IPropertyHandle> AltHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputChord, bAlt));
67 Объявляет — const TSharedPtr<IPropertyHandle> CmdHandle = InPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputChord, bCmd));
69 Объявляет — const FMargin PropertyPadding(2.0f, 0.0f, 2.0f, 0.0f);
70 Объявляет — constexpr float TextBoxWidth = 250.0f;
72 Операция — InStructBuilder.AddCustomRow(LOCTEXT("KeySearchStr", "Key")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PropertyPadding) .AutoWidth() [ SNew(SBox) .WidthOverride(TextBoxWidth) [ InStructBuilder.GenerateStructValueWidget(KeyHandle.ToSharedRef()) ] ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ShiftHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ShiftHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CtrlHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CtrlHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AltHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AltHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CmdHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ CmdHandle->CreatePropertyValueWidget() ] ]
```

<a id="sym-839941"></a>

## FAvaRundownMacroKeyBindingCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FAvaRundownMacroKeyBindingCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0840.md#sym-839937)

<a id="sym-839942"></a>

## FAvaRundownMacroKeyBindingCustomization::CustomizeHeader

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.h, строка 16 · prototype

```
void FAvaRundownMacroKeyBindingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839938)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization
```

<a id="sym-839943"></a>

## FAvaRundownMacroKeyBindingCustomization::CustomizeChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.h, строка 17 · prototype

```
void FAvaRundownMacroKeyBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InStructBuilder,IPropertyTypeCustomizationUtils & InPropertyTypeCustomizationUtils)
```

[Разбор связанной реализации](symbols-0840.md#sym-839939)

<a id="sym-839944"></a>

## FAvaRundownMacroKeyBindingCustomization::AddInputChord

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/AvaRundownMacroKeyBindingCustomization.h, строка 21 · prototype

```
void FAvaRundownMacroKeyBindingCustomization::AddInputChord(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InStructBuilder)
```

[Разбор связанной реализации](symbols-0840.md#sym-839940)

<a id="sym-839945"></a>

## SAvaRundownMacroCommandSelector::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 10 · function

```
void SAvaRundownMacroCommandSelector::Construct(const FArguments & InArgs,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 10–29

```
12 Вызывает UpdateCommandItems()
13 Записывает в PropertyHandle значение InPropertyHandle
15 Операция — ChildSlot [ SAssignNew(CommandCombo, SComboBox<FCommandItemPtr>) .InitiallySelectedItem(GetItemFromProperty()) .OptionsSource(&CommandItems) .OnGenerateWidget(this, &SAvaRundownMacroCommandSelector::GenerateWidget) .OnSelectionChanged(this, &SAvaRundownMacroCommandSelector::HandleSelectionChanged) .OnComboBoxOpening(this, &SAvaRundownMacroCommandSelector::OnComboBoxOpening) [ SNew(STextBlock) .Text(this, &SAvaRundownMacroCommandSelector::GetDisplayTextFromProperty) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-839946"></a>

## SAvaRundownMacroCommandSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 31 · function

```
TSharedRef<SWidget> SAvaRundownMacroCommandSelector::GenerateWidget(FCommandItemPtr InItem)
```

AST · строки 31–36

```
33 Возвращает SNew(STextBlock) .Text(GetDisplayTextFromItem(InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-839947"></a>

## SAvaRundownMacroCommandSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 38 · function

```
void SAvaRundownMacroCommandSelector::HandleSelectionChanged(SComboBox<FCommandItemPtr>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

AST · строки 38–44

```
40 Если (PropertyHandle && InProposedSelection.IsValid())
42   Вызывает PropertyHandle->SetValue(InProposedSelection->Name)
```

<a id="sym-839948"></a>

## SAvaRundownMacroCommandSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 46 · function

```
FText SAvaRundownMacroCommandSelector::GetDisplayTextFromProperty() const
```

AST · строки 46–49

```
48 Возвращает GetDisplayTextFromItem(GetItemFromProperty())
```

<a id="sym-839949"></a>

## SAvaRundownMacroCommandSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 51 · function

```
void SAvaRundownMacroCommandSelector::OnComboBoxOpening()
```

AST · строки 51–55

```
53 Вызывает check(CommandCombo.IsValid())
54 Вызывает CommandCombo->SetSelectedItem(GetItemFromProperty())
```

<a id="sym-839950"></a>

## SAvaRundownMacroCommandSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 57 · function

```
SAvaRundownMacroCommandSelector::FCommandItemPtr SAvaRundownMacroCommandSelector::GetItemFromProperty() const
```

AST · строки 57–72

```
59 Если (PropertyHandle)
61   Объявляет — FName Value;
62   Вызывает PropertyHandle->GetValue(Value)
63   Перебор — for (const FCommandItemPtr& Item : CommandItems)
65     Если (Item && Item->Name == Value)
67       Возвращает Item
71 Возвращает nullptr
```

<a id="sym-839951"></a>

## SAvaRundownMacroCommandSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 74 · function

```
FText SAvaRundownMacroCommandSelector::GetDisplayTextFromItem(const FCommandItemPtr & InItem) const
```

AST · строки 74–85

```
76 Объявляет — FText DisplayText;
78 Объявляет — const UEnum* CommandEnum = StaticEnum<EAvaRundownEditorMacroCommand>();
79 Если (ensure(CommandEnum) && InItem.IsValid())
81   Записывает в DisplayText значение CommandEnum->GetDisplayNameTextByIndex(InItem->EnumIndex)
84 Возвращает DisplayText
```

<a id="sym-839952"></a>

## SAvaRundownMacroCommandSelector::UpdateCommandItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.cpp, строка 87 · function

```
void SAvaRundownMacroCommandSelector::UpdateCommandItems()
```

AST · строки 87–105

```
89 Если (!CommandItems.IsEmpty())
91   Завершает вызов без значения
94 Объявляет — const UEnum* CommandEnum = StaticEnum<EAvaRundownEditorMacroCommand>();
95 Если (ensure(CommandEnum))
97   Вызывает CommandItems.Reset(CommandEnum->NumEnums() - 1)
99   Цикл — for (int32 EnumIndex = 0; EnumIndex < CommandEnum->NumEnums() - 1; ++EnumIndex)
101     Объявляет — FName ShortCommandName(CommandEnum->GetNameStringByIndex(EnumIndex));
102     Вызывает CommandItems.Add(MakeShared<FCommandItem>(EnumIndex, ShortCommandName))
```

<a id="sym-839953"></a>

## SAvaRundownMacroCommandSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 13 · function

```
SAvaRundownMacroCommandSelector::SLATE_BEGIN_ARGS(SAvaRundownMacroCommandSelector)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-839954"></a>

## SAvaRundownMacroCommandSelector::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 14 · prototype

```
SAvaRundownMacroCommandSelector::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-839955"></a>

## SAvaRundownMacroCommandSelector::FCommandItem::FCommandItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 24 · function

```
SAvaRundownMacroCommandSelector::FCommandItem::FCommandItem(int32 InEnumIndex,FName InName)
```

AST · строки 24–24

```
24 Инициализирует — : EnumIndex(InEnumIndex), Name(InName)
24 Пустое тело функции.
```

<a id="sym-839956"></a>

## SAvaRundownMacroCommandSelector::GenerateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 29 · prototype

```
TSharedRef<SWidget> SAvaRundownMacroCommandSelector::GenerateWidget(FCommandItemPtr InItem)
```

[Разбор связанной реализации](symbols-0840.md#sym-839946)

<a id="sym-839957"></a>

## SAvaRundownMacroCommandSelector::HandleSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 31 · prototype

```
void SAvaRundownMacroCommandSelector::HandleSelectionChanged(SComboBox<FCommandItemPtr>::NullableOptionType InProposedSelection,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0840.md#sym-839947)

<a id="sym-839958"></a>

## SAvaRundownMacroCommandSelector::GetDisplayTextFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 33 · prototype

```
FText SAvaRundownMacroCommandSelector::GetDisplayTextFromProperty() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839948)

<a id="sym-839959"></a>

## SAvaRundownMacroCommandSelector::OnComboBoxOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 35 · prototype

```
void SAvaRundownMacroCommandSelector::OnComboBoxOpening()
```

[Разбор связанной реализации](symbols-0840.md#sym-839949)

<a id="sym-839960"></a>

## SAvaRundownMacroCommandSelector::GetItemFromProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 38 · prototype

```
FCommandItemPtr SAvaRundownMacroCommandSelector::GetItemFromProperty() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839950)

<a id="sym-839961"></a>

## SAvaRundownMacroCommandSelector::GetDisplayTextFromItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 40 · prototype

```
FText SAvaRundownMacroCommandSelector::GetDisplayTextFromItem(const FCommandItemPtr & InItem) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839951)

<a id="sym-839962"></a>

## SAvaRundownMacroCommandSelector::UpdateCommandItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/Customization/SAvaRundownMacroCommandSelector.h, строка 42 · prototype

```
void SAvaRundownMacroCommandSelector::UpdateCommandItems()
```

[Разбор связанной реализации](symbols-0840.md#sym-839952)

<a id="sym-839963"></a>

## FAvaRundownPageControllerContextMenu::FAvaRundownPageControllerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 22 · function

```
FAvaRundownPageControllerContextMenu::FAvaRundownPageControllerContextMenu(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

Передаёт управление BindCommands с аргументами InCommandListWeak. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает BindCommands(InCommandListWeak)
```

<a id="sym-839964"></a>

## FAvaRundownPageControllerContextMenu::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 27 · function

```
void FAvaRundownPageControllerContextMenu::BindCommands(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

AST · строки 27–46

```
29 Объявляет — TSharedPtr<FUICommandList> CommandList = InCommandListWeak.Pin();
30 Если (!CommandList.IsValid())
32   Завершает вызов без значения
35 Записывает в CommandListWeak значение InCommandListWeak
37 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
39 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToDefaults, FExecuteAction::CreateRaw(this, &FAvaRundownPageControllerContextMenu::ResetValuesToDefaults, false), FCanExecuteAction::CreateRaw(this, &FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults, false))
43 Вызывает CommandList->MapAction(RundownCommands.ResetValuesToTemplate, FExecuteAction::CreateRaw(this, &FAvaRundownPageControllerContextMenu::ResetValuesToDefaults, true), FCanExecuteAction::CreateRaw(this, &FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults, true))
```

<a id="sym-839965"></a>

## FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 48 · function

```
TSharedRef<SWidget> FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPage & InRundownPage,const TWeakPtr<SAvaRundownRCControllerPanel> & InControllerListWidgetWeak)
```

AST · строки 48–97

```
52 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
53 Вызывает check(ToolMenus)
55 Объявляет — static const FName ContextMenuName = TEXT("RundownRCControllerPanel");
57 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
59   Объявляет — UToolMenu* const ContextMenu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
60   Вызывает check(ContextMenu)
62   Вызывает ContextMenu->AddDynamicSection(TEXT("PopulateContextMenu"), FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* const InMenu) { if (IsValid(InMenu)) { PopulatePageContextMenu(*InMenu, InMenu->FindContext<UAvaRundownPageControllerContext>()); } }))
72 Объявляет — UAvaRundownPageControllerContext* const ContextObject = NewObject<UAvaRundownPageControllerContext>();
73 Вызывает check(ContextObject)
74 Вызывает ContextObject->InitContext(InRundownEditorWeak, InRundownPage.GetPageId(), InControllerListWidgetWeak)
76 Объявляет — TSharedPtr<FExtender> Extender;
79 Объявляет — TSharedPtr<FUICommandList> CommandList = CommandListWeak.Pin();
80 Если (CommandList.IsValid())
82   Объявляет — TSharedPtr<FExtensibilityManager> MenuExtensibility = IAvaMediaEditorModule::Get().GetRundownMenuExtensibilityManager();
83   Если (MenuExtensibility.IsValid())
85     Если (TSharedPtr<FAvaRundownEditor> RundownEditor = InRundownEditorWeak.Pin())
87       Если (const TArray<UObject*>* EditingObjects = RundownEditor->GetObjectsCurrentlyBeingEdited())
89         Записывает в Extender значение MenuExtensibility->GetAllExtenders(CommandList.ToSharedRef(), *EditingObjects)
95 Объявляет — FToolMenuContext Context(CommandList, Extender, ContextObject);
96 Возвращает ToolMenus->GenerateWidget(ContextMenuName, Context)
```

<a id="sym-839966"></a>

## FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget::__anon92a0a8870102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 64 · function

```
FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget::__anon92a0a8870102(UToolMenu* const InMenu)
```

Лямбда AST · строки 64–69

```
63 Захват лямбды — [this]
65 Если (IsValid(InMenu))
67   Вызывает PopulatePageContextMenu(*InMenu, InMenu->FindContext<UAvaRundownPageControllerContext>())
```

<a id="sym-839967"></a>

## FAvaRundownPageControllerContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 99 · function

```
void FAvaRundownPageControllerContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPageControllerContext * const InContext)
```

AST · строки 99–144

```
101 Записывает в CurrentContext значение InContext
103 Если (!IsValid(InContext))
105   Завершает вызов без значения
108 Объявляет — TSharedPtr<SAvaRundownRCControllerPanel> ListWidget = CurrentContext->GetControllerListWidget();
109 Если (ListWidget.IsValid() && ListWidget->GetSelectedControllerItems().Num() == 0)
111   Завершает вызов без значения
114 Объявляет — UAvaRundown* const Rundown = GetContextRundown();
115 Если (!IsValid(Rundown))
117   Завершает вызов без значения
120 Объявляет — const FAvaRundownPage& RundownPage = Rundown->GetPage(CurrentContext->GetRundownPageId());
121 Если (!RundownPage.IsValidPage())
123   Завершает вызов без значения
126 Объявляет — const FAvaRundownCommands& RundownCommands = FAvaRundownCommands::Get();
128 Объявляет — FToolMenuSection& Section = InMenu.FindOrAddSection(TEXT("ControllerActions"), LOCTEXT("ControllerActions", "Controller Actions"));
130 Вызывает Section.AddMenuEntry(TEXT("ResetControllerToDefaults"), RundownCommands.ResetValuesToDefaults, LOCTEXT("ResetControllerToDefaults", "Reset to Defaults"), LOCTEXT("ResetControllerToDefaultsToolTip", "Reset selected controller values to the defaults."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
136 Если (!RundownPage.IsTemplate())
138   Вызывает Section.AddMenuEntry(TEXT("ResetControllerToTemplate"), RundownCommands.ResetValuesToTemplate, LOCTEXT("ResetControllerToTemplate", "Reset to Template"), LOCTEXT("ResetControllerToTemplateToolTip", "Reset selected controller values to the defaults."), FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("PropertyWindow.DiffersFromDefault")))
```

<a id="sym-839968"></a>

## FAvaRundownPageControllerContextMenu::GetSelectedControllerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 146 · function

```
TArray<TWeakPtr<FAvaRundownRCControllerItem>> FAvaRundownPageControllerContextMenu::GetSelectedControllerItems() const
```

AST · строки 146–165

```
148 Объявляет — TArray<TWeakPtr<FAvaRundownRCControllerItem>> OutItems;
150 Если (CurrentContext.IsValid())
152   Если (TSharedPtr<SAvaRundownRCControllerPanel> ControllerListWidget = CurrentContext->GetControllerListWidget())
154     Перебор — for (const FAvaRundownRCControllerItemPtr& ControllerItem : ControllerListWidget->GetSelectedControllerItems())
156       Если (ControllerItem.IsValid())
158         Вызывает OutItems.Add(ControllerItem)
164 Возвращает OutItems
```

<a id="sym-839969"></a>

## FAvaRundownPageControllerContextMenu::HasValidSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 167 · function

```
bool FAvaRundownPageControllerContextMenu::HasValidSelectedItems() const
```

AST · строки 167–170

```
169 Возвращает GetSelectedControllerItems().Num() > 0
```

<a id="sym-839970"></a>

## FAvaRundownPageControllerContextMenu::ResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 172 · function

```
void FAvaRundownPageControllerContextMenu::ResetValuesToDefaults(const bool bInUseTemplateValues)
```

AST · строки 172–237

```
174 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = CurrentContext.IsValid() ? CurrentContext->GetRundownEditor() : nullptr;
175 Объявляет — UAvaRundown* const Rundown = RundownEditor.IsValid() ? RundownEditor->GetRundown() : nullptr;
176 Если (!IsValid(Rundown))
178   Завершает вызов без значения
181 Объявляет — const FAvaRundownPage& Page = Rundown->GetPage(CurrentContext->GetRundownPageId());
182 Если (!Page.IsValidPage())
184   Завершает вызов без значения
187 Объявляет — FScopedTransaction Transaction(LOCTEXT("ResetControllerValuesTransaction", "Reset RC Controller Values"));
188 Вызывает Rundown->Modify()
190 Объявляет — bool bControllerValueModified = false;
192 Объявляет — TArray<TWeakPtr<FAvaRundownRCControllerItem>> SelectedControllerItems = GetSelectedControllerItems();
193 Перебор — for (const TWeakPtr<FAvaRundownRCControllerItem>& ControllerItemWeak : SelectedControllerItems)
195   Если (const TSharedPtr<FAvaRundownRCControllerItem> ControllerItem = ControllerItemWeak.Pin())
197     Объявляет — URCController* const Controller = ControllerItem->GetController();
198     Если (IsValid(Controller))
200       Объявляет — const EAvaPlayableRemoteControlChanges Changes = Rundown->ResetRemoteControlControllerValue( CurrentContext->GetRundownPageId(), Controller->Id, bInUseTemplateValues, /*bInIsDefault=*/false);
203       Если (Changes != EAvaPlayableRemoteControlChanges::None)
205         Вызывает RundownEditor->MarkAsModified()
208         Объявляет — using namespace UE::AvaPlayableRemoteControl;
209         Если (const FAvaPlayableRemoteControlValue* ControllerValue = Page.GetRemoteControlValues().GetControllerValue(Controller->Id))
212           Если (SetValueOfController(Controller, ControllerValue->Value) == EAvaPlayableRemoteControlResult::Completed)
214             Записывает в bControllerValueModified значение true
217             Если (const URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get())
219               Объявляет — TSet<FGuid> EntityIds;
220               Вызывает UE::RCCustomControllers::GetEntitiesControlledByController(Preset, Controller, EntityIds)
221               Вызывает SAvaRundownPageRemoteControlProps::SaveRemoteControlEntitiesToPage(Preset, EntityIds, Rundown, CurrentContext->GetRundownPageId())
230 Если (bControllerValueModified)
232   Если (const TSharedPtr<SAvaRundownRCControllerPanel> ControllerListWidget = CurrentContext->GetControllerListWidget())
234     Вызывает ControllerListWidget->UpdatePageSummary(/*bInForceUpdate*/ true)
```

<a id="sym-839971"></a>

## FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 239 · function

```
bool FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults(const bool bInUseTemplateValues) const
```

AST · строки 239–275

```
241 Объявляет — UAvaRundown* const Rundown = GetContextRundown();
242 Если (!IsValid(Rundown))
244   Возвращает false
247 Объявляет — const FAvaRundownPage& RundownPage = Rundown->GetPage(CurrentContext->GetRundownPageId());
248 Если (!RundownPage.IsValidPage())
250   Возвращает false
253 Объявляет — const TArray<TWeakPtr<FAvaRundownRCControllerItem>> SelectedItems = GetSelectedControllerItems();
254 Если (SelectedItems.Num() == 0)
256   Возвращает false
259 Перебор — for (const TWeakPtr<FAvaRundownRCControllerItem>& ControllerItemWeak : SelectedItems)
261   Если (const TSharedPtr<FAvaRundownRCControllerItem> ControllerItem = ControllerItemWeak.Pin())
263     Объявляет — const URCController* const Controller = ControllerItem->GetController();
264     Если (IsValid(Controller))
266       Если (!RundownPage.IsDefaultControllerValue(Rundown, Controller->Id, bInUseTemplateValues))
268         Возвращает true
274 Возвращает false
```

<a id="sym-839972"></a>

## FAvaRundownPageControllerContextMenu::GetContextRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.cpp, строка 277 · function

```
UAvaRundown * FAvaRundownPageControllerContextMenu::GetContextRundown() const
```

AST · строки 277–291

```
279 Если (!CurrentContext.IsValid())
281   Возвращает nullptr
284 Объявляет — const TSharedPtr<FAvaRundownEditor> RundownEditor = CurrentContext->GetRundownEditor();
285 Если (!RundownEditor.IsValid())
287   Возвращает nullptr
290 Возвращает RundownEditor->GetRundown()
```

<a id="sym-839973"></a>

## FAvaRundownPageControllerContextMenu::FAvaRundownPageControllerContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 21 · prototype

```
FAvaRundownPageControllerContextMenu::FAvaRundownPageControllerContextMenu(const TWeakPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0840.md#sym-839963)

<a id="sym-839974"></a>

## FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 23 · prototype

```
TSharedRef<SWidget> FAvaRundownPageControllerContextMenu::GeneratePageContextMenuWidget(const TWeakPtr<FAvaRundownEditor> & InRundownEditorWeak,const FAvaRundownPage & InRundownPage,const TWeakPtr<SAvaRundownRCControllerPanel> & InControllerListWidgetWeak)
```

[Разбор связанной реализации](symbols-0840.md#sym-839965)

<a id="sym-839975"></a>

## FAvaRundownPageControllerContextMenu::HasValidSelectedItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 27 · prototype

```
bool FAvaRundownPageControllerContextMenu::HasValidSelectedItems() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839969)

<a id="sym-839976"></a>

## FAvaRundownPageControllerContextMenu::PopulatePageContextMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 30 · prototype

```
void FAvaRundownPageControllerContextMenu::PopulatePageContextMenu(UToolMenu & InMenu,UAvaRundownPageControllerContext * const InContext)
```

[Разбор связанной реализации](symbols-0840.md#sym-839967)

<a id="sym-839977"></a>

## FAvaRundownPageControllerContextMenu::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 32 · prototype

```
void FAvaRundownPageControllerContextMenu::BindCommands(const TWeakPtr<FUICommandList> & InCommandListWeak)
```

[Разбор связанной реализации](symbols-0840.md#sym-839964)

<a id="sym-839978"></a>

## FAvaRundownPageControllerContextMenu::ResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 34 · prototype

```
void FAvaRundownPageControllerContextMenu::ResetValuesToDefaults(const bool bInUseTemplateValues)
```

[Разбор связанной реализации](symbols-0840.md#sym-839970)

<a id="sym-839979"></a>

## FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 35 · prototype

```
bool FAvaRundownPageControllerContextMenu::CanResetValuesToDefaults(const bool bInUseTemplateValues) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839971)

<a id="sym-839980"></a>

## FAvaRundownPageControllerContextMenu::GetSelectedControllerItems

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 37 · prototype

```
TArray<TWeakPtr<FAvaRundownRCControllerItem>> FAvaRundownPageControllerContextMenu::GetSelectedControllerItems() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839968)

<a id="sym-839981"></a>

## FAvaRundownPageControllerContextMenu::GetContextRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownPageControllerContextMenu.h, строка 39 · prototype

```
UAvaRundown * FAvaRundownPageControllerContextMenu::GetContextRundown() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839972)

<a id="sym-839982"></a>

## UE::AvaRundownRCControllerItem::Utils::GetControllerDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 16 · function

```
FText UE::AvaRundownRCControllerItem::Utils::GetControllerDisplayName(URemoteControlPreset * InPreset,const FGuid & InControllerId)
```

AST · строки 16–27

```
18 Если (InPreset)
20   Если (URCVirtualPropertyBase* Controller = InPreset->GetController(InControllerId))
22     Объявляет — const FName DisplayName = Controller->DisplayName.IsNone() ? Controller->PropertyName : Controller->DisplayName;
23     Возвращает FText::FromName(DisplayName)
26 Возвращает FText::FromString(InControllerId.ToString())
```

<a id="sym-839983"></a>

## UE::AvaRundownRCControllerItem::Utils::GetEntityDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 29 · function

```
FText UE::AvaRundownRCControllerItem::Utils::GetEntityDisplayName(URemoteControlPreset * InPreset,const FGuid & InEntityId)
```

AST · строки 29–40

```
31 Если (InPreset)
33   Объявляет — TWeakPtr<FRemoteControlEntity> EntityWeak = InPreset->GetExposedEntity(InEntityId);
34   Если (TSharedPtr<FRemoteControlEntity> Entity = EntityWeak.Pin())
36     Возвращает FText::FromName(Entity->GetLabel())
39 Возвращает FText::FromString(InEntityId.ToString())
```

<a id="sym-839984"></a>

## FAvaRundownRCControllerItem::FAvaRundownRCControllerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 43 · function

```
FAvaRundownRCControllerItem::FAvaRundownRCControllerItem(int32 InInstanceIndex,FName InAssetName,URCController * InController,const TSharedRef<IDetailTreeNode> & InTreeNode,const FAvaPlayableRemoteControlPresetInfo & InPresetInfo)
```

AST · строки 43–125

```
45 Записывает в AssetName значение InAssetName
46 Записывает в InstanceIndex значение InInstanceIndex
47 Записывает в ControllerWeak значение InController
49 Если (InController)
51   Записывает в DisplayIndex значение InController->DisplayIndex
53   Объявляет — const FName DisplayName = InController->DisplayName.IsNone() ? InController->PropertyName : InController->DisplayName;
57   Записывает в DisplayNameText значение FText::FromName(DisplayName)
58   Записывает в DescriptionText значение InController->Description
62   Объявляет — TArray<FText> ToolTipLines;
63   Вызывает ToolTipLines.Reserve(5 + InController->Metadata.Num())
65   Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_Name", "Name: \"{0}\""), FText::FromString(InController->PropertyName.ToString())))
66   Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_Id", "Id: {0}"), FText::FromString(InController->Id.ToString())))
67   Если (!InController->FieldId.IsNone())
69     Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_FieldId", "FieldId: \"{0}\""), FText::FromString(InController->FieldId.ToString())))
71   Если (!InController->Description.IsEmpty())
73     Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_Desc", "Description: {0}"), InController->Description))
75   Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_DisplayIndex", "Display Index: {0}"), InController->DisplayIndex))
77   Если (InPresetInfo.IsControllerOverlapping(InController->Id))
80     Объявляет — using namespace UE::AvaRundownRCControllerItem::Utils;
81     Если (URemoteControlPreset* Preset = InController->PresetWeakPtr.Get())
83       Перебор — for (const TPair<FGuid, FAvaPlayableRemoteControlControlledEntityInfo>& ControlledEntity : InPresetInfo.EntitiesControlledByController)
85         Если (ControlledEntity.Value.ControlledBy.Contains(InController->Id) && ControlledEntity.Value.ControlledBy.Num() > 1)
87           Перебор — for (const FGuid& OtherController : ControlledEntity.Value.ControlledBy)
89             Если (OtherController != InController->Id)
91               Вызывает ToolTipLines.Add( FText::Format(LOCTEXT("Controller_ToolTipLine_OverlappingWith", "Controller is overlapping with \"{0}\" because of entity \"{1}\""), GetControllerDisplayName(Preset, OtherController), GetEntityDisplayName(Preset, ControlledEntity.Key)))
100   Иначе
102     Вызывает ToolTipLines.Add(LOCTEXT("Controller_ToolTipLine_NonOverlapping", "Controller is non-overlapping"))
105   Перебор — for (const TPair<FName, FString>& MetaDataEntry : InController->Metadata)
107     Если (!MetaDataEntry.Value.IsEmpty())
109       Вызывает ToolTipLines.Add(FText::Format(LOCTEXT("Controller_ToolTipLine_Metadata", "Metadata: \"{0}\", Value: \"{1}\""), FText::FromName(MetaDataEntry.Key), FText::FromString(MetaDataEntry.Value)))
114   Записывает в ToolTipText значение FText::Join(LOCTEXT("Controller_ToolTipLine_Delimiter", "\n"), ToolTipLines)
117   Записывает в NodeWidgets значение InTreeNode->CreateNodeWidgets()
120   Если (const TSharedPtr<SWidget>& CustomControllerWidget = IRemoteControlUIModule::Get().CreateCustomControllerWidget(InController, InTreeNode->CreatePropertyHandle()))
122     Записывает в NodeWidgets.ValueWidget значение CustomControllerWidget
```

<a id="sym-839985"></a>

## FAvaRundownRCControllerItem::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 127 · function

```
TSharedRef<ITableRow> FAvaRundownRCControllerItem::CreateWidget(TSharedRef<SAvaRundownRCControllerPanel> InControllerPanel,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 127–130

```
129 Возвращает SNew(SAvaRundownRCControllerItemRow, InControllerPanel, InOwnerTable, SharedThis(this))
```

<a id="sym-839986"></a>

## FAvaRundownRCControllerItem::GetController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 132 · function

```
URCController * FAvaRundownRCControllerItem::GetController() const
```

Возвращает результат ControllerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает ControllerWeak.Get()
```

<a id="sym-839987"></a>

## FAvaRundownRCControllerItem::ExecuteController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.cpp, строка 137 · function

```
void FAvaRundownRCControllerItem::ExecuteController() const
```

AST · строки 137–148

```
139 Если (URCController* Controller = GetController())
141   Вызывает Controller->ExecuteBehaviours()
143   Если (URemoteControlPreset* Preset = Controller->PresetWeakPtr.Get())
145     Вызывает Preset->OnControllerModified().Broadcast(Preset, {Controller->Id})
```

<a id="sym-839988"></a>

## FAvaRundownRCControllerItem::FAvaRundownRCControllerItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 19 · prototype

```
FAvaRundownRCControllerItem::FAvaRundownRCControllerItem(int32 InInstanceIndex,FName InAssetName,URCController * InController,const TSharedRef<IDetailTreeNode> & InTreeNode,const FAvaPlayableRemoteControlPresetInfo & InPresetInfo)
```

[Разбор связанной реализации](symbols-0840.md#sym-839984)

<a id="sym-839989"></a>

## FAvaRundownRCControllerItem::CreateWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 21 · prototype

```
TSharedRef<ITableRow> FAvaRundownRCControllerItem::CreateWidget(TSharedRef<SAvaRundownRCControllerPanel> InControllerPanel,const TSharedRef<STableViewBase> & InOwnerTable) const
```

[Разбор связанной реализации](symbols-0840.md#sym-839985)

<a id="sym-839990"></a>

## FAvaRundownRCControllerItem::GetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 23 · function

```
FText FAvaRundownRCControllerItem::GetDisplayName() const
```

AST · строки 23–23

```
23 Возвращает DisplayNameText
```

<a id="sym-839991"></a>

## FAvaRundownRCControllerItem::GetDescriptionText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 24 · function

```
FText FAvaRundownRCControllerItem::GetDescriptionText() const
```

AST · строки 24–24

```
24 Возвращает DescriptionText
```

<a id="sym-839992"></a>

## FAvaRundownRCControllerItem::GetToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 25 · function

```
FText FAvaRundownRCControllerItem::GetToolTipText() const
```

AST · строки 25–25

```
25 Возвращает ToolTipText
```

<a id="sym-839993"></a>

## FAvaRundownRCControllerItem::GetNodeWidgets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 26 · function

```
const FNodeWidgets & FAvaRundownRCControllerItem::GetNodeWidgets() const
```

Границы Ctags · строки 26–26

```
26 Возвращает NodeWidgets
```

<a id="sym-839994"></a>

## FAvaRundownRCControllerItem::GetInstanceIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 28 · function

```
int32 FAvaRundownRCControllerItem::GetInstanceIndex() const
```

AST · строки 28–28

```
28 Возвращает InstanceIndex
```

<a id="sym-839995"></a>

## FAvaRundownRCControllerItem::GetDisplayIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 29 · function

```
int32 FAvaRundownRCControllerItem::GetDisplayIndex() const
```

AST · строки 29–29

```
29 Возвращает DisplayIndex
```

<a id="sym-839996"></a>

## FAvaRundownRCControllerItem::GetAssetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 30 · function

```
FName FAvaRundownRCControllerItem::GetAssetName() const
```

AST · строки 30–30

```
30 Возвращает AssetName
```

<a id="sym-839997"></a>

## FAvaRundownRCControllerItem::GetController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 32 · prototype

```
URCController * FAvaRundownRCControllerItem::GetController() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839986)

<a id="sym-839998"></a>

## FAvaRundownRCControllerItem::ExecuteController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/AvaRundownRCControllerItem.h, строка 35 · prototype

```
void FAvaRundownRCControllerItem::ExecuteController() const
```

[Разбор связанной реализации](symbols-0840.md#sym-839987)

Комментарий исходника

```
Executes the behaviors of the controller that this item references
```

<a id="sym-839999"></a>

## SAvaRundownRCControllerItemRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.cpp, строка 13 · function

```
void SAvaRundownRCControllerItemRow::Construct(const FArguments & InArgs,TSharedRef<SAvaRundownRCControllerPanel> InControllerPanel,const TSharedRef<STableViewBase> & InOwnerTableView,const TSharedPtr<const FAvaRundownRCControllerItem> & InRowItem)
```

AST · строки 13–20

```
16 Записывает в ItemPtrWeak значение InRowItem
17 Записывает в ControllerPanelWeak значение InControllerPanel
19 Вызывает SMultiColumnTableRow<FAvaRundownRCControllerItemPtr>::Construct(FSuperRowType::FArguments(), InOwnerTableView)
```

<a id="sym-840000"></a>

## SAvaRundownRCControllerItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Rundown/DetailsView/RemoteControl/Controllers/SAvaRundownRCControllerItemRow.cpp, строка 22 · function

```
TSharedRef<SWidget> SAvaRundownRCControllerItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 22–86

```
24 Объявляет — TSharedPtr<const FAvaRundownRCControllerItem> ItemPtr = ItemPtrWeak.Pin();
26 Если (ItemPtr.IsValid())
28   Если (InColumnName == SAvaRundownRCControllerPanel::ControllerColumnName)
30     Возвращает SNew(SScissorRectBox) [ SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(3.f, 2.f, 3.f, 2.f) [ SNew(STextBlock) .Text(ItemPtr->GetDisplayName()) .ToolTipText(ItemPtr->GetToolTipText()) ] ]
42   Иначе
42     Если (InColumnName == SAvaRundownRCControllerPanel::DescriptionColumnName)
44       Возвращает SNew(SScissorRectBox) [ SNew(SBox) .VAlign(EVerticalAlignment::VAlign_Center) .Padding(3.f, 2.f, 3.f, 2.f) [ SNew(STextBlock) .Text(ItemPtr->GetDescriptionText()) .ToolTipText(ItemPtr->GetToolTipText()) ] ]
56     Иначе
56       Если (InColumnName == SAvaRundownRCControllerPanel::ValueColumnName)
58         Если (ItemPtr->GetNodeWidgets().ValueWidget.IsValid())
60           Возвращает ItemPtr->GetNodeWidgets().ValueWidget.ToSharedRef()
62         Иначе
62           Если (ItemPtr->GetNodeWidgets().WholeRowWidget.IsValid())
64             Возвращает ItemPtr->GetNodeWidgets().WholeRowWidget.ToSharedRef()
67       Иначе
67         Если (InColumnName == SAvaRundownRCControllerPanel::ExecuteColumnName)
69           Возвращает SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ExecuteController_Tooltip", "Executes the controller's behaviors, as if its value had been committed.")) .ContentPadding(FMargin(4, 0)) .Visibility(this, &SAvaRundownRCControllerItemRow::GetExecuteButtonVisibility) .OnClicked(this, &SAvaRundownRCControllerItemRow::OnExecuteController) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Play")) ]
85 Возвращает SNullWidget::NullWidget
```

