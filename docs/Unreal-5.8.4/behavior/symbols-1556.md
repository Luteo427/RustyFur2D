# Записи 1555001–1556000

[По модулям](README.md) · [Предыдущий том](symbols-1555.md) · [Следующий том](symbols-1557.md)

<a id="sym-1555001"></a>

## SDockingArea::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 58 · function

```
void SDockingArea::Construct(const FArguments & InArgs,const TSharedRef<FTabManager> & InTabManager,const TSharedRef<FTabManager::FArea> & PersistentNode)
```

AST · строки 58–221

```
60 Записывает в MyTabManager значение InTabManager
61 Вызывает InTabManager->GetPrivateApi().OnDockAreaCreated( SharedThis(this) )
63 Записывает в bManageParentWindow значение InArgs._ShouldManageParentWindow
64 Записывает в bIsOverlayVisible значение false
66 Записывает в bIsCenterTargetVisible значение false
68 Объявляет — const TAttribute<EVisibility> TargetCrossVisibility = TAttribute<EVisibility>(SharedThis(this), &SDockingArea::TargetCrossVisibility);
69 Объявляет — const TAttribute<EVisibility> TargetCrossCenterVisibility = TAttribute<EVisibility>(SharedThis(this), &SDockingArea::TargetCrossCenterVisibility);
71 Объявляет — const TSharedRef<SOverlay> SidebarDrawersOverlay = SNew(SOverlay);
73 Объявляет — TSharedRef<SWidget> NoOpenTabsWidget = SNew(SHorizontalBox) .Visibility_Lambda([this]() { // This text is visible when we have no child tabs return GetNumTabs() == 0 ? EVisibility::Visible : EVisibility::Collapsed; }) +SHorizontalBox::Slot() .FillWidth(1.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("NoTabsDockedText", "This asset editor has no docked tabs.")) .TextStyle( FAppStyle::Get(), "HintText") ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(FAppStyle::GetBrush("Icons.Help")) .ToolTipText(LOCTEXT("NoTabsDockedTooltip", "To recover your tabs, you can reopen them from the Window menu, or drag and drop them back from floating windows.\n" "You can also reset your editor layout completely from the Window > Load Layout menu, but this affects all editor windows.")) ];
104 Операция — this->ChildSlot [ SNew(SOverlay) .Visibility( EVisibility::SelfHitTestInvisible ) +SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(LeftSidebar, STabSidebar, SidebarDrawersOverlay) .Location(ESidebarLocation::Left) .Visibility(EVisibility::Collapsed) ] + SHorizontalBox::Slot() [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(Splitter, SSplitter) .Orientation(PersistentNode->GetOrientation()) ] +SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ NoOpenTabsWidget ] ] +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(RightSidebar, STabSidebar, SidebarDrawersOverlay) .Location(ESidebarLocation::Right) .Visibility(EVisibility::Collapsed) ] ] + SOverlay::Slot() // Houses the minimize, maximize, restore, and icon .Expose(WindowControlsArea) .HAlign(HAlign_Fill) .VAlign(VAlign_Top) +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Fill) [ SNew(SDockingTarget) .Visibility(TargetCrossVisibility) .OwnerNode( SharedThis(this) ) .DockDirection( SDockingNode::LeftOf ) ] +SOverlay::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SNew(SDockingTarget) .Visibility(TargetCrossVisibility) .OwnerNode( SharedThis(this) ) .DockDirection( SDockingNode::RightOf ) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Top) [ SNew(SDockingTarget) .Visibility(TargetCrossVisibility) .OwnerNode( SharedThis(this) ) .DockDirection( SDockingNode::Above ) ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) [ SNew(SDockingTarget) .Visibility(TargetCrossVisibility) .OwnerNode( SharedThis(this) ) .DockDirection( SDockingNode::Below ) ] +SOverlay::Slot() [ SNew(SDockingTarget) .Visibility(TargetCrossCenterVisibility) .OwnerNode( SharedThis(this) ) .DockDirection( SDockingNode::Center ) ] +SOverlay::Slot() [ SidebarDrawersOverlay ] ]
200 Записывает в bCleanUpUponTabRelocation значение false
203 Если (InArgs._ParentWindow.IsValid())
205   Вызывает SetParentWindow(InArgs._ParentWindow.ToSharedRef())
210 Если ( InArgs._InitialContent.IsValid() )
212   Вызывает AddChildNode( InArgs._InitialContent.ToSharedRef() )
215 Перебор — for (const FTabManager::FPanelDrawerTab& InactivePanelDrawerTab : PersistentNode->GetPanelDrawerInactiveTabs())
217   Объявляет — TSharedRef<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = MakeShared<UE::Slate::Private::FPanelDrawerData>();
218   Записывает в PanelDrawerData->Size значение InactivePanelDrawerTab.Size
219   Вызывает InactivePanelDrawerTabs.Add(InactivePanelDrawerTab.TabId, MoveTemp(PanelDrawerData))
```

<a id="sym-1555002"></a>

## SDockingArea::Construct::__anon431d51510102

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 76 · function

```
SDockingArea::Construct::__anon431d51510102()
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [this]
78 Возвращает GetNumTabs() == 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1555003"></a>

## SDockingArea::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 223 · function

```
void SDockingArea::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 223–234

```
225 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
226 Если ( DragDropOperation.IsValid() )
228   Если ( DragDropOperation->CanDockInNode(SharedThis(this), FDockingDragOperation::DockingViaTarget) )
230     Вызывает ShowCross()
```

<a id="sym-1555004"></a>

## SDockingArea::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 236 · function

```
void SDockingArea::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 236–242

```
238 Если ( DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid() )
240   Вызывает HideCross()
```

<a id="sym-1555005"></a>

## SDockingArea::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 244 · function

```
FReply SDockingArea::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 244–252

```
246 Если ( DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid() )
248   Вызывает HideCross()
251 Возвращает FReply::Unhandled()
```

<a id="sym-1555006"></a>

## SDockingArea::OnUserAttemptingDock

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 254 · function

```
FReply SDockingArea::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

AST · строки 254–278

```
256 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
257 Если ( DragDropOperation.IsValid() )
259   Если (Direction == Center)
263     Объявляет — TSharedRef<SDockingTabStack> NewStack = SNew(SDockingTabStack, FTabManager::NewStack());
264     Вызывает AddChildNode( NewStack )
265     Вызывает NewStack->OpenTab( DragDropOperation->GetTabBeingDragged().ToSharedRef() )
267   Иначе
269     Вызывает DockFromOutside( Direction, DragDropEvent )
272   Возвращает FReply::Handled()
274 Иначе
276   Возвращает FReply::Unhandled()
```

<a id="sym-1555007"></a>

## SDockingArea::OnTabFoundNewHome

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 280 · function

```
void SDockingArea::OnTabFoundNewHome(const TSharedRef<SDockTab> & RelocatedTab,const TSharedRef<SWindow> & NewOwnerWindow)
```

AST · строки 280–292

```
282 Вызывает HideCross()
286 Объявляет — TSharedPtr<SWindow> ParentWindow = GetParentWindow();
287 Если (ParentWindow.IsValid() && bManageParentWindow && bCleanUpUponTabRelocation && ParentWindow != NewOwnerWindow)
289   Вызывает ParentWindow->SetRequestDestroyWindowOverride( FRequestDestroyWindowOverride() )
290   Вызывает ParentWindow->RequestDestroyWindow()
```

<a id="sym-1555008"></a>

## SDockingArea::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 294 · function

```
TSharedPtr<SDockingArea> SDockingArea::GetDockArea()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает SharedThis(this)
```

<a id="sym-1555009"></a>

## SDockingArea::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 299 · function

```
TSharedPtr<const SDockingArea> SDockingArea::GetDockArea() const
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает SharedThis(this)
```

<a id="sym-1555010"></a>

## SDockingArea::GetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 304 · function

```
TSharedPtr<SWindow> SDockingArea::GetParentWindow() const
```

AST · строки 304–307

```
306 Возвращает ParentWindowPtr.IsValid() ? ParentWindowPtr.Pin() : TSharedPtr<SWindow>()
```

<a id="sym-1555011"></a>

## SDockingArea::ShowCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 309 · function

```
void SDockingArea::ShowCross()
```

Выполняет присваивание bIsOverlayVisible из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в bIsOverlayVisible значение true
```

<a id="sym-1555012"></a>

## SDockingArea::HideCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 314 · function

```
void SDockingArea::HideCross()
```

Выполняет присваивание bIsOverlayVisible из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 314–317

```
316 Записывает в bIsOverlayVisible значение false
```

<a id="sym-1555013"></a>

## SDockingArea::CleanUp

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 319 · function

```
void SDockingArea::CleanUp(ELayoutModification RemovalMethod)
```

AST · строки 319–354

```
321 Объявляет — const ECleanupRetVal CleanupResult = CleanUpNodes();
323 Если ( CleanupResult != VisibleTabsUnderNode )
325   Записывает в bIsCenterTargetVisible значение true
327   Объявляет — TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin();
328   Если ( bManageParentWindow && ParentWindow.IsValid() )
330     Если (RemovalMethod == TabRemoval_Closed)
332       Вызывает MyTabManager.Pin()->GetPrivateApi().OnDockAreaClosing( SharedThis(this) )
333       Вызывает ParentWindow->RequestDestroyWindow()
335     Иначе
335       Если ( RemovalMethod == TabRemoval_DraggedOut )
339         Записывает в bCleanUpUponTabRelocation значение true
340         Вызывает ParentWindow->HideWindow()
341         Вызывает MyTabManager.Pin()->GetPrivateApi().OnDockAreaClosing( SharedThis(this) )
345 Иначе
347   Записывает в bIsCenterTargetVisible значение false
353 Вызывает UpdateWindowChromeAndSidebar()
```

<a id="sym-1555014"></a>

## SDockingArea::SetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 356 · function

```
void SDockingArea::SetParentWindow(const TSharedRef<SWindow> & NewParentWindow)
```

AST · строки 356–383

```
358 Если ( bManageParentWindow )
360   Вызывает NewParentWindow->SetRequestDestroyWindowOverride( FRequestDestroyWindowOverride::CreateSP( this, &SDockingArea::OnOwningWindowBeingDestroyed ) )
365 Объявляет — TSharedPtr<IWindowTitleBar> TitleBar;
367 Объявляет — FWindowTitleBarArgs Args(NewParentWindow);
368 Записывает в Args.CenterContent значение SNullWidget::NullWidget
369 Записывает в Args.CenterContentAlignment значение HAlign_Fill
370 Записывает в Args.CloseButtonToolTipText значение NewParentWindow->GetWindowCloseButtonToolTipText()
372 Объявляет — TSharedRef<SWidget> TitleBarWidget = FSlateApplication::Get().MakeWindowTitleBar(Args, TitleBar);
373 Операция — (*WindowControlsArea) [ TitleBarWidget ]
378 Вызывает NewParentWindow->SetTitleBar(TitleBar)
381 Записывает в ParentWindowPtr значение NewParentWindow
382 Вызывает NewParentWindow->GetOnWindowActivatedEvent().AddSP(this, &SDockingArea::OnOwningWindowActivated)
```

<a id="sym-1555015"></a>

## SDockingArea::GatherPersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 385 · function

```
TSharedPtr<FTabManager::FLayoutNode> SDockingArea::GatherPersistentLayout() const
```

AST · строки 385–470

```
388 Объявляет — bool bHaveLayoutData = false;
390 Объявляет — TSharedPtr<FTabManager::FArea> PersistentNode;
392 Объявляет — TSharedPtr<SWindow> ParentWindow = ParentWindowPtr.Pin();
393 Если ( ParentWindow.IsValid() && bManageParentWindow )
395   Вызывает UE::Slate::Private::SetAreaNodeWindowPlacementValues(PersistentNode, *ParentWindow.Get())
397 Иначе
401   Записывает в PersistentNode значение FTabManager::NewPrimaryArea()
402   Записывает в bHaveLayoutData значение true
405 Вызывает PersistentNode->SetOrientation( this->GetOrientation() )
407 Цикл — for (int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex)
409   Объявляет — TSharedPtr<FTabManager::FLayoutNode> PersistentChild = Children[ChildIndex]->GatherPersistentLayout();
410   Если ( PersistentChild.IsValid() )
412     Записывает в bHaveLayoutData значение true
413     Вызывает PersistentNode->Split( PersistentChild.ToSharedRef() )
419 Объявляет — FTabManager::FPanelDrawerTab PanelDrawerTab;
420 Если (const TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
422   Если (const TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData())
424     Если (PanelDrawerData->HostedTab)
427       Объявляет — ETabRole HostedTabRole = PanelDrawerData->HostedTab->GetTabRole();
428       Если ((HostedTabRole == ETabRole::NomadTab && GetParentWindow()) || (HostedTabRole != ETabRole::NomadTab && !GetParentWindow()))
431         Записывает в PanelDrawerTab.TabId значение PanelDrawerData->HostedTab->GetLayoutIdentifier()
432         Объявляет — const FTabManager::FPanelDrawerSize& Size = PanelDrawerData->Size;
433         Записывает в PanelDrawerTab.Size значение Size
439 Если (PanelDrawerTab.TabId.TabType.IsNone())
441   Если (HiddenPanelDrawerTabToReopenOnRestore && HiddenPanelDrawerTabToReopenOnRestore->HostedTab)
443     Записывает в PanelDrawerTab.TabId значение HiddenPanelDrawerTabToReopenOnRestore->HostedTab->GetLayoutIdentifier()
444     Объявляет — const FTabManager::FPanelDrawerSize& Size = HiddenPanelDrawerTabToReopenOnRestore->Size;
445     Записывает в PanelDrawerTab.Size значение Size
449 Если (!PanelDrawerTab.TabId.TabType.IsNone())
451   Вызывает PersistentNode->SetPanelDrawerActiveTab(MoveTemp(PanelDrawerTab))
455 Перебор — for (const TPair<FTabId, TSharedPtr<UE::Slate::Private::FPanelDrawerData>>& Pair : InactivePanelDrawerTabs)
457   Объявляет — FTabManager::FPanelDrawerTab PanelDrawerTab;
458   Записывает в PanelDrawerTab.TabId значение Pair.Key
459   Объявляет — const FTabManager::FPanelDrawerSize& Size = Pair.Value->Size;
460   Записывает в PanelDrawerTab.Size значение Size
461   Вызывает PersistentNode->AddPanelDrawerInactiveTab(MoveTemp(PanelDrawerTab))
464 Если ( !bHaveLayoutData )
466   Вызывает PersistentNode.Reset()
469 Возвращает PersistentNode
```

<a id="sym-1555016"></a>

## SDockingArea::GetTabManager

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 472 · function

```
TSharedRef<FTabManager> SDockingArea::GetTabManager() const
```

AST · строки 472–475

```
474 Возвращает MyTabManager.Pin().ToSharedRef()
```

<a id="sym-1555017"></a>

## SDockingArea::AddTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 477 · function

```
ESidebarLocation SDockingArea::AddTabToSidebar(TSharedRef<SDockTab> TabToAdd)
```

AST · строки 477–534

```
479 Объявляет — ESidebarLocation Location = ESidebarLocation::None;
481 Если (ensure(bCanHaveSidebar))
484   Объявляет — FSlateRect AreaRect = GetPaintSpaceGeometry().GetLayoutBoundingRect();
485   Объявляет — FSlateRect LeftRect = FSlateRect(AreaRect.Left, AreaRect.Top, AreaRect.Right / 2, AreaRect.Bottom);
486   Объявляет — FSlateRect RightRect = FSlateRect(AreaRect.Right / 2, AreaRect.Top, AreaRect.Right, AreaRect.Bottom);
488   Объявляет — FSlateRect TabRect = TabToAdd->GetPaintSpaceGeometry().GetLayoutBoundingRect();
490   Объявляет — bool bOverlapsLeft = false;
491   Объявляет — FSlateRect LeftOverlap = LeftRect.IntersectionWith(TabRect, bOverlapsLeft);
493   Объявляет — bool bOverlapsRight = false;
494   Объявляет — FSlateRect RightOverlap = RightRect.IntersectionWith(TabRect, bOverlapsRight);
496   Если (bOverlapsLeft && bOverlapsRight)
498     Если (LeftOverlap.GetArea() > RightOverlap.GetArea())
501       Записывает в Location значение ESidebarLocation::Left
503     Иначе
506       Записывает в Location значение ESidebarLocation::Right
509   Иначе
509     Если (bOverlapsLeft)
512       Записывает в Location значение ESidebarLocation::Left
514     Иначе
516       Вызывает ensure(bOverlapsRight)
518       Записывает в Location значение ESidebarLocation::Right
521   Если (Location == ESidebarLocation::Left)
523     Вызывает LeftSidebar->AddTab(TabToAdd)
525   Иначе
527     Вызывает RightSidebar->AddTab(TabToAdd)
532 Возвращает Location
```

<a id="sym-1555018"></a>

## SDockingArea::RestoreTabFromSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 536 · function

```
bool SDockingArea::RestoreTabFromSidebar(TSharedRef<SDockTab> TabToRemove)
```

AST · строки 536–539

```
538 Возвращает LeftSidebar->RestoreTab(TabToRemove) || RightSidebar->RestoreTab(TabToRemove)
```

<a id="sym-1555019"></a>

## SDockingArea::IsTabInSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 541 · function

```
bool SDockingArea::IsTabInSidebar(TSharedRef<SDockTab> Tab) const
```

AST · строки 541–544

```
543 Возвращает LeftSidebar->ContainsTab(Tab) || RightSidebar->ContainsTab(Tab)
```

<a id="sym-1555020"></a>

## SDockingArea::RemoveTabFromSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 546 · function

```
bool SDockingArea::RemoveTabFromSidebar(TSharedRef<SDockTab> Tab)
```

AST · строки 546–549

```
548 Возвращает LeftSidebar->RemoveTab(Tab) || RightSidebar->RemoveTab(Tab)
```

<a id="sym-1555021"></a>

## SDockingArea::TryOpenSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 551 · function

```
bool SDockingArea::TryOpenSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

AST · строки 551–554

```
553 Возвращает LeftSidebar->TryOpenSidebarDrawer(TabToModify) || RightSidebar->TryOpenSidebarDrawer(TabToModify)
```

<a id="sym-1555022"></a>

## SDockingArea::TryDismissSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 556 · function

```
bool SDockingArea::TryDismissSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

AST · строки 556–559

```
558 Возвращает LeftSidebar->TryDismissSidebarDrawer(TabToModify) || RightSidebar->TryDismissSidebarDrawer(TabToModify)
```

<a id="sym-1555023"></a>

## SDockingArea::TryToggleSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 561 · function

```
bool SDockingArea::TryToggleSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

AST · строки 561–564

```
563 Возвращает LeftSidebar->TryToggleSidebarDrawer(TabToModify) || RightSidebar->TryToggleSidebarDrawer(TabToModify)
```

<a id="sym-1555024"></a>

## SDockingArea::AddSidebarTabsFromRestoredLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 566 · function

```
void SDockingArea::AddSidebarTabsFromRestoredLayout(const FSidebarTabLists & SidebarTabs)
```

AST · строки 566–577

```
568 Перебор — for (const TSharedRef<SDockTab>& Tab : SidebarTabs.LeftSidebarTabs)
570   Вызывает LeftSidebar->AddTab(Tab)
573 Перебор — for (const TSharedRef<SDockTab>& Tab : SidebarTabs.RightSidebarTabs)
575   Вызывает RightSidebar->AddTab(Tab)
```

<a id="sym-1555025"></a>

## SDockingArea::GetAllSidebarTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 579 · function

```
TArray<TSharedRef<SDockTab>> SDockingArea::GetAllSidebarTabs() const
```

AST · строки 579–586

```
581 Объявляет — TArray<TSharedRef<SDockTab>> AllSidebarTabs;
582 Вызывает AllSidebarTabs.Append(LeftSidebar->GetAllTabs())
583 Вызывает AllSidebarTabs.Append(RightSidebar->GetAllTabs())
585 Возвращает AllSidebarTabs
```

<a id="sym-1555026"></a>

## SDockingArea::HostTabIntoPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 588 · function

```
bool SDockingArea::HostTabIntoPanelDrawer(const TSharedRef<SDockTab> & InTab)
```

AST · строки 588–617

```
590 Объявляет — TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin();
591 Если (!PanelDrawer)
593   Возвращает false
596 Объявляет — TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData();
597 Если (PanelDrawerData && PanelDrawerData->HostedTab)
599   Вызывает InactivePanelDrawerTabs.Add(PanelDrawerData->HostedTab->GetLayoutIdentifier(), MoveTemp(PanelDrawerData))
603 Если (!InactivePanelDrawerTabs.RemoveAndCopyValue(InTab->GetLayoutIdentifier(), PanelDrawerData))
605   Записывает в PanelDrawerData значение MakeShared<UE::Slate::Private::FPanelDrawerData>()
608 Записывает в PanelDrawerData->HostedTab значение InTab
609 Вызывает InTab->SetTabManager(GetTabManager())
610 Вызывает InTab->SetParentDockingArea(AsSharedSubobject(this))
611 Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
613 Объявляет — constexpr bool bWithAnimation = true;
614 Вызывает PanelDrawer->OpenPanel(bWithAnimation, PanelDrawerData.ToSharedRef())
616 Возвращает true
```

<a id="sym-1555027"></a>

## SDockingArea::ClosePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 619 · function

```
void SDockingArea::ClosePanelDrawer()
```

AST · строки 619–634

```
621 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
623   Объявляет — TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData();
624   Если (PanelDrawerData && PanelDrawerData->HostedTab)
626     Вызывает InactivePanelDrawerTabs.Add(PanelDrawerData->HostedTab->GetLayoutIdentifier(), MoveTemp(PanelDrawerData))
629   Объявляет — constexpr bool bWithAnimation = true;
630   Вызывает PanelDrawer->ClosePanel(bWithAnimation)
632   Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
```

<a id="sym-1555028"></a>

## SDockingArea::ClosePanelDrawerForTransfer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 636 · function

```
TSharedPtr<SDockTab> SDockingArea::ClosePanelDrawerForTransfer()
```

AST · строки 636–657

```
638 Объявляет — TSharedPtr<SDockTab> HostedTab;
639 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
641   Объявляет — TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData();
642   Если (PanelDrawerData && PanelDrawerData->HostedTab)
645     Записывает в HostedTab значение MoveTemp(PanelDrawerData->HostedTab)
646     Вызывает InactivePanelDrawerTabs.Add(HostedTab->GetLayoutIdentifier(), MoveTemp(PanelDrawerData))
649   Объявляет — constexpr bool bWithAnimation = true;
650   Объявляет — constexpr bool bForTransfer = true;
651   Вызывает PanelDrawer->ClosePanel(bWithAnimation, bForTransfer)
653   Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
656 Возвращает HostedTab
```

<a id="sym-1555029"></a>

## SDockingArea::IsPanelDrawerOpen

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 659 · function

```
bool SDockingArea::IsPanelDrawerOpen() const
```

AST · строки 659–666

```
661 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
663   Возвращает PanelDrawer->IsOpen()
665 Возвращает false
```

<a id="sym-1555030"></a>

## SDockingArea::HasPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 668 · function

```
bool SDockingArea::HasPanelDrawer() const
```

Возвращает результат PanelDrawerPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает PanelDrawerPtr.IsValid()
```

<a id="sym-1555031"></a>

## SDockingArea::GetPanelDrawerSystemHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 673 · function

```
TSharedPtr<SDockTab> SDockingArea::GetPanelDrawerSystemHostedTab(const FTabId & TabId) const
```

AST · строки 673–700

```
675 Если (HiddenPanelDrawerTabToReopenOnRestore && HiddenPanelDrawerTabToReopenOnRestore->HostedTab)
677   Если (HiddenPanelDrawerTabToReopenOnRestore->HostedTab->GetLayoutIdentifier() == TabId)
679     Возвращает HiddenPanelDrawerTabToReopenOnRestore->HostedTab
683 Если (const TSharedPtr<UE::Slate::Private::FPanelDrawerData>* PanelDrawerData = InactivePanelDrawerTabs.Find(TabId))
685   Возвращает (*PanelDrawerData)->HostedTab
688 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
690   Если (TSharedPtr<SDockTab> HostedTab = PanelDrawer->GetHostedTab())
692     Если (HostedTab->GetLayoutIdentifier() == TabId)
694       Возвращает HostedTab
699 Возвращает {}
```

<a id="sym-1555032"></a>

## SDockingArea::GetPanelDrawerHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 702 · function

```
TSharedPtr<SDockTab> SDockingArea::GetPanelDrawerHostedTab() const
```

AST · строки 702–712

```
705 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
708   Возвращает PanelDrawer->GetHostedTab()
711 Возвращает {}
```

<a id="sym-1555033"></a>

## SDockingArea::SetPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 714 · function

```
void SDockingArea::SetPanelDrawerArea(const TSharedPtr<UE::Slate::Private::SPanelDrawerArea> & InPanelDrawerArea)
```

AST · строки 714–754

```
716 Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
718   Если (!InPanelDrawerArea)
720     Записывает в HiddenPanelDrawerTabToReopenOnRestore значение PanelDrawer->GetHostedPanelDrawerData()
723   Если (InPanelDrawerArea != PanelDrawer)
725     Вызывает PanelDrawer->ClosePanel(false)
729 Записывает в PanelDrawerPtr значение InPanelDrawerArea
731 Если (InPanelDrawerArea)
733   Объявляет — bool bShouldRestore = true;
734   Если (TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = InPanelDrawerArea->GetHostedPanelDrawerData())
736     Если (PanelDrawerData->HostedTab)
738       Если (PanelDrawerData->HostedTab->GetTabRole() == ETabRole::NomadTab)
740         Записывает в bShouldRestore значение false
741         Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
742         Вызывает PanelDrawerData->HostedTab->SetTabManager(GetTabManager())
743         Вызывает PanelDrawerData->HostedTab->SetParentDockingArea(AsSharedSubobject(this))
744         Вызывает InactivePanelDrawerTabs.Remove(PanelDrawerData->HostedTab->GetLayoutIdentifier())
749   Если (bShouldRestore)
751     Вызывает RestorePanelDrawerArea()
```

<a id="sym-1555034"></a>

## SDockingArea::DetachPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 756 · function

```
void SDockingArea::DetachPanelDrawerArea()
```

Передаёт управление PanelDrawerPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 756–759

```
758 Вызывает PanelDrawerPtr.Reset()
```

<a id="sym-1555035"></a>

## SDockingArea::RestorePanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 761 · function

```
bool SDockingArea::RestorePanelDrawerArea()
```

AST · строки 761–764

```
763 Возвращает RestorePanelDrawerArea(TSharedPtr<UE::Slate::Private::SPanelDrawerArea>())
```

<a id="sym-1555036"></a>

## SDockingArea::RestorePanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 766 · function

```
bool SDockingArea::RestorePanelDrawerArea(const TSharedPtr<UE::Slate::Private::SPanelDrawerArea> & InPanelDrawerAreaOverride)
```

AST · строки 766–814

```
768 Объявляет — TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer;
769 Если (InPanelDrawerAreaOverride)
771   Записывает в PanelDrawer значение InPanelDrawerAreaOverride
773 Иначе
775   Записывает в PanelDrawer значение PanelDrawerPtr.Pin()
778 Если (!PanelDrawer)
780   Возвращает false
784 Если (TSharedPtr<SDockingArea> MajorDockingArea = GetTopLevelDockingArea())
787   Вызывает MajorDockingArea->SetPanelDrawerArea(PanelDrawer)
788   Если (PanelDrawer->IsOpen())
790     Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
791     Возвращает true
794 Иначе
794   Если (!GetParentWindow())
796     Возвращает false
800 Объявляет — TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = MoveTemp(HiddenPanelDrawerTabToReopenOnRestore);
801 Если (PanelDrawerData && PanelDrawerData->HostedTab)
803   Вызывает PanelDrawerData->HostedTab->SetTabManager(GetTabManager())
804   Вызывает PanelDrawerData->HostedTab->SetParentDockingArea(AsSharedSubobject(this))
805   Вызывает InactivePanelDrawerTabs.Remove(PanelDrawerData->HostedTab->GetLayoutIdentifier())
807   Объявляет — constexpr bool bWithAnimation = false;
808   Вызывает PanelDrawer->OpenPanel(bWithAnimation, PanelDrawerData.ToSharedRef())
810   Возвращает true
813 Возвращает false
```

<a id="sym-1555037"></a>

## SDockingArea::GetPanelDrawerKeepAliveTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 816 · function

```
TMap<FTabId,TSharedRef<SDockTab>> SDockingArea::GetPanelDrawerKeepAliveTabs() const
```

AST · строки 816–849

```
818 Объявляет — TMap<FTabId, TSharedRef<SDockTab>> Output;
819 Вызывает Output.Reserve(InactivePanelDrawerTabs.Num() + 1)
821 Если (TSharedPtr < UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
823   Объявляет — TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData();
824   Если (PanelDrawerData && PanelDrawerData->HostedTab)
826     Объявляет — ETabRole HostedTabRole = PanelDrawerData->HostedTab->GetTabRole();
828     Если (HostedTabRole != ETabRole::NomadTab || GetParentWindow())
830       Вызывает Output.Add(PanelDrawerData->HostedTab->GetLayoutIdentifier(), PanelDrawerData->HostedTab.ToSharedRef())
833   Иначе
833     Если (HiddenPanelDrawerTabToReopenOnRestore && HiddenPanelDrawerTabToReopenOnRestore->HostedTab)
835       Вызывает Output.Add(HiddenPanelDrawerTabToReopenOnRestore->HostedTab->GetLayoutIdentifier(), HiddenPanelDrawerTabToReopenOnRestore->HostedTab.ToSharedRef())
840 Перебор — for (const TPair<FTabId, TSharedPtr<UE::Slate::Private::FPanelDrawerData>>& Pair : InactivePanelDrawerTabs)
842   Если (Pair.Value && Pair.Value->HostedTab)
844     Вызывает Output.Add(Pair.Key, Pair.Value->HostedTab.ToSharedRef())
848 Возвращает Output
```

<a id="sym-1555038"></a>

## SDockingArea::GetPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 851 · function

```
TSharedPtr<UE::Slate::Private::SPanelDrawerArea> SDockingArea::GetPanelDrawerArea() const
```

Возвращает результат PanelDrawerPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–854

```
853 Возвращает PanelDrawerPtr.Pin()
```

<a id="sym-1555039"></a>

## SDockingArea::RemoveHiddenInactivePanelDrawerTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 856 · function

```
bool SDockingArea::RemoveHiddenInactivePanelDrawerTab(const TSharedPtr<SDockTab> & TabToRemove)
```

AST · строки 856–877

```
858 Если (TabToRemove)
860   Перебор — for (TPair<FTabId, TSharedPtr<UE::Slate::Private::FPanelDrawerData>>& Pair : InactivePanelDrawerTabs)
862     Если (Pair.Value && Pair.Value->HostedTab == TabToRemove)
864       Вызывает Pair.Value->HostedTab.Reset()
865       Возвращает true
869   Если (HiddenPanelDrawerTabToReopenOnRestore && HiddenPanelDrawerTabToReopenOnRestore->HostedTab == TabToRemove)
871     Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
872     Возвращает true
876 Возвращает false
```

<a id="sym-1555040"></a>

## SDockingArea::CleanPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 879 · function

```
void SDockingArea::CleanPanelDrawer()
```

AST · строки 879–911

```
882 Если (TSharedPtr<SDockingArea> GlobalDockArea = GetTopLevelDockingArea())
884   Если (TSharedPtr<UE::Slate::Private::SPanelDrawerArea> PanelDrawer = PanelDrawerPtr.Pin())
886     Если (TSharedPtr<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = PanelDrawer->GetHostedPanelDrawerData())
888       Если (PanelDrawerData->HostedTab && PanelDrawerData->HostedTab->GetTabRole() == ETabRole::NomadTab)
890         Записывает в GlobalDockArea->HiddenPanelDrawerTabToReopenOnRestore значение PanelDrawer->GetHostedPanelDrawerData()
895   Если (!GlobalDockArea->HiddenPanelDrawerTabToReopenOnRestore)
897     Если (HiddenPanelDrawerTabToReopenOnRestore)
899       Если (HiddenPanelDrawerTabToReopenOnRestore->HostedTab && HiddenPanelDrawerTabToReopenOnRestore->HostedTab->GetTabRole() == ETabRole::NomadTab)
901         Записывает в GlobalDockArea->HiddenPanelDrawerTabToReopenOnRestore значение MoveTemp(HiddenPanelDrawerTabToReopenOnRestore)
909 Вызывает HiddenPanelDrawerTabToReopenOnRestore.Reset()
910 Вызывает InactivePanelDrawerTabs.Empty()
```

<a id="sym-1555041"></a>

## SDockingArea::SetPanelDrawerHiddenActiveTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 913 · function

```
void SDockingArea::SetPanelDrawerHiddenActiveTab(TSharedRef<UE::Slate::Private::FPanelDrawerData> && InPanelDrawerData)
```

AST · строки 913–924

```
915 Если (!PanelDrawerPtr.IsValid())
917   Если (InPanelDrawerData->HostedTab)
919     Вызывает InPanelDrawerData->HostedTab->SetTabManager(GetTabManager())
920     Вызывает InPanelDrawerData->HostedTab->SetParentDockingArea(SharedThis(this))
921     Записывает в HiddenPanelDrawerTabToReopenOnRestore значение MoveTemp(InPanelDrawerData)
```

<a id="sym-1555042"></a>

## SDockingArea::CleanUpNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 926 · function

```
SDockingNode::ECleanupRetVal SDockingArea::CleanUpNodes()
```

AST · строки 926–930

```
928 Объявляет — SDockingNode::ECleanupRetVal ReturnValue = SDockingSplitter::CleanUpNodes();
929 Возвращает ReturnValue
```

<a id="sym-1555043"></a>

## SDockingArea::GetTopLevelDockingArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 932 · function

```
TSharedPtr<SDockingArea> SDockingArea::GetTopLevelDockingArea() const
```

AST · строки 932–947

```
934 Если (!ParentWindowPtr.IsValid())
936   Объявляет — TSharedRef<FGlobalTabmanager> GlobalManager = FGlobalTabmanager::Get();
937   Если (TSharedPtr<SDockTab> MajorTab = GlobalManager->GetMajorTabForTabManager(GetTabManager()))
939     Если (TSharedPtr<SWindow> GlobalWindow = MajorTab->GetParentWindow())
941       Возвращает GlobalManager->GetPrivateApi().GetDockingAreaForPanelDrawer(GlobalWindow)
946 Возвращает {}
```

<a id="sym-1555044"></a>

## SDockingArea::TargetCrossVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 949 · function

```
EVisibility SDockingArea::TargetCrossVisibility() const
```

AST · строки 949–954

```
951 Возвращает (bIsOverlayVisible && !bIsCenterTargetVisible) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1555045"></a>

## SDockingArea::TargetCrossCenterVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 956 · function

```
EVisibility SDockingArea::TargetCrossCenterVisibility() const
```

AST · строки 956–961

```
958 Возвращает (bIsOverlayVisible && bIsCenterTargetVisible) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1555046"></a>

## SDockingArea::DockFromOutside

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 964 · function

```
void SDockingArea::DockFromOutside(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

AST · строки 964–1019

```
966 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = StaticCastSharedPtr<FDockingDragOperation>(DragDropEvent.GetOperation());
971 Объявляет — const bool bDirectionMatches = DoesDirectionMatchOrientation( Direction, this->Splitter->GetOrientation() );
973 Если (!bDirectionMatches && Children.Num() > 1)
979   Объявляет — TSharedRef<SDockingSplitter> NewSplitter = SNew(SDockingSplitter, FTabManager::NewSplitter()->SetOrientation(Splitter->GetOrientation()) );
980   Цикл — for( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
982     Вызывает NewSplitter->AddChildNode( Children[ChildIndex], INDEX_NONE )
986   Цикл с условием — while( Children.Num() > 0 )
988     Вызывает RemoveChildAt(Children.Num()-1)
991   Вызывает AddChildNode( NewSplitter )
995   Объявляет — const EOrientation NewOrientation = (this->Splitter->GetOrientation() == Orient_Horizontal) ? Orient_Vertical : Orient_Horizontal;
999   Вызывает this->SetOrientation( NewOrientation )
1004 Объявляет — TSharedRef<SDockingTabStack> NewStack = SNew(SDockingTabStack, FTabManager::NewStack());
1006 Если ( Direction == LeftOf || Direction == Above )
1008   Вызывает this->PlaceNode( NewStack, Direction, Children[0] )
1010 Иначе
1012   Вызывает this->PlaceNode( NewStack, Direction, Children.Last() )
1015 Вызывает NewStack->OpenTab( DragDropOperation->GetTabBeingDragged().ToSharedRef() )
1018 Вызывает HideCross()
```

<a id="sym-1555047"></a>

## SDockingArea::OnOwningWindowBeingDestroyed

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 1021 · function

```
void SDockingArea::OnOwningWindowBeingDestroyed(const TSharedRef<SWindow> & WindowBeingDestroyed)
```

AST · строки 1021–1054

```
1023 Объявляет — TArray< TSharedRef<SDockTab> > AllTabs = GetAllChildTabs();
1026 Цикл — for (int32 TabIndex=0; TabIndex < AllTabs.Num(); ++TabIndex)
1028   Вызывает AllTabs[TabIndex]->PersistVisualState()
1032 Объявляет — bool CanDestroy = true;
1033 Цикл — for (int32 TabIndex=0; CanDestroy && TabIndex < AllTabs.Num(); ++TabIndex)
1035   Записывает в CanDestroy значение AllTabs[TabIndex]->CanCloseTab()
1038 Если ( CanDestroy )
1041   Цикл — for (int32 TabIndex=0; TabIndex < AllTabs.Num(); ++TabIndex)
1043     Вызывает AllTabs[TabIndex]->RemoveTabFromParent()
1047   Вызывает FSlateApplication::Get().RequestDestroyWindow(WindowBeingDestroyed)
1049 Иначе
```

<a id="sym-1555048"></a>

## SDockingArea::OnOwningWindowActivated

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 1056 · function

```
void SDockingArea::OnOwningWindowActivated()
```

AST · строки 1056–1068

```
1059 Объявляет — TArray< TSharedRef<SDockTab> > AllTabs = GetAllChildTabs();
1060 Цикл — for (int32 TabIndex=0; TabIndex < AllTabs.Num(); ++TabIndex)
1062   Если (AllTabs[TabIndex]->IsForeground())
1064     Вызывает FGlobalTabmanager::Get()->UpdateMainMenu(AllTabs[TabIndex], true)
1065     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1555049"></a>

## SDockingArea::OnLiveTabAdded

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 1070 · function

```
void SDockingArea::OnLiveTabAdded()
```

AST · строки 1070–1076

```
1072 Записывает в bIsCenterTargetVisible значение false
1073 Вызывает SDockingNode::OnLiveTabAdded()
1075 Вызывает CleanUp(SDockingNode::TabRemoval_None)
```

<a id="sym-1555050"></a>

## SDockingArea::UpdateWindowChromeAndSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.cpp, строка 1078 · function

```
void SDockingArea::UpdateWindowChromeAndSidebar()
```

AST · строки 1078–1166

```
1080 Объявляет — TArray< TSharedRef<SDockingNode> > AllNodes = this->GetChildNodesRecursively();
1081 Если (AllNodes.Num() > 0)
1084   Перебор — for (auto SomeNode : AllNodes)
1086     Если (SomeNode->GetNodeType() == DockTabStack)
1088       Объявляет — auto SomeTabStack = StaticCastSharedRef<SDockingTabStack>(SomeNode);
1089       Вызывает SomeTabStack->ClearReservedSpace()
1093   Записывает в bCanHaveSidebar значение true
1095   Если (TSharedPtr<SWindow> ParentWindow = GetParentWindow())
1097     Объявляет — bool bAccountForMenuBarPadding = false;
1098     Объявляет — bool bContainsMajorTabs = false;
1099     Объявляет — bool bContainsNomadTabs = false;
1100     Если (MyTabManager.Pin()->AllowsWindowMenuBar())
1102       Объявляет — TArray<TSharedRef<SDockTab>> AllTabs = GetAllChildTabs();
1103       Перебор — for (auto& Tab : AllTabs)
1105         Если (Tab->GetParentWindow() == ParentWindow && Tab->GetTabRole() == ETabRole::MajorTab)
1107           Записывает в bAccountForMenuBarPadding значение true
1108           Записывает в bContainsMajorTabs значение true
1109           Выходит из ближайшего цикла или switch — break;
1111         Иначе
1111           Если (Tab->GetTabRole() == ETabRole::NomadTab)
1113             Записывает в bContainsNomadTabs значение true
1118     Если (LeftSidebar->GetAllTabIds().IsEmpty())
1120       Вызывает LeftSidebar->SetVisibility(EVisibility::Collapsed)
1122     Если (RightSidebar->GetAllTabIds().IsEmpty())
1124       Вызывает RightSidebar->SetVisibility(EVisibility::Collapsed)
1127     Записывает в bCanHaveSidebar значение !bContainsMajorTabs
1129     Если (bCanHaveSidebar)
1131       Если (bAccountForMenuBarPadding)
1134         Вызывает LeftSidebar->SetOffset(0)
1135         Вызывает RightSidebar->SetOffset(0)
1137       Иначе
1139         Вызывает LeftSidebar->SetOffset(35.f)
1140         Вызывает RightSidebar->SetOffset(35.f)
1144     Объявляет — const bool bNoMajorOrNomadTabs = !(bContainsMajorTabs || bContainsNomadTabs);
1147     Объявляет — TSharedRef<SDockingTabStack> WindowControlHousing = this->FindTabStackToHouseWindowControls();
1148     Вызывает WindowControlHousing->ReserveSpaceForWindowChrome(SDockingTabStack::EChromeElement::Controls, bAccountForMenuBarPadding, bNoMajorOrNomadTabs)
1151     Объявляет — TSharedRef<SDockingTabStack> IconHousing = this->FindTabStackToHouseWindowIcon();
1152     Вызывает IconHousing->ReserveSpaceForWindowChrome(SDockingTabStack::EChromeElement::Icon, bAccountForMenuBarPadding, bNoMajorOrNomadTabs)
1154     Если (ParentWindow->GetTitleBar())
1156       Вызывает ParentWindow->GetTitleBar()->SetAllowMenuBar(bAccountForMenuBarPadding)
1160   Вызывает AdjustDockedTabsIfNeeded()
1163   Вызывает OnOwningWindowActivated()
```

<a id="sym-1555051"></a>

## UE::Slate::Private::SetAreaNodeWindowPlacementValues

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 20 · prototype

```
void UE::Slate::Private::SetAreaNodeWindowPlacementValues(TSharedPtr<FTabManager::FArea> & AreaToSet,const SWindow & InWindow)
```

[Разбор связанной реализации](symbols-1555.md#sym-1555000)

<a id="sym-1555052"></a>

## SDockingArea::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 37 · function

```
SDockingArea::SLATE_BEGIN_ARGS(SDockingArea)
```

AST · строки 37–44

```
38 Инициализирует — : _ParentWindow() , _ShouldManageParentWindow(true) , _InitialContent()
43 Записывает в _Visibility значение EVisibility::SelfHitTestInvisible
```

<a id="sym-1555053"></a>

## SDockingArea::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 49 · prototype

```
SDockingArea::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The window whose content area this dock area is directly embedded within.  By default, ShouldManageParentWindow is
set to true, which means the dock area will also destroy the window when the last tab goes away.  Assigning a
parent window also allows the docking area to embed title area widgets (minimize, maximize, etc) into its content area
```

<a id="sym-1555054"></a>

## SDockingArea::GetNodeType

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 63 · function

```
Type SDockingArea::GetNodeType() const
```

AST · строки 63–66

```
65 Возвращает SDockingNode::DockArea
```

<a id="sym-1555055"></a>

## SDockingArea::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 69 · prototype

```
TSharedPtr<SDockingArea> SDockingArea::GetDockArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555008)

Комментарий исходника

```
Returns this dock area
```

<a id="sym-1555056"></a>

## SDockingArea::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 70 · prototype

```
TSharedPtr<const SDockingArea> SDockingArea::GetDockArea() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555009)

<a id="sym-1555057"></a>

## SDockingArea::GetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 73 · prototype

```
TSharedPtr<SWindow> SDockingArea::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555010)

Комментарий исходника

```
Returns the window that this dock area resides in directly and also manages
```

<a id="sym-1555058"></a>

## SDockingArea::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 75 · prototype

```
void SDockingArea::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555003)

<a id="sym-1555059"></a>

## SDockingArea::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 76 · prototype

```
void SDockingArea::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555004)

<a id="sym-1555060"></a>

## SDockingArea::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 78 · prototype

```
FReply SDockingArea::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555005)

<a id="sym-1555061"></a>

## SDockingArea::OnUserAttemptingDock

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 80 · prototype

```
FReply SDockingArea::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555006)

<a id="sym-1555062"></a>

## SDockingArea::OnTabFoundNewHome

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 82 · prototype

```
void SDockingArea::OnTabFoundNewHome(const TSharedRef<SDockTab> & RelocatedTab,const TSharedRef<SWindow> & NewOwnerWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555007)

<a id="sym-1555063"></a>

## SDockingArea::ShowCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 85 · prototype

```
void SDockingArea::ShowCross()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555011)

Комментарий исходника

```
Show the dock-from-outside dock targets
```

<a id="sym-1555064"></a>

## SDockingArea::HideCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 88 · prototype

```
void SDockingArea::HideCross()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555012)

Комментарий исходника

```
Hide the dock-from-outside dock targets
```

<a id="sym-1555065"></a>

## SDockingArea::CleanUp

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 93 · prototype

```
void SDockingArea::CleanUp(ELayoutModification RemovalMethod)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555013)

Комментарий исходника

```
Removes redundant stack and splitters. Collapses any widgets that any no longer showing live content.
```

<a id="sym-1555066"></a>

## SDockingArea::SetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 95 · prototype

```
void SDockingArea::SetParentWindow(const TSharedRef<SWindow> & NewParentWindow)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555014)

<a id="sym-1555067"></a>

## SDockingArea::GatherPersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 97 · prototype

```
TSharedPtr<FTabManager::FLayoutNode> SDockingArea::GatherPersistentLayout() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555015)

<a id="sym-1555068"></a>

## SDockingArea::GetTabManager

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 99 · prototype

```
TSharedRef<FTabManager> SDockingArea::GetTabManager() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555016)

<a id="sym-1555069"></a>

## SDockingArea::AddTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 107 · prototype

```
ESidebarLocation SDockingArea::AddTabToSidebar(TSharedRef<SDockTab> TabToAdd)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555017)

Комментарий исходника

```
Adds a tab to a drawer in the sidebar. 

@param TabToAdd	The tab to add to the sidebar
@return The location of the sidebar that the tab was added to
```

<a id="sym-1555070"></a>

## SDockingArea::RestoreTabFromSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 114 · prototype

```
bool SDockingArea::RestoreTabFromSidebar(TSharedRef<SDockTab> TabToRemove)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555018)

Комментарий исходника

```
Restores a tab from the sidebar to its parent tab stack and removes the tab from the sidebar.  

@return true if the tab was found in this area and restore
```

<a id="sym-1555071"></a>

## SDockingArea::IsTabInSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 119 · prototype

```
bool SDockingArea::IsTabInSidebar(TSharedRef<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555019)

Комментарий исходника

```
@return true if the specified tab is in the sidebar
```

<a id="sym-1555072"></a>

## SDockingArea::RemoveTabFromSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 125 · prototype

```
bool SDockingArea::RemoveTabFromSidebar(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555020)

Комментарий исходника

```
Removes a tab from a sidebar
@return true if the specified tab was found and removed
```

<a id="sym-1555073"></a>

## SDockingArea::TryOpenSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 132 · prototype

```
bool SDockingArea::TryOpenSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555021)

Комментарий исходника

```
Attempts to open a sidebar drawer that may the tab to open

@true if the drawer was opened, false if the tab is not in a drawer
```

<a id="sym-1555074"></a>

## SDockingArea::TryDismissSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 139 · prototype

```
bool SDockingArea::TryDismissSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555022)

Комментарий исходника

```
Attempts to dismiss a sidebar drawer that might be open for the tab

@true if the drawer was dismissed, false if the tab is pinned or not in a drawer
```

<a id="sym-1555075"></a>

## SDockingArea::TryToggleSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 146 · prototype

```
bool SDockingArea::TryToggleSidebarDrawer(TSharedRef<SDockTab> TabToModify) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555023)

Комментарий исходника

```
Attempts to toggle a sidebar drawer that may own the given tab

@true if the drawer toggled, false if not found or some other setting prevented toggling
```

<a id="sym-1555076"></a>

## SDockingArea::AddSidebarTabsFromRestoredLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 151 · prototype

```
void SDockingArea::AddSidebarTabsFromRestoredLayout(const FSidebarTabLists & SidebarTabs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555024)

Комментарий исходника

```
Adds all tabs back to a sidebar that were saved in a sidebar from a previous session
```

<a id="sym-1555077"></a>

## SDockingArea::GetAllSidebarTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 156 · prototype

```
TArray<TSharedRef<SDockTab>> SDockingArea::GetAllSidebarTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555025)

Комментарий исходника

```
Gets all tabs in all sidebars in this dock area
```

<a id="sym-1555078"></a>

## SDockingArea::CanHaveSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 158 · function

```
bool SDockingArea::CanHaveSidebar() const
```

AST · строки 158–158

```
158 Возвращает bCanHaveSidebar
```

<a id="sym-1555079"></a>

## SDockingArea::HostTabIntoPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 161 · prototype

```
bool SDockingArea::HostTabIntoPanelDrawer(const TSharedRef<SDockTab> & InTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555026)

Комментарий исходника

```
If we have a PanelDrawer the tab host the tab in it
```

<a id="sym-1555080"></a>

## SDockingArea::ClosePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 164 · prototype

```
void SDockingArea::ClosePanelDrawer()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555027)

Комментарий исходника

```
Close the PanelDrawer associated to this area
```

<a id="sym-1555081"></a>

## SDockingArea::ClosePanelDrawerForTransfer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 167 · prototype

```
TSharedPtr<SDockTab> SDockingArea::ClosePanelDrawerForTransfer()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555028)

Комментарий исходника

```
Close the PanelDrawer associated to this area but set it up for a tab transfer
```

<a id="sym-1555082"></a>

## SDockingArea::IsPanelDrawerOpen

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 170 · prototype

```
bool SDockingArea::IsPanelDrawerOpen() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555029)

Комментарий исходника

```
Return true if the area as an open PanelDrawer
```

<a id="sym-1555083"></a>

## SDockingArea::HasPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 173 · prototype

```
bool SDockingArea::HasPanelDrawer() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555030)

Комментарий исходника

```
Does this area have a DrawerPanel associated with it
```

<a id="sym-1555084"></a>

## SDockingArea::GetPanelDrawerSystemHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 176 · prototype

```
TSharedPtr<SDockTab> SDockingArea::GetPanelDrawerSystemHostedTab(const FTabId & TabId) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555031)

Комментарий исходника

```
Check if the tab is hosted by the PanelDrawer system associated to this area (Include previously hosted tabs ready to reopened)
```

<a id="sym-1555085"></a>

## SDockingArea::GetPanelDrawerHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 179 · prototype

```
TSharedPtr<SDockTab> SDockingArea::GetPanelDrawerHostedTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555032)

Комментарий исходника

```
Get the currently active tab in the PanelDrawer
```

<a id="sym-1555086"></a>

## SDockingArea::SetPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 182 · prototype

```
void SDockingArea::SetPanelDrawerArea(const TSharedPtr<UE::Slate::Private::SPanelDrawerArea> & InPanelDrawerArea)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555033)

Комментарий исходника

```
Associate a PanelDrawer to this area
```

<a id="sym-1555087"></a>

## SDockingArea::DetachPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 185 · prototype

```
void SDockingArea::DetachPanelDrawerArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555034)

Комментарий исходника

```
Detach the PanelDrawer but doesn't setup or use the restore mechanism
```

<a id="sym-1555088"></a>

## SDockingArea::RestorePanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 188 · prototype

```
bool SDockingArea::RestorePanelDrawerArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555035)

Комментарий исходника

```
Used to set the state of the PanelDrawer associated to this area
```

<a id="sym-1555089"></a>

## SDockingArea::GetPanelDrawerKeepAliveTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 191 · prototype

```
TMap<FTabId,TSharedRef<SDockTab>> SDockingArea::GetPanelDrawerKeepAliveTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555037)

Комментарий исходника

```
Get list of tabs this PanelDrawer is keeping alive
```

<a id="sym-1555090"></a>

## SDockingArea::GetPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 194 · prototype

```
TSharedPtr<UE::Slate::Private::SPanelDrawerArea> SDockingArea::GetPanelDrawerArea() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555038)

Комментарий исходника

```
Get the PanelDrawer currently associated with this area
```

<a id="sym-1555091"></a>

## SDockingArea::RemoveHiddenInactivePanelDrawerTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 200 · prototype

```
bool SDockingArea::RemoveHiddenInactivePanelDrawerTab(const TSharedPtr<SDockTab> & TabToRemove)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555039)

Комментарий исходника

```
Remove a hidden but keep alive tab by the PanelDrawer.
This may include the PanelDrawer hidden active tab if the area currently doesn't have an associated PanelDrawer
```

<a id="sym-1555092"></a>

## SDockingArea::CleanPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 203 · prototype

```
void SDockingArea::CleanPanelDrawer()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555040)

Комментарий исходника

```
Remove any data that could cause this Paneldrawer to stay alive. Also transfer some state to the top level area if needed
```

<a id="sym-1555093"></a>

## SDockingArea::SetPanelDrawerHiddenActiveTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 206 · prototype

```
void SDockingArea::SetPanelDrawerHiddenActiveTab(TSharedRef<UE::Slate::Private::FPanelDrawerData> && InPanelDrawerData)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555041)

Комментарий исходника

```
Use when restoring a layout do not use outside of that
```

<a id="sym-1555094"></a>

## SDockingArea::CleanUpNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 209 · prototype

```
SDockingNode::ECleanupRetVal SDockingArea::CleanUpNodes()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555042)

<a id="sym-1555095"></a>

## SDockingArea::GetTopLevelDockingArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 214 · prototype

```
TSharedPtr<SDockingArea> SDockingArea::GetTopLevelDockingArea() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555043)

Комментарий исходника

```
Return the top docking area that is owning the window in which this docking area live
```

<a id="sym-1555096"></a>

## SDockingArea::TargetCrossVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 216 · prototype

```
EVisibility SDockingArea::TargetCrossVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555044)

<a id="sym-1555097"></a>

## SDockingArea::TargetCrossCenterVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 217 · prototype

```
EVisibility SDockingArea::TargetCrossCenterVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555045)

<a id="sym-1555098"></a>

## SDockingArea::DockFromOutside

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 219 · prototype

```
void SDockingArea::DockFromOutside(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555046)

Комментарий исходника

```
Dock a tab along the outer edge of this DockArea
```

<a id="sym-1555099"></a>

## SDockingArea::OnOwningWindowBeingDestroyed

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 222 · prototype

```
void SDockingArea::OnOwningWindowBeingDestroyed(const TSharedRef<SWindow> & WindowBeingDestroyed)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555047)

Комментарий исходника

```
We were placed in a window, and it is being destroyed
```

<a id="sym-1555100"></a>

## SDockingArea::OnOwningWindowActivated

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 225 · prototype

```
void SDockingArea::OnOwningWindowActivated()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555048)

Комментарий исходника

```
We were placed in a window and it is being activated
```

<a id="sym-1555101"></a>

## SDockingArea::OnLiveTabAdded

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 227 · prototype

```
void SDockingArea::OnLiveTabAdded()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555049)

<a id="sym-1555102"></a>

## SDockingArea::UpdateWindowChromeAndSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 236 · prototype

```
void SDockingArea::UpdateWindowChromeAndSidebar()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555050)

Комментарий исходника

```
If this dock area controls a window, then we need
to reserve some room in the upper left and upper right tab wells
so that there is no overlap with the window chrome.

We also update the sidebar to account for major tabs.  Docking areas for major tabs do not have a sidebar.
```

<a id="sym-1555103"></a>

## SDockingArea::RestorePanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingArea.h, строка 238 · prototype

```
bool SDockingArea::RestorePanelDrawerArea(const TSharedPtr<UE::Slate::Private::SPanelDrawerArea> & InPanelDrawerAreaOverride)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555036)

<a id="sym-1555104"></a>

## SDockingCross::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 15 · function

```
void SDockingCross::Construct(const FArguments & InArgs,const TSharedPtr<class SDockingNode> & InOwnerNode)
```

Выполняет присваивание OwnerNode из InOwnerNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–19

```
17 Записывает в OwnerNode значение InOwnerNode
```

<a id="sym-1555105"></a>

## SDockingCross::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 23 · function

```
int32 SDockingCross::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 23–145

```
25 Объявляет — using namespace DockingConstants;
27 Объявляет — const float DockZoneSizeX = FMath::Clamp( AllottedGeometry.GetLocalSize().X * ZoneFraction, MinZoneSize, MaxZoneSize );
28 Объявляет — const float DockZoneSizeY = FMath::Clamp( AllottedGeometry.GetLocalSize().Y * ZoneFraction, MinZoneSize, MaxZoneSize );
42 Объявляет — const FVector2f P0( DockZoneSizeX, DockZoneSizeY );
43 Объявляет — const FVector2f P1( AllottedGeometry.GetLocalSize().X - DockZoneSizeX, DockZoneSizeY );
44 Объявляет — const FVector2f P2( AllottedGeometry.GetLocalSize().X - DockZoneSizeX, AllottedGeometry.GetLocalSize().Y - DockZoneSizeY );
45 Объявляет — const FVector2f P3( DockZoneSizeX, AllottedGeometry.GetLocalSize().Y - DockZoneSizeY );
47 Объявляет — const FVector2f P0_Outer( 0.f,0.f );
48 Объявляет — const FVector2f P1_Outer( AllottedGeometry.GetLocalSize().X,0.f );
49 Объявляет — const FVector2f P2_Outer( AllottedGeometry.GetLocalSize().X,AllottedGeometry.GetLocalSize().Y );
50 Объявляет — const FVector2f P3_Outer( 0.f,AllottedGeometry.GetLocalSize().Y );
54 Объявляет — TArray<FVector2f> InnerBox;
56 Вызывает InnerBox.Add( P0 )
57 Вызывает InnerBox.Add( P1 )
58 Вызывает InnerBox.Add( P2 )
59 Вызывает InnerBox.Add( P3 )
60 Вызывает InnerBox.Add( P0 )
62 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(InnerBox) )
72 Объявляет — TArray<FVector2f> OuterBox;
74 Вызывает OuterBox.Add( P0_Outer )
75 Вызывает OuterBox.Add( P1_Outer )
76 Вызывает OuterBox.Add( P2_Outer )
77 Вызывает OuterBox.Add( P3_Outer )
78 Вызывает OuterBox.Add( P0_Outer )
80 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(OuterBox) )
90 Объявляет — TArray<FVector2f> Points;
92 Вызывает Points.Add( P0_Outer )
93 Вызывает Points.Add( P0 )
95 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(Points) )
103 Объявляет — TArray<FVector2f> Points;
105 Вызывает Points.Add(FVector2f(P1_Outer))
106 Вызывает Points.Add(FVector2f(P1))
108 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(Points) )
116 Объявляет — TArray<FVector2f> Points;
118 Вызывает Points.Add(FVector2f(P2_Outer))
119 Вызывает Points.Add(FVector2f(P2))
121 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(Points) )
128 Объявляет — TArray<FVector2f> Points;
130 Вызывает Points.Add(FVector2f(P3_Outer))
131 Вызывает Points.Add(FVector2f(P3))
133 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), MoveTemp(Points) )
143 Возвращает LayerId
```

<a id="sym-1555106"></a>

## SDockingCross::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 147 · function

```
FVector2D SDockingCross::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами  16, 16 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–151

```
150 Возвращает FVector2D( 16, 16 )
```

<a id="sym-1555107"></a>

## GetDropTarget

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 153 · function

```
FDockingDragOperation::FDockTarget GetDropTarget(const TSharedPtr<SDockingNode> & OwnerNode,const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 153–226

```
155 Объявляет — using namespace DockingConstants;
157 Объявляет — const FVector2D LocalMousePos = MyGeometry.AbsoluteToLocal(DragDropEvent.GetScreenSpacePosition());
159 Объявляет — const FVector2D NormalizedMousePos = FVector2D(LocalMousePos.X / MyGeometry.Size.X, LocalMousePos.Y/MyGeometry.Size.Y);
160 Объявляет — const float MouseSlope = NormalizedMousePos.Y / NormalizedMousePos.X;
162 Объявляет — const float DistanceAlongSlopeOne = FVector2D::DotProduct(NormalizedMousePos, FVector2D::UnitVector);
179 Объявляет — const FVector2D DeadZoneCenter = FVector2D(0.5f, 0.5f);
180 Объявляет — const float DeadZoneRadius = 0.75f;
181 Объявляет — const bool bInDeadZone = (NormalizedMousePos - DeadZoneCenter).SizeSquared() < (DeadZoneRadius*DeadZoneRadius);
183 Объявляет — struct { bool operator()( const FVector2D& InLocalMousePos, const FGeometry& InGeometry ) const { // Dock Zones can be as large as they want, but should never get smaller than 5 slate units. const float DockZoneSizeX = FMath::Clamp( InGeometry.GetLocalSize().X * ZoneFraction, MinZoneSize, MaxZoneSize ); const float DockZoneSizeY = FMath::Clamp( InGeometry.GetLocalSize().Y * ZoneFraction, MinZoneSize, MaxZoneSize ); return InLocalMousePos.X < DockZoneSizeX || InLocalMousePos.X > (InGeometry.Size.X - DockZoneSizeX) || InLocalMousePos.Y < DockZoneSizeY || InLocalMousePos.Y > (InGeometry.Size.Y - DockZoneSizeY); } } IsInDockZone;
199 Объявляет — const bool bIsInDockZone = IsInDockZone(LocalMousePos, MyGeometry);
200 Если ( !bIsInDockZone )
202   Возвращает FDockingDragOperation::FDockTarget()
204 Иначе
204   Если (MouseSlope > 1.0f)
206     Если (DistanceAlongSlopeOne > 1.0f)
208       Возвращает FDockingDragOperation::FDockTarget( OwnerNode, SDockingNode::Below )
210     Иначе
212       Возвращает FDockingDragOperation::FDockTarget( OwnerNode, SDockingNode::LeftOf )
215   Иначе
217     Если (DistanceAlongSlopeOne > 1.0f)
219       Возвращает FDockingDragOperation::FDockTarget( OwnerNode, SDockingNode::RightOf )
221     Иначе
223       Возвращает FDockingDragOperation::FDockTarget( OwnerNode, SDockingNode::Above )
```

<a id="sym-1555108"></a>

## GetDropTarget::__anonc046ec220108::operator ()

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 185 · function

```
bool GetDropTarget::__anonc046ec220108::operator ()(const FVector2D & InLocalMousePos,const FGeometry & InGeometry) const
```

AST · строки 185–196

```
188 Объявляет — const float DockZoneSizeX = FMath::Clamp( InGeometry.GetLocalSize().X * ZoneFraction, MinZoneSize, MaxZoneSize );
189 Объявляет — const float DockZoneSizeY = FMath::Clamp( InGeometry.GetLocalSize().Y * ZoneFraction, MinZoneSize, MaxZoneSize );
191 Возвращает InLocalMousePos.X < DockZoneSizeX || InLocalMousePos.X > (InGeometry.Size.X - DockZoneSizeX) || InLocalMousePos.Y < DockZoneSizeY || InLocalMousePos.Y > (InGeometry.Size.Y - DockZoneSizeY)
```

<a id="sym-1555109"></a>

## SDockingCross::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 228 · function

```
void SDockingCross::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 228–235

```
230 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
231 Если ( DragDropOperation.IsValid() )
233   Вызывает DragDropOperation->SetHoveredTarget(FDockingDragOperation::FDockTarget(), DragDropEvent)
```

<a id="sym-1555110"></a>

## SDockingCross::OnDragOver

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 237 · function

```
FReply SDockingCross::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 237–251

```
239 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
240 Если ( DragDropOperation.IsValid() )
242   Объявляет — const FDockingDragOperation::FDockTarget DropTarget = GetDropTarget(OwnerNode.Pin(), MyGeometry, DragDropEvent);
243   Вызывает DragDropOperation->SetHoveredTarget(DropTarget, DragDropEvent)
245   Возвращает FReply::Handled()
247 Иначе
249   Возвращает FReply::Unhandled()
```

<a id="sym-1555111"></a>

## SDockingCross::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.cpp, строка 253 · function

```
FReply SDockingCross::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 253–266

```
255 Если ( DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid() )
257   Объявляет — const FDockingDragOperation::FDockTarget DropTarget = GetDropTarget(OwnerNode.Pin(), MyGeometry, DragDropEvent);
258   Объявляет — TSharedPtr<SDockingNode> DropTargetNode = DropTarget.TargetNode.Pin();
259   Если (DropTargetNode.IsValid())
261     Возвращает DropTargetNode->OnUserAttemptingDock( DropTarget.DockDirection, DragDropEvent )
265 Возвращает FReply::Unhandled()
```

<a id="sym-1555112"></a>

## SDockingCross::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 22 · function

```
SDockingCross::SLATE_BEGIN_ARGS(SDockingCross)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1555113"></a>

## SDockingCross::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 23 · prototype

```
SDockingCross::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1555114"></a>

## SDockingCross::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 28 · prototype

```
int32 SDockingCross::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555105)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1555115"></a>

## SDockingCross::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 29 · prototype

```
FVector2D SDockingCross::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555106)

<a id="sym-1555116"></a>

## SDockingCross::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 30 · prototype

```
void SDockingCross::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555109)

<a id="sym-1555117"></a>

## SDockingCross::OnDragOver

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 31 · prototype

```
FReply SDockingCross::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555110)

<a id="sym-1555118"></a>

## SDockingCross::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingCross.h, строка 32 · prototype

```
FReply SDockingCross::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555111)

<a id="sym-1555119"></a>

## SDockingNode::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 7 · function

```
TSharedPtr<SDockingArea> SDockingNode::GetDockArea()
```

AST · строки 7–10

```
9 Возвращает ParentNodePtr.IsValid() ? ParentNodePtr.Pin()->GetDockArea() : TSharedPtr<SDockingArea>()
```

<a id="sym-1555120"></a>

## SDockingNode::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 12 · function

```
TSharedPtr<const SDockingArea> SDockingNode::GetDockArea() const
```

AST · строки 12–15

```
14 Возвращает ParentNodePtr.IsValid() ? ParentNodePtr.Pin()->GetDockArea() : TSharedPtr<SDockingArea>()
```

<a id="sym-1555121"></a>

## SDockingNode::OnUserAttemptingDock

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 17 · function

```
FReply SDockingNode::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FReply::Unhandled()
```

<a id="sym-1555122"></a>

## SDockingNode::GetSizeCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 22 · function

```
float SDockingNode::GetSizeCoefficient() const
```

AST · строки 22–25

```
24 Возвращает SizeCoefficient
```

<a id="sym-1555123"></a>

## SDockingNode::SetSizeCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 27 · function

```
void SDockingNode::SetSizeCoefficient(float InSizeCoefficient)
```

AST · строки 27–32

```
29 Записывает в SizeCoefficient значение InSizeCoefficient
31 Вызывает OnResized()
```

<a id="sym-1555124"></a>

## SDockingNode::OnLiveTabAdded

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 34 · function

```
void SDockingNode::OnLiveTabAdded()
```

AST · строки 34–43

```
36 Вызывает SetVisibility(EVisibility::Visible)
38 Объявляет — TSharedPtr<SDockingNode> ParentNode = ParentNodePtr.Pin();
39 Если (ParentNode.IsValid())
41   Вызывает ParentNode->OnLiveTabAdded()
```

<a id="sym-1555125"></a>

## SDockingNode::SDockingNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingNode.cpp, строка 45 · function

```
SDockingNode::SDockingNode()
```

AST · строки 45–49

```
46 Пустое тело функции.
```

<a id="sym-1555126"></a>

## SDockingSplitter::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 10 · function

```
void SDockingSplitter::Construct(const FArguments & InArgs,const TSharedRef<FTabManager::FSplitter> & PersistentNode)
```

AST · строки 10–20

```
13 Операция — this->ChildSlot [ SAssignNew(Splitter, SSplitter) . Orientation( PersistentNode->GetOrientation() ) ]
19 Вызывает this->SetSizeCoefficient(PersistentNode->GetSizeCoefficient())
```

<a id="sym-1555127"></a>

## SDockingSplitter::AddChildNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 22 · function

```
void SDockingSplitter::AddChildNode(const TSharedRef<SDockingNode> & InChild,int32 InLocation)
```

AST · строки 22–45

```
25 Операция — this->Splitter->AddSlot(InLocation) .Value( TAttribute<float>(InChild, &SDockingNode::GetSizeCoefficient) ) .OnSlotResized( SSplitter::FOnSlotResized::CreateSP( InChild, &SDockingNode::SetSizeCoefficient ) ) .SizeRule( TAttribute<SSplitter::ESizeRule>(InChild, &SDockingNode::GetSizeRule) ) .MinSize( TAttribute<float>(InChild, &SDockingNode::GetNodeMinSize) ) [ InChild ]
34 Если ( InLocation == INDEX_NONE )
36   Вызывает this->Children.Add( InChild )
38 Иначе
40   Вызывает this->Children.Insert( InChild, InLocation )
44 Вызывает InChild->SetParentNode( SharedThis(this) )
```

<a id="sym-1555128"></a>

## SDockingSplitter::OnResized

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 47 · function

```
void SDockingSplitter::OnResized()
```

AST · строки 47–53

```
49 Если (TSharedPtr<SDockingArea> Area = GetDockArea())
51   Вызывает Area->GetTabManager()->RequestSavePersistentLayout()
```

<a id="sym-1555129"></a>

## SDockingSplitter::ReplaceChild

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 55 · function

```
void SDockingSplitter::ReplaceChild(const TSharedRef<SDockingNode> & InChildToReplace,const TSharedRef<SDockingNode> & Replacement)
```

AST · строки 55–72

```
58 Объявляет — int32 IndexInParentSplitter = Children.Find( InChildToReplace );
59 Вызывает check(IndexInParentSplitter != INDEX_NONE)
60 Записывает в Children[IndexInParentSplitter] значение Replacement
62 Вызывает Replacement->SetSizeCoefficient(InChildToReplace->GetSizeCoefficient())
64 Объявляет — SSplitter::FSlot& Slot = Splitter->SlotAt(IndexInParentSplitter);
65 Вызывает Slot.SetSizeValue(TAttribute<float>(Replacement, &SDockingNode::GetSizeCoefficient))
66 Вызывает Slot.OnSlotResized().BindSP(Replacement, &SDockingNode::SetSizeCoefficient)
67 Вызывает Slot.SetSizingRule(TAttribute<SSplitter::ESizeRule>(Replacement, &SDockingNode::GetSizeRule))
68 Вызывает Slot.SetMinSize(TAttribute<float>(Replacement, &SDockingNode::GetNodeMinSize))
69 Операция — Slot[Replacement]
71 Вызывает Replacement->SetParentNode( SharedThis(this) )
```

<a id="sym-1555130"></a>

## SDockingSplitter::RemoveChild

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 74 · function

```
void SDockingSplitter::RemoveChild(const TSharedRef<SDockingNode> & ChildToRemove)
```

AST · строки 74–79

```
76 Объявляет — int32 IndexToRemove = Children.Find( ChildToRemove );
77 Вызывает check(IndexToRemove != INDEX_NONE)
78 Вызывает this->RemoveChildAt( IndexToRemove )
```

<a id="sym-1555131"></a>

## SDockingSplitter::RemoveChildAt

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 81 · function

```
void SDockingSplitter::RemoveChildAt(int32 IndexOfChildToRemove)
```

AST · строки 81–86

```
84 Вызывает Children.RemoveAt(IndexOfChildToRemove)
85 Вызывает Splitter->RemoveAt(IndexOfChildToRemove)
```

<a id="sym-1555132"></a>

## SDockingSplitter::DoesDirectionMatchOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 88 · function

```
bool SDockingSplitter::DoesDirectionMatchOrientation(SDockingNode::RelativeDirection InDirection,EOrientation InOrientation)
```

AST · строки 88–93

```
90 Возвращает ( (InDirection == SDockingNode::LeftOf || InDirection == SDockingNode::RightOf) && InOrientation == Orient_Horizontal ) || ( (InDirection == SDockingNode::Above || InDirection == SDockingNode::Below) && InOrientation == Orient_Vertical )
```

<a id="sym-1555133"></a>

## SDockingSplitter::MostResponsibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 95 · function

```
SDockingNode::ECleanupRetVal SDockingSplitter::MostResponsibility(SDockingNode::ECleanupRetVal A,SDockingNode::ECleanupRetVal B)
```

Возвращает результат FMath::Min с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает FMath::Min(A, B)
```

<a id="sym-1555134"></a>

## SDockingSplitter::AdjustDockedTabsIfNeeded

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 100 · function

```
void SDockingSplitter::AdjustDockedTabsIfNeeded()
```

AST · строки 100–139

```
102 Объявляет — TSharedPtr<SDockingArea> DockingArea = nullptr;
104 Если (ParentNodePtr != nullptr && ParentNodePtr.IsValid())
106   Записывает в DockingArea значение ParentNodePtr.Pin()->GetDockArea().ToSharedRef()
108 Иначе
108   Если (GetNodeType() == DockArea)
110     Записывает в DockingArea значение StaticCastSharedRef<SDockingArea>(AsShared())
114 Если (DockingArea != nullptr && DockingArea->GetParentWindow().IsValid())
116   Перебор — for (const TSharedRef<SDockingNode>& ChildNode : Children)
122     Если (ChildNode->GetNodeType() == DockTabStack && ChildNode->GetVisibility() == EVisibility::Visible)
124       Объявляет — TSharedRef<SDockingTabStack> TabStack = StaticCastSharedRef<SDockingTabStack>(ChildNode);
125       Если (TabStack->IsTabWellHidden())
127         Вызывает TabStack->SetTabWellHidden(false)
129       Выходит из ближайшего цикла или switch — break;
132     Иначе
132       Если (ChildNode->GetNodeType() == DockSplitter)
134         Объявляет — TSharedRef<SDockingSplitter> ChildSplitter = StaticCastSharedRef<SDockingSplitter>(ChildNode);
135         Вызывает ChildSplitter->AdjustDockedTabsIfNeeded()
```

<a id="sym-1555135"></a>

## SDockingSplitter::CleanUpNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 141 · function

```
SDockingNode::ECleanupRetVal SDockingSplitter::CleanUpNodes()
```

AST · строки 141–240

```
143 Объявляет — ECleanupRetVal ThisNodePurpose = NoTabsUnderNode;
145 Цикл — for( int32 ChildIndex = 0; ChildIndex < Children.Num(); )
147   Объявляет — const TSharedRef<SDockingNode>& ChildNode = Children[ChildIndex];
148   Объявляет — const ECleanupRetVal ChildNodePurpose = ChildNode->CleanUpNodes();
149   Записывает в ThisNodePurpose значение MostResponsibility( ThisNodePurpose, ChildNodePurpose )
151   Выбор ветви — switch( ChildNode->GetNodeType() )
153     Ветка SDockingNode::DockTabStack
155       Объявляет — TSharedRef<SDockingTabStack> ChildAsStack = StaticCastSharedRef<SDockingTabStack>(ChildNode);
156       Если (ChildNodePurpose == NoTabsUnderNode)
159         Вызывает RemoveChildAt(ChildIndex)
161       Иначе
164         Операция — ++ChildIndex
167       Выходит из ближайшего цикла или switch — break;
169     Ветка SDockingNode::DockSplitter
171       Объявляет — TSharedRef<SDockingSplitter> ChildAsSplitter = StaticCastSharedRef<SDockingSplitter>(ChildNode);
172       Если (ChildNodePurpose == NoTabsUnderNode)
175         Вызывает RemoveChildAt(ChildIndex)
177       Иначе
179         Если ( ChildAsSplitter->Children.Num() == 1 || (ChildAsSplitter->GetOrientation() == this->GetOrientation()) )
181           Объявляет — const float GrandchildCoefficientScale = ChildAsSplitter->GetSizeCoefficient() / ChildAsSplitter->ComputeChildCoefficientTotal();
183           Вызывает RemoveChildAt(ChildIndex)
185           Цикл — for(int32 GrandchildIndex=0; GrandchildIndex < ChildAsSplitter->Children.Num(); ++GrandchildIndex)
187             Объявляет — const TSharedRef<SDockingNode> GrandchildNode = ChildAsSplitter->Children[GrandchildIndex];
188             Вызывает GrandchildNode->SetSizeCoefficient( GrandchildNode->GetSizeCoefficient() * GrandchildCoefficientScale )
189             Вызывает AddChildNode(GrandchildNode, ChildIndex)
190             Операция — ChildIndex++
193         Иначе
196           Операция — ChildIndex++
200       Выходит из ближайшего цикла или switch — break;
202     Ветка default
204       Вызывает ensureMsgf( false, TEXT("Unknown node type.") )
206       Выходит из ближайшего цикла или switch — break;
207   Операция — ;
212 Если ( this->Children.Num() == 1 && (this->Children[0]->GetNodeType() == SDockingNode::DockSplitter || this->Children[0]->GetNodeType() == SDockingNode::DockArea) )
214   Объявляет — TSharedRef<SDockingSplitter> SoleChild = StaticCastSharedRef<SDockingSplitter>( this->Children[0] );
215   Вызывает this->RemoveChildAt(0)
216   Вызывает this->Splitter->SetOrientation( SoleChild->GetOrientation() )
218   Объявляет — const float GrandchildCoefficientScale = SoleChild->GetSizeCoefficient() / SoleChild->ComputeChildCoefficientTotal();
220   Цикл — for (int32 GrandchildIndex=0; GrandchildIndex < SoleChild->Children.Num(); ++GrandchildIndex)
222     Объявляет — const TSharedRef<SDockingNode>& Grandchild = SoleChild->Children[GrandchildIndex];
223     Вызывает Grandchild->SetSizeCoefficient( Grandchild->GetSizeCoefficient() * GrandchildCoefficientScale )
224     Вызывает this->AddChildNode( Grandchild )
228 Если (ThisNodePurpose == HistoryTabsUnderNode)
232   Объявляет — const bool bIsDockArea = !(this->ParentNodePtr.IsValid());
233   Если (!bIsDockArea)
235     Вызывает SetVisibility(EVisibility::Collapsed)
239 Возвращает ThisNodePurpose
```

<a id="sym-1555136"></a>

## SDockingSplitter::ComputeChildCoefficientTotal

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 242 · function

```
float SDockingSplitter::ComputeChildCoefficientTotal() const
```

AST · строки 242–250

```
244 Объявляет — float CoefficientTotal = 0;
245 Цикл — for( int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex )
247   Обновляет CoefficientTotal операцией += с Children[ChildIndex]->GetSizeCoefficient()
249 Возвращает CoefficientTotal
```

<a id="sym-1555137"></a>

## SDockingSplitter::PlaceNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 252 · function

```
void SDockingSplitter::PlaceNode(const TSharedRef<SDockingNode> & NodeToPlace,SDockingNode::RelativeDirection Direction,const TSharedRef<SDockingNode> & RelativeToMe)
```

AST · строки 252–299

```
254 Объявляет — const bool bDirectionMatches = DoesDirectionMatchOrientation( Direction, this->Splitter->GetOrientation() );
255 Объявляет — const bool bHasOneChild = (Children.Num() == 1);
257 Если ( !bDirectionMatches )
261   Объявляет — const EOrientation NewOrientation = (this->Splitter->GetOrientation() == Orient_Horizontal) ? Orient_Vertical : Orient_Horizontal;
265   Если ( bHasOneChild )
269     Вызывает this->Splitter->SetOrientation( NewOrientation )
271   Иначе
278     Объявляет — TSharedRef<SDockingSplitter> NewSplitter = SNew(SDockingSplitter, FTabManager::NewSplitter()->SetOrientation(NewOrientation) );
279     Вызывает this->ReplaceChild( RelativeToMe, NewSplitter )
280     Вызывает NewSplitter->AddChildNode(RelativeToMe)
281     Возвращает NewSplitter->PlaceNode( NodeToPlace, Direction, RelativeToMe )
287 Объявляет — const int32 RelativeToMeIndex = Children.Find( RelativeToMe );
288 Вызывает check( RelativeToMeIndex != INDEX_NONE )
291 Если ( Direction == LeftOf || Direction == Above )
293   Возвращает this->AddChildNode( NodeToPlace, RelativeToMeIndex )
295 Иначе
297   Возвращает this->AddChildNode( NodeToPlace, RelativeToMeIndex + 1 )
```

<a id="sym-1555138"></a>

## SDockingSplitter::SetOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 301 · function

```
void SDockingSplitter::SetOrientation(EOrientation NewOrientation)
```

Передаёт управление Splitter->SetOrientation с аргументами NewOrientation. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает Splitter->SetOrientation(NewOrientation)
```

<a id="sym-1555139"></a>

## SDockingSplitter::GetChildNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 306 · function

```
const TArray<TSharedRef<SDockingNode>> & SDockingSplitter::GetChildNodes() const
```

Границы Ctags · строки 306–309

```
308 Возвращает Children
```

<a id="sym-1555140"></a>

## SDockingSplitter::GetChildNodesRecursively

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 311 · function

```
TArray<TSharedRef<SDockingNode>> SDockingSplitter::GetChildNodesRecursively() const
```

AST · строки 311–324

```
313 Объявляет — TArray< TSharedRef<SDockingNode> > ChildNodes;
314 Цикл — for (int32 i = 0; i < Children.Num(); ++i)
316   Объявляет — const TSharedRef<SDockingNode>& Child = Children[i];
317   Вызывает ChildNodes.Add(Child)
318   Если (Child->GetNodeType() == SDockingNode::DockSplitter || Child->GetNodeType() == SDockingNode::DockArea)
320     Обновляет ChildNodes операцией += с StaticCastSharedRef<SDockingSplitter>(Child)->GetChildNodesRecursively()
323 Возвращает ChildNodes
```

<a id="sym-1555141"></a>

## SDockingSplitter::GetAllChildTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 326 · function

```
TArray<TSharedRef<SDockTab>> SDockingSplitter::GetAllChildTabs() const
```

AST · строки 326–335

```
328 Объявляет — TArray<TSharedRef<SDockTab>> ChildTabs;
329 Цикл — for (int32 i = 0; i < Children.Num(); ++i)
331   Объявляет — const TSharedRef<SDockingNode>& Child = Children[i];
332   Вызывает ChildTabs.Append(Child->GetAllChildTabs())
334 Возвращает ChildTabs
```

<a id="sym-1555142"></a>

## SDockingSplitter::GetNumTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 338 · function

```
int32 SDockingSplitter::GetNumTabs() const
```

AST · строки 338–348

```
340 Объявляет — int32 NumTabs = 0;
341 Цикл — for (int32 i = 0; i < Children.Num(); ++i)
343   Объявляет — const TSharedRef<SDockingNode>& Child = Children[i];
344   Обновляет NumTabs операцией += с Child->GetNumTabs()
347 Возвращает NumTabs
```

<a id="sym-1555143"></a>

## SDockingSplitter::GetOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 350 · function

```
EOrientation SDockingSplitter::GetOrientation() const
```

Возвращает результат Splitter->GetOrientation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает Splitter->GetOrientation()
```

<a id="sym-1555144"></a>

## SDockingSplitter::GatherPersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 356 · function

```
TSharedPtr<FTabManager::FLayoutNode> SDockingSplitter::GatherPersistentLayout() const
```

AST · строки 356–379

```
359 Объявляет — bool bHaveLayoutData = false;
361 Объявляет — TSharedRef<FTabManager::FSplitter> PersistentNode = FTabManager::NewSplitter() ->SetOrientation(this->GetOrientation()) ->SetSizeCoefficient(this->GetSizeCoefficient());
365 Цикл — for (int32 ChildIndex=0; ChildIndex < Children.Num(); ++ChildIndex)
367   Объявляет — TSharedPtr<FTabManager::FLayoutNode> PersistentChild = Children[ChildIndex]->GatherPersistentLayout();
368   Если ( PersistentChild.IsValid() )
370     Записывает в bHaveLayoutData значение true
371     Вызывает PersistentNode->Split( PersistentChild.ToSharedRef() )
375 Возвращает (bHaveLayoutData) ? PersistentNode : TSharedPtr<FTabManager::FLayoutNode>()
```

<a id="sym-1555145"></a>

## SDockingSplitter::FindTabStackToHouseWindowControls

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 382 · function

```
TSharedRef<SDockingTabStack> SDockingSplitter::FindTabStackToHouseWindowControls() const
```

AST · строки 382–389

```
384 Ветка препроцессора — #if PLATFORM_MAC
385   Возвращает StaticCastSharedRef<SDockingTabStack>(this->FindTabStack(ETabStackToFind::UpperLeft))
386   Ветка препроцессора — #else
387     Возвращает StaticCastSharedRef<SDockingTabStack>(this->FindTabStack(ETabStackToFind::UpperRight))
```

<a id="sym-1555146"></a>

## SDockingSplitter::FindTabStackToHouseWindowIcon

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 391 · function

```
TSharedRef<SDockingTabStack> SDockingSplitter::FindTabStackToHouseWindowIcon() const
```

AST · строки 391–394

```
393 Возвращает StaticCastSharedRef<SDockingTabStack>(this->FindTabStack(ETabStackToFind::UpperLeft))
```

<a id="sym-1555147"></a>

## SDockingSplitter::FindTabStack

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 396 · function

```
TSharedRef<SDockingNode> SDockingSplitter::FindTabStack(ETabStackToFind FindMe) const
```

AST · строки 396–448

```
398 Объявляет — auto FindFirstVisibleChild = [this]() -> TSharedRef<SDockingNode> { for (auto ChildNode : Children) { if (ChildNode->GetVisibility() == EVisibility::Visible) { return ChildNode; } } // We might find and modify some invisible nodes. Not a problem. return Children[0]; };
412 Объявляет — auto FindLastVisibleChild = [this]() -> TSharedRef<SDockingNode> { for (int32 i = Children.Num() - 1; i >= 0; --i) { const TSharedRef<SDockingNode>& ChildNode = Children[i]; if (ChildNode->GetVisibility() == EVisibility::Visible) { return ChildNode; } } // We might find and modify some invisible nodes. Not a problem. return Children.Last(); };
430 Объявляет — TSharedRef<SDockingNode> Candidate = (FindMe == ETabStackToFind::UpperLeft || this->GetOrientation() == Orient_Vertical) ? FindFirstVisibleChild() : Children.Last();
434 Объявляет — const SDockingNode::Type CandidateType = Candidate->GetNodeType();
435 Если (CandidateType == DockTabStack)
437   Возвращает Candidate
439 Иначе
439   Если ( ensure(CandidateType == DockArea || CandidateType == DockSplitter) )
441     Возвращает StaticCastSharedRef<SDockingSplitter>(Candidate)->FindTabStack(FindMe)
443   Иначе
445     Возвращает Candidate
```

<a id="sym-1555148"></a>

## SDockingSplitter::FindTabStack::__anon0cdcd5ef0102

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 399 · function

```
TSharedRef<SDockingNode> SDockingSplitter::FindTabStack::__anon0cdcd5ef0102()
```

Лямбда AST · строки 399–410

```
398 Захват лямбды — [this]
400 Перебор — for (auto ChildNode : Children)
402   Если (ChildNode->GetVisibility() == EVisibility::Visible)
404     Возвращает ChildNode
409 Возвращает Children[0]
```

<a id="sym-1555149"></a>

## SDockingSplitter::FindTabStack::__anon0cdcd5ef0202

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 413 · function

```
TSharedRef<SDockingNode> SDockingSplitter::FindTabStack::__anon0cdcd5ef0202()
```

Лямбда AST · строки 413–425

```
412 Захват лямбды — [this]
414 Цикл — for (int32 i = Children.Num() - 1; i >= 0; --i)
416   Объявляет — const TSharedRef<SDockingNode>& ChildNode = Children[i];
417   Если (ChildNode->GetVisibility() == EVisibility::Visible)
419     Возвращает ChildNode
424 Возвращает Children.Last()
```

<a id="sym-1555150"></a>

## SDockingSplitter::GetSizeRule

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.cpp, строка 450 · function

```
SSplitter::ESizeRule SDockingSplitter::GetSizeRule() const
```

AST · строки 450–468

```
452 Если (Children.Num() > 0)
454   Перебор — for (const TSharedRef<SDockingNode>& ChildNode : Children)
456     Если (ChildNode->GetSizeRule() == SSplitter::FractionOfParent)
458       Возвращает SSplitter::FractionOfParent
462   Возвращает SSplitter::SizeToContent
464 Иначе
466   Возвращает SSplitter::FractionOfParent
```

<a id="sym-1555151"></a>

## SDockingSplitter::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 16 · function

```
SDockingSplitter::SLATE_BEGIN_ARGS(SDockingSplitter)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1555152"></a>

## SDockingSplitter::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 17 · prototype

```
SDockingSplitter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1555153"></a>

## SDockingSplitter::GetNodeType

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 21 · function

```
Type SDockingSplitter::GetNodeType() const
```

AST · строки 21–24

```
23 Возвращает SDockingNode::DockSplitter
```

<a id="sym-1555154"></a>

## SDockingSplitter::AddChildNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 33 · prototype

```
void SDockingSplitter::AddChildNode(const TSharedRef<SDockingNode> & InChild,int32 InLocation=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555127)

Комментарий исходника

```
Add a new child dock node at the desired location.
Assumes this DockNode is a splitter.

@param InChild      The DockNode child to add.
@param InLocation   Index at which to add; INDEX_NONE (default) adds to the end of the list
```

<a id="sym-1555155"></a>

## SDockingSplitter::ReplaceChild

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 41 · prototype

```
void SDockingSplitter::ReplaceChild(const TSharedRef<SDockingNode> & InChildToReplace,const TSharedRef<SDockingNode> & Replacement)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555129)

Комментарий исходника

```
Replace the child InChildToReplace with Replacement

@param InChildToReplace     The child of this node to replace
@param Replacement          What to replace with
```

<a id="sym-1555156"></a>

## SDockingSplitter::RemoveChild

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 48 · prototype

```
void SDockingSplitter::RemoveChild(const TSharedRef<SDockingNode> & ChildToRemove)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555130)

Комментарий исходника

```
Remove a child node from the splitter

@param ChildToRemove    The child node to remove from this splitter
```

<a id="sym-1555157"></a>

## SDockingSplitter::RemoveChildAt

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 55 · prototype

```
void SDockingSplitter::RemoveChildAt(int32 IndexOfChildToRemove)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555131)

Комментарий исходника

```
Remove a child at this index

@param IndexOfChildToRemove    Remove a child at this index
```

<a id="sym-1555158"></a>

## SDockingSplitter::PlaceNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 65 · prototype

```
void SDockingSplitter::PlaceNode(const TSharedRef<SDockingNode> & NodeToPlace,SDockingNode::RelativeDirection Direction,const TSharedRef<SDockingNode> & RelativeToMe)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555137)

Комментарий исходника

```
Inserts NodeToPlace next to RelativeToMe.
Next to means above, below, left or right of RelativeToMe.

@param NodeToPlace        The node to insert.
@param Direction          Where to insert relative to the other node
@param RelativeToMove     Insert relative to this node.
```

<a id="sym-1555159"></a>

## SDockingSplitter::SetOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 68 · prototype

```
void SDockingSplitter::SetOrientation(EOrientation NewOrientation)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555138)

Комментарий исходника

```
Sets the orientation of this splitter
```

<a id="sym-1555160"></a>

## SDockingSplitter::GetChildNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 71 · prototype

```
const TArray<TSharedRef<SDockingNode>> & SDockingSplitter::GetChildNodes() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555139)

Комментарий исходника

```
Gets an array of all child dock nodes
```

<a id="sym-1555161"></a>

## SDockingSplitter::GetChildNodesRecursively

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 74 · prototype

```
TArray<TSharedRef<SDockingNode>> SDockingSplitter::GetChildNodesRecursively() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555140)

Комментарий исходника

```
Gets an array of all child dock nodes and all of their child dock nodes and so on
```

<a id="sym-1555162"></a>

## SDockingSplitter::GetAllChildTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 77 · prototype

```
TArray<TSharedRef<SDockTab>> SDockingSplitter::GetAllChildTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555141)

Комментарий исходника

```
Recursively searches through all children looking for child tabs
```

<a id="sym-1555163"></a>

## SDockingSplitter::GetNumTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 80 · prototype

```
int32 SDockingSplitter::GetNumTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555142)

Комментарий исходника

```
Gets the number of tabs in all children recursively
```

<a id="sym-1555164"></a>

## SDockingSplitter::GetSizeRule

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 83 · prototype

```
SSplitter::ESizeRule SDockingSplitter::GetSizeRule() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555150)

Комментарий исходника

```
Should this node auto-size or be a percentage of its parent size
```

<a id="sym-1555165"></a>

## SDockingSplitter::GetSizeCoefficientForSlot

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 86 · prototype

```
float SDockingSplitter::GetSizeCoefficientForSlot(int32 Index) const
```

Комментарий исходника

```
Gets the size coefficient of a given child dock node
```

<a id="sym-1555166"></a>

## SDockingSplitter::GetOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 89 · prototype

```
EOrientation SDockingSplitter::GetOrientation() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555143)

Комментарий исходника

```
Gets the orientation of this splitter
```

<a id="sym-1555167"></a>

## SDockingSplitter::GatherPersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 91 · prototype

```
TSharedPtr<FTabManager::FLayoutNode> SDockingSplitter::GatherPersistentLayout() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555144)

<a id="sym-1555168"></a>

## SDockingSplitter::FindTabStackToHouseWindowControls

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 97 · prototype

```
TSharedRef<SDockingTabStack> SDockingSplitter::FindTabStackToHouseWindowControls() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555145)

Комментарий исходника

```
The tab stack which would be appropriate to use for showing the minimize/maximize/close buttons.
On Windows it is the upper right most. On Mac the upper left most.
```

<a id="sym-1555169"></a>

## SDockingSplitter::FindTabStackToHouseWindowIcon

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 100 · prototype

```
TSharedRef<SDockingTabStack> SDockingSplitter::FindTabStackToHouseWindowIcon() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555146)

Комментарий исходника

```
Which tab stack is appropriate for showing the app icon.
```

<a id="sym-1555170"></a>

## SDockingSplitter::DoesDirectionMatchOrientation

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 105 · prototype

```
bool SDockingSplitter::DoesDirectionMatchOrientation(SDockingNode::RelativeDirection InDirection,EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555132)

Комментарий исходника

```
Is the docking direction (left, right, above, below) match the orientation (horizontal vs. vertical)
```

<a id="sym-1555171"></a>

## SDockingSplitter::MostResponsibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 107 · prototype

```
SDockingNode::ECleanupRetVal SDockingSplitter::MostResponsibility(SDockingNode::ECleanupRetVal A,SDockingNode::ECleanupRetVal B)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555133)

<a id="sym-1555172"></a>

## SDockingSplitter::CleanUpNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 109 · prototype

```
SDockingNode::ECleanupRetVal SDockingSplitter::CleanUpNodes()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555135)

<a id="sym-1555173"></a>

## SDockingSplitter::OnResized

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 111 · prototype

```
void SDockingSplitter::OnResized()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555128)

<a id="sym-1555174"></a>

## SDockingSplitter::ComputeChildCoefficientTotal

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 113 · prototype

```
float SDockingSplitter::ComputeChildCoefficientTotal() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555136)

<a id="sym-1555175"></a>

## SDockingSplitter::FindTabStack

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 122 · prototype

```
TSharedRef<SDockingNode> SDockingSplitter::FindTabStack(ETabStackToFind FindMe) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555147)

Комментарий исходника

```
Helper: Finds the upper left or the upper right tab stack in the hierarchy
```

<a id="sym-1555176"></a>

## SDockingSplitter::AdjustDockedTabsIfNeeded

Source/Runtime/Slate/Private/Framework/Docking/SDockingSplitter.h, строка 134 · prototype

```
void SDockingSplitter::AdjustDockedTabsIfNeeded()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555134)

Комментарий исходника

```
As the Dock area is updating after clean up of any added, removed, or newly shown Dock areas or tabs,
  the tabs/tab well may need adjusting. Use this for post clean up docked tab adjustments.
```

<a id="sym-1555177"></a>

## SDocumentAreaWidget::MakeDocumentAreaWidget

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 35 · function

```
TSharedRef<class SWidget> SDocumentAreaWidget::MakeDocumentAreaWidget()
```

AST · строки 35–46

```
37 Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text(LOCTEXT("DocumentArea", "Document Area") ) .TextStyle( FCoreStyle::Get(), "EmbossedText" ) ]
```

<a id="sym-1555178"></a>

## SDockingTabStack::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 50 · function

```
void SDockingTabStack::Construct(const FArguments & InArgs,const TSharedRef<FTabManager::FStack> & PersistentNode)
```

AST с фрагментами · строки 50–236

```
52 Вызывает BindTabCommands()
54 Записывает в Tabs значение PersistentNode->Tabs
55 Вызывает this->SetSizeCoefficient(PersistentNode->GetSizeCoefficient())
56 Записывает в NodeMinSize значение PersistentNode->GetMinSize()
59 Записывает в bShowingTitleBarArea значение false
61 Записывает в bIsDocumentArea значение InArgs._IsDocumentArea
63 Записывает в InlineContentAreaLeft значение nullptr
64 Записывает в InlineContentAreaRight значение nullptr
65 Записывает в TitleBarSlot значение nullptr
69 Записывает в ShowHideTabWell значение FCurveSequence(0,0.15f)
70 Если (PersistentNode->bHideTabWell)
72   Вызывает ShowHideTabWell.JumpToStart()
74 Иначе
76   Вызывает ShowHideTabWell.JumpToEnd()
95 Объявляет — const FButtonStyle* const UnhideTabWellButtonStyle = &FCoreStyle::Get().GetWidgetStyle< FButtonStyle >( "Docking.UnhideTabwellButton" );
98 Записывает в TitleBarContent значение SNew(SOverlay) + SOverlay::Slot() [ SNew(SHorizontalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SHorizontalBox::Slot() .AutoWidth() .Expose(InlineContentAreaLeft) + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Bottom) .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSpacer) .Visibility(this, &SDockingTabStack::GetMaximizeSpacerVisibility) .Size(FVector2D(0.0f, 10.0f)) ] + SVerticalBox::Slot() .AutoHeight() [ // TabWell SAssignNew(TabWell, SDockingTabWell) .ParentStackNode(SharedThis(this)) ] ] + SHorizontalBox::Slot() .AutoWidth() .Expose(InlineContentAreaRight) .Padding(5.0f, 0.0f, 0.0f, 0.0f) .VAlign(VAlign_Center) ]
139 Операция — ChildSlot [ SNew(SVerticalBox) .Visibility( EVisibility::SelfHitTestInvisible ) + SVerticalBox::Slot() .AutoHeight() [ // tab well area SNew(SBorder) .Visibility(this, &SDockingTabStack::GetTabWellVisibility) .DesiredSizeScale(this, &SDockingTabStack::GetTabWellScale) .BorderImage(this, &SDockingTabStack::GetTabStackBorderImage) .VAlign(VAlign_Bottom) .OnMouseButtonDown(this, &SDockingTabStack::TabWellRightClicked) .Padding(0.0f) [ SNew(SVerticalBox) .Visibility(EVisibility::SelfHitTestInvisible) + SVerticalBox::Slot() .Expose(TitleBarSlot) .AutoHeight() + SVerticalBox::Slot() .AutoHeight() [ SNew(SImage) .Image(this, &SDockingTabStack::GetTabWellBrush) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ // tab content area SAssignNew(OverlayManagement.ContentAreaOverlay, SOverlay) + SOverlay::Slot() [ // content goes here SAssignNew(ContentSlot, SBorder) .BorderImage(this, &SDockingTabStack::GetContentAreaBrush) .Padding(this, &SDockingTabStack::GetContentPadding) .Clipping(EWidgetClipping::ClipToBounds) .IsEnabled(this, &SDockingTabStack::IsContentEnabled) [ SNew(STextBlock) .Text(LOCTEXT("EmptyTabMessage", "Empty Tab!")) ] ] + SOverlay::Slot() .Padding(0.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ // unhide tab well button (yellow triangle) SNew(SButton) .ButtonStyle(UnhideTabWellButtonStyle) .OnClicked(this, &SDockingTabStack::UnhideTabWell) .ContentPadding(0.0f) .Visibility(this, &SDockingTabStack::GetUnhideButtonVisibility) .DesiredSizeScale(this, &SDockingTabStack::GetUnhideTabWellButtonScale) .ButtonColorAndOpacity(this, &SDockingTabStack::GetUnhideTabWellButtonOpacity) .ToolTipText(LOCTEXT("UnhideTabWellToolTip", "Show Tabs")) [ // button should be big enough to show its own image SNew(SSpacer) .Size(UnhideTabWellButtonStyle->Normal.ImageSize) ] ] #if DEBUG_TAB_MANAGEMENT + SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) [ SNew(SBorder) .BorderImage(FCoreStyle::Get().GetBrush("Docking.Border")) .BorderBackgroundColor(FLinearColor(1.0f, 0.5f, 0.0f, 0.75f)) .Visibility(EVisibility::HitTestInvisible) [ SNew(STextBlock) .Text(this, &SDockingTabStack::ShowPersistentTabs) .ShadowOffset(FVector2D::UnitVector) ] ] #endif ] ]
232 Если (bIsDocumentArea)
234   Вызывает this->SetNodeContent(SDocumentAreaWidget::MakeDocumentAreaWidget(), FDockingStackOptionalContent())
```

<a id="sym-1555179"></a>

## SDockingTabStack::OnLastTabRemoved

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 238 · function

```
void SDockingTabStack::OnLastTabRemoved()
```

AST · строки 238–250

```
240 Если (!bIsDocumentArea)
244   Вызывает this->SetNodeContent(SNullWidget::NullWidget, FDockingStackOptionalContent())
246 Иначе
248   Вызывает this->SetNodeContent(SDocumentAreaWidget::MakeDocumentAreaWidget(), FDockingStackOptionalContent())
```

<a id="sym-1555180"></a>

## SDockingTabStack::OnTabClosed

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 252 · function

```
void SDockingTabStack::OnTabClosed(const TSharedRef<SDockTab> & ClosedTab,SDockingNode::ELayoutModification RemovalMethod)
```

AST · строки 252–270

```
254 Объявляет — const FTabId& TabIdBeingClosed = ClosedTab->GetLayoutIdentifier();
257 Объявляет — const bool bIsTabPersistable = TabIdBeingClosed.IsTabPersistable();
258 Если (bIsTabPersistable)
261   Если (RemovalMethod != SDockingNode::ELayoutModification::TabRemoval_Sidebar)
263     Вызывает ClosePersistentTab(TabIdBeingClosed)
266 Иначе
268   Вызывает RemovePersistentTab(TabIdBeingClosed)
```

<a id="sym-1555181"></a>

## SDockingTabStack::OnTabRemoved

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 273 · function

```
void SDockingTabStack::OnTabRemoved(const FTabId & TabId)
```

Передаёт управление RemovePersistentTab с аргументами  TabId . Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает RemovePersistentTab( TabId )
```

<a id="sym-1555182"></a>

## SDockingTabStack::OpenTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 278 · function

```
void SDockingTabStack::OpenTab(const TSharedRef<SDockTab> & InTab,int32 InsertLocationAmongActiveTabs,bool bKeepInactive)
```

AST · строки 278–317

```
280 Объявляет — const int32 InsertIndex = OpenPersistentTab(InTab->GetLayoutIdentifier(), InsertLocationAmongActiveTabs);
283 Вызывает InTab->SetTabManager(GetDockArea()->GetTabManager())
285 Объявляет — const FTabId TabId = InTab->GetLayoutIdentifier();
288 Объявляет — const FTabManager::FTab* TabInfo = Tabs.FindByPredicate([TabId](const FTabManager::FTab& TestTab) {return TestTab.TabId == TabId; });
289 Если (!TabInfo)
291   Завершает вызов без значения
294 Если (TabInfo->TabState == ETabState::SidebarTab)
296   Объявляет — FSidebarTabLists SidebarLists;
297   Если (TabInfo->SidebarLocation == ESidebarLocation::Left)
299     Вызывает SidebarLists.LeftSidebarTabs.Add(InTab)
301   Иначе
303     Вызывает ensure(TabInfo->SidebarLocation == ESidebarLocation::Right)
304     Вызывает SidebarLists.RightSidebarTabs.Add(InTab)
307   Вызывает AddSidebarTab(InTab)
308   Вызывает GetDockArea()->AddSidebarTabsFromRestoredLayout(SidebarLists)
310 Иначе
312   Вызывает AddTabWidget(InTab, InsertIndex, bKeepInactive)
313   Вызывает OnLiveTabAdded()
314   Вызывает TabWell->RefreshParentContent()
```

<a id="sym-1555183"></a>

## SDockingTabStack::OpenTab::__anon868ab4050102

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 288 · function

```
SDockingTabStack::OpenTab::__anon868ab4050102(const FTabManager::FTab& TestTab)
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — [TabId]
288 Возвращает TestTab.TabId == TabId
```

<a id="sym-1555184"></a>

## SDockingTabStack::AddTabWidget

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 319 · function

```
void SDockingTabStack::AddTabWidget(const TSharedRef<SDockTab> & InTab,int32 AtLocation,bool bKeepInactive)
```

AST · строки 319–336

```
321 Вызывает TabWell->AddTab(InTab, AtLocation, bKeepInactive)
323 Если ( IsTabWellHidden() && TabWell->GetNumTabs() > 1 )
325   Вызывает SetTabWellHidden(false)
329 Вызывает HideCross()
330 Объявляет — TSharedPtr<SDockingArea> ParentDockArea = GetDockArea();
331 Если (ParentDockArea.IsValid())
333   Вызывает ParentDockArea->HideCross()
```

<a id="sym-1555185"></a>

## SDockingTabStack::AddSidebarTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 338 · function

```
void SDockingTabStack::AddSidebarTab(const TSharedRef<SDockTab> & InTab)
```

Передаёт управление InTab->SetParent с аргументами TabWell. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает InTab->SetParent(TabWell)
```

<a id="sym-1555186"></a>

## SDockingTabStack::GetTabSidebarSizeCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 343 · function

```
float SDockingTabStack::GetTabSidebarSizeCoefficient(const TSharedRef<SDockTab> & InTab)
```

AST · строки 343–352

```
345 Объявляет — FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
346 Если (Tab)
348   Возвращает Tab->SidebarSizeCoefficient
351 Возвращает 0
```

<a id="sym-1555187"></a>

## SDockingTabStack::SetTabSidebarSizeCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 354 · function

```
void SDockingTabStack::SetTabSidebarSizeCoefficient(const TSharedRef<SDockTab> & InTab,float InSizeCoefficient)
```

AST · строки 354–361

```
356 Объявляет — FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
357 Если (Tab)
359   Записывает в Tab->SidebarSizeCoefficient значение InSizeCoefficient
```

<a id="sym-1555188"></a>

## SDockingTabStack::IsTabPinnedInSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 363 · function

```
bool SDockingTabStack::IsTabPinnedInSidebar(const TSharedRef<SDockTab> & InTab)
```

AST · строки 363–372

```
365 Объявляет — FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
366 Если (Tab)
368   Возвращает Tab->bPinnedInSidebar
371 Возвращает false
```

<a id="sym-1555189"></a>

## SDockingTabStack::SetTabPinnedInSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 374 · function

```
void SDockingTabStack::SetTabPinnedInSidebar(const TSharedRef<SDockTab> & InTab,bool bPinnedInSidebar)
```

AST · строки 374–381

```
376 Объявляет — FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
377 Если (Tab)
379   Записывает в Tab->bPinnedInSidebar значение bPinnedInSidebar
```

<a id="sym-1555190"></a>

## SDockingTabStack::IsTabLocked

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 383 · function

```
bool SDockingTabStack::IsTabLocked(const TSharedRef<const SDockTab> & InTab) const
```

AST · строки 383–392

```
385 Объявляет — const FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
386 Если (Tab)
388   Возвращает Tab->bIsLockedInPlace.Get(false)
391 Возвращает false
```

<a id="sym-1555191"></a>

## SDockingTabStack::SetTabLocked

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 394 · function

```
void SDockingTabStack::SetTabLocked(const TSharedRef<const SDockTab> & InTab,TOptional<bool> bInLocked)
```

AST · строки 394–401

```
396 Объявляет — FTabManager::FTab* Tab = Tabs.FindByPredicate(FTabMatcher(InTab->GetLayoutIdentifier()));
397 Если (Tab)
399   Записывает в Tab->bIsLockedInPlace значение bInLocked
```

<a id="sym-1555192"></a>

## SDockingTabStack::GetTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 403 · function

```
const TSlotlessChildren<SDockTab> & SDockingTabStack::GetTabs() const
```

Возвращает результат TabWell->GetTabs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 403–406

```
405 Возвращает TabWell->GetTabs()
```

<a id="sym-1555193"></a>

## SDockingTabStack::GetNumTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 408 · function

```
int32 SDockingTabStack::GetNumTabs() const
```

Возвращает результат TabWell->GetNumTabs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает TabWell->GetNumTabs()
```

<a id="sym-1555194"></a>

## SDockingTabStack::HasTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 413 · function

```
bool SDockingTabStack::HasTab(const struct FTabMatcher & TabMatcher) const
```

AST · строки 413–416

```
415 Возвращает Tabs.IndexOfByPredicate(TabMatcher) != INDEX_NONE
```

<a id="sym-1555195"></a>

## SDockingTabStack::GetTabStackGeometry

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 418 · function

```
FGeometry SDockingTabStack::GetTabStackGeometry() const
```

Возвращает результат GetTickSpaceGeometry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает GetTickSpaceGeometry()
```

<a id="sym-1555196"></a>

## SDockingTabStack::RemoveClosedTabsWithName

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 423 · function

```
void SDockingTabStack::RemoveClosedTabsWithName(FName InName)
```

AST · строки 423–437

```
425 Цикл — for (int32 TabIndex=0; TabIndex < Tabs.Num(); )
427   Объявляет — const FTabManager::FTab& ThisTab = Tabs[TabIndex];
428   Если ( ThisTab.TabState == ETabState::ClosedTab && ThisTab.TabId == InName )
430     Вызывает Tabs.RemoveAtSwap(TabIndex)
432   Иначе
434     Операция — ++TabIndex
```

<a id="sym-1555197"></a>

## SDockingTabStack::IsShowingLiveTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 439 · function

```
bool SDockingTabStack::IsShowingLiveTabs() const
```

AST · строки 439–442

```
441 Возвращает this->TabWell->GetNumTabs() > 0
```

<a id="sym-1555198"></a>

## SDockingTabStack::BringToFront

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 444 · function

```
void SDockingTabStack::BringToFront(const TSharedRef<SDockTab> & TabToBringToFront)
```

Передаёт управление TabWell->BringTabToFront с аргументами TabToBringToFront. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает TabWell->BringTabToFront(TabToBringToFront)
```

<a id="sym-1555199"></a>

## SDockingTabStack::SetNodeContent

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 449 · function

```
void SDockingTabStack::SetNodeContent(const TSharedRef<SWidget> & InContent,const FDockingStackOptionalContent & OptionalContent)
```

AST · строки 449–463

```
451 Вызывает ContentSlot->SetContent(InContent)
452 Операция — (*InlineContentAreaLeft)[OptionalContent.ContentLeft]
453 Операция — (*InlineContentAreaRight)[OptionalContent.ContentRight]
455 Если (TabWell->GetForegroundTab())
457   Если (TSharedPtr<SWindow> ParentWindow = TabWell->GetForegroundTab()->GetParentWindow())
459     Вызывает ParentWindow->GetTitleBar()->UpdateBackgroundContent(OptionalContent.TitleBarContentRight)
```

<a id="sym-1555200"></a>

## SDockingTabStack::OnDragOver

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 465 · function

```
FReply SDockingTabStack::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 465–488

```
467 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
468 Если ( DragDropOperation.IsValid() )
470   Если (DragDropOperation->CanDockInNode(SharedThis(this), FDockingDragOperation::DockingViaTarget))
472     Объявляет — FGeometry OverlayGeometry = this->FindChildGeometry( MyGeometry, OverlayManagement.ContentAreaOverlay.ToSharedRef() );
474     Если ( OverlayGeometry.IsUnderLocation( DragDropEvent.GetScreenSpacePosition() ) )
476       Вызывает ShowCross()
478     Иначе
480       Вызывает HideCross()
483     Возвращает FReply::Handled()
487 Возвращает FReply::Unhandled()
```

<a id="sym-1555201"></a>

## SDockingTabStack::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 490 · function

```
void SDockingTabStack::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 490–496

```
492 Если (DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid())
494   Вызывает HideCross()
```

<a id="sym-1555202"></a>

## SDockingTabStack::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 498 · function

```
FReply SDockingTabStack::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 498–506

```
500 Если (DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid())
502   Вызывает HideCross()
505 Возвращает FReply::Unhandled()
```

<a id="sym-1555203"></a>

## SDockingTabStack::OnFocusChanging

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 508 · function

```
void SDockingTabStack::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 508–535

```
512 Если (NewWidgetPath.IsValid())
514   Если (TSharedPtr<SWidget> LastWidget = NewWidgetPath.GetLastWidget())
516     Если (LastWidget->GetType() == STabDrawer::StaticWidgetClass().GetWidgetType())
518       Завершает вызов без значения
523 Объявляет — const TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
524 Если ( ForegroundTab.IsValid() )
526   Объявляет — const bool bIsForegroundTabActive = NewWidgetPath.ContainsWidget( this );
528   Если (bIsForegroundTabActive)
531     Вызывает FGlobalTabmanager::Get()->SetActiveTab( ForegroundTab )
532     Вызывает ForegroundTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1555204"></a>

## SDockingTabStack::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 537 · function

```
FReply SDockingTabStack::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 537–561

```
539 Объявляет — const TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
541 Объявляет — const bool bIsRelevantButtonForTabFocus = MouseEvent.GetPressedButtons().Contains(EKeys::LeftMouseButton) || MouseEvent.GetPressedButtons().Contains(EKeys::RightMouseButton) || MouseEvent.GetPressedButtons().Contains(EKeys::MiddleMouseButton);
545 Если (bIsRelevantButtonForTabFocus && ForegroundTab.IsValid() && !ForegroundTab->IsActive())
547   Вызывает FGlobalTabmanager::Get()->SetActiveTab( ForegroundTab )
548   Ветка препроцессора — #if PLATFORM_LINUX
552     Возвращает FReply::Unhandled()
553     Ветка препроцессора — #else
554       Возвращает FReply::Handled()
557 Иначе
559   Возвращает FReply::Unhandled()
```

<a id="sym-1555205"></a>

## SDockingTabStack::OnKeyDown

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 563 · function

```
FReply SDockingTabStack::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 563–571

```
565 Если (ActionList->ProcessCommandBindings(InKeyEvent))
567   Возвращает FReply::Handled()
570 Возвращает SDockingNode::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1555206"></a>

## SDockingTabStack::ShowContextMenu

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 573 · function

```
void SDockingTabStack::ShowContextMenu(const TSharedRef<SDockTab> & InContextTab,const FWidgetPath & InWidgetPath)
```

AST · строки 573–584

```
575 Вызывает FSlateApplication::Get().PushMenu( AsShared(), InWidgetPath, MakeContextMenu(InContextTab), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu )
583 Вызывает InContextTab->FlashTab()
```

<a id="sym-1555207"></a>

## SDockingTabStack::OnUserAttemptingDock

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 586 · function

```
FReply SDockingTabStack::OnUserAttemptingDock(SDockingNode::RelativeDirection Direction,const FDragDropEvent & DragDropEvent)
```

AST · строки 586–602

```
588 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
589 Если ( DragDropOperation.IsValid() )
592   Вызывает CreateNewTabStackBySplitting( Direction )->OpenTab( DragDropOperation->GetTabBeingDragged().ToSharedRef() )
594   Вызывает HideCross()
596   Возвращает FReply::Handled()
598 Иначе
600   Возвращает FReply::Unhandled()
```

<a id="sym-1555208"></a>

## SDockingTabStack::GetAllChildTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 604 · function

```
TArray<TSharedRef<SDockTab>> SDockingTabStack::GetAllChildTabs() const
```

AST · строки 604–607

```
606 Возвращает GetTabs().AsArrayCopy()
```

<a id="sym-1555209"></a>

## SDockingTabStack::CloseForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 609 · function

```
void SDockingTabStack::CloseForegroundTab()
```

AST · строки 609–612

```
611 Вызывает CloseTab(TabWell->GetForegroundTab())
```

<a id="sym-1555210"></a>

## SDockingTabStack::CloseTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 614 · function

```
void SDockingTabStack::CloseTab(TSharedPtr<SDockTab> InTab)
```

AST · строки 614–620

```
616 Если (InTab.IsValid())
618   Вызывает InTab->RequestCloseTab()
```

<a id="sym-1555211"></a>

## SDockingTabStack::CloseTabsInDirectionFromForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 622 · function

```
void SDockingTabStack::CloseTabsInDirectionFromForegroundTab(ETabsToClose TabsToClose,ECloseTabsDirection Direction)
```

AST · строки 622–625

```
624 Вызывает CloseTabsInDirectionFromTab(TabWell->GetForegroundTab(), TabsToClose, Direction)
```

<a id="sym-1555212"></a>

## SDockingTabStack::CloseTabsInDirectionFromTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 627 · function

```
void SDockingTabStack::CloseTabsInDirectionFromTab(TSharedPtr<SDockTab> InTab,ETabsToClose InTabsToClose,ECloseTabsDirection InDirection)
```

AST · строки 627–658

```
629 Если (!InTab.IsValid())
631   Завершает вызов без значения
634 Объявляет — const int32 IndexOfTab = TabWell->GetTabIndex(InTab);
635 Если (IndexOfTab == INDEX_NONE)
637   Завершает вызов без значения
640 Объявляет — const int32 Increment = GetIncrementFromCloseTabsDirection(InDirection);
642 Объявляет — int32 DestroyIndex = IndexOfTab + Increment;
643 Цикл с условием — while (DestroyIndex >= 0 && DestroyIndex < TabWell->GetNumTabs())
645   Объявляет — const TSharedRef<SDockTab>& Tab = TabWell->GetTabs()[DestroyIndex];
646   Объявляет — const ETabRole VisualTabRole = Tab->GetVisualTabRole();
647   Объявляет — const bool bCanClose = (InTabsToClose == ETabsToClose::CloseAllTabs) || (InTabsToClose == ETabsToClose::CloseDocumentTabs && VisualTabRole == ETabRole::DocumentTab) || (InTabsToClose == ETabsToClose::CloseDocumentAndMajorTabs && (VisualTabRole == ETabRole::DocumentTab || VisualTabRole == ETabRole::MajorTab));
653   Если (!bCanClose || !Tab->RequestCloseTab() || InDirection == ECloseTabsDirection::Left)
655     Обновляет DestroyIndex операцией += с Increment
```

<a id="sym-1555213"></a>

## SDockingTabStack::CloseAllButForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 660 · function

```
void SDockingTabStack::CloseAllButForegroundTab(ETabsToClose TabsToClose)
```

AST · строки 660–663

```
662 Вызывает CloseAllButTab(TabWell->GetForegroundTab(), TabsToClose)
```

<a id="sym-1555214"></a>

## SDockingTabStack::CloseAllButTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 665 · function

```
void SDockingTabStack::CloseAllButTab(TSharedPtr<SDockTab> InTab,ETabsToClose InTabsToClose)
```

AST · строки 665–688

```
667 Если (!InTab.IsValid())
669   Завершает вызов без значения
672 Объявляет — int32 DestroyIndex = 0;
673 Цикл с условием — while ((TabWell->GetNumTabs() > 1) && (DestroyIndex < TabWell->GetNumTabs()))
675   Объявляет — const TSharedRef<SDockTab>& Tab = TabWell->GetTabs()[DestroyIndex];
677   Объявляет — const ETabRole VisualTabRole = Tab->GetVisualTabRole();
678   Объявляет — const bool bCanClose = (InTabsToClose == ETabsToClose::CloseAllTabs) || (InTabsToClose == ETabsToClose::CloseDocumentTabs && VisualTabRole == ETabRole::DocumentTab) || (InTabsToClose == ETabsToClose::CloseDocumentAndMajorTabs && (VisualTabRole == ETabRole::DocumentTab || VisualTabRole == ETabRole::MajorTab));
683   Если ((Tab == InTab) || !bCanClose || !Tab->RequestCloseTab())
685     Операция — ++DestroyIndex
```

<a id="sym-1555215"></a>

## SDockingTabStack::TabWellRightClicked

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 690 · function

```
FReply SDockingTabStack::TabWellRightClicked(const FGeometry & TabWellGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 690–703

```
692 Если (TabWell.IsValid() && MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
694   Если (const TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab())
696     Объявляет — const FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
697     Вызывает ShowContextMenu(ForegroundTab.ToSharedRef(), WidgetPath)
698     Возвращает FReply::Handled()
702 Возвращает FReply::Unhandled()
```

<a id="sym-1555216"></a>

## SDockingTabStack::CleanUpNodes

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 705 · function

```
SDockingNode::ECleanupRetVal SDockingTabStack::CleanUpNodes()
```

AST · строки 705–720

```
707 Если (TabWell->GetNumTabs() > 0)
709   Возвращает VisibleTabsUnderNode
711 Иначе
711   Если (Tabs.Num() > 0)
713     Вызывает SetVisibility(EVisibility::Collapsed)
714     Возвращает HistoryTabsUnderNode
716   Иначе
718     Возвращает NoTabsUnderNode
```

<a id="sym-1555217"></a>

## SDockingTabStack::MakeContextMenu

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 722 · function

```
TSharedRef<SWidget> SDockingTabStack::MakeContextMenu(const TSharedPtr<SDockTab> & InTab)
```

AST · строки 722–814

```
724 Если (!InTab.IsValid())
726   Возвращает SNullWidget::NullWidget
732 Объявляет — constexpr bool bCloseAfterSelection = true;
733 Объявляет — constexpr bool bCloseSelfOnly = false;
734 Объявляет — FMenuBuilder MenuBuilder( bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get() );
736 Вызывает MenuBuilder.BeginSection("DockingTabStackOptions", LOCTEXT("TabOptionsHeading", "Options") )
738 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CollapseTabWell", "Hide Tabs"), LOCTEXT("CollapseTabWellTooltip", "Collapses the tabs headers to save room."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDockingTabStack::ToggleTabWellVisibility ), FCanExecuteAction::CreateSP( this, &SDockingTabStack::CanHideTabWell ) ) )
748 Если (IsTabAllowedInSidebar(InTab))
750   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("MoveToSidebar", "Dock to Sidebar"), LOCTEXT("MoveToSidebarTooltip", "Moves this tab to a sidebar drawer on the side of the window closest to the tab.\nThe tab can be opened from the drawer and will automatically close again when clicking off it."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDockingTabStack::MoveTabToSidebar, InTab), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanMoveTabToSidebar, InTab) ) )
761 Вызывает MenuBuilder.EndSection()
763 Вызывает MenuBuilder.BeginSection("DockingTabStackCloseTabs")
765 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseTab", "Close"), LOCTEXT("CloseTabTooltip", "Close this tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SDockingTabStack::CloseTab, InTab), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanCloseTab, InTab) ) )
775 Объявляет — const ETabsToClose TabsToClose = ETabsToClose::CloseDocumentAndMajorTabs;
777 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseTabsToTheLeft", "Close Tabs to the Left"), LOCTEXT("CloseTabsToTheLeftTooltip", "Closes all tabs to the left of the active tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDockingTabStack::CloseTabsInDirectionFromTab, InTab, TabsToClose, ECloseTabsDirection::Left), FCanExecuteAction::CreateSP( this, &SDockingTabStack::CanCloseTabsInDirectionOfTab, InTab, ECloseTabsDirection::Left) ) )
787 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseTabsToTheRight", "Close Tabs to the Right"), LOCTEXT("CloseTabsToTheRightTooltip", "Closes all tabs to the right of the active tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDockingTabStack::CloseTabsInDirectionFromTab, InTab, TabsToClose, ECloseTabsDirection::Right), FCanExecuteAction::CreateSP( this, &SDockingTabStack::CanCloseTabsInDirectionOfTab, InTab, ECloseTabsDirection::Right) ) )
797 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseOtherTabs", "Close Other Tabs"), LOCTEXT("CloseOtherTabsTooltip", "Closes all tabs except for the active tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP( this, &SDockingTabStack::CloseAllButTab, InTab, TabsToClose ), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanCloseAllButTab, InTab) ) )
807 Вызывает MenuBuilder.EndSection()
810 Вызывает InTab->ExtendContextMenu(MenuBuilder)
813 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1555218"></a>

## SDockingTabStack::ShowCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 816 · function

```
void SDockingTabStack::ShowCross()
```

AST · строки 816–900

```
818 Объявляет — const float DockTargetSize = 32.0f;
820 Если (!OverlayManagement.bShowingCross)
822   Вызывает this->GetDockArea()->ShowCross()
824   Записывает в OverlayManagement.bShowingCross значение true
825   Операция — OverlayManagement.ContentAreaOverlay->AddSlot() . HAlign(HAlign_Fill) . VAlign(VAlign_Fill) [ SNew( SDockingCross, SharedThis(this) ) //SNew(SBorder) //. BorderImage( FStyleDefaults::GetNoBrush() ) //. Padding( FMargin(0,0,0,0)) //. Content() //[ // SNew(SVerticalBox) // + SVerticalBox::Slot() //.AutoHeight() // [ // // TOP ROW // SNew(SHorizontalBox) // + SHorizontalBox::Slot() .FillWidth(1.0f) // + SHorizontalBox::Slot() // [ // SNew(SDockingTarget) // . OwnerNode( SharedThis(this) ) // . DockDirection( SDockingNode::Above ) // ] // + SHorizontalBox::Slot() .FillWidth(1.0f) // ] // + SVerticalBox::Slot() //.AutoHeight() // [ // // MIDDLE ROW // SNew(SHorizontalBox) // + SHorizontalBox::Slot() // .FillWidth(1.0f) // [ // SNew(SDockingTarget) // . OwnerNode( SharedThis(this) ) // . DockDirection( SDockingNode::LeftOf ) // ] // + SHorizontalBox::Slot().AutoWidth() // [ // // The center node is redundant with just moving the tab into place. // // It was also confusing to many. // SNew(SDockingTarget) // . Visibility(EVisibility::Hidden) // . OwnerNode( SharedThis(this) ) // . DockDirection( SDockingNode::Center ) // ] // + SHorizontalBox::Slot() // .FillWidth(1.0f) // [ // SNew(SDockingTarget) // . OwnerNode( SharedThis(this) ) // . DockDirection( SDockingNode::RightOf ) // ] // ] // + SVerticalBox::Slot() //.AutoHeight() // .HAlign(HAlign_Center) // [ // // BOTTOM ROW // SNew(SHorizontalBox) // + SHorizontalBox::Slot() .FillWidth(1.0f) // + SHorizontalBox::Slot().AutoWidth() // [ // SNew(SDockingTarget) // . OwnerNode( SharedThis(this) ) // . DockDirection( SDockingNode::Below ) // ] // + SHorizontalBox::Slot() .FillWidth(1.0f) // ] //] ]
```

<a id="sym-1555219"></a>

## SDockingTabStack::HideCross

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 902 · function

```
void SDockingTabStack::HideCross()
```

AST · строки 902–909

```
904 Если (OverlayManagement.bShowingCross)
906   Вызывает OverlayManagement.ContentAreaOverlay->RemoveSlot()
907   Записывает в OverlayManagement.bShowingCross значение false
```

<a id="sym-1555220"></a>

## SDockingTabStack::GatherPersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 911 · function

```
TSharedPtr<FTabManager::FLayoutNode> SDockingTabStack::GatherPersistentLayout() const
```

AST · строки 911–952

```
913 Если ( Tabs.Num() > 0 )
917   Объявляет — const TArray< TSharedRef<SDockTab> > MyTabs = this->GetTabs().AsArrayCopy();
918   Цикл — for (int32 TabIndex=0; TabIndex < MyTabs.Num(); ++TabIndex)
920     Вызывает MyTabs[TabIndex]->PersistVisualState()
925   Объявляет — TSharedRef<FTabManager::FStack> PersistentStack = FTabManager::NewStack() ->SetSizeCoefficient( this->GetSizeCoefficient() ) ->SetHideTabWell( this->IsTabWellHidden() ) ->SetMinSize( NodeMinSize );
931   Объявляет — TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
932   Если (ForegroundTab.IsValid())
934     Вызывает PersistentStack->SetForegroundTab(ForegroundTab->GetLayoutIdentifier())
937   Цикл — for (int32 TabIndex=0; TabIndex < Tabs.Num(); ++TabIndex)
940     Объявляет — const bool bIsTabPersistable = Tabs[TabIndex].TabId.IsTabPersistable();
941     Если ( bIsTabPersistable )
943       Вызывает PersistentStack->AddTab(Tabs[TabIndex])
946   Возвращает PersistentStack
948 Иначе
950   Возвращает TSharedPtr<FTabManager::FLayoutNode>()
```

<a id="sym-1555221"></a>

## SDockingTabStack::ClearReservedSpace

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 955 · function

```
void SDockingTabStack::ClearReservedSpace()
```

AST · строки 955–959

```
957 Записывает в bShowingTitleBarArea значение false
958 Вызывает TitleBarSlot->SetPadding(0.f)
```

<a id="sym-1555222"></a>

## SDockingTabStack::ReserveSpaceForWindowChrome

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 961 · function

```
void SDockingTabStack::ReserveSpaceForWindowChrome(EChromeElement Element,bool bIncludePaddingForMenuBar,bool bOnlyMinorTabs)
```

AST · строки 961–1012

```
963 Объявляет — FMargin ControlsPadding;
964 Объявляет — FMargin IconPadding;
966 Ветка препроцессора — #if PLATFORM_MAC
967   Если (bIncludePaddingForMenuBar)
969     Объявляет — static const float TopPaddingForTrafficLightsAndMenuBar = 30.0f;
972     Записывает в ControlsPadding значение FMargin(8.0f, TopPaddingForTrafficLightsAndMenuBar, 0, 0)
974   Иначе
977     Записывает в ControlsPadding значение FMargin(67.0f, 0, 0, 0)
979   Ветка препроцессора — #else
980     Объявляет — static const float TopPaddingForMenuBar = 25.0f;
982     Объявляет — static const float LeftPaddingForIcon = FSlateApplication::Get().GetAppIcon()->GetImageSize().X;
984     Если (bIncludePaddingForMenuBar)
986       Записывает в ControlsPadding значение FMargin(8.f, TopPaddingForMenuBar, 0.f, 0.f)
987       Записывает в IconPadding значение FMargin(LeftPaddingForIcon + 12.f, bOnlyMinorTabs ? 5.f : 0.f, 0.f, 0.f)
989     Иначе
991       Записывает в ControlsPadding значение FMargin(8.f, 2.f, 128.f, 0.f)
992       Записывает в IconPadding значение FMargin(25.f, bOnlyMinorTabs ? 5.f : 0.f, 0.f, 0.f)
996 Записывает в bShowingTitleBarArea значение true
997 Объявляет — const FMargin CurrentPadding = TitleBarSlot->GetPadding();
998 Выбор ветви — switch (Element)
1000   Ветка EChromeElement::Controls
1001     Вызывает TitleBarSlot->SetPadding(CurrentPadding + ControlsPadding)
1002     Выходит из ближайшего цикла или switch — break;
1004   Ветка EChromeElement::Icon
1005     Вызывает TitleBarSlot->SetPadding(CurrentPadding + IconPadding)
1006     Выходит из ближайшего цикла или switch — break;
1008   Ветка default
1009     Вызывает ensure(false)
1010     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1555223"></a>

## SDockingTabStack::CreateNewTabStackBySplitting

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1014 · function

```
TSharedRef<SDockingTabStack> SDockingTabStack::CreateNewTabStackBySplitting(const SDockingNode::RelativeDirection Direction)
```

AST · строки 1014–1026

```
1016 Объявляет — TSharedPtr<SDockingSplitter> ParentNode = ParentNodePtr.Pin();
1017 Вызывает check(ParentNode.IsValid())
1019 Объявляет — TSharedRef<SDockingTabStack> NewStack = SNew(SDockingTabStack, FTabManager::NewStack());
1021 Вызывает NewStack->SetSizeCoefficient( this->GetSizeCoefficient() )
1024 Вызывает ParentNode->PlaceNode( NewStack, Direction, SharedThis(this) )
1025 Возвращает NewStack
```

<a id="sym-1555224"></a>

## SDockingTabStack::SetParentNode

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1028 · function

```
void SDockingTabStack::SetParentNode(TSharedRef<class SDockingSplitter> InParent)
```

AST · строки 1028–1033

```
1030 Вызывает SDockingNode::SetParentNode(InParent)
1032 Вызывает TitleBarSlot->AttachWidget(TitleBarContent.ToSharedRef())
```

<a id="sym-1555225"></a>

## SDockingTabStack::IsContentEnabled

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1035 · function

```
bool SDockingTabStack::IsContentEnabled() const
```

AST · строки 1035–1052

```
1037 Объявляет — TSharedRef<FTabManager> TabManager = GetDockArea()->GetTabManager();
1039 Если (!TabManager->IsReadOnly())
1041   Возвращает true
1046 Если (TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab())
1048   Возвращает TabManager->GetTabReadOnlyBehavior(ForegroundTab->GetLayoutIdentifier()) == ETabReadOnlyBehavior::Custom
1051 Возвращает true
```

<a id="sym-1555226"></a>

## SDockingTabStack::GetContentAreaBrush

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1056 · function

```
const FSlateBrush * SDockingTabStack::GetContentAreaBrush() const
```

AST · строки 1056–1062

```
1058 Объявляет — TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
1059 Возвращает (ForegroundTab.IsValid()) ? ForegroundTab->GetContentAreaBrush() : FStyleDefaults::GetNoBrush()
```

<a id="sym-1555227"></a>

## SDockingTabStack::GetContentPadding

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1064 · function

```
FMargin SDockingTabStack::GetContentPadding() const
```

AST · строки 1064–1070

```
1066 Объявляет — TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
1067 Возвращает (ForegroundTab.IsValid()) ? ForegroundTab->GetContentPadding() : FMargin(0)
```

<a id="sym-1555228"></a>

## SDockingTabStack::GetTabWellVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1072 · function

```
EVisibility SDockingTabStack::GetTabWellVisibility() const
```

AST · строки 1072–1083

```
1074 Объявляет — const bool bTabWellVisible = // If we are playing, we're in transition, so tab is visible. ShowHideTabWell.IsPlaying() || // Playing forward expands the tab, so it is always visible then as well. !ShowHideTabWell.IsInReverse();
1080 Возвращает (!bTabWellVisible) ? EVisibility::Collapsed : EVisibility::SelfHitTestInvisible
```

<a id="sym-1555229"></a>

## SDockingTabStack::GetTabWellBrush

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1085 · function

```
const FSlateBrush * SDockingTabStack::GetTabWellBrush() const
```

AST · строки 1085–1091

```
1087 Объявляет — TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
1088 Возвращает ( ForegroundTab.IsValid() ) ? ForegroundTab->GetTabWellBrush() : FStyleDefaults::GetNoBrush()
```

<a id="sym-1555230"></a>

## SDockingTabStack::GetUnhideButtonVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1093 · function

```
EVisibility SDockingTabStack::GetUnhideButtonVisibility() const
```

AST · строки 1093–1104

```
1095 Объявляет — const bool bShowUnhideButton = // If we are playing, we're in transition, so tab is visible. ShowHideTabWell.IsPlaying() || // Playing forward expands the tab, so it is always visible then as well. ShowHideTabWell.IsInReverse();
1101 Возвращает (bShowUnhideButton) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1555231"></a>

## SDockingTabStack::ToggleTabWellVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1106 · function

```
void SDockingTabStack::ToggleTabWellVisibility()
```

Передаёт управление ShowHideTabWell.Reverse без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1106–1109

```
1108 Вызывает ShowHideTabWell.Reverse()
```

<a id="sym-1555232"></a>

## SDockingTabStack::MoveForegroundTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1111 · function

```
void SDockingTabStack::MoveForegroundTabToSidebar()
```

AST · строки 1111–1117

```
1113 Если (TSharedPtr<SDockTab> ForegroundTabPtr = TabWell->GetForegroundTab())
1115   Вызывает MoveTabToSidebar(ForegroundTabPtr.ToSharedRef())
```

<a id="sym-1555233"></a>

## SDockingTabStack::MoveTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1119 · function

```
void SDockingTabStack::MoveTabToSidebar(TSharedPtr<SDockTab> InTab)
```

AST · строки 1119–1125

```
1121 Если (InTab.IsValid())
1123   Вызывает MoveTabToSidebar(InTab.ToSharedRef())
```

<a id="sym-1555234"></a>

## SDockingTabStack::MoveTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1127 · function

```
void SDockingTabStack::MoveTabToSidebar(TSharedRef<SDockTab> Tab)
```

AST · строки 1127–1142

```
1129 Объявляет — const int32 TabIndex = Tabs.IndexOfByPredicate(FTabMatcher(Tab->GetLayoutIdentifier(), ETabState::OpenedTab));
1130 Если (TabIndex != INDEX_NONE)
1132   Объявляет — ESidebarLocation SidebarLoc = GetDockArea()->AddTabToSidebar(Tab);
1134   Если (SidebarLoc != ESidebarLocation::None)
1136     Записывает в Tabs[TabIndex].TabState значение ETabState::SidebarTab
1137     Записывает в Tabs[TabIndex].SidebarLocation значение SidebarLoc
1139     Вызывает TabWell->RemoveAndDestroyTab(Tab, ELayoutModification::TabRemoval_Sidebar)
```

<a id="sym-1555235"></a>

## SDockingTabStack::RestoreTabFromSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1144 · function

```
void SDockingTabStack::RestoreTabFromSidebar(TSharedRef<SDockTab> Tab)
```

AST · строки 1144–1157

```
1146 Объявляет — const int32 TabIndex = Tabs.IndexOfByPredicate(FTabMatcher(Tab->GetLayoutIdentifier(), ETabState::SidebarTab));
1147 Если (TabIndex != INDEX_NONE)
1149   Объявляет — FTabManager::FTab& TabInfo = Tabs[TabIndex];
1151   Записывает в TabInfo.SidebarSizeCoefficient значение 0
1153   Записывает в TabInfo.TabState значение ETabState::ClosedTab
1154   Записывает в TabInfo.SidebarLocation значение ESidebarLocation::None
1155   Вызывает OpenTab(Tab)
```

<a id="sym-1555236"></a>

## SDockingTabStack::UnhideTabWell

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1159 · function

```
FReply SDockingTabStack::UnhideTabWell()
```

AST · строки 1159–1164

```
1161 Вызывает SetTabWellHidden(false)
1163 Возвращает FReply::Handled()
```

<a id="sym-1555237"></a>

## SDockingTabStack::CanHideTabWell

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1166 · function

```
bool SDockingTabStack::CanHideTabWell() const
```

AST · строки 1166–1183

```
1168 Объявляет — const TSharedPtr<SDockingSplitter> ParentNode = ParentNodePtr.Pin();
1170 Если (ParentNode && !ParentNode->GetAllChildTabs().IsEmpty())
1173   Объявляет — const bool bIsUpperLeftmostTab = (FGlobalTabmanager::Get()->GetActiveTab() == ParentNode->GetAllChildTabs()[0]);
1175   Объявляет — const bool bIsInFloatingWindow = ParentNode->GetDockArea()->GetParentWindow().IsValid();
1177   Возвращает GetNumTabs() == 1 && FGlobalTabmanager::Get()->CanSetAsActiveTab(GetTabs()[0]) && !(bIsUpperLeftmostTab && bIsInFloatingWindow)
1182 Возвращает false
```

<a id="sym-1555238"></a>

## SDockingTabStack::CanCloseForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1185 · function

```
bool SDockingTabStack::CanCloseForegroundTab() const
```

AST · строки 1185–1188

```
1187 Возвращает CanCloseTab(TabWell->GetForegroundTab())
```

<a id="sym-1555239"></a>

## SDockingTabStack::CanCloseTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1190 · function

```
bool SDockingTabStack::CanCloseTab(TSharedPtr<SDockTab> InTab) const
```

AST · строки 1190–1193

```
1192 Возвращает InTab.IsValid() && InTab->CanCloseTab()
```

<a id="sym-1555240"></a>

## SDockingTabStack::GetIncrementFromCloseTabsDirection

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1195 · function

```
int32 SDockingTabStack::GetIncrementFromCloseTabsDirection(ECloseTabsDirection Direction)
```

AST · строки 1195–1203

```
1197 Выбор ветви — switch (Direction)
1199   Ветка ECloseTabsDirection::Left
1199     Возвращает -1
1200   Ветка ECloseTabsDirection::Right
1200     Возвращает 1
1201   Ветка default
1201     Возвращает 1
```

<a id="sym-1555241"></a>

## SDockingTabStack::CanCloseTabsInDirectionOfForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1205 · function

```
bool SDockingTabStack::CanCloseTabsInDirectionOfForegroundTab(ECloseTabsDirection Direction) const
```

AST · строки 1205–1208

```
1207 Возвращает CanCloseTabsInDirectionOfTab(TabWell->GetForegroundTab(), Direction)
```

<a id="sym-1555242"></a>

## SDockingTabStack::CanCloseTabsInDirectionOfTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1210 · function

```
bool SDockingTabStack::CanCloseTabsInDirectionOfTab(TSharedPtr<SDockTab> InTab,ECloseTabsDirection InDirection) const
```

AST · строки 1210–1238

```
1212 Если (!InTab.IsValid())
1214   Возвращает false
1217 Объявляет — const int32 TabIndex = TabWell->GetTabIndex(InTab);
1218 Если (TabIndex == INDEX_NONE)
1220   Возвращает false
1223 Объявляет — const ETabRole VisualTabRole = InTab->GetVisualTabRole();
1224 Если (VisualTabRole == ETabRole::DocumentTab || VisualTabRole == ETabRole::MajorTab)
1226   Объявляет — const TArray< TSharedRef<SDockTab> > MyTabs = this->GetTabs().AsArrayCopy();
1227   Объявляет — const int32 Increment = GetIncrementFromCloseTabsDirection(InDirection);
1228   Цикл — for (int32 Index = TabIndex + Increment; Index >= 0 && Index < MyTabs.Num(); Index += Increment)
1230     Объявляет — TSharedRef<SDockTab> Tab = MyTabs[Index];
1231     Если (Tab->CanCloseTab())
1233       Возвращает true
1237 Возвращает false
```

<a id="sym-1555243"></a>

## SDockingTabStack::CanCloseAllButForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1240 · function

```
bool SDockingTabStack::CanCloseAllButForegroundTab() const
```

AST · строки 1240–1244

```
1243 Возвращает CanCloseAllButTab(TabWell->GetForegroundTab())
```

<a id="sym-1555244"></a>

## SDockingTabStack::CanCloseAllButTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1246 · function

```
bool SDockingTabStack::CanCloseAllButTab(TSharedPtr<SDockTab> InTab) const
```

AST · строки 1246–1268

```
1248 Если (!InTab.IsValid())
1250   Возвращает false
1253 Объявляет — const ETabRole VisualTabRole = InTab->GetVisualTabRole();
1254 Если ((VisualTabRole == ETabRole::DocumentTab || VisualTabRole == ETabRole::MajorTab) && (TabWell->GetNumTabs() > 1))
1256   Объявляет — const TArray< TSharedRef<SDockTab> > MyTabs = this->GetTabs().AsArrayCopy();
1257   Цикл — for (int32 TabIndex = 0; TabIndex < MyTabs.Num(); ++TabIndex)
1259     Объявляет — TSharedRef<SDockTab> Tab = MyTabs[TabIndex];
1260     Если (Tab != InTab && Tab->CanCloseTab())
1262       Возвращает true
1267 Возвращает false
```

<a id="sym-1555245"></a>

## SDockingTabStack::CanMoveForegroundTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1270 · function

```
bool SDockingTabStack::CanMoveForegroundTabToSidebar() const
```

AST · строки 1270–1278

```
1272 Если (TSharedPtr<SDockTab> ForegroundTabPtr = TabWell->GetForegroundTab())
1274   Возвращает CanMoveTabToSideBar(ForegroundTabPtr.ToSharedRef())
1277 Возвращает false
```

<a id="sym-1555246"></a>

## SDockingTabStack::CanMoveTabToSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1280 · function

```
bool SDockingTabStack::CanMoveTabToSidebar(TSharedPtr<SDockTab> InTab) const
```

AST · строки 1280–1288

```
1282 Если (InTab.IsValid())
1284   Возвращает CanMoveTabToSideBar(InTab.ToSharedRef())
1287 Возвращает false
```

<a id="sym-1555247"></a>

## SDockingTabStack::CanMoveTabToSideBar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1290 · function

```
bool SDockingTabStack::CanMoveTabToSideBar(TSharedRef<SDockTab> Tab) const
```

AST · строки 1290–1295

```
1292 Объявляет — const FTabId TabIdBeingClosed = Tab->GetLayoutIdentifier();
1294 Возвращает TabIdBeingClosed.IsTabPersistable() && Tab->GetVisualTabRole() != ETabRole::MajorTab && GetDockArea()->GetNumTabs() > 1
```

<a id="sym-1555248"></a>

## SDockingTabStack::IsTabAllowedInSidebar

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1297 · function

```
bool SDockingTabStack::IsTabAllowedInSidebar(TSharedPtr<SDockTab> Tab) const
```

AST · строки 1297–1308

```
1300 Если (Tab.IsValid())
1302   Если (TSharedPtr<FTabManager> TabManager = Tab->GetTabManagerPtr())
1304     Возвращает !Tab->IsTabLocked() && Tab->GetVisualTabRole() != ETabRole::MajorTab && TabManager->IsTabAllowedInSidebar(Tab->GetLayoutIdentifier())
1307 Возвращает false
```

<a id="sym-1555249"></a>

## SDockingTabStack::GetSelectedTabFromWell

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1310 · function

```
TSharedPtr<SDockTab> SDockingTabStack::GetSelectedTabFromWell()
```

AST · строки 1310–1320

```
1312 Если (TabWell.IsValid())
1314   Возвращает TabWell->GetForegroundTab()
1316 Иначе
1318   Возвращает nullptr
```

<a id="sym-1555250"></a>

## SDockingTabStack::GetSizeRule

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1322 · function

```
SSplitter::ESizeRule SDockingTabStack::GetSizeRule() const
```

AST · строки 1322–1363

```
1324 Объявляет — const TSlotlessChildren<SDockTab> ChildTabs = GetTabs();
1326 Объявляет — const int32 NumTabs = ChildTabs.Num();
1327 Если (NumTabs <= 0)
1329   Возвращает SSplitter::FractionOfParent
1332 Объявляет — const TSharedPtr<SDockingSplitter> ParentSplitter = ParentNodePtr.Pin();
1333 Объявляет — const TArrayView<const TSharedRef<SDockTab>> ChildTabsArray = MakeArrayView(&ChildTabs[0], ChildTabs.Num());
1335 Объявляет — const bool bAllTabsAllowAutosize = Algo::AllOf(ChildTabsArray ,[&ParentSplitter](const TSharedRef<SDockTab>& InTab) { const EDockTabAutosizePolicy Policy = InTab->GetAutosizePolicy(); // No parent splitter: treat like generic autosize check if (!ParentSplitter.IsValid()) { return Policy != EDockTabAutosizePolicy::None; } const EOrientation ParentOrientation = ParentSplitter->GetOrientation(); switch (Policy) { default: case EDockTabAutosizePolicy::None: return false; case EDockTabAutosizePolicy::LayoutAxis: return true; case EDockTabAutosizePolicy::HorizontalOnly: return ParentOrientation == Orient_Horizontal; case EDockTabAutosizePolicy::VerticalOnly: return ParentOrientation == Orient_Vertical; } });
1362 Возвращает bAllTabsAllowAutosize ? SSplitter::SizeToContent : SSplitter::FractionOfParent
```

<a id="sym-1555251"></a>

## SDockingTabStack::GetSizeRule::__anon868ab4050202

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1337 · function

```
SDockingTabStack::GetSizeRule::__anon868ab4050202(const TSharedRef<SDockTab>& InTab)
```

Лямбда AST · строки 1337–1360

```
1336 Захват лямбды — [&ParentSplitter]
1338 Объявляет — const EDockTabAutosizePolicy Policy = InTab->GetAutosizePolicy();
1341 Если (!ParentSplitter.IsValid())
1343   Возвращает Policy != EDockTabAutosizePolicy::None
1346 Объявляет — const EOrientation ParentOrientation = ParentSplitter->GetOrientation();
1348 Выбор ветви — switch (Policy)
1350   Ветка default
1351   Ветка EDockTabAutosizePolicy::None
1352     Возвращает false
1353   Ветка EDockTabAutosizePolicy::LayoutAxis
1354     Возвращает true
1355   Ветка EDockTabAutosizePolicy::HorizontalOnly
1356     Возвращает ParentOrientation == Orient_Horizontal
1357   Ветка EDockTabAutosizePolicy::VerticalOnly
1358     Возвращает ParentOrientation == Orient_Vertical
```

<a id="sym-1555252"></a>

## SDockingTabStack::SetTabWellHidden

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1365 · function

```
void SDockingTabStack::SetTabWellHidden(bool bShouldHideTabWell)
```

AST · строки 1365–1381

```
1368 Если ( (bShouldHideTabWell && IsTabWellHidden()) || (!bShouldHideTabWell && !IsTabWellHidden()))
1370   Завершает вызов без значения
1373 Если (bShouldHideTabWell)
1375   Вызывает ShowHideTabWell.PlayReverse( this->AsShared() )
1377 Иначе
1379   Вызывает ShowHideTabWell.Play( this->AsShared() )
```

<a id="sym-1555253"></a>

## SDockingTabStack::IsTabWellHidden

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1383 · function

```
bool SDockingTabStack::IsTabWellHidden() const
```

Возвращает результат ShowHideTabWell.IsInReverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1383–1386

```
1385 Возвращает ShowHideTabWell.IsInReverse()
```

<a id="sym-1555254"></a>

## SDockingTabStack::GetTabWellScale

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1388 · function

```
FVector2D SDockingTabStack::GetTabWellScale() const
```

AST · строки 1388–1391

```
1390 Возвращает FVector2D(1,ShowHideTabWell.GetLerp())
```

<a id="sym-1555255"></a>

## SDockingTabStack::GetUnhideTabWellButtonScale

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1393 · function

```
FVector2D SDockingTabStack::GetUnhideTabWellButtonScale() const
```

AST · строки 1393–1396

```
1395 Возвращает FMath::Lerp(FVector2D::UnitVector, 8*FVector2D::UnitVector, ShowHideTabWell.GetLerp())
```

<a id="sym-1555256"></a>

## SDockingTabStack::GetUnhideTabWellButtonOpacity

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1398 · function

```
FSlateColor SDockingTabStack::GetUnhideTabWellButtonOpacity() const
```

AST · строки 1398–1401

```
1400 Возвращает FLinearColor( 1,1,1, 1.0f - ShowHideTabWell.GetLerp() )
```

<a id="sym-1555257"></a>

## SDockingTabStack::GetTabStackBorderImage

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1403 · function

```
const FSlateBrush * SDockingTabStack::GetTabStackBorderImage() const
```

AST · строки 1403–1408

```
1405 Объявляет — static const FSlateBrush* MajorTabBackgroundBrush = FAppStyle::Get().GetBrush("Brushes.Title");
1406 Объявляет — static const FSlateBrush* MinorTabBackgroundBrush = FAppStyle::Get().GetBrush("Brushes.Background");
1407 Возвращает bShowingTitleBarArea ? MajorTabBackgroundBrush : MinorTabBackgroundBrush
```

<a id="sym-1555258"></a>

## SDockingTabStack::OpenPersistentTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1410 · function

```
int32 SDockingTabStack::OpenPersistentTab(const FTabId & TabId,int32 OpenLocationAmongActiveTabs)
```

AST · строки 1410–1509

```
1412 Объявляет — int32 ExistingClosedTabIndex = Tabs.IndexOfByPredicate(FTabMatcher(TabId, static_cast<ETabState::Type>(ETabState::ClosedTab|ETabState::SidebarTab)));
1414 Если (ExistingClosedTabIndex == INDEX_NONE)
1421   Объявляет — const bool bTreatIndexNoneAsWildcard = false;
1422   Объявляет — const int32 ExistingOpenedTabIndex = Tabs.IndexOfByPredicate(FTabMatcher(TabId, static_cast<ETabState::Type>(ETabState::OpenedTab), bTreatIndexNoneAsWildcard));
1423   Если (ExistingOpenedTabIndex != INDEX_NONE)
1425     Объявляет — bool bHasLiveTab = false;
1426     Объявляет — const TArray< TSharedRef<SDockTab> > LiveTabs = this->GetTabs().AsArrayCopy();
1427     Цикл — for (int32 TabIndex = 0; TabIndex < LiveTabs.Num(); ++TabIndex)
1429       Если (TabId == LiveTabs[TabIndex]->GetLayoutIdentifier())
1431         Записывает в bHasLiveTab значение true
1432         Выходит из ближайшего цикла или switch — break;
1435     Если (!bHasLiveTab)
1437       Записывает в ExistingClosedTabIndex значение ExistingOpenedTabIndex
1442 Если (OpenLocationAmongActiveTabs == INDEX_NONE)
1444   Если (ExistingClosedTabIndex != INDEX_NONE)
1446     Объявляет — FTabManager::FTab& Tab = Tabs[ExistingClosedTabIndex];
1447     Записывает в Tab.TabState значение Tab.SidebarLocation == ESidebarLocation::None ? ETabState::OpenedTab : ETabState::SidebarTab
1448     Возвращает ExistingClosedTabIndex
1450   Иначе
1453     Вызывает Tabs.Add( FTabManager::FTab( TabId, ETabState::OpenedTab ) )
1454     Возвращает Tabs.Num()-1
1457 Иначе
1465   Объявляет — int32 OpenLocationInGlobalList=INDEX_NONE;
1466   Цикл — for (int32 TabIndex = 0, OpenTabIndex=0; TabIndex < Tabs.Num() && OpenLocationInGlobalList == INDEX_NONE; ++TabIndex)
1468     Объявляет — const bool bThisTabIsOpen = (Tabs[TabIndex].TabState == ETabState::OpenedTab);
1469     Если ( bThisTabIsOpen )
1471       Если (OpenTabIndex == OpenLocationAmongActiveTabs)
1473         Записывает в OpenLocationInGlobalList значение TabIndex
1475       Операция — ++OpenTabIndex
1479   Если (OpenLocationInGlobalList == INDEX_NONE)
1481     Записывает в OpenLocationInGlobalList значение Tabs.Num()
1484   Если ( ExistingClosedTabIndex == INDEX_NONE )
1487     Вызывает Tabs.Insert( FTabManager::FTab( TabId, ETabState::OpenedTab ), OpenLocationInGlobalList )
1488     Возвращает OpenLocationAmongActiveTabs
1490   Иначе
1493     Объявляет — FTabManager::FTab TabToMove = Tabs[ExistingClosedTabIndex];
1494     Вызывает Tabs.RemoveAt( ExistingClosedTabIndex )
1497     Если ( ExistingClosedTabIndex <= OpenLocationInGlobalList )
1499       Операция — OpenLocationInGlobalList--
1503     Записывает в TabToMove.TabState значение ETabState::OpenedTab
1505     Вызывает Tabs.Insert( TabToMove, OpenLocationInGlobalList )
1506     Возвращает OpenLocationAmongActiveTabs
```

<a id="sym-1555259"></a>

## SDockingTabStack::ClosePersistentTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1511 · function

```
int32 SDockingTabStack::ClosePersistentTab(const FTabId & TabId)
```

AST · строки 1511–1519

```
1513 Объявляет — const int32 TabIndex = Tabs.IndexOfByPredicate(FTabMatcher(TabId, static_cast<ETabState::Type>(ETabState::OpenedTab|ETabState::SidebarTab)));
1514 Если (TabIndex != INDEX_NONE)
1516   Записывает в Tabs[TabIndex].TabState значение ETabState::ClosedTab
1518 Возвращает TabIndex
```

<a id="sym-1555260"></a>

## SDockingTabStack::RemovePersistentTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1521 · function

```
void SDockingTabStack::RemovePersistentTab(const FTabId & TabId)
```

AST · строки 1521–1528

```
1523 Объявляет — const int32 TabIndex = Tabs.IndexOfByPredicate(FTabMatcher(TabId));
1524 Если (TabIndex != INDEX_NONE)
1526   Вызывает Tabs.RemoveAtSwap(TabIndex)
```

<a id="sym-1555261"></a>

## SDockingTabStack::GetMaximizeSpacerVisibility

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1530 · function

```
EVisibility SDockingTabStack::GetMaximizeSpacerVisibility() const
```

AST · строки 1530–1545

```
1544 Возвращает EVisibility::Collapsed
```

<a id="sym-1555262"></a>

## SDockingTabStack::ShowPersistentTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1550 · function

```
FString SDockingTabStack::ShowPersistentTabs() const
```

AST · строки 1550–1560

```
1552 Объявляет — FString AllTabs;
1553 Цикл — for (int32 TabIndex=0; TabIndex < Tabs.Num(); ++TabIndex)
1555   Обновляет AllTabs операцией += с (Tabs[TabIndex].TabState == ETabState::OpenedTab ) ? TEXT("[^]") : TEXT("[x]")
1556   Обновляет AllTabs операцией += с Tabs[TabIndex].TabId.ToString()
1557   Обновляет AllTabs операцией += с TEXT(" ")
1559 Возвращает AllTabs
```

<a id="sym-1555263"></a>

## SDockingTabStack::BindTabCommands

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1564 · function

```
void SDockingTabStack::BindTabCommands()
```

AST · строки 1564–1574

```
1566 Вызывает check(!ActionList.IsValid())
1568 Записывает в ActionList значение MakeShareable(new FUICommandList)
1570 Объявляет — const FTabCommands& Commands = FTabCommands::Get();
1571 Вызывает ActionList->MapAction(Commands.CloseMajorTab, FExecuteAction::CreateSP(this, &SDockingTabStack::ExecuteCloseMajorTabCommand), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanExecuteCloseMajorTabCommand))
1572 Вызывает ActionList->MapAction(Commands.CloseMinorTab, FExecuteAction::CreateSP(this, &SDockingTabStack::ExecuteCloseMinorTabCommand), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanExecuteCloseMinorTabCommand))
1573 Вызывает ActionList->MapAction(Commands.CloseFocusedTab, FExecuteAction::CreateSP(this, &SDockingTabStack::ExecuteCloseFocusedTabCommand), FCanExecuteAction::CreateSP(this, &SDockingTabStack::CanExecuteCloseFocusedTabCommand))
```

<a id="sym-1555264"></a>

## SDockingTabStack::ExecuteCloseMajorTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1576 · function

```
void SDockingTabStack::ExecuteCloseMajorTabCommand()
```

AST · строки 1576–1583

```
1579 Если (CanExecuteCloseMajorTabCommand())
1581   Вызывает TabWell->GetForegroundTab()->RequestCloseTab()
```

<a id="sym-1555265"></a>

## SDockingTabStack::CanExecuteCloseMajorTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1585 · function

```
bool SDockingTabStack::CanExecuteCloseMajorTabCommand()
```

AST · строки 1585–1590

```
1588 Объявляет — TSharedPtr<SDockTab> ForegroundTab = TabWell->GetForegroundTab();
1589 Возвращает ForegroundTab.IsValid() && !FGlobalTabmanager::Get()->CanSetAsActiveTab(ForegroundTab)
```

<a id="sym-1555266"></a>

## SDockingTabStack::ExecuteCloseMinorTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1592 · function

```
void SDockingTabStack::ExecuteCloseMinorTabCommand()
```

AST · строки 1592–1599

```
1594 Если (CanExecuteCloseMinorTabCommand())
1597   Вызывает FGlobalTabmanager::Get()->GetActiveTab()->RequestCloseTab()
```

<a id="sym-1555267"></a>

## SDockingTabStack::CanExecuteCloseMinorTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1601 · function

```
bool SDockingTabStack::CanExecuteCloseMinorTabCommand()
```

AST · строки 1601–1617

```
1603 Если (TSharedPtr<SDockingArea> DockArea = GetDockArea())
1605   Объявляет — TSharedPtr<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
1606   Объявляет — TSharedPtr<SDockTab> ActiveTab = GlobalTabManager->GetActiveTab();
1607   Если (ActiveTab.IsValid())
1609     Если (ActiveTab->GetParentWindow() == DockArea->GetParentWindow())
1612       Возвращает true
1616 Возвращает false
```

<a id="sym-1555268"></a>

## SDockingTabStack::ExecuteCloseFocusedTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1619 · function

```
void SDockingTabStack::ExecuteCloseFocusedTabCommand()
```

AST · строки 1619–1629

```
1621 Если (CanExecuteCloseMinorTabCommand())
1623   Вызывает ExecuteCloseMinorTabCommand()
1625 Иначе
1627   Вызывает ExecuteCloseMajorTabCommand()
```

<a id="sym-1555269"></a>

## SDockingTabStack::CanExecuteCloseFocusedTabCommand

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1631 · function

```
bool SDockingTabStack::CanExecuteCloseFocusedTabCommand()
```

AST · строки 1631–1634

```
1633 Возвращает CanExecuteCloseMinorTabCommand() || CanExecuteCloseMajorTabCommand()
```

<a id="sym-1555270"></a>

## SDockingTabStack::OnResized

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabStack.cpp, строка 1636 · function

```
void SDockingTabStack::OnResized()
```

AST · строки 1636–1642

```
1638 Если (TSharedPtr<SDockingArea> DockArea = GetDockArea())
1640   Вызывает DockArea->GetTabManager()->RequestSavePersistentLayout()
```

<a id="sym-1555271"></a>

## FDockingConstants::GetMaxTabSizeFor

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 14 · function

```
const FVector2D FDockingConstants::GetMaxTabSizeFor(ETabRole TabRole)
```

AST · строки 14–19

```
16 Возвращает (TabRole == ETabRole::MajorTab) ? MaxMajorTabSize : MaxMinorTabSize
```

<a id="sym-1555272"></a>

## SDockingTabWell::SDockingTabWell

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 21 · function

```
SDockingTabWell::SDockingTabWell()
```

AST · строки 21–24

```
22 Инициализирует — : Tabs(this)
23 Пустое тело функции.
```

<a id="sym-1555273"></a>

## SDockingTabWell::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 26 · function

```
void SDockingTabWell::Construct(const FArguments & InArgs)
```

AST · строки 26–38

```
28 Записывает в ForegroundTabIndex значение INDEX_NONE
29 Записывает в TabBeingDraggedPtr значение nullptr
30 Записывает в ChildBeingDraggedOffset значение 0.0f
31 Записывает в TabGrabOffsetFraction значение FVector2D::ZeroVector
33 Записывает в SeparatorBrush значение nullptr
36 Вызывает check( InArgs._ParentStackNode.Get().IsValid() )
37 Записывает в ParentTabStackPtr значение InArgs._ParentStackNode.Get()
```

<a id="sym-1555274"></a>

## SDockingTabWell::GetTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 40 · function

```
const TSlotlessChildren<SDockTab> & SDockingTabWell::GetTabs() const
```

Границы Ctags · строки 40–43

```
42 Возвращает Tabs
```

<a id="sym-1555275"></a>

## SDockingTabWell::GetTabIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 45 · function

```
int32 SDockingTabWell::GetTabIndex(const TSharedPtr<SDockTab> & InTab) const
```

AST · строки 45–53

```
47 Если (!InTab.IsValid())
49   Возвращает INDEX_NONE
52 Возвращает Tabs.Find(InTab.ToSharedRef())
```

<a id="sym-1555276"></a>

## SDockingTabWell::GetNumTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 55 · function

```
int32 SDockingTabWell::GetNumTabs() const
```

Возвращает результат Tabs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Tabs.Num()
```

<a id="sym-1555277"></a>

## SDockingTabWell::AddTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 60 · function

```
void SDockingTabWell::AddTab(const TSharedRef<SDockTab> & InTab,int32 AtIndex,bool bKeepInactive)
```

AST · строки 60–97

```
62 Вызывает InTab->SetParent(SharedThis(this))
65 Если (AtIndex == INDEX_NONE)
67   Вызывает this->Tabs.Add( InTab )
68   Если (!bKeepInactive)
70     Вызывает BringTabToFront(Tabs.Num() - 1)
73 Иначе
75   Записывает в AtIndex значение FMath::Clamp( AtIndex, 0, Tabs.Num() )
77   Если (AtIndex <= ForegroundTabIndex)
80     Операция — ++ForegroundTabIndex
83   Вызывает this->Tabs.Insert( InTab, AtIndex )
85   Если (!bKeepInactive)
87     Вызывает BringTabToFront(AtIndex)
92 Объявляет — const TSharedPtr<SDockingTabStack> ParentTabStack = ParentTabStackPtr.Pin();
93 Если (ParentTabStack.IsValid() && ParentTabStack->GetDockArea().IsValid())
95   Вызывает ParentTabStack->GetDockArea()->GetTabManager()->GetPrivateApi().OnTabOpening( InTab )
```

<a id="sym-1555278"></a>

## SDockingTabWell::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 100 · function

```
void SDockingTabWell::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 100–189

```
109 Объявляет — TSharedPtr<SDockTab> TabBeingDragged = TabBeingDraggedPtr;
111 Объявляет — const int32 NumChildren = Tabs.Num();
114 Объявляет — const FVector2D ChildSize = ComputeChildSize(AllottedGeometry);
115 Объявляет — const FVector2D ChildSizeNoName = FVector2D(FDockingConstants::MaxTabSizeNoNameWidth, ChildSize.Y);
116 Объявляет — const FVector2D ChildSizeNoNameCantClose = FVector2D(FDockingConstants::MaxTabSizeNoNameCantCloseWidth, ChildSize.Y);
119 Объявляет — const auto GetChildSizeToUse = [ChildSize, ChildSizeNoName, ChildSizeNoNameCantClose] (const TSharedPtr<SDockTab>& InCurTab) { if (!InCurTab.IsValid()) { return ChildSize; } if (InCurTab->IsTabNameHidden()) { if (InCurTab->CanCloseTab()) { return ChildSizeNoName; } return ChildSizeNoNameCantClose; } return ChildSize; };
137 Объявляет — int32 ExpectedTabDropIndex = INDEX_NONE;
138 Если (TabBeingDragged.IsValid())
141   Записывает в ExpectedTabDropIndex значение ComputeChildDropIndex(AllottedGeometry, TabBeingDragged.ToSharedRef())
145 Объявляет — float XOffset = 0;
147 Объявляет — int32 TabDropIndexVisualGap = INDEX_NONE;
149 Цикл — for( int32 TabIndex=0; TabIndex < NumChildren; ++TabIndex )
151   Объявляет — const TSharedRef<SDockTab> CurTab = Tabs[TabIndex];
152   Объявляет — FVector2D ChildSizeToUse = GetChildSizeToUse(CurTab);
154   Объявляет — const float DraggedChildCenter = ChildBeingDraggedOffset + ChildSizeToUse.X / 2;
156   Объявляет — const float ChildWidthWithOverlap = ChildSizeToUse.X - CurTab->GetOverlapWidth();
159   Если (CurTab == TabBeingDragged)
161     Переходит к следующей итерации — continue;
165   Если (TabBeingDragged.IsValid() && XOffset <= DraggedChildCenter && DraggedChildCenter < (XOffset + ChildWidthWithOverlap))
169     Записывает в TabDropIndexVisualGap значение ExpectedTabDropIndex > TabIndex ? ExpectedTabDropIndex : TabIndex
173   Если (TabDropIndexVisualGap == TabIndex)
175     Обновляет XOffset операцией += с ChildWidthWithOverlap
178   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild(CurTab, FVector2D(XOffset, 0), ChildSizeToUse) )
180   Обновляет XOffset операцией += с ChildWidthWithOverlap
184 Если ( TabBeingDragged.IsValid() )
186   Объявляет — const FVector2D ChildSizeToUse = GetChildSizeToUse(TabBeingDragged);
187   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( TabBeingDragged.ToSharedRef(), FVector2D(ChildBeingDraggedOffset,0), ChildSizeToUse) )
```

<a id="sym-1555279"></a>

## SDockingTabWell::OnArrangeChildren::__anon1e10e4a30102

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 120 · function

```
SDockingTabWell::OnArrangeChildren::__anon1e10e4a30102(const TSharedPtr<SDockTab>& InCurTab)
```

Лямбда AST · строки 120–135

```
119 Захват лямбды — [ChildSize, ChildSizeNoName, ChildSizeNoNameCantClose]
121 Если (!InCurTab.IsValid())
123   Возвращает ChildSize
126 Если (InCurTab->IsTabNameHidden())
128   Если (InCurTab->CanCloseTab())
130     Возвращает ChildSizeNoName
132   Возвращает ChildSizeNoNameCantClose
134 Возвращает ChildSize
```

<a id="sym-1555280"></a>

## SDockingTabWell::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 191 · function

```
int32 SDockingTabWell::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 191–266

```
198 Объявляет — FArrangedChildren ArrangedChildren(EVisibility::Visible);
199 Вызывает this->ArrangeChildren(AllottedGeometry, ArrangedChildren)
203 Объявляет — int32 MaxLayerId = LayerId;
205 Объявляет — TSharedPtr<SDockTab> ForegroundTab = GetForegroundTab();
206 Объявляет — FArrangedWidget* ForegroundTabGeometry = nullptr;
210 Цикл — for (int32 ChildIndex = ArrangedChildren.Num() - 1; ChildIndex >= 0; --ChildIndex)
212   Объявляет — FArrangedWidget& CurWidget = ArrangedChildren[ChildIndex];
213   Если (CurWidget.Widget == ForegroundTab)
215     Записывает в ForegroundTabGeometry значение &CurWidget
217   Иначе
219     Объявляет — bool bShouldDrawSeparator = false;
220     Если (SeparatorBrush && SeparatorBrush->DrawAs != ESlateBrushDrawType::NoDrawType && ArrangedChildren.IsValidIndex(ChildIndex + 1))
222       Объявляет — const FArrangedWidget& PrevWidget = ArrangedChildren[ChildIndex + 1];
223       Записывает в bShouldDrawSeparator значение !CurWidget.Widget->IsHovered() && !PrevWidget.Widget->IsHovered() && PrevWidget.Widget != ForegroundTab
226     Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith( CurWidget.Geometry.GetLayoutBoundingRect() );
227     Объявляет — const int32 CurWidgetsMaxLayerId = CurWidget.Widget->Paint( Args.WithNewParent(this), CurWidget.Geometry, ChildClipRect, OutDrawElements, MaxLayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) );
229     Если (bShouldDrawSeparator)
231       Объявляет — const float SeparatorHeight = CurWidget.Geometry.GetLocalSize().Y * .65f;
234       Объявляет — float Offset = (CurWidget.Geometry.GetLocalSize().Y - SeparatorHeight) / 2.0f;
235       Объявляет — FPaintGeometry Geometry = CurWidget.Geometry.ToPaintGeometry(FVector2f(1.0f, SeparatorHeight), FSlateLayoutTransform(FVector2f(CurWidget.Geometry.GetLocalSize().X + 1.0f, Offset)));
238       Объявляет — FSlateRenderTransform NewTransform = Geometry.GetAccumulatedRenderTransform();
239       Вызывает NewTransform.SetTranslation(NewTransform.GetTranslation().RoundToVector())
240       Вызывает Geometry.SetRenderTransform(NewTransform)
242       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, Geometry, SeparatorBrush, ESlateDrawEffect::None, SeparatorBrush->GetTint(InWidgetStyle) )
252     Записывает в MaxLayerId значение FMath::Max( MaxLayerId, CurWidgetsMaxLayerId )
257 Если (ForegroundTab != TSharedPtr<SDockTab>())
259   Вызывает checkSlow(ForegroundTabGeometry)
260   Объявляет — FSlateRect ChildClipRect = MyCullingRect.IntersectionWith( ForegroundTabGeometry->Geometry.GetLayoutBoundingRect() );
261   Объявляет — const int32 CurWidgetsMaxLayerId = ForegroundTabGeometry->Widget->Paint( Args.WithNewParent(this), ForegroundTabGeometry->Geometry, ChildClipRect, OutDrawElements, MaxLayerId, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) );
262   Записывает в MaxLayerId значение FMath::Max( MaxLayerId, CurWidgetsMaxLayerId )
265 Возвращает MaxLayerId
```

<a id="sym-1555281"></a>

## SDockingTabWell::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 268 · function

```
FVector2D SDockingTabWell::ComputeDesiredSize(float) const
```

AST · строки 268–296

```
270 Объявляет — FVector2D DesiredSizeResult(0,0);
272 Объявляет — TSharedPtr<SDockTab> TabBeingDragged = TabBeingDraggedPtr;
274 Цикл — for ( int32 TabIndex=0; TabIndex < Tabs.Num(); ++TabIndex )
277   Объявляет — const TSharedRef<SDockTab>& SomeTab = Tabs[TabIndex];
280   Если (SomeTab != TabBeingDragged)
282     Объявляет — const FVector2D SomeTabDesiredSize = SomeTab->GetDesiredSize();
283     Обновляет DesiredSizeResult.X операцией += с SomeTabDesiredSize.X
284     Записывает в DesiredSizeResult.Y значение FMath::Max(SomeTabDesiredSize.Y, DesiredSizeResult.Y)
288 Если ( TabBeingDragged.IsValid() )
290   Объявляет — const FVector2D SomeTabDesiredSize = TabBeingDragged->GetDesiredSize();
291   Обновляет DesiredSizeResult.X операцией += с SomeTabDesiredSize.X
292   Записывает в DesiredSizeResult.Y значение FMath::Max(SomeTabDesiredSize.Y, DesiredSizeResult.Y)
295 Возвращает DesiredSizeResult
```

<a id="sym-1555282"></a>

## SDockingTabWell::GetChildren

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 299 · function

```
FChildren * SDockingTabWell::GetChildren()
```

Применяет унарный оператор & к Tabs и возвращает результат.

AST · строки 299–302

```
301 Возвращает &Tabs
```

<a id="sym-1555283"></a>

## SDockingTabWell::ComputeChildSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 305 · function

```
FVector2D SDockingTabWell::ComputeChildSize(const FGeometry & AllottedGeometry) const
```

AST · строки 305–343

```
307 Объявляет — const int32 NumChildren = Tabs.Num();
310 Объявляет — const float OverlapWidth = (NumChildren > 0) ? Tabs[0]->GetOverlapWidth() : 0.0f;
316 Объявляет — const FVector2D ChildSize = TabBeingDraggedPtr.IsValid() ? FVector2D( (AllottedGeometry.GetLocalSize().X - OverlapWidth) / ( NumChildren + 1 ) + OverlapWidth, AllottedGeometry.GetLocalSize().Y ) : FVector2D( (AllottedGeometry.GetLocalSize().X - OverlapWidth) / NumChildren + OverlapWidth, AllottedGeometry.GetLocalSize().Y );
322 Объявляет — TSharedPtr<SDockTab> FirstTab = (NumChildren > 0) ? Tabs[0] : TabBeingDraggedPtr;
327 Объявляет — FVector2D MaxTabSize(0,0);
328 Если ( FirstTab.IsValid() )
330   Объявляет — const ETabRole RoleToUse = FirstTab->GetVisualTabRole();
331   Записывает в MaxTabSize значение FDockingConstants::GetMaxTabSizeFor(RoleToUse)
333 Иначе
335   Записывает в MaxTabSize значение FDockingConstants::MaxMinorTabSize
339 Возвращает FVector2D ( FMath::Min( ChildSize.X, MaxTabSize.X ), FMath::Min( ChildSize.Y, MaxTabSize.Y ) )
```

<a id="sym-1555284"></a>

## SDockingTabWell::ComputeDraggedTabOffset

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 346 · function

```
float SDockingTabWell::ComputeDraggedTabOffset(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FVector2D & InTabGrabOffsetFraction) const
```

AST · строки 346–359

```
348 Объявляет — const FVector2D ComputedChildSize = ComputeChildSize(MyGeometry);
349 Объявляет — const FVector2D ChildSizeNoName = FVector2D(FDockingConstants::MaxTabSizeNoNameWidth, ComputedChildSize.Y);
350 Объявляет — const FVector2D ChildSizeNoNameCantClose = FVector2D(FDockingConstants::MaxTabSizeNoNameCantCloseWidth, ComputedChildSize.Y);
352 Объявляет — FVector2D ChildSizeToUse = ComputedChildSize;
353 Если (TabBeingDraggedPtr.IsValid() && TabBeingDraggedPtr->IsTabNameHidden())
355   Записывает в ChildSizeToUse значение TabBeingDraggedPtr->CanCloseTab() ? ChildSizeNoName : ChildSizeNoNameCantClose
358 Возвращает MyGeometry.AbsoluteToLocal( MouseEvent.GetScreenSpacePosition() ).X - InTabGrabOffsetFraction .X * ChildSizeToUse.X
```

<a id="sym-1555285"></a>

## SDockingTabWell::ComputeChildDropIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 362 · function

```
int32 SDockingTabWell::ComputeChildDropIndex(const FGeometry & MyGeometry,const TSharedRef<SDockTab> & TabBeingDragged) const
```

AST · строки 362–411

```
364 Объявляет — const float ChildWidth = ComputeChildSize(MyGeometry).X;
365 Объявляет — const float ChildWidthWithOverlap = ChildWidth - TabBeingDragged->GetOverlapWidth();
366 Объявляет — float DraggedChildCenter = ChildBeingDraggedOffset + ChildWidth / 2;
369 Объявляет — float XOffset = 0.f;
370 Цикл — for ( int32 TabIndex=0; TabIndex < Tabs.Num(); ++TabIndex )
372   Если (XOffset >= ChildBeingDraggedOffset)
374     Выходит из ближайшего цикла или switch — break;
377   Обновляет XOffset операцией += с ChildWidth
378   Объявляет — const TSharedRef<SDockTab>& SomeTab = Tabs[TabIndex];
379   Если (SomeTab->IsTabNameHidden())
381     Если (!SomeTab->CanCloseTab())
383       Обновляет DraggedChildCenter операцией += с ChildWidth - FDockingConstants::MaxTabSizeNoNameCantCloseWidth
385     Иначе
387       Обновляет DraggedChildCenter операцией += с ChildWidth - FDockingConstants::MaxTabSizeNoNameWidth
393 Объявляет — TArray<TSharedRef<SDockTab>> TabsArray = Tabs.AsArrayCopy();
394 Объявляет — TSharedRef<SDockTab>* LevelEditorTab = TabsArray.FindByPredicate([](TSharedRef<SDockTab> InDockTab) { return InDockTab->GetLayoutIdentifier().TabType == FName("LevelEditor"); });
400 Объявляет — const bool bIsLevelEditorPrimaryArea = LevelEditorTab != nullptr;
401 Объявляет — const bool bIsHomeScreenEnabled = UE::Editor::HomeScreen::IsHomeScreenEnabled();
403 Объявляет — int32 MinClamp = 0;
404 Если (bIsLevelEditorPrimaryArea)
406   Записывает в MinClamp значение bIsHomeScreenEnabled ? /** First 2 are locked from the HomeScreen and the LevelEditor */ 2 : /** First is locked from the LevelEditor */ 1
409 Объявляет — const int32 DropLocationIndex = FMath::Clamp(static_cast<int32>(DraggedChildCenter / ChildWidthWithOverlap), MinClamp, Tabs.Num());
410 Возвращает DropLocationIndex
```

<a id="sym-1555286"></a>

## SDockingTabWell::ComputeChildDropIndex::__anon1e10e4a30202

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 395 · function

```
SDockingTabWell::ComputeChildDropIndex::__anon1e10e4a30202(TSharedRef<SDockTab> InDockTab)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Возвращает InDockTab->GetLayoutIdentifier().TabType == FName("LevelEditor")
```

<a id="sym-1555287"></a>

## SDockingTabWell::StartDraggingTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 414 · function

```
FReply SDockingTabWell::StartDraggingTab(TSharedRef<SDockTab> TabToStartDragging,FVector2D InTabGrabOffsetFraction,const FPointerEvent & MouseEvent)
```

AST · строки 414–465

```
416 Объявляет — TSharedPtr<FTabManager> TabManager = TabToStartDragging->GetTabManagerPtr();
417 Если (!TabManager.IsValid())
419   Возвращает FReply::Handled()
422 Объявляет — const bool bCanLeaveTabWell = TabManager->GetPrivateApi().CanTabLeaveTabWell( TabToStartDragging );
425 Записывает в this->ChildBeingDraggedOffset значение ComputeDraggedTabOffset( MouseEvent.FindGeometry(SharedThis(this)), MouseEvent, InTabGrabOffsetFraction )
428 Записывает в TabBeingDraggedPtr значение TabToStartDragging
429 Записывает в TabGrabOffsetFraction значение InTabGrabOffsetFraction
430 Вызывает Tabs.Remove(TabToStartDragging)
433 Если (bCanLeaveTabWell)
436   Записывает в ForegroundTabIndex значение INDEX_NONE
437   Вызывает ParentTabStackPtr.Pin()->OnTabRemoved(TabToStartDragging->GetLayoutIdentifier())
439   Ветка препроцессора — #if PLATFORM_MAC
441     Вызывает FPlatformApplicationMisc::ActivateApplication()
443   Объявляет — TSharedPtr<SDockingArea> DockArea = GetDockArea();
445   Если (TabToStartDragging->GetTabRole() == ETabRole::MajorTab)
447     Вызывает DockArea->DetachPanelDrawerArea()
451   Объявляет — TSharedRef<FDockingDragOperation> DragDropOperation = FDockingDragOperation::New( TabToStartDragging, InTabGrabOffsetFraction, DockArea.ToSharedRef(), ParentTabStackPtr.Pin()->GetTabStackGeometry().GetLocalSize() );
459   Возвращает FReply::Handled().BeginDragDrop( DragDropOperation )
461 Иначе
463   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
```

<a id="sym-1555288"></a>

## SDockingTabWell::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 467 · function

```
void SDockingTabWell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 467–491

```
469 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
470 Если ( DragDropOperation.IsValid() )
472   Если (DragDropOperation->CanDockInNode(ParentTabStackPtr.Pin().ToSharedRef(), FDockingDragOperation::DockingViaTabWell))
477     Вызывает DragDropOperation->OnTabWellEntered( SharedThis(this) )
480     Записывает в this->TabBeingDraggedPtr значение DragDropOperation->GetTabBeingDragged()
483     Вызывает Tabs.Add(TabBeingDraggedPtr.ToSharedRef())
485     Записывает в this->TabGrabOffsetFraction значение DragDropOperation->GetTabGrabOffsetFraction()
488     Вызывает ParentTabStackPtr.Pin()->SetNodeContent(DragDropOperation->GetTabBeingDragged()->GetContent(), FDockingStackOptionalContent())
```

<a id="sym-1555289"></a>

## SDockingTabWell::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 493 · function

```
void SDockingTabWell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 493–542

```
495 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
496 Если ( DragDropOperation.IsValid() )
498   Объявляет — TSharedRef<SDockingTabStack> ParentTabStack = ParentTabStackPtr.Pin().ToSharedRef();
499   Объявляет — TSharedPtr<SDockTab> TabBeingDragged = this->TabBeingDraggedPtr;
501   Если ( TabBeingDragged.IsValid() && DragDropOperation->CanDockInNode(ParentTabStack, FDockingDragOperation::DockingViaTabWell) )
504     Объявляет — const int32 LastForegroundTabIndex = Tabs.Find(TabBeingDragged.ToSharedRef());
506     Если ( Tabs.Num() > 1 )
509       Если (LastForegroundTabIndex + 1 < Tabs.Num())
511         Вызывает BringTabToFront(LastForegroundTabIndex + 1)
513       Иначе
515         Вызывает BringTabToFront(FMath::Max(LastForegroundTabIndex - 1, 0))
520     Вызывает Tabs.Remove(TabBeingDraggedPtr.ToSharedRef())
523     Вызывает TabBeingDragged->SetParent()
527     Вызывает this->TabBeingDraggedPtr.Reset()
530     Если (Tabs.Num() == 0)
533       Вызывает ParentTabStack->OnLastTabRemoved()
536     Вызывает GetDockArea()->CleanUp( SDockingNode::TabRemoval_DraggedOut )
538     Объявляет — const FGeometry& DockNodeGeometry = ParentTabStack->GetTabStackGeometry();
539     Вызывает DragDropOperation->OnTabWellLeft( SharedThis(this), DockNodeGeometry )
```

<a id="sym-1555290"></a>

## SDockingTabWell::OnDragOver

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 545 · function

```
FReply SDockingTabWell::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 545–559

```
547 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
548 Если ( DragDropOperation.IsValid() )
550   Если (DragDropOperation->CanDockInNode(ParentTabStackPtr.Pin().ToSharedRef(), FDockingDragOperation::DockingViaTabWell))
554     Записывает в this->ChildBeingDraggedOffset значение ComputeDraggedTabOffset(MyGeometry, DragDropEvent, TabGrabOffsetFraction)
555     Возвращает FReply::Handled()
558 Возвращает FReply::Unhandled()
```

<a id="sym-1555291"></a>

## SDockingTabWell::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 561 · function

```
FReply SDockingTabWell::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 561–603

```
563 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
564 Если (DragDropOperation.IsValid())
566   Если (DragDropOperation->CanDockInNode(ParentTabStackPtr.Pin().ToSharedRef(), FDockingDragOperation::DockingViaTabWell))
571     Если (!TabBeingDraggedPtr.IsValid())
573       Записывает в TabBeingDraggedPtr значение DragDropOperation->GetTabBeingDragged()
576     Если ( ensure( TabBeingDraggedPtr.IsValid() ) )
579       Объявляет — const TSharedRef<SDockTab> TabBeingDragged = TabBeingDraggedPtr.ToSharedRef();
582       Объявляет — const int32 DropLocationIndex = ComputeChildDropIndex(MyGeometry, TabBeingDragged);
584       Вызывает ensure( DragDropOperation->GetTabBeingDragged().ToSharedRef() == TabBeingDragged )
587       Вызывает Tabs.Remove(TabBeingDraggedPtr.ToSharedRef())
590       Вызывает ParentTabStackPtr.Pin()->OpenTab(TabBeingDragged, DropLocationIndex)
593       Вызывает TabBeingDraggedPtr.Reset()
596       Возвращает FReply::Handled()
602 Возвращает FReply::Unhandled()
```

<a id="sym-1555292"></a>

## SDockingTabWell::GetWindowZoneOverride

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 605 · function

```
EWindowZone::Type SDockingTabWell::GetWindowZoneOverride() const
```

AST · строки 605–626

```
610 Если (const TSharedPtr<SDockingTabStack> ParentTabStack = ParentTabStackPtr.Pin())
613   Объявляет — const TSharedPtr<SDockingArea> ParentDockingArea = ParentTabStack->GetDockArea();
617   Если (ParentDockingArea && ParentDockingArea->GetParentWindow())
620     Возвращает EWindowZone::TitleBar
625 Возвращает EWindowZone::ClientArea
```

<a id="sym-1555293"></a>

## SDockingTabWell::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 628 · function

```
FReply SDockingTabWell::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 628–648

```
630 Если (this->HasMouseCapture() && TabBeingDraggedPtr.IsValid())
632   Объявляет — const TSharedRef<SDockTab> TabBeingDragged = TabBeingDraggedPtr.ToSharedRef();
633   Вызывает this->TabBeingDraggedPtr.Reset()
634   Объявляет — const int32 DropLocationIndex = ComputeChildDropIndex(MyGeometry, TabBeingDragged);
637   Вызывает Tabs.Remove(TabBeingDragged)
638   Вызывает Tabs.Insert(TabBeingDragged, DropLocationIndex)
640   Вызывает BringTabToFront(TabBeingDragged)
642   Возвращает FReply::Handled().ReleaseMouseCapture()
644 Иначе
646   Возвращает FReply::Unhandled()
```

<a id="sym-1555294"></a>

## SDockingTabWell::OnMouseMove

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 650 · function

```
FReply SDockingTabWell::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 650–663

```
652 Если (this->HasMouseCapture())
656   Записывает в this->ChildBeingDraggedOffset значение ComputeDraggedTabOffset(MyGeometry, MouseEvent, TabGrabOffsetFraction)
657   Возвращает FReply::Handled()
659 Иначе
661   Возвращает FReply::Unhandled()
```

<a id="sym-1555295"></a>

## SDockingTabWell::BringTabToFront

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 666 · function

```
void SDockingTabWell::BringTabToFront(int32 TabIndexToActivate)
```

AST · строки 666–726

```
668 Объявляет — const bool bActiveIndexChanging = TabIndexToActivate != ForegroundTabIndex;
670 Если ( bActiveIndexChanging )
672   Объявляет — const int32 LastForegroundTabIndex = ForegroundTabIndex >= Tabs.Num() ? INDEX_NONE : ForegroundTabIndex;
677   Записывает в ForegroundTabIndex значение FMath::Min(TabIndexToActivate, Tabs.Num()-1)
679   Объявляет — TSharedPtr<SDockingArea> MyDockArea = GetDockArea();
680   Если ( Tabs.Num() > 0 && MyDockArea.IsValid() )
682     Объявляет — const TSharedPtr<SDockTab> PreviousForegroundTab = (LastForegroundTabIndex == INDEX_NONE) ? TSharedPtr<SDockTab>() : Tabs[LastForegroundTabIndex];
686     Объявляет — const TSharedPtr<SDockTab> NewForegroundTab = (ForegroundTabIndex == INDEX_NONE) ? TSharedPtr<SDockTab>() : Tabs[ForegroundTabIndex];
691     Если (PreviousForegroundTab != NewForegroundTab)
693       Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
694       Объявляет — TSharedPtr<FTabManager> LocalTabManager = MyDockArea->GetTabManager();
696       Если (GlobalTabManager != LocalTabManager)
698         Вызывает LocalTabManager->GetPrivateApi().OnTabForegrounded(NewForegroundTab, PreviousForegroundTab)
701       Вызывает GlobalTabManager->GetPrivateApi().OnTabForegrounded(NewForegroundTab, PreviousForegroundTab)
707 Вызывает RefreshParentContent()
710 Если ( ForegroundTabIndex != INDEX_NONE )
712   Объявляет — const TSharedRef<SDockTab>& ForegroundTab = Tabs[ForegroundTabIndex];
713   Объявляет — TSharedPtr<FTabManager> TabManager = ForegroundTab->GetTabManagerPtr();
714   Если (TabManager.IsValid())
716     Если (TabManager == FGlobalTabmanager::Get())
718       Вызывает FGlobalTabmanager::Get()->UpdateMainMenu(ForegroundTab, false)
720     Иначе
722       Вызывает TabManager->UpdateMainMenu(ForegroundTab, false)
```

<a id="sym-1555296"></a>

## SDockingTabWell::BringTabToFront

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 729 · function

```
void SDockingTabWell::BringTabToFront(TSharedPtr<SDockTab> TabToActivate)
```

AST · строки 729–742

```
731 Если (Tabs.Num() > 0)
733   Цикл — for (int32 TabIndex=0; TabIndex < Tabs.Num(); ++TabIndex )
735     Если (Tabs[TabIndex] == TabToActivate)
737       Вызывает BringTabToFront( TabIndex )
738       Завершает вызов без значения
```

<a id="sym-1555297"></a>

## SDockingTabWell::GetForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 745 · function

```
TSharedPtr<SDockTab> SDockingTabWell::GetForegroundTab() const
```

AST · строки 745–752

```
747 Если (TabBeingDraggedPtr.IsValid())
749   Возвращает TabBeingDraggedPtr
751 Возвращает (Tabs.Num() > 0 && ForegroundTabIndex > INDEX_NONE) ? Tabs[ForegroundTabIndex] : TSharedPtr<SDockTab>()
```

<a id="sym-1555298"></a>

## SDockingTabWell::GetForegroundTabIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 755 · function

```
int32 SDockingTabWell::GetForegroundTabIndex() const
```

AST · строки 755–758

```
757 Возвращает (Tabs.Num() > 0) ? ForegroundTabIndex : INDEX_NONE
```

<a id="sym-1555299"></a>

## SDockingTabWell::RemoveAndDestroyTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 760 · function

```
void SDockingTabWell::RemoveAndDestroyTab(const TSharedRef<SDockTab> & TabToRemove,SDockingNode::ELayoutModification RemovalMethod)
```

AST · строки 760–840

```
762 Объявляет — int32 TabIndex = Tabs.Find(TabToRemove);
764 Если (TabIndex != INDEX_NONE)
766   Объявляет — const TSharedPtr<SDockingTabStack> ParentTabStack = ParentTabStackPtr.Pin();
770   Объявляет — int32 OldTabIndex = FMath::Max(ForegroundTabIndex, 0);
773   Вызывает BringTabToFront(TabIndex)
776   Если (TabIndex == OldTabIndex)
778     Если (OldTabIndex == Tabs.Num() - 1)
781       Записывает в OldTabIndex значение FMath::Max(OldTabIndex - 1, 0)
784     Иначе
787       Операция — ++OldTabIndex
792   Вызывает BringTabToFront(OldTabIndex)
795   Вызывает Tabs.RemoveAt(TabIndex)
798   Если (TabIndex <= ForegroundTabIndex)
800     Операция — --ForegroundTabIndex
803   Если (RemovalMethod == SDockingNode::ELayoutModification::TabRemoval_Sidebar && ForegroundTabIndex == INDEX_NONE)
805     Вызывает FGlobalTabmanager::Get()->SetActiveTab(nullptr)
809   Если ( ensure(ParentTabStack.IsValid()) )
811     Объявляет — TSharedPtr<SDockingArea> DockAreaPtr = ParentTabStack->GetDockArea();
813     Вызывает ParentTabStack->OnTabClosed( TabToRemove, RemovalMethod )
817     Если (RemovalMethod == SDockingNode::TabRemoval_Closed)
819       Если (DockAreaPtr.IsValid())
821         Вызывает DockAreaPtr->GetTabManager()->GetPrivateApi().OnTabClosing( TabToRemove )
825     Если (Tabs.Num() == 0)
827       Вызывает ParentTabStack->OnLastTabRemoved()
829     Иначе
831       Вызывает RefreshParentContent()
834     Если (DockAreaPtr.IsValid())
836       Вызывает DockAreaPtr->CleanUp( RemovalMethod )
```

<a id="sym-1555300"></a>

## SDockingTabWell::RefreshParentContent

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 842 · function

```
void SDockingTabWell::RefreshParentContent()
```

AST · строки 842–868

```
844 Если (Tabs.Num() > 0 && ForegroundTabIndex != INDEX_NONE)
846   Объявляет — const TSharedRef<SDockTab>& ForegroundTab = Tabs[ForegroundTabIndex];
847   Вызывает FGlobalTabmanager::Get()->SetActiveTab( ForegroundTab )
849   Объявляет — TSharedPtr<SWindow> ParentWindowPtr = ForegroundTab->GetParentWindow();
850   Если (ParentWindowPtr.IsValid() && ParentWindowPtr != FGlobalTabmanager::Get()->GetRootWindow())
852     Вызывает ParentWindowPtr->SetTitle( ForegroundTab->GetTabLabel() )
855   Объявляет — TSharedPtr<SDockingTabStack> ParentTabStack = ParentTabStackPtr.Pin();
857   Объявляет — FDockingStackOptionalContent OptionalContent;
858   Записывает в OptionalContent.ContentLeft значение ForegroundTab->GetLeftContent()
859   Записывает в OptionalContent.ContentRight значение ForegroundTab->GetRightContent()
860   Записывает в OptionalContent.TitleBarContentRight значение ForegroundTab->GetTitleBarRightContent()
862   Вызывает ParentTabStack->SetNodeContent(ForegroundTab->GetContent(), OptionalContent)
864 Иначе
866   Вызывает ParentTabStackPtr.Pin()->SetNodeContent(SNullWidget::NullWidget, FDockingStackOptionalContent())
```

<a id="sym-1555301"></a>

## SDockingTabWell::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 870 · function

```
TSharedPtr<SDockingArea> SDockingTabWell::GetDockArea()
```

AST · строки 870–873

```
872 Возвращает ParentTabStackPtr.IsValid() ? ParentTabStackPtr.Pin()->GetDockArea() : TSharedPtr<SDockingArea>()
```

<a id="sym-1555302"></a>

## SDockingTabWell::GetParentDockTabStack

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.cpp, строка 876 · function

```
TSharedPtr<SDockingTabStack> SDockingTabWell::GetParentDockTabStack()
```

AST · строки 876–879

```
878 Возвращает ParentTabStackPtr.IsValid() ? ParentTabStackPtr.Pin() : TSharedPtr<SDockingTabStack>()
```

<a id="sym-1555303"></a>

## FDockingConstants::GetMaxTabSizeFor

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 24 · prototype

```
const FVector2D FDockingConstants::GetMaxTabSizeFor(ETabRole TabRole)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555271)

<a id="sym-1555304"></a>

## SDockingTabWell::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 35 · function

```
SDockingTabWell::SLATE_BEGIN_ARGS(SDockingTabWell)
```

AST · строки 35–37

```
36 Инициализирует — : _ParentStackNode( TSharedPtr<SDockingTabStack>( NULL ) )
37 Пустое тело функции.
```

<a id="sym-1555305"></a>

## SDockingTabWell::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 38 · prototype

```
SDockingTabWell::SLATE_ATTRIBUTE(TSharedPtr<SDockingTabStack>,ParentStackNode)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-1555306"></a>

## SDockingTabWell::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 43 · prototype

```
void SDockingTabWell::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555273)

<a id="sym-1555307"></a>

## SDockingTabWell::GetNumTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 46 · prototype

```
int32 SDockingTabWell::GetNumTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555276)

Комментарий исходника

```
@return How many tabs there are.
```

<a id="sym-1555308"></a>

## SDockingTabWell::GetTabs

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 49 · prototype

```
const TSlotlessChildren<SDockTab> & SDockingTabWell::GetTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555274)

Комментарий исходника

```
@return All child tabs in this node
```

<a id="sym-1555309"></a>

## SDockingTabWell::GetTabIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 52 · prototype

```
int32 SDockingTabWell::GetTabIndex(const TSharedPtr<SDockTab> & InTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555275)

Комментарий исходника

```
@return Index of the tab in this dock or INDEX_NONE
```

<a id="sym-1555310"></a>

## SDockingTabWell::AddTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 60 · prototype

```
void SDockingTabWell::AddTab(const TSharedRef<SDockTab> & InTab,int32 AtIndex=INDEX_NONE,bool bKeepInactive=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555277)

Комментарий исходника

```
Add a new tab (InTab) to the TabWell at location (AtIndex).

@param InTab     TheTab to add
@param AtIndex   Add at this index or at the end if INDEX_NONE(default)
```

<a id="sym-1555311"></a>

## SDockingTabWell::BringTabToFront

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 63 · prototype

```
void SDockingTabWell::BringTabToFront(int32 TabIndexToActivate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555295)

Комментарий исходника

```
Activate the tab specified by TabToActivate index.
```

<a id="sym-1555312"></a>

## SDockingTabWell::BringTabToFront

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 66 · prototype

```
void SDockingTabWell::BringTabToFront(TSharedPtr<SDockTab> TabToActivate)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555296)

Комментарий исходника

```
Activate the tab specified by TabToActivate SDockTab.
```

<a id="sym-1555313"></a>

## SDockingTabWell::GetForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 69 · prototype

```
TSharedPtr<SDockTab> SDockingTabWell::GetForegroundTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555297)

Комментарий исходника

```
Gets the currently active tab (or the currently dragged tab), or a null pointer if no tab is active.
```

<a id="sym-1555314"></a>

## SDockingTabWell::GetForegroundTabIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 72 · prototype

```
int32 SDockingTabWell::GetForegroundTabIndex() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555298)

Комментарий исходника

```
Gets the index of the currently active tab, or INDEX_NONE if no tab is active or a tab is being dragged.
```

<a id="sym-1555315"></a>

## SDockingTabWell::RemoveAndDestroyTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 80 · prototype

```
void SDockingTabWell::RemoveAndDestroyTab(const TSharedRef<SDockTab> & TabToRemove,SDockingNode::ELayoutModification RemovalMethod)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555299)

Комментарий исходника

```
Removes the passed in tab from the tab well and trashes it.

@param TabToRemove     The tab to be removed
@param RemovalMethod   The user action that caused the tab to be removed
```

<a id="sym-1555316"></a>

## SDockingTabWell::RefreshParentContent

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 82 · prototype

```
void SDockingTabWell::RefreshParentContent()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555300)

<a id="sym-1555317"></a>

## SDockingTabWell::GetDockArea

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 85 · prototype

```
TSharedPtr<SDockingArea> SDockingTabWell::GetDockArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555301)

Комментарий исходника

```
Gets the dock area that this resides in
```

<a id="sym-1555318"></a>

## SDockingTabWell::GetParentDockTabStack

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 88 · prototype

```
TSharedPtr<SDockingTabStack> SDockingTabWell::GetParentDockTabStack()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555302)

Комментарий исходника

```
Gets the parent dockable tab stack this tab well belong to
```

<a id="sym-1555319"></a>

## SDockingTabWell::StartDraggingTab

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 99 · prototype

```
FReply SDockingTabWell::StartDraggingTab(TSharedRef<SDockTab> TabToStartDragging,FVector2D TabGrabOffsetFraction,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555287)

Комментарий исходника

```
A tab notifies us that the started dragging it, so we should begin re-arranging layout

@param TabToStartDragging      The tab that notified us that the user started dragging it
@param TabGrabOffsetFraction   The offset into the tab where the user grabbed it; as a fraction of the tab's size.
@param MouseEvent              The mouse event that caused this dragging to start.

@return The DragDrop operation
```

<a id="sym-1555320"></a>

## SDockingTabWell::ComputeChildSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 102 · prototype

```
FVector2D SDockingTabWell::ComputeChildSize(const FGeometry & AllottedGeometry) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555283)

<a id="sym-1555321"></a>

## SDockingTabWell::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 105 · prototype

```
void SDockingTabWell::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555278)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1555322"></a>

## SDockingTabWell::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 106 · prototype

```
int32 SDockingTabWell::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555280)

<a id="sym-1555323"></a>

## SDockingTabWell::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 107 · prototype

```
FVector2D SDockingTabWell::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555281)

<a id="sym-1555324"></a>

## SDockingTabWell::GetChildren

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 108 · prototype

```
FChildren * SDockingTabWell::GetChildren()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555282)

<a id="sym-1555325"></a>

## SDockingTabWell::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 109 · prototype

```
void SDockingTabWell::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555288)

<a id="sym-1555326"></a>

## SDockingTabWell::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 110 · prototype

```
void SDockingTabWell::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555289)

<a id="sym-1555327"></a>

## SDockingTabWell::OnDragOver

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 111 · prototype

```
FReply SDockingTabWell::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555290)

<a id="sym-1555328"></a>

## SDockingTabWell::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 112 · prototype

```
FReply SDockingTabWell::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555291)

<a id="sym-1555329"></a>

## SDockingTabWell::GetWindowZoneOverride

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 113 · prototype

```
EWindowZone::Type SDockingTabWell::GetWindowZoneOverride() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555292)

<a id="sym-1555330"></a>

## SDockingTabWell::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 114 · prototype

```
FReply SDockingTabWell::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555293)

<a id="sym-1555331"></a>

## SDockingTabWell::OnMouseMove

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 115 · prototype

```
FReply SDockingTabWell::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555294)

<a id="sym-1555332"></a>

## SDockingTabWell::ComputeDraggedTabOffset

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 129 · prototype

```
float SDockingTabWell::ComputeDraggedTabOffset(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const FVector2D & TabGrabOffsetFraction) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555284)

Комментарий исходника

```
Compute the offset of the tab being dragged given:

@param MyGeomtry                The tab well's geometry
@param MouseEvent               The mouse event that is effecting the drag
@param TabGrabOffsetFraction    How far into the tab the user grabbed it, as a fraction of the tab's size

@return the offset of the tab from the beginning of the TabWell
```

<a id="sym-1555333"></a>

## SDockingTabWell::ComputeChildDropIndex

Source/Runtime/Slate/Private/Framework/Docking/SDockingTabWell.h, строка 135 · prototype

```
int32 SDockingTabWell::ComputeChildDropIndex(const FGeometry & MyGeometry,const TSharedRef<SDockTab> & TabBeingDragged) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555285)

Комментарий исходника

```
The user is dropping a tab on this TabWell, and the TabWell's geometry is currently MyGeometry.
@return the index of the slot into which the tab shoudl go.
```

<a id="sym-1555334"></a>

## BorderBrushFromDockDirection

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 8 · function

```
const FSlateBrush * BorderBrushFromDockDirection(SDockingNode::RelativeDirection DockDirection)
```

AST · строки 8–20

```
11 Выбор ветви — switch( DockDirection )
13   Ветка SDockingNode::LeftOf
13     Возвращает FCoreStyle::Get().GetBrush( "Docking.Cross.BorderLeft" )
14   Ветка SDockingNode::Above
14     Возвращает FCoreStyle::Get().GetBrush( "Docking.Cross.BorderTop" )
15   Ветка SDockingNode::RightOf
15     Возвращает FCoreStyle::Get().GetBrush( "Docking.Cross.BorderRight" )
16   Ветка SDockingNode::Below
16     Возвращает FCoreStyle::Get().GetBrush( "Docking.Cross.BorderBottom" )
17   Ветка default
18   Ветка SDockingNode::Center
18     Возвращает FCoreStyle::Get().GetBrush( "Docking.Cross.BorderCenter" )
```

<a id="sym-1555335"></a>

## SDockingTarget::Construct

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 27 · function

```
void SDockingTarget::Construct(const FArguments & InArgs)
```

AST · строки 27–74

```
29 Записывает в OwnerNode значение InArgs._OwnerNode
30 Записывает в DockDirection значение InArgs._DockDirection
31 Записывает в bIsDragHovered значение false
34 Выбор ветви — switch( DockDirection )
36   Ветка SDockingNode::LeftOf
37     Записывает в TargetImage значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockLeft" )
38     Записывает в TargetImage_Hovered значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockLeft_Hovered" )
39     Выходит из ближайшего цикла или switch — break;
41   Ветка SDockingNode::Above
42     Записывает в TargetImage значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockTop" )
43     Записывает в TargetImage_Hovered значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockTop_Hovered" )
44     Выходит из ближайшего цикла или switch — break;
46   Ветка SDockingNode::RightOf
47     Записывает в TargetImage значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockRight" )
48     Записывает в TargetImage_Hovered значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockRight_Hovered" )
49     Выходит из ближайшего цикла или switch — break;
51   Ветка SDockingNode::Below
52     Записывает в TargetImage значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockBottom" )
53     Записывает в TargetImage_Hovered значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockBottom_Hovered" )
54     Выходит из ближайшего цикла или switch — break;
56   Ветка default
57   Ветка SDockingNode::Center
58     Записывает в TargetImage значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockCenter" )
59     Записывает в TargetImage_Hovered значение FCoreStyle::Get().GetBrush( "Docking.Cross.DockCenter_Hovered" )
60     Выходит из ближайшего цикла или switch — break;
63 Вызывает SBorder::Construct( SBorder::FArguments() .ColorAndOpacity(FCoreStyle::Get().GetColor("Docking.Cross.Tint")) .BorderBackgroundColor(FCoreStyle::Get().GetColor("Docking.Cross.Tint")) .BorderImage( BorderBrushFromDockDirection(InArgs._DockDirection) ) .HAlign(DockDirection == SDockingNode::Center ? HAlign_Center : HAlign_Fill) .VAlign(DockDirection == SDockingNode::Center ? VAlign_Center : VAlign_Fill) [ SNew(SImage) .Image( this, &SDockingTarget::GetTargetImage ) ] )
```

<a id="sym-1555336"></a>

## SDockingTarget::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 77 · function

```
void SDockingTarget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 77–89

```
79 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
80 Если ( DragDropOperation.IsValid() )
82   Записывает в bIsDragHovered значение true
84   Вызывает SetColorAndOpacity(FCoreStyle::Get().GetColor(TEXT("Docking.Cross.HoveredTint")))
87   Вызывает DragDropOperation->SetHoveredTarget( FDockingDragOperation::FDockTarget(OwnerNode.Pin(), GetDockDirection()), DragDropEvent )
```

<a id="sym-1555337"></a>

## SDockingTarget::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 91 · function

```
void SDockingTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 91–103

```
93 Объявляет — TSharedPtr<FDockingDragOperation> DragDropOperation = DragDropEvent.GetOperationAs<FDockingDragOperation>();
94 Если ( DragDropOperation.IsValid() )
96   Записывает в bIsDragHovered значение false
98   Вызывает SetColorAndOpacity(FCoreStyle::Get().GetColor(TEXT("Docking.Cross.Tint")))
101   Вызывает DragDropOperation->SetHoveredTarget( FDockingDragOperation::FDockTarget(), DragDropEvent )
```

<a id="sym-1555338"></a>

## SDockingTarget::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 105 · function

```
FReply SDockingTarget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 105–118

```
107 Если (DragDropEvent.GetOperationAs<FDockingDragOperation>().IsValid())
109   Объявляет — TSharedPtr<SDockingNode> PinnedOwnerNode = OwnerNode.Pin();
112   Возвращает PinnedOwnerNode->OnUserAttemptingDock( DockDirection, DragDropEvent )
114 Иначе
116   Возвращает FReply::Unhandled()
```

<a id="sym-1555339"></a>

## SDockingTarget::GetOwner

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 120 · function

```
TSharedPtr<SDockingNode> SDockingTarget::GetOwner() const
```

Возвращает результат OwnerNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает OwnerNode.Pin()
```

<a id="sym-1555340"></a>

## SDockingTarget::GetDockDirection

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 125 · function

```
SDockingNode::RelativeDirection SDockingTarget::GetDockDirection() const
```

AST · строки 125–128

```
127 Возвращает DockDirection
```

<a id="sym-1555341"></a>

## SDockingTarget::GetTargetImage

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.cpp, строка 130 · function

```
const FSlateBrush * SDockingTarget::GetTargetImage() const
```

AST · строки 130–135

```
132 Возвращает (bIsDragHovered) ? TargetImage_Hovered : TargetImage
```

<a id="sym-1555342"></a>

## SDockingTarget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 19 · function

```
SDockingTarget::SLATE_BEGIN_ARGS(SDockingTarget)
```

AST · строки 19–22

```
20 Инициализирует — : _OwnerNode() , _DockDirection(SDockingNode::LeftOf)
22 Пустое тело функции.
```

<a id="sym-1555343"></a>

## SDockingTarget::SLATE_ARGUMENT

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 24 · prototype

```
SDockingTarget::SLATE_ARGUMENT(TSharedPtr<class SDockingNode>,OwnerNode)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The DockNode that this target is representing. Docking will occur relative to this DockNode
```

<a id="sym-1555344"></a>

## SDockingTarget::OnDragEnter

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 32 · prototype

```
void SDockingTarget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555336)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1555345"></a>

## SDockingTarget::OnDragLeave

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 33 · prototype

```
void SDockingTarget::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555337)

<a id="sym-1555346"></a>

## SDockingTarget::OnDrop

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 34 · prototype

```
FReply SDockingTarget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555338)

<a id="sym-1555347"></a>

## SDockingTarget::GetOwner

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 38 · prototype

```
TSharedPtr<SDockingNode> SDockingTarget::GetOwner() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555339)

Комментарий исходника

```
@return the DockNode which this target represent
```

<a id="sym-1555348"></a>

## SDockingTarget::GetDockDirection

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 41 · prototype

```
SDockingNode::RelativeDirection SDockingTarget::GetDockDirection() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555340)

Комментарий исходника

```
@return the direction which we represent (relative to the OwnerTabStack)
```

<a id="sym-1555349"></a>

## SDockingTarget::GetTargetImage

Source/Runtime/Slate/Private/Framework/Docking/SDockingTarget.h, строка 44 · prototype

```
const FSlateBrush * SDockingTarget::GetTargetImage() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555341)

<a id="sym-1555350"></a>

## UE::Slate::Private::SPanelDrawerArea::Construct

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 31 · function

```
void UE::Slate::Private::SPanelDrawerArea::Construct(const FArguments & InArgs,const TSharedRef<SWidget> & InContent)
```

AST · строки 31–38

```
33 Записывает в AreaContent значение InContent
34 Записывает в OpenCloseAnimation значение FCurveSequence(0.f, AnimationLength, ECurveEaseFunction::QuadOut)
37 Вызывает SetupClosedLayout()
```

<a id="sym-1555351"></a>

## UE::Slate::Private::SPanelDrawerArea::~SPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 40 · function

```
UE::Slate::Private::SPanelDrawerArea::~SPanelDrawerArea()
```

AST · строки 40–43

```
42 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
```

<a id="sym-1555352"></a>

## UE::Slate::Private::SPanelDrawerArea::Tick

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 45 · function

```
void UE::Slate::Private::SPanelDrawerArea::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 45–67

```
48 Если (PanelDrawerData)
50   Объявляет — const FTabManager::FPanelDrawerSize& Size = PanelDrawerData->Size;
52   Объявляет — float TotalCoefficient = Size.MainContentCoefficient + Size.PanelDrawerCoefficient;
53   Если (TotalCoefficient == 0)
55     Записывает в DesiredOpenWidth значение (AllottedGeometry.GetLocalSize().X - SSplitterHandleWith) / 2
57   Иначе
59     Записывает в DesiredOpenWidth значение (AllottedGeometry.GetLocalSize().X - SSplitterHandleWith) * Size.PanelDrawerCoefficient / (Size.MainContentCoefficient + Size.PanelDrawerCoefficient)
62   Если (OpenCloseAnimation.IsPlaying())
64     Вызывает UpdateAnimatedSlideWidth()
```

<a id="sym-1555353"></a>

## UE::Slate::Private::SPanelDrawerArea::OpenPanel

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 69 · function

```
void UE::Slate::Private::SPanelDrawerArea::OpenPanel(bool bWithAnimation,const TSharedRef<UE::Slate::Private::FPanelDrawerData> & InData)
```

AST · строки 69–105

```
71 Вызывает SetPanelDrawerData(InData)
73 Если (bWithAnimation)
75   Объявляет — constexpr bool bIsOpening = true;
76   Вызывает PlayAnimation(bIsOpening)
78 Иначе
80   Вызывает SetupOpenedLayout()
83 Если (!bIsOpen)
85   Записывает в bIsOpen значение true
86   Вызывает RequestSaveLayout()
87   Вызывает OnExternalStateChange.ExecuteIfBound()
89   Если (!CVarNoAnimationOnTabForegroundedEvent.GetValueOnGameThread())
91     Если (PanelDrawerData && PanelDrawerData->HostedTab)
93       Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
94       Объявляет — TSharedPtr<FTabManager> LocalTabManager = PanelDrawerData->HostedTab->GetTabManagerPtr();
96       Если (GlobalTabManager != LocalTabManager)
98         Вызывает LocalTabManager->GetPrivateApi().OnTabForegrounded(PanelDrawerData->HostedTab, {})
101       Вызывает GlobalTabManager->GetPrivateApi().OnTabForegrounded(PanelDrawerData->HostedTab, {})
```

<a id="sym-1555354"></a>

## UE::Slate::Private::SPanelDrawerArea::ClosePanel

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 107 · function

```
void UE::Slate::Private::SPanelDrawerArea::ClosePanel(bool bWithAnimation,bool bIsTabBeingTransfered)
```

AST · строки 107–159

```
109 Если (!bIsOpen)
111   Завершает вызов без значения
114 Объявляет — TSharedPtr<SDockTab> OldTabDisplayed;
115 Если (PanelDrawerData)
117   Записывает в OldTabDisplayed значение PanelDrawerData->HostedTab
120 Если (bIsTabBeingTransfered && PanelDrawerData)
122   Объявляет — TSharedRef<UE::Slate::Private::FPanelDrawerData> NewPanelDrawerData = MakeShared<UE::Slate::Private::FPanelDrawerData>(*PanelDrawerData.Get());
123   Вызывает NewPanelDrawerData->HostedTab.Reset()
124   Вызывает SetPanelDrawerData(MoveTemp(NewPanelDrawerData))
127 Если (bWithAnimation)
129   Объявляет — constexpr bool bIsOpening = false;
130   Вызывает PlayAnimation(bIsOpening)
132 Иначе
134   Вызывает SetupClosedLayout()
137 Если (bIsOpen)
139   Вызывает RequestSaveLayout()
140   Записывает в bIsOpen значение false
141   Вызывает OnExternalStateChange.ExecuteIfBound()
143   Если (CVarNoAnimationOnTabForegroundedEvent.GetValueOnGameThread() || bIsTabBeingTransfered)
145     Если (OldTabDisplayed)
147       Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
148       Объявляет — TSharedPtr<FTabManager> LocalTabManager = OldTabDisplayed->GetTabManagerPtr();
150       Если (GlobalTabManager != LocalTabManager)
152         Вызывает LocalTabManager->GetPrivateApi().OnTabForegrounded({}, OldTabDisplayed)
155       Вызывает GlobalTabManager->GetPrivateApi().OnTabForegrounded({}, OldTabDisplayed)
```

<a id="sym-1555355"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupAnimationLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 161 · function

```
void UE::Slate::Private::SPanelDrawerArea::SetupAnimationLayout()
```

AST · строки 161–217

```
163 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) + SSplitter::Slot() .Value(bIsOpen ? 1.f : PanelDrawerData->Size.MainContentCoefficient) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) [ // Add Clipping for content that isn't responsive to dynamic sizes
				SNew(SBox)
				.HAlign(HAlign_Fill)
				.VAlign(VAlign_Fill)
				.Clipping(EWidgetClipping::ClipToBounds)
				[
					AreaContent.ToSharedRef()
				]
			]
			// Fake the splitter handle during the slide, only shown when that part of the splitter should be visible but can't be yet. +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .VAlign(VAlign_Fill) .HAlign(HAlign_Right) .WidthOverride(this, &SPanelDrawerArea::GetAnimatedWidthOverrideForSpacer) .Visibility(this, &SPanelDrawerArea::GetAnimatedSpacerVisibility) ] ] + SSplitter::Slot() .Value(bIsOpen ? 0.0f : PanelDrawerData->Size.PanelDrawerCoefficient) .SizeRule(SSplitter::ESizeRule::SizeToContent) [ SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Fill) .WidthOverride(this, &SPanelDrawerArea::GetAnimatedWidthOverrideForPanelDrawer) .Visibility(this, &SPanelDrawerArea::GetAnimatedDrawerPanelVisibility) .Padding(FMargin(0.0, 0.0, 0.0, 2.0)) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SConstraintCanvas) + SConstraintCanvas::Slot() .Anchors(FAnchors(0.f, 0.f, 0.f, 1.f)) .Offset(FMargin(0.f, 0.f, DesiredOpenWidth, 0.f)) .Alignment(FVector2D(0.f, 0.f)) [ PanelDrawerContent.ToSharedRef() ] ] ] ]
```

<a id="sym-1555356"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupClosedLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 219 · function

```
void UE::Slate::Private::SPanelDrawerArea::SetupClosedLayout()
```

AST · строки 219–243

```
221 Операция — ChildSlot [ AreaContent.ToSharedRef() ]
226 Если (!CVarNoAnimationOnTabForegroundedEvent.GetValueOnGameThread())
228   Если (PanelDrawerData && PanelDrawerData->HostedTab)
230     Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
231     Объявляет — TSharedPtr<FTabManager> LocalTabManager = PanelDrawerData->HostedTab->GetTabManagerPtr();
233     Если (GlobalTabManager != LocalTabManager)
235       Вызывает LocalTabManager->GetPrivateApi().OnTabForegrounded({}, PanelDrawerData->HostedTab)
238     Вызывает GlobalTabManager->GetPrivateApi().OnTabForegrounded({}, PanelDrawerData->HostedTab)
242 Вызывает SetPanelDrawerData({})
```

<a id="sym-1555357"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupOpenedLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 245 · function

```
void UE::Slate::Private::SPanelDrawerArea::SetupOpenedLayout()
```

AST · строки 245–296

```
247 Операция — ChildSlot [ SNew(SSplitter) .Orientation(Orient_Horizontal) .UpdateAttributes(ESlateAttributeInitialization::AfterConstruct) + SSplitter::Slot() .OnSlotResized(this, &SPanelDrawerArea::OnMainContentSlotResized) .Value(this, &SPanelDrawerArea::GetMainContentCoefficient) [ // Add Clipping for content that isn't responsive to dynamic sizes
			SNew(SBox)
			.HAlign(HAlign_Fill)
			.VAlign(VAlign_Fill)
			.Clipping(EWidgetClipping::ClipToBounds)
			[
				AreaContent.ToSharedRef()
			]
		]
		+ SSplitter::Slot()
		.OnSlotResized(this, &SPanelDrawerArea::OnPanelDrawerSlotResized)
		.Value(this, &SPanelDrawerArea::GetPanelDrawerCoefficient)
		[
			// Add Clipping for content that isn't responsive to dynamic sizes SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(FMargin(0.0, 0.0, 0.0, 2.0)) .Clipping(EWidgetClipping::ClipToBounds) [ PanelDrawerContent.ToSharedRef() ] ] ]
281 Если (CVarNoAnimationOnTabForegroundedEvent.GetValueOnGameThread())
283   Если (PanelDrawerData && PanelDrawerData->HostedTab)
285     Объявляет — TSharedRef<FGlobalTabmanager> GlobalTabManager = FGlobalTabmanager::Get();
286     Объявляет — TSharedPtr<FTabManager> LocalTabManager = PanelDrawerData->HostedTab->GetTabManagerPtr();
288     Если (GlobalTabManager != LocalTabManager)
290       Вызывает LocalTabManager->GetPrivateApi().OnTabForegrounded(PanelDrawerData->HostedTab, {})
293     Вызывает GlobalTabManager->GetPrivateApi().OnTabForegrounded(PanelDrawerData->HostedTab, {})
```

<a id="sym-1555358"></a>

## UE::Slate::Private::SPanelDrawerArea::OnMainContentSlotResized

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 298 · function

```
void UE::Slate::Private::SPanelDrawerArea::OnMainContentSlotResized(float InMainContentCoefficient)
```

AST · строки 298–302

```
300 Записывает в PanelDrawerData->Size.MainContentCoefficient значение InMainContentCoefficient
301 Вызывает RequestSaveLayout()
```

<a id="sym-1555359"></a>

## UE::Slate::Private::SPanelDrawerArea::OnPanelDrawerSlotResized

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 304 · function

```
void UE::Slate::Private::SPanelDrawerArea::OnPanelDrawerSlotResized(float InPanelDrawerCoefficient)
```

AST · строки 304–308

```
306 Записывает в PanelDrawerData->Size.PanelDrawerCoefficient значение InPanelDrawerCoefficient
307 Вызывает RequestSaveLayout()
```

<a id="sym-1555360"></a>

## UE::Slate::Private::SPanelDrawerArea::GetMainContentCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 310 · function

```
float UE::Slate::Private::SPanelDrawerArea::GetMainContentCoefficient() const
```

AST · строки 310–313

```
312 Возвращает PanelDrawerData ? PanelDrawerData->Size.MainContentCoefficient : 1.f
```

<a id="sym-1555361"></a>

## UE::Slate::Private::SPanelDrawerArea::GetPanelDrawerCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 315 · function

```
float UE::Slate::Private::SPanelDrawerArea::GetPanelDrawerCoefficient() const
```

AST · строки 315–318

```
317 Возвращает PanelDrawerData ? PanelDrawerData->Size.PanelDrawerCoefficient : 0.f
```

<a id="sym-1555362"></a>

## UE::Slate::Private::SPanelDrawerArea::PlayAnimation

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 320 · function

```
void UE::Slate::Private::SPanelDrawerArea::PlayAnimation(bool bIsOpening)
```

AST · строки 320–345

```
322 Если (OpenCloseAnimation.IsPlaying())
324   Вызывает OpenCloseAnimation.PlayRelative(AsShared(), bIsOpening)
326 Иначе
328   Объявляет — constexpr bool bIsLooped = false;
329   Объявляет — constexpr float StartTime = 0.f;
330   Объявляет — constexpr bool bRequireActiveTimer = false;
331   Если (bIsOpening)
333     Вызывает OpenCloseAnimation.Play(AsShared(), bIsLooped, StartTime, bRequireActiveTimer)
335   Иначе
337     Вызывает OpenCloseAnimation.PlayReverse(AsShared(), bIsLooped, StartTime, bRequireActiveTimer)
340   Вызывает UpdateAnimatedSlideWidth()
341   Вызывает SetupAnimationLayout()
342   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
343   Записывает в OpenCloseTimer значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SPanelDrawerArea::UpdateAnimation))
```

<a id="sym-1555363"></a>

## UE::Slate::Private::SPanelDrawerArea::UpdateAnimation

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 347 · function

```
EActiveTimerReturnType UE::Slate::Private::SPanelDrawerArea::UpdateAnimation(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 347–367

```
349 Если (!OpenCloseAnimation.IsPlaying())
351   Если (bIsOpen)
353     Вызывает SetupOpenedLayout()
355   Иначе
357     Вызывает SetupClosedLayout()
360   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
361   Вызывает OpenCloseTimer.Reset()
363   Возвращает EActiveTimerReturnType::Stop
366 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1555364"></a>

## UE::Slate::Private::SPanelDrawerArea::UpdateAnimatedSlideWidth

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 369 · function

```
void UE::Slate::Private::SPanelDrawerArea::UpdateAnimatedSlideWidth()
```

AST · строки 369–372

```
371 Записывает в AnimatedSlideWidth значение FMath::Lerp(0.f, DesiredOpenWidth + SSplitterHandleWith, OpenCloseAnimation.GetLerp())
```

<a id="sym-1555365"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForSpacer

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 374 · function

```
FOptionalSize UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForSpacer() const
```

Возвращает результат FMath::Min с аргументами 5.f, AnimatedSlideWidth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–377

```
376 Возвращает FMath::Min(5.f, AnimatedSlideWidth)
```

<a id="sym-1555366"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 379 · function

```
FOptionalSize UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForPanelDrawer() const
```

Возвращает результат FMath::Max с аргументами 0.f, AnimatedSlideWidth - 5.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает FMath::Max(0.f, AnimatedSlideWidth - 5.f)
```

<a id="sym-1555367"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedSpacerVisibility

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 384 · function

```
EVisibility UE::Slate::Private::SPanelDrawerArea::GetAnimatedSpacerVisibility() const
```

AST · строки 384–387

```
386 Возвращает AnimatedSlideWidth >= 5.f ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1555368"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedDrawerPanelVisibility

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 389 · function

```
EVisibility UE::Slate::Private::SPanelDrawerArea::GetAnimatedDrawerPanelVisibility() const
```

AST · строки 389–392

```
391 Возвращает AnimatedSlideWidth < 5.f ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1555369"></a>

## UE::Slate::Private::SPanelDrawerArea::IsOpen

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 394 · function

```
bool UE::Slate::Private::SPanelDrawerArea::IsOpen() const
```

AST · строки 394–397

```
396 Возвращает bIsOpen
```

<a id="sym-1555370"></a>

## UE::Slate::Private::SPanelDrawerArea::IsHostingTab

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 399 · function

```
bool UE::Slate::Private::SPanelDrawerArea::IsHostingTab(TSharedPtr<SDockTab> InDockTab) const
```

AST · строки 399–407

```
401 Если (PanelDrawerData)
403   Возвращает InDockTab == PanelDrawerData->HostedTab
406 Возвращает false
```

<a id="sym-1555371"></a>

## UE::Slate::Private::SPanelDrawerArea::GetOnExternalStateChanged

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 409 · function

```
FSimpleDelegate & UE::Slate::Private::SPanelDrawerArea::GetOnExternalStateChanged()
```

Границы Ctags · строки 409–412

```
411 Возвращает OnExternalStateChange
```

<a id="sym-1555372"></a>

## UE::Slate::Private::SPanelDrawerArea::GetHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 414 · function

```
TSharedPtr<SDockTab> UE::Slate::Private::SPanelDrawerArea::GetHostedTab() const
```

AST · строки 414–422

```
416 Если (PanelDrawerData)
418   Возвращает PanelDrawerData->HostedTab
421 Возвращает {}
```

<a id="sym-1555373"></a>

## UE::Slate::Private::SPanelDrawerArea::GetHostedPanelDrawerData

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 424 · function

```
TSharedPtr<UE::Slate::Private::FPanelDrawerData> UE::Slate::Private::SPanelDrawerArea::GetHostedPanelDrawerData() const
```

AST · строки 424–432

```
426 Если (bIsOpen)
428   Возвращает PanelDrawerData
431 Возвращает {}
```

<a id="sym-1555374"></a>

## UE::Slate::Private::SPanelDrawerArea::RequestSaveLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 434 · function

```
void UE::Slate::Private::SPanelDrawerArea::RequestSaveLayout()
```

AST · строки 434–443

```
436 Если (PanelDrawerData && PanelDrawerData->HostedTab)
438   Если (TSharedPtr<FTabManager> TabManager = PanelDrawerData->HostedTab->GetTabManagerPtr())
440     Вызывает TabManager->RequestSavePersistentLayout()
```

<a id="sym-1555375"></a>

## UE::Slate::Private::SPanelDrawerArea::MakePanelDrawerContent

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 445 · function

```
TSharedRef<SWidget> UE::Slate::Private::SPanelDrawerArea::MakePanelDrawerContent() const
```

AST · строки 445–465

```
447 Если (PanelDrawerData && PanelDrawerData->HostedTab)
449   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() .MinHeight(27.f) [ SNew(UE::Slate::Private::STabPanelDrawer, PanelDrawerData->HostedTab.ToSharedRef()) ] + SVerticalBox::Slot() .FillHeight(1.f) [ PanelDrawerData->HostedTab->GetContent() ]
464 Возвращает SNullWidget::NullWidget
```

<a id="sym-1555376"></a>

## UE::Slate::Private::SPanelDrawerArea::SetPanelDrawerData

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 467 · function

```
void UE::Slate::Private::SPanelDrawerArea::SetPanelDrawerData(TSharedPtr<UE::Slate::Private::FPanelDrawerData> && InNewData)
```

AST · строки 467–471

```
469 Записывает в PanelDrawerData значение MoveTemp(InNewData)
470 Записывает в PanelDrawerContent значение MakePanelDrawerContent()
```

<a id="sym-1555377"></a>

## UE::Slate::Private::SPanelDrawerArea::OnFocusChanging

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.cpp, строка 473 · function

```
void UE::Slate::Private::SPanelDrawerArea::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 473–489

```
475 Если (PanelDrawerContent && PanelDrawerData && PanelDrawerData->HostedTab)
477   Если (IsOpen())
479     Объявляет — const bool bIsDrawerPanelContentFocused = NewWidgetPath.ContainsWidget(PanelDrawerContent.Get());
481     Если (bIsDrawerPanelContentFocused)
484       Вызывает FGlobalTabmanager::Get()->SetActiveTab(PanelDrawerData->HostedTab)
485       Вызывает PanelDrawerData->HostedTab->ActivateInParent(ETabActivationCause::SetDirectly)
```

<a id="sym-1555378"></a>

## UE::Slate::Private::SPanelDrawerArea::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 32 · function

```
UE::Slate::Private::SPanelDrawerArea::SLATE_BEGIN_ARGS(SPanelDrawerArea)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1555379"></a>

## UE::Slate::Private::SPanelDrawerArea::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 33 · prototype

```
UE::Slate::Private::SPanelDrawerArea::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1555380"></a>

## UE::Slate::Private::SPanelDrawerArea::~SPanelDrawerArea

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 37 · prototype

```
UE::Slate::Private::SPanelDrawerArea::~SPanelDrawerArea()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555351)

<a id="sym-1555381"></a>

## UE::Slate::Private::SPanelDrawerArea::Tick

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 39 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555352)

<a id="sym-1555382"></a>

## UE::Slate::Private::SPanelDrawerArea::OpenPanel

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 41 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::OpenPanel(bool bWithAnimation,const TSharedRef<UE::Slate::Private::FPanelDrawerData> & InData)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555353)

<a id="sym-1555383"></a>

## UE::Slate::Private::SPanelDrawerArea::ClosePanel

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 42 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::ClosePanel(bool bWithAnimation,bool bIsTabBeingTransfered=false)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555354)

<a id="sym-1555384"></a>

## UE::Slate::Private::SPanelDrawerArea::IsOpen

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 44 · prototype

```
bool UE::Slate::Private::SPanelDrawerArea::IsOpen() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555369)

<a id="sym-1555385"></a>

## UE::Slate::Private::SPanelDrawerArea::IsHostingTab

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 45 · prototype

```
bool UE::Slate::Private::SPanelDrawerArea::IsHostingTab(TSharedPtr<SDockTab> InDockTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555370)

<a id="sym-1555386"></a>

## UE::Slate::Private::SPanelDrawerArea::GetHostedTab

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 46 · prototype

```
TSharedPtr<SDockTab> UE::Slate::Private::SPanelDrawerArea::GetHostedTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555372)

<a id="sym-1555387"></a>

## UE::Slate::Private::SPanelDrawerArea::GetOnExternalStateChanged

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 47 · prototype

```
FSimpleDelegate & UE::Slate::Private::SPanelDrawerArea::GetOnExternalStateChanged()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555371)

<a id="sym-1555388"></a>

## UE::Slate::Private::SPanelDrawerArea::GetHostedPanelDrawerData

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 48 · prototype

```
TSharedPtr<UE::Slate::Private::FPanelDrawerData> UE::Slate::Private::SPanelDrawerArea::GetHostedPanelDrawerData() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555373)

<a id="sym-1555389"></a>

## UE::Slate::Private::SPanelDrawerArea::RequestSaveLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 51 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::RequestSaveLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555374)

<a id="sym-1555390"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupAnimationLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 53 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::SetupAnimationLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555355)

<a id="sym-1555391"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupOpenedLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 55 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::SetupOpenedLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555357)

<a id="sym-1555392"></a>

## UE::Slate::Private::SPanelDrawerArea::SetupClosedLayout

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 56 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::SetupClosedLayout()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555356)

<a id="sym-1555393"></a>

## UE::Slate::Private::SPanelDrawerArea::OnMainContentSlotResized

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 58 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::OnMainContentSlotResized(float InContentSlotSize)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555358)

<a id="sym-1555394"></a>

## UE::Slate::Private::SPanelDrawerArea::OnPanelDrawerSlotResized

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 59 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::OnPanelDrawerSlotResized(float InOpenPanelDrawerSize)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555359)

<a id="sym-1555395"></a>

## UE::Slate::Private::SPanelDrawerArea::GetMainContentCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 61 · prototype

```
float UE::Slate::Private::SPanelDrawerArea::GetMainContentCoefficient() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555360)

<a id="sym-1555396"></a>

## UE::Slate::Private::SPanelDrawerArea::GetPanelDrawerCoefficient

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 62 · prototype

```
float UE::Slate::Private::SPanelDrawerArea::GetPanelDrawerCoefficient() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555361)

<a id="sym-1555397"></a>

## UE::Slate::Private::SPanelDrawerArea::PlayAnimation

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 64 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::PlayAnimation(bool bIsOpening)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555362)

<a id="sym-1555398"></a>

## UE::Slate::Private::SPanelDrawerArea::UpdateAnimation

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 65 · prototype

```
EActiveTimerReturnType UE::Slate::Private::SPanelDrawerArea::UpdateAnimation(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555363)

<a id="sym-1555399"></a>

## UE::Slate::Private::SPanelDrawerArea::UpdateAnimatedSlideWidth

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 66 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::UpdateAnimatedSlideWidth()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555364)

<a id="sym-1555400"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForSpacer

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 68 · prototype

```
FOptionalSize UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForSpacer() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555365)

<a id="sym-1555401"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 69 · prototype

```
FOptionalSize UE::Slate::Private::SPanelDrawerArea::GetAnimatedWidthOverrideForPanelDrawer() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555366)

<a id="sym-1555402"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedSpacerVisibility

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 70 · prototype

```
EVisibility UE::Slate::Private::SPanelDrawerArea::GetAnimatedSpacerVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555367)

<a id="sym-1555403"></a>

## UE::Slate::Private::SPanelDrawerArea::GetAnimatedDrawerPanelVisibility

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 71 · prototype

```
EVisibility UE::Slate::Private::SPanelDrawerArea::GetAnimatedDrawerPanelVisibility() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555368)

<a id="sym-1555404"></a>

## UE::Slate::Private::SPanelDrawerArea::SetPanelDrawerData

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 73 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::SetPanelDrawerData(TSharedPtr<UE::Slate::Private::FPanelDrawerData> && InNewData)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555376)

<a id="sym-1555405"></a>

## UE::Slate::Private::SPanelDrawerArea::MakePanelDrawerContent

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 74 · prototype

```
TSharedRef<SWidget> UE::Slate::Private::SPanelDrawerArea::MakePanelDrawerContent() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555375)

<a id="sym-1555406"></a>

## UE::Slate::Private::SPanelDrawerArea::OnFocusChanging

Source/Runtime/Slate/Private/Framework/Docking/SPanelDrawerArea.h, строка 75 · prototype

```
void UE::Slate::Private::SPanelDrawerArea::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555377)

<a id="sym-1555407"></a>

## STabDrawer::PrivateRegisterAttributes

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 11 · function

```
void STabDrawer::PrivateRegisterAttributes(FSlateAttributeInitializer & AttributeInitializer)
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1555408"></a>

## STabDrawer::~STabDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 15 · function

```
STabDrawer::~STabDrawer()
```

AST · строки 15–19

```
17 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
18 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
```

<a id="sym-1555409"></a>

## STabDrawer::SetCurrentSize

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 21 · function

```
void STabDrawer::SetCurrentSize(float InSize)
```

AST · строки 21–24

```
23 Записывает в CurrentSize значение FMath::Clamp(InSize, MinDrawerSize, TargetDrawerSize)
```

<a id="sym-1555410"></a>

## STabDrawer::Construct

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 26 · function

```
void STabDrawer::Construct(const FArguments & InArgs,TSharedRef<SDockTab> InTab,TWeakPtr<SWidget> InTabButton,ETabDrawerOpenDirection InOpenDirection)
```

AST · строки 26–82

```
28 Записывает в OpenDirection значение InOpenDirection
30 Записывает в ForTab значение InTab
31 Записывает в TabButton значение InTabButton
32 Записывает в OpenCloseAnimation значение FCurveSequence(0.0f, 0.15f, ECurveEaseFunction::QuadOut)
34 Записывает в CurrentSize значение 0
36 Записывает в ShadowOffset значение InArgs._ShadowOffset
37 Записывает в ExpanderSize значение 5.0f
39 Записывает в SplitterStyle значение &FAppStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter")
41 Записывает в MinDrawerSize значение InArgs._MinDrawerSize
43 Записывает в MaxDrawerSize значение InArgs._MaxDrawerSize
45 Записывает в TargetDrawerSize значение FMath::Clamp(InArgs._TargetDrawerSize, MinDrawerSize, MaxDrawerSize)
47 Записывает в OnTargetDrawerSizeChanged значение InArgs._OnTargetDrawerSizeChanged
48 Записывает в OnDrawerFocusLost значение InArgs._OnDrawerFocusLost
49 Записывает в OnDrawerClosed значение InArgs._OnDrawerClosed
51 Записывает в BackgroundBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.DrawerBackground")
52 Записывает в ShadowBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.DrawerShadow")
53 Записывает в BorderBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.Border")
54 Если (OpenDirection == ETabDrawerOpenDirection::Left)
56   Записывает в BorderSquareEdgeBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.Border_SquareLeft")
58 Иначе
58   Если (OpenDirection == ETabDrawerOpenDirection::Right)
60     Записывает в BorderSquareEdgeBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.Border_SquareRight")
62   Иначе
64     Записывает в BorderSquareEdgeBrush значение BorderBrush
67 Вызывает FSlateApplication::Get().OnFocusChanging().AddSP(this, &STabDrawer::OnGlobalFocusChanging)
68 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &STabDrawer::OnActiveTabChanged))
70 Записывает в bIsResizeHandleHovered значение false
71 Записывает в bIsResizing значение false
73 Операция — ChildSlot [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) .Content() [ InArgs._Content.Widget ] ]
```

<a id="sym-1555411"></a>

## STabDrawer::Open

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 84 · function

```
void STabDrawer::Open(bool bAnimateOpen)
```

AST · строки 84–100

```
86 Если (!bAnimateOpen)
88   Вызывает SetCurrentSize(TargetDrawerSize)
89   Вызывает OpenCloseAnimation.JumpToEnd()
90   Завершает вызов без значения
93 Вызывает OpenCloseAnimation.Play(AsShared(), false, OpenCloseAnimation.IsPlaying() ? OpenCloseAnimation.GetSequenceTime() : 0.0f, false)
95 Если (!OpenCloseTimer.IsValid())
97   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
98   Записывает в OpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &STabDrawer::UpdateAnimation))
```

<a id="sym-1555412"></a>

## STabDrawer::Close

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 102 · function

```
void STabDrawer::Close()
```

AST · строки 102–122

```
104 Если (OpenCloseAnimation.IsForward())
106   Вызывает OpenCloseAnimation.Reverse()
109 Если (!OpenCloseTimer.IsValid())
111   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
112   Записывает в OpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &STabDrawer::UpdateAnimation))
118 Если (FGlobalTabmanager::Get()->GetActiveTab() == ForTab)
120   Вызывает FGlobalTabmanager::Get()->SetActiveTab(nullptr)
```

<a id="sym-1555413"></a>

## STabDrawer::IsOpen

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 124 · function

```
bool STabDrawer::IsOpen() const
```

AST · строки 124–127

```
126 Возвращает !OpenCloseAnimation.IsAtStart()
```

<a id="sym-1555414"></a>

## STabDrawer::IsClosing

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 129 · function

```
bool STabDrawer::IsClosing() const
```

AST · строки 129–132

```
131 Возвращает OpenCloseAnimation.IsPlaying() && OpenCloseAnimation.IsInReverse()
```

<a id="sym-1555415"></a>

## STabDrawer::GetTab

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 134 · function

```
const TSharedRef<SDockTab> STabDrawer::GetTab() const
```

Возвращает результат ForTab.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает ForTab.ToSharedRef()
```

<a id="sym-1555416"></a>

## STabDrawer::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 139 · function

```
bool STabDrawer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 139–142

```
141 Возвращает true
```

<a id="sym-1555417"></a>

## STabDrawer::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 144 · function

```
FVector2D STabDrawer::ComputeDesiredSize(float) const
```

AST · строки 144–154

```
146 Если (OpenDirection == ETabDrawerOpenDirection::Bottom)
148   Возвращает FVector2D(1.0f, TargetDrawerSize + ShadowOffset.Y)
150 Иначе
152   Возвращает FVector2D(TargetDrawerSize + ShadowOffset.X, 1.0f)
```

<a id="sym-1555418"></a>

## STabDrawer::OnArrangeChildren

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 156 · function

```
void STabDrawer::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 156–193

```
158 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
159 Если (ArrangedChildren.Accepts(ChildVisibility))
161   Если (OpenDirection == ETabDrawerOpenDirection::Left)
163     Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(0.0f, ShadowOffset.Y), FVector2D(TargetDrawerSize, AllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2)) ) )
171   Иначе
171     Если (OpenDirection == ETabDrawerOpenDirection::Right)
173       Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), FVector2D(ShadowOffset), FVector2D(TargetDrawerSize, AllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2)) ) )
181     Иначе
183       Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), ShadowOffset, FVector2D(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetDrawerSize) ) )
```

<a id="sym-1555419"></a>

## STabDrawer::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 195 · function

```
FReply STabDrawer::OnMouseButtonDown(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 195–216

```
197 Объявляет — FReply Reply = FReply::Unhandled();
198 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
200   Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
201   Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
203   Если (ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
205     Записывает в bIsResizing значение true
206     Записывает в InitialResizeGeometry значение ResizeHandleGeometry
207     Записывает в InitialSizeAtResize значение CurrentSize
208     Записывает в ResizeThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
210     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
214 Возвращает Reply
```

<a id="sym-1555420"></a>

## STabDrawer::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 218 · function

```
FReply STabDrawer::OnMouseButtonUp(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 218–229

```
220 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsResizing == true)
222   Записывает в bIsResizing значение false
223   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
225   Вызывает OnTargetDrawerSizeChanged.ExecuteIfBound(SharedThis(this), TargetDrawerSize)
226   Возвращает FReply::Handled().ReleaseMouseCapture()
228 Возвращает FReply::Unhandled()
```

<a id="sym-1555421"></a>

## STabDrawer::OnMouseMove

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 231 · function

```
FReply STabDrawer::OnMouseMove(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 231–267

```
233 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
235 Записывает в bIsResizeHandleHovered значение ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
237 Если (bIsResizing && this->HasMouseCapture() && !MouseEvent.GetCursorDelta().IsZero())
239   Объявляет — const FVector2D MousePos = MouseEvent.GetScreenSpacePosition();
240   Объявляет — float DeltaSize = 0.0f;
242   Если (OpenDirection == ETabDrawerOpenDirection::Left)
244     Записывает в DeltaSize значение InitialResizeGeometry.AbsoluteToLocal(MousePos).X
246   Иначе
246     Если (OpenDirection == ETabDrawerOpenDirection::Right)
248       Записывает в DeltaSize значение -InitialResizeGeometry.AbsoluteToLocal(MousePos).X
250     Иначе
252       Записывает в DeltaSize значение -InitialResizeGeometry.AbsoluteToLocal(MousePos).Y
257   Записывает в TargetDrawerSize значение FMath::Clamp(InitialSizeAtResize + DeltaSize, MinDrawerSize, MaxDrawerSize)
258   Вызывает SetCurrentSize(InitialSizeAtResize + DeltaSize)
261   Возвращает FReply::Handled()
263 Иначе
265   Возвращает FReply::Unhandled()
```

<a id="sym-1555422"></a>

## STabDrawer::OnMouseLeave

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 269 · function

```
void STabDrawer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 269–274

```
271 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
273 Записывает в bIsResizeHandleHovered значение false
```

<a id="sym-1555423"></a>

## STabDrawer::OnCursorQuery

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 276 · function

```
FCursorReply STabDrawer::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 276–279

```
278 Возвращает bIsResizing || bIsResizeHandleHovered ? FCursorReply::Cursor(OpenDirection == ETabDrawerOpenDirection::Bottom ? EMouseCursor::ResizeUpDown : EMouseCursor::ResizeLeftRight) : FCursorReply::Unhandled()
```

<a id="sym-1555424"></a>

## STabDrawer::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 281 · function

```
int32 STabDrawer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 281–446

```
283 Объявляет — static FSlateColor ShadowColor = FAppStyle::Get().GetSlateColor("Colors.Foldout");
285 Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
286 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
288 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
289 Объявляет — FVector2D ContentsLocalOrigin;
290 Объявляет — FVector2D ContentsLocalSize;
291 Если (OpenDirection == ETabDrawerOpenDirection::Left)
293   Записывает в ContentsLocalOrigin значение FVector2D(0.0f, ShadowOffset.Y)
294   Записывает в ContentsLocalSize значение FVector2D(TargetDrawerSize, LocalSize.Y - (ShadowOffset.Y * 2))
296 Иначе
296   Если (OpenDirection == ETabDrawerOpenDirection::Right)
298     Записывает в ContentsLocalOrigin значение ShadowOffset
299     Записывает в ContentsLocalSize значение FVector2D(TargetDrawerSize, LocalSize.Y - (ShadowOffset.Y * 2))
301   Иначе
303     Записывает в ContentsLocalOrigin значение ShadowOffset
304     Записывает в ContentsLocalSize значение FVector2D(LocalSize.X - (ShadowOffset.X * 2), TargetDrawerSize)
307 Объявляет — const FPaintGeometry OffsetPaintGeom = RenderTransformedChildGeometry.ToPaintGeometry(ContentsLocalSize, FSlateLayoutTransform(ContentsLocalOrigin));
310 Если (bIsResizing || bIsResizeHandleHovered)
312   Объявляет — const FSlateBrush* SplitterBrush = &SplitterStyle->HandleHighlightBrush;
313   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, ResizeHandleGeometry.ToPaintGeometry(), SplitterBrush, ESlateDrawEffect::None, SplitterBrush->GetTint(InWidgetStyle))
323 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, RenderTransformedChildGeometry.ToPaintGeometry(), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
333 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, OffsetPaintGeom, BackgroundBrush, ESlateDrawEffect::None, BackgroundBrush->GetTint(InWidgetStyle))
341 Объявляет — int32 OutLayerId = SCompoundWidget::OnPaint(Args, RenderTransformedChildGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
343 Объявляет — TSharedPtr<SWidget> TabButtonSP = TabButton.Pin();
346 Если (OpenDirection == ETabDrawerOpenDirection::Bottom || TabButtonSP == nullptr)
350   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, OffsetPaintGeom, BorderBrush, ESlateDrawEffect::None, BorderBrush->GetTint(InWidgetStyle))
358 Иначе
383   Объявляет — const FGeometry TabButtonGeometry = TabButtonSP->GetPaintSpaceGeometry();
386   Объявляет — const float BorderWidth = BorderBrush->OutlineSettings.Width;
387   Объявляет — const float TabTopY = RenderTransformedChildGeometry.AbsoluteToLocal(TabButtonGeometry.GetAbsolutePositionAtCoordinates(FVector2D::ZeroVector)).Y + 0.5f * BorderWidth;
388   Объявляет — const float TabBottomY = RenderTransformedChildGeometry.AbsoluteToLocal(TabButtonGeometry.GetAbsolutePositionAtCoordinates(FVector2D::UnitVector)).Y - 0.5f * BorderWidth;
391   Объявляет — const FVector2D NotchOffsetSize(TabButtonGeometry.GetLocalSize().X, 0.0f);
392   Объявляет — const FVector2D NotchOffsetTranslate = OpenDirection == ETabDrawerOpenDirection::Left ? -NotchOffsetSize : FVector2D::ZeroVector;
393   Объявляет — const FPaintGeometry NotchOffsetPaintGeom = RenderTransformedChildGeometry.ToPaintGeometry(ContentsLocalSize + NotchOffsetSize, FSlateLayoutTransform(ContentsLocalOrigin + NotchOffsetTranslate));
396   Объявляет — const FPaintGeometry ClipAboveTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, TabTopY), FSlateLayoutTransform(FVector2f(0, 0)));
397   Объявляет — const FPaintGeometry ClipAtTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, TabBottomY - TabTopY), FSlateLayoutTransform(FVector2f(0, TabTopY)));
398   Объявляет — const FPaintGeometry ClipBelowTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, LocalSize.Y - TabBottomY), FSlateLayoutTransform(FVector2f(0, TabBottomY)));
403   Объявляет — const int32 UpperCornerIndex = OpenDirection == ETabDrawerOpenDirection::Left ? 0 : 1;
404   Объявляет — const int32 LowerCornerIndex = OpenDirection == ETabDrawerOpenDirection::Left ? 3 : 2;
405   Объявляет — const bool bTabTouchesUpperCorner = TabTopY < ShadowOffset.Y + BorderBrush->OutlineSettings.CornerRadii[UpperCornerIndex];
406   Объявляет — const bool bTabTouchesLowerCorner = TabBottomY > LocalSize.Y - ShadowOffset.Y - BorderBrush->OutlineSettings.CornerRadii[LowerCornerIndex];
407   Объявляет — const FSlateBrush* AboveTabBrush = bTabTouchesUpperCorner ? BorderSquareEdgeBrush : BorderBrush;
408   Объявляет — const FSlateBrush* BelowTabBrush = bTabTouchesLowerCorner ? BorderSquareEdgeBrush : BorderBrush;
411   Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipAboveTabButton))
412   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, OffsetPaintGeom, AboveTabBrush, ESlateDrawEffect::None, AboveTabBrush->GetTint(InWidgetStyle))
419   Вызывает OutDrawElements.PopClip()
422   Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipAtTabButton))
423   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, NotchOffsetPaintGeom, BorderSquareEdgeBrush, ESlateDrawEffect::None, BorderSquareEdgeBrush->GetTint(InWidgetStyle))
430   Вызывает OutDrawElements.PopClip()
433   Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipBelowTabButton))
434   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, OffsetPaintGeom, BelowTabBrush, ESlateDrawEffect::None, BelowTabBrush->GetTint(InWidgetStyle))
441   Вызывает OutDrawElements.PopClip()
444 Возвращает OutLayerId+1
```

<a id="sym-1555425"></a>

## STabDrawer::GetRenderTransformedGeometry

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 448 · function

```
FGeometry STabDrawer::GetRenderTransformedGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 448–462

```
450 Если (OpenDirection == ETabDrawerOpenDirection::Left)
452   Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform(FVector2D(CurrentSize - TargetDrawerSize, 0.0f)))
454 Иначе
454   Если (OpenDirection == ETabDrawerOpenDirection::Right)
456     Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform(FVector2D(TargetDrawerSize - CurrentSize, 0.0f)))
458   Иначе
460     Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform(FVector2D(0.0f, TargetDrawerSize - CurrentSize)))
```

<a id="sym-1555426"></a>

## STabDrawer::GetResizeHandleGeometry

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 464 · function

```
FGeometry STabDrawer::GetResizeHandleGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 464–489

```
466 Объявляет — FGeometry RenderTransformedGeometry = GetRenderTransformedGeometry(AllottedGeometry);
468 Если (OpenDirection == ETabDrawerOpenDirection::Left)
470   Возвращает RenderTransformedGeometry.MakeChild( FVector2D(ExpanderSize, AllottedGeometry.GetLocalSize().Y - ShadowOffset.Y * 2), FSlateLayoutTransform(FVector2D(RenderTransformedGeometry.GetLocalSize().X-ShadowOffset.X, ShadowOffset.Y)) )
475 Иначе
475   Если (OpenDirection == ETabDrawerOpenDirection::Right)
477     Возвращает RenderTransformedGeometry.MakeChild( FVector2D(ExpanderSize, AllottedGeometry.GetLocalSize().Y - ShadowOffset.Y * 2), FSlateLayoutTransform(ShadowOffset - FVector2D(ExpanderSize, 0.0f)) )
482   Иначе
484     Возвращает RenderTransformedGeometry.MakeChild( FVector2D(AllottedGeometry.GetLocalSize().X - ShadowOffset.X * 2, ExpanderSize), FSlateLayoutTransform(ShadowOffset - FVector2D(0.0f, ExpanderSize)) )
```

<a id="sym-1555427"></a>

## STabDrawer::UpdateAnimation

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 491 · function

```
EActiveTimerReturnType STabDrawer::UpdateAnimation(double CurrentTime,float DeltaTime)
```

AST · строки 491–508

```
493 Вызывает SetCurrentSize(FMath::Lerp(0.0f, TargetDrawerSize, OpenCloseAnimation.GetLerp()))
495 Если (!OpenCloseAnimation.IsPlaying())
497   Если (OpenCloseAnimation.IsAtStart())
499     Вызывает OnDrawerClosed.ExecuteIfBound(SharedThis(this))
502   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
503   Вызывает OpenCloseTimer.Reset()
504   Возвращает EActiveTimerReturnType::Stop
507 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1555428"></a>

## IsLegalWidgetFocused

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 510 · function

```
bool IsLegalWidgetFocused(const FWidgetPath & FocusPath,const TArrayView<TSharedRef<SWidget>> LegalFocusWidgets)
```

AST · строки 510–521

```
512 Перебор — for (const TSharedRef<SWidget>& Widget : LegalFocusWidgets)
514   Если (FocusPath.ContainsWidget(&Widget.Get()))
516     Возвращает true
520 Возвращает false
```

<a id="sym-1555429"></a>

## STabDrawer::OnGlobalFocusChanging

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 523 · function

```
void STabDrawer::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 523–591

```
526 Объявляет — static bool bIsRentrant = false;
528 Если (!bIsRentrant)
530   Объявляет — TGuardValue<bool> RentrancyGuard(bIsRentrant, true);
532   Объявляет — TSharedRef<STabDrawer> ThisWidget = SharedThis(this);
533   Объявляет — TArray<TSharedRef<SWidget>, TInlineAllocator<4>> LegalFocusWidgets;
534   Вызывает LegalFocusWidgets.Add(ThisWidget)
535   Вызывает LegalFocusWidgets.Add(ChildSlot.GetWidget())
536   Если (TSharedPtr<SWidget> TabButtonSP = TabButton.Pin())
538     Вызывает LegalFocusWidgets.Add(TabButtonSP.ToSharedRef())
541   Объявляет — bool bShouldLoseFocus = false;
543   Если (!GIsSlowTask && !FSlateApplication::Get().GetActiveModalWindow().IsValid())
545     Если (IsLegalWidgetFocused(NewFocusedWidgetPath, MakeArrayView(LegalFocusWidgets)))
548       Если (!IsClosing())
550         Вызывает FGlobalTabmanager::Get()->SetActiveTab(ForTab)
553     Иначе
553       Если (NewFocusedWidgetPath.IsValid())
556         Объявляет — TSharedRef<SWindow> NewWindow = NewFocusedWidgetPath.GetWindow();
557         Объявляет — TSharedPtr<SWindow> MyWindow = FSlateApplication::Get().FindWidgetWindow(ThisWidget);
561         Если (!NewWindow->IsDescendantOf(MyWindow))
563           Если (TSharedPtr<SWidget> MenuHost = FSlateApplication::Get().GetMenuHostWidget())
565             Объявляет — FWidgetPath MenuHostPath;
568             Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(MenuHost.ToSharedRef(), MenuHostPath)
569             Если (!MenuHostPath.ContainsWidget(&ChildSlot.GetWidget().Get()))
571               Записывает в bShouldLoseFocus значение true
574           Иначе
576             Записывает в bShouldLoseFocus значение true
580       Иначе
582         Записывает в bShouldLoseFocus значение true
586   Если (bShouldLoseFocus)
588     Вызывает OnDrawerFocusLost.ExecuteIfBound(ThisWidget)
```

<a id="sym-1555430"></a>

## STabDrawer::OnActiveTabChanged

Source/Runtime/Slate/Private/Framework/Docking/STabDrawer.cpp, строка 593 · function

```
void STabDrawer::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 593–600

```
596 Если (PreviouslyActive == ForTab && NewlyActivated.IsValid())
598   Вызывает OnDrawerFocusLost.ExecuteIfBound(SharedThis(this))
```

<a id="sym-1555431"></a>

## UE::Slate::Private::STabPanelDrawer::Construct

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 26 · function

```
void UE::Slate::Private::STabPanelDrawer::Construct(const FArguments & InArgs,const TSharedRef<SDockTab> InTab)
```

AST · строки 26–197

```
28 Записывает в DisplayedTab значение InTab
32 Объявляет — static FLinearColor ActiveBorderColor = FAppStyle::Get().GetSlateColor("Docking.Tab.ActiveTabIndicatorColor").GetSpecifiedColor();
33 Объявляет — static FLinearColor ActiveBorderColorTransparent = FLinearColor(ActiveBorderColor.R, ActiveBorderColor.G, ActiveBorderColor.B, 0.0f);
34 Объявляет — static TArray<FLinearColor> GradientStops{ ActiveBorderColorTransparent, ActiveBorderColor, ActiveBorderColorTransparent };
35 Записывает в DarkerTabBrush значение *DisplayedTab->GetImageBrush()
36 Записывает в DarkerTabBrush.TintColor значение DisplayedTab->GetTabWellBrush()->TintColor.GetSpecifiedColor()
38 Объявляет — const FButtonStyle* const CloseButtonStyle = &DisplayedTab->GetCurrentStyle().CloseButtonStyle;
40 Объявляет — const FButtonStyle* const OpenInNewWindowButtonStyle = &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Docking.OpenTabInWindow.Button");
42 Объявляет — FMargin GrayLineMargin(2.f, 2.f, 2.f, 0.f);
44 Операция — ChildSlot [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .Image(DisplayedTab->GetImageBrush()) ] + SOverlay::Slot() .Padding(GrayLineMargin) [ SNew(SImage) .Image(&DarkerTabBrush) ] // Overlay for active tab indication. +SOverlay::Slot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SComplexGradient) .Visibility(DisplayedTab.Get(), &SDockTab::GetActiveTabIndicatorVisibility) .DesiredSizeOverride(FVector2D(1.0f, 1.0f)) .GradientColors(GradientStops) .Orientation(EOrientation::Orient_Vertical) ] // Overlay for flashing a tab for attention +SOverlay::Slot() [ SNew(SBorder) // Don't allow flasher tab overlay to absorb mouse clicks
			.Visibility(EVisibility::HitTestInvisible)
			.Padding(DisplayedTab.Get(), &SDockTab::GetTabPadding)
			.BorderImage(DisplayedTab.Get(), &SDockTab::GetFlashOverlayImageBrush)
			.BorderBackgroundColor(DisplayedTab.Get(), &SDockTab::GetFlashColor)
		]

		+ SOverlay::Slot()
		.Padding(GrayLineMargin)
		.VAlign(VAlign_Center)
		.HAlign(HAlign_Fill)
		[
			SAssignNew(TabLabelOverlay, SOverlay)
			+ SOverlay::Slot()
			.Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &STabPanelDrawer::GetTabLabelOverlayPadding)))
			.VAlign(VAlign_Center)
			.HAlign(HAlign_Center)
			[
				SNew(SBox)
				.MaxDesiredWidth(this, &STabPanelDrawer::GetTabLabelOverlayMaxSize)
				[
					// Label sub HBox
					SNew(SHorizontalBox)
					.ToolTipText(DisplayedTab.Get(), &SDockTab::GetTabLabel)
					// Tab Label
					+ SHorizontalBox::Slot()
					.FillWidth(1.0f)
					.Padding(0.0f, 1.0f)
					.VAlign(VAlign_Center)
					[
						DisplayedTab->LabelWidget.ToSharedRef()
					]

					// Tab Label Suffix
					+ SHorizontalBox::Slot()
					.AutoWidth()
					.Padding(0.0f, 1.0f)
					.VAlign(VAlign_Center)
					[
						DisplayedTab->LabelSuffix.ToSharedRef()
					]
				]
			]

			+ SOverlay::Slot()
			.Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(DisplayedTab.Get(), &SDockTab::GetTabPadding)))
			.VAlign(VAlign_Center)
			.HAlign(HAlign_Fill)
			[
				SNew(SHorizontalBox)
				.Visibility(EVisibility::Visible)
				.ToolTip(InArgs._ToolTip)
				.ToolTipText(DisplayedTab.Get(), &SDockTab::GetTabLabel)

				// Tab Icon
				+ SHorizontalBox::Slot()
				.AutoWidth()
				.VAlign(VAlign_Center)
				.Padding(DisplayedTab->IsTabNameHidden() ? FMargin(0) : FMargin(0, 0, 5, 0))
				[
					SNew(SBorder)
					// Don't allow active tab overlay to absorb mouse clicks .Padding(DisplayedTab.Get(), &SDockTab::GetTabIconBorderPadding) .Visibility(EVisibility::HitTestInvisible) // Overlay for color-coded tab effect .BorderImage(DisplayedTab.Get(), &SDockTab::GetColorOverlayImageBrush) .BorderBackgroundColor(DisplayedTab.Get(), &SDockTab::GetTabColor) [ DisplayedTab->IconWidget.ToSharedRef() ] ] + SHorizontalBox::Slot() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(OpenTabInNewWindowButton, SButton) .ButtonStyle(OpenInNewWindowButtonStyle) .OnClicked(this, &STabPanelDrawer::OnButtonOpenTabInNewWindowClicked) .ContentPadding(FMargin(0.0, 1.5, 0.0, 0.0)) .ToolTipText(LOCTEXT("OpenTabInNewWindowButtonTooltip", "Pop out into a floating window.")) [ SNew(SSpacer) .Size(OpenInNewWindowButtonStyle->Normal.ImageSize) ] ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(ButtonSpacer, SSpacer) .Size(OpenInNewWindowButtonStyle->Normal.ImageSize * 3 / 4) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SAssignNew(DismissButton, SButton) .ButtonStyle(CloseButtonStyle) .OnClicked(this, &STabPanelDrawer::OnButtonDismissTabClicked) .ContentPadding(FMargin(0.0, 1.5, 0.0, 0.0)) .ToolTipText(LOCTEXT("DismissPanelDrawerButtonTooltipText", "Dismiss Tab")) [ SNew(SSpacer) .Size(CloseButtonStyle->Normal.ImageSize) ] ] ] ] ]
```

<a id="sym-1555432"></a>

## UE::Slate::Private::STabPanelDrawer::DismissTab

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 199 · function

```
void UE::Slate::Private::STabPanelDrawer::DismissTab() const
```

AST · строки 199–209

```
201 Если (TSharedPtr<SDockingArea> DockArea = DisplayedTab->ParentDockingAreaPtr.Pin())
203   Вызывает DockArea->ClosePanelDrawer()
205 Иначе
207   Вызывает DisplayedTab->RequestCloseTab()
```

<a id="sym-1555433"></a>

## UE::Slate::Private::STabPanelDrawer::OnButtonDismissTabClicked

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 211 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnButtonDismissTabClicked() const
```

AST · строки 211–215

```
213 Вызывает DismissTab()
214 Возвращает FReply::Handled()
```

<a id="sym-1555434"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 217 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 217–240

```
219 Если (!HasMouseCapture())
221   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
223     Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
225   Иначе
225     Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
227       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
229     Иначе
229       Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
232         Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
233         Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, MakeContextMenu(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
234         Возвращает FReply::Handled()
239 Возвращает FReply::Unhandled()
```

<a id="sym-1555435"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 242 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 242–252

```
244 Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
246   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
248 Иначе
250   Возвращает FReply::Unhandled()
```

<a id="sym-1555436"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 254 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 254–273

```
256 Если (HasMouseCapture())
258   Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
260     Возвращает FReply::Handled().ReleaseMouseCapture()
262   Иначе
262     Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
264       Если (MyGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
266         Вызывает DismissTab()
269       Возвращает FReply::Handled().ReleaseMouseCapture()
272 Возвращает FReply::Unhandled()
```

<a id="sym-1555437"></a>

## UE::Slate::Private::STabPanelDrawer::OnDragDetected

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 275 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 275–314

```
278 Объявляет — const FVector2D TabGrabOffset = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
279 Объявляет — const FVector2D TabPanelDrawerSize = MyGeometry.GetLocalSize();
281 Объявляет — FVector2D TabGrabOffsetFraction = FVector2D( TabPanelDrawerSize.X != 0 ? FMath::Clamp(TabGrabOffset.X / TabPanelDrawerSize.X, 0.0, 1.0) : 0.0, TabPanelDrawerSize.Y != 0 ? FMath::Clamp(TabGrabOffset.Y / TabPanelDrawerSize.Y, 0.0, 1.0) : 0.0 );
286 Объявляет — FVector2D OriginalSize(TabPanelDrawerSize.X, TabPanelDrawerSize.Y + DisplayedTab->GetContent()->GetTickSpaceGeometry().GetLocalSize().Y);
288 Если (TSharedPtr<SDockingArea> PinnedParent = DisplayedTab->ParentDockingAreaPtr.Pin())
291   Объявляет — TSharedPtr<FTabManager> TabManager = DisplayedTab->GetTabManagerPtr();
294   Если (TabManager.IsValid() && TabManager->GetCanDoDragOperation())
296     Вызывает PinnedParent->ClosePanelDrawerForTransfer()
297     Объявляет — TSharedRef<FDockingDragOperation> DragDropOperation = FDockingDragOperation::New( DisplayedTab.ToSharedRef(), TabGrabOffsetFraction, PinnedParent.ToSharedRef(), OriginalSize );
305     Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
307   Иначе
309     Возвращает FReply::Handled()
313 Возвращает FReply::Unhandled()
```

<a id="sym-1555438"></a>

## UE::Slate::Private::STabPanelDrawer::OnTouchStarted

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 316 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 316–324

```
318 Если (!HasMouseCapture())
320   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
323 Возвращает FReply::Unhandled()
```

<a id="sym-1555439"></a>

## UE::Slate::Private::STabPanelDrawer::OnTouchEnded

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 326 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 326–333

```
328 Если (HasMouseCapture())
330   Возвращает FReply::Handled().ReleaseMouseCapture()
332 Возвращает FReply::Unhandled()
```

<a id="sym-1555440"></a>

## UE::Slate::Private::STabPanelDrawer::MakeContextMenu

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 335 · function

```
TSharedRef<SWidget> UE::Slate::Private::STabPanelDrawer::MakeContextMenu() const
```

AST · строки 335–393

```
337 Объявляет — constexpr bool bCloseAfterSelection = true;
338 Объявляет — constexpr bool bCloseSelfOnly = false;
341 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FCoreStyle::Get());
343 Вызывает MenuBuilder.BeginSection("TabPanelDrawerCloseTab")
345 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("DimissTab", "Dismiss Tab"), LOCTEXT("DimissTabTooltip", "Close the Panel Drawer, but keep the tab alive if reopened later."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STabPanelDrawer::DismissTab) ) )
354 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseTab", "Close Tab"), LOCTEXT("CloseTabTooltil", "Close this tab."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(DisplayedTab.Get(), &SDockTab::RemoveTabFromParent), FCanExecuteAction::CreateSP(DisplayedTab.Get(), &SDockTab::CanCloseTab) ) )
364 Вызывает MenuBuilder.EndSection()
366 Вызывает MenuBuilder.BeginSection("TabPanelDrawer", LOCTEXT("LayoutMenuSection", "Layout"))
368 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("OpenTabInNewWindow", "Open Tab in a new window"), LOCTEXT("OpenTabInNewWindowTooltip", "Pop out into a floating window."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STabPanelDrawer::OpenTabInNewWindow) ) )
387 Вызывает MenuBuilder.EndSection()
389 Вызывает DisplayedTab->ExtendContextMenu(MenuBuilder)
392 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1555441"></a>

## UE::Slate::Private::STabPanelDrawer::OnButtonOpenTabInNewWindowClicked

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 395 · function

```
FReply UE::Slate::Private::STabPanelDrawer::OnButtonOpenTabInNewWindowClicked() const
```

AST · строки 395–399

```
397 Вызывает OpenTabInNewWindow()
398 Возвращает FReply::Handled()
```

<a id="sym-1555442"></a>

## UE::Slate::Private::STabPanelDrawer::OpenTabInNewWindow

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 401 · function

```
void UE::Slate::Private::STabPanelDrawer::OpenTabInNewWindow() const
```

AST с фрагментами · строки 401–484

```
404 Объявляет — const TSharedPtr<FTabManager> MyTabManager = DisplayedTab->GetTabManagerPtr();
405 Если (!MyTabManager.IsValid())
407   Завершает вызов без значения
410 Вызывает DisplayedTab->RemoveTabFromParent_Internal()
412 Объявляет — TSharedPtr<SWindow> NewWindowParent = MyTabManager->GetPrivateApi().GetParentWindow();
414 Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow)
415 Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
418   Фрагмент с неоднозначным синтаксисом — .
418   Вызывает SupportsTransparency(EWindowTransparency::PerPixel) #endif .Title(FGlobalTabmanager::Get()->GetApplicationTitle()) .AutoCenter(EAutoCenter::None) // Divide out scale, it is already factored into position .ScreenPosition(GetCachedGeometry().LocalToAbsolute(FVector2D(0, 0))) // Make room for the title bar; otherwise windows will get progressive smaller whenver you float them. .ClientSize(SWindow::ComputeWindowSizeForContent(DisplayedTab->GetContent()->GetTickSpaceGeometry().GetLocalSize())) .CreateTitleBar(false)
428   Объявляет — TSharedPtr<SDockingTabStack> NewDockNode;
429   Объявляет — TSharedPtr<FTabManager> TabManagerToUse;
430   Если (DisplayedTab->GetTabRole() == ETabRole::NomadTab)
432     Записывает в TabManagerToUse значение FGlobalTabmanager::Get()
433     Вызывает DisplayedTab->SetTabManager(FGlobalTabmanager::Get())
435   Иначе
437     Записывает в TabManagerToUse значение MyTabManager
441   Объявляет — TSharedRef<SDockingArea> NewDockArea = SNew(SDockingArea, TabManagerToUse.ToSharedRef(), FTabManager::NewPrimaryArea()) .ParentWindow(NewWindow) .InitialContent ( SAssignNew(NewDockNode, SDockingTabStack, FTabManager::NewStack()) );
449   Если (DisplayedTab->GetTabRole() == ETabRole::MajorTab || DisplayedTab->GetTabRole() == ETabRole::NomadTab)
451     Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
452     Если (RootWindow.IsValid())
455       Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())->SetContent(NewDockArea)
457     Иначе
460       Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
463   Иначе
467     Если (NewWindowParent.IsValid())
469       Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, NewWindowParent.ToSharedRef())->SetContent(NewDockArea)
471     Иначе
473       Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
478   Вызывает NewDockNode->OpenTab(DisplayedTab.ToSharedRef())
480   Вызывает MyTabManager->GetPrivateApi().SetCanDoDeferredLayoutSave(true)
483   Вызывает MyTabManager->GetPrivateApi().OnTabRelocated(DisplayedTab.ToSharedRef(), NewWindow)
```

<a id="sym-1555443"></a>

## UE::Slate::Private::STabPanelDrawer::InvokeTabOutsidePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 486 · function

```
void UE::Slate::Private::STabPanelDrawer::InvokeTabOutsidePanelDrawer() const
```

AST · строки 486–493

```
489 Если (TSharedPtr<FTabManager> TabManager = DisplayedTab->GetTabManagerPtr())
491   Вызывает TabManager->TryInvokeTab(DisplayedTab->GetLayoutIdentifier())
```

<a id="sym-1555444"></a>

## UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayPadding

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 495 · function

```
FMargin UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayPadding() const
```

AST · строки 495–507

```
497 Если (DisplayedTab)
499   Объявляет — FMargin TabLabelMargin = DisplayedTab->GetTabPadding();
500   Объявляет — const float LargestSide = FMath::Max(TabLabelMargin.Left, TabLabelMargin.Right);
501   Записывает в TabLabelMargin.Left значение LargestSide
502   Записывает в TabLabelMargin.Right значение LargestSide
503   Возвращает TabLabelMargin
506 Возвращает {}
```

<a id="sym-1555445"></a>

## UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayMaxSize

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.cpp, строка 509 · function

```
FOptionalSize UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayMaxSize() const
```

AST · строки 509–542

```
511 Объявляет — TSharedPtr<SWidget> TabLabelOverlayAsShared = TabLabelOverlay.Pin();
512 Если (TabLabelOverlayAsShared && DisplayedTab)
514   Объявляет — const FGeometry& PaintGeo = TabLabelOverlayAsShared->GetPaintSpaceGeometry();
515   Объявляет — float TotalWidth = PaintGeo.GetLocalSize().X;
516   Если (TotalWidth > 0.f)
518     Объявляет — FMargin TabLabelMargin = DisplayedTab->GetTabPadding();
519     Объявляет — float LargestSide = FMath::Max(TabLabelMargin.Left, TabLabelMargin.Right);
521     Если (TSharedPtr<SWidget> OpenTabInNewWindowButtonAsShared = OpenTabInNewWindowButton.Pin())
523       Обновляет LargestSide операцией += с OpenTabInNewWindowButtonAsShared->GetPaintSpaceGeometry().GetLocalSize().X
526     Если (TSharedPtr<SWidget> ButtonSpacerAsShared = ButtonSpacer.Pin())
529       Обновляет LargestSide операцией += с ButtonSpacerAsShared->GetPaintSpaceGeometry().GetLocalSize().X * 2
532     Если (TSharedPtr<SWidget> DismissButtonAsShared = DismissButton.Pin())
534       Обновляет LargestSide операцией += с DismissButtonAsShared->GetPaintSpaceGeometry().GetLocalSize().X
537     Возвращает FOptionalSize(FMath::Max(0.f, TotalWidth - LargestSide * 2))
541 Возвращает {}
```

<a id="sym-1555446"></a>

## UE::Slate::Private::STabPanelDrawer::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 19 · function

```
UE::Slate::Private::STabPanelDrawer::SLATE_BEGIN_ARGS(STabPanelDrawer)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1555447"></a>

## UE::Slate::Private::STabPanelDrawer::SLATE_END_ARGS

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 20 · prototype

```
UE::Slate::Private::STabPanelDrawer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1555448"></a>

## UE::Slate::Private::STabPanelDrawer::DismissTab

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 26 · prototype

```
void UE::Slate::Private::STabPanelDrawer::DismissTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555432)

<a id="sym-1555449"></a>

## UE::Slate::Private::STabPanelDrawer::MakeContextMenu

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 27 · prototype

```
TSharedRef<SWidget> UE::Slate::Private::STabPanelDrawer::MakeContextMenu() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555440)

<a id="sym-1555450"></a>

## UE::Slate::Private::STabPanelDrawer::OpenTabInNewWindow

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 28 · prototype

```
void UE::Slate::Private::STabPanelDrawer::OpenTabInNewWindow() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555442)

<a id="sym-1555451"></a>

## UE::Slate::Private::STabPanelDrawer::InvokeTabOutsidePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 29 · prototype

```
void UE::Slate::Private::STabPanelDrawer::InvokeTabOutsidePanelDrawer() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555443)

<a id="sym-1555452"></a>

## UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayPadding

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 30 · prototype

```
FMargin UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayPadding() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555444)

<a id="sym-1555453"></a>

## UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayMaxSize

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 31 · prototype

```
FOptionalSize UE::Slate::Private::STabPanelDrawer::GetTabLabelOverlayMaxSize() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555445)

<a id="sym-1555454"></a>

## UE::Slate::Private::STabPanelDrawer::OnButtonDismissTabClicked

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 33 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnButtonDismissTabClicked() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555433)

<a id="sym-1555455"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 34 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555436)

<a id="sym-1555456"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonDoubleClick

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 35 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555435)

<a id="sym-1555457"></a>

## UE::Slate::Private::STabPanelDrawer::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 36 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555434)

<a id="sym-1555458"></a>

## UE::Slate::Private::STabPanelDrawer::OnDragDetected

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 37 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555437)

<a id="sym-1555459"></a>

## UE::Slate::Private::STabPanelDrawer::OnTouchStarted

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 38 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555438)

<a id="sym-1555460"></a>

## UE::Slate::Private::STabPanelDrawer::OnTouchEnded

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 39 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555439)

<a id="sym-1555461"></a>

## UE::Slate::Private::STabPanelDrawer::OnButtonOpenTabInNewWindowClicked

Source/Runtime/Slate/Private/Framework/Docking/STabPanelDrawer.h, строка 40 · prototype

```
FReply UE::Slate::Private::STabPanelDrawer::OnButtonOpenTabInNewWindowClicked() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555441)

<a id="sym-1555462"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTabDrawerButtonPressed,TSharedRef<SDockTab>)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabDrawerButtonPressed,TSharedRef<SDockTab>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1555463"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnTabDrawerPinButtonToggled,TSharedRef<SDockTab>,bool)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTabDrawerPinButtonToggled,TSharedRef<SDockTab>,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1555464"></a>

## IsTabPinned

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 22 · function

```
bool IsTabPinned(TSharedRef<SDockTab> Tab)
```

AST · строки 22–25

```
24 Возвращает Tab->GetParentDockTabStack()->IsTabPinnedInSidebar(Tab)
```

<a id="sym-1555465"></a>

## SetTabPinned

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 27 · function

```
void SetTabPinned(TSharedRef<SDockTab> Tab,bool bIsPinned)
```

AST · строки 27–30

```
29 Возвращает Tab->GetParentDockTabStack()->SetTabPinnedInSidebar(Tab, bIsPinned)
```

<a id="sym-1555466"></a>

## STabDrawerTextBlock::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 46 · function

```
STabDrawerTextBlock::SLATE_BEGIN_ARGS(STabDrawerTextBlock)
```

AST · строки 46–51

```
47 Инициализирует — : _Text() , _TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) , _Rotation(ERotation::Clockwise) , _OverflowPolicy()
51 Пустое тело функции.
```

<a id="sym-1555467"></a>

## STabDrawerTextBlock::SLATE_ATTRIBUTE

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 52 · function

```
STabDrawerTextBlock::SLATE_ATTRIBUTE(FText,Text)
```

Границы Ctags · строки 52–67

```
60 Записывает в Text значение InArgs._Text
61 Записывает в TextStyle значение *InArgs._TextStyle
62 Записывает в Rotation значение InArgs._Rotation
63 Записывает в TextLayoutCache значение MakeUnique<FSlateTextBlockLayout>( this, FTextBlockStyle::GetDefault(), TOptional<ETextShapingMethod>(), TOptional<ETextFlowDirection>(), FCreateSlateTextLayout(), FPlainTextLayoutMarshaller::Create(), nullptr)
66 Вызывает TextLayoutCache->SetTextOverflowPolicy(InArgs._OverflowPolicy.IsSet() ? InArgs._OverflowPolicy : TextStyle.OverflowPolicy)
```

<a id="sym-1555468"></a>

## STabDrawerTextBlock::OnPaint

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 69 · function

```
int32 STabDrawerTextBlock::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 69–96

```
72 Объявляет — const FVector2D LocalSize = AllottedGeometry.GetLocalSize();
73 Объявляет — const FVector2D DesiredHorizontalTextSize = TextLayoutCache->GetDesiredSize();
74 Объявляет — const FVector2D ActualHorizontalTextSize(FMath::Min(DesiredHorizontalTextSize.X, LocalSize.Y), FMath::Min(DesiredHorizontalTextSize.Y, LocalSize.X));
78 Объявляет — const FVector2D VerticalTextSize(ActualHorizontalTextSize.Y, ActualHorizontalTextSize.X);
79 Объявляет — const FVector2D VerticalTextCenter = VerticalTextSize / 2.0f;
89 Объявляет — const FVector2D HorizontalTextPosition = VerticalTextCenter - ActualHorizontalTextSize / 2.0f;
92 Объявляет — const FSlateRenderTransform RotationTransform(FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(Rotation.Get() == ERotation::Clockwise ? 90 : -90))));
93 Объявляет — const FGeometry TextGeometry = AllottedGeometry.MakeChild(ActualHorizontalTextSize, FSlateLayoutTransform(HorizontalTextPosition), RotationTransform, FVector2D(0.5f, 0.5f));
95 Возвращает TextLayoutCache->OnPaint(Args, TextGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, ShouldBeEnabled(bParentEnabled))
```

<a id="sym-1555469"></a>

## STabDrawerTextBlock::ComputeDesiredSize

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 98 · function

```
FVector2D STabDrawerTextBlock::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 98–116

```
102 Объявляет — const FVector2D DesiredHorizontalTextSize = TextLayoutCache->ComputeDesiredSize( FSlateTextBlockLayout::FWidgetDesiredSizeArgs( Text.Get(), FText(), 0.0f, false, ETextWrappingPolicy::DefaultWrapping, ETextTransformPolicy::None, FMargin(), 1.0f, true, ETextJustify::Left), LayoutScaleMultiplier, TextStyle);
115 Возвращает FVector2D(DesiredHorizontalTextSize.Y, DesiredHorizontalTextSize.X)
```

<a id="sym-1555470"></a>

## STabDrawerTextBlock::SetText

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 118 · function

```
void STabDrawerTextBlock::SetText(TAttribute<FText> InText)
```

Выполняет присваивание Text из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в Text значение InText
```

<a id="sym-1555471"></a>

## STabDrawerTextBlock::SetRotation

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 123 · function

```
void STabDrawerTextBlock::SetRotation(TAttribute<ERotation> InRotation)
```

Выполняет присваивание Rotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в Rotation значение InRotation
```

<a id="sym-1555472"></a>

## STabDrawerButton::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 138 · function

```
STabDrawerButton::SLATE_BEGIN_ARGS(STabDrawerButton)
```

AST · строки 138–139

```
139 Пустое тело функции.
```

<a id="sym-1555473"></a>

## STabDrawerButton::Construct

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 146 · function

```
void STabDrawerButton::Construct(const FArguments & InArgs,TSharedRef<SDockTab> ForTab,ESidebarLocation InLocation)
```

AST · строки 146–248

```
148 Объявляет — const FVector2D Size = FDockingConstants::GetMaxTabSizeFor(ETabRole::PanelTab);
150 Записывает в DockTabStyle значение &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab")
153 Вызывает ForTab->SetOnTabRenamed(SDockTab::FOnTabRenamed::CreateSP(this, &STabDrawerButton::OnTabRenamed))
155 Записывает в OnDrawerButtonPressed значение InArgs._OnDrawerButtonPressed
156 Записывает в OnDrawerPinButtonToggled значение InArgs._OnDrawerPinButtonToggled
157 Записывает в OnGetContextMenuContent значение InArgs._OnGetContextMenuContent
158 Записывает в Tab значение ForTab
159 Записывает в Location значение InLocation
161 Объявляет — static FLinearColor ActiveBorderColor = FAppStyle::Get().GetSlateColor("Docking.Tab.ActiveTabIndicatorColor").GetSpecifiedColor();
162 Объявляет — static FLinearColor ActiveBorderColorTransparent = FLinearColor(ActiveBorderColor.R, ActiveBorderColor.G, ActiveBorderColor.B, 0.0f);
163 Объявляет — static TArray<FLinearColor> GradientStops{ ActiveBorderColorTransparent, ActiveBorderColor, ActiveBorderColorTransparent };
165 Операция — ChildSlot .Padding(0, 0, 0, 0) [ SNew(SBox) .WidthOverride(Size.Y) // Swap desired dimensions for a vertical tab .HeightOverride(Size.X) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(MainButton, SButton) .ToolTip(ForTab->GetToolTip() ? ForTab->GetToolTip() : TAttribute<TSharedPtr<IToolTip>>()) .ToolTipText(ForTab->GetToolTip() ? TAttribute<FText>() : ForTab->GetTabLabel()) .ContentPadding(FMargin(0.0f, DockTabStyle->TabPadding.Top, 0.0f, DockTabStyle->TabPadding.Bottom)) // activate tab on mouse down (not mouse down-up) for consistency with non-sidebar tabs .OnPressed_Lambda([this](){OnDrawerButtonPressed.ExecuteIfBound(Tab.ToSharedRef()); }) .ForegroundColor(FSlateColor::UseForeground()) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.0f, 5.0f, 0.0f, 5.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(ForTab->GetTabIcon()) .DesiredSizeOverride(FVector2D(16,16)) //.RenderTransform(Rotate90) //.RenderTransformPivot(FVector2D(.5f, .5f)) ] + SVerticalBox::Slot() .Padding(0.0f, 5.0f, 0.0f, 5.0f) .FillHeight(1.0f) .HAlign(HAlign_Center) [ SAssignNew(Label, STabDrawerTextBlock) .TextStyle(&DockTabStyle->TabTextStyle) .Text(ForTab->GetTabLabel()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::ClipToBounds) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 5.0f, 0.0f, 4.0f) [ SAssignNew(PinButton, SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Visibility(this, &STabDrawerButton::GetPinButtonVisibility) .ToolTipText(this, &STabDrawerButton::GetPinButtonToolTipText) .IsChecked(this, &STabDrawerButton::IsPinButtonChecked) .OnCheckStateChanged(this, &STabDrawerButton::OnPinButtonCheckStateChanged) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &STabDrawerButton::GetPinButtonImage) ] ] ] ] + SOverlay::Slot() [ SAssignNew(OpenBorder, SBorder) .Visibility(EVisibility::HitTestInvisible) ] + SOverlay::Slot() .HAlign(Location == ESidebarLocation::Left ? HAlign_Left : HAlign_Right) [ SAssignNew(ActiveIndicator, SComplexGradient) .DesiredSizeOverride(FVector2D(1.0f, 1.0f)) .GradientColors(GradientStops) .Orientation(EOrientation::Orient_Horizontal) .Visibility(this, &STabDrawerButton::GetActiveTabIndicatorVisibility) ] ] ]
247 Вызывает UpdateAppearance(nullptr)
```

<a id="sym-1555474"></a>

## STabDrawerButton::Construct::__anon438d2b0a0102

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 181 · function

```
STabDrawerButton::Construct::__anon438d2b0a0102()
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [this]
181 Вызывает OnDrawerButtonPressed.ExecuteIfBound(Tab.ToSharedRef())
```

<a id="sym-1555475"></a>

## STabDrawerButton::UpdateAppearance

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 250 · function

```
void STabDrawerButton::UpdateAppearance(const TSharedPtr<SDockTab> OpenedDrawer)
```

AST · строки 250–291

```
252 Объявляет — bool bShouldAppearOpened = OpenedDrawer.IsValid();
254 Объявляет — STabDrawerTextBlock::ERotation Rotation;
255 Выбор ветви — switch (Location)
257   Ветка ESidebarLocation::Left
258     Записывает в Rotation значение bShouldAppearOpened ? STabDrawerTextBlock::ERotation::CounterClockwise : STabDrawerTextBlock::ERotation::Clockwise
259     Выходит из ближайшего цикла или switch — break;
260   Ветка ESidebarLocation::Right
261   Ветка default
262     Записывает в Rotation значение bShouldAppearOpened ? STabDrawerTextBlock::ERotation::Clockwise : STabDrawerTextBlock::ERotation::CounterClockwise
263     Выходит из ближайшего цикла или switch — break;
266 Вызывает check(Label)
267 Вызывает Label->SetRotation(Rotation)
269 Если (OpenedDrawer == Tab)
272   Вызывает OpenBorder->SetVisibility(EVisibility::HitTestInvisible)
273   Вызывает MainButton->SetButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Docking.SidebarButton.Opened"))
275   Выбор ветви — switch (Location)
277     Ветка ESidebarLocation::Left
278       Вызывает OpenBorder->SetBorderImage(FAppStyle::Get().GetBrush("Docking.Sidebar.Border_SquareRight"))
279       Выходит из ближайшего цикла или switch — break;
280     Ветка ESidebarLocation::Right
281     Ветка default
282       Вызывает OpenBorder->SetBorderImage(FAppStyle::Get().GetBrush("Docking.Sidebar.Border_SquareLeft"))
283       Выходит из ближайшего цикла или switch — break;
286 Иначе
288   Вызывает OpenBorder->SetVisibility(EVisibility::Collapsed)
289   Вызывает MainButton->SetButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Docking.SidebarButton.Closed"))
```

<a id="sym-1555476"></a>

## STabDrawerButton::OnTabRenamed

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 293 · function

```
void STabDrawerButton::OnTabRenamed(TSharedRef<SDockTab> ForTab)
```

AST · строки 293–308

```
295 Если (ensure(ForTab == Tab))
297   Вызывает Label->SetText(ForTab->GetTabLabel())
299   Если (TSharedPtr<IToolTip> ToolTip = ForTab->GetToolTip())
301     Вызывает MainButton->SetToolTip(ToolTip)
303   Иначе
305     Вызывает MainButton->SetToolTipText(ForTab->GetTabLabel())
```

<a id="sym-1555477"></a>

## STabDrawerButton::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 310 · function

```
FReply STabDrawerButton::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 310–322

```
312 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnGetContextMenuContent.IsBound())
314   Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() != nullptr ? *MouseEvent.GetEventPath() : FWidgetPath();
315   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, OnGetContextMenuContent.Execute(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
316   Возвращает FReply::Handled()
318 Иначе
320   Возвращает FReply::Unhandled()
```

<a id="sym-1555478"></a>

## STabDrawerButton::GetForegroundColor

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 324 · function

```
FSlateColor STabDrawerButton::GetForegroundColor() const
```

AST · строки 324–336

```
326 Если (ActiveIndicator->GetVisibility() != EVisibility::Collapsed)
328   Возвращает DockTabStyle->ActiveForegroundColor
330 Иначе
330   Если (IsHovered())
332     Возвращает DockTabStyle->HoveredForegroundColor
335 Возвращает FSlateColor::UseStyle()
```

<a id="sym-1555479"></a>

## STabDrawerButton::GetActiveTabIndicatorVisibility

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 339 · function

```
EVisibility STabDrawerButton::GetActiveTabIndicatorVisibility() const
```

AST · строки 339–342

```
341 Возвращает Tab->IsActive() ? EVisibility::HitTestInvisible : EVisibility::Collapsed
```

<a id="sym-1555480"></a>

## STabDrawerButton::GetPinButtonVisibility

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 344 · function

```
EVisibility STabDrawerButton::GetPinButtonVisibility() const
```

AST · строки 344–347

```
346 Возвращает (IsTabPinned(Tab.ToSharedRef()) || IsHovered() || Tab->IsActive()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-1555481"></a>

## STabDrawerButton::GetPinButtonToolTipText

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 349 · function

```
FText STabDrawerButton::GetPinButtonToolTipText() const
```

AST · строки 349–359

```
351 Если (IsTabPinned(Tab.ToSharedRef()))
353   Возвращает LOCTEXT("UnpinTabToolTip", "Unpin Tab")
355 Иначе
357   Возвращает LOCTEXT("PinTabToolTip", "Pin Tab")
```

<a id="sym-1555482"></a>

## STabDrawerButton::IsPinButtonChecked

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 361 · function

```
ECheckBoxState STabDrawerButton::IsPinButtonChecked() const
```

AST · строки 361–371

```
363 Если (IsTabPinned(Tab.ToSharedRef()))
365   Возвращает ECheckBoxState::Checked
367 Иначе
369   Возвращает ECheckBoxState::Unchecked
```

<a id="sym-1555483"></a>

## STabDrawerButton::GetPinButtonImage

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 373 · function

```
const FSlateBrush * STabDrawerButton::GetPinButtonImage() const
```

AST · строки 373–383

```
375 Если (IsTabPinned(Tab.ToSharedRef()))
377   Возвращает FAppStyle::Get().GetBrush("Icons.Pinned")
379 Иначе
381   Возвращает FAppStyle::Get().GetBrush("Icons.Unpinned")
```

<a id="sym-1555484"></a>

## STabDrawerButton::OnPinButtonCheckStateChanged

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 385 · function

```
void STabDrawerButton::OnPinButtonCheckStateChanged(ECheckBoxState State)
```

AST · строки 385–388

```
387 Вызывает OnDrawerPinButtonToggled.ExecuteIfBound(Tab.ToSharedRef(), State == ECheckBoxState::Checked)
```

<a id="sym-1555485"></a>

## STabSidebar::~STabSidebar

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 403 · function

```
STabSidebar::~STabSidebar()
```

Передаёт управление RemoveAllDrawers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 403–407

```
406 Вызывает RemoveAllDrawers()
```

<a id="sym-1555486"></a>

## STabSidebar::Construct

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 409 · function

```
void STabSidebar::Construct(const FArguments & InArgs,TSharedRef<SOverlay> InDrawersOverlay)
```

AST · строки 409–429

```
411 Записывает в Location значение InArgs._Location
412 Записывает в DrawersOverlay значение InDrawersOverlay
414 Операция — ChildSlot .Padding(FMargin( Location == ESidebarLocation::Right ? 2.0f : 0.0f, 0.0f, Location == ESidebarLocation::Left ? 2.0f : 0.0f, 0.0f)) [ SNew(SBorder) .Padding(0.0f) .BorderImage(FAppStyle::Get().GetBrush("Docking.Sidebar.Background")) [ SAssignNew(TabBox, SVerticalBox) ] ]
```

<a id="sym-1555487"></a>

## STabSidebar::SetOffset

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 431 · function

```
void STabSidebar::SetOffset(float Offset)
```

Передаёт управление ChildSlot.Padding с аргументами 0.0f, Offset+4, 0.0f, 0.0f. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает ChildSlot.Padding(0.0f, Offset+4, 0.0f, 0.0f)
```

<a id="sym-1555488"></a>

## STabSidebar::AddTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 436 · function

```
void STabSidebar::AddTab(TSharedRef<SDockTab> Tab)
```

AST · строки 436–484

```
438 Если (!ContainsTab(Tab))
440   Вызывает SetVisibility(EVisibility::SelfHitTestInvisible)
442   Объявляет — TSharedRef<STabDrawerButton> TabButton = SNew(STabDrawerButton, Tab, Location) .OnDrawerButtonPressed(this, &STabSidebar::OnTabDrawerButtonPressed) .OnDrawerPinButtonToggled(this, &STabSidebar::OnTabDrawerPinButtonToggled) .OnGetContextMenuContent(this, &STabSidebar::OnGetTabDrawerContextMenuWidget, Tab);
449   Объявляет — float TargetDrawerSizePct = Tab->GetParentDockTabStack()->GetTabSidebarSizeCoefficient(Tab);
450   Если (TargetDrawerSizePct == 0)
452     Объявляет — TSharedPtr<SWindow> MyWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
453     Если (MyWindow.IsValid())
455       Записывает в TargetDrawerSizePct значение Tab->GetParentDockTabStack()->GetPaintSpaceGeometry().GetLocalSize().X / MyWindow->GetPaintSpaceGeometry().GetLocalSize().X
456       Вызывает Tab->GetParentDockTabStack()->SetTabSidebarSizeCoefficient(Tab, TargetDrawerSizePct)
462   Если (FindFirstPinnedTab())
464     Вызывает SetTabPinned(Tab, false)
467   Операция — TabBox->AddSlot() // Make the tabs evenly fill the sidebar until they reach the max size .FillHeight(1.0f) .MaxHeight(FDockingConstants::GetMaxTabSizeFor(ETabRole::PanelTab).X) .HAlign(HAlign_Left) [ TabButton ]
476   Вызывает Tabs.Emplace(Tab, TabButton)
479   Если (IsTabPinned(Tab))
481     Вызывает OpenDrawerNextFrame(Tab, /*bAnimateOpen=*/ false)
```

<a id="sym-1555489"></a>

## STabSidebar::RemoveTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 486 · function

```
bool STabSidebar::RemoveTab(TSharedRef<SDockTab> TabToRemove)
```

AST · строки 486–517

```
488 Объявляет — int32 FoundIndex = Tabs.IndexOfByPredicate( [TabToRemove](auto TabPair) { return TabPair.Key == TabToRemove; });
495 Если (FoundIndex != INDEX_NONE)
497   Объявляет — TPair<TSharedRef<SDockTab>, TSharedRef<STabDrawerButton>> TabPair = Tabs[FoundIndex];
499   Вызывает Tabs.RemoveAt(FoundIndex)
500   Вызывает TabBox->RemoveSlot(TabPair.Value)
502   Вызывает RemoveDrawer(TabToRemove)
503   Вызывает SummonPinnedTabIfNothingOpened()
508   Вызывает SetTabPinned(TabToRemove, false)
510   Если (Tabs.Num() == 0)
512     Вызывает SetVisibility(EVisibility::Collapsed)
516 Возвращает FoundIndex != INDEX_NONE
```

<a id="sym-1555490"></a>

## STabSidebar::RemoveTab::__anon438d2b0a0202

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 490 · function

```
STabSidebar::RemoveTab::__anon438d2b0a0202(auto TabPair)
```

Лямбда AST · строки 490–492

```
489 Захват лямбды — [TabToRemove]
491 Возвращает TabPair.Key == TabToRemove
```

<a id="sym-1555491"></a>

## STabSidebar::RestoreTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 519 · function

```
bool STabSidebar::RestoreTab(TSharedRef<SDockTab> TabToRestore)
```

AST · строки 519–528

```
521 Если (RemoveTab(TabToRestore))
523   Вызывает TabToRestore->GetParentDockTabStack()->RestoreTabFromSidebar(TabToRestore)
524   Возвращает true
527 Возвращает false
```

<a id="sym-1555492"></a>

## STabSidebar::ContainsTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 530 · function

```
bool STabSidebar::ContainsTab(TSharedPtr<SDockTab> Tab) const
```

AST · строки 530–537

```
532 Возвращает Tabs.ContainsByPredicate( [Tab](auto TabPair) { return TabPair.Key == Tab; })
```

<a id="sym-1555493"></a>

## STabSidebar::ContainsTab::__anon438d2b0a0302

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 534 · function

```
STabSidebar::ContainsTab::__anon438d2b0a0302(auto TabPair)
```

Лямбда AST · строки 534–536

```
533 Захват лямбды — [Tab]
535 Возвращает TabPair.Key == Tab
```

<a id="sym-1555494"></a>

## STabSidebar::GetAllTabIds

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 539 · function

```
TArray<FTabId> STabSidebar::GetAllTabIds() const
```

AST · строки 539–548

```
541 Объявляет — TArray<FTabId> TabIds;
542 Перебор — for (auto TabPair : Tabs)
544   Вызывает TabIds.Add(TabPair.Key->GetLayoutIdentifier())
547 Возвращает TabIds
```

<a id="sym-1555495"></a>

## STabSidebar::GetAllTabs

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 550 · function

```
TArray<TSharedRef<SDockTab>> STabSidebar::GetAllTabs() const
```

AST · строки 550–559

```
552 Объявляет — TArray<TSharedRef<SDockTab>> DockTabs;
553 Перебор — for (auto TabPair : Tabs)
555   Вызывает DockTabs.Add(TabPair.Key)
558 Возвращает DockTabs
```

<a id="sym-1555496"></a>

## STabSidebar::TryOpenSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 561 · function

```
bool STabSidebar::TryOpenSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

AST · строки 561–576

```
563 Объявляет — int32 FoundIndex = Tabs.IndexOfByPredicate( [ForTab](auto TabPair) { return TabPair.Key == ForTab; });
569 Если (FoundIndex != INDEX_NONE)
571   Вызывает OpenDrawerNextFrame(ForTab, /*bAnimateOpen=*/ true)
572   Возвращает true
575 Возвращает false
```

<a id="sym-1555497"></a>

## STabSidebar::TryOpenSidebarDrawer::__anon438d2b0a0402

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 565 · function

```
STabSidebar::TryOpenSidebarDrawer::__anon438d2b0a0402(auto TabPair)
```

Лямбда AST · строки 565–567

```
564 Захват лямбды — [ForTab]
566 Возвращает TabPair.Key == ForTab
```

<a id="sym-1555498"></a>

## STabSidebar::TryDismissSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 578 · function

```
bool STabSidebar::TryDismissSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

AST · строки 578–596

```
580 Объявляет — int32 FoundIndex = Tabs.IndexOfByPredicate( [ForTab](auto TabPair) { return TabPair.Key == ForTab; });
586 Если (FoundIndex != INDEX_NONE)
588   Если (!IsTabPinned(ForTab))
590     Вызывает CloseDrawerInternal(ForTab)
591     Возвращает true
595 Возвращает false
```

<a id="sym-1555499"></a>

## STabSidebar::TryDismissSidebarDrawer::__anon438d2b0a0502

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 582 · function

```
STabSidebar::TryDismissSidebarDrawer::__anon438d2b0a0502(auto TabPair)
```

Лямбда AST · строки 582–584

```
581 Захват лямбды — [ForTab]
583 Возвращает TabPair.Key == ForTab
```

<a id="sym-1555500"></a>

## STabSidebar::TryToggleSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 598 · function

```
bool STabSidebar::TryToggleSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

AST · строки 598–626

```
600 Объявляет — int32 FoundIndex = Tabs.IndexOfByPredicate( [ForTab](auto TabPair) { return TabPair.Key == ForTab; });
606 Если (FoundIndex != INDEX_NONE)
608   Если (ForTab->IsActive())
611     Если (!IsTabPinned(ForTab))
613       Вызывает CloseDrawerInternal(ForTab)
614       Возвращает true
617   Иначе
620     Вызывает OpenDrawerInternal(ForTab, /*bAnimateOpen=*/ true)
621     Возвращает true
625 Возвращает false
```

<a id="sym-1555501"></a>

## STabSidebar::TryToggleSidebarDrawer::__anon438d2b0a0602

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 602 · function

```
STabSidebar::TryToggleSidebarDrawer::__anon438d2b0a0602(auto TabPair)
```

Лямбда AST · строки 602–604

```
601 Захват лямбды — [ForTab]
603 Возвращает TabPair.Key == ForTab
```

<a id="sym-1555502"></a>

## STabSidebar::OnTabDrawerButtonPressed

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 628 · function

```
void STabSidebar::OnTabDrawerButtonPressed(TSharedRef<SDockTab> ForTab)
```

Передаёт управление TryToggleSidebarDrawer с аргументами ForTab. Сам вызов записан как отдельная инструкция.

AST · строки 628–631

```
630 Вызывает TryToggleSidebarDrawer(ForTab)
```

<a id="sym-1555503"></a>

## STabSidebar::OnTabDrawerPinButtonToggled

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 633 · function

```
void STabSidebar::OnTabDrawerPinButtonToggled(TSharedRef<SDockTab> ForTab,bool bIsPinned)
```

AST · строки 633–647

```
636 Перебор — for (const auto& TabAndButton : Tabs)
638   Объявляет — const TSharedRef<SDockTab>& Tab = TabAndButton.Key;
639   Вызывает SetTabPinned(Tab, Tab == ForTab ? bIsPinned : false)
643 Если (bIsPinned)
645   Вызывает OpenDrawerInternal(ForTab, /*bAnimateOpen=*/ true)
```

<a id="sym-1555504"></a>

## STabSidebar::OnTabDrawerFocusLost

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 649 · function

```
void STabSidebar::OnTabDrawerFocusLost(TSharedRef<STabDrawer> Drawer)
```

AST · строки 649–658

```
652 Если (IsTabPinned(Drawer->GetTab()) && GetForegroundTab() == Drawer->GetTab())
654   Завершает вызов без значения
657 Вызывает CloseDrawerInternal(Drawer->GetTab())
```

<a id="sym-1555505"></a>

## STabSidebar::OnTabDrawerClosed

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 660 · function

```
void STabSidebar::OnTabDrawerClosed(TSharedRef<STabDrawer> Drawer)
```

AST · строки 660–663

```
662 Вызывает RemoveDrawer(Drawer->GetTab())
```

<a id="sym-1555506"></a>

## STabSidebar::OnTargetDrawerSizeChanged

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 665 · function

```
void STabSidebar::OnTargetDrawerSizeChanged(TSharedRef<STabDrawer> Drawer,float NewSize)
```

AST · строки 665–671

```
667 Объявляет — TSharedRef<SDockTab> Tab = Drawer->GetTab();
669 Объявляет — const float TargetDrawerSizePct = NewSize / DrawersOverlay->GetPaintSpaceGeometry().GetLocalSize().X;
670 Вызывает Tab->GetParentDockTabStack()->SetTabSidebarSizeCoefficient(Tab, TargetDrawerSizePct)
```

<a id="sym-1555507"></a>

## STabSidebar::OnGetTabDrawerContextMenuWidget

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 673 · function

```
TSharedRef<SWidget> STabSidebar::OnGetTabDrawerContextMenuWidget(TSharedRef<SDockTab> ForTab)
```

AST · строки 673–708

```
675 Объявляет — const bool bCloseAfterSelection = true;
676 Объявляет — const bool bCloseSelfOnly = false;
677 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr, TSharedPtr<FExtender>(), bCloseSelfOnly, &FAppStyle::Get());
679 Вызывает MenuBuilder.BeginSection("RestoreOptions", LOCTEXT("RestoreOptions", "Options"))
681 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AutoHideTab", "Undock from Sidebar"), LOCTEXT("HideTabWellTooltip", "Moves this tab out of the sidebar and back to a full tab where it previously was before it was added to the sidebar."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STabSidebar::OnRestoreTab, ForTab) ) )
691 Вызывает MenuBuilder.EndSection()
693 Вызывает MenuBuilder.BeginSection("CloseOptions")
695 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CloseTab", "Close Tab"), LOCTEXT("CloseTabTooltip", "Close this tab, removing it from the sidebar and its parent tab well."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &STabSidebar::OnCloseTab, ForTab) ) )
704 Вызывает MenuBuilder.EndSection()
707 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1555508"></a>

## STabSidebar::OnRestoreTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 710 · function

```
void STabSidebar::OnRestoreTab(TSharedRef<SDockTab> TabToRestore)
```

Передаёт управление RestoreTab с аргументами TabToRestore. Сам вызов записан как отдельная инструкция.

AST · строки 710–713

```
712 Вызывает RestoreTab(TabToRestore)
```

<a id="sym-1555509"></a>

## STabSidebar::OnCloseTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 715 · function

```
void STabSidebar::OnCloseTab(TSharedRef<SDockTab> TabToClose)
```

AST · строки 715–722

```
717 Если (TabToClose->RequestCloseTab())
719   Вызывает RemoveTab(TabToClose)
720   Вызывает TabToClose->GetParentDockTabStack()->OnTabClosed(TabToClose, SDockingNode::TabRemoval_Closed)
```

<a id="sym-1555510"></a>

## STabSidebar::RemoveDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 724 · function

```
void STabSidebar::RemoveDrawer(TSharedRef<SDockTab> ForTab)
```

AST · строки 724–739

```
726 Если (TSharedPtr<STabDrawer> OpenedDrawer = FindOpenedDrawer(ForTab))
728   Объявляет — TSharedRef<STabDrawer> OpenedDrawerRef = OpenedDrawer.ToSharedRef();
730   Объявляет — bool bRemoveSuccessful = DrawersOverlay->RemoveSlot(OpenedDrawerRef);
731   Вызывает ensure(bRemoveSuccessful)
733   Вызывает OpenedDrawers.Remove(OpenedDrawerRef)
736 Вызывает ForTab->OnTabDrawerClosed()
738 Вызывает UpdateDrawerAppearance()
```

<a id="sym-1555511"></a>

## STabSidebar::RemoveAllDrawers

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 741 · function

```
void STabSidebar::RemoveAllDrawers()
```

AST · строки 741–753

```
743 Вызывает PendingTabToOpen.Reset()
744 Записывает в bAnimatePendingTabOpen значение false
747 Объявляет — TArray<TSharedRef<STabDrawer>> OpenedDrawersCopy = OpenedDrawers;
749 Перебор — for (TSharedRef<STabDrawer>& Drawer : OpenedDrawersCopy)
751   Вызывает RemoveDrawer(Drawer->GetTab())
```

<a id="sym-1555512"></a>

## STabSidebar::OnOpenPendingDrawerTimer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 755 · function

```
EActiveTimerReturnType STabSidebar::OnOpenPendingDrawerTimer(double CurrentTime,float DeltaTime)
```

AST · строки 755–774

```
757 Если (TSharedPtr<SDockTab> Tab = PendingTabToOpen.Pin())
761   Если (DrawersOverlay->GetTickSpaceGeometry().GetLocalSize().IsZero())
763     Возвращает EActiveTimerReturnType::Continue
766   Вызывает OpenDrawerInternal(Tab.ToSharedRef(), bAnimatePendingTabOpen)
769 Вызывает OpenPendingDrawerTimerHandle.Reset()
770 Вызывает PendingTabToOpen.Reset()
771 Записывает в bAnimatePendingTabOpen значение false
773 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1555513"></a>

## STabSidebar::OpenDrawerNextFrame

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 776 · function

```
void STabSidebar::OpenDrawerNextFrame(TSharedRef<SDockTab> ForTab,bool bAnimateOpen)
```

AST · строки 776–784

```
778 Записывает в PendingTabToOpen значение ForTab
779 Записывает в bAnimatePendingTabOpen значение bAnimateOpen
780 Если (!OpenPendingDrawerTimerHandle.IsValid())
782   Записывает в OpenPendingDrawerTimerHandle значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &STabSidebar::OnOpenPendingDrawerTimer))
```

<a id="sym-1555514"></a>

## STabSidebar::OpenDrawerInternal

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 786 · function

```
void STabSidebar::OpenDrawerInternal(TSharedRef<SDockTab> ForTab,bool bAnimateOpen)
```

AST · строки 786–859

```
788 Если (FindOpenedDrawer(ForTab))
791   Завершает вызов без значения
794 Вызывает PendingTabToOpen.Reset()
795 Записывает в bAnimatePendingTabOpen значение false
797 Объявляет — const FGeometry DrawersOverlayGeometry = DrawersOverlay->GetTickSpaceGeometry();
798 Объявляет — const FGeometry MyGeometry = GetTickSpaceGeometry();
801 Объявляет — const float MinDrawerSize = MyGeometry.GetLocalSize().X - 4.0f;
803 Объявляет — const FVector2D ShadowOffset(8, 8);
805 Объявляет — FMargin SlotPadding( Location == ESidebarLocation::Left ? MinDrawerSize : 0.0f, -ShadowOffset.Y, Location == ESidebarLocation::Right ? MinDrawerSize : 0.0f, -ShadowOffset.Y );
812 Объявляет — const float AvailableWidth = DrawersOverlayGeometry.GetLocalSize().X - SlotPadding.GetTotalSpaceAlong<EOrientation::Orient_Horizontal>();
814 Объявляет — const float MaxPct = .5f;
815 Объявляет — const float MaxDrawerSize = AvailableWidth * 0.50f;
817 Объявляет — float TargetDrawerSizePct = ForTab->GetParentDockTabStack()->GetTabSidebarSizeCoefficient(ForTab);
818 Записывает в TargetDrawerSizePct значение FMath::Clamp(TargetDrawerSizePct, .0f, .5f)
821 Объявляет — const float TargetDrawerSize = AvailableWidth * TargetDrawerSizePct;
823 Объявляет — const TPair<TSharedRef<SDockTab>, TSharedRef<STabDrawerButton>>* TabEntry = Tabs.FindByPredicate( [ForTab](auto TabPair) { return TabPair.Key == ForTab; });
827 Объявляет — const TWeakPtr<SWidget> TabButton = TabEntry ? TWeakPtr<SWidget>(TabEntry->Value) : nullptr;
829 Объявляет — TSharedRef<STabDrawer> NewDrawer = SNew(STabDrawer, ForTab, TabButton, Location == ESidebarLocation::Left ? ETabDrawerOpenDirection::Left : ETabDrawerOpenDirection::Right) .MinDrawerSize(MinDrawerSize) .TargetDrawerSize(TargetDrawerSize) .MaxDrawerSize(MaxDrawerSize) .OnDrawerFocusLost(this, &STabSidebar::OnTabDrawerFocusLost) .OnDrawerClosed(this, &STabSidebar::OnTabDrawerClosed) .OnTargetDrawerSizeChanged(this, &STabSidebar::OnTargetDrawerSizeChanged) [ ForTab->GetContent() ];
841 Операция — DrawersOverlay->AddSlot() .Padding(SlotPadding) .HAlign(Location == ESidebarLocation::Left ? HAlign_Left : HAlign_Right) [ NewDrawer ]
848 Вызывает NewDrawer->Open(bAnimateOpen)
850 Вызывает OpenedDrawers.Add(NewDrawer)
854 Вызывает FSlateApplication::Get().SetKeyboardFocus(NewDrawer)
856 Вызывает ForTab->OnTabDrawerOpened()
858 Вызывает UpdateDrawerAppearance()
```

<a id="sym-1555515"></a>

## STabSidebar::OpenDrawerInternal::__anon438d2b0a0702

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 824 · function

```
STabSidebar::OpenDrawerInternal::__anon438d2b0a0702(auto TabPair)
```

Лямбда AST · строки 824–826

```
824 Захват лямбды — [ForTab]
825 Возвращает TabPair.Key == ForTab
```

<a id="sym-1555516"></a>

## STabSidebar::CloseDrawerInternal

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 861 · function

```
void STabSidebar::CloseDrawerInternal(TSharedRef<SDockTab> ForTab)
```

AST · строки 861–876

```
863 Если (TSharedPtr<STabDrawer> OpenedDrawer = FindOpenedDrawer(ForTab))
865   Вызывает OpenedDrawer->Close()
866   Объявляет — TSharedRef<STabDrawer> OpenedDrawerRef = OpenedDrawer.ToSharedRef();
868   Объявляет — bool bRemoveSuccessful = DrawersOverlay->RemoveSlot(OpenedDrawerRef);
869   Вызывает ensure(bRemoveSuccessful)
871   Вызывает OpenedDrawers.Remove(OpenedDrawerRef)
874 Вызывает SummonPinnedTabIfNothingOpened()
875 Вызывает UpdateDrawerAppearance()
```

<a id="sym-1555517"></a>

## STabSidebar::SummonPinnedTabIfNothingOpened

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 878 · function

```
void STabSidebar::SummonPinnedTabIfNothingOpened()
```

AST · строки 878–895

```
881 Если (GetForegroundTab())
883   Завершает вызов без значения
891 Если (TSharedPtr<SDockTab> PinnedTab = FindFirstPinnedTab())
893   Вызывает OpenDrawerInternal(PinnedTab.ToSharedRef(), /*bAnimateOpen=*/ true)
```

<a id="sym-1555518"></a>

## STabSidebar::UpdateDrawerAppearance

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 897 · function

```
void STabSidebar::UpdateDrawerAppearance()
```

AST · строки 897–909

```
899 Объявляет — TSharedPtr<SDockTab> OpenedTab;
900 Если (OpenedDrawers.Num() > 0)
902   Записывает в OpenedTab значение OpenedDrawers.Last()->GetTab()
905 Перебор — for (auto& TabPair : Tabs)
907   Вызывает TabPair.Value->UpdateAppearance(OpenedTab)
```

<a id="sym-1555519"></a>

## STabSidebar::FindFirstPinnedTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 911 · function

```
TSharedPtr<SDockTab> STabSidebar::FindFirstPinnedTab() const
```

AST · строки 911–920

```
913 Объявляет — const TPair<TSharedRef<SDockTab>, TSharedRef<STabDrawerButton>>* PinnedTab = Tabs.FindByPredicate( [](const TPair<TSharedRef<SDockTab>, TSharedRef<STabDrawerButton>>& TabAndButton) { return IsTabPinned(TabAndButton.Key); });
919 Возвращает PinnedTab ? TSharedPtr<SDockTab>(PinnedTab->Key) : nullptr
```

<a id="sym-1555520"></a>

## STabSidebar::FindFirstPinnedTab::__anon438d2b0a0802

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 916 · function

```
STabSidebar::FindFirstPinnedTab::__anon438d2b0a0802(const TPair<TSharedRef<SDockTab>, TSharedRef<STabDrawerButton>>& TabAndButton)
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — []
917 Возвращает IsTabPinned(TabAndButton.Key)
```

<a id="sym-1555521"></a>

## STabSidebar::GetForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 922 · function

```
TSharedPtr<SDockTab> STabSidebar::GetForegroundTab() const
```

AST · строки 922–931

```
924 Объявляет — const int32 Index = OpenedDrawers.FindLastByPredicate( [](const TSharedRef<STabDrawer>& Drawer) { return Drawer->IsOpen() && !Drawer->IsClosing(); });
930 Возвращает Index == INDEX_NONE ? nullptr : TSharedPtr<SDockTab>(OpenedDrawers[Index]->GetTab())
```

<a id="sym-1555522"></a>

## STabSidebar::GetForegroundTab::__anon438d2b0a0902

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 927 · function

```
STabSidebar::GetForegroundTab::__anon438d2b0a0902(const TSharedRef<STabDrawer>& Drawer)
```

Лямбда AST · строки 927–929

```
926 Захват лямбды — []
928 Возвращает Drawer->IsOpen() && !Drawer->IsClosing()
```

<a id="sym-1555523"></a>

## STabSidebar::FindOpenedDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 933 · function

```
TSharedPtr<STabDrawer> STabSidebar::FindOpenedDrawer(TSharedRef<SDockTab> ForTab) const
```

AST · строки 933–942

```
935 Объявляет — const TSharedRef<STabDrawer>* OpenedDrawer = OpenedDrawers.FindByPredicate( [&ForTab](TSharedRef<STabDrawer>& Drawer) { return ForTab == Drawer->GetTab(); });
941 Возвращает OpenedDrawer ? TSharedPtr<STabDrawer>(*OpenedDrawer) : nullptr
```

<a id="sym-1555524"></a>

## STabSidebar::FindOpenedDrawer::__anon438d2b0a0a02

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.cpp, строка 938 · function

```
STabSidebar::FindOpenedDrawer::__anon438d2b0a0a02(TSharedRef<STabDrawer>& Drawer)
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [&ForTab]
939 Возвращает ForTab == Drawer->GetTab()
```

<a id="sym-1555525"></a>

## STabSidebar::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 26 · function

```
STabSidebar::SLATE_BEGIN_ARGS(STabSidebar)
```

AST · строки 26–27

```
27 Пустое тело функции.
```

<a id="sym-1555526"></a>

## STabSidebar::~STabSidebar

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 32 · prototype

```
STabSidebar::~STabSidebar()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555485)

<a id="sym-1555527"></a>

## STabSidebar::Construct

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 34 · prototype

```
void STabSidebar::Construct(const FArguments & InArgs,TSharedRef<SOverlay> InDrawersOverlay)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555486)

<a id="sym-1555528"></a>

## STabSidebar::SetOffset

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 39 · prototype

```
void STabSidebar::SetOffset(float Offset)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555487)

Комментарий исходника

```
Sets an offset for the sidebar from the top of the window
```

<a id="sym-1555529"></a>

## STabSidebar::AddTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 44 · prototype

```
void STabSidebar::AddTab(TSharedRef<SDockTab> Tab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555488)

Комментарий исходника

```
Adds a tab to the sidebar
```

<a id="sym-1555530"></a>

## STabSidebar::RemoveTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 52 · prototype

```
bool STabSidebar::RemoveTab(TSharedRef<SDockTab> TabToRemove)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555489)

Комментарий исходника

```
Removes a tab from the sidebar. Does not restore it to the parent stack

Note it is not sufficient to call this to clean up the tab completely. Call RequestCloseTab on the dock tab to do that.
@return true if the tab was found and removal was successful
```

<a id="sym-1555531"></a>

## STabSidebar::RestoreTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 59 · prototype

```
bool STabSidebar::RestoreTab(TSharedRef<SDockTab> TabToRestore)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555491)

Комментарий исходника

```
Restores a tab to the parent tab stack and removes it from this sidebar

@return true if the tab was found and removal was successful
```

<a id="sym-1555532"></a>

## STabSidebar::ContainsTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 64 · prototype

```
bool STabSidebar::ContainsTab(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555492)

Комментарий исходника

```
@return true if this sidebar contains the provided tab
```

<a id="sym-1555533"></a>

## STabSidebar::GetAllTabIds

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 69 · prototype

```
TArray<FTabId> STabSidebar::GetAllTabIds() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555494)

Комментарий исходника

```
Get all layout identifiers for tabs in this sidebar
```

<a id="sym-1555534"></a>

## STabSidebar::GetAllTabs

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 74 · prototype

```
TArray<TSharedRef<SDockTab>> STabSidebar::GetAllTabs() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555495)

Комментарий исходника

```
Get all tabs in this sidebar
```

<a id="sym-1555535"></a>

## STabSidebar::TryOpenSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 81 · prototype

```
bool STabSidebar::TryOpenSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555496)

Комментарий исходника

```
Attempt to open a drawer in the sidebar for a specified tab

@return true if the passed in tab is contained in this sidebar and was opened
```

<a id="sym-1555536"></a>

## STabSidebar::TryDismissSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 88 · prototype

```
bool STabSidebar::TryDismissSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555498)

Комментарий исходника

```
Attempt to dismiss a drawer in the sidebar for a specified tab

@return true if the passed in tab is contained in this sidebar and was dismissed
```

<a id="sym-1555537"></a>

## STabSidebar::TryToggleSidebarDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 95 · prototype

```
bool STabSidebar::TryToggleSidebarDrawer(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555500)

Комментарий исходника

```
Attempt to toggle a drawer in the sidebar for a specified tab

@return true if the passed in tab is contained in this sidebar and was toggled
```

<a id="sym-1555538"></a>

## STabSidebar::OnTabDrawerButtonPressed

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 97 · prototype

```
void STabSidebar::OnTabDrawerButtonPressed(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555502)

<a id="sym-1555539"></a>

## STabSidebar::OnTabDrawerPinButtonToggled

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 98 · prototype

```
void STabSidebar::OnTabDrawerPinButtonToggled(TSharedRef<SDockTab> ForTab,bool bIsPinned)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555503)

<a id="sym-1555540"></a>

## STabSidebar::OnTabDrawerFocusLost

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 99 · prototype

```
void STabSidebar::OnTabDrawerFocusLost(TSharedRef<STabDrawer> Drawer)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555504)

<a id="sym-1555541"></a>

## STabSidebar::OnTabDrawerClosed

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 100 · prototype

```
void STabSidebar::OnTabDrawerClosed(TSharedRef<STabDrawer> Drawer)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555505)

<a id="sym-1555542"></a>

## STabSidebar::OnTargetDrawerSizeChanged

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 101 · prototype

```
void STabSidebar::OnTargetDrawerSizeChanged(TSharedRef<STabDrawer> Drawer,float NewSize)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555506)

<a id="sym-1555543"></a>

## STabSidebar::OnGetTabDrawerContextMenuWidget

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 103 · prototype

```
TSharedRef<SWidget> STabSidebar::OnGetTabDrawerContextMenuWidget(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555507)

<a id="sym-1555544"></a>

## STabSidebar::OnRestoreTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 104 · prototype

```
void STabSidebar::OnRestoreTab(TSharedRef<SDockTab> TabToRestore)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555508)

<a id="sym-1555545"></a>

## STabSidebar::OnCloseTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 105 · prototype

```
void STabSidebar::OnCloseTab(TSharedRef<SDockTab> TabToClose)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555509)

<a id="sym-1555546"></a>

## STabSidebar::RemoveDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 111 · prototype

```
void STabSidebar::RemoveDrawer(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555510)

Комментарий исходника

```
Removes a single drawer for a specified tab from this sidebar
Removal is done instantly not waiting for any close animation
```

<a id="sym-1555547"></a>

## STabSidebar::RemoveAllDrawers

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 116 · prototype

```
void STabSidebar::RemoveAllDrawers()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555511)

Комментарий исходника

```
Removes all drawers instantly (including drawers for pinned tabs)
```

<a id="sym-1555548"></a>

## STabSidebar::OnOpenPendingDrawerTimer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 118 · prototype

```
EActiveTimerReturnType STabSidebar::OnOpenPendingDrawerTimer(double CurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555512)

<a id="sym-1555549"></a>

## STabSidebar::OpenDrawerNextFrame

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 119 · prototype

```
void STabSidebar::OpenDrawerNextFrame(TSharedRef<SDockTab> ForTab,bool bAnimateOpen)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555513)

<a id="sym-1555550"></a>

## STabSidebar::OpenDrawerInternal

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 120 · prototype

```
void STabSidebar::OpenDrawerInternal(TSharedRef<SDockTab> ForTab,bool bAnimateOpen)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555514)

<a id="sym-1555551"></a>

## STabSidebar::CloseDrawerInternal

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 121 · prototype

```
void STabSidebar::CloseDrawerInternal(TSharedRef<SDockTab> ForTab)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555516)

<a id="sym-1555552"></a>

## STabSidebar::SummonPinnedTabIfNothingOpened

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 127 · prototype

```
void STabSidebar::SummonPinnedTabIfNothingOpened()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555517)

Комментарий исходника

```
Reopens the pinned tab only if there are no other open drawers;
this should be used to bring pinned tabs back after other tabs lose focus/are closed
```

<a id="sym-1555553"></a>

## STabSidebar::UpdateDrawerAppearance

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 132 · prototype

```
void STabSidebar::UpdateDrawerAppearance()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555518)

Комментарий исходника

```
Updates the appearance of open drawers
```

<a id="sym-1555554"></a>

## STabSidebar::FindFirstPinnedTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 137 · prototype

```
TSharedPtr<SDockTab> STabSidebar::FindFirstPinnedTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555519)

Комментарий исходника

```
Returns the first tab in this sidebar that is marked pinned
```

<a id="sym-1555555"></a>

## STabSidebar::GetForegroundTab

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 143 · prototype

```
TSharedPtr<SDockTab> STabSidebar::GetForegroundTab() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555521)

Комментарий исходника

```
Returns the tab for the last-opened drawer that is still open,
excluding any drawers that are in the process of closing
```

<a id="sym-1555556"></a>

## STabSidebar::FindOpenedDrawer

Source/Runtime/Slate/Private/Framework/Docking/STabSidebar.h, строка 148 · prototype

```
TSharedPtr<STabDrawer> STabSidebar::FindOpenedDrawer(TSharedRef<SDockTab> ForTab) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555523)

Комментарий исходника

```
Returns the drawer for the given tab if it's open
```

<a id="sym-1555557"></a>

## FTabCommands::RegisterCommands

Source/Runtime/Slate/Private/Framework/Docking/TabCommands.cpp, строка 7 · function

```
void FTabCommands::RegisterCommands()
```

AST с фрагментами · строки 7–12

```
9 Вызывает UI_COMMAND(CloseMajorTab, "Close Major Tab", "Closes the focused major tab", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::W))
10 Вызывает UI_COMMAND(CloseMinorTab, "Close Minor Tab", "Closes the current window's active minor tab", EUserInterfaceActionType::Button, FInputChord())
11 Вызывает UI_COMMAND(CloseFocusedTab, "Close Focused Tab", "Closes the focused tab, prioritizing minor tabs over major tabs", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-1555558"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTabManager,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1555559"></a>

## StringFromTabState

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 45 · function

```
FString StringFromTabState(ETabState::Type TabState)
```

AST · строки 45–58

```
47 Выбор ветви — switch (TabState)
49   Ветка ETabState::OpenedTab
50     Возвращает UE_TABMANAGER_OPENED_TAB_STRING
51   Ветка ETabState::ClosedTab
52     Возвращает UE_TABMANAGER_CLOSED_TAB_STRING
53   Ветка ETabState::SidebarTab
54     Возвращает UE_TABMANAGER_SIDEBAR_TAB_STRING
55   Ветка default
56     Возвращает UE_TABMANAGER_INVALID_TAB_STRING
```

<a id="sym-1555560"></a>

## StringFromSidebarLocation

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 60 · function

```
FString StringFromSidebarLocation(ESidebarLocation Location)
```

AST · строки 60–71

```
62 Выбор ветви — switch (Location)
64   Ветка ESidebarLocation::Left
65     Возвращает TEXT("Left")
66   Ветка ESidebarLocation::Right
67     Возвращает TEXT("Right")
68   Ветка default
69     Возвращает TEXT("None")
```

<a id="sym-1555561"></a>

## SidebarLocationFromString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 73 · function

```
ESidebarLocation SidebarLocationFromString(const FString & AsString)
```

AST · строки 73–87

```
75 Если (AsString == TEXT("Left"))
77   Возвращает ESidebarLocation::Left
79 Иначе
79   Если (AsString == TEXT("Right"))
81     Возвращает ESidebarLocation::Right
83   Иначе
85     Возвращает ESidebarLocation::None
```

<a id="sym-1555562"></a>

## TabStateFromString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 89 · function

```
ETabState::Type TabStateFromString(const FString & AsString)
```

AST · строки 89–112

```
91 Если (AsString == UE_TABMANAGER_OPENED_TAB_STRING)
93   Возвращает ETabState::OpenedTab
95 Иначе
95   Если (AsString == UE_TABMANAGER_CLOSED_TAB_STRING)
97     Возвращает ETabState::ClosedTab
99   Иначе
99     Если (AsString == UE_TABMANAGER_INVALID_TAB_STRING)
101       Возвращает ETabState::InvalidTab
103     Иначе
103       Если (AsString == UE_TABMANAGER_SIDEBAR_TAB_STRING)
105         Возвращает ETabState::SidebarTab
107       Иначе
109         Вызывает ensureMsgf(false, TEXT("Invalid tab state."))
110         Возвращает ETabState::OpenedTab
```

<a id="sym-1555563"></a>

## UE::Slate::Private::GetTabManagerTopWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 116 · function

```
TSharedRef<SWindow> UE::Slate::Private::GetTabManagerTopWindow(const TSharedRef<SWindow> & InWindow)
```

AST с фрагментами · строки 116–138

```
118 Объявляет — TSharedRef<SWindow> TopLevelWindow = InWindow;
120 Объявляет — EWindowType WindowType = TopLevelWindow->GetType();
121 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS while (!(WindowType == EWindowType::Normal || WindowType == EWindowType::GameWindow))
123 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // The window might be a menu or a tooltip if this the case check the parent window instead if (TSharedPtr<SWindow> ParentWindow = TopLevelWindow->GetParentWindow()) { TopLevelWindow = ParentWindow.ToSharedRef(); } else { break; } WindowType = TopLevelWindow->GetType()
```

<a id="sym-1555564"></a>

## FTabManager::FLiveTabSearch::FLiveTabSearch

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 145 · function

```
FTabManager::FLiveTabSearch::FLiveTabSearch(FName InSearchForTabId)
```

Границы Ctags · строки 145–148

```
147 Пустое тело функции.
```

<a id="sym-1555565"></a>

## FTabManager::FLiveTabSearch::Search

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 150 · function

```
TSharedPtr<SDockTab> FTabManager::FLiveTabSearch::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

Границы Ctags · строки 150–160

```
152 Если ( SearchForTabId != NAME_None )
154   Возвращает Manager.FindExistingLiveTab(FTabId(SearchForTabId))
156 Иначе
158   Возвращает Manager.FindExistingLiveTab(FTabId(PlaceholderId))
```

<a id="sym-1555566"></a>

## FTabManager::FRequireClosedTab::Search

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 162 · function

```
TSharedPtr<SDockTab> FTabManager::FRequireClosedTab::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

Границы Ctags · строки 162–165

```
164 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1555567"></a>

## FTabManager::FLastMajorOrNomadTab::FLastMajorOrNomadTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 167 · function

```
FTabManager::FLastMajorOrNomadTab::FLastMajorOrNomadTab(FName InFallbackTabId)
```

Границы Ctags · строки 167–170

```
169 Пустое тело функции.
```

<a id="sym-1555568"></a>

## FTabManager::FLastMajorOrNomadTab::Search

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 172 · function

```
TSharedPtr<SDockTab> FTabManager::FLastMajorOrNomadTab::Search(const FTabManager & Manager,FName PlaceholderId,const TSharedRef<SDockTab> & UnmanagedTab) const
```

Границы Ctags · строки 172–185

```
174 Объявляет — TSharedPtr<SDockTab> FoundTab;
175 Если ( UnmanagedTab->GetTabRole() == ETabRole::MajorTab )
177   Записывает в FoundTab значение Manager.FindLastTabInWindow(Manager.LastMajorDockWindow.Pin())
178   Если ( !FoundTab.IsValid() && FallbackTabId != NAME_None )
180     Записывает в FoundTab значение Manager.FindExistingLiveTab(FTabId(FallbackTabId))
184 Возвращает FoundTab
```

<a id="sym-1555569"></a>

## FTabManager::FLayout::NewFromString_Helper

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 190 · function

```
TSharedRef<FTabManager::FLayoutNode> FTabManager::FLayout::NewFromString_Helper(TSharedPtr<FJsonObject> JsonObject)
```

Границы Ctags · строки 190–389

```
192 Операция — struct local { static FTabManager::FArea::EWindowPlacementInternal PlacementFromString( const FString& AsString ) { if (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_NoWindow)) { return FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow; } else if (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_Automatic)) { return FTabManager::FArea::EWindowPlacementInternal::Placement_Automatic; } else if (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_Specified)) { return FTabManager::FArea::EWindowPlacementInternal::Placement_Specified; } else if (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_ParentSpecified)) { return FTabManager::FArea::EWindowPlacementInternal::Placement_ParentSpecified; } else { ensureMsgf(false, TEXT("Invalid placement mode.")); return FTabManager::FArea::EWindowPlacementInternal::Placement_Automatic; } } static EOrientation OrientationFromString( const FString& AsString ) { static const FString Orient_Horizontal_Str = "Orient_Horizontal"; static const FString Orient_Vertical_Str = "Orient_Vertical"; if (AsString == Orient_Horizontal_Str) { return Orient_Horizontal; } else if (AsString == Orient_Vertical_Str) { return Orient_Vertical; } else { ensureMsgf(false, TEXT("Invalid orientation.")); return Orient_Horizontal; } } }
242 Объявляет — const FString NodeType = JsonObject->GetStringField(TEXT("Type"));
243 Если (NodeType == TEXT("Area"))
245   Объявляет — TSharedPtr<FTabManager::FArea> NewArea;
247   Объявляет — FTabManager::FArea::EWindowPlacementInternal WindowPlacement = local::PlacementFromString( JsonObject->GetStringField(TEXT("WindowPlacement")) );
248   Выбор ветви — switch( WindowPlacement )
250     Ветка default
251     Ветка FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow
253       Записывает в NewArea значение FTabManager::NewPrimaryArea()
255       Выходит из ближайшего цикла или switch — break;
257     Ветка FTabManager::FArea::EWindowPlacementInternal::Placement_Automatic
259       Объявляет — FVector2D WindowSize;
261       Записывает в WindowSize.X значение (float)JsonObject->GetNumberField( TEXT("WindowSize_X") )
262       Записывает в WindowSize.Y значение (float)JsonObject->GetNumberField( TEXT("WindowSize_Y") )
264       Записывает в NewArea значение FTabManager::NewArea( WindowSize )
266       Выходит из ближайшего цикла или switch — break;
268     Ветка FTabManager::FArea::EWindowPlacementInternal::Placement_ParentSpecified
269     Ветка FTabManager::FArea::EWindowPlacementInternal::Placement_Specified
271       Объявляет — FVector2D WindowPosition = FVector2D::ZeroVector;
272       Объявляет — FVector2D WindowSize;
274       Записывает в WindowPosition.X значение (float)JsonObject->GetNumberField( TEXT("WindowPosition_X") )
275       Записывает в WindowPosition.Y значение (float)JsonObject->GetNumberField( TEXT("WindowPosition_Y") )
277       Записывает в WindowSize.X значение (float)JsonObject->GetNumberField( TEXT("WindowSize_X") )
278       Записывает в WindowSize.Y значение (float)JsonObject->GetNumberField( TEXT("WindowSize_Y") )
280       Объявляет — bool bIsMaximized = JsonObject->GetBoolField(TEXT("bIsMaximized"));
282       Записывает в NewArea значение FTabManager::NewArea( WindowSize )
283       Вызывает NewArea->SetWindow( WindowPosition, bIsMaximized )
285       Если (WindowPlacement == FTabManager::FArea::EWindowPlacementInternal::Placement_ParentSpecified)
287         Записывает в NewArea->WindowPlacement значение FTabManager::FArea::EWindowPlacementInternal::Placement_ParentSpecified
290       Выходит из ближайшего цикла или switch — break;
293   Вызывает NewArea->SetSizeCoefficient((float)JsonObject->GetNumberField( TEXT("SizeCoefficient") ) )
294   Вызывает NewArea->SetOrientation( local::OrientationFromString( JsonObject->GetStringField(TEXT("Orientation")) ) )
298   Объявляет — FString ActivePanelDrawerTabType;
299   Если (JsonObject->TryGetStringField(TEXT("ActivePanelDrawerTab"), ActivePanelDrawerTabType))
301     Объявляет — FPanelDrawerTab ActivePanelDrawerTab;
302     Записывает в ActivePanelDrawerTab.TabId значение FTabId(*ActivePanelDrawerTabType)
303     Записывает в ActivePanelDrawerTab.Size.MainContentCoefficient значение JsonObject->GetNumberField(TEXT("MainContentCoefficient"))
304     Записывает в ActivePanelDrawerTab.Size.PanelDrawerCoefficient значение JsonObject->GetNumberField(TEXT("PanelDrawerCoefficient"))
305     Вызывает NewArea->SetPanelDrawerActiveTab(MoveTemp(ActivePanelDrawerTab))
308   Объявляет — const TArray<TSharedPtr<FJsonValue>>* InactivePanelDrawerTabsPtr = nullptr;
309   Если (JsonObject->TryGetArrayField(TEXT("InactivePanelDrawerTabs"), InactivePanelDrawerTabsPtr))
311     Перебор — for (const TSharedPtr<FJsonValue>& PanelDrawerTabJsonValue : *InactivePanelDrawerTabsPtr)
313       Объявляет — TSharedPtr<FJsonObject> PanelDrawerTabJson = PanelDrawerTabJsonValue->AsObject();
314       Объявляет — FPanelDrawerTab PanelDrawerTab;
315       Записывает в PanelDrawerTab.TabId значение FTabId(*PanelDrawerTabJson->GetStringField(TEXT("TabId")))
316       Записывает в PanelDrawerTab.Size.MainContentCoefficient значение PanelDrawerTabJson->GetNumberField(TEXT("MainContentCoefficient"))
317       Записывает в PanelDrawerTab.Size.PanelDrawerCoefficient значение PanelDrawerTabJson->GetNumberField(TEXT("PanelDrawerCoefficient"))
318       Вызывает NewArea->AddPanelDrawerInactiveTab(MoveTemp(PanelDrawerTab))
323   Объявляет — TArray< TSharedPtr<FJsonValue> > ChildNodeValues = JsonObject->GetArrayField(TEXT("nodes"));
324   Цикл — for( int32 ChildIndex=0; ChildIndex < ChildNodeValues.Num(); ++ChildIndex )
326     Вызывает NewArea->Split( NewFromString_Helper( ChildNodeValues[ChildIndex]->AsObject() ) )
329   Возвращает NewArea.ToSharedRef()
331 Иначе
331   Если ( NodeType == TEXT("Splitter") )
333     Объявляет — TSharedRef<FTabManager::FSplitter> NewSplitter = FTabManager::NewSplitter();
334     Вызывает NewSplitter->SetSizeCoefficient((float)JsonObject->GetNumberField(TEXT("SizeCoefficient")) )
335     Вызывает NewSplitter->SetOrientation( local::OrientationFromString( JsonObject->GetStringField(TEXT("Orientation")) ) )
336     Объявляет — TArray< TSharedPtr<FJsonValue> > ChildNodeValues = JsonObject->GetArrayField(TEXT("nodes"));
337     Цикл — for( int32 ChildIndex=0; ChildIndex < ChildNodeValues.Num(); ++ChildIndex )
339       Вызывает NewSplitter->Split( NewFromString_Helper( ChildNodeValues[ChildIndex]->AsObject() ) )
341     Возвращает NewSplitter
343   Иначе
343     Если ( NodeType == TEXT("Stack") )
345       Объявляет — TSharedRef<FTabManager::FStack> NewStack = FTabManager::NewStack();
346       Вызывает NewStack->SetSizeCoefficient((float)JsonObject->GetNumberField(TEXT("SizeCoefficient")) )
347       Вызывает NewStack->SetHideTabWell( JsonObject->GetBoolField(TEXT("HideTabWell")) )
349       Объявляет — double MinSize = 0.0;
350       Если (JsonObject->TryGetNumberField(TEXT("MinSize"), MinSize))
352         Вызывает NewStack->SetMinSize((float)MinSize)
356       Если (JsonObject->HasField(TEXT("ForegroundTab")))
358         Объявляет — FName TabId = FName( *JsonObject->GetStringField(TEXT("ForegroundTab")) );
359         Записывает в TabId значение FGlobalTabmanager::Get()->GetTabTypeForPotentiallyLegacyTab(TabId)
360         Вызывает NewStack->SetForegroundTab( FTabId(TabId) )
363       Объявляет — TArray< TSharedPtr<FJsonValue> > TabsAsJson = JsonObject->GetArrayField( TEXT("Tabs") );
364       Цикл — for (int32 TabIndex=0; TabIndex < TabsAsJson.Num(); ++TabIndex)
366         Объявляет — TSharedPtr<FJsonObject> TabAsJson = TabsAsJson[TabIndex]->AsObject();
367         Объявляет — FName TabId = FName( *TabAsJson->GetStringField(TEXT("TabId")) );
368         Записывает в TabId значение FGlobalTabmanager::Get()->GetTabTypeForPotentiallyLegacyTab(TabId)
370         Объявляет — FString SidebarLocation;
371         Объявляет — float SidebarSizeCoefficient = .15f;
372         Объявляет — bool bPinnedInSidebar = false;
373         Если (TabAsJson->TryGetStringField(TEXT("SidebarLocation"), SidebarLocation))
375           Вызывает TabAsJson->TryGetNumberField(TEXT("SidebarCoeff"), SidebarSizeCoefficient)
376           Вызывает TabAsJson->TryGetBoolField(TEXT("SidebarPinned"), bPinnedInSidebar)
380         Вызывает NewStack->AddTab(TabId, TabStateFromString( TabAsJson->GetStringField(TEXT("TabState"))), SidebarLocationFromString(SidebarLocation), SidebarSizeCoefficient, bPinnedInSidebar)
382       Возвращает NewStack
384     Иначе
386       Вызывает ensureMsgf(false, TEXT("Unrecognized node type."))
387       Возвращает FTabManager::NewArea(FTabManager::FallbackWindowSize)
```

<a id="sym-1555570"></a>

## FTabManager::FLayout::NewFromString_Helper::local::PlacementFromString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 194 · function

```
FTabManager::FArea::EWindowPlacementInternal FTabManager::FLayout::NewFromString_Helper::local::PlacementFromString(const FString & AsString)
```

AST · строки 194–217

```
196 Если (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_NoWindow))
198   Возвращает FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow
200 Иначе
200   Если (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_Automatic))
202     Возвращает FTabManager::FArea::EWindowPlacementInternal::Placement_Automatic
204   Иначе
204     Если (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_Specified))
206       Возвращает FTabManager::FArea::EWindowPlacementInternal::Placement_Specified
208     Иначе
208       Если (AsString == GET_ENUMERATOR_NAME_STRING_VIEW_CHECKED(FTabManager::FArea::EWindowPlacementInternal, Placement_ParentSpecified))
210         Возвращает FTabManager::FArea::EWindowPlacementInternal::Placement_ParentSpecified
212       Иначе
214         Вызывает ensureMsgf(false, TEXT("Invalid placement mode."))
215         Возвращает FTabManager::FArea::EWindowPlacementInternal::Placement_Automatic
```

<a id="sym-1555571"></a>

## FTabManager::FLayout::NewFromString_Helper::local::OrientationFromString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 219 · function

```
EOrientation FTabManager::FLayout::NewFromString_Helper::local::OrientationFromString(const FString & AsString)
```

AST · строки 219–238

```
221 Объявляет — static const FString Orient_Horizontal_Str = "Orient_Horizontal";
222 Объявляет — static const FString Orient_Vertical_Str = "Orient_Vertical";
224 Если (AsString == Orient_Horizontal_Str)
226   Возвращает Orient_Horizontal
228 Иначе
228   Если (AsString == Orient_Vertical_Str)
230     Возвращает Orient_Vertical
232   Иначе
234     Вызывает ensureMsgf(false, TEXT("Invalid orientation."))
235     Возвращает Orient_Horizontal
```

<a id="sym-1555572"></a>

## FTabManager::FLayout::NewFromString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 391 · function

```
TSharedPtr<FTabManager::FLayout> FTabManager::FLayout::NewFromString(const FString & LayoutAsText)
```

Границы Ctags · строки 391–402

```
393 Объявляет — TSharedPtr<FJsonObject> JsonObject;
395 Объявляет — TSharedRef< TJsonReader<> > Reader = TJsonReaderFactory<>::Create( LayoutAsText );
396 Если (FJsonSerializer::Deserialize( Reader, JsonObject ))
398   Возвращает NewFromJson( JsonObject )
401 Возвращает TSharedPtr<FTabManager::FLayout>()
```

<a id="sym-1555573"></a>

## FTabManager::FLayout::NewFromJson

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 404 · function

```
TSharedPtr<FTabManager::FLayout> FTabManager::FLayout::NewFromJson(const TSharedPtr<FJsonObject> & LayoutAsJson)
```

Границы Ctags · строки 404–427

```
406 Если (!LayoutAsJson.IsValid())
408   Возвращает TSharedPtr<FTabManager::FLayout>()
411 Объявляет — const FString LayoutName = LayoutAsJson->GetStringField(TEXT("Name"));
412 Объявляет — TSharedRef<FTabManager::FLayout> NewLayout = FTabManager::NewLayout( *LayoutName );
413 Объявляет — int32 PrimaryAreaIndex = FMath::TruncToInt((float)LayoutAsJson->GetNumberField(TEXT("PrimaryAreaIndex")) );
415 Объявляет — TArray< TSharedPtr<FJsonValue> > Areas = LayoutAsJson->GetArrayField(TEXT("Areas"));
416 Цикл — for(int32 AreaIndex=0; AreaIndex < Areas.Num(); ++AreaIndex)
418   Объявляет — TSharedRef<FTabManager::FArea> NewArea = StaticCastSharedRef<FTabManager::FArea>( NewFromString_Helper( Areas[AreaIndex]->AsObject() ) );
419   Вызывает NewLayout->AddArea( NewArea )
420   Если (AreaIndex == PrimaryAreaIndex)
422     Записывает в NewLayout->PrimaryArea значение NewArea
426 Возвращает NewLayout
```

<a id="sym-1555574"></a>

## FTabManager::FLayout::GetLayoutName

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 429 · function

```
FName FTabManager::FLayout::GetLayoutName() const
```

Границы Ctags · строки 429–432

```
431 Возвращает LayoutName
```

<a id="sym-1555575"></a>

## FTabManager::FLayout::ToJson

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 434 · function

```
TSharedRef<FJsonObject> FTabManager::FLayout::ToJson() const
```

Границы Ctags · строки 434–454

```
436 Объявляет — TSharedRef<FJsonObject> LayoutJson = MakeShareable( new FJsonObject() );
437 Вызывает LayoutJson->SetStringField( TEXT("Type"), TEXT("Layout") )
438 Вызывает LayoutJson->SetStringField( TEXT("Name"), LayoutName.ToString() )
440 Вызывает LayoutJson->SetNumberField( TEXT("PrimaryAreaIndex"), INDEX_NONE )
442 Объявляет — TArray< TSharedPtr<FJsonValue> > AreasAsJson;
443 Цикл — for ( int32 AreaIndex=0; AreaIndex < Areas.Num(); ++AreaIndex )
445   Если (PrimaryArea.Pin() == Areas[AreaIndex])
447     Вызывает LayoutJson->SetNumberField( TEXT("PrimaryAreaIndex"), AreaIndex )
449   Вызывает AreasAsJson.Add( MakeShareable( new FJsonValueObject( PersistToString_Helper( Areas[AreaIndex] ) ) ) )
451 Вызывает LayoutJson->SetArrayField( TEXT("Areas"), AreasAsJson )
453 Возвращает LayoutJson
```

<a id="sym-1555576"></a>

## FTabManager::FLayout::ToString

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 456 · function

```
FString FTabManager::FLayout::ToString() const
```

Границы Ctags · строки 456–468

```
458 Объявляет — TSharedRef<FJsonObject> LayoutJson = this->ToJson();
460 Объявляет — FString LayoutAsString;
461 Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create( &LayoutAsString );
462 Если (!FJsonSerializer::Serialize(LayoutJson, Writer))
464   Вызывает UE_LOGF(LogSlate, Error, "Failed save layout as Json string: %ls", *GetLayoutName().ToString())
467 Возвращает LayoutAsString
```

<a id="sym-1555577"></a>

## FTabManager::FLayout::PersistToString_Helper

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 471 · function

```
TSharedRef<FJsonObject> FTabManager::FLayout::PersistToString_Helper(const TSharedRef<FLayoutNode> & NodeToPersist)
```

Границы Ctags · строки 471–599

```
473 Объявляет — TSharedRef<FJsonObject> JsonObj = MakeShareable(new FJsonObject());
475 Объявляет — TSharedPtr<FTabManager::FStack> NodeAsStack = NodeToPersist->AsStack();
476 Объявляет — TSharedPtr<FTabManager::FSplitter> NodeAsSplitter = NodeToPersist->AsSplitter();
477 Объявляет — TSharedPtr<FTabManager::FArea> NodeAsArea = NodeToPersist->AsArea();
480 Вызывает JsonObj->SetNumberField( TEXT("SizeCoefficient"), NodeToPersist->SizeCoefficient )
482 Если ( NodeAsArea.IsValid() )
484   Вызывает JsonObj->SetStringField( TEXT("Type"), TEXT("Area") )
485   Вызывает JsonObj->SetStringField( TEXT("Orientation"), (NodeAsArea->GetOrientation() == Orient_Horizontal) ? TEXT("Orient_Horizontal") : TEXT("Orient_Vertical") )
487   Если ( NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_Automatic )
489     Вызывает JsonObj->SetStringField( TEXT("WindowPlacement"), GET_ENUMERATOR_NAME_STRING_CHECKED(FArea::EWindowPlacementInternal, Placement_Automatic) )
490     Вызывает JsonObj->SetNumberField( TEXT("WindowSize_X"), NodeAsArea->UnscaledWindowSize.X )
491     Вызывает JsonObj->SetNumberField( TEXT("WindowSize_Y"), NodeAsArea->UnscaledWindowSize.Y )
493   Иначе
493     Если (NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_NoWindow)
495       Вызывает JsonObj->SetStringField( TEXT("WindowPlacement"), GET_ENUMERATOR_NAME_STRING_CHECKED(FArea::EWindowPlacementInternal, Placement_NoWindow) )
497     Иначе
497       Если ( NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_Specified || NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_ParentSpecified )
500         Если (NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_Specified)
502           Вызывает JsonObj->SetStringField(TEXT("WindowPlacement"), GET_ENUMERATOR_NAME_STRING_CHECKED(FArea::EWindowPlacementInternal, Placement_Specified) )
504         Иначе
506           Вызывает JsonObj->SetStringField(TEXT("WindowPlacement"), GET_ENUMERATOR_NAME_STRING_CHECKED(FArea::EWindowPlacementInternal, Placement_ParentSpecified) )
509         Вызывает JsonObj->SetNumberField( TEXT("WindowPosition_X"), NodeAsArea->UnscaledWindowPosition.X )
510         Вызывает JsonObj->SetNumberField( TEXT("WindowPosition_Y"), NodeAsArea->UnscaledWindowPosition.Y )
511         Вызывает JsonObj->SetNumberField( TEXT("WindowSize_X"), NodeAsArea->UnscaledWindowSize.X )
512         Вызывает JsonObj->SetNumberField( TEXT("WindowSize_Y"), NodeAsArea->UnscaledWindowSize.Y )
513         Вызывает JsonObj->SetBoolField( TEXT("bIsMaximized"), NodeAsArea->bIsMaximized )
516   Если (!NodeAsArea->ActivePanelDrawerTab.TabId.TabType.IsNone())
518     Вызывает JsonObj->SetStringField(TEXT("ActivePanelDrawerTab"), NodeAsArea->ActivePanelDrawerTab.TabId.ToString())
519     Вызывает JsonObj->SetNumberField(TEXT("MainContentCoefficient"), NodeAsArea->ActivePanelDrawerTab.Size.MainContentCoefficient)
520     Вызывает JsonObj->SetNumberField(TEXT("PanelDrawerCoefficient"), NodeAsArea->ActivePanelDrawerTab.Size.PanelDrawerCoefficient)
523   Объявляет — TArray<TSharedPtr<FJsonValue>> InactivePanelDrawerTabs;
524   Перебор — for (const FPanelDrawerTab& PanelDrawerTab : NodeAsArea->InactivePanelDrawerTabs)
526     Объявляет — TSharedRef<FJsonObject> PanelDrawerTabJson = MakeShared<FJsonObject>();
527     Вызывает PanelDrawerTabJson->SetStringField(TEXT("TabId"), PanelDrawerTab.TabId.ToString())
528     Вызывает PanelDrawerTabJson->SetNumberField(TEXT("MainContentCoefficient"), PanelDrawerTab.Size.MainContentCoefficient)
529     Вызывает PanelDrawerTabJson->SetNumberField(TEXT("PanelDrawerCoefficient"), PanelDrawerTab.Size.PanelDrawerCoefficient)
530     Вызывает InactivePanelDrawerTabs.Add(MakeShared<FJsonValueObject>(MoveTemp(PanelDrawerTabJson)))
533   Если (!InactivePanelDrawerTabs.IsEmpty())
535     Вызывает JsonObj->SetArrayField(TEXT("InactivePanelDrawerTabs"), InactivePanelDrawerTabs)
538   Объявляет — TArray< TSharedPtr<FJsonValue> > Nodes;
539   Перебор — for ( const TSharedRef<FLayoutNode>& ChildNode : NodeAsArea->GetChildNodes() )
541     Вызывает Nodes.Add( MakeShareable( new FJsonValueObject( PersistToString_Helper( ChildNode ) ) ) )
543   Вызывает JsonObj->SetArrayField( TEXT("Nodes"), Nodes )
545 Иначе
545   Если ( NodeAsSplitter.IsValid() )
547     Вызывает JsonObj->SetStringField( TEXT("Type"), TEXT("Splitter") )
548     Вызывает JsonObj->SetStringField( TEXT("Orientation"), (NodeAsSplitter->GetOrientation() == Orient_Horizontal) ? TEXT("Orient_Horizontal") : TEXT("Orient_Vertical") )
550     Объявляет — TArray< TSharedPtr<FJsonValue> > Nodes;
551     Перебор — for ( const TSharedRef<FLayoutNode>& ChildNode : NodeAsSplitter->GetChildNodes() )
553       Вызывает Nodes.Add( MakeShareable( new FJsonValueObject( PersistToString_Helper( ChildNode ) ) ) )
555     Вызывает JsonObj->SetArrayField( TEXT("Nodes"), Nodes )
557   Иначе
557     Если ( NodeAsStack.IsValid() )
559       Вызывает JsonObj->SetStringField( TEXT("Type"), TEXT("Stack") )
560       Вызывает JsonObj->SetBoolField( TEXT("HideTabWell"), NodeAsStack->bHideTabWell )
561       Если (NodeAsStack->MinSize != 0.f)
563         Вызывает JsonObj->SetNumberField( TEXT("MinSize"), NodeAsStack->MinSize )
566       Если (NodeAsStack->ForegroundTabId.ShouldSaveLayout())
568         Вызывает JsonObj->SetStringField(TEXT("ForegroundTab"), NodeAsStack->ForegroundTabId.ToString())
572       Объявляет — TArray< TSharedPtr<FJsonValue> > TabsAsJson;
573       Перебор — for(const FTab& Tab : NodeAsStack->Tabs)
575         Если (Tab.TabId.ShouldSaveLayout())
577           Объявляет — TSharedRef<FJsonObject> TabAsJson = MakeShareable( new FJsonObject() );
578           Вызывает TabAsJson->SetStringField( TEXT("TabId"), Tab.TabId.ToString() )
579           Вызывает TabAsJson->SetStringField(TEXT("TabState"), StringFromTabState(Tab.TabState))
581           Если (Tab.TabState == ETabState::SidebarTab && Tab.SidebarLocation != ESidebarLocation::None)
583             Вызывает TabAsJson->SetStringField(TEXT("SidebarLocation"), StringFromSidebarLocation(Tab.SidebarLocation))
584             Вызывает TabAsJson->SetNumberField(TEXT("SidebarCoeff"), Tab.SidebarSizeCoefficient)
585             Вызывает TabAsJson->SetBoolField(TEXT("SidebarPinned"), Tab.bPinnedInSidebar)
588           Вызывает TabsAsJson.Add( MakeShareable( new FJsonValueObject(TabAsJson) ) )
591       Вызывает JsonObj->SetArrayField( TEXT("Tabs"), TabsAsJson )
593     Иначе
595       Вызывает ensureMsgf( false, TEXT("Unable to persist layout node of unknown type.") )
598 Возвращает JsonObj
```

<a id="sym-1555578"></a>

## FTabManager::FLayout::ProcessExtensions

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 601 · function

```
void FTabManager::FLayout::ProcessExtensions(const FLayoutExtender & Extender)
```

Границы Ctags · строки 601–761

```
604 Перебор — for (TSharedRef<FTabManager::FArea>& Area : Areas)
606   Вызывает Extender.ExtendAreaRecursive(Area)
609 Операция — struct FTabInformation { FTabInformation(FTabManager::FLayout& Layout) { for (TSharedRef<FTabManager::FArea>& Area : Layout.Areas) { Gather(*Area); } } void Gather(FTabManager::FSplitter& Splitter) { for (TSharedRef<FTabManager::FLayoutNode>& Child : Splitter.ChildNodes) { TSharedPtr<FTabManager::FStack> Stack = Child->AsStack(); if (Stack.IsValid()) { StackToParentSplitterMap.Add(Stack.Get(), &Splitter); AllStacks.Add(Stack.Get()); for (FTabManager::FTab& Tab : Stack->Tabs) { AllDefinedTabs.Add(Tab.TabId); } continue; } TSharedPtr<FTabManager::FSplitter> ChildSplitter = Child->AsSplitter(); if (ChildSplitter.IsValid()) { Gather(*ChildSplitter); continue; } TSharedPtr<FTabManager::FArea> Area = Child->AsArea(); if (Area.IsValid()) { Gather(*Area); continue; } } } bool Contains(FTabId TabId) const { return AllDefinedTabs.Contains(TabId); } TMap<FTabManager::FStack*, FTabManager::FSplitter*> StackToParentSplitterMap; TArray<FTabManager::FStack*> AllStacks; TSet<FTabId> AllDefinedTabs; }
663 Объявляет — FTabInformation AllTabs(*this);
665 Объявляет — TArray<FTab, TInlineAllocator<1>> ExtendedTabs;
667 Перебор — for (FTabManager::FStack* Stack : AllTabs.AllStacks)
670   Вызывает Extender.FindStackExtensions(Stack->GetExtensionId(), ELayoutExtensionPosition::Before, ExtendedTabs)
671   Объявляет — int32 InsertedTabIndex = 0;
672   Перебор — for (FTab& NewTab : ExtendedTabs)
674     Если (!AllTabs.Contains(NewTab.TabId))
676       Вызывает Stack->Tabs.Insert(NewTab, InsertedTabIndex++)
681   Объявляет — FSplitter* ParentSplitter = AllTabs.StackToParentSplitterMap.FindRef(Stack);
682   Цикл — for (int32 TabIndex = 0; TabIndex < Stack->Tabs.Num();)
684     Объявляет — FTabId TabId = Stack->Tabs[TabIndex].TabId;
686     Вызывает Extender.FindTabExtensions(TabId, ELayoutExtensionPosition::Before, ExtendedTabs)
687     Перебор — for (FTab& NewTab : ExtendedTabs)
689       Если (!AllTabs.Contains(NewTab.TabId))
691         Вызывает Stack->Tabs.Insert(NewTab, TabIndex++)
695     Операция — ++TabIndex
697     Вызывает Extender.FindTabExtensions(TabId, ELayoutExtensionPosition::After, ExtendedTabs)
698     Перебор — for (FTab& NewTab : ExtendedTabs)
700       Если (!AllTabs.Contains(NewTab.TabId))
702         Вызывает Stack->Tabs.Insert(NewTab, TabIndex++)
707     Если (ParentSplitter)
709       Вызывает Extender.FindTabExtensions(TabId, ELayoutExtensionPosition::Below, ExtendedTabs)
710       Если (ExtendedTabs.Num())
712         Перебор — for (FTab& NewTab : ExtendedTabs)
714           Если (!AllTabs.Contains(NewTab.TabId))
716             Вызывает ParentSplitter->InsertAfter(Stack->AsShared(), FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(NewTab) )
725       Вызывает Extender.FindTabExtensions(TabId, ELayoutExtensionPosition::Above, ExtendedTabs)
726       Если (ExtendedTabs.Num())
728         Перебор — for (FTab& NewTab : ExtendedTabs)
730           Если (!AllTabs.Contains(NewTab.TabId))
732             Вызывает ParentSplitter->InsertBefore(Stack->AsShared(), FTabManager::NewStack() ->SetHideTabWell(true) ->AddTab(NewTab) )
744   Вызывает Extender.FindStackExtensions(Stack->GetExtensionId(), ELayoutExtensionPosition::After, ExtendedTabs)
745   Записывает в InsertedTabIndex значение Stack->Tabs.Num()
746   Перебор — for (FTab& NewTab : ExtendedTabs)
748     Если (!AllTabs.Contains(NewTab.TabId))
750       Вызывает Stack->Tabs.Insert(NewTab, InsertedTabIndex++)
755   Объявляет — const FTabId ForegroundTab = Extender.FindFirstForegroundTab(Stack->GetExtensionId());
756   Если (ForegroundTab.TabType != NAME_None)
758     Вызывает Stack->SetForegroundTab(ForegroundTab)
```

<a id="sym-1555579"></a>

## FTabManager::FLayout::ProcessExtensions::FTabInformation::FTabInformation

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 611 · function

```
FTabManager::FLayout::ProcessExtensions::FTabInformation::FTabInformation(FTabManager::FLayout & Layout)
```

AST · строки 611–617

```
613 Перебор — for (TSharedRef<FTabManager::FArea>& Area : Layout.Areas)
615   Вызывает Gather(*Area)
```

<a id="sym-1555580"></a>

## FTabManager::FLayout::ProcessExtensions::FTabInformation::Gather

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 619 · function

```
void FTabManager::FLayout::ProcessExtensions::FTabInformation::Gather(FTabManager::FSplitter & Splitter)
```

AST · строки 619–652

```
621 Перебор — for (TSharedRef<FTabManager::FLayoutNode>& Child : Splitter.ChildNodes)
623   Объявляет — TSharedPtr<FTabManager::FStack> Stack = Child->AsStack();
624   Если (Stack.IsValid())
626     Вызывает StackToParentSplitterMap.Add(Stack.Get(), &Splitter)
628     Вызывает AllStacks.Add(Stack.Get())
630     Перебор — for (FTabManager::FTab& Tab : Stack->Tabs)
632       Вызывает AllDefinedTabs.Add(Tab.TabId)
635     Переходит к следующей итерации — continue;
638   Объявляет — TSharedPtr<FTabManager::FSplitter> ChildSplitter = Child->AsSplitter();
639   Если (ChildSplitter.IsValid())
641     Вызывает Gather(*ChildSplitter)
642     Переходит к следующей итерации — continue;
645   Объявляет — TSharedPtr<FTabManager::FArea> Area = Child->AsArea();
646   Если (Area.IsValid())
648     Вызывает Gather(*Area)
649     Переходит к следующей итерации — continue;
```

<a id="sym-1555581"></a>

## FTabManager::FLayout::ProcessExtensions::FTabInformation::Contains

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 654 · function

```
bool FTabManager::FLayout::ProcessExtensions::FTabInformation::Contains(FTabId TabId) const
```

Возвращает результат AllDefinedTabs.Contains с аргументами TabId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает AllDefinedTabs.Contains(TabId)
```

<a id="sym-1555582"></a>

## FTabManager::FPrivateApi::GetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 767 · function

```
TSharedPtr<SWindow> FTabManager::FPrivateApi::GetParentWindow() const
```

Границы Ctags · строки 767–783

```
769 Объявляет — TSharedPtr<SDockTab> OwnerTab = TabManager.OwnerTabPtr.Pin();
770 Если ( OwnerTab.IsValid() )
774   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow( OwnerTab.ToSharedRef() );
775   Возвращает ParentWindow
777 Иначе
781   Возвращает FGlobalTabmanager::Get()->GetRootWindow()
```

<a id="sym-1555583"></a>

## FTabManager::FPrivateApi::OnDockAreaCreated

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 785 · function

```
void FTabManager::FPrivateApi::OnDockAreaCreated(const TSharedRef<SDockingArea> & NewlyCreatedDockArea)
```

Границы Ctags · строки 785–789

```
787 Вызывает CleanupPointerArray(TabManager.DockAreas)
788 Вызывает TabManager.DockAreas.Add( NewlyCreatedDockArea )
```

<a id="sym-1555584"></a>

## FTabManager::FPrivateApi::OnTabRelocated

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 791 · function

```
void FTabManager::FPrivateApi::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

Передаёт управление TabManager.OnTabRelocated с аргументами RelocatedTab, NewOwnerWindow. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 791–794

```
793 Вызывает TabManager.OnTabRelocated(RelocatedTab, NewOwnerWindow)
```

<a id="sym-1555585"></a>

## FTabManager::FPrivateApi::OnTabOpening

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 796 · function

```
void FTabManager::FPrivateApi::OnTabOpening(const TSharedRef<SDockTab> & TabBeingOpened)
```

Передаёт управление TabManager.OnTabOpening с аргументами TabBeingOpened. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 796–799

```
798 Вызывает TabManager.OnTabOpening(TabBeingOpened)
```

<a id="sym-1555586"></a>

## FTabManager::FPrivateApi::OnTabClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 801 · function

```
void FTabManager::FPrivateApi::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

Передаёт управление TabManager.OnTabClosing с аргументами TabBeingClosed. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 801–804

```
803 Вызывает TabManager.OnTabClosing(TabBeingClosed)
```

<a id="sym-1555587"></a>

## FTabManager::FPrivateApi::OnDockAreaClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 806 · function

```
void FTabManager::FPrivateApi::OnDockAreaClosing(const TSharedRef<SDockingArea> & DockAreaThatIsClosing)
```

Границы Ctags · строки 806–817

```
808 Объявляет — TSharedPtr<FTabManager::FArea> PersistentDockAreaLayout = StaticCastSharedPtr<FTabManager::FArea>(DockAreaThatIsClosing->GatherPersistentLayout());
810 Если ( PersistentDockAreaLayout.IsValid() )
812   Вызывает TabManager.CollapsedDockAreas.Add( PersistentDockAreaLayout.ToSharedRef() )
815 Вызывает TabManager.HandleClosingAreaPanelDrawerData(DockAreaThatIsClosing)
```

<a id="sym-1555588"></a>

## FTabManager::FPrivateApi::OnTabManagerClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 819 · function

```
void FTabManager::FPrivateApi::OnTabManagerClosing()
```

Передаёт управление TabManager.OnTabManagerClosing без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 819–822

```
821 Вызывает TabManager.OnTabManagerClosing()
```

<a id="sym-1555589"></a>

## FTabManager::FPrivateApi::CanTabLeaveTabWell

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 824 · function

```
bool FTabManager::FPrivateApi::CanTabLeaveTabWell(const TSharedRef<const SDockTab> & TabToTest) const
```

Границы Ctags · строки 824–827

```
826 Возвращает TabManager.bCanDoDragOperation && !(TabToTest->GetLayoutIdentifier() == TabManager.MainNonCloseableTabID)
```

<a id="sym-1555590"></a>

## FTabManager::FPrivateApi::GetLiveDockAreas

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 829 · function

```
const TArray<TWeakPtr<SDockingArea>> & FTabManager::FPrivateApi::GetLiveDockAreas() const
```

Границы Ctags · строки 829–832

```
831 Возвращает TabManager.DockAreas
```

<a id="sym-1555591"></a>

## FTabManager::FPrivateApi::OnTabForegrounded

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 834 · function

```
void FTabManager::FPrivateApi::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

Передаёт управление TabManager.OnTabForegrounded с аргументами NewForegroundTab, BackgroundedTab. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 834–837

```
836 Вызывает TabManager.OnTabForegrounded(NewForegroundTab, BackgroundedTab)
```

<a id="sym-1555592"></a>

## SetWindowVisibility

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 839 · function

```
void SetWindowVisibility(const TArray<TWeakPtr<SDockingArea>> & DockAreas,bool bWindowShouldBeVisible)
```

AST · строки 839–856

```
841 Цикл — for (int32 DockAreaIndex = 0; DockAreaIndex < DockAreas.Num(); ++DockAreaIndex)
843   Объявляет — TSharedPtr<SWindow> DockAreaWindow = DockAreas[DockAreaIndex].Pin()->GetParentWindow();
844   Если (DockAreaWindow.IsValid())
846     Если (bWindowShouldBeVisible)
848       Вызывает DockAreaWindow->ShowWindow()
850     Иначе
852       Вызывает DockAreaWindow->HideWindow()
```

<a id="sym-1555593"></a>

## FTabManager::FPrivateApi::ShowWindows

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 858 · function

```
void FTabManager::FPrivateApi::ShowWindows()
```

Границы Ctags · строки 858–862

```
860 Вызывает CleanupPointerArray(TabManager.DockAreas)
861 Вызывает SetWindowVisibility(TabManager.DockAreas, true)
```

<a id="sym-1555594"></a>

## FTabManager::FPrivateApi::HideWindows

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 864 · function

```
void FTabManager::FPrivateApi::HideWindows()
```

Границы Ctags · строки 864–868

```
866 Вызывает CleanupPointerArray(TabManager.DockAreas)
867 Вызывает SetWindowVisibility(TabManager.DockAreas, false)
```

<a id="sym-1555595"></a>

## FTabManager::FPrivateApi::SetCanDoDeferredLayoutSave

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 870 · function

```
void FTabManager::FPrivateApi::SetCanDoDeferredLayoutSave(bool bInCanDoDeferredLayoutSave)
```

Границы Ctags · строки 870–877

```
872 Если (!bInCanDoDeferredLayoutSave)
874   Вызывает TabManager.ClearPendingLayoutSave()
876 Записывает в TabManager.bCanDoDeferredLayoutSave значение bInCanDoDeferredLayoutSave
```

<a id="sym-1555596"></a>

## FTabManager::FPrivateApi::GetDockingAreaForPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 879 · function

```
TSharedPtr<SDockingArea> FTabManager::FPrivateApi::GetDockingAreaForPanelDrawer(const TSharedPtr<SWindow> & InWindow) const
```

Возвращает результат TabManager.GetDockingAreaForPanelDrawer с аргументами InWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 879–882

```
881 Возвращает TabManager.GetDockingAreaForPanelDrawer(InWindow)
```

<a id="sym-1555597"></a>

## FTabManager::GetPrivateApi

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 884 · function

```
FTabManager::FPrivateApi & FTabManager::GetPrivateApi()
```

Границы Ctags · строки 884–887

```
886 Возвращает *PrivateApi
```

<a id="sym-1555598"></a>

## FTabManager::SetAllowWindowMenuBar

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 890 · function

```
void FTabManager::SetAllowWindowMenuBar(bool bInAllowWindowMenuBar)
```

Выполняет присваивание bAllowPerWindowMenu из bInAllowWindowMenuBar. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–893

```
892 Записывает в bAllowPerWindowMenu значение bInAllowWindowMenuBar
```

<a id="sym-1555599"></a>

## FTabManager::SetMenuMultiBox

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 895 · function

```
void FTabManager::SetMenuMultiBox(const TSharedPtr<FMultiBox> NewMenuMutliBox,const TSharedPtr<SWidget> NewMenuWidget)
```

AST · строки 895–902

```
898 Записывает в MenuMultiBox значение NewMenuMutliBox
899 Записывает в MenuWidget значение NewMenuWidget
901 Вызывает UpdateMainMenu(OwnerTabPtr.Pin(), false)
```

<a id="sym-1555600"></a>

## FTabManager::UpdateMainMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 904 · function

```
void FTabManager::UpdateMainMenu(TSharedPtr<SDockTab> ForTab,const bool bForce)
```

AST · строки 904–938

```
906 Объявляет — bool bIsMajorTab = true;
908 Объявляет — TSharedPtr<SWindow> ParentWindowOfOwningTab;
909 Если (ForTab && (ForTab->GetTabRole() == ETabRole::MajorTab || ForTab->GetVisualTabRole() == ETabRole::MajorTab))
911   Записывает в ParentWindowOfOwningTab значение ForTab->GetParentWindow()
913 Иначе
913   Если (auto OwnerTabPinned = OwnerTabPtr.Pin())
915     Записывает в ParentWindowOfOwningTab значение OwnerTabPinned->GetParentWindow()
917   Иначе
917     Если (auto MainNonCloseableTabPinned = FindExistingLiveTab(MainNonCloseableTabID))
919       Записывает в ParentWindowOfOwningTab значение MainNonCloseableTabPinned->GetParentWindow()
922 Если (bAllowPerWindowMenu)
924   Если (ParentWindowOfOwningTab)
926     Вызывает ParentWindowOfOwningTab->GetTitleBar()->UpdateWindowMenu(MenuWidget)
929 Иначе
931   Вызывает MenuMultiBox.Reset()
932   Вызывает MenuWidget.Reset()
933   Если (ParentWindowOfOwningTab)
935     Вызывает ParentWindowOfOwningTab->GetTitleBar()->UpdateWindowMenu(nullptr)
```

<a id="sym-1555601"></a>

## FTabManager::SetMainTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 940 · function

```
void FTabManager::SetMainTab(const FTabId & InMainTabID)
```

Выполняет присваивание MainNonCloseableTabID из InMainTabID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 940–943

```
942 Записывает в MainNonCloseableTabID значение InMainTabID
```

<a id="sym-1555602"></a>

## FTabManager::SetMainTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 945 · function

```
void FTabManager::SetMainTab(const TSharedRef<const SDockTab> & InTab)
```

AST · строки 945–956

```
947 Если (!InTab->GetLayoutIdentifier().TabType.IsNone())
949   Вызывает SetMainTab(InTab->GetLayoutIdentifier())
951 Иначе
953   Записывает в PendingMainNonClosableTab значение InTab
```

<a id="sym-1555603"></a>

## FTabManager::SetReadOnly

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 958 · function

```
void FTabManager::SetReadOnly(bool bInReadOnly)
```

AST · строки 958–965

```
960 Если (bReadOnly != bInReadOnly)
962   Записывает в bReadOnly значение bInReadOnly
963   Вызывает OnReadOnlyModeChanged.Broadcast(bReadOnly)
```

<a id="sym-1555604"></a>

## FTabManager::IsReadOnly

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 967 · function

```
bool FTabManager::IsReadOnly()
```

AST · строки 967–970

```
969 Возвращает bReadOnly
```

<a id="sym-1555605"></a>

## FTabManager::IsTabCloseable

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 972 · function

```
bool FTabManager::IsTabCloseable(const TSharedRef<const SDockTab> & InTab) const
```

AST · строки 972–975

```
974 Возвращает MainNonCloseableTabID != InTab->GetLayoutIdentifier()
```

<a id="sym-1555606"></a>

## FTabManager::GetLocalWorkspaceMenuRoot

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 977 · function

```
const TSharedRef<FWorkspaceItem> FTabManager::GetLocalWorkspaceMenuRoot() const
```

Возвращает результат LocalWorkspaceMenuRoot.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 977–980

```
979 Возвращает LocalWorkspaceMenuRoot.ToSharedRef()
```

<a id="sym-1555607"></a>

## FTabManager::AddLocalWorkspaceMenuCategory

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 982 · function

```
TSharedRef<FWorkspaceItem> FTabManager::AddLocalWorkspaceMenuCategory(const FText & CategoryTitle)
```

Возвращает результат LocalWorkspaceMenuRoot->AddGroup с аргументами  CategoryTitle . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 982–985

```
984 Возвращает LocalWorkspaceMenuRoot->AddGroup( CategoryTitle )
```

<a id="sym-1555608"></a>

## FTabManager::AddLocalWorkspaceMenuItem

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 987 · function

```
void FTabManager::AddLocalWorkspaceMenuItem(const TSharedRef<FWorkspaceItem> & CategoryItem)
```

Передаёт управление LocalWorkspaceMenuRoot->AddItem с аргументами  CategoryItem . Сам вызов записан как отдельная инструкция.

AST · строки 987–990

```
989 Вызывает LocalWorkspaceMenuRoot->AddItem( CategoryItem )
```

<a id="sym-1555609"></a>

## FTabManager::ClearLocalWorkspaceMenuCategories

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 992 · function

```
void FTabManager::ClearLocalWorkspaceMenuCategories()
```

Передаёт управление LocalWorkspaceMenuRoot->ClearItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 992–995

```
994 Вызывает LocalWorkspaceMenuRoot->ClearItems()
```

<a id="sym-1555610"></a>

## FTabManager::FLayoutNode::AsStack

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 997 · function

```
TSharedPtr<FTabManager::FStack> FTabManager::FLayoutNode::AsStack()
```

Границы Ctags · строки 997–1000

```
999 Возвращает TSharedPtr<FTabManager::FStack>()
```

<a id="sym-1555611"></a>

## FTabManager::FLayoutNode::AsSplitter

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1002 · function

```
TSharedPtr<FTabManager::FSplitter> FTabManager::FLayoutNode::AsSplitter()
```

Границы Ctags · строки 1002–1005

```
1004 Возвращает TSharedPtr<FTabManager::FSplitter>()
```

<a id="sym-1555612"></a>

## FTabManager::FLayoutNode::AsArea

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1007 · function

```
TSharedPtr<FTabManager::FArea> FTabManager::FLayoutNode::AsArea()
```

Границы Ctags · строки 1007–1010

```
1009 Возвращает TSharedPtr<FTabManager::FArea>()
```

<a id="sym-1555613"></a>

## FTabManager::SetOnPersistLayout

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1012 · function

```
void FTabManager::SetOnPersistLayout(const FOnPersistLayout & InHandler)
```

Выполняет присваивание OnPersistLayout_Handler из InHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1012–1015

```
1014 Записывает в OnPersistLayout_Handler значение InHandler
```

<a id="sym-1555614"></a>

## FTabManager::CloseAllAreas

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1017 · function

```
void FTabManager::CloseAllAreas()
```

AST · строки 1017–1037

```
1019 Цикл — for ( int32 LiveAreaIndex=0; LiveAreaIndex < DockAreas.Num(); ++LiveAreaIndex )
1021   Объявляет — const TSharedPtr<SDockingArea> SomeDockArea = DockAreas[LiveAreaIndex].Pin();
1022   Если (SomeDockArea)
1024     Вызывает HandleClosingAreaPanelDrawerData(SomeDockArea)
1026     Объявляет — const TSharedPtr<SWindow> ParentWindow = SomeDockArea->GetParentWindow();
1027     Если (ParentWindow.IsValid())
1029       Вызывает ParentWindow->RequestDestroyWindow()
1033 Вызывает DockAreas.Empty()
1035 Вызывает CollapsedDockAreas.Empty()
1036 Вызывает InvalidDockAreas.Empty()
```

<a id="sym-1555615"></a>

## FTabManager::PersistLayout

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1040 · function

```
TSharedRef<FTabManager::FLayout> FTabManager::PersistLayout() const
```

AST · строки 1040–1093

```
1042 Объявляет — TSharedRef<FLayout> PersistentLayout = FTabManager::NewLayout( this->ActiveLayoutName );
1045 Цикл — for ( int32 LiveAreaIndex=0; LiveAreaIndex < DockAreas.Num(); ++LiveAreaIndex )
1047   Объявляет — TSharedPtr<FArea> PersistedNode;
1048   Объявляет — TSharedPtr<SDockingArea> ChildDockingArea = DockAreas[LiveAreaIndex].Pin();
1050   Если ( ChildDockingArea.IsValid() )
1052     Объявляет — TSharedPtr<FTabManager::FLayoutNode> LayoutNode = ChildDockingArea->GatherPersistentLayout();
1053     Если (LayoutNode.IsValid())
1055       Записывает в PersistedNode значение LayoutNode->AsArea()
1059   Если ( PersistedNode.IsValid() )
1061     Вызывает PersistentLayout->AddArea( PersistedNode.ToSharedRef() )
1062     Если (PersistedNode->WindowPlacement == FArea::EWindowPlacementInternal::Placement_NoWindow)
1064       Вызывает ensure( !PersistentLayout->PrimaryArea.IsValid() )
1065       Записывает в PersistentLayout->PrimaryArea значение PersistedNode
1067       Если (this == &FGlobalTabmanager::Get().Get())
1070         Если (TSharedPtr<SWindow> ParentWindow = ChildDockingArea->GetParentWindow())
1072           Вызывает UE::Slate::Private::SetAreaNodeWindowPlacementValues(PersistedNode, *ParentWindow.Get())
1073           Записывает в PersistedNode->WindowPlacement значение FArea::EWindowPlacementInternal::Placement_ParentSpecified
1081 Цикл — for ( int32 CollapsedAreaIndex=0; CollapsedAreaIndex < CollapsedDockAreas.Num(); ++CollapsedAreaIndex )
1083   Вызывает PersistentLayout->AddArea( CollapsedDockAreas[CollapsedAreaIndex] )
1087 Цикл — for (int32 InvalidAreaIndex = 0; InvalidAreaIndex < InvalidDockAreas.Num(); ++InvalidAreaIndex)
1089   Вызывает PersistentLayout->AddArea(InvalidDockAreas[InvalidAreaIndex])
1092 Возвращает PersistentLayout
```

<a id="sym-1555616"></a>

## FTabManager::SavePersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1095 · function

```
void FTabManager::SavePersistentLayout()
```

AST · строки 1095–1101

```
1097 Вызывает ClearPendingLayoutSave()
1099 Объявляет — const TSharedRef<FLayout> LayoutState = this->PersistLayout();
1100 Вызывает OnPersistLayout_Handler.ExecuteIfBound(LayoutState)
```

<a id="sym-1555617"></a>

## FTabManager::RequestSavePersistentLayout

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1103 · function

```
void FTabManager::RequestSavePersistentLayout()
```

AST · строки 1103–1125

```
1107 Вызывает ClearPendingLayoutSave()
1109 Если (!bCanDoDeferredLayoutSave)
1111   Завершает вызов без значения
1114 Объявляет — auto OnTick = [ThisWeak = AsWeak()](float FrameTime) { if (TSharedPtr<FTabManager> This = ThisWeak.Pin()) { This->PendingLayoutSaveHandle.Reset(); This->SavePersistentLayout(); } return false; };
1124 Записывает в PendingLayoutSaveHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda(OnTick), 5.0f)
```

<a id="sym-1555618"></a>

## FTabManager::RequestSavePersistentLayout::__anon469147180102

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1115 · function

```
FTabManager::RequestSavePersistentLayout::__anon469147180102(float FrameTime)
```

Лямбда AST · строки 1115–1122

```
1114 Захват лямбды — [ThisWeak = AsWeak()]
1116 Если (TSharedPtr<FTabManager> This = ThisWeak.Pin())
1118   Вызывает This->PendingLayoutSaveHandle.Reset()
1119   Вызывает This->SavePersistentLayout()
1121 Возвращает false
```

<a id="sym-1555619"></a>

## FTabManager::ClearPendingLayoutSave

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1127 · function

```
void FTabManager::ClearPendingLayoutSave()
```

AST · строки 1127–1134

```
1129 Если (PendingLayoutSaveHandle.IsValid())
1131   Вызывает FTSTicker::RemoveTicker(PendingLayoutSaveHandle)
1132   Вызывает PendingLayoutSaveHandle.Reset()
```

<a id="sym-1555620"></a>

## FTabManager::RegisterTabSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1136 · function

```
FTabSpawnerEntry & FTabManager::RegisterTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab)
```

Границы Ctags · строки 1136–1147

```
1138 Вызывает ensure(!TabSpawner.Contains(TabId))
1139 Вызывает ensure(!FGlobalTabmanager::Get()->IsLegacyTabType(TabId))
1141 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
1143 Объявляет — TSharedRef<FTabSpawnerEntry> NewSpawnerEntry = MakeShareable(new FTabSpawnerEntry(TabId, OnSpawnTab, CanSpawnTab));
1144 Вызывает TabSpawner.Add(TabId, NewSpawnerEntry)
1146 Возвращает NewSpawnerEntry.Get()
```

<a id="sym-1555621"></a>

## FTabManager::UnregisterTabSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1149 · function

```
bool FTabManager::UnregisterTabSpawner(const FName TabId)
```

AST · строки 1149–1152

```
1151 Возвращает TabSpawner.Remove( TabId ) > 0
```

<a id="sym-1555622"></a>

## FTabManager::UnregisterAllTabSpawners

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1154 · function

```
void FTabManager::UnregisterAllTabSpawners()
```

Передаёт управление TabSpawner.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1154–1157

```
1156 Вызывает TabSpawner.Empty()
```

<a id="sym-1555623"></a>

## FTabManager::RestoreFrom

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1159 · function

```
TSharedPtr<SWidget> FTabManager::RestoreFrom(const TSharedRef<FLayout> & Layout,const TSharedPtr<SWindow> & ParentWindow,const bool bEmbedTitleAreaContent,const EOutputCanBeNullptr RestoreAreaOutputCanBeNullptr)
```

AST · строки 1159–1230

```
1162 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTabManager::RestoreFrom)
1164 Записывает в ActiveLayoutName значение Layout->LayoutName
1166 Объявляет — TSharedPtr<SDockingArea> PrimaryDockArea;
1167 Цикл — for (int32 AreaIndex=0; AreaIndex < Layout->Areas.Num(); ++AreaIndex )
1169   Объявляет — const TSharedRef<FArea>& ThisArea = Layout->Areas[AreaIndex];
1171   Вызывает SetTabsTo(ThisArea, ETabState::OpenedTab, ETabState::InvalidTab)
1174   Объявляет — const bool bIsPrimaryArea = ThisArea == Layout->GetPrimaryArea() || ThisArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_NoWindow;
1177   Если (bIsPrimaryArea)
1179     Вызывает FixLayoutLoadingPrimaryArea(ThisArea)
1183   Объявляет — const bool bShouldCreate = bIsPrimaryArea || HasValidTabs(ThisArea);
1185   Если ( bShouldCreate )
1187     Объявляет — TSharedPtr<SDockingArea> RestoredDockArea;
1188     Объявляет — const bool bHasValidOpenTabs = bIsPrimaryArea || HasValidOpenTabs(ThisArea);
1190     Если (bHasValidOpenTabs)
1192       Записывает в RestoredDockArea значение RestoreArea(ThisArea, ParentWindow, bEmbedTitleAreaContent, RestoreAreaOutputCanBeNullptr)
1194       Если (!RestoredDockArea)
1196         Если (bIsPrimaryArea)
1198           Вызывает UE_LOGF(LogSlate, Warning, "Primary area was not valid for RestoreAreaOutputCanBeNullptr = %d.", int(RestoreAreaOutputCanBeNullptr))
1200         Вызывает SetTabsTo(ThisArea, ETabState::InvalidTab, ETabState::OpenedTab)
1201         Вызывает InvalidDockAreas.Add(ThisArea)
1204     Иначе
1206       Вызывает CollapsedDockAreas.Add(ThisArea)
1209     Если (bIsPrimaryArea && RestoredDockArea.IsValid() && ensure(!PrimaryDockArea.IsValid()))
1211       Записывает в PrimaryDockArea значение RestoredDockArea
1217 Если (RestoreAreaOutputCanBeNullptr == EOutputCanBeNullptr::Never && !PrimaryDockArea.IsValid())
1219   Вызывает UE_LOGF(LogSlate, Warning, "FTabManager::RestoreFrom(): RestoreAreaOutputCanBeNullptr was set to EOutputCanBeNullptr::Never but" " RestoreFrom() is returning nullptr. I.e., the PrimaryDockArea could not be created. If returning nullptr is possible, set" " RestoreAreaOutputCanBeNullptr to an option that could return nullptr (e.g., IfNoTabValid, IfNoOpenTabValid). This code might" " ensure(false) or even check(false) in the future.")
1225 Вызывает UpdateStats()
1227 Вызывает FinishRestore()
1229 Возвращает PrimaryDockArea
```

<a id="sym-1555624"></a>

## FTabManager::RestorePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1232 · function

```
TSharedPtr<SWidget> FTabManager::RestorePanelDrawer(const TSharedRef<SWidget> & InContent,const TSharedRef<SWindow> & ParentWindow)
```

AST · строки 1232–1246

```
1234 Объявляет — TSharedPtr<SDockingArea> HostArea = GetDockingAreaForPanelDrawer(ParentWindow);
1236 Если (!ensureAlwaysMsgf(HostArea, TEXT("Cannot create a drawer in a window that is not managed by the docking system")))
1238   Возвращает {}
1241 Объявляет — TSharedRef<UE::Slate::Private::SPanelDrawerArea> NewPanelDrawerArea = SNew(UE::Slate::Private::SPanelDrawerArea, InContent);
1242 Вызывает NewPanelDrawerArea->GetOnExternalStateChanged().BindSP(this, &FTabManager::OnPanelDrawerStateChanged)
1243 Вызывает HostArea->SetPanelDrawerArea(NewPanelDrawerArea)
1245 Возвращает MoveTemp(NewPanelDrawerArea)
```

<a id="sym-1555625"></a>

## FTabManager::HasPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1248 · function

```
bool FTabManager::HasPanelDrawer(const TSharedPtr<SWindow> & ParentWindow) const
```

AST · строки 1248–1256

```
1250 Если (TSharedPtr<SDockingArea> DockingArea = GetDockingAreaForPanelDrawer(ParentWindow))
1252   Возвращает DockingArea->HasPanelDrawer()
1255 Возвращает false
```

<a id="sym-1555626"></a>

## FTabManager::IsPanelDrawerOpen

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1258 · function

```
bool FTabManager::IsPanelDrawerOpen(const TSharedPtr<SWindow> & ParentWindow) const
```

AST · строки 1258–1266

```
1260 Если (TSharedPtr<SDockingArea> DockingArea = GetDockingAreaForPanelDrawer(ParentWindow))
1262   Возвращает DockingArea->IsPanelDrawerOpen()
1265 Возвращает false
```

<a id="sym-1555627"></a>

## FTabManager::ClosePanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1268 · function

```
void FTabManager::ClosePanelDrawer(const TSharedPtr<SWindow> & ParentWindow)
```

AST · строки 1268–1277

```
1270 Если (TSharedPtr<SDockingArea> DockingArea = GetDockingAreaForPanelDrawer(ParentWindow))
1272   Если (DockingArea->IsPanelDrawerOpen())
1274     Вызывает DockingArea->ClosePanelDrawer()
```

<a id="sym-1555628"></a>

## FTabManager::RegisterOnPanelDrawerStateChanges

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1279 · function

```
FDelegateHandle FTabManager::RegisterOnPanelDrawerStateChanges(FOnPanelDrawerStateChanged::FDelegate && InDelegate)
```

AST · строки 1279–1282

```
1281 Возвращает OnPanelDrawerStateChangedDelegate.Add(MoveTemp(InDelegate))
```

<a id="sym-1555629"></a>

## FTabManager::UnregisterOnPanelDrawerStateChanges

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1284 · function

```
void FTabManager::UnregisterOnPanelDrawerStateChanges(FDelegateHandle InHandle)
```

Передаёт управление OnPanelDrawerStateChangedDelegate.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1284–1287

```
1286 Вызывает OnPanelDrawerStateChangedDelegate.Remove(InHandle)
```

<a id="sym-1555630"></a>

## FPopulateTabSpawnerMenu_Args::FPopulateTabSpawnerMenu_Args

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1291 · function

```
FPopulateTabSpawnerMenu_Args::FPopulateTabSpawnerMenu_Args(const TSharedRef<TArray<TWeakPtr<FTabSpawnerEntry>>> & InAllSpawners,const TSharedRef<FWorkspaceItem> & InMenuNode,int32 InLevel)
```

AST · строки 1291–1296

```
1292 Инициализирует — : AllSpawners( InAllSpawners ) , MenuNode( InMenuNode ) , Level( InLevel )
1295 Пустое тело функции.
```

<a id="sym-1555631"></a>

## FScopeGuard::FScopeGuard

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1306 · function

```
FScopeGuard::FScopeGuard(bool & InGuardedValue)
```

AST · строки 1306–1310

```
1307 Инициализирует — : GuardedValue(InGuardedValue)
1309 Записывает в GuardedValue значение true
```

<a id="sym-1555632"></a>

## FScopeGuard::~FScopeGuard

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1312 · function

```
FScopeGuard::~FScopeGuard()
```

Выполняет присваивание GuardedValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1312–1315

```
1314 Записывает в GuardedValue значение false
```

<a id="sym-1555633"></a>

## FTabManager::PopulateTabSpawnerMenu_Helper

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1322 · function

```
void FTabManager::PopulateTabSpawnerMenu_Helper(FMenuBuilder & PopulateMe,FPopulateTabSpawnerMenu_Args Args)
```

AST · строки 1322–1375

```
1324 Объявляет — const TArray< TSharedRef<FWorkspaceItem> >& ChildItems = Args.MenuNode->GetChildItems();
1326 Объявляет — bool bFirstItemOnLevel = true;
1328 Цикл — for ( int32 ChildIndex=0; ChildIndex < ChildItems.Num(); ++ChildIndex )
1330   Объявляет — const TSharedRef<FWorkspaceItem>& ChildItem = ChildItems[ChildIndex];
1331   Объявляет — const TSharedPtr<FTabSpawnerEntry> SpawnerNode = ChildItem->AsSpawnerEntry();
1332   Если ( SpawnerNode.IsValid() )
1336     Если (Args.AllSpawners->Contains(SpawnerNode.ToSharedRef()))
1338       Вызывает MakeSpawnerMenuEntry(PopulateMe, SpawnerNode)
1341   Иначе
1345     Если ( ChildItem->HasChildrenIn(*Args.AllSpawners) )
1347       Объявляет — const FPopulateTabSpawnerMenu_Args Payload( Args.AllSpawners, ChildItem, Args.Level+1 );
1349       Если ( Args.Level % 2 == 0 )
1351         Объявляет — FString SectionNameStr = ChildItem->GetDisplayName().BuildSourceString();
1352         Вызывает SectionNameStr.ReplaceInline(TEXT(" "), TEXT(""))
1354         Вызывает PopulateMe.BeginSection(*SectionNameStr, ChildItem->GetDisplayName())
1356         Вызывает PopulateTabSpawnerMenu_Helper(PopulateMe, Payload)
1358         Вызывает PopulateMe.EndSection()
1360       Иначе
1362         Вызывает PopulateMe.AddSubMenu( ChildItem->GetDisplayName(), ChildItem->GetTooltipText(), FNewMenuDelegate::CreateRaw( this, &FTabManager::PopulateTabSpawnerMenu_Helper, Payload ), false, ChildItem->GetIcon() )
1371       Записывает в bFirstItemOnLevel значение false
```

<a id="sym-1555634"></a>

## FTabManager::MakeSpawnerMenuEntry

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1377 · function

```
void FTabManager::MakeSpawnerMenuEntry(FMenuBuilder & PopulateMe,const TSharedPtr<FTabSpawnerEntry> & InSpawnerNode)
```

AST · строки 1377–1393

```
1380 Если (InSpawnerNode->MenuType.Get() != ETabSpawnerMenuType::Hidden && !(bReadOnly && InSpawnerNode->ReadOnlyBehavior == ETabReadOnlyBehavior::Hidden) )
1382   Объявляет — const FText Label = GetTabLabelBasedOnSpawner(InSpawnerNode);
1384   Вызывает PopulateMe.AddMenuEntry( Label, InSpawnerNode->GetTooltipText(), InSpawnerNode->GetIcon(), GetUIActionForTabSpawnerMenuEntry(InSpawnerNode), NAME_None, EUserInterfaceActionType::Check )
```

<a id="sym-1555635"></a>

## FTabManager::PopulateLocalTabSpawnerMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1395 · function

```
void FTabManager::PopulateLocalTabSpawnerMenu(FMenuBuilder & PopulateMe)
```

AST · строки 1395–1398

```
1397 Вызывает PopulateTabSpawnerMenu(PopulateMe, LocalWorkspaceMenuRoot.ToSharedRef())
```

<a id="sym-1555636"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1400 · function

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,TSharedRef<FWorkspaceItem> MenuStructure)
```

Передаёт управление PopulateTabSpawnerMenu с аргументами PopulateMe, MenuStructure, true. Сам вызов записан как отдельная инструкция.

AST · строки 1400–1403

```
1402 Вызывает PopulateTabSpawnerMenu(PopulateMe, MenuStructure, true)
```

<a id="sym-1555637"></a>

## FTabManager::CollectSpawners

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1405 · function

```
TArray<TWeakPtr<FTabSpawnerEntry>> FTabManager::CollectSpawners()
```

AST · строки 1405–1436

```
1407 Объявляет — TArray< TWeakPtr<FTabSpawnerEntry> > AllSpawners;
1410 Цикл — for ( FTabSpawner::TIterator SpawnerIterator(TabSpawner); SpawnerIterator; ++SpawnerIterator )
1412   Объявляет — const TSharedRef<FTabSpawnerEntry>& SpawnerEntry = SpawnerIterator.Value();
1413   Если ( SpawnerEntry->bAutoGenerateMenuEntry )
1415     Если (IsAllowedTab(SpawnerEntry->TabType))
1417       Вызывает AllSpawners.AddUnique(SpawnerEntry)
1423 Цикл — for ( FTabSpawner::TIterator SpawnerIterator(*NomadTabSpawner); SpawnerIterator; ++SpawnerIterator )
1425   Объявляет — const TSharedRef<FTabSpawnerEntry>& SpawnerEntry = SpawnerIterator.Value();
1426   Если ( SpawnerEntry->bAutoGenerateMenuEntry )
1428     Если (IsAllowedTab(SpawnerEntry->TabType))
1430       Вызывает AllSpawners.AddUnique(SpawnerEntry)
1435 Возвращает AllSpawners
```

<a id="sym-1555638"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1438 · function

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,TSharedRef<FWorkspaceItem> MenuStructure,bool bIncludeOrphanedMenus)
```

AST · строки 1438–1462

```
1440 Объявляет — TSharedRef< TArray< TWeakPtr<FTabSpawnerEntry> > > AllSpawners = MakeShared< TArray< TWeakPtr<FTabSpawnerEntry> > >(CollectSpawners());
1442 Если ( bIncludeOrphanedMenus )
1445   Перебор — for (const TWeakPtr<FTabSpawnerEntry>& WeakSpawner : *AllSpawners)
1447     Объявляет — const TSharedPtr<FTabSpawnerEntry> Spawner = WeakSpawner.Pin();
1448     Если (!Spawner)
1450       Переходит к следующей итерации — continue;
1453     Объявляет — const bool bHasNoPlaceInMenuStructure = !Spawner->GetParent().IsValid();
1454     Если ( bHasNoPlaceInMenuStructure )
1456       Вызывает this->MakeSpawnerMenuEntry(PopulateMe, Spawner)
1461 Вызывает PopulateTabSpawnerMenu_Helper( PopulateMe, FPopulateTabSpawnerMenu_Args( AllSpawners, MenuStructure, 0 ) )
```

<a id="sym-1555639"></a>

## FTabManager::PopulateTabSpawnerMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1464 · function

```
void FTabManager::PopulateTabSpawnerMenu(FMenuBuilder & PopulateMe,const FName & TabType)
```

AST · строки 1464–1475

```
1466 Объявляет — TSharedPtr<FTabSpawnerEntry> Spawner = FindTabSpawnerFor(TabType);
1467 Если (Spawner.IsValid())
1469   Вызывает MakeSpawnerMenuEntry(PopulateMe, Spawner)
1471 Иначе
1473   Вызывает UE_LOGF(LogSlate, Warning, "PopulateTabSpawnerMenu failed to find entry for %ls", *(TabType.ToString()))
```

<a id="sym-1555640"></a>

## FTabManager::DrawAttention

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1477 · function

```
void FTabManager::DrawAttention(const TSharedRef<SDockTab> & TabToHighlight)
```

AST · строки 1477–1516

```
1480 Объявляет — const TSharedPtr<SDockingArea> DockingArea = TabToHighlight->GetDockArea();
1481 Если (DockingArea.IsValid())
1483   Объявляет — const TSharedRef<FTabManager> ManagerOfTabToHighlight = DockingArea->GetTabManager();
1485   Если (ManagerOfTabToHighlight != FGlobalTabmanager::Get())
1487     Вызывает FGlobalTabmanager::Get()->DrawAttentionToTabManager(ManagerOfTabToHighlight)
1490   Объявляет — TSharedPtr<SWindow> OwnerWindow = DockingArea->GetParentWindow();
1492   Если (SWindow* OwnerWindowPtr = OwnerWindow.Get())
1498     Если (OwnerWindowPtr->IsActive() || OwnerWindowPtr->HasActiveParent() || FSlateApplication::Get().IsProcessingInput())
1500       Вызывает OwnerWindowPtr->BringToFront()
1504   Если (!DockingArea->TryOpenSidebarDrawer(TabToHighlight))
1506     Если (TSharedPtr<SDockingTabStack> DockingTabStack = TabToHighlight->GetParentDockTabStack())
1508       Вызывает DockingTabStack->BringToFront(TabToHighlight)
1512   Вызывает TabToHighlight->FlashTab()
1514   Вызывает FGlobalTabmanager::Get()->UpdateMainMenu(TabToHighlight, true)
```

<a id="sym-1555641"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1518 · function

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,FName NewTabId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

Передаёт управление InsertDocumentTab с аргументами PlaceholderId, NewTabId, SearchPreference, UnmanagedTab, true. Сам вызов записан как отдельная инструкция.

AST · строки 1518–1521

```
1520 Вызывает InsertDocumentTab(PlaceholderId, NewTabId, SearchPreference, UnmanagedTab, true)
```

<a id="sym-1555642"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1523 · function

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

Передаёт управление InsertDocumentTab с аргументами PlaceholderId, PlaceholderId, SearchPreference, UnmanagedTab, true. Сам вызов записан как отдельная инструкция.

AST · строки 1523–1526

```
1525 Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, SearchPreference, UnmanagedTab, true)
```

<a id="sym-1555643"></a>

## FTabManager::InsertNewDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1528 · function

```
void FTabManager::InsertNewDocumentTab(FName PlaceholderId,ESearchPreference::Type SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

AST · строки 1528–1550

```
1530 Выбор ветви — switch (SearchPreference)
1532   Ветка ESearchPreference::PreferLiveTab
1534     Объявляет — FLiveTabSearch Search;
1535     Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, Search, UnmanagedTab, true)
1536     Выходит из ближайшего цикла или switch — break;
1539   Ветка ESearchPreference::RequireClosedTab
1541     Объявляет — FRequireClosedTab Search;
1542     Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, Search, UnmanagedTab, true)
1543     Выходит из ближайшего цикла или switch — break;
1546   Ветка default
1547     Вызывает check(false)
1548     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1555644"></a>

## FTabManager::RestoreDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1552 · function

```
void FTabManager::RestoreDocumentTab(FName PlaceholderId,ESearchPreference::Type SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

AST · строки 1552–1574

```
1554 Выбор ветви — switch (SearchPreference)
1556   Ветка ESearchPreference::PreferLiveTab
1558     Объявляет — FLiveTabSearch Search;
1559     Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, Search, UnmanagedTab, false)
1560     Выходит из ближайшего цикла или switch — break;
1563   Ветка ESearchPreference::RequireClosedTab
1565     Объявляет — FRequireClosedTab Search;
1566     Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, Search, UnmanagedTab, false)
1567     Выходит из ближайшего цикла или switch — break;
1570   Ветка default
1571     Вызывает check(false)
1572     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1555645"></a>

## FTabManager::TryInvokeTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1576 · function

```
TSharedPtr<SDockTab> FTabManager::TryInvokeTab(const FTabId & TabId,bool bInvokeAsInactive)
```

AST · строки 1576–1593

```
1578 Объявляет — TSharedPtr<SDockTab> NewTab = InvokeTab_Internal(TabId, bInvokeAsInactive, true);
1579 Если (!NewTab.IsValid())
1581   Возвращает NewTab
1584 Объявляет — TSharedPtr<SWindow> ParentWindowPtr = NewTab->GetParentWindow();
1585 Если ((NewTab->GetTabRole() == ETabRole::MajorTab || NewTab->GetTabRole() == ETabRole::NomadTab) && ParentWindowPtr.IsValid() && ParentWindowPtr != FGlobalTabmanager::Get()->GetRootWindow())
1587   Вызывает ParentWindowPtr->SetTitle(NewTab->GetTabLabel())
1589 Ветка препроцессора — #if PLATFORM_MAC
1590   Записывает в FPlatformApplicationMisc::bChachedMacMenuStateNeedsUpdate значение true
1592 Возвращает NewTab
```

<a id="sym-1555646"></a>

## FTabManager::TryToggleSidebarTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1595 · function

```
TSharedPtr<SDockTab> FTabManager::TryToggleSidebarTab(const FTabId & TabId)
```

AST · строки 1595–1615

```
1597 Если (!InvokeTab_CanInvokeTab(TabId))
1599   Возвращает {}
1602 Объявляет — TSharedPtr<SDockTab> ExistingTab = InvokeTab_FindOrReuseExistingTab(TabId);
1604 Объявляет — bool bToggled = false;
1605 Если (ExistingTab.IsValid())
1607   Объявляет — const TSharedPtr<SDockingArea> DockingArea = ExistingTab->GetDockArea();
1608   Если (DockingArea.IsValid())
1610     Записывает в bToggled значение DockingArea->TryToggleSidebarDrawer(ExistingTab.ToSharedRef())
1614 Возвращает bToggled ? ExistingTab : TSharedPtr<SDockTab>()
```

<a id="sym-1555647"></a>

## FTabManager::TryDismissSidebarTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1617 · function

```
TSharedPtr<SDockTab> FTabManager::TryDismissSidebarTab(const FTabId & TabId)
```

AST · строки 1617–1637

```
1619 Если (!InvokeTab_CanInvokeTab(TabId))
1621   Возвращает {}
1624 Объявляет — TSharedPtr<SDockTab> ExistingTab = InvokeTab_FindOrReuseExistingTab(TabId);
1626 Объявляет — bool bDismissed = false;
1627 Если (ExistingTab.IsValid())
1629   Объявляет — const TSharedPtr<SDockingArea> DockingArea = ExistingTab->GetDockArea();
1630   Если (DockingArea.IsValid())
1632     Записывает в bDismissed значение DockingArea->TryDismissSidebarDrawer(ExistingTab.ToSharedRef())
1636 Возвращает bDismissed ? ExistingTab : TSharedPtr<SDockTab>()
```

<a id="sym-1555648"></a>

## FTabManager::InvokeTab_CanInvokeTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1639 · function

```
bool FTabManager::InvokeTab_CanInvokeTab(const FTabId & TabId) const
```

AST · строки 1639–1648

```
1641 Если (!IsAllowedTab(TabId))
1643   Вызывает UE_LOGF(LogTabManager, Warning, "Cannot spawn tab for '%ls'", *(TabId.ToString()))
1644   Возвращает false
1647 Возвращает true
```

<a id="sym-1555649"></a>

## FTabManager::InvokeTab_FindOrReuseExistingTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1650 · function

```
TSharedPtr<SDockTab> FTabManager::InvokeTab_FindOrReuseExistingTab(const FTabId & TabId) const
```

AST · строки 1650–1666

```
1652 Объявляет — TSharedPtr<const FTabSpawnerEntry> Spawner = FindTabSpawnerFor(TabId.TabType);
1654 Если (!Spawner.IsValid())
1656   Вызывает UE_LOGF(LogTabManager, Warning, "Cannot spawn tab because no spawner is registered for '%ls'", *(TabId.ToString()))
1658 Иначе
1660   Возвращает Spawner->OnFindTabToReuse.IsBound() ? Spawner->OnFindTabToReuse.Execute(TabId) : Spawner->SpawnedTabPtr.Pin()
1665 Возвращает {}
```

<a id="sym-1555650"></a>

## FTabManager::InvokeTab_DrawAttentionToTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1668 · function

```
void FTabManager::InvokeTab_DrawAttentionToTab(const TSharedPtr<SDockTab> & InvokedTab)
```

AST · строки 1668–1703

```
1670 Если (InvokedTab)
1672   Объявляет — TSharedPtr<SDockTab> MajorTab;
1673   Если (TSharedPtr<FTabManager> ExistingTabManager = InvokedTab->GetTabManagerPtr())
1675     Записывает в MajorTab значение FGlobalTabmanager::Get()->GetMajorTabForTabManager(ExistingTabManager.ToSharedRef())
1684   Если (!InvokedTab->IsActive() || (MajorTab && !MajorTab->IsForeground()) || !InvokedTab->IsForeground())
1686     Объявляет — bool bShouldDrawAttention = true;
1688     Если (TSharedPtr<SDockingArea> DockArea = InvokedTab->GetDockArea())
1690       Если (DockArea->GetPanelDrawerSystemHostedTab(InvokedTab->GetLayoutIdentifier()) && DockArea->GetPanelDrawerHostedTab() != InvokedTab)
1692         Записывает в bShouldDrawAttention значение false
1696     Если (bShouldDrawAttention)
1699       Вызывает DrawAttention(InvokedTab.ToSharedRef())
```

<a id="sym-1555651"></a>

## FTabManager::InvokeTab_Internal

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1705 · function

```
TSharedPtr<SDockTab> FTabManager::InvokeTab_Internal(const FTabId & TabId,bool bInvokeAsInactive,bool bForceOpenWindowIfNeeded)
```

AST с фрагментами · строки 1705–1882

```
1724 Если (!InvokeTab_CanInvokeTab(TabId))
1726   Возвращает {}
1729 Объявляет — TSharedPtr<SDockTab> Tab = InvokeTab_FindOrReuseExistingTab(TabId);
1730 Если (Tab.IsValid())
1732   Объявляет — bool bCanReuseTab = false;
1733   Если (!Tab->ParentPtr.IsValid())
1735     Если (TSharedPtr<SDockingArea> TabDockingArea = Tab->ParentDockingAreaPtr.Pin())
1737       Если (TabDockingArea->GetPanelDrawerHostedTab() == Tab || TabDockingArea->RemoveHiddenInactivePanelDrawerTab(Tab))
1739         Записывает в bCanReuseTab значение true
1742     Иначе
1742       Если (TSharedPtr<FTabManager> TabManager = Tab->GetTabManagerPtr())
1744         Записывает в bCanReuseTab значение TabManager->RemoveFromHiddenPanelDrawerTabs(Tab)
1748   Если (!bCanReuseTab)
1750     Вызывает InvokeTab_DrawAttentionToTab(Tab)
1751     Возвращает Tab
1756 Объявляет — TSharedPtr<SDockingTabStack> StackToSpawnIn = bForceOpenWindowIfNeeded ? AttemptToOpenTab( TabId, true ) : FindPotentiallyClosedTab( TabId );
1757 Если (StackToSpawnIn.IsValid())
1759   Если (!Tab)
1761     Записывает в Tab значение SpawnTab(TabId, GetPrivateApi().GetParentWindow())
1763   Иначе
1766     Вызывает Tab->RemoveTabFromParent_Internal()
1769   Если (Tab.IsValid())
1771     Вызывает StackToSpawnIn->OpenTab(Tab.ToSharedRef(), INDEX_NONE, bInvokeAsInactive)
1772     Вызывает Tab->PlaySpawnAnim()
1773     Вызывает FGlobalTabmanager::Get()->UpdateMainMenu(Tab.ToSharedRef(), false)
1776   Возвращает Tab
1778 Иначе
1778   Если ( FGlobalTabmanager::Get() != SharedThis(this) && NomadTabSpawner->Contains(TabId.TabType) )
1781     Возвращает FGlobalTabmanager::Get()->InvokeTab_Internal(TabId, bInvokeAsInactive, bForceOpenWindowIfNeeded)
1783   Иначе
1783     Если (Tab)
1786       Вызывает Tab->RemoveTabFromParent_Internal()
1789       Объявляет — TSharedPtr<SWindow> NewWindowParent = GetPrivateApi().GetParentWindow();
1791       Объявляет — TSharedRef<SWindow> NewWindow = SNew(SWindow)
1792       Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
1795         Фрагмент с неоднозначным синтаксисом — .
1795         Вызывает SupportsTransparency(EWindowTransparency::PerPixel) #endif .Title(FGlobalTabmanager::Get()->GetApplicationTitle()) .AutoCenter(EAutoCenter::None) // Divide out scale, it is already factored into position .ScreenPosition(Tab->GetContent()->GetTickSpaceGeometry().LocalToAbsolute(FVector2D(0, 0))) // Make room for the title bar; otherwise windows will get progressive smaller whenver you float them. .ClientSize(SWindow::ComputeWindowSizeForContent(Tab->GetContent()->GetTickSpaceGeometry().GetLocalSize())) .CreateTitleBar(false)
1805         Объявляет — TSharedPtr<SDockingTabStack> NewDockNode;
1806         Объявляет — TSharedPtr<FTabManager> TabManagerToUse;
1807         Если (Tab->GetTabRole() == ETabRole::NomadTab)
1809           Записывает в TabManagerToUse значение FGlobalTabmanager::Get()
1810           Вызывает Tab->SetTabManager(FGlobalTabmanager::Get())
1812         Иначе
1814           Записывает в TabManagerToUse значение AsShared()
1818         Объявляет — TSharedRef<SDockingArea> NewDockArea = SNew(SDockingArea, TabManagerToUse.ToSharedRef(), FTabManager::NewPrimaryArea()) .ParentWindow(NewWindow) .InitialContent ( SAssignNew(NewDockNode, SDockingTabStack, FTabManager::NewStack()) );
1826         Если (Tab->GetTabRole() == ETabRole::MajorTab || Tab->GetTabRole() == ETabRole::NomadTab)
1828           Объявляет — TSharedPtr<SWindow> RootWindow = FGlobalTabmanager::Get()->GetRootWindow();
1829           Если (RootWindow.IsValid())
1832             Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, RootWindow.ToSharedRef())->SetContent(NewDockArea)
1834           Иначе
1837             Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
1840         Иначе
1844           Если (NewWindowParent.IsValid())
1846             Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, NewWindowParent.ToSharedRef())->SetContent(NewDockArea)
1848           Иначе
1850             Вызывает FSlateApplication::Get().AddWindow(NewWindow)->SetContent(NewDockArea)
1855         Вызывает NewDockNode->OpenTab(Tab.ToSharedRef())
1858         Вызывает OnTabRelocated(Tab.ToSharedRef(), NewWindow)
1860         Возвращает Tab
1862     Иначе
1864       Объявляет — const TSharedRef<FArea> NewAreaForTab = GetAreaForTabId(TabId);
1865       Вызывает NewAreaForTab ->Split ( FTabManager::NewStack() ->AddTab(TabId, ETabState::OpenedTab) )
1872       Объявляет — TSharedPtr<SDockingArea> DockingArea = RestoreArea(NewAreaForTab, GetPrivateApi().GetParentWindow());
1873       Если (DockingArea && DockingArea->GetAllChildTabs().Num() > 0)
1875         Объявляет — const TSharedPtr<SDockTab> NewlyOpenedTab = DockingArea->GetAllChildTabs()[0];
1876         Вызывает check(NewlyOpenedTab.IsValid())
1877         Возвращает NewlyOpenedTab.ToSharedRef()
1881 Возвращает nullptr
```

<a id="sym-1555652"></a>

## FTabManager::FindPotentiallyClosedTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1884 · function

```
TSharedPtr<SDockingTabStack> FTabManager::FindPotentiallyClosedTab(const FTabId & ClosedTabId)
```

Возвращает результат AttemptToOpenTab с аргументами  ClosedTabId . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1884–1887

```
1886 Возвращает AttemptToOpenTab( ClosedTabId )
```

<a id="sym-1555653"></a>

## FTabManager::AttemptToOpenTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1889 · function

```
TSharedPtr<SDockingTabStack> FTabManager::AttemptToOpenTab(const FTabId & ClosedTabId,bool bForceOpenWindowIfNeeded)
```

AST · строки 1889–1930

```
1891 Объявляет — TSharedPtr<SDockingTabStack> StackWithClosedTab;
1893 Объявляет — FTabMatcher TabMatcher( ClosedTabId );
1896 Объявляет — const int32 CollapsedAreaWithMatchingTabIndex = FindTabInCollapsedAreas( TabMatcher );
1897 Если ( CollapsedAreaWithMatchingTabIndex != INDEX_NONE )
1899   Объявляет — TSharedRef<FTabManager::FArea> CollapsedAreaWithMatchingTab = CollapsedDockAreas[CollapsedAreaWithMatchingTabIndex];
1902   Если (FGlobalTabmanager::Get() != SharedThis(this) && NomadTabSpawner->Contains(ClosedTabId.TabType) && CollapsedAreaWithMatchingTab->WindowPlacement != FTabManager::FArea::EWindowPlacementInternal::Placement_NoWindow)
1906     Вызывает RemoveTabFromCollapsedAreas(TabMatcher)
1908   Иначе
1910     Объявляет — TSharedPtr<SDockingArea> RestoredArea = RestoreArea(CollapsedDockAreas[CollapsedAreaWithMatchingTabIndex], GetPrivateApi().GetParentWindow(), false, EOutputCanBeNullptr::Never, bForceOpenWindowIfNeeded);
1912     Вызывает check(RestoredArea.IsValid())
1915     Вызывает CollapsedDockAreas.Remove(CollapsedAreaWithMatchingTab)
1916     Если (RestoredArea.IsValid())
1918       Записывает в StackWithClosedTab значение FindTabInLiveArea(TabMatcher, StaticCastSharedRef<SDockingArea>(RestoredArea->AsShared()))
1923 Если ( !StackWithClosedTab.IsValid() )
1926   Записывает в StackWithClosedTab значение FindTabInLiveAreas( TabMatcher )
1929 Возвращает StackWithClosedTab
```

<a id="sym-1555654"></a>

## FTabManager::GetUIActionForTabSpawnerMenuEntry

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1932 · function

```
FUIAction FTabManager::GetUIActionForTabSpawnerMenuEntry(TSharedPtr<FTabSpawnerEntry> InTabMenuEntry)
```

AST · строки 1932–1950

```
1934 Объявляет — auto CanExecuteMenuEntry = [](TWeakPtr<FTabSpawnerEntry> SpawnerNode) -> bool { TSharedPtr<FTabSpawnerEntry> SpawnerNodePinned = SpawnerNode.Pin(); if (SpawnerNodePinned.IsValid() && SpawnerNodePinned->MenuType.Get() == ETabSpawnerMenuType::Enabled) { return SpawnerNodePinned->CanSpawnTab.IsBound() ? SpawnerNodePinned->CanSpawnTab.Execute(FSpawnTabArgs(TSharedPtr<SWindow>(), SpawnerNodePinned->TabType)) : true; } return false; };
1945 Возвращает FUIAction( FExecuteAction::CreateSP(SharedThis(this), &FTabManager::InvokeTabForMenu, InTabMenuEntry->TabType), FCanExecuteAction::CreateStatic(CanExecuteMenuEntry, TWeakPtr<FTabSpawnerEntry>(InTabMenuEntry)), FIsActionChecked::CreateSP(InTabMenuEntry.ToSharedRef(), &FTabSpawnerEntry::IsSoleTabInstanceSpawned) )
```

<a id="sym-1555655"></a>

## FTabManager::GetUIActionForTabSpawnerMenuEntry::__anon469147180202

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1935 · function

```
bool FTabManager::GetUIActionForTabSpawnerMenuEntry::__anon469147180202(TWeakPtr<FTabSpawnerEntry> SpawnerNode)
```

Лямбда AST · строки 1935–1943

```
1934 Захват лямбды — []
1936 Объявляет — TSharedPtr<FTabSpawnerEntry> SpawnerNodePinned = SpawnerNode.Pin();
1937 Если (SpawnerNodePinned.IsValid() && SpawnerNodePinned->MenuType.Get() == ETabSpawnerMenuType::Enabled)
1939   Возвращает SpawnerNodePinned->CanSpawnTab.IsBound() ? SpawnerNodePinned->CanSpawnTab.Execute(FSpawnTabArgs(TSharedPtr<SWindow>(), SpawnerNodePinned->TabType)) : true
1942 Возвращает false
```

<a id="sym-1555656"></a>

## FTabManager::InvokeTabForMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1952 · function

```
void FTabManager::InvokeTabForMenu(FName TabId)
```

Передаёт управление TryInvokeTab с аргументами TabId. Сам вызов записан как отдельная инструкция.

AST · строки 1952–1955

```
1954 Вызывает TryInvokeTab(TabId)
```

<a id="sym-1555657"></a>

## FTabManager::InsertDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1957 · function

```
void FTabManager::InsertDocumentTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab,bool bPlaySpawnAnim)
```

Передаёт управление InsertDocumentTab с аргументами PlaceholderId, PlaceholderId, SearchPreference, UnmanagedTab, bPlaySpawnAnim. Сам вызов записан как отдельная инструкция.

AST · строки 1957–1960

```
1959 Вызывает InsertDocumentTab(PlaceholderId, PlaceholderId, SearchPreference, UnmanagedTab, bPlaySpawnAnim)
```

<a id="sym-1555658"></a>

## FTabManager::InsertDocumentTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1962 · function

```
void FTabManager::InsertDocumentTab(FName PlaceholderId,FName NewTabId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab,bool bPlaySpawnAnim)
```

AST · строки 1962–1978

```
1964 Объявляет — bool bWasUnmanagedTabOpened = true;
1965 Объявляет — const bool bTabNotManaged = ensure( ! FindTabInLiveAreas( FTabMatcher(UnmanagedTab->GetLayoutIdentifier()) ).IsValid() );
1966 Вызывает UnmanagedTab->SetLayoutIdentifier( FTabId(NewTabId, LastDocumentUID++) )
1968 Если (bTabNotManaged)
1970   Вызывает OpenUnmanagedTab(PlaceholderId, SearchPreference, UnmanagedTab)
1973 Вызывает DrawAttention(UnmanagedTab)
1974 Если (bPlaySpawnAnim)
1976   Вызывает UnmanagedTab->PlaySpawnAnim()
```

<a id="sym-1555659"></a>

## FTabManager::OpenUnmanagedTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 1980 · function

```
void FTabManager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

AST · строки 1980–2005

```
1982 Объявляет — TSharedPtr<SDockTab> LiveTab = SearchPreference.Search(*this, PlaceholderId, UnmanagedTab);
1984 Если (LiveTab.IsValid())
1986   Вызывает LiveTab->GetParent()->GetParentDockTabStack()->OpenTab( UnmanagedTab )
1988 Иначе
1990   Объявляет — TSharedPtr<SDockingTabStack> StackToSpawnIn = AttemptToOpenTab( PlaceholderId, true );
1991   Если (StackToSpawnIn.IsValid())
1993     Вызывает StackToSpawnIn->OpenTab(UnmanagedTab)
1995   Иначе
1997     Вызывает UE_LOGF(LogTabManager, Warning, "Unable to insert tab '%ls'.", *(PlaceholderId.ToString()))
1998     Записывает в LiveTab значение InvokeTab_Internal( FTabId( PlaceholderId ) )
1999     Если (LiveTab.IsValid())
2001       Вызывает LiveTab->GetParent()->GetParentDockTabStack()->OpenTab( UnmanagedTab )
```

<a id="sym-1555660"></a>

## FTabManager::FTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2007 · function

```
FTabManager::FTabManager(const TSharedPtr<SDockTab> & InOwnerTab,const TSharedRef<FTabSpawner> & InNomadTabSpawner)
```

AST · строки 2007–2015

```
2008 Инициализирует — : NomadTabSpawner(InNomadTabSpawner) , OwnerTabPtr( InOwnerTab ) , PrivateApi( MakeShareable(new FPrivateApi(*this)) ) , LastDocumentUID( 0 ) , TabPermissionList( MakeShareable(new FNamePermissionList()) )
2014 Записывает в LocalWorkspaceMenuRoot значение FWorkspaceItem::NewGroup(LOCTEXT("LocalWorkspaceRoot", "Local Workspace Root"))
```

<a id="sym-1555661"></a>

## FTabManager::RestoreArea

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2017 · function

```
TSharedPtr<SDockingArea> FTabManager::RestoreArea(const TSharedRef<FArea> & AreaToRestore,const TSharedPtr<SWindow> & InParentWindow,const bool bEmbedTitleAreaContent,const EOutputCanBeNullptr OutputCanBeNullptr,bool bForceOpenWindowIfNeeded)
```

AST · строки 2017–2049

```
2020 Объявляет — FSidebarTabLists SidebarTabs;
2022 Вызывает TemporarilySidebaredTabs.Empty()
2024 Если (TSharedPtr<SDockingNode> RestoredNode = RestoreArea_Helper(AreaToRestore, InParentWindow, bEmbedTitleAreaContent, SidebarTabs, OutputCanBeNullptr, bForceOpenWindowIfNeeded))
2026   Объявляет — TSharedRef<SDockingArea> RestoredArea = StaticCastSharedRef<SDockingArea>(RestoredNode->AsShared());
2028   Вызывает RestoredArea->CleanUp(SDockingNode::TabRemoval_None)
2030   Вызывает RestoredArea->AddSidebarTabsFromRestoredLayout(SidebarTabs)
2032   Перебор — for (const TSharedRef<SDockTab>& Tab : SidebarTabs.LeftSidebarTabs)
2034     Вызывает TemporarilySidebaredTabs.Add(Tab)
2037   Перебор — for (const TSharedRef<SDockTab>& Tab : SidebarTabs.RightSidebarTabs)
2039     Вызывает TemporarilySidebaredTabs.Add(Tab)
2042   Возвращает RestoredArea
2044 Иначе
2046   Вызывает check(OutputCanBeNullptr != EOutputCanBeNullptr::Never)
2047   Возвращает nullptr
```

<a id="sym-1555662"></a>

## FTabManager::RestoreArea_Helper

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2051 · function

```
TSharedPtr<SDockingNode> FTabManager::RestoreArea_Helper(const TSharedRef<FLayoutNode> & LayoutNode,const TSharedPtr<SWindow> & ParentWindow,const bool bEmbedTitleAreaContent,FSidebarTabLists & OutSidebarTabs,const EOutputCanBeNullptr OutputCanBeNullptr,bool bForceOpenWindowIfNeeded)
```

AST с фрагментами · строки 2051–2367

```
2054 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTabManager::RestoreArea_Helper)
2056 Ветка препроцессора — #if WITH_EDITOR
2057   Объявляет — FSlateApplication::FScopedPreventDebuggingMode Scope(LOCTEXT("RestoringTabsDebugScope", "Disabling debug due to being in tab restore, breakpoints in constructors can infinitely stall during restore."));
2060 Объявляет — TSharedPtr<FTabManager::FStack> NodeAsStack = LayoutNode->AsStack();
2061 Объявляет — TSharedPtr<FTabManager::FSplitter> NodeAsSplitter = LayoutNode->AsSplitter();
2062 Объявляет — TSharedPtr<FTabManager::FArea> NodeAsArea = LayoutNode->AsArea();
2063 Объявляет — const bool bCanOutputBeNullptr = (OutputCanBeNullptr != EOutputCanBeNullptr::Never);
2065 Если (NodeAsStack.IsValid())
2067   Объявляет — TSharedPtr<SDockTab> WidgetToActivate;
2069   Объявляет — TSharedPtr<SDockingTabStack> NewStackWidget;
2071   Объявляет — bool bIsNewStackWidgetInit = false;
2073   Если (OutputCanBeNullptr == EOutputCanBeNullptr::Never)
2075     Записывает в bIsNewStackWidgetInit значение true
2078   Иначе
2078     Если (OutputCanBeNullptr == EOutputCanBeNullptr::IfNoTabValid)
2081       Перебор — for (const FTab& SomeTab : NodeAsStack->Tabs)
2083         Если (IsValidTabForSpawning(SomeTab))
2085           Записывает в bIsNewStackWidgetInit значение true
2086           Выходит из ближайшего цикла или switch — break;
2092     Иначе
2092       Если (OutputCanBeNullptr != EOutputCanBeNullptr::IfNoOpenTabValid)
2094         Вызывает check(false)
2097   Если (bIsNewStackWidgetInit)
2099     Записывает в NewStackWidget значение SNew(SDockingTabStack, NodeAsStack.ToSharedRef())
2100     Вызывает NewStackWidget->SetSizeCoefficient(LayoutNode->GetSizeCoefficient())
2103   Перебор — for (FTab& SomeTab : NodeAsStack->Tabs)
2105     Если ((SomeTab.TabState == ETabState::OpenedTab || SomeTab.TabState == ETabState::SidebarTab) && IsValidTabForSpawning(SomeTab))
2107       Объявляет — const bool bCanUnrecognizedTabBeNullptr = true;
2108       Объявляет — const TSharedPtr<SDockTab> NewTabWidget = SpawnTab(SomeTab.TabId, ParentWindow, bCanUnrecognizedTabBeNullptr);
2109       Объявляет — TSharedPtr<FTabSpawnerEntry> Spawner = FindTabSpawnerFor(SomeTab.TabId.TabType);
2111       Если (NewTabWidget.IsValid())
2113         Если (SomeTab.TabId == NodeAsStack->ForegroundTabId)
2115           Вызывает ensure(SomeTab.TabState == ETabState::OpenedTab)
2116           Записывает в WidgetToActivate значение NewTabWidget
2120         Если (!NewStackWidget)
2122           Записывает в NewStackWidget значение SNew(SDockingTabStack, NodeAsStack.ToSharedRef())
2123           Вызывает NewStackWidget->SetSizeCoefficient(LayoutNode->GetSizeCoefficient())
2128         Если (!SomeTab.bIsLockedInPlace.IsSet() && Spawner->bIsLocked.IsSet())
2130           Вызывает NewStackWidget->SetTabLocked(NewTabWidget.ToSharedRef(), Spawner->bIsLocked.GetValue())
2133         Если (SomeTab.TabState == ETabState::OpenedTab)
2135           Вызывает NewStackWidget->AddTabWidget(NewTabWidget.ToSharedRef())
2137         Иначе
2140           Вызывает NewStackWidget->AddSidebarTab(NewTabWidget.ToSharedRef())
2141           Если (SomeTab.SidebarLocation == ESidebarLocation::Left)
2143             Вызывает OutSidebarTabs.LeftSidebarTabs.Add(NewTabWidget.ToSharedRef())
2145           Иначе
2147             Вызывает ensure(SomeTab.SidebarLocation == ESidebarLocation::Right)
2148             Вызывает OutSidebarTabs.RightSidebarTabs.Add(NewTabWidget.ToSharedRef())
2155   Если (WidgetToActivate.IsValid())
2157     Вызывает WidgetToActivate->ActivateInParent(ETabActivationCause::SetDirectly)
2159     Если ((WidgetToActivate->GetTabRole() == ETabRole::MajorTab || WidgetToActivate->GetTabRole() == ETabRole::NomadTab) && ParentWindow.IsValid() && ParentWindow != FGlobalTabmanager::Get()->GetRootWindow())
2162       Вызывает ParentWindow->SetTitle(WidgetToActivate->GetTabLabel())
2166   Возвращает NewStackWidget
2169 Иначе
2169   Если ( NodeAsArea.IsValid() )
2171     Объявляет — const bool bDockNeedsNewWindow = NodeAsArea.IsValid() && !(NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_NoWindow || NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_ParentSpecified);
2175     Объявляет — TSharedPtr<SDockingArea> NewDockAreaWidget;
2177     Если ( bDockNeedsNewWindow )
2181       Объявляет — const bool bIsChildWindow = ParentWindow.IsValid();
2183       Объявляет — const bool bAutoPlacement = (NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_Automatic);
2184       Объявляет — TSharedRef<SWindow> NewWindow = (bAutoPlacement) ? SNew(SWindow) .AutoCenter( EAutoCenter::PreferredWorkArea ) .ClientSize( NodeAsArea->UnscaledWindowSize ) .CreateTitleBar( false ) #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS // this is needed to allow Slate-rendered Metal views to show up on XCode's view debugger // and for multi-view rendering to function properly .SupportsTransparency(EWindowTransparency::PerPixel) #endif .IsInitiallyMaximized( NodeAsArea->bIsMaximized ) : SNew(SWindow) .AutoCenter( EAutoCenter::None ) .ScreenPosition( NodeAsArea->UnscaledWindowPosition ) .ClientSize( NodeAsArea->UnscaledWindowSize ) .CreateTitleBar( false )
2200       Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
2203         Фрагмент с неоднозначным синтаксисом — .
2203         Вызывает SupportsTransparency(EWindowTransparency::PerPixel) #endif .IsInitiallyMaximized( NodeAsArea->bIsMaximized )
2208         Вызывает NewWindow->SetTitle(FGlobalTabmanager::Get()->GetApplicationTitle())
2213         Если (bIsChildWindow)
2215           Вызывает FSlateApplication::Get().AddWindowAsNativeChild(NewWindow, ParentWindow.ToSharedRef())
2217         Иначе
2219           Вызывает FSlateApplication::Get().AddWindow(NewWindow)
2222         Объявляет — TArray<TSharedRef<SDockingNode>> DockingNodes;
2223         Если (CanRestoreSplitterContent(DockingNodes, NodeAsArea.ToSharedRef(), NewWindow, OutSidebarTabs, OutputCanBeNullptr))
2225           Вызывает NewWindow->SetContent(SAssignNew(NewDockAreaWidget, SDockingArea, SharedThis(this), NodeAsArea.ToSharedRef()).ParentWindow(NewWindow))
2228           Если (!bCanOutputBeNullptr)
2230             Вызывает RestoreSplitterContent(NodeAsArea.ToSharedRef(), NewDockAreaWidget.ToSharedRef(), NewWindow, OutSidebarTabs)
2232           Иначе
2234             Вызывает RestoreSplitterContent(DockingNodes, NewDockAreaWidget.ToSharedRef())
2237           Если (bIsChildWindow)
2240             Объявляет — const int32 TotalNumTabs = NewDockAreaWidget->GetNumTabs();
2243             Если (TotalNumTabs == 0 && !bForceOpenWindowIfNeeded)
2245               Вызывает NewWindow->RequestDestroyWindow()
2249         Иначе
2251           Вызывает NewWindow->RequestDestroyWindow()
2254     Иначе
2256       Если (NodeAsArea->WindowPlacement == FArea::EWindowPlacementInternal::Placement_ParentSpecified)
2258         Если (ParentWindow)
2264           Объявляет — const float DPIScaleFactor = ParentWindow->GetDPIScaleFactor();
2265           Объявляет — UE::Slate::FDeprecateVector2DResult WindowSize = ParentWindow->GetWindowSizeFromClientSize(NodeAsArea->UnscaledWindowSize * DPIScaleFactor, DPIScaleFactor);
2266           Объявляет — FVector2D WindowPosition = NodeAsArea->UnscaledWindowPosition * DPIScaleFactor;
2269           Объявляет — FDisplayMetrics DisplayMetrics;
2270           Вызывает FSlateApplicationBase::Get().GetCachedDisplayMetrics(DisplayMetrics)
2271           Объявляет — const FPlatformRect& VirtualDisplayRect = DisplayMetrics.VirtualDisplayRect;
2273           Если (WindowPosition.X < VirtualDisplayRect.Left || WindowPosition.X >= VirtualDisplayRect.Right || WindowPosition.Y < VirtualDisplayRect.Top || WindowPosition.Y >= VirtualDisplayRect.Bottom)
2279             Объявляет — FSlateRect PreferredWorkArea = FSlateApplicationBase::Get().GetPreferredWorkArea();
2280             Записывает в WindowSize значение PreferredWorkArea.GetSize()
2281             Записывает в WindowPosition.X значение PreferredWorkArea.Left
2282             Записывает в WindowPosition.Y значение PreferredWorkArea.Top
2285           Вызывает ParentWindow->ReshapeWindow(WindowPosition, WindowSize)
2286           Если (NodeAsArea->bIsMaximized)
2288             Вызывает ParentWindow->Maximize()
2293       Объявляет — TArray<TSharedRef<SDockingNode>> DockingNodes;
2294       Если (CanRestoreSplitterContent(DockingNodes, NodeAsArea.ToSharedRef(), ParentWindow, OutSidebarTabs, OutputCanBeNullptr))
2296         Вызывает SAssignNew(NewDockAreaWidget, SDockingArea, SharedThis(this), NodeAsArea.ToSharedRef()) // We only want to set a parent window on this dock area, if we need to have title area content // embedded within it. SDockingArea assumes that if it has a parent window set, then it needs to have // title area content .ParentWindow(bEmbedTitleAreaContent ? ParentWindow : TSharedPtr<SWindow>()) // Never manage these windows, even if a parent window is set. The owner will take care of // destroying these windows. .ShouldManageParentWindow(false)
2306         Если (!bCanOutputBeNullptr)
2308           Вызывает RestoreSplitterContent(NodeAsArea.ToSharedRef(), NewDockAreaWidget.ToSharedRef(), ParentWindow, OutSidebarTabs)
2310         Иначе
2312           Вызывает RestoreSplitterContent(DockingNodes, NewDockAreaWidget.ToSharedRef())
2317     Если (NewDockAreaWidget && !NodeAsArea->ActivePanelDrawerTab.TabId.TabType.IsNone())
2319       Объявляет — TSharedPtr<SDockTab> InvokedTab;
2320       Если (CanInvokeInPanelDrawer(NodeAsArea->ActivePanelDrawerTab.TabId, NewDockAreaWidget, InvokedTab, false))
2322         Объявляет — TSharedPtr<SDockingArea> OtherDockingArea = InvokedTab->GetDockArea();
2324         Если (!OtherDockingArea || OtherDockingArea->GetPanelDrawerHostedTab() != InvokedTab)
2327           Объявляет — TSharedRef<UE::Slate::Private::FPanelDrawerData> PanelDrawerData = MakeShared<UE::Slate::Private::FPanelDrawerData>();
2328           Записывает в PanelDrawerData->Size значение NodeAsArea->ActivePanelDrawerTab.Size
2329           Записывает в PanelDrawerData->HostedTab значение MoveTemp(InvokedTab)
2330           Вызывает NewDockAreaWidget->SetPanelDrawerHiddenActiveTab(MoveTemp(PanelDrawerData))
2335     Возвращает NewDockAreaWidget
2337   Иначе
2337     Если ( NodeAsSplitter.IsValid() )
2339       Объявляет — TArray<TSharedRef<SDockingNode>> DockingNodes;
2340       Если (CanRestoreSplitterContent(DockingNodes, NodeAsSplitter.ToSharedRef(), ParentWindow, OutSidebarTabs, OutputCanBeNullptr))
2342         Объявляет — TSharedRef<SDockingSplitter> NewSplitterWidget = SNew( SDockingSplitter, NodeAsSplitter.ToSharedRef() );
2343         Вызывает NewSplitterWidget->SetSizeCoefficient(LayoutNode->GetSizeCoefficient())
2345         Если (!bCanOutputBeNullptr)
2347           Вызывает RestoreSplitterContent(NodeAsSplitter.ToSharedRef(), NewSplitterWidget, ParentWindow, OutSidebarTabs)
2349         Иначе
2351           Вызывает RestoreSplitterContent(DockingNodes, NewSplitterWidget)
2353         Возвращает NewSplitterWidget
2355       Иначе
2357         Возвращает nullptr
2360     Иначе
2362       Вызывает ensureMsgf( false, TEXT("Unexpected node type") )
2363       Объявляет — TSharedRef<SDockingTabStack> NewStackWidget = SNew(SDockingTabStack, FTabManager::NewStack());
2364       Вызывает NewStackWidget->OpenTab(SpawnTab(FName(NAME_None), ParentWindow, bCanOutputBeNullptr).ToSharedRef())
2365       Возвращает NewStackWidget
```

<a id="sym-1555663"></a>

## FTabManager::CanRestoreSplitterContent

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2369 · function

```
bool FTabManager::CanRestoreSplitterContent(TArray<TSharedRef<SDockingNode>> & DockingNodes,const TSharedRef<FSplitter> & SplitterNode,const TSharedPtr<SWindow> & ParentWindow,FSidebarTabLists & OutSidebarTabs,const EOutputCanBeNullptr OutputCanBeNullptr)
```

AST · строки 2369–2388

```
2371 Если (OutputCanBeNullptr == EOutputCanBeNullptr::Never)
2373   Возвращает true
2375 Вызывает DockingNodes.Empty()
2377 Перебор — for ( const TSharedRef<FLayoutNode>& ThisChildNode : SplitterNode->GetChildNodes() )
2379   Объявляет — const bool bEmbedTitleAreaContent = false;
2380   Объявляет — const TSharedPtr<SDockingNode> ThisChildNodeWidget = RestoreArea_Helper(ThisChildNode, ParentWindow, bEmbedTitleAreaContent, OutSidebarTabs, OutputCanBeNullptr);
2381   Если (ThisChildNodeWidget)
2383     Объявляет — const TSharedRef<SDockingNode> ThisChildNodeWidgetRef = StaticCastSharedRef<SDockingNode>(ThisChildNodeWidget->AsShared());
2384     Вызывает DockingNodes.Add(ThisChildNodeWidgetRef)
2387 Возвращает (DockingNodes.Num() > 0)
```

<a id="sym-1555664"></a>

## FTabManager::RestoreSplitterContent

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2390 · function

```
void FTabManager::RestoreSplitterContent(const TArray<TSharedRef<SDockingNode>> & DockingNodes,const TSharedRef<SDockingSplitter> & SplitterWidget)
```

AST · строки 2390–2396

```
2392 Перебор — for (const TSharedRef<SDockingNode>& DockingNode : DockingNodes)
2394   Вызывает SplitterWidget->AddChildNode(DockingNode, INDEX_NONE)
```

<a id="sym-1555665"></a>

## FTabManager::RestoreSplitterContent

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2398 · function

```
void FTabManager::RestoreSplitterContent(const TSharedRef<FSplitter> & SplitterNode,const TSharedRef<SDockingSplitter> & SplitterWidget,const TSharedPtr<SWindow> & ParentWindow,FSidebarTabLists & OutSidebarTabs)
```

AST · строки 2398–2412

```
2401 Перебор — for ( const TSharedRef<FLayoutNode>& ThisChildNode : SplitterNode->GetChildNodes() )
2403   Объявляет — const bool bEmbedTitleAreaContent = false;
2404   Объявляет — TSharedPtr<SDockingNode> ThisChildNodeWidget = RestoreArea_Helper(ThisChildNode, ParentWindow, bEmbedTitleAreaContent, OutSidebarTabs);
2405   Вызывает check(ThisChildNodeWidget.IsValid())
2406   Если (ThisChildNodeWidget)
2408     Объявляет — const TSharedRef<SDockingNode> ThisChildNodeWidgetRef = StaticCastSharedRef<SDockingNode>(ThisChildNodeWidget->AsShared());
2409     Вызывает SplitterWidget->AddChildNode( ThisChildNodeWidgetRef, INDEX_NONE )
```

<a id="sym-1555666"></a>

## FTabManager::HasTabSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2414 · function

```
bool FTabManager::HasTabSpawner(FName TabId) const
```

AST · строки 2414–2424

```
2417 Объявляет — const TSharedRef<FTabSpawnerEntry>* Spawner = TabSpawner.Find(TabId);
2418 Если (Spawner == nullptr)
2420   Записывает в Spawner значение NomadTabSpawner->Find(TabId)
2423 Возвращает Spawner != nullptr
```

<a id="sym-1555667"></a>

## FTabManager::GetTabPermissionList

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2426 · function

```
TSharedRef<FNamePermissionList> & FTabManager::GetTabPermissionList()
```

Границы Ctags · строки 2426–2429

```
2428 Возвращает TabPermissionList
```

<a id="sym-1555668"></a>

## FTabManager::IsValidTabForSpawning

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2431 · function

```
bool FTabManager::IsValidTabForSpawning(const FTab & SomeTab) const
```

AST · строки 2431–2441

```
2433 Если (!IsAllowedTab(SomeTab.TabId))
2435   Возвращает false
2439 Объявляет — TSharedRef<FTabSpawnerEntry>* NomadSpawner = NomadTabSpawner->Find( SomeTab.TabId.TabType );
2440 Возвращает ( !NomadSpawner || !NomadSpawner->Get().IsSoleTabInstanceSpawned() || NomadSpawner->Get().OnFindTabToReuse.IsBound() )
```

<a id="sym-1555669"></a>

## FTabManager::IsAllowedTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2443 · function

```
bool FTabManager::IsAllowedTab(const FTabId & TabId) const
```

AST · строки 2443–2461

```
2445 Объявляет — bool bAllowed = true;
2448 Если (bReadOnly)
2450   Объявляет — TOptional<ETabReadOnlyBehavior> TabReadOnlyBehavior = GetTabReadOnlyBehavior(TabId);
2452   Если (TabReadOnlyBehavior.IsSet())
2454     Обновляет bAllowed операцией &= с (TabReadOnlyBehavior.GetValue() != ETabReadOnlyBehavior::Hidden)
2458 Обновляет bAllowed операцией &= с IsAllowedTabType(TabId.TabType)
2460 Возвращает bAllowed
```

<a id="sym-1555670"></a>

## FTabManager::GetTabReadOnlyBehavior

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2463 · function

```
TOptional<ETabReadOnlyBehavior> FTabManager::GetTabReadOnlyBehavior(const FTabId & TabId) const
```

AST · строки 2463–2470

```
2465 Если (const TSharedPtr<const FTabSpawnerEntry> Spawner = FindTabSpawnerFor(TabId.TabType))
2467   Возвращает Spawner->ReadOnlyBehavior
2469 Возвращает TOptional<ETabReadOnlyBehavior>()
```

<a id="sym-1555671"></a>

## FTabManager::IsAllowedTabType

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2472 · function

```
bool FTabManager::IsAllowedTabType(const FName TabType) const
```

AST · строки 2472–2480

```
2474 Объявляет — const bool bIsAllowed = TabType == NAME_None || TabPermissionList->PassesFilter(TabType);
2475 Если (!bIsAllowed)
2477   Вызывает UE_LOGF(LogSlate, Verbose, "Disallowed Tab: %ls", *TabType.ToString())
2479 Возвращает bIsAllowed
```

<a id="sym-1555672"></a>

## FTabManager::IsTabAllowedInSidebar

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2482 · function

```
bool FTabManager::IsTabAllowedInSidebar(const FTabId TabId) const
```

AST · строки 2482–2490

```
2484 Если (const TSharedPtr<const FTabSpawnerEntry> Spawner = FindTabSpawnerFor(TabId.TabType))
2486   Возвращает Spawner->CanSidebarTab()
2489 Возвращает false
```

<a id="sym-1555673"></a>

## FTabManager::ToggleSidebarOpenTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2492 · function

```
void FTabManager::ToggleSidebarOpenTabs(const TSet<FTabId> & InExceptions)
```

AST · строки 2492–2567

```
2494 Объявляет — bool bHasSidebarTabs = !TemporarilySidebaredTabs.IsEmpty();
2497 Если (bHasSidebarTabs)
2499   Объявляет — bool bHasOnlyExceptions = true;
2501   Перебор — for (const TWeakPtr<SDockTab>& WeakTab : TemporarilySidebaredTabs)
2503     Если (TSharedPtr<SDockTab> Tab = WeakTab.Pin())
2505       Объявляет — const FTabId TabId = Tab->GetLayoutIdentifier();
2506       Если (!InExceptions.Contains(TabId))
2508         Записывает в bHasOnlyExceptions значение false
2509         Выходит из ближайшего цикла или switch — break;
2514   Если (bHasOnlyExceptions)
2516     Записывает в bHasSidebarTabs значение false
2520 Если (!bHasSidebarTabs)
2523   Цикл — for (int32 AreaIndex = 0; AreaIndex < DockAreas.Num(); ++AreaIndex)
2525     Объявляет — TSharedPtr<SDockingArea> SomeDockArea = DockAreas[AreaIndex].Pin();
2527     Если (SomeDockArea.IsValid() && SomeDockArea->CanHaveSidebar())
2529       Объявляет — TArray<TSharedRef<SDockTab>> AllTabs = SomeDockArea->GetAllChildTabs();
2530       Перебор — for (TSharedRef<SDockTab>& Tab : AllTabs)
2532         Объявляет — const FTabId TabId = Tab->GetLayoutIdentifier();
2533         Если (!InExceptions.Contains(TabId) && IsTabAllowedInSidebar(Tab->GetLayoutIdentifier()) && !SomeDockArea->IsTabInSidebar(Tab) && Tab->GetParentDockTabStack()->CanMoveTabToSideBar(Tab))
2538           Вызывает Tab->GetParentDockTabStack()->MoveTabToSidebar(Tab)
2539           Вызывает TemporarilySidebaredTabs.Add(Tab)
2546 Иначе
2548   Цикл — for (auto It = TemporarilySidebaredTabs.CreateIterator(); It; ++It)
2550     Если (TSharedPtr<SDockTab> Tab = It->Pin())
2552       Объявляет — const FTabId TabId = Tab->GetLayoutIdentifier();
2553       Если (!InExceptions.Contains(TabId))
2555         Вызывает Tab->GetParentDockTabStack()->GetDockArea()->RestoreTabFromSidebar(Tab.ToSharedRef())
2556         Вызывает It.RemoveCurrent()
2559     Иначе
2561       Вызывает It.RemoveCurrent()
2566 Вызывает OnToggleTemporarilySidebaredTabs.Broadcast(!bHasSidebarTabs, InExceptions)
```

<a id="sym-1555674"></a>

## FTabManager::SpawnTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2569 · function

```
TSharedPtr<SDockTab> FTabManager::SpawnTab(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,const bool bCanOutputBeNullptr)
```

AST · строки 2569–2668

```
2571 Объявляет — TSharedPtr<SDockTab> NewTabWidget;
2574 Объявляет — bool bSpawningAllowedBySpawner = true;
2576 Объявляет — TSharedPtr<FTabSpawnerEntry> Spawner = FindTabSpawnerFor(TabId.TabType);
2577 Если ( Spawner.IsValid() )
2579   Если (Spawner->CanSpawnTab.IsBound())
2581     Записывает в bSpawningAllowedBySpawner значение Spawner->CanSpawnTab.Execute(FSpawnTabArgs(ParentWindow, TabId))
2584   Если (bSpawningAllowedBySpawner && (!Spawner->SpawnedTabPtr.IsValid() || Spawner->OnFindTabToReuse.IsBound()))
2586     Записывает в NewTabWidget значение Spawner->OnSpawnTab.Execute(FSpawnTabArgs(ParentWindow, TabId))
2588     Если (PendingMainNonClosableTab && NewTabWidget == PendingMainNonClosableTab)
2590       Записывает в PendingMainNonClosableTab значение nullptr
2591       Записывает в MainNonCloseableTabID значение TabId
2594     Если (FGlobalTabmanager::Get()->GetShouldUseMiddleEllipsisForDockTabLabel())
2596       Вызывает NewTabWidget->SetTabLabelOverflowPolicy(ETextOverflowPolicy::MiddleEllipsis)
2599     Вызывает NewTabWidget->SetLayoutIdentifier(TabId)
2601     Объявляет — const FText Label = GetTabLabelBasedOnSpawner(Spawner);
2603     Вызывает NewTabWidget->ProvideDefaultLabel(Label)
2604     Вызывает NewTabWidget->ProvideDefaultIcon(Spawner->GetIcon().GetIcon())
2605     Вызывает NewTabWidget->SetIsTabNameHidden(Spawner->IsTabNameHidden())
2608     Записывает в Spawner->SpawnedTabPtr значение NewTabWidget
2610   Иначе
2613     Записывает в bSpawningAllowedBySpawner значение false
2618 Если (bSpawningAllowedBySpawner && !NewTabWidget.IsValid())
2624   Объявляет — FString StringToDisplay = GetTabLabelBasedOnSpawner(Spawner).ToString();
2626   Если (StringToDisplay.IsEmpty() && !(Spawner.IsValid() && Spawner->IsTabNameHidden()))
2628     Записывает в StringToDisplay значение FString("Unknown")
2631   Если (!bCanOutputBeNullptr)
2633     Вызывает UE_LOGF(LogSlate, Log, "The tab \"%ls\" attempted to spawn in layout '%ls' but failed for some reason. An \"unrecognized tab\" will be returned instead.", *StringToDisplay, *ActiveLayoutName.ToString() )
2637     Записывает в NewTabWidget значение SNew(SDockTab) .Label( TabId.ToText() ) .ShouldAutosize( false ) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text( NSLOCTEXT("TabManagement", "Unrecognized", "unrecognized tab") ) ] ]
2650     Объявляет — const FTabId UnrecognizedId(FName("Unrecognized"), ETabIdFlags::None);
2651     Вызывает NewTabWidget->SetLayoutIdentifier(UnrecognizedId)
2654   Иначе
2656     Вызывает UE_LOGF(LogSlate, Log, "The tab \"%ls\" attempted to spawn in layout '%ls' but failed for some reason. It will not be displayed.", *StringToDisplay, *ActiveLayoutName.ToString() )
2662 Если (NewTabWidget.IsValid())
2664   Вызывает NewTabWidget->SetTabManager(SharedThis(this))
2667 Возвращает NewTabWidget
```

<a id="sym-1555675"></a>

## FTabManager::FindExistingLiveTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2670 · function

```
TSharedPtr<SDockTab> FTabManager::FindExistingLiveTab(const FTabId & TabId) const
```

AST · строки 2670–2703

```
2672 Цикл — for ( int32 AreaIndex = 0; AreaIndex < DockAreas.Num(); ++AreaIndex )
2674   Объявляет — const TSharedPtr<SDockingArea> SomeDockArea = DockAreas[ AreaIndex ].Pin();
2675   Если ( SomeDockArea.IsValid() )
2677     Объявляет — TArray< TSharedRef<SDockTab> > ChildTabs = SomeDockArea->GetAllChildTabs();
2678     Вызывает ChildTabs.Append(SomeDockArea->GetAllSidebarTabs())
2679     Цикл — for (int32 ChildTabIndex=0; ChildTabIndex < ChildTabs.Num(); ++ChildTabIndex)
2681       Если ( TabId == ChildTabs[ChildTabIndex]->GetLayoutIdentifier() )
2683         Возвращает ChildTabs[ChildTabIndex]
2687     Если (TSharedPtr<SDockTab> Tab = SomeDockArea->GetPanelDrawerSystemHostedTab(TabId))
2689       Возвращает Tab
2694 Если (TabId.InstanceId == INDEX_NONE)
2696   Если (const TSharedRef<SDockTab>* TabPtr = PanelDrawerActiveHiddenTabs.Find(TabId))
2698     Возвращает *TabPtr
2702 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1555676"></a>

## FTabManager::TryOpenTabInPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2705 · function

```
TSharedPtr<SDockTab> FTabManager::TryOpenTabInPanelDrawer(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel)
```

Возвращает результат InvokeTabInPanelDrawer с аргументами TabId, false, ParentWindow, bForceInDrawerPanel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2705–2708

```
2707 Возвращает InvokeTabInPanelDrawer(TabId, false, ParentWindow, bForceInDrawerPanel)
```

<a id="sym-1555677"></a>

## FTabManager::TryToggleTabInPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2710 · function

```
TSharedPtr<SDockTab> FTabManager::TryToggleTabInPanelDrawer(const FTabId & TabId,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel)
```

Возвращает результат InvokeTabInPanelDrawer с аргументами TabId, true, ParentWindow, bForceInDrawerPanel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2710–2713

```
2712 Возвращает InvokeTabInPanelDrawer(TabId, true, ParentWindow, bForceInDrawerPanel)
```

<a id="sym-1555678"></a>

## FTabManager::InvokeTabInPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2715 · function

```
TSharedPtr<SDockTab> FTabManager::InvokeTabInPanelDrawer(const FTabId & TabId,bool bToggleIfActiveInDrawer,const TSharedPtr<SWindow> & ParentWindow,bool bForceInDrawerPanel)
```

AST · строки 2715–2766

```
2717 Объявляет — TSharedPtr<SDockingArea> DockingArea = GetDockingAreaForPanelDrawer(ParentWindow);
2718 Если ( DockingArea && DockingArea->HasPanelDrawer())
2720   Объявляет — TSharedPtr<SDockTab> InvokedTab;
2721   Если (CanInvokeInPanelDrawer(TabId, DockingArea, InvokedTab, bForceInDrawerPanel))
2723     Если (DockingArea->IsPanelDrawerOpen() && DockingArea->GetPanelDrawerHostedTab() == InvokedTab)
2725       Если (bToggleIfActiveInDrawer)
2728         Если (TSharedPtr<SDockingArea> OtherDockingArea = InvokedTab->GetDockArea())
2730           Вызывает OtherDockingArea->ClosePanelDrawer()
2732         Иначе
2734           Вызывает ensure(false)
2735           Вызывает DockingArea->ClosePanelDrawer()
2738       Иначе
2740         Вызывает InvokeTab_DrawAttentionToTab(InvokedTab)
2743       Возвращает InvokedTab
2746     Если (TSharedPtr<SDockingArea> OtherDockingArea = InvokedTab->GetDockArea())
2748       Если (OtherDockingArea->GetPanelDrawerHostedTab() == InvokedTab)
2750         Вызывает OtherDockingArea->ClosePanelDrawerForTransfer()
2754     Если (bForceInDrawerPanel)
2756       Вызывает InvokedTab->RemoveTabFromParent_Internal()
2759     Вызывает SetTabInPanelDrawer(InvokedTab, DockingArea, ParentWindow)
2760     Возвращает InvokedTab
2765 Возвращает TryInvokeTab(TabId)
```

<a id="sym-1555679"></a>

## FTabManager::CanInvokeInPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2768 · function

```
bool FTabManager::CanInvokeInPanelDrawer(const FTabId & TabId,const TSharedPtr<SDockingArea> & DockingArea,TSharedPtr<SDockTab> & OutTab,bool bForceInPanelDrawer)
```

AST · строки 2768–2818

```
2770 Если (!CVarPanelDrawerToggle.GetValueOnGameThread())
2772   Возвращает false
2775 Если (!InvokeTab_CanInvokeTab(TabId))
2777   Возвращает {}
2780 Объявляет — TSharedPtr<SDockTab> ExistingTab = InvokeTab_FindOrReuseExistingTab(TabId);
2782 Если (ExistingTab.IsValid())
2784   Записывает в OutTab значение ExistingTab
2787   Если (ExistingTab->GetTabRole() == ETabRole::NomadTab)
2789     Объявляет — bool bShouldOpenDrawer = ExistingTab->GetTabManagerPtr()->RemoveFromHiddenPanelDrawerTabs(ExistingTab);
2791     Если (TSharedPtr<SDockingArea> OtherDockingArea = ExistingTab->GetDockArea())
2793       Если (OtherDockingArea->GetPanelDrawerHostedTab() == ExistingTab)
2795         Записывает в bShouldOpenDrawer значение true
2799     Обновляет bShouldOpenDrawer операцией |= с bForceInPanelDrawer
2801     Возвращает bShouldOpenDrawer
2803   Иначе
2805     Возвращает false
2810 Объявляет — const TSharedPtr<SDockTab> NewTab = SpawnTab(TabId, GetPrivateApi().GetParentWindow());
2811 Записывает в OutTab значение NewTab
2812 Если (NewTab.IsValid() && NewTab->GetTabRole() == ETabRole::NomadTab)
2814   Возвращает true
2817 Возвращает false
```

<a id="sym-1555680"></a>

## FTabManager::SetTabInPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2820 · function

```
void FTabManager::SetTabInPanelDrawer(const TSharedPtr<SDockTab> & InTab,const TSharedPtr<SDockingArea> & TargetDockingArea,const TSharedPtr<SWindow> & InWindow)
```

AST · строки 2820–2858

```
2822 Если (InTab && TargetDockingArea)
2824   Вызывает RemoveFromHiddenPanelDrawerTabs(InTab)
2826   Если (InTab->GetTabRole() == ETabRole::NomadTab)
2828     Объявляет — TSharedRef<FGlobalTabmanager> TargetManager = FGlobalTabmanager::Get();
2829     Объявляет — TSharedPtr<SDockingArea> MajorDockingArea = TargetManager->GetDockingAreaForPanelDrawer(InWindow);
2830     Если (!MajorDockingArea)
2832       Записывает в MajorDockingArea значение TargetManager->GetDockingAreaForPanelDrawer( TargetManager->GetMajorTabForTabManager(TargetDockingArea->GetTabManager())->GetParentWindow() )
2837     Если (!MajorDockingArea)
2839       Записывает в MajorDockingArea значение TargetManager->GetDockingAreaForPanelDrawer(TargetManager->GetRootWindow())
2843     Если (!ensure(MajorDockingArea))
2845       Завершает вызов без значения
2848     Объявляет — TSharedPtr<UE::Slate::Private::SPanelDrawerArea> TargetPanelDrawer = TargetDockingArea->GetPanelDrawerArea();
2849     Вызывает check(TargetPanelDrawer)
2850     Вызывает MajorDockingArea->SetPanelDrawerArea(TargetPanelDrawer.ToSharedRef())
2851     Вызывает MajorDockingArea->HostTabIntoPanelDrawer(InTab.ToSharedRef())
2853   Иначе
2855     Вызывает TargetDockingArea->HostTabIntoPanelDrawer(InTab.ToSharedRef())
```

<a id="sym-1555681"></a>

## FTabManager::OnPanelDrawerStateChanged

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2860 · function

```
void FTabManager::OnPanelDrawerStateChanged() const
```

Передаёт управление OnPanelDrawerStateChangedDelegate.Broadcast с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 2860–2863

```
2862 Вызывает OnPanelDrawerStateChangedDelegate.Broadcast(*this)
```

<a id="sym-1555682"></a>

## FTabManager::RemoveFromHiddenPanelDrawerTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2865 · function

```
bool FTabManager::RemoveFromHiddenPanelDrawerTabs(TSharedPtr<SDockTab> ExistingTab)
```

AST · строки 2865–2879

```
2867 Объявляет — bool bWasRemoved = false;
2868 Если (TSharedPtr<SDockingArea> DockingArea = ExistingTab->GetDockArea())
2870   Обновляет bWasRemoved операцией |= с DockingArea->RemoveHiddenInactivePanelDrawerTab(ExistingTab)
2873 Если (TSharedPtr<FTabManager> TabManager = ExistingTab->GetTabManagerPtr())
2875   Обновляет bWasRemoved операцией |= с TabManager->PanelDrawerActiveHiddenTabs.Remove(ExistingTab->GetLayoutIdentifier()) > 0
2878 Возвращает bWasRemoved
```

<a id="sym-1555683"></a>

## FTabManager::HandleClosingAreaPanelDrawerData

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2881 · function

```
void FTabManager::HandleClosingAreaPanelDrawerData(const TSharedPtr<SDockingArea> & ClosingDockingArea)
```

AST · строки 2881–2895

```
2883 Если (ClosingDockingArea)
2885   Объявляет — TMap<FTabId, TSharedRef<SDockTab>> PanelDrawerAliveTabs = ClosingDockingArea->GetPanelDrawerKeepAliveTabs();
2886   Перебор — for (TPair<FTabId, TSharedRef<SDockTab>>& Pair : PanelDrawerAliveTabs)
2888     Вызывает Pair.Value->SetTabManager(AsShared())
2889     Вызывает Pair.Value->SetParentDockingArea({})
2892   Вызывает ClosingDockingArea->CleanPanelDrawer()
2893   Вызывает PanelDrawerActiveHiddenTabs.Append(MoveTemp(PanelDrawerAliveTabs))
```

<a id="sym-1555684"></a>

## FTabManager::~FTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2897 · function

```
FTabManager::~FTabManager()
```

Передаёт управление ClearPendingLayoutSave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2897–2900

```
2899 Вызывает ClearPendingLayoutSave()
```

<a id="sym-1555685"></a>

## FTabManager::FindLastTabInWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2902 · function

```
TSharedPtr<SDockTab> FTabManager::FindLastTabInWindow(TSharedPtr<SWindow> Window) const
```

AST · строки 2902–2924

```
2904 Если ( Window.IsValid() )
2906   Цикл — for ( int32 AreaIndex = 0; AreaIndex < DockAreas.Num(); ++AreaIndex )
2908     Объявляет — const TSharedPtr<SDockingArea> SomeDockArea = DockAreas[AreaIndex].Pin();
2909     Если ( SomeDockArea.IsValid() )
2911       Если ( SomeDockArea->GetParentWindow() == Window )
2913         Объявляет — TArray< TSharedRef<SDockTab> > ChildTabs = SomeDockArea->GetAllChildTabs();
2914         Если ( ChildTabs.Num() > 0 )
2916           Возвращает ChildTabs[ChildTabs.Num() - 1]
2923 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1555686"></a>

## FTabManager::FindTabInLiveAreas

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2926 · function

```
TSharedPtr<class SDockingTabStack> FTabManager::FindTabInLiveAreas(const FTabMatcher & TabMatcher) const
```

AST · строки 2926–2942

```
2928 Цикл — for ( int32 AreaIndex = 0; AreaIndex < DockAreas.Num(); ++AreaIndex )
2930   Объявляет — const TSharedPtr<SDockingArea> SomeDockArea = DockAreas[ AreaIndex ].Pin();
2931   Если (SomeDockArea.IsValid())
2933     Объявляет — TSharedPtr<SDockingTabStack> TabFoundHere = FindTabInLiveArea(TabMatcher, SomeDockArea.ToSharedRef());
2934     Если ( TabFoundHere.IsValid() )
2936       Возвращает TabFoundHere
2941 Возвращает TSharedPtr<SDockingTabStack>()
```

<a id="sym-1555687"></a>

## FTabManager::FindTabInLiveArea

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2944 · function

```
TSharedPtr<class SDockingTabStack> FTabManager::FindTabInLiveArea(const FTabMatcher & TabMatcher,const TSharedRef<SDockingArea> & InArea)
```

AST · строки 2944–2958

```
2946 Объявляет — TArray< TSharedRef<SDockingTabStack> > AllTabStacks;
2947 Вызывает GetAllStacks(InArea, AllTabStacks)
2949 Цикл — for (int32 StackIndex = 0; StackIndex < AllTabStacks.Num(); ++StackIndex)
2951   Если (AllTabStacks[StackIndex]->HasTab(TabMatcher))
2953     Возвращает AllTabStacks[StackIndex]
2957 Возвращает TSharedPtr<SDockingTabStack>()
```

<a id="sym-1555688"></a>

## FTabManager::GetDefaultTabWindowSize

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2960 · function

```
FVector2D FTabManager::GetDefaultTabWindowSize(const FTabId & TabId)
```

AST · строки 2960–2971

```
2962 Объявляет — FVector2D WindowSize = FTabManager::FallbackWindowSize;
2963 Объявляет — FVector2D* DefaultTabSize = FTabManager::DefaultTabWindowSizeMap.Find(TabId);
2965 Если (DefaultTabSize != nullptr)
2967   Записывает в WindowSize значение *DefaultTabSize
2970 Возвращает WindowSize
```

<a id="sym-1555689"></a>

## FTabManager::HasAnyTabWithTabId

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2973 · function

```
bool FTabManager::HasAnyTabWithTabId(const TSharedRef<FLayoutNode> & SomeNode,const FName & InTabTypeToMatch) const
```

AST · строки 2973–2980

```
2975 Возвращает HasAnyMatchingTabs(SomeNode, [this, InTabTypeToMatch](const FTab& Candidate) { return this->IsValidTabForSpawning(Candidate) && Candidate.TabId.TabType == InTabTypeToMatch; })
```

<a id="sym-1555690"></a>

## FTabManager::HasAnyTabWithTabId::__anon469147180302

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2977 · function

```
FTabManager::HasAnyTabWithTabId::__anon469147180302(const FTab& Candidate)
```

Лямбда AST · строки 2977–2979

```
2976 Захват лямбды — [this, InTabTypeToMatch]
2978 Возвращает this->IsValidTabForSpawning(Candidate) && Candidate.TabId.TabType == InTabTypeToMatch
```

<a id="sym-1555691"></a>

## FTabManager::GetAreaFromInitialLayoutWithTabType

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2982 · function

```
TSharedPtr<FTabManager::FArea> FTabManager::GetAreaFromInitialLayoutWithTabType(const FTabId & InTabIdToMatch) const
```

AST · строки 2982–2996

```
2984 Объявляет — const TSharedPtr<FTabManager::FLayout> InitialLayoutSP = FGlobalTabmanager::Get()->GetInitialLayoutSP();
2985 Если (InitialLayoutSP.IsValid())
2987   Перебор — for (const TSharedRef<FArea>& Area : InitialLayoutSP->Areas)
2989     Если (HasAnyTabWithTabId(Area, InTabIdToMatch.TabType))
2991       Возвращает Area.ToSharedPtr()
2995 Возвращает nullptr
```

<a id="sym-1555692"></a>

## FTabManager::GetAreaForTabId

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 2998 · function

```
TSharedRef<FTabManager::FArea> FTabManager::GetAreaForTabId(const FTabId & TabId)
```

AST · строки 2998–3010

```
3000 Если (const TSharedPtr<FArea> AreaFromInitiallyLoadedLayout = FGlobalTabmanager::Get()->GetAreaFromInitialLayoutWithTabType(TabId))
3004   Если ( AreaFromInitiallyLoadedLayout->DefinesPositionallySpecifiedFloatingWindow() )
3006     Возвращает AreaFromInitiallyLoadedLayout.ToSharedRef()
3009 Возвращает NewArea( GetDefaultTabWindowSize(TabId) )
```

<a id="sym-1555693"></a>

## FTabManager::GetTabLabelBasedOnSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3012 · function

```
FText FTabManager::GetTabLabelBasedOnSpawner(const TSharedPtr<FTabSpawnerEntry> & InSpawnerEntry) const
```

AST · строки 3012–3027

```
3014 Если (!InSpawnerEntry.IsValid())
3016   Возвращает FText::GetEmpty()
3019 Объявляет — FText Label = FText::GetEmpty();
3021 Если (!InSpawnerEntry->IsTabNameHidden())
3023   Записывает в Label значение InSpawnerEntry->GetDisplayName().IsEmpty() ? FText::FromName(InSpawnerEntry->TabType) : InSpawnerEntry->GetDisplayName()
3026 Возвращает Label
```

<a id="sym-1555694"></a>

## FGlobalTabmanager::SetInitialLayoutSP

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3029 · function

```
void FGlobalTabmanager::SetInitialLayoutSP(TSharedPtr<FTabManager::FLayout> InLayout)
```

Выполняет присваивание InitialLayoutSP из InLayout. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3029–3032

```
3031 Записывает в InitialLayoutSP значение InLayout
```

<a id="sym-1555695"></a>

## FGlobalTabmanager::GetInitialLayoutSP

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3034 · function

```
TSharedPtr<FTabManager::FLayout> FGlobalTabmanager::GetInitialLayoutSP()
```

AST · строки 3034–3037

```
3036 Возвращает InitialLayoutSP
```

<a id="sym-1555696"></a>

## FTabManager::HasAnyMatchingTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3039 · function

```
bool FTabManager::HasAnyMatchingTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode,const TFunctionRef<bool (const FTab & Candidate)> & Matcher)
```

AST · строки 3039–3061

```
3041 Объявляет — TSharedPtr<FTabManager::FSplitter> AsSplitter = SomeNode->AsSplitter();
3042 Объявляет — TSharedPtr<FTabManager::FStack> AsStack = SomeNode->AsStack();
3044 Если ( AsStack.IsValid() )
3046   Возвращает INDEX_NONE != AsStack->Tabs.IndexOfByPredicate(Matcher)
3048 Иначе
3050   Вызывает ensure( AsSplitter.IsValid() )
3052   Перебор — for (const TSharedRef<FTabManager::FLayoutNode>& ChildNode : AsSplitter->GetChildNodes())
3054     Если ( HasAnyMatchingTabs(ChildNode, Matcher) )
3056       Возвращает true
3059   Возвращает false
```

<a id="sym-1555697"></a>

## FTabManager::HasValidOpenTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3063 · function

```
bool FTabManager::HasValidOpenTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode) const
```

AST · строки 3063–3071

```
3066 Возвращает HasAnyMatchingTabs(SomeNode, [this](const FTab& Candidate) { return this->IsValidTabForSpawning(Candidate) && Candidate.TabState == ETabState::OpenedTab; })
```

<a id="sym-1555698"></a>

## FTabManager::HasValidOpenTabs::__anon469147180402

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3068 · function

```
FTabManager::HasValidOpenTabs::__anon469147180402(const FTab& Candidate)
```

Лямбда AST · строки 3068–3070

```
3067 Захват лямбды — [this]
3069 Возвращает this->IsValidTabForSpawning(Candidate) && Candidate.TabState == ETabState::OpenedTab
```

<a id="sym-1555699"></a>

## FTabManager::HasValidTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3073 · function

```
bool FTabManager::HasValidTabs(const TSharedRef<FTabManager::FLayoutNode> & SomeNode) const
```

AST · строки 3073–3081

```
3076 Возвращает HasAnyMatchingTabs(SomeNode, [this](const FTab& Candidate) { return this->IsValidTabForSpawning(Candidate); })
```

<a id="sym-1555700"></a>

## FTabManager::HasValidTabs::__anon469147180502

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3078 · function

```
FTabManager::HasValidTabs::__anon469147180502(const FTab& Candidate)
```

Лямбда AST · строки 3078–3080

```
3077 Захват лямбды — [this]
3079 Возвращает this->IsValidTabForSpawning(Candidate)
```

<a id="sym-1555701"></a>

## FTabManager::SetTabsTo

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3083 · function

```
void FTabManager::SetTabsTo(const TSharedRef<FTabManager::FLayoutNode> & SomeNode,const ETabState::Type NewTabState,const ETabState::Type OriginalTabState) const
```

AST · строки 3083–3108

```
3086 Объявляет — TSharedPtr<FTabManager::FStack> AsStack = SomeNode->AsStack();
3087 Если (AsStack.IsValid())
3089   Объявляет — TArray<FTab>& Tabs = AsStack->Tabs;
3090   Цикл — for (int32 TabIndex = 0; TabIndex < Tabs.Num(); ++TabIndex)
3092     Если (Tabs[TabIndex].TabState == OriginalTabState)
3094       Записывает в Tabs[TabIndex].TabState значение NewTabState
3099 Иначе
3101   Объявляет — TSharedPtr<FTabManager::FSplitter> AsSplitter = SomeNode->AsSplitter();
3102   Вызывает ensure(AsSplitter.IsValid())
3103   Цикл — for (int32 ChildIndex = 0; ChildIndex < AsSplitter->ChildNodes.Num(); ++ChildIndex)
3105     Вызывает SetTabsTo(AsSplitter->ChildNodes[ChildIndex], NewTabState, OriginalTabState)
```

<a id="sym-1555702"></a>

## FTabManager::OnTabForegrounded

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3110 · function

```
void FTabManager::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

AST · строки 3110–3113

```
3111 Пустое тело функции.
```

<a id="sym-1555703"></a>

## FTabManager::OnTabRelocated

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3115 · function

```
void FTabManager::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

AST · строки 3115–3136

```
3117 Вызывает RelocatedTab->NotifyTabRelocated()
3119 Вызывает CleanupPointerArray(DockAreas)
3120 Вызывает RemoveTabFromCollapsedAreas( FTabMatcher( RelocatedTab->GetLayoutIdentifier() ) )
3121 Цикл — for (int32 DockAreaIndex=0; DockAreaIndex < DockAreas.Num(); ++DockAreaIndex)
3123   Вызывает DockAreas[DockAreaIndex].Pin()->OnTabFoundNewHome( RelocatedTab, NewOwnerWindow.ToSharedRef() )
3126 Вызывает FGlobalTabmanager::Get()->UpdateMainMenu(RelocatedTab, true)
3128 Вызывает UpdateStats()
3130 Вызывает RequestSavePersistentLayout()
3132 Если (TSharedPtr<FTabManager> NewTabManager = RelocatedTab->GetTabManagerPtr())
3134   Вызывает NewTabManager->RequestSavePersistentLayout()
```

<a id="sym-1555704"></a>

## FTabManager::OnTabOpening

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3138 · function

```
void FTabManager::OnTabOpening(const TSharedRef<SDockTab> & TabBeingOpened)
```

AST · строки 3138–3143

```
3140 Вызывает UpdateStats()
3142 Вызывает RequestSavePersistentLayout()
```

<a id="sym-1555705"></a>

## FTabManager::OnTabClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3145 · function

```
void FTabManager::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

Передаёт управление RequestSavePersistentLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3145–3148

```
3147 Вызывает RequestSavePersistentLayout()
```

<a id="sym-1555706"></a>

## FTabManager::OnTabManagerClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3150 · function

```
void FTabManager::OnTabManagerClosing()
```

AST · строки 3150–3166

```
3152 Вызывает CleanupPointerArray(DockAreas)
3155 Вызывает SavePersistentLayout()
3157 Цикл — for (int32 DockAreaIndex=0; DockAreaIndex < DockAreas.Num(); ++DockAreaIndex)
3159   Объявляет — TSharedRef<SDockingArea> ChildDockArea = DockAreas[DockAreaIndex].Pin().ToSharedRef();
3160   Объявляет — TSharedPtr<SWindow> DockAreaWindow = ChildDockArea->GetParentWindow();
3161   Если (DockAreaWindow.IsValid())
3163     Вызывает DockAreaWindow->RequestDestroyWindow()
```

<a id="sym-1555707"></a>

## FTabManager::CanCloseManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3168 · function

```
bool FTabManager::CanCloseManager(const TSet<TSharedRef<SDockTab>> & TabsToIgnore)
```

AST · строки 3168–3189

```
3170 Вызывает CleanupPointerArray(DockAreas)
3172 Объявляет — bool bCanCloseManager = true;
3174 Цикл — for (int32 DockAreaIndex=0; bCanCloseManager && DockAreaIndex < DockAreas.Num(); ++DockAreaIndex)
3176   Объявляет — TSharedPtr<SDockingArea> SomeArea = DockAreas[DockAreaIndex].Pin();
3177   Объявляет — TArray< TSharedRef<SDockTab> > AreasTabs = SomeArea.IsValid() ? SomeArea->GetAllChildTabs() : TArray< TSharedRef<SDockTab> >();
3179   Цикл — for (int32 TabIndex=0; bCanCloseManager && TabIndex < AreasTabs.Num(); ++TabIndex)
3181     Записывает в bCanCloseManager значение TabsToIgnore.Contains( AreasTabs[TabIndex] ) || AreasTabs[TabIndex]->GetTabRole() != ETabRole::MajorTab || AreasTabs[TabIndex]->CanCloseTab(/** Ignore locked tabs */ true)
3188 Возвращает bCanCloseManager
```

<a id="sym-1555708"></a>

## FTabManager::GetAllStacks

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3191 · function

```
void FTabManager::GetAllStacks(const TSharedRef<SDockingArea> & InDockArea,TArray<TSharedRef<SDockingTabStack>> & OutTabStacks)
```

AST · строки 3191–3201

```
3193 Объявляет — TArray< TSharedRef<SDockingNode> > AllNodes = InDockArea->GetChildNodesRecursively();
3194 Цикл — for (int32 NodeIndex=0; NodeIndex < AllNodes.Num(); ++NodeIndex)
3196   Если ( AllNodes[NodeIndex]->GetNodeType() == SDockingNode::DockTabStack )
3198     Вызывает OutTabStacks.Add( StaticCastSharedRef<SDockingTabStack>( AllNodes[NodeIndex] ) )
```

<a id="sym-1555709"></a>

## FTabManager::FindTabUnderNode

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3203 · function

```
TSharedPtr<FTabManager::FStack> FTabManager::FindTabUnderNode(const FTabMatcher & Matcher,const TSharedRef<FTabManager::FLayoutNode> & NodeToSearchUnder)
```

AST · строки 3203–3231

```
3205 Объявляет — TSharedPtr<FTabManager::FStack> NodeAsStack = NodeToSearchUnder->AsStack();
3206 Объявляет — TSharedPtr<FTabManager::FSplitter> NodeAsSplitter = NodeToSearchUnder->AsSplitter();
3208 Если (NodeAsStack.IsValid())
3210   Объявляет — const int32 TabIndex = NodeAsStack->Tabs.IndexOfByPredicate(Matcher);
3211   Если (TabIndex != INDEX_NONE)
3213     Возвращает NodeAsStack
3215   Иначе
3217     Возвращает TSharedPtr<FTabManager::FStack>()
3220 Иначе
3222   Вызывает ensure( NodeAsSplitter.IsValid() )
3223   Объявляет — TSharedPtr<FTabManager::FStack> StackWithTab;
3224   Перебор — for ( const TSharedRef<FTabManager::FLayoutNode>& ChildNode : NodeAsSplitter->GetChildNodes() )
3226     Записывает в StackWithTab значение FindTabUnderNode( Matcher, ChildNode )
3229   Возвращает StackWithTab
```

<a id="sym-1555710"></a>

## FTabManager::FindTabSpawnerFor

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3234 · function

```
TSharedPtr<FTabSpawnerEntry> FTabManager::FindTabSpawnerFor(FName TabId)
```

AST · строки 3234–3246

```
3237 Объявляет — TSharedRef<FTabSpawnerEntry>* Spawner = TabSpawner.Find(TabId);
3238 Если (Spawner == nullptr)
3240   Записывает в Spawner значение NomadTabSpawner->Find(TabId)
3243 Возвращает (Spawner != nullptr) ? TSharedPtr<FTabSpawnerEntry>(*Spawner) : TSharedPtr<FTabSpawnerEntry>()
```

<a id="sym-1555711"></a>

## FTabManager::FindTabSpawnerFor

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3248 · function

```
const TSharedPtr<const FTabSpawnerEntry> FTabManager::FindTabSpawnerFor(FName TabId) const
```

AST · строки 3248–3260

```
3251 Объявляет — const TSharedRef<FTabSpawnerEntry>* Spawner = TabSpawner.Find(TabId);
3252 Если (Spawner == nullptr)
3254   Записывает в Spawner значение NomadTabSpawner->Find(TabId)
3257 Возвращает (Spawner != nullptr) ? TSharedPtr<const FTabSpawnerEntry>(*Spawner) : TSharedPtr<const FTabSpawnerEntry>()
```

<a id="sym-1555712"></a>

## FTabManager::HasSidebaredTabs

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3262 · function

```
bool FTabManager::HasSidebaredTabs() const
```

AST · строки 3262–3265

```
3264 Возвращает !TemporarilySidebaredTabs.IsEmpty()
```

<a id="sym-1555713"></a>

## FTabManager::FindTabInCollapsedAreas

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3267 · function

```
int32 FTabManager::FindTabInCollapsedAreas(const FTabMatcher & Matcher)
```

AST · строки 3267–3279

```
3269 Цикл — for ( int32 CollapsedDockAreaIndex=0; CollapsedDockAreaIndex < CollapsedDockAreas.Num(); ++CollapsedDockAreaIndex )
3271   Объявляет — TSharedPtr<FTabManager::FStack> StackWithMatchingTab = FindTabUnderNode(Matcher, CollapsedDockAreas[CollapsedDockAreaIndex]);
3272   Если (StackWithMatchingTab.IsValid())
3274     Возвращает CollapsedDockAreaIndex
3278 Возвращает INDEX_NONE
```

<a id="sym-1555714"></a>

## FTabManager::RemoveTabFromCollapsedAreas

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3281 · function

```
void FTabManager::RemoveTabFromCollapsedAreas(const FTabMatcher & Matcher)
```

AST · строки 3281–3303

```
3283 Цикл — for ( int32 CollapsedDockAreaIndex=0; CollapsedDockAreaIndex < CollapsedDockAreas.Num(); ++CollapsedDockAreaIndex )
3285   Объявляет — const TSharedRef<FTabManager::FArea>& DockArea = CollapsedDockAreas[CollapsedDockAreaIndex];
3287   Объявляет — TSharedPtr<FTabManager::FStack> StackWithMatchingTab;
3288   Тело цикла — do
3290     Записывает в StackWithMatchingTab значение FindTabUnderNode(Matcher, DockArea)
3292     Если (StackWithMatchingTab.IsValid())
3294       Объявляет — const int32 TabIndex = StackWithMatchingTab->Tabs.IndexOfByPredicate(Matcher);
3295       Если ( ensure(TabIndex != INDEX_NONE) )
3297         Вызывает StackWithMatchingTab->Tabs.RemoveAt(TabIndex)
3288   Условие продолжения — ( StackWithMatchingTab.IsValid() )
```

<a id="sym-1555715"></a>

## FTabManager::UpdateStats

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3305 · function

```
void FTabManager::UpdateStats()
```

AST · строки 3305–3308

```
3307 Вызывает StaticCastSharedRef<FTabManager>(FGlobalTabmanager::Get())->UpdateStats()
```

<a id="sym-1555716"></a>

## FTabManager::GetDockingAreaForWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3310 · function

```
TSharedPtr<SDockingArea> FTabManager::GetDockingAreaForWindow(const TSharedRef<SWindow> & InWindow) const
```

AST · строки 3310–3324

```
3312 Перебор — for (const TWeakPtr<SDockingArea>& WeakDockArea : DockAreas)
3314   Если (TSharedPtr<SDockingArea> DockArea = WeakDockArea.Pin())
3316     Если (DockArea->GetParentWindow() == InWindow)
3318       Возвращает DockArea
3323 Возвращает {}
```

<a id="sym-1555717"></a>

## FTabManager::GetDockingAreaForPanelDrawer

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3326 · function

```
TSharedPtr<SDockingArea> FTabManager::GetDockingAreaForPanelDrawer(const TSharedPtr<SWindow> & InWindow) const
```

AST · строки 3326–3350

```
3328 Объявляет — TSharedPtr<SDockingArea> PrimaryArea;
3329 Перебор — for (TWeakPtr<SDockingArea> LiveArea : DockAreas)
3331   Если (TSharedPtr<SDockingArea> LiveDockingArea = LiveArea.Pin())
3334     Объявляет — TSharedPtr<SWindow> ParentWindow = LiveDockingArea->GetParentWindow();
3335     Если (ParentWindow == InWindow)
3337       Возвращает LiveDockingArea
3341     Если (!ParentWindow)
3343       Вызывает ensure(!PrimaryArea)
3344       Записывает в PrimaryArea значение MoveTemp(LiveDockingArea)
3349 Возвращает PrimaryArea
```

<a id="sym-1555718"></a>

## FTabManager::GetRecordableStats

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3352 · function

```
void FTabManager::GetRecordableStats(int32 & OutTabCount,TArray<TSharedPtr<SWindow>> & OutUniqueParentWindows) const
```

AST · строки 3352–3374

```
3354 Записывает в OutTabCount значение 0
3355 Цикл — for (auto AreaIter = DockAreas.CreateConstIterator(); AreaIter; ++AreaIter)
3357   Объявляет — TSharedPtr<SDockingArea> DockingArea = AreaIter->Pin();
3358   Если (DockingArea.IsValid())
3360     Объявляет — TSharedPtr<SWindow> ParentWindow = DockingArea->GetParentWindow();
3361     Если (ParentWindow.IsValid())
3363       Вызывает OutUniqueParentWindows.AddUnique(ParentWindow)
3366     Объявляет — TArray< TSharedRef<SDockingTabStack> > OutTabStacks;
3367     Вызывает GetAllStacks(DockingArea.ToSharedRef(), OutTabStacks)
3368     Цикл — for (auto StackIter = OutTabStacks.CreateConstIterator(); StackIter; ++StackIter)
3370       Обновляет OutTabCount операцией += с (*StackIter)->GetNumTabs()
```

<a id="sym-1555719"></a>

## FTabManager::FixLayoutLoadingPrimaryArea

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3376 · function

```
void FTabManager::FixLayoutLoadingPrimaryArea(const TSharedRef<FArea> & InPrimaryArea)
```

AST · строки 3376–3440

```
3378 Объявляет — FName LevelEditorTabId = FName("LevelEditor");
3379 Объявляет — FName HomeScreenTabId = FName("HomeScreen");
3380 Объявляет — const bool bIsHomeScreenEnabled = UE::Editor::HomeScreen::IsHomeScreenEnabled();
3382 Перебор — for (const TSharedRef<FLayoutNode>& Node : InPrimaryArea->GetChildNodes())
3384   Если (const TSharedPtr<FStack>& StackNode = Node->AsStack())
3387     Объявляет — FTab* LevelEditorTabPtr = StackNode->Tabs.FindByPredicate([LevelEditorTabId] (const FTab& InTab) { return InTab.TabId.TabType == LevelEditorTabId; });
3392     Если (!LevelEditorTabPtr)
3395       Переходит к следующей итерации — continue;
3399     Объявляет — const FTab LevelEditorTab = *LevelEditorTabPtr;
3400     Объявляет — const FTab NewHomeScreenTab = FTab(FTabId(HomeScreenTabId), ETabState::OpenedTab);
3401     Объявляет — const int32 LevelEditorExpectedIndex = bIsHomeScreenEnabled ? /** Always second tab with HomeScreen */ 1 : /** Always first without HomeScreen */ 0;
3404     Если (bIsHomeScreenEnabled && StackNode->Tabs.IndexOfByKey(LevelEditorTab) == LevelEditorExpectedIndex && StackNode->Tabs.IndexOfByKey(NewHomeScreenTab) == 0)
3406       Завершает вызов без значения
3409     Если (!bIsHomeScreenEnabled && StackNode->Tabs.IndexOfByKey(LevelEditorTab) == LevelEditorExpectedIndex)
3411       Завершает вызов без значения
3415     Вызывает StackNode->Tabs.RemoveAll([HomeScreenTabId] (const FTab& InTab) { return InTab.TabId.TabType == HomeScreenTabId; })
3420     Если (bIsHomeScreenEnabled)
3423       Вызывает StackNode->Tabs.Insert(NewHomeScreenTab, 0)
3426     Объявляет — const int32 LevelEditorIndex = StackNode->Tabs.IndexOfByKey(LevelEditorTab);
3429     Если (LevelEditorIndex != LevelEditorExpectedIndex)
3432       Вызывает StackNode->Tabs.RemoveAt(LevelEditorIndex)
3433       Вызывает StackNode->Tabs.Insert(LevelEditorTab, LevelEditorExpectedIndex)
3437     Завершает вызов без значения
```

<a id="sym-1555720"></a>

## FTabManager::FixLayoutLoadingPrimaryArea::__anon469147180602

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3388 · function

```
FTabManager::FixLayoutLoadingPrimaryArea::__anon469147180602(const FTab& InTab)
```

Лямбда AST · строки 3388–3390

```
3387 Захват лямбды — [LevelEditorTabId]
3389 Возвращает InTab.TabId.TabType == LevelEditorTabId
```

<a id="sym-1555721"></a>

## FTabManager::FixLayoutLoadingPrimaryArea::__anon469147180702

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3416 · function

```
FTabManager::FixLayoutLoadingPrimaryArea::__anon469147180702(const FTab& InTab)
```

Лямбда AST · строки 3416–3418

```
3415 Захват лямбды — [HomeScreenTabId]
3417 Возвращает InTab.TabId.TabType == HomeScreenTabId
```

<a id="sym-1555722"></a>

## FGlobalTabmanager::Get

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3442 · function

```
const TSharedRef<FGlobalTabmanager> & FGlobalTabmanager::Get()
```

Границы Ctags · строки 3442–3449

```
3444 Объявляет — static const TSharedRef<FGlobalTabmanager> Instance = FGlobalTabmanager::New();
3447 Объявляет — static const TSharedRef<FGlobalTabmanager>* NeverDestroyGlobalTabManager = new TSharedRef<FGlobalTabmanager>( Instance );
3448 Возвращает Instance
```

<a id="sym-1555723"></a>

## FGlobalTabmanager::GetShouldUseMiddleEllipsisForDockTabLabel

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3451 · function

```
bool FGlobalTabmanager::GetShouldUseMiddleEllipsisForDockTabLabel() const
```

AST · строки 3451–3454

```
3453 Возвращает bShouldUseMiddleEllipsisForDockTabLabel
```

<a id="sym-1555724"></a>

## FGlobalTabmanager::SetShouldUseMiddleEllipsisForDockTabLabel

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3456 · function

```
void FGlobalTabmanager::SetShouldUseMiddleEllipsisForDockTabLabel(const bool bInShouldUseMiddleEllipsis)
```

Выполняет присваивание bShouldUseMiddleEllipsisForDockTabLabel из bInShouldUseMiddleEllipsis. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3456–3459

```
3458 Записывает в bShouldUseMiddleEllipsisForDockTabLabel значение bInShouldUseMiddleEllipsis
```

<a id="sym-1555725"></a>

## FGlobalTabmanager::GetDockableWindows

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3461 · function

```
TArray<TSharedPtr<SWindow>> FGlobalTabmanager::GetDockableWindows() const
```

AST · строки 3461–3476

```
3463 Объявляет — TArray<TSharedPtr<SWindow>> Windows;
3464 Вызывает Windows.Reserve(DockAreas.Num())
3465 Перебор — for (const TWeakPtr<SDockingArea>& DockingAreaWeak : DockAreas)
3467   Если (const TSharedPtr<SDockingArea> DockArea = DockingAreaWeak.Pin())
3469     Если (TSharedPtr<SWindow> Window = DockArea->GetParentWindow())
3471       Вызывает Windows.Add(Window)
3475 Возвращает Windows
```

<a id="sym-1555726"></a>

## FGlobalTabmanager::GetDockableWindowMajorTabsInfo

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3478 · function

```
FGlobalTabmanager::FWindowMajorTabsInfo FGlobalTabmanager::GetDockableWindowMajorTabsInfo(const TSharedRef<SWindow> & InWindow) const
```

AST с фрагментами · строки 3478–3507

```
3480 Объявляет — FWindowMajorTabsInfo TabsInfo;
3481 Записывает в TabsInfo.Window значение InWindow
3482 Если (const TSharedPtr<SDockingArea> DockingArea = GetDockingAreaForWindow(InWindow))
3484   Объявляет — TArray<TSharedRef<SDockingTabStack>> TabStacks;
3485   Вызывает GetAllStacks(DockingArea.ToSharedRef(), TabStacks)
3487   Перебор — for (const TSharedRef<SDockingTabStack>& TabStack : TabStacks)
3489     Объявляет — TSlotlessChildren<SDockTab> Tabs = TabStack->GetTabs();
3490     Цикл — for (int32 Index = 0; Index < Tabs.Num(); Index++)
3492       Объявляет — TSharedRef<SDockTab> Tab = StaticCastSharedRef<SDockTab>(Tabs.GetChildAt(Index));
3493       Вызывает TabsInfo.DockTabs.Add(Tab)
3495       Если (Tab->IsForeground())
3497         Записывает в TabsInfo.ActiveTab значение Tab
3502 Иначе
3504   Вызывает UE_LOGF(LogSlate, Warning, "Could not find docking area for window %ls", *InWindow->GetTitle().ToString())
3506 Возвращает TabsInfo
```

<a id="sym-1555727"></a>

## FGlobalTabmanager::OnActiveTabChanged_Subscribe

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3509 · function

```
FDelegateHandle FGlobalTabmanager::OnActiveTabChanged_Subscribe(const FOnActiveTabChanged::FDelegate & InDelegate)
```

Возвращает результат OnActiveTabChanged.Add с аргументами  InDelegate . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3509–3512

```
3511 Возвращает OnActiveTabChanged.Add( InDelegate )
```

<a id="sym-1555728"></a>

## FGlobalTabmanager::OnActiveTabChanged_Unsubscribe

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3514 · function

```
void FGlobalTabmanager::OnActiveTabChanged_Unsubscribe(FDelegateHandle Handle)
```

Передаёт управление OnActiveTabChanged.Remove с аргументами  Handle . Сам вызов записан как отдельная инструкция.

AST · строки 3514–3517

```
3516 Вызывает OnActiveTabChanged.Remove( Handle )
```

<a id="sym-1555729"></a>

## FGlobalTabmanager::OnTabForegrounded_Subscribe

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3519 · function

```
FDelegateHandle FGlobalTabmanager::OnTabForegrounded_Subscribe(const FOnActiveTabChanged::FDelegate & InDelegate)
```

Возвращает результат TabForegrounded.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3519–3522

```
3521 Возвращает TabForegrounded.Add(InDelegate)
```

<a id="sym-1555730"></a>

## FGlobalTabmanager::OnTabForegrounded_Unsubscribe

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3524 · function

```
void FGlobalTabmanager::OnTabForegrounded_Unsubscribe(FDelegateHandle Handle)
```

Передаёт управление TabForegrounded.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 3524–3527

```
3526 Вызывает TabForegrounded.Remove(Handle)
```

<a id="sym-1555731"></a>

## FGlobalTabmanager::GetActiveTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3529 · function

```
TSharedPtr<class SDockTab> FGlobalTabmanager::GetActiveTab() const
```

Возвращает результат ActiveTabPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3529–3532

```
3531 Возвращает ActiveTabPtr.Pin()
```

<a id="sym-1555732"></a>

## FGlobalTabmanager::CanSetAsActiveTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3534 · function

```
bool FGlobalTabmanager::CanSetAsActiveTab(const TSharedPtr<SDockTab> & Tab)
```

AST · строки 3534–3539

```
3538 Возвращает !Tab.IsValid() || Tab->GetVisualTabRole() != ETabRole::MajorTab
```

<a id="sym-1555733"></a>

## FGlobalTabmanager::SetActiveTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3541 · function

```
void FGlobalTabmanager::SetActiveTab(const TSharedPtr<class SDockTab> & NewActiveTab)
```

AST · строки 3541–3557

```
3543 Объявляет — const bool bShouldApplyChange = CanSetAsActiveTab(NewActiveTab);
3545 Объявляет — TSharedPtr<SDockTab> CurrentlyActiveTab = GetActiveTab();
3547 Если (bShouldApplyChange && (CurrentlyActiveTab != NewActiveTab))
3549   Если (NewActiveTab.IsValid())
3551     Вызывает NewActiveTab->UpdateActivationTime()
3554   Вызывает OnActiveTabChanged.Broadcast( CurrentlyActiveTab, NewActiveTab )
3555   Записывает в ActiveTabPtr значение NewActiveTab
```

<a id="sym-1555734"></a>

## FGlobalTabmanager::RegisterNomadTabSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3559 · function

```
FTabSpawnerEntry & FGlobalTabmanager::RegisterNomadTabSpawner(const FName TabId,const FOnSpawnTab & OnSpawnTab,const FCanSpawnTab & CanSpawnTab)
```

Границы Ctags · строки 3559–3576

```
3562 Вызывает ensure(!IsLegacyTabType(TabId))
3564 Вызывает LLM_SCOPE_BYTAG(UI_Slate)
3567 Если (NomadTabSpawner->Contains(TabId))
3569   Вызывает UnregisterNomadTabSpawner(TabId)
3573 Объявляет — TSharedRef<FTabSpawnerEntry> NewSpawnerEntry = MakeShareable(new FTabSpawnerEntry(TabId, OnSpawnTab, CanSpawnTab));
3574 Вызывает NomadTabSpawner->Add(TabId, NewSpawnerEntry)
3575 Возвращает NewSpawnerEntry.Get()
```

<a id="sym-1555735"></a>

## FGlobalTabmanager::UnregisterNomadTabSpawner

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3578 · function

```
void FGlobalTabmanager::UnregisterNomadTabSpawner(const FName TabId)
```

AST · строки 3578–3581

```
3580 Объявляет — const int32 NumRemoved = NomadTabSpawner->Remove(TabId);
```

<a id="sym-1555736"></a>

## FGlobalTabmanager::SetApplicationTitle

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3583 · function

```
void FGlobalTabmanager::SetApplicationTitle(const FText & InAppTitle)
```

AST · строки 3583–3598

```
3585 Записывает в AppTitle значение InAppTitle
3587 Цикл — for (int32 DockAreaIndex=0; DockAreaIndex < DockAreas.Num(); ++DockAreaIndex)
3589   Если (DockAreas[DockAreaIndex].IsValid())
3591     Объявляет — TSharedPtr<SWindow> ParentWindow = DockAreas[DockAreaIndex].Pin()->GetParentWindow();
3592     Если (ParentWindow.IsValid() && ParentWindow == FGlobalTabmanager::Get()->GetRootWindow())
3594       Вызывает ParentWindow->SetTitle( AppTitle )
```

<a id="sym-1555737"></a>

## FGlobalTabmanager::GetApplicationTitle

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3600 · function

```
const FText & FGlobalTabmanager::GetApplicationTitle() const
```

Границы Ctags · строки 3600–3603

```
3602 Возвращает AppTitle
```

<a id="sym-1555738"></a>

## FGlobalTabmanager::CanCloseManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3605 · function

```
bool FGlobalTabmanager::CanCloseManager(const TSet<TSharedRef<SDockTab>> & TabsToIgnore)
```

AST · строки 3605–3619

```
3607 Объявляет — bool bCanCloseManager = FTabManager::CanCloseManager(TabsToIgnore);
3609 Цикл — for( int32 ManagerIndex=0; bCanCloseManager && ManagerIndex < SubTabManagers.Num(); ++ManagerIndex )
3611   Объявляет — TSharedPtr<FTabManager> SubManager = SubTabManagers[ManagerIndex].TabManager.Pin();
3612   Если (SubManager.IsValid())
3614     Записывает в bCanCloseManager значение SubManager->CanCloseManager(TabsToIgnore)
3618 Возвращает bCanCloseManager
```

<a id="sym-1555739"></a>

## FGlobalTabmanager::GetMajorTabForTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3621 · function

```
TSharedPtr<SDockTab> FGlobalTabmanager::GetMajorTabForTabManager(const TSharedRef<FTabManager> & ChildManager)
```

AST · строки 3621–3630

```
3623 Объявляет — const int32 MajorTabIndex = SubTabManagers.IndexOfByPredicate(FindByManager(ChildManager));
3624 Если ( MajorTabIndex != INDEX_NONE )
3626   Возвращает SubTabManagers[MajorTabIndex].MajorTab.Pin()
3629 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-1555740"></a>

## FGlobalTabmanager::GetTabManagerForMajorTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3632 · function

```
TSharedPtr<FTabManager> FGlobalTabmanager::GetTabManagerForMajorTab(const TSharedPtr<SDockTab> DockTab) const
```

AST · строки 3632–3641

```
3634 Объявляет — const int32 Index = SubTabManagers.IndexOfByPredicate(FindByTab(DockTab.ToSharedRef()));
3635 Если (Index != INDEX_NONE)
3637   Возвращает SubTabManagers[Index].TabManager.Pin()
3640 Возвращает nullptr
```

<a id="sym-1555741"></a>

## FGlobalTabmanager::GetSubTabManagerForWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3643 · function

```
TSharedPtr<FTabManager> FGlobalTabmanager::GetSubTabManagerForWindow(const TSharedRef<SWindow> & InWindow) const
```

AST · строки 3643–3666

```
3645 Объявляет — TSharedRef<SWindow> SelectedWindow = UE::Slate::Private::GetTabManagerTopWindow(InWindow);
3647 Перебор — for (const FSubTabManager& SubTabManager : SubTabManagers)
3649   Если (TSharedPtr<SDockTab> Tab = SubTabManager.MajorTab.Pin())
3651     Если (Tab->IsForeground())
3653       Если (TSharedPtr<FTabManager> TabManager = SubTabManager.TabManager.Pin())
3656         Если (Tab->GetParentWindow() == SelectedWindow || TabManager->GetDockingAreaForWindow(SelectedWindow))
3658           Возвращает TabManager
3665 Возвращает {}
```

<a id="sym-1555742"></a>

## FGlobalTabmanager::DrawAttentionToTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3668 · function

```
void FGlobalTabmanager::DrawAttentionToTabManager(const TSharedRef<FTabManager> & ChildManager)
```

AST · строки 3668–3684

```
3670 Объявляет — TSharedPtr<SDockTab> Tab = GetMajorTabForTabManager(ChildManager);
3671 Если ( Tab.IsValid() )
3673   Вызывает this->DrawAttention(Tab.ToSharedRef())
3676   Если ( ProxyTabManager.IsValid() )
3678     Если ( ProxyTabManager->IsTabSupported( Tab->GetLayoutIdentifier() ) )
3680       Вызывает ProxyTabManager->DrawAttention(Tab.ToSharedRef())
```

<a id="sym-1555743"></a>

## FGlobalTabmanager::NewTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3686 · function

```
TSharedRef<FTabManager> FGlobalTabmanager::NewTabManager(const TSharedRef<SDockTab> & InOwnerTab)
```

AST · строки 3686–3703

```
3688 Объявляет — struct { bool operator()(const FSubTabManager& InItem) const { return !InItem.MajorTab.IsValid(); } } ShouldRemove;
3695 Вызывает SubTabManagers.RemoveAll( ShouldRemove )
3697 Объявляет — const TSharedRef<FTabManager> NewTabManager = FTabManager::New( InOwnerTab, NomadTabSpawner );
3698 Вызывает SubTabManagers.Add( FSubTabManager(InOwnerTab, NewTabManager) )
3700 Вызывает UpdateStats()
3702 Возвращает NewTabManager
```

<a id="sym-1555744"></a>

## FGlobalTabmanager::NewTabManager::__anon469147180808::operator ()

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3689 · function

```
bool FGlobalTabmanager::NewTabManager::__anon469147180808::operator ()(const FSubTabManager & InItem) const
```

AST · строки 3689–3692

```
3691 Возвращает !InItem.MajorTab.IsValid()
```

<a id="sym-1555745"></a>

## FGlobalTabmanager::UpdateMainMenu

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3705 · function

```
void FGlobalTabmanager::UpdateMainMenu(const TSharedRef<SDockTab> & ForTab,bool const bForce)
```

AST · строки 3705–3717

```
3707 Объявляет — TSharedPtr<FTabManager> TabManager = ForTab->GetTabManagerPtr();
3708 Если (TabManager == AsShared())
3710   Объявляет — const int32 TabIndex = SubTabManagers.IndexOfByPredicate(FindByTab(ForTab));
3711   Если (TabIndex != INDEX_NONE)
3713     Записывает в TabManager значение SubTabManagers[TabIndex].TabManager.Pin()
3716 Вызывает TabManager->UpdateMainMenu(ForTab, bForce)
```

<a id="sym-1555746"></a>

## FGlobalTabmanager::SaveAllVisualState

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3719 · function

```
void FGlobalTabmanager::SaveAllVisualState()
```

AST · строки 3719–3731

```
3721 Вызывает this->SavePersistentLayout()
3723 Цикл — for( int32 ManagerIndex=0; ManagerIndex < SubTabManagers.Num(); ++ManagerIndex )
3725   Объявляет — const TSharedPtr<FTabManager> SubManagerTab = SubTabManagers[ManagerIndex].TabManager.Pin();
3726   Если (SubManagerTab.IsValid())
3728     Вызывает SubManagerTab->SavePersistentLayout()
```

<a id="sym-1555747"></a>

## FGlobalTabmanager::SetRootWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3733 · function

```
void FGlobalTabmanager::SetRootWindow(const TSharedRef<SWindow> InRootWindow)
```

Выполняет присваивание RootWindowPtr из InRootWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3733–3736

```
3735 Записывает в RootWindowPtr значение InRootWindow
```

<a id="sym-1555748"></a>

## FGlobalTabmanager::GetRootWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3738 · function

```
TSharedPtr<SWindow> FGlobalTabmanager::GetRootWindow() const
```

Возвращает результат RootWindowPtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3738–3741

```
3740 Возвращает RootWindowPtr.Pin()
```

<a id="sym-1555749"></a>

## FGlobalTabmanager::AddLegacyTabType

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3743 · function

```
void FGlobalTabmanager::AddLegacyTabType(FName InLegacyTabType,FName InNewTabType)
```

AST · строки 3743–3749

```
3745 Вызывает ensure(!TabSpawner.Contains(InLegacyTabType))
3746 Вызывает ensure(!NomadTabSpawner->Contains(InLegacyTabType))
3748 Вызывает LegacyTabTypeRedirectionMap.Add(InLegacyTabType, InNewTabType)
```

<a id="sym-1555750"></a>

## FGlobalTabmanager::IsLegacyTabType

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3751 · function

```
bool FGlobalTabmanager::IsLegacyTabType(FName InTabType) const
```

Возвращает результат LegacyTabTypeRedirectionMap.Contains с аргументами InTabType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3751–3754

```
3753 Возвращает LegacyTabTypeRedirectionMap.Contains(InTabType)
```

<a id="sym-1555751"></a>

## FGlobalTabmanager::GetTabTypeForPotentiallyLegacyTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3756 · function

```
FName FGlobalTabmanager::GetTabTypeForPotentiallyLegacyTab(FName InTabType) const
```

AST · строки 3756–3760

```
3758 Объявляет — const FName* NewTabType = LegacyTabTypeRedirectionMap.Find(InTabType);
3759 Возвращает NewTabType ? *NewTabType : InTabType
```

<a id="sym-1555752"></a>

## FGlobalTabmanager::OnTabForegrounded

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3762 · function

```
void FGlobalTabmanager::OnTabForegrounded(const TSharedPtr<SDockTab> & NewForegroundTab,const TSharedPtr<SDockTab> & BackgroundedTab)
```

AST · строки 3762–3797

```
3764 Объявляет — FTabAndManagerForDrawer ForegroundTabAndManager;
3765 Записывает в ForegroundTabAndManager.Key значение NewForegroundTab
3766 Если (NewForegroundTab.IsValid())
3769   Объявляет — const int32 ForegroundedTabIndex = SubTabManagers.IndexOfByPredicate(FindByTab(NewForegroundTab.ToSharedRef()));
3770   Если (ForegroundedTabIndex != INDEX_NONE)
3772     Объявляет — TSharedPtr<FTabManager> ForegroundTabManager = SubTabManagers[ForegroundedTabIndex].TabManager.Pin();
3773     Вызывает ForegroundTabManager->GetPrivateApi().ShowWindows()
3774     Записывает в ForegroundTabAndManager.Value значение ForegroundTabManager
3777   Вызывает NewForegroundTab->UpdateActivationTime()
3780 Объявляет — FTabAndManagerForDrawer BackgroundedTabAndSubManager;
3781 Записывает в BackgroundedTabAndSubManager.Key значение BackgroundedTab
3782 Если (BackgroundedTab.IsValid())
3785   Объявляет — const int32 BackgroundedTabIndex = SubTabManagers.IndexOfByPredicate(FindByTab(BackgroundedTab.ToSharedRef()));
3786   Если (BackgroundedTabIndex != INDEX_NONE)
3788     Объявляет — TSharedPtr<FTabManager> BackgroundedTabManager = SubTabManagers[BackgroundedTabIndex].TabManager.Pin();
3789     Вызывает BackgroundedTabManager->GetPrivateApi().HideWindows()
3790     Записывает в BackgroundedTabAndSubManager.Value значение BackgroundedTabManager
3794 Вызывает RelocatePanelDrawerNomadTab(MoveTemp(ForegroundTabAndManager), MoveTemp(BackgroundedTabAndSubManager))
3796 Вызывает TabForegrounded.Broadcast(NewForegroundTab, BackgroundedTab)
```

<a id="sym-1555753"></a>

## FGlobalTabmanager::RelocatePanelDrawerNomadTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3799 · function

```
void FGlobalTabmanager::RelocatePanelDrawerNomadTab(FTabAndManagerForDrawer ForegroundTabAndSubManager,FTabAndManagerForDrawer BackgroundedTabAndSubManager)
```

AST · строки 3799–3831

```
3803 Объявляет — SDockTab* BackgroundedTab = BackgroundedTabAndSubManager.Key.Get();
3804 Объявляет — FTabManager* BackgroundedTabManager = BackgroundedTabAndSubManager.Value.Get();
3807 Если (BackgroundedTabManager && BackgroundedTab && BackgroundedTab->GetTabRole() == ETabRole::MajorTab)
3809   Если (TSharedPtr<SDockingArea> BackgroundTabbDockingArea = BackgroundedTab->GetDockArea())
3811     Вызывает BackgroundTabbDockingArea->SetPanelDrawerArea({})
3815 Объявляет — SDockTab* ForegroundTab = ForegroundTabAndSubManager.Key.Get();
3816 Объявляет — FTabManager* ForegroundTabManager = ForegroundTabAndSubManager.Value.Get();
3817 Если (ForegroundTab && ForegroundTabManager)
3819   Если (TSharedPtr<SDockingArea> Primary = ForegroundTabManager->GetDockingAreaForPanelDrawer(ForegroundTab->GetParentWindow()))
3822     Если (Primary->HasPanelDrawer())
3824       Если (TSharedPtr<SDockingArea> ForegroundTabDockingArea = ForegroundTab->GetDockArea())
3826         Вызывает ForegroundTabDockingArea->SetPanelDrawerArea(Primary->GetPanelDrawerArea())
```

<a id="sym-1555754"></a>

## FGlobalTabmanager::OnTabRelocated

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3833 · function

```
void FGlobalTabmanager::OnTabRelocated(const TSharedRef<SDockTab> & RelocatedTab,const TSharedPtr<SWindow> & NewOwnerWindow)
```

AST с фрагментами · строки 3833–3890

```
3836 Если ( RelocatedTab->GetTabRole() == ETabRole::MajorTab || RelocatedTab->GetTabRole() == ETabRole::NomadTab )
3838   Записывает в LastMajorDockWindow значение NewOwnerWindow
3841 Если (NewOwnerWindow.IsValid())
3843   Объявляет — const int32 RelocatedManagerIndex = SubTabManagers.IndexOfByPredicate(FindByTab(RelocatedTab));
3844   Если (RelocatedManagerIndex != INDEX_NONE)
3846     Объявляет — const TSharedRef<FTabManager>& RelocatedManager = SubTabManagers[RelocatedManagerIndex].TabManager.Pin().ToSharedRef();
3851     Объявляет — const TArray< TWeakPtr<SDockingArea> >& LiveDockAreas = RelocatedManager->GetPrivateApi().GetLiveDockAreas();
3852     Цикл — for (int32 DockAreaIndex=0; DockAreaIndex < LiveDockAreas.Num(); ++DockAreaIndex)
3854       Объявляет — const TSharedRef<SDockingArea>& ChildDockArea = LiveDockAreas[ DockAreaIndex ].Pin().ToSharedRef();
3855       Объявляет — const TSharedPtr<SWindow> OldChildWindow = ChildDockArea->GetParentWindow();
3856       Если ( OldChildWindow.IsValid() )
3858         Объявляет — TSharedRef<SWindow> NewChildWindow = SNew(SWindow)
3859         Ветка препроцессора — #if PLATFORM_MAC && ALPHA_BLENDED_WINDOWS
3862           Фрагмент с неоднозначным синтаксисом — .
3862           Операция — SupportsTransparency(EWindowTransparency::PerPixel) #endif .AutoCenter(EAutoCenter::None) .ScreenPosition(OldChildWindow->GetPositionInScreen()) .ClientSize(OldChildWindow->GetSizeInScreen()) .SupportsMinimize(false) .SupportsMaximize(false) .CreateTitleBar(false) .AdjustInitialSizeAndPositionForDPIScale(false) [ ChildDockArea ]
3875           Вызывает ChildDockArea->SetParentWindow(NewChildWindow)
3877           Вызывает FSlateApplication::Get().AddWindowAsNativeChild( NewChildWindow, NewOwnerWindow.ToSharedRef() )
3879           Вызывает FSlateApplication::Get().RequestDestroyWindow( OldChildWindow.ToSharedRef() )
3883   Ветка препроцессора — #if WITH_EDITOR
3885     Вызывает FSlateApplication::Get().OnWindowDPIScaleChanged().Broadcast(NewOwnerWindow.ToSharedRef())
3889 Вызывает FTabManager::OnTabRelocated( RelocatedTab, NewOwnerWindow )
```

<a id="sym-1555755"></a>

## FGlobalTabmanager::OnTabClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3892 · function

```
void FGlobalTabmanager::OnTabClosing(const TSharedRef<SDockTab> & TabBeingClosed)
```

AST · строки 3892–3904

```
3894 Вызывает FTabManager::OnTabClosing(TabBeingClosed)
3898 Объявляет — const int32 TabManagerBeingClosedIndex = SubTabManagers.IndexOfByPredicate(FindByTab(TabBeingClosed));
3899 Если (TabManagerBeingClosedIndex != INDEX_NONE)
3901   Объявляет — const TSharedRef<FTabManager>& TabManagerBeingClosed = SubTabManagers[TabManagerBeingClosedIndex].TabManager.Pin().ToSharedRef();
3902   Вызывает TabManagerBeingClosed->GetPrivateApi().OnTabManagerClosing()
```

<a id="sym-1555756"></a>

## FGlobalTabmanager::OnTabManagerClosing

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3906 · function

```
void FGlobalTabmanager::OnTabManagerClosing()
```

AST · строки 3906–3917

```
3908 Цикл — for( int32 ManagerIndex=0; ManagerIndex < SubTabManagers.Num(); ++ManagerIndex )
3910   Объявляет — TSharedPtr<SDockTab> SubManagerTab = SubTabManagers[ManagerIndex].MajorTab.Pin();
3911   Если (SubManagerTab.IsValid())
3913     Вызывает SubManagerTab->RemoveTabFromParent()
```

<a id="sym-1555757"></a>

## FGlobalTabmanager::UpdateStats

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3919 · function

```
void FGlobalTabmanager::UpdateStats()
```

AST · строки 3919–3942

```
3922 Объявляет — int32 AllTabsCount = 0;
3923 Объявляет — TArray<TSharedPtr<SWindow>> ParentWindows;
3925 Вызывает GetRecordableStats(AllTabsCount, ParentWindows)
3928 Цикл — for (auto ManagerIter = SubTabManagers.CreateConstIterator(); ManagerIter; ++ManagerIter)
3930   Если (ManagerIter->TabManager.IsValid())
3932     Объявляет — int32 TabsCount = 0;
3933     Вызывает ManagerIter->TabManager.Pin()->GetRecordableStats(TabsCount, ParentWindows)
3935     Обновляет AllTabsCount операцией += с TabsCount
3940 Записывает в AllTabsMaxCount значение FMath::Max(AllTabsMaxCount, AllTabsCount)
3941 Записывает в AllAreasWindowMaxCount значение FMath::Max(AllAreasWindowMaxCount, ParentWindows.Num())
```

<a id="sym-1555758"></a>

## FGlobalTabmanager::OpenUnmanagedTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3944 · function

```
void FGlobalTabmanager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

AST · строки 3944–3954

```
3946 Если ( ProxyTabManager.IsValid() && ProxyTabManager->IsTabSupported( UnmanagedTab->GetLayoutIdentifier() ) )
3948   Вызывает ProxyTabManager->OpenUnmanagedTab(PlaceholderId, SearchPreference, UnmanagedTab)
3950 Иначе
3952   Вызывает FTabManager::OpenUnmanagedTab(PlaceholderId, SearchPreference, UnmanagedTab)
```

<a id="sym-1555759"></a>

## FGlobalTabmanager::FinishRestore

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3956 · function

```
void FGlobalTabmanager::FinishRestore()
```

AST · строки 3956–3980

```
3958 Перебор — for (FSubTabManager& SubManagerInfo : SubTabManagers)
3960   Если (TSharedPtr<FTabManager> Manager = SubManagerInfo.TabManager.Pin())
3962     Вызывает Manager->UpdateMainMenu(nullptr, false)
3964     Если (TSharedPtr<SDockTab> Tab = SubManagerInfo.MajorTab.Pin())
3970       Если (TSharedPtr<SDockingArea> PrimaryDockingArea = Manager->GetDockingAreaForPanelDrawer({}))
3972         Если (!PrimaryDockingArea->IsPanelDrawerOpen())
3974           Вызывает PrimaryDockingArea->RestorePanelDrawerArea()
```

<a id="sym-1555760"></a>

## FGlobalTabmanager::SetCanSavePersistentLayouts

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3982 · function

```
void FGlobalTabmanager::SetCanSavePersistentLayouts(bool bInCanSavePersistentLayouts)
```

Выполняет присваивание bCanSavePersistentLayouts из bInCanSavePersistentLayouts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3982–3985

```
3984 Записывает в bCanSavePersistentLayouts значение bInCanSavePersistentLayouts
```

<a id="sym-1555761"></a>

## FGlobalTabmanager::CanSavePersistentLayouts

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3987 · function

```
bool FGlobalTabmanager::CanSavePersistentLayouts() const
```

AST · строки 3987–3990

```
3989 Возвращает bCanSavePersistentLayouts
```

<a id="sym-1555762"></a>

## FGlobalTabmanager::SetProxyTabManager

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3992 · function

```
void FGlobalTabmanager::SetProxyTabManager(TSharedPtr<FProxyTabmanager> InProxyTabManager)
```

Выполняет присваивание ProxyTabManager из InProxyTabManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3992–3995

```
3994 Записывает в ProxyTabManager значение InProxyTabManager
```

<a id="sym-1555763"></a>

## FProxyTabmanager::IsTabSupported

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 3997 · function

```
bool FProxyTabmanager::IsTabSupported(const FTabId TabId) const
```

AST · строки 3997–4006

```
3999 Объявляет — bool bIsTabSupported = true;
4000 Если ( OnIsTabSupported.IsBound() )
4002   Вызывает OnIsTabSupported.Broadcast( TabId, /* In/Out */ bIsTabSupported )
4005 Возвращает bIsTabSupported
```

<a id="sym-1555764"></a>

## FProxyTabmanager::OpenUnmanagedTab

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 4008 · function

```
void FProxyTabmanager::OpenUnmanagedTab(FName PlaceholderId,const FSearchPreference & SearchPreference,const TSharedRef<SDockTab> & UnmanagedTab)
```

AST · строки 4008–4040

```
4010 Объявляет — TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin();
4011 Если (ensure(ParentWindowPtr.IsValid()))
4013   Объявляет — const TSharedPtr<FArea> Area = FGlobalTabmanager::Get()->GetAreaFromInitialLayoutWithTabType(UnmanagedTab->GetLayoutIdentifier());
4014   Объявляет — const TSharedRef<FArea> NewAreaForTab = Area.IsValid() ? Area.ToSharedRef() : NewPrimaryArea();
4016   Вызывает NewAreaForTab ->Split ( FTabManager::NewStack() ->AddTab( UnmanagedTab->GetLayoutIdentifier(), ETabState::OpenedTab ) )
4023   Если (TSharedPtr<SDockingArea> DockingArea = RestoreArea(NewAreaForTab, ParentWindowPtr))
4025     Вызывает ParentWindowPtr->SetContent(StaticCastSharedRef<SDockingArea>(DockingArea->AsShared()))
4026     Если (DockingArea->GetAllChildTabs().Num() > 0)
4028       Объявляет — const TSharedPtr<SDockTab> NewlyOpenedTab = DockingArea->GetAllChildTabs()[0];
4029       Вызывает check(NewlyOpenedTab.IsValid())
4031       Вызывает NewlyOpenedTab->GetParent()->GetParentDockTabStack()->OpenTab(UnmanagedTab)
4032       Вызывает NewlyOpenedTab->RequestCloseTab()
4034       Записывает в MainNonCloseableTabID значение UnmanagedTab->GetLayoutIdentifier()
4036       Вызывает OnTabOpened.Broadcast(UnmanagedTab)
```

<a id="sym-1555765"></a>

## FProxyTabmanager::DrawAttention

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 4042 · function

```
void FProxyTabmanager::DrawAttention(const TSharedRef<SDockTab> & TabToHighlight)
```

AST · строки 4042–4047

```
4044 Вызывает FTabManager::DrawAttention(TabToHighlight)
4046 Вызывает OnAttentionDrawnToTab.Broadcast(TabToHighlight)
```

<a id="sym-1555766"></a>

## FProxyTabmanager::SetParentWindow

Source/Runtime/Slate/Private/Framework/Docking/TabManager.cpp, строка 4050 · function

```
void FProxyTabmanager::SetParentWindow(TSharedRef<SWindow> InParentWindow)
```

Выполняет присваивание ParentWindow из InParentWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4050–4053

```
4052 Записывает в ParentWindow значение InParentWindow
```

<a id="sym-1555767"></a>

## FInvertiblePointSlopeFunction::FInvertiblePointSlopeFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 5 · function

```
FInvertiblePointSlopeFunction::FInvertiblePointSlopeFunction(FVector2f Point,float Slope)
```

AST · строки 5–8

```
6 Инициализирует — : Point(Point) , Slope(Slope)
8 Пустое тело функции.
```

<a id="sym-1555768"></a>

## FInvertiblePointSlopeFunction::SolveForY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 10 · function

```
float FInvertiblePointSlopeFunction::SolveForY(float X) const
```

AST · строки 10–16

```
12 Объявляет — const float M = Slope;
13 Объявляет — const float B = Point.Y - (M * Point.X);
15 Возвращает M * X + B
```

<a id="sym-1555769"></a>

## FInvertiblePointSlopeFunction::SolveForX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 18 · function

```
float FInvertiblePointSlopeFunction::SolveForX(float Y) const
```

AST · строки 18–24

```
20 Объявляет — const float M = 1 / Slope;
21 Объявляет — const float B = Point.X - (M * Point.Y);
23 Возвращает M * Y + B
```

<a id="sym-1555770"></a>

## FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 26 · function

```
FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction()
```

AST · строки 26–28

```
27 Инициализирует — : SubFunctions{{{0.f,0.f}, 1.f}}
28 Пустое тело функции.
```

<a id="sym-1555771"></a>

## FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 30 · function

```
FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction(const TArray<FVector2f> & FixedPoints)
```

AST · строки 30–62

```
32 Если (FixedPoints.Num() <= 1)
34   Вызывает SubFunctions.Emplace(FVector2f{0.f,0.f}, 1.f)
35   Завершает вызов без значения
38 Объявляет — float PrevSlope = 0;
39 Цикл — for(int32 Index = 0; (Index + 1) < FixedPoints.Num(); ++Index)
41   Объявляет — const FVector2f& Begin = FixedPoints[Index];
42   Объявляет — const FVector2f& End = FixedPoints[Index + 1];
45   Если (Begin == End)
47     Переходит к следующей итерации — continue;
51   Вызывает check(Begin.X <= End.X && Begin.Y <= End.Y)
53   Объявляет — const float Slope = (End.Y - Begin.Y) / (End.X - Begin.X);
56   Если (PrevSlope != Slope)
58     Вызывает SubFunctions.Emplace(Begin, Slope)
60   Записывает в PrevSlope значение Slope
```

<a id="sym-1555772"></a>

## FInvertiblePiecewiseLinearFunction::SolveForY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 64 · function

```
float FInvertiblePiecewiseLinearFunction::SolveForY(float X) const
```

AST · строки 64–67

```
66 Возвращает FindSubFunctionAtX(X).SolveForY(X)
```

<a id="sym-1555773"></a>

## FInvertiblePiecewiseLinearFunction::SolveForX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 69 · function

```
float FInvertiblePiecewiseLinearFunction::SolveForX(float Y) const
```

AST · строки 69–72

```
71 Возвращает FindSubFunctionAtY(Y).SolveForX(Y)
```

<a id="sym-1555774"></a>

## FInvertiblePiecewiseLinearFunction::FindSubFunctionAtX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 74 · function

```
const FInvertiblePiecewiseLinearFunction::SubFunction & FInvertiblePiecewiseLinearFunction::FindSubFunctionAtX(float X) const
```

Границы Ctags · строки 74–104

```
76 Если (X < SubFunctions[0].Point.X)
78   Возвращает SubFunctions[0]
81 Объявляет — int32 Start = 0;
82 Объявляет — int32 End = SubFunctions.Num() - 1;
85 Цикл с условием — while (Start <= End)
87   Объявляет — const int Mid = (Start + End) / 2;
89   Если (SubFunctions[Mid].Point.X == X)
91     Возвращает SubFunctions[Mid]
93   Иначе
93     Если (SubFunctions[Mid].Point.X < X)
95       Записывает в Start значение Mid + 1
97     Иначе
99       Записывает в End значение Mid - 1
103 Возвращает SubFunctions[End]
```

<a id="sym-1555775"></a>

## FInvertiblePiecewiseLinearFunction::FindSubFunctionAtY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.cpp, строка 106 · function

```
const FInvertiblePiecewiseLinearFunction::SubFunction & FInvertiblePiecewiseLinearFunction::FindSubFunctionAtY(float Y) const
```

Границы Ctags · строки 106–129

```
108 Если (Y < SubFunctions[0].Point.Y)
110   Возвращает SubFunctions[0]
113 Объявляет — int Start = 0;
114 Объявляет — int End = SubFunctions.Num() - 1;
117 Цикл с условием — while (Start <= End)
118   Объявляет — const int Mid = (Start + End) / 2;
120   Если (SubFunctions[Mid].Point.Y == Y)
121     Возвращает SubFunctions[Mid]
122   Иначе
122     Если (SubFunctions[Mid].Point.Y < Y)
123       Записывает в Start значение Mid + 1
124     Иначе
125       Записывает в End значение Mid - 1
128 Возвращает SubFunctions[End]
```

<a id="sym-1555776"></a>

## FInvertiblePointSlopeFunction::FInvertiblePointSlopeFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 7 · prototype

```
FInvertiblePointSlopeFunction::FInvertiblePointSlopeFunction(FVector2f Point,float Slope)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555767)

<a id="sym-1555777"></a>

## FInvertiblePointSlopeFunction::SolveForY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 9 · prototype

```
float FInvertiblePointSlopeFunction::SolveForY(float X) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555768)

<a id="sym-1555778"></a>

## FInvertiblePointSlopeFunction::SolveForX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 10 · prototype

```
float FInvertiblePointSlopeFunction::SolveForX(float Y) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555769)

<a id="sym-1555779"></a>

## FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 19 · prototype

```
FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction()
```

[Разбор связанной реализации](symbols-1556.md#sym-1555770)

<a id="sym-1555780"></a>

## FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 22 · prototype

```
FInvertiblePiecewiseLinearFunction::FInvertiblePiecewiseLinearFunction(const TArray<FVector2f> & FixedPoints)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555771)

Комментарий исходника

```
construct using a list of fixed points that will be interpolated between
```

<a id="sym-1555781"></a>

## FInvertiblePiecewiseLinearFunction::SolveForY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 24 · prototype

```
float FInvertiblePiecewiseLinearFunction::SolveForY(float X) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555772)

<a id="sym-1555782"></a>

## FInvertiblePiecewiseLinearFunction::SolveForX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 25 · prototype

```
float FInvertiblePiecewiseLinearFunction::SolveForX(float Y) const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555773)

<a id="sym-1555783"></a>

## FInvertiblePiecewiseLinearFunction::FindSubFunctionAtX

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 29 · prototype

```
const SubFunction & FInvertiblePiecewiseLinearFunction::FindSubFunctionAtX(float X) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1556.md#sym-1555772)

<a id="sym-1555784"></a>

## FInvertiblePiecewiseLinearFunction::FindSubFunctionAtY

Source/Runtime/Slate/Private/Framework/FInvertiblePiecewiseLinearFunction.h, строка 30 · prototype

```
const SubFunction & FInvertiblePiecewiseLinearFunction::FindSubFunctionAtY(float Y) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-1556.md#sym-1555773)

<a id="sym-1555785"></a>

## FInertialScrollManager::FInertialScrollManager

Source/Runtime/Slate/Private/Framework/Layout/InertialScrollManager.cpp, строка 20 · function

```
FInertialScrollManager::FInertialScrollManager(double InSampleTimeout)
```

AST · строки 20–24

```
21 Инициализирует — : ScrollVelocity(0.f) , SampleTimeout(InSampleTimeout)
23 Пустое тело функции.
```

<a id="sym-1555786"></a>

## FInertialScrollManager::AddScrollSample

Source/Runtime/Slate/Private/Framework/Layout/InertialScrollManager.cpp, строка 26 · function

```
void FInertialScrollManager::AddScrollSample(float Delta,double CurrentTime)
```

AST · строки 26–61

```
28 Вызывает ScrollSamples.Emplace(Delta, CurrentTime)
30 Объявляет — float Total = 0;
31 Объявляет — double OldestTime = 0;
32 Цикл — for ( int32 VelIdx = ScrollSamples.Num() - 1; VelIdx >= 0; --VelIdx )
34   Объявляет — const double SampleTime = ScrollSamples[VelIdx].Time;
35   Объявляет — const float SampleDelta = ScrollSamples[VelIdx].Delta;
36   Если ( CurrentTime - SampleTime > SampleTimeout )
38     Вызывает ScrollSamples.RemoveAt(VelIdx)
40   Иначе
42     Если ( SampleTime < OldestTime || OldestTime == 0 )
44       Записывает в OldestTime значение SampleTime
47     Обновляет Total операцией += с SampleDelta
52 Объявляет — const double Duration = (OldestTime > 0) ? (CurrentTime - OldestTime) : 0;
53 Если ( Duration > 0 )
55   Записывает в ScrollVelocity значение Total / Duration
57 Иначе
59   Записывает в ScrollVelocity значение 0
```

<a id="sym-1555787"></a>

## FInertialScrollManager::UpdateScrollVelocity

Source/Runtime/Slate/Private/Framework/Layout/InertialScrollManager.cpp, строка 63 · function

```
void FInertialScrollManager::UpdateScrollVelocity(const float InDeltaTime)
```

AST · строки 63–76

```
65 Объявляет — const float VelocityLostPerSecond = ScrollVelocity > 0 ? StaticVelocityDrag : -StaticVelocityDrag;
66 Объявляет — const float DeltaVelocity = FrictionCoefficient * ScrollVelocity * InDeltaTime + VelocityLostPerSecond * InDeltaTime;
68 Если ( ScrollVelocity > 0 )
70   Записывает в ScrollVelocity значение FMath::Max<float>(0.f, ScrollVelocity - DeltaVelocity)
72 Иначе
72   Если ( ScrollVelocity < 0 )
74     Записывает в ScrollVelocity значение FMath::Min<float>(0.f, ScrollVelocity - DeltaVelocity)
```

<a id="sym-1555788"></a>

## FInertialScrollManager::ClearScrollVelocity

Source/Runtime/Slate/Private/Framework/Layout/InertialScrollManager.cpp, строка 78 · function

```
void FInertialScrollManager::ClearScrollVelocity(bool bInShouldStopScrollNow)
```

AST · строки 78–82

```
80 Записывает в bShouldStopScrollNow значение ScrollVelocity != 0 ? bInShouldStopScrollNow : false
81 Записывает в ScrollVelocity значение 0
```

<a id="sym-1555789"></a>

## FOverscroll::FOverscroll

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 9 · function

```
FOverscroll::FOverscroll()
```

AST · строки 9–12

```
10 Инициализирует — : OverscrollAmount(0.0f)
11 Пустое тело функции.
```

<a id="sym-1555790"></a>

## FOverscroll::ScrollBy

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 14 · function

```
float FOverscroll::ScrollBy(const FGeometry & AllottedGeometry,float LocalDeltaScroll)
```

AST · строки 14–29

```
16 Объявляет — const float ScreenDeltaScroll = LocalDeltaScroll / AllottedGeometry.Scale;
18 Объявляет — const float ValueBeforeDeltaApplied = OverscrollAmount;
19 Обновляет OverscrollAmount операцией += с ScreenDeltaScroll
22 Объявляет — const bool bCrossedOverscrollBoundary = FMath::Sign(ValueBeforeDeltaApplied) != FMath::Sign(OverscrollAmount);
23 Если ( bCrossedOverscrollBoundary && ValueBeforeDeltaApplied != 0.f )
25   Записывает в OverscrollAmount значение 0.f
28 Возвращает ValueBeforeDeltaApplied - OverscrollAmount
```

<a id="sym-1555791"></a>

## FOverscroll::GetOverscroll

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 31 · function

```
float FOverscroll::GetOverscroll(const FGeometry & AllottedGeometry) const
```

AST · строки 31–44

```
37 Объявляет — const float OriginShift = FOverscroll::Looseness * FMath::Loge(FOverscroll::Looseness);
40 Объявляет — const float AbsElasticOverscroll = FOverscroll::Looseness * FMath::Loge(FMath::Abs(OverscrollAmount) + FOverscroll::Looseness) - OriginShift;
42 Объявляет — const float AbsOverscroll = FMath::Sign(OverscrollAmount) * AbsElasticOverscroll;
43 Возвращает AbsOverscroll * AllottedGeometry.Scale
```

<a id="sym-1555792"></a>

## FOverscroll::UpdateOverscroll

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 46 · function

```
void FOverscroll::UpdateOverscroll(float InDeltaTime)
```

AST · строки 46–59

```
48 Объявляет — const float PullForce = FMath::Abs(OverscrollAmount) + 1.0f;
49 Объявляет — const float EasedDelta = FOverscroll::OvershootBounceRate * InDeltaTime * FMath::Max(1.0f, PullForce / FOverscroll::OvershootLooseMax);
51 Если ( OverscrollAmount > 0 )
53   Записывает в OverscrollAmount значение FMath::Max(0.0f, OverscrollAmount - EasedDelta)
55 Иначе
57   Записывает в OverscrollAmount значение FMath::Min(0.0f, OverscrollAmount + EasedDelta)
```

<a id="sym-1555793"></a>

## FOverscroll::ShouldApplyOverscroll

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 61 · function

```
bool FOverscroll::ShouldApplyOverscroll(const bool bIsAtStartOfList,const bool bIsAtEndOfList,const float ScrollDelta) const
```

AST · строки 61–70

```
63 Объявляет — const bool bShouldApplyOverscroll = // We can scroll past the edge of the list only if we are at the edge ( bIsAtStartOfList && ScrollDelta < 0 ) || ( bIsAtEndOfList && ScrollDelta > 0 ) || // ... or if we are already past the edge and are scrolling in the opposite direction. ( OverscrollAmount > 0 && ScrollDelta < 0 ) || ( OverscrollAmount < 0 && ScrollDelta > 0 );
69 Возвращает bShouldApplyOverscroll
```

<a id="sym-1555794"></a>

## FOverscroll::ResetOverscroll

Source/Runtime/Slate/Private/Framework/Layout/Overscroll.cpp, строка 72 · function

```
void FOverscroll::ResetOverscroll()
```

Выполняет присваивание OverscrollAmount из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в OverscrollAmount значение 0.0f
```

<a id="sym-1555795"></a>

## FScrollyZoomy::FScrollyZoomy

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 13 · function

```
FScrollyZoomy::FScrollyZoomy(const bool InUseInertialScrolling)
```

AST · строки 13–18

```
14 Инициализирует — : AmountScrolledWhileRightMouseDown(0.0f) , bShowSoftwareCursor(false) , SoftwareCursorPosition(FVector2f::ZeroVector) , UseInertialScrolling(InUseInertialScrolling)
18 Пустое тело функции.
```

<a id="sym-1555796"></a>

## FScrollyZoomy::Tick

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 24 · function

```
void FScrollyZoomy::Tick(const float DeltaTime,IScrollableZoomable & ScrollableZoomable)
```

AST · строки 24–51

```
26 Если (!IsRightClickScrolling())
28   Объявляет — FVector2f ScrollBy = FVector2f::ZeroVector;
30   Вызывает this->HorizontalIntertia.UpdateScrollVelocity(DeltaTime)
31   Объявляет — const float HorizontalScrollVelocity = this->HorizontalIntertia.GetScrollVelocity();
33   Если (HorizontalScrollVelocity != 0.f)
35     Записывает в ScrollBy.X значение HorizontalScrollVelocity * DeltaTime
38   Вызывает this->VerticalIntertia.UpdateScrollVelocity(DeltaTime)
39   Объявляет — const float VerticalScrollVelocity = this->VerticalIntertia.GetScrollVelocity();
41   Если (VerticalScrollVelocity != 0.f)
43     Записывает в ScrollBy.Y значение VerticalScrollVelocity * DeltaTime
46   Если (ScrollBy != FVector2f::ZeroVector)
48     Вызывает ScrollableZoomable.ScrollBy(FVector2D(ScrollBy))
```

<a id="sym-1555797"></a>

## FScrollyZoomy::OnMouseButtonDown

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 54 · function

```
FReply FScrollyZoomy::OnMouseButtonDown(const FPointerEvent & MouseEvent)
```

AST · строки 54–74

```
57 Вызывает this->HorizontalIntertia.ClearScrollVelocity()
58 Вызывает this->VerticalIntertia.ClearScrollVelocity()
60 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
62   Записывает в AmountScrolledWhileRightMouseDown значение 0
70   Возвращает FReply::Handled()
73 Возвращает FReply::Unhandled()
```

<a id="sym-1555798"></a>

## FScrollyZoomy::OnMouseButtonUp

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 77 · function

```
FReply FScrollyZoomy::OnMouseButtonUp(const TSharedRef<SWidget> MyWidget,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 77–110

```
79 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
81   Записывает в AmountScrolledWhileRightMouseDown значение 0
83   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
84   Записывает в bShowSoftwareCursor значение false
87   Если (MyWidget->HasMouseCapture())
89     Объявляет — FSlateRect PanelScreenSpaceRect = MyGeometry.GetLayoutBoundingRect();
90     Объявляет — FVector2f CursorPosition = MyGeometry.LocalToAbsolute(SoftwareCursorPosition);
92     Объявляет — FIntPoint BestPositionInPanel( FMath::RoundToInt(FMath::Clamp(CursorPosition.X, PanelScreenSpaceRect.Left, PanelScreenSpaceRect.Right)), FMath::RoundToInt(FMath::Clamp(CursorPosition.Y, PanelScreenSpaceRect.Top, PanelScreenSpaceRect.Bottom)) );
97     Вызывает Reply.SetMousePos(BestPositionInPanel)
100   Если (!UseInertialScrolling)
102     Вызывает HorizontalIntertia.ClearScrollVelocity()
103     Вызывает VerticalIntertia.ClearScrollVelocity()
106   Возвращает Reply
109 Возвращает FReply::Unhandled()
```

<a id="sym-1555799"></a>

## FScrollyZoomy::OnMouseMove

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 113 · function

```
FReply FScrollyZoomy::OnMouseMove(const TSharedRef<SWidget> MyWidget,IScrollableZoomable & ScrollableZoomable,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 113–150

```
115 Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
119   Обновляет AmountScrolledWhileRightMouseDown операцией += с FMath::Abs(MouseEvent.GetCursorDelta().X) + FMath::Abs(MouseEvent.GetCursorDelta().Y)
123   Если (IsRightClickScrolling())
125     Вызывает this->HorizontalIntertia.AddScrollSample(MouseEvent.GetCursorDelta().X, FPlatformTime::Seconds())
126     Вызывает this->VerticalIntertia.AddScrollSample(MouseEvent.GetCursorDelta().Y, FPlatformTime::Seconds())
127     Объявляет — const bool DidScroll = ScrollableZoomable.ScrollBy(MouseEvent.GetCursorDelta());
129     Объявляет — FReply Reply = FReply::Handled();
132     Если (MyWidget->HasMouseCapture() == false)
134       Вызывает Reply.CaptureMouse(MyWidget).UseHighPrecisionMouseMovement(MyWidget)
135       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition())
136       Записывает в bShowSoftwareCursor значение true
140     Если (DidScroll)
142       Обновляет SoftwareCursorPosition операцией += с MouseEvent.GetCursorDelta()
145     Возвращает Reply
149 Возвращает FReply::Unhandled()
```

<a id="sym-1555800"></a>

## FScrollyZoomy::OnMouseLeave

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 153 · function

```
void FScrollyZoomy::OnMouseLeave(const TSharedRef<SWidget> MyWidget,const FPointerEvent & MouseEvent)
```

AST · строки 153–160

```
155 Если (MyWidget->HasMouseCapture() == false)
158   Записывает в AmountScrolledWhileRightMouseDown значение 0
```

<a id="sym-1555801"></a>

## FScrollyZoomy::OnMouseWheel

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 163 · function

```
FReply FScrollyZoomy::OnMouseWheel(const FPointerEvent & MouseEvent,IScrollableZoomable & ScrollableZoomable)
```

AST · строки 163–174

```
166 Объявляет — const bool DidZoom = ScrollableZoomable.ZoomBy(MouseEvent.GetWheelDelta());
168 Если (DidZoom)
170   Возвращает FReply::Handled()
173 Возвращает FReply::Unhandled()
```

<a id="sym-1555802"></a>

## FScrollyZoomy::OnCursorQuery

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 177 · function

```
FCursorReply FScrollyZoomy::OnCursorQuery() const
```

AST · строки 177–186

```
179 Если (IsRightClickScrolling())
182   Возвращает FCursorReply::Cursor(EMouseCursor::None)
185 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1555803"></a>

## FScrollyZoomy::IsRightClickScrolling

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 189 · function

```
bool FScrollyZoomy::IsRightClickScrolling() const
```

AST · строки 189–192

```
191 Возвращает (AmountScrolledWhileRightMouseDown >= FSlateApplication::Get().GetDragTriggerDistance())
```

<a id="sym-1555804"></a>

## FScrollyZoomy::NeedsSoftwareCursor

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 195 · function

```
bool FScrollyZoomy::NeedsSoftwareCursor() const
```

AST · строки 195–198

```
197 Возвращает bShowSoftwareCursor
```

<a id="sym-1555805"></a>

## FScrollyZoomy::GetSoftwareCursorPosition

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 201 · function

```
UE::Slate::FDeprecateVector2DResult FScrollyZoomy::GetSoftwareCursorPosition() const
```

AST · строки 201–204

```
203 Возвращает SoftwareCursorPosition
```

<a id="sym-1555806"></a>

## FScrollyZoomy::PaintSoftwareCursorIfNeeded

Source/Runtime/Slate/Private/Framework/Layout/ScrollyZoomy.cpp, строка 207 · function

```
int32 FScrollyZoomy::PaintSoftwareCursorIfNeeded(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 207–222

```
209 Если (bShowSoftwareCursor)
211   Объявляет — const FSlateBrush* Brush = FCoreStyle::Get().GetBrush(TEXT("SoftwareCursor_Grab"));
213   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, AllottedGeometry.ToPaintGeometry(Brush->ImageSize, FSlateLayoutTransform(SoftwareCursorPosition - (Brush->ImageSize / 2))), Brush )
221 Возвращает LayerId
```

<a id="sym-1555807"></a>

## FDriverMetaData::Id

Source/Runtime/Slate/Private/Framework/MetaData/DriverMetaData.cpp, строка 6 · function

```
TSharedRef<ISlateMetaData> FDriverMetaData::Id(FName InTag)
```

AST · строки 6–9

```
8 Возвращает MakeShareable(new FDriverIdMetaData(MoveTemp(InTag)))
```

<a id="sym-1555808"></a>

## UE::MultiBoxUtils::GetSearchHierarchyInfoText

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 51 · function

```
FText UE::MultiBoxUtils::GetSearchHierarchyInfoText(const TArray<FText> & SearchTextHierarchyComponents)
```

AST · строки 51–64

```
53 Объявляет — FText HierarchyInfoText = FText::GetEmpty();
54 Если (!SearchTextHierarchyComponents.IsEmpty())
56   Записывает в HierarchyInfoText значение SearchTextHierarchyComponents[0]
57   Цикл — for (int32 Index = 1; Index < SearchTextHierarchyComponents.Num() - 1; ++Index)
59     Записывает в HierarchyInfoText значение FText::Format(INVTEXT("{0}/{1}"), HierarchyInfoText, SearchTextHierarchyComponents[Index])
63 Возвращает HierarchyInfoText
```

<a id="sym-1555809"></a>

## UE::MultiBoxUtils::GetBlockWidgetDisplayText

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 67 · function

```
FText UE::MultiBoxUtils::GetBlockWidgetDisplayText(const TArray<FText> & SearchTextHierarchyComponents)
```

AST · строки 67–70

```
69 Возвращает SearchTextHierarchyComponents.IsEmpty() ? FText::GetEmpty() : SearchTextHierarchyComponents.Last()
```

<a id="sym-1555810"></a>

## UE::MultiBoxUtils::ToString

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 73 · function

```
FString UE::MultiBoxUtils::ToString(const TArray<FText> & SearchTextHierarchyComponents)
```

AST · строки 73–87

```
75 Объявляет — FString Pathname;
76 Если (!SearchTextHierarchyComponents.IsEmpty())
78   Записывает в Pathname значение SearchTextHierarchyComponents[0].ToString()
79   Цикл — for (int32 Index = 1; Index < SearchTextHierarchyComponents.Num(); ++Index)
81     Вызывает Pathname.AppendChar(TEXT('/'))
82     Вызывает Pathname.Append(SearchTextHierarchyComponents[Index].ToString())
86 Возвращает Pathname
```

<a id="sym-1555811"></a>

## FMultiBoxSettings::FMultiBoxSettings

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 97 · function

```
FMultiBoxSettings::FMultiBoxSettings()
```

Передаёт управление ResetToolTipConstructor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ResetToolTipConstructor()
```

<a id="sym-1555812"></a>

## FMultiBoxSettings::ConstructDefaultToolTip

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 102 · function

```
TSharedRef<SToolTip> FMultiBoxSettings::ConstructDefaultToolTip(const TAttribute<FText> & ToolTipText,const TSharedPtr<SWidget> & OverrideContent,const TSharedPtr<const FUICommandInfo> & Action,bool ShowActionShortcut)
```

AST · строки 102–138

```
104 Операция — struct Local { /** Appends the key binding to the end of the provided ToolTip */ static FText AppendKeyBindingToToolTip(const TAttribute<FText> ToolTip, TSharedPtr< const FUICommandInfo> Command) { if (Command.IsValid() && (Command->GetFirstValidChord()->IsValidChord())) { FFormatNamedArguments Args; Args.Add(TEXT("ToolTipDescription"), ToolTip.Get()); Args.Add(TEXT("Keybinding"), Command->GetInputText()); return FText::Format(NSLOCTEXT("ToolBar", "ToolTip + Keybinding", "{ToolTipDescription} ({Keybinding})"), Args); } else { return ToolTip.Get(); } } }
123 Если ( OverrideContent.IsValid() )
125   Возвращает SNew( SToolTip ) [ OverrideContent.ToSharedRef() ]
131 Объявляет — TAttribute<FText> ActualToolTip = ToolTipText;
132 Если (Action.IsValid())
134   Записывает в ActualToolTip значение TAttribute< FText >::Create(TAttribute<FText>::FGetter::CreateStatic(&Local::AppendKeyBindingToToolTip, ToolTipText, Action))
137 Возвращает SNew( SToolTip ).Text(ActualToolTip)
```

<a id="sym-1555813"></a>

## FMultiBoxSettings::ConstructDefaultToolTip::Local::AppendKeyBindingToToolTip

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 107 · function

```
FText FMultiBoxSettings::ConstructDefaultToolTip::Local::AppendKeyBindingToToolTip(const TAttribute<FText> ToolTip,TSharedPtr<const FUICommandInfo> Command)
```

AST · строки 107–120

```
109 Если (Command.IsValid() && (Command->GetFirstValidChord()->IsValidChord()))
111   Объявляет — FFormatNamedArguments Args;
112   Вызывает Args.Add(TEXT("ToolTipDescription"), ToolTip.Get())
113   Вызывает Args.Add(TEXT("Keybinding"), Command->GetInputText())
114   Возвращает FText::Format(NSLOCTEXT("ToolBar", "ToolTip + Keybinding", "{ToolTipDescription} ({Keybinding})"), Args)
116 Иначе
118   Возвращает ToolTip.Get()
```

<a id="sym-1555814"></a>

## FMultiBoxSettings::ResetToolTipConstructor

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 140 · function

```
void FMultiBoxSettings::ResetToolTipConstructor()
```

AST · строки 140–143

```
142 Записывает в ToolTipConstructor значение FConstructToolTip::CreateStatic( &FMultiBoxSettings::ConstructDefaultToolTip )
```

<a id="sym-1555815"></a>

## FMultiBoxCustomization::None

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 145 · prototype

```
const FMultiBoxCustomization FMultiBoxCustomization::None(NAME_None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1555816"></a>

## SMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 148 · function

```
TSharedRef<SWidget> SMultiBlockBaseWidget::AsWidget()
```

Возвращает результат this->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает this->AsShared()
```

<a id="sym-1555817"></a>

## SMultiBlockBaseWidget::AsWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 153 · function

```
TSharedRef<const SWidget> SMultiBlockBaseWidget::AsWidget() const
```

Возвращает результат this->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает this->AsShared()
```

<a id="sym-1555818"></a>

## SMultiBlockBaseWidget::SetOwnerMultiBoxWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 158 · function

```
void SMultiBlockBaseWidget::SetOwnerMultiBoxWidget(TSharedRef<SMultiBoxWidget> InOwnerMultiBoxWidget)
```

Выполняет присваивание OwnerMultiBoxWidget из InOwnerMultiBoxWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в OwnerMultiBoxWidget значение InOwnerMultiBoxWidget
```

<a id="sym-1555819"></a>

## SMultiBlockBaseWidget::SetMultiBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 163 · function

```
void SMultiBlockBaseWidget::SetMultiBlock(TSharedRef<const FMultiBlock> InMultiBlock)
```

Выполняет присваивание MultiBlock из InMultiBlock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в MultiBlock значение InMultiBlock
```

<a id="sym-1555820"></a>

## SMultiBlockBaseWidget::SetOptionsBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 168 · function

```
void SMultiBlockBaseWidget::SetOptionsBlockWidget(TSharedPtr<SWidget> InOptionsBlock)
```

Выполняет присваивание OptionsBlockWidget из InOptionsBlock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–171

```
170 Записывает в OptionsBlockWidget значение InOptionsBlock
```

<a id="sym-1555821"></a>

## SMultiBlockBaseWidget::SetMultiBlockLocation

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 174 · function

```
void SMultiBlockBaseWidget::SetMultiBlockLocation(EMultiBlockLocation::Type InLocation,bool bInSectionContainsIcons)
```

AST · строки 174–178

```
176 Записывает в Location значение InLocation
177 Записывает в bSectionContainsIcons значение bInSectionContainsIcons
```

<a id="sym-1555822"></a>

## SMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 180 · function

```
EMultiBlockLocation::Type SMultiBlockBaseWidget::GetMultiBlockLocation()
```

AST · строки 180–183

```
182 Возвращает Location
```

<a id="sym-1555823"></a>

## SMultiBlockBaseWidget::GetMultiBlockLocation

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 185 · function

```
EMultiBlockLocation::Type SMultiBlockBaseWidget::GetMultiBlockLocation() const
```

AST · строки 185–188

```
187 Возвращает Location
```

<a id="sym-1555824"></a>

## SMultiBlockBaseWidget::OnDragEnter

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 190 · function

```
void SMultiBlockBaseWidget::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 190–196

```
192 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
194   Вызывает OwnerMultiBoxWidget.Pin()->OnCustomCommandDragEnter( MultiBlock.ToSharedRef(), MyGeometry, DragDropEvent )
```

<a id="sym-1555825"></a>

## SMultiBlockBaseWidget::OnDragOver

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 198 · function

```
FReply SMultiBlockBaseWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 198–207

```
200 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
202   Вызывает OwnerMultiBoxWidget.Pin()->OnCustomCommandDragged( MultiBlock.ToSharedRef(), MyGeometry, DragDropEvent )
203   Возвращает FReply::Handled()
206 Возвращает FReply::Unhandled()
```

<a id="sym-1555826"></a>

## SMultiBlockBaseWidget::OnDrop

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 209 · function

```
FReply SMultiBlockBaseWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 209–218

```
211 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
213   Вызывает OwnerMultiBoxWidget.Pin()->OnCustomCommandDropped()
214   Возвращает FReply::Handled()
217 Возвращает FReply::Unhandled()
```

<a id="sym-1555827"></a>

## SMultiBlockBaseWidget::IsInEditMode

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 220 · function

```
bool SMultiBlockBaseWidget::IsInEditMode() const
```

AST · строки 220–228

```
222 Если (OwnerMultiBoxWidget.IsValid())
224   Возвращает OwnerMultiBoxWidget.Pin()->GetMultiBox()->IsInEditMode()
227 Возвращает false
```

<a id="sym-1555828"></a>

## FMultiBlock::MakeWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 238 · function

```
TSharedRef<IMultiBlockBaseWidget> FMultiBlock::MakeWidget(TSharedRef<SMultiBoxWidget> InOwnerMultiBoxWidget,EMultiBlockLocation::Type InLocation,bool bSectionContainsIcons,TSharedPtr<SWidget> OptionsBlockWidget) const
```

AST · строки 238–261

```
240 Объявляет — TSharedRef<IMultiBlockBaseWidget> NewMultiBlockWidget = ConstructWidget();
243 Вызывает NewMultiBlockWidget->SetOwnerMultiBoxWidget( InOwnerMultiBoxWidget )
246 Вызывает NewMultiBlockWidget->SetMultiBlock(AsShared())
248 Вызывает NewMultiBlockWidget->SetOptionsBlockWidget(OptionsBlockWidget)
251 Вызывает NewMultiBlockWidget->SetMultiBlockLocation(InLocation, bSectionContainsIcons)
254 Объявляет — const ISlateStyle* const StyleSet = InOwnerMultiBoxWidget->GetStyleSet();
255 Объявляет — FName StyleName = (StyleNameOverride != NAME_None) ? StyleNameOverride : InOwnerMultiBoxWidget->GetStyleName();
258 Вызывает NewMultiBlockWidget->BuildMultiBlockWidget(StyleSet, StyleName)
260 Возвращает NewMultiBlockWidget
```

<a id="sym-1555829"></a>

## FMultiBlock::SetSearchable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 263 · function

```
void FMultiBlock::SetSearchable(bool InSearchable)
```

Выполняет присваивание bSearchable из InSearchable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в bSearchable значение InSearchable
```

<a id="sym-1555830"></a>

## FMultiBlock::GetSearchable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 268 · function

```
bool FMultiBlock::GetSearchable() const
```

AST · строки 268–271

```
270 Возвращает bSearchable
```

<a id="sym-1555831"></a>

## FMultiBlock::GetVisibilityOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 273 · function

```
TAttribute<EVisibility> FMultiBlock::GetVisibilityOverride() const
```

AST · строки 273–276

```
275 Возвращает VisibilityOverride
```

<a id="sym-1555832"></a>

## FMultiBlock::SetVisibilityOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 278 · function

```
void FMultiBlock::SetVisibilityOverride(TAttribute<EVisibility> InVisibilityOverride)
```

Выполняет присваивание VisibilityOverride из InVisibilityOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в VisibilityOverride значение InVisibilityOverride
```

<a id="sym-1555833"></a>

## FMultiBlock::GetResizeParams

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 283 · function

```
const TAttribute<FMenuEntryResizeParams> & FMultiBlock::GetResizeParams() const
```

Границы Ctags · строки 283–286

```
285 Возвращает ResizeParams
```

<a id="sym-1555834"></a>

## FMultiBlock::SetResizeParams

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 288 · function

```
void FMultiBlock::SetResizeParams(const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

Выполняет присваивание ResizeParams из InResizeParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–291

```
290 Записывает в ResizeParams значение InResizeParams
```

<a id="sym-1555835"></a>

## FMultiBox::FMultiBox

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 299 · function

```
FMultiBox::FMultiBox(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 299–315

```
300 Инициализирует — : bHasSearchWidget(false) , bIsFocusable(true) , CommandLists() , Blocks() , StyleSet( &FCoreStyle::Get() ) , StyleName( "ToolBar" ) , Type( InType ) , bShouldCloseWindowAfterMenuSelection( bInShouldCloseWindowAfterMenuSelection ) , LastSelectedCommandIndex( INDEX_NONE )
311 Если (InType == EMultiBoxType::SlimHorizontalToolBar || InType == EMultiBoxType::SlimHorizontalUniformToolBar)
313   Записывает в StyleName значение "SlimToolBar"
```

<a id="sym-1555836"></a>

## FMultiBox::~FMultiBox

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 317 · function

```
FMultiBox::~FMultiBox()
```

AST · строки 317–323

```
319 Если (UToolMenuBase* ToolMenu = GetToolMenu())
321   Вызывает ToolMenu->OnMenuDestroyed()
```

<a id="sym-1555837"></a>

## FMultiBox::Create

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 325 · function

```
TSharedRef<FMultiBox> FMultiBox::Create(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection)
```

AST · строки 325–330

```
327 Объявляет — TSharedRef<FMultiBox> NewBox = MakeShareable( new FMultiBox( InType, InCustomization, bInShouldCloseWindowAfterMenuSelection ) );
329 Возвращает NewBox
```

<a id="sym-1555838"></a>

## FMultiBox::AddMultiBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 335 · function

```
void FMultiBox::AddMultiBlock(TSharedRef<const FMultiBlock> InBlock)
```

AST · строки 335–345

```
337 Вызывает checkSlow( !Blocks.Contains( InBlock ) )
339 Если ( InBlock->GetActionList().IsValid() )
341   Вызывает CommandLists.AddUnique( InBlock->GetActionList() )
344 Вызывает Blocks.Add( InBlock )
```

<a id="sym-1555839"></a>

## FMultiBox::AddMultiBlockToFront

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 347 · function

```
void FMultiBox::AddMultiBlockToFront(TSharedRef<const FMultiBlock> InBlock)
```

AST · строки 347–357

```
349 Вызывает checkSlow(!Blocks.Contains(InBlock))
351 Если (InBlock->GetActionList().IsValid())
353   Вызывает CommandLists.AddUnique(InBlock->GetActionList())
356 Вызывает Blocks.Insert(InBlock, 0)
```

<a id="sym-1555840"></a>

## FMultiBox::RemoveCustomMultiBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 359 · function

```
void FMultiBox::RemoveCustomMultiBlock(TSharedRef<const FMultiBlock> InBlock)
```

AST · строки 359–372

```
361 Если ( IsCustomizable() )
363   Объявляет — int32 Index = Blocks.Find( InBlock );
366   Если ( Index != INDEX_NONE )
368     Вызывает Blocks.RemoveAt( Index )
```

<a id="sym-1555841"></a>

## FMultiBox::InsertCustomMultiBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 374 · function

```
void FMultiBox::InsertCustomMultiBlock(TSharedRef<const FMultiBlock> InBlock,int32 Index)
```

AST · строки 374–474

```
376 Если (IsCustomizable() && ensure(InBlock->GetExtensionHook() != NAME_None))
378   Объявляет — int32 ExistingIndex = Blocks.Find( InBlock );
380   Объявляет — FName DestinationBlockName = NAME_None;
381   Объявляет — FName DestinationSectionName = NAME_None;
382   Если (Blocks.IsValidIndex(Index))
384     Записывает в DestinationBlockName значение Blocks[Index]->GetExtensionHook()
386     Объявляет — int32 DestinationSectionEndIndex = INDEX_NONE;
387     Объявляет — int32 DestinationSectionIndex = GetSectionEditBounds(Index, DestinationSectionEndIndex);
388     Если (Blocks.IsValidIndex(DestinationSectionIndex))
390       Записывает в DestinationSectionName значение Blocks[DestinationSectionIndex]->GetExtensionHook()
394   Если (InBlock->IsPartOfHeading())
396     Если (InBlock->GetExtensionHook() == DestinationSectionName)
398       Завершает вызов без значения
401     Если (ExistingIndex != INDEX_NONE)
403       Объявляет — int32 SourceSectionEndIndex = INDEX_NONE;
404       Объявляет — int32 SourceSectionIndex = GetSectionEditBounds(ExistingIndex, SourceSectionEndIndex);
405       Если (SourceSectionIndex != INDEX_NONE && SourceSectionEndIndex != INDEX_NONE)
407         Объявляет — bool bHadSeparator = Blocks[SourceSectionIndex]->IsSeparator();
409         Объявляет — TArray< TSharedRef< const FMultiBlock > > BlocksToMove;
410         Вызывает BlocksToMove.Reset(SourceSectionEndIndex - SourceSectionIndex + 1)
411         Цикл — for (int32 BlockIdx = SourceSectionIndex; BlockIdx < SourceSectionEndIndex; ++BlockIdx)
413           Вызывает BlocksToMove.Add(Blocks[BlockIdx])
416         Вызывает Blocks.RemoveAt(SourceSectionIndex, SourceSectionEndIndex - SourceSectionIndex, EAllowShrinking::No)
418         Если (Index > SourceSectionIndex)
420           Обновляет Index операцией -= с BlocksToMove.Num()
423         Если (Index == 0)
426           Если (Blocks.Num() > 0 && (Blocks[0]->GetType() == EMultiBlockType::Heading))
428             Вызывает BlocksToMove.Add(MakeShareable(new FMenuSeparatorBlock(Blocks[0]->GetExtensionHook(), /* bInIsPartOfHeading=*/ true)))
431         Иначе
434           Если (BlocksToMove.Num() > 0 && (BlocksToMove[0]->GetType() == EMultiBlockType::Heading))
436             Вызывает BlocksToMove.Insert(MakeShareable(new FMenuSeparatorBlock(BlocksToMove[0]->GetExtensionHook(), /* bInIsPartOfHeading=*/ true)), 0)
440         Вызывает Blocks.Insert(BlocksToMove, Index)
443         Если (Blocks.Num() > 0 && Blocks[0]->IsSeparator())
445           Вызывает Blocks.RemoveAt(0, EAllowShrinking::No)
448         Если (UToolMenuBase* ToolMenu = GetToolMenu())
450           Вызывает ToolMenu->UpdateMenuCustomizationFromMultibox(SharedThis(this))
455   Иначе
457     Если (ExistingIndex != INDEX_NONE)
459       Вызывает Blocks.RemoveAt(ExistingIndex)
460       Если (ExistingIndex < Index)
462         Операция — --Index
466     Вызывает Blocks.Insert(InBlock, Index)
468     Если (UToolMenuBase* ToolMenu = GetToolMenu())
470       Вызывает ToolMenu->UpdateMenuCustomizationFromMultibox(SharedThis(this))
```

<a id="sym-1555842"></a>

## FMultiBox::MakeWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 481 · function

```
TSharedRef<SMultiBoxWidget> FMultiBox::MakeWidget(bool bSearchable,FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride,TAttribute<float> InMaxHeight)
```

AST · строки 481–507

```
483 Объявляет — TSharedRef< SMultiBoxWidget > NewMultiBoxWidget = SNew( SMultiBoxWidget );
487 Вызывает NewMultiBoxWidget->SetSearchable( bSearchable )
490 Вызывает NewMultiBoxWidget->SetMultiBox( AsShared() )
493 Вызывает NewMultiBoxWidget->SetMaxHeight( InMaxHeight )
495 Если ( (InMakeMultiBoxBuilderOverride != nullptr) && (InMakeMultiBoxBuilderOverride->IsBound()) )
497   Объявляет — TSharedRef<FMultiBox> ThisMultiBox = AsShared();
498   Вызывает InMakeMultiBoxBuilderOverride->Execute( ThisMultiBox, NewMultiBoxWidget )
500 Иначе
503   Вызывает NewMultiBoxWidget->BuildMultiBoxWidget()
506 Возвращает NewMultiBoxWidget
```

<a id="sym-1555843"></a>

## FMultiBox::IsCustomizable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 509 · function

```
bool FMultiBox::IsCustomizable() const
```

AST · строки 509–517

```
511 Если (UToolMenuBase* ToolMenu = GetToolMenu())
513   Возвращает ToolMenu->IsEditing()
516 Возвращает false
```

<a id="sym-1555844"></a>

## FMultiBox::GetLastSelectedCommandIndex

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 519 · function

```
int32 FMultiBox::GetLastSelectedCommandIndex() const
```

AST · строки 519–522

```
521 Возвращает LastSelectedCommandIndex
```

<a id="sym-1555845"></a>

## FMultiBox::SetLastSelectedCommandIndex

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 524 · function

```
void FMultiBox::SetLastSelectedCommandIndex(const int32 InLastSelectedCommandIndex)
```

Выполняет присваивание LastSelectedCommandIndex из InLastSelectedCommandIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 524–527

```
526 Записывает в LastSelectedCommandIndex значение InLastSelectedCommandIndex
```

<a id="sym-1555846"></a>

## FMultiBox::GetCustomizationName

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 529 · function

```
FName FMultiBox::GetCustomizationName() const
```

AST · строки 529–532

```
531 Возвращает NAME_None
```

<a id="sym-1555847"></a>

## FMultiBox::MakeMultiBlockFromCommand

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 534 · function

```
TSharedPtr<FMultiBlock> FMultiBox::MakeMultiBlockFromCommand(TSharedPtr<const FUICommandInfo> CommandInfo,bool bCommandMustBeBound) const
```

AST · строки 534–580

```
536 Объявляет — TSharedPtr<FMultiBlock> NewBlock;
539 Объявляет — TSharedPtr<const FUICommandList> CommandList;
541 Цикл — for (int32 CommandListIndex = 0; CommandListIndex < CommandLists.Num(); ++CommandListIndex )
543   Объявляет — TSharedPtr<const FUICommandList> TestCommandList = CommandLists[CommandListIndex];
544   Если ( TestCommandList->GetActionForCommand( CommandInfo.ToSharedRef() ) != NULL )
546     Записывает в CommandList значение TestCommandList
547     Выходит из ближайшего цикла или switch — break;
552 Если ( !bCommandMustBeBound && !CommandList.IsValid() && CommandLists.Num() > 0 )
556   Записывает в CommandList значение CommandLists[0]
559 Если ( !bCommandMustBeBound || CommandList.IsValid() )
562   Выбор ветви — switch ( Type )
564     Ветка EMultiBoxType::ToolBar
565     Ветка EMultiBoxType::UniformToolBar
567       Записывает в NewBlock значение MakeShareable( new FToolBarButtonBlock( CommandInfo, CommandList ) )
569       Выходит из ближайшего цикла или switch — break;
570     Ветка EMultiBoxType::Menu
572       Записывает в NewBlock значение MakeShareable( new FMenuEntryBlock( NAME_None, CommandInfo, CommandList ) )
574       Выходит из ближайшего цикла или switch — break;
578 Возвращает NewBlock
```

<a id="sym-1555848"></a>

## FMultiBox::FindBlockFromNameAndType

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 582 · function

```
TSharedPtr<const FMultiBlock> FMultiBox::FindBlockFromNameAndType(const FName InName,const EMultiBlockType InType) const
```

AST · строки 582–593

```
584 Перебор — for (const auto& Block : Blocks)
586   Если (Block->GetExtensionHook() == InName && Block->GetType() == InType)
588     Возвращает Block
592 Возвращает nullptr
```

<a id="sym-1555849"></a>

## FMultiBox::GetSectionEditBounds

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 595 · function

```
int32 FMultiBox::GetSectionEditBounds(const int32 Index,int32 & OutSectionEndIndex) const
```

AST · строки 595–638

```
598 Если (!IsInEditMode())
600   Возвращает INDEX_NONE
603 Объявляет — int32 SectionBeginIndex = INDEX_NONE;
604 Цикл — for (int32 BlockIdx = Index; BlockIdx >= 0; --BlockIdx)
606   Если (Blocks[BlockIdx]->GetType() == EMultiBlockType::Heading)
608     Если (BlockIdx > 0 && Blocks[BlockIdx - 1]->IsSeparator() && Blocks[BlockIdx]->GetExtensionHook() == Blocks[BlockIdx - 1]->GetExtensionHook())
610       Записывает в SectionBeginIndex значение BlockIdx - 1
612     Иначе
614       Записывает в SectionBeginIndex значение BlockIdx
616     Выходит из ближайшего цикла или switch — break;
620 Записывает в OutSectionEndIndex значение Blocks.Num()
621 Цикл — for (int32 BlockIdx = Index + 1; BlockIdx < Blocks.Num(); ++BlockIdx)
623   Если (Blocks[BlockIdx]->GetType() == EMultiBlockType::Heading)
625     Если (BlockIdx > 0 && Blocks[BlockIdx - 1]->IsSeparator() && Blocks[BlockIdx]->GetExtensionHook() == Blocks[BlockIdx - 1]->GetExtensionHook())
627       Записывает в OutSectionEndIndex значение BlockIdx - 1
629     Иначе
631       Записывает в OutSectionEndIndex значение BlockIdx
633     Выходит из ближайшего цикла или switch — break;
637 Возвращает SectionBeginIndex
```

<a id="sym-1555850"></a>

## FMultiBox::GetToolMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 640 · function

```
UToolMenuBase * FMultiBox::GetToolMenu() const
```

Возвращает результат WeakToolMenu.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает WeakToolMenu.Get()
```

<a id="sym-1555851"></a>

## FMultiBox::IsInEditMode

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 645 · function

```
bool FMultiBox::IsInEditMode() const
```

AST · строки 645–649

```
647 Объявляет — UToolMenuBase* ToolMenu = GetToolMenu();
648 Возвращает ToolMenu && ToolMenu->IsEditing()
```

<a id="sym-1555852"></a>

## SMultiBoxWidget::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 651 · function

```
void SMultiBoxWidget::Construct(const FArguments & InArgs)
```

AST · строки 651–655

```
653 Записывает в LinkedBoxManager значение MakeShared<FLinkedBoxManager>()
654 Вызывает SetContentScale(InArgs._ContentScale)
```

<a id="sym-1555853"></a>

## SMultiBoxWidget::GenerateTiles

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 657 · function

```
TSharedRef<ITableRow> SMultiBoxWidget::GenerateTiles(TSharedPtr<SWidget> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 657–663

```
659 Возвращает SNew(STableRow< TSharedPtr<SWidget> >, OwnerTable) [ Item.ToSharedRef() ]
```

<a id="sym-1555854"></a>

## SMultiBoxWidget::GetItemWidth

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 665 · function

```
float SMultiBoxWidget::GetItemWidth() const
```

AST · строки 665–673

```
667 Объявляет — float MaxItemWidth = 0;
668 Цикл — for (int32 i = 0; i < TileViewWidgets.Num(); ++i)
670   Записывает в MaxItemWidth значение FMath::Max(TileViewWidgets[i]->GetDesiredSize().X, MaxItemWidth)
672 Возвращает MaxItemWidth
```

<a id="sym-1555855"></a>

## SMultiBoxWidget::GetItemHeight

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 675 · function

```
float SMultiBoxWidget::GetItemHeight() const
```

AST · строки 675–683

```
677 Объявляет — float MaxItemHeight = 0;
678 Цикл — for (int32 i = 0; i < TileViewWidgets.Num(); ++i)
680   Записывает в MaxItemHeight значение FMath::Max(TileViewWidgets[i]->GetDesiredSize().Y, MaxItemHeight)
682 Возвращает MaxItemHeight
```

<a id="sym-1555856"></a>

## SMultiBoxWidget::IsBlockBeingDragged

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 685 · function

```
bool SMultiBoxWidget::IsBlockBeingDragged(TSharedPtr<const FMultiBlock> Block) const
```

AST · строки 685–693

```
687 Если ( DragPreview.PreviewBlock.IsValid() )
689   Возвращает DragPreview.PreviewBlock->GetActualBlock() == Block
692 Возвращает false
```

<a id="sym-1555857"></a>

## SMultiBoxWidget::GetCustomizationBorderDragVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 695 · function

```
EVisibility SMultiBoxWidget::GetCustomizationBorderDragVisibility(const FName InBlockName,const EMultiBlockType InBlockType,bool & bOutInsertAfter) const
```

AST · строки 695–724

```
697 Записывает в bOutInsertAfter значение false
699 Если (DragPreview.PreviewBlock.IsValid())
701   Объявляет — const TArray< TSharedRef< const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
702   Если (Blocks.IsValidIndex(DragPreview.InsertIndex))
704     Если (InBlockName != NAME_None)
706       Объявляет — const TSharedRef< const FMultiBlock >& DropDestination = Blocks[DragPreview.InsertIndex];
707       Если (DropDestination->GetExtensionHook() == InBlockName && DropDestination->GetType() == InBlockType)
709         Возвращает EVisibility::Visible
713   Иначе
713     Если (Blocks.Num() == DragPreview.InsertIndex)
715       Если (Blocks.Num() > 0 && Blocks.Last()->GetExtensionHook() == InBlockName && Blocks.Last()->GetType() == InBlockType)
717         Записывает в bOutInsertAfter значение true
718         Возвращает EVisibility::Visible
723 Возвращает EVisibility::Collapsed
```

<a id="sym-1555858"></a>

## SMultiBoxWidget::AddBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 726 · function

```
void SMultiBoxWidget::AddBlockWidget(const FMultiBlock & Block,TSharedPtr<SHorizontalBox> HorizontalBox,TSharedPtr<SVerticalBox> VerticalBox,TSharedPtr<SPanel> Panel,EMultiBlockLocation::Type InLocation,bool bSectionContainsIcons,TSharedPtr<const FToolBarComboButtonBlock> OptionsBlock)
```

AST · строки 726–1038

```
728 Вызывает check( MultiBox.IsValid() )
731 Если ( Block.IsSeparator() && (MultiBox->GetType() == EMultiBoxType::UniformToolBar || MultiBox->GetType() == EMultiBoxType::SlimHorizontalUniformToolBar))
733   Завершает вызов без значения
736 Объявляет — bool bDisplayExtensionHooks = FMultiBoxSettings::DisplayMultiboxHooks.Get() && Block.GetExtensionHook() != NAME_None;
738 Объявляет — TSharedPtr<SWidget> OptionsWidget;
739 Если (OptionsBlock)
741   Записывает в OptionsWidget значение OptionsBlock->MakeWidget(SharedThis(this), EMultiBlockLocation::None, bSectionContainsIcons, nullptr)->AsWidget()
744 Объявляет — TSharedRef<SWidget> BlockWidget = Block.MakeWidget(SharedThis(this), InLocation, bSectionContainsIcons, OptionsWidget)->AsWidget();
746 Если (FName TutorialHighlightName = Block.GetTutorialHighlightName(); !TutorialHighlightName.IsNone())
748   Вызывает BlockWidget->AddMetadata(MakeShared<FTagMetaData>(TutorialHighlightName))
752 Объявляет — TSharedRef<const FMultiBlock> BlockRef = Block.AsShared();
753 Если (TSharedPtr<FFlattenSearchableBlockInfo>* FlattenBlockInfo = FlattenSearchableBlocks.Find(BlockRef))
756   Объявляет — TSharedRef<SWidget> FlattenWidget = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SBox) .Padding(FMargin(5, 0)) .Visibility(TAttribute<EVisibility>::Create(TAttribute<EVisibility>::FGetter::CreateSPLambda(this, [this, BlockRef]() { if (const TSharedPtr<FFlattenSearchableBlockInfo>* FoundBlockInfo = FlattenSearchableBlocks.Find(BlockRef)) { return (*FoundBlockInfo)->HierarchyTipVisibility; } return EVisibility::Collapsed; }))) [ SNew(STextBlock) .Text(UE::MultiBoxUtils::GetSearchHierarchyInfoText((*FlattenBlockInfo)->SearchableTextHierarchyComponents)) ] ] +SVerticalBox::Slot() .AutoHeight() [ BlockWidget ];
781   Записывает в (*FlattenBlockInfo)->Widget значение FlattenWidget
784   Вызывает FlattenSearchableWidgets.Emplace(BlockWidget, *FlattenBlockInfo)
787   Вызывает FlattenWidget->SetVisibility(EVisibility::Collapsed)
790   Если (TArray<FText>* SearchableTextHierarchy = MultiBoxWidgets.Find(BlockWidget))
793     Записывает в *SearchableTextHierarchy значение (*FlattenBlockInfo)->SearchableTextHierarchyComponents
796   Записывает в BlockWidget значение FlattenWidget
799 Объявляет — const ISlateStyle* const StyleSet = MultiBox->GetStyleSet();
801 Объявляет — TSharedPtr<SWidget> FinalWidget;
803 Если (MultiBox->ModifyBlockWidgetAfterMake.IsBound())
805   Записывает в FinalWidget значение MultiBox->ModifyBlockWidgetAfterMake.Execute(SharedThis(this), Block, BlockWidget)
807 Иначе
809   Записывает в FinalWidget значение BlockWidget
812 Объявляет — TSharedRef<SWidget> FinalWidgetWithHook = SNullWidget::NullWidget;
814 Если (bDisplayExtensionHooks)
816   Записывает в FinalWidgetWithHook значение SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() [ SNew(STextBlock) .Visibility(bDisplayExtensionHooks ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(StyleSet->GetColor("MultiboxHookColor")) .Text(FText::FromName(Block.GetExtensionHook())) ] + SVerticalBox::Slot() [ FinalWidget.ToSharedRef() ]
832 Иначе
834   Записывает в FinalWidgetWithHook значение FinalWidget.ToSharedRef()
837 Выбор ветви — switch (MultiBox->GetType())
839   Ветка EMultiBoxType::MenuBar
840   Ветка EMultiBoxType::ToolBar
841   Ветка EMultiBoxType::SlimHorizontalToolBar
843     Объявляет — FMenuEntryStyleParams StyleParams;
844     Объявляет — const bool bOverride = Block.GetAlignmentOverrides(StyleParams);
847     Объявляет — SHorizontalBox::FScopedWidgetSlotArguments NewSlot = HorizontalBox->AddSlot();
849     Операция — NewSlot.Padding(0.f) [ FinalWidgetWithHook ]
854     Вызывает FinalMultiBoxWidgets.Add(FinalWidgetWithHook.ToSharedPtr(), BlockRef.ToSharedPtr())
856     Вызывает NewSlot.AutoWidth()
858     Если (bOverride)
860       Вызывает NewSlot .HAlign(StyleParams.HorizontalAlignment) .VAlign(StyleParams.VerticalAlignment.Get(VAlign_Fill))
864       Если (StyleParams.SizeRule.IsSet())
866         Объявляет — FSizeParam::ESizeRule SizeRule = StyleParams.SizeRule.GetValue();
867         Если (SizeRule == FSizeParam::SizeRule_Stretch)
869           Вызывает NewSlot.FillWidth(StyleParams.FillSize.Get(1.0f))
871         Иначе
871           Если (SizeRule == FSizeParam::SizeRule_StretchContent)
873             Вызывает NewSlot.FillContentWidth( StyleParams.FillSize.Get(1.0f), StyleParams.FillSizeMin.Get(StyleParams.FillSize.Get(1.0f)))
879       Если (StyleParams.MinimumSize.IsSet() || StyleParams.MinimumSize.IsBound())
881         Вызывает NewSlot.MinWidth(StyleParams.MinimumSize)
884       Если (StyleParams.MaximumSize.IsSet() || StyleParams.MaximumSize.IsBound())
886         Вызывает NewSlot.MaxWidth(StyleParams.MaximumSize)
891     Выходит из ближайшего цикла или switch — break;
892   Ветка EMultiBoxType::SlimWrappingToolBar
894     Объявляет — FMenuEntryStyleParams StyleParams;
895     Объявляет — const bool bOverride = Block.GetAlignmentOverrides(StyleParams);
898     Объявляет — static const FName PrioritizedWrapBoxTypeName("SPrioritizedWrapBox");
901     Если (Panel->GetType() != PrioritizedWrapBoxTypeName)
903       Выходит из ближайшего цикла или switch — break;
906     Объявляет — TSharedPtr<SPrioritizedWrapBox> PrioritizedWrapBox = StaticCastSharedPtr<SPrioritizedWrapBox>(Panel);
907     Если (!PrioritizedWrapBox.IsValid())
909       Выходит из ближайшего цикла или switch — break;
912     Объявляет — const FMenuEntryResizeParams ResizeParams = Block.GetResizeParams().Get();
914     Объявляет — TAttribute<bool> AllowWrapping = ResizeParams.Wrapping.Allow;
915     Если (!AllowWrapping.IsSet() && StyleSet->HasWidgetStyle<FToolBarStyle>(MultiBox->GetStyleName()))
918       Объявляет — const FToolBarStyle& Style = StyleSet->GetWidgetStyle<FToolBarStyle>(MultiBox->GetStyleName());
919       Записывает в AllowWrapping значение Style.bAllowWrappingDefault
922     Объявляет — SPrioritizedWrapBox::FScopedWidgetSlotArguments NewSlot = PrioritizedWrapBox->AddSlot();
923     Вызывает NewSlot.AllowWrapping(AllowWrapping)
924     Вызывает NewSlot.WrapPriority(ResizeParams.Wrapping.Priority.IsSet() ? ResizeParams.Wrapping.Priority : FMenuEntryResizeParams::FWrappingParams::DefaultPriority)
925     Вызывает NewSlot.WrapMode(ResizeParams.Wrapping.Mode.IsSet() ? ResizeParams.Wrapping.Mode : FMenuEntryResizeParams::FWrappingParams::DefaultMode)
926     Вызывает NewSlot.VerticalOverflowBehavior(ResizeParams.Wrapping.VerticalOverflowBehavior.Get(FMenuEntryResizeParams::FWrappingParams::DefaultVerticalOverflowBehavior))
927     Вызывает NewSlot.ForceNewLine(ResizeParams.Wrapping.ForceNewLine.Get(FMenuEntryResizeParams::FWrappingParams::DefaultForceNewLine))
928     Вызывает NewSlot.ExcludeIfFirstOrLast(Block.IsSeparator())
930     Операция — NewSlot.Padding(0.f) [ FinalWidgetWithHook ]
935     Вызывает FinalMultiBoxWidgets.Add(FinalWidgetWithHook.ToSharedPtr(), BlockRef.ToSharedPtr())
937     Вызывает NewSlot.SizeParam(FAuto())
939     Если (bOverride)
941       Вызывает NewSlot .HAlign(StyleParams.HorizontalAlignment) .VAlign(StyleParams.VerticalAlignment.Get(VAlign_Fill))
945       Если (StyleParams.SizeRule.IsSet())
947         Объявляет — FSizeParam::ESizeRule SizeRule = StyleParams.SizeRule.GetValue();
948         Если (SizeRule == FSizeParam::SizeRule_Stretch)
950           Вызывает NewSlot.SizeParam(FStretch(StyleParams.FillSize.Get(1.0f)))
952         Иначе
952           Если (SizeRule == FSizeParam::SizeRule_StretchContent)
954             Вызывает NewSlot.SizeParam(FStretchContent( StyleParams.FillSize.Get(1.0f), StyleParams.FillSizeMin.Get(StyleParams.FillSize.Get(1.0f))))
960       Если (StyleParams.MinimumSize.IsSet() || StyleParams.MinimumSize.IsBound())
962         Вызывает NewSlot.MinSize(StyleParams.MinimumSize)
965       Если (StyleParams.MaximumSize.IsSet() || StyleParams.MaximumSize.IsBound())
967         Вызывает NewSlot.MaxSize(StyleParams.MaximumSize)
972     Выходит из ближайшего цикла или switch — break;
973   Ветка EMultiBoxType::VerticalToolBar
975     Если (UniformToolbarPanel.IsValid())
977       Операция — UniformToolbarPanel->AddSlot() [ FinalWidgetWithHook ]
982     Иначе
984       Операция — VerticalBox->AddSlot() .AutoHeight() [ FinalWidgetWithHook ]
991     Вызывает FinalMultiBoxWidgets.Add(FinalWidgetWithHook.ToSharedPtr(), BlockRef.ToSharedPtr())
993     Выходит из ближайшего цикла или switch — break;
994   Ветка EMultiBoxType::UniformToolBar
995   Ветка EMultiBoxType::SlimHorizontalUniformToolBar
997     Операция — UniformToolbarPanel->AddSlot() [ FinalWidgetWithHook ]
1002     Вызывает FinalMultiBoxWidgets.Add(FinalWidgetWithHook.ToSharedPtr(), BlockRef.ToSharedPtr())
1004     Выходит из ближайшего цикла или switch — break;
1005   Ветка EMultiBoxType::ButtonRow
1007     Вызывает TileViewWidgets.Add( FinalWidget.ToSharedRef() )
1009     Вызывает FinalMultiBoxWidgets.Add(FinalWidget, BlockRef.ToSharedPtr())
1011     Выходит из ближайшего цикла или switch — break;
1012   Ветка EMultiBoxType::Menu
1014     Операция — VerticalBox->AddSlot() .AutoHeight() .Padding( 0.0f, 0.0f, 0.0f, 0.0f ) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(bDisplayExtensionHooks ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(StyleSet->GetColor("MultiboxHookColor")) .Text(FText::FromName(Block.GetExtensionHook())) ] +SHorizontalBox::Slot() [ FinalWidget.ToSharedRef() ] ]
1034     Вызывает FinalMultiBoxWidgets.Add(FinalWidget, BlockRef.ToSharedPtr())
1036     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1555859"></a>

## SMultiBoxWidget::AddBlockWidget::__anon30d9070f0102

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 763 · function

```
SMultiBoxWidget::AddBlockWidget::__anon30d9070f0102()
```

Лямбда AST · строки 763–769

```
762 Захват лямбды — [this, BlockRef]
764 Если (const TSharedPtr<FFlattenSearchableBlockInfo>* FoundBlockInfo = FlattenSearchableBlocks.Find(BlockRef))
766   Возвращает (*FoundBlockInfo)->HierarchyTipVisibility
768 Возвращает EVisibility::Collapsed
```

<a id="sym-1555860"></a>

## SMultiBoxWidget::SetSearchable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1040 · function

```
void SMultiBoxWidget::SetSearchable(bool InSearchable)
```

Выполняет присваивание bSearchable из InSearchable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1040–1043

```
1042 Записывает в bSearchable значение InSearchable
```

<a id="sym-1555861"></a>

## SMultiBoxWidget::GetSearchable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1045 · function

```
bool SMultiBoxWidget::GetSearchable() const
```

AST · строки 1045–1048

```
1047 Возвращает bSearchable
```

<a id="sym-1555862"></a>

## SMultiBoxWidget::CreateSearchTextWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1051 · function

```
void SMultiBoxWidget::CreateSearchTextWidget()
```

AST · строки 1051–1080

```
1053 Если (!MultiBox->bHasSearchWidget || !bSearchable)
1055   Завершает вызов без значения
1058 Записывает в SearchTextWidget значение SNew(SSearchBox) .HintText(LOCTEXT("SearchHintStartTyping", "Start typing to search")) .SelectAllTextWhenFocused(false) .OnTextChanged(this, &SMultiBoxWidget::OnFilterTextChanged) .OnTextCommitted(this, &SMultiBoxWidget::OnFilterTextCommitted)
1065 Объявляет — TSharedRef<SBox> SearchBox = SNew(SBox) .Padding(FMargin(8, 0, 8, 0)) .Visibility(this, &SMultiBoxWidget::GetSearchBoxVisibility) [ SearchTextWidget.ToSharedRef() ];
1073 Объявляет — FMenuEntryStyleParams StyleParams;
1074 Записывает в StyleParams.bNoIndent значение false
1076 Объявляет — TSharedRef<FWidgetBlock> NewWidgetBlock = MakeShared<FWidgetBlock>(SearchBox, FText::GetEmpty(), FText(), StyleParams);
1077 Вызывает NewWidgetBlock->SetSearchable(false)
1079 Вызывает MultiBox->AddMultiBlockToFront(NewWidgetBlock)
```

<a id="sym-1555863"></a>

## SMultiBoxWidget::GetSearchBoxVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1082 · function

```
EVisibility SMultiBoxWidget::GetSearchBoxVisibility() const
```

AST · строки 1082–1086

```
1084 Объявляет — const bool bShow = !SearchText.IsEmpty() || ShouldShowMenuSearchField();
1085 Возвращает bShow ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1555864"></a>

## SMultiBoxWidget::OnFilterTextChanged

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1089 · function

```
void SMultiBoxWidget::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 1089–1111

```
1091 Объявляет — const bool bInitialSearch = SearchText.IsEmpty();
1095 Записывает в SearchText значение InFilterText
1099 Если (bSearchable && bInitialSearch && !InFilterText.IsEmpty() && !FSlateApplication::Get().HasUserFocusedDescendants(SearchTextWidget.ToSharedRef(), 0))
1102   Если (SearchTextWidget.IsValid() && SearchBlockWidget.IsValid())
1105     Вызывает SearchBlockWidget->SetVisibility(EVisibility::Visible)
1106     Вызывает FSlateApplication::Get().SetUserFocus(0, SearchTextWidget)
1110 Вызывает FilterMultiBoxEntries()
```

<a id="sym-1555865"></a>

## SMultiBoxWidget::OnFilterTextCommitted

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1113 · function

```
void SMultiBoxWidget::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitType)
```

AST · строки 1113–1120

```
1115 Если (CommitType == ETextCommit::Type::OnCleared)
1117   Записывает в SearchText значение InFilterText
1118   Вызывает FilterMultiBoxEntries()
```

<a id="sym-1555866"></a>

## SMultiBoxWidget::BuildMultiBoxWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1125 · function

```
void SMultiBoxWidget::BuildMultiBoxWidget()
```

AST · строки 1125–1530

```
1127 Вызывает check( MultiBox.IsValid() )
1130 Объявляет — const TArray< TSharedRef< const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
1131 Если ( Blocks.Num() == 0 )
1134   Если (ChildSlot.Num() > 0 && ChildSlot.GetWidget() != SNullWidget::NullWidget)
1136     Операция — ChildSlot [ SNullWidget::NullWidget ]
1142   Завершает вызов без значения
1145 Вызывает CreateSearchTextWidget()
1148 Объявляет — const ISlateStyle* const StyleSet = MultiBox->GetStyleSet();
1149 Объявляет — const FName& StyleName = MultiBox->GetStyleName();
1151 Объявляет — const FSlateBrush* BackgroundBrush = nullptr;
1152 Объявляет — FMargin BackgroundPadding;
1153 Если (StyleSet->HasWidgetStyle<FToolBarStyle>(StyleName))
1155   Объявляет — const FToolBarStyle& Style = StyleSet->GetWidgetStyle<FToolBarStyle>(StyleName);
1157   Записывает в BackgroundBrush значение &Style.BackgroundBrush
1158   Записывает в BackgroundPadding значение Style.BackgroundPadding
1160 Иначе
1162   Записывает в BackgroundBrush значение StyleSet->GetOptionalBrush(StyleName, ".Background", FStyleDefaults::GetNoBrush())
1167 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
1168 Объявляет — TSharedPtr<SWidget> MainWidget;
1169 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
1170 Объявляет — TSharedPtr<SPanel> Panel;
1173 Объявляет — TSharedPtr<SHorizontalBox> ButtonRow;
1175 Объявляет — TSharedPtr< STileView< TSharedPtr<SWidget> > > TileView;
1177 Выбор ветви — switch (MultiBox->GetType())
1179   Ветка EMultiBoxType::MenuBar
1180     Записывает в MainWidget значение HorizontalBox = SNew(SHorizontalBox)
1181     Выходит из ближайшего цикла или switch — break;
1182   Ветка EMultiBoxType::ToolBar
1183   Ветка EMultiBoxType::SlimHorizontalToolBar
1185     Записывает в MainWidget значение HorizontalBox = ClippedHorizontalBox = SNew(SClippingHorizontalBox) .AllowWrapButton(MultiBox->bAllowWrapButton) .OnWrapButtonClicked(FOnGetContent::CreateSP(this, &SMultiBoxWidget::OnWrapButtonClicked)) .OnGetWidgetResizeParams(FOnGetWidgetResizeParams::CreateSPLambda(this, [this](const TSharedRef<SWidget>& InWidget) -> FMenuEntryResizeParams { for (const TPair<TSharedPtr<SWidget>, TSharedPtr<const FMultiBlock>>& Pair : FinalMultiBoxWidgets) { if (InWidget == Pair.Key) { return Pair.Value->GetResizeParams().Get(); } } return FMenuEntryResizeParams(); } )) .IsFocusable(MultiBox->bIsFocusable) .StyleSet(StyleSet) .StyleName(StyleName)
1207     Выходит из ближайшего цикла или switch — break;
1208   Ветка EMultiBoxType::SlimWrappingToolBar
1210     Объявляет — const FToolBarStyle& Style = StyleSet->GetWidgetStyle<FToolBarStyle>(MultiBox->GetStyleName());
1211     Объявляет — const float LineHeight = Style.IconSize.Y + Style.ButtonStyle.NormalPadding.Top + Style.ButtonStyle.NormalPadding.Bottom;
1212     Записывает в MainWidget значение Panel = SNew(SPrioritizedWrapBox) .MinLineHeight(LineHeight) .LinePadding(Style.BackgroundPadding.Bottom + Style.BackgroundPadding.Top) .GroupedWrapping(true)
1216     Выходит из ближайшего цикла или switch — break;
1218   Ветка EMultiBoxType::VerticalToolBar
1220     Записывает в MainWidget значение VerticalBox = ClippedVerticalBox = SNew(SClippingVerticalBox) .OnWrapButtonClicked(FOnGetContent::CreateSP(this, &SMultiBoxWidget::OnWrapButtonClicked)) .IsFocusable(MultiBox->bIsFocusable) .SelectedIndex(TAttribute<int32>::Create(TAttribute<int32>::FGetter::CreateSPLambda(this, [this]() { return MultiBox->GetLastSelectedCommandIndex(); }))) .StyleSet(StyleSet) .StyleName(StyleName)
1230     Выходит из ближайшего цикла или switch — break;
1231   Ветка EMultiBoxType::UniformToolBar
1233     Записывает в MainWidget значение VerticalBox = SNew (SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(0.f, 2.f)) .AutoHeight() [ SAssignNew(UniformToolbarPanel, SUniformWrapPanel) .HAlign(HAlign_Left) .MinDesiredSlotWidth(50.f) .MinDesiredSlotHeight(43.f) .MaxDesiredSlotWidth(50.f) .MaxDesiredSlotHeight(43.f) .SlotPadding(FMargin(2.f, 1.f)) ]
1248     Выходит из ближайшего цикла или switch — break;
1250   Ветка EMultiBoxType::SlimHorizontalUniformToolBar
1252     Объявляет — const FToolBarStyle& Style = StyleSet->GetWidgetStyle<FToolBarStyle>(MultiBox->GetStyleName());
1254     Записывает в MainWidget значение VerticalBox = SNew (SVerticalBox) +SVerticalBox::Slot() .Padding(0.f) .AutoHeight() [ SAssignNew(UniformToolbarPanel, SUniformWrapPanel) .HAlign(HAlign_Fill) .MinDesiredSlotWidth(Style.UniformBlockWidth) .MinDesiredSlotHeight(Style.UniformBlockHeight) .MaxDesiredSlotWidth(Style.UniformBlockWidth) .MaxDesiredSlotHeight(Style.UniformBlockHeight) .NumColumnsOverride(Style.NumColumns) .SlotPadding(0.f) ]
1270     Выходит из ближайшего цикла или switch — break;
1271   Ветка EMultiBoxType::ButtonRow
1273     Записывает в MainWidget значение TileView = SNew(STileView< TSharedPtr<SWidget> >) .OnGenerateTile(this, &SMultiBoxWidget::GenerateTiles) .ListItemsSource(&TileViewWidgets) .ItemWidth(this, &SMultiBoxWidget::GetItemWidth) .ItemHeight(this, &SMultiBoxWidget::GetItemHeight) .SelectionMode(ESelectionMode::None)
1280     Выходит из ближайшего цикла или switch — break;
1281   Ветка EMultiBoxType::Menu
1283     Если (MaxHeight.IsSet())
1285       Записывает в MainWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(MaxHeight) [ // wrap menu content in a scrollbox to support vertical scrolling if needed SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(VerticalBox, SVerticalBox) ] ]
1297     Иначе
1300       Записывает в MainWidget значение SNew(SScrollBox) + SScrollBox::Slot() [ SAssignNew(VerticalBox, SVerticalBox) ]
1307     Выходит из ближайшего цикла или switch — break;
1310 Объявляет — bool bInsideGroup = false;
1313 Объявляет — bool bSectionContainsIcons = false;
1314 Объявляет — int32 NextMenuSeparator = INDEX_NONE;
1316 Объявляет — int32 ConsecutiveSeparatorCount = 0;
1318 Цикл — for( int32 Index = 0; Index < Blocks.Num(); Index++ )
1321   Если (NextMenuSeparator < Index)
1323     Записывает в bSectionContainsIcons значение false
1324     Цикл — for (++NextMenuSeparator; NextMenuSeparator < Blocks.Num(); ++NextMenuSeparator)
1326       Объявляет — const FMultiBlock& TestBlock = *Blocks[NextMenuSeparator];
1327       Если (!bSectionContainsIcons && TestBlock.HasIcon())
1329         Записывает в bSectionContainsIcons значение true
1332       Если (TestBlock.IsSeparator())
1334         Выходит из ближайшего цикла или switch — break;
1339   Объявляет — const FMultiBlock& Block = *Blocks[Index];
1340   Объявляет — EMultiBlockLocation::Type Location = EMultiBlockLocation::None;
1342   Если (Block.IsSeparator())
1344     Операция — ++ConsecutiveSeparatorCount
1346     Если (ConsecutiveSeparatorCount > 1)
1348       Переходит к следующей итерации — continue;
1351   Иначе
1353     Записывает в ConsecutiveSeparatorCount значение 0
1356   Объявляет — TSharedPtr<const FMultiBlock> NextBlock = nullptr;
1358   Если (Blocks.IsValidIndex(Index + 1))
1360     Записывает в NextBlock значение Blocks[Index + 1]
1366   Если (Block.IsGroupStartBlock())
1368     Записывает в bInsideGroup значение true
1370   Иначе
1370     Если (Block.IsGroupEndBlock())
1372       Записывает в bInsideGroup значение false
1376   Объявляет — bool bIsNextToStartBlock = false;
1377   Объявляет — bool bIsNextToEndBlock = false;
1378   Если (NextBlock)
1380     Если ( NextBlock->IsGroupEndBlock() )
1382       Записывает в bIsNextToEndBlock значение true
1385   Если (Index > 0)
1387     Объявляет — const FMultiBlock& PrevBlock = *Blocks[Index - 1];
1388     Если ( PrevBlock.IsGroupStartBlock() )
1390       Записывает в bIsNextToStartBlock значение true
1395   Если (bInsideGroup)
1398     Записывает в Location значение EMultiBlockLocation::Middle
1401     Если (bIsNextToStartBlock && !bIsNextToEndBlock)
1403       Записывает в Location значение EMultiBlockLocation::Start
1406     Иначе
1406       Если (!bIsNextToStartBlock && bIsNextToEndBlock)
1408         Записывает в Location значение EMultiBlockLocation::End
1411       Иначе
1411         Если (bIsNextToStartBlock && bIsNextToEndBlock)
1413           Записывает в Location значение EMultiBlockLocation::None
1418   Объявляет — TSharedPtr<const FToolBarComboButtonBlock> OptionsBlock;
1419   Если (NextBlock && NextBlock->GetType() == EMultiBlockType::ToolBarComboButton)
1421     Объявляет — TSharedPtr<const FToolBarComboButtonBlock> NextToolBarComboButtonBlock = StaticCastSharedPtr<const FToolBarComboButtonBlock>(NextBlock);
1422     Если (NextToolBarComboButtonBlock->IsSimpleComboBox())
1425       Записывает в OptionsBlock значение NextToolBarComboButtonBlock
1427       Операция — ++Index
1431   Если ( DragPreview.IsValid() && DragPreview.InsertIndex == Index )
1435     Вызывает AddBlockWidget(*DragPreview.PreviewBlock, HorizontalBox, VerticalBox, Panel, EMultiBlockLocation::None, bSectionContainsIcons, OptionsBlock)
1439   Если ( !IsBlockBeingDragged( Blocks[Index] ) )
1441     Вызывает AddBlockWidget(Block, HorizontalBox, VerticalBox, Panel, Location, bSectionContainsIcons, OptionsBlock)
1444   Объявляет — const bool bIsSearchWidgetBlock = Index == 0 && MultiBox->bHasSearchWidget;
1445   Если (bIsSearchWidgetBlock && NextBlock.IsValid())
1447     Объявляет — const bool bNextBlockIsSeparatorLike = NextBlock->IsSeparator() || NextBlock->IsGroupStartBlock() || NextBlock->IsPartOfHeading();
1450     Если (!bNextBlockIsSeparatorLike)
1452       Объявляет — constexpr bool bIsPartOfHeading = true;
1453       Объявляет — TSharedPtr<FMenuSpacerBlock> SpacerBlock = MakeShared<FMenuSpacerBlock>(Block.GetExtensionHook(), bIsPartOfHeading);
1456       Вызывает SpacerBlock->SetVisibilityOverride(TAttribute<EVisibility>(this, &SMultiBoxWidget::GetSearchBoxVisibility))
1458       Вызывает AddBlockWidget(*SpacerBlock, HorizontalBox, VerticalBox, Panel, EMultiBlockLocation::None, bSectionContainsIcons, OptionsBlock)
1464 Перебор — for (const TPair<TSharedPtr<const FMultiBlock>, TSharedPtr<FFlattenSearchableBlockInfo>>& Pair : FlattenSearchableBlocks)
1467   Если (!IsBlockBeingDragged(Pair.Key))
1469     Объявляет — TSharedPtr<const FToolBarComboButtonBlock> OptionsBlock;
1470     Вызывает AddBlockWidget(*Pair.Key, HorizontalBox, VerticalBox, Panel, EMultiBlockLocation::None, /*bSectionContainsIcons*/false, OptionsBlock)
1475 Если (ClippedHorizontalBox.IsValid())
1477   Вызывает ClippedHorizontalBox->AddWrapButton()
1480 Если (ClippedVerticalBox.IsValid())
1482   Вызывает ClippedVerticalBox->AddWrapButton()
1485 Объявляет — FMargin BorderPadding(0);
1486 Объявляет — const FSlateBrush* BorderBrush = FStyleDefaults::GetNoBrush();
1487 Объявляет — FSlateColor BorderForegroundColor = FSlateColor::UseForeground();
1490 Объявляет — TSharedPtr<SWidget> RootBorder;
1492 Выбор ветви — switch (MultiBox->GetType())
1494   Ветка EMultiBoxType::Menu
1496     Записывает в BorderPadding значение FMargin(0, 8, 0, 8)
1498     Выходит из ближайшего цикла или switch — break;
1499   Ветка default
1501     Записывает в BorderBrush значение BackgroundBrush
1502     Записывает в BorderPadding значение BackgroundPadding
1503     Записывает в BorderForegroundColor значение FCoreStyle::Get().GetSlateColor("DefaultForeground")
1505     Выходит из ближайшего цикла или switch — break;
1508 Записывает в RootBorder значение SNew(SBorder) .Padding(BorderPadding) .BorderImage(BorderBrush) .ForegroundColor(BorderForegroundColor) // Assign the box panel as the child [ MainWidget.ToSharedRef() ]
1519 Вызывает RootBorder->EnableToolTipForceField( true )
1521 Операция — ChildSlot [ RootBorder.ToSharedRef() ]
1527 Записывает в MainHorizontalBox значение HorizontalBox
1528 Записывает в MainVerticalBox значение VerticalBox
1529 Записывает в MainPanelBox значение Panel
```

<a id="sym-1555867"></a>

## SMultiBoxWidget::BuildMultiBoxWidget::__anon30d9070f0202

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1191 · function

```
FMenuEntryResizeParams SMultiBoxWidget::BuildMultiBoxWidget::__anon30d9070f0202(const TSharedRef<SWidget>& InWidget)
```

Лямбда AST · строки 1191–1201

```
1190 Захват лямбды — [this]
1192 Перебор — for (const TPair<TSharedPtr<SWidget>, TSharedPtr<const FMultiBlock>>& Pair : FinalMultiBoxWidgets)
1194   Если (InWidget == Pair.Key)
1196     Возвращает Pair.Value->GetResizeParams().Get()
1200 Возвращает FMenuEntryResizeParams()
```

<a id="sym-1555868"></a>

## SMultiBoxWidget::BuildMultiBoxWidget::__anon30d9070f0302

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1224 · function

```
SMultiBoxWidget::BuildMultiBoxWidget::__anon30d9070f0302()
```

Лямбда AST · строки 1224–1226

```
1223 Захват лямбды — [this]
1225 Возвращает MultiBox->GetLastSelectedCommandIndex()
```

<a id="sym-1555869"></a>

## SMultiBoxWidget::UpdateMultiBoxWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1532 · function

```
void SMultiBoxWidget::UpdateMultiBoxWidget(TSharedRef<FMultiBox> InMultiBox)
```

AST · строки 1532–1536

```
1534 Вызывает SetMultiBox(InMultiBox)
1535 Вызывает BuildMultiBoxWidget()
```

<a id="sym-1555870"></a>

## SMultiBoxWidget::OnWrapButtonClicked

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1538 · function

```
TSharedRef<SWidget> SMultiBoxWidget::OnWrapButtonClicked()
```

AST · строки 1538–1588

```
1540 Объявляет — FMenuBuilder MenuBuilder(true, MultiBox->GetLastCommandList(), TSharedPtr<FExtender>(), false, GetStyleSet());
1542 Если (ClippedVerticalBox)
1544   Вызывает MenuBuilder.SetCheckBoxStyle("ClippingVerticalBox.Check")
1547 Объявляет — const TArray<TWeakPtr<SWidget>> ClippedWidgets = ClippedHorizontalBox ? ClippedHorizontalBox->GetClippedWidgets() : ClippedVerticalBox->GetClippedWidgets();
1550 Перебор — for (const TWeakPtr<SWidget>& WeakClippedWidget : ClippedWidgets)
1552   Объявляет — const TSharedPtr<SWidget> ClippedWidget = WeakClippedWidget.Pin();
1553   Если (!ClippedWidget)
1555     Переходит к следующей итерации — continue;
1559   Перебор — for (const TPair<TSharedPtr<SWidget>, TSharedPtr<const FMultiBlock>>& Pair : FinalMultiBoxWidgets)
1561     Если (ClippedWidget == Pair.Key)
1563       Вызывает Pair.Value->CreateMenuEntry(MenuBuilder)
1567       Объявляет — const TArray<TSharedRef<const FMultiBlock>>& Blocks = GetMultiBox()->GetBlocks();
1568       Объявляет — int32 NextBlockIndex = Blocks.Find(Pair.Value.ToSharedRef()) + 1;
1569       Если (NextBlockIndex < Blocks.Num())
1571         Объявляет — const TSharedRef<const FMultiBlock>& NextBlock = Blocks[NextBlockIndex];
1572         Если (NextBlock->GetType() == EMultiBlockType::ToolBarComboButton)
1574           Объявляет — TSharedRef<const FToolBarComboButtonBlock> NextToolBarComboButtonBlock = StaticCastSharedRef<const FToolBarComboButtonBlock>(NextBlock);
1575           Если (NextToolBarComboButtonBlock->IsSimpleComboBox())
1577             Вызывает NextBlock->CreateMenuEntry(MenuBuilder)
1582       Выходит из ближайшего цикла или switch — break;
1587 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1555871"></a>

## SMultiBoxWidget::UpdateDropAreaPreviewBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1590 · function

```
void SMultiBoxWidget::UpdateDropAreaPreviewBlock(TSharedRef<const FMultiBlock> MultiBlock,TSharedPtr<FUICommandDragDropOp> DragDropContent,const FGeometry & DragAreaGeometry,const FVector2D & DragPos)
```

AST · строки 1590–1718

```
1592 Объявляет — const FName BlockName = DragDropContent->ItemName;
1593 Объявляет — const EMultiBlockType BlockType = DragDropContent->BlockType;
1594 Объявляет — FName OriginMultiBox = DragDropContent->OriginMultiBox;
1596 Объявляет — FVector2D LocalDragPos = DragAreaGeometry.AbsoluteToLocal( DragPos );
1598 Объявляет — FVector2D DrawSize = DragAreaGeometry.GetDrawSize();
1600 Объявляет — bool bIsDraggingSection = DragDropContent->bIsDraggingSection;
1602 Объявляет — bool bAddedNewBlock = false;
1603 Объявляет — bool bValidCommand = true;
1604 Если (!DragPreview.IsSameBlockAs(BlockName, BlockType))
1606   Объявляет — TSharedPtr<const FMultiBlock> ExistingBlock = MultiBox->FindBlockFromNameAndType(BlockName, BlockType);
1608   Если ( !ExistingBlock.IsValid() || ( ExistingBlock.IsValid() && OriginMultiBox == MultiBox->GetCustomizationName() ) )
1610     Объявляет — TSharedPtr<const FMultiBlock> NewBlock = ExistingBlock;
1612     Если ( NewBlock.IsValid() )
1614       Вызывает DragPreview.Reset()
1615       Записывает в DragPreview.BlockName значение BlockName
1616       Записывает в DragPreview.BlockType значение BlockType
1617       Записывает в DragPreview.PreviewBlock значение MakeShareable( new FDropPreviewBlock( NewBlock.ToSharedRef(), NewBlock->MakeWidget( SharedThis(this), EMultiBlockLocation::None, NewBlock->HasIcon(),nullptr ) ) )
1624       Записывает в bAddedNewBlock значение true
1627   Иначе
1630     Записывает в bValidCommand значение false
1634 Если ( bValidCommand )
1637   Объявляет — bool bInsertBefore = false;
1638   Если ( MultiBox->GetType() == EMultiBoxType::ToolBar )
1640     Записывает в DragPreview.InsertOrientation значение EOrientation::Orient_Horizontal
1641     Если ( LocalDragPos.X < DrawSize.X / 2 )
1644       Записывает в bInsertBefore значение true
1646     Иначе
1649       Записывает в bInsertBefore значение false
1652   Иначе
1654     Записывает в DragPreview.InsertOrientation значение EOrientation::Orient_Vertical
1655     Если ( LocalDragPos.Y < DrawSize.Y / 2 )
1658       Записывает в bInsertBefore значение true
1660     Иначе
1663       Записывает в bInsertBefore значение false
1667   Объявляет — int32 CurrentIndex = DragPreview.InsertIndex;
1668   Записывает в DragPreview.InsertIndex значение INDEX_NONE
1670   Если ( DragPreview.PreviewBlock.IsValid() )
1672     Объявляет — const TArray< TSharedRef< const FMultiBlock > >& Blocks = MultiBox->GetBlocks();
1673     Объявляет — int32 HoverIndex = Blocks.IndexOfByKey(MultiBlock);
1674     Объявляет — int32 HoverSectionEndIndex = INDEX_NONE;
1675     Объявляет — int32 HoverSectionBeginIndex = MultiBox->GetSectionEditBounds(HoverIndex, HoverSectionEndIndex);
1677     Если (bIsDraggingSection)
1680       Если ((HoverIndex == Blocks.Num() - 1) && Blocks.Num() > 0)
1682         Записывает в DragPreview.InsertIndex значение Blocks.Num()
1684       Иначе
1684         Если (Blocks.IsValidIndex(HoverSectionBeginIndex))
1686           Записывает в DragPreview.InsertIndex значение HoverSectionBeginIndex
1689     Иначе
1689       Если (HoverIndex != INDEX_NONE)
1691         Если (MultiBlock->IsPartOfHeading())
1693           Если (MultiBlock->IsSeparator())
1696             Записывает в DragPreview.InsertIndex значение HoverIndex
1698           Иначе
1701             Записывает в DragPreview.InsertIndex значение HoverIndex + 1
1704         Иначе
1706           Если (bInsertBefore)
1708             Записывает в DragPreview.InsertIndex значение HoverIndex
1710           Иначе
1712             Записывает в DragPreview.InsertIndex значение HoverIndex + 1
```

<a id="sym-1555872"></a>

## SMultiBoxWidget::GetCustomizationVisibility

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1720 · function

```
EVisibility SMultiBoxWidget::GetCustomizationVisibility(TWeakPtr<const FMultiBlock> BlockWeakPtr,TWeakPtr<SWidget> BlockWidgetWeakPtr) const
```

AST · строки 1720–1731

```
1722 Если ( MultiBox->IsInEditMode() && BlockWidgetWeakPtr.IsValid() && BlockWeakPtr.IsValid() && (!DragPreview.PreviewBlock.IsValid() || BlockWeakPtr.Pin() != DragPreview.PreviewBlock->GetActualBlock() ) )
1725   Возвращает BlockWeakPtr.Pin()->GetAction().IsValid() && BlockWidgetWeakPtr.Pin()->GetVisibility() == EVisibility::Visible ? EVisibility::Visible : EVisibility::Collapsed
1727 Иначе
1729   Возвращает EVisibility::Collapsed
```

<a id="sym-1555873"></a>

## SMultiBoxWidget::OnCustomCommandDragEnter

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1733 · function

```
void SMultiBoxWidget::OnCustomCommandDragEnter(TSharedRef<const FMultiBlock> MultiBlock,const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1733–1741

```
1735 Если ( MultiBlock != DragPreview.PreviewBlock && MultiBox->IsInEditMode() )
1737   Объявляет — TSharedPtr<FUICommandDragDropOp> DragDropContent = StaticCastSharedPtr<FUICommandDragDropOp>( DragDropEvent.GetOperation() );
1739   Вызывает UpdateDropAreaPreviewBlock( MultiBlock, DragDropContent, MyGeometry, DragDropEvent.GetScreenSpacePosition() )
```

<a id="sym-1555874"></a>

## SMultiBoxWidget::OnCustomCommandDragged

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1743 · function

```
void SMultiBoxWidget::OnCustomCommandDragged(TSharedRef<const FMultiBlock> MultiBlock,const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1743–1751

```
1745 Если ( MultiBlock != DragPreview.PreviewBlock && MultiBox->IsInEditMode() )
1747   Объявляет — TSharedPtr<FUICommandDragDropOp> DragDropContent = StaticCastSharedPtr<FUICommandDragDropOp>( DragDropEvent.GetOperation() );
1749   Вызывает UpdateDropAreaPreviewBlock( MultiBlock, DragDropContent, MyGeometry, DragDropEvent.GetScreenSpacePosition() )
```

<a id="sym-1555875"></a>

## SMultiBoxWidget::OnCustomCommandDropped

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1753 · function

```
void SMultiBoxWidget::OnCustomCommandDropped()
```

AST · строки 1753–1778

```
1755 Если ( DragPreview.IsValid() )
1759   Объявляет — TSharedPtr<const FMultiBlock> Block = MultiBox->FindBlockFromNameAndType(DragPreview.BlockName, DragPreview.BlockType);
1760   Если (Block.IsValid())
1762     Если (Block->IsSeparator() && Block->IsPartOfHeading())
1764       Объявляет — TSharedPtr<const FMultiBlock> HeadingBlock = MultiBox->FindBlockFromNameAndType(DragPreview.BlockName, EMultiBlockType::Heading);
1765       Если (HeadingBlock.IsValid())
1767         Записывает в Block значение HeadingBlock
1771     Вызывает MultiBox->InsertCustomMultiBlock( Block.ToSharedRef(), DragPreview.InsertIndex )
1774   Вызывает DragPreview.Reset()
1776   Вызывает BuildMultiBoxWidget()
```

<a id="sym-1555876"></a>

## SMultiBoxWidget::OnDropExternal

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1780 · function

```
void SMultiBoxWidget::OnDropExternal()
```

AST · строки 1780–1789

```
1783 Если ( DragPreview.IsValid() )
1785   Вызывает DragPreview.Reset()
1787   Вызывает BuildMultiBoxWidget()
```

<a id="sym-1555877"></a>

## SMultiBoxWidget::OnDragOver

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1791 · function

```
FReply SMultiBoxWidget::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1791–1799

```
1793 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() && MultiBox->IsInEditMode() )
1795   Возвращает FReply::Handled()
1798 Возвращает FReply::Unhandled()
```

<a id="sym-1555878"></a>

## SMultiBoxWidget::OnDrop

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1801 · function

```
FReply SMultiBoxWidget::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1801–1810

```
1803 Если ( DragDropEvent.GetOperationAs<FUICommandDragDropOp>().IsValid() )
1805   Вызывает OnCustomCommandDropped()
1806   Возвращает FReply::Handled()
1809 Возвращает FReply::Unhandled()
```

<a id="sym-1555879"></a>

## SMultiBoxWidget::SupportsKeyboardFocus

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1812 · function

```
bool SMultiBoxWidget::SupportsKeyboardFocus() const
```

AST · строки 1812–1815

```
1814 Возвращает MultiBox->bIsFocusable
```

<a id="sym-1555880"></a>

## SMultiBoxWidget::FocusNextWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1817 · function

```
FReply SMultiBoxWidget::FocusNextWidget(EUINavigation NavigationType)
```

AST · строки 1817–1836

```
1819 Объявляет — TSharedPtr<SWidget> FocusWidget = FSlateApplication::Get().GetKeyboardFocusedWidget();
1820 Если (FocusWidget.IsValid())
1822   Объявляет — FWidgetPath FocusPath;
1823   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( FocusWidget.ToSharedRef(), FocusPath )
1824   Если (FocusPath.IsValid())
1826     Объявляет — FWeakWidgetPath WeakFocusPath = FocusPath;
1827     Объявляет — FWidgetPath NextFocusPath = WeakFocusPath.ToNextFocusedPath(NavigationType);
1828     Если ( NextFocusPath.Widgets.Num() > 0 )
1830       Возвращает FReply::Handled().SetUserFocus(NextFocusPath.Widgets.Last().Widget, EFocusCause::Navigation)
1835 Возвращает FReply::Unhandled()
```

<a id="sym-1555881"></a>

## SMultiBoxWidget::OnFocusReceived

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1838 · function

```
FReply SMultiBoxWidget::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1838–1860

```
1843 Если (InFocusEvent.GetCause() != EFocusCause::Mouse)
1845   Вызывает ResetSearch()
1848 Если (SearchTextWidget.IsValid())
1850   Вызывает SearchTextWidget->EnableTextInputMethodContext()
1853 Если (InFocusEvent.GetCause() == EFocusCause::Navigation)
1856   Возвращает FocusNextWidget( EUINavigation::Next )
1859 Возвращает FReply::Unhandled()
```

<a id="sym-1555882"></a>

## SMultiBoxWidget::OnFocusChanging

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1862 · function

```
void SMultiBoxWidget::OnFocusChanging(const FWeakWidgetPath & PreviousFocusPath,const FWidgetPath & NewWidgetPath,const FFocusEvent & InFocusEvent)
```

AST · строки 1862–1885

```
1864 Если (!NewWidgetPath.IsValid())
1866   Завершает вызов без значения
1869 Если (!ShouldShowMenuSearchField())
1871   Завершает вызов без значения
1874 Если (SearchTextWidget)
1880   Объявляет — const TSharedRef<SWindow> DeepestWindow = NewWidgetPath.GetDeepestWindow();
1881   Объявляет — const FWidgetPath WidgetPathToThis = NewWidgetPath.GetPathDownTo(AsShared());
1882   Объявляет — const bool bIsChildOfDeepestWindow = WidgetPathToThis.IsValid() && WidgetPathToThis.ContainsWidget(&DeepestWindow.Get());
1883   Вызывает SearchTextWidget->SetEnabled(bIsChildOfDeepestWindow)
```

<a id="sym-1555883"></a>

## SMultiBoxWidget::OnKeyDown

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1887 · function

```
FReply SMultiBoxWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & KeyEvent)
```

AST · строки 1887–1902

```
1889 Вызывает SCompoundWidget::OnKeyDown( MyGeometry, KeyEvent )
1892 Если ( KeyEvent.GetKey() == EKeys::Up )
1894   Возвращает FocusNextWidget( EUINavigation::Previous )
1896 Иначе
1896   Если ( KeyEvent.GetKey() == EKeys::Down )
1898     Возвращает FocusNextWidget( EUINavigation::Next )
1901 Возвращает FReply::Unhandled()
```

<a id="sym-1555884"></a>

## SMultiBoxWidget::OnKeyChar

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1904 · function

```
FReply SMultiBoxWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 1904–1917

```
1906 Объявляет — FReply Reply = FReply::Unhandled();
1908 Если (bSearchable && SearchText.IsEmpty())
1911   Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
1912   Вызывает BeginSearch(Character)
1913   Записывает в Reply значение FReply::Handled()
1916 Возвращает Reply
```

<a id="sym-1555885"></a>

## SMultiBoxWidget::BeginSearch

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1919 · function

```
void SMultiBoxWidget::BeginSearch(const TCHAR InChar)
```

AST · строки 1919–1944

```
1922 Объявляет — bool bIsCharAllowed = true;
1924 Если (InChar <= 0x1F)
1926   Записывает в bIsCharAllowed значение false
1930 Если (bIsCharAllowed)
1932   Объявляет — FString NewSearchText;
1933   Обновляет NewSearchText операцией += с InChar
1935   Если (SearchTextWidget.IsValid() && SearchBlockWidget.IsValid())
1938     Вызывает SearchBlockWidget->SetVisibility(EVisibility::Visible)
1939     Вызывает FSlateApplication::Get().SetUserFocus(0, SearchTextWidget)
1941     Вызывает SearchTextWidget->SetText(FText::FromString(NewSearchText))
```

<a id="sym-1555886"></a>

## SMultiBoxWidget::ResetSearch

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1946 · function

```
void SMultiBoxWidget::ResetSearch()
```

AST · строки 1946–1953

```
1949 Если (SearchTextWidget.IsValid())
1951   Вызывает SearchTextWidget->SetText(FText::GetEmpty())
```

<a id="sym-1555887"></a>

## SMultiBoxWidget::FlattenSubMenusRecursive

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 1955 · function

```
void SMultiBoxWidget::FlattenSubMenusRecursive(uint32 MaxRecursionLevels)
```

AST · строки 1955–2047

```
1959 Если (bDidFlattenSearchableBlocks || !GetSearchable() || MaxRecursionLevels == 0)
1961   Завершает вызов без значения
1964 Записывает в bDidFlattenSearchableBlocks значение true
1967 Цикл — for (auto It = MultiBoxWidgets.CreateConstIterator(); It; ++It)
1969   Объявляет — const TSharedPtr<SWidget>& BlockWidget = It.Key();
1970   Объявляет — const TArray<FText> SearchableTextHierarchy = It.Value();
1973   Если (BlockWidget->GetTypeAsString() != TEXT("SMenuEntryBlock"))
1975     Переходит к следующей итерации — continue;
1979   Объявляет — const FText& ThisBlockDisplayText = UE::MultiBoxUtils::GetBlockWidgetDisplayText(SearchableTextHierarchy);
1980   Если (!ThisBlockDisplayText.IsEmpty())
1983     Объявляет — TSharedPtr<SMenuEntryBlock> MenuEntryBlockWidget = StaticCastSharedPtr<SMenuEntryBlock>(BlockWidget);
1984     Объявляет — TSharedPtr<const FMultiBlock> Block = MenuEntryBlockWidget->GetBlock();
1985     Если (!Block->GetSearchable() || Block->GetType() != EMultiBlockType::MenuEntry || !static_cast<const FMenuEntryBlock&>(*Block.Get()).IsSubMenu() || !static_cast<const FMenuEntryBlock&>(*Block.Get()).IsRecursivelySearchable())
1987       Переходит к следующей итерации — continue;
1991     Объявляет — TSharedRef<SWidget> SubMenuWidget = StaticCastSharedPtr<SMenuEntryBlock>(BlockWidget)->MakeNewMenuWidget();
1994     Если (SubMenuWidget->GetTypeAsString() == TEXT("SMultiBoxWidget"))
1997       Объявляет — TSharedRef<SMultiBoxWidget> SubMenuMultiboxWidget = StaticCastSharedRef<SMultiBoxWidget>(SubMenuWidget);
2001       Вызывает SubMenuMultiboxWidget->FlattenSubMenusRecursive(MaxRecursionLevels - 1)
2003       Перебор — for (const TPair<TSharedPtr<SWidget>, TArray<FText>>& Pair : SubMenuMultiboxWidget->MultiBoxWidgets)
2005         Объявляет — const TSharedPtr<SWidget>& ChildBlockWidget = Pair.Key;
2006         Объявляет — const TArray<FText>& ChildBlockSearchTextHierarchy = Pair.Value;
2007         Объявляет — const FText& ChildBlockDisplayText = UE::MultiBoxUtils::GetBlockWidgetDisplayText(ChildBlockSearchTextHierarchy);
2010         Если (ChildBlockDisplayText.IsEmpty() || ChildBlockWidget == SubMenuMultiboxWidget->GetSearchTextWidget())
2012           Переходит к следующей итерации — continue;
2015         Объявляет — TSharedPtr<const FMultiBlock> ChildBlock = StaticCastSharedPtr<SMultiBlockBaseWidget>(ChildBlockWidget)->GetBlock();
2016         Если (ChildBlock->GetSearchable())
2025           Объявляет — TSharedPtr<FFlattenSearchableBlockInfo> FlattenSearchableBlockInfo = MakeShared<FFlattenSearchableBlockInfo>();
2026           Вызывает FlattenSearchableBlockInfo->SearchableTextHierarchyComponents.Add(ThisBlockDisplayText)
2027           Вызывает FlattenSearchableBlockInfo->SearchableTextHierarchyComponents.Append(ChildBlockSearchTextHierarchy)
2030           Вызывает FlattenSearchableBlocks.Emplace(ChildBlock, MoveTemp(FlattenSearchableBlockInfo))
2038 Перебор — for (const TPair<TSharedPtr<const FMultiBlock>, TSharedPtr<FFlattenSearchableBlockInfo>>& Pair : FlattenSearchableBlocks)
2041   Если (!IsBlockBeingDragged(Pair.Key))
2043     Объявляет — TSharedPtr<const FToolBarComboButtonBlock> OptionsBlock;
2044     Вызывает AddBlockWidget(*Pair.Key, MainHorizontalBox, MainVerticalBox, MainPanelBox, EMultiBlockLocation::None, /*bSectionContainsIcons*/false, OptionsBlock)
```

<a id="sym-1555888"></a>

## SMultiBoxWidget::ShouldShowMenuSearchField

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2049 · function

```
bool SMultiBoxWidget::ShouldShowMenuSearchField() const
```

AST · строки 2049–2074

```
2051 Объявляет — const int SearchFieldTreshold = FMultiBoxSettings::MenuSearchFieldVisibilityThreshold.Get();
2053 Объявляет — const TArray<TSharedRef<const FMultiBlock>> Blocks = MultiBox->GetBlocks();
2055 Объявляет — int NumUserCountableEntries = 0;
2056 Перебор — for (const TSharedRef<const FMultiBlock>& Block : Blocks)
2059   Объявляет — const EMultiBlockType BlockType = Block->GetType();
2060   Если (BlockType == EMultiBlockType::Heading || BlockType == EMultiBlockType::Separator)
2063     Переходит к следующей итерации — continue;
2066   Операция — ++NumUserCountableEntries
2071 Записывает в NumUserCountableEntries значение FMath::Max<int>(0, NumUserCountableEntries-1)
2073 Возвращает NumUserCountableEntries >= SearchFieldTreshold
```

<a id="sym-1555889"></a>

## SMultiBoxWidget::FilterMultiBoxEntries

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2076 · function

```
void SMultiBoxWidget::FilterMultiBoxEntries()
```

AST · строки 2076–2157

```
2078 Вызывает VisibleFlattenHierarchyTips.Empty()
2080 Если (SearchText.IsEmpty())
2082   Цикл — for (auto It = MultiBoxWidgets.CreateConstIterator(); It; ++It)
2084     Вызывает It.Key()->SetVisibility(EVisibility::Visible)
2088   Перебор — for (TPair<TSharedPtr<const FMultiBlock>, TSharedPtr<FFlattenSearchableBlockInfo>>& Pair: FlattenSearchableBlocks)
2090     Вызывает Pair.Value->Widget->SetVisibility(EVisibility::Collapsed)
2091     Записывает в Pair.Value->HierarchyTipVisibility значение EVisibility::Collapsed
2095   Вызывает FSlateApplication::Get().SetUserFocus(0, SharedThis(this))
2097   Завершает вызов без значения
2101 Вызывает FlattenSubMenusRecursive(/*MaxRecursionLevels*/ 5)
2103 Цикл — for(auto It = MultiBoxWidgets.CreateConstIterator(); It; ++It)
2105   Объявляет — FText DisplayText = UE::MultiBoxUtils::GetBlockWidgetDisplayText(It.Value());
2106   Объявляет — const TSharedPtr<SWidget>& Widget = It.Key();
2109   Если (Widget == SearchBlockWidget)
2111     Переходит к следующей итерации — continue;
2115   Если (DisplayText.IsEmpty())
2117     Вызывает Widget->SetVisibility(EVisibility::Collapsed)
2119   Иначе
2122     Объявляет — EVisibility WidgetVisibility = DisplayText.ToString().Contains(SearchText.ToString()) ? EVisibility::Visible : EVisibility::Collapsed;
2125     Если (TSharedPtr<FFlattenSearchableBlockInfo>* FlattenBlockInfo = FlattenSearchableWidgets.Find(Widget))
2127       Вызывает (*FlattenBlockInfo)->Widget->SetVisibility(WidgetVisibility)
2128       Записывает в (*FlattenBlockInfo)->HierarchyTipVisibility значение WidgetVisibility
2130       Если (WidgetVisibility == EVisibility::Visible)
2143         Объявляет — bool bHierarchyTipAlreadyVisible = false;
2144         Вызывает VisibleFlattenHierarchyTips.FindOrAdd(UE::MultiBoxUtils::GetSearchHierarchyInfoText((*FlattenBlockInfo)->SearchableTextHierarchyComponents).ToString(), &bHierarchyTipAlreadyVisible)
2145         Если (bHierarchyTipAlreadyVisible)
2147           Записывает в (*FlattenBlockInfo)->HierarchyTipVisibility значение EVisibility::Collapsed
2151     Иначе
2153       Вызывает Widget->SetVisibility(WidgetVisibility)
```

<a id="sym-1555890"></a>

## SMultiBoxWidget::GetSearchText

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2159 · function

```
FText SMultiBoxWidget::GetSearchText() const
```

AST · строки 2159–2162

```
2161 Возвращает SearchText
```

<a id="sym-1555891"></a>

## SMultiBoxWidget::GetSearchTextWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2164 · function

```
TSharedPtr<SWidget> SMultiBoxWidget::GetSearchTextWidget()
```

AST · строки 2164–2167

```
2166 Возвращает SearchTextWidget
```

<a id="sym-1555892"></a>

## SMultiBoxWidget::SetSearchBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2169 · function

```
void SMultiBoxWidget::SetSearchBlockWidget(TSharedPtr<SWidget> InWidget)
```

Выполняет присваивание SearchBlockWidget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2169–2172

```
2171 Записывает в SearchBlockWidget значение InWidget
```

<a id="sym-1555893"></a>

## SMultiBoxWidget::AddSearchElement

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2174 · function

```
void SMultiBoxWidget::AddSearchElement(TSharedPtr<SWidget> BlockWidget,FText BlockDisplayText)
```

Передаёт управление AddElement с аргументами BlockWidget, BlockDisplayText, true. Сам вызов записан как отдельная инструкция.

AST · строки 2174–2177

```
2176 Вызывает AddElement(BlockWidget, BlockDisplayText, true)
```

<a id="sym-1555894"></a>

## SMultiBoxWidget::AddElement

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2179 · function

```
void SMultiBoxWidget::AddElement(TSharedPtr<SWidget> BlockWidget,FText BlockDisplayText,bool bInSearchable)
```

AST · строки 2179–2188

```
2182 Если (!bInSearchable)
2184   Записывает в BlockDisplayText значение FText::GetEmpty()
2187 Вызывает MultiBoxWidgets.Add(BlockWidget, TArray<FText>{BlockDisplayText})
```

<a id="sym-1555895"></a>

## SMultiBoxWidget::OnVisualizeTooltip

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2191 · function

```
bool SMultiBoxWidget::OnVisualizeTooltip(const TSharedPtr<SWidget> & TooltipContent)
```

AST · строки 2191–2195

```
2194 Возвращает !GIsEditor && !FGenericPlatformProperties::IsProgram()
```

<a id="sym-1555896"></a>

## SMultiBoxWidget::SetSummonedMenuTime

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2197 · function

```
void SMultiBoxWidget::SetSummonedMenuTime(double InSummonedMenuTime)
```

Выполняет присваивание SummonedMenuTime из InSummonedMenuTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2197–2200

```
2199 Записывает в SummonedMenuTime значение InSummonedMenuTime
```

<a id="sym-1555897"></a>

## SMultiBoxWidget::GetSummonedMenuTime

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBox.cpp, строка 2202 · function

```
double SMultiBoxWidget::GetSummonedMenuTime() const
```

AST · строки 2202–2205

```
2204 Возвращает SummonedMenuTime
```

<a id="sym-1555898"></a>

## UE::Slate::Private::ApplyUnsetAttributeOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 26 · function

```
void UE::Slate::Private::ApplyUnsetAttributeOverride(TAttribute<AttributeType> & InTargetAttribute,const TAttribute<AttributeType> & InSourceAttribute)
```

AST · строки 26–36

```
28 Если (!InTargetAttribute.IsSet())
30   Если (InSourceAttribute.IsSet())
33     Записывает в InTargetAttribute значение InSourceAttribute
```

<a id="sym-1555899"></a>

## UE::Slate::Private::ApplyUnsetOptionalOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 40 · function

```
void UE::Slate::Private::ApplyUnsetOptionalOverride(TOptional<OptionalType> & InTargetOptional,const TOptional<OptionalType> & InSourceOptional)
```

AST · строки 40–47

```
42 Если (!InTargetOptional.IsSet() && InSourceOptional.IsSet())
45   Записывает в InTargetOptional значение InSourceOptional
```

<a id="sym-1555900"></a>

## UE::Slate::Private::ApplySectionOverridesToBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 50 · function

```
void UE::Slate::Private::ApplySectionOverridesToBlock(const TSharedRef<FMultiBlock> & InMultiBlock,const TAttribute<FMenuEntryResizeParams> & InSectionResizeParams)
```

AST · строки 50–97

```
55 Если (InSectionResizeParams.IsSet())
57   Объявляет — TAttribute<FMenuEntryResizeParams> BlockResizeParamsAttribute = InMultiBlock->GetResizeParams();
58   Если (!BlockResizeParamsAttribute.IsSet())
60     Записывает в BlockResizeParamsAttribute значение InSectionResizeParams
62   Иначе
62     Если (!BlockResizeParamsAttribute.IsBound())
64       Объявляет — const FMenuEntryResizeParams& SectionResizeParams = InSectionResizeParams.Get();
66       Объявляет — FMenuEntryResizeParams BlockResizeParams = BlockResizeParamsAttribute.Get();
67       Вызывает ApplyUnsetAttributeOverride(BlockResizeParams.Wrapping.Allow, SectionResizeParams.Wrapping.Allow)
68       Вызывает ApplyUnsetAttributeOverride(BlockResizeParams.Wrapping.Mode, SectionResizeParams.Wrapping.Mode)
69       Вызывает ApplyUnsetAttributeOverride(BlockResizeParams.Wrapping.Priority, SectionResizeParams.Wrapping.Priority)
70       Вызывает ApplyUnsetOptionalOverride(BlockResizeParams.Wrapping.VerticalOverflowBehavior, SectionResizeParams.Wrapping.VerticalOverflowBehavior)
71       Вызывает ApplyUnsetOptionalOverride(BlockResizeParams.Wrapping.ForceNewLine, SectionResizeParams.Wrapping.ForceNewLine)
73       Записывает в BlockResizeParamsAttribute значение BlockResizeParams
75     Иначе
78       Объявляет — TAttribute<FMenuEntryResizeParams> NewResizeParams( TAttribute<FMenuEntryResizeParams>::Create( TAttribute<FMenuEntryResizeParams>::FGetter::CreateLambda([BlockResizeParamsAttribute, SectionResizeParams = InSectionResizeParams.Get()] { FMenuEntryResizeParams ResizeParams = BlockResizeParamsAttribute.Get(); ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Allow, SectionResizeParams.Wrapping.Allow); ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Mode, SectionResizeParams.Wrapping.Mode); ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Priority, SectionResizeParams.Wrapping.Priority); ApplyUnsetOptionalOverride(ResizeParams.Wrapping.VerticalOverflowBehavior, SectionResizeParams.Wrapping.VerticalOverflowBehavior); ApplyUnsetOptionalOverride(ResizeParams.Wrapping.ForceNewLine, SectionResizeParams.Wrapping.ForceNewLine); return ResizeParams; })));
92       Записывает в BlockResizeParamsAttribute значение NewResizeParams
95   Вызывает InMultiBlock->SetResizeParams(BlockResizeParamsAttribute)
```

<a id="sym-1555901"></a>

## UE::Slate::Private::ApplySectionOverridesToBlock::__anon20772cd60102

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 81 · function

```
UE::Slate::Private::ApplySectionOverridesToBlock::__anon20772cd60102
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — [BlockResizeParamsAttribute, SectionResizeParams = InSectionResizeParams.Get()]
82 Объявляет — FMenuEntryResizeParams ResizeParams = BlockResizeParamsAttribute.Get();
83 Вызывает ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Allow, SectionResizeParams.Wrapping.Allow)
84 Вызывает ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Mode, SectionResizeParams.Wrapping.Mode)
85 Вызывает ApplyUnsetAttributeOverride(ResizeParams.Wrapping.Priority, SectionResizeParams.Wrapping.Priority)
86 Вызывает ApplyUnsetOptionalOverride(ResizeParams.Wrapping.VerticalOverflowBehavior, SectionResizeParams.Wrapping.VerticalOverflowBehavior)
87 Вызывает ApplyUnsetOptionalOverride(ResizeParams.Wrapping.ForceNewLine, SectionResizeParams.Wrapping.ForceNewLine)
89 Возвращает ResizeParams
```

<a id="sym-1555902"></a>

## FMultiBoxBuilder::FMultiBoxBuilder

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 100 · function

```
FMultiBoxBuilder::FMultiBoxBuilder(const EMultiBoxType InType,FMultiBoxCustomization InCustomization,const bool bInShouldCloseWindowAfterMenuSelection,const TSharedPtr<const FUICommandList> & InCommandList,TSharedPtr<FExtender> InExtender,FName InTutorialHighlightName,FName InMenuName)
```

AST · строки 100–110

```
101 Инициализирует — : MultiBox( FMultiBox::Create( InType, (InMenuName != NAME_None) ? FMultiBoxCustomization::AllowCustomization(InMenuName) : InCustomization, bInShouldCloseWindowAfterMenuSelection ) ) , CommandListStack() , TutorialHighlightName(InTutorialHighlightName) , MenuName(InMenuName) , CheckBoxStyle(NAME_None) , bExtendersEnabled(true)
108 Вызывает CommandListStack.Push( InCommandList )
109 Вызывает ExtenderStack.Push(InExtender)
```

<a id="sym-1555903"></a>

## FMultiBoxBuilder::SetCheckBoxStyle

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 112 · function

```
void FMultiBoxBuilder::SetCheckBoxStyle(FName InCheckBoxStyle)
```

Выполняет присваивание this->CheckBoxStyle из InCheckBoxStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в this->CheckBoxStyle значение InCheckBoxStyle
```

<a id="sym-1555904"></a>

## FMultiBoxBuilder::AddEditableText

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 118 · function

```
void FMultiBoxBuilder::AddEditableText(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,const FOnTextCommitted & InOnTextCommitted,const FOnTextChanged & InOnTextChanged,bool bInReadOnly)
```

AST · строки 118–121

```
120 Вызывает MultiBox->AddMultiBlock( MakeShareable( new FEditableTextBlock( InLabel, InToolTip, InIcon, InTextAttribute, bInReadOnly, InOnTextCommitted, InOnTextChanged ) ) )
```

<a id="sym-1555905"></a>

## FMultiBoxBuilder::AddVerifiedEditableText

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 123 · function

```
void FMultiBoxBuilder::AddVerifiedEditableText(const FText & InLabel,const FText & InToolTip,const FSlateIcon & InIcon,const TAttribute<FText> & InTextAttribute,const FOnVerifyTextChanged & InOnVerifyTextChanged,const FOnTextCommitted & InOnTextCommitted,const FOnTextChanged & InOnTextChanged,bool bInReadOnly)
```

AST · строки 123–126

```
125 Вызывает MultiBox->AddMultiBlock(MakeShareable(new FEditableTextBlock(InLabel, InToolTip, InIcon, InTextAttribute, bInReadOnly, InOnTextCommitted, InOnTextChanged, InOnVerifyTextChanged)))
```

<a id="sym-1555906"></a>

## FMultiBoxBuilder::PushCommandList

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 128 · function

```
void FMultiBoxBuilder::PushCommandList(const TSharedRef<const FUICommandList> CommandList)
```

Передаёт управление CommandListStack.Push с аргументами  CommandList . Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает CommandListStack.Push( CommandList )
```

<a id="sym-1555907"></a>

## FMultiBoxBuilder::SetLastSelectedCommandIndex

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 133 · function

```
void FMultiBoxBuilder::SetLastSelectedCommandIndex(int32 InLastSelectedCommandIndex)
```

Передаёт управление MultiBox->SetLastSelectedCommandIndex с аргументами  InLastSelectedCommandIndex . Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает MultiBox->SetLastSelectedCommandIndex( InLastSelectedCommandIndex )
```

<a id="sym-1555908"></a>

## FMultiBoxBuilder::PopCommandList

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 138 · function

```
void FMultiBoxBuilder::PopCommandList()
```

AST · строки 138–145

```
141 Если ( ensure( CommandListStack.Num() > 1 ) )
143   Вызывает CommandListStack.Pop()
```

<a id="sym-1555909"></a>

## FMultiBoxBuilder::GetTopCommandList

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 147 · function

```
TSharedPtr<const FUICommandList> FMultiBoxBuilder::GetTopCommandList()
```

AST · строки 147–150

```
149 Возвращает (CommandListStack.Num() > 0) ? CommandListStack.Top() : TSharedPtr<const FUICommandList>(NULL)
```

<a id="sym-1555910"></a>

## FMultiBoxBuilder::PushExtender

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 152 · function

```
void FMultiBoxBuilder::PushExtender(TSharedRef<FExtender> InExtender)
```

Передаёт управление ExtenderStack.Push с аргументами  InExtender . Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает ExtenderStack.Push( InExtender )
```

<a id="sym-1555911"></a>

## FMultiBoxBuilder::PopExtender

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 157 · function

```
void FMultiBoxBuilder::PopExtender()
```

AST · строки 157–164

```
160 Если ( ensure( ExtenderStack.Num() > 1 ) )
162   Вызывает ExtenderStack.Pop()
```

<a id="sym-1555912"></a>

## FMultiBoxBuilder::GetStyleSet

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 166 · function

```
const ISlateStyle * FMultiBoxBuilder::GetStyleSet() const
```

Возвращает результат MultiBox->GetStyleSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает MultiBox->GetStyleSet()
```

<a id="sym-1555913"></a>

## FMultiBoxBuilder::GetStyleName

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 171 · function

```
const FName & FMultiBoxBuilder::GetStyleName() const
```

Возвращает результат MultiBox->GetStyleName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 171–174

```
173 Возвращает MultiBox->GetStyleName()
```

<a id="sym-1555914"></a>

## FMultiBoxBuilder::SetStyle

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 176 · function

```
void FMultiBoxBuilder::SetStyle(const ISlateStyle * InStyleSet,const FName & InStyleName)
```

Передаёт управление MultiBox->SetStyle с аргументами  InStyleSet, InStyleName . Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает MultiBox->SetStyle( InStyleSet, InStyleName )
```

<a id="sym-1555915"></a>

## FMultiBoxBuilder::GetCustomization

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 181 · function

```
FMultiBoxCustomization FMultiBoxBuilder::GetCustomization() const
```

AST · строки 181–184

```
183 Возвращает FMultiBoxCustomization( MultiBox->GetCustomizationName() )
```

<a id="sym-1555916"></a>

## FMultiBoxBuilder::MakeWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 186 · function

```
TSharedRef<class SWidget> FMultiBoxBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride)
```

Возвращает результат MultiBox->MakeWidget с аргументами  false, InMakeMultiBoxBuilderOverride . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает MultiBox->MakeWidget( false, InMakeMultiBoxBuilderOverride )
```

<a id="sym-1555917"></a>

## FMultiBoxBuilder::GetMultiBox

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 191 · function

```
TSharedRef<class FMultiBox> FMultiBoxBuilder::GetMultiBox()
```

AST · строки 191–194

```
193 Возвращает MultiBox
```

<a id="sym-1555918"></a>

## GenerateTutorialIdentifierName

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 197 · function

```
FName GenerateTutorialIdentifierName(FName InContainerName,FName InElementName,const TSharedPtr<const FUICommandInfo> InCommand,int32 InIndex)
```

AST · строки 197–219

```
199 Объявляет — FString BaseName;
200 Если (InContainerName != NAME_None)
202   Записывает в BaseName значение InContainerName.ToString() + TEXT(".")
205 Если (InElementName != NAME_None)
207   Возвращает FName(*(BaseName + InElementName.ToString()))
209 Иначе
209   Если (InCommand.IsValid() && InCommand->GetCommandName() != NAME_None)
211     Возвращает FName(*(BaseName + InCommand->GetCommandName().ToString()))
213   Иначе
216     Объявляет — const FString IndexedName = FString::Printf(TEXT("MultiboxWidget%d"), InIndex);
217     Возвращает FName(*(BaseName + IndexedName))
```

<a id="sym-1555919"></a>

## FBaseMenuBuilder::FBaseMenuBuilder

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 221 · function

```
FBaseMenuBuilder::FBaseMenuBuilder(const EMultiBoxType InType,const bool bInShouldCloseWindowAfterMenuSelection,TSharedPtr<const FUICommandList> InCommandList,bool bInCloseSelfOnly,TSharedPtr<FExtender> InExtender,const ISlateStyle * InStyleSet,FName InTutorialHighlightName,FName InMenuName)
```

AST · строки 221–226

```
222 Инициализирует — : FMultiBoxBuilder( InType, FMultiBoxCustomization::None, bInShouldCloseWindowAfterMenuSelection, InCommandList, InExtender, InTutorialHighlightName, InMenuName ) , bCloseSelfOnly( bInCloseSelfOnly )
225 Вызывает MultiBox->SetStyle(InStyleSet, "Menu")
```

<a id="sym-1555920"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 228 · function

```
void FBaseMenuBuilder::AddMenuEntry(const TSharedPtr<const FUICommandInfo> InCommand,FName InExtensionHook,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const FSlateIcon & InIconOverride,FName InTutorialHighlightName,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 228–248

```
230 Вызывает ApplySectionBeginning()
232 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
235 Вызывает check( InCommand.IsValid() )
236 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( InExtensionHook, InCommand, CommandListStack.Last(), InLabelOverride, InToolTipOverride, InIconOverride, bCloseSelfOnly );
237 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, InCommand, MultiBox->GetBlocks().Num()))
238 Вызывает NewMenuEntryBlock->SetCheckBoxStyle(CheckBoxStyle)
240 Если (InVisibility.IsSet())
242   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
245 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
247 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555921"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 250 · function

```
void FBaseMenuBuilder::AddMenuEntry(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & InAction,FName InExtensionHook,const EUserInterfaceActionType UserInterfaceActionType,FName InTutorialHighlightName,const TAttribute<FText> & InInputBindingOverride,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 250–268

```
252 Вызывает ApplySectionBeginning()
254 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
256 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
257 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>(InExtensionHook, InLabel, InToolTip, InIcon, InAction, UserInterfaceActionType, bCloseSelfOnly, bShouldCloseWindowAfterMenuSelection, InInputBindingOverride);
258 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
260 Если (InVisibility.IsSet())
262   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
265 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
267 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555922"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 270 · function

```
void FBaseMenuBuilder::AddMenuEntry(const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FName & InExtensionHook,const TAttribute<FText> & InToolTip,const EUserInterfaceActionType UserInterfaceActionType,FName InTutorialHighlightName,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 270–287

```
272 Вызывает ApplySectionBeginning()
274 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
276 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( InExtensionHook, UIAction, Contents, InToolTip, UserInterfaceActionType, bCloseSelfOnly );
277 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
279 Если (InVisibility.IsSet())
281   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
284 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
286 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555923"></a>

## FBaseMenuBuilder::AddMenuEntry

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 289 · function

```
void FBaseMenuBuilder::AddMenuEntry(const FMenuEntryParams & InMenuEntryParams)
```

AST · строки 289–306

```
291 Вызывает ApplySectionBeginning()
293 Вызывает ApplyHook(InMenuEntryParams.ExtensionHook, EExtensionHook::Before)
295 Объявляет — TSharedPtr< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>(InMenuEntryParams);
296 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InMenuEntryParams.TutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
298 Если (InMenuEntryParams.Visibility.IsSet())
300   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InMenuEntryParams.Visibility)
303 Вызывает MultiBox->AddMultiBlock(NewMenuEntryBlock.ToSharedRef())
305 Вызывает ApplyHook(InMenuEntryParams.ExtensionHook, EExtensionHook::After)
```

<a id="sym-1555924"></a>

## FMenuBuilder::MakeWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 308 · function

```
TSharedRef<class SWidget> FMenuBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride)
```

Возвращает результат MakeWidget с аргументами InMakeMultiBoxBuilderOverride, 1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает MakeWidget(InMakeMultiBoxBuilderOverride, 1000)
```

<a id="sym-1555925"></a>

## FMenuBuilder::MakeWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 313 · function

```
TSharedRef<class SWidget> FMenuBuilder::MakeWidget(FMultiBox::FOnMakeMultiBoxBuilderOverride * InMakeMultiBoxBuilderOverride,uint32 MaxHeight)
```

AST · строки 313–321

```
315 Объявляет — TAttribute<float> MaxHeightAttribute;
316 Если (MaxHeight < INT_MAX)
318   Вызывает MaxHeightAttribute.Set((float)MaxHeight)
320 Возвращает MultiBox->MakeWidget(bSearchable, InMakeMultiBoxBuilderOverride, MaxHeightAttribute)
```

<a id="sym-1555926"></a>

## FMenuBuilder::BeginSection

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 323 · function

```
void FMenuBuilder::BeginSection(FName InExtensionHook,const TAttribute<FText> & InHeadingText,const TAttribute<EVisibility> & InVisibility,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 323–344

```
325 Вызывает check(CurrentSectionExtensionHook == NAME_None && !bSectionNeedsToBeApplied)
327 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
331 Записывает в bSectionNeedsToBeApplied значение true
332 Записывает в CurrentSectionExtensionHook значение InExtensionHook
333 Записывает в CurrentSectionHeadingText значение InHeadingText.Get()
334 Записывает в CurrentSectionVisibility значение InVisibility
335 Записывает в CurrentSectionResizeParams значение InResizeParams
338 Если (FMultiBoxSettings::DisplayMultiboxHooks.Get())
340   Вызывает ApplySectionBeginning()
343 Вызывает ApplyHook(InExtensionHook, EExtensionHook::First)
```

<a id="sym-1555927"></a>

## FMenuBuilder::EndSection

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 346 · function

```
void FMenuBuilder::EndSection()
```

AST · строки 346–356

```
348 Объявляет — FName SectionExtensionHook = CurrentSectionExtensionHook;
349 Записывает в CurrentSectionExtensionHook значение NAME_None
350 Записывает в bSectionNeedsToBeApplied значение false
351 Записывает в CurrentSectionHeadingText значение FText::GetEmpty()
352 Записывает в CurrentSectionVisibility значение EVisibility::Visible
353 Записывает в CurrentSectionResizeParams значение TAttribute<FMenuEntryResizeParams>()
355 Вызывает ApplyHook(SectionExtensionHook, EExtensionHook::After)
```

<a id="sym-1555928"></a>

## FMenuBuilder::AddMenuSeparator

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 358 · function

```
void FMenuBuilder::AddMenuSeparator(FName InExtensionHook,const TAttribute<EVisibility> & InVisibility)
```

Передаёт управление AddSeparator с аргументами InExtensionHook, InVisibility. Сам вызов записан как отдельная инструкция.

AST · строки 358–361

```
360 Вызывает AddSeparator(InExtensionHook, InVisibility)
```

<a id="sym-1555929"></a>

## FMenuBuilder::AddSeparator

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 363 · function

```
void FMenuBuilder::AddSeparator(FName InExtensionHook,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 363–383

```
365 Вызывает ApplySectionBeginning()
367 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
370 Если (MultiBox->GetBlocks().Num() > 0 || FMultiBoxSettings::DisplayMultiboxHooks.Get())
372   Объявляет — TSharedRef< FMenuSeparatorBlock > NewMenuSeparatorBlock(new FMenuSeparatorBlock(InExtensionHook, /* bInIsPartOfHeading=*/ false));
374   Если (InVisibility.IsSet())
376     Вызывает NewMenuSeparatorBlock->SetVisibilityOverride(InVisibility)
379   Вызывает MultiBox->AddMultiBlock(NewMenuSeparatorBlock)
382 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555930"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 385 · function

```
void FMenuBuilder::AddSubMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InSubMenu,const FUIAction & InUIAction,FName InExtensionHook,const EUserInterfaceActionType InUserInterfaceActionType,const bool bInOpenSubMenuOnClick,const FSlateIcon & InIcon,const bool bInShouldCloseWindowAfterMenuSelection,const TAttribute<EVisibility> & InVisibility,const TAttribute<FText> & InInputBindingOverride)
```

AST · строки 385–399

```
387 Вызывает ApplySectionBeginning()
389 Объявляет — const bool bIsSubMenu = true;
390 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( InExtensionHook, InMenuLabel, InToolTip, InSubMenu, ExtenderStack.Top(), bIsSubMenu, bInOpenSubMenuOnClick, InIcon, InUIAction, InUserInterfaceActionType, bCloseSelfOnly, bInShouldCloseWindowAfterMenuSelection, CommandListStack.Last(), InInputBindingOverride);
391 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
393 Если (InVisibility.IsSet())
395   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
398 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555931"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 401 · function

```
void FMenuBuilder::AddSubMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InSubMenu,const bool bInOpenSubMenuOnClick,const FSlateIcon & InIcon,const bool bInShouldCloseWindowAfterMenuSelection,FName InExtensionHook,FName InTutorialHighlightName,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 401–417

```
403 Вызывает ApplySectionBeginning()
405 Объявляет — const bool bIsSubMenu = true;
406 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( InExtensionHook, InMenuLabel, InToolTip, InSubMenu, ExtenderStack.Top(), bIsSubMenu, bInOpenSubMenuOnClick, CommandListStack.Last(), bCloseSelfOnly, InIcon, bInShouldCloseWindowAfterMenuSelection );
407 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
408 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
409 Вызывает NewMenuEntryBlock->SetCheckBoxStyle(CheckBoxStyle)
411 Если (InVisibility.IsSet())
413   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
416 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555932"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 419 · function

```
void FMenuBuilder::AddSubMenu(const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InSubMenu,const bool bInOpenSubMenuOnClick,const bool bInShouldCloseWindowAfterMenuSelection,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 419–433

```
421 Вызывает ApplySectionBeginning()
423 Объявляет — const bool bIsSubMenu = true;
424 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( NAME_None, Contents, InSubMenu, ExtenderStack.Top(), bIsSubMenu, bInOpenSubMenuOnClick, CommandListStack.Last(), bCloseSelfOnly, bInShouldCloseWindowAfterMenuSelection );
425 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
427 Если (InVisibility.IsSet())
429   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
432 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555933"></a>

## FMenuBuilder::AddSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 435 · function

```
void FMenuBuilder::AddSubMenu(const FUIAction & UIAction,const TSharedRef<SWidget> Contents,const FNewMenuDelegate & InSubMenu,const bool bInShouldCloseWindowAfterMenuSelection,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 435–449

```
437 Вызывает ApplySectionBeginning()
439 Объявляет — const bool bIsSubMenu = true;
440 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( NAME_None, UIAction, Contents, InSubMenu, ExtenderStack.Top(), bIsSubMenu, CommandListStack.Last(), bCloseSelfOnly, bInShouldCloseWindowAfterMenuSelection );
441 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
443 Если (InVisibility.IsSet())
445   Вызывает NewMenuEntryBlock->SetVisibilityOverride(InVisibility)
448 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555934"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 451 · function

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const FOnGetContent & InSubMenu,const FSlateIcon & InIcon)
```

AST · строки 451–460

```
453 Вызывает ApplySectionBeginning()
455 Объявляет — const bool bIsSubMenu = true;
456 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( NAME_None, InMenuLabel, InToolTip, InSubMenu, ExtenderStack.Top(), bIsSubMenu, false, CommandListStack.Last(), bCloseSelfOnly, InIcon );
457 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
459 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555935"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 462 · function

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const FOnGetContent & InSubMenu,const FSlateIcon & InIcon,const FUIAction & UIAction)
```

AST · строки 462–471

```
464 Вызывает ApplySectionBeginning()
466 Объявляет — const bool bIsSubMenu = true;
467 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( NAME_None, UIAction, InMenuLabel, InToolTip, InSubMenu, ExtenderStack.Top(), bIsSubMenu, false, bCloseSelfOnly, InIcon );
468 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
470 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555936"></a>

## FMenuBuilder::AddWrapperSubMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 473 · function

```
void FMenuBuilder::AddWrapperSubMenu(const FText & InMenuLabel,const FText & InToolTip,const TSharedPtr<SWidget> & InSubMenu,const FSlateIcon & InIcon)
```

AST · строки 473–482

```
475 Вызывает ApplySectionBeginning()
477 Объявляет — const bool bIsSubMenu = true;
478 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock = MakeShared<FMenuEntryBlock>( NAME_None, InMenuLabel, InToolTip, InSubMenu, ExtenderStack.Top(), bIsSubMenu, false, CommandListStack.Last(), bCloseSelfOnly, InIcon );
479 Вызывает NewMenuEntryBlock->SetRecursivelySearchable(bRecursivelySearchable)
481 Вызывает MultiBox->AddMultiBlock( NewMenuEntryBlock )
```

<a id="sym-1555937"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 484 · function

```
void FMenuBuilder::AddWidget(TSharedRef<SWidget> InWidget,const FText & Label,bool bNoIndent,bool bInSearchable,const TAttribute<FText> & InToolTipText)
```

AST · строки 484–490

```
486 Объявляет — FMenuEntryStyleParams StyleParams;
487 Записывает в StyleParams.bNoIndent значение bNoIndent
489 Возвращает AddWidget(InWidget, Label, StyleParams, bInSearchable, InToolTipText)
```

<a id="sym-1555938"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 492 · function

```
void FMenuBuilder::AddWidget(const TSharedRef<SWidget> & InWidget,const FText & InLabel,const FMenuEntryStyleParams & InStyleParams,const bool bInSearchable,const TAttribute<FText> & InToolTipText,const TAttribute<FSlateIcon> & InIcon,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 492–495

```
494 Вызывает AddWidget(InWidget, InLabel, InStyleParams, FMenuEntryResizeParams(), bInSearchable, InToolTipText, InIcon, InVisibility)
```

<a id="sym-1555939"></a>

## FMenuBuilder::AddWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 497 · function

```
void FMenuBuilder::AddWidget(const TSharedRef<SWidget> & InWidget,const FText & InLabel,const FMenuEntryStyleParams & InStyleParams,const TAttribute<FMenuEntryResizeParams> & InResizeParams,const bool bInSearchable,const TAttribute<FText> & InToolTipText,const TAttribute<FSlateIcon> & InIcon,const TAttribute<EVisibility> & InVisibility)
```

AST · строки 497–513

```
499 Вызывает ApplySectionBeginning()
501 Объявляет — TSharedRef<FWidgetBlock> NewWidgetBlock = MakeShared<FWidgetBlock>(InWidget, InLabel, InToolTipText, InStyleParams, InIcon);
502 Вызывает NewWidgetBlock->SetSearchable( bInSearchable )
503 Вызывает NewWidgetBlock->SetResizeParams(InResizeParams)
505 Если (InVisibility.IsSet())
507   Вызывает NewWidgetBlock->SetVisibilityOverride(InVisibility)
510 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewWidgetBlock, CurrentSectionResizeParams)
512 Вызывает MultiBox->AddMultiBlock( NewWidgetBlock )
```

<a id="sym-1555940"></a>

## FMenuBuilder::AddSearchWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 515 · function

```
void FMenuBuilder::AddSearchWidget()
```

Выполняет присваивание MultiBox->bHasSearchWidget из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 515–518

```
517 Записывает в MultiBox->bHasSearchWidget значение true
```

<a id="sym-1555941"></a>

## FMenuBuilder::ApplyHook

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 520 · function

```
void FMenuBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

AST · строки 520–534

```
522 Если (ExtendersEnabled())
525   Объявляет — auto& Extender = ExtenderStack.Top();
526   Если (InExtensionHook != NAME_None && Extender.IsValid())
528     Если (!MultiBox->IsInEditMode())
530       Вызывает Extender->Apply(InExtensionHook, HookPosition, *this)
```

<a id="sym-1555942"></a>

## FMenuBuilder::ApplySectionBeginning

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 536 · function

```
void FMenuBuilder::ApplySectionBeginning()
```

AST · строки 536–555

```
538 Если (bSectionNeedsToBeApplied)
540   Если (!CurrentSectionHeadingText.IsEmpty())
542     Объявляет — TSharedRef<FHeadingBlock> HeadingBlock = MakeShared<FHeadingBlock>(CurrentSectionExtensionHook, CurrentSectionHeadingText);
543     Вызывает HeadingBlock->SetResizeParams(CurrentSectionResizeParams)
545     Если (CurrentSectionVisibility.IsSet())
547       Вызывает HeadingBlock->SetVisibilityOverride(CurrentSectionVisibility)
550     Вызывает MultiBox->AddMultiBlock(HeadingBlock)
552   Записывает в bSectionNeedsToBeApplied значение false
553   Записывает в CurrentSectionHeadingText значение FText::GetEmpty()
```

<a id="sym-1555943"></a>

## FMenuBarBuilder::AddPullDownMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 557 · function

```
void FMenuBarBuilder::AddPullDownMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FNewMenuDelegate & InPullDownMenu,FName InExtensionHook,FName InTutorialHighlightName)
```

AST · строки 557–573

```
559 Вызывает ApplySectionBeginning()
561 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
563 Объявляет — const bool bIsSubMenu = false;
564 Объявляет — const bool bOpenSubMenuOnClick = false;
566 Объявляет — const bool bShouldCloseSelfOnly = false;
567 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock(new FMenuEntryBlock(InExtensionHook, InMenuLabel, InToolTip, InPullDownMenu, ExtenderStack.Top(), bIsSubMenu, bOpenSubMenuOnClick, CommandListStack.Last(), bShouldCloseSelfOnly));
568 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
570 Вызывает MultiBox->AddMultiBlock(NewMenuEntryBlock)
572 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555944"></a>

## FMenuBarBuilder::AddPullDownMenu

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 575 · function

```
void FMenuBarBuilder::AddPullDownMenu(const TAttribute<FText> & InMenuLabel,const TAttribute<FText> & InToolTip,const FOnGetContent & InMenuContentGenerator,FName InExtensionHook,FName InTutorialHighlightName)
```

AST · строки 575–591

```
577 Вызывает ApplySectionBeginning()
579 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
581 Объявляет — const bool bIsSubMenu = false;
582 Объявляет — const bool bOpenSubMenuOnClick = false;
584 Объявляет — const bool bShouldCloseSelfOnly = false;
585 Объявляет — TSharedRef< FMenuEntryBlock > NewMenuEntryBlock(new FMenuEntryBlock(InExtensionHook, InMenuLabel, InToolTip, InMenuContentGenerator, ExtenderStack.Top(), bIsSubMenu, bOpenSubMenuOnClick, CommandListStack.Last(), bShouldCloseSelfOnly));
586 Вызывает NewMenuEntryBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
588 Вызывает MultiBox->AddMultiBlock(NewMenuEntryBlock)
590 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555945"></a>

## FMenuBarBuilder::ApplyHook

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 593 · function

```
void FMenuBarBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

AST · строки 593–604

```
595 Если (ExtendersEnabled())
598   Объявляет — auto& Extender = ExtenderStack.Top();
599   Если (InExtensionHook != NAME_None && Extender.IsValid())
601     Вызывает Extender->Apply(InExtensionHook, HookPosition, *this)
```

<a id="sym-1555946"></a>

## FToolBarBuilder::SetIsFocusable

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 606 · function

```
void FToolBarBuilder::SetIsFocusable(bool bInIsFocusable)
```

AST · строки 606–610

```
608 Записывает в bIsFocusable значение bInIsFocusable
609 Записывает в MultiBox->bIsFocusable значение bIsFocusable
```

<a id="sym-1555947"></a>

## FToolBarBuilder::SetAllowWrapButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 612 · function

```
void FToolBarBuilder::SetAllowWrapButton(const TOptional<bool> & bInAllowWrapButton) const
```

Выполняет присваивание MultiBox->bAllowWrapButton из bInAllowWrapButton. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 612–615

```
614 Записывает в MultiBox->bAllowWrapButton значение bInAllowWrapButton
```

<a id="sym-1555948"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 617 · function

```
TSharedPtr<FToolBarButtonBlock> FToolBarBuilder::AddToolBarButton(const TSharedPtr<const FUICommandInfo> InCommand,FName InExtensionHook,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const TAttribute<FSlateIcon> & InIconOverride,FName InTutorialHighlightName,FNewMenuDelegate InCustomMenuDelegate,TAttribute<EVisibility> InVisibilityOverride,TAttribute<FText> InToolbarLabelOverride,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 617–658

```
630 Вызывает ApplySectionBeginning()
632 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
634 Объявляет — TSharedRef<FToolBarButtonBlock> NewToolBarButtonBlock(new FToolBarButtonBlock( InCommand.ToSharedRef(), CommandListStack.Last(), InLabelOverride, InToolTipOverride, InIconOverride, InToolbarLabelOverride ));
638 Если ( LabelVisibility.IsSet() )
640   Вызывает NewToolBarButtonBlock->SetLabelVisibility( LabelVisibility.GetValue() )
643 Вызывает NewToolBarButtonBlock->SetIsFocusable(bIsFocusable)
644 Вызывает NewToolBarButtonBlock->SetForceSmallIcons(bForceSmallIcons)
645 Вызывает NewToolBarButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, InCommand, MultiBox->GetBlocks().Num()))
646 Вызывает NewToolBarButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
647 Вызывает NewToolBarButtonBlock->SetCustomMenuDelegate(InCustomMenuDelegate)
648 Вызывает NewToolBarButtonBlock->SetVisibilityOverride(InVisibilityOverride)
649 Вызывает NewToolBarButtonBlock->SetResizeParams(InResizeParams)
651 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewToolBarButtonBlock, CurrentSectionResizeParams)
653 Вызывает MultiBox->AddMultiBlock( NewToolBarButtonBlock )
655 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
657 Возвращает NewToolBarButtonBlock
```

<a id="sym-1555949"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 660 · function

```
void FToolBarBuilder::AddToolBarButton(const FButtonArgs & Args)
```

AST · строки 660–709

```
662 Вызывает ApplySectionBeginning()
664 Вызывает ApplyHook(Args.ExtensionHook, EExtensionHook::Before)
666 Объявляет — const bool bHasUserInteractionType = Args.UserInterfaceActionType != EUserInterfaceActionType::None;
668 Объявляет — const TSharedPtr<FToolBarButtonBlock> NewToolBarButtonBlock( bHasUserInteractionType ? new FToolBarButtonBlock( Args.LabelOverride, Args.ToolTipOverride, Args.IconOverride, Args.Action, Args.UserInterfaceActionType, Args.ToolbarLabelOverride ) : new FToolBarButtonBlock( Args.Command.ToSharedRef(), CommandListStack.Last(), Args.LabelOverride, Args.ToolTipOverride, Args.IconOverride, Args.ToolbarLabelOverride ) );
682 Если ( LabelVisibility.IsSet() )
684   Вызывает NewToolBarButtonBlock->SetLabelVisibility( LabelVisibility.GetValue() )
687 Вызывает NewToolBarButtonBlock->SetIsFocusable(bIsFocusable)
688 Вызывает NewToolBarButtonBlock->SetForceSmallIcons(bForceSmallIcons)
689 Вызывает NewToolBarButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, Args.TutorialHighlightName, Args.Command, MultiBox->GetBlocks().Num()))
690 Вызывает NewToolBarButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
691 Вызывает NewToolBarButtonBlock->SetCustomMenuDelegate(Args.CustomMenuDelegate)
692 Вызывает NewToolBarButtonBlock->SetOnGetMenuContent(Args.OnGetMenuContent)
693 Вызывает NewToolBarButtonBlock->SetGetDecoratedButtonDelegate( Args.GetDecoratedButtonDelegate )
695 Если (Args.VisibilityOverride.IsSet())
697   Вызывает NewToolBarButtonBlock->SetVisibilityOverride(Args.VisibilityOverride)
700 Если (bHasUserInteractionType)
702   Вызывает NewToolBarButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
703   Вызывает NewToolBarButtonBlock->SetCustomMenuDelegate(Args.CustomMenuDelegate)
706 Вызывает MultiBox->AddMultiBlock( NewToolBarButtonBlock.ToSharedRef() )
708 Вызывает ApplyHook(Args.ExtensionHook, EExtensionHook::After)
```

<a id="sym-1555950"></a>

## FToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 711 · function

```
TSharedPtr<FToolBarButtonBlock> FToolBarBuilder::AddToolBarButton(const FUIAction & InAction,FName InExtensionHook,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const TAttribute<FSlateIcon> & InIconOverride,const EUserInterfaceActionType UserInterfaceActionType,FName InTutorialHighlightName,TAttribute<EVisibility> InVisibilityOverride,TAttribute<FText> InToolbarLabelOverride,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 711–751

```
724 Вызывает ApplySectionBeginning()
726 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
728 Объявляет — TSharedRef<FToolBarButtonBlock> NewToolBarButtonBlock(new FToolBarButtonBlock( InLabelOverride, InToolTipOverride, InIconOverride, InAction, UserInterfaceActionType, InToolbarLabelOverride ));
732 Если ( LabelVisibility.IsSet() )
734   Вызывает NewToolBarButtonBlock->SetLabelVisibility( LabelVisibility.GetValue() )
737 Вызывает NewToolBarButtonBlock->SetIsFocusable(bIsFocusable)
738 Вызывает NewToolBarButtonBlock->SetForceSmallIcons(bForceSmallIcons)
739 Вызывает NewToolBarButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
740 Вызывает NewToolBarButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
741 Вызывает NewToolBarButtonBlock->SetVisibilityOverride(InVisibilityOverride)
742 Вызывает NewToolBarButtonBlock->SetResizeParams(InResizeParams)
744 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewToolBarButtonBlock, CurrentSectionResizeParams)
746 Вызывает MultiBox->AddMultiBlock( NewToolBarButtonBlock )
748 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
750 Возвращает NewToolBarButtonBlock
```

<a id="sym-1555951"></a>

## FToolBarBuilder::AddComboButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 753 · function

```
TSharedPtr<FToolBarComboButtonBlock> FToolBarBuilder::AddComboButton(const FUIAction & InAction,const FOnGetContent & InMenuContentGenerator,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const TAttribute<FSlateIcon> & InIconOverride,bool bInSimpleComboBox,FName InTutorialHighlightName,TAttribute<EVisibility> InVisibilityOverride,TAttribute<FText> InToolbarLabelOverride,TAttribute<EMenuPlacement> InPlacementOverride,const EUserInterfaceActionType InUserInterfaceActionType,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 753–790

```
768 Вызывает ApplySectionBeginning()
770 Объявляет — TSharedRef<FToolBarComboButtonBlock> NewToolBarComboButtonBlock(new FToolBarComboButtonBlock( InAction, InMenuContentGenerator, InLabelOverride, InToolTipOverride, InIconOverride, bInSimpleComboBox, InToolbarLabelOverride, InPlacementOverride, InUserInterfaceActionType ));
774 Если ( LabelVisibility.IsSet() )
776   Вызывает NewToolBarComboButtonBlock->SetLabelVisibility( LabelVisibility.GetValue() )
779 Вызывает NewToolBarComboButtonBlock->SetForceSmallIcons(bForceSmallIcons)
780 Вызывает NewToolBarComboButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, nullptr, MultiBox->GetBlocks().Num()))
781 Вызывает NewToolBarComboButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
782 Вызывает NewToolBarComboButtonBlock->SetVisibilityOverride(InVisibilityOverride)
783 Вызывает NewToolBarComboButtonBlock->SetResizeParams(InResizeParams)
785 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewToolBarComboButtonBlock, CurrentSectionResizeParams)
787 Вызывает MultiBox->AddMultiBlock( NewToolBarComboButtonBlock )
789 Возвращает NewToolBarComboButtonBlock
```

<a id="sym-1555952"></a>

## FToolBarBuilder::AddToolbarStackButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 792 · function

```
void FToolBarBuilder::AddToolbarStackButton(const TSharedPtr<const FUICommandInfo> InCommand,FName InTutorialHighlightName)
```

AST · строки 792–808

```
794 Вызывает ApplySectionBeginning()
796 Объявляет — TSharedRef< FToolBarStackButtonBlock > NewToolBarStackButtonBlock(new FToolBarStackButtonBlock(InCommand.ToSharedRef(), CommandListStack.Last()));
798 Если (LabelVisibility.IsSet())
800   Вызывает NewToolBarStackButtonBlock->SetLabelVisibility(LabelVisibility.GetValue())
803 Вызывает NewToolBarStackButtonBlock->SetForceSmallIcons(bForceSmallIcons)
804 Вызывает NewToolBarStackButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName(TutorialHighlightName, InTutorialHighlightName, InCommand, MultiBox->GetBlocks().Num()))
805 Вызывает NewToolBarStackButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
807 Вызывает MultiBox->AddMultiBlock(NewToolBarStackButtonBlock)
```

<a id="sym-1555953"></a>

## FToolBarBuilder::AddToolBarWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 810 · function

```
void FToolBarBuilder::AddToolBarWidget(TSharedRef<SWidget> InWidget,const TAttribute<FText> & InLabel,FName InTutorialHighlightName,bool bSearchable,const TAttribute<FText> & InToolTip)
```

AST · строки 810–859

```
812 Вызывает ApplySectionBeginning()
814 Объявляет — const FToolBarStyle& ToolBarStyle = GetStyleSet()->GetWidgetStyle<FToolBarStyle>(GetStyleName());
816 Объявляет — TSharedRef<SWidget> ChildWidget = InWidget;
817 Записывает в InWidget значение SNew( SVerticalBox ) .AddMetaData<FTagMetaData>(FTagMetaData(InTutorialHighlightName)) .ToolTipText(InToolTip) +SVerticalBox::Slot() .AutoHeight() .HAlign( HAlign_Center ) [ ChildWidget ] +SVerticalBox::Slot() .AutoHeight() .Padding(ToolBarStyle.LabelPadding) .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Visibility_Lambda( [LabelVisibilityCopy = LabelVisibility, ChildWidget] () -> EVisibility { if (FMultiBoxSettings::UseSmallToolBarIcons.Get()) return EVisibility::Collapsed; if (LabelVisibilityCopy.IsSet()) { return LabelVisibilityCopy.GetValue(); } return ChildWidget->GetVisibility(); }) .IsEnabled_Lambda( [ChildWidget] () -> bool { return ChildWidget->IsEnabled(); } ) .Text( InLabel ) .TextStyle(&ToolBarStyle.LabelStyle) // Smaller font for tool tip labels ]
851 Объявляет — static const TAttribute<FText> EmptyTextAttribute;
853 Объявляет — FMenuEntryStyleParams StyleParams;
854 Записывает в StyleParams.bNoIndent значение true
856 Объявляет — TSharedRef<FWidgetBlock> NewWidgetBlock = MakeShared<FWidgetBlock>(InWidget, FText::GetEmpty(), EmptyTextAttribute, StyleParams);
857 Вызывает MultiBox->AddMultiBlock( NewWidgetBlock )
858 Вызывает NewWidgetBlock->SetSearchable(bSearchable)
```

<a id="sym-1555954"></a>

## FToolBarBuilder::AddToolBarWidget::__anon20772cd60202

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 835 · function

```
EVisibility FToolBarBuilder::AddToolBarWidget::__anon20772cd60202()
```

Лямбда AST · строки 835–845

```
835 Захват лямбды — [LabelVisibilityCopy = LabelVisibility, ChildWidget]
836 Если (FMultiBoxSettings::UseSmallToolBarIcons.Get())
837   Возвращает EVisibility::Collapsed
839 Если (LabelVisibilityCopy.IsSet())
841   Возвращает LabelVisibilityCopy.GetValue()
844 Возвращает ChildWidget->GetVisibility()
```

<a id="sym-1555955"></a>

## FToolBarBuilder::AddToolBarWidget::__anon20772cd60302

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 846 · function

```
bool FToolBarBuilder::AddToolBarWidget::__anon20772cd60302()
```

Лямбда AST · строки 846–846

```
846 Захват лямбды — [ChildWidget]
846 Возвращает ChildWidget->IsEnabled()
```

<a id="sym-1555956"></a>

## FToolBarBuilder::AddWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 861 · function

```
void FToolBarBuilder::AddWidget(TSharedRef<SWidget> InWidget,FName InTutorialHighlightName,bool bSearchable,EHorizontalAlignment Alignment,FNewMenuDelegate InCustomMenuDelegate,TAttribute<EVisibility> InVisibilityOverride)
```

AST · строки 861–874

```
870 Объявляет — FMenuEntryStyleParams StyleParams;
871 Записывает в StyleParams.HorizontalAlignment значение Alignment
873 Вызывает AddWidgetInternal(InWidget, StyleParams, InTutorialHighlightName, bSearchable, InCustomMenuDelegate, InVisibilityOverride)
```

<a id="sym-1555957"></a>

## FToolBarBuilder::AddWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 876 · function

```
void FToolBarBuilder::AddWidget(TSharedRef<SWidget> InWidget,const FMenuEntryStyleParams & InStyleParams,FName InTutorialHighlightName,bool bInSearchable,FNewMenuDelegate InCustomMenuDelegate,TAttribute<EVisibility> InVisibilityOverride,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 876–895

```
886 Объявляет — FMenuEntryStyleParams StyleParams = InStyleParams;
887 Если (!StyleParams.VerticalAlignment.IsSet())
889   Записывает в StyleParams.VerticalAlignment значение VAlign_Center
892 Вызывает AddWidgetInternal( InWidget, StyleParams, InTutorialHighlightName, bInSearchable, InCustomMenuDelegate, InVisibilityOverride, InResizeParams )
```

<a id="sym-1555958"></a>

## FToolBarBuilder::AddWidgetInternal

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 897 · function

```
void FToolBarBuilder::AddWidgetInternal(TSharedRef<SWidget> InWidget,const FMenuEntryStyleParams & InStyleParams,FName InTutorialHighlightName,bool bInSearchable,FNewMenuDelegate InCustomMenuDelegate,TAttribute<EVisibility> InVisibilityOverride,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 897–931

```
907 Вызывает ApplySectionBeginning()
909 Объявляет — TSharedRef<SWidget> ChildWidget = InWidget;
910 Записывает в InWidget значение SNew( SBox ) .WidthOverride(InStyleParams.DesiredWidthOverride) .HeightOverride(InStyleParams.DesiredHeightOverride) .AddMetaData<FTagMetaData>(FTagMetaData(InTutorialHighlightName)) [ ChildWidget ]
919 Объявляет — FMenuEntryStyleParams StyleParams = InStyleParams;
920 Записывает в StyleParams.bNoIndent значение true
922 Объявляет — static const TAttribute<FText> EmptyTextAttribute;
923 Объявляет — TSharedRef<FWidgetBlock> NewWidgetBlock = MakeShared<FWidgetBlock>(InWidget, FText::GetEmpty(), EmptyTextAttribute, StyleParams);
924 Вызывает MultiBox->AddMultiBlock( NewWidgetBlock )
925 Вызывает NewWidgetBlock->SetSearchable(bInSearchable)
926 Вызывает NewWidgetBlock->SetCustomMenuDelegate(InCustomMenuDelegate)
927 Вызывает NewWidgetBlock->SetVisibilityOverride(InVisibilityOverride)
928 Вызывает NewWidgetBlock->SetResizeParams(InResizeParams)
930 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewWidgetBlock, CurrentSectionResizeParams)
```

<a id="sym-1555959"></a>

## FToolBarBuilder::AddSeparator

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 933 · function

```
void FToolBarBuilder::AddSeparator(FName InExtensionHook,TAttribute<EVisibility> InVisibilityOverride,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 933–951

```
937 Вызывает ApplySectionBeginning()
939 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
941 Объявляет — TSharedRef<FToolBarSeparatorBlock> NewSeparatorBlock = MakeShared<FToolBarSeparatorBlock>(InExtensionHook);
942 Вызывает NewSeparatorBlock->SetStyleNameOverride(CurrentStyleOverride)
943 Вызывает NewSeparatorBlock->SetVisibilityOverride(InVisibilityOverride)
944 Вызывает NewSeparatorBlock->SetResizeParams(InResizeParams)
946 Вызывает UE::Slate::Private::ApplySectionOverridesToBlock(NewSeparatorBlock, CurrentSectionResizeParams)
948 Вызывает MultiBox->AddMultiBlock(NewSeparatorBlock)
950 Вызывает ApplyHook(InExtensionHook, EExtensionHook::After)
```

<a id="sym-1555960"></a>

## FToolBarBuilder::BeginSection

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 953 · function

```
void FToolBarBuilder::BeginSection(FName InExtensionHook,bool bInSectionShouldHaveSeparator,const TAttribute<FMenuEntryResizeParams> & InResizeParams)
```

AST · строки 953–973

```
955 Вызывает checkf(CurrentSectionExtensionHook == NAME_None && !bSectionNeedsToBeApplied, TEXT("Did you forget to call EndSection()?"))
957 Вызывает ApplyHook(InExtensionHook, EExtensionHook::Before)
961 Записывает в bSectionNeedsToBeApplied значение true
962 Записывает в bSectionShouldHaveSeparator значение bInSectionShouldHaveSeparator
963 Записывает в CurrentSectionExtensionHook значение InExtensionHook
964 Записывает в CurrentSectionResizeParams значение InResizeParams
967 Если (FMultiBoxSettings::DisplayMultiboxHooks.Get())
969   Вызывает ApplySectionBeginning()
972 Вызывает ApplyHook(InExtensionHook, EExtensionHook::First)
```

<a id="sym-1555961"></a>

## FToolBarBuilder::EndSection

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 975 · function

```
void FToolBarBuilder::EndSection()
```

AST · строки 975–983

```
977 Объявляет — FName SectionExtensionHook = CurrentSectionExtensionHook;
978 Записывает в CurrentSectionExtensionHook значение NAME_None
979 Записывает в CurrentSectionResizeParams значение TAttribute<FMenuEntryResizeParams>()
980 Записывает в bSectionNeedsToBeApplied значение false
982 Вызывает ApplyHook(SectionExtensionHook, EExtensionHook::After)
```

<a id="sym-1555962"></a>

## FToolBarBuilder::ApplyHook

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 985 · function

```
void FToolBarBuilder::ApplyHook(FName InExtensionHook,EExtensionHook::Position HookPosition)
```

AST · строки 985–996

```
987 Если (ExtendersEnabled())
990   Объявляет — auto& Extender = ExtenderStack.Top();
991   Если (InExtensionHook != NAME_None && Extender.IsValid())
993     Вызывает Extender->Apply(InExtensionHook, HookPosition, *this)
```

<a id="sym-1555963"></a>

## FToolBarBuilder::ApplySectionBeginning

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 998 · function

```
void FToolBarBuilder::ApplySectionBeginning()
```

AST · строки 998–1013

```
1000 Если (bSectionNeedsToBeApplied)
1002   Если (bSectionShouldHaveSeparator && (MultiBox->GetBlocks().Num() > 0 || FMultiBoxSettings::DisplayMultiboxHooks.Get()))
1005     Объявляет — TSharedRef<FToolBarSeparatorBlock> NewSeparatorBlock = MakeShared<FToolBarSeparatorBlock>(CurrentSectionExtensionHook);
1006     Вызывает NewSeparatorBlock->SetStyleNameOverride(CurrentStyleOverride)
1007     Вызывает NewSeparatorBlock->SetResizeParams(CurrentSectionResizeParams)
1009     Вызывает MultiBox->AddMultiBlock(NewSeparatorBlock)
1011   Записывает в bSectionNeedsToBeApplied значение false
```

<a id="sym-1555964"></a>

## FToolBarBuilder::EndBlockGroup

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1015 · function

```
void FToolBarBuilder::EndBlockGroup()
```

AST · строки 1015–1023

```
1017 Вызывает ApplySectionBeginning()
1019 Объявляет — TSharedRef<FGroupEndBlock> NewGroupEndBlock( new FGroupEndBlock() );
1020 Вызывает NewGroupEndBlock->SetStyleNameOverride(CurrentStyleOverride)
1022 Вызывает MultiBox->AddMultiBlock( NewGroupEndBlock )
```

<a id="sym-1555965"></a>

## FToolBarBuilder::BeginStyleOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1025 · function

```
void FToolBarBuilder::BeginStyleOverride(FName StyleOverrideName)
```

Выполняет присваивание CurrentStyleOverride из StyleOverrideName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1025–1028

```
1027 Записывает в CurrentStyleOverride значение StyleOverrideName
```

<a id="sym-1555966"></a>

## FToolBarBuilder::EndStyleOverride

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1030 · function

```
void FToolBarBuilder::EndStyleOverride()
```

Выполняет присваивание CurrentStyleOverride из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1030–1033

```
1032 Записывает в CurrentStyleOverride значение NAME_None
```

<a id="sym-1555967"></a>

## FToolBarBuilder::BeginBlockGroup

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1035 · function

```
void FToolBarBuilder::BeginBlockGroup()
```

AST · строки 1035–1043

```
1037 Вызывает ApplySectionBeginning()
1039 Объявляет — TSharedRef< FGroupStartBlock > NewGroupStartBlock( new FGroupStartBlock() );
1040 Вызывает NewGroupStartBlock->SetStyleNameOverride(CurrentStyleOverride)
1042 Вызывает MultiBox->AddMultiBlock( NewGroupStartBlock )
```

<a id="sym-1555968"></a>

## FButtonRowBuilder::AddButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1045 · function

```
void FButtonRowBuilder::AddButton(const TSharedPtr<const FUICommandInfo> InCommand,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const FSlateIcon & InIconOverride)
```

AST · строки 1045–1052

```
1047 Вызывает ApplySectionBeginning()
1049 Объявляет — TSharedRef< FButtonRowBlock > NewButtonRowBlock( new FButtonRowBlock( InCommand.ToSharedRef(), CommandListStack.Last(), InLabelOverride, InToolTipOverride, InIconOverride ) );
1051 Вызывает MultiBox->AddMultiBlock( NewButtonRowBlock )
```

<a id="sym-1555969"></a>

## FButtonRowBuilder::AddButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1054 · function

```
void FButtonRowBuilder::AddButton(const FText & InLabel,const FText & InToolTip,const FUIAction & UIAction,const FSlateIcon & InIcon,const EUserInterfaceActionType UserInterfaceActionType)
```

AST · строки 1054–1061

```
1056 Вызывает ApplySectionBeginning()
1058 Объявляет — TSharedRef< FButtonRowBlock > NewButtonRowBlock( new FButtonRowBlock( InLabel, InToolTip, InIcon, UIAction, UserInterfaceActionType ) );
1060 Вызывает MultiBox->AddMultiBlock( NewButtonRowBlock )
```

<a id="sym-1555970"></a>

## FSlimHorizontalUniformToolBarBuilder::FSlimHorizontalUniformToolBarBuilder

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1063 · function

```
FSlimHorizontalUniformToolBarBuilder::FSlimHorizontalUniformToolBarBuilder(TSharedPtr<const FUICommandList> InCommandList,FMultiBoxCustomization InCustomization,TSharedPtr<FExtender> InExtender,const bool InForceSmallIcons)
```

AST · строки 1063–1067

```
1064 Инициализирует — : FToolBarBuilder(EMultiBoxType::SlimHorizontalUniformToolBar, InCommandList, InCustomization, InExtender, InForceSmallIcons)
1066 Объявляет — const FToolBarStyle& ToolBarStyle = GetStyleSet()->GetWidgetStyle<FToolBarStyle>(GetStyleName());
```

<a id="sym-1555971"></a>

## FSlimHorizontalUniformToolBarBuilder::AddToolBarButton

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1069 · function

```
void FSlimHorizontalUniformToolBarBuilder::AddToolBarButton(const FButtonArgs & ButtonArgs)
```

AST · строки 1069–1077

```
1071 Вызывает ApplySectionBeginning()
1072 Вызывает ApplyHook(ButtonArgs.ExtensionHook, EExtensionHook::Before)
1075 Объявляет — const TSharedPtr< FToolBarButtonBlock > NewHorizontalToolBarButtonBlock( new FToolBarButtonBlock( ButtonArgs) );
1076 Вызывает InitializeToolBarButtonBlock(StaticCastSharedPtr<FToolBarButtonBlock>(NewHorizontalToolBarButtonBlock), ButtonArgs)
```

<a id="sym-1555972"></a>

## FToolBarBuilder::InitializeToolBarButtonBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxBuilder.cpp, строка 1078 · function

```
void FToolBarBuilder::InitializeToolBarButtonBlock(TSharedPtr<FToolBarButtonBlock> ToolBarButtonBlock,const FButtonArgs & ButtonArgs)
```

AST · строки 1078–1097

```
1080 Если ( LabelVisibility.IsSet() )
1082   Вызывает ToolBarButtonBlock->SetLabelVisibility( LabelVisibility.GetValue() )
1085 Вызывает ToolBarButtonBlock->SetBorderBrushName(ButtonArgs.BorderBrushName)
1086 Вызывает ToolBarButtonBlock->SetIsFocusable(bIsFocusable)
1087 Вызывает ToolBarButtonBlock->SetForceSmallIcons(bForceSmallIcons)
1088 Вызывает ToolBarButtonBlock->SetTutorialHighlightName(GenerateTutorialIdentifierName( TutorialHighlightName, ButtonArgs.TutorialHighlightName, ButtonArgs.Command, MultiBox->GetBlocks().Num()))
1090 Вызывает ToolBarButtonBlock->SetCustomMenuDelegate(ButtonArgs.CustomMenuDelegate)
1091 Вызывает ToolBarButtonBlock->SetOnGetMenuContent(ButtonArgs.OnGetMenuContent)
1092 Вызывает ToolBarButtonBlock->SetStyleNameOverride(CurrentStyleOverride)
1094 Вызывает MultiBox->AddMultiBlock( ToolBarButtonBlock.ToSharedRef() )
1096 Вызывает ApplyHook(ButtonArgs.ExtensionHook, EExtensionHook::After)
```

<a id="sym-1555973"></a>

## SCustomToolbarPreviewWidget::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.cpp, строка 9 · function

```
void SCustomToolbarPreviewWidget::Construct(const FArguments & InArgs)
```

Выполняет присваивание Content из InArgs._Content.Widget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9–12

```
11 Записывает в Content значение InArgs._Content.Widget
```

<a id="sym-1555974"></a>

## SCustomToolbarPreviewWidget::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.cpp, строка 14 · function

```
void SCustomToolbarPreviewWidget::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

AST · строки 14–31

```
16 Операция — ChildSlot [ SNew( SBorder ) .Padding(0.f) .BorderImage( FCoreStyle::Get().GetBrush("NoBorder") ) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ Content.ToSharedRef() ] ]
29 Вызывает OwnerMultiBoxWidget.Pin()->AddElement(this->AsWidget(), FText::GetEmpty(), MultiBlock->GetSearchable())
```

<a id="sym-1555975"></a>

## FDropPreviewBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.cpp, строка 33 · function

```
TSharedRef<class IMultiBlockBaseWidget> FDropPreviewBlock::ConstructWidget() const
```

AST · строки 33–43

```
35 Возвращает SNew( SCustomToolbarPreviewWidget ) .Visibility( EVisibility::Hidden ) .Content() [ ActualWidget->AsWidget() ]
```

<a id="sym-1555976"></a>

## SCustomToolbarPreviewWidget::SLATE_BEGIN_ARGS

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 15 · function

```
SCustomToolbarPreviewWidget::SLATE_BEGIN_ARGS(SCustomToolbarPreviewWidget)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1555977"></a>

## SCustomToolbarPreviewWidget::SLATE_DEFAULT_SLOT

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 16 · prototype

```
SCustomToolbarPreviewWidget::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1555978"></a>

## SCustomToolbarPreviewWidget::BuildMultiBlockWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 21 · prototype

```
void SCustomToolbarPreviewWidget::BuildMultiBlockWidget(const ISlateStyle * StyleSet,const FName & StyleName)
```

[Разбор связанной реализации](symbols-1556.md#sym-1555974)

<a id="sym-1555979"></a>

## FDropPreviewBlock::FDropPreviewBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 35 · function

```
FDropPreviewBlock::FDropPreviewBlock(TSharedRef<const FMultiBlock> InActualBlock,TSharedRef<IMultiBlockBaseWidget> InActualWidget)
```

AST · строки 35–40

```
36 Инициализирует — : FMultiBlock( NULL, NULL ) , ActualBlock( InActualBlock ) , ActualWidget( InActualWidget )
39 Пустое тело функции.
```

<a id="sym-1555980"></a>

## FDropPreviewBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 43 · prototype

```
TSharedRef<class IMultiBlockBaseWidget> FDropPreviewBlock::ConstructWidget() const
```

[Разбор связанной реализации](symbols-1556.md#sym-1555975)

Комментарий исходника

```
FMultiBlock interface
```

<a id="sym-1555981"></a>

## FDropPreviewBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 44 · function

```
bool FDropPreviewBlock::HasIcon() const
```

AST · строки 44–44

```
44 Возвращает GetActualBlock()->HasIcon()
```

<a id="sym-1555982"></a>

## FDropPreviewBlock::GetActualBlock

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxCustomization.h, строка 46 · function

```
TSharedRef<const FMultiBlock> FDropPreviewBlock::GetActualBlock() const
```

Возвращает результат ActualBlock.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает ActualBlock.ToSharedRef()
```

<a id="sym-1555983"></a>

## FExtensionBase::~FExtensionBase

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 29 · function

```
FExtensionBase::~FExtensionBase()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1555984"></a>

## FExtensionBase::GetType

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 34 · prototype

```
EExtensionType::Type FExtensionBase::GetType() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1555985"></a>

## FMenuBarExtension::GetType

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 55 · function

```
EExtensionType::Type FMenuBarExtension::GetType() const
```

AST · строки 55–58

```
57 Возвращает EExtensionType::MenuBar
```

<a id="sym-1555986"></a>

## FMenuExtension::GetType

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 72 · function

```
EExtensionType::Type FMenuExtension::GetType() const
```

AST · строки 72–75

```
74 Возвращает EExtensionType::Menu
```

<a id="sym-1555987"></a>

## FToolBarExtension::GetType

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 89 · function

```
EExtensionType::Type FToolBarExtension::GetType() const
```

AST · строки 89–92

```
91 Возвращает EExtensionType::ToolBar
```

<a id="sym-1555988"></a>

## FExtender::AddMenuBarExtension

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 100 · function

```
TSharedRef<const FExtensionBase> FExtender::AddMenuBarExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuBarExtensionDelegate & MenuBarExtensionDelegate)
```

AST · строки 100–110

```
102 Объявляет — TSharedRef< FMenuBarExtension > MenuBarExtension( new FMenuBarExtension );
103 Записывает в MenuBarExtension->Hook значение ExtensionHook
104 Записывает в MenuBarExtension->HookPosition значение HookPosition
105 Записывает в MenuBarExtension->CommandList значение CommandList
106 Записывает в MenuBarExtension->MenuBarExtensionDelegate значение MenuBarExtensionDelegate
107 Вызывает Extensions.Add( MenuBarExtension )
109 Возвращает MenuBarExtension
```

<a id="sym-1555989"></a>

## FExtender::AddMenuExtension

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 113 · function

```
TSharedRef<const FExtensionBase> FExtender::AddMenuExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FMenuExtensionDelegate & MenuExtensionDelegate)
```

AST · строки 113–123

```
115 Объявляет — TSharedRef< FMenuExtension > MenuExtension( new FMenuExtension );
116 Записывает в MenuExtension->Hook значение ExtensionHook
117 Записывает в MenuExtension->HookPosition значение HookPosition
118 Записывает в MenuExtension->CommandList значение CommandList
119 Записывает в MenuExtension->MenuExtensionDelegate значение MenuExtensionDelegate
120 Вызывает Extensions.Add( MenuExtension )
122 Возвращает MenuExtension
```

<a id="sym-1555990"></a>

## FExtender::AddToolBarExtension

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 126 · function

```
TSharedRef<const FExtensionBase> FExtender::AddToolBarExtension(FName ExtensionHook,EExtensionHook::Position HookPosition,const TSharedPtr<FUICommandList> & CommandList,const FToolBarExtensionDelegate & ToolBarExtensionDelegate)
```

AST · строки 126–136

```
128 Объявляет — TSharedRef< FToolBarExtension > ToolBarExtension( new FToolBarExtension );
129 Записывает в ToolBarExtension->Hook значение ExtensionHook
130 Записывает в ToolBarExtension->HookPosition значение HookPosition
131 Записывает в ToolBarExtension->CommandList значение CommandList
132 Записывает в ToolBarExtension->ToolBarExtensionDelegate значение ToolBarExtensionDelegate
133 Вызывает Extensions.Add( ToolBarExtension )
135 Возвращает ToolBarExtension
```

<a id="sym-1555991"></a>

## FExtender::RemoveExtension

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 139 · function

```
void FExtender::RemoveExtension(const TSharedRef<const FExtensionBase> & Extension)
```

Передаёт управление Extensions.Remove с аргументами  Extension . Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Extensions.Remove( Extension )
```

<a id="sym-1555992"></a>

## FExtender::Apply

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 145 · function

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FMenuBarBuilder & MenuBarBuilder) const
```

AST · строки 145–170

```
147 Цикл — for( auto ExtensionIt( Extensions.CreateConstIterator() ); ExtensionIt; ++ExtensionIt )
149   Объявляет — const auto& Extension = *ExtensionIt;
150   Если ( Extension->GetType() == EExtensionType::MenuBar && Extension->Hook == ExtensionHook && Extension->HookPosition == HookPosition )
152     Объявляет — const auto& MenuBarExtension = StaticCastSharedPtr< const FMenuBarExtension >( Extension );
154     Если ( Extension->CommandList.IsValid() )
157       Вызывает MenuBarBuilder.PushCommandList( Extension->CommandList.ToSharedRef() )
161     Вызывает MenuBarExtension->MenuBarExtensionDelegate.ExecuteIfBound( MenuBarBuilder )
163     Если ( Extension->CommandList.IsValid() )
166       Вызывает MenuBarBuilder.PopCommandList()
```

<a id="sym-1555993"></a>

## FExtender::Apply

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 173 · function

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FMenuBuilder & MenuBuilder) const
```

AST · строки 173–198

```
175 Цикл — for( auto ExtensionIt( Extensions.CreateConstIterator() ); ExtensionIt; ++ExtensionIt )
177   Объявляет — const auto& Extension = *ExtensionIt;
178   Если ( Extension->GetType() == EExtensionType::Menu && Extension->Hook == ExtensionHook && Extension->HookPosition == HookPosition )
180     Объявляет — const auto& MenuExtension = StaticCastSharedPtr< const FMenuExtension >( Extension );
182     Если ( Extension->CommandList.IsValid() )
185       Вызывает MenuBuilder.PushCommandList( Extension->CommandList.ToSharedRef() )
189     Вызывает MenuExtension->MenuExtensionDelegate.ExecuteIfBound( MenuBuilder )
191     Если ( Extension->CommandList.IsValid() )
194       Вызывает MenuBuilder.PopCommandList()
```

<a id="sym-1555994"></a>

## FExtender::Apply

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 201 · function

```
void FExtender::Apply(FName ExtensionHook,EExtensionHook::Position HookPosition,FToolBarBuilder & ToolBarBuilder) const
```

AST · строки 201–226

```
203 Цикл — for( auto ExtensionIt( Extensions.CreateConstIterator() ); ExtensionIt; ++ExtensionIt )
205   Объявляет — const auto& Extension = *ExtensionIt;
206   Если ( Extension->GetType() == EExtensionType::ToolBar && Extension->Hook == ExtensionHook && Extension->HookPosition == HookPosition )
208     Объявляет — const auto& ToolBarExtension = StaticCastSharedPtr< const FToolBarExtension >( Extension );
210     Если ( Extension->CommandList.IsValid() )
213       Вызывает ToolBarBuilder.PushCommandList( Extension->CommandList.ToSharedRef() )
217     Вызывает ToolBarExtension->ToolBarExtensionDelegate.ExecuteIfBound( ToolBarBuilder )
219     Если ( Extension->CommandList.IsValid() )
222       Вызывает ToolBarBuilder.PopCommandList()
```

<a id="sym-1555995"></a>

## FExtender::Combine

Source/Runtime/Slate/Private/Framework/MultiBox/MultiBoxExtender.cpp, строка 229 · function

```
TSharedRef<FExtender> FExtender::Combine(const TArray<TSharedPtr<FExtender>> & Extenders)
```

AST · строки 229–237

```
231 Объявляет — TSharedRef<FExtender> OutExtender = MakeShared<FExtender>();
232 Цикл — for (int32 i = 0; i < Extenders.Num(); ++i)
234   Вызывает OutExtender->Extensions.Append(Extenders[i]->Extensions)
236 Возвращает OutExtender
```

<a id="sym-1555996"></a>

## FButtonRowBlock::FButtonRowBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 13 · function

```
FButtonRowBlock::FButtonRowBlock(const TSharedPtr<const FUICommandInfo> InCommand,TSharedPtr<const FUICommandList> InCommandList,const TAttribute<FText> & InLabelOverride,const TAttribute<FText> & InToolTipOverride,const FSlateIcon & InIconOverride)
```

AST · строки 13–19

```
14 Инициализирует — : FMultiBlock( InCommand, InCommandList, NAME_None, EMultiBlockType::ButtonRow ) , LabelOverride( InLabelOverride ) , ToolTipOverride( InToolTipOverride ) , IconOverride( InIconOverride )
18 Пустое тело функции.
```

<a id="sym-1555997"></a>

## FButtonRowBlock::FButtonRowBlock

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 21 · function

```
FButtonRowBlock::FButtonRowBlock(const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FSlateIcon & InIcon,const FUIAction & UIAction,const EUserInterfaceActionType InUserInterfaceActionType)
```

AST · строки 21–29

```
22 Инициализирует — : FMultiBlock( UIAction, NAME_None, EMultiBlockType::ButtonRow ) , LabelOverride( InLabel ) , ToolTipOverride( InToolTip ) , IconOverride( InIcon ) , UserInterfaceActionTypeOverride( InUserInterfaceActionType )
27 Пустое тело функции.
```

<a id="sym-1555998"></a>

## FButtonRowBlock::HasIcon

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 31 · function

```
bool FButtonRowBlock::HasIcon() const
```

AST · строки 31–43

```
33 Объявляет — const FSlateIcon& ActualIcon = !IconOverride.IsSet() && GetAction().IsValid() ? GetAction()->GetIcon() : IconOverride;
35 Если (ActualIcon.IsSet())
37   Объявляет — const FSlateBrush* IconBrush = ActualIcon.GetIcon();
39   Возвращает IconBrush->GetResourceName() != NAME_None
42 Возвращает false
```

<a id="sym-1555999"></a>

## FButtonRowBlock::ConstructWidget

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 50 · function

```
TSharedRef<class IMultiBlockBaseWidget> FButtonRowBlock::ConstructWidget() const
```

AST · строки 50–54

```
52 Возвращает SNew( SButtonRowBlock ) .Cursor(EMouseCursor::Default)
```

<a id="sym-1556000"></a>

## SButtonRowBlock::Construct

Source/Runtime/Slate/Private/Framework/MultiBox/SButtonRowBlock.cpp, строка 63 · function

```
void SButtonRowBlock::Construct(const FArguments & InArgs)
```

AST · строки 63–66

```
65 Вызывает this->SetForegroundColor( TAttribute<FSlateColor>::Create( TAttribute<FSlateColor>::FGetter::CreateRaw( this, &SButtonRowBlock::InvertOnHover ) ) )
```

