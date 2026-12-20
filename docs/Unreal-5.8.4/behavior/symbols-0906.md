# Записи 905001–906000

[По модулям](README.md) · [Предыдущий том](symbols-0905.md) · [Следующий том](symbols-0907.md)

<a id="sym-905001"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1516 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002()
```

Лямбда AST · строки 1516–1544

```
1516 Захват лямбды — [this]
1517 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
1518 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("LoopModeNone", "No Loop"), LOCTEXT("LoopModeNoneTooltip", "No Loop"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.Loop.Disabled"), FUIAction( FExecuteAction::CreateLambda([this]() { SetLoopMode(ELoopMode::None); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return LoopMode == ELoopMode::None ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
1530 Вызывает MenuBuilder.AddMenuEntry( // U+1D62F = "Mathematical Sans-Serif Italic Small N" LOCTEXT("LoopModeFinite", "Loop [\U0001D62F] Times"), LOCTEXT("LoopModeFiniteTooltip", "Loop [\U0001D62F] Times"), FSlateIcon(FSequencerPlaylistsStyle::Get().GetStyleSetName(), "SequencerPlaylists.Loop.Finite"), FUIAction( FExecuteAction::CreateLambda([this]() { SetLoopMode(ELoopMode::Finite); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this]() { return LoopMode == ELoopMode::Finite ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::Check )
1543 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-905002"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1523 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932102()
```

Лямбда AST · строки 1523–1523

```
1523 Захват лямбды — [this]
1523 Вызывает SetLoopMode(ELoopMode::None)
```

<a id="sym-905003"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932202

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1525 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932202()
```

Лямбда AST · строки 1525–1525

```
1525 Захват лямбды — [this]
1525 Возвращает LoopMode == ELoopMode::None ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-905004"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932302

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1536 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932302()
```

Лямбда AST · строки 1536–1536

```
1536 Захват лямбды — [this]
1536 Вызывает SetLoopMode(ELoopMode::Finite)
```

<a id="sym-905005"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932402

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1538 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932002::__anon2e9f9e932402()
```

Лямбда AST · строки 1538–1538

```
1538 Захват лямбды — [this]
1538 Возвращает LoopMode == ELoopMode::Finite ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-905006"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932502

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1555 · function

```
const FSlateBrush * SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932502()
```

Лямбда AST · строки 1555–1561

```
1555 Захват лямбды — [this]
1556 Выбор ветви — switch (LoopMode)
1557   Ветка ELoopMode::None
1557     Возвращает FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Loop.Disabled")
1558   Ветка ELoopMode::Finite
1558     Возвращает FSequencerPlaylistsStyle::Get().GetBrush("SequencerPlaylists.Loop.Finite")
1559   Ветка default
1559     Вызывает checkNoEntry()
1559     Возвращает nullptr
```

<a id="sym-905007"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932602

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1581 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932602()
```

Лямбда AST · строки 1581–1581

```
1581 Захват лямбды — [WeakItem]
1581 Возвращает WeakItem.IsValid() ? WeakItem->NumLoops : TOptional<int32>()
```

<a id="sym-905008"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932702

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1582 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932702()
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — [this]
1582 Возвращает LoopMode == ELoopMode::Finite ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-905009"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932802

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1583 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932802(int32 NewValue)
```

Лямбда AST · строки 1583–1588

```
1583 Захват лямбды — [WeakItem]
1584 Если (WeakItem.IsValid())
1586   Записывает в WeakItem->NumLoops значение NewValue
```

<a id="sym-905010"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932902

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1589 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932902(int32 NewValue, ETextCommit::Type)
```

Лямбда AST · строки 1589–1594

```
1589 Захват лямбды — [WeakItem]
1590 Если (WeakItem.IsValid())
1592   Записывает в WeakItem->NumLoops значение NewValue
```

<a id="sym-905011"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932a02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1611 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932a02()
```

Лямбда AST · строки 1611–1627

```
1611 Захват лямбды — [this, WeakItem]
1612 Объявляет — USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>();
1613 Объявляет — USequencerPlaylistItem_Sequence* SeqItem = Cast<USequencerPlaylistItem_Sequence>(WeakItem);
1614 Объявляет — const bool bHasSession = Subsystem ? Subsystem->GetWeakSession().IsValid() : false;
1615 Если (bHasSession && SeqItem)
1617   Объявляет — const FTopLevelAssetPath SeqPath(SeqItem->GetSequence());
1618   Объявляет — TPair<EConcertSequencerPreloadStatus, FText> Status = Subsystem->GetPreloadStatusForSequence(SeqPath);
1619   Выбор ветви — switch (Status.Key)
1621     Ветка EConcertSequencerPreloadStatus::Succeeded
1621       Возвращает FSlateColor(EStyleColor::Success)
1622     Ветка EConcertSequencerPreloadStatus::Pending
1622       Возвращает FSlateColor(EStyleColor::Warning)
1626 Возвращает FSlateColor(EStyleColor::Error)
```

<a id="sym-905012"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932b02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1628 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932b02()
```

Лямбда AST · строки 1628–1640

```
1628 Захват лямбды — [this, WeakItem]
1629 Объявляет — USequencerPlaylistsSubsystem* Subsystem = GEditor->GetEditorSubsystem<USequencerPlaylistsSubsystem>();
1630 Объявляет — USequencerPlaylistItem_Sequence* SeqItem = Cast<USequencerPlaylistItem_Sequence>(WeakItem);
1631 Объявляет — const bool bHasSession = Subsystem ? Subsystem->GetWeakSession().IsValid() : false;
1632 Если (bHasSession && SeqItem)
1634   Объявляет — const FTopLevelAssetPath SeqPath(SeqItem->GetSequence());
1635   Объявляет — TPair<EConcertSequencerPreloadStatus, FText> Status = Subsystem->GetPreloadStatusForSequence(SeqPath);
1636   Возвращает Status.Value
1639 Возвращает FText::GetEmpty()
```

<a id="sym-905013"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932c02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1658 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932c02()
```

Лямбда AST · строки 1658–1658

```
1658 Захват лямбды — [this]
1658 Вызывает DetailsAnchor->SetIsOpen(!DetailsAnchor->IsOpen())
1658 Возвращает FReply::Handled()
```

<a id="sym-905014"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932d02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1661 · function

```
SSequencerPlaylistItemWidget::GenerateWidgetForColumn::__anon2e9f9e932d02()
```

Лямбда AST · строки 1661–1661

```
1661 Захват лямбды — [this]
1661 Возвращает IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-905015"></a>

## SSequencerPlaylistItemWidget::OnMouseButtonUp

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1675 · function

```
FReply SSequencerPlaylistItemWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1675–1686

```
1677 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
1679   Объявляет — TSharedRef<SWidget> MenuWidget = EnsureSelectedAndBuildContextMenu();
1680   Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() ? *MouseEvent.GetEventPath() : FWidgetPath();
1681   Вызывает FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuWidget, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
1682   Возвращает FReply::Handled().ReleaseMouseCapture().SetUserFocus(MenuWidget, EFocusCause::SetDirectly)
1685 Возвращает FSuperRowType::OnMouseButtonUp(MyGeometry, MouseEvent)
```

<a id="sym-905016"></a>

## SSequencerPlaylistItemWidget::HandleDragDetected

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1689 · function

```
FReply SSequencerPlaylistItemWidget::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1689–1698

```
1691 Объявляет — TSharedPtr<ITypedTableView<TSharedPtr<FSequencerPlaylistRowData>>> OwnerTable = OwnerTablePtr.Pin();
1692 Если (OwnerTable)
1694   Возвращает FReply::Handled().BeginDragDrop(FSequencerPlaylistItemDragDropOp::New(OwnerTable->GetSelectedItems()))
1697 Возвращает FReply::Unhandled()
```

<a id="sym-905017"></a>

## SSequencerPlaylistItemWidget::SetLoopMode

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1701 · function

```
void SSequencerPlaylistItemWidget::SetLoopMode(ELoopMode InLoopMode)
```

AST · строки 1701–1718

```
1703 Если (LoopMode == InLoopMode)
1705   Завершает вызов без значения
1708 Записывает в LoopMode значение InLoopMode
1710 Если (InLoopMode == ELoopMode::None)
1712   Объявляет — USequencerPlaylistItem* Item = RowData->WeakItem.Get();
1713   Если (ensure(Item))
1715     Записывает в Item->NumLoops значение 0
```

<a id="sym-905018"></a>

## SSequencerPlaylistItemWidget::GetRowDimmingVisibility

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1721 · function

```
EVisibility SSequencerPlaylistItemWidget::GetRowDimmingVisibility() const
```

AST · строки 1721–1734

```
1723 Если (GetPlayModeTransportVisibility() == EVisibility::Visible)
1725   Возвращает EVisibility::Visible
1728 Если (USequencerPlaylistItem* Item = RowData->WeakItem.Get())
1730   Возвращает Item->bMute ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
1733 Возвращает EVisibility::Hidden
```

<a id="sym-905019"></a>

## SSequencerPlaylistItemWidget::GetPlayModeTransportVisibility

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1737 · function

```
EVisibility SSequencerPlaylistItemWidget::GetPlayModeTransportVisibility() const
```

AST · строки 1737–1745

```
1739 Если (IsHovered() && InPlayMode())
1741   Возвращает EVisibility::Visible
1744 Возвращает EVisibility::Hidden
```

<a id="sym-905020"></a>

## SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1748 · function

```
TOptional<int32> SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames() const
```

AST · строки 1748–1766

```
1750 Если (const USequencerPlaylistItem_Sequence* SequenceItem = Cast<const USequencerPlaylistItem_Sequence>(GetItem()))
1752   Если (SequenceItem->GetSequence() && SequenceItem->GetSequence()->GetMovieScene())
1754     Объявляет — UMovieScene* MovieScene = SequenceItem->GetSequence()->GetMovieScene();
1755     Объявляет — TRange<FFrameNumber> Range = MovieScene->GetPlaybackRange();
1756     Если (Range.GetLowerBound().IsClosed() && Range.GetUpperBound().IsClosed())
1758       Возвращает ConvertFrameTime(Range.Size<FFrameTime>(), MovieScene->GetTickResolution(), MovieScene->GetDisplayRate()).FloorToFrame().Value
1765 Возвращает 0
```

<a id="sym-905021"></a>

## SSequencerPlaylistItemWidget::EnsureSelectedAndBuildContextMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1769 · function

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::EnsureSelectedAndBuildContextMenu()
```

AST · строки 1769–1798

```
1771 Объявляет — TArray<UObject*> SelectedItems;
1773 Объявляет — TSharedPtr<ITypedTableView<TSharedPtr<FSequencerPlaylistRowData>>> OwnerTable = OwnerTablePtr.Pin();
1774 Если (OwnerTable)
1776   Объявляет — TArray<TSharedPtr<FSequencerPlaylistRowData>> SelectedRows = OwnerTable->GetSelectedItems();
1777   Вызывает SelectedItems.Reserve(SelectedRows.Num())
1778   Перебор — for (const TSharedPtr<FSequencerPlaylistRowData>& SelectedRow : SelectedRows)
1780     Вызывает SelectedItems.Add(SelectedRow->WeakItem.Get())
1783   Если (!SelectedItems.Contains(GetItem()))
1785     Вызывает OwnerTable->Private_ClearSelection()
1786     Вызывает OwnerTable->Private_SetItemSelection(RowData, true, true)
1787     Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
1788     Вызывает SelectedItems.Empty(1)
1789     Вызывает SelectedItems.Add(GetItem())
1792 Иначе
1794   Вызывает SelectedItems.Add(GetItem())
1797 Возвращает BuildContextMenu(SelectedItems)
```

<a id="sym-905022"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1801 · function

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::BuildContextMenu(const TArray<UObject * > & SelectedItems)
```

AST · строки 1801–1863

```
1803 Объявляет — FSequencerPlaylistsModule& Module = static_cast<FSequencerPlaylistsModule&>(ISequencerPlaylistsModule::Get());
1804 Объявляет — FMenuBuilder MenuBuilder(true, Module.GetCommandList());
1806 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ItemContextPlaybackHeading", "Playback"))
1808 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ItemContextPlay", "Play"), PlayItemTooltipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { PlayClickedDelegate.Execute(*this); })) )
1815 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ItemContextStop", "Stop"), StopItemTooltipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { StopClickedDelegate.Execute(*this); })) )
1822 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ItemContextReset", "Reset"), ResetItemTooltipText, FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this]() { ResetClickedDelegate.Execute(*this); })) )
1830 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ItemContextEditHeading", "Edit"))
1832 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ItemContextRemove", "Remove from Playlist"), LOCTEXT("ItemContextRemoveTooltip", "Remove this item from the Playlist"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.Delete"), FUIAction(FExecuteAction::CreateLambda([this]() { RemoveClickedDelegate.Execute(*this); })) )
1840 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ItemContextDetailsHeading", "Details"))
1842 Объявляет — FDetailsViewArgs DetailsViewArgs;
1844 Записывает в DetailsViewArgs.bAllowSearch значение false
1845 Записывает в DetailsViewArgs.bCustomFilterAreaLocation значение true
1846 Записывает в DetailsViewArgs.bCustomNameAreaLocation значение true
1847 Записывает в DetailsViewArgs.bHideSelectionTip значение true
1848 Записывает в DetailsViewArgs.bLockable значение false
1849 Записывает в DetailsViewArgs.bSearchInitialKeyFocus значение true
1850 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
1851 Записывает в DetailsViewArgs.bShowOptions значение false
1852 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение false
1853 Записывает в DetailsViewArgs.ColumnWidth значение 0.45f
1856 Объявляет — TSharedRef<IDetailsView> DetailsView = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor").CreateDetailView(DetailsViewArgs);
1857 Вызывает DetailsView->SetIsPropertyVisibleDelegate(IsPropertyVisibleDelegate)
1858 Вызывает DetailsView->SetObjects(SelectedItems)
1859 Вызывает MenuBuilder.AddWidget(DetailsView, FText::GetEmpty(), true)
1862 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-905023"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e932e02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1812 · function

```
SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e932e02()
```

Лямбда AST · строки 1812–1812

```
1812 Захват лямбды — [this]
1812 Вызывает PlayClickedDelegate.Execute(*this)
```

<a id="sym-905024"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e932f02

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1819 · function

```
SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e932f02()
```

Лямбда AST · строки 1819–1819

```
1819 Захват лямбды — [this]
1819 Вызывает StopClickedDelegate.Execute(*this)
```

<a id="sym-905025"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e933002

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1826 · function

```
SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e933002()
```

Лямбда AST · строки 1826–1826

```
1826 Захват лямбды — [this]
1826 Вызывает ResetClickedDelegate.Execute(*this)
```

<a id="sym-905026"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e933102

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.cpp, строка 1836 · function

```
SSequencerPlaylistItemWidget::BuildContextMenu::__anon2e9f9e933102()
```

Лямбда AST · строки 1836–1836

```
1836 Захват лямбды — [this]
1836 Вызывает RemoveClickedDelegate.Execute(*this)
```

<a id="sym-905027"></a>

## FSequencerPlaylistRowData::FSequencerPlaylistRowData

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 34 · function

```
FSequencerPlaylistRowData::FSequencerPlaylistRowData(int32 InPlaylistIndex,USequencerPlaylistItem * InItem)
```

AST · строки 34–38

```
35 Инициализирует — : PlaylistIndex(InPlaylistIndex) , WeakItem(InItem)
37 Пустое тело функции.
```

<a id="sym-905028"></a>

## SSequencerPlaylistPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 46 · function

```
SSequencerPlaylistPanel::SLATE_BEGIN_ARGS(SSequencerPlaylistPanel)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-905029"></a>

## SSequencerPlaylistPanel::Construct

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 59 · prototype

```
void SSequencerPlaylistPanel::Construct(const FArguments & InArgs,TSharedPtr<SDockTab> InContainingTab)
```

[Разбор связанной реализации](symbols-0905.md#sym-904922)

<a id="sym-905030"></a>

## SSequencerPlaylistPanel::~SSequencerPlaylistPanel

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 60 · prototype

```
SSequencerPlaylistPanel::~SSequencerPlaylistPanel()
```

[Разбор связанной реализации](symbols-0905.md#sym-904926)

<a id="sym-905031"></a>

## SSequencerPlaylistPanel::InPlayMode

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 62 · function

```
bool SSequencerPlaylistPanel::InPlayMode() const
```

AST · строки 62–62

```
62 Возвращает bPlayMode
```

<a id="sym-905032"></a>

## SSequencerPlaylistPanel::GetDisplayTitle

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 64 · prototype

```
FString SSequencerPlaylistPanel::GetDisplayTitle()
```

[Разбор связанной реализации](symbols-0905.md#sym-904927)

<a id="sym-905033"></a>

## SSequencerPlaylistPanel::SetPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 65 · prototype

```
void SSequencerPlaylistPanel::SetPlayer(USequencerPlaylistPlayer * Player)
```

[Разбор связанной реализации](symbols-0905.md#sym-904928)

<a id="sym-905034"></a>

## SSequencerPlaylistPanel::LoadPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 66 · prototype

```
void SSequencerPlaylistPanel::LoadPlaylist(USequencerPlaylist * Playlist)
```

[Разбор связанной реализации](symbols-0905.md#sym-904953)

<a id="sym-905035"></a>

## SSequencerPlaylistPanel::MatchesContext

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 69 · prototype

```
bool SSequencerPlaylistPanel::MatchesContext(const FTransactionContext & InContext,const TArray<TPair<UObject *,FTransactionObjectEvent>> & TransactionObjectContexts) const
```

[Разбор связанной реализации](symbols-0905.md#sym-904929)

Комментарий исходника

```
~ Begin FEditorUndoClient interface
```

<a id="sym-905036"></a>

## SSequencerPlaylistPanel::PostUndo

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 70 · prototype

```
void SSequencerPlaylistPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0905.md#sym-904930)

<a id="sym-905037"></a>

## SSequencerPlaylistPanel::PostRedo

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 71 · prototype

```
void SSequencerPlaylistPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0905.md#sym-904931)

<a id="sym-905038"></a>

## SSequencerPlaylistPanel::Construct_LeftToolbar

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 75 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_LeftToolbar()
```

[Разбор связанной реализации](symbols-0905.md#sym-904932)

<a id="sym-905039"></a>

## SSequencerPlaylistPanel::Construct_RightToolbar

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 76 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_RightToolbar()
```

[Разбор связанной реализации](symbols-0905.md#sym-904934)

<a id="sym-905040"></a>

## SSequencerPlaylistPanel::Construct_Transport

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 77 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_Transport()
```

[Разбор связанной реализации](symbols-0905.md#sym-904937)

<a id="sym-905041"></a>

## SSequencerPlaylistPanel::Construct_AddSearchRow

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 78 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_AddSearchRow()
```

[Разбор связанной реализации](symbols-0905.md#sym-904938)

<a id="sym-905042"></a>

## SSequencerPlaylistPanel::Construct_ItemListView

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 79 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::Construct_ItemListView()
```

[Разбор связанной реализации](symbols-0905.md#sym-904939)

<a id="sym-905043"></a>

## SSequencerPlaylistPanel::GetCheckedPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 81 · prototype

```
USequencerPlaylist * SSequencerPlaylistPanel::GetCheckedPlaylist()
```

[Разбор связанной реализации](symbols-0905.md#sym-904943)

<a id="sym-905044"></a>

## SSequencerPlaylistPanel::GetPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 82 · prototype

```
USequencerPlaylist * SSequencerPlaylistPanel::GetPlaylist()
```

[Разбор связанной реализации](symbols-0905.md#sym-904944)

<a id="sym-905045"></a>

## SSequencerPlaylistPanel::RegenerateRows

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 83 · prototype

```
void SSequencerPlaylistPanel::RegenerateRows()
```

[Разбор связанной реализации](symbols-0905.md#sym-904945)

<a id="sym-905046"></a>

## SSequencerPlaylistPanel::BuildOpenPlaylistMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 85 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistPanel::BuildOpenPlaylistMenu()
```

[Разбор связанной реализации](symbols-0905.md#sym-904946)

<a id="sym-905047"></a>

## SSequencerPlaylistPanel::OnSavePlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 86 · prototype

```
void SSequencerPlaylistPanel::OnSavePlaylist()
```

[Разбор связанной реализации](symbols-0905.md#sym-904949)

<a id="sym-905048"></a>

## SSequencerPlaylistPanel::OnSavePlaylistAs

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 87 · prototype

```
void SSequencerPlaylistPanel::OnSavePlaylistAs()
```

[Разбор связанной реализации](symbols-0905.md#sym-904950)

<a id="sym-905049"></a>

## SSequencerPlaylistPanel::SavePlaylistAs

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 88 · prototype

```
void SSequencerPlaylistPanel::SavePlaylistAs(const FString & PackageName)
```

[Разбор связанной реализации](symbols-0905.md#sym-904951)

<a id="sym-905050"></a>

## SSequencerPlaylistPanel::OnLoadPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 89 · prototype

```
void SSequencerPlaylistPanel::OnLoadPlaylist(const FAssetData & InPreset)
```

[Разбор связанной реализации](symbols-0905.md#sym-904952)

<a id="sym-905051"></a>

## SSequencerPlaylistPanel::OnNewPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 90 · prototype

```
void SSequencerPlaylistPanel::OnNewPlaylist()
```

[Разбор связанной реализации](symbols-0905.md#sym-904954)

<a id="sym-905052"></a>

## SSequencerPlaylistPanel::GetSearchStrings

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 92 · prototype

```
void SSequencerPlaylistPanel::GetSearchStrings(const FSequencerPlaylistRowData & Item,TArray<FString> & OutSearchStrings)
```

[Разбор связанной реализации](symbols-0905.md#sym-904955)

<a id="sym-905053"></a>

## SSequencerPlaylistPanel::OnSearchTextChanged

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 93 · prototype

```
void SSequencerPlaylistPanel::OnSearchTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0905.md#sym-904956)

<a id="sym-905054"></a>

## SSequencerPlaylistPanel::HandleClicked_PlayAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 95 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_PlayAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904957)

<a id="sym-905055"></a>

## SSequencerPlaylistPanel::HandleClicked_PlayAllReverse

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 96 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_PlayAllReverse()
```

[Разбор связанной реализации](symbols-0905.md#sym-904958)

<a id="sym-905056"></a>

## SSequencerPlaylistPanel::HandleClicked_PauseAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 97 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_PauseAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904959)

<a id="sym-905057"></a>

## SSequencerPlaylistPanel::HandleClicked_StopAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 98 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_StopAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904960)

<a id="sym-905058"></a>

## SSequencerPlaylistPanel::HandleClicked_ResetAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 99 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_ResetAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904961)

<a id="sym-905059"></a>

## SSequencerPlaylistPanel::HandleClicked_AddSequence

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 100 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_AddSequence()
```

[Разбор связанной реализации](symbols-0905.md#sym-904962)

<a id="sym-905060"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Play

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 102 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Play(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904963)

<a id="sym-905061"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 103 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_PlayReverse(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904964)

<a id="sym-905062"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Pause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 104 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Pause(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904965)

<a id="sym-905063"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Stop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 105 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Stop(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904966)

<a id="sym-905064"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Reset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 106 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Reset(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904967)

<a id="sym-905065"></a>

## SSequencerPlaylistPanel::HandleClicked_Item_Remove

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 107 · prototype

```
FReply SSequencerPlaylistPanel::HandleClicked_Item_Remove(SSequencerPlaylistItemWidget & ItemWidget)
```

[Разбор связанной реализации](symbols-0905.md#sym-904968)

<a id="sym-905066"></a>

## SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 109 · prototype

```
bool SSequencerPlaylistPanel::HandleItemDetailsIsPropertyVisible(const FPropertyAndParent & PropertyAndParent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904969)

<a id="sym-905067"></a>

## SSequencerPlaylistPanel::HandleCanAcceptDrop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 112 · prototype

```
TOptional<EItemDropZone> SSequencerPlaylistPanel::HandleCanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FSequencerPlaylistRowData> RowData)
```

[Разбор связанной реализации](symbols-0905.md#sym-904970)

Комментарий исходника

```
Drag and drop handling
```

<a id="sym-905068"></a>

## SSequencerPlaylistPanel::HandleAcceptDrop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 113 · prototype

```
FReply SSequencerPlaylistPanel::HandleAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone,TSharedPtr<FSequencerPlaylistRowData> RowData)
```

[Разбор связанной реализации](symbols-0905.md#sym-904971)

<a id="sym-905069"></a>

## SSequencerPlaylistPanel::OnConcertSessionStartup

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 116 · prototype

```
void SSequencerPlaylistPanel::OnConcertSessionStartup(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0905.md#sym-904972)

Комментарий исходника

```
Multi-user event handling
```

<a id="sym-905070"></a>

## SSequencerPlaylistPanel::OnConcertSessionShutdown

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 117 · prototype

```
void SSequencerPlaylistPanel::OnConcertSessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0905.md#sym-904973)

<a id="sym-905071"></a>

## FSequencerPlaylistItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 137 · prototype

```
FSequencerPlaylistItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FSequencerPlaylistItemDragDropOp,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-905072"></a>

## FSequencerPlaylistItemDragDropOp::New

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 141 · prototype

```
TSharedRef<FSequencerPlaylistItemDragDropOp> FSequencerPlaylistItemDragDropOp::New(const TArray<TSharedPtr<FSequencerPlaylistRowData>> & InSelectedItems)
```

[Разбор связанной реализации](symbols-0905.md#sym-904974)

<a id="sym-905073"></a>

## FSequencerPlaylistItemDragDropOp::~FSequencerPlaylistItemDragDropOp

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 144 · prototype

```
FSequencerPlaylistItemDragDropOp::~FSequencerPlaylistItemDragDropOp()
```

[Разбор связанной реализации](symbols-0905.md#sym-904975)

<a id="sym-905074"></a>

## FSequencerPlaylistItemDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 146 · function

```
TSharedPtr<SWidget> FSequencerPlaylistItemDragDropOp::GetDefaultDecorator() const
```

AST · строки 146–149

```
148 Возвращает Decorator
```

<a id="sym-905075"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 156 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FReply,FOnClickedSequencerPlaylistItem,SSequencerPlaylistItemWidget &)
```

Явное объявление · строки 156–156

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnClickedSequencerPlaylistItem,SSequencerPlaylistItemWidget &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-905076"></a>

## SSequencerPlaylistItemWidget::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 167 · function

```
SSequencerPlaylistItemWidget::SLATE_BEGIN_ARGS(SSequencerPlaylistItemWidget)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-905077"></a>

## SSequencerPlaylistItemWidget::Construct

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 192 · prototype

```
void SSequencerPlaylistItemWidget::Construct(const FArguments & InArgs,TSharedPtr<FSequencerPlaylistRowData> InRowData,const TSharedRef<STableViewBase> & OwnerTableView)
```

[Разбор связанной реализации](symbols-0905.md#sym-904976)

<a id="sym-905078"></a>

## SSequencerPlaylistItemWidget::GetRowData

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 194 · function

```
const TSharedPtr<FSequencerPlaylistRowData> & SSequencerPlaylistItemWidget::GetRowData()
```

Границы Ctags · строки 194–194

```
194 Возвращает RowData
```

<a id="sym-905079"></a>

## SSequencerPlaylistItemWidget::GetRowData

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 195 · function

```
TSharedPtr<const FSequencerPlaylistRowData> SSequencerPlaylistItemWidget::GetRowData() const
```

AST · строки 195–195

```
195 Возвращает RowData
```

<a id="sym-905080"></a>

## SSequencerPlaylistItemWidget::GetItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 197 · function

```
USequencerPlaylistItem * SSequencerPlaylistItemWidget::GetItem()
```

AST · строки 197–197

```
197 Возвращает GetRowData() ? GetRowData()->WeakItem.Get() : nullptr
```

<a id="sym-905081"></a>

## SSequencerPlaylistItemWidget::GetItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 198 · function

```
const USequencerPlaylistItem * SSequencerPlaylistItemWidget::GetItem() const
```

AST · строки 198–198

```
198 Возвращает GetRowData() ? GetRowData()->WeakItem.Get() : nullptr
```

<a id="sym-905082"></a>

## SSequencerPlaylistItemWidget::ConstructChildren

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 201 · prototype

```
void SSequencerPlaylistItemWidget::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

[Разбор связанной реализации](symbols-0905.md#sym-904977)

Комментарий исходника

```
~ Begin STableRow
```

<a id="sym-905083"></a>

## SSequencerPlaylistItemWidget::GenerateWidgetForColumn

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 205 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0905.md#sym-904983)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-905084"></a>

## SSequencerPlaylistItemWidget::OnMouseButtonUp

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 209 · prototype

```
FReply SSequencerPlaylistItemWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0906.md#sym-905015)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-905085"></a>

## SSequencerPlaylistItemWidget::HandleDragDetected

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 213 · prototype

```
FReply SSequencerPlaylistItemWidget::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0906.md#sym-905016)

<a id="sym-905086"></a>

## SSequencerPlaylistItemWidget::InPlayMode

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 215 · function

```
bool SSequencerPlaylistItemWidget::InPlayMode() const
```

Возвращает результат PlayMode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает PlayMode.Get()
```

<a id="sym-905087"></a>

## SSequencerPlaylistItemWidget::SetLoopMode

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 216 · prototype

```
void SSequencerPlaylistItemWidget::SetLoopMode(ELoopMode InLoopMode)
```

[Разбор связанной реализации](symbols-0906.md#sym-905017)

<a id="sym-905088"></a>

## SSequencerPlaylistItemWidget::GetRowDimmingVisibility

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 218 · prototype

```
EVisibility SSequencerPlaylistItemWidget::GetRowDimmingVisibility() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905018)

<a id="sym-905089"></a>

## SSequencerPlaylistItemWidget::GetPlayModeTransportVisibility

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 219 · prototype

```
EVisibility SSequencerPlaylistItemWidget::GetPlayModeTransportVisibility() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905019)

<a id="sym-905090"></a>

## SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 220 · prototype

```
TOptional<int32> SSequencerPlaylistItemWidget::GetItemLengthDisplayFrames() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905020)

<a id="sym-905091"></a>

## SSequencerPlaylistItemWidget::EnsureSelectedAndBuildContextMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 222 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::EnsureSelectedAndBuildContextMenu()
```

[Разбор связанной реализации](symbols-0906.md#sym-905021)

<a id="sym-905092"></a>

## SSequencerPlaylistItemWidget::BuildContextMenu

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Private/SequencerPlaylistsWidgets.h, строка 223 · prototype

```
TSharedRef<SWidget> SSequencerPlaylistItemWidget::BuildContextMenu(const TArray<UObject * > & SelectedItems)
```

[Разбор связанной реализации](symbols-0906.md#sym-905022)

<a id="sym-905093"></a>

## FSequencerPlaylistPlaybackState::FSequencerPlaylistPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 39 · function

```
FSequencerPlaylistPlaybackState::FSequencerPlaylistPlaybackState()
```

AST · строки 39–44

```
40 Инициализирует — : bIsPlaying(false) , bIsPaused(false) , PlaybackDirection(ESequencerPlaylistPlaybackDirection::Forward)
43 Пустое тело функции.
```

<a id="sym-905094"></a>

## ISequencerPlaylistItemPlayer::~ISequencerPlaylistItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 52 · function

```
ISequencerPlaylistItemPlayer::~ISequencerPlaylistItemPlayer()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-905095"></a>

## ISequencerPlaylistItemPlayer::Play

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 58 · prototype

```
bool ISequencerPlaylistItemPlayer::Play(USequencerPlaylistItem * Item,ESequencerPlaylistPlaybackDirection Direction=ESequencerPlaylistPlaybackDirection::Forward)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905096"></a>

## ISequencerPlaylistItemPlayer::TogglePause

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 66 · prototype

```
bool ISequencerPlaylistItemPlayer::TogglePause(USequencerPlaylistItem * Item)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905097"></a>

## ISequencerPlaylistItemPlayer::Stop

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 72 · prototype

```
bool ISequencerPlaylistItemPlayer::Stop(USequencerPlaylistItem * Item)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905098"></a>

## ISequencerPlaylistItemPlayer::AddHold

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 78 · prototype

```
bool ISequencerPlaylistItemPlayer::AddHold(USequencerPlaylistItem * Item)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905099"></a>

## ISequencerPlaylistItemPlayer::Reset

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 85 · prototype

```
bool ISequencerPlaylistItemPlayer::Reset(USequencerPlaylistItem * Item)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905100"></a>

## ISequencerPlaylistItemPlayer::GetPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 87 · prototype

```
FSequencerPlaylistPlaybackState ISequencerPlaylistItemPlayer::GetPlaybackState(USequencerPlaylistItem * Item) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905101"></a>

## ISequencerPlaylistItemPlayer::IsPlaying

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 91 · function

```
bool ISequencerPlaylistItemPlayer::IsPlaying(USequencerPlaylistItem * Item) const
```

AST · строки 91–94

```
93 Возвращает GetPlaybackState(Item).bIsPlaying
```

<a id="sym-905102"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 98 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<ISequencerPlaylistItemPlayer>,FSequencerPlaylistItemPlayerFactory,TSharedRef<ISequencer>)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<ISequencerPlaylistItemPlayer>,FSequencerPlaylistItemPlayerFactory,TSharedRef<ISequencer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-905103"></a>

## ISequencerPlaylistsModule::Get

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 110 · function

```
ISequencerPlaylistsModule & ISequencerPlaylistsModule::Get()
```

Границы Ctags · строки 110–114

```
112 Объявляет — static const FName ModuleName = "SequencerPlaylists";
113 Возвращает FModuleManager::LoadModuleChecked<ISequencerPlaylistsModule>(ModuleName)
```

<a id="sym-905104"></a>

## ISequencerPlaylistsModule::RegisterItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 116 · prototype

```
bool ISequencerPlaylistsModule::RegisterItemPlayer(TSubclassOf<USequencerPlaylistItem> ItemClass,FSequencerPlaylistItemPlayerFactory PlayerFactory)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905105"></a>

## ISequencerPlaylistsModule::GetDefaultPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/ISequencerPlaylistsModule.h, строка 119 · function

```
USequencerPlaylistPlayer * ISequencerPlaylistsModule::GetDefaultPlayer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 119–119

```
119 Возвращает nullptr
```

<a id="sym-905106"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 23 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPlayerSequencerPlaylistSet,USequencerPlaylistPlayer *,Player,USequencerPlaylist *,Playlist)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerSequencerPlaylistSet,USequencerPlaylistPlayer *,Player,USequencerPlaylist *,Playlist). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-905107"></a>

## USequencerPlaylistPlayer::USequencerPlaylistPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 33 · prototype

```
USequencerPlaylistPlayer::USequencerPlaylistPlayer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0905.md#sym-904830)

<a id="sym-905108"></a>

## USequencerPlaylistPlayer::BeginDestroy

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 36 · prototype

```
void USequencerPlaylistPlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0905.md#sym-904831)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-905109"></a>

## USequencerPlaylistPlayer::SetPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 40 · prototype

```
void USequencerPlaylistPlayer::SetPlaylist(USequencerPlaylist * InPlaylist)
```

[Разбор связанной реализации](symbols-0905.md#sym-904832)

<a id="sym-905110"></a>

## USequencerPlaylistPlayer::GetPlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 43 · function

```
USequencerPlaylist * USequencerPlaylistPlayer::GetPlaylist()
```

AST · строки 43–43

```
43 Возвращает Playlist
```

<a id="sym-905111"></a>

## USequencerPlaylistPlayer::GetDefaultPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 47 · function

```
USequencerPlaylistPlayer * USequencerPlaylistPlayer::GetDefaultPlayer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–47

```
47 Возвращает nullptr
```

<a id="sym-905112"></a>

## USequencerPlaylistPlayer::PlayItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 54 · prototype

```
bool USequencerPlaylistPlayer::PlayItem(USequencerPlaylistItem * Item,ESequencerPlaylistPlaybackDirection Direction=ESequencerPlaylistPlaybackDirection::Forward)
```

[Разбор связанной реализации](symbols-0905.md#sym-904833)

<a id="sym-905113"></a>

## USequencerPlaylistPlayer::PauseItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 58 · prototype

```
bool USequencerPlaylistPlayer::PauseItem(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904834)

<a id="sym-905114"></a>

## USequencerPlaylistPlayer::StopItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 61 · prototype

```
bool USequencerPlaylistPlayer::StopItem(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904835)

<a id="sym-905115"></a>

## USequencerPlaylistPlayer::ResetItem

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 64 · prototype

```
bool USequencerPlaylistPlayer::ResetItem(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904836)

<a id="sym-905116"></a>

## USequencerPlaylistPlayer::IsPlaying

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 68 · prototype

```
bool USequencerPlaylistPlayer::IsPlaying(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904837)

<a id="sym-905117"></a>

## USequencerPlaylistPlayer::GetPlaybackState

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 71 · prototype

```
FSequencerPlaylistPlaybackState USequencerPlaylistPlayer::GetPlaybackState(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904838)

<a id="sym-905118"></a>

## USequencerPlaylistPlayer::PlayAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 74 · prototype

```
bool USequencerPlaylistPlayer::PlayAll(ESequencerPlaylistPlaybackDirection Direction=ESequencerPlaylistPlaybackDirection::Forward)
```

[Разбор связанной реализации](symbols-0905.md#sym-904846)

<a id="sym-905119"></a>

## USequencerPlaylistPlayer::PauseAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 77 · prototype

```
bool USequencerPlaylistPlayer::PauseAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904847)

<a id="sym-905120"></a>

## USequencerPlaylistPlayer::StopAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 80 · prototype

```
bool USequencerPlaylistPlayer::StopAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904848)

<a id="sym-905121"></a>

## USequencerPlaylistPlayer::ResetAll

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 83 · prototype

```
bool USequencerPlaylistPlayer::ResetAll()
```

[Разбор связанной реализации](symbols-0905.md#sym-904849)

<a id="sym-905122"></a>

## USequencerPlaylistPlayer::GetOrCreateSequencer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 86 · prototype

```
TSharedPtr<ISequencer> USequencerPlaylistPlayer::GetOrCreateSequencer()
```

[Разбор связанной реализации](symbols-0905.md#sym-904850)

<a id="sym-905123"></a>

## USequencerPlaylistPlayer::EnterUnboundedPlayIfNotRecording

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 91 · prototype

```
void USequencerPlaylistPlayer::EnterUnboundedPlayIfNotRecording()
```

[Разбор связанной реализации](symbols-0905.md#sym-904845)

Комментарий исходника

```
Enters unbounded play (like Take Recorder) if the user is not recording.
```

<a id="sym-905124"></a>

## USequencerPlaylistPlayer::Tick

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 96 · prototype

```
void USequencerPlaylistPlayer::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0905.md#sym-904844)

Комментарий исходника

```
Ticked by a tickable game object to perform any necessary time-sliced logic
```

<a id="sym-905125"></a>

## USequencerPlaylistPlayer::OnTakeRecorderInitialized

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 98 · prototype

```
void USequencerPlaylistPlayer::OnTakeRecorderInitialized(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0905.md#sym-904852)

<a id="sym-905126"></a>

## USequencerPlaylistPlayer::OnTakeRecorderStarted

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 99 · prototype

```
void USequencerPlaylistPlayer::OnTakeRecorderStarted(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0905.md#sym-904853)

<a id="sym-905127"></a>

## USequencerPlaylistPlayer::OnTakeRecorderStopped

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 100 · prototype

```
void USequencerPlaylistPlayer::OnTakeRecorderStopped(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0905.md#sym-904854)

<a id="sym-905128"></a>

## USequencerPlaylistPlayer::GetCheckedItemPlayer

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 102 · prototype

```
TSharedPtr<ISequencerPlaylistItemPlayer> USequencerPlaylistPlayer::GetCheckedItemPlayer(USequencerPlaylistItem * Item)
```

[Разбор связанной реализации](symbols-0905.md#sym-904855)

<a id="sym-905129"></a>

## FTickablePlaylist::FTickablePlaylist

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 125 · function

```
FTickablePlaylist::FTickablePlaylist(USequencerPlaylistPlayer * InPlayer)
```

AST · строки 125–127

```
126 Инициализирует — : WeakPlaylistPlayer(InPlayer)
127 Пустое тело функции.
```

<a id="sym-905130"></a>

## FTickablePlaylist::GetStatId

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 129 · function

```
TStatId FTickablePlaylist::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FTickablePlaylist, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FTickablePlaylist, STATGROUP_Tickables)
```

<a id="sym-905131"></a>

## FTickablePlaylist::GetTickableTickType

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 135 · function

```
ETickableTickType FTickablePlaylist::GetTickableTickType() const
```

AST · строки 135–135

```
135 Возвращает ETickableTickType::Always
```

<a id="sym-905132"></a>

## FTickablePlaylist::IsTickableInEditor

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 137 · function

```
bool FTickablePlaylist::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 137–140

```
139 Возвращает true
```

<a id="sym-905133"></a>

## FTickablePlaylist::GetTickableGameObjectWorld

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 142 · function

```
UWorld * FTickablePlaylist::GetTickableGameObjectWorld() const
```

AST · строки 142–146

```
144 Объявляет — USequencerPlaylistPlayer* Player = WeakPlaylistPlayer.Get();
145 Возвращает Player ? Player->GetWorld() : nullptr
```

<a id="sym-905134"></a>

## FTickablePlaylist::Tick

Plugins/VirtualProduction/SequencerPlaylists/Source/SequencerPlaylists/Public/SequencerPlaylistPlayer.h, строка 148 · function

```
void FTickablePlaylist::Tick(float DeltaTime)
```

AST · строки 148–154

```
150 Если (USequencerPlaylistPlayer* Player = WeakPlaylistPlayer.Get())
152   Вызывает Player->Tick(DeltaTime)
```

<a id="sym-905135"></a>

## UE::FramePerformanceProvider::Private::CompilationTasksRemaining

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 23 · function

```
int32 UE::FramePerformanceProvider::Private::CompilationTasksRemaining()
```

AST · строки 23–27

```
25 Объявляет — FAssetCompilingManager& Manager = FAssetCompilingManager::Get();
26 Возвращает Manager.GetNumRemainingAssets()
```

<a id="sym-905136"></a>

## UE::FramePerformanceProvider::Private::TotalGPUResourceSize

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 30 · function

```
uint64 UE::FramePerformanceProvider::Private::TotalGPUResourceSize(const TArray<FStatMessage> & StatMessages)
```

AST · строки 30–43

```
32 Объявляет — uint64 TotalSize = 0;
33 Объявляет — FName NAME_STATGROUP_RHI(FStatGroup_STATGROUP_RHI::GetGroupName());
34 Перебор — for (const FStatMessage& Stat : StatMessages)
36   Объявляет — FName LastGroup = Stat.NameAndInfo.GetGroupName();
37   Если (LastGroup == NAME_STATGROUP_RHI && Stat.NameAndInfo.GetFlag(EStatMetaFlags::IsMemory))
39     Обновляет TotalSize операцией += с Stat.GetValue_int64()
42 Возвращает TotalSize
```

<a id="sym-905137"></a>

## UE::FramePerformanceProvider::Private::UpdateAverageGPUUsage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 48 · function

```
void UE::FramePerformanceProvider::Private::UpdateAverageGPUUsage()
```

AST · строки 48–52

```
50 Объявляет — const float GPUTime = FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles());
51 Записывает в GAverageGPU значение 0.75*GAverageGPU + 0.25*GPUTime
```

<a id="sym-905138"></a>

## UE::FramePerformanceProvider::Private::GetLatestPerformanceData

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 55 · function

```
FFramePerformanceProviderMessage UE::FramePerformanceProvider::Private::GetLatestPerformanceData(const TArray<FStatMessage> & StatMessages)
```

AST с фрагментами · строки 55–89

```
60 Объявляет — const float GameThreadTime = FPlatformTime::ToMilliseconds(GGameThreadTime);
61 Объявляет — const float GameThreadWaitTime = FPlatformTime::ToMilliseconds(GGameThreadWaitTime);
62 Объявляет — const float RenderThreadTime = FPlatformTime::ToMilliseconds(GRenderThreadTime);
63 Объявляет — const float RenderThreadWaitTime = FPlatformTime::ToMilliseconds(GRenderThreadWaitTime);
64 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const float IdleTimeMilli = (FAppTime::Get_UnsafeNoCheck().IdleTime * 1000.0);
66 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
68 Ветка препроцессора — #if STATS
69   Объявляет — FPlatformMemoryStats Stats = FPlatformMemory::GetStats();
70   Объявляет — const uint64 CPUMem = Stats.UsedPhysical;
71   Объявляет — const uint64 GPUMem = TotalGPUResourceSize(StatMessages);
72   Ветка препроцессора — #else
73     Объявляет — constexpr uint64 CPUMem = 0;
74     Объявляет — constexpr uint64 GPUMem = 0;
77 Возвращает FFramePerformanceProviderMessage( EStageMonitorNodeStatus::Unknown, GameThreadTime, GameThreadWaitTime, RenderThreadTime, RenderThreadWaitTime, GAverageGPU, IdleTimeMilli, CPUMem, GPUMem, CompilationTasksRemaining() )
```

<a id="sym-905139"></a>

## FFrameProviderRunner::FFrameProviderRunner

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 96 · function

```
FFrameProviderRunner::FFrameProviderRunner()
```

AST · строки 96–99

```
98 Вызывает Thread.Reset(FRunnableThread::Create( this, TEXT( "StageMonitor Frame Provider Thread" ) ))
```

<a id="sym-905140"></a>

## FFrameProviderRunner::~FFrameProviderRunner

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 101 · function

```
FFrameProviderRunner::~FFrameProviderRunner()
```

AST · строки 101–107

```
103 Если (Thread)
105   Вызывает Thread->Kill()
```

<a id="sym-905141"></a>

## FFrameProviderRunner::Run

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 110 · function

```
uint32 FFrameProviderRunner::Run()
```

AST · строки 110–136

```
112 Ветка препроцессора — #if STATS
113   Объявляет — double LastRHIUpdate = FPlatformTime::Seconds();
116 Записывает в bStopped значение false
117 Тело цикла — do
119   Ветка препроцессора — #if STATS
120     Объявляет — const double CurrentPlatformTimeInSeconds = FPlatformTime::Seconds();
121     Если (CurrentPlatformTimeInSeconds > (UpdateRHIResourcesFrequency + LastRHIUpdate) || Stats.IsEmpty())
124       Вызывает Stats.Reset()
125       Записывает в LastRHIUpdate значение CurrentPlatformTimeInSeconds
126       Вызывает GetPermanentStats(Stats)
130   Вызывает UE::FramePerformanceProvider::Private::UpdateAverageGPUUsage()
131   Вызывает IStageDataProvider::SendMessage<FFramePerformanceProviderMessage>(EStageMessageFlags::None, GetFramePerformanceData())
133   Вызывает FPlatformProcess::Sleep(UpdateFrequency)
117 Условие продолжения — (!bStopped)
135 Возвращает 0
```

<a id="sym-905142"></a>

## FFrameProviderRunner::Stop

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 138 · function

```
void FFrameProviderRunner::Stop()
```

Выполняет присваивание bStopped из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–141

```
140 Записывает в bStopped значение true
```

<a id="sym-905143"></a>

## FFrameProviderRunner::Exit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 143 · function

```
void FFrameProviderRunner::Exit()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Stop()
```

<a id="sym-905144"></a>

## FFrameProviderRunner::GetFramePerformanceData

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 156 · function

```
FFramePerformanceProviderMessage FFrameProviderRunner::GetFramePerformanceData()
```

AST · строки 156–183

```
158 Ветка препроцессора — #if STATS
159   Объявляет — FFramePerformanceProviderMessage OutboundData = UE::FramePerformanceProvider::Private::GetLatestPerformanceData(Stats);
160   Ветка препроцессора — #else
161     Объявляет — FFramePerformanceProviderMessage OutboundData = UE::FramePerformanceProvider::Private::GetLatestPerformanceData();
164 Если (OutboundData.CompilationTasksRemaining > 0)
166   Записывает в OutboundData.Status значение EStageMonitorNodeStatus::AssetCompiling
168 Иначе
170   Объявляет — TOptional<FLoadInfo> LatestLoadInfo = GetLoadInfoTop();
171   Если (LatestLoadInfo)
173     Записывает в OutboundData.Status значение LatestLoadInfo->Status
174     Записывает в OutboundData.AssetInStatus значение LatestLoadInfo->AssetName
176   Иначе
178     Записывает в OutboundData.Status значение EStageMonitorNodeStatus::Ready
182 Возвращает OutboundData
```

<a id="sym-905145"></a>

## FFrameProviderRunner::PushLoadInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 185 · function

```
void FFrameProviderRunner::PushLoadInfo(FLoadInfo Info)
```

AST · строки 185–189

```
187 Объявляет — FScopeLock Lock(&LoadInfoCS);
188 Вызывает LoadStack.Push(MoveTemp(Info))
```

<a id="sym-905146"></a>

## FFrameProviderRunner::GetLoadInfoTop

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 191 · function

```
TOptional<FLoadInfo> FFrameProviderRunner::GetLoadInfoTop() const
```

AST · строки 191–199

```
193 Объявляет — FScopeLock Lock(&LoadInfoCS);
194 Если (LoadStack.Num() > 0)
196   Возвращает LoadStack.Top()
198 Возвращает {}
```

<a id="sym-905147"></a>

## FFrameProviderRunner::PopLoadInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 201 · function

```
TOptional<FLoadInfo> FFrameProviderRunner::PopLoadInfo()
```

AST · строки 201–211

```
203 Объявляет — FScopeLock Lock(&LoadInfoCS);
204 Если (LoadStack.Num() > 0)
206   Объявляет — TOptional<FLoadInfo> Info = LoadStack.Top();
207   Вызывает LoadStack.Pop()
208   Возвращает Info
210 Возвращает {}
```

<a id="sym-905148"></a>

## FFrameProviderRunner::SetUpdateFrequency

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 213 · function

```
void FFrameProviderRunner::SetUpdateFrequency(float InFrequency)
```

Выполняет присваивание UpdateFrequency из InFrequency. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–216

```
215 Записывает в UpdateFrequency значение InFrequency
```

<a id="sym-905149"></a>

## FFramePerformanceProvider::FFramePerformanceProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 233 · function

```
FFramePerformanceProvider::FFramePerformanceProvider()
```

AST · строки 233–247

```
235 Вызывает FCoreUObjectDelegates::PreLoadMap.AddRaw(this, &FFramePerformanceProvider::HandlePreLoadMap)
236 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddRaw(this, &FFramePerformanceProvider::HandlePostLoadMap)
237 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FFramePerformanceProvider::HandleAssetReload)
239 Записывает в ProviderThread значение MakeUnique<FFrameProviderRunner>()
240 Ветка препроцессора — #if WITH_EDITOR
241   Вызывает GetMutableDefault<UStageMonitoringSettings>()->OnSettingChanged().AddRaw(this, &FFramePerformanceProvider::OnStageSettingsChanged)
243   Объявляет — const double UpdateInterval = GetDefault<UStageMonitoringSettings>()->ProviderSettings.FramePerformanceSettings.UpdateInterval;
244   Вызывает ProviderThread->SetUpdateFrequency(static_cast<float>(UpdateInterval))
246 Вызывает EnableHitchDetection(GetDefault<UStageMonitoringSettings>()->ProviderSettings.HitchDetectionSettings.bEnableHitchDetection)
```

<a id="sym-905150"></a>

## FFramePerformanceProvider::~FFramePerformanceProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 249 · function

```
FFramePerformanceProvider::~FFramePerformanceProvider()
```

AST · строки 249–256

```
251 Вызывает FCoreUObjectDelegates::PreLoadMap.RemoveAll(this)
252 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.RemoveAll(this)
253 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
255 Вызывает EnableHitchDetection(false)
```

<a id="sym-905151"></a>

## FFramePerformanceProvider::HandleAssetReload

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 259 · function

```
void FFramePerformanceProvider::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 259–278

```
261 Если (InPackageReloadPhase == EPackageReloadPhase::PrePackageFixup)
263   Объявляет — FString Name = InPackageReloadedEvent->GetOldPackage()->GetFullName();
264   Вызывает ProviderThread->PushLoadInfo({EStageMonitorNodeStatus::HotReload, Name})
265   Вызывает IStageDataProvider::SendMessage<FAssetLoadingStateProviderMessage>( EStageMessageFlags::Reliable, EStageLoadingState::PreLoad, Name)
268 Иначе
268   Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
270     Объявляет — TOptional<FFrameProviderRunner::FLoadInfo> Info = ProviderThread->PopLoadInfo();
272     Если (ensure(Info))
274       Вызывает IStageDataProvider::SendMessage<FAssetLoadingStateProviderMessage>( EStageMessageFlags::Reliable, EStageLoadingState::PostLoad, Info->AssetName)
```

<a id="sym-905152"></a>

## FFramePerformanceProvider::HandlePreLoadMap

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 281 · function

```
void FFramePerformanceProvider::HandlePreLoadMap(const FString & MapName)
```

AST · строки 281–286

```
283 Вызывает ProviderThread->PushLoadInfo({EStageMonitorNodeStatus::LoadingMap, MapName})
284 Вызывает IStageDataProvider::SendMessage<FAssetLoadingStateProviderMessage>( EStageMessageFlags::Reliable, EStageLoadingState::PreLoad, MapName)
```

<a id="sym-905153"></a>

## FFramePerformanceProvider::HandlePostLoadMap

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 289 · function

```
void FFramePerformanceProvider::HandlePostLoadMap(UWorld *)
```

AST · строки 289–298

```
291 Объявляет — TOptional<FFrameProviderRunner::FLoadInfo> Info = ProviderThread->PopLoadInfo();
293 Если (ensure(Info))
295   Вызывает IStageDataProvider::SendMessage<FAssetLoadingStateProviderMessage>( EStageMessageFlags::Reliable, EStageLoadingState::PostLoad, Info->AssetName)
```

<a id="sym-905154"></a>

## FFramePerformanceProvider::CheckHitches

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 300 · function

```
void FFramePerformanceProvider::CheckHitches(int64 Frame)
```

AST · строки 300–327

```
302 Ветка препроцессора — #if STATS
304   Объявляет — const FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
305   Объявляет — const float GameThreadTimeWithWaits = (float)FPlatformTime::ToMilliseconds64(Stats.GetFastThreadFrameTime(Frame, EThreadType::Game));
306   Объявляет — const float RenderThreadTimeWithWaits = (float)FPlatformTime::ToMilliseconds64(Stats.GetFastThreadFrameTime(Frame, EThreadType::Renderer));
307   Объявляет — const float FullFrameTime = FMath::Max(GameThreadTimeWithWaits, RenderThreadTimeWithWaits);
310   Объявляет — const float TimeThreshold = CachedHitchSettings.MinimumFrameRate.AsInterval() * 1000.0f;
311   Если (FullFrameTime > TimeThreshold)
313     Объявляет — const float GameThreadTime = FPlatformTime::ToMilliseconds(GGameThreadTime);
314     Объявляет — const float RenderThreadTime = FPlatformTime::ToMilliseconds(GRenderThreadTime);
315     Объявляет — const float GPUTime = FPlatformTime::ToMilliseconds(RHIGetGPUFrameCycles());
316     Объявляет — float HitchedFPS = CachedHitchSettings.MinimumFrameRate.AsDecimal();
317     Если (!FMath::IsNearlyZero(FullFrameTime))
319       Записывает в HitchedFPS значение 1000.0f / FullFrameTime
322     Вызывает UE_LOGF(LogStageDataProvider, VeryVerbose, "Hitch detected: FullFrameTime=%f, GameThreadTimeWithWaits=%f, RenderThreadTimeWithWaits=%f, Threshold=%f, GameThreadTime=%f, RenderThreadTime=%f", FullFrameTime, GameThreadTimeWithWaits, RenderThreadTimeWithWaits, TimeThreshold, GameThreadTime, RenderThreadTime)
324     Вызывает IStageDataProvider::SendMessage<FHitchDetectionMessage>(EStageMessageFlags::None, GameThreadTimeWithWaits, RenderThreadTimeWithWaits, GameThreadTime, RenderThreadTime, GPUTime, TimeThreshold, HitchedFPS)
```

<a id="sym-905155"></a>

## FFramePerformanceProvider::OnStageSettingsChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 330 · function

```
void FFramePerformanceProvider::OnStageSettingsChanged(UObject * Object,struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 330–346

```
332 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
334   Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
336   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FStageHitchDetectionSettings, bEnableHitchDetection))
338     Вызывает EnableHitchDetection(GetDefault<UStageMonitoringSettings>()->ProviderSettings.HitchDetectionSettings.bEnableHitchDetection)
340   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FStageFramePerformanceSettings, UpdateInterval))
342     Объявляет — const double UpdateInterval = GetDefault<UStageMonitoringSettings>()->ProviderSettings.FramePerformanceSettings.UpdateInterval;
343     Вызывает ProviderThread->SetUpdateFrequency(static_cast<float>(UpdateInterval))
```

<a id="sym-905156"></a>

## FFramePerformanceProvider::EnableHitchDetection

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.cpp, строка 350 · function

```
void FFramePerformanceProvider::EnableHitchDetection(bool bShouldEnable)
```

AST · строки 350–374

```
352 Ветка препроцессора — #if STATS
353   Если (bShouldEnable != bIsHitchDetectionEnabled)
355     Если (bShouldEnable)
357       Записывает в CachedHitchSettings значение GetDefault<UStageMonitoringSettings>()->ProviderSettings.HitchDetectionSettings
360       Вызывает StatsPrimaryEnableAdd()
361       Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
362       Вызывает Stats.NewFrameDelegate.AddRaw(this, &FFramePerformanceProvider::CheckHitches)
364     Иначе
366       Вызывает StatsPrimaryEnableSubtract()
367       Объявляет — FStatsThreadState& Stats = FStatsThreadState::GetLocalState();
368       Вызывает Stats.NewFrameDelegate.RemoveAll(this)
372   Записывает в bIsHitchDetectionEnabled значение bShouldEnable
```

<a id="sym-905157"></a>

## FHitchDetectionMessage::FHitchDetectionMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 23 · prototype

```
FHitchDetectionMessage::FHitchDetectionMessage()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905158"></a>

## FHitchDetectionMessage::FHitchDetectionMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 25 · function

```
FHitchDetectionMessage::FHitchDetectionMessage(float InGameThreadTimeWithWaits,float InRenderThreadTimeWithWaits,float InGameThreadTime,float InRenderThreadTime,float InGPUTime,float InTimingThreshold,float InHitchedFPS)
```

AST с фрагментами · строки 25–36

```
26 Инициализирует — : GameThreadWithWaitsMS(InGameThreadTimeWithWaits) , RenderThreadWithWaitsMS(InRenderThreadTimeWithWaits) , GameThreadMS(InGameThreadTime) , RenderThreadMS(InRenderThreadTime) , GPU_MS(InGPUTime) , TimingThreshold(InTimingThreshold) , HitchedTimeFPS(InHitchedFPS)
34 Объявляет — extern ENGINE_API float GAverageFPS;
35 Записывает в AverageFPS значение GAverageFPS
```

<a id="sym-905159"></a>

## FFramePerformanceProvider::FFramePerformanceProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 78 · prototype

```
FFramePerformanceProvider::FFramePerformanceProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905149)

<a id="sym-905160"></a>

## FFramePerformanceProvider::~FFramePerformanceProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 79 · prototype

```
FFramePerformanceProvider::~FFramePerformanceProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905150)

<a id="sym-905161"></a>

## FFramePerformanceProvider::CheckHitches

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 84 · prototype

```
void FFramePerformanceProvider::CheckHitches(int64 Frame)
```

[Разбор связанной реализации](symbols-0906.md#sym-905154)

Комментарий исходника

```
Callback by the stat module to detect if a hitch happened
```

<a id="sym-905162"></a>

## FFramePerformanceProvider::OnStageSettingsChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 88 · prototype

```
void FFramePerformanceProvider::OnStageSettingsChanged(UObject * Object,struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0906.md#sym-905155)

<a id="sym-905163"></a>

## FFramePerformanceProvider::EnableHitchDetection

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 92 · prototype

```
void FFramePerformanceProvider::EnableHitchDetection(bool bShouldEnable)
```

[Разбор связанной реализации](symbols-0906.md#sym-905156)

Комментарий исходника

```
Enables/disables hitch detection
```

<a id="sym-905164"></a>

## FFramePerformanceProvider::HandleAssetReload

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 97 · prototype

```
void FFramePerformanceProvider::HandleAssetReload(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

[Разбор связанной реализации](symbols-0906.md#sym-905151)

Комментарий исходника

```
Delegate for when package reload occurs.
```

<a id="sym-905165"></a>

## FFramePerformanceProvider::HandlePreLoadMap

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 100 · prototype

```
void FFramePerformanceProvider::HandlePreLoadMap(const FString & MapName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905152)

Комментарий исходника

```
Delegate for pre-load map
```

<a id="sym-905166"></a>

## FFramePerformanceProvider::HandlePostLoadMap

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/FramePerformanceProvider.h, строка 103 · prototype

```
void FFramePerformanceProvider::HandlePostLoadMap(UWorld *)
```

[Разбор связанной реализации](symbols-0906.md#sym-905153)

Комментарий исходника

```
Delegate for post load of map.
```

<a id="sym-905167"></a>

## FGenlockWatchdog::FGenlockWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.cpp, строка 10 · function

```
FGenlockWatchdog::FGenlockWatchdog()
```

Передаёт управление FCoreDelegates::OnEndFrame.AddRaw с аргументами this, &FGenlockWatchdog::OnEndFrame. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FGenlockWatchdog::OnEndFrame)
```

<a id="sym-905168"></a>

## FGenlockWatchdog::~FGenlockWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.cpp, строка 15 · function

```
FGenlockWatchdog::~FGenlockWatchdog()
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-905169"></a>

## FGenlockWatchdog::OnEndFrame

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.cpp, строка 20 · function

```
void FGenlockWatchdog::OnEndFrame()
```

AST · строки 20–54

```
22 Если (GEngine)
24   Объявляет — UGenlockedCustomTimeStep* Genlock = Cast<UGenlockedCustomTimeStep>(GEngine->GetCustomTimeStep());
25   Если (Genlock)
27     Объявляет — const ECustomTimeStepSynchronizationState State = Genlock->GetSynchronizationState();
28     Если (State != LastState)
30       Вызывает IStageDataProvider::SendMessage<FGenlockStateEvent>(EStageMessageFlags::Reliable, State)
31       Записывает в LastState значение State
34     Если (State == ECustomTimeStepSynchronizationState::Synchronized && Genlock->IsLastSyncDataValid())
37       Объявляет — const int32 LastSyncCounts = Genlock->GetLastSyncCountDelta();
38       Если (LastSyncCounts != Genlock->GetExpectedSyncCountDelta())
40         Вызывает IStageDataProvider::SendMessage<FGenlockHitchEvent>(EStageMessageFlags::Reliable, LastSyncCounts - Genlock->GetExpectedSyncCountDelta())
44   Иначе
47     Если (LastState == ECustomTimeStepSynchronizationState::Synchronized)
49       Записывает в LastState значение ECustomTimeStepSynchronizationState::Closed
50       Вызывает IStageDataProvider::SendMessage<FGenlockStateEvent>(EStageMessageFlags::Reliable, LastState)
```

<a id="sym-905170"></a>

## FGenlockHitchEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.cpp, строка 56 · function

```
FString FGenlockHitchEvent::ToString() const
```

AST · строки 56–59

```
58 Возвращает FString::Printf(TEXT("Missed %d sync signals"), MissedSyncSignals)
```

<a id="sym-905171"></a>

## FGenlockStateEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.cpp, строка 61 · function

```
FString FGenlockStateEvent::ToString() const
```

AST · строки 61–64

```
63 Возвращает FString::Printf(TEXT("Genlock state: %s"), *StaticEnum<ECustomTimeStepSynchronizationState>()->GetNameStringByValue((int64)NewState))
```

<a id="sym-905172"></a>

## FGenlockHitchEvent::FGenlockHitchEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 23 · prototype

```
FGenlockHitchEvent::FGenlockHitchEvent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905173"></a>

## FGenlockHitchEvent::FGenlockHitchEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 24 · function

```
FGenlockHitchEvent::FGenlockHitchEvent(int32 InMissedSyncs)
```

AST · строки 24–26

```
25 Инициализирует — : MissedSyncSignals(InMissedSyncs)
26 Пустое тело функции.
```

<a id="sym-905174"></a>

## FGenlockHitchEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 28 · prototype

```
FString FGenlockHitchEvent::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905170)

<a id="sym-905175"></a>

## FGenlockStateEvent::FGenlockStateEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 44 · prototype

```
FGenlockStateEvent::FGenlockStateEvent()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905176"></a>

## FGenlockStateEvent::FGenlockStateEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 45 · function

```
FGenlockStateEvent::FGenlockStateEvent(ECustomTimeStepSynchronizationState InState)
```

AST · строки 45–47

```
46 Инициализирует — : NewState(InState)
47 Пустое тело функции.
```

<a id="sym-905177"></a>

## FGenlockStateEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 49 · prototype

```
FString FGenlockStateEvent::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905171)

<a id="sym-905178"></a>

## FGenlockWatchdog::FGenlockWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 62 · prototype

```
FGenlockWatchdog::FGenlockWatchdog()
```

[Разбор связанной реализации](symbols-0906.md#sym-905167)

<a id="sym-905179"></a>

## FGenlockWatchdog::~FGenlockWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 63 · prototype

```
FGenlockWatchdog::~FGenlockWatchdog()
```

[Разбор связанной реализации](symbols-0906.md#sym-905168)

<a id="sym-905180"></a>

## FGenlockWatchdog::OnEndFrame

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/GenlockWatchdog.h, строка 68 · prototype

```
void FGenlockWatchdog::OnEndFrame()
```

[Разбор связанной реализации](symbols-0906.md#sym-905169)

Комментарий исходника

```
At end of frame, verify genlock signal / state and notify state monitor if something changed
```

<a id="sym-905181"></a>

## FStageDataProvider::FStageDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 21 · function

```
FStageDataProvider::FStageDataProvider()
```

AST · строки 21–25

```
22 Инициализирует — : Identifier(FGuid::NewGuid())
23 Пустое тело функции.
```

<a id="sym-905182"></a>

## FStageDataProvider::~FStageDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 27 · function

```
FStageDataProvider::~FStageDataProvider()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Stop()
```

<a id="sym-905183"></a>

## FStageDataProvider::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 32 · function

```
bool FStageDataProvider::Tick(float DeltaTime)
```

AST · строки 32–37

```
34 Вызывает RemoveTimeoutedMonitors()
36 Возвращает true
```

<a id="sym-905184"></a>

## FStageDataProvider::SendMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 39 · function

```
bool FStageDataProvider::SendMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type,EStageMessageFlags InFlags)
```

AST · строки 39–72

```
41 Если (IsMessageTypeExcluded(Type))
43   Возвращает false
46 Если (Monitors.Num() > 0)
48   Вызывает check(Payload)
51   Объявляет — FStageDataBaseMessage* MessageData = reinterpret_cast<FStageDataBaseMessage*>(FMemory::Malloc(Type->GetStructureSize()));
52   Вызывает Type->InitializeStruct(MessageData)
53   Вызывает Type->CopyScriptStruct(MessageData, Payload)
56   Записывает в MessageData->Identifier значение Identifier
59   Объявляет — TArray<FMessageAddress> Addresses;
60   Перебор — for (const FMonitorEndpoints& Monitor : Monitors)
62     Вызывает Addresses.Add(Monitor.Address)
65   Объявляет — const EMessageFlags Flags = EnumHasAnyFlags(InFlags, EStageMessageFlags::Reliable) ? EMessageFlags::Reliable : EMessageFlags::None;
66   Вызывает ProviderEndpoint->Send(MessageData, Type, Flags, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
68   Возвращает true
71 Возвращает false
```

<a id="sym-905185"></a>

## FStageDataProvider::Start

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 74 · function

```
void FStageDataProvider::Start()
```

AST · строки 74–91

```
76 Если (!bIsActive)
78   Записывает в ProviderEndpoint значение FMessageEndpoint::Builder(TEXT("StageDataProvider")) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStageProviderDiscoveryMessage>(this, &FStageDataProvider::HandleDiscoveryMessage) .Handling<FStageMonitorCloseMessage>(this, &FStageDataProvider::HandleMonitorCloseMessage)
83   Если (ProviderEndpoint.IsValid())
85     Вызывает ProviderEndpoint->Subscribe<FStageProviderDiscoveryMessage>()
86     Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FStageDataProvider::Tick), 0.0f)
88     Записывает в bIsActive значение true
```

<a id="sym-905186"></a>

## FStageDataProvider::Stop

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 93 · function

```
void FStageDataProvider::Stop()
```

AST · строки 93–116

```
95 Если (bIsActive)
98   Вызывает SendMessage<FStageProviderCloseMessage>(EStageMessageFlags::Reliable)
100   Если (TickerHandle.IsValid())
102     Вызывает FTSTicker::RemoveTicker(TickerHandle)
105   Если (ProviderEndpoint.IsValid())
107     Вызывает ProviderEndpoint->Disable()
108     Вызывает ProviderEndpoint.Reset()
111   Вызывает Monitors.Empty()
112   Вызывает InvalidMonitors.Empty()
114   Записывает в bIsActive значение false
```

<a id="sym-905187"></a>

## FStageDataProvider::HandleDiscoveryMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 118 · function

```
void FStageDataProvider::HandleDiscoveryMessage(const FStageProviderDiscoveryMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 118–157

```
120 Если (Message.StageMessageVersion != StageDataProviderUtils::SupportedStageMessageVersion)
122   Если (!InvalidMonitors.Contains(Message.Identifier))
124     Вызывает InvalidMonitors.Add(Message.Identifier)
126     Вызывает UE_LOGF(LogStageDataProvider, VeryVerbose, "Received discovery message from monitor (%ls:%d) with unsupported version '%d'. Supported version is '%d'" , *Message.Descriptor.MachineName , Message.Descriptor.ProcessId , Message.StageMessageVersion , StageDataProviderUtils::SupportedStageMessageVersion)
133   Завершает вызов без значения
136 Объявляет — const int32 Index = Monitors.IndexOfByPredicate([Message](const FMonitorEndpoints& Other) { return Other.Identifier == Message.Identifier; });
137 Если (Index == INDEX_NONE)
139   Вызывает UE_LOGF(LogStageDataProvider, Log, "New monitor linked, %d", Message.Descriptor.ProcessId)
141   Объявляет — FMonitorEndpoints NewMonitor;
142   Записывает в NewMonitor.Address значение Context->GetSender()
143   Записывает в NewMonitor.Identifier значение Message.Identifier
144   Записывает в NewMonitor.Descriptor значение Message.Descriptor
145   Записывает в NewMonitor.LastReceivedMessageTime значение FApp::GetCurrentTime()
146   Вызывает Monitors.Emplace(MoveTemp(NewMonitor))
149   Объявляет — FStageInstanceDescriptor Desc = StageMonitorUtils::GetInstanceDescriptor();
150   Вызывает SendMessage<FStageProviderDiscoveryResponseMessage>(EStageMessageFlags::None, MoveTemp(Desc))
152 Иначе
155   Записывает в Monitors[Index].LastReceivedMessageTime значение FApp::GetCurrentTime()
```

<a id="sym-905188"></a>

## FStageDataProvider::HandleDiscoveryMessage::__anon438e69180102

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 136 · function

```
FStageDataProvider::HandleDiscoveryMessage::__anon438e69180102(const FMonitorEndpoints& Other)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [Message]
136 Возвращает Other.Identifier == Message.Identifier
```

<a id="sym-905189"></a>

## FStageDataProvider::HandleMonitorCloseMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 159 · function

```
void FStageDataProvider::HandleMonitorCloseMessage(const FStageMonitorCloseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 159–167

```
161 Объявляет — const FGuid ProviderIdentifier = Message.Identifier;
162 Объявляет — const int32 Index = Monitors.IndexOfByPredicate([ProviderIdentifier](const FMonitorEndpoints& Other) { return Other.Identifier == ProviderIdentifier; });
163 Если (Index != INDEX_NONE)
165   Вызывает Monitors.RemoveAtSwap(Index)
```

<a id="sym-905190"></a>

## FStageDataProvider::HandleMonitorCloseMessage::__anon438e69180202

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 162 · function

```
FStageDataProvider::HandleMonitorCloseMessage::__anon438e69180202(const FMonitorEndpoints& Other)
```

Лямбда AST · строки 162–162

```
162 Захват лямбды — [ProviderIdentifier]
162 Возвращает Other.Identifier == ProviderIdentifier
```

<a id="sym-905191"></a>

## FStageDataProvider::RemoveTimeoutedMonitors

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 169 · function

```
void FStageDataProvider::RemoveTimeoutedMonitors()
```

AST · строки 169–180

```
171 Цикл — for (auto It = Monitors.CreateIterator(); It; ++It)
173   Объявляет — const double DeltaTime = FApp::GetCurrentTime() - It->LastReceivedMessageTime;
174   Если (DeltaTime > GetDefault<UStageMonitoringSettings>()->TimeoutInterval)
176     Вызывает UE_LOGF(LogStageDataProvider, Log, "Monitor lost, %ls|%d", *It->Descriptor.MachineName, It->Descriptor.ProcessId)
177     Вызывает It.RemoveCurrent()
```

<a id="sym-905192"></a>

## FStageDataProvider::IsMessageTypeExcluded

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.cpp, строка 182 · function

```
bool FStageDataProvider::IsMessageTypeExcluded(UScriptStruct * MessageType) const
```

AST · строки 182–202

```
184 Вызывает check(MessageType)
185 Объявляет — const FStageDataProviderSettings& ProviderSettings = GetDefault<UStageMonitoringSettings>()->ProviderSettings;
186 Если (const FGameplayTagContainer* SupportedRoles = ProviderSettings.MessageTypeRoleExclusion.Find(FStageMessageTypeWrapper(MessageType->GetFName())))
188   Если (GEngine)
190     Если (UVirtualProductionRolesSubsystem* VPRolesSubsytem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>())
192       Объявляет — const FGameplayTagContainer& CurrentRoles = VPRolesSubsytem->GetRolesContainer_Private();
193       Если (!SupportedRoles->HasAny(CurrentRoles))
195         Возвращает true
201 Возвращает false
```

<a id="sym-905193"></a>

## FStageDataProvider::FStageDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 20 · prototype

```
FStageDataProvider::FStageDataProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905181)

<a id="sym-905194"></a>

## FStageDataProvider::~FStageDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 21 · prototype

```
FStageDataProvider::~FStageDataProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905182)

<a id="sym-905195"></a>

## FStageDataProvider::Start

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 24 · prototype

```
void FStageDataProvider::Start()
```

[Разбор связанной реализации](symbols-0906.md#sym-905185)

Комментарий исходника

```
Setup everything required to be able to listen for monitors and send data
```

<a id="sym-905196"></a>

## FStageDataProvider::Stop

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 27 · prototype

```
void FStageDataProvider::Stop()
```

[Разбор связанной реализации](symbols-0906.md#sym-905186)

Комментарий исходника

```
Let monitors know we're closing and cleanup endpoint
```

<a id="sym-905197"></a>

## FStageDataProvider::SendMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 32 · prototype

```
bool FStageDataProvider::SendMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type,EStageMessageFlags InFlags)
```

[Разбор связанной реализации](symbols-0906.md#sym-905184)

Комментарий исходника

```
~Begin IStageDataProvider interface
```

<a id="sym-905198"></a>

## FStageDataProvider::HandleDiscoveryMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 38 · prototype

```
void FStageDataProvider::HandleDiscoveryMessage(const FStageProviderDiscoveryMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0906.md#sym-905187)

Комментарий исходника

```
Handles reception of a discovery message sent by monitors. Will send descriptor back if its coming from a new monitor
```

<a id="sym-905199"></a>

## FStageDataProvider::HandleMonitorCloseMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 41 · prototype

```
void FStageDataProvider::HandleMonitorCloseMessage(const FStageMonitorCloseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0906.md#sym-905189)

Комментарий исходника

```
Handles reception of a monitor closing message. Removes it from the linked monitor list
```

<a id="sym-905200"></a>

## FStageDataProvider::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 44 · prototype

```
bool FStageDataProvider::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0906.md#sym-905183)

Комментарий исходника

```
Used to verify if monitors have timedout
```

<a id="sym-905201"></a>

## FStageDataProvider::RemoveTimeoutedMonitors

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 47 · prototype

```
void FStageDataProvider::RemoveTimeoutedMonitors()
```

[Разбор связанной реализации](symbols-0906.md#sym-905191)

Комментарий исходника

```
Remove monitors for which we haven't received any message for a while
```

<a id="sym-905202"></a>

## FStageDataProvider::IsMessageTypeExcluded

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProvider.h, строка 50 · prototype

```
bool FStageDataProvider::IsMessageTypeExcluded(UScriptStruct * MessageType) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905192)

Комментарий исходника

```
Verify if this message type is excluded using project settings
```

<a id="sym-905203"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogStageDataProvider)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-905204"></a>

## FStageDataProviderModule::FStageDataProviderModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 20 · function

```
FStageDataProviderModule::FStageDataProviderModule()
```

AST · строки 20–29

```
21 Инициализирует — : DataProvider(MakeUnique<FStageDataProvider>()) , FramePerformanceProvider(MakeUnique<FFramePerformanceProvider>()) , GenlockWatchdog(MakeUnique<FGenlockWatchdog>()) , TimecodeWatchdog(MakeUnique<FTimecodeProviderWatchdog>()) #if WITH_EDITOR , TakeRecorderStateProvider(MakeUnique<FTakeRecorderStateProvider>())
28 Пустое тело функции.
```

<a id="sym-905205"></a>

## FStageDataProviderModule::StartupModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 31 · function

```
void FStageDataProviderModule::StartupModule()
```

AST · строки 31–48

```
34 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStageDataProviderModule::OnPostEngineInit)
37 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FStageDataProviderModule::OnPreExit)
39 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
40   Записывает в CommandStart значение MakeUnique<FAutoConsoleCommand>(TEXT("StageMonitor.DataProvider.Start") , TEXT("Start Stage data provider") , FConsoleCommandDelegate::CreateRaw(this, &FStageDataProviderModule::StartDataProvider))
44   Записывает в CommandStop значение MakeUnique<FAutoConsoleCommand>(TEXT("StageMonitor.DataProvider.Stop") , TEXT("Stop Stage data provider") , FConsoleCommandDelegate::CreateRaw(this, &FStageDataProviderModule::StopDataProvider))
```

<a id="sym-905206"></a>

## FStageDataProviderModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 50 · function

```
void FStageDataProviderModule::ShutdownModule()
```

AST · строки 50–55

```
52 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
53 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
54 Вызывает StopDataProvider()
```

<a id="sym-905207"></a>

## FStageDataProviderModule::OnPostEngineInit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 57 · function

```
void FStageDataProviderModule::OnPostEngineInit()
```

AST · строки 57–72

```
59 Объявляет — const UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
61 Объявляет — const UStageMonitoringSettings* Settings = GetDefault<UStageMonitoringSettings>();
62 Если (!Settings->ProviderSettings.bUseRoleFiltering || RolesSubsystem->GetRolesContainer_Private().HasAny(Settings->ProviderSettings.SupportedRoles))
64   Вызывает StartDataProvider()
66 Иначе
68   Вызывает UE_LOGF(LogStageDataProvider, Log, "Can't start StageDataProvider. Role filtering is enabled and our roles (%ls) are not accepted (%ls)" , *RolesSubsystem->GetActiveRolesString() , *Settings->ProviderSettings.SupportedRoles.ToStringSimple())
```

<a id="sym-905208"></a>

## FStageDataProviderModule::OnPreExit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 74 · function

```
void FStageDataProviderModule::OnPreExit()
```

Передаёт управление StopDataProvider без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает StopDataProvider()
```

<a id="sym-905209"></a>

## FStageDataProviderModule::StartDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 79 · function

```
void FStageDataProviderModule::StartDataProvider()
```

AST · строки 79–85

```
81 Вызывает DataProvider->Start()
84 Вызывает IModularFeatures::Get().RegisterModularFeature(IStageDataProvider::ModularFeatureName, DataProvider.Get())
```

<a id="sym-905210"></a>

## FStageDataProviderModule::StopDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 87 · function

```
void FStageDataProviderModule::StopDataProvider()
```

AST · строки 87–91

```
89 Вызывает IModularFeatures::Get().UnregisterModularFeature(IStageDataProvider::ModularFeatureName, DataProvider.Get())
90 Вызывает DataProvider->Stop()
```

<a id="sym-905211"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.cpp, строка 93 · prototype

```
IMPLEMENT_MODULE(FStageDataProviderModule,StageDataProvider)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-905212"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStageDataProvider,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-905213"></a>

## FStageDataProviderModule::FStageDataProviderModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 23 · prototype

```
FStageDataProviderModule::FStageDataProviderModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905204)

<a id="sym-905214"></a>

## FStageDataProviderModule::StartupModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 26 · prototype

```
void FStageDataProviderModule::StartupModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905205)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-905215"></a>

## FStageDataProviderModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 27 · prototype

```
void FStageDataProviderModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905206)

<a id="sym-905216"></a>

## FStageDataProviderModule::OnPostEngineInit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 33 · prototype

```
void FStageDataProviderModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0906.md#sym-905207)

Комментарий исходника

```
We rely on VPUtilities module, make sure everything is loaded before we use it
```

<a id="sym-905217"></a>

## FStageDataProviderModule::OnPreExit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 36 · prototype

```
void FStageDataProviderModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0906.md#sym-905208)

Комментарий исходника

```
WHen exiting the app, stop data providers so data providers can be closed
```

<a id="sym-905218"></a>

## FStageDataProviderModule::StartDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 39 · prototype

```
void FStageDataProviderModule::StartDataProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905209)

Комментарий исходника

```
Starts data provider
```

<a id="sym-905219"></a>

## FStageDataProviderModule::StopDataProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/StageDataProviderModule.h, строка 42 · prototype

```
void FStageDataProviderModule::StopDataProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905210)

Комментарий исходника

```
Stops data provider
```

<a id="sym-905220"></a>

## FTakeRecorderStateProvider::FTakeRecorderStateProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.cpp, строка 12 · function

```
FTakeRecorderStateProvider::FTakeRecorderStateProvider()
```

AST · строки 12–15

```
14 Вызывает UTakeRecorder::OnRecordingInitialized().AddRaw(this, &FTakeRecorderStateProvider::OnTakeRecorderInitializer)
```

<a id="sym-905221"></a>

## FTakeRecorderStateProvider::OnTakeRecorderInitializer

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.cpp, строка 17 · function

```
void FTakeRecorderStateProvider::OnTakeRecorderInitializer(UTakeRecorder * InRecorder)
```

AST · строки 17–30

```
19 Если (InRecorder)
22   Вызывает InRecorder->OnRecordingStarted().AddRaw(this, &FTakeRecorderStateProvider::OnTakeRecorderStarted)
25   Вызывает InRecorder->OnRecordingCancelled().AddRaw(this, &FTakeRecorderStateProvider::OnTakeRecorderStopped)
26   Вызывает InRecorder->OnRecordingFinished().AddRaw(this, &FTakeRecorderStateProvider::OnTakeRecorderStopped)
29 Записывает в CurrentState значение EStageCriticalStateEvent::Exit
```

<a id="sym-905222"></a>

## FTakeRecorderStateProvider::OnTakeRecorderStarted

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.cpp, строка 32 · function

```
void FTakeRecorderStateProvider::OnTakeRecorderStarted(UTakeRecorder * InRecorder)
```

AST · строки 32–40

```
34 Если (CurrentState == EStageCriticalStateEvent::Exit)
36   Записывает в TakeName значение InRecorder->GetSequence()->GetFName()
37   Записывает в CurrentState значение EStageCriticalStateEvent::Enter
38   Вызывает IStageDataProvider::SendMessage<FCriticalStateProviderMessage>(EStageMessageFlags::Reliable, CurrentState, TakeName)
```

<a id="sym-905223"></a>

## FTakeRecorderStateProvider::OnTakeRecorderStopped

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.cpp, строка 42 · function

```
void FTakeRecorderStateProvider::OnTakeRecorderStopped(UTakeRecorder * InRecorder)
```

AST · строки 42–49

```
44 Если (CurrentState == EStageCriticalStateEvent::Enter)
46   Записывает в CurrentState значение EStageCriticalStateEvent::Exit
47   Вызывает IStageDataProvider::SendMessage<FCriticalStateProviderMessage>(EStageMessageFlags::Reliable, CurrentState, TakeName)
```

<a id="sym-905224"></a>

## FTakeRecorderStateProvider::FTakeRecorderStateProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.h, строка 18 · prototype

```
FTakeRecorderStateProvider::FTakeRecorderStateProvider()
```

[Разбор связанной реализации](symbols-0906.md#sym-905220)

<a id="sym-905225"></a>

## FTakeRecorderStateProvider::OnTakeRecorderInitializer

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.h, строка 22 · prototype

```
void FTakeRecorderStateProvider::OnTakeRecorderInitializer(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905221)

Комментарий исходника

```
When a take recorder is initialized, hooks us to different delegates to know its state
```

<a id="sym-905226"></a>

## FTakeRecorderStateProvider::OnTakeRecorderStarted

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.h, строка 25 · prototype

```
void FTakeRecorderStateProvider::OnTakeRecorderStarted(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905222)

Комментарий исходника

```
Sends out active state based on take recorder
```

<a id="sym-905227"></a>

## FTakeRecorderStateProvider::OnTakeRecorderStopped

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TakeRecorderStateProvider.h, строка 28 · prototype

```
void FTakeRecorderStateProvider::OnTakeRecorderStopped(UTakeRecorder * InRecorder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905223)

Комментарий исходника

```
Sends out inactive state based on take recorder
```

<a id="sym-905228"></a>

## FTimecodeProviderWatchdog::FTimecodeProviderWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 10 · function

```
FTimecodeProviderWatchdog::FTimecodeProviderWatchdog()
```

AST · строки 10–14

```
12 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FTimecodeProviderWatchdog::OnPostEngineInit)
13 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FTimecodeProviderWatchdog::OnEndFrame)
```

<a id="sym-905229"></a>

## FTimecodeProviderWatchdog::~FTimecodeProviderWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 16 · function

```
FTimecodeProviderWatchdog::~FTimecodeProviderWatchdog()
```

AST · строки 16–26

```
18 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
20 Если (GEngine)
22   Вызывает GEngine->OnTimecodeProviderChanged().RemoveAll(this)
25 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
```

<a id="sym-905230"></a>

## FTimecodeProviderWatchdog::OnEndFrame

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 28 · function

```
void FTimecodeProviderWatchdog::OnEndFrame()
```

Передаёт управление UpdateProviderState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает UpdateProviderState()
```

<a id="sym-905231"></a>

## FTimecodeProviderWatchdog::OnPostEngineInit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 33 · function

```
void FTimecodeProviderWatchdog::OnPostEngineInit()
```

AST · строки 33–42

```
35 Если (GEngine)
37   Вызывает GEngine->OnTimecodeProviderChanged().AddRaw(this, &FTimecodeProviderWatchdog::OnTimecodeProviderChanged)
39   Вызывает CacheProviderInfo()
40   Вызывает UpdateProviderState()
```

<a id="sym-905232"></a>

## FTimecodeProviderWatchdog::OnTimecodeProviderChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 44 · function

```
void FTimecodeProviderWatchdog::OnTimecodeProviderChanged()
```

AST · строки 44–54

```
47 Если (LastState.IsSet())
49   Вызывает IStageDataProvider::SendMessage<FTimecodeProviderStateEvent>(EStageMessageFlags::Reliable, ProviderName, ProviderType, FrameRate, ETimecodeProviderSynchronizationState::Closed)
52 Вызывает CacheProviderInfo()
53 Вызывает UpdateProviderState()
```

<a id="sym-905233"></a>

## FTimecodeProviderWatchdog::CacheProviderInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 56 · function

```
void FTimecodeProviderWatchdog::CacheProviderInfo()
```

AST · строки 56–66

```
58 Объявляет — UTimecodeProvider* Provider = GEngine->GetTimecodeProvider();
59 Если (Provider)
61   Записывает в ProviderName значение Provider->GetName()
62   Записывает в ProviderType значение Provider->GetClass()->GetName()
65 Вызывает LastState.Reset()
```

<a id="sym-905234"></a>

## FTimecodeProviderWatchdog::UpdateProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 68 · function

```
void FTimecodeProviderWatchdog::UpdateProviderState()
```

AST · строки 68–84

```
70 Если (GEngine)
72   Объявляет — UTimecodeProvider* Provider = GEngine->GetTimecodeProvider();
73   Если (Provider)
75     Записывает в FrameRate значение Provider->GetFrameRate()
76     Объявляет — const ETimecodeProviderSynchronizationState State = Provider->GetSynchronizationState();
77     Если (!LastState.IsSet() || State != LastState.GetValue())
79       Вызывает IStageDataProvider::SendMessage<FTimecodeProviderStateEvent>(EStageMessageFlags::Reliable, ProviderName, ProviderType, FrameRate, State)
80       Записывает в LastState значение State
```

<a id="sym-905235"></a>

## FTimecodeProviderStateEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.cpp, строка 86 · function

```
FString FTimecodeProviderStateEvent::ToString() const
```

AST · строки 86–89

```
88 Возвращает FString::Printf(TEXT("%s (%s) state is now: %s"), *ProviderName, *ProviderType, *StaticEnum<ETimecodeProviderSynchronizationState>()->GetNameStringByValue((int64)NewState))
```

<a id="sym-905236"></a>

## FTimecodeProviderStateEvent::FTimecodeProviderStateEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 21 · prototype

```
FTimecodeProviderStateEvent::FTimecodeProviderStateEvent()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905237"></a>

## FTimecodeProviderStateEvent::FTimecodeProviderStateEvent

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 22 · function

```
FTimecodeProviderStateEvent::FTimecodeProviderStateEvent(FString InProviderName,FString InProviderType,FFrameRate InFrameRate,ETimecodeProviderSynchronizationState InState)
```

AST · строки 22–27

```
23 Инициализирует — : ProviderName(MoveTemp(InProviderName)) , ProviderType(MoveTemp(InProviderType)) , FrameRate(MoveTemp(InFrameRate)) , NewState(InState)
27 Пустое тело функции.
```

<a id="sym-905238"></a>

## FTimecodeProviderStateEvent::ToString

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 29 · prototype

```
FString FTimecodeProviderStateEvent::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905235)

<a id="sym-905239"></a>

## FTimecodeProviderWatchdog::FTimecodeProviderWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 55 · prototype

```
FTimecodeProviderWatchdog::FTimecodeProviderWatchdog()
```

[Разбор связанной реализации](symbols-0906.md#sym-905228)

<a id="sym-905240"></a>

## FTimecodeProviderWatchdog::~FTimecodeProviderWatchdog

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 56 · prototype

```
FTimecodeProviderWatchdog::~FTimecodeProviderWatchdog()
```

[Разбор связанной реализации](symbols-0906.md#sym-905229)

<a id="sym-905241"></a>

## FTimecodeProviderWatchdog::OnEndFrame

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 61 · prototype

```
void FTimecodeProviderWatchdog::OnEndFrame()
```

[Разбор связанной реализации](symbols-0906.md#sym-905230)

Комментарий исходника

```
At end of frame, verify timecode state and notify stage monitor if something changed
```

<a id="sym-905242"></a>

## FTimecodeProviderWatchdog::OnPostEngineInit

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 64 · prototype

```
void FTimecodeProviderWatchdog::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0906.md#sym-905231)

Комментарий исходника

```
Delegate post engine to have access to GEngine and get current TimecodeProvider
```

<a id="sym-905243"></a>

## FTimecodeProviderWatchdog::OnTimecodeProviderChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 67 · prototype

```
void FTimecodeProviderWatchdog::OnTimecodeProviderChanged()
```

[Разбор связанной реализации](symbols-0906.md#sym-905232)

Комментарий исходника

```
Detect when a provider has changed to send a closed notification for the previous one
```

<a id="sym-905244"></a>

## FTimecodeProviderWatchdog::CacheProviderInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 70 · prototype

```
void FTimecodeProviderWatchdog::CacheProviderInfo()
```

[Разбор связанной реализации](symbols-0906.md#sym-905233)

Комментарий исходника

```
Cache info about the current provider if there is one
```

<a id="sym-905245"></a>

## FTimecodeProviderWatchdog::UpdateProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Private/TimecodeProviderWatchdog.h, строка 73 · prototype

```
void FTimecodeProviderWatchdog::UpdateProviderState()
```

[Разбор связанной реализации](symbols-0906.md#sym-905234)

Комментарий исходника

```
Update internal TimecodeProvider state and trigger event if it has changed or first time checked
```

<a id="sym-905246"></a>

## IStageDataProviderModule::~IStageDataProviderModule

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Public/IStageDataProviderModule.h, строка 19 · prototype

```
IStageDataProviderModule::~IStageDataProviderModule()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905247"></a>

## IStageDataProviderModule::Get

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Public/IStageDataProviderModule.h, строка 27 · function

```
IStageDataProviderModule & IStageDataProviderModule::Get()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::LoadModuleChecked<IStageDataProviderModule>(ModuleName)
```

<a id="sym-905248"></a>

## IStageDataProviderModule::IsAvailable

Plugins/VirtualProduction/StageMonitoring/Source/StageDataProvider/Public/IStageDataProviderModule.h, строка 37 · function

```
bool IStageDataProviderModule::IsAvailable()
```

AST · строки 37–40

```
39 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-905249"></a>

## FStageCriticalEventHandler::IsTimingPartOfCriticalRange

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 6 · function

```
bool FStageCriticalEventHandler::IsTimingPartOfCriticalRange(double TimeInSeconds) const
```

AST · строки 6–25

```
8 Если (IsCriticalStateActive())
10   Если (CurrentState->Range.Contains(TimeInSeconds))
12     Возвращает true
16 Перебор — for (const FCriticalStateEntry& Entry : CriticalStateHistory)
18   Если (Entry.Range.Contains(TimeInSeconds))
20     Возвращает true
24 Возвращает false
```

<a id="sym-905250"></a>

## FStageCriticalEventHandler::HandleCriticalEventMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 27 · function

```
void FStageCriticalEventHandler::HandleCriticalEventMessage(const FCriticalStateProviderMessage * Message)
```

AST · строки 27–67

```
29 Объявляет — const FGuid& Identifier = Message->Identifier;
30 Если (Message->State == EStageCriticalStateEvent::Enter)
32   Если (!IsCriticalStateActive())
34     Объявляет — FCriticalStateEntry NewEntry;
35     Записывает в NewEntry.Range значение TRange<double>::AtLeast(Message->FrameTime.AsSeconds())
36     Вызывает CurrentState.Emplace(MoveTemp(NewEntry))
40   Вызывает CurrentState->Sources.AddUnique(Message->SourceName)
43   Вызывает ActiveEvents.FindOrAdd(Identifier).AddUnique(Message->SourceName)
45 Иначе
47   Если (ActiveEvents.Contains(Identifier))
49     Вызывает ActiveEvents[Identifier].RemoveSingleSwap(Message->SourceName, EAllowShrinking::No)
52     Если (ActiveEvents[Identifier].Num() <= 0)
54       Вызывает ActiveEvents.Remove(Identifier)
58   Если (IsCriticalStateActive())
61     Если (ActiveEvents.Num() <= 0)
63       Вызывает CloseCriticalState(Message->FrameTime.AsSeconds())
```

<a id="sym-905251"></a>

## FStageCriticalEventHandler::RemoveProviderEntries

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 69 · function

```
void FStageCriticalEventHandler::RemoveProviderEntries(double CurrentTime,const FGuid & Identifier)
```

AST · строки 69–81

```
71 Вызывает ActiveEvents.Remove(Identifier)
73 Если (IsCriticalStateActive())
76   Если (ActiveEvents.Num() <= 0)
78     Вызывает CloseCriticalState(CurrentTime)
```

<a id="sym-905252"></a>

## FStageCriticalEventHandler::GetCurrentCriticalStateSource

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 83 · function

```
FName FStageCriticalEventHandler::GetCurrentCriticalStateSource() const
```

AST · строки 83–93

```
85 Если (IsCriticalStateActive())
88   Объявляет — const TArray<FName>& Sources = ActiveEvents.CreateConstIterator().Value();
89   Возвращает Sources[0]
92 Возвращает NAME_None
```

<a id="sym-905253"></a>

## FStageCriticalEventHandler::GetCriticalStateHistorySources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 95 · function

```
TArray<FName> FStageCriticalEventHandler::GetCriticalStateHistorySources() const
```

AST · строки 95–115

```
97 Объявляет — TArray<FName> Sources;
98 Перебор — for (const FCriticalStateEntry& Entry : CriticalStateHistory)
100   Перебор — for (const FName& Source : Entry.Sources)
102     Вызывает Sources.AddUnique(Source)
106 Если (IsCriticalStateActive())
108   Перебор — for (const FName& Source : CurrentState->Sources)
110     Вызывает Sources.AddUnique(Source)
114 Возвращает Sources
```

<a id="sym-905254"></a>

## FStageCriticalEventHandler::GetCriticalStateSources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 117 · function

```
TArray<FName> FStageCriticalEventHandler::GetCriticalStateSources(double TimeInSeconds) const
```

AST · строки 117–144

```
119 Объявляет — TArray<FName> Sources;
121 Если (IsCriticalStateActive())
123   Если (CurrentState->Range.Contains(TimeInSeconds))
125     Перебор — for (const FName& Entry : CurrentState->Sources)
127       Вызывает Sources.AddUnique(Entry)
132 Перебор — for (const FCriticalStateEntry& Entry : CriticalStateHistory)
134   Если (Entry.Range.Contains(TimeInSeconds))
136     Перебор — for (const FName& Source : Entry.Sources)
138       Вызывает Sources.AddUnique(Source)
143 Возвращает Sources
```

<a id="sym-905255"></a>

## FStageCriticalEventHandler::CloseCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.cpp, строка 146 · function

```
void FStageCriticalEventHandler::CloseCriticalState(double CurrentSeconds)
```

AST · строки 146–163

```
148 Если (IsCriticalStateActive())
151   Если (ActiveEvents.Num() <= 0)
154     Вызывает CurrentState->Range.SetUpperBound(CurrentSeconds)
157     Вызывает CriticalStateHistory.Emplace(MoveTemp(CurrentState.GetValue()))
160     Вызывает CurrentState.Reset()
```

<a id="sym-905256"></a>

## FStageCriticalEventHandler::IsCriticalStateActive

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 34 · function

```
bool FStageCriticalEventHandler::IsCriticalStateActive() const
```

Возвращает результат CurrentState.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает CurrentState.IsSet()
```

<a id="sym-905257"></a>

## FStageCriticalEventHandler::IsTimingPartOfCriticalRange

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 37 · prototype

```
bool FStageCriticalEventHandler::IsTimingPartOfCriticalRange(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905249)

Комментарий исходника

```
Verify if a time is part of any critical state range we've encountered, including the active one
```

<a id="sym-905258"></a>

## FStageCriticalEventHandler::HandleCriticalEventMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 40 · prototype

```
void FStageCriticalEventHandler::HandleCriticalEventMessage(const FCriticalStateProviderMessage * Message)
```

[Разбор связанной реализации](symbols-0906.md#sym-905250)

Комментарий исходника

```
Process new critical event message and update current state accordingly
```

<a id="sym-905259"></a>

## FStageCriticalEventHandler::RemoveProviderEntries

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 43 · prototype

```
void FStageCriticalEventHandler::RemoveProviderEntries(double CurrentTime,const FGuid & Identifier)
```

[Разбор связанной реализации](symbols-0906.md#sym-905251)

Комментарий исходника

```
Used to clean up the event handler in case a provider is closed, while critical events associated to it are opened
```

<a id="sym-905260"></a>

## FStageCriticalEventHandler::GetCurrentCriticalStateSource

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 46 · prototype

```
FName FStageCriticalEventHandler::GetCurrentCriticalStateSource() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905252)

Комментарий исходника

```
Returns the source name of the current critical state
```

<a id="sym-905261"></a>

## FStageCriticalEventHandler::GetCriticalStateHistorySources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 49 · prototype

```
TArray<FName> FStageCriticalEventHandler::GetCriticalStateHistorySources() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905253)

Комментарий исходника

```
Returns the sources that triggered a critical state at some point
```

<a id="sym-905262"></a>

## FStageCriticalEventHandler::GetCriticalStateSources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 52 · prototype

```
TArray<FName> FStageCriticalEventHandler::GetCriticalStateSources(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905254)

Комментарий исходника

```
Returns the sources of the critical state that provided time is in. Empty is not critical state found
```

<a id="sym-905263"></a>

## FStageCriticalEventHandler::CloseCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageCriticalEventHandler.h, строка 56 · prototype

```
void FStageCriticalEventHandler::CloseCriticalState(double CurrentSeconds)
```

[Разбор связанной реализации](symbols-0906.md#sym-905255)

Комментарий исходника

```
Close critical state at specified timestamp if only one layer is active
```

<a id="sym-905264"></a>

## FStageMonitor::~FStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 21 · function

```
FStageMonitor::~FStageMonitor()
```

AST · строки 21–25

```
23 Вызывает Stop()
24 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
```

<a id="sym-905265"></a>

## FStageMonitor::Initialize

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 27 · function

```
void FStageMonitor::Initialize()
```

AST · строки 27–37

```
29 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FStageMonitor::OnPreExit)
31 Записывает в Session значение IStageMonitorModule::Get().GetStageMonitorSessionManager().CreateSession()
33 Записывает в bIsActive значение false
34 Записывает в Identifier значение FGuid::NewGuid()
36 Записывает в CachedDiscoveryMessage.Descriptor значение StageMonitorUtils::GetInstanceDescriptor()
```

<a id="sym-905266"></a>

## FStageMonitor::Start

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 39 · function

```
void FStageMonitor::Start()
```

AST · строки 39–59

```
41 Если (bIsActive == false)
43   Объявляет — const FString MessageEndpointName = TEXT("StageDataMonitor");
44   Записывает в MonitorEndpoint значение FMessageEndpoint::Builder(*MessageEndpointName) .ReceivingOnThread(ENamedThreads::Type::GameThread) .Handling<FStageProviderDiscoveryResponseMessage>(this, &FStageMonitor::HandleProviderDiscoveryResponse) .Handling<FStageProviderCloseMessage>(this, &FStageMonitor::HandleProviderCloseMessage) .WithCatchall(this, &FStageMonitor::HandleStageData)
50   Если (MonitorEndpoint.IsValid())
52     Вызывает MonitorEndpoint->Subscribe<FStageProviderDiscoveryResponseMessage>()
55   Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FStageMonitor::Tick), 0.0f)
57   Записывает в bIsActive значение true
```

<a id="sym-905267"></a>

## FStageMonitor::Stop

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 61 · function

```
void FStageMonitor::Stop()
```

AST · строки 61–82

```
63 Записывает в bIsActive значение false
65 Если (TickerHandle.IsValid())
67   Вызывает FTSTicker::RemoveTicker(TickerHandle)
68   Вызывает TickerHandle.Reset()
72 Если (MonitorEndpoint.IsValid())
74   Вызывает SendMessage<FStageMonitorCloseMessage>(EStageMessageFlags::Reliable)
77   Вызывает MonitorEndpoint->Disable()
78   Вызывает MonitorEndpoint.Reset()
81 Вызывает InvalidDataProviders.Empty()
```

<a id="sym-905268"></a>

## FStageMonitor::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 84 · function

```
bool FStageMonitor::Tick(float DeltaTime)
```

AST · строки 84–90

```
86 Вызывает UpdateProviderState()
87 Вызывает SendDiscoveryMessage()
89 Возвращает true
```

<a id="sym-905269"></a>

## FStageMonitor::UpdateProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 92 · function

```
void FStageMonitor::UpdateProviderState()
```

AST · строки 92–118

```
94 Объявляет — const TConstArrayView<FStageSessionProviderEntry> Providers = Session->GetProviders();
95 Перебор — for (const FStageSessionProviderEntry& Provider : Providers)
97   Если (Provider.State == EStageDataProviderState::Active)
99     Если (FApp::GetCurrentTime() - Provider.LastReceivedMessageTime > GetDefault<UStageMonitoringSettings>()->TimeoutInterval)
101       Вызывает UE_LOGF(LogStageMonitor, VeryVerbose, "Provider lost, %ls", *Provider.Descriptor.FriendlyName.ToString())
102       Вызывает Session->SetProviderState(Provider.Identifier, EStageDataProviderState::Inactive)
105   Иначе
105     Если (Provider.State == EStageDataProviderState::Inactive)
107       Если (FApp::GetCurrentTime() - Provider.LastReceivedMessageTime <= GetDefault<UStageMonitoringSettings>()->TimeoutInterval)
109         Вызывает UE_LOGF(LogStageMonitor, VeryVerbose, "Provider back alive, %ls", *Provider.Descriptor.FriendlyName.ToString())
110         Вызывает Session->SetProviderState(Provider.Identifier, EStageDataProviderState::Active)
113     Иначе
113       Если (Provider.State == EStageDataProviderState::Closed)
115         Вызывает UE_LOGF(LogStageMonitor, Log, "Provider is closed, %ls", *Provider.Descriptor.FriendlyName.ToString())
```

<a id="sym-905270"></a>

## FStageMonitor::SendDiscoveryMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 120 · function

```
void FStageMonitor::SendDiscoveryMessage()
```

AST · строки 120–129

```
122 Если (FApp::GetCurrentTime() - LastSentDiscoveryMessage > GetDefault<UStageMonitoringSettings>()->MonitorSettings.DiscoveryMessageInterval)
125   Вызывает PublishMessage<FStageProviderDiscoveryMessage>(CachedDiscoveryMessage)
127   Записывает в LastSentDiscoveryMessage значение FApp::GetCurrentTime()
```

<a id="sym-905271"></a>

## FStageMonitor::OnPreExit

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 131 · function

```
void FStageMonitor::OnPreExit()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–135

```
134 Вызывает Stop()
```

<a id="sym-905272"></a>

## FStageMonitor::SendMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 137 · function

```
bool FStageMonitor::SendMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type,EStageMessageFlags InFlags)
```

AST · строки 137–156

```
139 Объявляет — TArray<FMessageAddress> Addresses = Session->GetProvidersAddress();
140 Если (Addresses.Num() > 0)
143   Объявляет — FStageDataBaseMessage* MessageData = reinterpret_cast<FStageDataBaseMessage*>(FMemory::Malloc(Type->GetStructureSize()));
144   Вызывает Type->InitializeStruct(MessageData)
145   Вызывает Type->CopyScriptStruct(MessageData, Payload)
148   Записывает в MessageData->Identifier значение Identifier
150   Объявляет — const EMessageFlags Flags = EnumHasAnyFlags(InFlags, EStageMessageFlags::Reliable) ? EMessageFlags::Reliable : EMessageFlags::None;
151   Вызывает MonitorEndpoint->Send(MessageData, Type, Flags, nullptr, Addresses, FTimespan::Zero(), FDateTime::MaxValue())
152   Возвращает true
155 Возвращает false
```

<a id="sym-905273"></a>

## FStageMonitor::PublishMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 158 · function

```
void FStageMonitor::PublishMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type)
```

AST · строки 158–169

```
161 Объявляет — FStageDataBaseMessage* MessageData = reinterpret_cast<FStageDataBaseMessage*>(FMemory::Malloc(Type->GetStructureSize()));
162 Вызывает Type->InitializeStruct(MessageData)
163 Вызывает Type->CopyScriptStruct(MessageData, Payload)
166 Записывает в MessageData->Identifier значение Identifier
168 Вызывает MonitorEndpoint->Publish(MessageData, Type, EMessageScope::Network, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-905274"></a>

## FStageMonitor::HandleProviderDiscoveryResponse

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 171 · function

```
void FStageMonitor::HandleProviderDiscoveryResponse(const FStageProviderDiscoveryResponseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 171–209

```
174 Если (Message.StageMessageVersion != StageMonitorUtils::SupportedStageMessageVersion)
177   Если (!InvalidDataProviders.Contains(Message.Identifier))
179     Вызывает InvalidDataProviders.Add(Message.Identifier)
181     Вызывает UE_LOGF(LogStageMonitor, Warning, "Received discovery response from Provider (%ls:%d) with unsupported version '%d'. Supported version is '%d'" , *Message.Descriptor.MachineName , Message.Descriptor.ProcessId , Message.StageMessageVersion , StageMonitorUtils::SupportedStageMessageVersion)
188   Завершает вызов без значения
193 Объявляет — const UStageMonitoringSettings* Settings = GetDefault<UStageMonitoringSettings>();
194 Если (!Settings->bUseSessionId || Settings->GetStageSessionId() == Message.Descriptor.SessionId)
196   Вызывает Session->HandleDiscoveredProvider(Message.Identifier, Message.Descriptor, Context->GetSender())
198 Иначе
198   Если (!InvalidDataProviders.Contains(Message.Identifier))
201     Вызывает InvalidDataProviders.Add(Message.Identifier)
203     Вызывает UE_LOGF(LogStageMonitor, Warning, "Received discovery response from Provider (%ls:%d) with SessionId '%d' but expected '%d'" , *Message.Descriptor.MachineName , Message.Descriptor.ProcessId , Message.Descriptor.SessionId , Settings->GetStageSessionId())
```

<a id="sym-905275"></a>

## FStageMonitor::HandleProviderCloseMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 211 · function

```
void FStageMonitor::HandleProviderCloseMessage(const FStageProviderCloseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 211–220

```
213 Объявляет — const FGuid ProviderIdentifier = Message.Identifier;
214 Объявляет — const TConstArrayView<FStageSessionProviderEntry> Providers = Session->GetProviders();
215 Объявляет — const FStageSessionProviderEntry* Provider = Providers.FindByPredicate([ProviderIdentifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == ProviderIdentifier; });
216 Если (Provider)
218   Вызывает Session->SetProviderState(ProviderIdentifier, EStageDataProviderState::Closed)
```

<a id="sym-905276"></a>

## FStageMonitor::HandleProviderCloseMessage::__anonf12c237e0102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 215 · function

```
FStageMonitor::HandleProviderCloseMessage::__anonf12c237e0102(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [ProviderIdentifier]
215 Возвращает Other.Identifier == ProviderIdentifier
```

<a id="sym-905277"></a>

## FStageMonitor::HandleStageData

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.cpp, строка 222 · function

```
void FStageMonitor::HandleStageData(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 222–247

```
225 Если (!Context->IsValid())
227   Завершает вызов без значения
230 Объявляет — UScriptStruct* MessageTypeInfo = Context->GetMessageTypeInfo().Get();
231 Если (MessageTypeInfo == nullptr)
233   Завершает вызов без значения
236 Объявляет — const bool bIsProviderMessage = MessageTypeInfo->IsChildOf(FStageProviderMessage::StaticStruct());
237 Если (!bIsProviderMessage)
239   Завершает вызов без значения
242 Объявляет — const FStageProviderMessage* Message = reinterpret_cast<const FStageProviderMessage*>(Context->GetMessage());
243 Вызывает check(Message)
246 Вызывает Session->AddProviderMessage(MessageTypeInfo, Message)
```

<a id="sym-905278"></a>

## FStageMonitor::FStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 25 · prototype

```
FStageMonitor::FStageMonitor()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905279"></a>

## FStageMonitor::FStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 26 · prototype

```
FStageMonitor::FStageMonitor(const FStageMonitor &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-905280"></a>

## FStageMonitor::operator =

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 27 · prototype

```
FStageMonitor & FStageMonitor::operator =(const FStageMonitor &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-905281"></a>

## FStageMonitor::FStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 28 · prototype

```
FStageMonitor::FStageMonitor(FStageMonitor &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905282"></a>

## FStageMonitor::operator =

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 29 · prototype

```
FStageMonitor & FStageMonitor::operator =(FStageMonitor &&)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-905283"></a>

## FStageMonitor::~FStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 30 · prototype

```
FStageMonitor::~FStageMonitor()
```

[Разбор связанной реализации](symbols-0906.md#sym-905264)

<a id="sym-905284"></a>

## FStageMonitor::IsActive

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 33 · function

```
bool FStageMonitor::IsActive() const
```

AST · строки 33–33

```
33 Возвращает bIsActive
```

<a id="sym-905285"></a>

## FStageMonitor::Initialize

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 37 · prototype

```
void FStageMonitor::Initialize()
```

[Разбор связанной реализации](symbols-0906.md#sym-905265)

<a id="sym-905286"></a>

## FStageMonitor::Start

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 38 · prototype

```
void FStageMonitor::Start()
```

[Разбор связанной реализации](symbols-0906.md#sym-905266)

<a id="sym-905287"></a>

## FStageMonitor::Stop

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 39 · prototype

```
void FStageMonitor::Stop()
```

[Разбор связанной реализации](symbols-0906.md#sym-905267)

<a id="sym-905288"></a>

## FStageMonitor::SendMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 44 · prototype

```
bool FStageMonitor::SendMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type,EStageMessageFlags InFlags)
```

[Разбор связанной реализации](symbols-0906.md#sym-905272)

Комментарий исходника

```
Sends a message using messagebus to connected providers
```

<a id="sym-905289"></a>

## FStageMonitor::PublishMessageInternal

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 47 · prototype

```
void FStageMonitor::PublishMessageInternal(FStageDataBaseMessage * Payload,UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-0906.md#sym-905273)

Комментарий исходника

```
Broadcast a message on messagebus
```

<a id="sym-905290"></a>

## FStageMonitor::HandleStageData

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 50 · prototype

```
void FStageMonitor::HandleStageData(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0906.md#sym-905277)

Комментарий исходника

```
Catchall messages of messagebus to handle DataProvider messages
```

<a id="sym-905291"></a>

## FStageMonitor::HandleProviderDiscoveryResponse

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 53 · prototype

```
void FStageMonitor::HandleProviderDiscoveryResponse(const FStageProviderDiscoveryResponseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0906.md#sym-905274)

Комментарий исходника

```
Handles discovery response coming from a data provider
```

<a id="sym-905292"></a>

## FStageMonitor::HandleProviderCloseMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 56 · prototype

```
void FStageMonitor::HandleProviderCloseMessage(const FStageProviderCloseMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0906.md#sym-905275)

Комментарий исходника

```
Handles Close message from a provider shutting down
```

<a id="sym-905293"></a>

## FStageMonitor::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 59 · prototype

```
bool FStageMonitor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0906.md#sym-905268)

<a id="sym-905294"></a>

## FStageMonitor::UpdateProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 62 · prototype

```
void FStageMonitor::UpdateProviderState()
```

[Разбор связанной реализации](symbols-0906.md#sym-905269)

Комментарий исходника

```
Updates each provider's state based on last communication timestamp
```

<a id="sym-905295"></a>

## FStageMonitor::SendDiscoveryMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 65 · prototype

```
void FStageMonitor::SendDiscoveryMessage()
```

[Разбор связанной реализации](symbols-0906.md#sym-905270)

Комментарий исходника

```
Broadcasts a discovery message to find new providers and also keep communication active with all providers
```

<a id="sym-905296"></a>

## FStageMonitor::OnPreExit

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 68 · prototype

```
void FStageMonitor::OnPreExit()
```

[Разбор связанной реализации](symbols-0906.md#sym-905271)

Комментарий исходника

```
Shutdowns monitor before everything has exited. Let know providers that we're out
```

<a id="sym-905297"></a>

## FStageMonitor::SendMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 72 · function

```
bool FStageMonitor::SendMessage(EStageMessageFlags Flags,Args &&...args)
```

AST · строки 72–80

```
74 Ветка препроцессора — #if ENABLE_STAGEMONITOR_LOGGING
75   Операция — static_assert(TIsDerivedFrom<MessageType, FStageMonitorBaseMessage>::IsDerived, "MessageType must be a FStageMonitorBaseMessage derived UStruct.");
76   Объявляет — MessageType TempObj(Forward<Args>(args)...);
77   Возвращает SendMessageInternal(&TempObj, MessageType::StaticStruct(), Flags)
79 Возвращает false
```

<a id="sym-905298"></a>

## FStageMonitor::PublishMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitor.h, строка 84 · function

```
void FStageMonitor::PublishMessage(Args &&...args)
```

AST · строки 84–91

```
86 Ветка препроцессора — #if ENABLE_STAGEMONITOR_LOGGING
87   Операция — static_assert(TIsDerivedFrom<MessageType, FStageMonitorBaseMessage>::IsDerived, "MessageType must be a FStageMonitorBaseMessage derived UStruct.");
88   Объявляет — MessageType TempObj(Forward<Args>(args)...);
89   Вызывает PublishMessageInternal(&TempObj, MessageType::StaticStruct())
```

<a id="sym-905299"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 14 · function

```
DEFINE_LOG_CATEGORY(LogStageMonitor)
```

Границы Ctags · строки 14–30

```
19 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FStageMonitorModule::OnEngineLoopInitComplete)
21 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
22   Записывает в CommandStart значение MakeUnique<FAutoConsoleCommand>(TEXT("StageMonitor.Monitor.Start") , TEXT("Start Stage monitoring") , FConsoleCommandDelegate::CreateRaw(this, &FStageMonitorModule::EnableMonitor, true))
26   Записывает в CommandStop значение MakeUnique<FAutoConsoleCommand>(TEXT("StageMonitor.Monitor.Stop") , TEXT("Stop Stage monitoring") , FConsoleCommandDelegate::CreateRaw(this, &FStageMonitorModule::EnableMonitor, false))
```

<a id="sym-905300"></a>

## FStageMonitorModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 32 · function

```
void FStageMonitorModule::ShutdownModule()
```

AST · строки 32–36

```
34 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
35 Вызывает StageMonitor.Reset()
```

<a id="sym-905301"></a>

## FStageMonitorModule::OnEngineLoopInitComplete

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 38 · function

```
void FStageMonitorModule::OnEngineLoopInitComplete()
```

AST с фрагментами · строки 38–60

```
40 Записывает в SessionManager значение MakeUnique<FStageMonitorSessionManager>()
41 Записывает в StageMonitor значение MakeUnique<FStageMonitor>()
42 Вызывает StageMonitor->Initialize()
44 Объявляет — const UVirtualProductionRolesSubsystem* RolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
46 Объявляет — const UStageMonitoringSettings* Settings = GetDefault<UStageMonitoringSettings>();
47 Если (Settings->MonitorSettings.ShouldAutoStartOnLaunch())
49   Если (!Settings->MonitorSettings.bUseRoleFiltering || RolesSubsystem->GetRolesContainer_Private().HasAny(Settings->MonitorSettings.SupportedRoles))
51     Вызывает EnableMonitor(true)
53   Иначе
55     Вызывает UE_LOGF(LogStageMonitor, Log, "Can't autostart StageMonitor. Role filtering is enabled and our roles (%ls) are filtered out (%ls)" , *RolesSubsystem->GetActiveRolesString() , *Settings->MonitorSettings.SupportedRoles.ToStringSimple())
```

<a id="sym-905302"></a>

## FStageMonitorModule::GetStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 62 · function

```
IStageMonitor & FStageMonitorModule::GetStageMonitor()
```

Границы Ctags · строки 62–65

```
64 Возвращает *StageMonitor
```

<a id="sym-905303"></a>

## FStageMonitorModule::GetStageMonitorSessionManager

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 67 · function

```
IStageMonitorSessionManager & FStageMonitorModule::GetStageMonitorSessionManager()
```

Границы Ctags · строки 67–70

```
69 Возвращает *SessionManager
```

<a id="sym-905304"></a>

## FStageMonitorModule::EnableMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.cpp, строка 72 · function

```
void FStageMonitorModule::EnableMonitor(bool bEnable)
```

AST · строки 72–82

```
74 Если (bEnable)
76   Вызывает StageMonitor->Start()
78 Иначе
80   Вызывает StageMonitor->Stop()
```

<a id="sym-905305"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStageMonitor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-905306"></a>

## FStageMonitorModule::~FStageMonitorModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 18 · prototype

```
FStageMonitorModule::~FStageMonitorModule()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905307"></a>

## FStageMonitorModule::StartupModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 21 · prototype

```
void FStageMonitorModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-905308"></a>

## FStageMonitorModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 22 · prototype

```
void FStageMonitorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905300)

<a id="sym-905309"></a>

## FStageMonitorModule::GetStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 26 · prototype

```
IStageMonitor & FStageMonitorModule::GetStageMonitor()
```

[Разбор связанной реализации](symbols-0906.md#sym-905302)

Комментарий исходника

```
~Begin IStageMonitorModule interface
```

<a id="sym-905310"></a>

## FStageMonitorModule::GetStageMonitorSessionManager

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 27 · prototype

```
IStageMonitorSessionManager & FStageMonitorModule::GetStageMonitorSessionManager()
```

[Разбор связанной реализации](symbols-0906.md#sym-905303)

<a id="sym-905311"></a>

## FStageMonitorModule::EnableMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 28 · prototype

```
void FStageMonitorModule::EnableMonitor(bool bEnable)
```

[Разбор связанной реализации](symbols-0906.md#sym-905304)

<a id="sym-905312"></a>

## FStageMonitorModule::OnEngineLoopInitComplete

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorModule.h, строка 34 · prototype

```
void FStageMonitorModule::OnEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0906.md#sym-905301)

Комментарий исходника

```
Create StageMonitor when engine is fully initialized
```

<a id="sym-905313"></a>

## FStageMonitorSession::FStageMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 11 · function

```
FStageMonitorSession::FStageMonitorSession(const FString & InSessionName)
```

AST · строки 11–16

```
12 Инициализирует — : CriticalEventHandler(MakeUnique<FStageCriticalEventHandler>()) , SessionName(InSessionName)
14 Пустое тело функции.
```

<a id="sym-905314"></a>

## FStageMonitorSession::HandleDiscoveredProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 18 · function

```
void FStageMonitorSession::HandleDiscoveredProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

AST · строки 18–82

```
25 Объявляет — const auto FindProviderLambda = [Identifier, &Descriptor](const FStageSessionProviderEntry& Other) { //Look for a matching lost/disconnected provider from the same machine + same stage if (Other.Descriptor.MachineName == Descriptor.MachineName && Other.Descriptor.FriendlyName == Descriptor.FriendlyName && Other.Descriptor.RolesStringified == Descriptor.RolesStringified) { UE_LOGF(LogStageMonitor, VeryVerbose, "Old provider recovered, %ls - (%ls (%d)) with roles '%ls' on sessionId %d" , *Descriptor.FriendlyName.ToString() , *Descriptor.MachineName , Descriptor.ProcessId , *Descriptor.RolesStringified , Descriptor.SessionId); return true; } return (Other.Identifier == Identifier); };
44 Объявляет — const int32 ClearedProviderIndex = ClearedProviders.IndexOfByPredicate(FindProviderLambda);
45 Если (ClearedProviderIndex != INDEX_NONE)
49   Объявляет — const FGuid OldIdentifier = ClearedProviders[ClearedProviderIndex].Identifier;
50   Вызывает ClearedProviders.RemoveAtSwap(ClearedProviderIndex)
51   Вызывает AddProvider(Identifier, Descriptor, Address)
52   Вызывает UpdateIdentifierMapping(OldIdentifier, Identifier)
54 Иначе
56   Объявляет — const int32 ExistingProviderIndex = Providers.IndexOfByPredicate(FindProviderLambda);
57   Если (ExistingProviderIndex != INDEX_NONE)
60     Объявляет — FStageSessionProviderEntry& Entry = Providers[ExistingProviderIndex];
61     Если (Entry.State != EStageDataProviderState::Active)
64       Объявляет — const FGuid PreviousIdentifier = Entry.Identifier;
65       Вызывает FillProviderDescription(Identifier, Descriptor, Address, Entry)
67       Если (Identifier != PreviousIdentifier)
70         Вызывает UpdateIdentifierMapping(PreviousIdentifier, Identifier)
73         Вызывает OnStageDataProviderListChanged().Broadcast()
77   Иначе
79     Вызывает AddProvider(Identifier, Descriptor, Address)
```

<a id="sym-905315"></a>

## FStageMonitorSession::HandleDiscoveredProvider::__anonbe54ade20102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 26 · function

```
FStageMonitorSession::HandleDiscoveredProvider::__anonbe54ade20102(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 26–41

```
25 Захват лямбды — [Identifier, &Descriptor]
28 Если (Other.Descriptor.MachineName == Descriptor.MachineName && Other.Descriptor.FriendlyName == Descriptor.FriendlyName && Other.Descriptor.RolesStringified == Descriptor.RolesStringified)
30   Вызывает UE_LOGF(LogStageMonitor, VeryVerbose, "Old provider recovered, %ls - (%ls (%d)) with roles '%ls' on sessionId %d" , *Descriptor.FriendlyName.ToString() , *Descriptor.MachineName , Descriptor.ProcessId , *Descriptor.RolesStringified , Descriptor.SessionId)
37   Возвращает true
40 Возвращает (Other.Identifier == Identifier)
```

<a id="sym-905316"></a>

## FStageMonitorSession::AddProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 84 · function

```
bool FStageMonitorSession::AddProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

AST · строки 84–105

```
86 Если (Providers.ContainsByPredicate([Identifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == Identifier; }))
88   Возвращает false
91 Вызывает UE_LOGF(LogStageMonitor, VeryVerbose, "Adding provider  %ls - (%ls (%d)) with roles '%ls' on sessionId %d" , *Descriptor.FriendlyName.ToString() , *Descriptor.MachineName , Descriptor.ProcessId , *Descriptor.RolesStringified , Descriptor.SessionId)
98 Объявляет — FStageSessionProviderEntry& NewEntry = Providers.Emplace_GetRef();
99 Вызывает FillProviderDescription(Identifier, Descriptor, Address, NewEntry)
102 Вызывает OnStageDataProviderListChanged().Broadcast()
104 Возвращает true
```

<a id="sym-905317"></a>

## FStageMonitorSession::AddProvider::__anonbe54ade20202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 86 · function

```
FStageMonitorSession::AddProvider::__anonbe54ade20202(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [Identifier]
86 Возвращает Other.Identifier == Identifier
```

<a id="sym-905318"></a>

## FStageMonitorSession::FillProviderDescription

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 107 · function

```
void FStageMonitorSession::FillProviderDescription(const FGuid & Identifier,const FStageInstanceDescriptor & NewDescriptor,const FMessageAddress & NewAddress,FStageSessionProviderEntry & OutEntry)
```

AST · строки 107–114

```
109 Записывает в OutEntry.Identifier значение Identifier
110 Записывает в OutEntry.Descriptor значение NewDescriptor
111 Записывает в OutEntry.Address значение NewAddress
112 Записывает в OutEntry.State значение EStageDataProviderState::Active
113 Записывает в OutEntry.LastReceivedMessageTime значение FApp::GetCurrentTime()
```

<a id="sym-905319"></a>

## FStageMonitorSession::UpdateIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 116 · function

```
void FStageMonitorSession::UpdateIdentifierMapping(const FGuid & OldIdentifier,const FGuid & NewIdentifier)
```

AST · строки 116–128

```
119 Перебор — for (TPair<FGuid, FGuid>& Entry : IdentifierMapping)
121   Если (Entry.Value == OldIdentifier)
123     Записывает в Entry.Value значение NewIdentifier
127 Записывает в IdentifierMapping.FindOrAdd(OldIdentifier) значение NewIdentifier
```

<a id="sym-905320"></a>

## FStageMonitorSession::AddProviderMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 130 · function

```
void FStageMonitorSession::AddProviderMessage(UScriptStruct * Type,const FStageProviderMessage * MessageData)
```

AST · строки 130–182

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStageMonitorSession::AddProviderMessage)
134 Если (MessageData == nullptr)
136   Завершает вызов без значения
140 Объявляет — FStageSessionProviderEntry* Provider = Providers.FindByPredicate([MessageData](const FStageSessionProviderEntry& Other) { return MessageData->Identifier == Other.Identifier; });
141 Если (Provider == nullptr)
144   Если (IdentifierMapping.Contains(MessageData->Identifier))
146     Объявляет — const FGuid MappedIdentifier = IdentifierMapping[MessageData->Identifier];
147     Записывает в Provider значение Providers.FindByPredicate([MappedIdentifier](const FStageSessionProviderEntry& Other) { return MappedIdentifier == Other.Identifier; })
151 Если (Provider == nullptr)
153   Завершает вызов без значения
157 Записывает в Provider->LastReceivedMessageTime значение FApp::GetCurrentTime()
160 Если (Type == FStageProviderDiscoveryResponseMessage::StaticStruct())
162   Завершает вызов без значения
166 Если (Type->IsChildOf(FCriticalStateProviderMessage::StaticStruct()))
168   Вызывает CriticalEventHandler->HandleCriticalEventMessage(static_cast<const FCriticalStateProviderMessage*>(MessageData))
172 Объявляет — TSharedPtr<FStageDataEntry> NewEntry = MakeShared<FStageDataEntry>();
173 Записывает в NewEntry->MessageTime значение FApp::GetCurrentTime()
174 Записывает в NewEntry->Data значение MakeShared<FStructOnScope>(Type)
175 Вызывает Type->CopyScriptStruct(NewEntry->Data->GetStructMemory(), MessageData)
177 Вызывает UpdateProviderLatestEntry(MessageData->Identifier, Type, NewEntry)
178 Вызывает InsertNewEntry(NewEntry)
181 Вызывает OnStageSessionNewDataReceived().Broadcast(NewEntry)
```

<a id="sym-905321"></a>

## FStageMonitorSession::AddProviderMessage::__anonbe54ade20302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 140 · function

```
FStageMonitorSession::AddProviderMessage::__anonbe54ade20302(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [MessageData]
140 Возвращает MessageData->Identifier == Other.Identifier
```

<a id="sym-905322"></a>

## FStageMonitorSession::AddProviderMessage::__anonbe54ade20402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 147 · function

```
FStageMonitorSession::AddProviderMessage::__anonbe54ade20402(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — [MappedIdentifier]
147 Возвращает MappedIdentifier == Other.Identifier
```

<a id="sym-905323"></a>

## FStageMonitorSession::GetProvidersAddress

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 184 · function

```
TArray<FMessageAddress> FStageMonitorSession::GetProvidersAddress() const
```

AST · строки 184–196

```
186 Объявляет — TArray<FMessageAddress> Addresses;
187 Перебор — for (const FStageSessionProviderEntry& Entry : Providers)
189   Если (Entry.State != EStageDataProviderState::Closed)
191     Вызывает Addresses.Add(Entry.Address)
195 Возвращает Addresses
```

<a id="sym-905324"></a>

## FStageMonitorSession::SetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 198 · function

```
void FStageMonitorSession::SetProviderState(const FGuid & Identifier,EStageDataProviderState State)
```

AST · строки 198–209

```
200 Если (FStageSessionProviderEntry* Provider = Providers.FindByPredicate([Identifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == Identifier; }))
202   Если (State != Provider->State)
204     Вызывает OnStageDataProviderStateChanged().Broadcast(Identifier, State)
207   Записывает в Provider->State значение State
```

<a id="sym-905325"></a>

## FStageMonitorSession::SetProviderState::__anonbe54ade20502

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 200 · function

```
FStageMonitorSession::SetProviderState::__anonbe54ade20502(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [Identifier]
200 Возвращает Other.Identifier == Identifier
```

<a id="sym-905326"></a>

## FStageMonitorSession::GetProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 211 · function

```
bool FStageMonitorSession::GetProvider(const FGuid & Identifier,FStageSessionProviderEntry & OutProviderEntry,EGetProviderFlags Flags) const
```

AST · строки 211–235

```
213 Объявляет — FGuid UsedIdentifier = Identifier;
214 Если (EnumHasAnyFlags(Flags, EGetProviderFlags::UseIdentifierMapping) && IdentifierMapping.Contains(Identifier))
216   Записывает в UsedIdentifier значение IdentifierMapping[Identifier]
219 Если (const FStageSessionProviderEntry* Provider = Providers.FindByPredicate([UsedIdentifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == UsedIdentifier; }))
221   Записывает в OutProviderEntry значение *Provider
222   Возвращает true
225 Если (EnumHasAnyFlags(Flags, EGetProviderFlags::UseClearedProviders))
227   Если (const FStageSessionProviderEntry* Provider = ClearedProviders.FindByPredicate([UsedIdentifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == UsedIdentifier; }))
229     Записывает в OutProviderEntry значение *Provider
230     Возвращает true
234 Возвращает false
```

<a id="sym-905327"></a>

## FStageMonitorSession::GetProvider::__anonbe54ade20602

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 219 · function

```
FStageMonitorSession::GetProvider::__anonbe54ade20602(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [UsedIdentifier]
219 Возвращает Other.Identifier == UsedIdentifier
```

<a id="sym-905328"></a>

## FStageMonitorSession::GetProvider::__anonbe54ade20702

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 227 · function

```
FStageMonitorSession::GetProvider::__anonbe54ade20702(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [UsedIdentifier]
227 Возвращает Other.Identifier == UsedIdentifier
```

<a id="sym-905329"></a>

## FStageMonitorSession::ClearAll

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 237 · function

```
void FStageMonitorSession::ClearAll()
```

AST · строки 237–245

```
240 Вызывает Entries.Empty()
241 Вызывает ProviderLatestData.Empty()
244 Вызывает OnStageSessionDataClearedDelegate.Broadcast()
```

<a id="sym-905330"></a>

## FStageMonitorSession::ClearUnresponsiveProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 247 · function

```
void FStageMonitorSession::ClearUnresponsiveProviders()
```

AST · строки 247–259

```
249 Цикл — for (auto Iter = Providers.CreateIterator(); Iter; Iter++)
251   Если (Iter->State != EStageDataProviderState::Active)
253     Вызывает ClearedProviders.Emplace(MoveTemp(*Iter))
254     Вызывает Iter.RemoveCurrent()
258 Вызывает OnStageDataProviderListChanged().Broadcast()
```

<a id="sym-905331"></a>

## FStageMonitorSession::GetLatest

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 261 · function

```
TSharedPtr<FStageDataEntry> FStageMonitorSession::GetLatest(const FGuid & Identifier,UScriptStruct * Type)
```

AST · строки 261–287

```
263 Если (ProviderLatestData.Contains(Identifier))
266   Объявляет — TArray<TSharedPtr<FStageDataEntry>>& ProviderEntries = ProviderLatestData[Identifier];
267   Объявляет — TSharedPtr<FStageDataEntry>* Latest = ProviderEntries.FindByPredicate([Type](const TSharedPtr<FStageDataEntry>& Other) { if (Other.IsValid()) { if (Other->Data.IsValid()) { return Other->Data->GetStruct() == Type; } } return false; });
280   Если (Latest != nullptr)
282     Возвращает *Latest
286 Возвращает TSharedPtr<FStageDataEntry>()
```

<a id="sym-905332"></a>

## FStageMonitorSession::GetLatest::__anonbe54ade20802

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 268 · function

```
FStageMonitorSession::GetLatest::__anonbe54ade20802(const TSharedPtr<FStageDataEntry>& Other)
```

Лямбда AST · строки 268–278

```
267 Захват лямбды — [Type]
269 Если (Other.IsValid())
271   Если (Other->Data.IsValid())
273     Возвращает Other->Data->GetStruct() == Type
277 Возвращает false
```

<a id="sym-905333"></a>

## FStageMonitorSession::GetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 289 · function

```
EStageDataProviderState FStageMonitorSession::GetProviderState(const FGuid & Identifier)
```

AST · строки 289–299

```
291 Объявляет — const FStageSessionProviderEntry* Provider = Providers.FindByPredicate([Identifier](const FStageSessionProviderEntry& Other) { return Other.Identifier == Identifier; });
292 Если (Provider)
294   Возвращает Provider->State
298 Возвращает EStageDataProviderState::Closed
```

<a id="sym-905334"></a>

## FStageMonitorSession::GetProviderState::__anonbe54ade20902

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 291 · function

```
FStageMonitorSession::GetProviderState::__anonbe54ade20902(const FStageSessionProviderEntry& Other)
```

Лямбда AST · строки 291–291

```
291 Захват лямбды — [Identifier]
291 Возвращает Other.Identifier == Identifier
```

<a id="sym-905335"></a>

## FStageMonitorSession::UpdateProviderLatestEntry

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 301 · function

```
void FStageMonitorSession::UpdateProviderLatestEntry(const FGuid & Identifier,UScriptStruct * Type,TSharedPtr<FStageDataEntry> NewEntry)
```

AST · строки 301–326

```
304 Объявляет — TArray<TSharedPtr<FStageDataEntry>>& ProviderEntries = ProviderLatestData.FindOrAdd(Identifier);
305 Объявляет — TSharedPtr<FStageDataEntry>* Latest = ProviderEntries.FindByPredicate([Type](const TSharedPtr<FStageDataEntry>& Other) { if (Other.IsValid()) { if (Other->Data.IsValid()) { return Other->Data->GetStruct() == Type; } } return false; });
318 Если (Latest == nullptr)
320   Вызывает ProviderEntries.Add(NewEntry)
322 Иначе
324   Записывает в *Latest значение NewEntry
```

<a id="sym-905336"></a>

## FStageMonitorSession::UpdateProviderLatestEntry::__anonbe54ade20a02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 306 · function

```
FStageMonitorSession::UpdateProviderLatestEntry::__anonbe54ade20a02(const TSharedPtr<FStageDataEntry>& Other)
```

Лямбда AST · строки 306–316

```
305 Захват лямбды — [Type]
307 Если (Other.IsValid())
309   Если (Other->Data.IsValid())
311     Возвращает Other->Data->GetStruct() == Type
315 Возвращает false
```

<a id="sym-905337"></a>

## FStageMonitorSession::InsertNewEntry

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 328 · function

```
void FStageMonitorSession::InsertNewEntry(TSharedPtr<FStageDataEntry> NewEntry)
```

AST · строки 328–363

```
330 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStageMonitorSession::InsertNewEntry)
332 Объявляет — const FStageProviderMessage* Message = reinterpret_cast<const FStageProviderMessage*>(NewEntry->Data->GetStructMemory());
333 Вызывает check(Message)
336 Объявляет — const double NewFrameSeconds = Message->FrameTime.AsSeconds();
337 Объявляет — const double NewFrameDay = FMath::Floor(Message->DateTime.GetJulianDay());
339 Если (NewFrameSeconds >= 0)
341   Объявляет — int32 EntryIndex = Entries.Num() - 1;
342   Цикл — for (; EntryIndex >= 0; --EntryIndex)
344     Объявляет — const FStageProviderMessage* ThisEntry = reinterpret_cast<const FStageProviderMessage*>(Entries[EntryIndex]->Data->GetStructMemory());
346     Объявляет — const double ThisFrameSeconds = ThisEntry->FrameTime.AsSeconds();
347     Объявляет — const double ThisFrameDay = FMath::Floor(ThisEntry->DateTime.GetJulianDay());
349     Если (ThisFrameSeconds <= NewFrameSeconds || NewFrameDay > ThisFrameDay)
351       Выходит из ближайшего цикла или switch — break;
355   Объявляет — const int32 InsertIndex = EntryIndex + 1;
356   Вызывает Entries.Insert(NewEntry, InsertIndex)
358 Иначе
361   Вызывает Entries.Add(NewEntry)
```

<a id="sym-905338"></a>

## FStageMonitorSession::GetAllEntries

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 365 · function

```
void FStageMonitorSession::GetAllEntries(TArray<TSharedPtr<FStageDataEntry>> & OutEntries)
```

Выполняет присваивание OutEntries из Entries. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в OutEntries значение Entries
```

<a id="sym-905339"></a>

## FStageMonitorSession::IsStageInCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 370 · function

```
bool FStageMonitorSession::IsStageInCriticalState() const
```

Возвращает результат CriticalEventHandler->IsCriticalStateActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает CriticalEventHandler->IsCriticalStateActive()
```

<a id="sym-905340"></a>

## FStageMonitorSession::IsTimePartOfCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 375 · function

```
bool FStageMonitorSession::IsTimePartOfCriticalState(double TimeInSeconds) const
```

Возвращает результат CriticalEventHandler->IsTimingPartOfCriticalRange с аргументами TimeInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает CriticalEventHandler->IsTimingPartOfCriticalRange(TimeInSeconds)
```

<a id="sym-905341"></a>

## FStageMonitorSession::GetCurrentCriticalStateSource

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 380 · function

```
FName FStageMonitorSession::GetCurrentCriticalStateSource() const
```

Возвращает результат CriticalEventHandler->GetCurrentCriticalStateSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает CriticalEventHandler->GetCurrentCriticalStateSource()
```

<a id="sym-905342"></a>

## FStageMonitorSession::GetCriticalStateHistorySources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 385 · function

```
TArray<FName> FStageMonitorSession::GetCriticalStateHistorySources() const
```

Возвращает результат CriticalEventHandler->GetCriticalStateHistorySources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает CriticalEventHandler->GetCriticalStateHistorySources()
```

<a id="sym-905343"></a>

## FStageMonitorSession::GetCriticalStateSources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 390 · function

```
TArray<FName> FStageMonitorSession::GetCriticalStateSources(double TimeInSeconds) const
```

Возвращает результат CriticalEventHandler->GetCriticalStateSources с аргументами TimeInSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает CriticalEventHandler->GetCriticalStateSources(TimeInSeconds)
```

<a id="sym-905344"></a>

## FStageMonitorSession::GetSessionName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 395 · function

```
FString FStageMonitorSession::GetSessionName() const
```

AST · строки 395–398

```
397 Возвращает SessionName
```

<a id="sym-905345"></a>

## FStageMonitorSession::GetIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 400 · function

```
void FStageMonitorSession::GetIdentifierMapping(TMap<FGuid,FGuid> & OutMapping)
```

Выполняет присваивание OutMapping из IdentifierMapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–403

```
402 Записывает в OutMapping значение IdentifierMapping
```

<a id="sym-905346"></a>

## FStageMonitorSession::SetIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.cpp, строка 405 · function

```
void FStageMonitorSession::SetIdentifierMapping(const TMap<FGuid,FGuid> & NewMapping)
```

Выполняет присваивание IdentifierMapping из NewMapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в IdentifierMapping значение NewMapping
```

<a id="sym-905347"></a>

## FStageMonitorSession::FStageMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 22 · prototype

```
FStageMonitorSession::FStageMonitorSession(const FString & InSessionName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905313)

<a id="sym-905348"></a>

## FStageMonitorSession::~FStageMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 23 · prototype

```
FStageMonitorSession::~FStageMonitorSession()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905349"></a>

## FStageMonitorSession::HandleDiscoveredProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 28 · prototype

```
void FStageMonitorSession::HandleDiscoveredProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-0906.md#sym-905314)

Комментарий исходника

```
~Begin IStageMonitorSession interface
```

<a id="sym-905350"></a>

## FStageMonitorSession::AddProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 29 · prototype

```
bool FStageMonitorSession::AddProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

[Разбор связанной реализации](symbols-0906.md#sym-905316)

<a id="sym-905351"></a>

## FStageMonitorSession::AddProviderMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 30 · prototype

```
void FStageMonitorSession::AddProviderMessage(UScriptStruct * Type,const FStageProviderMessage * MessageData)
```

[Разбор связанной реализации](symbols-0906.md#sym-905320)

<a id="sym-905352"></a>

## FStageMonitorSession::GetProvidersAddress

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 31 · prototype

```
TArray<FMessageAddress> FStageMonitorSession::GetProvidersAddress() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905323)

<a id="sym-905353"></a>

## FStageMonitorSession::SetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 32 · prototype

```
void FStageMonitorSession::SetProviderState(const FGuid & Identifier,EStageDataProviderState State)
```

[Разбор связанной реализации](symbols-0906.md#sym-905324)

<a id="sym-905354"></a>

## FStageMonitorSession::GetProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 33 · function

```
TConstArrayView<FStageSessionProviderEntry> FStageMonitorSession::GetProviders() const
```

Возвращает результат MakeArrayView с аргументами Providers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает MakeArrayView(Providers)
```

<a id="sym-905355"></a>

## FStageMonitorSession::GetClearedProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 34 · function

```
TConstArrayView<FStageSessionProviderEntry> FStageMonitorSession::GetClearedProviders() const
```

Возвращает результат MakeArrayView с аргументами ClearedProviders. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает MakeArrayView(ClearedProviders)
```

<a id="sym-905356"></a>

## FStageMonitorSession::GetProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 35 · prototype

```
bool FStageMonitorSession::GetProvider(const FGuid & Identifier,FStageSessionProviderEntry & OutProviderEntry,EGetProviderFlags Flags=EGetProviderFlags::Default) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905326)

<a id="sym-905357"></a>

## FStageMonitorSession::ClearAll

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 36 · prototype

```
void FStageMonitorSession::ClearAll()
```

[Разбор связанной реализации](symbols-0906.md#sym-905329)

<a id="sym-905358"></a>

## FStageMonitorSession::ClearUnresponsiveProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 37 · prototype

```
void FStageMonitorSession::ClearUnresponsiveProviders()
```

[Разбор связанной реализации](symbols-0906.md#sym-905330)

<a id="sym-905359"></a>

## FStageMonitorSession::GetAllEntries

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 38 · prototype

```
void FStageMonitorSession::GetAllEntries(TArray<TSharedPtr<FStageDataEntry>> & OutEntries)
```

[Разбор связанной реализации](symbols-0906.md#sym-905338)

<a id="sym-905360"></a>

## FStageMonitorSession::GetLatest

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 39 · prototype

```
TSharedPtr<FStageDataEntry> FStageMonitorSession::GetLatest(const FGuid & Identifier,UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-0906.md#sym-905331)

<a id="sym-905361"></a>

## FStageMonitorSession::GetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 40 · prototype

```
EStageDataProviderState FStageMonitorSession::GetProviderState(const FGuid & Identifier)
```

[Разбор связанной реализации](symbols-0906.md#sym-905333)

<a id="sym-905362"></a>

## FStageMonitorSession::IsStageInCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 41 · prototype

```
bool FStageMonitorSession::IsStageInCriticalState() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905339)

<a id="sym-905363"></a>

## FStageMonitorSession::IsTimePartOfCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 42 · prototype

```
bool FStageMonitorSession::IsTimePartOfCriticalState(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905340)

<a id="sym-905364"></a>

## FStageMonitorSession::GetCurrentCriticalStateSource

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 43 · prototype

```
FName FStageMonitorSession::GetCurrentCriticalStateSource() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905341)

<a id="sym-905365"></a>

## FStageMonitorSession::GetCriticalStateHistorySources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 44 · prototype

```
TArray<FName> FStageMonitorSession::GetCriticalStateHistorySources() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905342)

<a id="sym-905366"></a>

## FStageMonitorSession::GetCriticalStateSources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 45 · prototype

```
TArray<FName> FStageMonitorSession::GetCriticalStateSources(double TimeInSeconds) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905343)

<a id="sym-905367"></a>

## FStageMonitorSession::GetSessionName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 46 · prototype

```
FString FStageMonitorSession::GetSessionName() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905344)

<a id="sym-905368"></a>

## FStageMonitorSession::OnStageSessionNewDataReceived

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 48 · function

```
FOnStageSessionNewDataReceived & FStageMonitorSession::OnStageSessionNewDataReceived()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnNewDataReceivedDelegate
```

<a id="sym-905369"></a>

## FStageMonitorSession::OnStageSessionDataCleared

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 49 · function

```
FOnStageSessionDataCleared & FStageMonitorSession::OnStageSessionDataCleared()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnStageSessionDataClearedDelegate
```

<a id="sym-905370"></a>

## FStageMonitorSession::OnStageDataProviderListChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 50 · function

```
FOnStageDataProviderListChanged & FStageMonitorSession::OnStageDataProviderListChanged()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnStageDataProviderListChangedDelegate
```

<a id="sym-905371"></a>

## FStageMonitorSession::OnStageDataProviderStateChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 51 · function

```
FOnStageDataProviderStateChanged & FStageMonitorSession::OnStageDataProviderStateChanged()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnStageDataProviderStateChangedDelegate
```

<a id="sym-905372"></a>

## FStageMonitorSession::GetIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 55 · prototype

```
void FStageMonitorSession::GetIdentifierMapping(TMap<FGuid,FGuid> & OutMapping)
```

[Разбор связанной реализации](symbols-0906.md#sym-905345)

Комментарий исходника

```
Retrieve the current mapping for identifier
```

<a id="sym-905373"></a>

## FStageMonitorSession::SetIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 58 · prototype

```
void FStageMonitorSession::SetIdentifierMapping(const TMap<FGuid,FGuid> & NewMapping)
```

[Разбор связанной реализации](symbols-0906.md#sym-905346)

Комментарий исходника

```
Sets a new identifier mapping for the session
```

<a id="sym-905374"></a>

## FStageMonitorSession::UpdateProviderLatestEntry

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 63 · prototype

```
void FStageMonitorSession::UpdateProviderLatestEntry(const FGuid & Identifier,UScriptStruct * Type,TSharedPtr<FStageDataEntry> NewEntry)
```

[Разбор связанной реализации](symbols-0906.md#sym-905335)

Комментарий исходника

```
Update snapshot for this message type per provider.
```

<a id="sym-905375"></a>

## FStageMonitorSession::InsertNewEntry

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 66 · prototype

```
void FStageMonitorSession::InsertNewEntry(TSharedPtr<FStageDataEntry> NewEntry)
```

[Разбор связанной реализации](symbols-0906.md#sym-905337)

Комментарий исходника

```
Inserts a new message entry in our list, sorted by timecode in seconds
```

<a id="sym-905376"></a>

## FStageMonitorSession::FillProviderDescription

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 71 · prototype

```
void FStageMonitorSession::FillProviderDescription(const FGuid & Identifier,const FStageInstanceDescriptor & NewDescriptor,const FMessageAddress & NewAddress,FStageSessionProviderEntry & OutEntry)
```

[Разбор связанной реализации](symbols-0906.md#sym-905318)

Комментарий исходника

```
Fills in the information on a data provider entry
Could be for a new entry, an existing entry that we are updating since it was rediscovered
```

<a id="sym-905377"></a>

## FStageMonitorSession::UpdateIdentifierMapping

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSession.h, строка 78 · prototype

```
void FStageMonitorSession::UpdateIdentifierMapping(const FGuid & OldIdentifier,const FGuid & NewIdentifier)
```

[Разбор связанной реализации](symbols-0906.md#sym-905319)

Комментарий исходника

```
Updates mapping for identifier that existed in the past to the latest identifier associated
with the "same" provider. When showing old activities, this must be kept to associate
old activity identifier to active provider's identifier
```

<a id="sym-905378"></a>

## FStageMonitorSessionManager::CreateSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 16 · function

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::CreateSession()
```

AST · строки 16–26

```
18 Если (!ActiveSession.IsValid())
20   Объявляет — const FString LiveSessionName = TEXT("Live");
21   Записывает в ActiveSession значение MakeShared<FStageMonitorSession>(LiveSessionName)
22   Возвращает ActiveSession
25 Возвращает TSharedPtr<IStageMonitorSession>()
```

<a id="sym-905379"></a>

## FStageMonitorSessionManager::LoadSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 28 · function

```
bool FStageMonitorSessionManager::LoadSession(const FString & FileName)
```

AST · строки 28–49

```
31 Вызывает LoadedSession.Reset()
33 Если (!bIsLoading)
35   Записывает в bIsLoading значение true
40   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, FileName]() { LoadSessionTask_AnyThread(FileName); })
45   Возвращает true
48 Возвращает false
```

<a id="sym-905380"></a>

## FStageMonitorSessionManager::LoadSession::__anon308fc11d0102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 41 · function

```
FStageMonitorSessionManager::LoadSession::__anon308fc11d0102()
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — [this, FileName]
42 Вызывает LoadSessionTask_AnyThread(FileName)
```

<a id="sym-905381"></a>

## FStageMonitorSessionManager::SaveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 51 · function

```
bool FStageMonitorSessionManager::SaveSession(const FString & FileName)
```

AST · строки 51–75

```
53 Если (ActiveSession.IsValid() && !bIsSaving)
55   Записывает в bIsSaving значение true
58   Объявляет — FSavingTaskData TaskData;
59   Записывает в TaskData.Providers значение ActiveSession->GetProviders()
60   Вызывает ActiveSession->GetIdentifierMapping(TaskData.IdentifierMapping)
61   Вызывает ActiveSession->GetAllEntries(TaskData.Entries)
62   Записывает в TaskData.Settings значение GetDefault<UStageMonitoringSettings>()->ExportSettings
66   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, FileName, TaskData = MoveTemp(TaskData)]() { SaveSessionTask_AnyThread(FileName, TaskData); })
71   Возвращает true
74 Возвращает false
```

<a id="sym-905382"></a>

## FStageMonitorSessionManager::SaveSession::__anon308fc11d0202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 67 · function

```
FStageMonitorSessionManager::SaveSession::__anon308fc11d0202()
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [this, FileName, TaskData = MoveTemp(TaskData)]
68 Вызывает SaveSessionTask_AnyThread(FileName, TaskData)
```

<a id="sym-905383"></a>

## FStageMonitorSessionManager::GetActiveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 77 · function

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::GetActiveSession()
```

AST · строки 77–80

```
79 Возвращает ActiveSession
```

<a id="sym-905384"></a>

## FStageMonitorSessionManager::GetLoadedSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 82 · function

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::GetLoadedSession()
```

AST · строки 82–85

```
84 Возвращает LoadedSession
```

<a id="sym-905385"></a>

## FStageMonitorSessionManager::OnStageMonitorSessionLoaded

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 87 · function

```
IStageMonitorSessionManager::FOnStageMonitorSessionLoaded & FStageMonitorSessionManager::OnStageMonitorSessionLoaded()
```

Границы Ctags · строки 87–90

```
89 Возвращает OnStageMonitorSessionLoadedDelegate
```

<a id="sym-905386"></a>

## FStageMonitorSessionManager::OnStageMonitorSessionSaved

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 92 · function

```
IStageMonitorSessionManager::FOnStageMonitorSessionSaved & FStageMonitorSessionManager::OnStageMonitorSessionSaved()
```

Границы Ctags · строки 92–95

```
94 Возвращает OnStageMonitorSessionSavedDelegate
```

<a id="sym-905387"></a>

## FStageMonitorSessionManager::FindStructFromName_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 97 · function

```
UScriptStruct * FStageMonitorSessionManager::FindStructFromName_AnyThread(FName TypeName)
```

AST · строки 97–113

```
100 Если (TypeCache.Contains(TypeName))
102   Возвращает TypeCache[TypeName]
105 Объявляет — const bool bExactClass = true;
106 Объявляет — UScriptStruct* Struct = FindFirstObjectSafe<UScriptStruct>(*TypeName.ToString(), bExactClass ? EFindFirstObjectOptions::ExactClass : EFindFirstObjectOptions::None);
107 Если (Struct)
109   Записывает в TypeCache.FindOrAdd(TypeName) значение Struct
112 Возвращает Struct
```

<a id="sym-905388"></a>

## FStageMonitorSessionManager::OnLoadSessionCompletedTask

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 115 · function

```
void FStageMonitorSessionManager::OnLoadSessionCompletedTask(const TSharedPtr<FStageMonitorSession> & InLoadedSession,const FString & FileName,const FString & InError)
```

AST с фрагментами · строки 115–131

```
117 Объявляет — bool bWasSuccessful = true;
118 Если (InError.IsEmpty())
120   Вызывает UE_LOGF(LogStageMonitor, Log, "Loaded Stage Session from '%ls'", *FileName)
121   Записывает в LoadedSession значение InLoadedSession
123 Иначе
125   Вызывает UE_LOGF(LogStageMonitor, Error, "Error loading file '%ls': %ls", *FileName, *InError)
126   Записывает в bWasSuccessful значение false
129 Записывает в bIsLoading значение false
130 Вызывает OnStageMonitorSessionLoadedDelegate.Broadcast()
```

<a id="sym-905389"></a>

## FStageMonitorSessionManager::OnSaveSessionCompletedTask

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 133 · function

```
void FStageMonitorSessionManager::OnSaveSessionCompletedTask(const FString & FileName,const FString & InError)
```

AST · строки 133–148

```
135 Объявляет — bool bWasSuccessful = true;
136 Если (InError.IsEmpty())
138   Вызывает UE_LOGF(LogStageMonitor, Log, "Saving current stage session to file '%ls' was successful", *FileName)
140 Иначе
142   Вызывает UE_LOGF(LogStageMonitor, Error, "Saving file '%ls' failed: %ls", *FileName, *InError)
143   Записывает в bWasSuccessful значение false
146 Записывает в bIsSaving значение false
147 Вызывает OnStageMonitorSessionSavedDelegate.Broadcast()
```

<a id="sym-905390"></a>

## FStageMonitorSessionManager::LoadSessionTask_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 150 · function

```
void FStageMonitorSessionManager::LoadSessionTask_AnyThread(const FString & FileName)
```

AST · строки 150–262

```
152 Объявляет — TSharedPtr<FStageMonitorSession> ImportedSession;
153 Объявляет — FString Error;
154 Если (TUniquePtr<FArchive> FileReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*FileName)))
156   Объявляет — TSharedRef< TJsonReader<> > JsonReader = TJsonReaderFactory<>::Create(FileReader.Get());
157   Объявляет — TSharedPtr<FJsonObject> RootData = MakeShared<FJsonObject>();
158   Если (FJsonSerializer::Deserialize(JsonReader, RootData))
160     Объявляет — FMonitorSessionInfo Info;
161     Если (FJsonObjectConverter::JsonObjectToUStruct(RootData.ToSharedRef(), &Info))
163       Если (Info.CurrentVersion == FMonitorSessionInfo::CurrentVersion)
165         Записывает в ImportedSession значение MakeShared<FStageMonitorSession>(FPaths::GetBaseFilename(FileName))
169         Объявляет — const TSharedPtr<FJsonObject>& MappingObject = RootData->GetObjectField(TEXT("IdentifierMapping"));
170         Если (MappingObject.IsValid())
172           Объявляет — const int32 MapSize = MappingObject->Values.Num();
173           Объявляет — TMap<FGuid, FGuid> Mapping;
174           Вызывает Mapping.Reserve(MapSize)
176           Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Entry : MappingObject->Values)
178             Если (Entry.Value.IsValid() && !Entry.Value->IsNull())
180               Объявляет — const FGuid Key(FString(Entry.Key));
181               Объявляет — FString IdentifierValue;
182               Если (Entry.Value->TryGetString(IdentifierValue))
184                 Записывает в Mapping.FindOrAdd(Key) значение FGuid(IdentifierValue)
189           Вызывает ImportedSession->SetIdentifierMapping(Mapping)
193         Объявляет — const TArray<TSharedPtr<FJsonValue>>& Providers = RootData->GetArrayField(TEXT("Providers"));
194         Перебор — for (const TSharedPtr<FJsonValue>& Provider : Providers)
196           Объявляет — const TSharedPtr<FJsonObject>* ProviderObject = nullptr;
197           Объявляет — FStageSessionProviderEntry NewProvider;
198           Если (FJsonObjectConverter::JsonObjectToUStruct<FStageSessionProviderEntry>(Provider->AsObject().ToSharedRef(), &NewProvider))
200             Вызывает ImportedSession->AddProvider(NewProvider.Identifier, NewProvider.Descriptor, FMessageAddress::NewAddress())
202           Иначе
204             Вызывает UE_LOGF(LogStageMonitor, Warning, "Could not convert JsonObject to Stage Session Provider structure")
208         Объявляет — const TArray<TSharedPtr<FJsonValue>>& Entries = RootData->GetArrayField(TEXT("Entries"));
209         Перебор — for (const TSharedPtr<FJsonValue>& Entry : Entries)
211           Объявляет — const TSharedPtr<FJsonObject> EntryObject = Entry->AsObject();
212           Если (EntryObject)
214             Объявляет — const FString EntryType = EntryObject->GetStringField(TEXT("EntryType"));
215             Объявляет — UScriptStruct* Struct = FindStructFromName_AnyThread(*EntryType);
216             Если (Struct)
218               Объявляет — FStructOnScope NewData(Struct);
219               Если (FJsonObjectConverter::JsonObjectToUStruct(EntryObject.ToSharedRef(), NewData.GetStruct(), NewData.GetStructMemory()))
221                 Вызывает ImportedSession->AddProviderMessage(Struct, reinterpret_cast<FStageProviderMessage*>(NewData.GetStructMemory()))
223               Иначе
225                 Вызывает UE_LOGF(LogStageMonitor, Warning, "Could not convert JsonObject to StageSessionEntry of type '%ls'", *EntryType)
228             Иначе
230               Вызывает UE_LOGF(LogStageMonitor, Warning, "Could not find UStruct of type '%ls'", *EntryType)
235       Иначе
237         Записывает в Error значение FString::Printf(TEXT("Can't read stage session file with version %d."), Info.Version)
240     Иначе
242       Записывает в Error значение TEXT("Could not read stage session header.")
245   Иначе
247     Записывает в Error значение TEXT("Could not deserialize to json data.")
250   Вызывает FileReader->Close()
252 Иначе
254   Записывает в Error значение TEXT("Couldn't read file.")
258 Вызывает AsyncTask(ENamedThreads::GameThread, [this, ImportedSession = MoveTemp(ImportedSession), FileName, Error = MoveTemp(Error)]() { OnLoadSessionCompletedTask(ImportedSession, FileName, Error); })
```

<a id="sym-905391"></a>

## FStageMonitorSessionManager::LoadSessionTask_AnyThread::__anon308fc11d0302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 259 · function

```
FStageMonitorSessionManager::LoadSessionTask_AnyThread::__anon308fc11d0302()
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [this, ImportedSession = MoveTemp(ImportedSession), FileName, Error = MoveTemp(Error)]
260 Вызывает OnLoadSessionCompletedTask(ImportedSession, FileName, Error)
```

<a id="sym-905392"></a>

## FStageMonitorSessionManager::SaveSessionTask_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 264 · function

```
void FStageMonitorSessionManager::SaveSessionTask_AnyThread(const FString & FileName,const FSavingTaskData & TaskData)
```

AST · строки 264–395

```
266 Объявляет — FString Error;
267 Если (TUniquePtr<FArchive> FileWriter = TUniquePtr<FArchive>(IFileManager::Get().CreateFileWriter(*FileName)))
269   Объявляет — TSharedRef< TJsonWriter<> > JsonWriter = TJsonWriterFactory<>::Create(FileWriter.Get());
270   Объявляет — TSharedPtr<FJsonObject> RootData = MakeShared<FJsonObject>();
273   Объявляет — FMonitorSessionInfo Info;
274   Если (FJsonObjectConverter::UStructToJsonObject(FMonitorSessionInfo::StaticStruct(), &Info, RootData.ToSharedRef(), 0 /*Checkflags*/, 0/*Skipflags*/))
277     Объявляет — TSharedPtr<FJsonObject> MappingObject = MakeShared<FJsonObject>();
278     Перебор — for (const TPair<FGuid, FGuid>& Mapping : TaskData.IdentifierMapping)
280       Объявляет — const FString Key = Mapping.Key.ToString();
281       Объявляет — TSharedPtr<FJsonValueString> JSonValue = MakeShared<FJsonValueString>(Mapping.Value.ToString());
282       Вызывает MappingObject->SetField(Key, JSonValue)
284     Вызывает RootData->SetObjectField(TEXT("IdentifierMapping"), MappingObject)
287     Объявляет — TArray<TSharedPtr<FJsonValue>> ProvidersArray;
288     Вызывает ProvidersArray.Reserve(TaskData.Providers.Num())
291     Объявляет — int32 ProviderIndex = 0;
292     Перебор — for (const FStageSessionProviderEntry& Provider : TaskData.Providers)
294       Объявляет — TSharedPtr<FJsonObject> ProviderObject = MakeShared<FJsonObject>();
295       Если (FJsonObjectConverter::UStructToJsonObject(FStageSessionProviderEntry::StaticStruct(), &Provider, ProviderObject.ToSharedRef(), 0 /*Checkflags*/, 0/*Skipflags*/))
297         Вызывает ProvidersArray.Add(MakeShared<FJsonValueObject>(ProviderObject))
299       Иначе
301         Вызывает UE_LOGF(LogStageMonitor, Warning, "Failed to convert provider ('%ls) struct to Json", *Provider.Descriptor.FriendlyName.ToString())
305     Вызывает RootData->SetArrayField(TEXT("Providers"), ProvidersArray)
307     Объявляет — TArray<TSharedPtr<FJsonValue>> EntriesArray;
308     Вызывает EntriesArray.Reserve(TaskData.Entries.Num())
311     Объявляет — TMap<FName, TSharedPtr<FStageDataEntry>> LastPeriodicEntry;
314     Объявляет — int32 EntryIndex = 0;
315     Перебор — for (const TSharedPtr<FStageDataEntry>& Entry : TaskData.Entries)
317       Если (Entry.IsValid() && Entry->Data.IsValid())
319         Вызывает check(Entry->Data->GetStruct()->IsChildOf(FStageProviderMessage::StaticStruct()))
320         Объявляет — const FName EntryType = Entry->Data->GetStruct()->GetFName();
323         Если (!TaskData.Settings.ExcludedMessageTypes.ContainsByPredicate([EntryType](const FStageMessageTypeWrapper& Other) { return Other.MessageType == EntryType; }))
325           Объявляет — bool bCanAddEntry = true;
326           Если (TaskData.Settings.bKeepOnlyLastPeriodMessage)
328             Если (Entry->Data->GetStruct()->IsChildOf(FStageProviderPeriodicMessage::StaticStruct()))
330               Записывает в LastPeriodicEntry.FindOrAdd(EntryType) значение Entry
331               Записывает в bCanAddEntry значение false
335           Если (bCanAddEntry)
337             Объявляет — TSharedPtr<FJsonObject> EntryObject = MakeShared<FJsonObject>();
338             Вызывает EntryObject->SetStringField(FString(TEXT("EntryType")), EntryType.ToString())
339             Если (FJsonObjectConverter::UStructToJsonObject(Entry->Data->GetStruct(), Entry->Data->GetStructMemory(), EntryObject.ToSharedRef(), 0 /*Checkflags*/, 0/*Skipflags*/))
341               Вызывает EntriesArray.Add(MakeShared<FJsonValueObject>(EntryObject))
343             Иначе
345               Вызывает UE_LOGF(LogStageMonitor, Warning, "Failed to convert session entry of type '%ls' to Json", *EntryType.ToString())
353     Перебор — for (const TPair<FName, TSharedPtr<FStageDataEntry>>& PeriodEntry : LastPeriodicEntry)
355       Объявляет — const FName EntryType = PeriodEntry.Key;
356       Объявляет — const TSharedPtr<FStageDataEntry>& Entry = PeriodEntry.Value;
358       Объявляет — TSharedPtr<FJsonObject> EntryObject = MakeShared<FJsonObject>();
359       Вызывает EntryObject->SetStringField(FString(TEXT("EntryType")), EntryType.ToString())
360       Если (FJsonObjectConverter::UStructToJsonObject(Entry->Data->GetStruct(), Entry->Data->GetStructMemory(), EntryObject.ToSharedRef(), 0 /*Checkflags*/, 0/*Skipflags*/))
362         Вызывает EntriesArray.Add(MakeShared<FJsonValueObject>(EntryObject))
364       Иначе
366         Вызывает UE_LOGF(LogStageMonitor, Warning, "Failed to convert session entry of type '%ls' to Json", *EntryType.ToString())
371     Вызывает RootData->SetArrayField(TEXT("Entries"), EntriesArray)
373     Если (!FJsonSerializer::Serialize(RootData.ToSharedRef(), JsonWriter))
375       Записывает в Error значение TEXT("Could not serialize data to json.")
378   Иначе
380     Записывает в Error значение TEXT("Could not convert MonitorSessionInfo to json.")
383   Вызывает FileWriter->Close()
385 Иначе
387   Записывает в Error значение TEXT("Could not create file.")
391 Вызывает AsyncTask(ENamedThreads::GameThread, [this, FileName, Error = MoveTemp(Error)]() { OnSaveSessionCompletedTask(FileName, Error); })
```

<a id="sym-905393"></a>

## FStageMonitorSessionManager::SaveSessionTask_AnyThread::__anon308fc11d0402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 323 · function

```
FStageMonitorSessionManager::SaveSessionTask_AnyThread::__anon308fc11d0402(const FStageMessageTypeWrapper& Other)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [EntryType]
323 Возвращает Other.MessageType == EntryType
```

<a id="sym-905394"></a>

## FStageMonitorSessionManager::SaveSessionTask_AnyThread::__anon308fc11d0502

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.cpp, строка 392 · function

```
FStageMonitorSessionManager::SaveSessionTask_AnyThread::__anon308fc11d0502()
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [this, FileName, Error = MoveTemp(Error)]
393 Вызывает OnSaveSessionCompletedTask(FileName, Error)
```

<a id="sym-905395"></a>

## FStageMonitorSessionManager::CreateSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 35 · prototype

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::CreateSession()
```

[Разбор связанной реализации](symbols-0906.md#sym-905378)

Комментарий исходника

```
~ Begin IStageMonitorSessionManager interface
```

<a id="sym-905396"></a>

## FStageMonitorSessionManager::LoadSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 36 · prototype

```
bool FStageMonitorSessionManager::LoadSession(const FString & FileName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905379)

<a id="sym-905397"></a>

## FStageMonitorSessionManager::SaveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 37 · prototype

```
bool FStageMonitorSessionManager::SaveSession(const FString & FileName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905381)

<a id="sym-905398"></a>

## FStageMonitorSessionManager::GetActiveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 38 · prototype

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::GetActiveSession()
```

[Разбор связанной реализации](symbols-0906.md#sym-905383)

<a id="sym-905399"></a>

## FStageMonitorSessionManager::GetLoadedSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 39 · prototype

```
TSharedPtr<IStageMonitorSession> FStageMonitorSessionManager::GetLoadedSession()
```

[Разбор связанной реализации](symbols-0906.md#sym-905384)

<a id="sym-905400"></a>

## FStageMonitorSessionManager::OnStageMonitorSessionLoaded

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 40 · prototype

```
FOnStageMonitorSessionLoaded & FStageMonitorSessionManager::OnStageMonitorSessionLoaded()
```

[Разбор связанной реализации](symbols-0906.md#sym-905385)

<a id="sym-905401"></a>

## FStageMonitorSessionManager::OnStageMonitorSessionSaved

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 41 · prototype

```
FOnStageMonitorSessionSaved & FStageMonitorSessionManager::OnStageMonitorSessionSaved()
```

[Разбор связанной реализации](symbols-0906.md#sym-905386)

<a id="sym-905402"></a>

## FStageMonitorSessionManager::OnLoadSessionCompletedTask

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 56 · prototype

```
void FStageMonitorSessionManager::OnLoadSessionCompletedTask(const TSharedPtr<FStageMonitorSession> & InLoadedSession,const FString & FileName,const FString & InError)
```

[Разбор связанной реализации](symbols-0906.md#sym-905388)

Комментарий исходника

```
Scheduled on gamethread by the anythread async task when loading was completed
```

<a id="sym-905403"></a>

## FStageMonitorSessionManager::OnSaveSessionCompletedTask

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 59 · prototype

```
void FStageMonitorSessionManager::OnSaveSessionCompletedTask(const FString & FileName,const FString & InError)
```

[Разбор связанной реализации](symbols-0906.md#sym-905389)

Комментарий исходника

```
Scheduled on gamethread by the anythread async task when saving was completed
```

<a id="sym-905404"></a>

## FStageMonitorSessionManager::LoadSessionTask_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 62 · prototype

```
void FStageMonitorSessionManager::LoadSessionTask_AnyThread(const FString & FileName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905390)

Комментарий исходника

```
Task used to load session from file and populate it from the json data
```

<a id="sym-905405"></a>

## FStageMonitorSessionManager::SaveSessionTask_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 65 · prototype

```
void FStageMonitorSessionManager::SaveSessionTask_AnyThread(const FString & FileName,const FSavingTaskData & TaskData)
```

[Разбор связанной реализации](symbols-0906.md#sym-905392)

Комментарий исходника

```
Task used to save current session to a file
```

<a id="sym-905406"></a>

## FStageMonitorSessionManager::FindStructFromName_AnyThread

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Private/StageMonitorSessionManager.h, строка 68 · prototype

```
UScriptStruct * FStageMonitorSessionManager::FindStructFromName_AnyThread(FName TypeName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905387)

Комментарий исходника

```
Finds a static struct from the specified FName.
```

<a id="sym-905407"></a>

## IStageMonitor::~IStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitor.h, строка 20 · function

```
IStageMonitor::~IStageMonitor()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-905408"></a>

## IStageMonitor::IsActive

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitor.h, строка 25 · prototype

```
bool IStageMonitor::IsActive() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905409"></a>

## IStageMonitorModule::Get

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorModule.h, строка 23 · function

```
IStageMonitorModule & IStageMonitorModule::Get()
```

Границы Ctags · строки 23–26

```
25 Возвращает FModuleManager::LoadModuleChecked<IStageMonitorModule>(ModuleName)
```

<a id="sym-905410"></a>

## IStageMonitorModule::IsAvailable

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorModule.h, строка 33 · function

```
bool IStageMonitorModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-905411"></a>

## IStageMonitorModule::GetStageMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorModule.h, строка 41 · prototype

```
IStageMonitor & IStageMonitorModule::GetStageMonitor()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905412"></a>

## IStageMonitorModule::GetStageMonitorSessionManager

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorModule.h, строка 46 · prototype

```
IStageMonitorSessionManager & IStageMonitorModule::GetStageMonitorSessionManager()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905413"></a>

## IStageMonitorModule::EnableMonitor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorModule.h, строка 51 · prototype

```
void IStageMonitorModule::EnableMonitor(bool bEnable)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905414"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 40 · prototype

```
ENUM_CLASS_FLAGS(EGetProviderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-905415"></a>

## FStageSessionProviderEntry::FStageSessionProviderEntry

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 53 · prototype

```
FStageSessionProviderEntry::FStageSessionProviderEntry()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905416"></a>

## FStageSessionProviderEntry::operator ==

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 55 · function

```
bool FStageSessionProviderEntry::operator ==(const FStageSessionProviderEntry & Other) const
```

Результат определяет оператор == для левого операнда Identifier и правого операнда Other.Identifier.

AST · строки 55–55

```
55 Возвращает Identifier == Other.Identifier
```

<a id="sym-905417"></a>

## FStageSessionProviderEntry::operator !=

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 56 · function

```
bool FStageSessionProviderEntry::operator !=(const FStageSessionProviderEntry & Other) const
```

AST · строки 56–56

```
56 Возвращает !(*this == Other)
```

<a id="sym-905418"></a>

## IStageMonitorSession::~IStageMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 93 · function

```
IStageMonitorSession::~IStageMonitorSession()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-905419"></a>

## IStageMonitorSession::HandleDiscoveredProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 98 · prototype

```
void IStageMonitorSession::HandleDiscoveredProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905420"></a>

## IStageMonitorSession::AddProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 104 · prototype

```
bool IStageMonitorSession::AddProvider(const FGuid & Identifier,const FStageInstanceDescriptor & Descriptor,const FMessageAddress & Address)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905421"></a>

## IStageMonitorSession::GetProvidersAddress

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 107 · prototype

```
TArray<FMessageAddress> IStageMonitorSession::GetProvidersAddress() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905422"></a>

## IStageMonitorSession::SetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 112 · prototype

```
void IStageMonitorSession::SetProviderState(const FGuid & Identifier,EStageDataProviderState State)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905423"></a>

## IStageMonitorSession::AddProviderMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 117 · prototype

```
void IStageMonitorSession::AddProviderMessage(UScriptStruct * Type,const FStageProviderMessage * MessageData)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905424"></a>

## IStageMonitorSession::GetProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 122 · prototype

```
TConstArrayView<FStageSessionProviderEntry> IStageMonitorSession::GetProviders() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905425"></a>

## IStageMonitorSession::GetClearedProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 127 · prototype

```
TConstArrayView<FStageSessionProviderEntry> IStageMonitorSession::GetClearedProviders() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905426"></a>

## IStageMonitorSession::GetProvider

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 132 · prototype

```
bool IStageMonitorSession::GetProvider(const FGuid & Identifier,FStageSessionProviderEntry & OutProviderEntry,EGetProviderFlags Flags=EGetProviderFlags::Default) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905427"></a>

## IStageMonitorSession::ClearAll

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 137 · prototype

```
void IStageMonitorSession::ClearAll()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905428"></a>

## IStageMonitorSession::ClearUnresponsiveProviders

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 142 · prototype

```
void IStageMonitorSession::ClearUnresponsiveProviders()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905429"></a>

## IStageMonitorSession::GetAllEntries

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 147 · prototype

```
void IStageMonitorSession::GetAllEntries(TArray<TSharedPtr<FStageDataEntry>> & OutEntries)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905430"></a>

## IStageMonitorSession::GetLatest

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 152 · prototype

```
TSharedPtr<FStageDataEntry> IStageMonitorSession::GetLatest(const FGuid & Identifier,UScriptStruct * Type)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905431"></a>

## IStageMonitorSession::GetProviderState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 157 · prototype

```
EStageDataProviderState IStageMonitorSession::GetProviderState(const FGuid & Identifier)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905432"></a>

## IStageMonitorSession::IsStageInCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 162 · prototype

```
bool IStageMonitorSession::IsStageInCriticalState() const
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905433"></a>

## IStageMonitorSession::IsTimePartOfCriticalState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 167 · prototype

```
bool IStageMonitorSession::IsTimePartOfCriticalState(double TimeInSeconds) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905434"></a>

## IStageMonitorSession::GetCurrentCriticalStateSource

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 172 · prototype

```
FName IStageMonitorSession::GetCurrentCriticalStateSource() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905435"></a>

## IStageMonitorSession::GetCriticalStateHistorySources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 177 · prototype

```
TArray<FName> IStageMonitorSession::GetCriticalStateHistorySources() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905436"></a>

## IStageMonitorSession::GetCriticalStateSources

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 183 · prototype

```
TArray<FName> IStageMonitorSession::GetCriticalStateSources(double TimeInSeconds) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905437"></a>

## IStageMonitorSession::GetSessionName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 188 · prototype

```
FString IStageMonitorSession::GetSessionName() const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905438"></a>

## IStageMonitorSession::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 194 · prototype

```
IStageMonitorSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnStageSessionNewDataReceived,TSharedPtr<FStageDataEntry>)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageSessionNewDataReceived,TSharedPtr<FStageDataEntry>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905439"></a>

## IStageMonitorSession::OnStageSessionNewDataReceived

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 195 · prototype

```
FOnStageSessionNewDataReceived & IStageMonitorSession::OnStageSessionNewDataReceived()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905440"></a>

## IStageMonitorSession::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 200 · prototype

```
IStageMonitorSession::DECLARE_MULTICAST_DELEGATE(FOnStageSessionDataCleared)
```

Явное объявление · строки 200–200

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageSessionDataCleared). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905441"></a>

## IStageMonitorSession::OnStageSessionDataCleared

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 201 · prototype

```
FOnStageSessionDataCleared & IStageMonitorSession::OnStageSessionDataCleared()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905442"></a>

## IStageMonitorSession::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 206 · prototype

```
IStageMonitorSession::DECLARE_MULTICAST_DELEGATE(FOnStageDataProviderListChanged)
```

Явное объявление · строки 206–206

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageDataProviderListChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905443"></a>

## IStageMonitorSession::OnStageDataProviderListChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 207 · prototype

```
FOnStageDataProviderListChanged & IStageMonitorSession::OnStageDataProviderListChanged()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905444"></a>

## IStageMonitorSession::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 212 · prototype

```
IStageMonitorSession::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStageDataProviderStateChanged,const FGuid &,EStageDataProviderState)
```

Явное объявление · строки 212–212

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageDataProviderStateChanged,const FGuid &,EStageDataProviderState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905445"></a>

## IStageMonitorSession::OnStageDataProviderStateChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSession.h, строка 213 · prototype

```
FOnStageDataProviderStateChanged & IStageMonitorSession::OnStageDataProviderStateChanged()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905446"></a>

## IStageMonitorSessionManager::~IStageMonitorSessionManager

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 13 · prototype

```
IStageMonitorSessionManager::~IStageMonitorSessionManager()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905447"></a>

## IStageMonitorSessionManager::CreateSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 17 · prototype

```
TSharedPtr<IStageMonitorSession> IStageMonitorSessionManager::CreateSession()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905448"></a>

## IStageMonitorSessionManager::LoadSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 23 · prototype

```
bool IStageMonitorSessionManager::LoadSession(const FString & FileName)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905449"></a>

## IStageMonitorSessionManager::SaveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 29 · prototype

```
bool IStageMonitorSessionManager::SaveSession(const FString & FileName)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905450"></a>

## IStageMonitorSessionManager::GetActiveSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 32 · prototype

```
TSharedPtr<IStageMonitorSession> IStageMonitorSessionManager::GetActiveSession()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905451"></a>

## IStageMonitorSessionManager::GetLoadedSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 35 · prototype

```
TSharedPtr<IStageMonitorSession> IStageMonitorSessionManager::GetLoadedSession()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905452"></a>

## IStageMonitorSessionManager::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 40 · prototype

```
IStageMonitorSessionManager::DECLARE_MULTICAST_DELEGATE(FOnStageMonitorSessionLoaded)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageMonitorSessionLoaded). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905453"></a>

## IStageMonitorSessionManager::OnStageMonitorSessionLoaded

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 41 · prototype

```
FOnStageMonitorSessionLoaded & IStageMonitorSessionManager::OnStageMonitorSessionLoaded()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905454"></a>

## IStageMonitorSessionManager::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 46 · prototype

```
IStageMonitorSessionManager::DECLARE_MULTICAST_DELEGATE(FOnStageMonitorSessionSaved)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStageMonitorSessionSaved). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905455"></a>

## IStageMonitorSessionManager::OnStageMonitorSessionSaved

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitor/Public/IStageMonitorSessionManager.h, строка 47 · prototype

```
FOnStageMonitorSessionSaved & IStageMonitorSessionManager::OnStageMonitorSessionSaved()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905456"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitorCommonModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,StageMonitorCommon)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-905457"></a>

## StageMonitorUtils::GetInstanceDescriptor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitorUtils.cpp, строка 14 · function

```
FStageInstanceDescriptor StageMonitorUtils::GetInstanceDescriptor()
```

AST · строки 14–40

```
16 Объявляет — FStageInstanceDescriptor Descriptor;
19 Записывает в Descriptor.MachineName значение CachedComputerName
20 Записывает в Descriptor.ProcessId значение FPlatformProcess::GetCurrentProcessId()
22 Если (GEngine)
24   Если (const UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>())
26     Записывает в Descriptor.RolesStringified значение VPRolesSubsystem->GetActiveRolesString()
30 Записывает в Descriptor.FriendlyName значение GetDefault<UStageMonitoringSettings>()->CommandLineFriendlyName
31 Если (Descriptor.FriendlyName == NAME_None)
33   Объявляет — const FString TempName = FString::Printf(TEXT("%s:%d"), *Descriptor.MachineName, Descriptor.ProcessId);
34   Записывает в Descriptor.FriendlyName значение *TempName
37 Записывает в Descriptor.SessionId значение GetDefault<UStageMonitoringSettings>()->GetStageSessionId()
39 Возвращает Descriptor
```

<a id="sym-905458"></a>

## UStageMonitoringSettings::UStageMonitoringSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 7 · function

```
UStageMonitoringSettings::UStageMonitoringSettings()
```

AST · строки 7–16

```
9 Объявляет — int32 CommandLineSessionIdTmp = 0;
10 Если (FParse::Value(FCommandLine::Get(), TEXT("-StageSessionId="), CommandLineSessionIdTmp))
12   Записывает в CommandLineSessionId значение CommandLineSessionIdTmp
15 Вызывает FParse::Value(FCommandLine::Get(), TEXT("-StageFriendlyName="), CommandLineFriendlyName)
```

<a id="sym-905459"></a>

## UStageMonitoringSettings::GetCategoryName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 18 · function

```
FName UStageMonitoringSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает TEXT("Plugins")
```

<a id="sym-905460"></a>

## UStageMonitoringSettings::GetSectionText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 24 · function

```
FText UStageMonitoringSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "StageMonitoringPlugin", "StageMonitorSettingsSection", "Stage Monitor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает NSLOCTEXT("StageMonitoringPlugin", "StageMonitorSettingsSection", "Stage Monitor")
```

<a id="sym-905461"></a>

## UStageMonitoringSettings::GetStageSessionId

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 30 · function

```
int32 UStageMonitoringSettings::GetStageSessionId() const
```

AST · строки 30–38

```
32 Если (CommandLineSessionId.IsSet())
34   Возвращает CommandLineSessionId.GetValue()
37 Возвращает StageSessionId
```

<a id="sym-905462"></a>

## FStageMonitorSettings::FStageMonitorSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 40 · function

```
FStageMonitorSettings::FStageMonitorSettings()
```

AST · строки 40–47

```
42 Объявляет — int32 bCommandLineAutoStartTemp = 0;
43 Если (FParse::Value(FCommandLine::Get(), TEXT("-StageMonitorAutoStart="), bCommandLineAutoStartTemp))
45   Записывает в bCommandLineAutoStart значение bCommandLineAutoStartTemp == 1
```

<a id="sym-905463"></a>

## FStageMonitorSettings::ShouldAutoStartOnLaunch

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Private/StageMonitoringSettings.cpp, строка 49 · function

```
bool FStageMonitorSettings::ShouldAutoStartOnLaunch() const
```

AST · строки 49–57

```
51 Если (bCommandLineAutoStart.IsSet())
53   Возвращает bCommandLineAutoStart.GetValue()
56 Возвращает bAutoStart
```

<a id="sym-905464"></a>

## FFramePerformanceProviderMessage::FFramePerformanceProviderMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitorUtils.h, строка 33 · prototype

```
FFramePerformanceProviderMessage::FFramePerformanceProviderMessage()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905465"></a>

## FFramePerformanceProviderMessage::FFramePerformanceProviderMessage

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitorUtils.h, строка 35 · function

```
FFramePerformanceProviderMessage::FFramePerformanceProviderMessage(EStageMonitorNodeStatus InStatus,float GameThreadTime,float GameThreadWaitTime,float RenderThreadTime,float RenderThreadWaitTime,float GPUTime,float IdleTime,uint64 CPUMem,uint64 GPUMem,int32 InAssetsToCompile)
```

AST с фрагментами · строки 35–52

```
39 Инициализирует — : Status(InStatus) , GameThreadMS(GameThreadTime) , GameThreadWaitMS(GameThreadWaitTime) , RenderThreadMS(RenderThreadTime) , RenderThreadWaitMS(RenderThreadWaitTime) , GPU_MS(GPUTime) , IdleTimeMS(IdleTime) , CPU_MEM(CPUMem) , GPU_MEM(GPUMem) , CompilationTasksRemaining(InAssetsToCompile)
50 Объявляет — extern ENGINE_API float GAverageFPS;
51 Записывает в AverageFPS значение GAverageFPS
```

<a id="sym-905466"></a>

## StageMonitorUtils::GetInstanceDescriptor

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitorUtils.h, строка 106 · prototype

```
FStageInstanceDescriptor StageMonitorUtils::GetInstanceDescriptor()
```

[Разбор связанной реализации](symbols-0906.md#sym-905457)

<a id="sym-905467"></a>

## FStageMessageTypeWrapper::FStageMessageTypeWrapper

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 23 · prototype

```
FStageMessageTypeWrapper::FStageMessageTypeWrapper()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905468"></a>

## FStageMessageTypeWrapper::FStageMessageTypeWrapper

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 24 · function

```
FStageMessageTypeWrapper::FStageMessageTypeWrapper(FName Type)
```

AST · строки 24–26

```
25 Инициализирует — : MessageType(Type)
26 Пустое тело функции.
```

<a id="sym-905469"></a>

## FStageMessageTypeWrapper::operator ==

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 28 · function

```
bool FStageMessageTypeWrapper::operator ==(const FStageMessageTypeWrapper & Other) const
```

Результат определяет оператор == для левого операнда MessageType и правого операнда Other.MessageType.

AST · строки 28–28

```
28 Возвращает MessageType == Other.MessageType
```

<a id="sym-905470"></a>

## FStageMessageTypeWrapper::operator ==

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 29 · function

```
bool FStageMessageTypeWrapper::operator ==(const FName Other) const
```

Результат определяет оператор == для левого операнда MessageType и правого операнда Other.

AST · строки 29–29

```
29 Возвращает MessageType == Other
```

<a id="sym-905471"></a>

## GetTypeHash

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 36 · function

```
uint32 GetTypeHash(const FStageMessageTypeWrapper & TypeWrapper)
```

Возвращает результат GetTypeHash с аргументами TypeWrapper.MessageType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GetTypeHash(TypeWrapper.MessageType)
```

<a id="sym-905472"></a>

## FStageMonitorSettings::FStageMonitorSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 144 · prototype

```
FStageMonitorSettings::FStageMonitorSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905462)

<a id="sym-905473"></a>

## FStageMonitorSettings::ShouldAutoStartOnLaunch

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 147 · prototype

```
bool FStageMonitorSettings::ShouldAutoStartOnLaunch() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905463)

Комментарий исходника

```
Returns true if Monitor should start on launch. Can be overriden through commandline
```

<a id="sym-905474"></a>

## UStageMonitoringSettings::UStageMonitoringSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 190 · prototype

```
UStageMonitoringSettings::UStageMonitoringSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905458)

<a id="sym-905475"></a>

## UStageMonitoringSettings::GetCategoryName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 193 · prototype

```
FName UStageMonitoringSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905459)

Комментарий исходника

```
~ Begin UDevelopperSettings interface
```

<a id="sym-905476"></a>

## UStageMonitoringSettings::GetSectionText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 195 · prototype

```
FText UStageMonitoringSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905460)

<a id="sym-905477"></a>

## UStageMonitoringSettings::GetStageSessionId

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorCommon/Public/StageMonitoringSettings.h, строка 201 · prototype

```
int32 UStageMonitoringSettings::GetStageSessionId() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905461)

Комментарий исходника

```
Returns current SessionId either based on settings or overriden by commandline
```

<a id="sym-905478"></a>

## StageMonitorUtilities::CreateApp

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 41 · function

```
TSharedRef<SDockTab> StageMonitorUtilities::CreateApp(const FSpawnTabArgs & Args)
```

AST · строки 41–48

```
43 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SStageMonitorPanel) ]
```

<a id="sym-905479"></a>

## SStageMonitorPanel::RegisterNomadTabSpawner

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 52 · function

```
void SStageMonitorPanel::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 52–75

```
54 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(StageMonitorUtilities::NAME_LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); LevelEditorTabManager->RegisterTabSpawner(StageMonitorUtilities::NAME_App, FOnSpawnTab::CreateStatic(&StageMonitorUtilities::CreateApp)) .SetDisplayName(LOCTEXT("TabTitle", "Stage Monitor")) .SetTooltipText(LOCTEXT("TooltipText", "Monitor performance data from stage machines")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FStageMonitorEditorStyle::Get().GetStyleSetName(), "StageMonitor.TabIcon")); };
66 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(StageMonitorUtilities::NAME_LevelEditorModuleName);
67 Если (LevelEditorModule.GetLevelEditorTabManager())
69   Вызывает RegisterTabSpawner()
71 Иначе
73   Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-905480"></a>

## SStageMonitorPanel::RegisterNomadTabSpawner::__anonee8c69480102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 55 · function

```
SStageMonitorPanel::RegisterNomadTabSpawner::__anonee8c69480102()
```

Лямбда AST · строки 55–64

```
54 Захват лямбды — [InWorkspaceItem]
56 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(StageMonitorUtilities::NAME_LevelEditorModuleName);
57 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
59 Вызывает LevelEditorTabManager->RegisterTabSpawner(StageMonitorUtilities::NAME_App, FOnSpawnTab::CreateStatic(&StageMonitorUtilities::CreateApp)) .SetDisplayName(LOCTEXT("TabTitle", "Stage Monitor")) .SetTooltipText(LOCTEXT("TooltipText", "Monitor performance data from stage machines")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FStageMonitorEditorStyle::Get().GetStyleSetName(), "StageMonitor.TabIcon"))
```

<a id="sym-905481"></a>

## SStageMonitorPanel::UnregisterNomadTabSpawner

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 77 · function

```
void SStageMonitorPanel::UnregisterNomadTabSpawner()
```

AST · строки 77–94

```
79 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded(StageMonitorUtilities::NAME_LevelEditorModuleName))
81   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(StageMonitorUtilities::NAME_LevelEditorModuleName);
82   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
83   Если (LevelEditorModule)
85     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
86     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
89   Если (LevelEditorTabManager.IsValid())
91     Вызывает LevelEditorTabManager->UnregisterTabSpawner(StageMonitorUtilities::NAME_App)
```

<a id="sym-905482"></a>

## SStageMonitorPanel::GetPanelInstance

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 96 · function

```
TSharedPtr<SStageMonitorPanel> SStageMonitorPanel::GetPanelInstance()
```

Возвращает результат SStageMonitorPanel::PanelInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает SStageMonitorPanel::PanelInstance.Pin()
```

<a id="sym-905483"></a>

## SStageMonitorPanel::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 102 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SStageMonitorPanel::Construct(const FArguments & InArgs)
```

AST · строки 102–254

```
104 Записывает в PanelInstance значение StaticCastSharedRef<SStageMonitorPanel>(AsShared())
107 Вызывает IStageMonitorModule::Get().GetStageMonitorSessionManager().OnStageMonitorSessionLoaded().AddSP(this, &SStageMonitorPanel::OnStageMonitorSessionLoaded)
108 Вызывает IStageMonitorModule::Get().GetStageMonitorSessionManager().OnStageMonitorSessionSaved().AddSP(this, &SStageMonitorPanel::OnStageMonitorSessionSaved)
110 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Toolbar + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 5.f) [ MakeToolbarWidget() ] + SVerticalBox::Slot() .Padding(5.f, 5.f, 5.f, 5.f) .FillHeight(.8) [ SNew(SSplitter) .Orientation(Orient_Vertical) + SSplitter::Slot() .Value(.25f) [ // Data Provider List SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SAssignNew(DataProviderList, SDataProviderListView, CurrentSession) ] ] + SSplitter::Slot() .Value(.75f) [ // Data Provider Activities SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SAssignNew(DataProviderActivities, SDataProviderActivities, SharedThis<SStageMonitorPanel>(this), CurrentSession) ] ] ] // Monitor status + SVerticalBox::Slot() .Padding(5.f, 5.f, 5.f, 5.f) .AutoHeight() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(4.f, 4.f, 4.f, 4.f)) [ SNew(SHorizontalBox) //Monitor session info + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(STextBlock) .Text(LOCTEXT("MonitorSession", "CurrentSession : ")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(STextBlock) .Text(this, &SStageMonitorPanel::GetCurrentSessionInfo) ] // Spacer + SHorizontalBox::Slot() [ SNew(SSpacer) ] // Monitor status + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(STextBlock) .Text(LOCTEXT("MonitorStatus", "Monitor Status : ")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .Padding(10.f, 10.f, 10.f, 10.f) [ SNew(SCheckBox) .Style(FStageMonitorEditorStyle::Get(), "ViewMode") .ToolTipText(LOCTEXT("ActivateMonitorTooltip", "Start / stop monitor")) .IsChecked(this, &SStageMonitorPanel::IsMonitorActive) .OnCheckStateChanged(this, &SStageMonitorPanel::OnMonitorStateChanged) [ SNew(STextBlock) .Text(this, &SStageMonitorPanel::GetMonitorStatus) ] ] ] ] ] + SOverlay::Slot() [ //Overlay present when saving/loading requests are being done SNew(SBorder) .BorderImage(FAppStyle::GetBrush("SettingsEditor.CheckoutWarningBorder")) .BorderBackgroundColor(FLinearColor(0.2f, 0.2f, 0.2f, 0.5f)) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) .Visibility(this, &SStageMonitorPanel::GetThrobberVisibility) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SCircularThrobber) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SButton) .ContentPadding(FMargin(4.f, 2.f)) .OnClicked(this, &SStageMonitorPanel::OnCancelRequest) [ SNew(STextBlock) .Text(LOCTEXT("CancelLabel", "Cancel")) ] ] ] ] ] ]
253 Вызывает RefreshDisplayedSession()
```

<a id="sym-905484"></a>

## SStageMonitorPanel::MakeToolbarWidget

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 256 · function

```
TSharedRef<SWidget> SStageMonitorPanel::MakeToolbarWidget()
```

AST · строки 256–444

```
258 Объявляет — TSharedRef<SWidget> Toolbar = SNew(SBorder) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 5.f, 5.f, 5.f)) [ SNew(SHorizontalBox) //Live/Preview mode + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SCheckBox) .Style(FStageMonitorEditorStyle::Get(), "ViewMode") .ToolTipText(LOCTEXT("ViewModeTooltip", "Toggles view mode between live session and loaded session")) .IsChecked(this, &SStageMonitorPanel::GetViewMode) .OnCheckStateChanged(this, &SStageMonitorPanel::OnViewModeChanged) ] // Load previous session + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("LoadSession", "Loads a previous stage monitoring session.")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStageMonitorPanel::OnLoadSessionClicked) .IsEnabled(MakeAttributeLambda([this] { return !bIsShowingLiveSession; })) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Folder_Open) .ColorAndOpacity(FLinearColor::White) ] ] // Save current session + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("SaveSession", "Save current stage monitoring session.")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStageMonitorPanel::OnSaveSessionClicked) .IsEnabled(MakeAttributeLambda([this] { return bIsShowingLiveSession; })) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FText::FromString(FString(TEXT("\xf0c7"))) /*fa-save*/) .ColorAndOpacity(FLinearColor::White) ] ] // Clear entries buttons + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ClearButton_ToolTip", "Clear unresponsive providers and all entries.")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStageMonitorPanel::OnClearClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Eraser) .ColorAndOpacity(FLinearColor::White) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SStageMonitorPanel::OnClearBuildMenu) ] ] // todo : Show Message Viewer /*+ SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ShowMessageViewer_ToolTip", "Open the message viewer")) .ContentPadding(FMargin(4, 2)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStageMonitorPanel::OnShowMessageViewerClicked) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericViewButton")) ] ]*/ // Settings button + SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .ToolTipText(LOCTEXT("ShowProjectSettings_Tip", "Show the StageMonitor project settings")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SStageMonitorPanel::OnShowProjectSettingsClicked) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Cogs) .ColorAndOpacity(FLinearColor::White) ] ] // Spacer + SHorizontalBox::Slot() [ SNew(SSpacer) ] // Stage status + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f) [ // Stage status icon SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.18")) .Text(FEditorFontGlyphs::Circle) .ColorAndOpacity(this, &SStageMonitorPanel::GetStageStatus) ] // Stage status text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f) [ SNew(SVerticalBox) // Critical state text + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CriticalStateHeader", "Critical Source Name")) .ColorAndOpacity(FLinearColor::White) ] + SVerticalBox::Slot() .FillHeight(1.0f) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(this, &SStageMonitorPanel::GetStageActiveStateReasonText) .TextStyle(FAppStyle::Get(), "LargeText") .ColorAndOpacity(FLinearColor::White) ] ] ] ];
443 Возвращает Toolbar
```

<a id="sym-905485"></a>

## SStageMonitorPanel::MakeToolbarWidget::__anonee8c69480202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 289 · function

```
SStageMonitorPanel::MakeToolbarWidget::__anonee8c69480202
```

Лямбда AST · строки 289–289

```
289 Захват лямбды — [this]
289 Возвращает !bIsShowingLiveSession
```

<a id="sym-905486"></a>

## SStageMonitorPanel::MakeToolbarWidget::__anonee8c69480302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 310 · function

```
SStageMonitorPanel::MakeToolbarWidget::__anonee8c69480302
```

Лямбда AST · строки 310–310

```
310 Захват лямбды — [this]
310 Возвращает bIsShowingLiveSession
```

<a id="sym-905487"></a>

## SStageMonitorPanel::OnClearClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 448 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION FReply SStageMonitorPanel::OnClearClicked()
```

AST · строки 448–454

```
450 Вызывает OnClearUnresponsiveProvidersClicked()
451 Вызывает OnClearEntriesClicked()
453 Возвращает FReply::Handled()
```

<a id="sym-905488"></a>

## SStageMonitorPanel::OnClearEntriesClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 456 · function

```
void SStageMonitorPanel::OnClearEntriesClicked()
```

AST · строки 456–462

```
458 Если (CurrentSession.IsValid())
460   Вызывает CurrentSession->ClearAll()
```

<a id="sym-905489"></a>

## SStageMonitorPanel::OnClearUnresponsiveProvidersClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 464 · function

```
void SStageMonitorPanel::OnClearUnresponsiveProvidersClicked()
```

AST · строки 464–470

```
466 Если (CurrentSession.IsValid())
468   Вызывает CurrentSession->ClearUnresponsiveProviders()
```

<a id="sym-905490"></a>

## SStageMonitorPanel::OnClearBuildMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 472 · function

```
TSharedRef<SWidget> SStageMonitorPanel::OnClearBuildMenu()
```

AST · строки 472–500

```
474 Объявляет — constexpr bool bShouldCloseMenuAfterSelection = true;
475 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseMenuAfterSelection, nullptr);
478 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearUnresponsiveProvidersLabel", "Clear Unresponsive Providers"), LOCTEXT("ClearUnresponsiveProvidersTooltip", "Clears providers that not communicating anymore."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStageMonitorPanel::OnClearUnresponsiveProvidersClicked), FCanExecuteAction(), FIsActionChecked()) )
489 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearEntriesLabel", "Clear All Entries"), LOCTEXT("ClearEntriesTooltip", "Clears all entries received during the session."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SStageMonitorPanel::OnClearEntriesClicked), FCanExecuteAction(), FIsActionChecked()) )
499 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-905491"></a>

## SStageMonitorPanel::OnShowProjectSettingsClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 502 · function

```
FReply SStageMonitorPanel::OnShowProjectSettingsClicked()
```

AST · строки 502–506

```
504 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "StageMonitoringSettings")
505 Возвращает FReply::Handled()
```

<a id="sym-905492"></a>

## SStageMonitorPanel::OnLoadSessionClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 508 · function

```
FReply SStageMonitorPanel::OnLoadSessionClicked()
```

AST · строки 508–540

```
510 Если (bIsShowingLiveSession == false && bIsWaitingForAsyncResult == false)
512   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
513   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
514   Объявляет — const FString FileTypes = "StageSession|*.json";
515   Объявляет — const FString Title = "Import previously saved stage monitoring session";
516   Объявляет — const FString DefaultPath;
517   Объявляет — const FString DefaultFile = TEXT("StageData.json");
519   Объявляет — TArray<FString> OutFilenames;
520   Объявляет — const bool bFileSelected = DesktopPlatform->OpenFileDialog( ParentWindowWindowHandle , Title , DefaultPath , DefaultFile , FileTypes , EFileDialogFlags::None , OutFilenames );
530   Если (bFileSelected && OutFilenames.Num() > 0)
532     Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(OutFilenames[0]);
533     Записывает в bIsWaitingForAsyncResult значение IStageMonitorModule::Get().GetStageMonitorSessionManager().LoadSession(FullPath)
536   Возвращает FReply::Handled()
539 Возвращает FReply::Unhandled()
```

<a id="sym-905493"></a>

## SStageMonitorPanel::OnSaveSessionClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 542 · function

```
FReply SStageMonitorPanel::OnSaveSessionClicked()
```

AST · строки 542–574

```
544 Если (bIsShowingLiveSession == true && bIsWaitingForAsyncResult == false)
546   Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
547   Объявляет — const void* ParentWindowWindowHandle = FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr);
548   Объявляет — const FString FileTypes = "StageSession|*.json";
549   Объявляет — const FString Title = "Save current stage monitoring data";
550   Объявляет — const FString DefaultPath;
551   Объявляет — const FString DefaultFile = TEXT("StageData.json");
553   Объявляет — TArray<FString> OutFilenames;
554   Объявляет — const bool bFileSelected = DesktopPlatform->SaveFileDialog( ParentWindowWindowHandle , Title , DefaultPath , DefaultFile , FileTypes , EFileDialogFlags::None , OutFilenames );
564   Если (bFileSelected && OutFilenames.Num() > 0)
566     Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(OutFilenames[0]);
567     Записывает в bIsWaitingForAsyncResult значение IStageMonitorModule::Get().GetStageMonitorSessionManager().SaveSession(FullPath)
570   Возвращает FReply::Handled()
573 Возвращает FReply::Unhandled()
```

<a id="sym-905494"></a>

## SStageMonitorPanel::GetStageStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 576 · function

```
FSlateColor SStageMonitorPanel::GetStageStatus() const
```

AST · строки 576–584

```
578 Если (CurrentSession.IsValid() && CurrentSession->IsStageInCriticalState())
580   Возвращает FLinearColor::Red
583 Возвращает FLinearColor::Green
```

<a id="sym-905495"></a>

## SStageMonitorPanel::GetStageActiveStateReasonText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 586 · function

```
FText SStageMonitorPanel::GetStageActiveStateReasonText() const
```

AST · строки 586–594

```
588 Если (CurrentSession.IsValid())
590   Возвращает FText::FromName(CurrentSession->GetCurrentCriticalStateSource())
593 Возвращает FText::GetEmpty()
```

<a id="sym-905496"></a>

## SStageMonitorPanel::GetMonitorStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 596 · function

```
FText SStageMonitorPanel::GetMonitorStatus() const
```

AST · строки 596–607

```
598 Объявляет — IStageMonitor& StageMonitor = IStageMonitorModule::Get().GetStageMonitor();
599 Если (StageMonitor.IsActive())
601   Возвращает LOCTEXT("MonitorStatusActive", "Active")
603 Иначе
605   Возвращает LOCTEXT("MonitorStatusInactive", "Inactive")
```

<a id="sym-905497"></a>

## SStageMonitorPanel::IsMonitorActive

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 609 · function

```
ECheckBoxState SStageMonitorPanel::IsMonitorActive() const
```

AST · строки 609–613

```
611 Объявляет — IStageMonitor& StageMonitor = IStageMonitorModule::Get().GetStageMonitor();
612 Возвращает StageMonitor.IsActive() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-905498"></a>

## SStageMonitorPanel::OnMonitorStateChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 615 · function

```
void SStageMonitorPanel::OnMonitorStateChanged(ECheckBoxState NewState)
```

AST · строки 615–618

```
617 Вызывает IStageMonitorModule::Get().EnableMonitor(NewState == ECheckBoxState::Checked)
```

<a id="sym-905499"></a>

## SStageMonitorPanel::GetCurrentSessionInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 620 · function

```
FText SStageMonitorPanel::GetCurrentSessionInfo() const
```

AST · строки 620–630

```
622 Если (CurrentSession)
624   Возвращает FText::FromString(CurrentSession->GetSessionName())
626 Иначе
628   Возвращает LOCTEXT("SessionInfoLive", "None")
```

<a id="sym-905500"></a>

## SStageMonitorPanel::OnStageMonitorSessionLoaded

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 632 · function

```
void SStageMonitorPanel::OnStageMonitorSessionLoaded()
```

AST · строки 632–639

```
634 Если (bIsWaitingForAsyncResult && bIsShowingLiveSession == false)
636   Вызывает RefreshDisplayedSession()
637   Записывает в bIsWaitingForAsyncResult значение false
```

<a id="sym-905501"></a>

## SStageMonitorPanel::OnStageMonitorSessionSaved

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 641 · function

```
void SStageMonitorPanel::OnStageMonitorSessionSaved()
```

AST · строки 641–647

```
643 Если (bIsWaitingForAsyncResult && bIsShowingLiveSession == true)
645   Записывает в bIsWaitingForAsyncResult значение false
```

<a id="sym-905502"></a>

## SStageMonitorPanel::GetViewMode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 649 · function

```
ECheckBoxState SStageMonitorPanel::GetViewMode() const
```

AST · строки 649–659

```
651 Если (bIsShowingLiveSession)
653   Возвращает ECheckBoxState::Checked
655 Иначе
657   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-905503"></a>

## SStageMonitorPanel::OnViewModeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 661 · function

```
void SStageMonitorPanel::OnViewModeChanged(ECheckBoxState NewState)
```

AST · строки 661–674

```
663 Если (NewState == ECheckBoxState::Checked)
665   Записывает в bIsShowingLiveSession значение true
668 Иначе
670   Записывает в bIsShowingLiveSession значение false
673 Вызывает RefreshDisplayedSession()
```

<a id="sym-905504"></a>

## SStageMonitorPanel::RefreshDisplayedSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 676 · function

```
void SStageMonitorPanel::RefreshDisplayedSession()
```

AST · строки 676–693

```
678 Объявляет — TSharedPtr<IStageMonitorSession> PreviousSession = CurrentSession;
679 Если (bIsShowingLiveSession)
681   Записывает в CurrentSession значение IStageMonitorModule::Get().GetStageMonitorSessionManager().GetActiveSession()
683 Иначе
685   Записывает в CurrentSession значение IStageMonitorModule::Get().GetStageMonitorSessionManager().GetLoadedSession()
688 Если (CurrentSession != PreviousSession)
690   Вызывает DataProviderList->RefreshMonitorSession(CurrentSession)
691   Вызывает DataProviderActivities->RefreshMonitorSession(CurrentSession)
```

<a id="sym-905505"></a>

## SStageMonitorPanel::GetThrobberVisibility

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 695 · function

```
EVisibility SStageMonitorPanel::GetThrobberVisibility() const
```

Выбирает возвращаемое выражение по условию bIsWaitingForAsyncResult. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 695–698

```
697 Возвращает bIsWaitingForAsyncResult ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-905506"></a>

## SStageMonitorPanel::OnCancelRequest

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.cpp, строка 700 · function

```
FReply SStageMonitorPanel::OnCancelRequest()
```

AST · строки 700–709

```
703 Если (bIsWaitingForAsyncResult)
705   Записывает в bIsWaitingForAsyncResult значение false
708 Возвращает FReply::Handled()
```

<a id="sym-905507"></a>

## SStageMonitorPanel::~SStageMonitorPanel

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 22 · prototype

```
SStageMonitorPanel::~SStageMonitorPanel()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905508"></a>

## SStageMonitorPanel::RegisterNomadTabSpawner

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 24 · prototype

```
void SStageMonitorPanel::RegisterNomadTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0906.md#sym-905479)

<a id="sym-905509"></a>

## SStageMonitorPanel::UnregisterNomadTabSpawner

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 25 · prototype

```
void SStageMonitorPanel::UnregisterNomadTabSpawner()
```

[Разбор связанной реализации](symbols-0906.md#sym-905481)

<a id="sym-905510"></a>

## SStageMonitorPanel::GetPanelInstance

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 26 · prototype

```
TSharedPtr<SStageMonitorPanel> SStageMonitorPanel::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0906.md#sym-905482)

<a id="sym-905511"></a>

## SStageMonitorPanel::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 34 · function

```
SStageMonitorPanel::SLATE_BEGIN_ARGS(SStageMonitorPanel)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-905512"></a>

## SStageMonitorPanel::SLATE_END_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 35 · prototype

```
SStageMonitorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-905513"></a>

## SStageMonitorPanel::MakeToolbarWidget

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 42 · prototype

```
TSharedRef<SWidget> SStageMonitorPanel::MakeToolbarWidget()
```

[Разбор связанной реализации](symbols-0906.md#sym-905484)

Комментарий исходника

```
Make the toolbar widgets
```

<a id="sym-905514"></a>

## SStageMonitorPanel::OnClearClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 45 · prototype

```
FReply SStageMonitorPanel::OnClearClicked()
```

Комментарий исходника

```
Handles clear everything button clicked
```

<a id="sym-905515"></a>

## SStageMonitorPanel::OnClearEntriesClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 48 · prototype

```
void SStageMonitorPanel::OnClearEntriesClicked()
```

[Разбор связанной реализации](symbols-0906.md#sym-905488)

Комментарий исходника

```
Clears all entries from the current session
```

<a id="sym-905516"></a>

## SStageMonitorPanel::OnClearUnresponsiveProvidersClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 51 · prototype

```
void SStageMonitorPanel::OnClearUnresponsiveProvidersClicked()
```

[Разбор связанной реализации](symbols-0906.md#sym-905489)

Комментарий исходника

```
Clears all unresponsive providers
```

<a id="sym-905517"></a>

## SStageMonitorPanel::OnClearBuildMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 54 · prototype

```
TSharedRef<SWidget> SStageMonitorPanel::OnClearBuildMenu()
```

[Разбор связанной реализации](symbols-0906.md#sym-905490)

Комментарий исходника

```
Builds a menu for specific clearing option
```

<a id="sym-905518"></a>

## SStageMonitorPanel::OnShowProjectSettingsClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 57 · prototype

```
FReply SStageMonitorPanel::OnShowProjectSettingsClicked()
```

[Разбор связанной реализации](symbols-0906.md#sym-905491)

Комментарий исходника

```
Handles StageMonitor settings button clicked
```

<a id="sym-905519"></a>

## SStageMonitorPanel::OnLoadSessionClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 60 · prototype

```
FReply SStageMonitorPanel::OnLoadSessionClicked()
```

[Разбор связанной реализации](symbols-0906.md#sym-905492)

Комментарий исходника

```
Handles load session button clicked
```

<a id="sym-905520"></a>

## SStageMonitorPanel::OnSaveSessionClicked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 63 · prototype

```
FReply SStageMonitorPanel::OnSaveSessionClicked()
```

[Разбор связанной реализации](symbols-0906.md#sym-905493)

Комментарий исходника

```
Handles save session button clicked
```

<a id="sym-905521"></a>

## SStageMonitorPanel::GetStageStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 66 · prototype

```
FSlateColor SStageMonitorPanel::GetStageStatus() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905494)

Комментарий исходника

```
Get the stage status
```

<a id="sym-905522"></a>

## SStageMonitorPanel::GetStageActiveStateReasonText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 69 · prototype

```
FText SStageMonitorPanel::GetStageActiveStateReasonText() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905495)

Комментарий исходника

```
Get the top reason why the stage is considered active
```

<a id="sym-905523"></a>

## SStageMonitorPanel::GetMonitorStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 72 · prototype

```
FText SStageMonitorPanel::GetMonitorStatus() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905496)

Комментарий исходника

```
Returns the monitor status whether it's actively listening for data providers or not
```

<a id="sym-905524"></a>

## SStageMonitorPanel::IsMonitorActive

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 75 · prototype

```
ECheckBoxState SStageMonitorPanel::IsMonitorActive() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905497)

Комментарий исходника

```
Returns whether the monitor is active or not for checkbox state
```

<a id="sym-905525"></a>

## SStageMonitorPanel::OnMonitorStateChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 78 · prototype

```
void SStageMonitorPanel::OnMonitorStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0906.md#sym-905498)

Комментарий исходника

```
Callback when user toggles the monitor state switch
```

<a id="sym-905526"></a>

## SStageMonitorPanel::GetCurrentSessionInfo

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 81 · prototype

```
FText SStageMonitorPanel::GetCurrentSessionInfo() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905499)

Комментарий исходника

```
Returns information about the displayed session
```

<a id="sym-905527"></a>

## SStageMonitorPanel::OnStageMonitorSessionLoaded

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 84 · prototype

```
void SStageMonitorPanel::OnStageMonitorSessionLoaded()
```

[Разбор связанной реализации](symbols-0906.md#sym-905500)

Комментарий исходника

```
Callback when a requested session was loaded
```

<a id="sym-905528"></a>

## SStageMonitorPanel::OnStageMonitorSessionSaved

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 87 · prototype

```
void SStageMonitorPanel::OnStageMonitorSessionSaved()
```

[Разбор связанной реализации](symbols-0906.md#sym-905501)

Комментарий исходника

```
Callback when a save session request was completed
```

<a id="sym-905529"></a>

## SStageMonitorPanel::GetViewMode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 90 · prototype

```
ECheckBoxState SStageMonitorPanel::GetViewMode() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905502)

Комментарий исходника

```
Returns whether we're displaying live session or loaded one
```

<a id="sym-905530"></a>

## SStageMonitorPanel::OnViewModeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 93 · prototype

```
void SStageMonitorPanel::OnViewModeChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0906.md#sym-905503)

Комментарий исходника

```
Called when view mode switch is clicked
```

<a id="sym-905531"></a>

## SStageMonitorPanel::RefreshDisplayedSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 96 · prototype

```
void SStageMonitorPanel::RefreshDisplayedSession()
```

[Разбор связанной реализации](symbols-0906.md#sym-905504)

Комментарий исходника

```
Updates UI when a new session was loaded or live mode is activated
```

<a id="sym-905532"></a>

## SStageMonitorPanel::GetThrobberVisibility

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 99 · prototype

```
EVisibility SStageMonitorPanel::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905505)

Комментарий исходника

```
When waiting for loading/saving session display the throbber
```

<a id="sym-905533"></a>

## SStageMonitorPanel::OnCancelRequest

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/SStageMonitorPanel.h, строка 102 · prototype

```
FReply SStageMonitorPanel::OnCancelRequest()
```

[Разбор связанной реализации](symbols-0906.md#sym-905506)

Комментарий исходника

```
Used to cancel loading or saving that is in progress
```

<a id="sym-905534"></a>

## FStageMessageTypeDetailCustomization::MakeInstance

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FStageMessageTypeDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FStageMessageTypeDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает MakeShareable(new FStageMessageTypeDetailCustomization)
```

<a id="sym-905535"></a>

## FStageMessageTypeDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 22 · function

```
void FStageMessageTypeDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–65

```
24 Записывает в StructPropertyHandle значение InPropertyHandle
25 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
27 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FStageMessageTypeWrapper::StaticStruct())
30 Объявляет — TArray<void*> RawData;
31 Вызывает StructPropertyHandle->AccessRawData(RawData)
33 Вызывает check(RawData.Num() == 1)
34 Объявляет — FStageMessageTypeWrapper* MessageTypeWrapper = reinterpret_cast<FStageMessageTypeWrapper*>(RawData[0]);
37 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(512) [ //Customize value to filter for our specific UStruct base type SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) [ //Show current selection name SNew(STextBlock) .Text(MakeAttributeLambda([=] { return FText::FromName(MessageTypeWrapper->MessageType); })) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .VAlign(VAlign_Center) [ //Add combo button to select from a drop down possible values SNew(SComboButton) .OnGetMenuContent(this, &FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent) .ContentPadding(FMargin(4.0, 2.0)) ] ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-905536"></a>

## FStageMessageTypeDetailCustomization::CustomizeHeader::__anonf2bef1700102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 52 · function

```
FStageMessageTypeDetailCustomization::CustomizeHeader::__anonf2bef1700102
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — [=]
52 Возвращает FText::FromName(MessageTypeWrapper->MessageType)
```

<a id="sym-905537"></a>

## FStageMessageTypeDetailCustomization::CustomizeHeader::__anonf2bef1700202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 64 · function

```
FStageMessageTypeDetailCustomization::CustomizeHeader::__anonf2bef1700202
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [=]
64 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-905538"></a>

## FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 68 · function

```
TSharedRef<SWidget> FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent()
```

AST · строки 68–141

```
71 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
73 Вызывает MenuBuilder.BeginSection("AllStageMessageTypes", LOCTEXT("AllStageMessageTypesSection", "Stage Message Types"))
75 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
77   Объявляет — UScriptStruct* Struct = *It;
78   Объявляет — const UScriptStruct* BasePeriodicMessage = FStageProviderPeriodicMessage::StaticStruct();
79   Объявляет — const UScriptStruct* BaseEventMessage = FStageProviderEventMessage::StaticStruct();
80   Объявляет — const bool bIsValidMessageStruct = (BasePeriodicMessage && Struct->IsChildOf(BasePeriodicMessage) && (Struct != BasePeriodicMessage)) || (BaseEventMessage && Struct->IsChildOf(BaseEventMessage) && (Struct != BaseEventMessage));
83   Если (bIsValidMessageStruct)
85     Вызывает MenuBuilder.AddMenuEntry ( Struct->GetDisplayNameText(), //Label Struct->GetDisplayNameText(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateLambda([this, Struct] { if (StructPropertyHandle.IsValid()) { FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty()); TArray<void*> RawData; StructPropertyHandle->AccessRawData(RawData); if (RawData.Num() == 1 && RawData[0] != nullptr) { FStageMessageTypeWrapper* PreviousValue = reinterpret_cast<FStageMessageTypeWrapper*>(RawData[0]); FStageMessageTypeWrapper NewValue; NewValue.MessageType = Struct->GetFName(); //Write out selection in the property FString TextValue; StructProperty->Struct->ExportText(TextValue, &NewValue, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr); ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success); } } }) , FCanExecuteAction() , FIsActionChecked::CreateLambda([this, Struct] { if (StructPropertyHandle.IsValid()) { FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty()); TArray<void*> RawData; StructPropertyHandle->AccessRawData(RawData); if (RawData.Num() == 1 && RawData[0] != nullptr) { FStageMessageTypeWrapper* CurrentValue = reinterpret_cast<FStageMessageTypeWrapper*>(RawData[0]); return CurrentValue->MessageType == Struct->GetFName(); } } return false; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
138 Вызывает MenuBuilder.EndSection()
140 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-905539"></a>

## FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent::__anonf2bef1700302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 93 · function

```
FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent::__anonf2bef1700302
```

Лямбда AST · строки 93–112

```
92 Захват лямбды — [this, Struct]
94 Если (StructPropertyHandle.IsValid())
96   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
98   Объявляет — TArray<void*> RawData;
99   Вызывает StructPropertyHandle->AccessRawData(RawData)
100   Если (RawData.Num() == 1 && RawData[0] != nullptr)
102     Объявляет — FStageMessageTypeWrapper* PreviousValue = reinterpret_cast<FStageMessageTypeWrapper*>(RawData[0]);
103     Объявляет — FStageMessageTypeWrapper NewValue;
104     Записывает в NewValue.MessageType значение Struct->GetFName()
107     Объявляет — FString TextValue;
108     Вызывает StructProperty->Struct->ExportText(TextValue, &NewValue, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
109     Вызывает ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-905540"></a>

## FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent::__anonf2bef1700402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.cpp, строка 115 · function

```
FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent::__anonf2bef1700402
```

Лямбда AST · строки 115–130

```
114 Захват лямбды — [this, Struct]
116 Если (StructPropertyHandle.IsValid())
118   Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
120   Объявляет — TArray<void*> RawData;
121   Вызывает StructPropertyHandle->AccessRawData(RawData)
122   Если (RawData.Num() == 1 && RawData[0] != nullptr)
124     Объявляет — FStageMessageTypeWrapper* CurrentValue = reinterpret_cast<FStageMessageTypeWrapper*>(RawData[0]);
125     Возвращает CurrentValue->MessageType == Struct->GetFName()
129 Возвращает false
```

<a id="sym-905541"></a>

## FStageMessageTypeDetailCustomization::MakeInstance

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.h, строка 13 · prototype

```
TSharedRef<IPropertyTypeCustomization> FStageMessageTypeDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0906.md#sym-905534)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-905542"></a>

## FStageMessageTypeDetailCustomization::CustomizeHeader

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.h, строка 17 · prototype

```
void FStageMessageTypeDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0906.md#sym-905535)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-905543"></a>

## FStageMessageTypeDetailCustomization::CustomizeChildren

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.h, строка 18 · function

```
void FStageMessageTypeDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-905544"></a>

## FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMessageTypeDetailCustomization.h, строка 21 · prototype

```
TSharedRef<SWidget> FStageMessageTypeDetailCustomization::HandleSourceComboButtonMenuContent()
```

[Разбор связанной реализации](symbols-0906.md#sym-905538)

<a id="sym-905545"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogStageMonitorEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-905546"></a>

## FStageMonitorEditorModule::StartupModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.cpp, строка 19 · function

```
void FStageMonitorEditorModule::StartupModule()
```

AST · строки 19–34

```
21 Вызывает SStageMonitorPanel::RegisterNomadTabSpawner(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory())
23 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
24 Если (SettingsModule)
26   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Stage Monitor Editor", LOCTEXT("StageMonitorEditorName", "Stage Monitor Editor"), LOCTEXT("StageMonitorEditorDescription", "Configure the editor aspects of StageMonitor plugin."), GetMutableDefault<UStageMonitorEditorSettings>())
33 Вызывает RegisterCustomizations()
```

<a id="sym-905547"></a>

## FStageMonitorEditorModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.cpp, строка 36 · function

```
void FStageMonitorEditorModule::ShutdownModule()
```

AST · строки 36–50

```
38 Если (!IsRunningCommandlet() && UObjectInitialized() && !IsEngineExitRequested())
40   Вызывает UnregisterCustomizations()
42   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
43   Если (SettingsModule != nullptr)
45     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Stage Monitor Editor")
48   Вызывает SStageMonitorPanel::UnregisterNomadTabSpawner()
```

<a id="sym-905548"></a>

## FStageMonitorEditorModule::RegisterCustomizations

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.cpp, строка 52 · function

```
void FStageMonitorEditorModule::RegisterCustomizations()
```

AST · строки 52–56

```
54 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FStageMessageTypeWrapper::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FStageMessageTypeDetailCustomization::MakeInstance))
```

<a id="sym-905549"></a>

## FStageMonitorEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.cpp, строка 58 · function

```
void FStageMonitorEditorModule::UnregisterCustomizations()
```

AST · строки 58–65

```
60 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor");
61 Если (PropertyEditorModule)
63   Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FStageMessageTypeWrapper::StaticStruct()->GetFName())
```

<a id="sym-905550"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStageMonitorEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-905551"></a>

## FStageMonitorEditorModule::StartupModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.h, строка 16 · prototype

```
void FStageMonitorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905546)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-905552"></a>

## FStageMonitorEditorModule::ShutdownModule

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.h, строка 17 · prototype

```
void FStageMonitorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905547)

<a id="sym-905553"></a>

## FStageMonitorEditorModule::RegisterCustomizations

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.h, строка 22 · prototype

```
void FStageMonitorEditorModule::RegisterCustomizations()
```

[Разбор связанной реализации](symbols-0906.md#sym-905548)

Комментарий исходника

```
Registers detail customization for stage monitoring types
```

<a id="sym-905554"></a>

## FStageMonitorEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorModule.h, строка 25 · prototype

```
void FStageMonitorEditorModule::UnregisterCustomizations()
```

[Разбор связанной реализации](symbols-0906.md#sym-905549)

Комментарий исходника

```
Unregisters registered customizations
```

<a id="sym-905555"></a>

## FStageMonitorEditorStyle::FStageMonitorEditorStyle

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.cpp, строка 16 · function

```
FStageMonitorEditorStyle::FStageMonitorEditorStyle()
```

AST · строки 16–59

```
17 Инициализирует — : FSlateStyleSet("StageMonitorEditorStyle")
19 Объявляет — const FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("StageMonitoring"))->GetContentDir();
20 Вызывает SetContentRoot(ContentDir)
21 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
25 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
26 Вызывает Set("StageMonitor.TabIcon", new IMAGE_BRUSH_SVG("StageMonitor", Icon20x20))
31 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
32 Объявляет — FTableRowStyle CriticalStateRow(FCoreStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row"));
33 Вызывает CriticalStateRow.SetEvenRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.2f, 0.0f, 0.0f, 0.1f))) .SetOddRowBackgroundBrush(FSlateColorBrush(FLinearColor(0.2f, 0.0f, 0.0f, 0.1f)))
36 Вызывает Set("TableView.CriticalStateRow", CriticalStateRow)
41 Объявляет — FCheckBoxStyle SwitchStyle = FCheckBoxStyle() .SetForegroundColor(FLinearColor::White) .SetUncheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetUncheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_OFF.png")), FVector2D(28.0F, 14.0F))) .SetCheckedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedHoveredImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetCheckedPressedImage(FSlateImageBrush(RootToContentDir(TEXT("Switch_ON.png")), FVector2D(28.0F, 14.0F))) .SetPadding(FMargin(0, 0, 0, 1));
51 Вызывает Set("ViewMode", SwitchStyle)
56 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
58 Операция — #undef IMAGE_BRUSH
```

<a id="sym-905556"></a>

## FStageMonitorEditorStyle::~FStageMonitorEditorStyle

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.cpp, строка 61 · function

```
FStageMonitorEditorStyle::~FStageMonitorEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-905557"></a>

## FStageMonitorEditorStyle::Get

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.cpp, строка 66 · function

```
FStageMonitorEditorStyle & FStageMonitorEditorStyle::Get()
```

Границы Ctags · строки 66–70

```
68 Объявляет — static FStageMonitorEditorStyle Inst;
69 Возвращает Inst
```

<a id="sym-905558"></a>

## FStageMonitorEditorStyle::Get

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.h, строка 14 · prototype

```
FStageMonitorEditorStyle & FStageMonitorEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0906.md#sym-905557)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-905559"></a>

## FStageMonitorEditorStyle::FStageMonitorEditorStyle

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.h, строка 18 · prototype

```
FStageMonitorEditorStyle::FStageMonitorEditorStyle()
```

[Разбор связанной реализации](symbols-0906.md#sym-905555)

<a id="sym-905560"></a>

## FStageMonitorEditorStyle::~FStageMonitorEditorStyle

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/StageMonitorEditorStyle.h, строка 19 · prototype

```
FStageMonitorEditorStyle::~FStageMonitorEditorStyle()
```

[Разбор связанной реализации](symbols-0906.md#sym-905556)

<a id="sym-905561"></a>

## SDataProviderActivities::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 34 · function

```
void SDataProviderActivities::Construct(const FArguments & InArgs,TSharedPtr<SStageMonitorPanel> InOwnerPanel,const TWeakPtr<IStageMonitorSession> & InSession)
```

AST · строки 34–117

```
36 Записывает в OwnerPanel значение InOwnerPanel
38 Вызывает AttachToMonitorSession(InSession)
40 Объявляет — FDetailsViewArgs DetailsViewArgs;
41 Записывает в DetailsViewArgs.bUpdatesFromSelection значение true
42 Записывает в DetailsViewArgs.bLockable значение false
43 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
44 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
45 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
46 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
47 Записывает в DetailsViewArgs.bShowOptions значение false
49 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
51 Объявляет — FStructureDetailsViewArgs StructViewArgs;
52 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructViewArgs, TSharedPtr<FStructOnScope>())
53 Вызывает StructureDetailsView->GetDetailsView()->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([]() { return false; }))
56 Записывает в ActivityList значение SNew(SListView<FDataProviderActivityPtr>) .ListItemsSource(&FilteredActivities) .OnGenerateRow(this, &SDataProviderActivities::OnGenerateActivityRowWidget) .SelectionMode(ESelectionMode::Single) .OnSelectionChanged(this, &SDataProviderActivities::OnListViewSelectionChanged) //.AllowOverscroll(EAllowOverscroll::No) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(DataProviderActivitiesListView::HeaderIdName_Timecode) .FillWidth(15.f) .DefaultLabel(LOCTEXT("HeaderName_Timecode", "Timecode")) + SHeaderRow::Column(DataProviderActivitiesListView::HeaderIdName_StageName) .FillWidth(25.f) .DefaultLabel(LOCTEXT("HeaderName_StageName", "Stage Name")) + SHeaderRow::Column(DataProviderActivitiesListView::HeaderIdName_Type) .FillWidth(25.f) .DefaultLabel(LOCTEXT("HeaderName_Type", "Type")) + SHeaderRow::Column(DataProviderActivitiesListView::HeaderIdName_Description) .FillWidth(35.f) .DefaultLabel(LOCTEXT("HeaderName_Description", "Description")) )
79 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) // List view + SSplitter::Slot() .Value(0.75f) [ SNew(SVerticalBox) // Filter + SVerticalBox::Slot() .AutoHeight() .Padding(1.f, 1.f, 1.f, 1.f) [ SAssignNew(ActivityFilter, SDataProviderActivityFilter, Session) .OnActivityFilterChanged(FSimpleDelegate::CreateSP(this, &SDataProviderActivities::OnActivityFilterChanged)) ] // Activities + SVerticalBox::Slot() .FillHeight(.8f) .VAlign(VAlign_Fill) .Padding(10.f, 0.f, 10.f, 10.f) [ ActivityList.ToSharedRef() ] ] + SSplitter::Slot() .Value(.25f) [ SNew(SBorder) .VAlign(VAlign_Fill) [ StructureDetailsView->GetWidget().ToSharedRef() ] ] ]
116 Вызывает RequestRebuild()
```

<a id="sym-905562"></a>

## SDataProviderActivities::Construct::__anon562e2afc0102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 53 · function

```
SDataProviderActivities::Construct::__anon562e2afc0102()
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает false
```

<a id="sym-905563"></a>

## SDataProviderActivities::~SDataProviderActivities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 119 · function

```
SDataProviderActivities::~SDataProviderActivities()
```

AST · строки 119–121

```
120 Пустое тело функции.
```

<a id="sym-905564"></a>

## SDataProviderActivities::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 124 · function

```
void SDataProviderActivities::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 124–145

```
126 Если (bRebuildRequested)
128   Записывает в bRebuildRequested значение false
129   Вызывает Activities.Empty()
130   Вызывает FilteredActivities.Empty()
131   Вызывает ReloadActivityHistory()
132   Вызывает ActivityList->RebuildList()
135 Если (bRefreshRequested && FramesSinceLastListRefresh > CVarStageMonitorMinFramesBetweenRefresh.GetValueOnAnyThread())
137   Записывает в FramesSinceLastListRefresh значение 0
138   Записывает в bRefreshRequested значение false
139   Вызывает ActivityList->RequestListRefresh()
142 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
144 Операция — FramesSinceLastListRefresh++
```

<a id="sym-905565"></a>

## SDataProviderActivities::RequestRebuild

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 148 · function

```
void SDataProviderActivities::RequestRebuild()
```

Выполняет присваивание bRebuildRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в bRebuildRequested значение true
```

<a id="sym-905566"></a>

## SDataProviderActivities::RequestRefresh

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 153 · function

```
void SDataProviderActivities::RequestRefresh()
```

Выполняет присваивание bRefreshRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в bRefreshRequested значение true
```

<a id="sym-905567"></a>

## SDataProviderActivities::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 158 · function

```
void SDataProviderActivities::RefreshMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

AST · строки 158–163

```
160 Вызывает ActivityFilter->RefreshMonitorSession(NewSession)
161 Вызывает AttachToMonitorSession(NewSession)
162 Вызывает RequestRebuild()
```

<a id="sym-905568"></a>

## SDataProviderActivities::OnGenerateActivityRowWidget

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 165 · function

```
TSharedRef<ITableRow> SDataProviderActivities::OnGenerateActivityRowWidget(FDataProviderActivityPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 165–170

```
167 Объявляет — TSharedRef<SDataProviderActivitiesTableRow> Row = SNew(SDataProviderActivitiesTableRow, OwnerTable, Session) .Item(InItem);
169 Возвращает Row
```

<a id="sym-905569"></a>

## SDataProviderActivities::OnListViewSelectionChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 172 · function

```
void SDataProviderActivities::OnListViewSelectionChanged(FDataProviderActivityPtr InActivity,ESelectInfo::Type SelectInfo)
```

AST · строки 172–182

```
174 Если (InActivity.IsValid())
176   Вызывает StructureDetailsView->SetStructureData(InActivity->Data)
178 Иначе
180   Вызывает StructureDetailsView->SetStructureData(nullptr)
```

<a id="sym-905570"></a>

## SDataProviderActivities::OnNewStageActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 184 · function

```
void SDataProviderActivities::OnNewStageActivity(FDataProviderActivityPtr NewActivity)
```

AST · строки 184–193

```
187 Вызывает Activities.Add(NewActivity)
188 Если (ActivityFilter->GetActivityFilter().DoesItPass(NewActivity))
190   Вызывает InsertActivity(NewActivity)
191   Вызывает RequestRefresh()
```

<a id="sym-905571"></a>

## SDataProviderActivities::InsertActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 195 · function

```
void SDataProviderActivities::InsertActivity(FDataProviderActivityPtr Activity)
```

AST · строки 195–223

```
197 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StageMonitor::InsertActivity)
200 Объявляет — const FStageProviderMessage* ThisActivity = reinterpret_cast<const FStageProviderMessage*>(Activity->Data->GetStructMemory());
201 Объявляет — const double NewFrameSeconds = ThisActivity->FrameTime.AsSeconds();
202 Объявляет — const double NewFrameDay = FMath::Floor(ThisActivity->DateTime.GetJulianDay());
204 Объявляет — int32 EntryIndex = 0;
207 Если (NewFrameSeconds >= 0)
209   Цикл — for (; EntryIndex < FilteredActivities.Num(); ++EntryIndex)
211     Объявляет — const FStageProviderMessage* ThisEntry = reinterpret_cast<const FStageProviderMessage*>(FilteredActivities[EntryIndex]->Data->GetStructMemory());
212     Объявляет — const double ThisFrameSeconds = ThisEntry->FrameTime.AsSeconds();
213     Объявляет — const double ThisFrameDay = FMath::Floor(ThisEntry->DateTime.GetJulianDay());
215     Если (NewFrameSeconds >= ThisFrameSeconds || NewFrameDay > ThisFrameDay)
217       Выходит из ближайшего цикла или switch — break;
222 Вызывает FilteredActivities.Insert(Activity, EntryIndex)
```

<a id="sym-905572"></a>

## SDataProviderActivities::OnActivityFilterChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 225 · function

```
void SDataProviderActivities::OnActivityFilterChanged()
```

AST · строки 225–242

```
228 Вызывает FilteredActivities.Reset(Activities.Num())
230 Объявляет — auto FrameTimeProjection = [](FDataProviderActivityPtr ActivityPtr) { const FStageProviderMessage* ThisEntry = reinterpret_cast<const FStageProviderMessage*>(ActivityPtr->Data->GetStructMemory()); return ThisEntry->FrameTime.AsSeconds(); };
236 Вызывает Algo::SortBy(Activities, FrameTimeProjection, TGreater<>())
237 Вызывает ActivityFilter->GetActivityFilter().FilterActivities(Activities, FilteredActivities)
238 Вызывает ActivityList->ScrollToTop()
241 Вызывает RequestRefresh()
```

<a id="sym-905573"></a>

## SDataProviderActivities::OnActivityFilterChanged::__anon562e2afc0202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 231 · function

```
SDataProviderActivities::OnActivityFilterChanged::__anon562e2afc0202(FDataProviderActivityPtr ActivityPtr)
```

Лямбда AST · строки 231–234

```
230 Захват лямбды — []
232 Объявляет — const FStageProviderMessage* ThisEntry = reinterpret_cast<const FStageProviderMessage*>(ActivityPtr->Data->GetStructMemory());
233 Возвращает ThisEntry->FrameTime.AsSeconds()
```

<a id="sym-905574"></a>

## SDataProviderActivities::ReloadActivityHistory

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 244 · function

```
void SDataProviderActivities::ReloadActivityHistory()
```

AST · строки 244–260

```
246 Вызывает FilteredActivities.Reset()
248 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
250   Объявляет — TArray<TSharedPtr<FStageDataEntry>> CurrentActivities;
251   Вызывает SessionPtr->GetAllEntries(CurrentActivities)
253   Перебор — for (const TSharedPtr<FStageDataEntry>& Entry : CurrentActivities)
255     Вызывает OnNewStageActivity(Entry)
259 Вызывает RequestRefresh()
```

<a id="sym-905575"></a>

## SDataProviderActivities::OnStageDataCleared

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 262 · function

```
void SDataProviderActivities::OnStageDataCleared()
```

Передаёт управление RequestRebuild без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает RequestRebuild()
```

<a id="sym-905576"></a>

## SDataProviderActivities::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 267 · function

```
void SDataProviderActivities::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

AST · строки 267–285

```
269 Если (NewSession != Session)
271   Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
273     Вызывает SessionPtr->OnStageSessionNewDataReceived().RemoveAll(this)
274     Вызывает SessionPtr->OnStageSessionDataCleared().RemoveAll(this)
277   Записывает в Session значение NewSession
279   Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
281     Вызывает SessionPtr->OnStageSessionNewDataReceived().AddSP(this, &SDataProviderActivities::OnNewStageActivity)
282     Вызывает SessionPtr->OnStageSessionDataCleared().AddSP(this, &SDataProviderActivities::OnStageDataCleared)
```

<a id="sym-905577"></a>

## SDataProviderActivitiesTableRow::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 290 · function

```
void SDataProviderActivitiesTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView,TWeakPtr<IStageMonitorSession> InSession)
```

AST · строки 290–317

```
292 Записывает в Session значение InSession
293 Записывает в Item значение InArgs._Item
294 Вызывает check(Item.IsValid())
296 Объявляет — Super::FArguments Arg;
298 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
300   Если (Item.IsValid())
302     Объявляет — FStageProviderMessage* Data = reinterpret_cast<FStageProviderMessage*>(Item->Data->GetStructMemory());
304     Объявляет — FStageSessionProviderEntry Provider;
305     Если (SessionPtr->GetProvider(Data->Identifier, Provider))
307       Записывает в Descriptor значение Provider.Descriptor
308       Если (SessionPtr->IsTimePartOfCriticalState(Data->FrameTime.AsSeconds()))
310         Вызывает Arg.Style(FStageMonitorEditorStyle::Get(), "TableView.CriticalStateRow")
316 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-905578"></a>

## SDataProviderActivitiesTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 319 · function

```
TSharedRef<SWidget> SDataProviderActivitiesTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 319–371

```
321 Если (DataProviderActivitiesListView::HeaderIdName_Timecode == ColumnName)
323   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDataProviderActivitiesTableRow::GetTimecode) ]
333 Если (DataProviderActivitiesListView::HeaderIdName_StageName == ColumnName)
335   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDataProviderActivitiesTableRow::GetStageName) ]
345 Если (DataProviderActivitiesListView::HeaderIdName_Type == ColumnName)
347   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDataProviderActivitiesTableRow::GetMessageType) ]
357 Если (DataProviderActivitiesListView::HeaderIdName_Description == ColumnName)
359   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SDataProviderActivitiesTableRow::GetDescription) ]
370 Возвращает SNullWidget::NullWidget
```

<a id="sym-905579"></a>

## SDataProviderActivitiesTableRow::GetTimecode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 373 · function

```
FText SDataProviderActivitiesTableRow::GetTimecode() const
```

AST · строки 373–390

```
375 Если (Item.IsValid())
377   Вызывает check(Item->Data->GetStruct()->IsChildOf(FStageProviderMessage::StaticStruct()))
378   Объявляет — FStageProviderMessage* Data = reinterpret_cast<FStageProviderMessage*>(Item->Data->GetStructMemory());
379   Если (Data->FrameTime.AsSeconds() >= 0)
381     Возвращает FText::FromString(Data->FrameTime.ToTimecode().ToString())
383   Иначе
385     Возвращает LOCTEXT("InvalidTimecode", "Invalid Timecode")
389 Возвращает FText::GetEmpty()
```

<a id="sym-905580"></a>

## SDataProviderActivitiesTableRow::GetStageName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 392 · function

```
FText SDataProviderActivitiesTableRow::GetStageName() const
```

AST · строки 392–400

```
394 Если (Item.IsValid())
396   Возвращает FText::FromName(Descriptor.FriendlyName)
399 Возвращает FText::GetEmpty()
```

<a id="sym-905581"></a>

## SDataProviderActivitiesTableRow::GetMessageType

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 402 · function

```
FText SDataProviderActivitiesTableRow::GetMessageType() const
```

AST · строки 402–411

```
404 Если (Item.IsValid())
406   Вызывает check(Item->Data->GetStruct()->IsChildOf(FStageProviderMessage::StaticStruct()))
407   Возвращает Item->Data->GetStruct()->GetDisplayNameText()
410 Возвращает FText::GetEmpty()
```

<a id="sym-905582"></a>

## SDataProviderActivitiesTableRow::GetDescription

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.cpp, строка 413 · function

```
FText SDataProviderActivitiesTableRow::GetDescription() const
```

AST · строки 413–423

```
415 Если (Item.IsValid())
417   Вызывает check(Item->Data->GetStruct()->IsChildOf(FStageProviderMessage::StaticStruct()))
418   Объявляет — FStageProviderMessage* Data = reinterpret_cast<FStageProviderMessage*>(Item->Data->GetStructMemory());
419   Возвращает FText::FromString(Data->ToString())
422 Возвращает FText::GetEmpty()
```

<a id="sym-905583"></a>

## SDataProviderActivitiesTableRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 33 · function

```
SDataProviderActivitiesTableRow::SLATE_BEGIN_ARGS(SDataProviderActivitiesTableRow)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-905584"></a>

## SDataProviderActivitiesTableRow::SLATE_ARGUMENT

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 34 · prototype

```
SDataProviderActivitiesTableRow::SLATE_ARGUMENT(FDataProviderActivityPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-905585"></a>

## SDataProviderActivitiesTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 41 · prototype

```
TSharedRef<SWidget> SDataProviderActivitiesTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905578)

<a id="sym-905586"></a>

## SDataProviderActivitiesTableRow::GetTimecode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 43 · prototype

```
FText SDataProviderActivitiesTableRow::GetTimecode() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905579)

<a id="sym-905587"></a>

## SDataProviderActivitiesTableRow::GetStageName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 44 · prototype

```
FText SDataProviderActivitiesTableRow::GetStageName() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905580)

<a id="sym-905588"></a>

## SDataProviderActivitiesTableRow::GetMessageType

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 45 · prototype

```
FText SDataProviderActivitiesTableRow::GetMessageType() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905581)

<a id="sym-905589"></a>

## SDataProviderActivitiesTableRow::GetDescription

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 46 · prototype

```
FText SDataProviderActivitiesTableRow::GetDescription() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905582)

<a id="sym-905590"></a>

## SDataProviderActivities::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 63 · function

```
SDataProviderActivities::SLATE_BEGIN_ARGS(SDataProviderActivities)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-905591"></a>

## SDataProviderActivities::SLATE_END_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 64 · prototype

```
SDataProviderActivities::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-905592"></a>

## SDataProviderActivities::~SDataProviderActivities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 67 · prototype

```
SDataProviderActivities::~SDataProviderActivities()
```

[Разбор связанной реализации](symbols-0906.md#sym-905563)

<a id="sym-905593"></a>

## SDataProviderActivities::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 70 · prototype

```
void SDataProviderActivities::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0906.md#sym-905564)

Комментарий исходника

```
~ Begin SCompoundWidget interface
```

<a id="sym-905594"></a>

## SDataProviderActivities::RequestRebuild

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 74 · prototype

```
void SDataProviderActivities::RequestRebuild()
```

[Разбор связанной реализации](symbols-0906.md#sym-905565)

Комментарий исходника

```
Request a full rebuild of the list entries
```

<a id="sym-905595"></a>

## SDataProviderActivities::RequestRefresh

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 77 · prototype

```
void SDataProviderActivities::RequestRefresh()
```

[Разбор связанной реализации](symbols-0906.md#sym-905566)

Комментарий исходника

```
Request a refresh of the list widget.
```

<a id="sym-905596"></a>

## SDataProviderActivities::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 80 · prototype

```
void SDataProviderActivities::RefreshMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905567)

Комментарий исходника

```
Refreshes session used to fetch data
```

<a id="sym-905597"></a>

## SDataProviderActivities::OnGenerateActivityRowWidget

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 83 · prototype

```
TSharedRef<ITableRow> SDataProviderActivities::OnGenerateActivityRowWidget(FDataProviderActivityPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0906.md#sym-905568)

<a id="sym-905598"></a>

## SDataProviderActivities::OnListViewSelectionChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 84 · prototype

```
void SDataProviderActivities::OnListViewSelectionChanged(FDataProviderActivityPtr InActivity,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0906.md#sym-905569)

<a id="sym-905599"></a>

## SDataProviderActivities::OnNewStageActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 85 · prototype

```
void SDataProviderActivities::OnNewStageActivity(FDataProviderActivityPtr NewActivity)
```

[Разбор связанной реализации](symbols-0906.md#sym-905570)

<a id="sym-905600"></a>

## SDataProviderActivities::InsertActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 86 · prototype

```
void SDataProviderActivities::InsertActivity(FDataProviderActivityPtr Activity)
```

[Разбор связанной реализации](symbols-0906.md#sym-905571)

<a id="sym-905601"></a>

## SDataProviderActivities::OnActivityFilterChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 87 · prototype

```
void SDataProviderActivities::OnActivityFilterChanged()
```

[Разбор связанной реализации](symbols-0906.md#sym-905572)

<a id="sym-905602"></a>

## SDataProviderActivities::ReloadActivityHistory

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 88 · prototype

```
void SDataProviderActivities::ReloadActivityHistory()
```

[Разбор связанной реализации](symbols-0906.md#sym-905574)

<a id="sym-905603"></a>

## SDataProviderActivities::OnStageDataCleared

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 89 · prototype

```
void SDataProviderActivities::OnStageDataCleared()
```

[Разбор связанной реализации](symbols-0906.md#sym-905575)

<a id="sym-905604"></a>

## SDataProviderActivities::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivities.h, строка 92 · prototype

```
void SDataProviderActivities::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905576)

Комментарий исходника

```
Bind useful delegate to the active session
```

<a id="sym-905605"></a>

## FDataProviderActivityFilter::FDataProviderActivityFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 20 · function

```
FDataProviderActivityFilter::FDataProviderActivityFilter(TWeakPtr<IStageMonitorSession> InSession)
```

AST · строки 20–36

```
21 Инициализирует — : Session(MoveTemp(InSession))
23 Записывает в FilterSettings.MaxMessageAgeInMinutes значение CVarStageMonitorDefaultMaxMessageAge.GetValueOnAnyThread()
25 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
27   Объявляет — UScriptStruct* Struct = *It;
28   Объявляет — UScriptStruct* PeriodicMessageStruct = FStageProviderPeriodicMessage::StaticStruct();
29   Объявляет — const bool bIsPeriodMessageStruct = PeriodicMessageStruct && Struct->IsChildOf(PeriodicMessageStruct) && (Struct != PeriodicMessageStruct);
30   Если (bIsPeriodMessageStruct)
32     Вызывает FilterSettings.ExistingPeriodicTypes.Add(Struct)
33     Вызывает FilterSettings.RestrictedTypes.Add(Struct)
```

<a id="sym-905606"></a>

## FDataProviderActivityFilter::DoesItPass

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 38 · function

```
bool FDataProviderActivityFilter::DoesItPass(TSharedPtr<FStageDataEntry> & Entry) const
```

AST · строки 38–41

```
40 Возвращает FilterActivity(Entry) == EFilterResult::Pass ? true : false
```

<a id="sym-905607"></a>

## FDataProviderActivityFilter::FilterActivities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 43 · function

```
void FDataProviderActivityFilter::FilterActivities(const TArray<TSharedPtr<FStageDataEntry>> & InUnfilteredActivities,TArray<TSharedPtr<FStageDataEntry>> & OutFilteredActivities) const
```

AST · строки 43–58

```
45 Перебор — for (const TSharedPtr<FStageDataEntry>& Entry : InUnfilteredActivities)
47   Объявляет — const EFilterResult Result = FilterActivity(Entry);
48   Если (Result == EFilterResult::Pass)
50     Вызывает OutFilteredActivities.Add(Entry)
52   Иначе
52     Если (Result == EFilterResult::FailMaxAge)
55       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-905608"></a>

## FDataProviderActivityFilter::FilterActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 60 · function

```
FDataProviderActivityFilter::EFilterResult FDataProviderActivityFilter::FilterActivity(const TSharedPtr<FStageDataEntry> & Entry) const
```

AST · строки 60–147

```
62 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StageMonitor::FilterActivity)
63 Объявляет — const TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin();
65 Если (!SessionPtr.IsValid() || !Entry.IsValid() || !Entry->Data.IsValid() || Entry->Data->GetStructMemory() == nullptr)
67   Возвращает EFilterResult::InvalidEntry
70 Если (FilterSettings.RestrictedTypes.Contains(Cast<UScriptStruct>(Entry->Data->GetStruct())))
72   Возвращает EFilterResult::FailRestrictedTypes
75 Объявляет — const FStageDataBaseMessage* Message = reinterpret_cast<const FStageDataBaseMessage*>(Entry->Data->GetStructMemory());
76 Объявляет — const FGuid ProviderIdentifier = Message->Identifier;
78 Объявляет — FStageSessionProviderEntry ProviderEntry;
79 Если (SessionPtr->GetProvider(ProviderIdentifier, ProviderEntry))
81   Объявляет — const FName FriendlyName = ProviderEntry.Descriptor.FriendlyName;
82   Если (FilterSettings.RestrictedProviders.ContainsByPredicate([FriendlyName](const FName& Other) { return Other == FriendlyName; }))
84     Возвращает EFilterResult::FailRestrictedProviders
87   Если (FilterSettings.RestrictedRoles.Num() > 0)
89     Если (CachedRoleStringToArray.Contains(ProviderEntry.Descriptor.RolesStringified) == false)
91       Объявляет — TArray<FString> RoleArray;
92       Вызывает ProviderEntry.Descriptor.RolesStringified.ParseIntoArray(RoleArray, TEXT(","))
93       Объявляет — TArray<FName> ToCache;
94       Вызывает ToCache.Reserve(RoleArray.Num())
95       Перебор — for (const FString& RoleString : RoleArray)
97         Вызывает ToCache.Add(FName(RoleString))
100       Вызывает CachedRoleStringToArray.Add(ProviderEntry.Descriptor.RolesStringified, ToCache)
103     Объявляет — bool bHasOneValidRole = false;
104     Объявляет — const TArray<FName>& CachedRoles = CachedRoleStringToArray.FindChecked(ProviderEntry.Descriptor.RolesStringified);
105     Перебор — for (FName Role : CachedRoles)
107       Если (!FilterSettings.RestrictedRoles.Contains(Role))
109         Записывает в bHasOneValidRole значение true
110         Выходит из ближайшего цикла или switch — break;
114     Если (bHasOneValidRole == false)
116       Возвращает EFilterResult::FailRestrictedRoles
121 Если (FilterSettings.bEnableTimeFilter)
123   Объявляет — const double AgeInMinutes = (FApp::GetCurrentTime() - Entry->MessageTime) / 60.0;
124   Если (FMath::Max<uint32>(0, FMath::RoundToInt(AgeInMinutes)) >= FilterSettings.MaxMessageAgeInMinutes)
126     Возвращает EFilterResult::FailMaxAge
131 Если (!FilterSettings.bEnableCriticalStateFilter)
133   Возвращает EFilterResult::Pass
136 Объявляет — const FStageProviderMessage* ProviderMessage = reinterpret_cast<const FStageProviderMessage*>(Entry->Data->GetStructMemory());
137 Объявляет — const TArray<FName> Sources = SessionPtr->GetCriticalStateSources(ProviderMessage->FrameTime.AsSeconds());
138 Перебор — for (const FName& Source : Sources)
140   Если (FilterSettings.RestrictedSources.Contains(Source))
142     Возвращает EFilterResult::Pass
146 Возвращает EFilterResult::FailRestrictedCriticalState
```

<a id="sym-905609"></a>

## FDataProviderActivityFilter::FilterActivity::__anon4dd096da0102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 82 · function

```
FDataProviderActivityFilter::FilterActivity::__anon4dd096da0102(const FName& Other)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — [FriendlyName]
82 Возвращает Other == FriendlyName
```

<a id="sym-905610"></a>

## SDataProviderActivityFilter::~SDataProviderActivityFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 149 · function

```
SDataProviderActivityFilter::~SDataProviderActivityFilter()
```

AST · строки 149–155

```
151 Если (UObjectInitialized())
153   Вызывает SaveSettings()
```

<a id="sym-905611"></a>

## SDataProviderActivityFilter::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 157 · function

```
void SDataProviderActivityFilter::Construct(const FArguments & InArgs,const TWeakPtr<IStageMonitorSession> & InSession)
```

AST · строки 157–210

```
159 Вызывает AttachToMonitorSession(InSession)
161 Записывает в CurrentFilter значение MakeUnique<FDataProviderActivityFilter>(Session)
163 Записывает в OnActivityFilterChanged значение InArgs._OnActivityFilterChanged
165 Операция — ChildSlot [ SNew(SHorizontalBox) // Data type filter + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .ToolTipText(LOCTEXT("AddFilterToolTip", "Configure activity filter.")) .OnGetMenuContent(this, &SDataProviderActivityFilter::MakeAddFilterMenu) .HasDownArrow(true) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0"))) /*fa-filter*/) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("Filters", "Filters")) ] ] ] // Search (to do) + SHorizontalBox::Slot() .Padding(4, 1, 0, 0) .FillWidth(1.0f) [ SNew(STextBlock) ] ]
209 Вызывает LoadSettings()
```

<a id="sym-905612"></a>

## SDataProviderActivityFilter::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 212 · function

```
void SDataProviderActivityFilter::RefreshMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

Передаёт управление AttachToMonitorSession с аргументами NewSession. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает AttachToMonitorSession(NewSession)
```

<a id="sym-905613"></a>

## SDataProviderActivityFilter::ToggleProviderFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 217 · function

```
void SDataProviderActivityFilter::ToggleProviderFilter(FName ProviderName)
```

AST · строки 217–229

```
219 Если (CurrentFilter->FilterSettings.RestrictedProviders.Contains(ProviderName))
221   Вызывает CurrentFilter->FilterSettings.RestrictedProviders.RemoveSingle(ProviderName)
223 Иначе
225   Вызывает CurrentFilter->FilterSettings.RestrictedProviders.AddUnique(ProviderName)
228 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905614"></a>

## SDataProviderActivityFilter::IsProviderFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 231 · function

```
bool SDataProviderActivityFilter::IsProviderFiltered(FName ProviderName) const
```

AST · строки 231–235

```
234 Возвращает !CurrentFilter->FilterSettings.RestrictedProviders.Contains(ProviderName)
```

<a id="sym-905615"></a>

## SDataProviderActivityFilter::ToggleDataTypeFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 237 · function

```
void SDataProviderActivityFilter::ToggleDataTypeFilter(UScriptStruct * Type)
```

AST · строки 237–249

```
239 Если (CurrentFilter->FilterSettings.RestrictedTypes.Contains(Type))
241   Вызывает CurrentFilter->FilterSettings.RestrictedTypes.RemoveSingle(Type)
243 Иначе
245   Вызывает CurrentFilter->FilterSettings.RestrictedTypes.AddUnique(Type)
248 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905616"></a>

## SDataProviderActivityFilter::IsDataTypeFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 251 · function

```
bool SDataProviderActivityFilter::IsDataTypeFiltered(UScriptStruct * Type) const
```

AST · строки 251–255

```
254 Возвращает !CurrentFilter->FilterSettings.RestrictedTypes.Contains(Type)
```

<a id="sym-905617"></a>

## SDataProviderActivityFilter::ToggleCriticalStateSourceFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 257 · function

```
void SDataProviderActivityFilter::ToggleCriticalStateSourceFilter(FName Source)
```

AST · строки 257–269

```
259 Если (CurrentFilter->FilterSettings.RestrictedSources.Contains(Source))
261   Вызывает CurrentFilter->FilterSettings.RestrictedSources.RemoveSingle(Source)
263 Иначе
265   Вызывает CurrentFilter->FilterSettings.RestrictedSources.AddUnique(Source)
268 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905618"></a>

## SDataProviderActivityFilter::IsCriticalStateSourceFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 271 · function

```
bool SDataProviderActivityFilter::IsCriticalStateSourceFiltered(FName Source) const
```

Возвращает результат CurrentFilter->FilterSettings.RestrictedSources.Contains с аргументами Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–275

```
274 Возвращает CurrentFilter->FilterSettings.RestrictedSources.Contains(Source)
```

<a id="sym-905619"></a>

## SDataProviderActivityFilter::ToggleCriticalSourceEnabledFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 277 · function

```
void SDataProviderActivityFilter::ToggleCriticalSourceEnabledFilter()
```

AST · строки 277–282

```
279 Записывает в CurrentFilter->FilterSettings.bEnableCriticalStateFilter значение !CurrentFilter->FilterSettings.bEnableCriticalStateFilter
281 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905620"></a>

## SDataProviderActivityFilter::ToggleTimeFilterEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 284 · function

```
void SDataProviderActivityFilter::ToggleTimeFilterEnabled(ECheckBoxState CheckboxState)
```

AST · строки 284–289

```
286 Записывает в CurrentFilter->FilterSettings.bEnableTimeFilter значение !CurrentFilter->FilterSettings.bEnableTimeFilter
288 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905621"></a>

## SDataProviderActivityFilter::IsCriticalSourceFilteringEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 291 · function

```
bool SDataProviderActivityFilter::IsCriticalSourceFilteringEnabled() const
```

AST · строки 291–294

```
293 Возвращает CurrentFilter->FilterSettings.bEnableCriticalStateFilter
```

<a id="sym-905622"></a>

## SDataProviderActivityFilter::IsTimeFilterEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 296 · function

```
bool SDataProviderActivityFilter::IsTimeFilterEnabled() const
```

AST · строки 296–299

```
298 Возвращает CurrentFilter->FilterSettings.bEnableTimeFilter
```

<a id="sym-905623"></a>

## SDataProviderActivityFilter::MakeAddFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 301 · function

```
TSharedRef<SWidget> SDataProviderActivityFilter::MakeAddFilterMenu()
```

AST · строки 301–362

```
304 Объявляет — const bool bShouldCloseWindowAfterClosing = false;
305 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterClosing, nullptr);
307 Вызывает MenuBuilder.BeginSection("ProviderActivityFilter", LOCTEXT("ProviderActivityFilterMenu", "Provider Activity Filters"))
309 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FilterMessageType", "Message Type"), LOCTEXT("FilterMessageTypeToolTip", "Filters based on the type of the message"), FNewMenuDelegate::CreateSP(this, &SDataProviderActivityFilter::CreateMessageTypeFilterMenu), FUIAction(), NAME_None, EUserInterfaceActionType::None )
318 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FilterProvider", "Provider"), LOCTEXT("FilterProviderToolTip", "Filters based on the provider"), FNewMenuDelegate::CreateSP(this, &SDataProviderActivityFilter::CreateProviderFilterMenu), FUIAction(), NAME_None, EUserInterfaceActionType::None )
327 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FilterRoles", "Role"), LOCTEXT("FilterRolesToolTip", "Filters based on the provider role"), FNewMenuDelegate::CreateSP(this, &SDataProviderActivityFilter::CreateRoleFilterMenu), FUIAction(), NAME_None, EUserInterfaceActionType::None )
336 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FilterCriticalSources", "Critical state source"), LOCTEXT("FilterCriticalSourcesTooltip", "Filters based on critical state sources"), FNewMenuDelegate::CreateSP(this, &SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleCriticalSourceEnabledFilter) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsCriticalSourceFilteringEnabled) ), NAME_None, EUserInterfaceActionType::ToggleButton )
350 Вызывает MenuBuilder.AddSubMenu( LOCTEXT("FilterBasedOnTime", "Time"), LOCTEXT("FilterRecentMessagesTooltip", "Filters based on the messages' age"), FNewMenuDelegate::CreateSP(this, &SDataProviderActivityFilter::CreateTimeFilterMenu), FUIAction(), NAME_None, EUserInterfaceActionType::None )
359 Вызывает MenuBuilder.EndSection()
361 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-905624"></a>

## SDataProviderActivityFilter::CreateMessageTypeFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 364 · function

```
void SDataProviderActivityFilter::CreateMessageTypeFilterMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 364–396

```
366 Вызывает MenuBuilder.BeginSection("AvailableProviderMessageTypes", LOCTEXT("AvailableDataTypes", "Provider Message Types"))
368 Цикл — for (TObjectIterator<UScriptStruct> It; It; ++It)
370   Объявляет — UScriptStruct* Struct = *It;
371   Объявляет — const UScriptStruct* BasePeriodicMessage = FStageProviderPeriodicMessage::StaticStruct();
372   Объявляет — const UScriptStruct* BaseEventMessage = FStageProviderEventMessage::StaticStruct();
373   Объявляет — const bool bIsValidMessageStruct = (BasePeriodicMessage && Struct->IsChildOf(BasePeriodicMessage) && (Struct != BasePeriodicMessage)) || (BaseEventMessage && Struct->IsChildOf(BaseEventMessage) && (Struct != BaseEventMessage));
376   Если (bIsValidMessageStruct)
378     Вызывает MenuBuilder.AddMenuEntry ( Struct->GetDisplayNameText(), //Label Struct->GetToolTipText(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleDataTypeFilter, Struct) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsDataTypeFiltered, Struct) ), NAME_None, EUserInterfaceActionType::ToggleButton )
395 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905625"></a>

## SDataProviderActivityFilter::CreateProviderFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 398 · function

```
void SDataProviderActivityFilter::CreateProviderFilterMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 398–435

```
400 Вызывает MenuBuilder.BeginSection("AvailableProviders", LOCTEXT("AvailableProviders", "Providers"))
402 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
404   Объявляет — const auto CreateMenuEntry = [&MenuBuilder, this](const FStageSessionProviderEntry& Provider) { const FString ProviderName = FString::Printf(TEXT("%s"), *Provider.Descriptor.FriendlyName.ToString()); MenuBuilder.AddMenuEntry ( FText::FromString(ProviderName), //Label FText::GetEmpty(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleProviderFilter, Provider.Descriptor.FriendlyName) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsProviderFiltered, Provider.Descriptor.FriendlyName) ), NAME_None, EUserInterfaceActionType::ToggleButton ); };
423   Перебор — for (const FStageSessionProviderEntry& Provider : SessionPtr->GetProviders())
425     Вызывает CreateMenuEntry(Provider)
428   Перебор — for (const FStageSessionProviderEntry& Provider : SessionPtr->GetClearedProviders())
430     Вызывает CreateMenuEntry(Provider)
434 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905626"></a>

## SDataProviderActivityFilter::CreateProviderFilterMenu::__anon4dd096da0202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 405 · function

```
SDataProviderActivityFilter::CreateProviderFilterMenu::__anon4dd096da0202(const FStageSessionProviderEntry& Provider)
```

Лямбда AST · строки 405–421

```
404 Захват лямбды — [&MenuBuilder, this]
406 Объявляет — const FString ProviderName = FString::Printf(TEXT("%s"), *Provider.Descriptor.FriendlyName.ToString());
407 Вызывает MenuBuilder.AddMenuEntry ( FText::FromString(ProviderName), //Label FText::GetEmpty(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleProviderFilter, Provider.Descriptor.FriendlyName) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsProviderFiltered, Provider.Descriptor.FriendlyName) ), NAME_None, EUserInterfaceActionType::ToggleButton )
```

<a id="sym-905627"></a>

## SDataProviderActivityFilter::ToggleRoleFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 437 · function

```
void SDataProviderActivityFilter::ToggleRoleFilter(FName RoleName)
```

AST · строки 437–449

```
439 Если (CurrentFilter->FilterSettings.RestrictedRoles.Contains(RoleName))
441   Вызывает CurrentFilter->FilterSettings.RestrictedRoles.RemoveSingle(RoleName)
443 Иначе
445   Вызывает CurrentFilter->FilterSettings.RestrictedRoles.AddUnique(RoleName)
448 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905628"></a>

## SDataProviderActivityFilter::IsRoleFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 451 · function

```
bool SDataProviderActivityFilter::IsRoleFiltered(FName RoleName) const
```

AST · строки 451–455

```
454 Возвращает !CurrentFilter->FilterSettings.RestrictedRoles.Contains(RoleName)
```

<a id="sym-905629"></a>

## SDataProviderActivityFilter::CreateRoleFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 457 · function

```
void SDataProviderActivityFilter::CreateRoleFilterMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 457–505

```
459 Вызывает MenuBuilder.BeginSection("AvailableRoles", LOCTEXT("AvailableRoles", "Roles"))
461 Если (const TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
464   Объявляет — TSet<FName> AvailableRoles;
465   Перебор — for (const FStageSessionProviderEntry& Provider : SessionPtr->GetProviders())
467     Объявляет — TArray<FString> ProviderRoles;
468     Вызывает Provider.Descriptor.RolesStringified.ParseIntoArray(ProviderRoles, TEXT(","))
469     Перебор — for (const FString& Role : ProviderRoles)
471       Вызывает AvailableRoles.Add(*Role)
475   Перебор — for (const FStageSessionProviderEntry& Provider : SessionPtr->GetClearedProviders())
477     Объявляет — TArray<FString> ProviderRoles;
478     Вызывает Provider.Descriptor.RolesStringified.ParseIntoArray(ProviderRoles, TEXT(","))
479     Перебор — for (const FString& Role : ProviderRoles)
481       Вызывает AvailableRoles.Add(*Role)
485   Перебор — for (FName Role : AvailableRoles)
487     Вызывает MenuBuilder.AddMenuEntry ( FText::FromName(Role), //Label FText::GetEmpty(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleRoleFilter, Role) , FCanExecuteAction() , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsRoleFiltered, Role) ), NAME_None, EUserInterfaceActionType::ToggleButton )
504 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905630"></a>

## SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 507 · function

```
void SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 507–536

```
509 Вызывает MenuBuilder.BeginSection("CriticalStateSources", LOCTEXT("CriticalStateSources", "Critical state sources"))
511 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
513   Объявляет — TArray<FName> Sources = SessionPtr->GetCriticalStateHistorySources();
515   Перебор — for (const FName& Source : Sources)
517     Вызывает MenuBuilder.AddMenuEntry ( FText::FromName(Source), //Label FText::GetEmpty(), //Tooltip FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SDataProviderActivityFilter::ToggleCriticalStateSourceFilter, Source) , FCanExecuteAction::CreateLambda([this]() { return CurrentFilter->FilterSettings.bEnableCriticalStateFilter; }) , FIsActionChecked::CreateSP(this, &SDataProviderActivityFilter::IsCriticalStateSourceFiltered, Source) ), NAME_None, EUserInterfaceActionType::ToggleButton )
535 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905631"></a>

## SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu::__anon4dd096da0302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 525 · function

```
SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu::__anon4dd096da0302()
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [this]
525 Возвращает CurrentFilter->FilterSettings.bEnableCriticalStateFilter
```

<a id="sym-905632"></a>

## SDataProviderActivityFilter::CreateTimeFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 538 · function

```
void SDataProviderActivityFilter::CreateTimeFilterMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 538–584

```
540 Вызывает MenuBuilder.BeginSection("TimeFilter", LOCTEXT("TimeFilter", "Time filter"))
542 Если (const TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
544   Объявляет — constexpr uint32 MaxAgeMaxSliderValue = 2880;
546   Вызывает MenuBuilder.AddWidget ( SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .OnCheckStateChanged(this, &SDataProviderActivityFilter::ToggleTimeFilterEnabled) .IsChecked(this, &SDataProviderActivityFilter::IsTimeFilterChecked) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("MaxAgeLabel", "Max Age (min)")) ] + SHorizontalBox::Slot() [ SNew(SNumericEntryBox<uint32>) .MinDesiredValueWidth(100.f) .Value(this, &SDataProviderActivityFilter::GetMaxMessageAge) .AllowSpin(true) .MinValue(0) .MaxValue(TNumericLimits<uint32>::Max()) .MinSliderValue(0) .MaxSliderValue(MaxAgeMaxSliderValue) .OnValueChanged(this, &SDataProviderActivityFilter::OnMaxMessageAgeChanged) .OnValueCommitted(this, &SDataProviderActivityFilter::OnMaxMessageAgeCommitted) ], FText::GetEmpty(), true, false )
583 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905633"></a>

## SDataProviderActivityFilter::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 586 · function

```
void SDataProviderActivityFilter::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

AST · строки 586–593

```
588 Если (NewSession != Session)
590   Записывает в Session значение NewSession
591   Записывает в CurrentFilter->Session значение Session
```

<a id="sym-905634"></a>

## SDataProviderActivityFilter::IsTimeFilterChecked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 595 · function

```
ECheckBoxState SDataProviderActivityFilter::IsTimeFilterChecked() const
```

Выбирает возвращаемое выражение по условию CurrentFilter->FilterSettings.bEnableTimeFilter. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 595–598

```
597 Возвращает CurrentFilter->FilterSettings.bEnableTimeFilter ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-905635"></a>

## SDataProviderActivityFilter::GetMaxMessageAge

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 600 · function

```
TOptional<uint32> SDataProviderActivityFilter::GetMaxMessageAge() const
```

AST · строки 600–603

```
602 Возвращает CurrentFilter->FilterSettings.MaxMessageAgeInMinutes
```

<a id="sym-905636"></a>

## SDataProviderActivityFilter::OnMaxMessageAgeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 605 · function

```
void SDataProviderActivityFilter::OnMaxMessageAgeChanged(uint32 NewMax)
```

Выполняет присваивание CurrentFilter->FilterSettings.MaxMessageAgeInMinutes из NewMax. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 605–608

```
607 Записывает в CurrentFilter->FilterSettings.MaxMessageAgeInMinutes значение NewMax
```

<a id="sym-905637"></a>

## SDataProviderActivityFilter::OnMaxMessageAgeCommitted

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 610 · function

```
void SDataProviderActivityFilter::OnMaxMessageAgeCommitted(uint32 NewMax,ETextCommit::Type)
```

AST · строки 610–614

```
612 Записывает в CurrentFilter->FilterSettings.MaxMessageAgeInMinutes значение NewMax
613 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905638"></a>

## SDataProviderActivityFilter::LoadSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 616 · function

```
void SDataProviderActivityFilter::LoadSettings()
```

AST · строки 616–647

```
618 Объявляет — FString FoundIniSettings;
619 Если (GConfig->GetString(TEXT("StageMonitor"), TEXT("ActivityFilter"), FoundIniSettings, GEditorPerProjectIni))
621   Объявляет — FDataProviderActivityFilterSettings LoadedSettings;
622   Вызывает FDataProviderActivityFilterSettings::StaticStruct()->ImportText(*FoundIniSettings, &LoadedSettings, nullptr, PPF_None, GLog, TEXT("DataProviderActivityFilterSettings"))
625   Вызывает LoadedSettings.ExistingPeriodicTypes.RemoveAll([](const UScriptStruct* Other) { return Other == nullptr; })
626   Вызывает LoadedSettings.RestrictedTypes.RemoveAll([](const UScriptStruct* Other) { return Other == nullptr; })
629   Перебор — for (UScriptStruct* ExistingType : CurrentFilter->FilterSettings.ExistingPeriodicTypes)
631     Если (ExistingType)
633       Если (LoadedSettings.ExistingPeriodicTypes.Contains(ExistingType) == false)
635         Вызывает LoadedSettings.ExistingPeriodicTypes.AddUnique(ExistingType)
638         Вызывает LoadedSettings.RestrictedTypes.AddUnique(ExistingType)
643   Записывает в CurrentFilter->FilterSettings значение MoveTemp(LoadedSettings)
646 Вызывает OnActivityFilterChanged.ExecuteIfBound()
```

<a id="sym-905639"></a>

## SDataProviderActivityFilter::LoadSettings::__anon4dd096da0402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 625 · function

```
SDataProviderActivityFilter::LoadSettings::__anon4dd096da0402(const UScriptStruct* Other)
```

Лямбда AST · строки 625–625

```
625 Захват лямбды — []
625 Возвращает Other == nullptr
```

<a id="sym-905640"></a>

## SDataProviderActivityFilter::LoadSettings::__anon4dd096da0502

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 626 · function

```
SDataProviderActivityFilter::LoadSettings::__anon4dd096da0502(const UScriptStruct* Other)
```

Лямбда AST · строки 626–626

```
626 Захват лямбды — []
626 Возвращает Other == nullptr
```

<a id="sym-905641"></a>

## SDataProviderActivityFilter::SaveSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.cpp, строка 649 · function

```
void SDataProviderActivityFilter::SaveSettings()
```

AST · строки 649–654

```
651 Объявляет — FString TextValue;
652 Вызывает FDataProviderActivityFilterSettings::StaticStruct()->ExportText(TextValue, &CurrentFilter->FilterSettings, &CurrentFilter->FilterSettings, nullptr, EPropertyPortFlags::PPF_None, nullptr)
653 Вызывает GConfig->SetString(TEXT("StageMonitor"), TEXT("ActivityFilter"), *TextValue, GEditorPerProjectIni)
```

<a id="sym-905642"></a>

## FDataProviderActivityFilter::FDataProviderActivityFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 69 · prototype

```
FDataProviderActivityFilter::FDataProviderActivityFilter(TWeakPtr<IStageMonitorSession> InSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905605)

<a id="sym-905643"></a>

## FDataProviderActivityFilter::DoesItPass

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 72 · prototype

```
bool FDataProviderActivityFilter::DoesItPass(TSharedPtr<FStageDataEntry> & Entry) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905606)

Комментарий исходника

```
Returns true if the entry passes the current filter
```

<a id="sym-905644"></a>

## FDataProviderActivityFilter::FilterActivities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 73 · prototype

```
void FDataProviderActivityFilter::FilterActivities(const TArray<TSharedPtr<FStageDataEntry>> & InUnfilteredActivities,TArray<TSharedPtr<FStageDataEntry>> & OutFilteredActivities) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905607)

<a id="sym-905645"></a>

## FDataProviderActivityFilter::FilterActivity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 94 · prototype

```
EFilterResult FDataProviderActivityFilter::FilterActivity(const TSharedPtr<FStageDataEntry> & Entries) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905608)

<a id="sym-905646"></a>

## SDataProviderActivityFilter::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 106 · function

```
SDataProviderActivityFilter::SLATE_BEGIN_ARGS(SDataProviderActivityFilter)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-905647"></a>

## SDataProviderActivityFilter::SLATE_EVENT

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 107 · prototype

```
SDataProviderActivityFilter::SLATE_EVENT(FSimpleDelegate,OnActivityFilterChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-905648"></a>

## SDataProviderActivityFilter::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 111 · prototype

```
void SDataProviderActivityFilter::Construct(const FArguments & InArgs,const TWeakPtr<IStageMonitorSession> & InSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905611)

<a id="sym-905649"></a>

## SDataProviderActivityFilter::GetActivityFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 114 · function

```
const FDataProviderActivityFilter & SDataProviderActivityFilter::GetActivityFilter() const
```

Границы Ctags · строки 114–114

```
114 Возвращает *CurrentFilter
```

<a id="sym-905650"></a>

## SDataProviderActivityFilter::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 117 · prototype

```
void SDataProviderActivityFilter::RefreshMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905612)

Комментарий исходника

```
Refreshes session used to fetch data and update UI
```

<a id="sym-905651"></a>

## SDataProviderActivityFilter::ToggleProviderFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 122 · prototype

```
void SDataProviderActivityFilter::ToggleProviderFilter(FName ProviderName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905613)

Комментарий исходника

```
Toggles state of provider filter
```

<a id="sym-905652"></a>

## SDataProviderActivityFilter::IsProviderFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 125 · prototype

```
bool SDataProviderActivityFilter::IsProviderFiltered(FName ProviderName) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905614)

Комментарий исходника

```
Returns true if provider is currently filtered out
```

<a id="sym-905653"></a>

## SDataProviderActivityFilter::ToggleDataTypeFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 128 · prototype

```
void SDataProviderActivityFilter::ToggleDataTypeFilter(UScriptStruct * Type)
```

[Разбор связанной реализации](symbols-0906.md#sym-905615)

Комментарий исходника

```
Toggles state of data type filter
```

<a id="sym-905654"></a>

## SDataProviderActivityFilter::IsDataTypeFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 131 · prototype

```
bool SDataProviderActivityFilter::IsDataTypeFiltered(UScriptStruct * Type) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905616)

Комментарий исходника

```
Returns true if data type is currently filtered out
```

<a id="sym-905655"></a>

## SDataProviderActivityFilter::ToggleCriticalStateSourceFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 134 · prototype

```
void SDataProviderActivityFilter::ToggleCriticalStateSourceFilter(FName Source)
```

[Разбор связанной реализации](symbols-0906.md#sym-905617)

Комментарий исходника

```
Toggles state of critical state source filter
```

<a id="sym-905656"></a>

## SDataProviderActivityFilter::IsCriticalStateSourceFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 137 · prototype

```
bool SDataProviderActivityFilter::IsCriticalStateSourceFiltered(FName Source) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905618)

Комментарий исходника

```
Returns true if critical state source is currently filtered out
```

<a id="sym-905657"></a>

## SDataProviderActivityFilter::ToggleCriticalSourceEnabledFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 140 · prototype

```
void SDataProviderActivityFilter::ToggleCriticalSourceEnabledFilter()
```

[Разбор связанной реализации](symbols-0906.md#sym-905619)

Комментарий исходника

```
Toggles whether critical source filtering is enabled or not
```

<a id="sym-905658"></a>

## SDataProviderActivityFilter::ToggleTimeFilterEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 143 · prototype

```
void SDataProviderActivityFilter::ToggleTimeFilterEnabled(ECheckBoxState CheckboxState)
```

[Разбор связанной реализации](symbols-0906.md#sym-905620)

Комментарий исходника

```
Toggle whether time filtering is enabled.
```

<a id="sym-905659"></a>

## SDataProviderActivityFilter::IsCriticalSourceFilteringEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 146 · prototype

```
bool SDataProviderActivityFilter::IsCriticalSourceFilteringEnabled() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905621)

Комментарий исходника

```
Returns true if filtering by critical state source enabled
```

<a id="sym-905660"></a>

## SDataProviderActivityFilter::IsTimeFilterEnabled

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 149 · prototype

```
bool SDataProviderActivityFilter::IsTimeFilterEnabled() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905622)

Комментарий исходника

```
Returns true if filtering by message age is enabled.
```

<a id="sym-905661"></a>

## SDataProviderActivityFilter::MakeAddFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 152 · prototype

```
TSharedRef<SWidget> SDataProviderActivityFilter::MakeAddFilterMenu()
```

[Разбор связанной реализации](symbols-0906.md#sym-905623)

Комментарий исходника

```
Create the AddFilter menu when combo button is clicked. Different filter types will be submenus
```

<a id="sym-905662"></a>

## SDataProviderActivityFilter::CreateMessageTypeFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 155 · prototype

```
void SDataProviderActivityFilter::CreateMessageTypeFilterMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905624)

Комментарий исходника

```
Creates the menu listing the different message types filter
```

<a id="sym-905663"></a>

## SDataProviderActivityFilter::CreateProviderFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 158 · prototype

```
void SDataProviderActivityFilter::CreateProviderFilterMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905625)

Комментарий исходника

```
Creates the menu listing the different providers filter
```

<a id="sym-905664"></a>

## SDataProviderActivityFilter::ToggleRoleFilter

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 161 · prototype

```
void SDataProviderActivityFilter::ToggleRoleFilter(FName RoleName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905627)

Комментарий исходника

```
Toggles state of role filter
```

<a id="sym-905665"></a>

## SDataProviderActivityFilter::IsRoleFiltered

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 164 · prototype

```
bool SDataProviderActivityFilter::IsRoleFiltered(FName RoleName) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905628)

Комментарий исходника

```
Returns true if role is currently filtered out
```

<a id="sym-905666"></a>

## SDataProviderActivityFilter::CreateRoleFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 167 · prototype

```
void SDataProviderActivityFilter::CreateRoleFilterMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905629)

Комментарий исходника

```
Creates the menu listing the different roles filter
```

<a id="sym-905667"></a>

## SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 170 · prototype

```
void SDataProviderActivityFilter::CreateCriticalStateSourceFilterMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905630)

Комментарий исходника

```
Create the menu listing all critical state sources
```

<a id="sym-905668"></a>

## SDataProviderActivityFilter::CreateTimeFilterMenu

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 173 · prototype

```
void SDataProviderActivityFilter::CreateTimeFilterMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0906.md#sym-905632)

Комментарий исходника

```
Create a menu listing the options for filtering message based on their age.
```

<a id="sym-905669"></a>

## SDataProviderActivityFilter::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 176 · prototype

```
void SDataProviderActivityFilter::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905633)

Комментарий исходника

```
Binds this widget to some session callbacks
```

<a id="sym-905670"></a>

## SDataProviderActivityFilter::IsTimeFilterChecked

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 179 · prototype

```
ECheckBoxState SDataProviderActivityFilter::IsTimeFilterChecked() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905634)

Комментарий исходника

```
Returns whether the time filter checkbox should be checked or not.
```

<a id="sym-905671"></a>

## SDataProviderActivityFilter::GetMaxMessageAge

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 182 · prototype

```
TOptional<uint32> SDataProviderActivityFilter::GetMaxMessageAge() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905635)

Комментарий исходника

```
Return the max age in minutes where messages should be filtered out.
```

<a id="sym-905672"></a>

## SDataProviderActivityFilter::OnMaxMessageAgeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 185 · prototype

```
void SDataProviderActivityFilter::OnMaxMessageAgeChanged(uint32 NewMax)
```

[Разбор связанной реализации](symbols-0906.md#sym-905636)

Комментарий исходника

```
Handle modifying the maximum message age.
```

<a id="sym-905673"></a>

## SDataProviderActivityFilter::OnMaxMessageAgeCommitted

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 188 · prototype

```
void SDataProviderActivityFilter::OnMaxMessageAgeCommitted(uint32 NewMax,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-0906.md#sym-905637)

Комментарий исходника

```
Handle setting the new maximum message age.
```

<a id="sym-905674"></a>

## SDataProviderActivityFilter::LoadSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 191 · prototype

```
void SDataProviderActivityFilter::LoadSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905638)

Комментарий исходника

```
Load filtering settings from ini
```

<a id="sym-905675"></a>

## SDataProviderActivityFilter::SaveSettings

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderActivityFilter.h, строка 194 · prototype

```
void SDataProviderActivityFilter::SaveSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905641)

Комментарий исходника

```
Save filtering settings from ini
```

<a id="sym-905676"></a>

## FColumnDefinition::FColumnDefinition

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 44 · function

```
FColumnDefinition::FColumnDefinition(TAttribute<FText> InLabel,bool bInSortable,bool bInIsVisible,FGenerateRowFuncType * InGenerateRowFuncPtr,FWidgetTextGetterType InTextGetterPtr,FSetColumnArgumentsFuncType * InArgumentsColumnPtr=nullptr)
```

AST · строки 44–60

```
48 Инициализирует — : Label(MoveTemp(InLabel)) , bSortable(bInSortable) , bIsVisible(bInIsVisible) , GenerateRowFuncPtr(InGenerateRowFuncPtr) , WidgetTextGetterPtr(InTextGetterPtr) , ColumnArgumentsFuncPtr(InArgumentsColumnPtr)
55 Если (bTrackOrderIdCount)
57   Записывает в OrderId значение OrderIdCounter
58   Операция — OrderIdCounter++
```

<a id="sym-905677"></a>

## FColumnDefinition::FColumnDefinition

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 62 · prototype

```
FColumnDefinition::FColumnDefinition()
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-905678"></a>

## FColumnDefinition::BeginOrderIdCount

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 85 · function

```
void FColumnDefinition::BeginOrderIdCount()
```

Выполняет присваивание bTrackOrderIdCount из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в bTrackOrderIdCount значение true
```

<a id="sym-905679"></a>

## FColumnDefinition::EndOrderIdCount

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 89 · function

```
void FColumnDefinition::EndOrderIdCount()
```

Выполняет присваивание bTrackOrderIdCount из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в bTrackOrderIdCount значение false
```

<a id="sym-905680"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 131 · function

```
DataProviderListView::HeaderDef::__anonc216e6de0102()
```

Лямбда AST · строки 131–461

```
131 Захват лямбды — []
132 Вызывает FColumnDefinition::BeginOrderIdCount()
133 Объявляет — TMap<FName, FColumnDefinition> Header = { {State, { LOCTEXT("HeaderName_State", "State"), IsSortable, IsVisible, // Generate Column [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(Provider, &SDataProviderTableRow::GetStateGlyphs) .ColorAndOpacity(Provider, &SDataProviderTableRow::GetStateColorAndOpacity) ]; }, nullptr, [](SHeaderRow::FColumn::FArguments& Args) { Args.FixedWidth(55.f); } }}, {Status, { LOCTEXT("HeaderName_Status", "Status"), IsSortable, IsVisible, // Generate Column [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetStatus) .ToolTipText(Provider, &SDataProviderTableRow::GetStatusToolTip) ]; }, &SDataProviderTableRow::GetStatus, [](SHeaderRow::FColumn::FArguments& Args) { Args.FixedWidth(55.f); } }}, {Timecode, { LOCTEXT("HeaderName_Timecode", "Timecode"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetTimecode) ]; }, &SDataProviderTableRow::GetTimecode, } }, {MachineName, { LOCTEXT("HeaderName_MachineName", "Machine"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetMachineName) ]; }, &SDataProviderTableRow::GetMachineName, } }, {ProcessId, { LOCTEXT("HeaderName_ProcessId", "Process Id"), IsSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetProcessId) ]; }, &SDataProviderTableRow::GetProcessId, }}, {StageName, { LOCTEXT("HeaderName_StageName", "Stage Name"), IsSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetStageName) ]; }, &SDataProviderTableRow::GetStageName, }}, {Roles, { LOCTEXT("HeaderName_Roles", "Roles"), IsSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetRoles) ]; }, &SDataProviderTableRow::GetRoles, }}, {AverageFPS, { LOCTEXT("HeaderName_AverageFPS", "Average FPS"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetAverageFPS)) ]; }, &SDataProviderTableRow::GetAverageFPS, }}, {EstimatedMaxFPS, { LOCTEXT("HeaderName_EstimatedMaxFPS", "Estimated Max FPS"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetEstimatedMaxFPS)) ]; }, &SDataProviderTableRow::GetEstimatedMaxFPS, }}, {IdleTime, { LOCTEXT("HeaderName_IdleTime", "Idle Time (ms)"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetIdleTime)) ]; }, &SDataProviderTableRow::GetIdleTime, }}, {GameThreadTiming, { LOCTEXT("HeaderName_GameThread", "Game Thread (ms)"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGameThreadTiming)) ]; }, &SDataProviderTableRow::GetGameThreadTiming, } }, {GameThreadWaitTiming, { LOCTEXT("HeaderName_GameWaitThread", "Game Wait Time (ms)"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGameThreadWaitTiming)) ]; }, &SDataProviderTableRow::GetGameThreadWaitTiming, } }, {RenderThreadTiming, { LOCTEXT("HeaderName_RenderThread", "Render Thread (ms)"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetRenderThreadTiming)) ]; }, &SDataProviderTableRow::GetRenderThreadTiming, }}, {RenderThreadWaitTiming, { LOCTEXT("HeaderName_RenderWaitThread", "Render Wait Time (ms)"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetRenderThreadWaitTiming)) ]; }, &SDataProviderTableRow::GetRenderThreadWaitTiming, }}, {GPUTiming, { LOCTEXT("HeaderName_GPU", "GPU (ms)"), IsNotSortable, IsVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGPUTiming)) ]; }, &SDataProviderTableRow::GetGPUTiming, }}, {CPUMem, { LOCTEXT("HeaderName_CPUMem", "CPU Memory"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetCPUMem)) ]; }, &SDataProviderTableRow::GetCPUMem, }}, {GPUMem, { LOCTEXT("HeaderName_GPUMem", "GPU Memory"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGPUMem)) ]; }, &SDataProviderTableRow::GetGPUMem, } }, {AssetsToCompile, { LOCTEXT("HeaderName_Assets", "Assets To Compile"), IsNotSortable, IsNotVisible, [](SDataProviderTableRow* Provider) -> TSharedRef<SWidget> { return SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetAssetsLeftToCompile)) ]; }, &SDataProviderTableRow::GetAssetsLeftToCompile } }};
459 Вызывает FColumnDefinition::EndOrderIdCount()
460 Возвращает Header
```

<a id="sym-905681"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 139 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0202()
```

Лямбда AST · строки 139–151

```
138 Захват лямбды — []
140 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(Provider, &SDataProviderTableRow::GetStateGlyphs) .ColorAndOpacity(Provider, &SDataProviderTableRow::GetStateColorAndOpacity) ]
```

<a id="sym-905682"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 154 · function

```
DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0302()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Вызывает Args.FixedWidth(55.f)
```

<a id="sym-905683"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 163 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0402()
```

Лямбда AST · строки 163–174

```
162 Захват лямбды — []
164 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetStatus) .ToolTipText(Provider, &SDataProviderTableRow::GetStatusToolTip) ]
```

<a id="sym-905684"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0502

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 177 · function

```
DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0502()
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — []
178 Вызывает Args.FixedWidth(55.f)
```

<a id="sym-905685"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0602

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 185 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0602()
```

Лямбда AST · строки 185–195

```
184 Захват лямбды — []
186 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetTimecode) ]
```

<a id="sym-905686"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0702

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 203 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0702()
```

Лямбда AST · строки 203–213

```
202 Захват лямбды — []
204 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetMachineName) ]
```

<a id="sym-905687"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0802

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 221 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0802()
```

Лямбда AST · строки 221–231

```
220 Захват лямбды — []
222 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetProcessId) ]
```

<a id="sym-905688"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0902

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 238 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0902()
```

Лямбда AST · строки 238–248

```
237 Захват лямбды — []
239 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetStageName) ]
```

<a id="sym-905689"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0a02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 255 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0a02()
```

Лямбда AST · строки 255–265

```
254 Захват лямбды — []
256 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(Provider, &SDataProviderTableRow::GetRoles) ]
```

<a id="sym-905690"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0b02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 272 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0b02()
```

Лямбда AST · строки 272–282

```
271 Захват лямбды — []
273 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetAverageFPS)) ]
```

<a id="sym-905691"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0c02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 289 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0c02()
```

Лямбда AST · строки 289–299

```
288 Захват лямбды — []
290 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetEstimatedMaxFPS)) ]
```

<a id="sym-905692"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0d02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 306 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0d02()
```

Лямбда AST · строки 306–316

```
305 Захват лямбды — []
307 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetIdleTime)) ]
```

<a id="sym-905693"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0e02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 323 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0e02()
```

Лямбда AST · строки 323–333

```
322 Захват лямбды — []
324 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGameThreadTiming)) ]
```

<a id="sym-905694"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0f02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 341 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de0f02()
```

Лямбда AST · строки 341–351

```
340 Захват лямбды — []
342 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGameThreadWaitTiming)) ]
```

<a id="sym-905695"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1002

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 359 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1002()
```

Лямбда AST · строки 359–369

```
358 Захват лямбды — []
360 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetRenderThreadTiming)) ]
```

<a id="sym-905696"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1102

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 376 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1102()
```

Лямбда AST · строки 376–386

```
375 Захват лямбды — []
377 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetRenderThreadWaitTiming)) ]
```

<a id="sym-905697"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1202

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 393 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1202()
```

Лямбда AST · строки 393–403

```
392 Захват лямбды — []
394 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGPUTiming)) ]
```

<a id="sym-905698"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1302

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 410 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1302()
```

Лямбда AST · строки 410–420

```
409 Захват лямбды — []
411 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetCPUMem)) ]
```

<a id="sym-905699"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1402

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 427 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1402()
```

Лямбда AST · строки 427–437

```
426 Захват лямбды — []
428 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetGPUMem)) ]
```

<a id="sym-905700"></a>

## DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1502

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 445 · function

```
TSharedRef<SWidget> DataProviderListView::HeaderDef::__anonc216e6de0102::__anonc216e6de1502()
```

Лямбда AST · строки 445–455

```
444 Захват лямбды — []
446 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(MakeAttributeSP(Provider, &SDataProviderTableRow::GetAssetsLeftToCompile)) ]
```

<a id="sym-905701"></a>

## DataProviderListView::HeaderDef::GetSortedColumnNames

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 463 · function

```
TArray<FName> DataProviderListView::HeaderDef::GetSortedColumnNames()
```

AST · строки 463–480

```
466 Объявляет — TArray<FName> ColumnNames;
467 Вызывает Algo::Transform(StaticColumnHeader, ColumnNames, [](const TPair<FName,FColumnDefinition>& Item) { return Item.Get<0>(); })
473 Вызывает ColumnNames.Sort( [](const FName& A, const FName& B) { return StaticColumnHeader.Find(A)->OrderId < StaticColumnHeader.Find(B)->OrderId; })
479 Возвращает ColumnNames
```

<a id="sym-905702"></a>

## DataProviderListView::HeaderDef::GetSortedColumnNames::__anonc216e6de1602

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 469 · function

```
DataProviderListView::HeaderDef::GetSortedColumnNames::__anonc216e6de1602(const TPair<FName,FColumnDefinition>& Item)
```

Лямбда AST · строки 469–471

```
468 Захват лямбды — []
470 Возвращает Item.Get<0>()
```

<a id="sym-905703"></a>

## DataProviderListView::HeaderDef::GetSortedColumnNames::__anonc216e6de1702

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 475 · function

```
DataProviderListView::HeaderDef::GetSortedColumnNames::__anonc216e6de1702(const FName& A, const FName& B)
```

Лямбда AST · строки 475–477

```
474 Захват лямбды — []
476 Возвращает StaticColumnHeader.Find(A)->OrderId < StaticColumnHeader.Find(B)->OrderId
```

<a id="sym-905704"></a>

## FDataProviderTableRowData::FDataProviderTableRowData

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 492 · function

```
FDataProviderTableRowData::FDataProviderTableRowData(const FGuid & InIdentifier,const FStageInstanceDescriptor & InDescriptor,TWeakPtr<IStageMonitorSession> InSession)
```

AST · строки 492–497

```
493 Инициализирует — : Identifier(InIdentifier) , Descriptor(InDescriptor) , Session(InSession)
496 Пустое тело функции.
```

<a id="sym-905705"></a>

## FDataProviderTableRowData::UpdateCachedValues

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 500 · function

```
void FDataProviderTableRowData::UpdateCachedValues()
```

AST · строки 500–515

```
502 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
504   Записывает в CachedState значение SessionPtr->GetProviderState(Identifier)
506   Объявляет — TSharedPtr<FStageDataEntry> LatestData = SessionPtr->GetLatest(Identifier, FFramePerformanceProviderMessage::StaticStruct());
507   Если (LatestData.IsValid() && LatestData->Data.IsValid())
510     Объявляет — const FFramePerformanceProviderMessage* MessageData = reinterpret_cast<const FFramePerformanceProviderMessage*>(LatestData->Data->GetStructMemory());
511     Вызывает check(MessageData)
512     Записывает в CachedPerformanceData значение *MessageData
```

<a id="sym-905706"></a>

## SDataProviderTableRow::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 537 · function

```
void SDataProviderTableRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwerTableView)
```

AST · строки 537–545

```
539 Записывает в Item значение InArgs._Item
540 Вызывает check(Item.IsValid())
542 Объявляет — Super::FArguments Arg;
543 Записывает в Arg._Padding значение InArgs._Padding
544 Вызывает Super::Construct(Arg, InOwerTableView)
```

<a id="sym-905707"></a>

## SDataProviderTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 547 · function

```
TSharedRef<SWidget> SDataProviderTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 547–559

```
549 Объявляет — using namespace DataProviderListView::HeaderDef;
550 Объявляет — const FColumnDefinition* ColumnDef = StaticColumnHeader.Find(ColumnName);
551 Если (ColumnDef && ColumnDef->GenerateRowFuncPtr)
553   Объявляет — TSharedRef<SWidget> Widget = ColumnDef->GenerateRowFuncPtr(this);
554   Вызывает Widget->SetToolTipText( MakeAttributeSP(this, &SDataProviderTableRow::GetToolTipText))
556   Возвращает Widget
558 Возвращает SNullWidget::NullWidget
```

<a id="sym-905708"></a>

## SDataProviderTableRow::GetToolTipText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 561 · function

```
FText SDataProviderTableRow::GetToolTipText() const
```

AST с фрагментами · строки 561–580

```
563 Операция — using MemberFunc = FText(SDataProviderTableRow::*)() const;
564 Объявляет — using namespace DataProviderListView::HeaderDef;
565 Объявляет — const SDataProviderTableRow& ThisClass = *this;
566 Объявляет — FTextBuilder RunningTextObject;
568 Объявляет — TArray<FName> Columns = GetSortedColumnNames();
569 Перебор — for (const FName& Column : Columns)
571   Объявляет — const FColumnDefinition* ColumnDef = StaticColumnHeader.Find(Column);
572   Если (ColumnDef && ColumnDef->WidgetTextGetterPtr)
574     Объявляет — FColumnDefinition::FWidgetTextGetterType GetterPtr = ColumnDef->WidgetTextGetterPtr;
575     Вызывает RunningTextObject.AppendLineFormat(LOCTEXT("StageMonitorProviderToolTip", "{0} : {1}"), FText::FromString(Column.ToString()), (ThisClass.*GetterPtr)())
579 Возвращает RunningTextObject.ToText()
```

<a id="sym-905709"></a>

## SDataProviderTableRow::GetStateGlyphs

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 582 · function

```
FText SDataProviderTableRow::GetStateGlyphs() const
```

AST · строки 582–589

```
584 Если (Item->CachedPerformanceData.Status != EStageMonitorNodeStatus::Ready)
586   Возвращает FEditorFontGlyphs::Exclamation_Triangle
588 Возвращает FEditorFontGlyphs::Circle
```

<a id="sym-905710"></a>

## SDataProviderTableRow::GetStatusToolTip

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 591 · function

```
FText SDataProviderTableRow::GetStatusToolTip() const
```

Возвращает результат FText::AsCultureInvariant с аргументами Item->CachedPerformanceData.AssetInStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает FText::AsCultureInvariant(Item->CachedPerformanceData.AssetInStatus)
```

<a id="sym-905711"></a>

## SDataProviderTableRow::GetStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 596 · function

```
FText SDataProviderTableRow::GetStatus() const
```

AST · строки 596–615

```
598 Выбор ветви — switch(Item->CachedPerformanceData.Status)
600   Ветка EStageMonitorNodeStatus::LoadingMap
601     Возвращает LOCTEXT("Status_LoadingMap", "Loading")
602   Ветка EStageMonitorNodeStatus::Ready
603     Возвращает LOCTEXT("Status_Ready", "Ready")
604   Ветка EStageMonitorNodeStatus::HotReload
605     Возвращает LOCTEXT("Status_HotReload", "Reloading")
606   Ветка EStageMonitorNodeStatus::AssetCompiling
607     Возвращает LOCTEXT("Status_AssetCompiling", "Asset Compiling")
608   Ветка EStageMonitorNodeStatus::Unknown
609     Возвращает LOCTEXT("Status_Unknown", "Unknown")
610   Ветка default
611     Выходит из ближайшего цикла или switch — break;
612 Операция — ;
614 Возвращает LOCTEXT("Status_Undefined", "Undefined")
```

<a id="sym-905712"></a>

## SDataProviderTableRow::GetStateColorAndOpacity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 617 · function

```
FSlateColor SDataProviderTableRow::GetStateColorAndOpacity() const
```

AST · строки 617–640

```
619 Если (Item->CachedState != EStageDataProviderState::Closed && Item->CachedPerformanceData.Status != EStageMonitorNodeStatus::Ready)
621   Возвращает FLinearColor::Yellow
624 Выбор ветви — switch (Item->CachedState)
626   Ветка EStageDataProviderState::Active
628     Возвращает FLinearColor::Green
630   Ветка EStageDataProviderState::Inactive
632     Возвращает FLinearColor::Yellow
634   Ветка EStageDataProviderState::Closed
635   Ветка default
637     Возвращает FLinearColor::Red
```

<a id="sym-905713"></a>

## GetMemoryString

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 642 · function

```
FString GetMemoryString(const uint64 Value)
```

AST · строки 642–656

```
644 Если (Value > 1024 * 1024)
647   Возвращает FString::Printf( TEXT( "%.2f GB" ), float( static_cast<float>(Value) / (1024.0 * 1024.0 * 1024.0) ) )
649 Иначе
649   Если (Value > 1024)
652     Возвращает FString::Printf( TEXT( "%.2f MB" ), float( static_cast<float>(Value) / (1024.0 * 1024.0) ) )
655 Возвращает FString::Printf( TEXT( "%.2f KB" ), float( static_cast<float>(Value) / (1024.0) ) )
```

<a id="sym-905714"></a>

## SDataProviderTableRow::GetTimecode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 658 · function

```
FText SDataProviderTableRow::GetTimecode() const
```

AST · строки 658–662

```
660 Объявляет — const FTimecode CachedTimecode = FTimecode::FromFrameNumber(Item->CachedPerformanceData.FrameTime.Time.FrameNumber, Item->CachedPerformanceData.FrameTime.Rate);
661 Возвращает FText::FromString(CachedTimecode.ToString())
```

<a id="sym-905715"></a>

## SDataProviderTableRow::GetMachineName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 664 · function

```
FText SDataProviderTableRow::GetMachineName() const
```

Возвращает результат FText::FromString с аргументами Item->Descriptor.MachineName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает FText::FromString(Item->Descriptor.MachineName)
```

<a id="sym-905716"></a>

## SDataProviderTableRow::GetProcessId

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 669 · function

```
FText SDataProviderTableRow::GetProcessId() const
```

Возвращает результат FText::AsNumber с аргументами Item->Descriptor.ProcessId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает FText::AsNumber(Item->Descriptor.ProcessId)
```

<a id="sym-905717"></a>

## SDataProviderTableRow::GetStageName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 674 · function

```
FText SDataProviderTableRow::GetStageName() const
```

Возвращает результат FText::FromName с аргументами Item->Descriptor.FriendlyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает FText::FromName(Item->Descriptor.FriendlyName)
```

<a id="sym-905718"></a>

## SDataProviderTableRow::GetRoles

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 679 · function

```
FText SDataProviderTableRow::GetRoles() const
```

Возвращает результат FText::FromString с аргументами Item->Descriptor.RolesStringified. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает FText::FromString(Item->Descriptor.RolesStringified)
```

<a id="sym-905719"></a>

## SDataProviderTableRow::GetAverageFPS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 684 · function

```
FText SDataProviderTableRow::GetAverageFPS() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.AverageFPS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает FText::AsNumber(Item->CachedPerformanceData.AverageFPS)
```

<a id="sym-905720"></a>

## SDataProviderTableRow::GetEstimatedMaxFPS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 689 · function

```
FText SDataProviderTableRow::GetEstimatedMaxFPS() const
```

AST · строки 689–698

```
691 Объявляет — const FFramePerformanceProviderMessage& Data = Item->CachedPerformanceData;
692 Объявляет — const float TotalMS = Data.GameThreadMS + Data.GameThreadWaitMS;
693 Объявляет — const float EstimatedGPUIdle = TotalMS > Data.GPU_MS ? (TotalMS - Data.GPU_MS) : TotalMS;
694 Объявляет — const float EstimatedMinMS = TotalMS > EstimatedGPUIdle ? (TotalMS - EstimatedGPUIdle) : TotalMS;
695 Объявляет — const float ClampedEstimatedMS = FMath::Clamp(EstimatedMinMS, Data.GPU_MS, EstimatedMinMS);
696 Объявляет — const float EstimatedMaxFPS = ClampedEstimatedMS > 0 ? 1000.f / ClampedEstimatedMS : 0;
697 Возвращает FText::AsNumber(EstimatedMaxFPS)
```

<a id="sym-905721"></a>

## SDataProviderTableRow::GetIdleTime

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 700 · function

```
FText SDataProviderTableRow::GetIdleTime() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.IdleTimeMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает FText::AsNumber(Item->CachedPerformanceData.IdleTimeMS)
```

<a id="sym-905722"></a>

## SDataProviderTableRow::GetGameThreadTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 705 · function

```
FText SDataProviderTableRow::GetGameThreadTiming() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.GameThreadMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–708

```
707 Возвращает FText::AsNumber(Item->CachedPerformanceData.GameThreadMS)
```

<a id="sym-905723"></a>

## SDataProviderTableRow::GetGameThreadWaitTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 710 · function

```
FText SDataProviderTableRow::GetGameThreadWaitTiming() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.GameThreadWaitMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 710–713

```
712 Возвращает FText::AsNumber(Item->CachedPerformanceData.GameThreadWaitMS)
```

<a id="sym-905724"></a>

## SDataProviderTableRow::GetRenderThreadTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 715 · function

```
FText SDataProviderTableRow::GetRenderThreadTiming() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.RenderThreadMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает FText::AsNumber(Item->CachedPerformanceData.RenderThreadMS)
```

<a id="sym-905725"></a>

## SDataProviderTableRow::GetRenderThreadWaitTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 720 · function

```
FText SDataProviderTableRow::GetRenderThreadWaitTiming() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.RenderThreadWaitMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–723

```
722 Возвращает FText::AsNumber(Item->CachedPerformanceData.RenderThreadWaitMS)
```

<a id="sym-905726"></a>

## SDataProviderTableRow::GetGPUTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 725 · function

```
FText SDataProviderTableRow::GetGPUTiming() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.GPU_MS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает FText::AsNumber(Item->CachedPerformanceData.GPU_MS)
```

<a id="sym-905727"></a>

## SDataProviderTableRow::GetGPUMem

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 730 · function

```
FText SDataProviderTableRow::GetGPUMem() const
```

AST · строки 730–733

```
732 Возвращает FText::FromString(GetMemoryString(Item->CachedPerformanceData.GPU_MEM))
```

<a id="sym-905728"></a>

## SDataProviderTableRow::GetCPUMem

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 735 · function

```
FText SDataProviderTableRow::GetCPUMem() const
```

AST · строки 735–738

```
737 Возвращает FText::FromString(GetMemoryString(Item->CachedPerformanceData.CPU_MEM))
```

<a id="sym-905729"></a>

## SDataProviderTableRow::GetAssetsLeftToCompile

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 740 · function

```
FText SDataProviderTableRow::GetAssetsLeftToCompile() const
```

Возвращает результат FText::AsNumber с аргументами Item->CachedPerformanceData.CompilationTasksRemaining. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает FText::AsNumber(Item->CachedPerformanceData.CompilationTasksRemaining)
```

<a id="sym-905730"></a>

## UE::StageMonitor::Private::CaptureColumnVisibilityState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 753 · function

```
void UE::StageMonitor::Private::CaptureColumnVisibilityState(TSharedRef<SHeaderRow> HeaderRow)
```

AST · строки 753–773

```
755 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
756 Объявляет — TArray<TSharedPtr<FJsonValue>> Array;
757 Перебор — for (const SHeaderRow::FColumn& Column : HeaderRow->GetColumns())
759   Объявляет — TSharedPtr<FJsonObject> ColumnObject = MakeShared<FJsonObject>();
760   Вызывает ColumnObject->SetStringField(JsonKeys::ColumnId, Column.ColumnId.ToString())
761   Вызывает ColumnObject->SetBoolField(JsonKeys::IsVisible, Column.bIsVisible)
762   Вызывает Array.Add(MakeShared<FJsonValueObject>(ColumnObject))
764 Вызывает JsonObject->SetArrayField(JsonKeys::Values, Array)
766 Объявляет — FString Snapshot;
767 Объявляет — const TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&Snapshot);
768 Вызывает FJsonSerializer::Serialize(JsonObject.ToSharedRef(), Writer)
770 Объявляет — UStageMonitorEditorSettings* Settings = GetMutableDefault<UStageMonitorEditorSettings>();
771 Записывает в Settings->ColumnVisibilitySettings значение Snapshot
772 Вызывает Settings->SaveConfig()
```

<a id="sym-905731"></a>

## UE::StageMonitor::Private::GetColumnData

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 775 · function

```
TOptional<TPair<FString,bool>> UE::StageMonitor::Private::GetColumnData(const TSharedPtr<FJsonValue> & ColumnValue)
```

AST · строки 775–793

```
777 Объявляет — TSharedPtr<FJsonObject>* PossibleColumnObject;
778 Если (!ColumnValue->TryGetObject(PossibleColumnObject))
780   Возвращает {}
782 Объявляет — const TSharedPtr<FJsonObject>& ColumnObject = *PossibleColumnObject;
784 Объявляет — FString ColumnIdValue;
785 Объявляет — bool bIsVisible;
786 Если (!ColumnObject->TryGetStringField(JsonKeys::ColumnId, ColumnIdValue) || !ColumnObject->TryGetBoolField(JsonKeys::IsVisible, bIsVisible))
789   Возвращает {}
792 Возвращает {{ColumnIdValue, bIsVisible}}
```

<a id="sym-905732"></a>

## UE::StageMonitor::Private::RestoreColumnVisibilityState

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 795 · function

```
void UE::StageMonitor::Private::RestoreColumnVisibilityState(TSharedRef<SHeaderRow> HeaderRow)
```

AST · строки 795–816

```
797 Объявляет — const UStageMonitorEditorSettings* Settings = GetDefault<UStageMonitorEditorSettings>();
798 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
799 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Settings->ColumnVisibilitySettings);
800 Объявляет — const bool bIsValid = FJsonSerializer::Deserialize(Reader, JsonObject);
802 Если (!bIsValid)
804   Завершает вызов без значения
807 Объявляет — const TArray<TSharedPtr<FJsonValue>> ColumnObjects = JsonObject->GetArrayField(JsonKeys::Values);
808 Перебор — for (const TSharedPtr<FJsonValue>& ColumnValue : ColumnObjects)
810   Объявляет — const TOptional<TPair<FString,bool>> Data = GetColumnData(ColumnValue);
811   Если (Data)
813     Вызывает HeaderRow->SetShowGeneratedColumn(*Data->Key, Data->Value)
```

<a id="sym-905733"></a>

## SDataProviderListView::Construct

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 822 · function

```
void SDataProviderListView::Construct(const FArguments & InArgs,const TWeakPtr<IStageMonitorSession> & InSession)
```

AST · строки 822–883

```
824 Объявляет — using namespace DataProviderListView::HeaderDef;
826 Записывает в SortedColumnName значение DataProviderListView::HeaderDef::StageName
827 Записывает в SortMode значение EColumnSortMode::Ascending
829 Вызывает AttachToMonitorSession(InSession)
832 Записывает в HeaderRow значение SNew(SHeaderRow) .OnHiddenColumnsListChanged_Lambda([this]() { if (!bUpdatingColumnVisibility) { UE::StageMonitor::Private::CaptureColumnVisibilityState(HeaderRow.ToSharedRef()); } } ) .CanSelectGeneratedColumn(true)
843 Вызывает Super::Construct ( Super::FArguments() .ListItemsSource(&ListItemsSource) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SDataProviderListView::OnGenerateRow) .HeaderRow(HeaderRow) )
852 Объявляет — TArray<FName> ColumnNames = GetSortedColumnNames();
855 Перебор — for (const FName& ColumnName : ColumnNames)
857   Объявляет — const FColumnDefinition* Column = StaticColumnHeader.Find(ColumnName);
858   Объявляет — SHeaderRow::FColumn::FArguments Args = SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName) .DefaultLabel(Column->Label) .HAlignHeader(HAlign_Center) .HAlignCell(HAlign_Center) ;
864   Если (Column->bSortable)
866     Вызывает Args.SortMode(this, &SDataProviderListView::GetColumnSortMode, ColumnName) .OnSort(this, &SDataProviderListView::OnColumnSortModeChanged)
869   Если (Column->ColumnArgumentsFuncPtr)
871     Вызывает Column->ColumnArgumentsFuncPtr(Args)
873   Вызывает HeaderRow->AddColumn(Args)
877 Объявляет — TGuardValue<bool> DoNotSave(bUpdatingColumnVisibility, true);
878 Вызывает SetDefaultColumnVisibilities()
879 Вызывает UE::StageMonitor::Private::RestoreColumnVisibilityState(HeaderRow.ToSharedRef())
882 Вызывает RebuildDataProviderList()
```

<a id="sym-905734"></a>

## SDataProviderListView::Construct::__anonc216e6de1802

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 834 · function

```
SDataProviderListView::Construct::__anonc216e6de1802()
```

Лямбда AST · строки 834–839

```
833 Захват лямбды — [this]
835 Если (!bUpdatingColumnVisibility)
837   Вызывает UE::StageMonitor::Private::CaptureColumnVisibilityState(HeaderRow.ToSharedRef())
```

<a id="sym-905735"></a>

## SDataProviderListView::SetDefaultColumnVisibilities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 885 · function

```
void SDataProviderListView::SetDefaultColumnVisibilities()
```

AST · строки 885–892

```
887 Объявляет — using namespace DataProviderListView::HeaderDef;
888 Перебор — for (const TPair<FName,FColumnDefinition>& Item : StaticColumnHeader)
890   Вызывает HeaderRow->SetShowGeneratedColumn(Item.Key, Item.Value.bIsVisible)
```

<a id="sym-905736"></a>

## SDataProviderListView::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 894 · function

```
void SDataProviderListView::RefreshMonitorSession(TWeakPtr<IStageMonitorSession> NewSession)
```

AST · строки 894–898

```
896 Вызывает AttachToMonitorSession(NewSession)
897 Записывает в bRebuildListRequested значение true
```

<a id="sym-905737"></a>

## SDataProviderListView::~SDataProviderListView

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 900 · function

```
SDataProviderListView::~SDataProviderListView()
```

AST · строки 900–906

```
902 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
904   Вызывает SessionPtr->OnStageDataProviderListChanged().RemoveAll(this)
```

<a id="sym-905738"></a>

## SDataProviderListView::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 908 · function

```
void SDataProviderListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 908–931

```
910 Объявляет — bool bForceRefresh = false;
911 Если (bRebuildListRequested)
913   Вызывает RebuildDataProviderList()
914   Вызывает RebuildList()
915   Записывает в bRebuildListRequested значение false
916   Записывает в bForceRefresh значение true
920 Объявляет — const double RefreshRate = GetDefault<UStageMonitorEditorSettings>()->RefreshRate;
921 Если (bForceRefresh || (FApp::GetCurrentTime() - LastRefreshTime > RefreshRate))
923   Записывает в LastRefreshTime значение FApp::GetCurrentTime()
924   Перебор — for (FDataProviderTableRowDataPtr& RowDataPtr : ListItemsSource)
926     Вызывает RowDataPtr->UpdateCachedValues()
930 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-905739"></a>

## SDataProviderListView::OnGenerateRow

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 933 · function

```
TSharedRef<ITableRow> SDataProviderListView::OnGenerateRow(FDataProviderTableRowDataPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 933–941

```
935 Объявляет — TSharedRef<SDataProviderTableRow> Row = SNew(SDataProviderTableRow, OwnerTable) .Padding(2.0f) .Item(InItem);
939 Вызывает ListRowWidgets.Add(Row)
940 Возвращает Row
```

<a id="sym-905740"></a>

## SDataProviderListView::OnStageMonitoringMachineListChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 943 · function

```
void SDataProviderListView::OnStageMonitoringMachineListChanged()
```

Выполняет присваивание bRebuildListRequested из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 943–946

```
945 Записывает в bRebuildListRequested значение true
```

<a id="sym-905741"></a>

## SDataProviderListView::RebuildDataProviderList

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 948 · function

```
void SDataProviderListView::RebuildDataProviderList()
```

AST · строки 948–969

```
950 Вызывает ListItemsSource.Reset()
952 Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
954   Объявляет — const TConstArrayView<FStageSessionProviderEntry> Providers = SessionPtr->GetProviders();
955   Перебор — for (const FStageSessionProviderEntry& Provider : Providers)
957     Объявляет — TSharedRef<FDataProviderTableRowData> RowData = MakeShared<FDataProviderTableRowData>(Provider.Identifier, Provider.Descriptor, Session);
958     Вызывает ListItemsSource.Add(RowData)
961   Перебор — for (FDataProviderTableRowDataPtr& TableRowData : ListItemsSource)
963     Вызывает TableRowData->UpdateCachedValues()
967 Вызывает SortProviderList()
968 Вызывает RequestListRefresh()
```

<a id="sym-905742"></a>

## SDataProviderListView::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 971 · function

```
void SDataProviderListView::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

AST · строки 971–987

```
973 Если (NewSession != Session)
975   Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
977     Вызывает SessionPtr->OnStageDataProviderListChanged().RemoveAll(this)
980   Записывает в Session значение NewSession
982   Если (TSharedPtr<IStageMonitorSession> SessionPtr = Session.Pin())
984     Вызывает SessionPtr->OnStageDataProviderListChanged().AddSP(this, &SDataProviderListView::OnStageMonitoringMachineListChanged)
```

<a id="sym-905743"></a>

## SDataProviderListView::GetColumnSortMode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 989 · function

```
EColumnSortMode::Type SDataProviderListView::GetColumnSortMode(const FName ColumnId) const
```

AST · строки 989–997

```
991 Если (ColumnId == SortedColumnName)
993   Возвращает SortMode
996 Возвращает EColumnSortMode::None
```

<a id="sym-905744"></a>

## SDataProviderListView::OnColumnSortModeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 999 · function

```
void SDataProviderListView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

AST · строки 999–1006

```
1001 Записывает в SortedColumnName значение ColumnId
1002 Записывает в SortMode значение InSortMode
1004 Вызывает SortProviderList()
1005 Вызывает RequestListRefresh()
```

<a id="sym-905745"></a>

## SDataProviderListView::SortProviderList

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 1008 · function

```
void SDataProviderListView::SortProviderList()
```

AST · строки 1008–1083

```
1010 Объявляет — auto Compare = [this](const FDataProviderTableRowDataPtr& Lhs, const FDataProviderTableRowDataPtr& Rhs, const FName& ColumnName, EColumnSortMode::Type CurrentSortMode) { if (ColumnName == DataProviderListView::HeaderDef::State) { return CurrentSortMode == EColumnSortMode::Ascending ? Lhs->CachedState < Rhs->CachedState : Lhs->CachedState > Rhs->CachedState; } if (ColumnName == DataProviderListView::HeaderDef::Status) { const int32 CompareResult = Lhs->CachedPerformanceData.Status < Rhs->CachedPerformanceData.Status; return CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; } else if (ColumnName == DataProviderListView::HeaderDef::MachineName) { const int32 CompareResult = Lhs->Descriptor.MachineName.Compare(Rhs->Descriptor.MachineName); return CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; } else if (ColumnName == DataProviderListView::HeaderDef::StageName) { const int32 CompareResult = Lhs->Descriptor.FriendlyName.Compare(Rhs->Descriptor.FriendlyName); return CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; } else if (ColumnName == DataProviderListView::HeaderDef::ProcessId) { return CurrentSortMode == EColumnSortMode::Ascending ? Lhs->Descriptor.ProcessId < Rhs->Descriptor.ProcessId : Lhs->Descriptor.ProcessId > Rhs->Descriptor.ProcessId; } else if (ColumnName == DataProviderListView::HeaderDef::Roles) { if (CachedRoleStringToArray.Contains(Lhs->Descriptor.RolesStringified) == false) { TArray<FString> RoleArray; Lhs->Descriptor.RolesStringified.ParseIntoArray(RoleArray, TEXT(",")); CachedRoleStringToArray.Add(Lhs->Descriptor.RolesStringified, RoleArray); } if (CachedRoleStringToArray.Contains(Rhs->Descriptor.RolesStringified) == false) { TArray<FString> RoleArray; Rhs->Descriptor.RolesStringified.ParseIntoArray(RoleArray, TEXT(",")); CachedRoleStringToArray.Add(Rhs->Descriptor.RolesStringified, RoleArray); } const TArray<FString>& LhsRoles = CachedRoleStringToArray.FindChecked(Lhs->Descriptor.RolesStringified); const TArray<FString>& RhsRoles = CachedRoleStringToArray.FindChecked(Rhs->Descriptor.RolesStringified); TArray<FString>::TConstIterator LhsIterator = LhsRoles.CreateConstIterator(); TArray<FString>::TConstIterator RhsIterator = RhsRoles.CreateConstIterator(); bool bIsValid = false; do { const FString LhsRole = LhsIterator ? *LhsIterator : FString(); const FString RhsRole = RhsIterator ? *RhsIterator : FString(); const int32 CompareResult = LhsRole.Compare(RhsRole); if (CompareResult != 0) { return CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0; } bIsValid = LhsIterator && RhsIterator; ++LhsIterator; ++RhsIterator; } while (bIsValid); return CurrentSortMode == EColumnSortMode::Ascending ? true : false; } else { return CurrentSortMode == EColumnSortMode::Ascending ? Lhs->Descriptor.SessionId < Rhs->Descriptor.SessionId : Lhs->Descriptor.SessionId > Rhs->Descriptor.SessionId; } };
1079 Вызывает ListItemsSource.StableSort([&](const FDataProviderTableRowDataPtr& Lhs, const FDataProviderTableRowDataPtr& Rhs) { return Compare(Lhs, Rhs, SortedColumnName, SortMode); })
```

<a id="sym-905746"></a>

## SDataProviderListView::SortProviderList::__anonc216e6de1902

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 1011 · function

```
SDataProviderListView::SortProviderList::__anonc216e6de1902(const FDataProviderTableRowDataPtr& Lhs, const FDataProviderTableRowDataPtr& Rhs, const FName& ColumnName, EColumnSortMode::Type CurrentSortMode)
```

Лямбда AST · строки 1011–1077

```
1010 Захват лямбды — [this]
1012 Если (ColumnName == DataProviderListView::HeaderDef::State)
1014   Возвращает CurrentSortMode == EColumnSortMode::Ascending ? Lhs->CachedState < Rhs->CachedState : Lhs->CachedState > Rhs->CachedState
1016 Если (ColumnName == DataProviderListView::HeaderDef::Status)
1018   Объявляет — const int32 CompareResult = Lhs->CachedPerformanceData.Status < Rhs->CachedPerformanceData.Status;
1019   Возвращает CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
1021 Иначе
1021   Если (ColumnName == DataProviderListView::HeaderDef::MachineName)
1023     Объявляет — const int32 CompareResult = Lhs->Descriptor.MachineName.Compare(Rhs->Descriptor.MachineName);
1024     Возвращает CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
1026   Иначе
1026     Если (ColumnName == DataProviderListView::HeaderDef::StageName)
1028       Объявляет — const int32 CompareResult = Lhs->Descriptor.FriendlyName.Compare(Rhs->Descriptor.FriendlyName);
1029       Возвращает CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
1031     Иначе
1031       Если (ColumnName == DataProviderListView::HeaderDef::ProcessId)
1033         Возвращает CurrentSortMode == EColumnSortMode::Ascending ? Lhs->Descriptor.ProcessId < Rhs->Descriptor.ProcessId : Lhs->Descriptor.ProcessId > Rhs->Descriptor.ProcessId
1035       Иначе
1035         Если (ColumnName == DataProviderListView::HeaderDef::Roles)
1037           Если (CachedRoleStringToArray.Contains(Lhs->Descriptor.RolesStringified) == false)
1039             Объявляет — TArray<FString> RoleArray;
1040             Вызывает Lhs->Descriptor.RolesStringified.ParseIntoArray(RoleArray, TEXT(","))
1041             Вызывает CachedRoleStringToArray.Add(Lhs->Descriptor.RolesStringified, RoleArray)
1043           Если (CachedRoleStringToArray.Contains(Rhs->Descriptor.RolesStringified) == false)
1045             Объявляет — TArray<FString> RoleArray;
1046             Вызывает Rhs->Descriptor.RolesStringified.ParseIntoArray(RoleArray, TEXT(","))
1047             Вызывает CachedRoleStringToArray.Add(Rhs->Descriptor.RolesStringified, RoleArray)
1050           Объявляет — const TArray<FString>& LhsRoles = CachedRoleStringToArray.FindChecked(Lhs->Descriptor.RolesStringified);
1051           Объявляет — const TArray<FString>& RhsRoles = CachedRoleStringToArray.FindChecked(Rhs->Descriptor.RolesStringified);
1052           Объявляет — TArray<FString>::TConstIterator LhsIterator = LhsRoles.CreateConstIterator();
1053           Объявляет — TArray<FString>::TConstIterator RhsIterator = RhsRoles.CreateConstIterator();
1054           Объявляет — bool bIsValid = false;
1055           Тело цикла — do
1057             Объявляет — const FString LhsRole = LhsIterator ? *LhsIterator : FString();
1058             Объявляет — const FString RhsRole = RhsIterator ? *RhsIterator : FString();
1059             Объявляет — const int32 CompareResult = LhsRole.Compare(RhsRole);
1060             Если (CompareResult != 0)
1062               Возвращает CurrentSortMode == EColumnSortMode::Ascending ? CompareResult < 0 : CompareResult > 0
1065             Записывает в bIsValid значение LhsIterator && RhsIterator
1066             Операция — ++LhsIterator
1067             Операция — ++RhsIterator
1055           Условие продолжения — (bIsValid)
1071           Возвращает CurrentSortMode == EColumnSortMode::Ascending ? true : false
1073         Иначе
1075           Возвращает CurrentSortMode == EColumnSortMode::Ascending ? Lhs->Descriptor.SessionId < Rhs->Descriptor.SessionId : Lhs->Descriptor.SessionId > Rhs->Descriptor.SessionId
```

<a id="sym-905747"></a>

## SDataProviderListView::SortProviderList::__anonc216e6de1a02

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.cpp, строка 1080 · function

```
SDataProviderListView::SortProviderList::__anonc216e6de1a02(const FDataProviderTableRowDataPtr& Lhs, const FDataProviderTableRowDataPtr& Rhs)
```

Лямбда AST · строки 1080–1082

```
1079 Захват лямбды — [&]
1081 Возвращает Compare(Lhs, Rhs, SortedColumnName, SortMode)
```

<a id="sym-905748"></a>

## SDataProviderTableRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 22 · function

```
SDataProviderTableRow::SLATE_BEGIN_ARGS(SDataProviderTableRow)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-905749"></a>

## SDataProviderTableRow::SLATE_ARGUMENT

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 23 · prototype

```
SDataProviderTableRow::SLATE_ARGUMENT(FDataProviderTableRowDataPtr,Item)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-905750"></a>

## SDataProviderTableRow::GetStateGlyphs

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 31 · prototype

```
FText SDataProviderTableRow::GetStateGlyphs() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905709)

Комментарий исходника

```
Getters to populate the UI
```

<a id="sym-905751"></a>

## SDataProviderTableRow::GetStateColorAndOpacity

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 32 · prototype

```
FSlateColor SDataProviderTableRow::GetStateColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905712)

<a id="sym-905752"></a>

## SDataProviderTableRow::GetStatus

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 33 · prototype

```
FText SDataProviderTableRow::GetStatus() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905711)

<a id="sym-905753"></a>

## SDataProviderTableRow::GetStatusToolTip

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 34 · prototype

```
FText SDataProviderTableRow::GetStatusToolTip() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905710)

<a id="sym-905754"></a>

## SDataProviderTableRow::GetTimecode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 35 · prototype

```
FText SDataProviderTableRow::GetTimecode() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905714)

<a id="sym-905755"></a>

## SDataProviderTableRow::GetMachineName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 36 · prototype

```
FText SDataProviderTableRow::GetMachineName() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905715)

<a id="sym-905756"></a>

## SDataProviderTableRow::GetProcessId

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 37 · prototype

```
FText SDataProviderTableRow::GetProcessId() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905716)

<a id="sym-905757"></a>

## SDataProviderTableRow::GetStageName

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 38 · prototype

```
FText SDataProviderTableRow::GetStageName() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905717)

<a id="sym-905758"></a>

## SDataProviderTableRow::GetRoles

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 39 · prototype

```
FText SDataProviderTableRow::GetRoles() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905718)

<a id="sym-905759"></a>

## SDataProviderTableRow::GetAverageFPS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 40 · prototype

```
FText SDataProviderTableRow::GetAverageFPS() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905719)

<a id="sym-905760"></a>

## SDataProviderTableRow::GetEstimatedMaxFPS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 41 · prototype

```
FText SDataProviderTableRow::GetEstimatedMaxFPS() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905720)

<a id="sym-905761"></a>

## SDataProviderTableRow::GetIdleTime

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 42 · prototype

```
FText SDataProviderTableRow::GetIdleTime() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905721)

<a id="sym-905762"></a>

## SDataProviderTableRow::GetGameThreadTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 43 · prototype

```
FText SDataProviderTableRow::GetGameThreadTiming() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905722)

<a id="sym-905763"></a>

## SDataProviderTableRow::GetGameThreadWaitTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 44 · prototype

```
FText SDataProviderTableRow::GetGameThreadWaitTiming() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905723)

<a id="sym-905764"></a>

## SDataProviderTableRow::GetRenderThreadTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 45 · prototype

```
FText SDataProviderTableRow::GetRenderThreadTiming() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905724)

<a id="sym-905765"></a>

## SDataProviderTableRow::GetRenderThreadWaitTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 46 · prototype

```
FText SDataProviderTableRow::GetRenderThreadWaitTiming() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905725)

<a id="sym-905766"></a>

## SDataProviderTableRow::GetGPUTiming

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 47 · prototype

```
FText SDataProviderTableRow::GetGPUTiming() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905726)

<a id="sym-905767"></a>

## SDataProviderTableRow::GetGPUMem

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 48 · prototype

```
FText SDataProviderTableRow::GetGPUMem() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905727)

<a id="sym-905768"></a>

## SDataProviderTableRow::GetCPUMem

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 49 · prototype

```
FText SDataProviderTableRow::GetCPUMem() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905728)

<a id="sym-905769"></a>

## SDataProviderTableRow::GetAssetsLeftToCompile

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 50 · prototype

```
FText SDataProviderTableRow::GetAssetsLeftToCompile() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905729)

<a id="sym-905770"></a>

## SDataProviderTableRow::GetToolTipText

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 51 · prototype

```
FText SDataProviderTableRow::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905708)

<a id="sym-905771"></a>

## SDataProviderTableRow::GenerateWidgetForColumn

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 55 · prototype

```
TSharedRef<SWidget> SDataProviderTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905707)

Комментарий исходника

```
Handles creation of each columns widget
```

<a id="sym-905772"></a>

## SDataProviderListView::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 73 · function

```
SDataProviderListView::SLATE_BEGIN_ARGS(SDataProviderListView)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-905773"></a>

## SDataProviderListView::SLATE_END_ARGS

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 74 · prototype

```
SDataProviderListView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-905774"></a>

## SDataProviderListView::RefreshMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 79 · prototype

```
void SDataProviderListView::RefreshMonitorSession(TWeakPtr<IStageMonitorSession> NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905736)

Комментарий исходника

```
Updates the session this widget is currently sourcing data from
```

<a id="sym-905775"></a>

## SDataProviderListView::~SDataProviderListView

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 82 · prototype

```
SDataProviderListView::~SDataProviderListView()
```

[Разбор связанной реализации](symbols-0906.md#sym-905737)

Комментарий исходника

```
Cleanup ourselves
```

<a id="sym-905776"></a>

## SDataProviderListView::Tick

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 85 · prototype

```
void SDataProviderListView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0906.md#sym-905738)

Комментарий исходника

```
Used to refresh cached values shown in UI
```

<a id="sym-905777"></a>

## SDataProviderListView::OnGenerateRow

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 90 · prototype

```
TSharedRef<ITableRow> SDataProviderListView::OnGenerateRow(FDataProviderTableRowDataPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0906.md#sym-905739)

Комментарий исходника

```
Generate a new row for the listview using the Item data
```

<a id="sym-905778"></a>

## SDataProviderListView::OnStageMonitoringMachineListChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 93 · prototype

```
void SDataProviderListView::OnStageMonitoringMachineListChanged()
```

[Разбор связанной реализации](symbols-0906.md#sym-905740)

Комментарий исходника

```
Callback triggered when provider list changed
```

<a id="sym-905779"></a>

## SDataProviderListView::RebuildDataProviderList

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 96 · prototype

```
void SDataProviderListView::RebuildDataProviderList()
```

[Разбор связанной реализации](symbols-0906.md#sym-905741)

Комментарий исходника

```
Rebuild provider list from scratch
```

<a id="sym-905780"></a>

## SDataProviderListView::AttachToMonitorSession

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 99 · prototype

```
void SDataProviderListView::AttachToMonitorSession(const TWeakPtr<IStageMonitorSession> & NewSession)
```

[Разбор связанной реализации](symbols-0906.md#sym-905742)

Комментарий исходника

```
Binds to the current session desired delegates
```

<a id="sym-905781"></a>

## SDataProviderListView::GetColumnSortMode

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 102 · prototype

```
EColumnSortMode::Type SDataProviderListView::GetColumnSortMode(const FName ColumnId) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905743)

Комментарий исходника

```
Returns sort method for a given column name
```

<a id="sym-905782"></a>

## SDataProviderListView::OnColumnSortModeChanged

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 105 · prototype

```
void SDataProviderListView::OnColumnSortModeChanged(const EColumnSortPriority::Type SortPriority,const FName & ColumnId,const EColumnSortMode::Type InSortMode)
```

[Разбор связанной реализации](symbols-0906.md#sym-905744)

Комментарий исходника

```
Called when sort mode changed for a given column
```

<a id="sym-905783"></a>

## SDataProviderListView::SortProviderList

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 108 · prototype

```
void SDataProviderListView::SortProviderList()
```

[Разбор связанной реализации](symbols-0906.md#sym-905745)

Комментарий исходника

```
Sorts provider list based on active column sort mode
```

<a id="sym-905784"></a>

## SDataProviderListView::SetDefaultColumnVisibilities

Plugins/VirtualProduction/StageMonitoring/Source/StageMonitorEditor/Private/Widgets/SDataProviderListView.h, строка 113 · prototype

```
void SDataProviderListView::SetDefaultColumnVisibilities()
```

[Разбор связанной реализации](symbols-0906.md#sym-905735)

Комментарий исходника

```
Set the default column visibility state.
```

<a id="sym-905785"></a>

## FStormSyncMemoryReader::GetArchiveName

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Internal/StormSyncMemoryReader.h, строка 16 · function

```
FString FStormSyncMemoryReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FStormSyncMemoryReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("FStormSyncMemoryReader")
```

<a id="sym-905786"></a>

## FStormSyncMemoryReader::TotalSize

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Internal/StormSyncMemoryReader.h, строка 21 · function

```
int64 FStormSyncMemoryReader::TotalSize()
```

AST · строки 21–24

```
23 Возвращает Buffer ? Buffer->Num() : 0
```

<a id="sym-905787"></a>

## FStormSyncMemoryReader::Serialize

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Internal/StormSyncMemoryReader.h, строка 26 · function

```
void FStormSyncMemoryReader::Serialize(void * OutData,int64 InNum)
```

AST · строки 26–41

```
28 Если (InNum && !IsError())
31   Если (Buffer && Offset + InNum <= TotalSize())
33     Вызывает FMemory::Memcpy(OutData, &(*Buffer)[Offset], InNum)
34     Обновляет Offset операцией += с InNum
36   Иначе
38     Вызывает SetError()
```

<a id="sym-905788"></a>

## FStormSyncMemoryReader::FStormSyncMemoryReader

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Internal/StormSyncMemoryReader.h, строка 44 · function

```
FStormSyncMemoryReader::FStormSyncMemoryReader(const FStormSyncBufferPtr & InBuffer)
```

AST · строки 44–49

```
45 Инициализирует — : Buffer(InBuffer)
47 Вызывает SetIsLoading(true)
48 Вызывает SetIsPersistent(false)
```

<a id="sym-905789"></a>

## FStormSyncCommandLineUtils::Parse

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCommandLineUtils.cpp, строка 7 · function

```
void FStormSyncCommandLineUtils::Parse(const TCHAR * CmdLine,TArray<FName> & Arguments)
```

AST · строки 7–18

```
9 Объявляет — TArray<FString> Tokens;
10 Объявляет — TArray<FString> Switches;
11 Объявляет — TMap<FString, FString> Params;
12 Вызывает UCommandlet::ParseCommandLine(CmdLine, Tokens, Switches, Params)
14 Перебор — for (FString Token : Tokens)
16   Вызывает Arguments.Add(FName(*Token))
```

<a id="sym-905790"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncCore,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-905791"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-905792"></a>

## UStormSyncCoreSettings::UStormSyncCoreSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreSettings.cpp, строка 5 · function

```
UStormSyncCoreSettings::UStormSyncCoreSettings()
```

AST · строки 5–12

```
7 Записывает в CategoryName значение TEXT("Storm Sync")
9 Вызывает IgnoredPackagesInternal.Add(TEXT("/Engine"))
10 Вызывает IgnoredPackagesInternal.Add(TEXT("/Script"))
11 Записывает в ExportDefaultNameFormatString значение TEXT("%Y_%m_%d_%H%M%S")
```

<a id="sym-905793"></a>

## UE::StormSyncCore::Private::GetChunkBufferSize

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 29 · function

```
uint64 UE::StormSyncCore::Private::GetChunkBufferSize()
```

AST · строки 29–32

```
31 Возвращает ChunkBufferSize
```

<a id="sym-905794"></a>

## UE::StormSyncCore::Private::ArchiveCopy

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 35 · function

```
void UE::StormSyncCore::Private::ArchiveCopy(FArchive & InReadArchive,FArchive & InWriteArchive,int64 InSizeToCopy,TArray64<uint8> & InChunkBuffer)
```

AST · строки 35–50

```
38 Если (!ensure(InReadArchive.IsLoading()) || !ensure(InWriteArchive.IsSaving()))
40   Завершает вызов без значения
43 Цикл с условием — while (InSizeToCopy > 0)
45   Объявляет — const int64 ChunkSize = FMath::Min(InChunkBuffer.Num(), InSizeToCopy);
46   Вызывает InReadArchive.Serialize(InChunkBuffer.GetData(), ChunkSize)
47   Вызывает InWriteArchive.Serialize(InChunkBuffer.GetData(), ChunkSize)
48   Обновляет InSizeToCopy операцией -= с ChunkSize
```

<a id="sym-905795"></a>

## FStormSyncCoreUtils::GetAssetData

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 53 · function

```
bool FStormSyncCoreUtils::GetAssetData(const FString & InPackageName,TArray<FAssetData> & OutAssets,TArray<FName> & OutDependencies)
```

AST · строки 53–108

```
55 Объявляет — FString Filename = InPackageName;
58 Если (!FPackageName::DoesPackageExist(InPackageName, &Filename))
62   Объявляет — constexpr bool bIncludeReadOnlyRoots = false;
63   Если (FPackageName::IsValidLongPackageName(InPackageName, bIncludeReadOnlyRoots))
65     Объявляет — const UPackage* Package = FindPackage(nullptr, *InPackageName);
67     Объявляет — const FString PackageExtension = Package && Package->ContainsMap() ? FPackageName::GetMapPackageExtension() : FPackageName::GetAssetPackageExtension();
68     Записывает в Filename значение FPackageName::LongPackageNameToFilename(InPackageName, PackageExtension)
72 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(Filename);
75 Объявляет — const EPackageExtension PackageExtension = FPackagePath::ParseExtension(AbsoluteFilename);
77 Если (PackageExtension == EPackageExtension::Unspecified || PackageExtension == EPackageExtension::Custom)
79   Возвращает false
82 Объявляет — constexpr bool bGetDependencies = true;
83 Объявляет — IAssetRegistry::FLoadPackageRegistryData LoadedData(bGetDependencies);
85 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
86 Вызывает AssetRegistry.LoadPackageRegistryData(AbsoluteFilename, LoadedData)
88 Записывает в OutAssets значение MoveTemp(LoadedData.Data)
90 Перебор — for (const FName& Dependency : LoadedData.DataDependencies)
93   Если (OutDependencies.Contains(Dependency))
95     Переходит к следующей итерации — continue;
99   Если (FPackageName::IsValidLongPackageName(Dependency.ToString()))
101     Вызывает OutDependencies.Add(Dependency)
106 Вызывает OutDependencies.Add(FName(*InPackageName))
107 Возвращает !OutAssets.IsEmpty()
```

<a id="sym-905796"></a>

## FStormSyncCoreUtils::GetDependenciesForPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 110 · function

```
bool FStormSyncCoreUtils::GetDependenciesForPackages(const TArray<FName> & InPackageNames,TArray<FName> & OutDependencies,FText & OutErrorText,const bool bInShouldValidatePackages)
```

AST · строки 110–140

```
112 Если (InPackageNames.IsEmpty())
114   Записывает в OutErrorText значение LOCTEXT("PackageNames_Empty", "Provided PackageNames array is empty.")
115   Возвращает false
119 Если (bInShouldValidatePackages && !ValidateAssets(InPackageNames, OutErrorText))
121   Возвращает false
124 Объявляет — TArray<FString> PackageNames;
125 Вызывает Algo::Transform(InPackageNames, PackageNames, [] (const FName& PackageName) { return PackageName.ToString(); })
128 Перебор — for (const FName& PackageName : InPackageNames)
131   Вызывает OutDependencies.Add(PackageName)
132   Вызывает RecursiveGetDependencies(PackageName, OutDependencies)
137 Вызывает OutDependencies.Sort(FNameLexicalLess())
139 Возвращает true
```

<a id="sym-905797"></a>

## FStormSyncCoreUtils::GetDependenciesForPackages::__anon4dbb04450102

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 125 · function

```
FStormSyncCoreUtils::GetDependenciesForPackages::__anon4dbb04450102(const FName& PackageName)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — []
125 Возвращает PackageName.ToString()
```

<a id="sym-905798"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesForPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 142 · function

```
bool FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(const TArray<FName> & InPackageNames,TArray<FStormSyncFileDependency> & OutFileDependencies,FText & OutErrorText,const bool bInShouldValidatePackages)
```

AST · строки 142–154

```
144 Объявляет — TArray<FName> PackageDependencies;
145 Если (!GetDependenciesForPackages(InPackageNames, PackageDependencies, OutErrorText, bInShouldValidatePackages))
147   Возвращает false
150 Объявляет — const TArray<FStormSyncFileDependency> FileDependencies = GetAvaFileDependenciesFromPackageNames(PackageDependencies, !bInShouldValidatePackages);
151 Вызывает OutFileDependencies.Append(FileDependencies)
153 Возвращает true
```

<a id="sym-905799"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 156 · function

```
TArray<FStormSyncFileDependency> FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames(const TArray<FName> & InPackageNames,bool bInShouldIncludeInvalid)
```

AST · строки 156–169

```
158 Объявляет — TArray<FStormSyncFileDependency> FileDependencies;
159 Перебор — for (const FName& PackageName : InPackageNames)
161   Объявляет — FStormSyncFileDependency FileDependency = CreateStormSyncFile(PackageName);
162   Если (FileDependency.IsValid() || bInShouldIncludeInvalid)
164     Вызывает FileDependencies.Add(FileDependency)
168 Возвращает FileDependencies
```

<a id="sym-905800"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesAsync

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 171 · function

```
TFuture<TArray<FStormSyncFileDependency>> FStormSyncCoreUtils::GetAvaFileDependenciesAsync(const TArray<FName> & InPackageNames,const bool bInShouldValidatePackages,EAsyncExecution InThreadType)
```

AST · строки 171–187

```
173 Объявляет — TArray<FName> LocalPackageNames = InPackageNames;
174 Возвращает Async(InThreadType, [PackageNames = MoveTemp(LocalPackageNames), bInShouldValidatePackages]() { FText ErrorText; TArray<FStormSyncFileDependency> FileDependencies; if (!GetAvaFileDependenciesForPackages(PackageNames, FileDependencies, ErrorText, bInShouldValidatePackages)) { UE_LOGF(LogStormSyncCore, Error, "FStormSyncCoreUtils::GetAvaFileDependenciesAsync - Error: %ls", *ErrorText.ToString()); return FileDependencies; } return FileDependencies; })
```

<a id="sym-905801"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesAsync::__anon4dbb04450202

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 175 · function

```
FStormSyncCoreUtils::GetAvaFileDependenciesAsync::__anon4dbb04450202()
```

Лямбда AST · строки 175–186

```
174 Захват лямбды — [PackageNames = MoveTemp(LocalPackageNames), bInShouldValidatePackages]
176 Объявляет — FText ErrorText;
177 Объявляет — TArray<FStormSyncFileDependency> FileDependencies;
179 Если (!GetAvaFileDependenciesForPackages(PackageNames, FileDependencies, ErrorText, bInShouldValidatePackages))
181   Вызывает UE_LOGF(LogStormSyncCore, Error, "FStormSyncCoreUtils::GetAvaFileDependenciesAsync - Error: %ls", *ErrorText.ToString())
182   Возвращает FileDependencies
185 Возвращает FileDependencies
```

<a id="sym-905802"></a>

## FStormSyncCoreUtils::CreateStormSyncFile

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 189 · function

```
FStormSyncFileDependency FStormSyncCoreUtils::CreateStormSyncFile(const FName & InPackageName)
```

AST · строки 189–213

```
191 Объявляет — const FString PackageNameStr = InPackageName.ToString();
193 Объявляет — FStormSyncFileDependency FileDependency(InPackageName);
195 Объявляет — FString PackageFilepath;
196 Если (FPackageName::DoesPackageExist(PackageNameStr, &PackageFilepath))
198   Если (const TUniquePtr<FArchive> FileHandle = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*PackageFilepath)))
200     Записывает в FileDependency.Timestamp значение IFileManager::Get().GetTimeStamp(*PackageFilepath).ToUnixTimestamp()
201     Записывает в FileDependency.FileSize значение FileHandle->TotalSize()
204     Объявляет — const FMD5Hash FileMD5Hash = FMD5Hash::HashFile(*PackageFilepath);
205     Записывает в FileDependency.FileHash значение LexToString(FileMD5Hash)
208     Вызывает FileHandle->Close()
212 Возвращает FileDependency
```

<a id="sym-905803"></a>

## FStormSyncCoreUtils::CreatePakBufferWithDependencies

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 215 · function

```
bool FStormSyncCoreUtils::CreatePakBufferWithDependencies(const TArray<FName> & InPackageNames,FArchive & OutPakArchive,FText & OutErrorText,const FOnFileAdded & InOnFileAdded)
```

AST · строки 215–224

```
217 Объявляет — TArray<FName> PackageDependencies;
218 Если (!GetDependenciesForPackages(InPackageNames, PackageDependencies, OutErrorText))
220   Возвращает false
223 Возвращает CreatePakBuffer(PackageDependencies, OutPakArchive, OutErrorText, InOnFileAdded)
```

<a id="sym-905804"></a>

## FStormSyncCoreUtils::CreatePakBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 226 · function

```
bool FStormSyncCoreUtils::CreatePakBuffer(const TArray<FName> & InPackageNames,FArchive & OutPakArchive,FText & OutErrorText,const FOnFileAdded & InOnFileAdded)
```

AST · строки 226–330

```
228 Объявляет — const double StartTime = FPlatformTime::Seconds();
231 Если (InPackageNames.IsEmpty())
233   Записывает в OutErrorText значение LOCTEXT("CreatePakBuffer_PackageNames_Empty", "Provided PackageNames array is empty.")
234   Возвращает false
237 Если (!OutPakArchive.IsSaving())
239   Записывает в OutErrorText значение FText::Format( LOCTEXT("CreatePakBuffer_ArchiveNotWritable", "CreatePakBuffer: Archive \"{0}\" is not writable."), FText::FromString(OutPakArchive.GetArchiveName()))
242   Возвращает false
245 Объявляет — TArray<FName> PackageNames;
247 Объявляет — const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>();
248 Вызывает check(Settings)
251 Если (Settings->bFilterInvalidReferences)
256   Записывает в PackageNames значение InPackageNames.FilterByPredicate([](const FName& PackageName) { return FPackageName::DoesPackageExist(PackageName.ToString()); })
261 Иначе
264   Записывает в PackageNames значение InPackageNames
268 Если (!ValidateAssets(PackageNames, OutErrorText))
270   Возвращает false
273 Объявляет — const int64 StartOffset = OutPakArchive.Tell();
275 Объявляет — int32 FileCount = PackageNames.Num();
276 Операция — OutPakArchive << FileCount
278 Объявляет — TArray64<uint8> ChunkBuffer;
279 Вызывает ChunkBuffer.SetNumUninitialized(UE::StormSyncCore::Private::GetChunkBufferSize())
281 Вызывает UE_LOGF(LogStormSyncCore, Display, "FStormSyncCoreUtils::CreatePakBuffer - Creating Pak file for %d files.", PackageNames.Num())
283 Перебор — for (const FName& PackageName : PackageNames)
285   Объявляет — const FString PackageNameStr = PackageName.ToString();
286   Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::CreatePakBuffer - Handle `%ls` file to add.", *PackageNameStr)
288   Объявляет — FString PackageFilepath;
289   Если (!FPackageName::DoesPackageExist(PackageNameStr, &PackageFilepath))
291     Вызывает checkf(false, TEXT("Attempting to create pak with \"%s\" which is not a file."), *PackageNameStr)
292     Возвращает false
295   Если (const TUniquePtr<FArchive> FileHandle = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*PackageFilepath)))
297     Объявляет — int64 FileSize = FileHandle->TotalSize();
298     Объявляет — int64 Timestamp = IFileManager::Get().GetTimeStamp(*PackageFilepath).ToUnixTimestamp();
301     Объявляет — FMD5Hash FileMD5Hash = FMD5Hash::HashFile(*PackageFilepath);
302     Объявляет — FString FileHash = LexToString(FileMD5Hash);
305     Объявляет — FString FinalAssetName = PackageNameStr + FPaths::GetExtension(PackageFilepath, /*bIncludeDot*/true);
306     Операция — OutPakArchive << FinalAssetName
309     Операция — OutPakArchive << FileSize
312     Операция — OutPakArchive << Timestamp
315     Операция — OutPakArchive << FileHash
318     Вызывает UE::StormSyncCore::Private::ArchiveCopy(*FileHandle, OutPakArchive, FileSize, ChunkBuffer)
321     Вызывает FileHandle->Close()
323     Вызывает InOnFileAdded.ExecuteIfBound(FStormSyncFileDependency(PackageName, FileSize, Timestamp, FileHash))
327 Вызывает UE_LOGF(LogStormSyncCore, Display, "Added %d files to %ls, %lld bytes total, time %.2lfs.", FileCount, *OutPakArchive.GetArchiveName(), OutPakArchive.Tell() - StartOffset, FPlatformTime::Seconds() - StartTime)
329 Возвращает true
```

<a id="sym-905805"></a>

## FStormSyncCoreUtils::CreatePakBuffer::__anon4dbb04450302

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 257 · function

```
FStormSyncCoreUtils::CreatePakBuffer::__anon4dbb04450302(const FName& PackageName)
```

Лямбда AST · строки 257–259

```
256 Захват лямбды — []
258 Возвращает FPackageName::DoesPackageExist(PackageName.ToString())
```

<a id="sym-905806"></a>

## FStormSyncCoreUtils::ExtractPakBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 332 · function

```
bool FStormSyncCoreUtils::ExtractPakBuffer(FArchive & InPakArchive,const FStormSyncCoreExtractArgs & InExtractArgs,TArray<FText> & OutErrors)
```

AST · строки 332–437

```
334 Если (!InPakArchive.IsLoading())
336   Вызывает UE_LOGF(LogStormSyncCore, Error, "FStormSyncCoreUtils:ExtractPakBuffer Cannot Extract package from non-reader archive \"%ls\"", *InPakArchive.GetArchiveName())
337   Возвращает false
340 Вызывает UE_LOGF(LogStormSyncCore, Display, "FStormSyncCoreUtils:ExtractPakBuffer Extracting package from archive of size: %lld", InPakArchive.TotalSize())
342 Объявляет — bool bSuccess = true;
344 Объявляет — int32 FileCount = 0;
345 Операция — InPakArchive << FileCount
348 Вызывает InExtractArgs.OnPakPreExtract.ExecuteIfBound(FileCount)
350 Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils:ExtractPakBuffer FileCount: %d", FileCount)
352 Объявляет — TArray64<uint8> ChunkBuffer;
353 Вызывает ChunkBuffer.SetNumUninitialized(UE::StormSyncCore::Private::GetChunkBufferSize())
355 Цикл — for (int32 Index = 0; Index < FileCount; ++Index)
358   Объявляет — FString PackagePath;
359   Операция — InPakArchive << PackagePath
362   Объявляет — const FString Extension = FPaths::GetExtension(PackagePath, /*bIncludeDot*/true);
363   Вызывает PackagePath.RemoveFromEnd(Extension)
366   Объявляет — uint64 FileSize = 0;
367   Операция — InPakArchive << FileSize
370   Объявляет — int64 Timestamp = 0;
371   Операция — InPakArchive << Timestamp
374   Объявляет — FString FileHash;
375   Операция — InPakArchive << FileHash
378   Объявляет — const FName PackageName = FName(*PackagePath);
380   Объявляет — FText ErrorText;
381   Объявляет — FString DestFilepath = FStormSyncFileDependency::GetDestFilepath(PackageName, ErrorText);
382   Если (DestFilepath.IsEmpty())
385     Вызывает OutErrors.Add(ErrorText)
386     Записывает в bSuccess значение false
387     Вызывает InPakArchive.Seek(InPakArchive.Tell() + FileSize)
389   Иначе
391     Обновляет DestFilepath операцией += с Extension
394     Объявляет — FStormSyncFileDependency FileDependency = FStormSyncFileDependency(PackageName, FileSize, Timestamp, FileHash);
396     Если (InExtractArgs.OnGetArchiveForExtract.IsBound())
398       Объявляет — const FStormSyncArchivePtr Archive = InExtractArgs.OnGetArchiveForExtract.Execute(FileDependency, DestFilepath);
399       Если (Archive && Archive->IsSaving())
401         Вызывает UE::StormSyncCore::Private::ArchiveCopy(InPakArchive, *Archive, FileSize, ChunkBuffer)
404         Вызывает InExtractArgs.OnArchiveExtracted.ExecuteIfBound(FileDependency, DestFilepath, Archive)
406       Иначе
408         Если (Archive && !Archive->IsSaving())
410           Объявляет — const FString ErrorMessage = FString::Printf(TEXT("FStormSyncCoreUtils::ExtractPakBuffer - A non-saving archive was provided, skipping \"%s\"."), *DestFilepath);
411           Вызывает OutErrors.Add(FText::FromString(ErrorMessage))
412           Записывает в bSuccess значение false
414         Вызывает InPakArchive.Seek(InPakArchive.Tell() + FileSize)
417     Иначе
417       Если (InExtractArgs.OnFileExtract.IsBound())
420         Объявляет — FStormSyncBufferPtr Buffer = MakeShared<FStormSyncBuffer>();
421         Вызывает Buffer->Reset(FileSize)
422         Вызывает Buffer->AddUninitialized(FileSize)
423         Вызывает InPakArchive.Serialize(Buffer->GetData(), Buffer->Num())
424         Вызывает InExtractArgs.OnFileExtract.Execute(FileDependency, DestFilepath, Buffer)
426       Иначе
428         Вызывает InPakArchive.Seek(InPakArchive.Tell() + FileSize)
434 Вызывает InExtractArgs.OnPakPostExtract.ExecuteIfBound(FileCount)
436 Возвращает bSuccess
```

<a id="sym-905807"></a>

## FStormSyncCoreUtils::GetHumanReadableByteSize

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 439 · function

```
FString FStormSyncCoreUtils::GetHumanReadableByteSize(uint64 InSize)
```

AST · строки 439–460

```
441 Объявляет — TArray<FString> Suffixes = {TEXT("B"), TEXT("KB"), TEXT("MB"), TEXT("GB")};
443 Объявляет — int32 i = 0;
444 Объявляет — double Bytes = InSize;
446 Объявляет — constexpr uint16 Divider = 1024;
447 Объявляет — constexpr float FloatDivider = 1024.0;
449 Объявляет — const int32 SuffixesCount = Suffixes.Num();
451 Если (InSize > Divider)
453   Цикл — for (i = 0; (InSize / Divider) > 0 && i < SuffixesCount - 1; i++, InSize /= Divider)
455     Записывает в Bytes значение InSize / FloatDivider
459 Возвращает FString::Printf(TEXT("%.02lf %s"), Bytes, *Suffixes[i])
```

<a id="sym-905808"></a>

## FStormSyncCoreUtils::GetSyncFileModifiers

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 462 · function

```
TArray<FStormSyncFileModifierInfo> FStormSyncCoreUtils::GetSyncFileModifiers(const TArray<FName> & InPackageNames,const TArray<FStormSyncFileDependency> & InRemoteDependencies)
```

AST · строки 462–568

```
464 Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::GetSyncFileModifiers - InPackageNames: %d, InRemoteDependencies: %d", InPackageNames.Num(), InRemoteDependencies.Num())
467 Если (InPackageNames.IsEmpty())
469   Возвращает {}
473 Объявляет — TArray<FStormSyncFileModifierInfo> Modifiers;
476 Объявляет — FText ErrorText;
477 Объявляет — TArray<FStormSyncFileDependency> LocalDependencies;
479 Вызывает GetAvaFileDependenciesForPackages(InPackageNames, LocalDependencies, ErrorText)
482 Перебор — for (const FStormSyncFileDependency& LocalDependency : LocalDependencies)
484   Объявляет — const FStormSyncFileDependency* MatchingDependency = InRemoteDependencies.FindByPredicate([LocalDependency](const FStormSyncFileDependency& Item) { return LocalDependency.PackageName == Item.PackageName; });
491   Если (!MatchingDependency)
493     Объявляет — FStormSyncFileModifierInfo Modifier;
494     Записывает в Modifier.ModifierOperation значение EStormSyncModifierOperation::Missing
495     Записывает в Modifier.FileDependency значение LocalDependency
496     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tAdding Modifier: %ls", *Modifier.ToString())
497     Вызывает Modifiers.Add(Modifier)
502 Объявляет — TArray<FName> RemotePackageNames;
503 Вызывает Algo::Transform(InRemoteDependencies, RemotePackageNames, [](const FStormSyncFileDependency& RemoteDependency) { return RemoteDependency.PackageName; })
508 Объявляет — TArray<FStormSyncFileDependency> LocalFiles = GetAvaFileDependenciesFromPackageNames(RemotePackageNames);
511 Перебор — for (const FStormSyncFileDependency& RemoteDependency : InRemoteDependencies)
513   Объявляет — const FStormSyncFileDependency* MatchingDependency = LocalFiles.FindByPredicate([RemoteDependency](const FStormSyncFileDependency& Item) { return RemoteDependency.PackageName == Item.PackageName; });
519   Если (!MatchingDependency)
521     Объявляет — FStormSyncFileModifierInfo Modifier;
522     Записывает в Modifier.ModifierOperation значение EStormSyncModifierOperation::Addition
523     Записывает в Modifier.FileDependency значение RemoteDependency
524     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tAdding Modifier: %ls", *Modifier.ToString())
525     Вызывает Modifiers.Add(Modifier)
527     Переходит к следующей итерации — continue;
532   Объявляет — bool bIsDirty = false;
538   Если (MatchingDependency->FileSize != RemoteDependency.FileSize)
540     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::GetSyncFileModifiers - Handle %ls", *RemoteDependency.PackageName.ToString())
541     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tLocal: %ls", *MatchingDependency->ToString())
542     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tRemote: %ls", *RemoteDependency.ToString())
543     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tDirty because of mismatch filesize %lld vs %lld", MatchingDependency->FileSize, RemoteDependency.FileSize)
544     Записывает в bIsDirty значение true
547   Иначе
547     Если (MatchingDependency->FileHash != RemoteDependency.FileHash)
549       Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::GetSyncFileModifiers - Handle %ls", *RemoteDependency.PackageName.ToString())
550       Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tLocal: %ls", *MatchingDependency->ToString())
551       Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tRemote: %ls", *RemoteDependency.ToString())
552       Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tDirty because of mismatch file hash %ls vs %ls", *MatchingDependency->FileHash, *RemoteDependency.FileHash)
553       Записывает в bIsDirty значение true
557   Если (bIsDirty)
559     Объявляет — FStormSyncFileModifierInfo Modifier;
560     Записывает в Modifier.ModifierOperation значение EStormSyncModifierOperation::Overwrite
561     Записывает в Modifier.FileDependency значение *MatchingDependency
562     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "\tAdding Modifier: %ls", *Modifier.ToString())
563     Вызывает Modifiers.Add(Modifier)
567 Возвращает Modifiers
```

<a id="sym-905809"></a>

## FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450402

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 485 · function

```
FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450402(const FStormSyncFileDependency& Item)
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [LocalDependency]
486 Возвращает LocalDependency.PackageName == Item.PackageName
```

<a id="sym-905810"></a>

## FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450502

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 504 · function

```
FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450502(const FStormSyncFileDependency& RemoteDependency)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — []
505 Возвращает RemoteDependency.PackageName
```

<a id="sym-905811"></a>

## FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450602

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 514 · function

```
FStormSyncCoreUtils::GetSyncFileModifiers::__anon4dbb04450602(const FStormSyncFileDependency& Item)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — [RemoteDependency]
515 Возвращает RemoteDependency.PackageName == Item.PackageName
```

<a id="sym-905812"></a>

## FStormSyncCoreUtils::RecursiveGetDependencies

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 570 · function

```
void FStormSyncCoreUtils::RecursiveGetDependencies(const FName & InPackageName,TArray<FName> & OutAllDependencies)
```

AST · строки 570–594

```
572 Объявляет — TArray<FName> Dependencies;
573 Объявляет — TArray<FAssetData> Assets;
574 Если (!GetAssetData(InPackageName.ToString(), Assets, Dependencies))
576   Вызывает UE_LOGF(LogStormSyncCore, Warning, "FStormSyncCoreUtils::RecursiveGetDependencies - GetAssetData failed to load assets for %ls", *InPackageName.ToString())
577   Завершает вызов без значения
580 Перебор — for (const FName& Dependency : Dependencies)
582   Объявляет — const FString DependencyName = Dependency.ToString();
583   Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::RecursiveGetDependencies - Gather dependencies for %ls", *DependencyName)
585   Если (IsValidDependency(DependencyName))
587     Если (!OutAllDependencies.Contains(Dependency))
589       Вызывает OutAllDependencies.Add(Dependency)
590       Вызывает RecursiveGetDependencies(Dependency, OutAllDependencies)
```

<a id="sym-905813"></a>

## FStormSyncCoreUtils::IsValidDependency

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 596 · function

```
bool FStormSyncCoreUtils::IsValidDependency(const FString & InDependencyName)
```

AST · строки 596–625

```
598 Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::IsValidDependency - Check dependency (%ls)", *InDependencyName)
600 Объявляет — const UStormSyncCoreSettings* Settings = GetDefault<UStormSyncCoreSettings>();
601 Вызывает check(Settings)
604 Если (Settings->bExportOnlyGameContent && !InDependencyName.StartsWith(TEXT("/Game")))
606   Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::IsValidDependency - Filter out dependency \"%ls\". Ignored by bExportOnlyGameContent setting", *InDependencyName)
607   Возвращает false
611 Объявляет — TArray<FName> IgnoredPackages = Settings->IgnoredPackages.Array();
612 Вызывает IgnoredPackages.Append(Settings->IgnoredPackagesInternal.Array())
615 Перебор — for (const FName IgnoredPackageName : IgnoredPackages)
617   Если (InDependencyName.StartsWith(IgnoredPackageName.ToString()))
619     Вызывает UE_LOGF(LogStormSyncCore, Verbose, "FStormSyncCoreUtils::IsValidDependency - Filter out dependency \"%ls\". Ignored by \"%ls\" IgnoredPackages setting", *InDependencyName, *IgnoredPackageName.ToString())
620     Возвращает false
624 Возвращает true
```

<a id="sym-905814"></a>

## FStormSyncCoreUtils::ValidateAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncCoreUtils.cpp, строка 627 · function

```
bool FStormSyncCoreUtils::ValidateAssets(const TArray<FName> & InAssetsFilename,FText & OutErrorText)
```

AST · строки 627–641

```
629 Перебор — for (const FName& PackageName : InAssetsFilename)
631   Объявляет — FString PackageFilename;
632   Объявляет — FString PackageNameStr = PackageName.ToString();
633   Если (!FPackageName::DoesPackageExist(PackageNameStr, &PackageFilename))
635     Записывает в OutErrorText значение FText::Format(LOCTEXT("ValidateAssets_Asset_Invalid", "{0} does not exist on disk."), FText::FromString(PackageNameStr))
636     Возвращает false
640 Возвращает true
```

<a id="sym-905815"></a>

## FStormSyncFileDependency::GetDestFilepath

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncPackageDescriptor.cpp, строка 10 · function

```
FString FStormSyncFileDependency::GetDestFilepath(const FName & InPackageName,FText & OutFailureReason)
```

AST · строки 10–51

```
12 Объявляет — const FString PackageNamePath = InPackageName.ToString();
13 Если (PackageNamePath.IsEmpty())
16   Записывает в OutFailureReason значение LOCTEXT("PackageName_Empty", "Couldn't determine destination filepath, PackageName is empty.")
17   Возвращает {}
20 Объявляет — FString DestFilepath;
26 Если (!FPackageName::TryConvertLongPackageNameToFilename(PackageNamePath, DestFilepath))
28   Записывает в OutFailureReason значение FText::Format( LOCTEXT("PackageName_Invalid", "Couldn't determine Mount point and Relative path for \"{0}\"."), FText::FromName(InPackageName) )
32   Возвращает {}
36 Объявляет — FPackageName::EErrorCode ErrorCode;
37 Если (!FPackageName::TryConvertToMountedPath(FPaths::ConvertRelativePathToFull(DestFilepath), /*OutLocalPathNoExtension*/nullptr, /*OutPackageName*/nullptr, /*OutObjectName*/nullptr, /*OutSubObjectName*/nullptr, /*OutExtension*/nullptr, /*OutFlexNameType*/nullptr, &ErrorCode))
46   Записывает в OutFailureReason значение FPackageName::FormatErrorAsText(PackageNamePath, ErrorCode)
47   Возвращает {}
50 Возвращает DestFilepath
```

<a id="sym-905816"></a>

## FStormSyncFileDependency::IsValid

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncPackageDescriptor.cpp, строка 53 · function

```
bool FStormSyncFileDependency::IsValid() const
```

AST · строки 53–56

```
55 Возвращает Timestamp != 0 && FileSize != 0 && !FileHash.IsEmpty()
```

<a id="sym-905817"></a>

## FStormSyncFileDependency::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncPackageDescriptor.cpp, строка 58 · function

```
FString FStormSyncFileDependency::ToString() const
```

AST · строки 58–61

```
60 Возвращает FString::Printf(TEXT("PackageName: %s, Timestamp: %lld, FileSize: %lld, FileHash: %s"), *PackageName.ToString(), Timestamp, FileSize, *FileHash)
```

<a id="sym-905818"></a>

## FStormSyncPackageDescriptor::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncPackageDescriptor.cpp, строка 63 · function

```
FString FStormSyncPackageDescriptor::ToString() const
```

AST · строки 63–66

```
65 Возвращает FString::Printf(TEXT("Name: %s, Version: %s, Description: %s, Files: %d"), *Name, *Version, *Description, Dependencies.Num())
```

<a id="sym-905819"></a>

## FStormSyncFileModifierInfo::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Private/StormSyncPackageDescriptor.cpp, строка 68 · function

```
FString FStormSyncFileModifierInfo::ToString() const
```

AST · строки 68–71

```
70 Возвращает FString::Printf(TEXT("ModifierOperation: %s, FileDependency: %s"), *UEnum::GetValueAsString(ModifierOperation), *FileDependency.ToString())
```

<a id="sym-905820"></a>

## FStormSyncCommandLineUtils::Parse

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCommandLineUtils.h, строка 22 · prototype

```
void FStormSyncCommandLineUtils::Parse(const TCHAR * CmdLine,TArray<FName> & Arguments)
```

[Разбор связанной реализации](symbols-0906.md#sym-905789)

Комментарий исходника

```
Parses a string into tokens, separating switches (beginning with - or /) from
other parameters

@param	CmdLine		the string to parse
@param	Arguments	[out] filled with all the non-option arguments found in the string
```

<a id="sym-905821"></a>

## FStormSyncConnectedDevice::FStormSyncConnectedDevice

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 61 · prototype

```
FStormSyncConnectedDevice::FStormSyncConnectedDevice()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905822"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 77 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRequestImportBuffer,const FStormSyncPackageDescriptor &,const FStormSyncArchivePtr &)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestImportBuffer,const FStormSyncPackageDescriptor &,const FStormSyncArchivePtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905823"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 84 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnRequestImportFile,const FString &)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestImportFile,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905824"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 91 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnFileImported,const FString &)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFileImported,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905825"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 99 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPakAssetExtracted,const FName &,const FString &)
```

Явное объявление · строки 99–99

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPakAssetExtracted,const FName &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905826"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 108 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPreStartSendingBuffer,const FString &,const FString &,int32)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreStartSendingBuffer,const FString &,const FString &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-905827"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 116 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStartSendingBuffer,const FString &,int32)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStartSendingBuffer,const FString &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905828"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 124 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReceivingBytes,const FString &,int32)
```

Явное объявление · строки 124–124

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReceivingBytes,const FString &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905829"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 131 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTransferComplete,const FString &)
```

Явное объявление · строки 131–131

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransferComplete,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905830"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 141 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnServiceDiscoveryConnection,const FString &,const FStormSyncConnectedDevice &)
```

Явное объявление · строки 141–141

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceDiscoveryConnection,const FString &,const FStormSyncConnectedDevice &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905831"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 151 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnServiceDiscoveryStateChange,const FString &,EStormSyncConnectedDeviceState)
```

Явное объявление · строки 151–151

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceDiscoveryStateChange,const FString &,EStormSyncConnectedDeviceState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905832"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 157 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE(FOnServiceDiscoveryReceivedWakeup)
```

Явное объявление · строки 157–157

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceDiscoveryReceivedWakeup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905833"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 167 · prototype

```
FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnServiceDiscoveryServerStatusChange,const FString &,bool)
```

Явное объявление · строки 167–167

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnServiceDiscoveryServerStatusChange,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-905834"></a>

## FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreDelegates.h, строка 173 · prototype

```
FOnStormSyncServerStarted FStormSyncCoreDelegates::DECLARE_MULTICAST_DELEGATE(FOnStormSyncServerStopped)
```

Явное объявление · строки 173–173

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStormSyncServerStopped). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-905835"></a>

## UStormSyncCoreSettings::UStormSyncCoreSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreSettings.h, строка 21 · prototype

```
UStormSyncCoreSettings::UStormSyncCoreSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905792)

<a id="sym-905836"></a>

## FStormSyncCoreExtractArgs::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 22 · prototype

```
FStormSyncCoreExtractArgs::DECLARE_DELEGATE_OneParam(FOnPakPreExtract,int32)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPakPreExtract,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905837"></a>

## FStormSyncCoreExtractArgs::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 28 · prototype

```
FStormSyncCoreExtractArgs::DECLARE_DELEGATE_OneParam(FOnPakPostExtract,int32)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPakPostExtract,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905838"></a>

## FStormSyncCoreExtractArgs::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 36 · prototype

```
FStormSyncCoreExtractArgs::DECLARE_DELEGATE_RetVal_TwoParams(FStormSyncArchivePtr,FOnGetArchiveForExtract,const FStormSyncFileDependency &,const FString &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FStormSyncArchivePtr,FOnGetArchiveForExtract,const FStormSyncFileDependency &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-905839"></a>

## FStormSyncCoreExtractArgs::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 44 · prototype

```
FStormSyncCoreExtractArgs::DECLARE_DELEGATE_ThreeParams(FOnArchiveExtracted,const FStormSyncFileDependency &,const FString &,const FStormSyncArchivePtr &)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnArchiveExtracted,const FStormSyncFileDependency &,const FString &,const FStormSyncArchivePtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-905840"></a>

## FStormSyncCoreExtractArgs::DECLARE_DELEGATE_ThreeParams

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 53 · prototype

```
FStormSyncCoreExtractArgs::DECLARE_DELEGATE_ThreeParams(FOnFileExtract,const FStormSyncFileDependency &,FString,const FStormSyncBufferPtr &)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFileExtract,const FStormSyncFileDependency &,FString,const FStormSyncBufferPtr &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-905841"></a>

## FStormSyncCoreExtractArgs::FStormSyncCoreExtractArgs

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 71 · prototype

```
FStormSyncCoreExtractArgs::FStormSyncCoreExtractArgs()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905842"></a>

## FStormSyncCoreUtils::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 79 · prototype

```
FStormSyncCoreUtils::DECLARE_DELEGATE_OneParam(FOnFileAdded,const FStormSyncFileDependency &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFileAdded,const FStormSyncFileDependency &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-905843"></a>

## FStormSyncCoreUtils::GetDependenciesForPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 108 · prototype

```
bool FStormSyncCoreUtils::GetDependenciesForPackages(const TArray<FName> & InPackageNames,TArray<FName> & OutDependencies,FText & OutErrorText,const bool bInShouldValidatePackages=true)
```

[Разбор связанной реализации](symbols-0906.md#sym-905796)

Комментарий исходника

```
Gathers a list of PackageNames dependencies referenced by the supplied packages.

Internally uses the AssetRegistry to recursively determine dependencies and returns a flatten list of all
referenced assets (On disk references ONLY).

@param InPackageNames List of packages to look for dependencies
@param OutDependencies Sorted (alphabetically) list of all package dependencies
@param OutErrorText Localized Text if the operation failed
@param bInShouldValidatePackages Whether to disable strict verification on validity of package (eg. must exist locally)

@return Returns true if we were able to generate a list of dependencies and false if the operation failed.
Note that in case of failure, ErrorText is filled with further information.
```

<a id="sym-905844"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesForPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 124 · prototype

```
bool FStormSyncCoreUtils::GetAvaFileDependenciesForPackages(const TArray<FName> & InPackageNames,TArray<FStormSyncFileDependency> & OutFileDependencies,FText & OutErrorText,const bool bInShouldValidatePackages=true)
```

[Разбор связанной реализации](symbols-0906.md#sym-905798)

Комментарий исходника

```
Similar to GetDependenciesForPackages internally searching for any recursive dependencies.

Gathers a list of PackageNames dependencies referenced by the supplied packages,
creating a list of FStormSyncFileDependency with info such as asset path, file size, timestamp and file hash.

@param InPackageNames List of packages to look for dependencies
@param OutFileDependencies Sorted (alphabetically) list of all package dependencies
@param OutErrorText Localized Text if the operation failed
@param bInShouldValidatePackages Whether to disable strict verification on validity of package (eg. must exist locally)

@return Returns true if we were able to generate a list of dependencies and false if the operation failed.
Note that in case of failure, ErrorText is filled with further information.
```

<a id="sym-905845"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 134 · prototype

```
TArray<FStormSyncFileDependency> FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames(const TArray<FName> & InPackageNames,bool bInShouldIncludeInvalid=false)
```

[Разбор связанной реализации](symbols-0906.md#sym-905799)

Комментарий исходника

```
Creates a list of FStormSyncFileDependency (with info such as asset path, file size, timestamp and file hash)
from the supplied list of package names.

@param InPackageNames List of packages to look for dependencies

@return Returns a list of FStormSyncFileDependency
```

<a id="sym-905846"></a>

## FStormSyncCoreUtils::GetAvaFileDependenciesAsync

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 146 · prototype

```
TFuture<TArray<FStormSyncFileDependency>> FStormSyncCoreUtils::GetAvaFileDependenciesAsync(const TArray<FName> & InPackageNames,const bool bInShouldValidatePackages=true,EAsyncExecution InThreadType=EAsyncExecution::Thread)
```

[Разбор связанной реализации](symbols-0906.md#sym-905800)

Комментарий исходника

```
Async version of FStormSyncCoreUtils::GetAvaFileDependenciesFromPackageNames to return a list of
File Dependencies (with info about file size, asset path, timestamp file hash, etc.) from the provided
list of package names.

@param InPackageNames The list of package names to convert into FStormSyncFileDependency
@param bInShouldValidatePackages Whether to disable strict verification on validity of package (eg. must exist locally)
@param InThreadType Optional Thread Type to use for the async execution (Default EAsyncExecution::Thread)
@return A future containing the list of file dependencies.
```

<a id="sym-905847"></a>

## FStormSyncCoreUtils::CreateStormSyncFile

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 153 · prototype

```
FStormSyncFileDependency FStormSyncCoreUtils::CreateStormSyncFile(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905802)

Комментарий исходника

```
Creates a new FStormSyncFileDependency and initialize filesystem related information

Note: Considering renaming FStormSyncFileDependency to FStormSyncFileInfo (to distinguish with file references / dependencies idea)
```

<a id="sym-905848"></a>

## FStormSyncCoreUtils::CreatePakBufferWithDependencies

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 172 · prototype

```
bool FStormSyncCoreUtils::CreatePakBufferWithDependencies(const TArray<FName> & InPackageNames,FArchive & OutPakArchive,FText & OutErrorText,const FOnFileAdded & InOnFileAdded=FOnFileAdded ())
```

[Разбор связанной реализации](symbols-0906.md#sym-905803)

Комментарий исходника

```
Recursively get dependencies for provided list of Package Names and attempts to create an ava pak buffer using a
memory archive.

A list of FStormSyncFileDependency is also returned with `OutSuccessfullyPackedFiles` including info such as asset path,
file size, timestamp and file hash.

@param InPackageNames List of package name to include in the pak
@param OutPakBuffer Raw buffer of the created in memory archive
@param OutErrorText Localized Text if the operation failed
@param InOnFileAdded Delegate triggered with FStormSyncFileDependency for each added file

@see FStormSyncFileDependency

@return Returns true if we were able to generate the pak buffer false if the operation failed.
Note that in case of failure, ErrorText is filled with further information.
```

<a id="sym-905849"></a>

## FStormSyncCoreUtils::CreatePakBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 193 · prototype

```
bool FStormSyncCoreUtils::CreatePakBuffer(const TArray<FName> & InPackageNames,FArchive & OutPakArchive,FText & OutErrorText,const FOnFileAdded & InOnFileAdded=FOnFileAdded ())
```

[Разбор связанной реализации](symbols-0906.md#sym-905804)

Комментарий исходника

```
Attempts to create an ava pak buffer using a memory archive from the provided list of Package Names.

A list of FStormSyncFileDependency is also returned with `OutSuccessfullyPackedFiles` including info such as asset path,
file size, timestamp and file hash.

It differs from CreatePakBufferWithDependencies by not looking for inner dependencies. If you need to recursively search for dependencies,
use CreatePakBufferWithDependencies instead.

@param InPackageNames List of package name to include in the pak
@param OutPakArchive Destination archive
@param OutErrorText Localized Text if the operation failed
@param InOnFileAdded Delegate triggered with FStormSyncFileDependency for each added file

@see FStormSyncFileDependency

@return Returns true if we were able to generate the pak buffer false if the operation failed.
Note that in case of failure, ErrorText is filled with further information.
```

<a id="sym-905850"></a>

## FStormSyncCoreUtils::ExtractPakBuffer

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 207 · prototype

```
bool FStormSyncCoreUtils::ExtractPakBuffer(FArchive & InPakArchive,const FStormSyncCoreExtractArgs & InExtractArgs,TArray<FText> & OutErrors)
```

[Разбор связанной реализации](symbols-0906.md#sym-905806)

Комментарий исходника

```
Main entry point for unpacking. Extracts an ava pak into the current Unreal project (Game content or Plugins content folder)

Will extract package names from pak buffer, and create any .uasset files that does not exist yet on local project.

@param InPakArchive Raw ava pak archive to extract into project
@param InExtractArgs The arguments used to trigger delegates during extraction process
@param OutErrors List of localized Text if the operation failed

@return Returns true if we were able to fully import the package and false if the operation failed (even for partial imports).
Note that in case of failure, Errors array of localized text is filled with further information.
```

<a id="sym-905851"></a>

## FStormSyncCoreUtils::GetHumanReadableByteSize

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 216 · prototype

```
FString FStormSyncCoreUtils::GetHumanReadableByteSize(uint64 InSize)
```

[Разбор связанной реализации](symbols-0906.md#sym-905807)

Комментарий исходника

```
Converts the provided bytes size into a human readable string.

@param InSize Number of bytes to convert

@return A string representing the provided size with B, KB, MB of GB suffix.
```

<a id="sym-905852"></a>

## FStormSyncCoreUtils::GetSyncFileModifiers

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 237 · prototype

```
TArray<FStormSyncFileModifierInfo> FStormSyncCoreUtils::GetSyncFileModifiers(const TArray<FName> & InPackageNames,const TArray<FStormSyncFileDependency> & InRemoteDependencies)
```

[Разбор связанной реализации](symbols-0906.md#sym-905808)

Комментарий исходника

```
Figures out the files that needs to be synced based on local and remote list of dependencies.

Returns a list of FStormSyncFileModifierInfo based on the provided list of file dependencies (most likely
coming from remote and part of sync request / response message transaction) from which we extract package
names and gather the local state via GetAvaFileDependenciesFromPackageNames().

A list of FStormSyncFileModifierInfo is then based on those two list of file dependencies:

- If missing locally, a FStormSyncFileModifierInfo is added with Addition operation
- If present but with mismatched FileSize, a FStormSyncFileModifierInfo is added with Overwrite operation
- If present but with mismatched FileHash, a FStormSyncFileModifierInfo is added with Overwrite operation
- If present but with exact same FileSize and FileHash, no FStormSyncFileModifierInfo is added

@param InPackageNames List of top level package names (from which we gather references) to base the diffing on
@param InRemoteDependencies List of FStormSyncFileDependency to base our diffing against

@return List of FStormSyncFileModifierInfo indicating files that are either missing or dirty
```

<a id="sym-905853"></a>

## FStormSyncCoreUtils::RecursiveGetDependencies

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 247 · prototype

```
void FStormSyncCoreUtils::RecursiveGetDependencies(const FName & InPackageName,TArray<FName> & OutAllDependencies)
```

[Разбор связанной реализации](symbols-0906.md#sym-905812)

Комментарий исходника

```
Gets the dependencies of the specified package recursively.

Note: Closely follow RecursiveGetDependencies implementation of AssetTools, except we don't deal with External Actors here.

Uses AssetRegistry to gather up all dependency for a given package name.
```

<a id="sym-905854"></a>

## FStormSyncCoreUtils::IsValidDependency

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 250 · prototype

```
bool FStormSyncCoreUtils::IsValidDependency(const FString & InDependencyName)
```

[Разбор связанной реализации](symbols-0906.md#sym-905813)

Комментарий исходника

```
Filters out any dependency we don't want to consider for a pak
```

<a id="sym-905855"></a>

## FStormSyncCoreUtils::ValidateAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncCoreUtils.h, строка 253 · prototype

```
bool FStormSyncCoreUtils::ValidateAssets(const TArray<FName> & InAssetsFilename,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0906.md#sym-905814)

Комментарий исходника

```
Validates all assets for existence on disk
```

<a id="sym-905856"></a>

## FStormSyncImportFileInfo::FStormSyncImportFileInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncImportTypes.h, строка 35 · prototype

```
FStormSyncImportFileInfo::FStormSyncImportFileInfo()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905857"></a>

## FStormSyncImportFileInfo::FStormSyncImportFileInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncImportTypes.h, строка 37 · function

```
FStormSyncImportFileInfo::FStormSyncImportFileInfo(const FStormSyncFileDependency & InFileDependency,const FString & InDestFilepath)
```

AST · строки 37–41

```
38 Инициализирует — : FileDependency(InFileDependency) , DestFilepath(InDestFilepath)
40 Пустое тело функции.
```

<a id="sym-905858"></a>

## FStormSyncFileDependency::FStormSyncFileDependency

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 20 · prototype

```
FStormSyncFileDependency::FStormSyncFileDependency()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905859"></a>

## FStormSyncFileDependency::FStormSyncFileDependency

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 23 · function

```
FStormSyncFileDependency::FStormSyncFileDependency(const FName & InPackageName)
```

AST · строки 23–26

```
24 Инициализирует — : PackageName(InPackageName)
25 Пустое тело функции.
```

<a id="sym-905860"></a>

## FStormSyncFileDependency::FStormSyncFileDependency

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 29 · function

```
FStormSyncFileDependency::FStormSyncFileDependency(const FName & InPackageName,const int32 InFileSize,const int64 InTimestamp,const FString & InFileHash)
```

AST · строки 29–35

```
30 Инициализирует — : PackageName(InPackageName) , FileSize(InFileSize) , Timestamp(InTimestamp) , FileHash(InFileHash)
34 Пустое тело функции.
```

<a id="sym-905861"></a>

## FStormSyncFileDependency::GetDestFilepath

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 67 · prototype

```
FString FStormSyncFileDependency::GetDestFilepath(const FName & InPackageName,FText & OutFailureReason)
```

[Разбор связанной реализации](symbols-0906.md#sym-905815)

Комментарий исходника

```
Return the fully qualified path for destination filename based on provided Package Name.
The path on disk where this asset should be extracted to. If a package is coming from a
plugin, it'll return the correct content destination folder for the plugin if it is
installed in current project.

It also handles arbitrary mount points and returns the absolute filename based on registered mount points.

@param InPackageName Package name to base
@param OutFailureReason Localized text filled with more information if operation failed.

@return Destination filepath or empty string if we were not able to determine destination output
(eg, Plugin package while plugin not installed or enabled in current project)
```

<a id="sym-905862"></a>

## FStormSyncFileDependency::IsValid

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 70 · prototype

```
bool FStormSyncFileDependency::IsValid() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905816)

Комментарий исходника

```
Returns whether file info was properly initialized
```

<a id="sym-905863"></a>

## FStormSyncFileDependency::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 72 · prototype

```
FString FStormSyncFileDependency::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905817)

<a id="sym-905864"></a>

## FStormSyncPackageDescriptor::FStormSyncPackageDescriptor

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 88 · function

```
FStormSyncPackageDescriptor::FStormSyncPackageDescriptor()
```

AST · строки 88–91

```
89 Инициализирует — : Author(FPlatformProcess::UserName())
90 Пустое тело функции.
```

<a id="sym-905865"></a>

## FStormSyncPackageDescriptor::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 118 · prototype

```
FString FStormSyncPackageDescriptor::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905818)

<a id="sym-905866"></a>

## FStormSyncFileModifierInfo::FStormSyncFileModifierInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 161 · prototype

```
FStormSyncFileModifierInfo::FStormSyncFileModifierInfo()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905867"></a>

## FStormSyncFileModifierInfo::FStormSyncFileModifierInfo

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 163 · function

```
FStormSyncFileModifierInfo::FStormSyncFileModifierInfo(const EStormSyncModifierOperation InModifierOperation,const FStormSyncFileDependency & InFileDependency)
```

AST · строки 163–167

```
164 Инициализирует — : ModifierOperation(InModifierOperation) , FileDependency(InFileDependency)
166 Пустое тело функции.
```

<a id="sym-905868"></a>

## FStormSyncFileModifierInfo::ToString

Plugins/VirtualProduction/StormSync/Source/StormSyncCore/Public/StormSyncPackageDescriptor.h, строка 169 · prototype

```
FString FStormSyncFileModifierInfo::ToString() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905819)

<a id="sym-905869"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogStormSyncDrives)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-905870"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStormSyncDrives,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-905871"></a>

## FStormSyncDrivesModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 23 · function

```
void FStormSyncDrivesModule::StartupModule()
```

AST · строки 23–39

```
25 Ветка препроцессора — #if WITH_EDITOR
27   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
28   Объявляет — FMessageLogInitializationOptions InitOptions;
29   Записывает в InitOptions.bShowPages значение true
30   Вызывает MessageLogModule.RegisterLogListing(LogName, LOCTEXT("StormSyncLogLabel", "Storm Sync Drives"), InitOptions)
31   Записывает в LogListing значение MessageLogModule.GetLogListing(LogName)
34 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FStormSyncDrivesModule::OnPostEngineInit)
36 Ветка препроцессора — #if WITH_EDITOR
37   Вызывает GetMutableDefault<UStormSyncDrivesSettings>()->OnSettingChanged().AddRaw(this, &FStormSyncDrivesModule::OnSettingsChanged)
```

<a id="sym-905872"></a>

## FStormSyncDrivesModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 41 · function

```
void FStormSyncDrivesModule::ShutdownModule()
```

AST · строки 41–64

```
43 Ветка препроцессора — #if WITH_EDITOR
44   Если (FModuleManager::Get().IsModuleLoaded("MessageLog"))
47     Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::GetModuleChecked<FMessageLogModule>("MessageLog");
48     Вызывает MessageLogModule.UnregisterLogListing(LogName)
52 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
54 Вызывает UnregisterMountedDrives()
56 Ветка препроцессора — #if WITH_EDITOR
57   Если (UObjectInitialized())
59     Вызывает GetMutableDefault<UStormSyncDrivesSettings>()->OnSettingChanged().RemoveAll(this)
63 Вызывает check(CachedMountPoints.IsEmpty())
```

<a id="sym-905873"></a>

## FStormSyncDrivesModule::RegisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 66 · function

```
bool FStormSyncDrivesModule::RegisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode)
```

AST · строки 66–106

```
68 Вызывает UE_LOGF(LogStormSyncDrives, Display, "FStormSyncDrivesModule::RegisterMountPoint ... MountPoint: %ls, Path: %ls", *InMountPoint.MountPoint, *InMountPoint.MountDirectory.Path)
71 Объявляет — FText ValidationError;
72 Если (!FStormSyncDrivesUtils::ValidateMountPoint(InMountPoint, ValidationError, OutErrorCode))
74   Записывает в ErrorText значение FText::Format( LOCTEXT("ValidationError_MountPoint", "Validation failed for MountPoint (MountPoint: {0}, MountDirectory: {1}) - {2}"), FText::FromString(InMountPoint.MountPoint), FText::FromString(InMountPoint.MountDirectory.Path), ValidationError )
80   Вызывает AddMessageError(ErrorText)
81   Возвращает false
88 Объявляет — const FString MountPoint = InMountPoint.MountPoint + TEXT("/");
91 Если (FPackageName::MountPointExists(MountPoint))
93   Записывает в ErrorText значение FText::Format( LOCTEXT("ValidationError_MountPointExists", "Mount Point {0} already exists"), FText::FromString(MountPoint) )
97   Вызывает AddMessageError(ErrorText)
98   Возвращает false
101 Вызывает UE_LOGF(LogStormSyncDrives, Display, "FStormSyncDrivesModule::RegisterMountPoint ... Try register %ls to %ls", *MountPoint, *InMountPoint.MountDirectory.Path)
102 Вызывает FPackageName::RegisterMountPoint(MountPoint, InMountPoint.MountDirectory.Path)
104 Записывает в CachedMountPoints.FindOrAdd(InMountPoint.MountPoint) значение InMountPoint
105 Возвращает true
```

<a id="sym-905874"></a>

## FStormSyncDrivesModule::UnregisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 108 · function

```
bool FStormSyncDrivesModule::UnregisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText)
```

AST · строки 108–129

```
110 Объявляет — const FString ContentPath = InMountPoint.MountDirectory.Path;
113 Объявляет — const bool bHasLeadingSlash = InMountPoint.MountPoint.EndsWith(TEXT("/"));
114 Объявляет — const FString RootPath = bHasLeadingSlash ? InMountPoint.MountPoint : InMountPoint.MountPoint + TEXT("/");
116 Если (!FPackageName::MountPointExists(RootPath))
118   Записывает в ErrorText значение FText::Format( LOCTEXT("ValidationError_MountPointUnexisting", "Mount Point {0} does not exist"), FText::FromString(RootPath) )
122   Возвращает false
125 Вызывает FPackageName::UnRegisterMountPoint(RootPath, ContentPath)
127 Вызывает CachedMountPoints.Remove(InMountPoint.MountPoint)
128 Возвращает true
```

<a id="sym-905875"></a>

## FStormSyncDrivesModule::GetCommandLineConfigs

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 131 · function

```
TArray<FStormSyncMountPointConfig> FStormSyncDrivesModule::GetCommandLineConfigs() const
```

AST · строки 131–163

```
133 Объявляет — TArray<FStormSyncMountPointConfig> Configs;
134 Объявляет — FString AdditionalMountPointsString;
135 Если (FParse::Value(FCommandLine::Get(), TEXT("-STORMSYNCMOUNTPOINTS"), AdditionalMountPointsString))
138   Объявляет — TArray<FString> AdditionalMountPoints;
139   Вызывает AdditionalMountPointsString.ParseIntoArray(AdditionalMountPoints, TEXT(","), true)
140   Перебор — for (const FString& AdditionalMountPoint : AdditionalMountPoints)
143     Объявляет — FString AssetPath, Filepath;
144     Если (AdditionalMountPoint.Split(TEXT("="), &AssetPath, &Filepath))
146       Если (!AssetPath.IsEmpty() && !Filepath.IsEmpty())
148         Если (FPaths::IsRelative(Filepath))
150           Записывает в Filepath значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir(), Filepath)
153         Объявляет — FStormSyncMountPointConfig Config;
154         Записывает в Config.MountPoint значение AssetPath
155         Записывает в Config.MountDirectory.Path значение Filepath
156         Вызывает Configs.Add(MoveTemp(Config))
162 Возвращает Configs
```

<a id="sym-905876"></a>

## FStormSyncDrivesModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 165 · function

```
void FStormSyncDrivesModule::OnPostEngineInit()
```

AST · строки 165–172

```
167 Вызывает UE_LOGF(LogStormSyncDrives, Display, "FStormSyncDrivesModule::OnPostEngineInit ...")
168 Вызывает UE_LOGF(LogStormSyncDrives, Display, "\t Mounting Drives based on config")
170 Вызывает ResetMountedDrivesFromSettings(GetDefault<UStormSyncDrivesSettings>())
```

<a id="sym-905877"></a>

## UE::StormSyncDrives::Private::RemoveDuplicatesAndConvertToAbsPaths

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 176 · function

```
TArray<FStormSyncMountPointConfig> UE::StormSyncDrives::Private::RemoveDuplicatesAndConvertToAbsPaths(const TArray<FStormSyncMountPointConfig> & InMountPoints)
```

AST · строки 176–202

```
178 Объявляет — TArray<FString> RootPaths;
179 Объявляет — TArray<FString> MountDirectories;
181 Объявляет — TArray<FStormSyncMountPointConfig> OutConfig;
182 Перебор — for (FStormSyncMountPointConfig Entry : InMountPoints)
185   Если (RootPaths.Contains(Entry.MountPoint) || MountDirectories.Contains(Entry.MountDirectory.Path))
187     Переходит к следующей итерации — continue;
190   Если (FPaths::IsRelative(Entry.MountDirectory.Path))
192     Записывает в Entry.MountDirectory.Path значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir(), Entry.MountDirectory.Path)
195   Вызывает RootPaths.AddUnique(Entry.MountPoint)
196   Вызывает MountDirectories.AddUnique(Entry.MountDirectory.Path)
198   Вызывает OutConfig.Emplace(MoveTemp(Entry))
201 Возвращает OutConfig
```

<a id="sym-905878"></a>

## UE::StormSyncDrives::Private::ConformSettingsToUserPreference

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 204 · function

```
void UE::StormSyncDrives::Private::ConformSettingsToUserPreference(UStormSyncDrivesSettings * InSettings)
```

AST · строки 204–230

```
206 Объявляет — bool bNeedsSave = false;
207 Перебор — for (FStormSyncMountPointConfig& Entry : InSettings->MountPoints)
209   Если (Entry.bResolveAsRelativePath && !FPaths::IsRelative(Entry.MountDirectory.Path))
211     Вызывает FPaths::MakePathRelativeTo(Entry.MountDirectory.Path, *FPaths::ProjectContentDir())
212     Записывает в bNeedsSave значение true
214   Иначе
214     Если (!Entry.bResolveAsRelativePath && FPaths::IsRelative(Entry.MountDirectory.Path))
216       Записывает в Entry.MountDirectory.Path значение FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir(), Entry.MountDirectory.Path)
217       Записывает в bNeedsSave значение true
220   Если (Entry.MountPoint.EndsWith(TEXT("/")))
222     Записывает в Entry.MountPoint значение Entry.MountPoint.LeftChop(1)
226 Если (bNeedsSave)
228   Вызывает InSettings->SaveConfig()
```

<a id="sym-905879"></a>

## FStormSyncDrivesModule::OnSettingsChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 235 · function

```
void FStormSyncDrivesModule::OnSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 235–249

```
237 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
238 Объявляет — const FName MemberPropertyName = (InPropertyChangedEvent.MemberProperty != nullptr) ? InPropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
239 Объявляет — const FName MountPointsPropertyName = GET_MEMBER_NAME_CHECKED(UStormSyncDrivesSettings, MountPoints);
242 Если (PropertyName == MountPointsPropertyName || MemberPropertyName == MountPointsPropertyName)
244   Объявляет — UStormSyncDrivesSettings* Settings = CastChecked<UStormSyncDrivesSettings>(InSettings);
246   Вызывает UE::StormSyncDrives::Private::ConformSettingsToUserPreference(Settings)
247   Вызывает ResetMountedDrivesFromSettings(Settings)
```

<a id="sym-905880"></a>

## FStormSyncDrivesModule::IsMountPointInCache

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 251 · function

```
bool FStormSyncDrivesModule::IsMountPointInCache(const FStormSyncMountPointConfig & InMountPoint) const
```

AST · строки 251–255

```
253 Возвращает CachedMountPoints.Contains(InMountPoint.MountPoint) && CachedMountPoints.FindChecked(InMountPoint.MountPoint).MountDirectory.Path == InMountPoint.MountDirectory.Path
```

<a id="sym-905881"></a>

## FStormSyncDrivesModule::MountDriveHelper

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 257 · function

```
bool FStormSyncDrivesModule::MountDriveHelper(const FStormSyncMountPointConfig & InMountPoint)
```

AST · строки 257–277

```
259 Если (CachedMountPoints.Contains(InMountPoint.MountPoint))
261   Объявляет — FText ErrorText;
262   Если (!UnregisterMountPoint(InMountPoint, ErrorText))
264     Вызывает UE_LOGF(LogStormSyncDrives, Error, "FStormSyncDrivesModule::UnregisterMountPoint failed with Error: %ls", *ErrorText.ToString())
265     Возвращает false
269 Объявляет — FText ErrorText;
270 Если (!RegisterMountPoint(InMountPoint, ErrorText))
272   Вызывает UE_LOGF(LogStormSyncDrives, Error, "FStormSyncDrivesModule::RegisterMountPoint failed with Error: %ls", *ErrorText.ToString())
273   Возвращает false
276 Возвращает true
```

<a id="sym-905882"></a>

## FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 279 · function

```
bool FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs(const TArray<FStormSyncMountPointConfig> & Configs)
```

AST · строки 279–306

```
281 Объявляет — TArray<FStormSyncMountPointConfig> UnregisterList;
284 Перебор — for (const TPair<FString, FStormSyncMountPointConfig>& Cache : CachedMountPoints)
286   Объявляет — bool bInSettings = Algo::AnyOf(Configs, [&Key = Cache.Key](const FStormSyncMountPointConfig& InMount){ return InMount.MountPoint == Key; });
287   Если (!bInSettings)
289     Вызывает UnregisterList.Add(Cache.Value)
294 Объявляет — bool bSuccess = true;
295 Перебор — for (const FStormSyncMountPointConfig& Config : UnregisterList)
297   Объявляет — FText ErrorText;
298   Если (!UnregisterMountPoint(Config, ErrorText))
300     Вызывает UE_LOGF(LogStormSyncDrives, Error, "FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs failed with Error: %ls", *ErrorText.ToString())
301     Записывает в bSuccess значение false
305 Возвращает bSuccess
```

<a id="sym-905883"></a>

## FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs::__anonf4e3bd220102

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 286 · function

```
FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs::__anonf4e3bd220102(const FStormSyncMountPointConfig& InMount)
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [&Key = Cache.Key]
286 Возвращает InMount.MountPoint == Key
```

<a id="sym-905884"></a>

## FStormSyncDrivesModule::ResetMountedDrivesFromSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 308 · function

```
void FStormSyncDrivesModule::ResetMountedDrivesFromSettings(const UStormSyncDrivesSettings * InSettings)
```

AST · строки 308–343

```
310 Вызывает UE_LOGF(LogStormSyncDrives, Display, "FStormSyncDrivesModule::ResetMountedDrives ...")
311 Вызывает check(InSettings)
314 Объявляет — TArray<FStormSyncMountPointConfig> Configs = GetCommandLineConfigs();
315 Обновляет Configs операцией += с InSettings->MountPoints
317 Объявляет — TArray<FStormSyncMountPointConfig> Filtered = UE::StormSyncDrives::Private::RemoveDuplicatesAndConvertToAbsPaths(Configs);
318 Вызывает UE_CLOGF(Filtered.Num() != Configs.Num(), LogStormSyncDrives, Warning, "FStormSyncDrivesModule::ResetMountedDrives settings object contains duplicate values.")
320 Ветка препроцессора — #if WITH_EDITOR
321   Вызывает LogListing->ClearMessages()
325 Объявляет — bool bSuccess = true;
326 Перебор — for (const FStormSyncMountPointConfig& MountPoint : Filtered)
328   Если (!IsMountPointInCache(MountPoint))
330     Обновляет bSuccess операцией &= с MountDriveHelper(MountPoint)
335 Обновляет bSuccess операцией &= с RemoveFromCacheIfNotInConfigs(Filtered)
337 Ветка препроцессора — #if WITH_EDITOR
338   Если (!bSuccess)
340     Вызывает LogListing->NotifyIfAnyMessages(LOCTEXT("Validation_Error", "Storm Sync: Error validating Mount Points settings"), EMessageSeverity::Error, true)
```

<a id="sym-905885"></a>

## FStormSyncDrivesModule::UnregisterMountedDrives

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 345 · function

```
void FStormSyncDrivesModule::UnregisterMountedDrives()
```

AST · строки 345–356

```
347 Вызывает UE_LOGF(LogStormSyncDrives, Display, "FStormSyncDrivesModule::UnregisterMountedDrives ...")
348 Перебор — for (const TPair<FString, FStormSyncMountPointConfig>& Cache : CachedMountPoints)
350   Объявляет — FText ErrorText;
351   Если (!UnregisterMountPoint(Cache.Value, ErrorText))
353     Вызывает UE_LOGF(LogStormSyncDrives, Error, "FStormSyncDrivesModule::UnregisterMountedDrives failed with Error: %ls", *ErrorText.ToString())
```

<a id="sym-905886"></a>

## FStormSyncDrivesModule::AddMessageError

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.cpp, строка 358 · function

```
void FStormSyncDrivesModule::AddMessageError(const FText & Text)
```

AST · строки 358–364

```
360 Ветка препроцессора — #if WITH_EDITOR
361   Объявляет — FMessageLog MessageLog(LogName);
362   Вызывает MessageLog.Error(Text)
```

<a id="sym-905887"></a>

## FStormSyncDrivesModule::StartupModule

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 22 · prototype

```
void FStormSyncDrivesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905871)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-905888"></a>

## FStormSyncDrivesModule::ShutdownModule

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 23 · prototype

```
void FStormSyncDrivesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0906.md#sym-905872)

<a id="sym-905889"></a>

## FStormSyncDrivesModule::RegisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 27 · prototype

```
bool FStormSyncDrivesModule::RegisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905873)

Комментарий исходника

```
~ Begin IStormSyncDrivesModule interface
```

<a id="sym-905890"></a>

## FStormSyncDrivesModule::UnregisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 28 · prototype

```
bool FStormSyncDrivesModule::UnregisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText)
```

[Разбор связанной реализации](symbols-0906.md#sym-905874)

<a id="sym-905891"></a>

## FStormSyncDrivesModule::OnPostEngineInit

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 47 · prototype

```
void FStormSyncDrivesModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0906.md#sym-905876)

Комментарий исходника

```
Core OnPostEngineInit delegate used to mount any stored config in developer settings
```

<a id="sym-905892"></a>

## FStormSyncDrivesModule::GetCommandLineConfigs

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 50 · prototype

```
TArray<FStormSyncMountPointConfig> FStormSyncDrivesModule::GetCommandLineConfigs() const
```

[Разбор связанной реализации](symbols-0906.md#sym-905875)

Комментарий исходника

```
Return the storm sync mount point config that was set on the command line.
```

<a id="sym-905893"></a>

## FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 53 · prototype

```
bool FStormSyncDrivesModule::RemoveFromCacheIfNotInConfigs(const TArray<FStormSyncMountPointConfig> & Configs)
```

[Разбор связанной реализации](symbols-0906.md#sym-905882)

Комментарий исходника

```
If the cache configs are not in the given list then unregister and remove them from the cache.
```

<a id="sym-905894"></a>

## FStormSyncDrivesModule::OnSettingsChanged

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 60 · prototype

```
void FStormSyncDrivesModule::OnSettingsChanged(UObject * InSettings,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0906.md#sym-905879)

Комментарий исходника

```
Developer settings changed handler. Called anytime settings changed.

Used to validate user config and if successful, mount the set of Mount Points to Mount Directories.
```

<a id="sym-905895"></a>

## FStormSyncDrivesModule::IsMountPointInCache

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 66 · prototype

```
bool FStormSyncDrivesModule::IsMountPointInCache(const FStormSyncMountPointConfig & InMountPoint) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905880)

Комментарий исходника

```
Checks to see if the given mount point is currently in the cache.  If yes, then that implies that
that we have already mapped the mount point and we do not need to re-process.
```

<a id="sym-905896"></a>

## FStormSyncDrivesModule::MountDriveHelper

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 71 · prototype

```
bool FStormSyncDrivesModule::MountDriveHelper(const FStormSyncMountPointConfig & InMountPoint)
```

[Разбор связанной реализации](symbols-0906.md#sym-905881)

Комментарий исходника

```
Helper function that unregisters an existing mount point and remaps it.
```

<a id="sym-905897"></a>

## FStormSyncDrivesModule::ResetMountedDrivesFromSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 79 · prototype

```
void FStormSyncDrivesModule::ResetMountedDrivesFromSettings(const UStormSyncDrivesSettings * InSettings)
```

[Разбор связанной реализации](symbols-0906.md#sym-905884)

Комментарий исходника

```
Unregisters previously mounted drives, cache (update internal list of MountedDrives shared pointers),
and register / mount the new config.

Happens once on engine init, and anytime the user settings changed.
```

<a id="sym-905898"></a>

## FStormSyncDrivesModule::UnregisterMountedDrives

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 81 · prototype

```
void FStormSyncDrivesModule::UnregisterMountedDrives()
```

[Разбор связанной реализации](symbols-0906.md#sym-905885)

<a id="sym-905899"></a>

## FStormSyncDrivesModule::AddMessageError

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesModule.h, строка 84 · prototype

```
void FStormSyncDrivesModule::AddMessageError(const FText & Text)
```

[Разбор связанной реализации](symbols-0906.md#sym-905886)

Комментарий исходника

```
Static helper to log an error to the message log. Used during validation process.
```

<a id="sym-905900"></a>

## UStormSyncDrivesSettings::UStormSyncDrivesSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesSettings.cpp, строка 5 · function

```
UStormSyncDrivesSettings::UStormSyncDrivesSettings()
```

AST · строки 5–8

```
7 Записывает в CategoryName значение TEXT("Storm Sync")
```

<a id="sym-905901"></a>

## FStormSyncDrivesUtils::ValidateMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 12 · function

```
bool FStormSyncDrivesUtils::ValidateMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode)
```

AST · строки 12–25

```
14 Если (!ValidateRootPath(InMountPoint.MountPoint, ErrorText, OutErrorCode))
16   Возвращает false
19 Если (!ValidateDirectory(InMountPoint.MountDirectory, ErrorText, OutErrorCode))
21   Возвращает false
24 Возвращает true
```

<a id="sym-905902"></a>

## FStormSyncDrivesUtils::ValidateRootPath

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 27 · function

```
bool FStormSyncDrivesUtils::ValidateRootPath(const FString & InRootPath,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode)
```

AST с фрагментами · строки 27–79

```
29 Объявляет — EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None;
30 Операция — ON_SCOPE_EXIT { if (OutErrorCode) { *OutErrorCode = ErrorCode; }
39 Если (InRootPath.IsEmpty())
41   Записывает в ErrorText значение LOCTEXT("ValidationError_Empty_RootPath", "Root Path is empty")
42   Записывает в ErrorCode значение EStormSyncDriveErrorCode::EmptyRootPath
43   Возвращает false
47 Если (InRootPath == TEXT("/"))
49   Записывает в ErrorText значение LOCTEXT("ValidationError_SingleSlash", "Cannot mount a directory on the \"/\" Root Path")
50   Записывает в ErrorCode значение EStormSyncDriveErrorCode::TopLevelRootDisallowed
51   Возвращает false
55 Объявляет — FPackageName::EErrorCode Reason;
56 Если (!IsValidTextForLongPackageName(InRootPath, &Reason))
58   Записывает в ErrorText значение FPackageName::FormatErrorAsText(InRootPath, Reason)
59   Записывает в ErrorCode значение EStormSyncDriveErrorCode::InvalidPackageNameFormat
60   Возвращает false
68 Если (!InRootPath.StartsWith(TEXT("/Game")) && !IsValidRootPathLevel(InRootPath))
70   Записывает в ErrorText значение FText::Format( LOCTEXT("ValidationError_RootPath_Level", "\"{0}\" is not a valid root path. It must be one level only (eg. /Example) when not within /Game."), FText::FromString(InRootPath) )
74   Записывает в ErrorCode значение EStormSyncDriveErrorCode::InvalidPathLevel
75   Возвращает false
78 Возвращает true
```

<a id="sym-905903"></a>

## FStormSyncDrivesUtils::ValidateDirectory

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 81 · function

```
bool FStormSyncDrivesUtils::ValidateDirectory(const FDirectoryPath & InDirectory,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode)
```

AST с фрагментами · строки 81–107

```
83 Объявляет — EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None;
84 Операция — ON_SCOPE_EXIT { if (OutErrorCode) { *OutErrorCode = ErrorCode; }
92 Если (InDirectory.Path.IsEmpty())
94   Записывает в ErrorText значение LOCTEXT("ValidationError_Empty_Directory", "Directory Path is empty")
95   Записывает в ErrorCode значение EStormSyncDriveErrorCode::EmptyDirectoryPath
96   Возвращает false
99 Если (!IFileManager::Get().DirectoryExists(*InDirectory.Path))
101   Записывает в ErrorText значение FText::Format(LOCTEXT("ValidationError_Invalid_Directory", "Directory '{0}' does not exist."), FText::FromString(InDirectory.Path))
102   Записывает в ErrorCode значение EStormSyncDriveErrorCode::DirectoryNotFound
103   Возвращает false
106 Возвращает true
```

<a id="sym-905904"></a>

## FStormSyncDrivesUtils::ValidateNonDuplicates

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 109 · function

```
bool FStormSyncDrivesUtils::ValidateNonDuplicates(const TArray<FStormSyncMountPointConfig> InMountPoints,TArray<FText> & ValidationErrors)
```

AST · строки 109–156

```
111 Объявляет — bool bResult = true;
113 Объявляет — TArray<FString> RootPaths;
114 Объявляет — TArray<FString> MountDirectories;
116 Объявляет — int32 Index = 0;
117 Перебор — for (const FStormSyncMountPointConfig& Entry : InMountPoints)
119   Объявляет — const FText FormatText = LOCTEXT("ValidationError_Duplicate", "MountPoint at index {0} contains a duplicate entry (MountPoint: {1}, MountDirectory: {2}) - {3}");
122   Если (RootPaths.Contains(Entry.MountPoint))
124     Записывает в bResult значение false
125     Объявляет — const FText ErrorText = LOCTEXT("ValidationError_RootPaths_Duplicate", "Mount Point values must be unique.");
126     Вызывает ValidationErrors.Add(FText::Format( FormatText, FText::AsNumber(Index), FText::FromString(Entry.MountPoint), FText::FromString(Entry.MountDirectory.Path), ErrorText ))
136   Если (MountDirectories.Contains(Entry.MountDirectory.Path))
138     Записывает в bResult значение false
139     Объявляет — const FText ErrorText = LOCTEXT("ValidationError_Directory_Duplicate", "Mount Directory values must be unique.");
140     Вызывает ValidationErrors.Add(FText::Format( FormatText, FText::AsNumber(Index), FText::FromString(Entry.MountPoint), FText::FromString(Entry.MountDirectory.Path), ErrorText ))
149   Вызывает RootPaths.AddUnique(Entry.MountPoint)
150   Вызывает MountDirectories.AddUnique(Entry.MountDirectory.Path)
152   Операция — Index++
155 Возвращает bResult
```

<a id="sym-905905"></a>

## FStormSyncDrivesUtils::IsValidRootPathLevel

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 158 · function

```
bool FStormSyncDrivesUtils::IsValidRootPathLevel(const FString & InRootPath)
```

AST · строки 158–169

```
160 Объявляет — FString RootPath = InRootPath;
161 Вызывает RootPath.RemoveFromStart(TEXT("/"))
162 Вызывает RootPath.RemoveFromEnd(TEXT("/"))
164 Объявляет — TArray<FString> Splits;
165 Вызывает RootPath.ParseIntoArray(Splits, TEXT("/"))
168 Возвращает Splits.Num() == 1
```

<a id="sym-905906"></a>

## FStormSyncDrivesUtils::IsValidTextForLongPackageName

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/StormSyncDrivesUtils.cpp, строка 171 · function

```
bool FStormSyncDrivesUtils::IsValidTextForLongPackageName(FStringView InLongPackageName,FPackageName::EErrorCode * OutReason)
```

AST · строки 171–200

```
177 Если (InLongPackageName[0] != '/')
179   Если (OutReason)
179     Записывает в *OutReason значение FPackageName::EErrorCode::LongPackageNames_PathWithNoStartingSlash
180   Возвращает false
183 Если (InLongPackageName[InLongPackageName.Len() - 1] == '/')
185   Если (OutReason)
185     Записывает в *OutReason значение FPackageName::EErrorCode::LongPackageNames_PathWithTrailingSlash
186   Возвращает false
188 Если (InLongPackageName.Contains(TEXT("//")))
190   Если (OutReason)
190     Записывает в *OutReason значение FPackageName::EErrorCode::LongPackageNames_PathWithDoubleSlash
191   Возвращает false
194 Если (FPackageName::DoesPackageNameContainInvalidCharacters(InLongPackageName, OutReason))
196   Возвращает false
198 Если (OutReason)
198   Записывает в *OutReason значение FPackageName::EErrorCode::PackageNameUnknown
199 Возвращает true
```

<a id="sym-905907"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 17 · function

```
END_DEFINE_SPEC(FStormSyncDrivesModuleSpec)
```

Границы Ctags · строки 17–155

```
21 Записывает в TestMountPoint значение TEXT("/Foo")
22 Записывает в TestContentPath значение FPaths::ProjectSavedDir() / TEXT("StormSyncTests")
23 Записывает в InvalidDirectoryPath значение FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory")
25 Вызывает Describe(TEXT("IStormSyncDrivesModule"), [this]() { BeforeEach([this]() { if (!IFileManager::Get().DirectoryExists(*TestContentPath)) { if (!IFileManager::Get().MakeDirectory(*TestContentPath)) { AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestContentPath)); } } }); Describe(TEXT("IStormSyncDrivesModule::RegisterMountPoint()"), [this]() { It(TEXT("should fail on invalid input - empty mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); // Two times, once for message log, once for error log const FString ExpectedErrorText = TEXT("Root Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyRootPath); }); It(TEXT("should fail on invalid input - empty directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TEXT(""); const FString ExpectedErrorText = TEXT("Directory Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyDirectoryPath); }); It(TEXT("should fail on invalid input - invalid directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = InvalidDirectoryPath; const FString ExpectedErrorText = FString::Printf(TEXT("Directory '%s' does not exist."), *InvalidDirectoryPath); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::DirectoryNotFound); }); It(TEXT("should mount directory with valid configuration"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return value is true"), bSuccess); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); }); }); Describe(TEXT("IStormSyncDrivesModule::UnregisterMountPoint()"), [this]() { It(TEXT("should unregister previously added mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bRegisterMountPoint = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bRegisterMountPoint is true"), bRegisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); const bool bUnregisterMountPoint = IStormSyncDrivesModule::Get().UnregisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bUnregisterMountPoint is true"), bUnregisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestFalse(TEXT("Path is now unmounted"), FPackageName::MountPointExists(CheckMountPoint)); }); }); AfterEach([this]() { // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); if (FPackageName::MountPointExists(CheckMountPoint)) { FPackageName::UnRegisterMountPoint(CheckMountPoint, TestContentPath); } if (IFileManager::Get().DirectoryExists(*TestContentPath)) { if (!IFileManager::Get().DeleteDirectory(*TestContentPath)) { AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestContentPath)); } } }); })
```

<a id="sym-905908"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 26 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102()
```

Лямбда AST · строки 26–154

```
25 Захват лямбды — [this]
27 Вызывает BeforeEach([this]() { if (!IFileManager::Get().DirectoryExists(*TestContentPath)) { if (!IFileManager::Get().MakeDirectory(*TestContentPath)) { AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestContentPath)); } } })
38 Вызывает Describe(TEXT("IStormSyncDrivesModule::RegisterMountPoint()"), [this]() { It(TEXT("should fail on invalid input - empty mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); // Two times, once for message log, once for error log const FString ExpectedErrorText = TEXT("Root Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyRootPath); }); It(TEXT("should fail on invalid input - empty directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TEXT(""); const FString ExpectedErrorText = TEXT("Directory Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyDirectoryPath); }); It(TEXT("should fail on invalid input - invalid directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = InvalidDirectoryPath; const FString ExpectedErrorText = FString::Printf(TEXT("Directory '%s' does not exist."), *InvalidDirectoryPath); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::DirectoryNotFound); }); It(TEXT("should mount directory with valid configuration"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return value is true"), bSuccess); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); }); })
109 Вызывает Describe(TEXT("IStormSyncDrivesModule::UnregisterMountPoint()"), [this]() { It(TEXT("should unregister previously added mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bRegisterMountPoint = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bRegisterMountPoint is true"), bRegisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); const bool bUnregisterMountPoint = IStormSyncDrivesModule::Get().UnregisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bUnregisterMountPoint is true"), bUnregisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestFalse(TEXT("Path is now unmounted"), FPackageName::MountPointExists(CheckMountPoint)); }); })
136 Вызывает AfterEach([this]() { // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); if (FPackageName::MountPointExists(CheckMountPoint)) { FPackageName::UnRegisterMountPoint(CheckMountPoint, TestContentPath); } if (IFileManager::Get().DirectoryExists(*TestContentPath)) { if (!IFileManager::Get().DeleteDirectory(*TestContentPath)) { AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestContentPath)); } } })
```

<a id="sym-905909"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0202

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 28 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0202()
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — [this]
29 Если (!IFileManager::Get().DirectoryExists(*TestContentPath))
31   Если (!IFileManager::Get().MakeDirectory(*TestContentPath))
33     Вызывает AddError(FString::Printf(TEXT("Failed to create directory %s for automated tests"), *TestContentPath))
```

<a id="sym-905910"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302()
```

Лямбда AST · строки 39–107

```
38 Захват лямбды — [this]
40 Вызывает It(TEXT("should fail on invalid input - empty mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); // Two times, once for message log, once for error log const FString ExpectedErrorText = TEXT("Root Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyRootPath); })
57 Вызывает It(TEXT("should fail on invalid input - empty directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TEXT(""); const FString ExpectedErrorText = TEXT("Directory Path is empty"); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyDirectoryPath); })
74 Вызывает It(TEXT("should fail on invalid input - invalid directory"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = InvalidDirectoryPath; const FString ExpectedErrorText = FString::Printf(TEXT("Directory '%s' does not exist."), *InvalidDirectoryPath); AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1); FText ErrorText; EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode); TestFalse(TEXT("Expected return value is false"), bSuccess); TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::DirectoryNotFound); })
91 Вызывает It(TEXT("should mount directory with valid configuration"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return value is true"), bSuccess); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); })
```

<a id="sym-905911"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0402

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 41 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0402()
```

Лямбда AST · строки 41–55

```
40 Захват лямбды — [this]
42 Объявляет — FStormSyncMountPointConfig MountPoint;
43 Записывает в MountPoint.MountPoint значение TEXT("")
46 Объявляет — const FString ExpectedErrorText = TEXT("Root Path is empty");
47 Вызывает AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1)
49 Объявляет — FText ErrorText;
50 Объявляет — EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None;
52 Объявляет — const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode);
53 Вызывает TestFalse(TEXT("Expected return value is false"), bSuccess)
54 Вызывает TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyRootPath)
```

<a id="sym-905912"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0502

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0502()
```

Лямбда AST · строки 58–72

```
57 Захват лямбды — [this]
59 Объявляет — FStormSyncMountPointConfig MountPoint;
60 Записывает в MountPoint.MountPoint значение TestMountPoint
61 Записывает в MountPoint.MountDirectory.Path значение TEXT("")
63 Объявляет — const FString ExpectedErrorText = TEXT("Directory Path is empty");
64 Вызывает AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1)
66 Объявляет — FText ErrorText;
67 Объявляет — EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None;
69 Объявляет — const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode);
70 Вызывает TestFalse(TEXT("Expected return value is false"), bSuccess)
71 Вызывает TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::EmptyDirectoryPath)
```

<a id="sym-905913"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0602

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0602()
```

Лямбда AST · строки 75–89

```
74 Захват лямбды — [this]
76 Объявляет — FStormSyncMountPointConfig MountPoint;
77 Записывает в MountPoint.MountPoint значение TestMountPoint
78 Записывает в MountPoint.MountDirectory.Path значение InvalidDirectoryPath
80 Объявляет — const FString ExpectedErrorText = FString::Printf(TEXT("Directory '%s' does not exist."), *InvalidDirectoryPath);
81 Вызывает AddExpectedError(ExpectedErrorText, EAutomationExpectedErrorFlags::Contains, 1)
83 Объявляет — FText ErrorText;
84 Объявляет — EStormSyncDriveErrorCode ErrorCode = EStormSyncDriveErrorCode::None;
86 Объявляет — const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText, &ErrorCode);
87 Вызывает TestFalse(TEXT("Expected return value is false"), bSuccess)
88 Вызывает TestTrue(TEXT("ErrorText expected value"), ErrorCode == EStormSyncDriveErrorCode::DirectoryNotFound)
```

<a id="sym-905914"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0702

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0302::__anonbab3b51d0702()
```

Лямбда AST · строки 92–106

```
91 Захват лямбды — [this]
93 Объявляет — FStormSyncMountPointConfig MountPoint;
94 Записывает в MountPoint.MountPoint значение TestMountPoint
95 Записывает в MountPoint.MountDirectory.Path значение TestContentPath
98 Объявляет — const FString CheckMountPoint = TestMountPoint + TEXT("/");
100 Вызывает TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint))
101 Объявляет — FText ErrorText;
102 Объявляет — const bool bSuccess = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText);
103 Вызывает TestTrue(TEXT("Expected return value is true"), bSuccess)
104 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
105 Вызывает TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint))
```

<a id="sym-905915"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0802

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0802()
```

Лямбда AST · строки 110–133

```
109 Захват лямбды — [this]
111 Вызывает It(TEXT("should unregister previously added mount point"), [this]() { FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TestMountPoint; MountPoint.MountDirectory.Path = TestContentPath; // Mount points are always added with a trailing slash (eg. /Foo => /Foo/) const FString CheckMountPoint = TestMountPoint + TEXT("/"); TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint)); FText ErrorText; const bool bRegisterMountPoint = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bRegisterMountPoint is true"), bRegisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint)); const bool bUnregisterMountPoint = IStormSyncDrivesModule::Get().UnregisterMountPoint(MountPoint, ErrorText); TestTrue(TEXT("Expected return bUnregisterMountPoint is true"), bUnregisterMountPoint); TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty()); TestFalse(TEXT("Path is now unmounted"), FPackageName::MountPointExists(CheckMountPoint)); })
```

<a id="sym-905916"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0802::__anonbab3b51d0902

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 112 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0802::__anonbab3b51d0902()
```

Лямбда AST · строки 112–132

```
111 Захват лямбды — [this]
113 Объявляет — FStormSyncMountPointConfig MountPoint;
114 Записывает в MountPoint.MountPoint значение TestMountPoint
115 Записывает в MountPoint.MountDirectory.Path значение TestContentPath
118 Объявляет — const FString CheckMountPoint = TestMountPoint + TEXT("/");
120 Вызывает TestFalse(TEXT("Path is not mounted yet"), FPackageName::MountPointExists(CheckMountPoint))
122 Объявляет — FText ErrorText;
123 Объявляет — const bool bRegisterMountPoint = IStormSyncDrivesModule::Get().RegisterMountPoint(MountPoint, ErrorText);
124 Вызывает TestTrue(TEXT("Expected return bRegisterMountPoint is true"), bRegisterMountPoint)
125 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
126 Вызывает TestTrue(TEXT("Path is now mounted"), FPackageName::MountPointExists(CheckMountPoint))
128 Объявляет — const bool bUnregisterMountPoint = IStormSyncDrivesModule::Get().UnregisterMountPoint(MountPoint, ErrorText);
129 Вызывает TestTrue(TEXT("Expected return bUnregisterMountPoint is true"), bUnregisterMountPoint)
130 Вызывает TestTrue(TEXT("ErrorText is empty"), ErrorText.IsEmpty())
131 Вызывает TestFalse(TEXT("Path is now unmounted"), FPackageName::MountPointExists(CheckMountPoint))
```

<a id="sym-905917"></a>

## END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0a02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesModule.spec.cpp, строка 137 · function

```
END_DEFINE_SPEC::__anonbab3b51d0102::__anonbab3b51d0a02()
```

Лямбда AST · строки 137–153

```
136 Захват лямбды — [this]
139 Объявляет — const FString CheckMountPoint = TestMountPoint + TEXT("/");
141 Если (FPackageName::MountPointExists(CheckMountPoint))
143   Вызывает FPackageName::UnRegisterMountPoint(CheckMountPoint, TestContentPath)
146 Если (IFileManager::Get().DirectoryExists(*TestContentPath))
148   Если (!IFileManager::Get().DeleteDirectory(*TestContentPath))
150     Вызывает AddError(FString::Printf(TEXT("Failed to delete directory %s for automated tests"), *TestContentPath))
```

<a id="sym-905918"></a>

## AssertErrorLog

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 12 · function

```
BEGIN_DEFINE_SPEC (FStormSyncDrivesUtilsSpec,"StormSync.StormSyncDrives",EAutomationTestFlags::ProductFilter|EAutomationTestFlags_ApplicationContextMask)void AssertErrorLog(const int32 InErrorIndex,const int32 InTestCaseIndex,const FStormSyncMountPointConfig & InTestCase,const TArray<FText> & InValidationErrors)
```

AST · строки 12–28

```
14 Если (!InValidationErrors.IsValidIndex(InErrorIndex))
16   Вызывает AddError(FString::Printf(TEXT("Invalid index")))
17   Завершает вызов без значения
20 Объявляет — const FString ExpectedLog = FString::Printf( TEXT("MountPoint at index %d contains a duplicate entry (MountPoint: %s, MountDirectory: %s) - %s"), InTestCaseIndex, *InTestCase.MountPoint, *InTestCase.MountDirectory.Path, TEXT("Mount Point values must be unique.") );
27 Вызывает TestEqual(TEXT("Expected error log"), InValidationErrors[InErrorIndex].ToString(), ExpectedLog)
```

<a id="sym-905919"></a>

## END_DEFINE_SPEC

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC(FStormSyncDrivesUtilsSpec)
```

Границы Ctags · строки 30–340

```
34 Вызывает Describe(TEXT("FStormSyncDrivesUtils"), [this]() { Describe(TEXT("ValidateRootPath"), [this]() { It(TEXT("should fail on empty path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT(""), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Root Path is empty")); }); It(TEXT("should fail on / path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT("/"), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Cannot mount a directory on the \"/\" Root Path")); }); It(TEXT("should fail without a leading slash"), [this]() { TArray<FString> TestCases = { TEXT("Foo"), TEXT("Foo/Bar"), TEXT(" Foo"), TEXT(" Foo/Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' does not start with a '/', which is required for LongPackageNames."), *TestCase) ); } }); It(TEXT("should fail if ending with a trailing slash"), [this]() { FText ErrorText; const FString TestPath = TEXT("/Foo/"); const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestPath, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' ends with a '/', which is invalid for LongPackageNames."), *TestPath) ); }); It(TEXT("should fail if path has double slash"), [this]() { TArray<FString> TestCases = { TEXT("/Foo//Bar"), TEXT("//Foo/Bar"), TEXT("//Foo//Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains '//', which is invalid for LongPackageNames."), *TestCase) ); } }); It(TEXT("should fail if path has invalid characters"), [this]() { TArray<FString> TestCases = { TEXT("/Foo\\Bar"), TEXT("/Foo:Bar"), TEXT("/Foo*Bar"), TEXT("/Foo?Bar"), TEXT("/Foo\"Bar"), TEXT("/Foo<Bar"), TEXT("/Foo>Bar"), TEXT("/Foo|Bar"), TEXT("/Foo'Bar"), TEXT("/Foo Bar"), TEXT("/Foo,Bar"), TEXT("/Foo.Bar"), TEXT("/Foo&Bar"), TEXT("/Foo&Bar"), TEXT("/Foo!Bar"), TEXT("/Foo~Bar"), TEXT("/Foo\nBar"), TEXT("/Foo\rBar"), TEXT("/Foo\tBar"), TEXT("/Foo@Bar"), TEXT("/Foo#Bar"), }; const FString IllegalNameCharacters = FString(INVALID_LONGPACKAGE_CHARACTERS); for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains one of the invalid characters for LongPackageNames: '%s'."), *TestCase, *IllegalNameCharacters) ); } }); It(TEXT("should return no error with valid path"), [this]() { TArray<FString> TestCases = { TEXT("/Game"), TEXT("/Foo"), TEXT("/Game/Foo"), TEXT("/Game/Foo/Bar"), TEXT("/Game/Foo/Bar/Baz"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestTrue(TEXT("ValidateRootPath status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); } }); It(TEXT("should allow only one level package"), [this]() { TArray<FString> ValidCases = { TEXT("/Foo/"), TEXT("/Foo"), }; TArray<FString> InvalidCases = { TEXT(""), TEXT("/"), TEXT("/Foo/Bar"), TEXT("/Foo/Bar/"), TEXT("/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz/"), }; for (const FString& TestCase : ValidCases) { TestTrue( FString::Printf(TEXT("IsValidRootPathLevel returns true for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } for (const FString& TestCase : InvalidCases) { TestFalse( FString::Printf(TEXT("IsValidRootPathLevel returns false for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } }); }); Describe(TEXT("ValidateDirectory"), [this]() { It(TEXT("should fail with empty path"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = TEXT(""); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(),TEXT("Directory Path is empty")); }); It(TEXT("should fail with non existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Directory '%s' does not exist."), *Path.Path) ); }); It(TEXT("should return no error with valid and existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir(); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestTrue(TEXT("ValidateDirectory status NOK"), bSuccess); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); }); }); Describe(TEXT("ValidateMountPoint"), [this]() { It(TEXT("should return no error with a proper mount point config"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestTrue(TEXT("ValidateMountPoint status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); }); It(TEXT("should fail if root path is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); }); It(TEXT("should fail if root directory is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); }); }); Describe(TEXT("ValidateNonDuplicates"), [this]() { It(TEXT("should return no error with empty array"), [this]() { TArray<FText> ValidationErrors; const TArray<FStormSyncMountPointConfig> MountPoints; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); }); It(TEXT("should return no error with no duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Bar"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); }); It(TEXT("should return errors with mount point duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_04")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestFalse(TEXT("ValidateNonDuplicates status NOK"), bResult); TestEqual(TEXT("ValidationErrors is of expected size"), ValidationErrors.Num(), 2); AssertErrorLog(0, 1, MountPoints[1], ValidationErrors); AssertErrorLog(1, 3, MountPoints[3], ValidationErrors); }); }); })
```

<a id="sym-905920"></a>

## END_DEFINE_SPEC::__anonf75901680102

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 35 · function

```
END_DEFINE_SPEC::__anonf75901680102()
```

Лямбда AST · строки 35–339

```
34 Захват лямбды — [this]
36 Вызывает Describe(TEXT("ValidateRootPath"), [this]() { It(TEXT("should fail on empty path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT(""), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Root Path is empty")); }); It(TEXT("should fail on / path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT("/"), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Cannot mount a directory on the \"/\" Root Path")); }); It(TEXT("should fail without a leading slash"), [this]() { TArray<FString> TestCases = { TEXT("Foo"), TEXT("Foo/Bar"), TEXT(" Foo"), TEXT(" Foo/Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' does not start with a '/', which is required for LongPackageNames."), *TestCase) ); } }); It(TEXT("should fail if ending with a trailing slash"), [this]() { FText ErrorText; const FString TestPath = TEXT("/Foo/"); const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestPath, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' ends with a '/', which is invalid for LongPackageNames."), *TestPath) ); }); It(TEXT("should fail if path has double slash"), [this]() { TArray<FString> TestCases = { TEXT("/Foo//Bar"), TEXT("//Foo/Bar"), TEXT("//Foo//Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains '//', which is invalid for LongPackageNames."), *TestCase) ); } }); It(TEXT("should fail if path has invalid characters"), [this]() { TArray<FString> TestCases = { TEXT("/Foo\\Bar"), TEXT("/Foo:Bar"), TEXT("/Foo*Bar"), TEXT("/Foo?Bar"), TEXT("/Foo\"Bar"), TEXT("/Foo<Bar"), TEXT("/Foo>Bar"), TEXT("/Foo|Bar"), TEXT("/Foo'Bar"), TEXT("/Foo Bar"), TEXT("/Foo,Bar"), TEXT("/Foo.Bar"), TEXT("/Foo&Bar"), TEXT("/Foo&Bar"), TEXT("/Foo!Bar"), TEXT("/Foo~Bar"), TEXT("/Foo\nBar"), TEXT("/Foo\rBar"), TEXT("/Foo\tBar"), TEXT("/Foo@Bar"), TEXT("/Foo#Bar"), }; const FString IllegalNameCharacters = FString(INVALID_LONGPACKAGE_CHARACTERS); for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains one of the invalid characters for LongPackageNames: '%s'."), *TestCase, *IllegalNameCharacters) ); } }); It(TEXT("should return no error with valid path"), [this]() { TArray<FString> TestCases = { TEXT("/Game"), TEXT("/Foo"), TEXT("/Game/Foo"), TEXT("/Game/Foo/Bar"), TEXT("/Game/Foo/Bar/Baz"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestTrue(TEXT("ValidateRootPath status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); } }); It(TEXT("should allow only one level package"), [this]() { TArray<FString> ValidCases = { TEXT("/Foo/"), TEXT("/Foo"), }; TArray<FString> InvalidCases = { TEXT(""), TEXT("/"), TEXT("/Foo/Bar"), TEXT("/Foo/Bar/"), TEXT("/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz/"), }; for (const FString& TestCase : ValidCases) { TestTrue( FString::Printf(TEXT("IsValidRootPathLevel returns true for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } for (const FString& TestCase : InvalidCases) { TestFalse( FString::Printf(TEXT("IsValidRootPathLevel returns false for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } }); })
212 Вызывает Describe(TEXT("ValidateDirectory"), [this]() { It(TEXT("should fail with empty path"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = TEXT(""); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(),TEXT("Directory Path is empty")); }); It(TEXT("should fail with non existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Directory '%s' does not exist."), *Path.Path) ); }); It(TEXT("should return no error with valid and existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir(); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestTrue(TEXT("ValidateDirectory status NOK"), bSuccess); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); }); })
252 Вызывает Describe(TEXT("ValidateMountPoint"), [this]() { It(TEXT("should return no error with a proper mount point config"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestTrue(TEXT("ValidateMountPoint status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); }); It(TEXT("should fail if root path is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); }); It(TEXT("should fail if root directory is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); }); })
293 Вызывает Describe(TEXT("ValidateNonDuplicates"), [this]() { It(TEXT("should return no error with empty array"), [this]() { TArray<FText> ValidationErrors; const TArray<FStormSyncMountPointConfig> MountPoints; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); }); It(TEXT("should return no error with no duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Bar"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); }); It(TEXT("should return errors with mount point duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_04")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestFalse(TEXT("ValidateNonDuplicates status NOK"), bResult); TestEqual(TEXT("ValidationErrors is of expected size"), ValidationErrors.Num(), 2); AssertErrorLog(0, 1, MountPoints[1], ValidationErrors); AssertErrorLog(1, 3, MountPoints[3], ValidationErrors); }); })
```

<a id="sym-905921"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 37 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202()
```

Лямбда AST · строки 37–210

```
36 Захват лямбды — [this]
38 Вызывает It(TEXT("should fail on empty path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT(""), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Root Path is empty")); })
47 Вызывает It(TEXT("should fail on / path"), [this]() { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT("/"), ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Cannot mount a directory on the \"/\" Root Path")); })
56 Вызывает It(TEXT("should fail without a leading slash"), [this]() { TArray<FString> TestCases = { TEXT("Foo"), TEXT("Foo/Bar"), TEXT(" Foo"), TEXT(" Foo/Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' does not start with a '/', which is required for LongPackageNames."), *TestCase) ); } })
79 Вызывает It(TEXT("should fail if ending with a trailing slash"), [this]() { FText ErrorText; const FString TestPath = TEXT("/Foo/"); const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestPath, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' ends with a '/', which is invalid for LongPackageNames."), *TestPath) ); })
93 Вызывает It(TEXT("should fail if path has double slash"), [this]() { TArray<FString> TestCases = { TEXT("/Foo//Bar"), TEXT("//Foo/Bar"), TEXT("//Foo//Bar"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains '//', which is invalid for LongPackageNames."), *TestCase) ); } })
115 Вызывает It(TEXT("should fail if path has invalid characters"), [this]() { TArray<FString> TestCases = { TEXT("/Foo\\Bar"), TEXT("/Foo:Bar"), TEXT("/Foo*Bar"), TEXT("/Foo?Bar"), TEXT("/Foo\"Bar"), TEXT("/Foo<Bar"), TEXT("/Foo>Bar"), TEXT("/Foo|Bar"), TEXT("/Foo'Bar"), TEXT("/Foo Bar"), TEXT("/Foo,Bar"), TEXT("/Foo.Bar"), TEXT("/Foo&Bar"), TEXT("/Foo&Bar"), TEXT("/Foo!Bar"), TEXT("/Foo~Bar"), TEXT("/Foo\nBar"), TEXT("/Foo\rBar"), TEXT("/Foo\tBar"), TEXT("/Foo@Bar"), TEXT("/Foo#Bar"), }; const FString IllegalNameCharacters = FString(INVALID_LONGPACKAGE_CHARACTERS); for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestFalse(TEXT("ValidateRootPath status NOK"), bResult); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains one of the invalid characters for LongPackageNames: '%s'."), *TestCase, *IllegalNameCharacters) ); } })
157 Вызывает It(TEXT("should return no error with valid path"), [this]() { TArray<FString> TestCases = { TEXT("/Game"), TEXT("/Foo"), TEXT("/Game/Foo"), TEXT("/Game/Foo/Bar"), TEXT("/Game/Foo/Bar/Baz"), }; for (const FString& TestCase : TestCases) { FText ErrorText; const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText); TestTrue(TEXT("ValidateRootPath status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); } })
177 Вызывает It(TEXT("should allow only one level package"), [this]() { TArray<FString> ValidCases = { TEXT("/Foo/"), TEXT("/Foo"), }; TArray<FString> InvalidCases = { TEXT(""), TEXT("/"), TEXT("/Foo/Bar"), TEXT("/Foo/Bar/"), TEXT("/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz/"), }; for (const FString& TestCase : ValidCases) { TestTrue( FString::Printf(TEXT("IsValidRootPathLevel returns true for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } for (const FString& TestCase : InvalidCases) { TestFalse( FString::Printf(TEXT("IsValidRootPathLevel returns false for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) ); } })
```

<a id="sym-905922"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680302

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680302()
```

Лямбда AST · строки 39–45

```
38 Захват лямбды — [this]
40 Объявляет — FText ErrorText;
41 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT(""), ErrorText);
43 Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
44 Вызывает TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Root Path is empty"))
```

<a id="sym-905923"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680402

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 48 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680402()
```

Лямбда AST · строки 48–54

```
47 Захват лямбды — [this]
49 Объявляет — FText ErrorText;
50 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TEXT("/"), ErrorText);
52 Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
53 Вызывает TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(), TEXT("Cannot mount a directory on the \"/\" Root Path"))
```

<a id="sym-905924"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680502

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 57 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680502()
```

Лямбда AST · строки 57–77

```
56 Захват лямбды — [this]
58 Объявляет — TArray<FString> TestCases = { TEXT("Foo"), TEXT("Foo/Bar"), TEXT(" Foo"), TEXT(" Foo/Bar"), };
65 Перебор — for (const FString& TestCase : TestCases)
67   Объявляет — FText ErrorText;
68   Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText);
70   Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
71   Вызывает TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' does not start with a '/', which is required for LongPackageNames."), *TestCase) )
```

<a id="sym-905925"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680602

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680602()
```

Лямбда AST · строки 80–91

```
79 Захват лямбды — [this]
81 Объявляет — FText ErrorText;
82 Объявляет — const FString TestPath = TEXT("/Foo/");
83 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestPath, ErrorText);
85 Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
86 Вызывает TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' ends with a '/', which is invalid for LongPackageNames."), *TestPath) )
```

<a id="sym-905926"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680702

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680702()
```

Лямбда AST · строки 94–113

```
93 Захват лямбды — [this]
95 Объявляет — TArray<FString> TestCases = { TEXT("/Foo//Bar"), TEXT("//Foo/Bar"), TEXT("//Foo//Bar"), };
101 Перебор — for (const FString& TestCase : TestCases)
103   Объявляет — FText ErrorText;
104   Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText);
106   Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
107   Вызывает TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains '//', which is invalid for LongPackageNames."), *TestCase) )
```

<a id="sym-905927"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680802

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 116 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680802()
```

Лямбда AST · строки 116–155

```
115 Захват лямбды — [this]
117 Объявляет — TArray<FString> TestCases = { TEXT("/Foo\\Bar"), TEXT("/Foo:Bar"), TEXT("/Foo*Bar"), TEXT("/Foo?Bar"), TEXT("/Foo\"Bar"), TEXT("/Foo<Bar"), TEXT("/Foo>Bar"), TEXT("/Foo|Bar"), TEXT("/Foo'Bar"), TEXT("/Foo Bar"), TEXT("/Foo,Bar"), TEXT("/Foo.Bar"), TEXT("/Foo&Bar"), TEXT("/Foo&Bar"), TEXT("/Foo!Bar"), TEXT("/Foo~Bar"), TEXT("/Foo\nBar"), TEXT("/Foo\rBar"), TEXT("/Foo\tBar"), TEXT("/Foo@Bar"), TEXT("/Foo#Bar"), };
141 Объявляет — const FString IllegalNameCharacters = FString(INVALID_LONGPACKAGE_CHARACTERS);
143 Перебор — for (const FString& TestCase : TestCases)
145   Объявляет — FText ErrorText;
146   Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText);
148   Вызывает TestFalse(TEXT("ValidateRootPath status NOK"), bResult)
149   Вызывает TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Input '%s' contains one of the invalid characters for LongPackageNames: '%s'."), *TestCase, *IllegalNameCharacters) )
```

<a id="sym-905928"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680902

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 158 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680902()
```

Лямбда AST · строки 158–175

```
157 Захват лямбды — [this]
159 Объявляет — TArray<FString> TestCases = { TEXT("/Game"), TEXT("/Foo"), TEXT("/Game/Foo"), TEXT("/Game/Foo/Bar"), TEXT("/Game/Foo/Bar/Baz"), };
167 Перебор — for (const FString& TestCase : TestCases)
169   Объявляет — FText ErrorText;
170   Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateRootPath(TestCase, ErrorText);
172   Вызывает TestTrue(TEXT("ValidateRootPath status OK"), bResult)
173   Вызывает TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty())
```

<a id="sym-905929"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680a02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680202::__anonf75901680a02()
```

Лямбда AST · строки 178–209

```
177 Захват лямбды — [this]
179 Объявляет — TArray<FString> ValidCases = { TEXT("/Foo/"), TEXT("/Foo"), };
184 Объявляет — TArray<FString> InvalidCases = { TEXT(""), TEXT("/"), TEXT("/Foo/Bar"), TEXT("/Foo/Bar/"), TEXT("/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz"), TEXT("/Game/Foo/Bar/Baz/"), };
194 Перебор — for (const FString& TestCase : ValidCases)
196   Вызывает TestTrue( FString::Printf(TEXT("IsValidRootPathLevel returns true for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) )
202 Перебор — for (const FString& TestCase : InvalidCases)
204   Вызывает TestFalse( FString::Printf(TEXT("IsValidRootPathLevel returns false for %s"), *TestCase), FStormSyncDrivesUtils::IsValidRootPathLevel(TestCase) )
```

<a id="sym-905930"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02()
```

Лямбда AST · строки 213–250

```
212 Захват лямбды — [this]
214 Вызывает It(TEXT("should fail with empty path"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = TEXT(""); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(),TEXT("Directory Path is empty")); })
225 Вызывает It(TEXT("should fail with non existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess); TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Directory '%s' does not exist."), *Path.Path) ); })
240 Вызывает It(TEXT("should return no error with valid and existing directory"), [this]() { FText ErrorText; FDirectoryPath Path; Path.Path = FPaths::ProjectSavedDir(); const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText); TestTrue(TEXT("ValidateDirectory status NOK"), bSuccess); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); })
```

<a id="sym-905931"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680c02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 215 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680c02()
```

Лямбда AST · строки 215–223

```
214 Захват лямбды — [this]
216 Объявляет — FText ErrorText;
217 Объявляет — FDirectoryPath Path;
218 Записывает в Path.Path значение TEXT("")
219 Объявляет — const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText);
221 Вызывает TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess)
222 Вызывает TestEqual(TEXT("ErrorText expected"), ErrorText.ToString(),TEXT("Directory Path is empty"))
```

<a id="sym-905932"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680d02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 226 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680d02()
```

Лямбда AST · строки 226–238

```
225 Захват лямбды — [this]
227 Объявляет — FText ErrorText;
228 Объявляет — FDirectoryPath Path;
229 Записывает в Path.Path значение FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory")
230 Объявляет — const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText);
232 Вызывает TestFalse(TEXT("ValidateDirectory status NOK"), bSuccess)
233 Вызывает TestEqual( TEXT("ErrorText expected"), ErrorText.ToString(), FString::Printf(TEXT("Directory '%s' does not exist."), *Path.Path) )
```

<a id="sym-905933"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680e02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 241 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680b02::__anonf75901680e02()
```

Лямбда AST · строки 241–249

```
240 Захват лямбды — [this]
242 Объявляет — FText ErrorText;
243 Объявляет — FDirectoryPath Path;
244 Записывает в Path.Path значение FPaths::ProjectSavedDir()
245 Объявляет — const bool bSuccess = FStormSyncDrivesUtils::ValidateDirectory(Path, ErrorText);
247 Вызывает TestTrue(TEXT("ValidateDirectory status NOK"), bSuccess)
248 Вызывает TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty())
```

<a id="sym-905934"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 253 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02()
```

Лямбда AST · строки 253–291

```
252 Захват лямбды — [this]
254 Вызывает It(TEXT("should return no error with a proper mount point config"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestTrue(TEXT("ValidateMountPoint status OK"), bResult); TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty()); })
266 Вызывает It(TEXT("should fail if root path is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT(""); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir(); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); })
279 Вызывает It(TEXT("should fail if root directory is invalid"), [this]() { FText ErrorText; FStormSyncMountPointConfig MountPoint; MountPoint.MountPoint = TEXT("/Foo"); MountPoint.MountDirectory.Path = FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory"); const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText); TestFalse(TEXT("ValidateMountPoint status NOK"), bResult); // More extensive error testing is done by ValidateRootPath spec TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty()); })
```

<a id="sym-905935"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681002

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 255 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681002()
```

Лямбда AST · строки 255–264

```
254 Захват лямбды — [this]
256 Объявляет — FText ErrorText;
257 Объявляет — FStormSyncMountPointConfig MountPoint;
258 Записывает в MountPoint.MountPoint значение TEXT("/Foo")
259 Записывает в MountPoint.MountDirectory.Path значение FPaths::ProjectSavedDir()
260 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText);
262 Вызывает TestTrue(TEXT("ValidateMountPoint status OK"), bResult)
263 Вызывает TestTrue(TEXT("Error Text is empty"), ErrorText.IsEmpty())
```

<a id="sym-905936"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681102

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 267 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681102()
```

Лямбда AST · строки 267–277

```
266 Захват лямбды — [this]
268 Объявляет — FText ErrorText;
269 Объявляет — FStormSyncMountPointConfig MountPoint;
270 Записывает в MountPoint.MountPoint значение TEXT("")
271 Записывает в MountPoint.MountDirectory.Path значение FPaths::ProjectSavedDir()
272 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText);
274 Вызывает TestFalse(TEXT("ValidateMountPoint status NOK"), bResult)
276 Вызывает TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty())
```

<a id="sym-905937"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681202

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 280 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901680f02::__anonf75901681202()
```

Лямбда AST · строки 280–290

```
279 Захват лямбды — [this]
281 Объявляет — FText ErrorText;
282 Объявляет — FStormSyncMountPointConfig MountPoint;
283 Записывает в MountPoint.MountPoint значение TEXT("/Foo")
284 Записывает в MountPoint.MountDirectory.Path значение FPaths::ProjectSavedDir() / TEXT("MostLikelyNonExistingDirectory")
285 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateMountPoint(MountPoint, ErrorText);
287 Вызывает TestFalse(TEXT("ValidateMountPoint status NOK"), bResult)
289 Вызывает TestFalse(TEXT("Error Text is not empty"), ErrorText.IsEmpty())
```

<a id="sym-905938"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 294 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302()
```

Лямбда AST · строки 294–338

```
293 Захват лямбды — [this]
295 Вызывает It(TEXT("should return no error with empty array"), [this]() { TArray<FText> ValidationErrors; const TArray<FStormSyncMountPointConfig> MountPoints; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); })
305 Вызывает It(TEXT("should return no error with no duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Bar"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult); TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty()); })
320 Вызывает It(TEXT("should return errors with mount point duplicates"), [this]() { const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_04")) }; TArray<FText> ValidationErrors; const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors); TestFalse(TEXT("ValidateNonDuplicates status NOK"), bResult); TestEqual(TEXT("ValidationErrors is of expected size"), ValidationErrors.Num(), 2); AssertErrorLog(0, 1, MountPoints[1], ValidationErrors); AssertErrorLog(1, 3, MountPoints[3], ValidationErrors); })
```

<a id="sym-905939"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681402

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 296 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681402()
```

Лямбда AST · строки 296–303

```
295 Захват лямбды — [this]
297 Объявляет — TArray<FText> ValidationErrors;
298 Объявляет — const TArray<FStormSyncMountPointConfig> MountPoints;
299 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors);
301 Вызывает TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult)
302 Вызывает TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty())
```

<a id="sym-905940"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681502

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 306 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681502()
```

Лямбда AST · строки 306–318

```
305 Захват лямбды — [this]
307 Объявляет — const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Bar"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")) };
313 Объявляет — TArray<FText> ValidationErrors;
314 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors);
316 Вызывает TestTrue(TEXT("ValidateNonDuplicates status OK"), bResult)
317 Вызывает TestTrue(TEXT("ValidationErrors is empty"), ValidationErrors.IsEmpty())
```

<a id="sym-905941"></a>

## END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681602

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Private/Tests/StormSyncDrivesUtils.spec.cpp, строка 321 · function

```
END_DEFINE_SPEC::__anonf75901680102::__anonf75901681302::__anonf75901681602()
```

Лямбда AST · строки 321–337

```
320 Захват лямбды — [this]
322 Объявляет — const TArray MountPoints = { FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_01")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_02")), FStormSyncMountPointConfig(TEXT("/Baz"), FPaths::ProjectSavedDir() / TEXT("Path_03")), FStormSyncMountPointConfig(TEXT("/Foo"), FPaths::ProjectSavedDir() / TEXT("Path_04")) };
329 Объявляет — TArray<FText> ValidationErrors;
330 Объявляет — const bool bResult = FStormSyncDrivesUtils::ValidateNonDuplicates(MountPoints, ValidationErrors);
332 Вызывает TestFalse(TEXT("ValidateNonDuplicates status NOK"), bResult)
333 Вызывает TestEqual(TEXT("ValidationErrors is of expected size"), ValidationErrors.Num(), 2)
335 Вызывает AssertErrorLog(0, 1, MountPoints[1], ValidationErrors)
336 Вызывает AssertErrorLog(1, 3, MountPoints[3], ValidationErrors)
```

<a id="sym-905942"></a>

## IStormSyncDrivesModule::IsAvailable

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/IStormSyncDrivesModule.h, строка 15 · function

```
bool IStormSyncDrivesModule::IsAvailable()
```

AST · строки 15–19

```
17 Объявляет — static const FName ModuleName = TEXT("StormSyncDrives");
18 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-905943"></a>

## IStormSyncDrivesModule::Get

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/IStormSyncDrivesModule.h, строка 21 · function

```
IStormSyncDrivesModule & IStormSyncDrivesModule::Get()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FName ModuleName = TEXT("StormSyncDrives");
24 Возвращает FModuleManager::LoadModuleChecked<IStormSyncDrivesModule>(ModuleName)
```

<a id="sym-905944"></a>

## IStormSyncDrivesModule::RegisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/IStormSyncDrivesModule.h, строка 37 · prototype

```
bool IStormSyncDrivesModule::RegisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText,EStormSyncDriveErrorCode * OutError=nullptr)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905945"></a>

## IStormSyncDrivesModule::UnregisterMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/IStormSyncDrivesModule.h, строка 47 · prototype

```
bool IStormSyncDrivesModule::UnregisterMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-905946"></a>

## FStormSyncMountPointConfig::FStormSyncMountPointConfig

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesSettings.h, строка 26 · prototype

```
FStormSyncMountPointConfig::FStormSyncMountPointConfig()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-905947"></a>

## FStormSyncMountPointConfig::FStormSyncMountPointConfig

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesSettings.h, строка 28 · function

```
FStormSyncMountPointConfig::FStormSyncMountPointConfig(const FString & InMountPoint,const FDirectoryPath & InMountDirectory,bool bInResolveAsRelativePath=false)
```

AST · строки 28–33

```
29 Инициализирует — : MountPoint(InMountPoint) , MountDirectory(InMountDirectory) , bResolveAsRelativePath(bInResolveAsRelativePath)
32 Пустое тело функции.
```

<a id="sym-905948"></a>

## FStormSyncMountPointConfig::FStormSyncMountPointConfig

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesSettings.h, строка 35 · function

```
FStormSyncMountPointConfig::FStormSyncMountPointConfig(const FString & InMountPoint,const FString & InMountDirectory,bool bInResolveAsRelativePath=false)
```

AST · строки 35–40

```
36 Инициализирует — : MountPoint(InMountPoint) , bResolveAsRelativePath(bInResolveAsRelativePath)
39 Записывает в MountDirectory.Path значение InMountDirectory
```

<a id="sym-905949"></a>

## UStormSyncDrivesSettings::UStormSyncDrivesSettings

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesSettings.h, строка 67 · prototype

```
UStormSyncDrivesSettings::UStormSyncDrivesSettings()
```

[Разбор связанной реализации](symbols-0906.md#sym-905900)

<a id="sym-905950"></a>

## FStormSyncDrivesUtils::ValidateMountPoint

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 16 · prototype

```
bool FStormSyncDrivesUtils::ValidateMountPoint(const FStormSyncMountPointConfig & InMountPoint,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905901)

Комментарий исходника

```
Checks validity for a mount point
```

<a id="sym-905951"></a>

## FStormSyncDrivesUtils::ValidateRootPath

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 19 · prototype

```
bool FStormSyncDrivesUtils::ValidateRootPath(const FString & InRootPath,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905902)

Комментарий исходника

```
Checks validity for a mount point
```

<a id="sym-905952"></a>

## FStormSyncDrivesUtils::ValidateDirectory

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 22 · prototype

```
bool FStormSyncDrivesUtils::ValidateDirectory(const FDirectoryPath & InDirectory,FText & ErrorText,EStormSyncDriveErrorCode * OutErrorCode=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905903)

Комментарий исходника

```
Checks validity for a mount directory
```

<a id="sym-905953"></a>

## FStormSyncDrivesUtils::ValidateNonDuplicates

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 25 · prototype

```
bool FStormSyncDrivesUtils::ValidateNonDuplicates(const TArray<FStormSyncMountPointConfig> InMountPoints,TArray<FText> & ValidationErrors)
```

[Разбор связанной реализации](symbols-0906.md#sym-905904)

Комментарий исходника

```
Checks validity for any duplicates regarding Mount Point (Root Paths) and filesystem directory
```

<a id="sym-905954"></a>

## FStormSyncDrivesUtils::IsValidRootPathLevel

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 28 · prototype

```
bool FStormSyncDrivesUtils::IsValidRootPathLevel(const FString & InRootPath)
```

[Разбор связанной реализации](symbols-0906.md#sym-905905)

Комментарий исходника

```
Checks validity of mount points and only allow one level packages (eg. /Foo again /Foo/Bar)
```

<a id="sym-905955"></a>

## FStormSyncDrivesUtils::IsValidTextForLongPackageName

Plugins/VirtualProduction/StormSync/Source/StormSyncDrives/Public/StormSyncDrivesUtils.h, строка 40 · prototype

```
bool FStormSyncDrivesUtils::IsValidTextForLongPackageName(FStringView InLongPackageName,FPackageName::EErrorCode * OutReason=nullptr)
```

[Разбор связанной реализации](symbols-0906.md#sym-905906)

Комментарий исходника

```
Report whether a given name is the proper format for a PackageName, without checking whether it is in one of the registered mount points.

Notable difference from FPackageName::IsValidTextForLongPackageName is that we don't check for minimal path length requirement,
we are only interested in testing the front path (eg. /Foo vs /Foo/Dummy)

@param InLongPackageName The package name to test
@param OutReason When returning false, this will provide a description of what was wrong with the name.
@return true if valid text for a long package name
```

<a id="sym-905956"></a>

## FStormSyncAssetFolderContextMenu::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 31 · function

```
void FStormSyncAssetFolderContextMenu::Initialize()
```

AST · строки 31–35

```
33 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::Initialize - ...")
34 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateSP(this, &FStormSyncAssetFolderContextMenu::RegisterMenus))
```

<a id="sym-905957"></a>

## FStormSyncAssetFolderContextMenu::Shutdown

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 37 · function

```
void FStormSyncAssetFolderContextMenu::Shutdown()
```

Передаёт управление UE_LOGF с аргументами LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::Shutdown - ...". Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::Shutdown - ...")
```

<a id="sym-905958"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 42 · function

```
void FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection(FMenuBuilder & InMenuBuilder,const TArray<FName> InPackageNames,const bool bInIsPushing)
```

AST · строки 42–47

```
44 Вызывает InMenuBuilder.BeginSection(TEXT("StormSyncActionsPushAssets"), LOCTEXT("StormSyncActionsPushAssetsMenuHeading", "Remotes"))
45 Вызывает BuildPushAssetsMenuEntries(InMenuBuilder, InPackageNames, bInIsPushing)
46 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-905959"></a>

## FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 49 · function

```
void FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection(FMenuBuilder & MenuBuilder,TArray<FName> InPackageNames) const
```

AST · строки 49–97

```
51 Вызывает MenuBuilder.BeginSection(TEXT("StormSyncActionsCompareWith"), LOCTEXT("StormSyncActionsCompareWithMenuHeading", "Remotes"))
53 Объявляет — TMap<FMessageAddress, FStormSyncConnectedDevice> RegisteredConnections = FStormSyncEditorModule::Get().GetRegisteredConnections();
56 Если (RegisteredConnections.IsEmpty())
58   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoRemotesConnected", "No valid connections currently detected on the network."), LOCTEXT("NoRemotesConnectedTooltip", "No valid connections currently detected on the network."), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateStatic([]() { return false; }) ) )
68   Завершает вызов без значения
72 Перебор — for (const TPair<FMessageAddress, FStormSyncConnectedDevice>& RegisteredConnection : RegisteredConnections)
74   Объявляет — const FMessageAddress& MessageAddress = RegisteredConnection.Key;
75   Объявляет — const FStormSyncConnectedDevice Connection = RegisteredConnection.Value;
77   Объявляет — const FText RemoteDescription = FText::FromString(FString::Printf(TEXT("%s (%s)"), *Connection.HostName, *Connection.ProjectDir));
78   Объявляет — FText LabelText = FText::Format( LOCTEXT("CompareAssetMenuAction", "Compare {0} selected asset(s) with {1}"), InPackageNames.Num(), RemoteDescription );
84   Объявляет — const FText LabelTooltip = GetEntryTooltipForRemote(MessageAddress, Connection);
86   Объявляет — FExecuteAction Delegate = FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction, InPackageNames, Connection.StormSyncClientAddressId);
88   Вызывает MenuBuilder.AddMenuEntry( LabelText, LabelTooltip, FSlateIcon(), FUIAction(MoveTemp(Delegate)) )
96 Вызывает MenuBuilder.EndSection()
```

<a id="sym-905960"></a>

## FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection::__anon0a06f5880102

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 64 · function

```
FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection::__anon0a06f5880102()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает false
```

<a id="sym-905961"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 99 · function

```
TArray<FAssetData> FStormSyncAssetFolderContextMenu::GetDirtyAssets(const TArray<FName> & InPackageNames)
```

AST · строки 99–137

```
101 Объявляет — TArray<FAssetData> AssetsData;
102 Вызывает AssetsData.Reserve(InPackageNames.Num())
104 Объявляет — const IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
105 Перебор — for (const FName& PackageName : InPackageNames)
107   Объявляет — TArray<FName> Dependencies;
108   Объявляет — TArray<FAssetData> Assets;
110   Если (!AssetRegistry.GetAssetsByPackageName(PackageName, Assets))
112     Вызывает UE_LOGF(LogStormSyncEditor, Warning, "FStormSyncAssetFolderContextMenu::HasDirtyAssets - GetAssetsByPackageName failed to load assets for %ls", *PackageName.ToString())
113     Переходит к следующей итерации — continue;
117   Объявляет — TArray<FAssetData> ValidAssets = Assets.FilterByPredicate([](const FAssetData& AssetData) { const UObject* Asset = AssetData.GetAsset(); return Asset && !Asset->IsA<UBlueprintGeneratedClass>(); });
123   Вызывает AssetsData.Append(ValidAssets)
126 Объявляет — TArray<FAssetData> DirtyAssets;
127 Перебор — for (const FAssetData& AssetData : AssetsData)
129   Объявляет — const UPackage* Package = AssetData.GetPackage();
130   Если (Package && Package->IsDirty())
132     Вызывает DirtyAssets.Add(AssetData)
136 Возвращает DirtyAssets
```

<a id="sym-905962"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets::__anon0a06f5880202

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 118 · function

```
FStormSyncAssetFolderContextMenu::GetDirtyAssets::__anon0a06f5880202(const FAssetData& AssetData)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — []
119 Объявляет — const UObject* Asset = AssetData.GetAsset();
120 Возвращает Asset && !Asset->IsA<UBlueprintGeneratedClass>()
```

<a id="sym-905963"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 139 · function

```
TArray<FAssetData> FStormSyncAssetFolderContextMenu::GetDirtyAssets(const TArray<FName> & InPackageNames,FText & OutDisabledReason)
```

AST · строки 139–157

```
141 Объявляет — const TArray<FAssetData> DirtyAssets = GetDirtyAssets(InPackageNames);
142 Объявляет — const bool bContainsDirtyAssets = !DirtyAssets.IsEmpty();
144 Если (bContainsDirtyAssets)
146   Объявляет — TArray<FText> DirtyAssetsTexts;
147   Вызывает Algo::Transform(DirtyAssets, DirtyAssetsTexts, [](const FAssetData& AssetData) { return FText::FromString(FString::Printf(TEXT("- %s"), *AssetData.PackageName.ToString())); })
152   Объявляет — const FText DirtyListText = FText::Join(FText::FromString(LINE_TERMINATOR), DirtyAssetsTexts);
153   Записывает в OutDisabledReason значение FText::Format(LOCTEXT("DisabledTooltipReason", "\n\nDisabled because of the following assets in dirty state (unsaved):\n\n{0}"), DirtyListText)
156 Возвращает DirtyAssets
```

<a id="sym-905964"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets::__anon0a06f5880302

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 148 · function

```
FStormSyncAssetFolderContextMenu::GetDirtyAssets::__anon0a06f5880302(const FAssetData& AssetData)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — []
149 Возвращает FText::FromString(FString::Printf(TEXT("- %s"), *AssetData.PackageName.ToString()))
```

<a id="sym-905965"></a>

## FStormSyncAssetFolderContextMenu::RegisterMenus

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 159 · function

```
void FStormSyncAssetFolderContextMenu::RegisterMenus()
```

AST · строки 159–186

```
161 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::RegisterMenus")
163 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.FolderContextMenu"))
165   Вызывает Menu->AddDynamicSection(TEXT("DynamicSection_StormSync_ContextMenu_Folder"), FNewToolMenuDelegate::CreateLambda([WeakThis = AsWeak()](UToolMenu* InMenu) { const TSharedPtr<FStormSyncAssetFolderContextMenu, ESPMode::ThreadSafe> This = WeakThis.Pin(); if (This.IsValid()) { This->PopulateAssetFolderContextMenu(InMenu); } }))
175 Если (UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu"))
177   Вызывает Menu->AddDynamicSection(TEXT("DynamicSection_StormSync_ContextMenu_Asset"), FNewToolMenuDelegate::CreateLambda([WeakThis = AsWeak()](UToolMenu* InMenu) { const TSharedPtr<FStormSyncAssetFolderContextMenu, ESPMode::ThreadSafe> This = WeakThis.Pin(); if (This.IsValid()) { This->PopulateAssetFileContextMenu(InMenu); } }))
```

<a id="sym-905966"></a>

## FStormSyncAssetFolderContextMenu::RegisterMenus::__anon0a06f5880402

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 166 · function

```
FStormSyncAssetFolderContextMenu::RegisterMenus::__anon0a06f5880402(UToolMenu* InMenu)
```

Лямбда AST · строки 166–172

```
165 Захват лямбды — [WeakThis = AsWeak()]
167 Объявляет — const TSharedPtr<FStormSyncAssetFolderContextMenu, ESPMode::ThreadSafe> This = WeakThis.Pin();
168 Если (This.IsValid())
170   Вызывает This->PopulateAssetFolderContextMenu(InMenu)
```

<a id="sym-905967"></a>

## FStormSyncAssetFolderContextMenu::RegisterMenus::__anon0a06f5880502

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 178 · function

```
FStormSyncAssetFolderContextMenu::RegisterMenus::__anon0a06f5880502(UToolMenu* InMenu)
```

Лямбда AST · строки 178–184

```
177 Захват лямбды — [WeakThis = AsWeak()]
179 Объявляет — const TSharedPtr<FStormSyncAssetFolderContextMenu, ESPMode::ThreadSafe> This = WeakThis.Pin();
180 Если (This.IsValid())
182   Вызывает This->PopulateAssetFileContextMenu(InMenu)
```

<a id="sym-905968"></a>

## FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 188 · function

```
void FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu(UToolMenu * InMenu) const
```

AST · строки 188–215

```
190 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu - InMenu: %ls", *GetNameSafe(InMenu))
191 Вызывает check(InMenu)
193 Объявляет — const UContentBrowserDataMenuContext_FolderMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
194 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FolderMenu was missing!"))
197 Объявляет — TArray<FString> SelectedPackagePaths;
198 Объявляет — TArray<FString> SelectedAssetPackages;
199 Вызывает GetSelectedFilesAndFolders(InMenu, SelectedPackagePaths, SelectedAssetPackages)
201 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::PopulateAssetFolderContextMenu - Result ...")
202 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\tSelectedPackagePaths: %d", SelectedPackagePaths.Num())
203 Перебор — for (const FString& SelectedPackagePath : SelectedPackagePaths)
205   Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\t- %ls", *SelectedPackagePath)
208 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\tSelectedAssetPackages: %d", SelectedAssetPackages.Num())
209 Перебор — for (const FString& SelectedAssetPackage : SelectedAssetPackages)
211   Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\t- %ls", *SelectedAssetPackage)
214 Вызывает AddFolderMenuOptions(InMenu, SelectedPackagePaths, SelectedAssetPackages)
```

<a id="sym-905969"></a>

## FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 217 · function

```
void FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu(UToolMenu * InMenu)
```

AST · строки 217–237

```
219 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu - InMenu: %ls", *GetNameSafe(InMenu))
220 Вызывает check(InMenu)
222 Объявляет — const UContentBrowserDataMenuContext_FileMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
223 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
226 Объявляет — TArray<FName> SelectedAssetPackages;
227 Вызывает GetSelectedFiles(InMenu, SelectedAssetPackages)
229 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::PopulateAssetFileContextMenu - Result ...")
230 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\tSelectedAssetPackages: %d", SelectedAssetPackages.Num())
231 Перебор — for (const FName& SelectedPackageName : SelectedAssetPackages)
233   Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "\t- %ls", *SelectedPackageName.ToString())
236 Вызывает AddFileMenuOptions(InMenu, SelectedAssetPackages)
```

<a id="sym-905970"></a>

## FStormSyncAssetFolderContextMenu::AddFileMenuOptions

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 239 · function

```
void FStormSyncAssetFolderContextMenu::AddFileMenuOptions(UToolMenu * InMenu,const TArray<FName> & InSelectedPackageNames)
```

AST · строки 239–377

```
241 Объявляет — const UContentBrowserDataMenuContext_FileMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
242 Вызывает checkf(Context, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
244 Объявляет — const bool bCanBeModified = !Context || Context->bCanBeModified;
245 Если (!bCanBeModified)
247   Завершает вызов без значения
251 Объявляет — FText DisabledTooltipReason;
252 Объявляет — const TArray<FAssetData> DirtyAssets = GetDirtyAssets(InSelectedPackageNames, DisabledTooltipReason);
254 Объявляет — bool bContainsDirtyAssets = !DirtyAssets.IsEmpty();
255 Объявляет — const FCanExecuteAction CanExecuteDelegate = FCanExecuteAction::CreateLambda([bContainsDirtyAssets]() { return !bContainsDirtyAssets; });
257 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("StormSyncActions"), LOCTEXT("StormSyncActionsMenuHeading", "Storm Sync"));
258 Записывает в Section.InsertPosition значение FToolMenuInsert(TEXT("AssetContextReferences"), EToolMenuInsertType::Before)
262 Вызывает Section.AddMenuEntry( TEXT("StormSync_SyncAssets"), LOCTEXT("SyncAssetsMenuEntry", "Sync Asset(s)"), FText::Format(LOCTEXT("SyncAssetsMenuEntryTooltip", "Broadcast a synchronisation for the selected assets on Storm Sync connected devices.{0}"), DisabledTooltipReason), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Server"), FUIAction( FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction, InSelectedPackageNames), CanExecuteDelegate ) )
274 Объявляет — constexpr bool bOpenSubMenuOnClick = false;
278 Вызывает Section.AddSubMenu( TEXT("StormSync_PushAssets"), LOCTEXT("PushAssetsMenuEntry", "Push Asset(s)"), FText::Format(LOCTEXT("PushAssetsMenuEntryTooltip", "Push the selected assets to Storm Sync specific remote.{0}"), DisabledTooltipReason), FNewMenuDelegate::CreateRaw( this, &FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection, InSelectedPackageNames, true ), FUIAction( FExecuteAction(), CanExecuteDelegate ), EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.ExportAll") )
300 Объявляет — FText StatusText;
301 Объявляет — bool bIsServerRunning = IStormSyncTransportServerModule::Get().GetServerStatus(StatusText);
303 Объявляет — const FText MenuLabel = bIsServerRunning ? LOCTEXT("PullAssetsMenuEntry", "Pull Asset(s)") : FText::Format(LOCTEXT("PullAssetsMenuEntry_ServerDisabled", "Pull Asset(s) - {0}"), StatusText);
307 Объявляет — TArray<FText> MenuTooltipTexts;
308 Вызывает MenuTooltipTexts.Add(LOCTEXT("PullAssetsMenuEntryTooltip", "Pull the selected assets from Storm Sync specific remote."))
310 Если (!bIsServerRunning)
312   Вызывает MenuTooltipTexts.Add(LOCTEXT( "PullAssetsMenuEntry_ServerDisabledTooltip", "\n\nThis action is disabled because Storm Sync Server is not running.\nRun `StormSync.Server.Start` or configure the server with auto-start setting enabled." ))
318 Если (bContainsDirtyAssets)
320   Вызывает MenuTooltipTexts.Add(DisabledTooltipReason)
323 Вызывает Section.AddSubMenu( TEXT("StormSync_PullAssets"), MenuLabel, FText::Join(FText::GetEmpty(), MenuTooltipTexts), FNewMenuDelegate::CreateRaw( this, &FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection, InSelectedPackageNames, false ), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([bContainsDirtyAssets, bIsServerRunning]() { return !bContainsDirtyAssets && bIsServerRunning; }) ), EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Import") )
345 Вызывает Section.AddSubMenu( TEXT("StormSync_CompareAssets"), LOCTEXT("CompareAssetsMenuEntry", "Compare Asset(s) with"), FText::Format(LOCTEXT("CompareAssetsMenuEntryTooltip", "Compare asset(s) with a specific remote and see if files (and inner dependencies) are either missing or in mismatched state.{0}"), DisabledTooltipReason), FNewMenuDelegate::CreateRaw( this, &FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection, InSelectedPackageNames ), FUIAction( FExecuteAction(), CanExecuteDelegate ), EUserInterfaceActionType::Button, bOpenSubMenuOnClick, FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.Visualizers") )
366 Вызывает Section.AddMenuEntry( TEXT("StormSync_ExportAssets"), LOCTEXT("FolderExportAsAssetsMenuEntry", "Export"), FText::Format(LOCTEXT("FolderExportAsAssetsMenuEntryTooltip", "Export assets (and all inner dependencies) locally.{0}"), DisabledTooltipReason), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FUIAction( FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecuteExportAction, InSelectedPackageNames), CanExecuteDelegate ) )
```

<a id="sym-905971"></a>

## FStormSyncAssetFolderContextMenu::AddFileMenuOptions::__anon0a06f5880602

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 255 · function

```
FStormSyncAssetFolderContextMenu::AddFileMenuOptions::__anon0a06f5880602()
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [bContainsDirtyAssets]
255 Возвращает !bContainsDirtyAssets
```

<a id="sym-905972"></a>

## FStormSyncAssetFolderContextMenu::AddFileMenuOptions::__anon0a06f5880702

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 335 · function

```
FStormSyncAssetFolderContextMenu::AddFileMenuOptions::__anon0a06f5880702()
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [bContainsDirtyAssets, bIsServerRunning]
335 Возвращает !bContainsDirtyAssets && bIsServerRunning
```

<a id="sym-905973"></a>

## FStormSyncAssetFolderContextMenu::AddFolderMenuOptions

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 379 · function

```
void FStormSyncAssetFolderContextMenu::AddFolderMenuOptions(UToolMenu * InMenu,const TArray<FString> & InSelectedPackagePaths,const TArray<FString> & InSelectedAssetPackages)
```

AST · строки 379–414

```
381 Объявляет — const UContentBrowserDataMenuContext_FolderMenu* Context = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
382 Вызывает checkf(Context, TEXT("Required context UContentBrowserDataMenuContext_FolderMenu was missing!"))
384 Объявляет — const bool bCanBeModified = !Context || Context->bCanBeModified;
385 Если (!bCanBeModified)
387   Завершает вызов без значения
391 Объявляет — TArray<FName> SelectedPackageNames;
394 Вызывает GetSelectedAssetsInPaths(InSelectedPackagePaths, SelectedPackageNames)
397 Вызывает SelectedPackageNames.Append(InSelectedAssetPackages)
399 Объявляет — FToolMenuSection& Section = InMenu->AddSection(TEXT("StormSyncActions"), LOCTEXT("StormSyncActionsMenuHeading", "Storm Sync"));
400 Записывает в Section.InsertPosition значение FToolMenuInsert(TEXT("PathContextBulkOperations"), EToolMenuInsertType::Before)
404 Вызывает Section.AddMenuEntry( TEXT("StormSync_ExportAssets"), LOCTEXT("FileExportAsAssetsMenuEntry", "Export"), LOCTEXT("FileExportAsAssetsMenuEntryTooltip", "Export assets (and all inner dependencies) locally"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Save"), FUIAction( FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecuteExportAction, SelectedPackageNames) ) )
```

<a id="sym-905974"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedAssetsInPaths

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 416 · function

```
void FStormSyncAssetFolderContextMenu::GetSelectedAssetsInPaths(const TArray<FString> & InPaths,TArray<FName> & OutSelectedPackageNames)
```

AST · строки 416–440

```
418 Объявляет — const FString& SourcesPath = InPaths.IsValidIndex(0) ? InPaths[0] : TEXT("");
419 Если (ensure(SourcesPath.Len()))
421   Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
422   Если (AssetRegistryModule.Get().IsLoadingAssets())
424     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ExportFolderAssetsNotDiscovered", "You must wait until asset discovery is complete to migrate a folder"))
425     Завершает вызов без значения
428   Объявляет — TArray<FAssetData> AssetDataList;
429   Вызывает AssetViewUtils::GetAssetsInPaths(InPaths, AssetDataList)
431   Перебор — for (const FAssetData& AssetData : AssetDataList)
434     Если (AssetData.GetOptionalOuterPathName().IsNone())
436       Вызывает OutSelectedPackageNames.Add(AssetData.PackageName)
```

<a id="sym-905975"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFilesAndFolders

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 442 · function

```
void FStormSyncAssetFolderContextMenu::GetSelectedFilesAndFolders(const UToolMenu * InMenu,TArray<FString> & OutSelectedPackagePaths,TArray<FString> & OutSelectedAssetPackages) const
```

AST · строки 442–479

```
444 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::GetSelectedFilesAndFolders - InMenu: %ls", *GetNameSafe(InMenu))
445 Вызывает check(InMenu)
447 Объявляет — const UContentBrowserDataMenuContext_FolderMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FolderMenu>();
448 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FolderMenu was missing!"))
451 Перебор — for (const FContentBrowserItem& SelectedItem : ContextObject->SelectedItems)
453   Объявляет — const FContentBrowserItemData* SelectedItemData = SelectedItem.GetPrimaryInternalItem();
454   Если (!SelectedItemData)
456     Переходит к следующей итерации — continue;
459   Объявляет — UContentBrowserDataSource* const DataSource = SelectedItemData->GetOwnerDataSource();
460   Если (!DataSource)
462     Переходит к следующей итерации — continue;
465   Перебор — for (const FContentBrowserItemData& Item : SelectedItem.GetInternalItems())
467     Объявляет — FName PackagePath;
468     Объявляет — FAssetData AssetData;
469     Если (DataSource->Legacy_TryGetPackagePath(Item, PackagePath))
471       Вызывает OutSelectedPackagePaths.Add(PackagePath.ToString())
473     Иначе
473       Если (DataSource->Legacy_TryGetAssetData(Item, AssetData))
475         Вызывает OutSelectedAssetPackages.Add(AssetData.PackageName.ToString())
```

<a id="sym-905976"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFiles

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 481 · function

```
void FStormSyncAssetFolderContextMenu::GetSelectedFiles(const UToolMenu * InMenu,TArray<FString> & OutSelectedAssetPackages) const
```

AST · строки 481–513

```
483 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::GetSelectedFiles - InMenu: %ls", *GetNameSafe(InMenu))
484 Вызывает check(InMenu)
486 Объявляет — const UContentBrowserDataMenuContext_FileMenu* ContextObject = InMenu->FindContext<UContentBrowserDataMenuContext_FileMenu>();
487 Вызывает checkf(ContextObject, TEXT("Required context UContentBrowserDataMenuContext_FileMenu was missing!"))
490 Перебор — for (const FContentBrowserItem& SelectedItem : ContextObject->SelectedItems)
492   Объявляет — const FContentBrowserItemData* SelectedItemData = SelectedItem.GetPrimaryInternalItem();
493   Если (!SelectedItemData)
495     Переходит к следующей итерации — continue;
498   Объявляет — UContentBrowserDataSource* const DataSource = SelectedItemData->GetOwnerDataSource();
499   Если (!DataSource)
501     Переходит к следующей итерации — continue;
504   Перебор — for (const FContentBrowserItemData& Item : SelectedItem.GetInternalItems())
506     Объявляет — FAssetData AssetData;
507     Если (DataSource->Legacy_TryGetAssetData(Item, AssetData))
509       Вызывает OutSelectedAssetPackages.Add(AssetData.PackageName.ToString())
```

<a id="sym-905977"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFiles

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 515 · function

```
void FStormSyncAssetFolderContextMenu::GetSelectedFiles(const UToolMenu * InMenu,TArray<FName> & OutSelectedAssetPackages) const
```

AST · строки 515–528

```
517 Объявляет — TArray<FString> SelectedAssetPackages;
518 Вызывает GetSelectedFiles(InMenu, SelectedAssetPackages)
521 Объявляет — TArray<FName> SelectedPackageNames;
522 Вызывает Algo::Transform(SelectedAssetPackages, SelectedPackageNames, [](const FString& AssetData) { return FName(*AssetData); })
527 Записывает в OutSelectedAssetPackages значение MoveTemp(SelectedPackageNames)
```

<a id="sym-905978"></a>

## FStormSyncAssetFolderContextMenu::GetSelectedFiles::__anon0a06f5880802

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 523 · function

```
FStormSyncAssetFolderContextMenu::GetSelectedFiles::__anon0a06f5880802(const FString& AssetData)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — []
524 Возвращает FName(*AssetData)
```

<a id="sym-905979"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 530 · function

```
void FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries(FMenuBuilder & InMenuBuilder,TArray<FName> InPackageNames,const bool bInIsPushing) const
```

AST · строки 530–606

```
532 Объявляет — TMap<FMessageAddress, FStormSyncConnectedDevice> RegisteredConnections = FStormSyncEditorModule::Get().GetRegisteredConnections();
535 Если (RegisteredConnections.IsEmpty())
537   Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("NoRemotesConnected", "No valid connections currently detected on the network."), LOCTEXT("NoRemotesConnectedTooltip", "No valid connections currently detected on the network."), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateStatic([]() { return false; }) ) )
547   Завершает вызов без значения
551 Перебор — for (const TPair<FMessageAddress, FStormSyncConnectedDevice>& RegisteredConnection : RegisteredConnections)
553   Объявляет — const FMessageAddress& DiscoveryMessageAddress = RegisteredConnection.Key;
554   Объявляет — const FStormSyncConnectedDevice Connection = RegisteredConnection.Value;
556   Объявляет — const FString& ClientAddressId = Connection.StormSyncClientAddressId;
558   Объявляет — FMessageAddress ClientAddress;
559   Если (!FMessageAddress::Parse(ClientAddressId, ClientAddress))
561     Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries - Error parsing message address for storm sync client with id \"%ls\"", *ClientAddressId)
562     Переходит к следующей итерации — continue;
565   Объявляет — const FText RemoteDescription = FText::FromString(FString::Printf(TEXT("%s (%s)"), *Connection.HostName, *Connection.ProjectDir));
566   Объявляет — FText LabelText = FText::Format( LOCTEXT("PushPullAssetMenuAction", "{0} {1} selected asset(s) to {2}"), bInIsPushing ? LOCTEXT("PushAssetMenuAction", "Push") : LOCTEXT("PullAssetMenuAction", "Pull"), InPackageNames.Num(), RemoteDescription );
574   Если (bInIsPushing && !Connection.bIsServerRunning)
576     Записывает в LabelText значение FText::Format( LOCTEXT("PushPullAssetMenuAction_ServerDisabled", "Unable to push {0} selected asset(s) - Server is not running on {1}"), InPackageNames.Num(), RemoteDescription )
583   Объявляет — const FText LabelTooltip = GetEntryTooltipForRemote(DiscoveryMessageAddress, Connection);
585   Объявляет — FExecuteAction Delegate = bInIsPushing ? FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction, InPackageNames, ClientAddress.ToString()) : FExecuteAction::CreateStatic(&FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction, InPackageNames, ClientAddress.ToString());
589   Объявляет — bool bIsValidConnection = Connection.State == EStormSyncConnectedDeviceState::State_Active;
590   Если (bInIsPushing && !Connection.bIsServerRunning)
593     Записывает в bIsValidConnection значение false
596   Вызывает InMenuBuilder.AddMenuEntry( LabelText, LabelTooltip, FSlateIcon(), FUIAction( MoveTemp(Delegate), FCanExecuteAction::CreateLambda([bIsValidConnection]() { return bIsValidConnection; }) ) )
```

<a id="sym-905980"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries::__anon0a06f5880902

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 543 · function

```
FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries::__anon0a06f5880902()
```

Лямбда AST · строки 543–543

```
543 Захват лямбды — []
543 Возвращает false
```

<a id="sym-905981"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries::__anon0a06f5880a02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 602 · function

```
FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuEntries::__anon0a06f5880a02()
```

Лямбда AST · строки 602–602

```
602 Захват лямбды — [bIsValidConnection]
602 Возвращает bIsValidConnection
```

<a id="sym-905982"></a>

## FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 608 · function

```
void FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction(TArray<FName> InPackageNames)
```

AST · строки 608–620

```
610 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecuteSyncAssetsAction - Package names %d", InPackageNames.Num())
611 Перебор — for (FName PackageName : InPackageNames)
613   Вызывает UE_LOGF(LogStormSyncEditor, Display, "\t- Package name: %ls", *PackageName.ToString())
618 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
619 Вызывает IStormSyncTransportClientModule::Get().SynchronizePackages(PackageDescriptor, InPackageNames)
```

<a id="sym-905983"></a>

## FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 622 · function

```
void FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction(TArray<FName> InPackageNames,FString InMessageAddressId)
```

AST с фрагментами · строки 622–656

```
624 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction to %ls - Package names %d", *InMessageAddressId, InPackageNames.Num())
626 Объявляет — FMessageAddress RemoteMessageAddress;
627 Если (!FMessageAddress::Parse(InMessageAddressId, RemoteMessageAddress))
629   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction to %ls - Unable to parse into a Message Address", *InMessageAddressId)
630   Завершает вызов без значения
637 Вызывает UStormSyncNotificationSubsystem::Get().NewPage(LOCTEXT("Push_Page_Label", "Push Packages"))
639 Вызывает UStormSyncNotificationSubsystem::Get().Info(FText::Format( LOCTEXT("Start_PushAssets", "Pushing {0} package names to {1} ..."), FText::AsNumber(InPackageNames.Num()), // TODO: Display remote in a user friendly way FText::FromString(InMessageAddressId) ))
647 Объявляет — const FOnStormSyncPushComplete Delegate = FOnStormSyncPushComplete::CreateLambda([](const TSharedPtr<FStormSyncTransportPushResponse>& Response) { check(Response.IsValid()) UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction - Got a response: %ls", *Response->ToString()); UStormSyncNotificationSubsystem::Get().HandlePushResponse(Response); });
654 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
655 Вызывает IStormSyncTransportClientModule::Get().PushPackages(PackageDescriptor, InPackageNames, RemoteMessageAddress, Delegate)
```

<a id="sym-905984"></a>

## FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction::__anon0a06f5880b02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 648 · function

```
FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction::__anon0a06f5880b02(const TSharedPtr<FStormSyncTransportPushResponse>& Response)
```

Лямбда AST с фрагментами · строки 648–652

```
647 Захват лямбды — []
649 Вызывает check(Response.IsValid())
650 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePushAssetsAction - Got a response: %ls", *Response->ToString())
651 Вызывает UStormSyncNotificationSubsystem::Get().HandlePushResponse(Response)
```

<a id="sym-905985"></a>

## FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 658 · function

```
void FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction(TArray<FName> InPackageNames,FString InMessageAddressId)
```

AST с фрагментами · строки 658–692

```
660 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction to %ls - Package names %d", *InMessageAddressId, InPackageNames.Num())
662 Объявляет — FMessageAddress RemoteMessageAddress;
663 Если (!FMessageAddress::Parse(InMessageAddressId, RemoteMessageAddress))
665   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction to %ls - Unable to parse into a Message Address", *InMessageAddressId)
666   Завершает вызов без значения
673 Вызывает UStormSyncNotificationSubsystem::Get().NewPage(LOCTEXT("Pull_Page_Label", "Pull Packages"))
675 Вызывает UStormSyncNotificationSubsystem::Get().Info(FText::Format( LOCTEXT("Start_PullAssets", "Pulling {0} package names from {1} ..."), FText::AsNumber(InPackageNames.Num()), // TODO: Display remote in a user friendly way FText::FromString(InMessageAddressId) ))
683 Объявляет — const FOnStormSyncPullComplete Delegate = FOnStormSyncPullComplete::CreateLambda([](const TSharedPtr<FStormSyncTransportPullResponse>& Response) { check(Response.IsValid()) UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction - Got a response: %ls", *Response->ToString()); UStormSyncNotificationSubsystem::Get().HandlePullResponse(Response); });
690 Объявляет — const FStormSyncPackageDescriptor PackageDescriptor;
691 Вызывает IStormSyncTransportClientModule::Get().PullPackages(PackageDescriptor, InPackageNames, RemoteMessageAddress, Delegate)
```

<a id="sym-905986"></a>

## FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction::__anon0a06f5880c02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 684 · function

```
FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction::__anon0a06f5880c02(const TSharedPtr<FStormSyncTransportPullResponse>& Response)
```

Лямбда AST с фрагментами · строки 684–688

```
683 Захват лямбды — []
685 Вызывает check(Response.IsValid())
686 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecutePullAssetsAction - Got a response: %ls", *Response->ToString())
687 Вызывает UStormSyncNotificationSubsystem::Get().HandlePullResponse(Response)
```

<a id="sym-905987"></a>

## FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 694 · function

```
void FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction(const TArray<FName> InPackageNames,const FString InMessageAddressId)
```

AST · строки 694–714

```
696 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction to %ls - Package names %d", *InMessageAddressId, InPackageNames.Num())
698 Объявляет — FMessageAddress RemoteAddress;
699 Если (!FMessageAddress::Parse(InMessageAddressId, RemoteAddress))
701   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction to %ls - Unable to parse into a Message Address", *InMessageAddressId)
702   Завершает вызов без значения
705 Объявляет — const FOnStormSyncRequestStatusComplete DoneDelegate = FOnStormSyncRequestStatusComplete::CreateLambda([](const TSharedPtr<FStormSyncTransportStatusResponse>& Response) { UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction - Received response! %ls", *Response->ToString()); // Prompt the user displaying all assets that are going to be migrated SStormSyncStatusWidget::OpenDialog(Response.ToSharedRef()); });
713 Вызывает IStormSyncTransportClientModule::Get().RequestPackagesStatus(RemoteAddress, InPackageNames, DoneDelegate)
```

<a id="sym-905988"></a>

## FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction::__anon0a06f5880d02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 706 · function

```
FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction::__anon0a06f5880d02(const TSharedPtr<FStormSyncTransportStatusResponse>& Response)
```

Лямбда AST · строки 706–711

```
705 Захват лямбды — []
707 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecuteCompareWithAction - Received response! %ls", *Response->ToString())
710 Вызывает SStormSyncStatusWidget::OpenDialog(Response.ToSharedRef())
```

<a id="sym-905989"></a>

## FStormSyncAssetFolderContextMenu::ExecuteExportAction

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 716 · function

```
void FStormSyncAssetFolderContextMenu::ExecuteExportAction(const TArray<FName> InPackageNames)
```

AST · строки 716–770

```
718 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::ExecuteExportAction - Package names %d", InPackageNames.Num())
721 Объявляет — TArray<FName> AllPackageNamesToMove;
723 Объявляет — FScopedSlowTask SlowTask(InPackageNames.Num(), LOCTEXT("MigratePackages_GatheringDependencies", "Gathering Dependencies..."));
724 Вызывает SlowTask.MakeDialog()
726 Вызывает SlowTask.EnterProgressFrame()
728 Объявляет — FText ErrorText;
729 Если (!FStormSyncCoreUtils::GetDependenciesForPackages(InPackageNames, AllPackageNamesToMove, ErrorText))
731   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::ExecuteExportAction - Failed to gather dependencies: %ls", *ErrorText.ToString())
732   Вызывает WarnOnInvalidPackages(InPackageNames, LOCTEXT("Export_Warning_Notify_Heading", "Some files are invalid (not existing on disk)"))
733   Завершает вызов без значения
738 Объявляет — TArray<FName> FilteredPackageNames;
741 Если (GetDefault<UStormSyncCoreSettings>()->bFilterInvalidReferences)
744   Записывает в FilteredPackageNames значение AllPackageNamesToMove.FilterByPredicate([](const FName& PackageName) { return FPackageName::DoesPackageExist(PackageName.ToString()); })
749 Иначе
751   Записывает в FilteredPackageNames значение AllPackageNamesToMove
754   Вызывает WarnOnInvalidPackages(AllPackageNamesToMove, LOCTEXT("Export_Warning_Notify_Heading", "Some files are invalid (not existing on disk)"))
758 Если (FilteredPackageNames.Num() == 0)
760   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("ExportAs_NoFilesToSave", "No files were found to export"))
761   Завершает вызов без значения
765 Вызывает SStormSyncExportWizard::OpenWizard( InPackageNames, FilteredPackageNames, SStormSyncExportWizard::FOnExportWizardCompleted::CreateStatic(&FStormSyncAssetFolderContextMenu::OnExportWizardCompleted) )
```

<a id="sym-905990"></a>

## FStormSyncAssetFolderContextMenu::ExecuteExportAction::__anon0a06f5880e02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 745 · function

```
FStormSyncAssetFolderContextMenu::ExecuteExportAction::__anon0a06f5880e02(const FName& PackageName)
```

Лямбда AST · строки 745–747

```
744 Захват лямбды — []
746 Возвращает FPackageName::DoesPackageExist(PackageName.ToString())
```

<a id="sym-905991"></a>

## FStormSyncAssetFolderContextMenu::OnExportWizardCompleted

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 772 · function

```
void FStormSyncAssetFolderContextMenu::OnExportWizardCompleted(const TArray<FName> & InPackageNames,const FString & InFilepath)
```

AST · строки 772–845

```
775 Объявляет — const FText ErrorHeadingText = LOCTEXT("Export_Error_Notify_Heading", "Error during export, some files were invalid (not existing on disk)");
776 Если (!WarnOnInvalidPackages(InPackageNames, ErrorHeadingText, FAppStyle::GetBrush(TEXT("AssetEditor.CompileStatus.Overlay.Error"))))
778   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - Some files are invalid, preventing export.")
782   Завершает вызов без значения
787 Объявляет — FScopedSlowTask SlowTask(InPackageNames.Num(), LOCTEXT("ExportPackages_CreatingBuffer", "Creating Buffer..."));
788 Вызывает SlowTask.MakeDialog()
790 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*InFilepath));
791 Если (!FileWriter.IsValid())
793   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - Error creating file writer")
794   Завершает вызов без значения
797 Объявляет — const FStormSyncCoreUtils::FOnFileAdded Delegate = FStormSyncCoreUtils::FOnFileAdded::CreateLambda([&SlowTask](const FStormSyncFileDependency& FileDependency) { SlowTask.EnterProgressFrame(); });
802 Объявляет — FText ErrorText;
803 Объявляет — TArray<FStormSyncFileDependency> PackedFiles;
804 Если (!FStormSyncCoreUtils::CreatePakBuffer(InPackageNames, *FileWriter, ErrorText, Delegate))
806   Вызывает FileWriter.Reset()
807   Вызывает IFileManager::Get().Delete(*InFilepath)
808   Вызывает UE_LOGF(LogStormSyncEditor, Error, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - CreatePakBuffer Error: %ls", *ErrorText.ToString())
809   Завершает вызов без значения
814 Вызывает UE_LOGF(LogStormSyncEditor, Display, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - Created file %ls", *InFilepath)
816 Объявляет — const FString DirectoryPath = FPaths::GetPath(InFilepath);
817 Объявляет — const FString BaseFilename = FPaths::GetBaseFilename(InFilepath);
818 Объявляет — const FString AbsolutePath = FPaths::ConvertRelativePathToFull(DirectoryPath) / TEXT("");
820 Объявляет — const FText InfoText = FText::Format(LOCTEXT("Notification_SavedPak", "Created archive \"{0}.spak\"\nin {1}"), FText::FromString(BaseFilename), FText::FromString(AbsolutePath));
821 Объявляет — FNotificationInfo Info = FNotificationInfo(InfoText);
822 Записывает в Info.ExpireDuration значение 5.0f
823 Записывает в Info.FadeInDuration значение 0.2f
824 Записывает в Info.FadeOutDuration значение 1.0f
825 Записывает в Info.bFireAndForget значение false
826 Записывает в Info.bAllowThrottleWhenFrameRateIsLow значение false
828 Записывает в Info.Hyperlink значение FSimpleDelegate::CreateLambda([AbsolutePath]() { const FString HyperlinkTarget = TEXT("file://") / AbsolutePath; UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - Clicked on \"Open Folder\" link with Directory: %ls (HyperlinkTarget: %ls)", *AbsolutePath, *HyperlinkTarget ); FPlatformProcess::LaunchURL(*HyperlinkTarget, nullptr, nullptr); })
841 Записывает в Info.HyperlinkText значение LOCTEXT("Notification_OpenFolder", "Open Folder")
843 Объявляет — const TSharedPtr<SNotificationItem> Notification = UStormSyncNotificationSubsystem::Get().AddSimpleNotification(Info);
844 Вызывает Notification->ExpireAndFadeout()
```

<a id="sym-905992"></a>

## FStormSyncAssetFolderContextMenu::OnExportWizardCompleted::__anon0a06f5880f02

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 798 · function

```
FStormSyncAssetFolderContextMenu::OnExportWizardCompleted::__anon0a06f5880f02(const FStormSyncFileDependency& FileDependency)
```

Лямбда AST · строки 798–800

```
797 Захват лямбды — [&SlowTask]
799 Вызывает SlowTask.EnterProgressFrame()
```

<a id="sym-905993"></a>

## FStormSyncAssetFolderContextMenu::OnExportWizardCompleted::__anon0a06f5881002

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 829 · function

```
FStormSyncAssetFolderContextMenu::OnExportWizardCompleted::__anon0a06f5881002()
```

Лямбда AST · строки 829–839

```
828 Захват лямбды — [AbsolutePath]
830 Объявляет — const FString HyperlinkTarget = TEXT("file://") / AbsolutePath;
831 Вызывает UE_LOGF(LogStormSyncEditor, Verbose, "FStormSyncAssetFolderContextMenu::OnExportWizardCompleted - Clicked on \"Open Folder\" link with Directory: %ls (HyperlinkTarget: %ls)", *AbsolutePath, *HyperlinkTarget )
838 Вызывает FPlatformProcess::LaunchURL(*HyperlinkTarget, nullptr, nullptr)
```

<a id="sym-905994"></a>

## FStormSyncAssetFolderContextMenu::WarnOnInvalidPackages

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 847 · function

```
bool FStormSyncAssetFolderContextMenu::WarnOnInvalidPackages(const TArray<FName> & InPackageNames,const FText & InHeadingText,const FSlateBrush * InBrush)
```

AST · строки 847–882

```
849 Объявляет — TArray<FString> ErrorMessages;
850 Перебор — for (const FName& PackageName : InPackageNames)
852   Если (!FPackageName::DoesPackageExist(PackageName.ToString()))
854     Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("Export_InvalidFile", "{0} does not exist on disk"), FText::FromName(PackageName));
855     Вызывает ErrorMessages.Add(ErrorMessage.ToString())
859 Если (!ErrorMessages.IsEmpty())
861   Объявляет — const FString ErrorsFileList = TEXT("- ") + FString::Join(ErrorMessages, TEXT("\n- "));
863   Объявляет — const FText NotificationText = FText::Format( LOCTEXT("Export_Error_Notify_Format", "{0}:\n\n{1}"), InHeadingText, FText::FromString(ErrorsFileList) );
869   Вызывает UE_LOGF(LogStormSyncEditor, Warning, "FStormSyncAssetFolderContextMenu::WarnOnInvalidPackages - %ls", *NotificationText.ToString())
871   Объявляет — FNotificationInfo NotifyInfo(NotificationText);
872   Записывает в NotifyInfo.WidthOverride значение 480.f
873   Записывает в NotifyInfo.ExpireDuration значение 5.0f
874   Записывает в NotifyInfo.FadeInDuration значение 0.2f
875   Записывает в NotifyInfo.FadeOutDuration значение 1.0f
876   Записывает в NotifyInfo.Image значение InBrush != nullptr ? InBrush : FAppStyle::GetBrush(TEXT("AssetEditor.CompileStatus.Overlay.Warning"))
878   Вызывает UStormSyncNotificationSubsystem::Get().AddSimpleNotification(NotifyInfo)
881 Возвращает ErrorMessages.IsEmpty()
```

<a id="sym-905995"></a>

## FStormSyncAssetFolderContextMenu::GetEntryTooltipForRemote

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.cpp, строка 884 · function

```
FText FStormSyncAssetFolderContextMenu::GetEntryTooltipForRemote(const FMessageAddress & InRemoteAddress,const FStormSyncConnectedDevice & InConnection)
```

AST · строки 884–898

```
886 Возвращает FText::FromString(FString::Printf( TEXT("State: %s\nAddress ID: %s\nServer State: %s\nStorm Sync Server Address ID: %s,\nStorm Sync Client Address ID: %s,\nHostname: %s\nInstance Type: %s\nProject Name: %s\nProject Directory: %s"), *UEnum::GetValueAsString(InConnection.State), *InRemoteAddress.ToString(), InConnection.bIsServerRunning ? TEXT("Running") : TEXT("Stopped"), *InConnection.StormSyncServerAddressId, *InConnection.StormSyncClientAddressId, *InConnection.HostName, *UEnum::GetValueAsString(InConnection.InstanceType), *InConnection.ProjectName, *InConnection.ProjectDir ))
```

<a id="sym-905996"></a>

## FStormSyncAssetFolderContextMenu::Initialize

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 17 · prototype

```
void FStormSyncAssetFolderContextMenu::Initialize()
```

[Разбор связанной реализации](symbols-0906.md#sym-905956)

<a id="sym-905997"></a>

## FStormSyncAssetFolderContextMenu::Shutdown

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 18 · prototype

```
void FStormSyncAssetFolderContextMenu::Shutdown()
```

[Разбор связанной реализации](symbols-0906.md#sym-905957)

<a id="sym-905998"></a>

## FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 29 · prototype

```
void FStormSyncAssetFolderContextMenu::BuildPushAssetsMenuSection(FMenuBuilder & InMenuBuilder,const TArray<FName> InPackageNames,const bool bInIsPushing)
```

[Разбор связанной реализации](symbols-0906.md#sym-905958)

Комментарий исходника

```
Submenu extension delegate to build submenu for Push and Pull actions

This will create a new section and forward entries building to `BuildPushAssetsMenuEntries`

@param InMenuBuilder Instance of MenuBuilder provided by the top level menu extension
@param InPackageNames List of package names built from the selected assets (FAssetData) menu extensions provides
@param bInIsPushing Whether the delegate should build the submenu for Push (true) or Pull (false) action
```

<a id="sym-905999"></a>

## FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 37 · prototype

```
void FStormSyncAssetFolderContextMenu::BuildCompareWithMenuSection(FMenuBuilder & MenuBuilder,TArray<FName> InPackageNames) const
```

[Разбор связанной реализации](symbols-0906.md#sym-905959)

Комментарий исходника

```
Submenu extension delegate to build submenu for compare actions

@param MenuBuilder Instance of MenuBuilder provided by the top level menu extension
@param InPackageNames List of package names built from the selected assets (FAssetData) menu extensions provides
```

<a id="sym-906000"></a>

## FStormSyncAssetFolderContextMenu::GetDirtyAssets

Plugins/VirtualProduction/StormSync/Source/StormSyncEditor/Private/ContextMenu/StormSyncAssetFolderContextMenu.h, строка 46 · prototype

```
TArray<FAssetData> FStormSyncAssetFolderContextMenu::GetDirtyAssets(const TArray<FName> & InPackageNames)
```

[Разбор связанной реализации](symbols-0906.md#sym-905961)

Комментарий исходника

```
Static helper to check if a set of PackageNames contains any unsaved (dirty) assets

@param InPackageNames List of package names to check for dirty state

@return List of FAssetData with assets in dirty states, empty list otherwise
```

