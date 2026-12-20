# Записи 1136001–1137000

[По модулям](README.md) · [Предыдущий том](symbols-1136.md) · [Следующий том](symbols-1138.md)

<a id="sym-1136001"></a>

## FWorkflowTabFactory::GetTabSpawnerIcon

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabFactory.cpp, строка 182 · function

```
const FSlateIcon & FWorkflowTabFactory::GetTabSpawnerIcon(const FWorkflowTabSpawnInfo & Info) const
```

Границы Ctags · строки 182–185

```
184 Возвращает TabIcon
```

<a id="sym-1136002"></a>

## FWorkflowTabFactory::CreateViewMenuEntry

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabFactory.cpp, строка 187 · function

```
void FWorkflowTabFactory::CreateViewMenuEntry(FMenuBuilder & MenuBuilder,const FUIAction & Action) const
```

AST · строки 187–190

```
189 Вызывает MenuBuilder.AddMenuEntry(ViewMenuDescription, ViewMenuTooltip, FSlateIcon(), Action)
```

<a id="sym-1136003"></a>

## FDocumentTabFactory::FDocumentTabFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabFactory.cpp, строка 195 · function

```
FDocumentTabFactory::FDocumentTabFactory(FName InIdentifier,TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 195–198

```
195 Инициализирует — : FWorkflowTabFactory(InIdentifier, InHostingApp)
197 Записывает в TabRole значение ETabRole::DocumentTab
```

<a id="sym-1136004"></a>

## FDocumentTabFactory::CreateTabHistoryNode

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabFactory.cpp, строка 200 · function

```
TSharedRef<FGenericTabHistory> FDocumentTabFactory::CreateTabHistoryNode(TSharedPtr<FTabPayload> Payload)
```

AST · строки 200–203

```
202 Возвращает MakeShareable(new FGenericTabHistory(SharedThis(this), Payload))
```

<a id="sym-1136005"></a>

## FTabInfo::FTabInfo

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 24 · function

```
FTabInfo::FTabInfo(const TSharedRef<SDockTab> & InTab,const TSharedPtr<FDocumentTabFactory> & InSpawner,const TSharedPtr<class FDocumentTracker> & InTracker)
```

AST · строки 24–28

```
25 Инициализирует — : Tab(InTab) , WeakTracker(InTracker)
27 Пустое тело функции.
```

<a id="sym-1136006"></a>

## FTabInfo::PayloadMatches

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 30 · function

```
bool FTabInfo::PayloadMatches(const TSharedPtr<FTabPayload> TestPayload) const
```

AST · строки 30–33

```
32 Возвращает PayloadMatches(GetPayload(), TestPayload)
```

<a id="sym-1136007"></a>

## FTabInfo::PayloadMatches

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 35 · function

```
bool FTabInfo::PayloadMatches(TSharedPtr<FTabPayload> A,TSharedPtr<FTabPayload> B)
```

AST · строки 35–49

```
37 Если (A.IsValid() && B.IsValid())
39   Возвращает A->IsEqual(B.ToSharedRef())
41 Иначе
41   Если (!B.IsValid() && !A.IsValid())
43     Возвращает true
45   Иначе
47     Возвращает false
```

<a id="sym-1136008"></a>

## FTabInfo::AddTabHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 51 · function

```
void FTabInfo::AddTabHistory(TSharedPtr<struct FGenericTabHistory> InHistoryNode,bool bInSaveHistory)
```

AST · строки 51–78

```
53 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
55 Если (Tracker.IsValid())
57   Если (Tracker->CurrentHistoryIndex == Tracker->History.Num() - 1)
60     Если (Tracker->History.Num() == WorkflowTabManagerHelpers::MaxHistoryEntries)
64       Вызывает Tracker->History.RemoveAt(0)
67   Иначе
70     Вызывает Tracker->History.RemoveAt(Tracker->CurrentHistoryIndex + 1, Tracker->History.Num() - (Tracker->CurrentHistoryIndex + 1), EAllowShrinking::Yes)
73   Вызывает Tracker->History.Add(InHistoryNode)
74   Записывает в Tracker->CurrentHistoryIndex значение Tracker->History.Num() - 1
76   Вызывает SetCurrentHistory(InHistoryNode, bInSaveHistory, false)
```

<a id="sym-1136009"></a>

## FTabInfo::GetCurrentHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 80 · function

```
TSharedPtr<struct FGenericTabHistory> FTabInfo::GetCurrentHistory() const
```

AST · строки 80–83

```
82 Возвращает CurrentHistory
```

<a id="sym-1136010"></a>

## FTabInfo::SetCurrentHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 85 · function

```
void FTabInfo::SetCurrentHistory(TSharedPtr<FGenericTabHistory> NewHistory,bool bInSaveHistory,bool bShouldRestore)
```

AST · строки 85–118

```
87 Объявляет — bool bPayloadMatches = false;
89 Если (CurrentHistory.IsValid() && NewHistory.IsValid())
91   Если (bInSaveHistory)
93     Вызывает CurrentHistory->SaveHistory()
96   Записывает в bPayloadMatches значение PayloadMatches(CurrentHistory->GetPayload(), NewHistory->GetPayload())
98 Записывает в CurrentHistory значение NewHistory
100 Если (CurrentHistory.IsValid())
102   Вызывает CurrentHistory->BindToTab(AsShared())
105   Вызывает CurrentHistory->EvokeHistory(AsShared(), bPayloadMatches)
106   Если (bShouldRestore)
108     Вызывает CurrentHistory->RestoreHistory()
110   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = CurrentHistory->GetFactory().Pin();
111   Если (Factory.IsValid())
114     Вызывает Factory->OnTabActivated(Tab.Pin())
```

<a id="sym-1136011"></a>

## FTabInfo::OnGoForwardInHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 120 · function

```
FReply FTabInfo::OnGoForwardInHistory()
```

AST · строки 120–138

```
122 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
124 Если (Tracker.IsValid())
126   Объявляет — int32 NextHistoryIndex = Tracker->CurrentHistoryIndex;
127   Цикл с условием — while (NextHistoryIndex < Tracker->History.Num() - 1)
129     Операция — ++NextHistoryIndex
131     Если (Tracker->NavigateToTabHistory(NextHistoryIndex))
133       Выходит из ближайшего цикла или switch — break;
137 Возвращает FReply::Handled()
```

<a id="sym-1136012"></a>

## FTabInfo::OnGoBackInHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 140 · function

```
FReply FTabInfo::OnGoBackInHistory()
```

AST · строки 140–158

```
142 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
144 Если (Tracker.IsValid())
146   Объявляет — int32 PreviousHistoryIndex = Tracker->CurrentHistoryIndex;
147   Цикл с условием — while (PreviousHistoryIndex > 0)
149     Операция — --PreviousHistoryIndex
151     Если (Tracker->NavigateToTabHistory(PreviousHistoryIndex))
153       Выходит из ближайшего цикла или switch — break;
157 Возвращает FReply::Handled()
```

<a id="sym-1136013"></a>

## FTabInfo::JumpToNearestValidHistoryData

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 160 · function

```
void FTabInfo::JumpToNearestValidHistoryData()
```

AST · строки 160–170

```
163 Если (!CurrentHistory.IsValid() || !CurrentHistory->IsHistoryValid())
165   Если (Tab.IsValid())
167     Вызывает Tab.Pin()->RequestCloseTab()
```

<a id="sym-1136014"></a>

## FTabInfo::GetFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 172 · function

```
TWeakPtr<FDocumentTabFactory> FTabInfo::GetFactory() const
```

AST · строки 172–179

```
174 Если (CurrentHistory.IsValid())
176   Возвращает CurrentHistory->GetFactory()
178 Возвращает nullptr
```

<a id="sym-1136015"></a>

## FTabInfo::GetPayload

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 181 · function

```
TSharedPtr<FTabPayload> FTabInfo::GetPayload() const
```

AST · строки 181–188

```
183 Если (CurrentHistory.IsValid())
185   Возвращает CurrentHistory->GetPayload()
187 Возвращает nullptr
```

<a id="sym-1136016"></a>

## FTabInfo::GoToHistoryIndex

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 190 · function

```
void FTabInfo::GoToHistoryIndex(int32 InHistoryIdx)
```

AST · строки 190–197

```
192 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
193 Если (Tracker.IsValid())
195   Вызывает Tracker->NavigateToTabHistory(InHistoryIdx)
```

<a id="sym-1136017"></a>

## FTabInfo::CreateHistoryMenu

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 199 · function

```
TSharedRef<SWidget> FTabInfo::CreateHistoryMenu(bool bInBackHistory) const
```

AST · строки 199–246

```
201 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
202 Если (!Tracker.IsValid())
204   Возвращает SNullWidget::NullWidget
207 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
208 Если (bInBackHistory)
210   Объявляет — int32 HistoryIdx = Tracker->CurrentHistoryIndex - 1;
211   Цикл с условием — while( HistoryIdx >= 0 )
213     Объявляет — TSharedPtr<FGenericTabHistory> HistoryItem = Tracker->History[HistoryIdx];
214     Если (HistoryItem->IsHistoryValid())
216       Вызывает MenuBuilder.AddMenuEntry(HistoryItem->GetHistoryTitle().Get(), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<FTabInfo*>(this), &FTabInfo::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
223     Операция — --HistoryIdx
226 Иначе
228   Объявляет — int32 HistoryIdx = Tracker->CurrentHistoryIndex + 1;
229   Цикл с условием — while( HistoryIdx < Tracker->History.Num() )
231     Объявляет — TSharedPtr<FGenericTabHistory> HistoryItem = Tracker->History[HistoryIdx];
232     Если (HistoryItem->IsHistoryValid())
234       Вызывает MenuBuilder.AddMenuEntry(HistoryItem->GetHistoryTitle().Get(), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(const_cast<FTabInfo*>(this), &FTabInfo::GoToHistoryIndex, HistoryIdx) ), NAME_None, EUserInterfaceActionType::Button)
241     Операция — ++HistoryIdx
245 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1136018"></a>

## FTabInfo::CanStepBackwardInHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 248 · function

```
bool FTabInfo::CanStepBackwardInHistory() const
```

AST · строки 248–267

```
250 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
251 Если (!Tracker.IsValid())
253   Возвращает false
256 Объявляет — int32 HistoryIdx = Tracker->CurrentHistoryIndex - 1;
257 Цикл с условием — while( HistoryIdx >= 0 )
259   Если (Tracker->History[HistoryIdx]->IsHistoryValid())
261     Возвращает true
264   Операция — --HistoryIdx
266 Возвращает false
```

<a id="sym-1136019"></a>

## FTabInfo::CanStepForwardInHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 269 · function

```
bool FTabInfo::CanStepForwardInHistory() const
```

AST · строки 269–288

```
271 Объявляет — TSharedPtr<FDocumentTracker> Tracker = WeakTracker.Pin();
272 Если (!Tracker.IsValid())
274   Возвращает false
277 Объявляет — int32 HistoryIdx = Tracker->CurrentHistoryIndex + 1;
278 Цикл с условием — while( HistoryIdx < Tracker->History.Num() )
280   Если (Tracker->History[HistoryIdx]->IsHistoryValid())
282     Возвращает true
285   Операция — ++HistoryIdx
287 Возвращает false
```

<a id="sym-1136020"></a>

## FTabInfo::OnMouseDownHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 290 · function

```
FReply FTabInfo::OnMouseDownHistory(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,TWeakPtr<SMenuAnchor> InMenuAnchor)
```

AST · строки 290–299

```
292 Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && InMenuAnchor.IsValid())
294   Вызывает InMenuAnchor.Pin()->SetIsOpen(true)
295   Возвращает FReply::Handled()
298 Возвращает FReply::Unhandled()
```

<a id="sym-1136021"></a>

## FTabInfo::CreateHistoryNavigationWidget

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 301 · function

```
TSharedRef<SWidget> FTabInfo::CreateHistoryNavigationWidget()
```

AST · строки 301–363

```
303 Если (!HistoryNavigationWidget.IsValid())
305   Объявляет — const TSharedRef<SMenuAnchor> BackMenuAnchorPtr = SNew(SMenuAnchor) .Placement( MenuPlacement_BelowAnchor ) .OnGetMenuContent( this, &FTabInfo::CreateHistoryMenu, true ) [ SNew(SButton) .OnClicked( this, &FTabInfo::OnGoBackInHistory ) .ButtonStyle( FAppStyle::Get(), "GraphBreadcrumbButton" ) .IsEnabled(this, &FTabInfo::CanStepBackwardInHistory) .ToolTipText(NSLOCTEXT("WorkflowNavigationBrowser", "Backward_Tooltip", "Step backward in the tab history. Right click to see full history.")) [ SNew(SImage) .Image( FAppStyle::GetBrush("GraphBreadcrumb.BrowseBack") ) ] ];
321   Объявляет — const TSharedRef<SMenuAnchor> FwdMenuAnchorPtr = SNew(SMenuAnchor) .Placement( MenuPlacement_BelowAnchor ) .OnGetMenuContent( this, &FTabInfo::CreateHistoryMenu, false ) [ SNew(SButton) .OnClicked( this, &FTabInfo::OnGoForwardInHistory ) .ButtonStyle( FAppStyle::Get(), "GraphBreadcrumbButton" ) .IsEnabled(this, &FTabInfo::CanStepForwardInHistory) .ToolTipText(NSLOCTEXT("WorkflowNavigationBrowser", "Forward_Tooltip", "Step forward in the tab history. Right click to see full history.")) [ SNew(SImage) .Image( FAppStyle::GetBrush("GraphBreadcrumb.BrowseForward") ) ] ];
337   Записывает в HistoryNavigationWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &FTabInfo::OnMouseDownHistory, BackMenuAnchorPtr.ToWeakPtr()) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ BackMenuAnchorPtr ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .OnMouseButtonDown(this, &FTabInfo::OnMouseDownHistory, FwdMenuAnchorPtr.ToWeakPtr()) .BorderImage( FAppStyle::GetBrush("NoBorder") ) [ FwdMenuAnchorPtr ] ]
362 Возвращает HistoryNavigationWidget.ToSharedRef()
```

<a id="sym-1136022"></a>

## FWorkflowAllowedTabSet::GetFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 369 · function

```
TSharedPtr<class FWorkflowTabFactory> FWorkflowAllowedTabSet::GetFactory(FName FactoryID) const
```

Возвращает результат Factories.FindRef с аргументами FactoryID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает Factories.FindRef(FactoryID)
```

<a id="sym-1136023"></a>

## FWorkflowAllowedTabSet::RegisterFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 375 · function

```
void FWorkflowAllowedTabSet::RegisterFactory(TSharedPtr<class FWorkflowTabFactory> Factory)
```

AST · строки 375–380

```
377 Объявляет — FName NewIdentifier = Factory->GetIdentifier();
378 Вызывает check(!Factories.Contains(NewIdentifier))
379 Вызывает Factories.Add(NewIdentifier, Factory)
```

<a id="sym-1136024"></a>

## FWorkflowAllowedTabSet::UnregisterFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 382 · function

```
void FWorkflowAllowedTabSet::UnregisterFactory(FName FactoryID)
```

AST · строки 382–386

```
384 Объявляет — int32 Removed = Factories.Remove(FactoryID);
385 Вызывает check(Removed != 0)
```

<a id="sym-1136025"></a>

## FWorkflowAllowedTabSet::MergeInSet

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 389 · function

```
void FWorkflowAllowedTabSet::MergeInSet(const FWorkflowAllowedTabSet & OtherSet)
```

Передаёт управление Factories.Append с аргументами OtherSet.Factories. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает Factories.Append(OtherSet.Factories)
```

<a id="sym-1136026"></a>

## FWorkflowAllowedTabSet::Clear

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 395 · function

```
void FWorkflowAllowedTabSet::Clear()
```

Передаёт управление Factories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 395–398

```
397 Вызывает Factories.Empty()
```

<a id="sym-1136027"></a>

## FWorkflowAllowedTabSet::CreateIterator

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 400 · function

```
TMap<FName,TSharedPtr<class FWorkflowTabFactory>>::TIterator FWorkflowAllowedTabSet::CreateIterator()
```

Возвращает результат Factories.CreateIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает Factories.CreateIterator()
```

<a id="sym-1136028"></a>

## FWorkflowAllowedTabSet::CreateConstIterator

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 405 · function

```
TMap<FName,TSharedPtr<class FWorkflowTabFactory>>::TConstIterator FWorkflowAllowedTabSet::CreateConstIterator() const
```

Возвращает результат Factories.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает Factories.CreateConstIterator()
```

<a id="sym-1136029"></a>

## FDocumentTracker::ClearDocumentFactories

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 413 · function

```
void FDocumentTracker::ClearDocumentFactories()
```

Передаёт управление PotentialTabFactories.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает PotentialTabFactories.Empty()
```

<a id="sym-1136030"></a>

## FDocumentTracker::RegisterDocumentFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 418 · function

```
void FDocumentTracker::RegisterDocumentFactory(TSharedPtr<class FDocumentTabFactory> Factory)
```

AST · строки 418–423

```
420 Объявляет — FName NewIdentifier = Factory->GetIdentifier();
421 Вызывает check(!PotentialTabFactories.Contains(NewIdentifier))
422 Вызывает PotentialTabFactories.Add(NewIdentifier, Factory)
```

<a id="sym-1136031"></a>

## FDocumentTracker::FDocumentTracker

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 425 · function

```
FDocumentTracker::FDocumentTracker(FName InDefaultDocumentId)
```

AST · строки 425–433

```
426 Инициализирует — : DefaultDocumentId(InDefaultDocumentId)
429 Записывает в OnActiveTabChangedDelegateHandle значение FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe( FOnActiveTabChanged::FDelegate::CreateRaw( this, &FDocumentTracker::OnActiveTabChanged ) )
430 Записывает в TabForegroundedDelegateHandle значение FGlobalTabmanager::Get()->OnTabForegrounded_Subscribe(FOnActiveTabChanged::FDelegate::CreateRaw(this, &FDocumentTracker::OnTabForegrounded))
432 Записывает в CurrentHistoryIndex значение INDEX_NONE
```

<a id="sym-1136032"></a>

## FDocumentTracker::~FDocumentTracker

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 435 · function

```
FDocumentTracker::~FDocumentTracker()
```

AST · строки 435–439

```
437 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Unsubscribe(OnActiveTabChangedDelegateHandle)
438 Вызывает FGlobalTabmanager::Get()->OnTabForegrounded_Unsubscribe(TabForegroundedDelegateHandle)
```

<a id="sym-1136033"></a>

## FDocumentTracker::OnActiveTabChanged

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 442 · function

```
void FDocumentTracker::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 442–459

```
444 Объявляет — FTabList& List = GetSpawnedList();
445 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
448   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = (*ListIt)->GetFactory().Pin();
449   Если (ensure(Factory.IsValid()))
451     Объявляет — TSharedPtr<SDockTab> Tab = (*ListIt)->GetTab().Pin();
452     Если (Tab == NewlyActivated)
454       Записывает в WeakLastEditedTabInfo значение *ListIt
455       Вызывает Factory->OnTabActivated(Tab)
```

<a id="sym-1136034"></a>

## FDocumentTracker::OnTabForegrounded

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 461 · function

```
void FDocumentTracker::OnTabForegrounded(TSharedPtr<SDockTab> ForegroundedTab,TSharedPtr<SDockTab> BackgroundedTab)
```

AST · строки 461–511

```
463 Объявляет — TSharedPtr<FTabInfo> NewTabInfo;
464 Объявляет — TSharedPtr<SDockTab> OwnedForeground, OwnedBackground;
465 Объявляет — TSharedPtr<FDocumentTabFactory> ForegroundFactory, BackgroundFactory;
467 Объявляет — FTabList& List = GetSpawnedList();
468 Перебор — for ( const TSharedPtr<FTabInfo>& TabInfo : List )
471   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = TabInfo->GetFactory().Pin();
472   Если ( ensure(Factory.IsValid()) )
474     Объявляет — TSharedPtr<SDockTab> Tab = TabInfo->GetTab().Pin();
475     Если ( Tab == ForegroundedTab )
477       Записывает в NewTabInfo значение TabInfo
478       Записывает в OwnedForeground значение Tab
479       Записывает в ForegroundFactory значение Factory
481     Иначе
481       Если ( Tab == BackgroundedTab )
483         Записывает в OwnedBackground значение Tab
484         Записывает в BackgroundFactory значение Factory
489 Если ( OwnedBackground.IsValid() )
491   Вызывает BackgroundFactory->OnTabBackgrounded(OwnedBackground)
494 Если ( OwnedForeground.IsValid() )
496   Вызывает ForegroundFactory->OnTabForegrounded(OwnedForeground)
499 Объявляет — TSharedPtr<FGenericTabHistory> CurrentTabHistory = GetCurrentTabHistory();
500 Объявляет — TSharedPtr<FGenericTabHistory> NewTabHistory;
501 Если (NewTabInfo.IsValid())
503   Записывает в NewTabHistory значение NewTabInfo->GetCurrentHistory()
506 Если ( ForegroundFactory.IsValid() && NewTabHistory.IsValid() && NewTabHistory->IsHistoryValid() && NewTabHistory != CurrentTabHistory )
509   Вызывает NewTabInfo->AddTabHistory(ForegroundFactory->CreateTabHistoryNode(NewTabInfo->GetPayload()), true)
```

<a id="sym-1136035"></a>

## FDocumentTracker::GetSpawnedList

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 513 · function

```
FDocumentTracker::FTabList & FDocumentTracker::GetSpawnedList()
```

Границы Ctags · строки 513–529

```
517 Объявляет — struct { bool operator()(const TSharedPtr<FTabInfo>& RemovalCandidate) const { return !RemovalCandidate->GetTab().IsValid(); } } CullClosedTabs;
525 Вызывает SpawnedTabs.RemoveAll( CullClosedTabs )
528 Возвращает SpawnedTabs
```

<a id="sym-1136036"></a>

## FDocumentTracker::GetSpawnedList::__anonebeaefc70108::operator ()

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 519 · function

```
bool FDocumentTracker::GetSpawnedList::__anonebeaefc70108::operator ()(const TSharedPtr<FTabInfo> & RemovalCandidate) const
```

AST · строки 519–522

```
521 Возвращает !RemovalCandidate->GetTab().IsValid()
```

<a id="sym-1136037"></a>

## FDocumentTracker::GetLastEditedTabInfo

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 531 · function

```
TSharedPtr<FTabInfo> FDocumentTracker::GetLastEditedTabInfo()
```

AST · строки 531–541

```
533 Объявляет — TSharedPtr<FTabInfo> LastEditedTabInfo = WeakLastEditedTabInfo.Pin();
534 Если (!LastEditedTabInfo.IsValid() || !LastEditedTabInfo->GetTab().IsValid())
537   Записывает в WeakLastEditedTabInfo значение nullptr
538   Возвращает nullptr
540 Возвращает LastEditedTabInfo
```

<a id="sym-1136038"></a>

## FDocumentTracker::Initialize

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 543 · function

```
void FDocumentTracker::Initialize(TSharedPtr<FAssetEditorToolkit> InHostingApp)
```

AST · строки 543–547

```
545 Вызывает check(!HostingAppPtr.IsValid())
546 Записывает в HostingAppPtr значение InHostingApp
```

<a id="sym-1136039"></a>

## FDocumentTracker::SetTabManager

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 549 · function

```
void FDocumentTracker::SetTabManager(const TSharedRef<FTabManager> & InTabManager)
```

Выполняет присваивание TabManager из InTabManager. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 549–552

```
551 Записывает в TabManager значение InTabManager
```

<a id="sym-1136040"></a>

## FDocumentTracker::OpenDocument

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 554 · function

```
TSharedPtr<SDockTab> FDocumentTracker::OpenDocument(TSharedPtr<FTabPayload> InPayload,EOpenDocumentCause InOpenCause)
```

AST · строки 554–615

```
557 Если (FSlateApplication::Get().GetModifierKeys().IsControlDown() && InOpenCause != SpawnManagedDocument)
559   Записывает в InOpenCause значение FDocumentTracker::ForceOpenNewDocument
562 Если (InOpenCause == CreateHistoryEvent)
565   Записывает в InOpenCause значение FDocumentTracker::OpenNewDocument
568 Если (InOpenCause == NavigatingCurrentDocument || InOpenCause == QuickNavigateCurrentDocument || InOpenCause == NavigateBackwards || InOpenCause == NavigateForwards)
570   Возвращает NavigateCurrentTab(InPayload, InOpenCause)
574 Объявляет — TSharedPtr<FDocumentTabFactory> Factory = FindSupportingFactory(InPayload.ToSharedRef());
575 Если (!Factory.IsValid())
577   Возвращает nullptr
580 Если (InOpenCause == OpenNewDocument || InOpenCause == RestorePreviousDocument || InOpenCause == SpawnManagedDocument)
583   Объявляет — TSharedPtr<FTabInfo> LastEditedTabInfo = GetLastEditedTabInfo();
584   Если (LastEditedTabInfo.IsValid() && LastEditedTabInfo->PayloadMatches(InPayload))
586     Объявляет — TSharedPtr<SDockTab> Tab = LastEditedTabInfo->GetTab().Pin();
587     Если (Tab.IsValid())
589       Вызывает LastEditedTabInfo->AddTabHistory(Factory->CreateTabHistoryNode(InPayload), true)
591       Вызывает Tab->ActivateInParent(ETabActivationCause::SetDirectly)
593     Возвращает Tab
595   Иначе
598     Объявляет — FTabList& List = GetSpawnedList();
599     Перебор — for (const TSharedPtr<FTabInfo>& TabInfo : List)
601       Объявляет — TSharedPtr<SDockTab> Tab = TabInfo->GetTab().Pin();
602       Если (TabInfo->PayloadMatches(InPayload))
605         Вызывает TabInfo->AddTabHistory(Factory->CreateTabHistoryNode(InPayload), true)
606         Вызывает TabManager->DrawAttention(Tab.ToSharedRef())
607         Возвращает Tab
614 Возвращает OpenNewTab(Factory->CreateTabHistoryNode(InPayload), InOpenCause)
```

<a id="sym-1136041"></a>

## FDocumentTracker::FindTabInForeground

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 617 · function

```
TWeakPtr<FTabInfo> FDocumentTracker::FindTabInForeground()
```

AST · строки 617–630

```
620 Объявляет — FTabList& List = GetSpawnedList();
621 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
623   Если ((*ListIt)->GetTab().Pin()->IsForeground())
625     Возвращает *ListIt
629 Возвращает nullptr
```

<a id="sym-1136042"></a>

## FDocumentTracker::NavigateToTabHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 632 · function

```
bool FDocumentTracker::NavigateToTabHistory(int32 InHistoryIdx)
```

AST · строки 632–682

```
634 Если (History.IsValidIndex(InHistoryIdx))
636   Объявляет — TSharedPtr<FGenericTabHistory> NewHistory = History[InHistoryIdx];
637   Если (NewHistory->IsHistoryValid())
639     Записывает в CurrentHistoryIndex значение InHistoryIdx
641     Объявляет — TSharedPtr<FTabInfo> FoundPayloadTab, FoundBoundTab;
642     Объявляет — FTabList& List = GetSpawnedList();
643     Перебор — for (TSharedPtr<FTabInfo>& TabInfo : List)
645       Если (TabInfo->GetCurrentHistory() == NewHistory)
648         Вызывает TabManager->DrawAttention(TabInfo->GetTab().Pin().ToSharedRef())
649         Возвращает true
651       Иначе
651         Если (TabInfo->GetCurrentHistory()->GetBoundTab() == NewHistory->GetBoundTab())
653           Записывает в FoundBoundTab значение TabInfo
655         Иначе
655           Если (TabInfo->PayloadMatches(NewHistory->GetPayload()))
657             Записывает в FoundPayloadTab значение TabInfo
662     Если (!FoundBoundTab.IsValid() && FoundPayloadTab.IsValid())
664       Записывает в FoundBoundTab значение FoundPayloadTab
667     Если (FoundBoundTab.IsValid())
670       Вызывает FoundBoundTab->SetCurrentHistory(NewHistory, true, true)
671       Вызывает TabManager->DrawAttention(FoundBoundTab->GetTab().Pin().ToSharedRef())
672       Возвращает true
676     Вызывает OpenNewTab(NewHistory, EOpenDocumentCause::NavigatingHistory)
677     Возвращает true
681 Возвращает false
```

<a id="sym-1136043"></a>

## FDocumentTracker::GetCurrentTabHistory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 684 · function

```
TSharedPtr<FGenericTabHistory> FDocumentTracker::GetCurrentTabHistory()
```

AST · строки 684–691

```
686 Если (History.IsValidIndex(CurrentHistoryIndex))
688   Возвращает History[CurrentHistoryIndex]
690 Возвращает nullptr
```

<a id="sym-1136044"></a>

## FDocumentTracker::NavigateCurrentTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 693 · function

```
TSharedPtr<SDockTab> FDocumentTracker::NavigateCurrentTab(TSharedPtr<FTabPayload> InPayload,EOpenDocumentCause InNavigateCause)
```

AST · строки 693–751

```
695 Вызывает ensure(InNavigateCause == NavigatingCurrentDocument || InNavigateCause == QuickNavigateCurrentDocument || InNavigateCause == NavigateBackwards || InNavigateCause == NavigateForwards)
697 Объявляет — FTabList& List = GetSpawnedList();
698 Если (List.Num())
701   Объявляет — TSharedPtr<FTabInfo> LastEditedTabInfo = GetLastEditedTabInfo();
702   Если (!LastEditedTabInfo.IsValid())
704     Записывает в WeakLastEditedTabInfo значение FindTabInForeground()
708     Если (!WeakLastEditedTabInfo.IsValid())
710       Записывает в WeakLastEditedTabInfo значение List[0]
711       Вызывает List[0]->GetTab().Pin()->ActivateInParent(ETabActivationCause::SetDirectly)
714     Записывает в LastEditedTabInfo значение GetLastEditedTabInfo()
717   Вызывает check(LastEditedTabInfo.IsValid())
718   Объявляет — TSharedPtr<SDockTab> LastEditedTab = LastEditedTabInfo->GetTab().Pin();
720   Если (InNavigateCause == NavigatingCurrentDocument || InNavigateCause == QuickNavigateCurrentDocument)
722     Объявляет — TSharedPtr<FDocumentTabFactory> Factory = FindSupportingFactory(InPayload.ToSharedRef());
723     Если (Factory.IsValid())
726       Вызывает LastEditedTabInfo->AddTabHistory(Factory->CreateTabHistoryNode(InPayload), InNavigateCause != QuickNavigateCurrentDocument)
728       Вызывает LastEditedTab->ActivateInParent(ETabActivationCause::SetDirectly)
731   Иначе
731     Если (InNavigateCause == NavigateBackwards)
733       Вызывает LastEditedTabInfo->OnGoBackInHistory()
735     Иначе
735       Если (InNavigateCause == NavigateForwards)
737         Вызывает LastEditedTabInfo->OnGoForwardInHistory()
740   Возвращает LastEditedTab
744 Объявляет — TSharedPtr<FDocumentTabFactory> Factory = FindSupportingFactory(InPayload.ToSharedRef());
745 Если (Factory.IsValid())
747   Возвращает OpenNewTab(Factory->CreateTabHistoryNode(InPayload), OpenNewDocument)
750 Возвращает nullptr
```

<a id="sym-1136045"></a>

## FDocumentTracker::OpenNewTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 753 · function

```
TSharedPtr<SDockTab> FDocumentTracker::OpenNewTab(TSharedPtr<FGenericTabHistory> InTabHistory,EOpenDocumentCause InOpenCause)
```

AST · строки 753–798

```
755 Вызывает ensure(InOpenCause == ForceOpenNewDocument || InOpenCause == OpenNewDocument || InOpenCause == RestorePreviousDocument || InOpenCause == NavigatingHistory || InOpenCause == SpawnManagedDocument)
757 Объявляет — TSharedPtr<FDocumentTabFactory> Factory = InTabHistory->GetFactory().Pin();
758 Объявляет — TSharedPtr<SDockTab> NewTab;
760 Если (Factory.IsValid())
762   Объявляет — TSharedPtr<FAssetEditorToolkit> HostingApp = HostingAppPtr.Pin();
763   Объявляет — FWorkflowTabSpawnInfo SpawnInfo;
764   Записывает в SpawnInfo.Payload значение InTabHistory->GetPayload()
766   Записывает в NewTab значение Factory->SpawnBlankTab()
768   Объявляет — TSharedPtr<FTabInfo> NewTabInfo = MakeShareable( new FTabInfo(NewTab.ToSharedRef(), Factory, AsShared()) );
769   Вызывает SpawnedTabs.Add( NewTabInfo )
771   Если (InOpenCause == NavigatingHistory)
774     Вызывает NewTabInfo->SetCurrentHistory(InTabHistory, true, true)
776   Иначе
778     Вызывает NewTabInfo->AddTabHistory(InTabHistory)
781   Объявляет — const FName DocumentId = (DefaultDocumentId != NAME_None) ? DefaultDocumentId : Factory->GetIdentifier();
783   Если (InOpenCause == ForceOpenNewDocument || InOpenCause == OpenNewDocument)
785     Вызывает TabManager->InsertNewDocumentTab( DocumentId, FTabManager::ESearchPreference::RequireClosedTab, NewTab.ToSharedRef() )
787   Иначе
787     Если (InOpenCause == RestorePreviousDocument)
789       Вызывает TabManager->RestoreDocumentTab( DocumentId, FTabManager::ESearchPreference::RequireClosedTab, NewTab.ToSharedRef() )
792       Вызывает History.RemoveAt(0, History.Num() - 1, EAllowShrinking::Yes)
793       Записывает в CurrentHistoryIndex значение History.Num() - 1
797 Возвращает NewTab
```

<a id="sym-1136046"></a>

## FDocumentTracker::CloseTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 800 · function

```
void FDocumentTracker::CloseTab(TSharedPtr<FTabPayload> Payload)
```

AST · строки 800–811

```
802 Объявляет — FTabList List = GetSpawnedList();
803 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
805   Если ((*ListIt)->PayloadMatches(Payload))
807     Объявляет — TSharedPtr<SDockTab> Tab = (*ListIt)->GetTab().Pin();
808     Вызывает Tab->RequestCloseTab()
```

<a id="sym-1136047"></a>

## FDocumentTracker::CleanInvalidTabs

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 813 · function

```
void FDocumentTracker::CleanInvalidTabs()
```

AST · строки 813–820

```
815 Объявляет — FTabList List = GetSpawnedList();
816 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
818   Вызывает (*ListIt)->JumpToNearestValidHistoryData()
```

<a id="sym-1136048"></a>

## FDocumentTracker::FindSupportingFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 823 · function

```
TSharedPtr<FDocumentTabFactory> FDocumentTracker::FindSupportingFactory(TSharedRef<FTabPayload> Payload) const
```

AST · строки 823–836

```
825 Цикл — for (auto FactoryIt = PotentialTabFactories.CreateConstIterator(); FactoryIt; ++FactoryIt)
827   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = FactoryIt.Value();
829   Если (Factory->IsPayloadSupported(Payload) && TabManager->GetTabPermissionList()->PassesFilter(Factory->GetIdentifier()))
831     Возвращает Factory
835 Возвращает TSharedPtr<FDocumentTabFactory>()
```

<a id="sym-1136049"></a>

## FDocumentTracker::FindMatchingTabs

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 839 · function

```
void FDocumentTracker::FindMatchingTabs(TSharedPtr<FTabPayload> Payload,TArray<TSharedPtr<SDockTab>> & Results)
```

AST · строки 839–849

```
841 Объявляет — FTabList& List = GetSpawnedList();
842 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
844   Если ((*ListIt)->PayloadMatches(Payload))
846     Вызывает Results.Add((*ListIt)->GetTab().Pin())
```

<a id="sym-1136050"></a>

## FDocumentTracker::FindAllTabsForFactory

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 852 · function

```
void FDocumentTracker::FindAllTabsForFactory(const TWeakPtr<FDocumentTabFactory> & Factory,TArray<TSharedPtr<SDockTab>> & Results)
```

AST · строки 852–863

```
854 Объявляет — FTabList& List = GetSpawnedList();
855 Цикл — for (auto ListIt = List.CreateIterator(); ListIt; ++ListIt)
857   Если ((*ListIt)->GetFactory() == Factory)
859     Вызывает Results.Add((*ListIt)->GetTab().Pin())
```

<a id="sym-1136051"></a>

## FDocumentTracker::SaveAllState

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 867 · function

```
void FDocumentTracker::SaveAllState()
```

AST · строки 867–888

```
869 Цикл — for (auto ToolPanelIt = SpawnedTabs.CreateIterator(); ToolPanelIt; ++ToolPanelIt)
872   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = (*ToolPanelIt)->GetFactory().Pin();
873   Если (ensure(Factory.IsValid()) && (*ToolPanelIt)->GetTab().IsValid() && !(*ToolPanelIt)->GetTab().Pin()->IsForeground())
875     Вызывает Factory->SaveState((*ToolPanelIt)->GetTab().Pin(), (*ToolPanelIt)->GetPayload())
880 Цикл — for (auto ToolPanelIt = SpawnedTabs.CreateIterator(); ToolPanelIt; ++ToolPanelIt)
882   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = (*ToolPanelIt)->GetFactory().Pin();
883   Если (ensure(Factory.IsValid()) && (*ToolPanelIt)->GetTab().IsValid() && (*ToolPanelIt)->GetTab().Pin()->IsForeground())
885     Вызывает Factory->SaveState((*ToolPanelIt)->GetTab().Pin(), (*ToolPanelIt)->GetPayload())
```

<a id="sym-1136052"></a>

## FDocumentTracker::RefreshAllTabs

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 891 · function

```
void FDocumentTracker::RefreshAllTabs() const
```

AST · строки 891–907

```
893 Цикл — for (auto ToolPanelIt = SpawnedTabs.CreateConstIterator(); ToolPanelIt; ++ToolPanelIt)
896   Объявляет — TSharedPtr<FDocumentTabFactory> Factory = (*ToolPanelIt)->GetFactory().Pin();
898   Если (ensure(Factory.IsValid()))
900     Объявляет — TSharedPtr<SDockTab> Tab = (*ToolPanelIt)->GetTab().Pin();
901     Если (Tab.IsValid())
903       Вызывает Factory->OnTabRefreshed(Tab)
```

<a id="sym-1136053"></a>

## FDocumentTracker::ReplacePayloadInTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 910 · function

```
void FDocumentTracker::ReplacePayloadInTab(TSharedPtr<SDockTab> TargetTab,TSharedPtr<FTabPayload> NewPayload)
```

AST · строки 910–932

```
913 Цикл — for (auto ToolPanelIt = SpawnedTabs.CreateIterator(); ToolPanelIt; ++ToolPanelIt)
915   Объявляет — TSharedPtr<SDockTab> Tab = (*ToolPanelIt)->GetTab().Pin();
917   Если (Tab == TargetTab)
920     Объявляет — TSharedPtr<FDocumentTabFactory> Factory = (*ToolPanelIt)->GetFactory().Pin();
921     Если (ensure(Factory.IsValid()) && ensure(Factory->IsPayloadSupported(NewPayload.ToSharedRef())))
923       Объявляет — FWorkflowTabSpawnInfo Info;
924       Записывает в Info.Payload значение NewPayload
925       Вызывает Tab->SetContent(Factory->CreateTabBody(Info))
927       Завершает вызов без значения
```

<a id="sym-1136054"></a>

## FDocumentTracker::GetAllDocumentTabs

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 934 · function

```
TArray<TSharedPtr<SDockTab>> FDocumentTracker::GetAllDocumentTabs() const
```

AST · строки 934–946

```
936 Объявляет — TArray< TSharedPtr<SDockTab> > AllSpawnedDocuments;
937 Цикл — for (int32 DocIndex=0; DocIndex < SpawnedTabs.Num(); ++DocIndex)
939   Если (SpawnedTabs[DocIndex]->GetTab().IsValid())
941     Вызывает AllSpawnedDocuments.Add(SpawnedTabs[DocIndex]->GetTab().Pin())
945 Возвращает AllSpawnedDocuments
```

<a id="sym-1136055"></a>

## FDocumentTracker::GetActiveTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 948 · function

```
TSharedPtr<SDockTab> FDocumentTracker::GetActiveTab() const
```

AST · строки 948–956

```
950 Если (WeakLastEditedTabInfo.IsValid())
952   Возвращает WeakLastEditedTabInfo.Pin()->GetTab().Pin()
955 Возвращает nullptr
```

<a id="sym-1136056"></a>

## FDocumentTracker::OnNavigateTab

Source/Editor/UnrealEd/Private/WorkflowOrientedApp/WorkflowTabManager.cpp, строка 958 · function

```
FReply FDocumentTracker::OnNavigateTab(FDocumentTracker::EOpenDocumentCause InCause)
```

AST · строки 958–962

```
960 Вызывает NavigateCurrentTab(FTabPayload_UObject::Make(nullptr), InCause)
961 Возвращает FReply::Handled()
```

<a id="sym-1136057"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldFolders)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1136058"></a>

## FActorPlacementFolder::Reset

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 41 · function

```
void FActorPlacementFolder::Reset()
```

AST · строки 41–46

```
43 Записывает в Path значение NAME_None
44 Вызывает RootObjectPtr.Reset()
45 Вызывает ActorFolderGuid.Invalidate()
```

<a id="sym-1136059"></a>

## FActorPlacementFolder::operator =

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 48 · function

```
FActorPlacementFolder & FActorPlacementFolder::operator =(const FFolder & InOtherFolder)
```

Границы Ctags · строки 48–54

```
50 Записывает в Path значение InOtherFolder.GetPath()
51 Записывает в RootObjectPtr значение InOtherFolder.GetRootObjectPtr()
52 Записывает в ActorFolderGuid значение InOtherFolder.GetActorFolderGuid()
53 Возвращает *this
```

<a id="sym-1136060"></a>

## FActorPlacementFolder::GetFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 56 · function

```
FFolder FActorPlacementFolder::GetFolder() const
```

AST · строки 56–60

```
58 Объявляет — FFolder::FRootObject RootObject = FFolder::FRootObject(RootObjectPtr.Get());
59 Возвращает ActorFolderGuid.IsValid() ? FFolder(RootObject, ActorFolderGuid) : FFolder(RootObject, Path)
```

<a id="sym-1136061"></a>

## UWorldFolders::Initialize

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 62 · function

```
void UWorldFolders::Initialize(UWorld * InWorld)
```

AST · строки 62–109

```
64 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldFolders::Initialize)
66 Вызывает check(!World.IsValid())
67 Вызывает check(IsValidChecked(InWorld))
69 Записывает в World значение InWorld
70 Вызывает SetFlags(RF_Transactional)
72 Записывает в PersistentFolders значение MakeUnique<FWorldPersistentFolders>(*this)
73 Записывает в TransientFolders значение MakeUnique<FWorldTransientFolders>(*this)
75 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool())
77   Объявляет — using namespace UE::Editor::DataStorage;
79   Объявляет — auto OnDataStorage = [this] { check(IsInGameThread()); DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); if (DataStorage) { // Sync folders that were added before DataStorage was available for (const FFolder& Folder : PendingTEDSRegistrations) { ActorFolders::RegisterFolderInTeds(DataStorage, Folder, GetWorld()); } PendingTEDSRegistrations.Empty(); } };
95   Если (AreEditorDataStorageFeaturesEnabled())
97     Вызывает OnDataStorage()
99   Иначе
101     Записывает в OnDataStorageInitialized значение OnEditorDataStorageFeaturesEnabled().AddLambda(OnDataStorage)
105 Записывает в bQueuedRebuild значение false
106 Вызывает RebuildList()
108 Вызывает LoadState()
```

<a id="sym-1136062"></a>

## UWorldFolders::Initialize::__anon457eebac0102

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 80 · function

```
UWorldFolders::Initialize::__anon457eebac0102
```

Лямбда AST · строки 80–93

```
79 Захват лямбды — [this]
81 Вызывает check(IsInGameThread())
83 Записывает в DataStorage значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
84 Если (DataStorage)
87   Перебор — for (const FFolder& Folder : PendingTEDSRegistrations)
89     Вызывает ActorFolders::RegisterFolderInTeds(DataStorage, Folder, GetWorld())
91   Вызывает PendingTEDSRegistrations.Empty()
```

<a id="sym-1136063"></a>

## UWorldFolders::RebuildList

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 111 · function

```
void UWorldFolders::RebuildList()
```

AST · строки 111–136

```
113 Если (GetWorld()->GetIsInBlockTillLevelStreamingCompleted())
115   Если (!bQueuedRebuild)
117     Записывает в bQueuedRebuild значение true
119     Вызывает GEditor->GetTimerManager()->SetTimerForNextTick([WeakThis = TWeakObjectPtr<UWorldFolders>(this)]() { if (WeakThis.IsValid()) { // Test if the rebuild is still queued... if (WeakThis->bQueuedRebuild) { WeakThis->RebuildListInternal(); } } })
132 Иначе
134   Вызывает RebuildListInternal()
```

<a id="sym-1136064"></a>

## UWorldFolders::RebuildList::__anon457eebac0202

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 120 · function

```
UWorldFolders::RebuildList::__anon457eebac0202()
```

Лямбда AST · строки 120–129

```
119 Захват лямбды — [WeakThis = TWeakObjectPtr<UWorldFolders>(this)]
121 Если (WeakThis.IsValid())
124   Если (WeakThis->bQueuedRebuild)
126     Вызывает WeakThis->RebuildListInternal()
```

<a id="sym-1136065"></a>

## UWorldFolders::RebuildListInternal

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 138 · function

```
void UWorldFolders::RebuildListInternal()
```

AST · строки 138–193

```
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldFolders::RebuildList)
146 Если (!GetWorld() || GetWorld()->IsGameWorld())
148   Завершает вызов без значения
151 Вызывает Modify()
154 Объявляет — TArray<FFolder> FoldersToRemove;
155 Вызывает ForEachFolder([&FoldersToRemove](const FFolder& Folder) { if (!Folder.IsRootObjectPersistentLevel()) { FoldersToRemove.Add(Folder); } return true; })
164 Перебор — for (const FFolder& Folder : FoldersToRemove)
166   Вызывает RemoveFolder(Folder)
170 Цикл — for (FActorIterator ActorIt(GetWorld()); ActorIt; ++ActorIt)
172   Вызывает AddFolder(ActorIt->GetFolder())
176 Если (!GetWorld()->IsGameWorld())
178   Перебор — for (ULevel* Level : GetWorld()->GetLevels())
180     Объявляет — const bool bIsLevelVisibleOrAssociating = (Level->bIsVisible && !Level->bIsBeingRemoved) || Level->bIsAssociatingLevel || Level->bIsDisassociatingLevel;
181     Если (bIsLevelVisibleOrAssociating)
183       Вызывает Level->ForEachActorFolder([this](UActorFolder* ActorFolder) { AddFolder(ActorFolder->GetFolder()); return true; }, /*bSkipDeleted*/ true)
192 Записывает в bQueuedRebuild значение false
```

<a id="sym-1136066"></a>

## UWorldFolders::RebuildListInternal::__anon457eebac0302

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 156 · function

```
UWorldFolders::RebuildListInternal::__anon457eebac0302(const FFolder& Folder)
```

Лямбда AST · строки 156–162

```
155 Захват лямбды — [&FoldersToRemove]
157 Если (!Folder.IsRootObjectPersistentLevel())
159   Вызывает FoldersToRemove.Add(Folder)
161 Возвращает true
```

<a id="sym-1136067"></a>

## UWorldFolders::RebuildListInternal::__anon457eebac0402

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 184 · function

```
UWorldFolders::RebuildListInternal::__anon457eebac0402(UActorFolder* ActorFolder)
```

Лямбда AST · строки 184–187

```
183 Захват лямбды — [this]
185 Вызывает AddFolder(ActorFolder->GetFolder())
186 Возвращает true
```

<a id="sym-1136068"></a>

## UWorldFolders::AddFolder_Internal

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 195 · function

```
void UWorldFolders::AddFolder_Internal(const FFolder & InFolder,const FActorFolderProps & FolderProperties)
```

AST · строки 195–211

```
197 Вызывает FoldersProperties.Add(InFolder, FolderProperties)
199 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool())
201   Объявляет — using namespace UE::Editor::DataStorage;
202   Если (DataStorage)
204     Вызывает ActorFolders::RegisterFolderInTeds(DataStorage, InFolder, GetWorld())
206   Иначе
208     Вызывает PendingTEDSRegistrations.Add(InFolder)
```

<a id="sym-1136069"></a>

## UWorldFolders::RemoveFolder_Internal

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 213 · function

```
void UWorldFolders::RemoveFolder_Internal(const FFolder & InFolder)
```

AST · строки 213–229

```
215 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool())
217   Объявляет — using namespace UE::Editor::DataStorage;
218   Если (DataStorage)
220     Вызывает ActorFolders::UnregisterFolderFromTeds(DataStorage, InFolder)
222   Иначе
224     Вызывает PendingTEDSRegistrations.Remove(InFolder)
228 Вызывает FoldersProperties.Remove(InFolder)
```

<a id="sym-1136070"></a>

## UWorldFolders::ReAddFolder_Internal

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 231 · function

```
void UWorldFolders::ReAddFolder_Internal(const FFolder & InOldFolder,const FFolder & InNewFolder,const FActorFolderProps & InNewFolderProperties)
```

AST · строки 231–249

```
233 Вызывает FoldersProperties.Remove(InOldFolder)
234 Вызывает FoldersProperties.Add(InNewFolder, InNewFolderProperties)
236 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool())
238   Объявляет — using namespace UE::Editor::DataStorage;
239   Если (DataStorage)
241     Вызывает ActorFolders::RemapFolder(DataStorage, InOldFolder, InNewFolder, GetWorld())
243   Иначе
245     Вызывает PendingTEDSRegistrations.Remove(InOldFolder)
246     Вызывает PendingTEDSRegistrations.Add(InNewFolder)
```

<a id="sym-1136071"></a>

## UWorldFolders::GetWorld

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 251 · function

```
UWorld * UWorldFolders::GetWorld() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает World.Get()
```

<a id="sym-1136072"></a>

## UWorldFolders::OnRemoved

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 256 · function

```
void UWorldFolders::OnRemoved()
```

AST · строки 256–274

```
260 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool())
262   Объявляет — using namespace UE::Editor::DataStorage;
264   Вызывает OnEditorDataStorageFeaturesEnabled().Remove(OnDataStorageInitialized)
265   Если (DataStorage)
267     Вызывает ForEachFolder([this](const FFolder& InFolder) { ActorFolders::UnregisterFolderFromTeds(DataStorage, InFolder); return true; })
```

<a id="sym-1136073"></a>

## UWorldFolders::OnRemoved::__anon457eebac0502

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 268 · function

```
UWorldFolders::OnRemoved::__anon457eebac0502(const FFolder& InFolder)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [this]
269 Вызывает ActorFolders::UnregisterFolderFromTeds(DataStorage, InFolder)
270 Возвращает true
```

<a id="sym-1136074"></a>

## UWorldFolders::AddFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 276 · function

```
bool UWorldFolders::AddFolder(const FFolder & InFolder)
```

AST · строки 276–310

```
278 Если (!InFolder.IsNone())
280   Если (!FoldersProperties.Contains(InFolder))
283     Объявляет — const FFolder ParentFolder = InFolder.GetParent();
284     Если (!ParentFolder.IsNone())
286       Вызывает AddFolder(ParentFolder)
289     Вызывает Modify()
291     Объявляет — bool bAdded = GetImpl(InFolder).AddFolder(InFolder);
293     Объявляет — FActorFolderProps* LoadedFolderProps = LoadedStateFoldersProperties.Find(InFolder);
294     Вызывает AddFolder_Internal(InFolder, LoadedFolderProps ? *LoadedFolderProps : FActorFolderProps())
296     Возвращает bAdded
303   Если (InFolder.GetActorFolder() && UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
305     Вызывает UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds(DataStorage, InFolder, GetWorld())
309 Возвращает false
```

<a id="sym-1136075"></a>

## UWorldFolders::RemoveFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 312 · function

```
bool UWorldFolders::RemoveFolder(const FFolder & InFolder,bool bShouldDeleteFolder)
```

AST · строки 312–321

```
314 Если (FoldersProperties.Contains(InFolder))
316   Вызывает Modify()
317   Вызывает RemoveFolder_Internal(InFolder)
318   Возвращает GetImpl(InFolder).RemoveFolder(InFolder, bShouldDeleteFolder)
320 Возвращает false
```

<a id="sym-1136076"></a>

## UWorldFolders::RenameFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 323 · function

```
bool UWorldFolders::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

AST · строки 323–373

```
325 Вызывает Modify()
327 Вызывает check(IsValid(World.Get()))
328 Вызывает check(InOldFolder.GetRootObject() == InNewFolder.GetRootObject())
330 Объявляет — bool bNeedsReselect = false;
331 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
333   Записывает в bNeedsReselect значение UE::Editor::DataStorage::ActorFolders::DeselectFolderIfSelected(DataStorage, InOldFolder)
336 Объявляет — bool bSuccess = GetImpl(InOldFolder).RenameFolder(InOldFolder, InNewFolder);
337 Если (bSuccess)
339   Объявляет — bool bChanged = false;
340   Цикл — for (int StackIndex=0; StackIndex < CurrentFolderStack.Num(); ++StackIndex)
342     Объявляет — FActorPlacementFolder& StackElement = CurrentFolderStack[StackIndex];
343     Если (StackElement.GetFolder() == InOldFolder)
345       Записывает в StackElement.Path значение InNewFolder.GetPath()
346       Записывает в bChanged значение true
349   Если (CurrentFolder.GetFolder() == InOldFolder)
351     Записывает в CurrentFolder.Path значение InNewFolder.GetPath()
352     Записывает в bChanged значение true
354   Если (bChanged)
356     Вызывает FActorFolders::Get().BroadcastOnActorEditorContextClientChanged(*World.Get())
360   Объявляет — using namespace UE::Editor::DataStorage;
361   Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
363     Объявляет — RowHandle NewFolderRow = ActorFolders::LookupMappedRow(DataStorage, InNewFolder);
364     Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(NewFolderRow)
366     Если (bNeedsReselect)
368       Вызывает ActorFolders::SelectFolder(DataStorage, InNewFolder)
372 Возвращает bSuccess
```

<a id="sym-1136077"></a>

## UWorldFolders::BroadcastOnActorFolderCreated

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 375 · function

```
void UWorldFolders::BroadcastOnActorFolderCreated(const FFolder & InFolder)
```

AST · строки 375–379

```
377 Вызывает check(World.IsValid())
378 Вызывает FActorFolders::Get().BroadcastOnActorFolderCreated(*World, InFolder)
```

<a id="sym-1136078"></a>

## UWorldFolders::BroadcastOnActorFolderDeleted

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 381 · function

```
void UWorldFolders::BroadcastOnActorFolderDeleted(const FFolder & InFolder)
```

AST · строки 381–385

```
383 Вызывает check(World.IsValid())
384 Вызывает FActorFolders::Get().BroadcastOnActorFolderDeleted(*World, InFolder)
```

<a id="sym-1136079"></a>

## UWorldFolders::BroadcastOnActorFolderMoved

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 387 · function

```
void UWorldFolders::BroadcastOnActorFolderMoved(const FFolder & InSrcFolder,const FFolder & InDstFolder)
```

AST · строки 387–391

```
389 Вызывает check(World.IsValid())
390 Вызывает FActorFolders::Get().BroadcastOnActorFolderMoved(*World, InSrcFolder, InDstFolder)
```

<a id="sym-1136080"></a>

## UWorldFolders::IsFolderExpanded

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 393 · function

```
bool UWorldFolders::IsFolderExpanded(const FFolder & InFolder) const
```

AST · строки 393–397

```
395 Объявляет — const FActorFolderProps* FolderProps = FoldersProperties.Find(InFolder);
396 Возвращает FolderProps ? FolderProps->bIsExpanded : false
```

<a id="sym-1136081"></a>

## UWorldFolders::SetIsFolderExpanded

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 399 · function

```
bool UWorldFolders::SetIsFolderExpanded(const FFolder & InFolder,bool bIsExpanded)
```

AST · строки 399–416

```
401 Если (FActorFolderProps* FolderProps = FoldersProperties.Find(InFolder))
403   Записывает в FolderProps->bIsExpanded значение bIsExpanded
405   Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
407     Объявляет — using namespace UE::Editor::DataStorage;
409     Объявляет — RowHandle FolderRow = ActorFolders::LookupMappedRow(DataStorage, InFolder);
410     Операция — bIsExpanded ? DataStorage->AddColumn<FExpandedInUITag>(FolderRow) : DataStorage->RemoveColumn<FExpandedInUITag>(FolderRow)
413   Возвращает true
415 Возвращает false
```

<a id="sym-1136082"></a>

## UWorldFolders::GetActorEditorContextFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 418 · function

```
FFolder UWorldFolders::GetActorEditorContextFolder(bool bMustMatchCurrentLevel) const
```

AST · строки 418–439

```
420 Объявляет — FFolder Folder = CurrentFolder.GetFolder();
421 Если (ContainsFolder(Folder))
423   Объявляет — ULevelInstanceSubsystem* LevelInstanceSubsystem = GetWorld()->GetSubsystem<ULevelInstanceSubsystem>();
424   Объявляет — ILevelInstanceInterface* EditingLevelInstance = LevelInstanceSubsystem ? LevelInstanceSubsystem->GetEditingLevelInstance() : nullptr;
425   Если (UObject* EditingLevelInstanceObject = EditingLevelInstance ? CastChecked<UObject>(EditingLevelInstance) : nullptr)
427     Объявляет — FFolder::FRootObject RootObject = FFolder::FRootObject(EditingLevelInstanceObject);
428     Если (Folder.GetRootObject() == RootObject)
430       Возвращает Folder
433   Иначе
433     Если (!bMustMatchCurrentLevel || (Folder.GetRootObject() == FFolder::FRootObject(GetWorld()->GetCurrentLevel())))
435       Возвращает Folder
438 Возвращает FFolder::GetWorldRootFolder(GetWorld())
```

<a id="sym-1136083"></a>

## UWorldFolders::SetActorEditorContextFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 441 · function

```
bool UWorldFolders::SetActorEditorContextFolder(const FFolder & InFolder)
```

AST · строки 441–450

```
443 Если (InFolder != CurrentFolder.GetFolder())
445   Вызывает Modify()
446   Записывает в CurrentFolder значение InFolder
447   Возвращает true
449 Возвращает false
```

<a id="sym-1136084"></a>

## UWorldFolders::PushActorEditorContext

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 452 · function

```
void UWorldFolders::PushActorEditorContext(bool bDuplicateContext)
```

AST · строки 452–460

```
454 Вызывает Modify()
455 Вызывает CurrentFolderStack.Push(CurrentFolder)
456 Если (!bDuplicateContext)
458   Вызывает CurrentFolder.Reset()
```

<a id="sym-1136085"></a>

## UWorldFolders::PopActorEditorContext

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 462 · function

```
void UWorldFolders::PopActorEditorContext()
```

AST · строки 462–468

```
464 Вызывает check(!CurrentFolderStack.IsEmpty())
466 Вызывает Modify()
467 Записывает в CurrentFolder значение CurrentFolderStack.Pop()
```

<a id="sym-1136086"></a>

## UWorldFolders::ContainsFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 470 · function

```
bool UWorldFolders::ContainsFolder(const FFolder & InFolder) const
```

AST · строки 470–473

```
472 Возвращает InFolder.IsValid() && !InFolder.IsNone() && GetImpl(InFolder).ContainsFolder(InFolder)
```

<a id="sym-1136087"></a>

## UWorldFolders::ForEachFolder

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 475 · function

```
void UWorldFolders::ForEachFolder(TFunctionRef<bool (const FFolder &)> Operation)
```

AST · строки 475–484

```
477 Перебор — for (const auto& Pair : FoldersProperties)
479   Если (!Operation(Pair.Key))
481     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1136088"></a>

## UWorldFolders::ForEachFolderWithRootObject

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 486 · function

```
void UWorldFolders::ForEachFolderWithRootObject(const FFolder::FRootObject & InFolderRootObject,TFunctionRef<bool (const FFolder &)> Operation)
```

AST · строки 486–499

```
488 Перебор — for (const auto& Pair : FoldersProperties)
490   Объявляет — const FFolder& Folder = Pair.Key;
491   Если (Folder.GetRootObject() == InFolderRootObject)
493     Если (!Operation(Folder))
495       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1136089"></a>

## UWorldFolders::Serialize

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 501 · function

```
void UWorldFolders::Serialize(FArchive & Ar)
```

AST · строки 501–512

```
503 Если (IsTemplate())
505   Завершает вызов без значения
508 Вызывает check(PersistentFolders.IsValid())
509 Операция — Ar << FoldersProperties
511 Вызывает Super::Serialize(Ar)
```

<a id="sym-1136090"></a>

## UWorldFolders::PreEditUndo

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 514 · function

```
void UWorldFolders::PreEditUndo()
```

AST · строки 514–539

```
516 Вызывает Super::PreEditUndo()
524 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
526   Вызывает PreUndoFolders.Empty()
529   Перебор — for (const TPair<FFolder, FActorFolderProps>& FolderIt : FoldersProperties)
533     Если (!FolderIt.Key.GetActorFolder())
535       Вызывает PreUndoFolders.Add(FolderIt.Key)
```

<a id="sym-1136091"></a>

## UWorldFolders::PostEditUndo

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 541 · function

```
void UWorldFolders::PostEditUndo()
```

AST · строки 541–588

```
543 Вызывает Super::PostEditUndo()
546 Если (UE::Editor::WorldFolders::CvarRegisterFoldersInTEDS->GetBool() && DataStorage)
548   Объявляет — using namespace UE::Editor::DataStorage;
551   Объявляет — TSet<FFolder> PostUndoFolders;
552   Вызывает PostUndoFolders.Reserve(FoldersProperties.Num())
554   Перебор — for (const TPair<FFolder, FActorFolderProps>& FolderIt : FoldersProperties)
558     Если (!FolderIt.Key.GetActorFolder())
560       Вызывает PostUndoFolders.Add(FolderIt.Key)
568     Объявляет — RowHandle FolderRow = ActorFolders::LookupMappedRow(DataStorage, FolderIt.Key);
569     Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(FolderRow)
573   Объявляет — TSet<FFolder> AddedFolders = PostUndoFolders.Difference(PreUndoFolders);
575   Перебор — for (const FFolder& AddedFolder : AddedFolders)
577     Вызывает ActorFolders::RegisterFolderInTeds(DataStorage, AddedFolder, GetWorld())
581   Объявляет — TSet<FFolder> RemovedFolders = PreUndoFolders.Difference(PostUndoFolders);
583   Перебор — for (const FFolder& RemoveFolder : RemovedFolders)
585     Вызывает ActorFolders::UnregisterFolderFromTeds(DataStorage, RemoveFolder)
```

<a id="sym-1136092"></a>

## UWorldFolders::GetWorldStateFilename

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 590 · function

```
FString UWorldFolders::GetWorldStateFilename() const
```

AST · строки 590–600

```
592 Если (World->IsGameWorld() || World->IsInstanced() || FPackageName::IsTempPackage(World->GetPackage()->GetName()))
594   Возвращает FString()
596 Объявляет — UPackage* Package = World->GetOutermost();
597 Объявляет — const FString PathName = Package->GetPathName();
598 Объявляет — const uint32 PathNameCrc = FCrc::MemCrc32(*PathName, sizeof(TCHAR) * PathName.Len());
599 Возвращает FPaths::Combine(*FPaths::ProjectSavedDir(), TEXT("Config"), TEXT("WorldState"), *FString::Printf(TEXT("%u.json"), PathNameCrc))
```

<a id="sym-1136093"></a>

## UWorldFolders::LoadState

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 602 · function

```
void UWorldFolders::LoadState()
```

AST · строки 602–639

```
604 Объявляет — const FString Filename = GetWorldStateFilename();
605 Если (Filename.IsEmpty())
607   Завершает вызов без значения
611 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileReader(*Filename));
612 Если (Ar)
614   Объявляет — TSharedPtr<FJsonObject> RootObject = MakeShareable(new FJsonObject);
615   Объявляет — auto Reader = TJsonReaderFactory<TCHAR>::Create(Ar.Get());
616   Если (FJsonSerializer::Deserialize(Reader, RootObject))
618     Объявляет — FFolder WorldDefaultFolder = FFolder::GetWorldRootFolder(World.Get());
619     Вызывает check(WorldDefaultFolder.IsRootObjectValid())
620     Объявляет — const FFolder::FRootObject WorldRootObject = WorldDefaultFolder.GetRootObject();
622     Объявляет — const TSharedPtr<FJsonObject>& JsonFolders = RootObject->GetObjectField(TEXT("Folders"));
623     Перебор — for (const auto& KeyValue : JsonFolders->Values)
627       Объявляет — auto FolderProperties = KeyValue.Value->AsObject();
628       Объявляет — const FFolder Folder(WorldRootObject, *KeyValue.Key);
629       Объявляет — const bool bIsExpanded = FolderProperties->GetBoolField(TEXT("bIsExpanded"));
630       Если (!SetIsFolderExpanded(Folder, bIsExpanded))
632         Объявляет — FActorFolderProps& LoadedFolderProps = LoadedStateFoldersProperties.FindOrAdd(Folder);
633         Записывает в LoadedFolderProps.bIsExpanded значение bIsExpanded
637   Вызывает Ar->Close()
```

<a id="sym-1136094"></a>

## UWorldFolders::SaveState

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 641 · function

```
void UWorldFolders::SaveState()
```

AST · строки 641–674

```
643 Объявляет — const FString Filename = GetWorldStateFilename();
644 Если (Filename.IsEmpty())
646   Завершает вызов без значения
649 Объявляет — TUniquePtr<FArchive> Ar(IFileManager::Get().CreateFileWriter(*Filename));
650 Если (Ar)
652   Объявляет — TSharedRef<FJsonObject> RootObject = MakeShareable(new FJsonObject);
653   Объявляет — TSharedRef<FJsonObject> JsonFolders = MakeShareable(new FJsonObject);
655   Вызывает ForEachFolder([this, &JsonFolders](const FFolder& Folder) { // Only write for World root if (Folder.IsRootObjectPersistentLevel()) { TSharedRef<FJsonObject> JsonFolder = MakeShareable(new FJsonObject); JsonFolder->SetBoolField(TEXT("bIsExpanded"), IsFolderExpanded(Folder)); JsonFolders->SetObjectField(Folder.ToString(), JsonFolder); } return true; })
667   Вызывает RootObject->SetObjectField(TEXT("Folders"), JsonFolders)
669   Объявляет — auto Writer = TJsonWriterFactory<TCHAR>::Create(Ar.Get());
670   Вызывает FJsonSerializer::Serialize(RootObject, Writer)
671   Вызывает Ar->Close()
```

<a id="sym-1136095"></a>

## UWorldFolders::SaveState::__anon457eebac0602

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 656 · function

```
UWorldFolders::SaveState::__anon457eebac0602(const FFolder& Folder)
```

Лямбда AST · строки 656–665

```
655 Захват лямбды — [this, &JsonFolders]
658 Если (Folder.IsRootObjectPersistentLevel())
660   Объявляет — TSharedRef<FJsonObject> JsonFolder = MakeShareable(new FJsonObject);
661   Вызывает JsonFolder->SetBoolField(TEXT("bIsExpanded"), IsFolderExpanded(Folder))
662   Вызывает JsonFolders->SetObjectField(Folder.ToString(), JsonFolder)
664 Возвращает true
```

<a id="sym-1136096"></a>

## UWorldFolders::IsUsingPersistentFolders

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 676 · function

```
bool UWorldFolders::IsUsingPersistentFolders(const FFolder & InFolder) const
```

AST · строки 676–680

```
678 Объявляет — ULevel* Level = FWorldPersistentFolders::GetRootObjectContainer(InFolder, GetWorld());
679 Возвращает Level ? Level->IsUsingActorFolders() : false
```

<a id="sym-1136097"></a>

## UWorldFolders::GetImpl

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 682 · function

```
FWorldFoldersImplementation & UWorldFolders::GetImpl(const FFolder & InFolder) const
```

Границы Ctags · строки 682–692

```
684 Если (IsUsingPersistentFolders(InFolder))
686   Возвращает *PersistentFolders
688 Иначе
690   Возвращает *TransientFolders
```

<a id="sym-1136098"></a>

## UWorldFolders::GetFolderProperties

Source/Editor/UnrealEd/Private/WorldFolders.cpp, строка 696 · function

```
FActorFolderProps * UWorldFolders::GetFolderProperties(const FFolder & InFolder)
```

Возвращает результат FoldersProperties.Find с аргументами InFolder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает FoldersProperties.Find(InFolder)
```

<a id="sym-1136099"></a>

## FWorldFoldersImplementation::FWorldFoldersImplementation

Source/Editor/UnrealEd/Private/WorldFoldersImplementation.cpp, строка 8 · function

```
FWorldFoldersImplementation::FWorldFoldersImplementation(UWorldFolders & InWorldFolders)
```

AST · строки 8–11

```
9 Инициализирует — : Owner(InWorldFolders)
10 Пустое тело функции.
```

<a id="sym-1136100"></a>

## FWorldFoldersImplementation::GetWorld

Source/Editor/UnrealEd/Private/WorldFoldersImplementation.cpp, строка 13 · function

```
UWorld * FWorldFoldersImplementation::GetWorld() const
```

Возвращает результат Owner.GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает Owner.GetWorld()
```

<a id="sym-1136101"></a>

## FWorldFoldersImplementation::ContainsFolder

Source/Editor/UnrealEd/Private/WorldFoldersImplementation.cpp, строка 18 · function

```
bool FWorldFoldersImplementation::ContainsFolder(const FFolder & InFolder) const
```

Возвращает результат Owner.FoldersProperties.Contains с аргументами InFolder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает Owner.FoldersProperties.Contains(InFolder)
```

<a id="sym-1136102"></a>

## SWorldPartitionBuildNavigationDialog::Construct

Source/Editor/UnrealEd/Private/WorldPartition/SWorldPartitionBuildNavigationDialog.cpp, строка 25 · function

```
void SWorldPartitionBuildNavigationDialog::Construct(const FArguments & InArgs)
```

AST · строки 25–86

```
27 Записывает в ParentWindowPtr значение InArgs._ParentWindow.Get()
28 Записывает в BuildNavigationOptions значение InArgs._BuildNavigationOptions.Get()
29 Записывает в bClickedOk значение false
31 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Объявляет — FDetailsViewArgs DetailsViewArgs;
33 Записывает в DetailsViewArgs.bAllowSearch значение false
34 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
35 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение false
37 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
40 Вызывает DetailsView->SetObject(BuildNavigationOptions.Get(), true)
42 Операция — this->ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(500.0f) [ DetailsView->AsShared() ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .IsEnabled(this, &SWorldPartitionBuildNavigationDialog::IsOkEnabled) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionBuildNavigationDialog::OnOkClicked) .Text(LOCTEXT("OkButton", "Ok")) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.f) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SWorldPartitionBuildNavigationDialog::OnCancelClicked) .Text(LOCTEXT("CancelButton", "Cancel")) ] ] ] ]
```

<a id="sym-1136103"></a>

## SWorldPartitionBuildNavigationDialog::IsOkEnabled

Source/Editor/UnrealEd/Private/WorldPartition/SWorldPartitionBuildNavigationDialog.cpp, строка 88 · function

```
bool SWorldPartitionBuildNavigationDialog::IsOkEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-1136104"></a>

## SWorldPartitionBuildNavigationDialog::OnOkClicked

Source/Editor/UnrealEd/Private/WorldPartition/SWorldPartitionBuildNavigationDialog.cpp, строка 93 · function

```
FReply SWorldPartitionBuildNavigationDialog::OnOkClicked()
```

AST · строки 93–98

```
95 Записывает в bClickedOk значение true
96 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
97 Возвращает FReply::Handled()
```

<a id="sym-1136105"></a>

## SWorldPartitionBuildNavigationDialog::OnCancelClicked

Source/Editor/UnrealEd/Private/WorldPartition/SWorldPartitionBuildNavigationDialog.cpp, строка 100 · function

```
FReply SWorldPartitionBuildNavigationDialog::OnCancelClicked()
```

AST · строки 100–105

```
102 Записывает в bClickedOk значение false
103 Вызывает ParentWindowPtr.Pin()->RequestDestroyWindow()
104 Возвращает FReply::Handled()
```

<a id="sym-1136106"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136107"></a>

## FWorldPartitionBuilderLog::Error

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 32 · function

```
void FWorldPartitionBuilderLog::Error(bool bErrorsAsWarnings,const FString & Msg)
```

AST · строки 32–42

```
34 Если (bErrorsAsWarnings)
36   Вызывает UE_LOGF(LogWorldPartitionBuilder, Warning, "%ls", *Msg)
38 Иначе
40   Вызывает UE_LOGF(LogWorldPartitionBuilder, Error, "%ls", *Msg)
```

<a id="sym-1136108"></a>

## FCellInfo::FCellInfo

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 45 · function

```
FCellInfo::FCellInfo()
```

AST · строки 45–51

```
46 Инициализирует — : Location(ForceInitToZero) , Bounds(ForceInitToZero) , EditorBounds(ForceInitToZero) , IterativeCellSize(102400)
50 Пустое тело функции.
```

<a id="sym-1136109"></a>

## UWorldPartitionBuilder::UWorldPartitionBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 55 · function

```
UWorldPartitionBuilder::UWorldPartitionBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–58

```
56 Инициализирует — : Super(ObjectInitializer)
57 Пустое тело функции.
```

<a id="sym-1136110"></a>

## UWorldPartitionBuilder::GetWorldInitializationValues

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 60 · function

```
UWorld::InitializationValues UWorldPartitionBuilder::GetWorldInitializationValues() const
```

AST · строки 60–71

```
62 Объявляет — UWorld::InitializationValues IVS;
63 Вызывает IVS.RequiresHitProxies(false)
64 Вызывает IVS.ShouldSimulatePhysics(false)
65 Вызывает IVS.EnableTraceCollision(false)
66 Вызывает IVS.CreateNavigation(false)
67 Вызывает IVS.CreateAISystem(false)
68 Вызывает IVS.AllowAudioPlayback(false)
69 Вызывает IVS.CreatePhysicsScene(true)
70 Возвращает IVS
```

<a id="sym-1136111"></a>

## UWorldPartitionBuilder::RunBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 73 · function

```
bool UWorldPartitionBuilder::RunBuilder(UWorld * World)
```

AST · строки 73–159

```
76 Объявляет — const FString WorldConfigFilename = FPackageName::LongPackageNameToFilename(World->GetPackage()->GetName(), TEXT(".ini"));
77 Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*WorldConfigFilename))
79   Вызывает LoadConfig(GetClass(), *WorldConfigFilename)
83 Если (IsRunningCommandlet() && RequiresCommandletRendering() && !IsAllowCommandletRendering())
85   Вызывает UE_LOGF(LogWorldPartitionBuilder, Error, "The option \"-AllowCommandletRendering\" must be provided for the %ls process to work", *GetClass()->GetName())
86   Возвращает false
90 Если (!ShouldProcessWorld(World))
92   Возвращает true
96 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
97 Вызывает AssetRegistry.WaitForCompletion()
99 Объявляет — FPackageSourceControlHelper SCCHelper;
102 Если (!PreWorldInitialization(World, SCCHelper))
104   Вызывает UE_LOGF(LogWorldPartitionBuilder, Error, "PreWorldInitialization failed")
105   Возвращает false
108 Объявляет — bool bResult = true;
111 Объявляет — TUniquePtr<FScopedEditorWorld> EditorWorld;
112 Если (World->bIsWorldInitialized)
115   Вызывает check(World->WorldType == EWorldType::Editor)
117 Иначе
119   Записывает в EditorWorld значение MakeUnique<FScopedEditorWorld>(World, GetWorldInitializationValues())
123 Если (UWorld::IsPartitionedWorld(World) || CanProcessNonPartitionedWorlds())
125   Объявляет — FWorldContext& WorldContext = GEditor->GetEditorWorldContext(true /*bEnsureIsGWorld*/);
126   Вызывает WorldContext.SetCurrentWorld(World)
127   Объявляет — UWorld* PrevGWorld = GWorld;
128   Записывает в GWorld значение World
131   Записывает в bResult значение Run(World, SCCHelper)
134   Вызывает WorldContext.SetCurrentWorld(PrevGWorld)
135   Записывает в GWorld значение PrevGWorld
138   Если (bResult)
140     Если (!FPlatformFileManager::Get().GetPlatformFile().FileExists(*WorldConfigFilename) || !FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*WorldConfigFilename))
143       Вызывает SaveConfig(CPF_Config, *WorldConfigFilename)
147 Иначе
149   Вызывает UE_LOGF(LogWorldPartitionBuilder, Log, "WorldPartition builder '%ls' only works on partitioned worlds - skipping processing of '%ls'.", *GetClass()->GetName(), *World->GetPathName())
153 Если (bResult)
155   Записывает в bResult значение PostWorldTeardown(SCCHelper)
158 Возвращает bResult
```

<a id="sym-1136112"></a>

## FCellInfo::GetCellCoord

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 161 · function

```
FWorldBuilderCellCoord FCellInfo::GetCellCoord(const FVector & InPos,const int32 InCellSize)
```

AST · строки 161–168

```
163 Возвращает FWorldBuilderCellCoord( FMath::FloorToInt(InPos.X / InCellSize), FMath::FloorToInt(InPos.Y / InCellSize), FMath::FloorToInt(InPos.Z / InCellSize) )
```

<a id="sym-1136113"></a>

## FCellInfo::GetCellCount

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 170 · function

```
FWorldBuilderCellCoord FCellInfo::GetCellCount(const FBox & InBounds,const int32 InCellSize)
```

AST · строки 170–177

```
172 Объявляет — const FWorldBuilderCellCoord MinCellCoords = GetCellCoord(InBounds.Min, InCellSize);
173 Объявляет — const FWorldBuilderCellCoord MaxCellCoords = FWorldBuilderCellCoord(FMath::CeilToInt(InBounds.Max.X / InCellSize), FMath::CeilToInt(InBounds.Max.Y / InCellSize), FMath::CeilToInt(InBounds.Max.Z / InCellSize));
176 Возвращает MaxCellCoords - MinCellCoords
```

<a id="sym-1136114"></a>

## UWorldPartitionBuilder::Run

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 179 · function

```
bool UWorldPartitionBuilder::Run(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 179–308

```
182 Объявляет — TGuardValue<int32> Guard_GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge(GLevelStreamingContinuouslyIncrementalGCWhileLevelsPendingPurge, 0);
183 Объявляет — TGuardValue<int32> Guard_GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge(GLevelStreamingContinuouslyIncrementalGCWhileActorsPendingPurge, 0);
184 Объявляет — TGuardValue<int32> Guard_GLevelStreamingLowMemoryPendingPurgeCount(GLevelStreamingLowMemoryPendingPurgeCount, MAX_int32);
185 Объявляет — TGuardValue<int32> Guard_GLevelStreamingLowMemoryActorsPurgeCount(GLevelStreamingLowMemoryActorsPendingPurgeCount, MAX_int32);
186 Объявляет — TGuardValue<int32> Guard_GLevelStreamingForceGCAfterLevelStreamedOut(GLevelStreamingForceGCAfterLevelStreamedOut, 0);
188 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
189 Вызывает check(WorldPartition || CanProcessNonPartitionedWorlds())
192 Объявляет — bool bResult = PreRun(World, PackageHelper);
195 Вызывает LoadDataLayers(World)
197 Объявляет — static const FBox BoxEntireWorld = FBox(FVector(-HALF_WORLD_MAX, -HALF_WORLD_MAX, -HALF_WORLD_MAX), FVector(HALF_WORLD_MAX, HALF_WORLD_MAX, HALF_WORLD_MAX));
198 Объявляет — const ELoadingMode LoadingMode = WorldPartition ? GetLoadingMode() : ELoadingMode::Custom;
200 Объявляет — FCellInfo CellInfo;
201 Записывает в CellInfo.EditorBounds значение IterativeWorldBounds.IsValid ? IterativeWorldBounds : WorldPartition ? WorldPartition->GetEditorWorldBounds() : BoxEntireWorld
202 Записывает в CellInfo.IterativeCellSize значение IterativeCellSize
204 Если ((LoadingMode == ELoadingMode::IterativeCells) || (LoadingMode == ELoadingMode::IterativeCells2D))
207   Объявляет — const FWorldBuilderCellCoord MinCellCoords = FCellInfo::GetCellCoord(CellInfo.EditorBounds.Min, IterativeCellSize);
208   Объявляет — const FWorldBuilderCellCoord NumCellsIterations = FCellInfo::GetCellCount(CellInfo.EditorBounds, IterativeCellSize);
209   Объявляет — const FWorldBuilderCellCoord BeginCellCoords = MinCellCoords;
210   Объявляет — const FWorldBuilderCellCoord EndCellCoords = BeginCellCoords + NumCellsIterations;
212   Объявляет — auto CanIterateZ = [&BeginCellCoords, &EndCellCoords, LoadingMode](const bool bInResult, const int64 InZ) -> bool { if (LoadingMode == ELoadingMode::IterativeCells2D) { return bInResult && (InZ == BeginCellCoords.Z); } return bInResult && (InZ < EndCellCoords.Z); };
222   Объявляет — const int64 IterationCount = ((LoadingMode == ELoadingMode::IterativeCells2D) ? 1 : NumCellsIterations.Z) * NumCellsIterations.Y * NumCellsIterations.X;
223   Объявляет — int64 IterationIndex = 0;
225   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Iterative Cell Mode")
226   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Cell Size:       %d", IterativeCellSize)
227   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Cell Overlap:    %d", IterativeCellOverlapSize)
228   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "WorldBounds:     Min %ls, Max %ls", *CellInfo.EditorBounds.Min.ToString(), *CellInfo.EditorBounds.Max.ToString())
229   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Iteration Count: %lld", IterationCount)
231   Объявляет — TArray<TUniquePtr<IWorldPartitionActorLoaderInterface::ILoaderAdapter>> LoaderAdapters;
233   Цикл — for (int64 z = BeginCellCoords.Z; CanIterateZ(bResult, z); z++)
235     Цикл — for (int64 y = BeginCellCoords.Y; bResult && (y < EndCellCoords.Y); y++)
237       Цикл — for (int64 x = BeginCellCoords.X; bResult && (x < EndCellCoords.X); x++)
239         Операция — IterationIndex++
241         Если (ShouldSkipCell(FWorldBuilderCellCoord(x, y, z)))
243           Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "[%lld / %lld] Processing cells... (skipped)", IterationIndex, IterationCount)
244           Переходит к следующей итерации — continue;
247         Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "[%lld / %lld] Processing cells...", IterationIndex, IterationCount)
249         Объявляет — double MinX = static_cast<double>(x * IterativeCellSize);
250         Объявляет — double MinY = static_cast<double>(y * IterativeCellSize);
251         Объявляет — double MinZ = static_cast<double>(z * IterativeCellSize);
253         Объявляет — FVector Min(MinX, MinY, MinZ);
254         Объявляет — FVector Max = Min + FVector(IterativeCellSize);
256         Если (LoadingMode == ELoadingMode::IterativeCells2D)
258           Записывает в Min.Z значение CellInfo.EditorBounds.Min.Z
259           Записывает в Max.Z значение CellInfo.EditorBounds.Max.Z
262         Объявляет — FBox BoundsToLoad(Min, Max);
263         Записывает в BoundsToLoad значение BoundsToLoad.ExpandBy(IterativeCellOverlapSize)
265         Записывает в CellInfo.Location значение FWorldBuilderCellCoord(x, y, z)
266         Записывает в CellInfo.Bounds значение BoundsToLoad
268         Вызывает UE_LOGF(LogWorldPartitionBuilder, Verbose, "Loading Bounds: Min %ls, Max %ls", *BoundsToLoad.Min.ToString(), *BoundsToLoad.Max.ToString())
270         Вызывает LoaderAdapters.Emplace_GetRef(MakeUnique<FLoaderAdapterShape>(World, BoundsToLoad, TEXT("Loaded Region")))->Load()
273         Вызывает FWorldPartitionHelpers::FakeEngineTick(World)
275         Записывает в bResult значение RunInternal(World, CellInfo, PackageHelper)
277         Если (FWorldPartitionHelpers::ShouldCollectGarbage())
279           Вызывает LoaderAdapters.Empty()
280           Вызывает FWorldPartitionHelpers::DoCollectGarbage()
286 Иначе
286   Если (LoadingMode == ELoadingMode::EntireWorld)
288     Записывает в CellInfo.Bounds значение BoxEntireWorld
290     Объявляет — TUniquePtr<FLoaderAdapterShape> LoaderAdapterShape = MakeUnique<FLoaderAdapterShape>(World, CellInfo.Bounds, TEXT("Loaded Region"));
291     Вызывает LoaderAdapterShape->Load()
293     Записывает в bResult значение RunInternal(World, CellInfo, PackageHelper)
295     Вызывает LoaderAdapterShape.Reset()
297   Иначе
297     Если (LoadingMode == ELoadingMode::Custom)
299       Вызывает CellInfo.Bounds.Init()
300       Записывает в bResult значение RunInternal(World, CellInfo, PackageHelper)
302     Иначе
304       Вызывает checkNoEntry()
307 Возвращает PostRun(World, PackageHelper, bResult)
```

<a id="sym-1136115"></a>

## UWorldPartitionBuilder::Run::__anon296e45ef0102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 213 · function

```
bool UWorldPartitionBuilder::Run::__anon296e45ef0102(const bool bInResult, const int64 InZ)
```

Лямбда AST · строки 213–220

```
212 Захват лямбды — [&BeginCellCoords, &EndCellCoords, LoadingMode]
214 Если (LoadingMode == ELoadingMode::IterativeCells2D)
216   Возвращает bInResult && (InZ == BeginCellCoords.Z)
219 Возвращает bInResult && (InZ < EndCellCoords.Z)
```

<a id="sym-1136116"></a>

## UWorldPartitionBuilder::IsForceIncludedDataLayer

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 310 · function

```
bool UWorldPartitionBuilder::IsForceIncludedDataLayer(const UDataLayerInstance * InDataLayerInstance) const
```

AST с фрагментами · строки 310–316

```
312 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName DataLayerShortName(InDataLayerInstance->GetDataLayerShortName());
314 Возвращает IncludedDataLayers.Contains(InDataLayerInstance->GetAsset()) || DataLayerShortNames.Contains(DataLayerShortName)
315 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1136117"></a>

## UWorldPartitionBuilder::IsForceExcludedDataLayer

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 318 · function

```
bool UWorldPartitionBuilder::IsForceExcludedDataLayer(const UDataLayerInstance * InDataLayerInstance) const
```

AST с фрагментами · строки 318–324

```
320 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName DataLayerShortName(InDataLayerInstance->GetDataLayerShortName());
322 Возвращает ExcludedDataLayers.Contains(InDataLayerInstance->GetAsset()) || ExcludedDataLayerShortNames.Contains(DataLayerShortName)
323 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1136118"></a>

## UWorldPartitionBuilder::LoadDataLayers

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 326 · function

```
void UWorldPartitionBuilder::LoadDataLayers(UWorld * InWorld)
```

AST · строки 326–372

```
328 Если (UWorldPartition* WorldPartition = InWorld->GetWorldPartition())
331   Объявляет — UDataLayerManager* DataLayerManager = WorldPartition->GetDataLayerManager();
334   Объявляет — bool bUpdateEditorCells = false;
335   Вызывает DataLayerManager->ForEachDataLayerInstance([&bUpdateEditorCells, this](UDataLayerInstance* DataLayer) { // Forced inclusion const bool bForceIncludeEditorDataLayer = bLoadNonDynamicDataLayers && !DataLayer->IsRuntime(); const bool bForceIncludeInitiallyActivatedRuntimeDataLayer = bIncludeInitiallyActivatedRuntimeDataLayers && DataLayer->IsRuntime() && DataLayer->GetInitialRuntimeState() == EDataLayerRuntimeState::Activated; const bool bIsForceIncluded = IsForceIncludedDataLayer(DataLayer) || bForceIncludeEditorDataLayer || bForceIncludeInitiallyActivatedRuntimeDataLayer; // Forced exclusion const bool bForceExcludeNonInitiallyActivatedRuntimeDataLayer = (bExcludeNonInitiallyActivatedRuntimeDataLayers && DataLayer->IsRuntime()) ? DataLayer->GetInitialRuntimeState() != EDataLayerRuntimeState::Activated : false; const bool bIsForceExcluded = IsForceExcludedDataLayer(DataLayer) || bForceExcludeNonInitiallyActivatedRuntimeDataLayer; // Default state const bool bIsDefaultLoaded = DataLayer->IsLoadedInEditor(); // Final state const bool bShouldBeLoaded = !bIsForceExcluded && (bIsForceIncluded || bIsDefaultLoaded); if (DataLayer->IsLoadedInEditor() != bShouldBeLoaded) { bUpdateEditorCells = true; DataLayer->SetIsLoadedInEditor(bShouldBeLoaded, /*bFromUserChange*/false); if (RequiresCommandletRendering() && bShouldBeLoaded) { DataLayer->SetIsInitiallyVisible(true); } } UE_LOGF(LogWorldPartitionBuilder, Display, "DataLayer '%ls' Loaded: %d", *UDataLayerInstance::GetDataLayerText(DataLayer).ToString(), bShouldBeLoaded ? 1 : 0); return true; })
366   Если (bUpdateEditorCells)
368     Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "DataLayer load state changed refreshing editor cells")
369     Вызывает FDataLayersEditorBroadcast::StaticOnActorDataLayersEditorLoadingStateChanged(false)
```

<a id="sym-1136119"></a>

## UWorldPartitionBuilder::LoadDataLayers::__anon296e45ef0202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 336 · function

```
UWorldPartitionBuilder::LoadDataLayers::__anon296e45ef0202(UDataLayerInstance* DataLayer)
```

Лямбда AST · строки 336–364

```
335 Захват лямбды — [&bUpdateEditorCells, this]
338 Объявляет — const bool bForceIncludeEditorDataLayer = bLoadNonDynamicDataLayers && !DataLayer->IsRuntime();
339 Объявляет — const bool bForceIncludeInitiallyActivatedRuntimeDataLayer = bIncludeInitiallyActivatedRuntimeDataLayers && DataLayer->IsRuntime() && DataLayer->GetInitialRuntimeState() == EDataLayerRuntimeState::Activated;
340 Объявляет — const bool bIsForceIncluded = IsForceIncludedDataLayer(DataLayer) || bForceIncludeEditorDataLayer || bForceIncludeInitiallyActivatedRuntimeDataLayer;
343 Объявляет — const bool bForceExcludeNonInitiallyActivatedRuntimeDataLayer = (bExcludeNonInitiallyActivatedRuntimeDataLayers && DataLayer->IsRuntime()) ? DataLayer->GetInitialRuntimeState() != EDataLayerRuntimeState::Activated : false;
344 Объявляет — const bool bIsForceExcluded = IsForceExcludedDataLayer(DataLayer) || bForceExcludeNonInitiallyActivatedRuntimeDataLayer;
347 Объявляет — const bool bIsDefaultLoaded = DataLayer->IsLoadedInEditor();
350 Объявляет — const bool bShouldBeLoaded = !bIsForceExcluded && (bIsForceIncluded || bIsDefaultLoaded);
351 Если (DataLayer->IsLoadedInEditor() != bShouldBeLoaded)
353   Записывает в bUpdateEditorCells значение true
354   Вызывает DataLayer->SetIsLoadedInEditor(bShouldBeLoaded, /*bFromUserChange*/false)
355   Если (RequiresCommandletRendering() && bShouldBeLoaded)
357     Вызывает DataLayer->SetIsInitiallyVisible(true)
361 Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "DataLayer '%ls' Loaded: %d", *UDataLayerInstance::GetDataLayerText(DataLayer).ToString(), bShouldBeLoaded ? 1 : 0)
363 Возвращает true
```

<a id="sym-1136120"></a>

## UWorldPartitionBuilder::SavePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 374 · function

```
bool UWorldPartitionBuilder::SavePackages(const TArray<UPackage * > & Packages,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings)
```

AST · строки 374–456

```
376 Если (Packages.IsEmpty())
378   Возвращает true
380 Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Saving %d packages...", Packages.Num())
382 Объявляет — const TArray<FString> PackageFilenames = SourceControlHelpers::PackageFilenames(Packages);
384 Объявляет — TArray<FString> PackagesToCheckout;
385 Объявляет — TArray<FString> PackagesToAdd;
386 Объявляет — TArray<FString> PackageNames;
388 Вызывает PackageNames.Reserve(Packages.Num())
389 Вызывает Algo::Transform(Packages, PackageNames, [](UPackage* InPackage) { return InPackage->GetName(); })
392 Объявляет — TStringBuilder<0> PackageNamesString;
393 Вызывает Algo::ForEach(PackageNames, [&PackageNamesString](const FString& InPackageName) { PackageNamesString.Appendf(TEXT("\t%s\n"), *InPackageName); })
394 Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "%ls", PackageNamesString.ToString())
396 Объявляет — bool bSuccess = PackageHelper.GetDesiredStatesForModification(PackageNames, PackagesToCheckout, PackagesToAdd, bErrorsAsWarnings);
397 Если (!bSuccess && !bErrorsAsWarnings)
399   Возвращает false
402 Если (PackagesToCheckout.Num())
404   Если (!PackageHelper.Checkout(PackagesToCheckout, bErrorsAsWarnings))
406     Записывает в bSuccess значение false
407     Если (!bErrorsAsWarnings)
409       Возвращает false
415 Перебор — for (UPackage* PackageToSave : Packages)
417   Вызывает EnsureLoadingComplete(PackageToSave)
420 Вызывает ResetLoaders(TArray<UObject*>(Packages))
422 Цикл — for (int PackageIndex = 0; PackageIndex < Packages.Num(); ++PackageIndex)
424   Объявляет — const FString& PackageFilename = PackageFilenames[PackageIndex];
426   Если (!IPlatformFile::GetPlatformPhysical().IsReadOnly(*PackageFilename))
429     Объявляет — FSavePackageArgs SaveArgs;
430     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
431     Если (!UPackage::SavePackage(Packages[PackageIndex], nullptr, *PackageFilenames[PackageIndex], SaveArgs))
433       Записывает в bSuccess значение false
434       Вызывает FWorldPartitionBuilderLog::Error(bErrorsAsWarnings, FString::Printf(TEXT("Error saving package %s."), *Packages[PackageIndex]->GetName()))
435       Если (!bErrorsAsWarnings)
437         Возвращает false
441   Иначе
443     Вызывает check(bErrorsAsWarnings)
447 Если (PackagesToAdd.Num())
449   Если (!PackageHelper.AddToSourceControl(PackagesToAdd, bErrorsAsWarnings))
451     Возвращает false
455 Возвращает bSuccess
```

<a id="sym-1136121"></a>

## UWorldPartitionBuilder::SavePackages::__anon296e45ef0302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 389 · function

```
UWorldPartitionBuilder::SavePackages::__anon296e45ef0302(UPackage* InPackage)
```

Лямбда AST · строки 389–389

```
389 Захват лямбды — []
389 Возвращает InPackage->GetName()
```

<a id="sym-1136122"></a>

## UWorldPartitionBuilder::SavePackages::__anon296e45ef0402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 393 · function

```
UWorldPartitionBuilder::SavePackages::__anon296e45ef0402(const FString& InPackageName)
```

Лямбда AST · строки 393–393

```
393 Захват лямбды — [&PackageNamesString]
393 Вызывает PackageNamesString.Appendf(TEXT("\t%s\n"), *InPackageName)
```

<a id="sym-1136123"></a>

## UWorldPartitionBuilder::DeletePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 458 · function

```
bool UWorldPartitionBuilder::DeletePackages(const TArray<UPackage * > & Packages,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings)
```

AST · строки 458–463

```
460 Объявляет — TArray<FString> PackagesNames;
461 Вызывает Algo::Transform(Packages, PackagesNames, [](UPackage* InPackage) { return InPackage->GetName(); })
462 Возвращает DeletePackages(PackagesNames, PackageHelper, bErrorsAsWarnings)
```

<a id="sym-1136124"></a>

## UWorldPartitionBuilder::DeletePackages::__anon296e45ef0502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 461 · function

```
UWorldPartitionBuilder::DeletePackages::__anon296e45ef0502(UPackage* InPackage)
```

Лямбда AST · строки 461–461

```
461 Захват лямбды — []
461 Возвращает InPackage->GetName()
```

<a id="sym-1136125"></a>

## UWorldPartitionBuilder::DeletePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 465 · function

```
bool UWorldPartitionBuilder::DeletePackages(const TArray<FString> & PackageNames,FPackageSourceControlHelper & PackageHelper,bool bErrorsAsWarnings)
```

AST · строки 465–474

```
467 Если (PackageNames.Num() > 0)
469   Вызывает UE_LOGF(LogWorldPartitionBuilder, Display, "Deleting %d packages...", PackageNames.Num())
470   Возвращает PackageHelper.Delete(PackageNames, bErrorsAsWarnings)
473 Возвращает true
```

<a id="sym-1136126"></a>

## UWorldPartitionBuilder::AutoSubmitPackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 476 · function

```
bool UWorldPartitionBuilder::AutoSubmitPackages(const TArray<UPackage * > & InModifiedPackages,const FString & InChangelistDescription) const
```

AST · строки 476–480

```
478 Вызывает OnPackagesModified(InModifiedPackages, InChangelistDescription)
479 Возвращает true
```

<a id="sym-1136127"></a>

## UWorldPartitionBuilder::AutoSubmitFiles

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 482 · function

```
bool UWorldPartitionBuilder::AutoSubmitFiles(const TArray<FString> & InModifiedFiles,const FString & InChangelistDescription) const
```

AST · строки 482–486

```
484 Вызывает OnFilesModified(InModifiedFiles, InChangelistDescription)
485 Возвращает true
```

<a id="sym-1136128"></a>

## UWorldPartitionBuilder::OnPackagesModified

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 488 · function

```
bool UWorldPartitionBuilder::OnPackagesModified(const TArray<UPackage * > & InModifiedPackages,const FString & InChangelistDescription) const
```

AST · строки 488–493

```
490 Объявляет — TArray<FString> ModifiedFiles;
491 Вызывает Algo::Transform(InModifiedPackages, ModifiedFiles, [](const UPackage* InPackage) { return USourceControlHelpers::PackageFilename(InPackage); })
492 Возвращает OnFilesModified(ModifiedFiles, InChangelistDescription)
```

<a id="sym-1136129"></a>

## UWorldPartitionBuilder::OnPackagesModified::__anon296e45ef0602

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 491 · function

```
UWorldPartitionBuilder::OnPackagesModified::__anon296e45ef0602(const UPackage* InPackage)
```

Лямбда AST · строки 491–491

```
491 Захват лямбды — []
491 Возвращает USourceControlHelpers::PackageFilename(InPackage)
```

<a id="sym-1136130"></a>

## UWorldPartitionBuilder::OnFilesModified

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 495 · function

```
bool UWorldPartitionBuilder::OnFilesModified(const TArray<FString> & InModifiedFiles,const FString & InChangelistDescription) const
```

AST · строки 495–503

```
497 Если (ModifiedFilesHandler.IsBound())
499   Возвращает ModifiedFilesHandler.Execute(InModifiedFiles, InChangelistDescription)
502 Возвращает true
```

<a id="sym-1136131"></a>

## UWorldPartitionBuilder::SetModifiedFilesHandler

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilder.cpp, строка 505 · function

```
void UWorldPartitionBuilder::SetModifiedFilesHandler(const UWorldPartitionBuilder::FModifiedFilesHandler & InModifiedFilesHandler)
```

Выполняет присваивание ModifiedFilesHandler из InModifiedFilesHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 505–508

```
507 Записывает в ModifiedFilesHandler значение InModifiedFilesHandler
```

<a id="sym-1136132"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldPartitionBuilderSourceControlHelper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1136133"></a>

## FBuilderModifiedFiles::Add

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 19 · function

```
void FBuilderModifiedFiles::Add(EFileOperation FileOp,const FString & File)
```

AST · строки 19–22

```
21 Вызывает Files[FileOp].Add(File)
```

<a id="sym-1136134"></a>

## FBuilderModifiedFiles::Get

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 24 · function

```
const TSet<FString> & FBuilderModifiedFiles::Get(EFileOperation FileOp) const
```

Возвращает результат индексирования Files значением FileOp. Проверка допустимости индекса внутри оператора [] зависит от типа Files.

Границы Ctags · строки 24–27

```
26 Возвращает Files[FileOp]
```

<a id="sym-1136135"></a>

## FBuilderModifiedFiles::Append

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 29 · function

```
void FBuilderModifiedFiles::Append(EFileOperation FileOp,const TArray<FString> & InFiles)
```

AST · строки 29–32

```
31 Вызывает Files[FileOp].Append(InFiles)
```

<a id="sym-1136136"></a>

## FBuilderModifiedFiles::Append

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 34 · function

```
void FBuilderModifiedFiles::Append(const FBuilderModifiedFiles & Other)
```

AST · строки 34–39

```
36 Вызывает Files[EFileOperation::FileAdded].Append(Other.Files[EFileOperation::FileAdded])
37 Вызывает Files[EFileOperation::FileEdited].Append(Other.Files[EFileOperation::FileEdited])
38 Вызывает Files[EFileOperation::FileDeleted].Append(Other.Files[EFileOperation::FileDeleted])
```

<a id="sym-1136137"></a>

## FBuilderModifiedFiles::Empty

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 41 · function

```
void FBuilderModifiedFiles::Empty()
```

AST · строки 41–46

```
43 Вызывает Files[EFileOperation::FileAdded].Empty()
44 Вызывает Files[EFileOperation::FileEdited].Empty()
45 Вызывает Files[EFileOperation::FileDeleted].Empty()
```

<a id="sym-1136138"></a>

## FBuilderModifiedFiles::GetAllFiles

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 48 · function

```
TArray<FString> FBuilderModifiedFiles::GetAllFiles() const
```

AST · строки 48–55

```
50 Объявляет — TArray<FString> AllFiles;
51 Вызывает AllFiles.Append(Files[EFileOperation::FileAdded].Array())
52 Вызывает AllFiles.Append(Files[EFileOperation::FileEdited].Array())
53 Вызывает AllFiles.Append(Files[EFileOperation::FileDeleted].Array())
54 Возвращает AllFiles
```

<a id="sym-1136139"></a>

## FSourceControlHelper::FSourceControlHelper

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 58 · function

```
FSourceControlHelper::FSourceControlHelper(FPackageSourceControlHelper & InPackageHelper,FBuilderModifiedFiles & InModifiedFiles)
```

AST · строки 58–61

```
59 Инициализирует — : PackageHelper(InPackageHelper) , ModifiedFiles(InModifiedFiles)
61 Пустое тело функции.
```

<a id="sym-1136140"></a>

## FSourceControlHelper::~FSourceControlHelper

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 63 · function

```
FSourceControlHelper::~FSourceControlHelper()
```

AST · строки 63–64

```
64 Пустое тело функции.
```

<a id="sym-1136141"></a>

## FSourceControlHelper::GetFilename

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 66 · function

```
FString FSourceControlHelper::GetFilename(const FString & PackageName) const
```

Возвращает результат SourceControlHelpers::PackageFilename с аргументами PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает SourceControlHelpers::PackageFilename(PackageName)
```

<a id="sym-1136142"></a>

## FSourceControlHelper::GetFilename

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 71 · function

```
FString FSourceControlHelper::GetFilename(UPackage * Package) const
```

Возвращает результат SourceControlHelpers::PackageFilename с аргументами Package. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает SourceControlHelpers::PackageFilename(Package)
```

<a id="sym-1136143"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 76 · function

```
bool FSourceControlHelper::Checkout(UPackage * Package) const
```

AST · строки 76–89

```
78 Объявляет — bool bCheckedOut = PackageHelper.Checkout(Package);
79 Если (bCheckedOut)
81   Объявляет — const FString Filename = GetFilename(Package);
82   Объявляет — const bool bAdded = ModifiedFiles.Get(FBuilderModifiedFiles::EFileOperation::FileAdded).Contains(Filename);
83   Если (!bAdded)
85     Вызывает ModifiedFiles.Add(FBuilderModifiedFiles::EFileOperation::FileEdited, Filename)
88 Возвращает bCheckedOut
```

<a id="sym-1136144"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 91 · function

```
bool FSourceControlHelper::Checkout(const FString & Filename) const
```

AST · строки 91–94

```
93 Возвращает Checkout(TArray<FString>({ Filename }))
```

<a id="sym-1136145"></a>

## FSourceControlHelper::Checkout

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 96 · function

```
bool FSourceControlHelper::Checkout(const TArray<FString> & Filenames) const
```

AST · строки 96–111

```
98 Объявляет — bool bCheckedOut = PackageHelper.Checkout(Filenames);
99 Если (bCheckedOut)
101   Перебор — for (const FString& Filename : Filenames)
103     Объявляет — const bool bAdded = ModifiedFiles.Get(FBuilderModifiedFiles::EFileOperation::FileAdded).Contains(Filename);
104     Если (!bAdded)
106       Вызывает ModifiedFiles.Add(FBuilderModifiedFiles::EFileOperation::FileEdited, Filename)
110 Возвращает bCheckedOut
```

<a id="sym-1136146"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 113 · function

```
bool FSourceControlHelper::Add(UPackage * Package) const
```

AST · строки 113–121

```
115 Объявляет — bool bAdded = PackageHelper.AddToSourceControl(Package);
116 Если (bAdded)
118   Вызывает ModifiedFiles.Add(FBuilderModifiedFiles::EFileOperation::FileAdded, GetFilename(Package))
120 Возвращает bAdded
```

<a id="sym-1136147"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 123 · function

```
bool FSourceControlHelper::Add(const FString & Filename) const
```

AST · строки 123–126

```
125 Возвращает Add(TArray<FString>({ Filename }))
```

<a id="sym-1136148"></a>

## FSourceControlHelper::Add

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 128 · function

```
bool FSourceControlHelper::Add(const TArray<FString> & Filenames) const
```

AST · строки 128–136

```
130 Объявляет — bool bAdded = PackageHelper.AddToSourceControl(Filenames);
131 Если (bAdded)
133   Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::EFileOperation::FileAdded, Filenames)
135 Возвращает bAdded
```

<a id="sym-1136149"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 138 · function

```
bool FSourceControlHelper::Delete(const FString & PackageName) const
```

AST · строки 138–146

```
140 Объявляет — bool bDeleted = PackageHelper.Delete(PackageName);
141 Если (bDeleted)
143   Вызывает ModifiedFiles.Add(FBuilderModifiedFiles::EFileOperation::FileDeleted, PackageName)
145 Возвращает bDeleted
```

<a id="sym-1136150"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 148 · function

```
bool FSourceControlHelper::Delete(const TArray<FString> & PackageNames) const
```

AST · строки 148–156

```
150 Объявляет — bool bDeleted = PackageHelper.Delete(PackageNames);
151 Если (bDeleted)
153   Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::EFileOperation::FileDeleted, PackageNames)
155 Возвращает bDeleted
```

<a id="sym-1136151"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 158 · function

```
bool FSourceControlHelper::Delete(UPackage * Package) const
```

AST · строки 158–167

```
160 Объявляет — FString PackageName = GetFilename(Package);
161 Объявляет — bool bDeleted = PackageHelper.Delete(Package);
162 Если (bDeleted)
164   Вызывает ModifiedFiles.Add(FBuilderModifiedFiles::EFileOperation::FileDeleted, PackageName)
166 Возвращает bDeleted
```

<a id="sym-1136152"></a>

## FSourceControlHelper::Delete

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 169 · function

```
bool FSourceControlHelper::Delete(const TArray<UPackage * > & Packages) const
```

AST · строки 169–183

```
171 Объявляет — TArray<FString> PackageNames;
172 Вызывает Algo::Transform(Packages, PackageNames, [this](UPackage* Package) { return GetFilename(Package); })
177 Объявляет — bool bDeleted = PackageHelper.Delete(Packages);
178 Если (bDeleted)
180   Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::FileDeleted, PackageNames)
182 Возвращает bDeleted
```

<a id="sym-1136153"></a>

## FSourceControlHelper::Delete::__anon03f429220102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 173 · function

```
FSourceControlHelper::Delete::__anon03f429220102(UPackage* Package)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [this]
174 Возвращает GetFilename(Package)
```

<a id="sym-1136154"></a>

## FSourceControlHelper::Save

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 185 · function

```
bool FSourceControlHelper::Save(UPackage * Package) const
```

AST · строки 185–188

```
187 Возвращает Save(TArray<UPackage*>({ Package }))
```

<a id="sym-1136155"></a>

## FSourceControlHelper::Save

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 190 · function

```
bool FSourceControlHelper::Save(const TArray<UPackage * > & Packages) const
```

AST · строки 190–250

```
192 Объявляет — TArray<FString> PackagesToCheckout;
193 Объявляет — TArray<FString> PackagesToAdd;
195 Перебор — for (UPackage* Package : Packages)
197   Если (!Package)
199     Возвращает false
202   Объявляет — FString PackageFileName = GetFilename(Package);
203   Если (IPlatformFile::GetPlatformPhysical().FileExists(*PackageFileName))
205     Вызывает PackagesToCheckout.Add(PackageFileName)
207   Иначе
209     Вызывает PackagesToAdd.Add(PackageFileName)
214 Если (PackagesToCheckout.Num() > 0)
216   Если (!Checkout(PackagesToCheckout))
218     Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error checking out packages")
219     Возвращает false
224 Перебор — for (UPackage* Package : Packages)
226   Вызывает Package->MarkAsFullyLoaded()
228   Объявляет — FString PackageFileName = GetFilename(Package);
229   Объявляет — FSavePackageArgs SaveArgs;
230   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
231   Записывает в SaveArgs.SaveFlags значение PackageHelper.UseSourceControl() ? ESaveFlags::SAVE_None : ESaveFlags::SAVE_Async
232   Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
234     Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error saving package %ls.", *Package->GetName())
235     Возвращает false
240 Если (PackagesToAdd.Num() > 0)
242   Если (!Add(PackagesToAdd))
244     Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error adding packages to revision control.")
245     Возвращает false
249 Возвращает true
```

<a id="sym-1136156"></a>

## FSourceControlHelper::Copy

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionBuilderHelpers.cpp, строка 252 · function

```
bool FSourceControlHelper::Copy(const FString & SrcFilePath,const FString & DstFilePath) const
```

AST · строки 252–294

```
254 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
257 Если (!PlatformFile.FileExists(*SrcFilePath))
259   Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Source file does not exist: %ls", *SrcFilePath)
260   Возвращает false
264 Объявляет — const bool bDstExists = PlatformFile.FileExists(*DstFilePath);
267 Если (bDstExists)
269   Если (!Checkout(DstFilePath))
271     Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error checking out destination file %ls.", *DstFilePath)
272     Возвращает false
277 Если (!PlatformFile.CopyFile(*DstFilePath, *SrcFilePath))
279   Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error copying file from %ls to %ls.", *SrcFilePath, *DstFilePath)
280   Возвращает false
284 Если (!bDstExists)
286   Если (!Add(DstFilePath))
288     Вызывает UE_LOGF(LogWorldPartitionBuilderSourceControlHelper, Error, "Error adding file %ls to revision control.", *DstFilePath)
289     Возвращает false
293 Возвращает true
```

<a id="sym-1136157"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionFoliageBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136158"></a>

## UWorldPartitionFoliageBuilder::UWorldPartitionFoliageBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 25 · function

```
UWorldPartitionFoliageBuilder::UWorldPartitionFoliageBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–32

```
26 Инициализирует — : Super(ObjectInitializer) , NewGridSize(0) , bRepair(false)
30 Вызывает GetParamValue("NewGridSize=", NewGridSize)
31 Записывает в bRepair значение HasParam("Repair")
```

<a id="sym-1136159"></a>

## UWorldPartitionFoliageBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 34 · function

```
bool UWorldPartitionFoliageBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 34–384

```
36 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
37 Если (!WorldPartition)
39   Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Failed to retrieve WorldPartition.")
40   Возвращает false
44 Если (bRepair)
46   Если (NewGridSize)
48     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Cannot repair foliage actors while specifying NewGridSize.")
49     Возвращает false
52 Иначе
52   Если (World->GetWorldSettings()->InstancedFoliageGridSize == NewGridSize)
54     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Foliage Grid Size already is %d.", NewGridSize)
55     Возвращает true
57   Иначе
57     Если (NewGridSize == 0)
59       Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Foliage Grid Size is invalid %d. Please specify NewGridSize parameter.", NewGridSize)
60       Возвращает false
63 Если (!bRepair)
65   Если (WorldPartition->GetActorDescContainerCount() > 1)
70     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "FoliageBuilder Commandlet is unsupported on WorldPartition using more than 1 ExternalActor Folder.")
71     Возвращает false
74   Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Changing Foliage Grid Size from %d to %d", World->GetWorldSettings()->InstancedFoliageGridSize, NewGridSize)
78 Вызывает World->GetWorldSettings()->Modify()
80 Записывает в World->GetWorldSettings()->InstancedFoliageGridSize значение NewGridSize
81 Записывает в World->GetWorldSettings()->bIncludeGridSizeInNameForFoliageActors значение true
83 Объявляет — FPackageSourceControlHelper SCCHelper;
84 Объявляет — TArray<FGuid> ExistingActors;
87 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance(WorldPartition, AInstancedFoliageActor::StaticClass(), [&ExistingActors](const FWorldPartitionActorDescInstance* ActorDescInstance) { ExistingActors.Add(ActorDescInstance->GetGuid()); return true; })
93 Объявляет — TMap<UActorPartitionSubsystem::FCellCoord, FGuid> NewActors;
94 Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = World->GetSubsystem<UActorPartitionSubsystem>();
95 Объявляет — int32 NumInstances = 0;
96 Объявляет — int32 NumInstancesProcessed = 0;
106 Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingParams ForEachActorWithLoadingParams;
107 Записывает в ForEachActorWithLoadingParams.ActorClasses значение { AInstancedFoliageActor::StaticClass() }
108 Вызывает ForEachActorWithLoadingParams.ActorGuids.Append(ExistingActors)
110 Вызывает FWorldPartitionHelpers::ForEachActorWithLoading(WorldPartition, [this, World, WorldPartition, ActorPartitionSubsystem, &SCCHelper, &NewActors, &NumInstances, &NumInstancesProcessed](const FWorldPartitionActorDescInstance* ActorDescInstance) { TMap<UFoliageType*, TArray<FFoliageInstance>> FoliageToAdd; FBox InstanceBounds(ForceInit); const FPartitionActorDesc* PartitionActorDesc = (FPartitionActorDesc*)ActorDescInstance->GetActorDesc(); AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(ActorDescInstance->GetActor()); if (!IFA) { UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Foliage actor failed to load: %ls (%ls)", *PartitionActorDesc->GetActorNameString(), *PartitionActorDesc->GetActorPackage().ToString()); return false; } if (bRepair) { FPackageSourceControlHelper PackageHelper; const FDataLayerEditorContext DataLayerEditorContext(World, ActorDescInstance->GetDataLayerInstanceNames().ToArray()); const FActorPartitionIdentifier ActorPartitionIdentifier(PartitionActorDesc->GetActorNativeClass(), IFA->GetGridGuid(), DataLayerEditorContext.GetHash()); const bool bShouldIncludeGridSizeInName = ActorPartitionIdentifier.GetClass()->GetDefaultObject<APartitionActor>()->ShouldIncludeGridSizeInName(World, ActorPartitionIdentifier); const FString ExpectedActorName = APartitionActor::GetActorName(World, ActorPartitionIdentifier, PartitionActorDesc->GridSize, PartitionActorDesc->GridIndexX, PartitionActorDesc->GridIndexY, PartitionActorDesc->GridIndexZ); if (PartitionActorDesc->GetActorName() != ExpectedActorName) { UPackage* PackageToModify = nullptr; UPackage* PackageToDelete = nullptr; UPackage* PackageToAdd = nullptr; UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Repairing invalid foliage actor: %ls->%ls ", *PartitionActorDesc->GetActorNameString(), *ExpectedActorName); const FString ExpectedActorPath = FString::Printf(TEXT("%s.%s"), *World->PersistentLevel->GetPathName(), *ExpectedActorName); if (const FWorldPartitionActorDescInstance* DupActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ExpectedActorPath)) { // Merge with existing FWorldPartitionReference DupActorRef(WorldPartition, DupActorDescInstance->GetGuid()); AInstancedFoliageActor* DupIFA = Cast<AInstancedFoliageActor>(DupActorDescInstance->GetActor()); if (!DupIFA) { UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Foliage actor failed to load: %ls (%ls)", *DupActorDescInstance->GetActorNameString(), *DupActorDescInstance->GetActorPackage().ToString()); return false; } PackageToDelete = IFA->GetPackage(); IFA->ForEachFoliageInfo([DupIFA](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { FFoliageInfo* NewFoliageInfo = nullptr; UFoliageType* NewFoliageType = DupIFA->AddFoliageType(FoliageType, &NewFoliageInfo); for (const FFoliageInstance& Instance : FoliageInfo.Instances) { NewFoliageInfo->AddInstance(NewFoliageType, Instance); } return true; }); PackageToModify = DupIFA->GetPackage(); } else { // Rename existing PackageToDelete = IFA->GetPackage(); IFA->SetPackageExternal(false); IFA->Rename(*ExpectedActorName, nullptr); IFA->SetActorLabel(*ExpectedActorName); IFA->SetPackageExternal(true); PackageToAdd = IFA->GetPackage(); } // Delete if (PackageToDelete && !PackageHelper.Delete(PackageToDelete)) { return false; } // Checkout if (PackageToModify) { FString PackageFileName = SourceControlHelpers::PackageFilename(PackageToModify); if (FPlatformFileManager::Get().GetPlatformFile().FileExists(*PackageFileName)) { if (!PackageHelper.Checkout(PackageToModify)) { return false; } } } // Save auto SavePackage = [](UPackage* PackageToSave) { FString PackageFileName = SourceControlHelpers::PackageFilename(PackageToSave); FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Standalone; return UPackage::SavePackage(PackageToSave, nullptr, *PackageFileName, SaveArgs); }; if (PackageToModify && !SavePackage(PackageToModify)) { return false; } if (PackageToAdd && !SavePackage(PackageToAdd)) { return false; } // Add if (PackageToAdd && !PackageHelper.AddToSourceControl(PackageToAdd)) { return false; } } } else { check(IFA->GetGridSize() != NewGridSize); // Harvest Instances from existing IFA and build up instance bounds UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Processing existing foliage actor: %ls (%ls)", *PartitionActorDesc->GetActorNameString(), *PartitionActorDesc->GetActorPackage().ToString()); IFA->ForEachFoliageInfo([IFA, &FoliageToAdd, &InstanceBounds, &NumInstances](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { check(FoliageType->GetTypedOuter<AInstancedFoliageActor>() == nullptr); FoliageToAdd.FindOrAdd(FoliageType).Append(FoliageInfo.Instances); for (const FFoliageInstance& Instance : FoliageInfo.Instances) { InstanceBounds += Instance.GetInstanceWorldTransform().GetLocation(); } if(FoliageInfo.Instances.Num() > 0) { UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "    FoliageType: %ls Count: %d", *FoliageType->GetName(), FoliageInfo.Instances.Num()); } NumInstances += FoliageInfo.Instances.Num(); return true; }); TMap<UActorPartitionSubsystem::FCellCoord, AInstancedFoliageActor*> IntersectingActors; // Maintain a list of loaded TSet<FWorldPartitionReference> ActorReferences; // Create/Reload new actors FActorPartitionGridHelper::ForEachIntersectingCell(AInstancedFoliageActor::StaticClass(), InstanceBounds, World->PersistentLevel, [&](const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FBox& InCellBounds) { // Create or Get (might have already been created and not GCed) if (AInstancedFoliageActor* NewOrExistingActor = Cast<AInstancedFoliageActor>(ActorPartitionSubsystem->GetActor(AInstancedFoliageActor::StaticClass(), InCellCoord, /*bInCreate=*/true))) { IntersectingActors.Add(InCellCoord, NewOrExistingActor); } else // If we haven't created or found the actor it means it was created/saved/unloaded and should be in the NewActorDescs so we can reload it
				{
					const FGuid& NewActorGuid = NewActors.FindChecked(InCellCoord);
					FWorldPartitionReference Reference(WorldPartition, NewActorGuid);
					ActorReferences.Add(Reference);
					IntersectingActors.Add(InCellCoord, CastChecked<AInstancedFoliageActor>(Reference.GetActor()));
				}

				return true;
			});
                        
			// Maintain list of modified IFAs so we don't save empty intersecting actors TSet<AInstancedFoliageActor*> ModifiedIFAs; // Add Foliage to those actors for (auto& InstancesPerFoliageType : FoliageToAdd) { for (const FFoliageInstance& Instance : InstancesPerFoliageType.Value) { // Here we should get back one of the IntersectingActors that was just created or reloaded so that is why we pass in false to bCreateIfNone AInstancedFoliageActor* ModifiedIFA = AInstancedFoliageActor::Get(World, /*bCreateIfNone=*/false, World->PersistentLevel, Instance.Location); check(ModifiedIFA); ModifiedIFAs.Add(ModifiedIFA); check(ModifiedIFA->GetGridSize() == NewGridSize); FFoliageInfo* NewFoliageInfo = nullptr; UFoliageType* NewFoliageType = ModifiedIFA->AddFoliageType(InstancesPerFoliageType.Key, &NewFoliageInfo); NewFoliageInfo->AddInstance(NewFoliageType, Instance); NumInstancesProcessed++; } } // Save only modified ones for (auto Pair : IntersectingActors) { AInstancedFoliageActor* IntersectingActor = Pair.Value; // No need to save actor as it hasn't changed
				if (!ModifiedIFAs.Contains(IntersectingActor))
				{
					continue;
				}

				UPackage* Package = IntersectingActor->GetExternalPackage();
				check(Package);

				FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
                                
				// Save package
				FSavePackageArgs SaveArgs;
				SaveArgs.TopLevelFlags = RF_Standalone;
				if (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
				{
					UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error saving package %ls.", *Package->GetName());
					return false;
				}

				// Actor Desc didn't exist yet which means we need to add the file to SCC and add it to the new actors descs and reference it so it gets unloaded if (!NewActors.Contains(Pair.Key)) { if (!SCCHelper.AddToSourceControl(Package)) { // It is possible the resave can't checkout everything. Continue processing. UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error adding package to revision control %ls.", *Package->GetName()); return false; } FGuid NewActorGuid = IntersectingActor->GetActorGuid(); FWorldPartitionActorDescInstance* NewActorDescInstance = WorldPartition->GetActorDescInstance(NewActorGuid); check(NewActorDescInstance); NewActors.Add(Pair.Key, NewActorGuid); // Add ref so actor gets unloaded FWorldPartitionReference Reference(WorldPartition, NewActorGuid); ActorReferences.Add(Reference); } UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Saved foliage actor %ls (%ls).", *IntersectingActor->GetName(), *Package->GetName()); } } return true; }, ForEachActorWithLoadingParams)
345 Если (!bRepair)
347   Вызывает check(NumInstances == NumInstancesProcessed)
350   Объявляет — UPackage* WorldSettingsPackage = World->GetWorldSettings()->GetPackage();
351   Если (!SCCHelper.Checkout(WorldSettingsPackage))
353     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error checking out package %ls.", *WorldSettingsPackage->GetName())
354     Возвращает false
359   Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(WorldSettingsPackage);
360   Объявляет — FSavePackageArgs SaveArgs;
361   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
362   Если (!UPackage::SavePackage(World->GetPackage(), nullptr, *PackageFileName, SaveArgs))
364     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error saving package %ls.", *WorldSettingsPackage->GetName())
365     Возвращает false
370   Перебор — for (const FGuid& ActorGuid : ExistingActors)
372     Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid);
373     Вызывает check(ActorDescInstance)
374     Объявляет — const FString PackageToDelete = ActorDescInstance->GetActorPackage().ToString();
375     Если (!SCCHelper.Delete(PackageToDelete))
377       Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error deleting package %ls.", *PackageToDelete)
378       Возвращает false
383 Возвращает true
```

<a id="sym-1136160"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 88 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60102(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [&ExistingActors]
89 Вызывает ExistingActors.Add(ActorDescInstance->GetGuid())
90 Возвращает true
```

<a id="sym-1136161"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 111 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 111–343

```
110 Захват лямбды — [this, World, WorldPartition, ActorPartitionSubsystem, &SCCHelper, &NewActors, &NumInstances, &NumInstancesProcessed]
112 Объявляет — TMap<UFoliageType*, TArray<FFoliageInstance>> FoliageToAdd;
113 Объявляет — FBox InstanceBounds(ForceInit);
115 Объявляет — const FPartitionActorDesc* PartitionActorDesc = (FPartitionActorDesc*)ActorDescInstance->GetActorDesc();
116 Объявляет — AInstancedFoliageActor* IFA = Cast<AInstancedFoliageActor>(ActorDescInstance->GetActor());
117 Если (!IFA)
119   Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Foliage actor failed to load: %ls (%ls)", *PartitionActorDesc->GetActorNameString(), *PartitionActorDesc->GetActorPackage().ToString())
120   Возвращает false
123 Если (bRepair)
125   Объявляет — FPackageSourceControlHelper PackageHelper;
127   Объявляет — const FDataLayerEditorContext DataLayerEditorContext(World, ActorDescInstance->GetDataLayerInstanceNames().ToArray());
128   Объявляет — const FActorPartitionIdentifier ActorPartitionIdentifier(PartitionActorDesc->GetActorNativeClass(), IFA->GetGridGuid(), DataLayerEditorContext.GetHash());
129   Объявляет — const bool bShouldIncludeGridSizeInName = ActorPartitionIdentifier.GetClass()->GetDefaultObject<APartitionActor>()->ShouldIncludeGridSizeInName(World, ActorPartitionIdentifier);
130   Объявляет — const FString ExpectedActorName = APartitionActor::GetActorName(World, ActorPartitionIdentifier, PartitionActorDesc->GridSize, PartitionActorDesc->GridIndexX, PartitionActorDesc->GridIndexY, PartitionActorDesc->GridIndexZ);
133   Если (PartitionActorDesc->GetActorName() != ExpectedActorName)
135     Объявляет — UPackage* PackageToModify = nullptr;
136     Объявляет — UPackage* PackageToDelete = nullptr;
137     Объявляет — UPackage* PackageToAdd = nullptr;
139     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Repairing invalid foliage actor: %ls->%ls ", *PartitionActorDesc->GetActorNameString(), *ExpectedActorName)
141     Объявляет — const FString ExpectedActorPath = FString::Printf(TEXT("%s.%s"), *World->PersistentLevel->GetPathName(), *ExpectedActorName);
143     Если (const FWorldPartitionActorDescInstance* DupActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ExpectedActorPath))
146       Объявляет — FWorldPartitionReference DupActorRef(WorldPartition, DupActorDescInstance->GetGuid());
148       Объявляет — AInstancedFoliageActor* DupIFA = Cast<AInstancedFoliageActor>(DupActorDescInstance->GetActor());
149       Если (!DupIFA)
151         Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Foliage actor failed to load: %ls (%ls)", *DupActorDescInstance->GetActorNameString(), *DupActorDescInstance->GetActorPackage().ToString())
152         Возвращает false
155       Записывает в PackageToDelete значение IFA->GetPackage()
156       Вызывает IFA->ForEachFoliageInfo([DupIFA](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { FFoliageInfo* NewFoliageInfo = nullptr; UFoliageType* NewFoliageType = DupIFA->AddFoliageType(FoliageType, &NewFoliageInfo); for (const FFoliageInstance& Instance : FoliageInfo.Instances) { NewFoliageInfo->AddInstance(NewFoliageType, Instance); } return true; })
168       Записывает в PackageToModify значение DupIFA->GetPackage()
170     Иначе
173       Записывает в PackageToDelete значение IFA->GetPackage()
174       Вызывает IFA->SetPackageExternal(false)
175       Вызывает IFA->Rename(*ExpectedActorName, nullptr)
176       Вызывает IFA->SetActorLabel(*ExpectedActorName)
177       Вызывает IFA->SetPackageExternal(true)
178       Записывает в PackageToAdd значение IFA->GetPackage()
182     Если (PackageToDelete && !PackageHelper.Delete(PackageToDelete))
184       Возвращает false
188     Если (PackageToModify)
190       Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(PackageToModify);
191       Если (FPlatformFileManager::Get().GetPlatformFile().FileExists(*PackageFileName))
193         Если (!PackageHelper.Checkout(PackageToModify))
195           Возвращает false
201     Объявляет — auto SavePackage = [](UPackage* PackageToSave) { FString PackageFileName = SourceControlHelpers::PackageFilename(PackageToSave); FSavePackageArgs SaveArgs; SaveArgs.TopLevelFlags = RF_Standalone; return UPackage::SavePackage(PackageToSave, nullptr, *PackageFileName, SaveArgs); };
209     Если (PackageToModify && !SavePackage(PackageToModify))
211       Возвращает false
214     Если (PackageToAdd && !SavePackage(PackageToAdd))
216       Возвращает false
220     Если (PackageToAdd && !PackageHelper.AddToSourceControl(PackageToAdd))
222       Возвращает false
226 Иначе
228   Вызывает check(IFA->GetGridSize() != NewGridSize)
230   Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Processing existing foliage actor: %ls (%ls)", *PartitionActorDesc->GetActorNameString(), *PartitionActorDesc->GetActorPackage().ToString())
232   Вызывает IFA->ForEachFoliageInfo([IFA, &FoliageToAdd, &InstanceBounds, &NumInstances](UFoliageType* FoliageType, FFoliageInfo& FoliageInfo) { check(FoliageType->GetTypedOuter<AInstancedFoliageActor>() == nullptr); FoliageToAdd.FindOrAdd(FoliageType).Append(FoliageInfo.Instances); for (const FFoliageInstance& Instance : FoliageInfo.Instances) { InstanceBounds += Instance.GetInstanceWorldTransform().GetLocation(); } if(FoliageInfo.Instances.Num() > 0) { UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "    FoliageType: %ls Count: %d", *FoliageType->GetName(), FoliageInfo.Instances.Num()); } NumInstances += FoliageInfo.Instances.Num(); return true; })
250   Объявляет — TMap<UActorPartitionSubsystem::FCellCoord, AInstancedFoliageActor*> IntersectingActors;
253   Объявляет — TSet<FWorldPartitionReference> ActorReferences;
256   Вызывает FActorPartitionGridHelper::ForEachIntersectingCell(AInstancedFoliageActor::StaticClass(), InstanceBounds, World->PersistentLevel, [&](const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FBox& InCellBounds) { // Create or Get (might have already been created and not GCed) if (AInstancedFoliageActor* NewOrExistingActor = Cast<AInstancedFoliageActor>(ActorPartitionSubsystem->GetActor(AInstancedFoliageActor::StaticClass(), InCellCoord, /*bInCreate=*/true))) { IntersectingActors.Add(InCellCoord, NewOrExistingActor); } else // If we haven't created or found the actor it means it was created/saved/unloaded and should be in the NewActorDescs so we can reload it { const FGuid& NewActorGuid = NewActors.FindChecked(InCellCoord); FWorldPartitionReference Reference(WorldPartition, NewActorGuid); ActorReferences.Add(Reference); IntersectingActors.Add(InCellCoord, CastChecked<AInstancedFoliageActor>(Reference.GetActor())); } return true; })
275   Объявляет — TSet<AInstancedFoliageActor*> ModifiedIFAs;
278   Перебор — for (auto& InstancesPerFoliageType : FoliageToAdd)
280     Перебор — for (const FFoliageInstance& Instance : InstancesPerFoliageType.Value)
283       Объявляет — AInstancedFoliageActor* ModifiedIFA = AInstancedFoliageActor::Get(World, /*bCreateIfNone=*/false, World->PersistentLevel, Instance.Location);
284       Вызывает check(ModifiedIFA)
285       Вызывает ModifiedIFAs.Add(ModifiedIFA)
286       Вызывает check(ModifiedIFA->GetGridSize() == NewGridSize)
287       Объявляет — FFoliageInfo* NewFoliageInfo = nullptr;
288       Объявляет — UFoliageType* NewFoliageType = ModifiedIFA->AddFoliageType(InstancesPerFoliageType.Key, &NewFoliageInfo);
289       Вызывает NewFoliageInfo->AddInstance(NewFoliageType, Instance)
290       Операция — NumInstancesProcessed++
295   Перебор — for (auto Pair : IntersectingActors)
297     Объявляет — AInstancedFoliageActor* IntersectingActor = Pair.Value;
299     Если (!ModifiedIFAs.Contains(IntersectingActor))
301       Переходит к следующей итерации — continue;
304     Объявляет — UPackage* Package = IntersectingActor->GetExternalPackage();
305     Вызывает check(Package)
307     Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
310     Объявляет — FSavePackageArgs SaveArgs;
311     Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
312     Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
314       Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error saving package %ls.", *Package->GetName())
315       Возвращает false
319     Если (!NewActors.Contains(Pair.Key))
321       Если (!SCCHelper.AddToSourceControl(Package))
324         Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Error, "Error adding package to revision control %ls.", *Package->GetName())
325         Возвращает false
328       Объявляет — FGuid NewActorGuid = IntersectingActor->GetActorGuid();
329       Объявляет — FWorldPartitionActorDescInstance* NewActorDescInstance = WorldPartition->GetActorDescInstance(NewActorGuid);
330       Вызывает check(NewActorDescInstance)
331       Вызывает NewActors.Add(Pair.Key, NewActorGuid)
334       Объявляет — FWorldPartitionReference Reference(WorldPartition, NewActorGuid);
335       Вызывает ActorReferences.Add(Reference)
338     Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "Saved foliage actor %ls (%ls).", *IntersectingActor->GetName(), *Package->GetName())
342 Возвращает true
```

<a id="sym-1136162"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 157 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60302(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 157–167

```
156 Захват лямбды — [DupIFA]
158 Объявляет — FFoliageInfo* NewFoliageInfo = nullptr;
159 Объявляет — UFoliageType* NewFoliageType = DupIFA->AddFoliageType(FoliageType, &NewFoliageInfo);
161 Перебор — for (const FFoliageInstance& Instance : FoliageInfo.Instances)
163   Вызывает NewFoliageInfo->AddInstance(NewFoliageType, Instance)
166 Возвращает true
```

<a id="sym-1136163"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 202 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60402(UPackage* PackageToSave)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — []
203 Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(PackageToSave);
204 Объявляет — FSavePackageArgs SaveArgs;
205 Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
206 Возвращает UPackage::SavePackage(PackageToSave, nullptr, *PackageFileName, SaveArgs)
```

<a id="sym-1136164"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 233 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60502(UFoliageType* FoliageType, FFoliageInfo& FoliageInfo)
```

Лямбда AST · строки 233–248

```
232 Захват лямбды — [IFA, &FoliageToAdd, &InstanceBounds, &NumInstances]
234 Вызывает check(FoliageType->GetTypedOuter<AInstancedFoliageActor>() == nullptr)
235 Вызывает FoliageToAdd.FindOrAdd(FoliageType).Append(FoliageInfo.Instances)
236 Перебор — for (const FFoliageInstance& Instance : FoliageInfo.Instances)
238   Обновляет InstanceBounds операцией += с Instance.GetInstanceWorldTransform().GetLocation()
241 Если (FoliageInfo.Instances.Num() > 0)
243   Вызывает UE_LOGF(LogWorldPartitionFoliageBuilder, Display, "    FoliageType: %ls Count: %d", *FoliageType->GetName(), FoliageInfo.Instances.Num())
245 Обновляет NumInstances операцией += с FoliageInfo.Instances.Num()
247 Возвращает true
```

<a id="sym-1136165"></a>

## UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60602

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionFoliageBuilder.cpp, строка 257 · function

```
UWorldPartitionFoliageBuilder::RunInternal::__anon9d3cfcc60202::__anon9d3cfcc60602(const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FBox& InCellBounds)
```

Лямбда AST · строки 257–272

```
256 Захват лямбды — [&]
259 Если (AInstancedFoliageActor* NewOrExistingActor = Cast<AInstancedFoliageActor>(ActorPartitionSubsystem->GetActor(AInstancedFoliageActor::StaticClass(), InCellCoord, /*bInCreate=*/true)))
261   Вызывает IntersectingActors.Add(InCellCoord, NewOrExistingActor)
263 Иначе
265   Объявляет — const FGuid& NewActorGuid = NewActors.FindChecked(InCellCoord);
266   Объявляет — FWorldPartitionReference Reference(WorldPartition, NewActorGuid);
267   Вызывает ActorReferences.Add(Reference)
268   Вызывает IntersectingActors.Add(InCellCoord, CastChecked<AInstancedFoliageActor>(Reference.GetActor()))
271 Возвращает true
```

<a id="sym-1136166"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 62 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionHLODsBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136167"></a>

## GetHLODBuilderFolderName

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 68 · function

```
FString GetHLODBuilderFolderName(uint32 BuilderIndex)
```

AST · строки 68–68

```
68 Возвращает FString::Printf(TEXT("HLODBuilder%d"), BuilderIndex)
```

<a id="sym-1136168"></a>

## GetToSubmitFolderName

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 69 · function

```
FString GetToSubmitFolderName()
```

Возвращает результат TEXT с аргументами "ToSubmit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает TEXT("ToSubmit")
```

<a id="sym-1136169"></a>

## GetDistributedBuildBaseDir

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 70 · function

```
FString GetDistributedBuildBaseDir()
```

AST · строки 70–70

```
70 Возвращает FPaths::ProjectIntermediateDir() / DistributedBuildWorkingDirName / TEXT("")
```

<a id="sym-1136170"></a>

## CacheUnsavedHLODActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 72 · function

```
void CacheUnsavedHLODActors(UWorld * InWorld,TMap<FGuid,TWeakObjectPtr<AWorldPartitionHLOD>> & OutUnsavedHLODActors)
```

AST · строки 72–87

```
74 Если (InWorld)
76   Цикл — for (TActorIterator<AWorldPartitionHLOD> It(InWorld); It; ++It)
78     Если (UPackage* Package = It->GetPackage())
80       Если (Package->IsDirty())
82         Вызывает OutUnsavedHLODActors.Add(It->GetActorGuid(), *It)
```

<a id="sym-1136171"></a>

## BuildEvaluationStats::FStats::Print

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 102 · function

```
void BuildEvaluationStats::FStats::Print(const FString & StatsName)
```

AST · строки 102–117

```
104 Если (Evaluated > 0)
106   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "##### BuildEvaluationStats: %ls ####", *StatsName)
107   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * Evaluated = %d", Evaluated)
108   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * ReusedFromParentBranch = %d", ReusedFromParentBranch)
109   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * NotFoundInParentBranch = %d", NotFoundInParentBranch)
110   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * Built = %d", Built)
111   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * DataSyncedBytes = %lld", DataSyncedBytes)
112   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * TimeEvaluate = %f", TimeEvaluate)
113   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * TimeSyncParent = %f", TimeSyncParent)
114   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, " * TimeLoadParent = %f", TimeLoadParent)
115   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "###############################")
```

<a id="sym-1136172"></a>

## BuildEvaluationStats::FStats::operator +=

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 119 · function

```
FStats & BuildEvaluationStats::FStats::operator +=(const FStats & Other)
```

Границы Ctags · строки 119–130

```
121 Обновляет Evaluated операцией += с Other.Evaluated
122 Обновляет ReusedFromParentBranch операцией += с Other.ReusedFromParentBranch
123 Обновляет NotFoundInParentBranch операцией += с Other.NotFoundInParentBranch
124 Обновляет Built операцией += с Other.Built
125 Обновляет DataSyncedBytes операцией += с Other.DataSyncedBytes
126 Обновляет TimeEvaluate операцией += с Other.TimeEvaluate
127 Обновляет TimeSyncParent операцией += с Other.TimeSyncParent
128 Обновляет TimeLoadParent операцией += с Other.TimeLoadParent
129 Возвращает *this
```

<a id="sym-1136173"></a>

## BuildEvaluationStats::PrintStats

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 135 · function

```
void BuildEvaluationStats::PrintStats()
```

AST · строки 135–146

```
137 Объявляет — FStats StatsGlobal;
139 Перебор — for (auto [LayerName, Stats] : StatsByHLODLayer)
141   Обновляет StatsGlobal операцией += с Stats
142   Вызывает Stats.Print(LayerName.ToString())
145 Вызывает StatsGlobal.Print("Global")
```

<a id="sym-1136174"></a>

## UWorldPartitionHLODsBuilder::UWorldPartitionHLODsBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 151 · function

```
UWorldPartitionHLODsBuilder::UWorldPartitionHLODsBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 151–196

```
152 Инициализирует — : Super(ObjectInitializer) , BuilderIdx(INDEX_NONE) , BuilderCount(INDEX_NONE) , bBuildingStandaloneHLOD(false) , bUseSlowTask(false) , bSaveActors(true) , bConsiderUnsavedHLODActors(false)
160 Если (!IsTemplate())
162   Записывает в BuildOptions значение HasParam("SetupHLODs") ? EHLODBuildStep::HLOD_Setup : EHLODBuildStep::None
163   Обновляет BuildOptions операцией |= с HasParam("BuildHLODs") ? EHLODBuildStep::HLOD_Build : EHLODBuildStep::None
164   Обновляет BuildOptions операцией |= с HasParam("RebuildHLODs") ? EHLODBuildStep::HLOD_Build : EHLODBuildStep::None
165   Обновляет BuildOptions операцией |= с HasParam("DeleteHLODs") ? EHLODBuildStep::HLOD_Delete : EHLODBuildStep::None
166   Обновляет BuildOptions операцией |= с HasParam("FinalizeHLODs") ? EHLODBuildStep::HLOD_Finalize : EHLODBuildStep::None
167   Обновляет BuildOptions операцией |= с HasParam("DumpStats") ? EHLODBuildStep::HLOD_Stats : EHLODBuildStep::None
169   Записывает в bResumeBuild значение GetParamValue("ResumeBuild=", ResumeBuildIndex)
171   Записывает в bDistributedBuild значение HasParam("DistributedBuild")
172   Записывает в bForceBuild значение HasParam("RebuildHLODs")
173   Записывает в bReportOnly значение HasParam("ReportOnly")
174   Записывает в bReuseParentBranchHLODs значение HasParam("ReuseParentBranchHLODs")
176   Вызывает GetParamValue("BuildManifest=", BuildManifest)
177   Вызывает GetParamValue("BuilderIdx=", BuilderIdx)
178   Вызывает GetParamValue("BuilderCount=", BuilderCount)
179   Вызывает GetParamValue("BuildHLODLayer=", HLODLayerToBuild)
180   Вызывает GetParamValue("BuildSingleHLOD=", HLODActorToBuild)
182   Если (!HLODActorToBuild.IsNone() || !HLODLayerToBuild.IsNone())
184     Обновляет BuildOptions операцией |= с EHLODBuildStep::HLOD_Build
185     Записывает в bForceBuild значение bForceBuild || !HLODActorToBuild.IsNone()
189   Если (BuildOptions == EHLODBuildStep::None)
191     Записывает в BuildOptions значение EHLODBuildStep::HLOD_Setup | EHLODBuildStep::HLOD_Build
194   Вызывает UExternalDataLayerEngineSubsystem::Get().OnExternalDataLayerOverrideInjection.AddUObject(this, &UWorldPartitionHLODsBuilder::AllowExternalDataLayerInjection)
```

<a id="sym-1136175"></a>

## UWorldPartitionHLODsBuilder::BuildWithFilters

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 198 · function

```
bool UWorldPartitionHLODsBuilder::BuildWithFilters(UWorld * InWorld,const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters)
```

AST · строки 198–256

```
200 Объявляет — bool bResult = false;
203 Если (InWorld->GetPackage()->HasAnyPackageFlags(PKG_NewlyCreated))
205   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("NewMap", "New world must be saved before performing this operation."))
206   Возвращает false
209 Объявляет — bool bUnsavedActorsPassingFilters = false;
210 Цикл — for (TActorIterator<AActor> It(InWorld); It; ++It)
212   Объявляет — AActor* Actor = *It;
213   Если (Actor && !Actor->IsA<AWorldPartitionHLOD>() && Actor->GetPackage()->IsDirty())
215     Объявляет — FBox RuntimeBounds;
216     Объявляет — FBox EditorBounds;
217     Вызывает Actor->GetStreamingBounds(RuntimeBounds, EditorBounds)
219     Объявляет — FHLODCreationFilterContext FilterContext;
220     Записывает в FilterContext.Bounds значение RuntimeBounds
221     Если (UE::HLOD::CreationFilter::PassesFilters(InFilters, FilterContext))
223       Записывает в bUnsavedActorsPassingFilters значение true
224       Выходит из ближайшего цикла или switch — break;
229 Если (bUnsavedActorsPassingFilters)
231   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, LOCTEXT("HLODBuildUnsavedActorsMessage", "There are unsaved actors that won't be included in this HLOD build. Do you want to continue?"));
234   Если (Response == EAppReturnType::No || Response == EAppReturnType::Cancel)
236     Возвращает false
240 Объявляет — UWorldPartitionHLODsBuilder* Builder = NewObject<UWorldPartitionHLODsBuilder>(GetTransientPackage(), UWorldPartitionHLODsBuilder::StaticClass());
241 Вызывает Builder->SetUseSlowTask(true)
242 Вызывает Builder->SetSaveActors(false)
243 Вызывает Builder->SetConsiderUnsavedHLODActors(true)
244 Вызывает Builder->SetFilters(InFilters)
247 Объявляет — FGCObjectScopeGuard BuilderGuard(Builder);
248 Записывает в bResult значение Builder->RunBuilder(InWorld)
251 Вызывает GEditor->RedrawLevelEditingViewports()
253 Вызывает GetOnWorldPartitionHLODBuildWithFiltersCompleted().Broadcast()
255 Возвращает bResult
```

<a id="sym-1136176"></a>

## UWorldPartitionHLODsBuilder::AllowExternalDataLayerInjection

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 258 · function

```
void UWorldPartitionHLODsBuilder::AllowExternalDataLayerInjection(const UWorld * InWorld,const UExternalDataLayerAsset * InExternalDataLayerAsset,bool & bOutAllowInjection)
```

Выполняет присваивание bOutAllowInjection из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–262

```
261 Записывает в bOutAllowInjection значение true
```

<a id="sym-1136177"></a>

## UWorldPartitionHLODsBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 264 · function

```
bool UWorldPartitionHLODsBuilder::RequiresCommandletRendering() const
```

Возвращает результат EnumHasAnyFlags с аргументами BuildOptions, EHLODBuildStep::HLOD_Build. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–269

```
268 Возвращает EnumHasAnyFlags(BuildOptions, EHLODBuildStep::HLOD_Build)
```

<a id="sym-1136178"></a>

## UWorldPartitionHLODsBuilder::ShouldRunStep

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 271 · function

```
bool UWorldPartitionHLODsBuilder::ShouldRunStep(const EHLODBuildStep BuildStep) const
```

AST · строки 271–274

```
273 Возвращает (BuildOptions & BuildStep) == BuildStep
```

<a id="sym-1136179"></a>

## UWorldPartitionHLODsBuilder::ValidateParams

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 276 · function

```
bool UWorldPartitionHLODsBuilder::ValidateParams() const
```

AST · строки 276–315

```
278 Если (ShouldRunStep(EHLODBuildStep::HLOD_Setup) && IsUsingBuildManifest())
280   Если (BuilderCount <= 0)
282     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Missing parameter -BuilderCount=N (where N > 0), exiting...")
283     Возвращает false
287 Если (ShouldRunStep(EHLODBuildStep::HLOD_Build) && IsUsingBuildManifest())
289   Если (BuilderIdx < 0)
291     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Missing parameter -BuilderIdx=i, exiting...")
292     Возвращает false
295   Если (!FPaths::FileExists(BuildManifest))
297     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Build manifest file \"%ls\" not found, exiting...", *BuildManifest)
298     Возвращает false
301   Объявляет — FString CurrentEngineVersion = FEngineVersion::Current().ToString();
302   Объявляет — FString ManifestEngineVersion = TEXT("unknown");
304   Объявляет — FConfigFile ConfigFile;
305   Вызывает ConfigFile.Read(BuildManifest)
306   Вызывает ConfigFile.GetString(TEXT("General"), TEXT("EngineVersion"), ManifestEngineVersion)
307   Если (ManifestEngineVersion != CurrentEngineVersion)
309     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Build manifest engine version doesn't match current engine version (%ls vs %ls), exiting...", *ManifestEngineVersion, *CurrentEngineVersion)
310     Возвращает false
314 Возвращает true
```

<a id="sym-1136180"></a>

## GetDistributedBuildWorkingDir

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 317 · function

```
FString GetDistributedBuildWorkingDir(UWorld * InWorld)
```

AST · строки 317–321

```
319 Объявляет — uint32 WorldPackageHash = GetTypeHash(InWorld->GetPackage()->GetFullName());
320 Возвращает FString::Printf(TEXT("%s%08x"), *GetDistributedBuildBaseDir(), WorldPackageHash)
```

<a id="sym-1136181"></a>

## UWorldPartitionHLODsBuilder::ShouldProcessWorld

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 323 · function

```
bool UWorldPartitionHLODsBuilder::ShouldProcessWorld(UWorld * InWorld) const
```

AST · строки 323–347

```
325 Объявляет — bool bShouldProcessWorld = true;
329 Если (bDistributedBuild && ShouldRunStep(EHLODBuildStep::HLOD_Build))
331   Объявляет — const FString BuildManifestDirName = GetDistributedBuildWorkingDir(InWorld);
332   Объявляет — const FString BuildManifestFileName = BuildManifestDirName / DistributedBuildManifestName;
334   Объявляет — FConfigFile ConfigFile;
335   Вызывает ConfigFile.Read(BuildManifestFileName)
337   Объявляет — FString SectionName = GetHLODBuilderFolderName(BuilderIdx);
339   Объявляет — const FConfigSection* ConfigSection = ConfigFile.FindSection(SectionName);
340   Если (!ConfigSection || ConfigSection->IsEmpty())
342     Записывает в bShouldProcessWorld значение false
346 Возвращает bShouldProcessWorld
```

<a id="sym-1136182"></a>

## UWorldPartitionHLODsBuilder::ShouldProcessAdditionalWorlds

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 349 · function

```
bool UWorldPartitionHLODsBuilder::ShouldProcessAdditionalWorlds(UWorld * InWorld,TArray<FString> & OutPackageNames) const
```

AST · строки 349–375

```
353 Если (ShouldRunStep(EHLODBuildStep::HLOD_Build) == false)
355   Возвращает false
358 Объявляет — UWorldPartition* WP = InWorld->GetWorldPartition();
359 Если (WP && WP->HasStandaloneHLOD() && WP->RuntimeHash)
361   Объявляет — FString FolderPath, PackagePrefix;
362   Вызывает UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(InWorld->GetPackage()->GetName(), FolderPath, PackagePrefix)
364   Объявляет — int32 HLODDepth = WP->RuntimeHash->ComputeHLODHierarchyDepth();
366   Цикл — for (int32 HLODSetupIndex = 0; HLODSetupIndex < HLODDepth; HLODSetupIndex++)
368     Объявляет — const FString HLODLevelPackageName = FString::Printf(TEXT("%s/%s%d"), *FolderPath, *PackagePrefix, HLODSetupIndex);
369     Вызывает OutPackageNames.Add(HLODLevelPackageName)
372   Возвращает true
374 Возвращает false
```

<a id="sym-1136183"></a>

## UWorldPartitionHLODsBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 377 · function

```
bool UWorldPartitionHLODsBuilder::PreWorldInitialization(UWorld * InWorld,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 377–407

```
379 Если (bDistributedBuild)
381   Записывает в DistributedBuildWorkingDir значение GetDistributedBuildWorkingDir(InWorld)
382   Записывает в DistributedBuildManifest значение DistributedBuildWorkingDir / DistributedBuildManifestName
384   Если (!BuildManifest.IsEmpty())
386     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Warning, "Ignoring parameter -BuildManifest when a distributed build is performed")
389   Записывает в BuildManifest значение DistributedBuildManifest
392 Если (!ValidateParams())
394   Возвращает false
397 Объявляет — bool bRet = true;
400 Если (IsDistributedBuild() && (ShouldRunStep(EHLODBuildStep::HLOD_Build) || ShouldRunStep(EHLODBuildStep::HLOD_Finalize)))
402   Объявляет — FString WorkingDirFolder = ShouldRunStep(EHLODBuildStep::HLOD_Build) ? GetHLODBuilderFolderName(BuilderIdx) : GetToSubmitFolderName();
403   Записывает в bRet значение CopyFilesFromWorkingDir(WorkingDirFolder)
406 Возвращает bRet
```

<a id="sym-1136184"></a>

## UWorldPartitionHLODsBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 409 · function

```
bool UWorldPartitionHLODsBuilder::RunInternal(UWorld * InWorld,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 409–466

```
411 Записывает в World значение InWorld
412 Записывает в WorldPartition значение World->GetWorldPartition()
414 Объявляет — FScopedSlowTask SlowTask(2.f, LOCTEXT("BuildingHLODs", "Building HLODs..."), bUseSlowTask);
415 Вызывает SlowTask.MakeDialog(true)
417 Если (WorldPartition != nullptr)
419   Записывает в bBuildingStandaloneHLOD значение WorldPartition->HasStandaloneHLOD()
422 Если (IsRunningCommandlet())
425   Вызывает FLevelStreamingGCHelper::EnableForCommandlet()
428 Записывает в SourceControlHelper значение new FSourceControlHelper(PackageHelper, ModifiedFiles)
430 Объявляет — bool bRet = true;
432 Если (bRet && ShouldRunStep(EHLODBuildStep::HLOD_Setup))
434   Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("SetupHLODActors", "Setup HLOD Actors"))
435   Записывает в bRet значение SetupHLODActors()
438 Если (!bReportOnly)
440   Если (bRet && ShouldRunStep(EHLODBuildStep::HLOD_Build))
442     Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("BuildHLODActors", "Build HLOD Actors"))
443     Записывает в bRet значение BuildHLODActors()
446   Если (bRet && ShouldRunStep(EHLODBuildStep::HLOD_Delete))
448     Записывает в bRet значение DeleteHLODActors()
451   Если (bRet && ShouldRunStep(EHLODBuildStep::HLOD_Finalize))
453     Записывает в bRet значение SubmitHLODActors()
456   Если (bRet && ShouldRunStep(EHLODBuildStep::HLOD_Stats))
458     Записывает в bRet значение DumpStats()
462 Записывает в WorldPartition значение nullptr
463 Операция — delete SourceControlHelper
465 Возвращает bRet
```

<a id="sym-1136185"></a>

## UWorldPartitionHLODsBuilder::SetupHLODActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 468 · function

```
bool UWorldPartitionHLODsBuilder::SetupHLODActors()
```

AST с фрагментами · строки 468–698

```
471 Если (WorldPartition && !WorldPartition->IsStandaloneHLODWorld())
473   Объявляет — auto ActorFolderAddedDelegateHandle = GEngine->OnActorFolderAdded().AddLambda([this](UActorFolder* InActorFolder) { UPackage* ActorFolderPackage = InActorFolder->GetPackage(); const bool bIsTempPackage = FPackageName::IsTempPackage(ActorFolderPackage->GetName()); if (!bIsTempPackage && InActorFolder->IsInitiallyExpanded()) { // We don't want the HLOD folders to be expanded by default InActorFolder->SetIsInitiallyExpanded(false); SourceControlHelper->Save(InActorFolder->GetPackage()); } });
485   Операция — ON_SCOPE_EXIT { GEngine->OnActorFolderAdded().Remove(ActorFolderAddedDelegateHandle); }
490   Объявляет — UWorldPartition::FSetupHLODActorsParams SetupHLODActorsParams = UWorldPartition::FSetupHLODActorsParams() .SetSourceControlHelper(SourceControlHelper) .SetReportOnly(bReportOnly) .SetConsiderUnsavedHLODActors(bConsiderUnsavedHLODActors) .SetSaveActors(bSaveActors) .SetFilters(Filters);
497   Вызывает WorldPartition->SetupHLODActors(SetupHLODActorsParams)
499   Если (bBuildingStandaloneHLOD)
502     Записывает в AdditionalWorldPartitionsForStandaloneHLOD значение MoveTemp(SetupHLODActorsParams.OutAdditionalWorldPartitionsForStandaloneHLOD)
503     Если (IsDistributedBuild())
506       Вызывает StandaloneHLODWorkingDirs.SetNum(AdditionalWorldPartitionsForStandaloneHLOD.Num())
507       Цикл — for (int32 Index = 0; Index < StandaloneHLODWorkingDirs.Num(); Index++)
509         Записывает в StandaloneHLODWorkingDirs[Index] значение GetDistributedBuildWorkingDir(AdditionalWorldPartitionsForStandaloneHLOD[Index]->GetWorld())
514     Объявляет — FDirectoryWatcherModule& DirectoryWatcherModule = FModuleManager::Get().LoadModuleChecked<FDirectoryWatcherModule>(TEXT("DirectoryWatcher"));
515     Вызывает DirectoryWatcherModule.Get()->Tick(-1.0f)
517     Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
518     Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
520     Перебор — for (const TObjectPtr<UWorldPartition>& AdditionalWorldPartition : AdditionalWorldPartitionsForStandaloneHLOD)
522       Объявляет — FString WorldName = AdditionalWorldPartition->GetWorld()->GetPackage()->GetName();
523       Объявляет — TArray<FString> ExternalObjectsPaths = ULevel::GetExternalObjectsPaths(WorldName);
525       Вызывает AssetRegistry.ScanModifiedAssetFiles({WorldName})
526       Вызывает AssetRegistry.ScanPathsSynchronous(ExternalObjectsPaths, true)
531   Если (IsDistributedBuild())
533     Вызывает IFileManager::Get().DeleteDirectory(*DistributedBuildWorkingDir, false, true)
536   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### World HLOD actors ####")
538   Объявляет — int32 NumActors = 0;
539   Объявляет — TFunction<void(UWorldPartition*)> ListHLODActors = [&NumActors, bConsiderUnsavedHLODActors = bConsiderUnsavedHLODActors](UWorldPartition* WorldPartitionToProcess) { for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartitionToProcess); HLODIterator; ++HLODIterator) { FWorldPartitionActorDescInstance* HLODActorDescInstance = *HLODIterator; FString PackageName = HLODActorDescInstance->GetActorPackage().ToString(); UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "    [%d] %ls", NumActors, *PackageName); NumActors++; } if (bConsiderUnsavedHLODActors) { if (UWorld* World = WorldPartitionToProcess->GetWorld()) { for (TActorIterator<AWorldPartitionHLOD> It(World); It; ++It) { if (!WorldPartitionToProcess->GetActorDescInstance(It->GetActorGuid())) { UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "    [%d] %ls", NumActors, *It->GetPackage()->GetName()); NumActors++; } } } } };
567   Вызывает ListHLODActors(WorldPartition)
569   Если (bBuildingStandaloneHLOD)
571     Перебор — for (const TObjectPtr<UWorldPartition>& AdditionalWorldPartition : AdditionalWorldPartitionsForStandaloneHLOD)
573       Вызывает ListHLODActors(AdditionalWorldPartition)
577   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### World contains %d HLOD actors ####", NumActors)
580 Если (IsUsingBuildManifest())
584   Объявляет — TMap<FString, TPair<int32, int32>> FilesToBuilderAndWorldIndexMap;
585   Объявляет — bool bGenerated = GenerateBuildManifest(FilesToBuilderAndWorldIndexMap);
586   Если (!bGenerated)
588     Возвращает false
592   Если (IsDistributedBuild())
597     Объявляет — bool bCollectGarbage = false;
598     Если (WorldPartition)
600       Вызывает WorldPartition->Uninitialize()
601       Записывает в bCollectGarbage значение true
605     Перебор — for (const TObjectPtr<UWorldPartition>& AdditionalWorldPartition : AdditionalWorldPartitionsForStandaloneHLOD)
607       Если (AdditionalWorldPartition)
609         Вызывает AdditionalWorldPartition->Uninitialize()
610         Записывает в bCollectGarbage значение true
613     Вызывает AdditionalWorldPartitionsForStandaloneHLOD.Empty()
615     Если (bCollectGarbage)
617       Вызывает FWorldPartitionHelpers::DoCollectGarbage()
620     Объявляет — TArray<TArray<FBuilderModifiedFiles>> BuildersFilesPerWorld;
621     Вызывает BuildersFilesPerWorld.SetNum(bBuildingStandaloneHLOD ? StandaloneHLODWorkingDirs.Num() : 1)
622     Перебор — for (TArray<FBuilderModifiedFiles>& BuildersFiles : BuildersFilesPerWorld)
624       Вызывает BuildersFiles.SetNum(BuilderCount)
627     Цикл — for (int32 i = 0; i < FBuilderModifiedFiles::EFileOperation::NumFileOperations; i++)
629       Объявляет — FBuilderModifiedFiles::EFileOperation FileOp = (FBuilderModifiedFiles::EFileOperation)i;
630       Перебор — for (const FString& ModifiedFile : ModifiedFiles.Get(FileOp))
634         Объявляет — TPair<int32, int32>* Idx = FilesToBuilderAndWorldIndexMap.Find(ModifiedFile);
635         Если (Idx)
637           Вызывает BuildersFilesPerWorld[Idx->Value][Idx->Key].Add(FileOp, ModifiedFile)
639         Иначе
642           Вызывает BuildersFilesPerWorld[0].Last().Add(FileOp, ModifiedFile)
648     Объявляет — TArray<FString> BuildProducts;
651     Цикл — for (int32 WorldIndex = 0; WorldIndex < BuildersFilesPerWorld.Num(); WorldIndex++)
653       Объявляет — FString WorkingDir;
654       Если (bBuildingStandaloneHLOD)
656         Записывает в WorkingDir значение StandaloneHLODWorkingDirs[WorldIndex]
658       Иначе
660         Записывает в WorkingDir значение DistributedBuildWorkingDir
663       Цикл — for (int32 Idx = 0; Idx < BuilderCount; Idx++)
665         Если (!CopyFilesToWorkingDir(GetHLODBuilderFolderName(Idx), BuildersFilesPerWorld[WorldIndex][Idx], WorkingDir, BuildProducts))
667           Возвращает false
674     Объявляет — FString RelativeBuildManifest = BuildManifest;
675     Вызывает FPaths::MakePathRelativeTo(RelativeBuildManifest, *GetDistributedBuildBaseDir())
676     Вызывает BuildProducts.Add(RelativeBuildManifest)
679     Если (!AddBuildProducts(BuildProducts))
681       Возвращает false
687 Перебор — for (const TObjectPtr<UWorldPartition>& AdditionalWorldPartition : AdditionalWorldPartitionsForStandaloneHLOD)
689   Если (AdditionalWorldPartition)
691     Вызывает AdditionalWorldPartition->Uninitialize()
694 Вызывает AdditionalWorldPartitionsForStandaloneHLOD.Empty()
695 Вызывает FWorldPartitionHelpers::DoCollectGarbage()
697 Возвращает true
```

<a id="sym-1136186"></a>

## UWorldPartitionHLODsBuilder::SetupHLODActors::__anon3f8b76690102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 474 · function

```
UWorldPartitionHLODsBuilder::SetupHLODActors::__anon3f8b76690102(UActorFolder* InActorFolder)
```

Лямбда AST · строки 474–483

```
473 Захват лямбды — [this]
475 Объявляет — UPackage* ActorFolderPackage = InActorFolder->GetPackage();
476 Объявляет — const bool bIsTempPackage = FPackageName::IsTempPackage(ActorFolderPackage->GetName());
477 Если (!bIsTempPackage && InActorFolder->IsInitiallyExpanded())
480   Вызывает InActorFolder->SetIsInitiallyExpanded(false)
481   Вызывает SourceControlHelper->Save(InActorFolder->GetPackage())
```

<a id="sym-1136187"></a>

## UWorldPartitionHLODsBuilder::SetupHLODActors::__anon3f8b76690202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 540 · function

```
UWorldPartitionHLODsBuilder::SetupHLODActors::__anon3f8b76690202(UWorldPartition* WorldPartitionToProcess)
```

Лямбда AST · строки 540–565

```
539 Захват лямбды — [&NumActors, bConsiderUnsavedHLODActors = bConsiderUnsavedHLODActors]
541 Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartitionToProcess); HLODIterator; ++HLODIterator)
543   Объявляет — FWorldPartitionActorDescInstance* HLODActorDescInstance = *HLODIterator;
544   Объявляет — FString PackageName = HLODActorDescInstance->GetActorPackage().ToString();
546   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "    [%d] %ls", NumActors, *PackageName)
548   Операция — NumActors++
551 Если (bConsiderUnsavedHLODActors)
553   Если (UWorld* World = WorldPartitionToProcess->GetWorld())
555     Цикл — for (TActorIterator<AWorldPartitionHLOD> It(World); It; ++It)
557       Если (!WorldPartitionToProcess->GetActorDescInstance(It->GetActorGuid()))
559         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "    [%d] %ls", NumActors, *It->GetPackage()->GetName())
560         Операция — NumActors++
```

<a id="sym-1136188"></a>

## UWorldPartitionHLODsBuilder::BuildHLODActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 700 · function

```
bool UWorldPartitionHLODsBuilder::BuildHLODActors()
```

AST с фрагментами · строки 700–948

```
702 Объявляет — IWorldPartitionHLODUtilities* WPHLODUtilities = FModuleManager::LoadModuleChecked<IWorldPartitionHLODUtilitiesModule>("WorldPartitionHLODUtilities").GetUtilities();
704 Если (bReuseParentBranchHLODs)
706   Вызывает WPHLODUtilities->SetHLODBuildEvaluator(IWorldPartitionHLODUtilities::FHLODBuildEvaluator::CreateUObject(this, &UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions))
710 Цикл — for (TActorIterator<ANavSystemConfigOverride> NavSystemConfigOverrideActor(World); NavSystemConfigOverrideActor; ++NavSystemConfigOverrideActor)
712   Вызывает NavSystemConfigOverrideActor->UnregisterAllComponents()
715 Операция — ON_SCOPE_EXIT { if (bReuseParentBranchHLODs) { WPHLODUtilities->SetHLODBuildEvaluator(nullptr); BuildEvaluationStats::PrintStats(); } // Reenable nav system config overrides for (TActorIterator<ANavSystemConfigOverride> NavSystemConfigOverrideActor(World); NavSystemConfigOverrideActor; ++NavSystemConfigOverrideActor) { NavSystemConfigOverrideActor->RegisterAllComponents(); } }
730 Объявляет — auto SaveHLODActor = [this](AWorldPartitionHLOD* HLODActor) { if (bSaveActors) { TFunction<bool(UPackage*, const FString&)> SaveHLODPackage = [this, ActorLabel = HLODActor->GetActorLabel()](UPackage* Package, const FString& Description) -> bool { if (Package && Package->IsDirty()) { UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "%ls %ls was modified, saving...", *Description, *ActorLabel); bool bSaved = SourceControlHelper->Save(Package); if (!bSaved) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to save %ls, exiting...", *USourceControlHelpers::PackageFilename(Package)); return false; } } return true; }; if (!SaveHLODPackage(HLODActor->GetPackage(), TEXT("HLOD Actor"))) { return false; } // If HLOD resources are stored in a separate package, save it as well if (HLODActor->GetHLODResourcesPackage() != HLODActor->GetPackage()) { return SaveHLODPackage(HLODActor->GetHLODResourcesPackage(), TEXT("HLOD resources package")); } } return true; };
766 Если (WorldPartition)
768   Объявляет — TArray<FGuid> HLODActorsToBuild;
769   Если (!GetHLODActorsToBuild(HLODActorsToBuild))
771     Возвращает false
774   Объявляет — FHLODWorkload WorkloadToValidate;
775   Вызывает WorkloadToValidate.PerWorldHLODWorkloads.Add(HLODActorsToBuild)
776   Если (!ValidateWorkload(WorkloadToValidate, /*bShouldConsiderExternalHLODActors=*/false))
778     Возвращает false
781   Объявляет — FScopedSlowTask SlowTask(static_cast<float>(HLODActorsToBuild.Num() - ResumeBuildIndex), LOCTEXT("BuildingHLODActors", "Building HLOD Actors"), bUseSlowTask);
783   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Building %d HLOD actors ####", HLODActorsToBuild.Num())
784   Если (bResumeBuild)
786     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Resuming build at %d ####", ResumeBuildIndex)
790   Объявляет — TMap<FGuid, TWeakObjectPtr<AWorldPartitionHLOD>> UnsavedHLODActors;
791   Если (bConsiderUnsavedHLODActors)
793     Вызывает CacheUnsavedHLODActors(WorldPartition->GetWorld(), UnsavedHLODActors)
796   Объявляет — int32 BuiltHLODActors = 0;
797   Цикл — for (int32 CurrentActor = ResumeBuildIndex; CurrentActor < HLODActorsToBuild.Num(); ++CurrentActor)
799     Если (SlowTask.ShouldCancel())
801       Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### HLOD build cancelled ####")
802       Выходит из ближайшего цикла или switch — break;
805     Вызывает TRACE_BOOKMARK(TEXT("BuildHLOD Start - %d"), CurrentActor)
807     Объявляет — UPackage* HLODActorPackage = nullptr;
809     Объявляет — const FGuid& HLODActorGuid = HLODActorsToBuild[CurrentActor];
811     Объявляет — FWorldPartitionReference ActorRef(WorldPartition, HLODActorGuid);
812     Объявляет — AWorldPartitionHLOD* HLODActor = nullptr;
813     Если (ActorRef.IsValid())
815       Записывает в HLODActor значение CastChecked<AWorldPartitionHLOD>(ActorRef.GetActor())
817     Иначе
817       Если (bConsiderUnsavedHLODActors)
819         Если (TWeakObjectPtr<AWorldPartitionHLOD>* UnsavedHLODActorPtr = UnsavedHLODActors.Find(HLODActorGuid))
821           Записывает в HLODActor значение UnsavedHLODActorPtr->Get()
825     Вызывает check(HLODActor)
827     Вызывает SlowTask.EnterProgressFrame(1.f, FText::Format(LOCTEXT("BuildingHLODActorWithLabel", "Building HLOD actor: {0}"), FText::FromString(HLODActor->GetActorLabel())))
829     Записывает в HLODActorPackage значение HLODActor->GetPackage()
831     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "[%d / %d] %ls %ls...", CurrentActor + 1, HLODActorsToBuild.Num(), *LOCTEXT("BuildingHLODActor", "Building HLOD actor").ToString(), *HLODActor->GetActorLabel())
833     Если (IsRunningCommandlet())
836       Вызывает FWorldPartitionHelpers::FakeEngineTick(World)
839     Вызывает HLODActor->BuildHLOD(bForceBuild)
841     Если (ParentBranchHLODFileToCopy.IsEmpty())
843       Объявляет — bool bSaved = SaveHLODActor(HLODActor);
844       Если (!bSaved)
846         Возвращает false
851     Если (!ParentBranchHLODFileToCopy.IsEmpty())
853       Вызывает CopyParentBranchHLODFile(HLODActorPackage)
856     Вызывает TRACE_BOOKMARK(TEXT("BuildHLOD End - %d"), CurrentActor)
858     Объявляет — static uint32 ActorCounter = 0;
859     Объявляет — const uint32 MAX_ACTORS_TO_PROCESS_BEFORE_GC = 32;
861     Если (FWorldPartitionHelpers::ShouldCollectGarbage() || ++ActorCounter > MAX_ACTORS_TO_PROCESS_BEFORE_GC)
863       Записывает в ActorCounter значение 0
864       Вызывает FWorldPartitionHelpers::DoCollectGarbage()
867     Операция — BuiltHLODActors++
870   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Built %d HLOD actors ####", BuiltHLODActors)
872 Иначе
874   Объявляет — IWorldPartitionHLODProvider::FBuildHLODActorParams BuildHLODActorParams;
875   Записывает в BuildHLODActorParams.bForceRebuild значение bForceBuild
876   Вызывает BuildHLODActorParams.OnPackageProcessed.BindLambda([this](UPackage* ProcessedPackage) { bool bSuccess = true; if (!ParentBranchHLODFileToCopy.IsEmpty()) { CopyParentBranchHLODFile(ProcessedPackage); } else if (ProcessedPackage->IsDirty()) { bSuccess = SourceControlHelper->Save(ProcessedPackage); if (!bSuccess) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to save %ls, exiting...", *USourceControlHelpers::PackageFilename(ProcessedPackage)); } } return bSuccess; })
896   Объявляет — TArray<IWorldPartitionHLODProvider*> HLODProviders;
899   Цикл — for (TActorIterator<AActor> ActorIt(World); ActorIt; ++ActorIt)
901     Если (IWorldPartitionHLODProvider* HLODProvider = Cast<IWorldPartitionHLODProvider>(*ActorIt))
903       Вызывает HLODProviders.Add(HLODProvider)
908   Перебор — for (IWorldPartitionHLODProvider* HLODProvider : HLODProviders)
910     Объявляет — bool bBuildResult = HLODProvider->BuildHLODActor(BuildHLODActorParams);
911     Если (!bBuildResult)
913       Возвращает false
917   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Built %d HLOD actor ####", HLODProviders.Num())
922 Если (IsDistributedBuild())
927   Если (WorldPartition)
929     Вызывает WorldPartition->Uninitialize()
930     Вызывает FWorldPartitionHelpers::DoCollectGarbage()
933   Объявляет — TArray<FString> BuildProducts;
935   Если (!CopyFilesToWorkingDir("ToSubmit", ModifiedFiles, DistributedBuildWorkingDir, BuildProducts))
937     Возвращает false
941   Если (!AddBuildProducts(BuildProducts))
943     Возвращает false
947 Возвращает true
```

<a id="sym-1136189"></a>

## UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 731 · function

```
UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690302(AWorldPartitionHLOD* HLODActor)
```

Лямбда AST · строки 731–764

```
730 Захват лямбды — [this]
732 Если (bSaveActors)
734   Объявляет — TFunction<bool(UPackage*, const FString&)> SaveHLODPackage = [this, ActorLabel = HLODActor->GetActorLabel()](UPackage* Package, const FString& Description) -> bool { if (Package && Package->IsDirty()) { UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "%ls %ls was modified, saving...", *Description, *ActorLabel); bool bSaved = SourceControlHelper->Save(Package); if (!bSaved) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to save %ls, exiting...", *USourceControlHelpers::PackageFilename(Package)); return false; } } return true; };
751   Если (!SaveHLODPackage(HLODActor->GetPackage(), TEXT("HLOD Actor")))
753     Возвращает false
757   Если (HLODActor->GetHLODResourcesPackage() != HLODActor->GetPackage())
759     Возвращает SaveHLODPackage(HLODActor->GetHLODResourcesPackage(), TEXT("HLOD resources package"))
763 Возвращает true
```

<a id="sym-1136190"></a>

## UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690302::__anon3f8b76690402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 735 · function

```
bool UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690302::__anon3f8b76690402(UPackage* Package, const FString& Description)
```

Лямбда AST · строки 735–749

```
734 Захват лямбды — [this, ActorLabel = HLODActor->GetActorLabel()]
736 Если (Package && Package->IsDirty())
738   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "%ls %ls was modified, saving...", *Description, *ActorLabel)
740   Объявляет — bool bSaved = SourceControlHelper->Save(Package);
741   Если (!bSaved)
743     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to save %ls, exiting...", *USourceControlHelpers::PackageFilename(Package))
744     Возвращает false
748 Возвращает true
```

<a id="sym-1136191"></a>

## UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 877 · function

```
UWorldPartitionHLODsBuilder::BuildHLODActors::__anon3f8b76690502(UPackage* ProcessedPackage)
```

Лямбда AST · строки 877–894

```
876 Захват лямбды — [this]
878 Объявляет — bool bSuccess = true;
880 Если (!ParentBranchHLODFileToCopy.IsEmpty())
882   Вызывает CopyParentBranchHLODFile(ProcessedPackage)
884 Иначе
884   Если (ProcessedPackage->IsDirty())
886     Записывает в bSuccess значение SourceControlHelper->Save(ProcessedPackage)
887     Если (!bSuccess)
889       Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to save %ls, exiting...", *USourceControlHelpers::PackageFilename(ProcessedPackage))
893 Возвращает bSuccess
```

<a id="sym-1136192"></a>

## UWorldPartitionHLODsBuilder::DeleteHLODActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 950 · function

```
bool UWorldPartitionHLODsBuilder::DeleteHLODActors()
```

AST · строки 950–1039

```
952 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Deleting HLOD actors ####")
954 Объявляет — TArray<UClass*> HLODActorClasses = { AWorldPartitionHLOD::StaticClass(), FindObject<UClass>(nullptr, TEXT("/Script/Engine.SpatialHashRuntimeGridInfo")) };
960 Объявляет — TArray<FString> PackagesToDelete;
962 Если (bBuildingStandaloneHLOD)
965   Объявляет — UWorld* SourceWorld = WorldPartition->GetWorld();
966   Объявляет — FString FolderPath, PackagePrefix;
967   Вызывает UWorldPartitionStandaloneHLODSubsystem::GetStandaloneHLODFolderPathAndPackagePrefix(SourceWorld->GetPackage()->GetName(), FolderPath, PackagePrefix)
969   Объявляет — TArray<FString> Packages;
970   Вызывает FPackageName::FindPackagesInDirectory(Packages, FolderPath)
972   Перебор — for (const FString& Package : Packages)
974     Если (!Package.Contains(PackagePrefix))
976       Переходит к следующей итерации — continue;
979     Объявляет — FString PackageName = FPackageName::FilenameToLongPackageName(Package);
980     Вызывает PackagesToDelete.Add(PackageName)
982     Объявляет — const TArray<FString> ExternalObjectsPaths = ULevel::GetExternalObjectsPaths(PackageName);
983     Перебор — for (const FString& ExternaObjectsPath : ExternalObjectsPaths)
985       Объявляет — FString ExternalObjectsDirectoryPath = FPackageName::LongPackageNameToFilename(ExternaObjectsPath);
986       Если (IFileManager::Get().DirectoryExists(*ExternalObjectsDirectoryPath))
988         Объявляет — const bool bSuccess = IFileManager::Get().IterateDirectoryRecursively(*ExternalObjectsDirectoryPath, [&PackagesToDelete](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { PackagesToDelete.Add(FilenameOrDirectory); } return true; });
998         Если (!bSuccess)
1000           Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Log, "Failed to iterate external package folder: %ls", *ExternalObjectsDirectoryPath)
1007 Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(WorldPartition); Iterator; ++Iterator)
1009   Если (HLODActorClasses.FindByPredicate([ActorClass = Iterator->GetActorNativeClass()](const UClass* HLODClass) { return ActorClass->IsChildOf(HLODClass); }))
1011     Объявляет — FString PackageName = Iterator->GetActorPackage().ToString();
1012     Вызывает PackagesToDelete.Add(PackageName)
1019 Вызывает WorldPartition->Uninitialize()
1020 Вызывает FWorldPartitionHelpers::DoCollectGarbage()
1022 Объявляет — bool bDeleted = SourceControlHelper->Delete(PackagesToDelete);
1023 Если (bDeleted)
1025   Цикл — for (int32 PackageIndex = 0; PackageIndex < PackagesToDelete.Num(); PackageIndex++)
1027     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "[%d / %d] Deleting %ls...", PackageIndex + 1, PackagesToDelete.Num(), *PackagesToDelete[PackageIndex])
1030 Иначе
1032   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to delete HLOD actors, exiting...")
1033   Возвращает false
1036 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Display, "#### Deleted %d HLOD actors ####", PackagesToDelete.Num())
1038 Возвращает true
```

<a id="sym-1136193"></a>

## UWorldPartitionHLODsBuilder::DeleteHLODActors::__anon3f8b76690602

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 989 · function

```
UWorldPartitionHLODsBuilder::DeleteHLODActors::__anon3f8b76690602(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 989–996

```
988 Захват лямбды — [&PackagesToDelete]
990 Если (!bIsDirectory)
992   Вызывает PackagesToDelete.Add(FilenameOrDirectory)
995 Возвращает true
```

<a id="sym-1136194"></a>

## UWorldPartitionHLODsBuilder::DeleteHLODActors::__anon3f8b76690702

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1009 · function

```
UWorldPartitionHLODsBuilder::DeleteHLODActors::__anon3f8b76690702(const UClass* HLODClass)
```

Лямбда AST · строки 1009–1009

```
1009 Захват лямбды — [ActorClass = Iterator->GetActorNativeClass()]
1009 Возвращает ActorClass->IsChildOf(HLODClass)
```

<a id="sym-1136195"></a>

## UWorldPartitionHLODsBuilder::SubmitHLODActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1041 · function

```
bool UWorldPartitionHLODsBuilder::SubmitHLODActors()
```

AST · строки 1041–1049

```
1044 Вызывает UPackage::WaitForAsyncFileWrites()
1047 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt HLODs for %s"), *World->GetPackage()->GetName());
1048 Возвращает OnFilesModified(ModifiedFiles.GetAllFiles(), ChangeDescription)
```

<a id="sym-1136196"></a>

## UWorldPartitionHLODsBuilder::DumpStats

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1051 · function

```
bool UWorldPartitionHLODsBuilder::DumpStats()
```

AST · строки 1051–1060

```
1053 Объявляет — const FString HLODStatsOutputFilename = FPaths::ProjectSavedDir() / TEXT("WorldPartition") / FString::Printf(TEXT("HLODStats-%08x.csv"), FPlatformProcess::GetCurrentProcessId());
1055 Объявляет — IWorldPartitionEditorModule::FWriteHLODStatsParams StatsParams;
1056 Записывает в StatsParams.Filename значение HLODStatsOutputFilename
1057 Записывает в StatsParams.World значение World
1058 Записывает в StatsParams.StatsType значение IWorldPartitionEditorModule::FWriteHLODStatsParams::EStatsType::Default
1059 Возвращает IWorldPartitionEditorModule::Get().WriteHLODStats(StatsParams)
```

<a id="sym-1136197"></a>

## UWorldPartitionHLODsBuilder::GetHLODActorsToBuild

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1062 · function

```
bool UWorldPartitionHLODsBuilder::GetHLODActorsToBuild(TArray<FGuid> & HLODActorsToBuild) const
```

AST · строки 1062–1110

```
1064 Объявляет — bool bRet = true;
1066 Если (!BuildManifest.IsEmpty())
1069   Объявляет — FConfigFile ConfigFile;
1070   Вызывает ConfigFile.Read(BuildManifest)
1072   Объявляет — FString SectionName = GetHLODBuilderFolderName(BuilderIdx);
1074   Объявляет — const FConfigSection* ConfigSection = ConfigFile.FindSection(SectionName);
1075   Если (ConfigSection)
1077     Объявляет — TArray<FString> HLODActorGuidStrings;
1078     Вызывает ConfigSection->MultiFind(TEXT("+HLODActorGuid"), HLODActorGuidStrings, /*bMaintainOrder=*/true)
1080     Перебор — for (const FString& HLODActorGuidString : HLODActorGuidStrings)
1082       Объявляет — FGuid HLODActorGuid;
1083       Записывает в bRet значение FGuid::Parse(HLODActorGuidString, HLODActorGuid)
1084       Если (bRet)
1086         Вызывает HLODActorsToBuild.Add(HLODActorGuid)
1088       Иначе
1090         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Error parsing section [%ls] in config file \"%ls\"", *SectionName, *BuildManifest)
1091         Выходит из ближайшего цикла или switch — break;
1095   Иначе
1097     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Log, "No section [%ls] found in config file \"%ls\", assuming no HLOD needs to be built.", *SectionName, *BuildManifest)
1098     Записывает в bRet значение false
1101 Иначе
1105   Объявляет — TArray<FHLODWorkload> HLODWorkloads = GetHLODWorkloads(1, /*bShouldConsiderExternalHLODActors=*/false);
1106   Записывает в HLODActorsToBuild значение MoveTemp(HLODWorkloads[0].PerWorldHLODWorkloads[0])
1109 Возвращает bRet
```

<a id="sym-1136198"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1112 · function

```
TArray<UWorldPartitionHLODsBuilder::FHLODWorkload> UWorldPartitionHLODsBuilder::GetHLODWorkloads(int32 NumWorkloads,bool bShouldConsiderExternalHLODActors) const
```

AST · строки 1112–1327

```
1114 Если (!WorldPartition)
1116   Объявляет — FHLODWorkload HLODWorkload;
1117   Вызывает HLODWorkload.PerWorldHLODWorkloads.Add( { FGuid() } )
1118   Возвращает { HLODWorkload }
1124 Объявляет — TMap<FGuid, uint32> HLODActorToWorldPartitionIndex;
1127 Объявляет — TMap<FGuid, TArray<FGuid>> HLODParenting;
1129 Объявляет — TMap<FGuid, TWeakObjectPtr<AWorldPartitionHLOD> > UnsavedHLODActors;
1130 Если (bConsiderUnsavedHLODActors)
1132   Вызывает CacheUnsavedHLODActors(WorldPartition->GetWorld(), UnsavedHLODActors)
1135 Объявляет — TFunction<void(const FHLODActorDesc&, const FGuid&, uint32)> ProcessHLODActor = [this, &HLODParenting, &HLODActorToWorldPartitionIndex, bShouldConsiderExternalHLODActors](const FHLODActorDesc& HLODActorDesc, const FGuid& ActorGuid, uint32 WorldPartitionIndex) { // Filter by HLOD actor if (!HLODActorToBuild.IsNone() && HLODActorDesc.GetActorLabel() != HLODActorToBuild) { return; } // Filter by HLOD layer if (!HLODLayerToBuild.IsNone() && HLODActorDesc.GetSourceHLODLayer().GetAssetName() != HLODLayerToBuild) { return; } FHLODCreationFilterContext FilterContext; FilterContext.Bounds = HLODActorDesc.GetRuntimeBounds(); const bool bPassesAllFilters = UE::HLOD::CreationFilter::PassesFilters(Filters, FilterContext); if (!bPassesAllFilters) { return; } if (bBuildingStandaloneHLOD && IsDistributedBuild()) { HLODActorToWorldPartitionIndex.Add(ActorGuid, WorldPartitionIndex); } // When requested to build a single HLOD Layer, skip the child actors if (HLODLayerToBuild.IsNone()) { TArray<FGuid>& ChildActors = HLODParenting.Add(ActorGuid, HLODActorDesc.GetChildHLODActors()); if (bShouldConsiderExternalHLODActors) { ChildActors.Append(HLODActorDesc.GetExternalChildHLODActors()); } } else { HLODParenting.Add(ActorGuid); } };
1179 Объявляет — TFunction<void(UWorldPartition*, uint32)> ProcessWorldPartition = [this, &HLODParenting, &HLODActorToWorldPartitionIndex, &UnsavedHLODActors, bShouldConsiderExternalHLODActors, &ProcessHLODActor](UWorldPartition* WorldPartitionToProcess, uint32 WorldPartitionIndex) { // If considering unsaved HLOD Actors, process them first to use current state for filtering // For remaining actors, use their saved ActorDesc TSet<FGuid> ProcessedLoadedActors; if (bConsiderUnsavedHLODActors) { for (const TPair<FGuid, TWeakObjectPtr<AWorldPartitionHLOD>>& Pair : UnsavedHLODActors) { if (AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(Pair.Value)) { ProcessedLoadedActors.Add(HLODActor->GetActorGuid()); TUniquePtr<FWorldPartitionActorDesc> HLODActorDescPtr = HLODActor->CreateActorDesc(); const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODActorDescPtr.Get(); ProcessHLODActor(HLODActorDesc, HLODActor->GetActorGuid(), WorldPartitionIndex); // Unsaved HLOD actors might use other unsaved HLOD actors as ChildActors. If a ChildActor was never saved, it won't appear in ChildActors list generated by CreateActorDesc. Add them now. if (UWorldPartitionHLODSourceActorsFromCell* SourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(HLODActor->GetSourceActors())) { if (TArray<FGuid>* ChildActorsPtr = HLODParenting.Find(HLODActor->GetActorGuid())) { TArray<FGuid>& ChildActors = *ChildActorsPtr; for (const FWorldPartitionRuntimeCellObjectMapping& SourceActor : SourceActors->GetActors()) { if (UnsavedHLODActors.Contains(SourceActor.ActorInstanceGuid) && !ChildActors.Contains(SourceActor.ActorInstanceGuid)) { ChildActors.Add(SourceActor.ActorInstanceGuid); } } } } } } } for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartitionToProcess); HLODIterator; ++HLODIterator) { if (bConsiderUnsavedHLODActors && ProcessedLoadedActors.Contains(HLODIterator->GetGuid())) { continue; } const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc(); ProcessHLODActor(HLODActorDesc, HLODIterator->GetGuid(), WorldPartitionIndex); } };
1229 Если (bBuildingStandaloneHLOD && IsDistributedBuild())
1231   Цикл — for (int32 WorldIndex = 0; WorldIndex < AdditionalWorldPartitionsForStandaloneHLOD.Num(); WorldIndex++)
1233     Вызывает ProcessWorldPartition(AdditionalWorldPartitionsForStandaloneHLOD[WorldIndex], WorldIndex)
1236 Иначе
1238   Вызывает ProcessWorldPartition(WorldPartition, 0)
1243 Объявляет — TMap<FGuid, TArray<FGuid>> HLODGroups;
1244 Объявляет — TSet<FGuid> TriagedHLODs;
1246 Объявляет — TFunction<void(const FGuid&, const FGuid&)> RecursiveAdd = [&TriagedHLODs, &HLODParenting, &HLODGroups, &RecursiveAdd](const FGuid& GroupGuid, const FGuid& HLODGuid) { if (!TriagedHLODs.Contains(HLODGuid)) { TriagedHLODs.Add(HLODGuid); HLODGroups.FindChecked(GroupGuid).Insert(HLODGuid, 0); // Child will come first in the list, as they need to be built first... TArray<FGuid>* ChildHLODs = HLODParenting.Find(HLODGuid); if (ChildHLODs) { for (const auto& ChildGuid : *ChildHLODs) { RecursiveAdd(GroupGuid, ChildGuid); } } } else { HLODGroups.FindChecked(GroupGuid).Insert(MoveTemp(HLODGroups.FindChecked(HLODGuid)), 0); HLODGroups.Remove(HLODGuid); } };
1268 Перебор — for (const auto& Pair : HLODParenting)
1270   Если (!TriagedHLODs.Contains(Pair.Key))
1272     Вызывает HLODGroups.Add(Pair.Key)
1273     Вызывает RecursiveAdd(Pair.Key, Pair.Key)
1278 Вызывает HLODGroups.ValueSort([](const TArray<FGuid>& GroupA, const TArray<FGuid>& GroupB) { return GroupA.Num() > GroupB.Num(); })
1281 Объявляет — TArray<FHLODWorkload> Workloads;
1282 Вызывает Workloads.SetNum(NumWorkloads)
1284 Перебор — for (FHLODWorkload& Workload : Workloads)
1286   Если (bBuildingStandaloneHLOD && IsDistributedBuild())
1288     Вызывает Workload.PerWorldHLODWorkloads.SetNum(AdditionalWorldPartitionsForStandaloneHLOD.Num())
1290   Иначе
1292     Вызывает Workload.PerWorldHLODWorkloads.SetNum(1)
1296 Объявляет — int32 Idx = 0;
1297 Перебор — for (const auto& Pair : HLODGroups)
1299   Объявляет — int32 WorkloadNum = Idx % NumWorkloads;
1300   Перебор — for (const FGuid& HLODActorGuid : Pair.Value)
1302     Объявляет — int32 WorldIndex;
1303     Если (bBuildingStandaloneHLOD && IsDistributedBuild())
1306       Объявляет — const uint32* IndexPtr = HLODActorToWorldPartitionIndex.Find(HLODActorGuid);
1307       Вызывает check(IndexPtr)
1308       Записывает в WorldIndex значение *IndexPtr
1310     Иначе
1312       Записывает в WorldIndex значение 0
1315     Вызывает Workloads[WorkloadNum].PerWorldHLODWorkloads[WorldIndex].Add(HLODActorGuid)
1317   Операция — Idx++
1321 Перебор — for (const FHLODWorkload& Workload : Workloads)
1323   Вызывает check(ValidateWorkload(Workload, bShouldConsiderExternalHLODActors))
1326 Возвращает Workloads
```

<a id="sym-1136199"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690802

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1136 · function

```
UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690802(const FHLODActorDesc& HLODActorDesc, const FGuid& ActorGuid, uint32 WorldPartitionIndex)
```

Лямбда AST · строки 1136–1177

```
1135 Захват лямбды — [this, &HLODParenting, &HLODActorToWorldPartitionIndex, bShouldConsiderExternalHLODActors]
1138 Если (!HLODActorToBuild.IsNone() && HLODActorDesc.GetActorLabel() != HLODActorToBuild)
1140   Завершает вызов без значения
1144 Если (!HLODLayerToBuild.IsNone() && HLODActorDesc.GetSourceHLODLayer().GetAssetName() != HLODLayerToBuild)
1146   Завершает вызов без значения
1149 Объявляет — FHLODCreationFilterContext FilterContext;
1150 Записывает в FilterContext.Bounds значение HLODActorDesc.GetRuntimeBounds()
1151 Объявляет — const bool bPassesAllFilters = UE::HLOD::CreationFilter::PassesFilters(Filters, FilterContext);
1153 Если (!bPassesAllFilters)
1155   Завершает вызов без значения
1158 Если (bBuildingStandaloneHLOD && IsDistributedBuild())
1160   Вызывает HLODActorToWorldPartitionIndex.Add(ActorGuid, WorldPartitionIndex)
1164 Если (HLODLayerToBuild.IsNone())
1166   Объявляет — TArray<FGuid>& ChildActors = HLODParenting.Add(ActorGuid, HLODActorDesc.GetChildHLODActors());
1168   Если (bShouldConsiderExternalHLODActors)
1170     Вызывает ChildActors.Append(HLODActorDesc.GetExternalChildHLODActors())
1173 Иначе
1175   Вызывает HLODParenting.Add(ActorGuid)
```

<a id="sym-1136200"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690902

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1180 · function

```
UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690902(UWorldPartition* WorldPartitionToProcess, uint32 WorldPartitionIndex)
```

Лямбда AST · строки 1180–1224

```
1179 Захват лямбды — [this, &HLODParenting, &HLODActorToWorldPartitionIndex, &UnsavedHLODActors, bShouldConsiderExternalHLODActors, &ProcessHLODActor]
1183 Объявляет — TSet<FGuid> ProcessedLoadedActors;
1184 Если (bConsiderUnsavedHLODActors)
1186   Перебор — for (const TPair<FGuid, TWeakObjectPtr<AWorldPartitionHLOD>>& Pair : UnsavedHLODActors)
1188     Если (AWorldPartitionHLOD* HLODActor = Cast<AWorldPartitionHLOD>(Pair.Value))
1190       Вызывает ProcessedLoadedActors.Add(HLODActor->GetActorGuid())
1191       Объявляет — TUniquePtr<FWorldPartitionActorDesc> HLODActorDescPtr = HLODActor->CreateActorDesc();
1192       Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODActorDescPtr.Get();
1193       Вызывает ProcessHLODActor(HLODActorDesc, HLODActor->GetActorGuid(), WorldPartitionIndex)
1196       Если (UWorldPartitionHLODSourceActorsFromCell* SourceActors = Cast<UWorldPartitionHLODSourceActorsFromCell>(HLODActor->GetSourceActors()))
1198         Если (TArray<FGuid>* ChildActorsPtr = HLODParenting.Find(HLODActor->GetActorGuid()))
1200           Объявляет — TArray<FGuid>& ChildActors = *ChildActorsPtr;
1201           Перебор — for (const FWorldPartitionRuntimeCellObjectMapping& SourceActor : SourceActors->GetActors())
1203             Если (UnsavedHLODActors.Contains(SourceActor.ActorInstanceGuid) && !ChildActors.Contains(SourceActor.ActorInstanceGuid))
1205               Вызывает ChildActors.Add(SourceActor.ActorInstanceGuid)
1214 Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartitionToProcess); HLODIterator; ++HLODIterator)
1216   Если (bConsiderUnsavedHLODActors && ProcessedLoadedActors.Contains(HLODIterator->GetGuid()))
1218     Переходит к следующей итерации — continue;
1221   Объявляет — const FHLODActorDesc& HLODActorDesc = *(FHLODActorDesc*)HLODIterator->GetActorDesc();
1222   Вызывает ProcessHLODActor(HLODActorDesc, HLODIterator->GetGuid(), WorldPartitionIndex)
```

<a id="sym-1136201"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690a02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1247 · function

```
UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690a02(const FGuid& GroupGuid, const FGuid& HLODGuid)
```

Лямбда AST · строки 1247–1266

```
1246 Захват лямбды — [&TriagedHLODs, &HLODParenting, &HLODGroups, &RecursiveAdd]
1248 Если (!TriagedHLODs.Contains(HLODGuid))
1250   Вызывает TriagedHLODs.Add(HLODGuid)
1251   Вызывает HLODGroups.FindChecked(GroupGuid).Insert(HLODGuid, 0)
1252   Объявляет — TArray<FGuid>* ChildHLODs = HLODParenting.Find(HLODGuid);
1253   Если (ChildHLODs)
1255     Перебор — for (const auto& ChildGuid : *ChildHLODs)
1257       Вызывает RecursiveAdd(GroupGuid, ChildGuid)
1261 Иначе
1263   Вызывает HLODGroups.FindChecked(GroupGuid).Insert(MoveTemp(HLODGroups.FindChecked(HLODGuid)), 0)
1264   Вызывает HLODGroups.Remove(HLODGuid)
```

<a id="sym-1136202"></a>

## UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690b02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1278 · function

```
UWorldPartitionHLODsBuilder::GetHLODWorkloads::__anon3f8b76690b02(const TArray<FGuid>& GroupA, const TArray<FGuid>& GroupB)
```

Лямбда AST · строки 1278–1278

```
1278 Захват лямбды — []
1278 Возвращает GroupA.Num() > GroupB.Num()
```

<a id="sym-1136203"></a>

## UWorldPartitionHLODsBuilder::ValidateWorkload

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1329 · function

```
bool UWorldPartitionHLODsBuilder::ValidateWorkload(const FHLODWorkload & Workload,bool bShouldConsiderExternalHLODActors) const
```

AST · строки 1329–1417

```
1331 Вызывает check(WorldPartition)
1333 Объявляет — uint32 NumHLODs = 0;
1334 Перебор — for (const TArray<FGuid>& HLODActorArray : Workload.PerWorldHLODWorkloads)
1336   Обновляет NumHLODs операцией += с HLODActorArray.Num()
1339 Объявляет — TSet<FGuid> ProcessedHLOD;
1340 Вызывает ProcessedHLOD.Reserve(NumHLODs)
1343 Цикл — for (int32 WorldIndex = 0; WorldIndex < Workload.PerWorldHLODWorkloads.Num(); WorldIndex++)
1345   Объявляет — UWorldPartition* CurrentWorldPartition = (bBuildingStandaloneHLOD && IsDistributedBuild()) ? AdditionalWorldPartitionsForStandaloneHLOD[WorldIndex].Get() : WorldPartition;
1347   Объявляет — TMap<FGuid, TWeakObjectPtr<AWorldPartitionHLOD>> UnsavedHLODActors;
1348   Если (bConsiderUnsavedHLODActors)
1350     Вызывает CacheUnsavedHLODActors(CurrentWorldPartition->GetWorld(), UnsavedHLODActors)
1353   Перебор — for (const FGuid& HLODActorGuid : Workload.PerWorldHLODWorkloads[WorldIndex])
1355     Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = CurrentWorldPartition->GetActorDescInstance(HLODActorGuid);
1356     Объявляет — bool bUsingUnsavedHLODActor = false;
1357     Объявляет — TUniquePtr<FWorldPartitionActorDesc> UnsavedHLODActorDesc;
1358     Если (bConsiderUnsavedHLODActors && !ActorDescInstance)
1360       Если (TWeakObjectPtr<AWorldPartitionHLOD>* UnsavedHLODActorPtr = UnsavedHLODActors.Find(HLODActorGuid))
1362         Записывает в UnsavedHLODActorDesc значение (*UnsavedHLODActorPtr)->CreateActorDesc()
1363         Записывает в bUsingUnsavedHLODActor значение true
1367     Если (!bUsingUnsavedHLODActor)
1369       Если (!ActorDescInstance)
1371         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Unknown actor guid found (\"%ls\"), your HLOD actors are probably out of date. Run with -SetupHLODs to fix this. Exiting...", *HLODActorGuid.ToString())
1372         Возвращает false
1375       Если (!ActorDescInstance->GetActorNativeClass()->IsChildOf<AWorldPartitionHLOD>())
1377         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Unexpected actor guid found in HLOD workload (\"%ls\"), exiting...", *HLODActorGuid.ToString())
1378         Возвращает false
1384     Объявляет — const bool bHasAnyActiveFilters = UE::HLOD::CreationFilter::HasAnyActiveFilters(Filters);
1385     Если (HLODLayerToBuild.IsNone() && !bHasAnyActiveFilters)
1387       Объявляет — const FHLODActorDesc* HLODActorDesc = static_cast<const FHLODActorDesc*>(bUsingUnsavedHLODActor ? UnsavedHLODActorDesc.Get() : ActorDescInstance->GetActorDesc());
1389       Перебор — for (const FGuid& ChildHLODActorGuid : HLODActorDesc->GetChildHLODActors())
1391         Если (!ProcessedHLOD.Contains(ChildHLODActorGuid))
1393           Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Child HLOD actor (\"%ls\") missing or out of order in HLOD workload, exiting...", *ChildHLODActorGuid.ToString())
1394           Возвращает false
1399       Если (bShouldConsiderExternalHLODActors)
1401         Перебор — for (const FGuid& ExternalChildHLODActorGuid : HLODActorDesc->GetExternalChildHLODActors())
1403           Если (!ProcessedHLOD.Contains(ExternalChildHLODActorGuid))
1405             Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "External child HLOD actor (\"%ls\") missing or out of order in HLOD workload, exiting...", *ExternalChildHLODActorGuid.ToString())
1406             Возвращает false
1412     Вызывает ProcessedHLOD.Add(HLODActorGuid)
1416 Возвращает true
```

<a id="sym-1136204"></a>

## UWorldPartitionHLODsBuilder::GenerateBuildManifest

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1419 · function

```
bool UWorldPartitionHLODsBuilder::GenerateBuildManifest(TMap<FString,TPair<int32,int32>> & FilesToBuilderAndWorldIndexMap) const
```

AST · строки 1419–1497

```
1422 Объявляет — TArray<FHLODWorkload> BuildersWorkload = GetHLODWorkloads(BuilderCount, /*bShouldConsiderExternalHLODActors=*/true);
1425 Объявляет — TArray<FConfigFile> ConfigFiles;
1426 Объявляет — bool bHasStandaloneHLOD = WorldPartition ? WorldPartition->HasStandaloneHLOD() : false;
1427 Вызывает ConfigFiles.SetNum(bHasStandaloneHLOD ? AdditionalWorldPartitionsForStandaloneHLOD.Num() : 1)
1428 Перебор — for (FConfigFile& ConfigFile : ConfigFiles)
1430   Вызывает ConfigFile.SetInt64(TEXT("General"), TEXT("BuilderCount"), BuilderCount)
1431   Вызывает ConfigFile.SetString(TEXT("General"), TEXT("EngineVersion"), *FEngineVersion::Current().ToString())
1436 Объявляет — static int32 BuilderDispatchOffset = 0;
1438 Цикл — for(int32 Idx = 0; Idx < BuilderCount; Idx++)
1440   Объявляет — const int32 WorkloadIndex = Idx;
1441   Объявляет — const int32 BuilderIndex = (BuilderDispatchOffset + Idx) % BuilderCount;
1443   Если (!BuildersWorkload.IsValidIndex(WorkloadIndex) || BuildersWorkload[WorkloadIndex].PerWorldHLODWorkloads.IsEmpty())
1445     Переходит к следующей итерации — continue;
1448   Объявляет — FString SectionName = GetHLODBuilderFolderName(BuilderIndex);
1450   Цикл — for (int32 WorldIndex = 0; WorldIndex < BuildersWorkload[WorkloadIndex].PerWorldHLODWorkloads.Num(); WorldIndex++)
1452     Объявляет — UWorldPartition* CurrentWorldPartition = bHasStandaloneHLOD ? AdditionalWorldPartitionsForStandaloneHLOD[WorldIndex].Get() : WorldPartition;
1453     Перебор — for(const FGuid& ActorGuid : BuildersWorkload[WorkloadIndex].PerWorldHLODWorkloads[WorldIndex])
1455       Вызывает ConfigFiles[WorldIndex].AddToSection(*SectionName, TEXT("+HLODActorGuid"), ActorGuid.ToString(EGuidFormats::Digits))
1457       Если (CurrentWorldPartition)
1460         Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = CurrentWorldPartition->GetActorDescInstance(ActorGuid);
1461         Если (!ActorDescInstance)
1463           Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Invalid actor GUID found while generating the HLOD build manifest, exiting...")
1464           Возвращает false
1466         Объявляет — FString ActorPackageFilename = USourceControlHelpers::PackageFilename(ActorDescInstance->GetActorPackage().ToString());
1467         Вызывает FilesToBuilderAndWorldIndexMap.Emplace(ActorPackageFilename, TPair<int32, int32>(BuilderIndex, WorldIndex))
1473 Операция — BuilderDispatchOffset++
1475 Цикл — for (int32 Index = 0; Index < ConfigFiles.Num(); Index++)
1477   Объявляет — FString BuildManifestFile;
1478   Если (bBuildingStandaloneHLOD)
1480     Записывает в BuildManifestFile значение StandaloneHLODWorkingDirs[Index] / DistributedBuildManifestName
1482   Иначе
1484     Записывает в BuildManifestFile значение BuildManifest
1487   Записывает в ConfigFiles[Index].Dirty значение true
1489   Если (!ConfigFiles[Index].Write(BuildManifestFile))
1491     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to write HLOD build manifest \"%ls\"", *BuildManifestFile)
1492     Возвращает false
1496 Возвращает true
```

<a id="sym-1136205"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1536 · function

```
bool UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir(const FString & TargetDir,const FBuilderModifiedFiles & Files,const FString & WorkingDir,TArray<FString> & BuildProducts)
```

AST · строки 1536–1610

```
1538 Объявляет — const FString AbsoluteTargetDir = WorkingDir / TargetDir / TEXT("");
1539 Объявляет — const FString BaseDir = GetDistributedBuildBaseDir();
1541 Объявляет — bool bSuccess = true;
1543 Объявляет — auto CopyFileToWorkingDir = [&](const FString& SourceFilename, const FName FileAction) { FString SourceFilenameRelativeToProject = SourceFilename; FPaths::MakePathRelativeTo(SourceFilenameRelativeToProject, *FPaths::ProjectDir()); FString TargetFilename = AbsoluteTargetDir / FileAction.ToString() / SourceFilenameRelativeToProject; // Store path relative to HLODTemp base directory for portability FString RelativeTargetFilename = TargetFilename; FPaths::MakePathRelativeTo(RelativeTargetFilename, *BaseDir); BuildProducts.Add(RelativeTargetFilename); if (FileAction != FileAction_Delete) { const bool bReplace = true; const bool bEvenIfReadOnly = true; bool bRet = IFileManager::Get().Copy(*TargetFilename, *SourceFilename, bReplace, bEvenIfReadOnly) == COPY_OK; if (!bRet) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to copy file from \"%ls\" to \"%ls\"", *SourceFilename, *TargetFilename); bSuccess = false; } } else { bool bRet = FFileHelper::SaveStringToFile(TEXT(""), *TargetFilename); if (!bRet) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to create empty file at \"%ls\"", *TargetFilename); bSuccess = false; } } };
1578 Вызывает UPackage::WaitForAsyncFileWrites()
1580 Вызывает Algo::ForEach(Files.Get(FBuilderModifiedFiles::EFileOperation::FileAdded), [&](const FString& SourceFilename) { CopyFileToWorkingDir(SourceFilename, FileAction_Add); })
1581 Вызывает Algo::ForEach(Files.Get(FBuilderModifiedFiles::EFileOperation::FileEdited), [&](const FString& SourceFilename) { CopyFileToWorkingDir(SourceFilename, FileAction_Edit); })
1582 Вызывает Algo::ForEach(Files.Get(FBuilderModifiedFiles::EFileOperation::FileDeleted), [&](const FString& SourceFilename) { CopyFileToWorkingDir(SourceFilename, FileAction_Delete); })
1583 Если (!bSuccess)
1585   Возвращает false
1589 Если (ISourceControlModule::Get().IsEnabled())
1591   Объявляет — bool bRet = USourceControlHelpers::RevertFiles(Files.GetAllFiles());
1592   Если (!bRet)
1594     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to revert modified files: %ls", *USourceControlHelpers::LastErrorMsg().ToString())
1595     Возвращает false
1600 Перебор — for (const FString& FileToDelete : Files.Get(FBuilderModifiedFiles::EFileOperation::FileAdded))
1602   Если (!IFileManager::Get().Delete(*FileToDelete, false, true))
1604     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Error deleting file %ls locally", *FileToDelete)
1605     Возвращает false
1609 Возвращает true
```

<a id="sym-1136206"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690c02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1544 · function

```
UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690c02(const FString& SourceFilename, const FName FileAction)
```

Лямбда AST · строки 1544–1575

```
1543 Захват лямбды — [&]
1545 Объявляет — FString SourceFilenameRelativeToProject = SourceFilename;
1546 Вызывает FPaths::MakePathRelativeTo(SourceFilenameRelativeToProject, *FPaths::ProjectDir())
1548 Объявляет — FString TargetFilename = AbsoluteTargetDir / FileAction.ToString() / SourceFilenameRelativeToProject;
1551 Объявляет — FString RelativeTargetFilename = TargetFilename;
1552 Вызывает FPaths::MakePathRelativeTo(RelativeTargetFilename, *BaseDir)
1553 Вызывает BuildProducts.Add(RelativeTargetFilename)
1555 Если (FileAction != FileAction_Delete)
1557   Объявляет — const bool bReplace = true;
1558   Объявляет — const bool bEvenIfReadOnly = true;
1559   Объявляет — bool bRet = IFileManager::Get().Copy(*TargetFilename, *SourceFilename, bReplace, bEvenIfReadOnly) == COPY_OK;
1560   Если (!bRet)
1562     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to copy file from \"%ls\" to \"%ls\"", *SourceFilename, *TargetFilename)
1563     Записывает в bSuccess значение false
1566 Иначе
1568   Объявляет — bool bRet = FFileHelper::SaveStringToFile(TEXT(""), *TargetFilename);
1569   Если (!bRet)
1571     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to create empty file at \"%ls\"", *TargetFilename)
1572     Записывает в bSuccess значение false
```

<a id="sym-1136207"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690d02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1580 · function

```
UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690d02(const FString& SourceFilename)
```

Лямбда AST · строки 1580–1580

```
1580 Захват лямбды — [&]
1580 Вызывает CopyFileToWorkingDir(SourceFilename, FileAction_Add)
```

<a id="sym-1136208"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690e02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1581 · function

```
UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690e02(const FString& SourceFilename)
```

Лямбда AST · строки 1581–1581

```
1581 Захват лямбды — [&]
1581 Вызывает CopyFileToWorkingDir(SourceFilename, FileAction_Edit)
```

<a id="sym-1136209"></a>

## UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690f02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1582 · function

```
UWorldPartitionHLODsBuilder::CopyFilesToWorkingDir::__anon3f8b76690f02(const FString& SourceFilename)
```

Лямбда AST · строки 1582–1582

```
1582 Захват лямбды — [&]
1582 Вызывает CopyFileToWorkingDir(SourceFilename, FileAction_Delete)
```

<a id="sym-1136210"></a>

## UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1612 · function

```
bool UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir(const FString & SourceDir)
```

AST · строки 1612–1763

```
1614 Объявляет — const FString AbsoluteSourceDir = DistributedBuildWorkingDir / SourceDir / TEXT("");
1616 Объявляет — auto CopyFromWorkingDir = [](const TMap<FString, FString>& FilesToCopy) -> bool { for (const auto& Pair : FilesToCopy) { const bool bReplace = true; const bool bEvenIfReadOnly = true; bool bRet = IFileManager::Get().Copy(*Pair.Key, *Pair.Value, bReplace, bEvenIfReadOnly) == COPY_OK; if (!bRet) { UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to copy file from \"%ls\" to \"%ls\"", *Pair.Value, *Pair.Key); return false; } } return true; };
1632 Объявляет — TArray<FString> Files;
1633 Вызывает IFileManager::Get().FindFilesRecursive(Files, *AbsoluteSourceDir, TEXT("*.*"), true, false)
1635 Объявляет — TMap<FString, FString> FilesToAdd;
1636 Объявляет — TMap<FString, FString> FilesToEdit;
1637 Объявляет — TArray<FString> FilesToDelete;
1639 Объявляет — bool bRet = true;
1641 Перебор — for(const FString& File : Files)
1643   Объявляет — FString PathRelativeToWorkingDir = File;
1644   Вызывает FPaths::MakePathRelativeTo(PathRelativeToWorkingDir, *AbsoluteSourceDir)
1646   Объявляет — FString FileActionString;
1647   Объявляет — const int32 SlashIndex = PathRelativeToWorkingDir.Find(TEXT("/"));
1648   Если (SlashIndex != INDEX_NONE)
1650     Записывает в FileActionString значение PathRelativeToWorkingDir.Mid(0, SlashIndex)
1653   Вызывает FPaths::MakePathRelativeTo(PathRelativeToWorkingDir, *(FileActionString / TEXT("")))
1654   Объявляет — FString FullPathInProjectDirectory = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / PathRelativeToWorkingDir);
1656   Объявляет — FName FileAction(FileActionString);
1657   Если (FileAction == FileAction_Add)
1659     Вызывает FilesToAdd.Add(FullPathInProjectDirectory, File)
1661   Иначе
1661     Если (FileAction == FileAction_Edit)
1663       Вызывает FilesToEdit.Add(FullPathInProjectDirectory, File)
1665     Иначе
1665       Если (FileAction == FileAction_Delete)
1667         Вызывает FilesToDelete.Add(FullPathInProjectDirectory)
1669       Иначе
1671         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Unsupported file action %ls for file %ls", *FileActionString, *FullPathInProjectDirectory)
1675 Объявляет — TArray<FString> ToAdd;
1676 Вызывает FilesToAdd.GetKeys(ToAdd)
1678 Объявляет — TArray<FString> ToEdit;
1679 Вызывает FilesToEdit.GetKeys(ToEdit)
1682 Если (!bResumeBuild)
1685   Если (!FilesToAdd.IsEmpty())
1687     Записывает в bRet значение CopyFromWorkingDir(FilesToAdd)
1688     Если (!bRet)
1690       Возвращает false
1693     Если (ISourceControlModule::Get().IsEnabled())
1695       Записывает в bRet значение USourceControlHelpers::MarkFilesForAdd(ToAdd)
1696       Если (!bRet)
1698         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Adding files to revision control failed: %ls", *USourceControlHelpers::LastErrorMsg().ToString())
1699         Возвращает false
1705   Если (!FilesToDelete.IsEmpty())
1707     Если (ISourceControlModule::Get().IsEnabled())
1709       Записывает в bRet значение USourceControlHelpers::MarkFilesForDelete(FilesToDelete)
1710       Если (!bRet)
1712         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Deleting files from revision control failed: %ls", *USourceControlHelpers::LastErrorMsg().ToString())
1713         Возвращает false
1716     Иначе
1718       Перебор — for (const FString& FileToDelete : FilesToDelete)
1720         Объявляет — const bool bRequireExists = false;
1721         Объявляет — const bool bEvenIfReadOnly = true;
1722         Записывает в bRet значение IFileManager::Get().Delete(*FileToDelete, bRequireExists, bEvenIfReadOnly)
1723         Если (!bRet)
1725           Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to delete file from disk: %ls", *USourceControlHelpers::LastErrorMsg().ToString())
1726           Возвращает false
1733   Если (!FilesToEdit.IsEmpty())
1735     Если (ISourceControlModule::Get().IsEnabled())
1737       Записывает в bRet значение USourceControlHelpers::CheckOutFiles(ToEdit)
1738       Если (!bRet)
1740         Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Checking out files from revision control failed: %ls", *USourceControlHelpers::LastErrorMsg().ToString())
1741         Возвращает false
1745     Записывает в bRet значение CopyFromWorkingDir(FilesToEdit)
1746     Если (!bRet)
1748       Возвращает false
1754 Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::EFileOperation::FileAdded, ToAdd)
1755 Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::EFileOperation::FileDeleted, FilesToDelete)
1756 Вызывает ModifiedFiles.Append(FBuilderModifiedFiles::EFileOperation::FileEdited, ToEdit)
1759 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
1760 Вызывает AssetRegistry.ScanModifiedAssetFiles(ModifiedFiles.GetAllFiles())
1762 Возвращает true
```

<a id="sym-1136211"></a>

## UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir::__anon3f8b76691002

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1617 · function

```
bool UWorldPartitionHLODsBuilder::CopyFilesFromWorkingDir::__anon3f8b76691002(const TMap<FString, FString>& FilesToCopy)
```

Лямбда AST · строки 1617–1630

```
1616 Захват лямбды — []
1618 Перебор — for (const auto& Pair : FilesToCopy)
1620   Объявляет — const bool bReplace = true;
1621   Объявляет — const bool bEvenIfReadOnly = true;
1622   Объявляет — bool bRet = IFileManager::Get().Copy(*Pair.Key, *Pair.Value, bReplace, bEvenIfReadOnly) == COPY_OK;
1623   Если (!bRet)
1625     Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Failed to copy file from \"%ls\" to \"%ls\"", *Pair.Value, *Pair.Key)
1626     Возвращает false
1629 Возвращает true
```

<a id="sym-1136212"></a>

## UWorldPartitionHLODsBuilder::AddBuildProducts

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1765 · function

```
bool UWorldPartitionHLODsBuilder::AddBuildProducts(const TArray<FString> & BuildProducts) const
```

AST · строки 1765–1775

```
1768 Объявляет — FString BuildProductsFile = FString::Printf(TEXT("%s%s"), *GetDistributedBuildBaseDir(), *BuildProductsFileName);
1769 Объявляет — bool bRet = FFileHelper::SaveStringArrayToFile(BuildProducts, *BuildProductsFile, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append);
1770 Если (!bRet)
1772   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Error, "Error writing build product file %ls", *BuildProductsFile)
1774 Возвращает bRet
```

<a id="sym-1136213"></a>

## FScopedLogSuppression::FScopedLogSuppression

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1779 · function

```
FScopedLogSuppression::FScopedLogSuppression(FStringView LogCategory)
```

AST · строки 1779–1786

```
1781 Записывает в LogCommand значение TEXT("Log ")
1782 Обновляет LogCommand операцией += с LogCategory
1784 Объявляет — FOutputDeviceNull Null;
1785 Вызывает GEngine->Exec(nullptr, *FString(LogCommand + TEXT(" off")), Null)
```

<a id="sym-1136214"></a>

## FScopedLogSuppression::~FScopedLogSuppression

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1788 · function

```
FScopedLogSuppression::~FScopedLogSuppression()
```

AST · строки 1788–1792

```
1790 Объявляет — FOutputDeviceNull Null;
1791 Вызывает GEngine->Exec(nullptr, *FString(LogCommand + TEXT(" on")), Null)
```

<a id="sym-1136215"></a>

## UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1798 · function

```
EHLODRebuildPolicyDecision UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions(AWorldPartitionHLOD * HLODActor,const FHLODRebuildPolicyDataSet & InOldData,const FHLODRebuildPolicyDataSet & InNewData)
```

AST · строки 1798–1960

```
1800 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions)
1802 Объявляет — FName HLODLayerStatsName = NAME_None;
1803 Если (ensure(HLODActor->GetSourceActors() && HLODActor->GetSourceActors()->GetHLODLayer()))
1805   Записывает в HLODLayerStatsName значение HLODActor->GetSourceActors()->GetHLODLayer()->GetFName()
1808 Объявляет — BuildEvaluationStats::FStats& EvaluationStats = BuildEvaluationStats::StatsByHLODLayer.FindOrAdd(HLODLayerStatsName);
1810 Объявляет — FScopedDurationTimer TimerEvaluate(EvaluationStats.TimeEvaluate);
1812 Операция — EvaluationStats.Evaluated++
1814 Объявляет — EHLODRebuildPolicyDecision RebuildDecision = UHLODRebuildPolicy::Evaluate(HLODActor, InOldData, InNewData);
1815 Обновляет EvaluationStats.Built операцией += с RebuildDecision == EHLODRebuildPolicyDecision::ApproveRebuild ? 1 : 0
1818 Если (!ISourceControlModule::Get().IsEnabled())
1820   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Source control is disabled")
1821   Возвращает RebuildDecision
1825 Объявляет — const FString& CurrentBranch = FEngineVersion::Current().GetBranch();
1826 Объявляет — int32 CurrentBranchIndex = ISourceControlModule::Get().GetProvider().GetStateBranchIndex(CurrentBranch);
1827 Если (CurrentBranchIndex == INDEX_NONE)
1829   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Couldn't retrieve current branch index")
1830   Возвращает RebuildDecision
1832 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, VeryVerbose, "Current Branch: %ls", *CurrentBranch)
1835 Объявляет — int32 ParentBranchIndex = CurrentBranchIndex + 1;
1836 Объявляет — FString ParentBranch;
1837 Если (!ISourceControlModule::Get().GetProvider().GetStateBranchAtIndex(ParentBranchIndex, ParentBranch))
1839   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Couldn't retrieve parent branch")
1840   Возвращает RebuildDecision
1842 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, VeryVerbose, "Parent Branch: %ls", *ParentBranch)
1845 Объявляет — const FString LocalFilePathCurrent = USourceControlHelpers::PackageFilename(HLODActor->GetPackage());
1846 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, VeryVerbose, "Local File Path: %ls", *LocalFilePathCurrent)
1849 Объявляет — const TSharedRef<FWhere, ESPMode::ThreadSafe> WhereOperation = ISourceControlOperation::Create<FWhere>();
1850 Объявляет — ECommandResult::Type WhereResult = ISourceControlModule::Get().GetProvider().Execute(WhereOperation, LocalFilePathCurrent, EConcurrency::Synchronous);
1851 Если (WhereResult != ECommandResult::Succeeded || WhereOperation->GetFiles().IsEmpty())
1853   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Couldn't retrieve depot file path")
1854   Возвращает RebuildDecision
1856 Объявляет — const FString DepotFilePathCurrent = WhereOperation->GetFiles()[0].RemotePath;
1857 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, VeryVerbose, "Depot File Path (Current): %ls", *DepotFilePathCurrent)
1860 Объявляет — FString DepotFilePathParent = DepotFilePathCurrent;
1861 Если (!DepotFilePathParent.RemoveFromStart(CurrentBranch))
1863   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Couldn't map current depot file path to the parent branch file path")
1864   Возвращает RebuildDecision
1866 Записывает в DepotFilePathParent значение ParentBranch + DepotFilePathParent
1867 Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, VeryVerbose, "Depot File Path (Parent): %ls", *DepotFilePathParent)
1870 Объявляет — const FString Prefix = TEXT("TempHLOD");
1871 Объявляет — const FString EmptyExtension = TEXT("");
1872 Объявляет — const FString TempFolder = FPaths::CreateTempFilename(*FPaths::DiffDir(), *Prefix, *EmptyExtension);
1873 Объявляет — const FString FileName = FPaths::GetCleanFilename(LocalFilePathCurrent);
1874 Объявляет — const FString LocalFilePathParent = FPaths::ConvertRelativePathToFull(TempFolder / FileName);
1876 Объявляет — FScopedDurationTimer TimerSync(EvaluationStats.TimeSyncParent);
1877 Объявляет — TSharedRef<FDownloadFile, ESPMode::ThreadSafe> DownloadCommand = ISourceControlOperation::Create<FDownloadFile>(TempFolder);
1878 Вызывает DownloadCommand->SetEnableErrorLogging(false)
1879 Вызывает DownloadCommand->SetEnableInfoLogging(false)
1880 Если (ISourceControlModule::Get().GetProvider().Execute(DownloadCommand, DepotFilePathParent, EConcurrency::Synchronous) != ECommandResult::Succeeded)
1882   Вызывает UE_LOGF(LogWorldPartitionHLODsBuilder, Verbose, "Skipping comparison with parent branch: Couldn't download file from parent branch")
1883   Операция — EvaluationStats.NotFoundInParentBranch++
1884   Возвращает RebuildDecision
1886 Обновляет EvaluationStats.DataSyncedBytes операцией += с IFileManager::Get().FileSize(*LocalFilePathParent)
1890 Объявляет — TOptional<EHLODRebuildPolicyDecision> ParentRebuildDecision;
1897 Объявляет — FScopedLogSuppression VerbosityScope(TEXT("LogLinker"));
1899 Объявляет — FScopedDurationTimer TimerLoad(EvaluationStats.TimeLoadParent);
1901 Объявляет — const FPackagePath TempPackagePath = FPackagePath::FromLocalPath(LocalFilePathParent);
1902 Объявляет — const FPackagePath AssetPath = FPackagePath::FromLocalPath(LocalFilePathCurrent);
1903 Если (UPackage* TempPackage = DiffUtils::LoadPackageForDiff(TempPackagePath, AssetPath))
1906   Объявляет — const AWorldPartitionHLOD* FoundActor = nullptr;
1907   Вызывает ForEachObjectWithOuter(TempPackage, [&FoundActor](const UObject* InObject) { if (!FoundActor) { FoundActor = Cast<AWorldPartitionHLOD>(InObject); } })
1915   Если (FoundActor)
1917     Объявляет — TUniquePtr<FWorldPartitionActorDesc> CurrentActorDesc = HLODActor->CreateActorDesc();
1918     Объявляет — TUniquePtr<FWorldPartitionActorDesc> ParentActorDesc = FoundActor->CreateActorDesc();
1919     Объявляет — const FHLODActorDesc& CurrentHLODActorDesc = *(static_cast<FHLODActorDesc*>(CurrentActorDesc.Get()));
1920     Объявляет — const FHLODActorDesc& ParentHLODActorDesc = *(static_cast<FHLODActorDesc*>(ParentActorDesc.Get()));
1921     Если (CurrentHLODActorDesc.EqualsUnbuilt(ParentHLODActorDesc))
1923       Записывает в ParentRebuildDecision значение UHLODRebuildPolicy::Evaluate(FoundActor, FoundActor->GetHLODRebuildPolicyDataSet(), InNewData)
1927   Вызывает ResetLoaders(TempPackage)
1931 Объявляет — const bool bOldHLODMatch = RebuildDecision == EHLODRebuildPolicyDecision::RejectRebuild;
1932 Объявляет — const bool bParentHLODMatch = ParentRebuildDecision.IsSet() && ParentRebuildDecision.GetValue() == EHLODRebuildPolicyDecision::RejectRebuild;
1933 Обновляет EvaluationStats.ReusedFromParentBranch операцией += с bParentHLODMatch ? 1 : 0
1936 Объявляет — const bool bAbortBuild = bOldHLODMatch || bParentHLODMatch;
1941 Объявляет — const bool bCopyParent = bParentHLODMatch && (!bOldHLODMatch || FMD5Hash::HashFile(*LocalFilePathCurrent) != FMD5Hash::HashFile(*LocalFilePathParent));
1942 Если (bCopyParent)
1944   Записывает в ParentBranchHLODFileToCopy значение LocalFilePathParent
1946 Иначе
1949   Вызывает IFileManager::Get().DeleteDirectory(*TempFolder, /*RequireExists=*/false, /*Tree=*/true)
1953 Обновляет EvaluationStats.Built операцией -= с RebuildDecision == EHLODRebuildPolicyDecision::ApproveRebuild && bAbortBuild ? 1 : 0
1955 Вызывает UE_CLOGF(bCopyParent, LogWorldPartitionHLODsBuilder, Display, "Skipping HLOD build - Copying HLOD actor file from parent branch: \"%ls\"", *DepotFilePathParent)
1956 Вызывает UE_CLOGF(!bCopyParent && bParentHLODMatch, LogWorldPartitionHLODsBuilder, Display, "Skipping HLOD build - Identical to actor file in parent branch: \"%ls\"", *DepotFilePathParent)
1957 Вызывает UE_CLOGF(!bParentHLODMatch && bOldHLODMatch, LogWorldPartitionHLODsBuilder, Display, "Skipping HLOD build - HLOD actor doesn't need to be rebuilt: \"%ls\"", *HLODActor->GetActorLabel())
1959 Возвращает bAbortBuild ? EHLODRebuildPolicyDecision::RejectRebuild : EHLODRebuildPolicyDecision::ApproveRebuild
```

<a id="sym-1136216"></a>

## UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions::__anon3f8b76691102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1908 · function

```
UWorldPartitionHLODsBuilder::EvaluateHLODBuildConditions::__anon3f8b76691102(const UObject* InObject)
```

Лямбда AST · строки 1908–1913

```
1907 Захват лямбды — [&FoundActor]
1909 Если (!FoundActor)
1911   Записывает в FoundActor значение Cast<AWorldPartitionHLOD>(InObject)
```

<a id="sym-1136217"></a>

## UWorldPartitionHLODsBuilder::CopyParentBranchHLODFile

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionHLODsBuilder.cpp, строка 1962 · function

```
void UWorldPartitionHLODsBuilder::CopyParentBranchHLODFile(UPackage * HLODActorPackage)
```

AST · строки 1962–1972

```
1964 Вызывает ResetLoaders(HLODActorPackage)
1966 Вызывает SourceControlHelper->Copy(ParentBranchHLODFileToCopy, USourceControlHelpers::PackageFilename(HLODActorPackage))
1969 Вызывает IFileManager::Get().DeleteDirectory(*FPaths::GetPath(ParentBranchHLODFileToCopy), /*RequireExists=*/false, /*Tree=*/true)
1971 Вызывает ParentBranchHLODFileToCopy.Empty()
```

<a id="sym-1136218"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionLandscapeBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136219"></a>

## UWorldPartitionLandscapeBuilder::UWorldPartitionLandscapeBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 36 · function

```
UWorldPartitionLandscapeBuilder::UWorldPartitionLandscapeBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–47

```
37 Инициализирует — : Super(ObjectInitializer)
39 Если (HasAnyFlags(RF_ClassDefaultObject))
41   Завершает вызов без значения
45 Вызывает GetParamValue("IterativeCellSize=", IterativeCellSize)
46 Вызывает UE_LOGF(LogWorldPartitionLandscapeBuilder, Display, "IterativeCellSize: %d", IterativeCellSize)
```

<a id="sym-1136220"></a>

## UWorldPartitionLandscapeBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 49 · function

```
bool UWorldPartitionLandscapeBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–53

```
52 Возвращает true
```

<a id="sym-1136221"></a>

## UWorldPartitionLandscapeBuilder::GetLoadingMode

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 55 · function

```
UWorldPartitionBuilder::ELoadingMode UWorldPartitionLandscapeBuilder::GetLoadingMode() const
```

AST · строки 55–58

```
57 Возвращает ELoadingMode::EntireWorld
```

<a id="sym-1136222"></a>

## UWorldPartitionLandscapeBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 60 · function

```
bool UWorldPartitionLandscapeBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 60–73

```
62 Если (ULandscapeSubsystem* LandscapeSubsystem = World->GetSubsystem<ULandscapeSubsystem>())
65   Вызывает LandscapeSubsystem->BuildAll(UE::Landscape::EBuildFlags::WriteFinalLog)
66   Возвращает true
68 Иначе
70   Вызывает UE_LOGF(LogWorldPartitionLandscapeBuilder, Error, "Failed to retrieve ULandscapeSubsystem.")
71   Возвращает false
```

<a id="sym-1136223"></a>

## UWorldPartitionLandscapeBuilder::PostRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeBuilder.cpp, строка 75 · function

```
bool UWorldPartitionLandscapeBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 75–89

```
77 Вызывает Super::PostRun(World, PackageHelper, bInRunSuccess)
78 Если (bInRunSuccess)
80   Объявляет — TArray<UPackage*> OutDirtyPackages;
81   Вызывает UEditorLoadingAndSavingUtils::GetDirtyMapPackages(OutDirtyPackages)
82   Если (UWorldPartitionBuilder::SavePackages(OutDirtyPackages, PackageHelper, /*bErrorsAsWarnings =*/ true))
84     Вызывает OutDirtyPackages.Empty()
85     Возвращает true
88 Возвращает false
```

<a id="sym-1136224"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionLandscapeSplineMeshBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136225"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::UWorldPartitionLandscapeSplineMeshesBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 44 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::UWorldPartitionLandscapeSplineMeshesBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–49

```
45 Инициализирует — : Super(ObjectInitializer) , NewGridSize(0)
48 Вызывает GetParamValue("NewGridSize=", NewGridSize)
```

<a id="sym-1136226"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetSplineCollisionProfileName

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 51 · function

```
FName UWorldPartitionLandscapeSplineMeshesBuilder::GetSplineCollisionProfileName(const UStaticMeshComponent * InMeshComponent)
```

AST · строки 51–73

```
53 Объявляет — FName CollisionProfileName = InMeshComponent->GetCollisionProfileName();
56 Если (ILandscapeSplineInterface* LSSplineInterface = Cast<ILandscapeSplineInterface>(InMeshComponent->GetOwner()))
58   Объявляет — UObject* ComponentOwner = LSSplineInterface->GetSplinesComponent()->GetOwnerForMeshComponent(InMeshComponent);
59   Если (ComponentOwner)
61     Если (ULandscapeSplineControlPoint* ControlPoint = Cast<ULandscapeSplineControlPoint>(ComponentOwner))
63       Записывает в CollisionProfileName значение ControlPoint->GetCollisionProfileName()
65     Иначе
65       Если (ULandscapeSplineSegment* SplineSegment = Cast<ULandscapeSplineSegment>(ComponentOwner))
67         Записывает в CollisionProfileName значение SplineSegment->GetCollisionProfileName()
72 Возвращает CollisionProfileName
```

<a id="sym-1136227"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::HashStaticMeshComponent

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 75 · function

```
int32 UWorldPartitionLandscapeSplineMeshesBuilder::HashStaticMeshComponent(const UStaticMeshComponent * InComponent)
```

AST · строки 75–171

```
77 Объявляет — const AActor* Owner = InComponent->GetOwner();
80 Объявляет — uint32 HashValue = GetTypeHash(InComponent->GetComponentLocation().ToCompactString());
81 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->GetComponentScale().ToCompactString()))
82 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->GetComponentRotation().GetNormalized().ToCompactString()))
83 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(GetSplineCollisionProfileName(InComponent)))
84 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->CastShadow))
85 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->GetStaticMesh()))
86 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->LDMaxDrawDistance))
87 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->TranslucencySortPriority))
90 Перебор — for (const URuntimeVirtualTexture* RVT : InComponent->RuntimeVirtualTextures)
92   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(RVT))
94 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->VirtualTextureRenderPassType))
95 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->VirtualTextureLodBias))
96 Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(InComponent->VirtualTextureCullMips))
99 Объявляет — int32 NumLODs = InComponent->GetStaticMesh()->GetNumLODs();
100 Цикл — for (int32 CurrentLOD = 0; CurrentLOD != NumLODs; CurrentLOD++)
102   Объявляет — FStaticMeshLODResources& SourceLODModel = InComponent->GetStaticMesh()->GetRenderData()->LODResources[CurrentLOD];
103   Если (InComponent->LODData.IsValidIndex(CurrentLOD))
105     Объявляет — const FStaticMeshComponentLODInfo& SourceLODInfo = InComponent->LODData[CurrentLOD];
106     Если (SourceLODInfo.OverrideVertexColors != NULL)
109       Объявляет — FColorVertexBuffer* SourceColorBuffer = SourceLODInfo.OverrideVertexColors;
111       Цикл — for (uint32 ColorVertexIndex = 0; ColorVertexIndex < SourceColorBuffer->GetNumVertices(); ColorVertexIndex++)
113         Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SourceColorBuffer->VertexColor(ColorVertexIndex)))
120 Цикл — for (int32 i = 0; i < InComponent->GetNumMaterials(); ++i)
122   Если (UMaterialInterface* Material = InComponent->GetMaterial(i))
124     Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(Material->GetFName()))
129 Если (const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InComponent))
131   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetForwardAxis()))
132   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetStartPosition()))
133   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetStartTangent()))
134   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetEndPosition()))
135   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetEndTangent()))
136   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetStartOffset()))
137   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetEndOffset()))
138   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetStartScale()))
139   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetEndScale()))
140   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetStartRoll()))
141   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetEndRoll()))
142   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->GetSplineUpDir()))
144   Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(SplineMeshComponent->VirtualTextureMainPassMaxDrawDistance))
147 Иначе
147   Если (const UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(InComponent))
149     Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(ControlPointMeshComponent->VirtualTextureMainPassMaxDrawDistance))
153 Если (Owner)
155   Объявляет — TArray<FName> SortedTags = Owner->Tags;
156   Вызывает SortedTags.Sort(FNameLexicalLess())
157   Перебор — for (const FName& ActorTag : SortedTags)
159     Если (!ActorTag.IsEqual(CreatedFromBuilderTag))
161       Записывает в HashValue значение HashCombine(HashValue, GetTypeHash(ActorTag))
167 Объявляет — const bool bOwnerHLODRelevant = !Owner || Owner->bEnableAutoLODGeneration;
168 Записывает в HashValue значение HashCombine(HashValue, !!InComponent->bEnableAutoLODGeneration && bOwnerHLODRelevant)
170 Возвращает HashValue
```

<a id="sym-1136228"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponent

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 173 · function

```
void UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponent(const UStaticMeshComponent * InSrcMeshComponent,UStaticMeshComponent * DstMeshComponent)
```

AST · строки 173–250

```
175 Вызывает check(InSrcMeshComponent)
176 Вызывает check(DstMeshComponent)
178 Объявляет — const AActor* Owner = InSrcMeshComponent->GetOwner();
181 Если (const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InSrcMeshComponent))
183   Объявляет — USplineMeshComponent* DstSplineMeshComponent = CastChecked<USplineMeshComponent>(DstMeshComponent);
184   Записывает в DstSplineMeshComponent->bAllowSplineEditingPerInstance значение true
186   Вызывает DstSplineMeshComponent->SetForwardAxis(SplineMeshComponent->GetForwardAxis(), false)
187   Вызывает DstSplineMeshComponent->SetStartAndEnd(SplineMeshComponent->GetStartPosition(), SplineMeshComponent->GetStartTangent(), SplineMeshComponent->GetEndPosition(), SplineMeshComponent->GetEndTangent(), false)
188   Вызывает DstSplineMeshComponent->SetStartOffset(SplineMeshComponent->GetStartOffset(), false)
189   Вызывает DstSplineMeshComponent->SetEndOffset(SplineMeshComponent->GetEndOffset(), false)
190   Вызывает DstSplineMeshComponent->SetStartScale(SplineMeshComponent->GetStartScale(), false)
191   Вызывает DstSplineMeshComponent->SetEndScale(SplineMeshComponent->GetEndScale(), false)
192   Вызывает DstSplineMeshComponent->SetStartRoll(SplineMeshComponent->GetStartRoll(), false)
193   Вызывает DstSplineMeshComponent->SetEndRoll(SplineMeshComponent->GetEndRoll(), false)
194   Вызывает DstSplineMeshComponent->SetSplineUpDir(SplineMeshComponent->GetSplineUpDir(), false)
195   Записывает в DstSplineMeshComponent->VirtualTextureMainPassMaxDrawDistance значение SplineMeshComponent->VirtualTextureMainPassMaxDrawDistance
198 Иначе
198   Если (const UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(InSrcMeshComponent))
200     Объявляет — UControlPointMeshComponent* DstControlPointMeshComponent = CastChecked<UControlPointMeshComponent>(DstMeshComponent);
201     Записывает в DstControlPointMeshComponent->VirtualTextureMainPassMaxDrawDistance значение ControlPointMeshComponent->VirtualTextureMainPassMaxDrawDistance
205 Вызывает DstMeshComponent->SetWorldTransform(InSrcMeshComponent->GetComponentTransform())
208 Вызывает DstMeshComponent->SetCollisionProfileName(GetSplineCollisionProfileName(InSrcMeshComponent))
211 Вызывает DstMeshComponent->SetCastShadow(InSrcMeshComponent->CastShadow)
214 Вызывает DstMeshComponent->SetStaticMesh(InSrcMeshComponent->GetStaticMesh())
215 Если (DstMeshComponent->IsA<USplineMeshComponent>())
217   Вызывает CastChecked<USplineMeshComponent>(DstMeshComponent)->UpdateMesh()
221 Записывает в DstMeshComponent->LDMaxDrawDistance значение InSrcMeshComponent->LDMaxDrawDistance
224 Записывает в DstMeshComponent->TranslucencySortPriority значение InSrcMeshComponent->TranslucencySortPriority
227 Записывает в DstMeshComponent->RuntimeVirtualTextures значение InSrcMeshComponent->RuntimeVirtualTextures
228 Записывает в DstMeshComponent->VirtualTextureRenderPassType значение InSrcMeshComponent->VirtualTextureRenderPassType
229 Записывает в DstMeshComponent->VirtualTextureLodBias значение InSrcMeshComponent->VirtualTextureLodBias
230 Записывает в DstMeshComponent->VirtualTextureCullMips значение InSrcMeshComponent->VirtualTextureCullMips
233 Вызывает DstMeshComponent->CopyInstanceVertexColorsIfCompatible(InSrcMeshComponent)
236 Цикл — for (int32 i = 0; i < InSrcMeshComponent->GetNumMaterials(); ++i)
238   Вызывает DstMeshComponent->SetMaterial(i, InSrcMeshComponent->GetMaterial(i))
242 Если (Owner)
244   Вызывает DstMeshComponent->ComponentTags.Append(Owner->Tags)
248 Объявляет — const bool bOwnerHLODRelevant = !Owner || Owner->bEnableAutoLODGeneration;
249 Записывает в DstMeshComponent->bEnableAutoLODGeneration значение !!InSrcMeshComponent->bEnableAutoLODGeneration && bOwnerHLODRelevant
```

<a id="sym-1136229"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponentInActor

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 252 · function

```
void UWorldPartitionLandscapeSplineMeshesBuilder::CloneStaticMeshComponentInActor(ALandscapeSplineMeshesActor * InActor,const UStaticMeshComponent * InMeshComponent)
```

AST · строки 252–266

```
254 Вызывает check(InActor)
255 Вызывает check(InMeshComponent->IsA<USplineMeshComponent>() || InMeshComponent->IsA<UControlPointMeshComponent>())
256 Объявляет — UStaticMeshComponent* NewMeshComponent = nullptr;
257 Если (InMeshComponent->IsA<USplineMeshComponent>())
259   Записывает в NewMeshComponent значение CastChecked<USplineMeshComponent>(InActor->CreateStaticMeshComponent(USplineMeshComponent::StaticClass()))
261 Иначе
263   Записывает в NewMeshComponent значение CastChecked<UControlPointMeshComponent>(InActor->CreateStaticMeshComponent(UControlPointMeshComponent::StaticClass()))
265 Вызывает CloneStaticMeshComponent(InMeshComponent, NewMeshComponent)
```

<a id="sym-1136230"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 268 · function

```
ALandscapeSplineMeshesActor * UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent(UWorld * InWorld,const UStaticMeshComponent * InMeshComponent,const FGuid & InLandscapeGuid)
```

AST · строки 268–322

```
270 Вызывает check(InWorld)
271 Вызывает check(InWorld->IsPartitionedWorld())
272 Вызывает check(InMeshComponent)
273 Вызывает check(InMeshComponent->IsA<USplineMeshComponent>() || InMeshComponent->IsA<UControlPointMeshComponent>())
274 Объявляет — UActorPartitionSubsystem* ActorPartitionSubsystem = InWorld->GetSubsystem<UActorPartitionSubsystem>();
275 Вызывает check(ActorPartitionSubsystem)
277 Объявляет — FGuid GridGuid = InLandscapeGuid;
279 Объявляет — AActor* MeshOwner = InMeshComponent->GetOwner();
280 Объявляет — UHLODLayer* HLODLayer = nullptr;
282 Если (const USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(InMeshComponent))
284   Записывает в HLODLayer значение SplineMeshComponent->GetHLODLayerForSplinePartitioning()
286 Иначе
286   Если (const UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(InMeshComponent))
288     Записывает в HLODLayer значение ControlPointMeshComponent->GetHLODLayerForSplinePartitioning()
290   Иначе
292     Вызывает checkNoEntry()
295 Если (InMeshComponent->IsHLODRelevant() && MeshOwner->IsHLODRelevant() && HLODLayer != nullptr)
298   Записывает в GridGuid значение FGuid::Combine(GridGuid, HLODLayer->GetPackage()->GetPersistentGuid())
302 Объявляет — auto OnActorCreated = [&GridGuid, HLODLayer](APartitionActor* CreatedPartitionActor) { if (ALandscapeSplineMeshesActor* LandscapeSplineMeshesActor = CastChecked<ALandscapeSplineMeshesActor>(CreatedPartitionActor)) { LandscapeSplineMeshesActor->SetGridGuid(GridGuid); LandscapeSplineMeshesActor->SetHLODLayer(HLODLayer); } };
311 Объявляет — FActorPartitionGetParams Params( ALandscapeSplineMeshesActor::StaticClass(), true, InWorld->PersistentLevel, FVector(FVector2D(InMeshComponent->GetComponentLocation()), 0), 0, GridGuid, true, OnActorCreated);
321 Возвращает CastChecked<ALandscapeSplineMeshesActor>(ActorPartitionSubsystem->GetActor(Params))
```

<a id="sym-1136231"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent::__anon8e2e900a0102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 303 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::GetOrCreatePartitionActorForComponent::__anon8e2e900a0102(APartitionActor* CreatedPartitionActor)
```

Лямбда AST · строки 303–309

```
302 Захват лямбды — [&GridGuid, HLODLayer]
304 Если (ALandscapeSplineMeshesActor* LandscapeSplineMeshesActor = CastChecked<ALandscapeSplineMeshesActor>(CreatedPartitionActor))
306   Вызывает LandscapeSplineMeshesActor->SetGridGuid(GridGuid)
307   Вызывает LandscapeSplineMeshesActor->SetHLODLayer(HLODLayer)
```

<a id="sym-1136232"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 324 · function

```
void UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents(TArray<UStaticMeshComponent * > & InOutComponents)
```

AST · строки 324–341

```
327 Вызывает InOutComponents.RemoveAllSwap([](UStaticMeshComponent* Component) { // We only care about SplineMeshComponents & ControlPointMeshComponents if (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(Component)) { return !SplineMeshComponent->IsRelevantForSplinePartitioning(); } else if (UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(Component)) { return !ControlPointMeshComponent->IsRelevantForSplinePartitioning(); } return true; })
```

<a id="sym-1136233"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents::__anon8e2e900a0202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 328 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::FilterStaticMeshComponents::__anon8e2e900a0202(UStaticMeshComponent* Component)
```

Лямбда AST · строки 328–340

```
327 Захват лямбды — []
330 Если (USplineMeshComponent* SplineMeshComponent = Cast<USplineMeshComponent>(Component))
332   Возвращает !SplineMeshComponent->IsRelevantForSplinePartitioning()
334 Иначе
334   Если (UControlPointMeshComponent* ControlPointMeshComponent = Cast<UControlPointMeshComponent>(Component))
336     Возвращает !ControlPointMeshComponent->IsRelevantForSplinePartitioning()
339 Возвращает true
```

<a id="sym-1136234"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 343 · function

```
bool UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal(UWorld * InWorld,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 343–579

```
345 Объявляет — UWorldPartition* WorldPartition = InWorld->GetWorldPartition();
346 Если (!WorldPartition)
348   Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Error, "World is not partitioned.")
349   Возвращает false
352 Объявляет — TSet<UPackage*> PackagesToSave;
354 Объявляет — auto AddObjectToSaveIfDirty = [&PackagesToSave](UObject* Object) { UPackage* Package = Object->GetPackage(); if (Package->IsDirty()) { PackagesToSave.Add(Package); } };
364 Если (NewGridSize != 0 && (InWorld->GetWorldSettings()->LandscapeSplineMeshesGridSize != NewGridSize))
366   Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Display, "Changing Landscape Spline Meshes Grid Size from %d to %d", InWorld->GetWorldSettings()->LandscapeSplineMeshesGridSize, NewGridSize)
367   Вызывает InWorld->GetWorldSettings()->Modify()
368   Записывает в InWorld->GetWorldSettings()->LandscapeSplineMeshesGridSize значение NewGridSize
369   Вызывает AddObjectToSaveIfDirty(InWorld->GetWorldSettings())
372 Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingParams ForEachActorWithLoadingParams;
373 Записывает в ForEachActorWithLoadingParams.ActorClasses значение { ALandscapeSplineMeshesActor::StaticClass(), ALandscapeSplineActor::StaticClass() }
375 Объявляет — TArray<FWorldPartitionReference> ActorReferences;
376 Объявляет — TSet<ALandscapeSplineMeshesActor*> PreviousGeneratedActors;
379 Вызывает FWorldPartitionHelpers::ForEachActorWithLoading(WorldPartition, [&ActorReferences, &PreviousGeneratedActors, WorldPartition](const FWorldPartitionActorDescInstance* ActorDescInstance) { ActorReferences.Emplace(WorldPartition, ActorDescInstance->GetGuid()); AActor* Actor = ActorDescInstance->GetActor(); if (IsValid(Actor)) { if (ALandscapeSplineMeshesActor* LandscapeSplineMeshesActor = Cast<ALandscapeSplineMeshesActor>(Actor)) { if (LandscapeSplineMeshesActor->Tags.Contains(CreatedFromBuilderTag)) { PreviousGeneratedActors.Add(LandscapeSplineMeshesActor); } } } return true; }, ForEachActorWithLoadingParams)
396 Объявляет — TMap<ALandscapeSplineMeshesActor*, TArray<UStaticMeshComponent*>> GeneratedActorComponents;
397 Объявляет — TSet<ALandscapeSplineMeshesActor*> ActorsToValidate;
398 Объявляет — TSet<ALandscapeSplineMeshesActor*> ActorsToProcess;
399 Цикл — for (TActorIterator<ALandscape> It(InWorld); It; ++It)
401   Объявляет — ALandscape* Landscape = *It;
402   Объявляет — ULandscapeInfo* LandscapeInfo = IsValid(Landscape) ? Landscape->GetLandscapeInfo() : nullptr;
403   Если (!LandscapeInfo)
405     Переходит к следующей итерации — continue;
410   Объявляет — bool bLandscapeHadSplineActors = Landscape->GetUseGeneratedLandscapeSplineMeshesActors();
411   Объявляет — bool bLandscapeHasSplineActors = false;
412   Вызывает Landscape->SetUseGeneratedLandscapeSplineMeshesActors(false)
414   Перебор — for (TScriptInterface<ILandscapeSplineInterface> SplineOwner : LandscapeInfo->GetSplineActors())
416     Объявляет — ALandscapeSplineActor* SplineActor = Cast<ALandscapeSplineActor>(SplineOwner.GetObject());
417     Если (!SplineActor)
419       Переходит к следующей итерации — continue;
423     Если (!SplineActor->ShouldPartitionSpline())
425       Переходит к следующей итерации — continue;
428     Объявляет — TArray<UStaticMeshComponent*> Components;
429     Вызывает SplineActor->GetComponents(Components)
433     Вызывает SplineActor->SetLandscapeActor(Landscape)
434     Вызывает AddObjectToSaveIfDirty(SplineActor)
437     Вызывает FilterStaticMeshComponents(Components)
438     Если (Components.IsEmpty())
440       Переходит к следующей итерации — continue;
443     Записывает в bLandscapeHasSplineActors значение true
446     Перебор — for (UStaticMeshComponent* MeshComponent : Components)
448       Объявляет — ALandscapeSplineMeshesActor* Actor = GetOrCreatePartitionActorForComponent(InWorld, MeshComponent, LandscapeInfo->LandscapeGuid);
449       Если (ensure(Actor))
451         Вызывает GeneratedActorComponents.FindOrAdd(Actor).Add(MeshComponent)
452         Если (PreviousGeneratedActors.Remove(Actor))
454           Вызывает ActorsToValidate.Add(Actor)
456         Иначе
456           Если (!ActorsToValidate.Contains(Actor))
458             Вызывает ActorsToProcess.Add(Actor)
464   Если (bLandscapeHasSplineActors)
466     Вызывает Landscape->SetUseGeneratedLandscapeSplineMeshesActors(true)
469   Если (bLandscapeHasSplineActors != bLandscapeHadSplineActors)
471     Вызывает Landscape->MarkPackageDirty()
472     Вызывает AddObjectToSaveIfDirty(Landscape)
477 Перебор — for (ALandscapeSplineMeshesActor* ExistingActor : ActorsToValidate)
479   Объявляет — TArray<UStaticMeshComponent*> NewComponents = GeneratedActorComponents.FindChecked(ExistingActor);
482   Объявляет — TSet<uint32> NewComponentHashes;
483   Перебор — for (UStaticMeshComponent* Component : NewComponents)
485     Вызывает NewComponentHashes.Add(HashStaticMeshComponent(Component))
488   Объявляет — const int32 NewComponentCount = NewComponents.Num();
489   Если (ALandscapeSplineMeshesActor* LandscapeSplineMeshesActor = Cast<ALandscapeSplineMeshesActor>(ExistingActor))
491     Объявляет — bool bDiffers = (LandscapeSplineMeshesActor->GetStaticMeshComponents().Num() != NewComponentCount);
492     Если (!bDiffers)
494       Перебор — for (const UStaticMeshComponent* Component : LandscapeSplineMeshesActor->GetStaticMeshComponents())
496         Объявляет — uint32 HashValue = HashStaticMeshComponent(Component);
497         Если (NewComponentHashes.Remove(HashValue) != 1)
499           Записывает в bDiffers значение true
500           Выходит из ближайшего цикла или switch — break;
504     Если (bDiffers)
506       Вызывает LandscapeSplineMeshesActor->ClearStaticMeshComponents()
507       Вызывает ActorsToProcess.Add(ExistingActor)
512 Объявляет — static const FName FolderPath(TEXT("Spline Mesh Actors"));
514 Объявляет — int32 Progress = 0;
515 Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Display, "Processing Landscape Splines for world %ls", *InWorld->GetName())
516 Перебор — for (ALandscapeSplineMeshesActor* Actor : ActorsToProcess)
518   Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Display, "Processing Splines for %ls [%d/%d]", *Actor->GetName(), ++Progress, ActorsToProcess.Num())
521   Вызывает Actor->Tags.AddUnique(CreatedFromBuilderTag)
523   Вызывает Actor->SetFolderPath(FolderPath)
525   Объявляет — TArray<UStaticMeshComponent*> SourceComponents = GeneratedActorComponents.FindChecked(Actor);
526   Перебор — for (UStaticMeshComponent* Component : SourceComponents)
528     Вызывает CloneStaticMeshComponentInActor(Actor, Component)
531   Вызывает check(Actor->GetPackage()->IsDirty())
532   Вызывает AddObjectToSaveIfDirty(Actor)
535 Если (UActorFolder* ActorFolder = InWorld->PersistentLevel->GetActorFolder(FolderPath))
537   Вызывает AddObjectToSaveIfDirty(ActorFolder)
541 Объявляет — TArray<UPackage*> PackagesToDelete;
542 Перебор — for (ALandscapeSplineMeshesActor* Actor : PreviousGeneratedActors)
544   Если (UPackage* Package = Actor->GetExternalPackage())
546     Вызывает PackagesToDelete.Add(Package)
549     Вызывает ResetLoaders(Package)
551   Вызывает InWorld->DestroyActor(Actor)
554 Если (IsRunningCommandlet())
556   Если (!UWorldPartitionBuilder::SavePackages(PackagesToSave.Array(), PackageHelper))
558     Возвращает false
561   Если (!UWorldPartitionBuilder::DeletePackages(PackagesToDelete, PackageHelper))
563     Возвращает false
566   Объявляет — TArray<FString> ModifiedFiles;
567   Объявляет — auto GetPackageFilename = [](const UPackage* InPackage) { return USourceControlHelpers::PackageFilename(InPackage); };
568   Вызывает Algo::Transform(PackagesToDelete, ModifiedFiles, GetPackageFilename)
569   Вызывает Algo::Transform(PackagesToSave, ModifiedFiles, GetPackageFilename)
571   Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt landscape splines for %s"), *InWorld->GetName());
572   Если (!OnFilesModified(ModifiedFiles, ChangeDescription))
574     Возвращает false
578 Возвращает true
```

<a id="sym-1136235"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 355 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0302(UObject* Object)
```

Лямбда AST · строки 355–361

```
354 Захват лямбды — [&PackagesToSave]
356 Объявляет — UPackage* Package = Object->GetPackage();
357 Если (Package->IsDirty())
359   Вызывает PackagesToSave.Add(Package)
```

<a id="sym-1136236"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 380 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0402(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 380–394

```
379 Захват лямбды — [&ActorReferences, &PreviousGeneratedActors, WorldPartition]
381 Вызывает ActorReferences.Emplace(WorldPartition, ActorDescInstance->GetGuid())
382 Объявляет — AActor* Actor = ActorDescInstance->GetActor();
383 Если (IsValid(Actor))
385   Если (ALandscapeSplineMeshesActor* LandscapeSplineMeshesActor = Cast<ALandscapeSplineMeshesActor>(Actor))
387     Если (LandscapeSplineMeshesActor->Tags.Contains(CreatedFromBuilderTag))
389       Вызывает PreviousGeneratedActors.Add(LandscapeSplineMeshesActor)
393 Возвращает true
```

<a id="sym-1136237"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 567 · function

```
UWorldPartitionLandscapeSplineMeshesBuilder::RunInternal::__anon8e2e900a0502(const UPackage* InPackage)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — []
567 Возвращает USourceControlHelpers::PackageFilename(InPackage)
```

<a id="sym-1136238"></a>

## UWorldPartitionLandscapeSplineMeshesBuilder::RunOnInitializedWorld

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionLandscapeSplineMeshesBuilder.cpp, строка 582 · function

```
bool UWorldPartitionLandscapeSplineMeshesBuilder::RunOnInitializedWorld(UWorld * InWorld)
```

AST · строки 582–606

```
584 Если (!InWorld || !InWorld->bIsWorldInitialized)
586   Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Error, "World must be initialized.")
587   Возвращает false
590 Объявляет — UWorldPartitionLandscapeSplineMeshesBuilder* Builder = NewObject<UWorldPartitionLandscapeSplineMeshesBuilder>(GetTransientPackage(), UWorldPartitionLandscapeSplineMeshesBuilder::StaticClass());
591 Если (!Builder)
593   Вызывает UE_LOGF(LogWorldPartitionLandscapeSplineMeshBuilder, Error, "Failed to create WorldPartitionLandscapeSplineMeshesBuilder.")
594   Возвращает false
597 Объявляет — FPackageSourceControlHelper SCCHelper;
598 Объявляет — bool bResult = false;
601 Объявляет — FGCObjectScopeGuard BuilderGuard(Builder);
602 Записывает в bResult значение Builder->Run(InWorld, SCCHelper)
605 Возвращает bResult
```

<a id="sym-1136239"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 33 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionMiniMapBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136240"></a>

## UWorldPartitionMiniMapBuilder::UWorldPartitionMiniMapBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 37 · function

```
UWorldPartitionMiniMapBuilder::UWorldPartitionMiniMapBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
38 Инициализирует — : Super(ObjectInitializer)
39 Пустое тело функции.
```

<a id="sym-1136241"></a>

## UWorldPartitionMiniMapBuilder::PreRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 42 · function

```
bool UWorldPartitionMiniMapBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 42–102

```
45 Если (WorldMiniMap == nullptr)
47   Записывает в WorldMiniMap значение FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap(World, true)
48   Записывает в IterativeCellSize значение WorldMiniMap->BuilderCellSize
51 Если (!WorldMiniMap)
53   Вызывает UE_LOGF(LogWorldPartitionMiniMapBuilder, Error, "Failed to create Minimap. WorldPartitionMiniMap actor not found in the persistent level.")
54   Возвращает false
58 Записывает в bDebugCapture значение HasParam("DebugCapture")
61 Записывает в IterativeWorldBounds значение WorldMiniMap->GetMiniMapWorldBounds()
67 Объявляет — const FVector WorldSize = IterativeWorldBounds.GetSize();
68 Если (WorldSize.X >= (WORLD_MAX - 1) || WorldSize.Y >= (WORLD_MAX - 1) || WorldSize.Z >= (WORLD_MAX - 1))
70   Вызывает UE_LOG(LogWorldPartitionMiniMapBuilder, Warning, TEXT("The World BoundingBox is huge %s. Consider adding a AWorldPartitionMiniMapVolume to the level and set it to cover the surface expected to be part of the minimap."), *IterativeWorldBounds.ToString())
74 Вызывает WorldMiniMap->GetMiniMapResolution(MinimapImageSizeX, MinimapImageSizeY, WorldUnitsPerPixel)
78 Объявляет — TStrongObjectPtr<UTextureFactory> Factory(NewObject<UTextureFactory>());
79 Записывает в WorldMiniMap->MiniMapTexture значение Factory->CreateTexture2D(WorldMiniMap, TEXT("MinimapTexture"), RF_TextExportTransient)
80 Вызывает WorldMiniMap->MiniMapTexture->PreEditChange(nullptr)
82 Вызывает WorldMiniMap->MiniMapTexture->Source.Init(MinimapImageSizeX, MinimapImageSizeY, 1, 1, TSF_BGRA8)
83 Записывает в WorldMiniMap->MiniMapTexture->MipGenSettings значение TMGS_SimpleAverage
84 Записывает в WorldMiniMap->MiniMapWorldBounds значение IterativeWorldBounds
89 Записывает в WorldToMinimap значение FReversedZOrthoMatrix(IterativeWorldBounds.Min.X, IterativeWorldBounds.Max.X, IterativeWorldBounds.Min.Y, IterativeWorldBounds.Max.Y, 1.0f, 0.0f)
91 Объявляет — FVector3d Translation(IterativeWorldBounds.Max.X / IterativeWorldBounds.GetSize().X, IterativeWorldBounds.Max.Y / IterativeWorldBounds.GetSize().Y, 0);
92 Объявляет — FVector3d Scaling(MinimapImageSizeX, MinimapImageSizeY, 1);
94 Обновляет WorldToMinimap операцией *= с FTranslationMatrix(Translation)
95 Обновляет WorldToMinimap операцией *= с FScaleMatrix(Scaling)
98 Записывает в IncludedDataLayers значение WorldMiniMap->IncludedDataLayers
99 Записывает в ExcludedDataLayers значение WorldMiniMap->ExcludedDataLayers
101 Возвращает true
```

<a id="sym-1136242"></a>

## UWorldPartitionMiniMapBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 104 · function

```
bool UWorldPartitionMiniMapBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 104–183

```
106 Вызывает check(World != nullptr)
109 Объявляет — const FBox ClampedBounds = InCellInfo.Bounds.Overlap(IterativeWorldBounds);
112 Объявляет — const FVector3d MinimapMin = WorldToMinimap.TransformPosition(ClampedBounds.Min);
113 Объявляет — const FVector3d MinimapMax = WorldToMinimap.TransformPosition(ClampedBounds.Max);
115 Объявляет — int32 XMin = static_cast<int32>(FMath::Max(FMath::Floor(MinimapMin.X), 0));
116 Объявляет — int32 YMin = static_cast<int32>(FMath::Max(FMath::Floor(MinimapMin.Y), 0));
117 Объявляет — int32 XMax = static_cast<int32>(FMath::Max(FMath::Floor(MinimapMax.X), 0));
118 Объявляет — int32 YMax = static_cast<int32>(FMath::Max(FMath::Floor(MinimapMax.Y), 0));
120 Объявляет — const FIntVector2 DstMin(XMin, YMin);
121 Объявляет — const FIntVector2 DstMax(XMax, YMax);
123 Объявляет — const uint32 CaptureWidthPixels = DstMax.X - DstMin.X;
124 Объявляет — const uint32 CaptureHeightPixels = DstMax.Y - DstMin.Y;
127 Если (CaptureWidthPixels > 0 && CaptureHeightPixels > 0)
129   Объявляет — FString TextureName = FString::Format(TEXT("MinimapTile_{0}_{1}_{2}"), { InCellInfo.Location.X, InCellInfo.Location.Y, InCellInfo.Location.Z });
131   Объявляет — UTexture2D* TileTexture = NewObject<UTexture2D>(GetTransientPackage(), FName(TextureName), RF_Transient);
132   Вызывает TileTexture->Source.Init(CaptureWidthPixels, CaptureHeightPixels, 1, 1, TSF_BGRA8)
133   Записывает в TileTexture->PowerOfTwoMode значение ETexturePowerOfTwoSetting::PadToPowerOfTwo
135   Вызывает FWorldPartitionMiniMapHelper::CaptureBoundsMiniMapToTexture(World, GetTransientPackage(), CaptureWidthPixels, CaptureHeightPixels, TileTexture, TextureName, ClampedBounds, WorldMiniMap->CaptureSource, WorldMiniMap->CaptureWarmupFrames, [World]() { OnWarmupTick.Broadcast(World); })
142   Объявляет — const uint32 BPP = TileTexture->Source.GetBytesPerPixel();
143   Объявляет — const uint32 CopyWidthBytes = CaptureWidthPixels * BPP;
145   Объявляет — const uint8* SrcDataPtr = TileTexture->Source.LockMipReadOnly(0);
146   Вызывает check(SrcDataPtr)
149   Объявляет — uint8* const MiniMapDstPtr = WorldMiniMap->MiniMapTexture->Source.LockMip(0);
150   Вызывает check(MiniMapDstPtr)
152   Объявляет — const uint32 DstDataStrideBytes = WorldMiniMap->MiniMapTexture->Source.GetSizeX() * BPP;
153   Объявляет — uint8* const DstDataPtr = MiniMapDstPtr + (DstMin.Y * DstDataStrideBytes) + (DstMin.X * BPP);
154   Вызывает check(DstDataPtr)
156   Цикл — for (uint32 RowIdx = 0; RowIdx < CaptureHeightPixels; ++RowIdx)
158     Объявляет — uint8* DstCopy = DstDataPtr + DstDataStrideBytes * RowIdx;
159     Объявляет — const uint8* SrcCopy = SrcDataPtr + CopyWidthBytes * RowIdx;
161     Вызывает check(DstCopy >= DstDataPtr)
162     Вызывает check(DstCopy + CopyWidthBytes <= DstDataPtr + WorldMiniMap->MiniMapTexture->Source.CalcMipSize(0))
164     Вызывает check(SrcCopy >= SrcDataPtr)
165     Вызывает check(SrcCopy + CopyWidthBytes <= SrcDataPtr + TileTexture->Source.CalcMipSize(0))
167     Вызывает FMemory::Memcpy(DstCopy, SrcCopy, CopyWidthBytes)
171   Если (bDebugCapture)
173     Объявляет — const FString DirectoryPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("Minimap"));
174     Объявляет — FString MinimapDebugImagePath = DirectoryPath / World->GetName() + "_" + TextureName + ".bmp";
175     Вызывает FFileHelper::CreateBitmap(*MinimapDebugImagePath, TileTexture->Source.GetSizeX(), TileTexture->Source.GetSizeY(), (FColor*)SrcDataPtr)
178   Вызывает WorldMiniMap->MiniMapTexture->Source.UnlockMip(0)
179   Вызывает TileTexture->Source.UnlockMip(0)
182 Возвращает true
```

<a id="sym-1136243"></a>

## UWorldPartitionMiniMapBuilder::RunInternal::__anon645d34fa0102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 137 · function

```
UWorldPartitionMiniMapBuilder::RunInternal::__anon645d34fa0102()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [World]
138 Вызывает OnWarmupTick.Broadcast(World)
```

<a id="sym-1136244"></a>

## UWorldPartitionMiniMapBuilder::PostRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionMiniMapBuilder.cpp, строка 185 · function

```
bool UWorldPartitionMiniMapBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 185–270

```
187 Если (!bInRunSuccess)
189   Возвращает false
193 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
198 Если (bDebugCapture)
200   Объявляет — const FString DirectoryPath = FPaths::ConvertRelativePathToFull(FPaths::ProjectIntermediateDir() + TEXT("Minimap"));
201   Объявляет — FString MinimapDebugImagePath = DirectoryPath / World->GetName() + "-Minimap.bmp";
203   Объявляет — const void* MiniMapSourcePtr = WorldMiniMap->MiniMapTexture->Source.LockMipReadOnly(0);
204   Вызывает FFileHelper::CreateBitmap(*MinimapDebugImagePath, WorldMiniMap->MiniMapTexture->Source.GetSizeX(), WorldMiniMap->MiniMapTexture->Source.GetSizeY(), (const FColor*)MiniMapSourcePtr)
205   Вызывает WorldMiniMap->MiniMapTexture->Source.UnlockMip(0)
208 Записывает в WorldMiniMap->MiniMapTexture->PowerOfTwoMode значение ETexturePowerOfTwoSetting::PadToPowerOfTwo
209 Записывает в WorldMiniMap->MiniMapTexture->AdjustMinAlpha значение 1.f
210 Записывает в WorldMiniMap->MiniMapTexture->LODGroup значение TEXTUREGROUP_UI
211 Записывает в WorldMiniMap->MiniMapTexture->VirtualTextureStreaming значение true
213 Вызывает WorldMiniMap->MiniMapTexture->PostEditChange()
218 Объявляет — FVector2D TexturePOW2ScaleFactor = FVector2D((float)MinimapImageSizeX / FMath::RoundUpToPowerOfTwo(MinimapImageSizeX), (float)MinimapImageSizeY / FMath::RoundUpToPowerOfTwo(MinimapImageSizeY));
221 Записывает в WorldMiniMap->UVOffset.Min значение FVector2d(0, 0)
222 Записывает в WorldMiniMap->UVOffset.Max значение TexturePOW2ScaleFactor
223 Записывает в WorldMiniMap->UVOffset.bIsValid значение true
227 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
230 Объявляет — UPackage* WorldMiniMapExternalPackage = WorldMiniMap->GetExternalPackage();
231 Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(WorldMiniMapExternalPackage);
233 Если (!PackageHelper.Checkout(WorldMiniMapExternalPackage))
235   Вызывает UE_LOGF(LogWorldPartitionMiniMapBuilder, Error, "Error checking out package %ls.", *WorldMiniMapExternalPackage->GetName())
236   Возвращает false
239 Объявляет — FSavePackageArgs SaveArgs;
240 Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
241 Если (!UPackage::SavePackage(WorldMiniMapExternalPackage, nullptr, *PackageFileName, SaveArgs))
243   Вызывает UE_LOGF(LogWorldPartitionMiniMapBuilder, Error, "Error saving package %ls.", *WorldMiniMapExternalPackage->GetName())
244   Возвращает false
247 Если (!PackageHelper.AddToSourceControl(WorldMiniMapExternalPackage))
249   Вызывает UE_LOGF(LogWorldPartitionMiniMapBuilder, Error, "Error adding package %ls to revision control.", *WorldMiniMapExternalPackage->GetName())
250   Возвращает false
253 Объявляет — TArray<FString> ModifiedFiles = { PackageFileName };
256 Цикл — for (TActorIterator<AWorldPartitionMiniMap> It(World); It; ++It)
258   Если (*It != WorldMiniMap)
260     Если (UPackage* ExternalPackage = It->GetExternalPackage())
262       Вызывает PackageHelper.Delete(ExternalPackage)
263       Вызывает ModifiedFiles.Add(SourceControlHelpers::PackageFilename(ExternalPackage))
268 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt minimap for %s"), *World->GetName());
269 Возвращает OnFilesModified(ModifiedFiles, ChangeDescription)
```

<a id="sym-1136245"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionNavigationDataBuilder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136246"></a>

## UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 26 · function

```
UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder(FVTableHelper & Helper)
```

AST · строки 26–29

```
27 Инициализирует — : Super(Helper)
28 Пустое тело функции.
```

<a id="sym-1136247"></a>

## UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 31 · function

```
UWorldPartitionNavigationDataBuilder::UWorldPartitionNavigationDataBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 31–34

```
32 Инициализирует — : Super(ObjectInitializer)
33 Пустое тело функции.
```

<a id="sym-1136248"></a>

## UWorldPartitionNavigationDataBuilder::PreRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 36 · function

```
bool UWorldPartitionNavigationDataBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 36–77

```
39 Объявляет — UDataLayerManager* DataLayerManager = UDataLayerManager::GetDataLayerManager(World);
40 Перебор — for (const TObjectPtr<UDataLayerAsset>& DataLayer : World->GetWorldSettings()->BaseNavmeshDataLayers)
42   Если (DataLayer != nullptr)
44     Объявляет — const UDataLayerInstance* DataLayerInstance = DataLayerManager->GetDataLayerInstance(DataLayer);
45     Если (DataLayerInstance == nullptr)
47       Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Missing UDataLayerInstance for %ls.", *DataLayer->GetName())
49     Иначе
49       Если (DataLayerInstance->IsRuntime())
51         Вызывает IncludedDataLayers.Add(const_cast<UDataLayerAsset*>(DataLayerInstance->GetAsset()))
56 Объявляет — const TSubclassOf<APartitionActor>& NavigationDataActorClass = ANavigationDataChunkActor::StaticClass();
57 Объявляет — uint32 GridSize = NavigationDataActorClass->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(World);
58 Записывает в GridSize значение FMath::Max(GridSize, 1u)
61 Объявляет — const uint32 LoadingCellSizeSetting = World->GetWorldSettings()->NavigationDataBuilderLoadingCellSize;
62 Записывает в IterativeCellSize значение GridSize * FMath::Max(LoadingCellSizeSetting / GridSize, 1u)
66 Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, FNavigationSystemRunMode::EditorWorldPartitionBuildMode)
67 Записывает в IterativeCellOverlapSize значение FMath::CeilToInt32(FNavigationSystem::GetWorldPartitionNavigationDataBuilderOverlap(*World))
69 Записывает в bCleanBuilderPackages значение HasParam("CleanPackages")
71 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Starting NavigationDataBuilder")
72 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "   ANavigationDataChunkActor GridSize: %8i", GridSize)
73 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "   IterativeCellSize:                  %8i (%ix%i navigation datachunk partition actor per loaded cell)", IterativeCellSize, IterativeCellSize/GridSize, IterativeCellSize/GridSize)
74 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "   IterativeCellOverlapSize:           %8i", IterativeCellOverlapSize)
76 Возвращает true
```

<a id="sym-1136249"></a>

## UWorldPartitionNavigationDataBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 79 · function

```
bool UWorldPartitionNavigationDataBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 79–335

```
81 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, " ")
82 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "============================================================================================================")
83 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "RunInternal")
84 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Bounds %ls .", *InCellInfo.Bounds.ToString())
86 Объявляет — UWorldPartitionSubsystem* WorldPartitionSubsystem = World->GetSubsystem<UWorldPartitionSubsystem>();
87 Вызывает check(WorldPartitionSubsystem)
89 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
90 Вызывает check(WorldPartition)
92 Объявляет — TSet<UPackage*> NavigationDataChunkActorPackages;
95 Если (bCleanBuilderPackages)
97   Объявляет — TSet<UPackage*> PackagesToClean;
98   Цикл — for (TActorIterator<ANavigationDataChunkActor> ItActor(World); ItActor; ++ItActor)
100     Объявляет — UPackage* Package = ItActor->GetPackage();
101     Вызывает check(!PackagesToClean.Find(Package))
103     Если (Package)
105       Объявляет — const FString Filename = SourceControlHelpers::PackageFilename(Package->GetName());
106       Если (IPlatformFile::GetPlatformPhysical().FileExists(*Filename))
108         Вызывает PackagesToClean.Add(Package)
110       Иначе
112         Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Skippping package file already deleted: %ls", *Package->GetName())
117   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Number of packages to clear: %i", PackagesToClean.Num())
120   Если (!DeletePackages(PackageHelper, PackagesToClean.Array()))
122     Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Error deleting packages.")
127   Перебор — for (UPackage* Package : PackagesToClean)
129     Вызывает WorldPartition->OnPackageDeleted(Package)
132   Возвращает true
136 Цикл — for (TActorIterator<ANavigationDataChunkActor> ItActor(World); ItActor; ++ItActor)
138   Вызывает NavigationDataChunkActorPackages.Add(ItActor->GetPackage())
142 Объявляет — int32 Count = 0;
143 Объявляет — const FBox GeneratingBounds = InCellInfo.Bounds.ExpandBy(-IterativeCellOverlapSize);
144 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   GeneratingBounds %ls", *GeneratingBounds.ToString())
146 Цикл — for (TActorIterator<ANavigationDataChunkActor> It(World); It; ++It)
148   Операция — Count++
150   Объявляет — ANavigationDataChunkActor* Actor = *It;
151   Объявляет — const FVector Location = Actor->GetActorLocation();
153   Объявляет — auto IsInside2D = [](const FBox Bounds, const FVector& In) -> bool { return ((In.X >= Bounds.Min.X) && (In.X < Bounds.Max.X) && (In.Y >= Bounds.Min.Y) && (In.Y < Bounds.Max.Y)); };
158   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Location %ls %ls (%ls %ls)", *Location.ToCompactString(), IsInside2D(GeneratingBounds, Location) ? TEXT("inside") : TEXT("outside"), *Actor->GetName(), *Actor->GetPackage()->GetName())
161   Если (IsInside2D(GeneratingBounds, Location))
163     Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Destroy actor %ls in package %ls.", *Actor->GetName(), *Actor->GetPackage()->GetName())
164     Объявляет — const bool bDestroyed = World->DestroyActor(Actor);
165     Если (!bDestroyed)
167       Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Warning, "      Could not be destroy %ls.", *Actor->GetName())
171 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Number of ANavigationDataChunkActor: %i", Count)
174 Вызывает FStaticMeshCompilingManager::Get().FinishAllCompilation()
177 Вызывает GenerateNavigationData(WorldPartition, InCellInfo.Bounds, GeneratingBounds)
180 Цикл — for (TActorIterator<ANavigationDataChunkActor> ItActor(World); ItActor; ++ItActor)
182   Вызывает NavigationDataChunkActorPackages.Add(ItActor->GetPackage())
185   Объявляет — FString String;
186   Если (ItActor->GetPackage())
188     Обновляет String операцией += с ItActor->GetPackage()->GetName()
189     Обновляет String операцией += с UPackage::IsEmptyPackage(ItActor->GetPackage()) ? " empty" : " "
190     Обновляет String операцией += с ItActor->GetPackage()->IsDirty() ? " dirty" : " "
192   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Adding package %ls (from actor %ls).", *String, *ItActor->GetName())
195 Объявляет — TArray<UPackage*> PackagesToSave;
197 Объявляет — TArray<UPackage*> PackagesToAdd;
198 Объявляет — TArray<UPackage*> PackagesToDelete;
200 Перебор — for (UPackage* ActorPackage : NavigationDataChunkActorPackages)
203   Если (ActorPackage && ActorPackage->IsDirty())
205     Если (UPackage::IsEmptyPackage(ActorPackage))
207       Объявляет — const FString Filename = SourceControlHelpers::PackageFilename(ActorPackage->GetName());
208       Если (IPlatformFile::GetPlatformPhysical().FileExists(*Filename))
210         Вызывает PackagesToDelete.Add(ActorPackage)
212       Иначе
214         Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Skippping package file already deleted: %ls", *ActorPackage->GetName())
217     Иначе
219       Вызывает PackagesToAdd.Add(ActorPackage)
220       Вызывает PackagesToSave.Add(ActorPackage)
226 Если (!DeletePackages(PackageHelper, PackagesToDelete))
228   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Error deleting packages.")
229   Возвращает true
233 Если (!PackagesToSave.IsEmpty())
237   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckoutPackages)
238   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Checking out %d packages.", PackagesToAdd.Num())
240   Если (PackageHelper.UseSourceControl())
242     Вызывает FEditorFileUtils::CheckoutPackages(PackagesToAdd, /*OutPackagesCheckedOut*/nullptr, /*bErrorIfAlreadyCheckedOut*/false)
244   Иначе
247     Перебор — for (const UPackage* Package : PackagesToAdd)
249       Объявляет — const FString PackageFilename = SourceControlHelpers::PackageFilename(Package);
250       Если (IPlatformFile::GetPlatformPhysical().FileExists(*PackageFilename))
252         Если (!IPlatformFile::GetPlatformPhysical().SetReadOnly(*PackageFilename, /*bNewReadOnlyValue*/false))
254           Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Error setting %ls writable", *PackageFilename)
255           Возвращает true
262   Если (!SavePackages(PackagesToSave))
264     Возвращает true
269   Перебор — for (UPackage* Package : PackagesToDelete)
271     Вызывает WorldPartition->OnPackageDeleted(Package)
274   Если (PackageHelper.UseSourceControl())
278     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddingToSourceControl)
279     Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Adding packages to revision control.")
281     Если (!PackageHelper.AddToSourceControl(PackagesToAdd))
283       Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Error adding packages.")
284       Возвращает true
290     Вызывает AddedPackagesToSubmit.Reserve(AddedPackagesToSubmit.Num() + PackagesToAdd.Num())
291     Вызывает AddedPackagesToSubmitMap.Reserve(AddedPackagesToSubmitMap.Num() + PackagesToAdd.Num())
293     Перебор — for (const UPackage* Package : PackagesToAdd)
295       Объявляет — FString PackageFilename = SourceControlHelpers::PackageFilename(Package);
297       Вызывает checkSlow(AddedPackagesToSubmit.Find(PackageFilename) == INDEX_NONE)
298       Вызывает checkSlow(DeletedPackagesToSubmit.Find(PackageFilename) == INDEX_NONE)
300       Объявляет — const int32 Idx = AddedPackagesToSubmit.Add(PackageFilename);
301       Вызывает AddedPackagesToSubmitMap.Add(MoveTemp(PackageFilename), Idx)
306 Если (PackageHelper.UseSourceControl())
308   Вызывает DeletedPackagesToSubmit.Reserve(DeletedPackagesToSubmit.Num() + PackagesToDelete.Num())
310   Перебор — for (const UPackage* Package : PackagesToDelete)
312     Объявляет — const FString PackageFilename = SourceControlHelpers::PackageFilename(Package);
314     Вызывает checkSlow(DeletedPackagesToSubmit.Find(PackageFilename) == INDEX_NONE)
316     Объявляет — const int32* AddedIdx = AddedPackagesToSubmitMap.Find(PackageFilename);
318     Если (AddedIdx != nullptr)
321       Записывает в AddedPackagesToSubmit[*AddedIdx] значение FString(TEXT(""))
322       Объявляет — const int32 NumRemoved = AddedPackagesToSubmitMap.Remove(PackageFilename);
323       Вызывает ensure(NumRemoved == 1)
325     Иначе
327       Вызывает DeletedPackagesToSubmit.Add(PackageFilename)
332 Вызывает UPackage::WaitForAsyncFileWrites()
334 Возвращает true
```

<a id="sym-1136250"></a>

## UWorldPartitionNavigationDataBuilder::RunInternal::__anone255ecf90102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 154 · function

```
bool UWorldPartitionNavigationDataBuilder::RunInternal::__anone255ecf90102(const FBox Bounds, const FVector& In)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Возвращает ((In.X >= Bounds.Min.X) && (In.X < Bounds.Max.X) && (In.Y >= Bounds.Min.Y) && (In.Y < Bounds.Max.Y))
```

<a id="sym-1136251"></a>

## UWorldPartitionNavigationDataBuilder::PostRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 337 · function

```
bool UWorldPartitionNavigationDataBuilder::PostRun(UWorld * World,FPackageSourceControlHelper & PackageHelper,const bool bInRunSuccess)
```

AST · строки 337–369

```
339 Вызывает Super::PostRun(World, PackageHelper, bInRunSuccess)
341 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt navigation data for %s"), *World->GetName());
342 Объявляет — TArray<FString> PackagesToSubmit;
344 Вызывает PackagesToSubmit.Reserve(AddedPackagesToSubmit.Num() + DeletedPackagesToSubmit.Num())
347 Вызывает PackageHelper.GetMarkedForDeleteFiles(DeletedPackagesToSubmit, PackagesToSubmit)
349 Перебор — for (const FString& Filename : AddedPackagesToSubmit)
352   Если (Filename != FString(TEXT("")))
354     Вызывает PackagesToSubmit.Add(Filename)
358 Вызывает DeletedPackagesToSubmit.Empty()
359 Вызывает AddedPackagesToSubmit.Empty()
360 Вызывает AddedPackagesToSubmitMap.Empty()
362 Если (!OnFilesModified(PackagesToSubmit, ChangeDescription))
364   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "Error auto-submitting packages.")
365   Возвращает true
368 Возвращает true
```

<a id="sym-1136252"></a>

## GetCellName

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 371 · function

```
FName GetCellName(const UWorldPartition * WorldPartition,const UActorPartitionSubsystem::FCellCoord & InCellCoord)
```

AST · строки 371–376

```
373 Объявляет — const FString PackageName = FPackageName::GetShortName(WorldPartition->GetPackage());
374 Объявляет — const FString PackageNameNoPIEPrefix = UWorld::RemovePIEPrefix(PackageName);
375 Возвращает FName(*FString::Printf(TEXT("%s_%lld_%lld"), *PackageNameNoPIEPrefix, InCellCoord.X, InCellCoord.Y))
```

<a id="sym-1136253"></a>

## UWorldPartitionNavigationDataBuilder::GenerateNavigationData

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 378 · function

```
bool UWorldPartitionNavigationDataBuilder::GenerateNavigationData(UWorldPartition * WorldPartition,const FBox & LoadedBounds,const FBox & GeneratingBounds) const
```

AST · строки 378–488

```
380 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UWorldPartitionNavigationDataBuilder::GenerateNavigationData)
382 Объявляет — static int32 CallCount = 0;
383 Операция — CallCount++
384 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Iteration %i. GenerateNavigationData for LoadedBounds %ls", CallCount, *LoadedBounds.ToString())
386 Объявляет — UWorld* World = WorldPartition->GetWorld();
390 Вызывает FNavigationSystem::AddNavigationSystemToWorld(*World, FNavigationSystemRunMode::EditorWorldPartitionBuildMode)
392 Объявляет — UNavigationSystemBase* NavSystem = World->GetNavigationSystem();
393 Если (NavSystem == nullptr)
395   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "No navigation system to generate navigation data.")
396   Возвращает false
400 Объявляет — const FBox NavBounds = NavSystem->GetNavigableWorldBounds();
401 Если (!LoadedBounds.Intersect(NavBounds))
404   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "GenerateNavigationData finished (no intersection with nav bounds).")
405   Возвращает true
409 Вызывает NavSystem->SetBuildBounds(LoadedBounds)
410 Вызывает FNavigationSystem::Build(*World)
413 Объявляет — const FBox NavDataBounds = NavSystem->ComputeNavDataBounds();
414 Если (!LoadedBounds.Intersect(NavDataBounds))
417   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "GenerateNavigationData finished (no intersection with generated navigation data).")
418   Возвращает true
422 Объявляет — int32 ActorCount = 0;
425 Объявляет — const TSubclassOf<APartitionActor>& NavigationDataActorClass = ANavigationDataChunkActor::StaticClass();
427 Объявляет — int32 XMin = static_cast<int32>(GeneratingBounds.Min.X);
428 Объявляет — int32 YMin = static_cast<int32>(GeneratingBounds.Min.Y);
429 Объявляет — int32 XMax = static_cast<int32>(GeneratingBounds.Max.X);
430 Объявляет — int32 YMax = static_cast<int32>(GeneratingBounds.Max.Y);
432 Объявляет — const uint32 GridSize = FMath::Max(NavigationDataActorClass->GetDefaultObject<APartitionActor>()->GetDefaultGridSize(World), 1u);
434 Объявляет — const FIntRect GeneratingBounds2D(XMin, YMin, XMax, YMax);
435 Вызывает FActorPartitionGridHelper::ForEachIntersectingCell(NavigationDataActorClass, GeneratingBounds2D, World->PersistentLevel, [&WorldPartition, &ActorCount, World, &NavDataBounds, GridSize, this](const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FIntRect& InCellBounds)->bool { TRACE_CPUPROFILER_EVENT_SCOPE(MakeNavigationDataChunkActorForGridCell); const FBox2D CellBounds(FVector2D(InCellBounds.Min), FVector2D(InCellBounds.Max)); if (CellBounds.GetExtent().X < 1.f || CellBounds.GetExtent().Y < 1.f) { // Safety, since we reduce by 1.f below. UE_LOGF(LogWorldPartitionNavigationDataBuilder, Warning, "%ls: grid cell too small.", ANSI_TO_TCHAR(__FUNCTION__)); return false; } constexpr float HalfHeight = HALF_WORLD_MAX; const FBox QueryBounds(FVector(CellBounds.Min.X, CellBounds.Min.Y, -HalfHeight), FVector(CellBounds.Max.X, CellBounds.Max.Y, HalfHeight)); if (!NavDataBounds.IsValid || !NavDataBounds.Intersect(QueryBounds)) { // Skip if there is no navdata for this cell return true; } //@todo_ow: Properly handle data layers FActorSpawnParameters SpawnParams; SpawnParams.bDeferConstruction = true; SpawnParams.bCreateActorPackage = true; ANavigationDataChunkActor* DataChunkActor = World->SpawnActor<ANavigationDataChunkActor>(SpawnParams); ActorCount++; DataChunkActor->SetGridSize(GridSize); const FVector2D CellCenter = CellBounds.GetCenter(); DataChunkActor->SetActorLocation(FVector(CellCenter.X, CellCenter.Y, 0.f)); FBox TilesBounds(EForceInit::ForceInit); DataChunkActor->CollectNavData(QueryBounds, TilesBounds); FBox ChunkActorBounds(FVector(QueryBounds.Min.X, QueryBounds.Min.Y, TilesBounds.Min.Z), FVector(QueryBounds.Max.X, QueryBounds.Max.Y, TilesBounds.Max.Z)); ChunkActorBounds = ChunkActorBounds.ExpandBy(FVector(-1.f, -1.f, 1.f)); //reduce XY by 1cm to avoid precision issues causing potential overflow on neighboring cell, add 1cm in Z to have a minimum of volume. UE_LOGF(LogWorldPartitionNavigationDataBuilder, VeryVerbose, "Setting ChunkActorBounds to %ls", *ChunkActorBounds.ToString()); DataChunkActor->SetDataChunkActorBounds(ChunkActorBounds); const FName CellName = GetCellName(WorldPartition, InCellCoord); DataChunkActor->SetActorLabel(FString::Printf(TEXT("NavDataChunkActor_%s"), *CellName.ToString())); UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "%i) %ls added.", ActorCount, *DataChunkActor->GetName()); return true; })
486 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "GenerateNavigationData finished (%i actors added).", ActorCount)
487 Возвращает true
```

<a id="sym-1136254"></a>

## UWorldPartitionNavigationDataBuilder::GenerateNavigationData::__anone255ecf90202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 437 · function

```
bool UWorldPartitionNavigationDataBuilder::GenerateNavigationData::__anone255ecf90202(const UActorPartitionSubsystem::FCellCoord& InCellCoord, const FIntRect& InCellBounds)
```

Лямбда AST · строки 437–484

```
436 Захват лямбды — [&WorldPartition, &ActorCount, World, &NavDataBounds, GridSize, this]
438 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MakeNavigationDataChunkActorForGridCell)
440 Объявляет — const FBox2D CellBounds(FVector2D(InCellBounds.Min), FVector2D(InCellBounds.Max));
442 Если (CellBounds.GetExtent().X < 1.f || CellBounds.GetExtent().Y < 1.f)
445   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Warning, "%ls: grid cell too small.", ANSI_TO_TCHAR(__FUNCTION__))
446   Возвращает false
449 Объявляет — constexpr float HalfHeight = HALF_WORLD_MAX;
450 Объявляет — const FBox QueryBounds(FVector(CellBounds.Min.X, CellBounds.Min.Y, -HalfHeight), FVector(CellBounds.Max.X, CellBounds.Max.Y, HalfHeight));
452 Если (!NavDataBounds.IsValid || !NavDataBounds.Intersect(QueryBounds))
455   Возвращает true
459 Объявляет — FActorSpawnParameters SpawnParams;
460 Записывает в SpawnParams.bDeferConstruction значение true
461 Записывает в SpawnParams.bCreateActorPackage значение true
462 Объявляет — ANavigationDataChunkActor* DataChunkActor = World->SpawnActor<ANavigationDataChunkActor>(SpawnParams);
463 Операция — ActorCount++
465 Вызывает DataChunkActor->SetGridSize(GridSize)
467 Объявляет — const FVector2D CellCenter = CellBounds.GetCenter();
468 Вызывает DataChunkActor->SetActorLocation(FVector(CellCenter.X, CellCenter.Y, 0.f))
470 Объявляет — FBox TilesBounds(EForceInit::ForceInit);
471 Вызывает DataChunkActor->CollectNavData(QueryBounds, TilesBounds)
473 Объявляет — FBox ChunkActorBounds(FVector(QueryBounds.Min.X, QueryBounds.Min.Y, TilesBounds.Min.Z), FVector(QueryBounds.Max.X, QueryBounds.Max.Y, TilesBounds.Max.Z));
474 Записывает в ChunkActorBounds значение ChunkActorBounds.ExpandBy(FVector(-1.f, -1.f, 1.f))
475 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, VeryVerbose, "Setting ChunkActorBounds to %ls", *ChunkActorBounds.ToString())
476 Вызывает DataChunkActor->SetDataChunkActorBounds(ChunkActorBounds)
478 Объявляет — const FName CellName = GetCellName(WorldPartition, InCellCoord);
479 Вызывает DataChunkActor->SetActorLabel(FString::Printf(TEXT("NavDataChunkActor_%s"), *CellName.ToString()))
481 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "%i) %ls added.", ActorCount, *DataChunkActor->GetName())
483 Возвращает true
```

<a id="sym-1136255"></a>

## UWorldPartitionNavigationDataBuilder::SavePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 490 · function

```
bool UWorldPartitionNavigationDataBuilder::SavePackages(const TArray<UPackage * > & PackagesToSave) const
```

AST · строки 490–513

```
493 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SavingPackages)
494 Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Saving %d packages.", PackagesToSave.Num())
496 Перебор — for (UPackage* Package : PackagesToSave)
498   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Saving package  %ls.", *Package->GetName())
499   Объявляет — FString PackageFileName = SourceControlHelpers::PackageFilename(Package);
500   Объявляет — FSavePackageArgs SaveArgs;
501   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
502   Записывает в SaveArgs.SaveFlags значение SAVE_Async
503   Если (!UPackage::SavePackage(Package, nullptr, *PackageFileName, SaveArgs))
505     Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Error, "   Error saving package %ls.", *Package->GetName())
506     Возвращает false
510 Вызывает UPackage::WaitForAsyncFileWrites()
512 Возвращает true
```

<a id="sym-1136256"></a>

## UWorldPartitionNavigationDataBuilder::DeletePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionNavigationDataBuilder.cpp, строка 515 · function

```
bool UWorldPartitionNavigationDataBuilder::DeletePackages(const FPackageSourceControlHelper & PackageHelper,const TArray<UPackage * > & PackagesToDelete) const
```

AST · строки 515–534

```
517 Если (!PackagesToDelete.IsEmpty())
519   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeletePackages)
521   Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Log, "Deleting %d packages.", PackagesToDelete.Num())
522   Перебор — for (const UPackage* Package : PackagesToDelete)
524     Вызывает UE_LOGF(LogWorldPartitionNavigationDataBuilder, Verbose, "   Deleting package  %ls.", *Package->GetName())
527   Если (!PackageHelper.Delete(PackagesToDelete))
529     Возвращает false
533 Возвращает true
```

<a id="sym-1136257"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionRenameDuplicateBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136258"></a>

## FReplaceObjectRefsArchive::FReplaceObjectRefsArchive

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 33 · function

```
FReplaceObjectRefsArchive::FReplaceObjectRefsArchive(UObject * InRoot,const TMap<TObjectPtr<UObject>,TObjectPtr<UObject>> & InObjectsToReplace)
```

AST · строки 33–51

```
34 Инициализирует — : Root(InRoot) , ObjectsToReplace(InObjectsToReplace)
38 Вызывает SetIsPersistent(true)
41 Вызывает SetShouldSkipCompilingAssets(true)
43 Записывает в ArIgnoreOuterRef значение true
44 Записывает в ArIsObjectReferenceCollector значение true
45 Записывает в ArShouldSkipBulkData значение true
46 Записывает в ArIsModifyingWeakAndStrongReferences значение true
48 Вызывает SubObjects.Add(Root)
50 Вызывает Root->Serialize(*this)
```

<a id="sym-1136259"></a>

## FReplaceObjectRefsArchive::operator <<

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 53 · function

```
FArchive & FReplaceObjectRefsArchive::operator <<(UObject * & Obj)
```

Границы Ctags · строки 53–73

```
55 Если (Obj && !Obj->IsTemplate() && !Obj->HasAnyFlags(RF_Transient))
57   Объявляет — bool bWasAlreadyInSet;
58   Вызывает SubObjects.Add(Obj, &bWasAlreadyInSet)
60   Если (!bWasAlreadyInSet)
62     Если (const TObjectPtr<UObject>* ReplacementObject = ObjectsToReplace.Find(Obj))
64       Записывает в Obj значение *ReplacementObject
66     Иначе
66       Если (Obj->IsInOuter(Root))
68         Вызывает Obj->Serialize(*this)
72 Возвращает *this
```

<a id="sym-1136260"></a>

## DeleteExistingMapPackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 81 · function

```
bool DeleteExistingMapPackages(const FString & ExistingPackageName,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 81–134

```
83 Вызывает UE_SCOPED_TIMER(TEXT("Delete existing destination packages"), LogWorldPartitionRenameDuplicateBuilder, Display)
84 Объявляет — TArray<FString> PackagesToDelete;
86 Объявляет — FString ExistingMapPackageFilePath;
87 Если (FPackageName::TryConvertLongPackageNameToFilename(ExistingPackageName, ExistingMapPackageFilePath, FPackageName::GetMapPackageExtension()))
89   Если (IFileManager::Get().FileExists(*ExistingMapPackageFilePath))
91     Вызывает PackagesToDelete.Add(ExistingMapPackageFilePath)
94   Объявляет — FString BuildDataPackageName = ExistingPackageName + TEXT("_BuiltData");
95   Объявляет — FString ExistingBuildDataPackageFilePath = FPackageName::LongPackageNameToFilename(BuildDataPackageName, FPackageName::GetAssetPackageExtension());
96   Если (IFileManager::Get().FileExists(*ExistingBuildDataPackageFilePath))
98     Вызывает PackagesToDelete.Add(ExistingBuildDataPackageFilePath)
102   Объявляет — const TArray<FString> ExternalPackagesPaths = ULevel::GetExternalObjectsPaths(ExistingPackageName);
103   Перебор — for (const FString& ExternalPackagesPath : ExternalPackagesPaths)
105     Объявляет — FString ExternalPackagesFilePath = FPackageName::LongPackageNameToFilename(ExternalPackagesPath);
106     Если (IFileManager::Get().DirectoryExists(*ExternalPackagesFilePath))
108       Объявляет — const bool bSuccess = IFileManager::Get().IterateDirectoryRecursively(*ExternalPackagesFilePath, [&PackagesToDelete](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { FString Filename(FilenameOrDirectory); if (Filename.EndsWith(FPackageName::GetAssetPackageExtension())) { PackagesToDelete.Add(Filename); } } // Continue Directory Iteration return true; });
122       Если (!bSuccess)
124         Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to iterate existing external actors path: %ls", *ExternalPackagesPath)
125         Возвращает false
130   Возвращает UWorldPartitionBuilder::DeletePackages(PackagesToDelete, PackageHelper)
133 Возвращает true
```

<a id="sym-1136261"></a>

## DeleteExistingMapPackages::__anon175b93420102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 109 · function

```
DeleteExistingMapPackages::__anon175b93420102(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 109–120

```
108 Захват лямбды — [&PackagesToDelete]
110 Если (!bIsDirectory)
112   Объявляет — FString Filename(FilenameOrDirectory);
113   Если (Filename.EndsWith(FPackageName::GetAssetPackageExtension()))
115     Вызывает PackagesToDelete.Add(Filename)
119 Возвращает true
```

<a id="sym-1136262"></a>

## UWorldPartitionRenameDuplicateBuilder::UWorldPartitionRenameDuplicateBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 136 · function

```
UWorldPartitionRenameDuplicateBuilder::UWorldPartitionRenameDuplicateBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 136–141

```
137 Инициализирует — : Super(ObjectInitializer)
139 Вызывает GetParamValue("NewPackage=", NewPackageName)
140 Записывает в bRename значение HasParam("Rename")
```

<a id="sym-1136263"></a>

## UWorldPartitionRenameDuplicateBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 143 · function

```
bool UWorldPartitionRenameDuplicateBuilder::RunInternal(UWorld * World,const FCellInfo & CellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 143–462

```
145 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
146 Если (!WorldPartition)
148   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to retrieve WorldPartition.")
149   Возвращает false
152 Если (WorldPartition->GetActorDescContainerCount() > 1)
154   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Warning, "Actors coming from containers outside of %ls will not be duplicated", *WorldPartition->GetActorDescContainerInstance()->GetExternalActorPath())
158 Объявляет — TArray<TPair<FGuid, TArray<FGuid>>> ActorsWithRefs;
159 Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(WorldPartition); Iterator; ++Iterator)
161   Объявляет — FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(Iterator->GetGuid());
163   Объявляет — TArray<FGuid> ValidReferences;
164   Объявляет — const TArray<FGuid>& References = Iterator->GetReferences();
165   Перебор — for (const FGuid& Reference : References)
167     Если (WorldPartition->GetActorDescInstance(Reference))
169       Вызывает ValidReferences.Add(Reference)
171     Иначе
173       Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Warning, "Invalid reference %ls of actor %ls skipped", *Reference.ToString(EGuidFormats::DigitsWithHyphensInBraces), *ActorDescInstance->GetActorPackage().ToString())
177   Вызывает ActorsWithRefs.Emplace(Iterator->GetGuid(), ValidReferences)
180 Объявляет — TArray<TArray<FGuid>> ActorClusters = GenerateObjectsClusters(ActorsWithRefs);
182 Объявляет — UPackage* OriginalPackage = World->GetPackage();
183 Записывает в OriginalWorldName значение World->GetName()
184 Записывает в OriginalPackageName значение OriginalPackage->GetName()
186 Объявляет — TSet<FString> PackagesToDelete;
187 Если (bRename)
189   Если (World->PersistentLevel->MapBuildData)
191     Объявляет — FString BuildDataPackageName = OriginalPackageName + TEXT("_BuiltData");
192     Вызывает PackagesToDelete.Add(BuildDataPackageName)
195   Перебор — for (UPackage* ExternalPackage : OriginalPackage->GetExternalPackages())
197     Вызывает PackagesToDelete.Add(ExternalPackage->GetName())
198     Вызывает ResetLoaders(ExternalPackage)
202 Объявляет — const FString NewWorldName = FPackageName::GetLongPackageAssetName(NewPackageName);
205 Если (!DeleteExistingMapPackages(NewPackageName, PackageHelper))
207   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to delete existing destination package.")
208   Возвращает false
211 Объявляет — UPackage* NewPackage = CreatePackage(*NewPackageName);
212 Если (!NewPackage)
214   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to create destination package.")
215   Возвращает false
218 Объявляет — TMap<FGuid, FGuid> DuplicatedActorGuids;
219 Объявляет — TArray<UPackage*> DuplicatedPackagesToSave;
220 Объявляет — UWorld* NewWorld = nullptr;
222 Вызывает UE_SCOPED_TIMER(TEXT("Duplicating world"), LogWorldPartitionRenameDuplicateBuilder, Display)
223 Объявляет — FObjectDuplicationParameters DuplicationParameters(World, NewPackage);
224 Записывает в DuplicationParameters.DuplicateMode значение EDuplicateMode::World
226 Вызывает DuplicatedObjects.Empty()
227 Объявляет — TMap<UObject*, UObject*> DuplicatedObjectPtrs;
228 Записывает в DuplicationParameters.CreatedObjects значение &DuplicatedObjectPtrs
230 Записывает в NewWorld значение Cast<UWorld>(StaticDuplicateObjectEx(DuplicationParameters))
231 Вызывает check(NewWorld)
234 Перебор — for (const auto& Pair : DuplicatedObjectPtrs)
236   Вызывает DuplicatedObjects.Add(Pair.Key, Pair.Value)
239   Если (Pair.Value->IsPackageExternal())
241     Если (AActor* SourceActor = Cast<AActor>(Pair.Key))
243       Объявляет — AActor* DuplicatedActor = CastChecked<AActor>(Pair.Value);
245       Вызывает DuplicatedActorGuids.Add(SourceActor->GetActorGuid(), DuplicatedActor->GetActorGuid())
250 Вызывает DuplicatedPackagesToSave.Append(NewWorld->GetPackage()->GetExternalPackages())
251 Вызывает DuplicatedPackagesToSave.Add(NewWorld->GetPackage())
256 Объявляет — UWorld::InitializationValues IVS;
257 Вызывает IVS.RequiresHitProxies(false)
258 Вызывает IVS.ShouldSimulatePhysics(false)
259 Вызывает IVS.EnableTraceCollision(false)
260 Вызывает IVS.CreateNavigation(false)
261 Вызывает IVS.CreateAISystem(false)
262 Вызывает IVS.AllowAudioPlayback(false)
263 Вызывает IVS.CreatePhysicsScene(true)
264 Объявляет — FScopedEditorWorld NewEditorWorld(NewWorld, IVS);
267 Объявляет — FSoftObjectPathFixupArchive SoftObjectPathFixupArchive(OriginalPackageName + TEXT(".") + OriginalWorldName, NewPackageName + TEXT(".") + NewWorldName);
270 Вызывает UE_SCOPED_TIMER(TEXT("Saving actors"), LogWorldPartitionRenameDuplicateBuilder, Display)
272 Объявляет — auto ProcessLoadedActors = [&](TArray<FWorldPartitionReference>& ActorReferences) -> bool { if (!ActorReferences.Num()) { return true; } TArray<UPackage*> ActorPackages; for (const FWorldPartitionReference& ActorReference : ActorReferences) { AActor* Actor = ActorReference.GetActor(); UPackage* PreviousActorPackage = Actor->GetExternalPackage(); // Rename Actor first so new package gets created Actor->Rename(nullptr, NewWorld->PersistentLevel, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); TArray<UObject*> DependantObjects; ForEachObjectWithPackage(PreviousActorPackage, [&DependantObjects](UObject* Object) { DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None); // Move dependant objects into the new actor package for (UObject* DependantObject : DependantObjects) //-V1078 { DependantObject->Rename(nullptr, Actor->GetExternalPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } // Releases file handle so it can be deleted if (bRename) { ResetLoaders(PreviousActorPackage); } // Patch SoftObject Paths SoftObjectPathFixupArchive.Fixup(Actor); // Patch Duplicated Object Refs FReplaceObjectRefsArchive(Actor, DuplicatedObjects); ActorPackages.Add(Actor->GetPackage()); } UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Display, "Saving %d actor(s)", ActorPackages.Num()); if (!UWorldPartitionBuilder::SavePackages(ActorPackages, PackageHelper)) { UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to save actor packages:"); for (UPackage* ActorPackage : ActorPackages) { UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "    Package: %ls", *ActorPackage->GetName()); } return false; } ActorPackages.Empty(); // Rename Actor(s) back into their original Outer so that they stay valid until the next GC. // This is to prevent failures when some non-serialized references get taken by loaded actors this makes sure those references will resolve. (example that no longer exists: Landscape SplineHandles) for (FWorldPartitionReference ActorReference : ActorReferences) { AActor* Actor = ActorReference.GetActor(); UPackage* NewActorPackage = Actor->GetExternalPackage(); check(Actor); Actor->Rename(nullptr, World->PersistentLevel, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); TArray<UObject*> DependantObjects; ForEachObjectWithPackage(NewActorPackage, [&DependantObjects](UObject* Object) { DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None); // Move back dependant objects into the previous actor package for (UObject* DependantObject : DependantObjects) //-V1078 { DependantObject->Rename(nullptr, Actor->GetExternalPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch); } } ActorReferences.Empty(); return true; };
355 Объявляет — TArray<FWorldPartitionReference> ActorReferences;
356 Перебор — for (const TArray<FGuid>& ActorCluster : ActorClusters)
358   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Display, "Processing cluster with %d actor(s)", ActorCluster.Num())
359   Перебор — for (const FGuid& ActorGuid : ActorCluster)
362     Если (!DuplicatedActorGuids.Contains(ActorGuid))
364       Объявляет — FWorldPartitionReference ActorReference(WorldPartition, ActorGuid);
365       Вызывает check(ActorReference.IsValid())
366       Объявляет — AActor* Actor = ActorReference.GetActor();
367       Вызывает check(Actor)
368       Вызывает ActorReferences.Add(ActorReference)
372     Если (bRename)
374       Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstance(ActorGuid);
375       Вызывает check(ActorDescInstance)
377       Вызывает PackagesToDelete.Add(ActorDescInstance->GetActorPackage().ToString())
381   Если (FWorldPartitionHelpers::ShouldCollectGarbage())
383     Если (!ProcessLoadedActors(ActorReferences))
385       Возвращает false
387     Вызывает FWorldPartitionHelpers::DoCollectGarbage()
392 Если (!ProcessLoadedActors(ActorReferences))
394   Возвращает false
400 Вызывает UE_SCOPED_TIMER(TEXT("Saving new map packages"), LogWorldPartitionRenameDuplicateBuilder, Display)
401 Если (!UWorldPartitionBuilder::SavePackages(DuplicatedPackagesToSave, PackageHelper))
403   Возвращает false
410 Вызывает UE_SCOPED_TIMER(TEXT("Validating actors"), LogWorldPartitionRenameDuplicateBuilder, Display)
411 Цикл — for (FActorDescContainerInstanceCollection::TConstIterator<> Iterator(WorldPartition); Iterator; ++Iterator)
413   Объявляет — const FWorldPartitionActorDescInstance* SourceActorDescInstance = *Iterator;
414   Объявляет — FGuid* DuplicatedGuid = DuplicatedActorGuids.Find(SourceActorDescInstance->GetGuid());
415   Объявляет — const FWorldPartitionActorDescInstance* NewActorDescInstance = NewWorld->GetWorldPartition()->GetActorDescInstance(DuplicatedGuid ? *DuplicatedGuid : SourceActorDescInstance->GetGuid());
416   Если (!NewActorDescInstance)
418     Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Warning, "Failed to find source actor for Actor: %ls", *SourceActorDescInstance->GetActorSoftPath().ToString())
420   Иначе
422     Если (NewActorDescInstance->GetReferences().Num() != SourceActorDescInstance->GetReferences().Num())
424       Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Warning, "Actor: %ls and Source Actor: %ls have mismatching reference count", *NewActorDescInstance->GetActorSoftPath().ToString(), *SourceActorDescInstance->GetActorSoftPath().ToString())
426     Иначе
428       Перебор — for (const FGuid& ReferenceGuid : SourceActorDescInstance->GetReferences())
430         Объявляет — FGuid* DuplicateReferenceGuid = DuplicatedActorGuids.Find(ReferenceGuid);
431         Если (!NewActorDescInstance->GetReferences().Contains(DuplicateReferenceGuid ? *DuplicateReferenceGuid : ReferenceGuid))
433           Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Warning, "Actor: %ls and Source Actor: %ls have mismatching reference", *NewActorDescInstance->GetActorSoftPath().ToString(), *SourceActorDescInstance->GetActorSoftPath().ToString())
442 Вызывает DuplicatedObjects.Empty()
445 Если (PackagesToDelete.Num() > 0)
447   Вызывает UE_SCOPED_TIMER(TEXT("Delete source packages (-rename switch)"), LogWorldPartitionRenameDuplicateBuilder, Display)
449   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Display, "Deleting %d packages", PackagesToDelete.Num())
450   Если (!PackageHelper.Delete(PackagesToDelete.Array()))
452     Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to delete source packages:")
453     Перебор — for (const FString& PackageToDelete : PackagesToDelete)
455       Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "    Package: %ls", *PackageToDelete)
457     Возвращает false
461 Возвращает true
```

<a id="sym-1136264"></a>

## UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 273 · function

```
bool UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202(TArray<FWorldPartitionReference>& ActorReferences)
```

Лямбда AST · строки 273–353

```
272 Захват лямбды — [&]
274 Если (!ActorReferences.Num())
276   Возвращает true
279 Объявляет — TArray<UPackage*> ActorPackages;
281 Перебор — for (const FWorldPartitionReference& ActorReference : ActorReferences)
283   Объявляет — AActor* Actor = ActorReference.GetActor();
284   Объявляет — UPackage* PreviousActorPackage = Actor->GetExternalPackage();
287   Вызывает Actor->Rename(nullptr, NewWorld->PersistentLevel, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
289   Объявляет — TArray<UObject*> DependantObjects;
290   Вызывает ForEachObjectWithPackage(PreviousActorPackage, [&DependantObjects](UObject* Object) { DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None)
297   Перебор — for (UObject* DependantObject : DependantObjects) //-V1078
299     Вызывает DependantObject->Rename(nullptr, Actor->GetExternalPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
303   Если (bRename)
305     Вызывает ResetLoaders(PreviousActorPackage)
309   Вызывает SoftObjectPathFixupArchive.Fixup(Actor)
311   Вызывает FReplaceObjectRefsArchive(Actor, DuplicatedObjects)
313   Вызывает ActorPackages.Add(Actor->GetPackage())
316 Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Display, "Saving %d actor(s)", ActorPackages.Num())
317 Если (!UWorldPartitionBuilder::SavePackages(ActorPackages, PackageHelper))
319   Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to save actor packages:")
320   Перебор — for (UPackage* ActorPackage : ActorPackages)
322     Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "    Package: %ls", *ActorPackage->GetName())
324   Возвращает false
326 Вызывает ActorPackages.Empty()
330 Перебор — for (FWorldPartitionReference ActorReference : ActorReferences)
332   Объявляет — AActor* Actor = ActorReference.GetActor();
333   Объявляет — UPackage* NewActorPackage = Actor->GetExternalPackage();
334   Вызывает check(Actor)
335   Вызывает Actor->Rename(nullptr, World->PersistentLevel, REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
337   Объявляет — TArray<UObject*> DependantObjects;
338   Вызывает ForEachObjectWithPackage(NewActorPackage, [&DependantObjects](UObject* Object) { DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None)
345   Перебор — for (UObject* DependantObject : DependantObjects) //-V1078
347     Вызывает DependantObject->Rename(nullptr, Actor->GetExternalPackage(), REN_NonTransactional | REN_DontCreateRedirectors | REN_DoNotDirty | REN_AllowPackageLinkerMismatch)
350 Вызывает ActorReferences.Empty()
352 Возвращает true
```

<a id="sym-1136265"></a>

## UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202::__anon175b93420302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 291 · function

```
UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202::__anon175b93420302(UObject* Object)
```

Лямбда AST · строки 291–294

```
290 Захват лямбды — [&DependantObjects]
292 Вызывает DependantObjects.Add(Object)
293 Возвращает true
```

<a id="sym-1136266"></a>

## UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202::__anon175b93420402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 339 · function

```
UWorldPartitionRenameDuplicateBuilder::RunInternal::__anon175b93420202::__anon175b93420402(UObject* Object)
```

Лямбда AST · строки 339–342

```
338 Захват лямбды — [&DependantObjects]
340 Вызывает DependantObjects.Add(Object)
341 Возвращает true
```

<a id="sym-1136267"></a>

## UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 464 · function

```
bool UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown(FPackageSourceControlHelper & PackageHelper)
```

AST · строки 464–518

```
466 Если (!UWorldPartitionBuilder::PostWorldTeardown(PackageHelper))
468   Возвращает false
472 Если (bRename)
475   Объявляет — UPackage* OriginalPackage = FindPackage(nullptr, *OriginalPackageName);
476   Вызывает ResetLoaders(OriginalPackage)
477   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
478   Вызывает check(!FindPackage(nullptr, *OriginalPackageName))
480   Объявляет — UPackage* RedirectorPackage = CreatePackage(*OriginalPackageName);
481   Вызывает RedirectorPackage->ThisContainsMap()
483   Объявляет — UObjectRedirector* Redirector = NewObject<UObjectRedirector>(RedirectorPackage, *OriginalWorldName, RF_Standalone | RF_Public);
484   Объявляет — FSoftObjectPath RedirectorPath(Redirector);
486   Объявляет — UPackage* NewWorldPackage = LoadPackage(nullptr, *NewPackageName, LOAD_None);
487   Записывает в Redirector->DestinationObject значение UWorld::FindWorldInPackage(NewWorldPackage)
488   Вызывает check(Redirector->DestinationObject)
489   Вызывает RedirectorPackage->MarkAsFullyLoaded()
492   Вызывает UE_SCOPED_TIMER(TEXT("Saving new redirector"), LogWorldPartitionRenameDuplicateBuilder, Display)
493   Если (!UWorldPartitionBuilder::SavePackages({ RedirectorPackage }, PackageHelper))
495     Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to save redirector package: %ls", *RedirectorPackage->GetName())
496     Возвращает false
500   Вызывает ResetLoaders(RedirectorPackage)
501   Вызывает ForEachObjectWithPackage(RedirectorPackage, [](UObject* Object) { Object->ClearFlags(RF_Standalone); return true; }, EGetObjectsFlags::None)
506   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
507   Вызывает check(!FindPackage(nullptr, *OriginalPackageName))
509   Объявляет — UWorld* RedirectedWorld = CastChecked<UWorld>(RedirectorPath.TryLoad());
510   Если (!RedirectedWorld)
512     Вызывает UE_LOGF(LogWorldPartitionRenameDuplicateBuilder, Error, "Failed to validate redirector package: %ls", *RedirectorPackage->GetName())
513     Возвращает false
517 Возвращает true
```

<a id="sym-1136268"></a>

## UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown::__anon175b93420502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRenameDuplicateBuilder.cpp, строка 502 · function

```
UWorldPartitionRenameDuplicateBuilder::PostWorldTeardown::__anon175b93420502(UObject* Object)
```

Лямбда AST · строки 502–505

```
501 Захват лямбды — []
503 Вызывает Object->ClearFlags(RF_Standalone)
504 Возвращает true
```

<a id="sym-1136269"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionResaveActorsBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136270"></a>

## UWorldPartitionResaveActorsBuilder::UWorldPartitionResaveActorsBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 28 · function

```
UWorldPartitionResaveActorsBuilder::UWorldPartitionResaveActorsBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–30

```
29 Инициализирует — : Super(ObjectInitializer)
30 Пустое тело функции.
```

<a id="sym-1136271"></a>

## UWorldPartitionResaveActorsBuilder::PreRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 32 · function

```
bool UWorldPartitionResaveActorsBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 32–81

```
34 Объявляет — TArray<FString> Tokens, Switches;
35 Вызывает UCommandlet::ParseCommandLine(*GetBuilderArgs(), Tokens, Switches)
37 Если (!UCommandlet::ApplyCommandLineSwitches(this, Switches))
39   Возвращает false
42 Если (bSwitchActorPackagingSchemeToReduced)
44   Если (!ActorClassName.IsEmpty())
46     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "SwitchActorPackagingSchemeToReduced is not compatible with ActorClassName")
47     Возвращает false
49   Иначе
49     Если (!ActorClassesFromFile.IsEmpty())
51       Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "SwitchActorPackagingSchemeToReduced is not compatible with ActorClassesFromFile")
52       Возвращает false
54     Иначе
54       Если (!ActorTags.IsEmpty())
56         Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "SwitchActorPackagingSchemeToReduced is not compatible with ActorTags")
57         Возвращает false
59       Иначе
59         Если (!ActorProperties.IsEmpty())
61           Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "SwitchActorPackagingSchemeToReduced is not compatible with ActorProperties")
62           Возвращает false
64         Иначе
64           Если (bResaveDirtyActorDescsOnly)
66             Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "SwitchActorPackagingSchemeToReduced is not compatible with ResaveDirtyActorDescsOnly")
67             Возвращает false
71 Если (bEnableActorFolders)
73   Если (bResaveDirtyActorDescsOnly)
75     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "EnableActorFolders is not compatible with ResaveDirtyActorDescsOnly")
76     Возвращает false
80 Возвращает true
```

<a id="sym-1136272"></a>

## UWorldPartitionResaveActorsBuilder::GetActorClassesFilter

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 83 · function

```
TArray<TSubclassOf<AActor>> UWorldPartitionResaveActorsBuilder::GetActorClassesFilter()
```

AST · строки 83–161

```
85 Объявляет — TArray<TSubclassOf<AActor>> ActorClasses;
87 Объявляет — auto GetActorClassFromName = [](const FString& ClassName) { // Look for native classes UClass* ActorClass = UClass::TryFindTypeSlow<UClass>(ClassName); if (!ActorClass) { // Look for a fully qualified BP class ActorClass = LoadClass<AActor>(nullptr, *ClassName, nullptr, LOAD_NoWarn, nullptr); if (!ActorClass) { // Look for a package BP if (FPackageName::DoesPackageExist(ClassName)) { ActorClass = LoadClass<AActor>(nullptr, *FString::Printf(TEXT("%s.%s_C"), *ClassName, *FPackageName::GetLongPackageAssetName(ClassName)), nullptr, LOAD_NoWarn, nullptr); } } } return ActorClass; };
110 Если (!ActorClassName.IsEmpty())
112   Вызывает check(!bSwitchActorPackagingSchemeToReduced)
114   Объявляет — UClass* ActorClass = GetActorClassFromName(ActorClassName);
115   Если (ActorClass)
117     Вызывает ActorClasses.Add(ActorClass)
119   Иначе
121     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to find Actor Class: %ls.", *ActorClassName)
124 Иначе
124   Если (!ActorClassesFromFile.IsEmpty())
126     Объявляет — TArray<FString> ClassesNames;
128     Объявляет — bool bReadFile = FFileHelper::LoadFileToStringArray(ClassesNames, *ActorClassesFromFile);
129     Если (bReadFile)
131       Перебор — for (const FString& ClassName : ClassesNames)
133         Объявляет — UClass* ActorClass = GetActorClassFromName(ClassName);
134         Если (ActorClass)
136           Вызывает ActorClasses.Add(ActorClass)
138         Иначе
140           Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Warning, "Failed to find Actor Class: %ls.", *ClassName)
144       Если (ActorClasses.IsEmpty())
146         Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to find any valid actor classes in file: %ls.", *ActorClassesFromFile)
149     Иначе
151       Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to open/process actor classes in file: %ls.", *ActorClassesFromFile)
154   Иначе
157     Вызывает ActorClasses.Add(AActor::StaticClass())
160 Возвращает ActorClasses
```

<a id="sym-1136273"></a>

## UWorldPartitionResaveActorsBuilder::GetActorClassesFilter::__anonf9645e010102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 88 · function

```
UWorldPartitionResaveActorsBuilder::GetActorClassesFilter::__anonf9645e010102(const FString& ClassName)
```

Лямбда AST · строки 88–108

```
87 Захват лямбды — []
90 Объявляет — UClass* ActorClass = UClass::TryFindTypeSlow<UClass>(ClassName);
92 Если (!ActorClass)
95   Записывает в ActorClass значение LoadClass<AActor>(nullptr, *ClassName, nullptr, LOAD_NoWarn, nullptr)
97   Если (!ActorClass)
100     Если (FPackageName::DoesPackageExist(ClassName))
102       Записывает в ActorClass значение LoadClass<AActor>(nullptr, *FString::Printf(TEXT("%s.%s_C"), *ClassName, *FPackageName::GetLongPackageAssetName(ClassName)), nullptr, LOAD_NoWarn, nullptr)
107 Возвращает ActorClass
```

<a id="sym-1136274"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 163 · function

```
bool UWorldPartitionResaveActorsBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 163–569

```
165 Объявляет — UPackage* WorldPackage = World->GetPackage();
168 Объявляет — TArray<TSubclassOf<AActor>> ActorClasses = GetActorClassesFilter();
169 Если (ActorClasses.IsEmpty())
171   Возвращает false
174 Объявляет — TArray<FString> PackagesToDelete;
175 Объявляет — TArray<FString> DirtyActorDescsOld;
176 Объявляет — TArray<FString> DirtyActorDescsNew;
178 Объявляет — UWorldPartition* WorldPartition = World->GetWorldPartition();
179 Если (!WorldPartition)
181   Если (!World->PersistentLevel->bUseExternalActors)
183     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Cannot work on maps not using one file per actor.")
184     Возвращает false
187   Если (bSwitchActorPackagingSchemeToReduced)
189     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Cannot switch actor packaging scheme on non-partitioned worlds.")
190     Возвращает false
193   Если (bEnableActorFolders)
195     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Cannot enable actor folders non-partitioned worlds.")
196     Возвращает false
199   Если (UActorDescContainer* LevelContainer = UActorDescContainerSubsystem::GetChecked().RegisterContainer(UActorDescContainer::FInitializeParams{ World->GetPackage()->GetLoadedPath().GetPackageFName() }))
201     Объявляет — TArray<UPackage*> PackagesToSave;
202     Цикл — for (FActorDescList::TIterator<> ActorDescIterator(LevelContainer); ActorDescIterator; ++ActorDescIterator)
204       Если (AActor* Actor = FindObject<AActor>(World->PersistentLevel, *ActorDescIterator->GetActorName().ToString()))
206         Объявляет — UPackage* Package = Actor->GetExternalPackage();
207         Вызывает check(Package)
209         Если (bResaveDirtyActorDescsOnly)
211           Объявляет — TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = Actor->CreateActorDesc();
213           Если (!ActorDescIterator->IsResaveNeeded() && !ActorDescIterator->ShouldResave(NewActorDesc.Get()))
215             Переходит к следующей итерации — continue;
218           Если (bDiffDirtyActorDescs)
220             Вызывает DirtyActorDescsOld.Add(ActorDescIterator->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff))
221             Вызывает DirtyActorDescsNew.Add(NewActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff))
224           Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Log, "Package %ls needs to be resaved.", *Package->GetName())
227         Если (!bReportOnly)
229           Вызывает PackagesToSave.Add(Package)
234     Вызывает UActorDescContainerSubsystem::GetChecked().UnregisterContainer(LevelContainer)
236     Если (!UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper))
238       Возвращает false
242 Иначе
244   Если (bSwitchActorPackagingSchemeToReduced)
246     Если (World->PersistentLevel->GetActorPackagingScheme() == EActorPackagingScheme::Reduced)
248       Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "World is already using the reduced actor packaging scheme.")
249       Возвращает false
252     Записывает в World->PersistentLevel->ActorPackagingScheme значение EActorPackagingScheme::Reduced
255   Если (bEnableActorFolders)
257     Если (World->PersistentLevel->IsUsingActorFolders())
259       Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "World is already using actor folder objects.")
260       Возвращает false
263     Вызывает World->PersistentLevel->SetUseActorFolders(true)
264     Записывает в World->PersistentLevel->bFixupActorFoldersAtLoad значение false
267   Если (bSwitchActorPackagingSchemeToReduced)
269     Записывает в World->PersistentLevel->ActorPackagingScheme значение EActorPackagingScheme::Reduced
272     Объявляет — TArray<TPair<FGuid, TArray<FGuid>>> ActorsWithRefs;
273     Цикл — for (FActorDescContainerInstanceCollection::TIterator<> Iterator(WorldPartition); Iterator; ++Iterator)
275       Вызывает ActorsWithRefs.Emplace(Iterator->GetGuid(), Iterator->GetReferences())
278     Объявляет — TArray<TArray<FGuid>> Clusters = GenerateObjectsClusters(ActorsWithRefs);
280     Объявляет — TSet<FWorldPartitionReference> LoadedReferences;
281     Объявляет — TArray<UPackage*> PackagesToSave;
282     Перебор — for (const TArray<FGuid>& Cluster : Clusters)
285       Объявляет — TArray<FWorldPartitionReference> ActorReferences;
286       Вызывает ActorReferences.Reserve(Cluster.Num())
287       Перебор — for (const FGuid& ActorGuid : Cluster)
289         Вызывает ActorReferences.Emplace(WorldPartition, ActorGuid)
291       Вызывает LoadedReferences.Append(ActorReferences)
294       Перебор — for (FWorldPartitionReference& ActorReference : ActorReferences)
296         Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = *ActorReference;
297         Объявляет — AActor* Actor = ActorReference.GetActor();
299         Если (!Actor)
301           Вызывает PackagesToDelete.Add(ActorDescInstance->GetActorPackage().ToString())
302           Переходит к следующей итерации — continue;
304         Иначе
306           Объявляет — UPackage* Package = Actor->GetExternalPackage();
307           Вызывает check(Package)
309           Если (!bReportOnly)
312             Вызывает PackagesToDelete.Add(ActorDescInstance->GetActorPackage().ToString())
315             Вызывает Actor->SetPackageExternal(false)
318             Объявляет — TArray<UObject*> DependantObjects;
319             Вызывает ForEachObjectWithPackage(Package, [&DependantObjects](UObject* Object) { DependantObjects.Add(Object); return true; }, EGetObjectsFlags::None)
326             Перебор — for (UObject* DependantObject : DependantObjects)
328               Вызывает DependantObject->Rename(nullptr, WorldPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
332             Вызывает Actor->SetPackageExternal(true)
335             Объявляет — UPackage* NewActorPackage = Actor->GetExternalPackage();
336             Перебор — for (UObject* DependantObject : DependantObjects)
338               Вызывает DependantObject->Rename(nullptr, NewActorPackage, REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
341             Вызывает PackagesToSave.Add(NewActorPackage)
346       Если (FWorldPartitionHelpers::ShouldCollectGarbage())
348         Если (!UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper))
350           Возвращает false
353         Вызывает PackagesToSave.Empty()
354         Вызывает LoadedReferences.Empty()
355         Вызывает FWorldPartitionHelpers::DoCollectGarbage()
360     Если (!UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper))
362       Возвращает false
364     Вызывает PackagesToSave.Empty()
365     Вызывает LoadedReferences.Empty()
366     Вызывает FWorldPartitionHelpers::DoCollectGarbage()
368   Иначе
370     Если (bResaveBlueprints)
373       Объявляет — FWorldPartitionClassDescRegistry& ClassDescRegistry = FWorldPartitionClassDescRegistry::Get();
375       Объявляет — TArray<FTopLevelAssetPath> ClassesToResave;
376       Объявляет — TMap<FTopLevelAssetPath, TArray<FTopLevelAssetPath>> ClassHierarchy;
377       Перебор — for (auto& [ClassPath, ParentClassPath] : ClassDescRegistry.GetParentClassMap())
379         Вызывает ClassHierarchy.FindOrAdd(ParentClassPath).Add(ClassPath)
381         Если (!ClassPath.ToString().StartsWith(TEXT("/Script/")) && ParentClassPath.ToString().StartsWith(TEXT("/Script/")))
383           Вызывает ClassesToResave.Add(ClassPath)
387       Объявляет — TArray<UPackage*> PackagesToSave;
388       Цикл с условием — while (!ClassesToResave.IsEmpty())
390         Перебор — for (const FTopLevelAssetPath& ClassToResave : ClassesToResave)
392           Объявляет — UPackage* ClassPackage = LoadPackage(nullptr, *ClassToResave.GetPackageName().ToString(), LOAD_None);
394           Если (!ClassPackage)
396             Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to load package for class '%ls'", *ClassToResave.ToString())
397             Возвращает false
400           Вызывает PackagesToSave.Add(ClassPackage)
402           Если (FWorldPartitionHelpers::HasExceededMaxMemory())
404             Вызывает UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper, true)
405             Вызывает FWorldPartitionHelpers::DoCollectGarbage()
406             Вызывает PackagesToSave.Empty()
410         Объявляет — const TArray<FTopLevelAssetPath> ParentClasses = MoveTemp(ClassesToResave);
412         Перебор — for (const FTopLevelAssetPath& ParentClass : ParentClasses)
414           Обновляет ClassesToResave операцией += с ClassHierarchy.FindRef(ParentClass)
418       Вызывает UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper)
419       Вызывает FWorldPartitionHelpers::DoCollectGarbage()
422     Объявляет — TArray<UPackage*> PackagesToSave;
424     Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingParams ForEachActorWithLoadingParams;
426     Записывает в ForEachActorWithLoadingParams.ActorClasses значение ActorClasses
428     Записывает в ForEachActorWithLoadingParams.FilterActorDesc значение [this](const FWorldPartitionActorDesc* ActorDesc) -> bool { for (const FName& ActorTag : ActorDesc->GetTags()) { if (ActorTags.Contains(ActorTag)) { return true; } } for (auto [PropertyName, PropertyValue] : ActorProperties) { FName Value; if (ActorDesc->GetProperty(PropertyName, &Value)) { if (Value == PropertyValue) { return true; } } } return ActorTags.IsEmpty() && ActorProperties.IsEmpty(); }
453     Записывает в ForEachActorWithLoadingParams.OnPreGarbageCollect значение [&PackagesToSave, &PackageHelper]() { UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper, true); PackagesToSave.Empty(); }
459     Вызывает FWorldPartitionHelpers::ForEachActorWithLoading(WorldPartition, [this, &PackagesToDelete, &PackagesToSave, &DirtyActorDescsOld, &DirtyActorDescsNew](const FWorldPartitionActorDescInstance* ActorDescInstance) { AActor* Actor = ActorDescInstance->GetActor(); if (!Actor) { PackagesToDelete.Add(ActorDescInstance->GetActorPackage().ToString()); } else { if (bEnableActorFolders) { if (!Actor->CreateOrUpdateActorFolder()) { UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to create actor folder for actor %ls.", *Actor->GetName()); return true; } } UPackage* Package = Actor->GetExternalPackage(); check(Package); if (bResaveDirtyActorDescsOnly) { const FWorldPartitionActorDesc* ActorDesc = ActorDescInstance->GetActorDesc(); TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = Actor->CreateActorDesc(); if (!ActorDesc->IsResaveNeeded() && !ActorDesc->ShouldResave(NewActorDesc.Get())) { return true; } if (bDiffDirtyActorDescs) { DirtyActorDescsOld.Add(ActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff)); DirtyActorDescsNew.Add(NewActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff)); } UE_LOGF(LogWorldPartitionResaveActorsBuilder, Log, "Package %ls needs to be resaved.", *Package->GetName()); } if (!bReportOnly) { PackagesToSave.Add(Package); } } return true; }, ForEachActorWithLoadingParams)
511 Если (bDiffDirtyActorDescs && DirtyActorDescsOld.Num())
513   Объявляет — auto WriteTempFile = [](const TArray<FString>& Lines, FString& TempFileName) { TempFileName = FPaths::CreateTempFilename(*FPaths::DiffDir(), TEXT("ActorsDescsDiff")); return FFileHelper::SaveStringArrayToFile(Lines, *TempFileName); };
519   Объявляет — FString TempFileOld;
520   Объявляет — FString TempFileNew;
521   Объявляет — bool OldResult = WriteTempFile(DirtyActorDescsOld, TempFileOld);
522   Объявляет — bool NewResult = WriteTempFile(DirtyActorDescsNew, TempFileNew);
524   Если (OldResult && NewResult)
526     Объявляет — FString DiffCommand = GetDefault<UEditorLoadingSavingSettings>()->TextDiffToolPath.FilePath;
528     Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
529     Вызывает AssetToolsModule.Get().CreateDiffProcess(DiffCommand, TempFileOld, TempFileNew)
531   Иначе
533     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to write actors desc diff files.")
537 Если (!bReportOnly)
539   Если (!UWorldPartitionBuilder::DeletePackages(PackagesToDelete, PackageHelper, !bSwitchActorPackagingSchemeToReduced) && bSwitchActorPackagingSchemeToReduced)
541     Возвращает false
544   Если (bEnableActorFolders)
546     Объявляет — TArray<UPackage*> FolderPackages;
547     Вызывает World->PersistentLevel->ForEachActorFolder([&FolderPackages](UActorFolder* ActorFolder) { UPackage* NewActorFolderPackage = ActorFolder->GetExternalPackage(); check(NewActorFolderPackage); FolderPackages.Add(NewActorFolderPackage); return true; })
555     Если (!UWorldPartitionBuilder::SavePackages(FolderPackages, PackageHelper))
557       Возвращает false
561   Объявляет — const bool bNeedWorldResave = bSwitchActorPackagingSchemeToReduced || bEnableActorFolders;
562   Если (bNeedWorldResave)
564     Возвращает UWorldPartitionBuilder::SavePackages({ WorldPackage }, PackageHelper)
568 Возвращает true
```

<a id="sym-1136275"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 320 · function

```
UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010202(UObject* Object)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — [&DependantObjects]
321 Вызывает DependantObjects.Add(Object)
322 Возвращает true
```

<a id="sym-1136276"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 429 · function

```
bool UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010302(const FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 429–451

```
428 Захват лямбды — [this]
430 Перебор — for (const FName& ActorTag : ActorDesc->GetTags())
432   Если (ActorTags.Contains(ActorTag))
434     Возвращает true
438 Перебор — for (auto [PropertyName, PropertyValue] : ActorProperties)
440   Объявляет — FName Value;
441   Если (ActorDesc->GetProperty(PropertyName, &Value))
443     Если (Value == PropertyValue)
445       Возвращает true
450 Возвращает ActorTags.IsEmpty() && ActorProperties.IsEmpty()
```

<a id="sym-1136277"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 454 · function

```
UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010402()
```

Лямбда AST · строки 454–457

```
453 Захват лямбды — [&PackagesToSave, &PackageHelper]
455 Вызывает UWorldPartitionBuilder::SavePackages(PackagesToSave, PackageHelper, true)
456 Вызывает PackagesToSave.Empty()
```

<a id="sym-1136278"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 460 · function

```
UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010502(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 460–507

```
459 Захват лямбды — [this, &PackagesToDelete, &PackagesToSave, &DirtyActorDescsOld, &DirtyActorDescsNew]
461 Объявляет — AActor* Actor = ActorDescInstance->GetActor();
463 Если (!Actor)
465   Вызывает PackagesToDelete.Add(ActorDescInstance->GetActorPackage().ToString())
467 Иначе
469   Если (bEnableActorFolders)
471     Если (!Actor->CreateOrUpdateActorFolder())
473       Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Error, "Failed to create actor folder for actor %ls.", *Actor->GetName())
474       Возвращает true
478   Объявляет — UPackage* Package = Actor->GetExternalPackage();
479   Вызывает check(Package)
481   Если (bResaveDirtyActorDescsOnly)
483     Объявляет — const FWorldPartitionActorDesc* ActorDesc = ActorDescInstance->GetActorDesc();
484     Объявляет — TUniquePtr<FWorldPartitionActorDesc> NewActorDesc = Actor->CreateActorDesc();
486     Если (!ActorDesc->IsResaveNeeded() && !ActorDesc->ShouldResave(NewActorDesc.Get()))
488       Возвращает true
491     Если (bDiffDirtyActorDescs)
493       Вызывает DirtyActorDescsOld.Add(ActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff))
494       Вызывает DirtyActorDescsNew.Add(NewActorDesc->ToString(FWorldPartitionActorDesc::EToStringMode::ForDiff))
497     Вызывает UE_LOGF(LogWorldPartitionResaveActorsBuilder, Log, "Package %ls needs to be resaved.", *Package->GetName())
500   Если (!bReportOnly)
502     Вызывает PackagesToSave.Add(Package)
506 Возвращает true
```

<a id="sym-1136279"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010602

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 514 · function

```
UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010602(const TArray<FString>& Lines, FString& TempFileName)
```

Лямбда AST · строки 514–517

```
513 Захват лямбды — []
515 Записывает в TempFileName значение FPaths::CreateTempFilename(*FPaths::DiffDir(), TEXT("ActorsDescsDiff"))
516 Возвращает FFileHelper::SaveStringArrayToFile(Lines, *TempFileName)
```

<a id="sym-1136280"></a>

## UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010702

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionResaveActorsBuilder.cpp, строка 548 · function

```
UWorldPartitionResaveActorsBuilder::RunInternal::__anonf9645e010702(UActorFolder* ActorFolder)
```

Лямбда AST · строки 548–553

```
547 Захват лямбды — [&FolderPackages]
549 Объявляет — UPackage* NewActorFolderPackage = ActorFolder->GetExternalPackage();
550 Вызывает check(NewActorFolderPackage)
551 Вызывает FolderPackages.Add(NewActorFolderPackage)
552 Возвращает true
```

<a id="sym-1136281"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionRuntimeVirtualTextureBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136282"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::UWorldPartitionRuntimeVirtualTextureBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 25 · function

```
UWorldPartitionRuntimeVirtualTextureBuilder::UWorldPartitionRuntimeVirtualTextureBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–28

```
26 Инициализирует — : Super(ObjectInitializer)
27 Пустое тело функции.
```

<a id="sym-1136283"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 30 · function

```
void UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors(UWorldPartition * WorldPartition,FWorldPartitionHelpers::FForEachActorWithLoadingResult & Result)
```

AST · строки 30–43

```
32 Вызывает check(WorldPartition)
34 Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingParams ForEachActorWithLoadingParams;
35 Записывает в ForEachActorWithLoadingParams.bKeepReferences значение true
36 Записывает в ForEachActorWithLoadingParams.FilterActorDesc значение [](const FWorldPartitionActorDesc* ActorDesc) -> bool { return ActorDesc->HasProperty(UPrimitiveComponent::RVTActorDescProperty); }
39 Вызывает FWorldPartitionHelpers::ForEachActorWithLoading(WorldPartition, [](const FWorldPartitionActorDescInstance*) { return true; }, ForEachActorWithLoadingParams, Result)
42 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
```

<a id="sym-1136284"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors::__anon728cc4cb0102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 36 · function

```
bool UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors::__anon728cc4cb0102(const FWorldPartitionActorDesc* ActorDesc)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает ActorDesc->HasProperty(UPrimitiveComponent::RVTActorDescProperty)
```

<a id="sym-1136285"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors::__anon728cc4cb0202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 39 · function

```
UWorldPartitionRuntimeVirtualTextureBuilder::LoadRuntimeVirtualTextureActors::__anon728cc4cb0202(const FWorldPartitionActorDescInstance*)
```

Лямбда AST · строки 39–39

```
39 Захват лямбды — []
39 Возвращает true
```

<a id="sym-1136286"></a>

## UWorldPartitionRuntimeVirtualTextureBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionRuntimeVirtualTextureBuilder.cpp, строка 45 · function

```
bool UWorldPartitionRuntimeVirtualTextureBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 45–76

```
47 Объявляет — IVirtualTexturingEditorModule& VTModule = FModuleManager::Get().LoadModuleChecked<IVirtualTexturingEditorModule>("VirtualTexturingEditor");
49 Объявляет — FWorldPartitionHelpers::FForEachActorWithLoadingResult ForEachActorWithLoadingResult;
50 Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
52   Вызывает LoadRuntimeVirtualTextureActors(WorldPartition, ForEachActorWithLoadingResult)
55 Объявляет — TArray<URuntimeVirtualTextureComponent*> Components = VTModule.GatherRuntimeVirtualTextureComponents(World);
56 Объявляет — FBuildAllStreamedMipsResult Result = VTModule.BuildAllStreamedMips({ .World = World, .Components = Components, .bRestoreFeatureLevelAfterBuilding = false });
59 Вызывает FAssetCompilingManager::Get().FinishAllCompilation()
61 Если (!Result.bSuccess)
63   Возвращает false
66 Если (!SavePackages(Result.ModifiedPackages.Array(), PackageHelper, false))
68   Возвращает false
71 Объявляет — TArray<FString> FilesToSubmit;
72 Вызывает FilesToSubmit.Append(SourceControlHelpers::PackageFilenames(Result.ModifiedPackages.Array()))
74 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Built RVT for world '%s'"), *World->GetName());
75 Возвращает OnFilesModified(FilesToSubmit, ChangeDescription)
```

<a id="sym-1136287"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogWorldPartitionStaticLightingBuilder,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1136288"></a>

## UWorldPartitionStaticLightingBuilder::UWorldPartitionStaticLightingBuilder

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 52 · function

```
UWorldPartitionStaticLightingBuilder::UWorldPartitionStaticLightingBuilder(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–90

```
53 Инициализирует — : Super(ObjectInitializer)
55 Если (HasAnyFlags(RF_ClassDefaultObject))
57   Завершает вызов без значения
60 Вызывает FStaticLightingDescriptors::Set(&Descriptors)
62 Записывает в SourceControlHelper значение nullptr
64 Записывает в bBuildVLMOnly значение FParse::Param(FCommandLine::Get(), TEXT("BuildVLMOnly"))
66 Записывает в QualityLevel значение ELightingBuildQuality::Quality_Preview
68 Обновляет BuildOptions операцией |= с FParse::Param(FCommandLine::Get(), TEXT("Delete")) ? EWPStaticLightingBuildStep::WPSL_Delete : EWPStaticLightingBuildStep::None
69 Обновляет BuildOptions операцией |= с FParse::Param(FCommandLine::Get(), TEXT("Submit")) ? EWPStaticLightingBuildStep::WPSL_Submit : EWPStaticLightingBuildStep::None
70 Обновляет BuildOptions операцией |= с FParse::Param(FCommandLine::Get(), TEXT("Build")) ? EWPStaticLightingBuildStep::WPSL_Build|EWPStaticLightingBuildStep::WPSL_Finalize: EWPStaticLightingBuildStep::None
71 Обновляет BuildOptions операцией |= с FParse::Param(FCommandLine::Get(), TEXT("Finalize")) ? EWPStaticLightingBuildStep::WPSL_Finalize: EWPStaticLightingBuildStep::None
73 Записывает в bForceSinglePass значение FParse::Param(FCommandLine::Get(), TEXT("SinglePass"))
74 Записывает в bSaveDirtyPackages значение FParse::Param(FCommandLine::Get(), TEXT("SaveAllDirtyPackages"))
77 Если (BuildOptions == EWPStaticLightingBuildStep::None)
79   Записывает в BuildOptions значение EWPStaticLightingBuildStep::WPSL_Build | EWPStaticLightingBuildStep::WPSL_Finalize
83 Объявляет — int32 QualityLevelVal;
84 Вызывает FParse::Value(FCommandLine::Get(), TEXT("QualityLevel="), QualityLevelVal)
85 Записывает в QualityLevelVal значение FMath::Clamp<int32>(QualityLevelVal, Quality_Preview, Quality_Production)
86 Записывает в QualityLevel значение (ELightingBuildQuality)QualityLevelVal
89 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MappingDirectory"), MappingsDirectory)
```

<a id="sym-1136289"></a>

## UWorldPartitionStaticLightingBuilder::RequiresCommandletRendering

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 92 · function

```
bool UWorldPartitionStaticLightingBuilder::RequiresCommandletRendering() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–96

```
95 Возвращает true
```

<a id="sym-1136290"></a>

## UWorldPartitionStaticLightingBuilder::ShouldRunStep

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 98 · function

```
bool UWorldPartitionStaticLightingBuilder::ShouldRunStep(const EWPStaticLightingBuildStep BuildStep) const
```

AST · строки 98–101

```
100 Возвращает (BuildOptions & BuildStep) == BuildStep
```

<a id="sym-1136291"></a>

## UWorldPartitionStaticLightingBuilder::GetLoadingMode

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 103 · function

```
UWorldPartitionBuilder::ELoadingMode UWorldPartitionStaticLightingBuilder::GetLoadingMode() const
```

AST · строки 103–112

```
105 Если (bForceSinglePass)
107   Возвращает ELoadingMode::EntireWorld
111 Возвращает ELoadingMode::EntireWorld
```

<a id="sym-1136292"></a>

## UWorldPartitionStaticLightingBuilder::ValidateParams

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 114 · function

```
bool UWorldPartitionStaticLightingBuilder::ValidateParams() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 114–117

```
116 Возвращает true
```

<a id="sym-1136293"></a>

## UWorldPartitionStaticLightingBuilder::PreWorldInitialization

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 119 · function

```
bool UWorldPartitionStaticLightingBuilder::PreWorldInitialization(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 119–142

```
121 Объявляет — bool bResult = true;
123 Записывает в WorldPartition значение World->GetWorldPartition()
124 Вызывает check(WorldPartition)
126 Если (MappingsDirectory.IsEmpty())
128   Объявляет — uint32 WorldPackageHash = GetTypeHash(World->GetPackage()->GetFullName());
129   Записывает в MappingsDirectory значение FString::Printf(TEXT("%s/%s/%08x"), *FPaths::RootDir(), *StaticLightingMappingsWorkingDirName, WorldPackageHash)
132 Обновляет bResult операцией &= с ValidateParams()
135 Если (ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Build) || ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Delete))
138   Обновляет bResult операцией &= с DeleteIntermediates()
141 Возвращает bResult
```

<a id="sym-1136294"></a>

## UWorldPartitionStaticLightingBuilder::DeleteIntermediates

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 144 · function

```
bool UWorldPartitionStaticLightingBuilder::DeleteIntermediates()
```

AST · строки 144–166

```
146 Объявляет — bool bResult = true;
148 Объявляет — TArray<FString> Files;
150 Вызывает IFileManager::Get().FindFiles(Files, *MappingsDirectory, TEXT(".lm"))
152 Перебор — for (const FString& File : Files)
154   Объявляет — FString FileName = FString::Printf(TEXT("%s\\%s"), *MappingsDirectory, *File);
156   Объявляет — bool bDeleteResult = IFileManager::Get().Delete(*FileName);
157   Если (!bDeleteResult)
159     Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Warning, "Could not delete intermediate file %ls", *FileName)
162   Обновляет bResult операцией &= с bDeleteResult
165 Возвращает bResult
```

<a id="sym-1136295"></a>

## UWorldPartitionStaticLightingBuilder::PreRun

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 168 · function

```
bool UWorldPartitionStaticLightingBuilder::PreRun(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 168–187

```
170 Вызывает Descriptors.InitializeFromWorld(World)
172 Если (ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Finalize))
175   Вызывает DeleteStalePackages(PackageHelper)
178 Объявляет — bool bResult = true;
181 Если (ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Delete))
183   Обновляет bResult операцией &= с DeleteStaticLightingData(World, PackageHelper)
186 Возвращает bResult
```

<a id="sym-1136296"></a>

## UWorldPartitionStaticLightingBuilder::RunInternal

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 189 · function

```
bool UWorldPartitionStaticLightingBuilder::RunInternal(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 189–249

```
192 Вызывает World->BlockTillLevelStreamingCompleted()
194 Объявляет — TArray<FWorldPartitionReference> HLODRefs;
196 Цикл — for (FActorDescContainerInstanceCollection::TIterator<AWorldPartitionHLOD> HLODIterator(WorldPartition); HLODIterator; ++HLODIterator)
198   Объявляет — FWorldPartitionReference HLODActorReference(WorldPartition, HLODIterator->GetGuid());
199   Вызывает HLODRefs.Add(HLODActorReference)
202   Если (AActor* HLODActor = HLODActorReference.GetActor())
205     Если (FLightingActorDesc* HLODActorDesc = Descriptors.ActorGuidsToDesc.Find(HLODActor->GetActorInstanceGuid()))
207       Если (FLightingCellDesc* CellDesc = Descriptors.LightingCellsDescs.Find(HLODActorDesc->CellLevelPackage))
209         Записывает в CellDesc->RuntimeGrid значение HLODActor->GetRuntimeGrid()
211       Иначе
213         Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Warning, "Could not locate owning cell descriptors (CellPackage %ls) for HLOD actor %ls", *HLODActorDesc->CellLevelPackage.ToString(), *HLODIterator->GetActorLabelOrName().ToString())
219 Объявляет — bool bRet = true;
221 Записывает в SourceControlHelper значение MakeUnique<FSourceControlHelper>(PackageHelper, ModifiedFiles)
223 Если (ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Build))
225   Если (bBuildVLMOnly)
227     Записывает в bRet значение RunForVLM(World, InCellInfo, PackageHelper)
229   Иначе
231     Записывает в bRet значение Run(World, InCellInfo, PackageHelper)
236 Если (bRet && ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Finalize))
238   Вызывает Finalize(World, PackageHelper)
241 Если (bRet && ShouldRunStep(EWPStaticLightingBuildStep::WPSL_Submit))
243   Записывает в bRet значение Submit(World, PackageHelper)
246 Вызывает SourceControlHelper.Reset()
248 Возвращает bRet
```

<a id="sym-1136297"></a>

## UWorldPartitionStaticLightingBuilder::Submit

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 251 · function

```
bool UWorldPartitionStaticLightingBuilder::Submit(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 251–258

```
254 Вызывает UPackage::WaitForAsyncFileWrites()
256 Объявляет — const FString ChangeDescription = FString::Printf(TEXT("Rebuilt static lighting for %s"), *World->GetPackage()->GetName());
257 Возвращает OnFilesModified(ModifiedFiles.GetAllFiles(), ChangeDescription)
```

<a id="sym-1136298"></a>

## UWorldPartitionStaticLightingBuilder::DeletePackage

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 260 · function

```
bool UWorldPartitionStaticLightingBuilder::DeletePackage(FStaticLightingDescriptors::FActorPackage & Package,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 260–277

```
262 Объявляет — bool bResult = true;
264 Если (Package.Guid.IsValid())
266   Вызывает WorldPartition->RemoveActor(Package.Guid)
269 Если (UPackage* PackagePtr = FindObject<UPackage>(nullptr, *Package.PackageName.ToString()))
271   Вызывает ResetLoaders(PackagePtr)
274 Обновляет bResult операцией &= с PackageHelper.Delete(Package.PackageName.ToString())
276 Возвращает bResult
```

<a id="sym-1136299"></a>

## UWorldPartitionStaticLightingBuilder::DeleteStaticLightingData

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 279 · function

```
bool UWorldPartitionStaticLightingBuilder::DeleteStaticLightingData(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 279–339

```
281 Объявляет — TArray<FStaticLightingDescriptors::FActorPackage> PackagesToDelete;
282 Объявляет — TArray<UPackage*> PackagesToSave;
284 Объявляет — bool bResult = true;
286 Вызывает PackagesToDelete.Append(Descriptors.MapDataActorsPackage)
287 Вызывает PackagesToDelete.Append(Descriptors.StaleMapDataActorsPackage)
289 Объявляет — bool bSaveWorld = false;
290 Если (UMapBuildDataRegistry* WorldRegistry = World->PersistentLevel->MapBuildData)
292   Объявляет — TWeakObjectPtr<UMapBuildDataRegistry> WeakRegistryPtr(WorldRegistry);
293   Вызывает PackagesToDelete.Add({WorldRegistry->GetPackage()->GetFName(), FGuid() })
294   Вызывает WorldRegistry->InvalidateStaticLighting(World, false)
295   Вызывает WorldRegistry->ClearFlags(RF_Standalone)
296   Вызывает ResetLoaders(WorldRegistry->GetPackage())
298   Вызывает World->MarkPackageDirty()
299   Записывает в World->PersistentLevel->MapBuildData значение nullptr
301   Вызывает FWorldPartitionHelpers::DoCollectGarbage()
302   Записывает в bSaveWorld значение true
305 Если (UActorFolder* Folder = World->PersistentLevel->GetActorFolder("MapBuildData"))
307   Если (!Folder->IsMarkedAsDeleted())
309     Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Deleting and saving ActorFolder %ls", *Folder->GetFullName())
310     Вызывает Folder->MarkAsDeleted()
311     Вызывает PackagesToSave.Add(Folder->GetPackage())
315 Если (bSaveWorld)
317   Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Saving World %ls to unreference MapBuildData", *World->GetFullName())
318   Объявляет — TArray<UPackage*> Packages;
319   Вызывает PackagesToSave.Add(World->GetPackage())
322 Обновляет bResult операцией &= с SavePackages(PackagesToSave, PackageHelper, true)
324 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Deleting AMapBuildData Actors")
325 Перебор — for (FStaticLightingDescriptors::FActorPackage& PackageToDelete : PackagesToDelete)
327   Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "   => Deleting %ls", *PackageToDelete.PackageName.ToString())
328   Обновляет bResult операцией &= с DeletePackage(PackageToDelete, PackageHelper)
332 Перебор — for (TPair<FName, FLightingCellDesc> Cell : Descriptors.LightingCellsDescs)
334   Вызывает Cell.Value.DataActor.Reset()
335   Вызывает Cell.Value.MapBuildData.Reset()
338 Возвращает bResult
```

<a id="sym-1136300"></a>

## UWorldPartitionStaticLightingBuilder::Run

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 341 · function

```
bool UWorldPartitionStaticLightingBuilder::Run(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 341–456

```
343 Объявляет — bool bRet = true;
345 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "Building Volumetric Lightmaps for %ls", *World->GetName())
348 Объявляет — FLightingBuildOptions LightingOptions;
349 Записывает в LightingOptions.QualityLevel значение QualityLevel
350 Записывает в LightingOptions.MappingsDirectory значение MappingsDirectory
352 Объявляет — bool bLightingBuildFailed = false;
354 Объявляет — ULevelInstanceSubsystem* LevelInstanceSystem = World->GetSubsystem<ULevelInstanceSubsystem>();
356 Объявляет — auto BuildFailedDelegate = [&bLightingBuildFailed, &World]() { UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName()); bLightingBuildFailed = true; };
361 Объявляет — auto GatherPrecomputedLightingGuids = [] (AActor* InActor) -> TArray<FGuid> { TSet<FGuid> Guids; // Check ULightComponents & UPrimitiveComponents InActor->ForEachComponent<UPrimitiveComponent>(false, [&Guids](UPrimitiveComponent* Primitive) { Primitive->AddMapBuildDataGUIDs(Guids); }); InActor->ForEachComponent<ULightComponentBase>(false, [&Guids](ULightComponentBase* Light) { Guids.Add(Light->LightGuid); }); return Guids.Array(); };
380 Цикл — for (TActorIterator<AActor> It(World); It; ++It)
382   Объявляет — AActor* Actor = *It;
384   Объявляет — FGuid ActorGuid= Actor->GetActorInstanceGuid();
385   Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "Iterating Actor %ls, ActorInstance Guid %ls", *Actor->GetActorNameOrLabel() , *ActorGuid.ToString())
387   Если (!Actor->GetIsSpatiallyLoaded())
390     Объявляет — FLightingActorDesc& LightingActorDesc = Descriptors.ActorGuidsToDesc.Add(ActorGuid);
391     Записывает в LightingActorDesc.ActorGuid значение ActorGuid
394   Если (AActor* LevelInstanceActor = Cast<AActor>(LevelInstanceSystem->GetOwningLevelInstance(Actor->GetLevel())))
396     Если (FLightingActorDesc* LevelInstanceActorDesc = Descriptors.ActorGuidsToDesc.Find(LevelInstanceActor->GetActorInstanceGuid()))
398       Объявляет — FLightingActorDesc& ActorDesc = Descriptors.ActorGuidsToDesc.Add(ActorGuid);
399       Записывает в ActorDesc.ActorGuid значение ActorGuid
400       Записывает в ActorDesc.CellLevelPackage значение LevelInstanceActorDesc->CellLevelPackage
401       Объявляет — FLightingCellDesc& CellDesc = Descriptors.LightingCellsDescs.FindChecked(ActorDesc.CellLevelPackage);
402       Вызывает CellDesc.ActorInstanceGuids.Add(ActorGuid)
406   Если (FLightingActorDesc* LightingActorDesc = Descriptors.ActorGuidsToDesc.Find(ActorGuid))
408     Записывает в LightingActorDesc->Actor значение Actor
409     Записывает в LightingActorDesc->PrecomputedLightingGuids значение GatherPrecomputedLightingGuids(Actor)
414 Записывает в LightingOptions.ShouldBuildLighting значение [&](const AActor* InActor, bool& bBuildLightingForActor, bool& bIncludeActorInLightingScene, bool& bDeferActorMapping) { // always defer actor mappings bDeferActorMapping = !bForceSinglePass; bBuildLightingForActor = false; bIncludeActorInLightingScene = false; FBox ActorBounds; InActor->GetStreamingBounds(ActorBounds, ActorBounds); // include loaded actors in scene lighting computations if (ActorBounds.Intersect(InCellInfo.EditorBounds)) { bIncludeActorInLightingScene = true; } // test center instead of bounds to be in only one cell if (InCellInfo.Bounds.IsInside(ActorBounds.GetCenter())) { bBuildLightingForActor = true; } }
437 Объявляет — FDelegateHandle BuildFailedDelegateHandle = FEditorDelegates::OnLightingBuildFailed.AddLambda(BuildFailedDelegate);
438 Вызывает GEditor->BuildLighting(LightingOptions)
440 Цикл с условием — while (GEditor->IsLightingBuildCurrentlyRunning())
442   Вызывает GEditor->UpdateBuildLighting()
445 Если (!bLightingBuildFailed)
448 Иначе
450   Записывает в bRet значение false
453 Вызывает FEditorDelegates::OnLightingBuildFailed.Remove(BuildFailedDelegateHandle)
455 Возвращает bRet
```

<a id="sym-1136301"></a>

## UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0102

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 356 · function

```
UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0102()
```

Лямбда AST · строки 356–359

```
356 Захват лямбды — [&bLightingBuildFailed, &World]
357 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName())
358 Записывает в bLightingBuildFailed значение true
```

<a id="sym-1136302"></a>

## UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 362 · function

```
TArray<FGuid> UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202(AActor* InActor)
```

Лямбда AST · строки 362–377

```
361 Захват лямбды — []
363 Объявляет — TSet<FGuid> Guids;
366 Вызывает InActor->ForEachComponent<UPrimitiveComponent>(false, [&Guids](UPrimitiveComponent* Primitive) { Primitive->AddMapBuildDataGUIDs(Guids); })
371 Вызывает InActor->ForEachComponent<ULightComponentBase>(false, [&Guids](ULightComponentBase* Light) { Guids.Add(Light->LightGuid); })
376 Возвращает Guids.Array()
```

<a id="sym-1136303"></a>

## UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202::__anon943f4a8d0302

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 367 · function

```
UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202::__anon943f4a8d0302(UPrimitiveComponent* Primitive)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&Guids]
368 Вызывает Primitive->AddMapBuildDataGUIDs(Guids)
```

<a id="sym-1136304"></a>

## UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202::__anon943f4a8d0402

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 372 · function

```
UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0202::__anon943f4a8d0402(ULightComponentBase* Light)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [&Guids]
373 Вызывает Guids.Add(Light->LightGuid)
```

<a id="sym-1136305"></a>

## UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0502

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 415 · function

```
UWorldPartitionStaticLightingBuilder::Run::__anon943f4a8d0502(const AActor* InActor, bool& bBuildLightingForActor, bool& bIncludeActorInLightingScene, bool& bDeferActorMapping)
```

Лямбда AST · строки 415–435

```
414 Захват лямбды — [&]
417 Записывает в bDeferActorMapping значение !bForceSinglePass
418 Записывает в bBuildLightingForActor значение false
419 Записывает в bIncludeActorInLightingScene значение false
421 Объявляет — FBox ActorBounds;
422 Вызывает InActor->GetStreamingBounds(ActorBounds, ActorBounds)
425 Если (ActorBounds.Intersect(InCellInfo.EditorBounds))
427   Записывает в bIncludeActorInLightingScene значение true
431 Если (InCellInfo.Bounds.IsInside(ActorBounds.GetCenter()))
433   Записывает в bBuildLightingForActor значение true
```

<a id="sym-1136306"></a>

## UWorldPartitionStaticLightingBuilder::Finalize

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 458 · function

```
bool UWorldPartitionStaticLightingBuilder::Finalize(UWorld * World,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 458–552

```
460 Объявляет — bool bRet = true;
462 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "Building Volumetric Lightmaps for %ls", *World->GetName())
467 Если (World->PersistentLevel->MapBuildData && !World->PersistentLevel->MapBuildData->GetPackage()->IsFullyLoaded())
469   Вызывает World->PersistentLevel->MapBuildData->GetPackage()->FullyLoad()
472 Объявляет — bool bLightingBuildFailed = false;
474 Если (!bForceSinglePass)
477   Объявляет — FLightingBuildOptions LightingOptions;
478   Записывает в LightingOptions.QualityLevel значение QualityLevel
479   Записывает в LightingOptions.bApplyDeferedActorMappingPass значение true
480   Записывает в LightingOptions.bVolumetricLightmapFinalizerPass значение false
481   Записывает в LightingOptions.MappingsDirectory значение MappingsDirectory
483   Объявляет — auto BuildFailedDelegate = [&bLightingBuildFailed, &World]() { UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName()); bLightingBuildFailed = true; };
489   Записывает в LightingOptions.ShouldBuildLighting значение [&](const AActor* InActor, bool& bBuildLightingForActor, bool& bIncludeActorInLightingScene, bool& bDeferActorMapping) { // always defer actor mappings bDeferActorMapping = false; bBuildLightingForActor = false; bIncludeActorInLightingScene = false; }
497   Объявляет — FDelegateHandle BuildFailedDelegateHandle = FEditorDelegates::OnLightingBuildFailed.AddLambda(BuildFailedDelegate);
499   Вызывает GEditor->BuildLighting(LightingOptions)
500   Цикл с условием — while (GEditor->IsLightingBuildCurrentlyRunning())
502     Вызывает GEditor->UpdateBuildLighting()
505   Вызывает FEditorDelegates::OnLightingBuildFailed.Remove(BuildFailedDelegateHandle)
508 Если (!bLightingBuildFailed)
511   Обновляет bRet операцией &= с Descriptors.CreateAndUpdateActors()
513   Объявляет — TArray<UPackage*> PackagesToSave;
514   Если (World->PersistentLevel->MapBuildData)
516     Вызывает PackagesToSave.Add(World->PersistentLevel->MapBuildData->GetPackage())
520   Вызывает PackagesToSave.Add(World->PersistentLevel->GetPackage())
522   Цикл — for (TMap<FName, FLightingCellDesc>::TIterator It(Descriptors.LightingCellsDescs); It ; ++It)
524     Если (It.Value().DataActor)
526       Вызывает PackagesToSave.Add(It.Value().DataActor->GetPackage())
530   Если (bSaveDirtyPackages)
533     Объявляет — TArray<UPackage*> DirtyPackages;
534     Вызывает FEditorFileUtils::GetDirtyWorldPackages(DirtyPackages)
535     Вызывает DirtyPackages.Remove(nullptr)
537     Вызывает PackagesToSave.Append(DirtyPackages)
540   Обновляет bRet операцией &= с SavePackages(PackagesToSave, PackageHelper, true)
542   Обновляет bRet операцией &= с DeleteStalePackages(PackageHelper)
546 Иначе
548   Записывает в bRet значение false
551 Возвращает bRet
```

<a id="sym-1136307"></a>

## UWorldPartitionStaticLightingBuilder::Finalize::__anon943f4a8d0602

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 483 · function

```
UWorldPartitionStaticLightingBuilder::Finalize::__anon943f4a8d0602()
```

Лямбда AST · строки 483–486

```
483 Захват лямбды — [&bLightingBuildFailed, &World]
484 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName())
485 Записывает в bLightingBuildFailed значение true
```

<a id="sym-1136308"></a>

## UWorldPartitionStaticLightingBuilder::Finalize::__anon943f4a8d0702

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 490 · function

```
UWorldPartitionStaticLightingBuilder::Finalize::__anon943f4a8d0702(const AActor* InActor, bool& bBuildLightingForActor, bool& bIncludeActorInLightingScene, bool& bDeferActorMapping)
```

Лямбда AST · строки 490–495

```
489 Захват лямбды — [&]
492 Записывает в bDeferActorMapping значение false
493 Записывает в bBuildLightingForActor значение false
494 Записывает в bIncludeActorInLightingScene значение false
```

<a id="sym-1136309"></a>

## UWorldPartitionStaticLightingBuilder::DeleteStalePackages

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 554 · function

```
bool UWorldPartitionStaticLightingBuilder::DeleteStalePackages(FPackageSourceControlHelper & PackageHelper)
```

AST · строки 554–570

```
556 Объявляет — bool bRet = true;
558 Перебор — for (FStaticLightingDescriptors::FActorPackage& ActorPackage : Descriptors.StaleMapDataActorsPackage)
560   Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Deleting AMapBuildData Actor %ls, Associated CellPackage: %ls", *ActorPackage.PackageName.ToString(), *ActorPackage.AssociatedLevelPackage.ToString())
561   Объявляет — bool bDeleted = DeletePackage(ActorPackage, PackageHelper);
562   Если (!bDeleted)
564     Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Failed to delete AMapBuildData Actor %ls", *ActorPackage.PackageName.ToString())
565     Записывает в bRet значение false
569 Возвращает bRet
```

<a id="sym-1136310"></a>

## UWorldPartitionStaticLightingBuilder::RunForVLM

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 572 · function

```
bool UWorldPartitionStaticLightingBuilder::RunForVLM(UWorld * World,const FCellInfo & InCellInfo,FPackageSourceControlHelper & PackageHelper)
```

AST · строки 572–615

```
574 Объявляет — bool bRet = true;
575 Вызывает check (bBuildVLMOnly)
577 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "Building Volumetric Lightmaps for %ls", *World->GetName())
580 Объявляет — FLightingBuildOptions LightingOptions;
581 Записывает в LightingOptions.QualityLevel значение QualityLevel
583 Объявляет — bool bLightingBuildFailed = false;
585 Объявляет — auto BuildFailedDelegate = [&bLightingBuildFailed, &World]() { UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName()); bLightingBuildFailed = true; };
590 Объявляет — FDelegateHandle BuildFailedDelegateHandle = FEditorDelegates::OnLightingBuildFailed.AddLambda(BuildFailedDelegate);
592 Вызывает GEditor->BuildLighting(LightingOptions)
593 Цикл с условием — while (GEditor->IsLightingBuildCurrentlyRunning())
595   Вызывает GEditor->UpdateBuildLighting()
598 Если (!bLightingBuildFailed)
601   Объявляет — TArray<UPackage*> PackagesToSave;
603   Вызывает PackagesToSave.Add(World->PersistentLevel->MapBuildData->GetPackage())
605   Вызывает UEditorLoadingAndSavingUtils::SavePackages(PackagesToSave, false)
607 Иначе
609   Записывает в bRet значение false
612 Вызывает FEditorDelegates::OnLightingBuildFailed.Remove(BuildFailedDelegateHandle)
614 Возвращает bRet
```

<a id="sym-1136311"></a>

## UWorldPartitionStaticLightingBuilder::RunForVLM::__anon943f4a8d0802

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 585 · function

```
UWorldPartitionStaticLightingBuilder::RunForVLM::__anon943f4a8d0802()
```

Лямбда AST · строки 585–588

```
585 Захват лямбды — [&bLightingBuildFailed, &World]
586 Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Error, "[REPORT] Failed building lighting for %ls", *World->GetName())
587 Записывает в bLightingBuildFailed значение true
```

<a id="sym-1136312"></a>

## FStaticLightingDescriptors::InitializeFromWorld

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 617 · function

```
void FStaticLightingDescriptors::InitializeFromWorld(UWorld * InWorld)
```

AST · строки 617–696

```
619 Записывает в World значение InWorld
620 Объявляет — UE::Private::WorldPartition::FStreamingDescriptor StreamingDesc;
622 Объявляет — FStreamingDescriptor::FStreamingDescriptorParams Params;
623 Вызывает Params.FilteredClasses.Add(AMapBuildDataActor::StaticClass())
624 Вызывает UE::Private::WorldPartition::FStreamingDescriptor::GenerateStreamingDescriptor(World, StreamingDesc, Params)
626 Объявляет — const FName MapBuildDataActorClass = FName(AMapBuildDataActor::StaticClass()->GetName());
629 Перебор — for (FStreamingDescriptor::FStreamingGrid& Grid : StreamingDesc.StreamingGrids)
631   Перебор — for (FStreamingDescriptor::FStreamingCell& Cell : Grid.StreamingCells)
633     Объявляет — FString CellPackageNameStr = Cell.CellPackage.ToString();
636     Объявляет — int32 LastSlash = 0;
637     Если (CellPackageNameStr.FindLastChar('/', LastSlash))
639       Вызывает CellPackageNameStr.RightChopInline(LastSlash + 1)
642     Объявляет — FName CellPackageName(CellPackageNameStr);
644     Объявляет — FLightingCellDesc& CellDesc = LightingCellsDescs.Add(CellPackageName);
645     Записывает в CellDesc.CellLevelPackage значение CellPackageName
646     Записывает в CellDesc.Bounds значение Cell.Bounds
647     Записывает в CellDesc.DataLayers значение Cell.DataLayers
648     Записывает в CellDesc.RuntimeGrid значение Grid.Name
650     Перебор — for (FStreamingDescriptor::FStreamingActor& Actor : Cell.Actors)
652       Вызывает check(!ActorGuidsToDesc.Find(Actor.ActorGuid))
654       Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "Discovered ActorInstance Guid %ls, Cell %ls / Grid %ls", *Actor.ActorGuid.ToString(), *CellPackageNameStr, *Grid.Name.ToString())
656       Объявляет — FLightingActorDesc& LightingActorDesc = ActorGuidsToDesc.Add(Actor.ActorGuid);
657       Записывает в LightingActorDesc.ActorGuid значение Actor.ActorGuid
658       Записывает в LightingActorDesc.ActorPackage значение Actor.Package
659       Записывает в LightingActorDesc.CellLevelPackage значение CellPackageName
661       Вызывает CellDesc.ActorInstanceGuids.Add(Actor.ActorGuid)
667 Вызывает InWorld->GetWorldPartition()->ForEachActorDescContainerInstance([this](UActorDescContainerInstance* InContainerInstance) { for (UActorDescContainerInstance::TConstIterator<AMapBuildDataActor> MapBuildDataIterator(InContainerInstance); MapBuildDataIterator; ++MapBuildDataIterator) { FMapBuildDataActorDesc* Desc = (FMapBuildDataActorDesc*)MapBuildDataIterator->GetActorDesc(); MapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid()}); if (FLightingCellDesc* CellDesc = LightingCellsDescs.Find(Desc->CellPackage)) { if (!CellDesc->DataActor.IsValid()) { // setup actor path CellDesc->DataActor = Desc->GetActorSoftPath(); } else { // We've got 2 AMapBuildDataActor for the same cell through some error (unsubmitted delete, etc...)
					// Make the other as stale, doesn't really matter which StaleMapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid(), Desc->CellPackage}); } } else { // Stale AMapBuildDataActor for this map StaleMapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid(), Desc->CellPackage}); } } })
```

<a id="sym-1136313"></a>

## FStaticLightingDescriptors::InitializeFromWorld::__anon943f4a8d0902

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 668 · function

```
FStaticLightingDescriptors::InitializeFromWorld::__anon943f4a8d0902(UActorDescContainerInstance* InContainerInstance)
```

Лямбда AST · строки 668–695

```
667 Захват лямбды — [this]
669 Цикл — for (UActorDescContainerInstance::TConstIterator<AMapBuildDataActor> MapBuildDataIterator(InContainerInstance); MapBuildDataIterator; ++MapBuildDataIterator)
671   Объявляет — FMapBuildDataActorDesc* Desc = (FMapBuildDataActorDesc*)MapBuildDataIterator->GetActorDesc();
673   Вызывает MapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid()})
675   Если (FLightingCellDesc* CellDesc = LightingCellsDescs.Find(Desc->CellPackage))
677     Если (!CellDesc->DataActor.IsValid())
680       Записывает в CellDesc->DataActor значение Desc->GetActorSoftPath()
682     Иначе
686       Вызывает StaleMapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid(), Desc->CellPackage})
689   Иначе
692     Вызывает StaleMapDataActorsPackage.Add({Desc->GetActorPackage(), Desc->GetGuid(), Desc->CellPackage})
```

<a id="sym-1136314"></a>

## FStaticLightingDescriptors::GetOrCreateRegistryForActor

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 698 · function

```
UMapBuildDataRegistry * FStaticLightingDescriptors::GetOrCreateRegistryForActor(AActor * Actor)
```

Возвращает результат GetRegistryForActor с аргументами Actor, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает GetRegistryForActor(Actor, true)
```

<a id="sym-1136315"></a>

## FStaticLightingDescriptors::GetRegistryForActor

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 703 · function

```
UMapBuildDataRegistry * FStaticLightingDescriptors::GetRegistryForActor(AActor * Actor,bool bCreateIfNotFound)
```

AST · строки 703–736

```
705 Объявляет — FGuid ActorInstanceGuid = Actor->GetActorInstanceGuid();
708 Если (FLightingActorDesc* ActorDesc = ActorGuidsToDesc.Find(ActorInstanceGuid))
710   Объявляет — FName CellPackage = ActorDesc->CellLevelPackage;
712   Если (FLightingCellDesc* CellDesc = LightingCellsDescs.Find(CellPackage))
715     Если (!CellDesc->MapBuildData.Get())
718       Если (AMapBuildDataActor* DataActor = CellDesc->DataActor.Get())
720         Записывает в CellDesc->MapBuildData значение DataActor->GetBuildData(bCreateIfNotFound)
722       Иначе
722         Если (bCreateIfNotFound)
726           Объявляет — UMapBuildDataRegistry* MapBuildData = NewObject<UMapBuildDataRegistry>(World->PersistentLevel->GetOrCreateMapBuildData(), FName(FString::Printf(TEXT("MapBuildData_%s"), *CellDesc->CellLevelPackage.ToString())), RF_Standalone | RF_Public);
727           Записывает в CellDesc->MapBuildData значение MapBuildData
731     Возвращает CellDesc->MapBuildData.Get()
735 Возвращает nullptr
```

<a id="sym-1136316"></a>

## FStaticLightingDescriptors::Set

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 740 · function

```
void FStaticLightingDescriptors::Set(FStaticLightingDescriptors * InValue)
```

AST · строки 740–744

```
742 Вызывает check(!GStaticLightingDescriptors)
743 Записывает в GStaticLightingDescriptors значение InValue
```

<a id="sym-1136317"></a>

## FStaticLightingDescriptors::Get

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 746 · function

```
FStaticLightingDescriptors * FStaticLightingDescriptors::Get()
```

AST · строки 746–749

```
748 Возвращает GStaticLightingDescriptors
```

<a id="sym-1136318"></a>

## FStaticLightingDescriptors::GetAllMapBuildData

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 751 · function

```
TArray<UMapBuildDataRegistry * > FStaticLightingDescriptors::GetAllMapBuildData()
```

AST · строки 751–774

```
753 Объявляет — TArray<UMapBuildDataRegistry*> MapBuildDatas;
755 Цикл — for (TMap<FName,FLightingCellDesc>::TIterator It(LightingCellsDescs); It ; ++It)
757   Объявляет — FLightingCellDesc& CellDesc = It.Value();
759   Если (AMapBuildDataActor* DataActor = CellDesc.DataActor.Get())
761     Если (UMapBuildDataRegistry* MapBuildData = DataActor->GetBuildData())
763       Записывает в CellDesc.MapBuildData значение MapBuildData
767   Если (UMapBuildDataRegistry* Registry = CellDesc.MapBuildData.Get())
769     Вызывает MapBuildDatas.Add(Registry)
773 Возвращает MapBuildDatas
```

<a id="sym-1136319"></a>

## FStaticLightingDescriptors::CreateAndUpdateActors

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 776 · function

```
bool FStaticLightingDescriptors::CreateAndUpdateActors()
```

AST с фрагментами · строки 776–871

```
778 Объявляет — bool bResult = true;
781 Цикл — for (TMap<FName, FLightingCellDesc>::TIterator It(LightingCellsDescs); It ; ++It)
783   Объявляет — FLightingCellDesc& CellDesc = It.Value();
784   Объявляет — AMapBuildDataActor* DataActor = CellDesc.DataActor.Get();
785   Объявляет — UMapBuildDataRegistry* MapBuildData = CellDesc.MapBuildData.Get();
787   Если (MapBuildData)
790     Если (!DataActor)
793       Объявляет — FString CellPackageName = CellDesc.CellLevelPackage.ToString();
794       Объявляет — int32 LastSlash = 0;
795       Вызывает check(!CellPackageName.FindLastChar('/', LastSlash))
797       Объявляет — FString DataActorName = FString::Printf(TEXT("%s_MapBuildData_%s"), *World->GetName(), *CellPackageName);
800       Объявляет — FActorSpawnParameters SpawnParams;
801       Записывает в SpawnParams.Name значение FName(DataActorName)
802       Записывает в SpawnParams.NameMode значение FActorSpawnParameters::ESpawnActorNameMode::Required_ErrorAndReturnNull
804       Записывает в DataActor значение World->SpawnActor<AMapBuildDataActor>(SpawnParams)
805       Если (DataActor)
807         Вызывает DataActor->SetCellPackage(CellDesc.CellLevelPackage)
808         Вызывает DataActor->SetActorLabel(DataActorName)
810         Записывает в CellDesc.DataActor значение DataActor
812       Иначе
814         Записывает в bResult значение false
815         Переходит к следующей итерации — continue;
819     Вызывает check(DataActor)
820     Вызывает DataActor->SetBuildData(MapBuildData)
821     Вызывает DataActor->RemoveAllDataLayers()
822     Вызывает DataActor->SetRuntimeGrid(CellDesc.RuntimeGrid)
823     Вызывает DataActor->SetFolderPath(TEXT("MapBuildData"))
826     Перебор — for (const FGuid& ActorGuid : CellDesc.ActorInstanceGuids)
828       Если (FLightingActorDesc* Desc = ActorGuidsToDesc.Find(ActorGuid))
830         Если (AWorldPartitionHLOD* ActorPtr = Cast<AWorldPartitionHLOD>(Desc->Actor.Get()))
832           Вызывает DataActor->LinkToActor(ActorPtr)
833           Выходит из ближайшего цикла или switch — break;
847     Объявляет — FTransform ActorTransform;
848     Вызывает ActorTransform.SetTranslation(CellDesc.Bounds.GetCenter())
850     Вызывает DataActor->SetActorTransform(ActorTransform)
851     Вызывает DataActor->SetBounds(CellDesc.Bounds)
852     Вызывает DataActor->MarkPackageDirty()
854     Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Log, "Updated/Created AMapBuildData Actor %ls", *DataActor->GetName())
855     Перебор — for (FGuid ActorInstanceGuid : CellDesc.ActorInstanceGuids)
857       Вызывает UE_LOGF(LogWorldPartitionStaticLightingBuilder, Verbose, "  => ActorInstanceGuid %ls", *ActorInstanceGuid.ToString())
859     Вызывает DataActor->SetActorInstances(CellDesc.ActorInstanceGuids)
861   Иначе
861     Если (CellDesc.DataActor.IsValid())
863       Объявляет — FGuid ActorInstanceGuid = DataActor ? DataActor->GetActorInstanceGuid() : FGuid();
866       Вызывает StaleMapDataActorsPackage.Add({CellDesc.DataActor.ToSoftObjectPath().GetLongPackageFName(), ActorInstanceGuid, CellDesc.CellLevelPackage})
870 Возвращает bResult
```

<a id="sym-1136320"></a>

## __anon943f4a8d0a02

Source/Editor/UnrealEd/Private/WorldPartition/WorldPartitionStaticLightingBuilder.cpp, строка 877 · function

```
__anon943f4a8d0a02()
```

Лямбда AST · строки 877–900

```
876 Захват лямбды — []
878 Перебор — for (UStaticMeshComponent* StaticMeshComponent : TObjectRange<UStaticMeshComponent>())
880   Если (StaticMeshComponent->IsTemplate())
882     Переходит к следующей итерации — continue;
885   Перебор — for (FStaticMeshComponentLODInfo& LODInfo : StaticMeshComponent->LODData)
887     Если (LODInfo.bMapBuildDataChanged)
889       Вызывает UE_LOGF(LogEngine, Log, "Marking component %ls's package dirty", *StaticMeshComponent->GetFullName())
890       Вызывает StaticMeshComponent->MarkPackageDirty()
894   Если (StaticMeshComponent->LODData.Num() == 0)
896     Вызывает UE_LOGF(LogEngine, Log, "Component %ls has no LOD Data", *StaticMeshComponent->GetFullName())
```

<a id="sym-1136321"></a>

## FWorldPersistentFolders::FWorldPersistentFolders

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 14 · function

```
FWorldPersistentFolders::FWorldPersistentFolders(UWorldFolders & InWorldFolders)
```

AST · строки 14–17

```
15 Инициализирует — : Super(InWorldFolders)
16 Пустое тело функции.
```

<a id="sym-1136322"></a>

## FWorldPersistentFolders::ContainsFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 19 · function

```
bool FWorldPersistentFolders::ContainsFolder(const FFolder & InFolder) const
```

AST · строки 19–27

```
21 Если (Super::ContainsFolder(InFolder))
23   Возвращает true
26 Возвращает !!GetActorFolder(InFolder)
```

<a id="sym-1136323"></a>

## FWorldPersistentFolders::AddFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 29 · function

```
bool FWorldPersistentFolders::AddFolder(const FFolder & InFolder)
```

AST · строки 29–41

```
31 Если (!InFolder.IsNone())
33   Объявляет — const UActorFolder* ActorFolder = GetActorFolder(InFolder);
34   Если (!IsValid(ActorFolder))
36     Записывает в ActorFolder значение CreateActorFolder(InFolder)
37     Возвращает IsValid(ActorFolder)
40 Возвращает false
```

<a id="sym-1136324"></a>

## FWorldPersistentFolders::RemoveFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 43 · function

```
bool FWorldPersistentFolders::RemoveFolder(const FFolder & InFolder,bool bShouldDeleteFolder)
```

AST · строки 43–65

```
45 Объявляет — UActorFolder* ActorFolder = InFolder.GetActorFolder();
46 Если (!IsValid(ActorFolder))
48   Возвращает false
51 Если (bShouldDeleteFolder)
53   Объявляет — const FFolder::FRootObject& RootObject = InFolder.GetRootObject();
54   Объявляет — ULevel* Level = GetRootObjectContainer(InFolder, GetWorld());
55   Вызывает check(Level)
56   Вызывает check(Level == ActorFolder->GetOuterULevel())
58   Вызывает ModifyFolderAndDetectChanges(Level, RootObject, [&ActorFolder]() { ActorFolder->MarkAsDeleted(); })
64 Возвращает true
```

<a id="sym-1136325"></a>

## FWorldPersistentFolders::RemoveFolder::__anon5a1a30dd0102

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 59 · function

```
FWorldPersistentFolders::RemoveFolder::__anon5a1a30dd0102()
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&ActorFolder]
60 Вызывает ActorFolder->MarkAsDeleted()
```

<a id="sym-1136326"></a>

## FWorldPersistentFolders::RenameFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 67 · function

```
bool FWorldPersistentFolders::RenameFolder(const FFolder & InOldFolder,const FFolder & InNewFolder)
```

AST · строки 67–92

```
69 Вызывает check(InOldFolder.GetRootObject() == InNewFolder.GetRootObject())
70 Объявляет — const FFolder::FRootObject& RootObject = InOldFolder.GetRootObject();
72 Объявляет — UActorFolder* ActorFolder = InOldFolder.GetActorFolder();
73 Вызывает check(IsValid(ActorFolder))
74 Объявляет — UActorFolder* FoundFolder = InNewFolder.GetActorFolder();
75 Вызывает check(!IsValid(FoundFolder) || !FoundFolder->GetPath().IsEqual(InNewFolder.GetPath(), ENameCase::CaseSensitive))
78 Объявляет — ULevel* Level = GetRootObjectContainer(InOldFolder, GetWorld());
79 Вызывает check(Level)
80 Вызывает check(Level == ActorFolder->GetOuterULevel())
82 Вызывает ModifyFolderAndDetectChanges(Level, RootObject, [this, &ActorFolder, &InNewFolder]() { UActorFolder* ParentActorFolder = InNewFolder.GetParent().GetActorFolder(); ActorFolder->SetParent(ParentActorFolder); const FString FolderLabel = InNewFolder.GetLeafName().ToString(); ActorFolder->SetLabel(FolderLabel); check(ActorFolder->GetPath().IsEqual(InNewFolder.GetPath(), ENameCase::CaseSensitive)); })
91 Возвращает true
```

<a id="sym-1136327"></a>

## FWorldPersistentFolders::RenameFolder::__anon5a1a30dd0202

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 83 · function

```
FWorldPersistentFolders::RenameFolder::__anon5a1a30dd0202()
```

Лямбда AST · строки 83–89

```
82 Захват лямбды — [this, &ActorFolder, &InNewFolder]
84 Объявляет — UActorFolder* ParentActorFolder = InNewFolder.GetParent().GetActorFolder();
85 Вызывает ActorFolder->SetParent(ParentActorFolder)
86 Объявляет — const FString FolderLabel = InNewFolder.GetLeafName().ToString();
87 Вызывает ActorFolder->SetLabel(FolderLabel)
88 Вызывает check(ActorFolder->GetPath().IsEqual(InNewFolder.GetPath(), ENameCase::CaseSensitive))
```

<a id="sym-1136328"></a>

## FWorldPersistentFolders::ModifyFolderAndDetectChanges

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 94 · function

```
void FWorldPersistentFolders::ModifyFolderAndDetectChanges(ULevel * InLevel,const FFolder::FRootObject & InRootObject,TFunctionRef<void ()> InOperation)
```

AST · строки 94–129

```
96 Объявляет — TMap<UActorFolder*, FName> OldFolderToPath;
97 Вызывает InLevel->ForEachActorFolder([&OldFolderToPath](UActorFolder* FolderIt) { OldFolderToPath.Add(FolderIt, FolderIt->GetPath()); return true; }, /*bSkipDeleted*/ true)
103 Вызывает InOperation()
105 Объявляет — TArray<TPair<FName, FName>> ChangedFolders;
106 Вызывает InLevel->ForEachActorFolder([&OldFolderToPath, &ChangedFolders](UActorFolder* FolderIt) { FName NewPath = FolderIt->GetPath(); FName* OldPath = OldFolderToPath.Find(FolderIt); if (OldPath && !OldPath->IsEqual(NewPath, ENameCase::CaseSensitive)) { ChangedFolders.Emplace(*OldPath, NewPath); } return true; }, /*bSkipDeleted*/ true)
117 Перебор — for (const TPair<FName, FName>& ChangedFolder : ChangedFolders)
120   Объявляет — static FActorFolderProps DefaultFolderProperties;
121   Объявляет — FFolder OldFolder(InRootObject, ChangedFolder.Key);
122   Объявляет — FFolder NewFolder(InRootObject, ChangedFolder.Value);
123   Объявляет — FActorFolderProps* OldFolderProperties = Owner.FoldersProperties.Find(OldFolder);
124   Объявляет — FActorFolderProps FolderProperties = OldFolderProperties ? *OldFolderProperties : DefaultFolderProperties;
125   Вызывает Owner.ReAddFolder_Internal(OldFolder, NewFolder, FolderProperties)
127   Вызывает Owner.BroadcastOnActorFolderMoved(OldFolder, NewFolder)
```

<a id="sym-1136329"></a>

## FWorldPersistentFolders::ModifyFolderAndDetectChanges::__anon5a1a30dd0302

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 98 · function

```
FWorldPersistentFolders::ModifyFolderAndDetectChanges::__anon5a1a30dd0302(UActorFolder* FolderIt)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&OldFolderToPath]
99 Вызывает OldFolderToPath.Add(FolderIt, FolderIt->GetPath())
100 Возвращает true
```

<a id="sym-1136330"></a>

## FWorldPersistentFolders::ModifyFolderAndDetectChanges::__anon5a1a30dd0402

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 107 · function

```
FWorldPersistentFolders::ModifyFolderAndDetectChanges::__anon5a1a30dd0402(UActorFolder* FolderIt)
```

Лямбда AST · строки 107–115

```
106 Захват лямбды — [&OldFolderToPath, &ChangedFolders]
108 Объявляет — FName NewPath = FolderIt->GetPath();
109 Объявляет — FName* OldPath = OldFolderToPath.Find(FolderIt);
110 Если (OldPath && !OldPath->IsEqual(NewPath, ENameCase::CaseSensitive))
112   Вызывает ChangedFolders.Emplace(*OldPath, NewPath)
114 Возвращает true
```

<a id="sym-1136331"></a>

## FWorldPersistentFolders::GetActorFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 131 · function

```
UActorFolder * FWorldPersistentFolders::GetActorFolder(const FFolder & InFolder,UWorld * InWorld,bool bInAllowCreate)
```

AST · строки 131–140

```
133 Если (InFolder.IsNone())
135   Возвращает nullptr
138 Объявляет — UActorFolder* ActorFolder = InFolder.GetActorFolder();
139 Возвращает (!ActorFolder && bInAllowCreate) ? CreateActorFolder(InFolder, InWorld) : ActorFolder
```

<a id="sym-1136332"></a>

## FWorldPersistentFolders::GetRootObjectContainer

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 142 · function

```
ULevel * FWorldPersistentFolders::GetRootObjectContainer(const FFolder & InFolder,UWorld * InWorld)
```

AST · строки 142–153

```
144 Если (InFolder.IsRootObjectValid())
146   Возвращает InFolder.GetRootObjectAssociatedLevel()
148 Иначе
148   Если (InWorld)
150     Возвращает InWorld->PersistentLevel
152 Возвращает nullptr
```

<a id="sym-1136333"></a>

## FWorldPersistentFolders::CreateActorFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 155 · function

```
UActorFolder * FWorldPersistentFolders::CreateActorFolder(const FFolder & InFolder,UWorld * InWorld)
```

AST · строки 155–179

```
157 Объявляет — UActorFolder* ActorFolder = nullptr;
159 Если (!InFolder.IsNone())
162   Объявляет — const FFolder ParentFolder = InFolder.GetParent();
163   Объявляет — UActorFolder* ActorParentFolder = CreateActorFolder(ParentFolder, InWorld);
165   Записывает в ActorFolder значение GetActorFolder(InFolder, InWorld)
166   Если (!ActorFolder)
168     Объявляет — ULevel* Level = GetRootObjectContainer(InFolder, InWorld);
169     Если (ensure(IsValid(Level)))
171       Вызывает check(Level->IsUsingActorFolders())
172       Объявляет — const FString FolderLabel = InFolder.GetLeafName().ToString();
173       Записывает в ActorFolder значение UActorFolder::Create(Level, FolderLabel, ActorParentFolder)
178 Возвращает ActorFolder
```

<a id="sym-1136334"></a>

## FWorldPersistentFolders::GetActorFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 181 · function

```
UActorFolder * FWorldPersistentFolders::GetActorFolder(const FFolder & InFolder) const
```

AST · строки 181–184

```
183 Возвращает GetActorFolder(InFolder, GetWorld())
```

<a id="sym-1136335"></a>

## FWorldPersistentFolders::CreateActorFolder

Source/Editor/UnrealEd/Private/WorldPersistentFolders.cpp, строка 186 · function

```
UActorFolder * FWorldPersistentFolders::CreateActorFolder(const FFolder & InFolder)
```

AST · строки 186–189

```
188 Возвращает CreateActorFolder(InFolder, GetWorld())
```

<a id="sym-1136336"></a>

## OldPathToNewPath

Source/Editor/UnrealEd/Private/WorldTransientFolders.cpp, строка 10 · function

```
FName OldPathToNewPath(const FString & InOldBranch,const FString & InNewBranch,const FString & PathToMove)
```

AST · строки 10–13

```
12 Возвращает FName(*(InNewBranch + PathToMove.RightChop(InOldBranch.Len())))
```

<a id="sym-1136337"></a>

## FWorldTransientFolders::RenameFolder

Source/Editor/UnrealEd/Private/WorldTransientFolders.cpp, строка 15 · function

```
bool FWorldTransientFolders::RenameFolder(const FFolder & OldPath,const FFolder & NewPath)
```

AST · строки 15–115

```
17 Объявляет — UWorld* WorldPtr = Owner.World.Get();
18 Вызывает check(WorldPtr)
20 Вызывает check(OldPath.GetRootObject() == NewPath.GetRootObject())
21 Объявляет — const FFolder::FRootObject& RootObject = OldPath.GetRootObject();
22 Объявляет — const FString OldPathString = OldPath.ToString();
23 Объявляет — const FString NewPathString = NewPath.ToString();
25 Объявляет — TSet<FFolder> RenamedFolders;
26 Объявляет — bool RenamedFolder = false;
29 Объявляет — auto FoldersPropertiesCopy = Owner.FoldersProperties;
30 Перебор — for (const auto& Pair : FoldersPropertiesCopy)
32   Объявляет — const FFolder& Path = Pair.Key;
33   Объявляет — const FString FolderPath = Path.ToString();
35   Если (OldPath == Path || Path.IsChildOf(OldPath))
37     Объявляет — const FFolder NewFolder = FFolder(RootObject, OldPathToNewPath(OldPathString, NewPathString, FolderPath));
40     Объявляет — bool ContainsFolder = false;
41     Перебор — for (const auto& FolderPair : Owner.FoldersProperties)
43       Если (FolderPair.Key.GetRootObject() == NewFolder.GetRootObject() && FolderPair.Key.GetPath().IsEqual(NewFolder.GetPath(), ENameCase::CaseSensitive))
45         Записывает в ContainsFolder значение true
46         Выходит из ближайшего цикла или switch — break;
50     Если (!ContainsFolder)
53       Если (FActorFolderProps* ExistingProperties = Owner.FoldersProperties.Find(Path))
55         Вызывает Owner.AddFolder_Internal(NewFolder, *ExistingProperties)
57       Иначе
60         Вызывает Owner.AddFolder_Internal(NewFolder)
62       Вызывает Owner.BroadcastOnActorFolderMoved(Path, NewFolder)
63       Вызывает Owner.BroadcastOnActorFolderCreated(NewFolder)
67     Если (Path != NewFolder)
69       Вызывает RenamedFolders.Add(Path)
72     Записывает в RenamedFolder значение true
77 Цикл — for (auto ActorIt = FActorIterator(WorldPtr); ActorIt; ++ActorIt)
80   Если (ActorIt->GetFolderRootObject() != RootObject)
82     Переходит к следующей итерации — continue;
86   Объявляет — const FFolder OldActorPath = ActorIt->GetFolder();
87   Если (OldActorPath.IsNone())
89     Переходит к следующей итерации — continue;
92   Если (OldActorPath == OldPath || OldActorPath.IsChildOf(OldPath))
94     Вызывает ActorIt->SetFolderPath_Recursively(OldPathToNewPath(OldPathString, NewPathString, OldActorPath.ToString()))
95     Объявляет — const FFolder NewActorPath = ActorIt->GetFolder();
98     Если (OldActorPath != NewActorPath)
100       Вызывает RenamedFolders.Add(OldActorPath)
103     Записывает в RenamedFolder значение true
108 Перебор — for (const FFolder& Folder : RenamedFolders)
110   Вызывает Owner.RemoveFolder_Internal(Folder)
111   Вызывает Owner.BroadcastOnActorFolderDeleted(Folder)
114 Возвращает RenamedFolder
```

<a id="sym-1136338"></a>

## SAboutScreen::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 22 · function

```
SAboutScreen::SLATE_BEGIN_ARGS(SAboutScreen)
```

AST · строки 22–23

```
23 Пустое тело функции.
```

<a id="sym-1136339"></a>

## SAboutScreen::SLATE_END_ARGS

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 24 · prototype

```
SAboutScreen::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1136340"></a>

## SAboutScreen::FLineDefinition::FLineDefinition

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 41 · function

```
SAboutScreen::FLineDefinition::FLineDefinition(const FText & InText)
```

AST · строки 41–48

```
42 Инициализирует — : Text( InText ) , FontSize( 9 ) , TextColor( FLinearColor(0.5f, 0.5f, 0.5f) ) , Margin( FMargin(6.f, 0.f, 0.f, 0.f) )
46 Пустое тело функции.
```

<a id="sym-1136341"></a>

## SAboutScreen::FLineDefinition::FLineDefinition

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 50 · function

```
SAboutScreen::FLineDefinition::FLineDefinition(const FText & InText,int32 InFontSize,const FLinearColor & InTextColor,const FMargin & InMargin)
```

AST · строки 50–57

```
51 Инициализирует — : Text( InText ) , FontSize( InFontSize ) , TextColor( InTextColor ) , Margin( InMargin )
55 Пустое тело функции.
```

<a id="sym-1136342"></a>

## SAboutScreen::MakeAboutTextItemWidget

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 67 · prototype

```
TSharedRef<ITableRow> SAboutScreen::MakeAboutTextItemWidget(TSharedRef<FLineDefinition> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116053)

Комментарий исходника

```
Makes the widget for the checkbox items in the list view
```

<a id="sym-1136343"></a>

## SAboutScreen::OnUEButtonClicked

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 69 · prototype

```
FReply SAboutScreen::OnUEButtonClicked()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116054)

<a id="sym-1136344"></a>

## SAboutScreen::OnEpicGamesButtonClicked

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 70 · prototype

```
FReply SAboutScreen::OnEpicGamesButtonClicked()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116055)

<a id="sym-1136345"></a>

## SAboutScreen::OnClose

Source/Editor/UnrealEd/Public/AboutScreen.h, строка 71 · prototype

```
FReply SAboutScreen::OnClose()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116056)

<a id="sym-1136346"></a>

## UActorEditorContextStateCollection::GetState

Source/Editor/UnrealEd/Public/ActorEditorContextState.h, строка 22 · function

```
const TState * UActorEditorContextStateCollection::GetState() const
```

AST · строки 22–25

```
24 Возвращает Cast<TState>(ClientStates.FindRef(TState::StaticClass()))
```

<a id="sym-1136347"></a>

## UActorEditorContextStateCollection::AddState

Source/Editor/UnrealEd/Public/ActorEditorContextState.h, строка 27 · function

```
void UActorEditorContextStateCollection::AddState(UActorEditorContextClientState * InState)
```

AST · строки 27–30

```
29 Вызывает ClientStates.Emplace(InState->GetClass(), InState)
```

<a id="sym-1136348"></a>

## UActorEditorContextStateCollection::IsEmpty

Source/Editor/UnrealEd/Public/ActorEditorContextState.h, строка 32 · function

```
bool UActorEditorContextStateCollection::IsEmpty() const
```

Возвращает результат ClientStates.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ClientStates.IsEmpty()
```

<a id="sym-1136349"></a>

## UActorEditorContextStateCollection::Reset

Source/Editor/UnrealEd/Public/ActorEditorContextState.h, строка 38 · function

```
void UActorEditorContextStateCollection::Reset()
```

Передаёт управление ClientStates.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает ClientStates.Reset()
```

<a id="sym-1136350"></a>

## UE::Editor::DataStorage::ActorFolders::GetActorFolderTableName

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 17 · prototype

```
UE::Editor::DataStorage::ActorFolders::GetActorFolderTableName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1136351"></a>

## UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 21 · prototype

```
UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds(ICoreProvider * Storage,const FFolder & Folder,UWorld * World,bool bRecursivelyAddParents=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 305](symbols-1137.md#sym-1136074)

<a id="sym-1136352"></a>

## UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 25 · prototype

```
UE::Editor::DataStorage::ActorFolders::RegisterFolderInTeds(IQueryContext & Context,ICoreProvider * Storage,const FFolder & Folder,TWeakObjectPtr<UWorld> World,bool bRecursivelyAddParents=false)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 305](symbols-1137.md#sym-1136074)

<a id="sym-1136353"></a>

## UE::Editor::DataStorage::ActorFolders::SetFolderColumns

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 29 · prototype

```
UE::Editor::DataStorage::ActorFolders::SetFolderColumns(ICoreProvider * Storage,RowHandle Row,UWorld * World,const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 238](symbols-1117.md#sym-1116129) · [строка 329](symbols-1117.md#sym-1116137)

<a id="sym-1136354"></a>

## UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 33 · prototype

```
UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds(ICoreProvider * Storage,const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136355"></a>

## UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 37 · prototype

```
UE::Editor::DataStorage::ActorFolders::UnregisterFolderFromTeds(IQueryContext & Context,ICoreProvider * Storage,const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136356"></a>

## UE::Editor::DataStorage::ActorFolders::LookupMappedRow

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 41 · prototype

```
UE::Editor::DataStorage::ActorFolders::LookupMappedRow(const ICoreProvider * Storage,const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136357"></a>

## UE::Editor::DataStorage::ActorFolders::LookupMappedRow

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 45 · prototype

```
UE::Editor::DataStorage::ActorFolders::LookupMappedRow(const IQueryContext & Context,const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136358"></a>

## UE::Editor::DataStorage::ActorFolders::RemapFolder

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 49 · prototype

```
UE::Editor::DataStorage::ActorFolders::RemapFolder(ICoreProvider * Storage,const FFolder & InOldFolder,const FFolder & InNewFolder,UWorld * World)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136359"></a>

## UE::Editor::DataStorage::ActorFolders::SetUnresolvedFolderParent

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 53 · prototype

```
UE::Editor::DataStorage::ActorFolders::SetUnresolvedFolderParent(IQueryContext & Context,RowHandle ChildRow,const FFolder & ParentFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136360"></a>

## UE::Editor::DataStorage::ActorFolders::GetFolderMappingDomain

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 57 · prototype

```
UE::Editor::DataStorage::ActorFolders::GetFolderMappingDomain(const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136361"></a>

## UE::Editor::DataStorage::ActorFolders::GetFolderIndex

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 61 · prototype

```
UE::Editor::DataStorage::ActorFolders::GetFolderIndex(const FFolder & Folder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136362"></a>

## UE::Editor::DataStorage::ActorFolders::FixupActorPostDuplicate

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 65 · prototype

```
UE::Editor::DataStorage::ActorFolders::FixupActorPostDuplicate(AActor * Actor)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3712](symbols-1126.md#sym-1125855)

<a id="sym-1136363"></a>

## UE::Editor::DataStorage::ActorFolders::DeselectFolderIfSelected

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 69 · prototype

```
UE::Editor::DataStorage::ActorFolders::DeselectFolderIfSelected(ICoreProvider * Storage,const FFolder & InFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136364"></a>

## UE::Editor::DataStorage::ActorFolders::SelectFolder

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 73 · prototype

```
UE::Editor::DataStorage::ActorFolders::SelectFolder(ICoreProvider * Storage,const FFolder & InFolder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136365"></a>

## UE::Editor::DataStorage::ActorFolders::GetEditorParentForActor

Source/Editor/UnrealEd/Public/ActorFolders/TedsActorFolderUtils.h, строка 77 · prototype

```
UE::Editor::DataStorage::ActorFolders::GetEditorParentForActor(const AActor * InActor,FName & OutParentMappingDomain,FMapKey & OutParentMappingKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136366"></a>

## UE::Editor::ActorFolders::FActorFolderElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI

Source/Editor/UnrealEd/Public/ActorFolders/TypedElements/ActorFolderTypedElementSupport.h, строка 20 · prototype

```
UE::Editor::ActorFolders::FActorFolderElementData::UE_DECLARE_TYPED_ELEMENT_DATA_RTTI(FActorFolderElementData)
```

[Одноимённые определения макроса](macros.md#macro-1926)

<a id="sym-1136367"></a>

## UE::Editor::ActorFolders::AcquireTypedElementHandle

Source/Editor/UnrealEd/Public/ActorFolders/TypedElements/ActorFolderTypedElementSupport.h, строка 30 · prototype

```
UE::Editor::ActorFolders::AcquireTypedElementHandle(DataStorage::RowHandle FolderRow,const bool bAllowCreate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136368"></a>

## UE::Editor::ActorFolders::DestroyTypedElementHandle

Source/Editor/UnrealEd/Public/ActorFolders/TypedElements/ActorFolderTypedElementSupport.h, строка 36 · prototype

```
UE::Editor::ActorFolders::DestroyTypedElementHandle(DataStorage::RowHandle FolderRow)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1117.md#sym-1116148)

<a id="sym-1136369"></a>

## UE::Editor::ActorFolders::GetFolderRow

Source/Editor/UnrealEd/Public/ActorFolders/TypedElements/ActorFolderTypedElementSupport.h, строка 42 · prototype

```
UE::Editor::ActorFolders::GetFolderRow(const FTypedElementHandle & InElementHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136370"></a>

## UE::Editor::ActorFolders::GetFolder

Source/Editor/UnrealEd/Public/ActorFolders/TypedElements/ActorFolderTypedElementSupport.h, строка 48 · prototype

```
UE::Editor::ActorFolders::GetFolder(const FTypedElementHandle & InElementHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136371"></a>

## UActorGroupingUtils::IsGroupingActive

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 18 · function

```
bool UActorGroupingUtils::IsGroupingActive()
```

AST · строки 18–18

```
18 Возвращает bGroupingActive
```

<a id="sym-1136372"></a>

## UActorGroupingUtils::SetGroupingActive

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 21 · prototype

```
void UActorGroupingUtils::SetGroupingActive(bool bInGroupingActive)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116197)

<a id="sym-1136373"></a>

## UActorGroupingUtils::Get

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 27 · prototype

```
UActorGroupingUtils * UActorGroupingUtils::Get()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116198)

Комментарий исходника

```
Convenience method for accessing grouping utils in a blueprint or script
```

<a id="sym-1136374"></a>

## UActorGroupingUtils::GroupSelected

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 33 · prototype

```
AGroupActor * UActorGroupingUtils::GroupSelected()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116199)

Комментарий исходника

```
Creates a new group from the current selection removing the actors from any existing groups they are already in
```

<a id="sym-1136375"></a>

## UActorGroupingUtils::GroupActors

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 39 · prototype

```
AGroupActor * UActorGroupingUtils::GroupActors(const TArray<AActor * > & ActorsToGroup)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116200)

Комментарий исходника

```
Creates a new group from the provided list of actors removing the actors from any existing groups they are already in
```

<a id="sym-1136376"></a>

## UActorGroupingUtils::UngroupSelected

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 45 · prototype

```
void UActorGroupingUtils::UngroupSelected()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116201)

Комментарий исходника

```
Disbands any groups in the current selection, does not attempt to maintain any hierarchy
```

<a id="sym-1136377"></a>

## UActorGroupingUtils::UngroupActors

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 51 · prototype

```
void UActorGroupingUtils::UngroupActors(const TArray<AActor * > & ActorsToUngroup)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116202)

Комментарий исходника

```
Disbands any groups that the provided actors belong to, does not attempt to maintain any hierarchy
```

<a id="sym-1136378"></a>

## UActorGroupingUtils::LockSelectedGroups

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 57 · prototype

```
void UActorGroupingUtils::LockSelectedGroups()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116203)

Комментарий исходника

```
Locks any groups in the current selection
```

<a id="sym-1136379"></a>

## UActorGroupingUtils::UnlockSelectedGroups

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 63 · prototype

```
void UActorGroupingUtils::UnlockSelectedGroups()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116204)

Комментарий исходника

```
Unlocks any groups in the current selection
```

<a id="sym-1136380"></a>

## UActorGroupingUtils::AddSelectedToGroup

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 69 · prototype

```
void UActorGroupingUtils::AddSelectedToGroup()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116205)

Комментарий исходника

```
Activates "Add to Group" mode which allows the user to select a group to append current selection
```

<a id="sym-1136381"></a>

## UActorGroupingUtils::RemoveSelectedFromGroup

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 76 · prototype

```
void UActorGroupingUtils::RemoveSelectedFromGroup()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116206)

Комментарий исходника

```
Removes any groups or actors in the current selection from their immediate parent.
If all actors/subgroups are removed, the parent group will be destroyed.
```

<a id="sym-1136382"></a>

## UActorGroupingUtils::CanGroupActors

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 82 · prototype

```
bool UActorGroupingUtils::CanGroupActors(const TArray<AActor * > & ActorsToGroup) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116209)

Комментарий исходника

```
Check if the provided list of actors can be grouped together
```

<a id="sym-1136383"></a>

## UActorGroupingUtils::CanGroupSelectedActors

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 88 · prototype

```
bool UActorGroupingUtils::CanGroupSelectedActors() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116210)

Комментарий исходника

```
Check if the currently selected actors can be grouped together
```

<a id="sym-1136384"></a>

## UActorGroupingUtils::DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 93 · prototype

```
UActorGroupingUtils::DECLARE_DELEGATE_RetVal_OneParam(bool,FCanGroupActors,const TArray<AActor * > &)
```

Явное объявление · строки 93–93

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCanGroupActors,const TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1136385"></a>

## UActorGroupingUtils::AddCanGroupActorsDelegate

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 98 · prototype

```
void UActorGroupingUtils::AddCanGroupActorsDelegate(const FName & Owner,const FCanGroupActors & InGroupActorsDelegate)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116207)

Комментарий исходника

```
Add a filter that is checked to see if a set of actors can be grouped together
```

<a id="sym-1136386"></a>

## UActorGroupingUtils::RemoveCanGroupActorsDelegate

Source/Editor/UnrealEd/Public/ActorGroupingUtils.h, строка 103 · prototype

```
void UActorGroupingUtils::RemoveCanGroupActorsDelegate(const FName & Owner)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116208)

Комментарий исходника

```
Remove the filter checked before grouping actors registered by the provided owner
```

<a id="sym-1136387"></a>

## SCreateAnimationAssetDlg::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 36 · function

```
SCreateAnimationAssetDlg::SLATE_BEGIN_ARGS(SCreateAnimationAssetDlg)
```

AST · строки 36–39

```
37 Инициализирует — : _PrioritizeLastPathUsed(false)
38 Пустое тело функции.
```

<a id="sym-1136388"></a>

## SCreateAnimationAssetDlg::SLATE_ARGUMENT

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 40 · function

```
SCreateAnimationAssetDlg::SLATE_ARGUMENT(FText,DefaultAssetPath)
```

Границы Ctags · строки 40–47

```
46 Пустое тело функции.
```

<a id="sym-1136389"></a>

## SCreateAnimationAssetDlg::Construct

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 49 · prototype

```
void SCreateAnimationAssetDlg::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116356)

<a id="sym-1136390"></a>

## SCreateAnimationAssetDlg::ShowModal

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 53 · prototype

```
EAppReturnType::Type SCreateAnimationAssetDlg::ShowModal()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116361)

Комментарий исходника

```
Displays the dialog in a blocking fashion
```

<a id="sym-1136391"></a>

## SCreateAnimationAssetDlg::GetAssetPath

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 56 · prototype

```
FString SCreateAnimationAssetDlg::GetAssetPath()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116362)

Комментарий исходника

```
Gets the resulting asset path
```

<a id="sym-1136392"></a>

## SCreateAnimationAssetDlg::GetAssetName

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 59 · prototype

```
FString SCreateAnimationAssetDlg::GetAssetName()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116363)

Комментарий исходника

```
Gets the resulting asset name
```

<a id="sym-1136393"></a>

## SCreateAnimationAssetDlg::GetFullAssetPath

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 62 · prototype

```
FString SCreateAnimationAssetDlg::GetFullAssetPath()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116364)

Комментарий исходника

```
Gets the resulting full asset path (path+'/'+name)
```

<a id="sym-1136394"></a>

## SCreateAnimationAssetDlg::OnPathChange

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 65 · prototype

```
void SCreateAnimationAssetDlg::OnPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116358)

<a id="sym-1136395"></a>

## SCreateAnimationAssetDlg::OnNameChange

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 66 · prototype

```
void SCreateAnimationAssetDlg::OnNameChange(const FText & NewName,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116357)

<a id="sym-1136396"></a>

## SCreateAnimationAssetDlg::OnButtonClick

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 67 · prototype

```
FReply SCreateAnimationAssetDlg::OnButtonClick(EAppReturnType::Type ButtonID)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116359)

<a id="sym-1136397"></a>

## SCreateAnimationAssetDlg::ValidatePackage

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 69 · prototype

```
bool SCreateAnimationAssetDlg::ValidatePackage()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116360)

<a id="sym-1136398"></a>

## FAnimationCompressionSelectionDialogConfig::FAnimationCompressionSelectionDialogConfig

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 86 · function

```
FAnimationCompressionSelectionDialogConfig::FAnimationCompressionSelectionDialogConfig()
```

AST · строки 86–89

```
87 Инициализирует — : WindowSizeOverride(ForceInitToZero) , DefaultSelectedAsset(nullptr)
89 Пустое тело функции.
```

<a id="sym-1136399"></a>

## SAnimationCompressionSelectionDialog::DECLARE_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 97 · prototype

```
SAnimationCompressionSelectionDialog::DECLARE_DELEGATE_OneParam(FOnAssetSelected,const FAssetData &)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetSelected,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1136400"></a>

## SAnimationCompressionSelectionDialog::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 99 · function

```
SAnimationCompressionSelectionDialog::SLATE_BEGIN_ARGS(SAnimationCompressionSelectionDialog)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1136401"></a>

## SAnimationCompressionSelectionDialog::SAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 103 · prototype

```
SLATE_END_ARGS () SAnimationCompressionSelectionDialog::SAnimationCompressionSelectionDialog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1136402"></a>

## SAnimationCompressionSelectionDialog::~SAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 104 · prototype

```
SAnimationCompressionSelectionDialog::~SAnimationCompressionSelectionDialog()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116366)

<a id="sym-1136403"></a>

## SAnimationCompressionSelectionDialog::Construct

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 106 · prototype

```
void SAnimationCompressionSelectionDialog::Construct(const FArguments & InArgs,const FAnimationCompressionSelectionDialogConfig & InConfig)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116375)

<a id="sym-1136404"></a>

## SAnimationCompressionSelectionDialog::SetOnAssetSelected

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 109 · prototype

```
void SAnimationCompressionSelectionDialog::SetOnAssetSelected(const FOnAssetSelected & InHandler)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116367)

Комментарий исходника

```
Sets the delegate handler for when an open operation is committed
```

<a id="sym-1136405"></a>

## SAnimationCompressionSelectionDialog::DoSelectAsset

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 112 · prototype

```
void SAnimationCompressionSelectionDialog::DoSelectAsset(const FAssetData & SelectedAsset)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116368)

<a id="sym-1136406"></a>

## SAnimationCompressionSelectionDialog::OnConfirmClicked

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 113 · prototype

```
FReply SAnimationCompressionSelectionDialog::OnConfirmClicked()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116369)

<a id="sym-1136407"></a>

## SAnimationCompressionSelectionDialog::OnCancelClicked

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 114 · prototype

```
FReply SAnimationCompressionSelectionDialog::OnCancelClicked()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116370)

<a id="sym-1136408"></a>

## SAnimationCompressionSelectionDialog::CloseDialog

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 115 · prototype

```
void SAnimationCompressionSelectionDialog::CloseDialog()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116371)

<a id="sym-1136409"></a>

## SAnimationCompressionSelectionDialog::OnAssetSelected

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 116 · prototype

```
void SAnimationCompressionSelectionDialog::OnAssetSelected(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116372)

<a id="sym-1136410"></a>

## SAnimationCompressionSelectionDialog::OnAssetsActivated

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 117 · prototype

```
void SAnimationCompressionSelectionDialog::OnAssetsActivated(const TArray<FAssetData> & SelectedAssets,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116373)

<a id="sym-1136411"></a>

## SAnimationCompressionSelectionDialog::IsConfirmButtonEnabled

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 118 · prototype

```
bool SAnimationCompressionSelectionDialog::IsConfirmButtonEnabled() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116374)

<a id="sym-1136412"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 137 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FAnimAssetCreated,TArray<class UObject * >)
```

Явное объявление · строки 137–137

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FAnimAssetCreated,TArray<class UObject * >). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1136413"></a>

## AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 142 · prototype

```
FAssetData AnimationEditorUtils::CreateModalAnimationCompressionSelectionDialog(const FAnimationCompressionSelectionDialogConfig & InConfig)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116376)

<a id="sym-1136414"></a>

## AnimationEditorUtils::CreateAnimationAssets

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 144 · prototype

```
void AnimationEditorUtils::CreateAnimationAssets(const TArray<TSoftObjectPtr<UObject>> & SkeletonsOrSkeletalMeshes,TSubclassOf<UAnimationAsset> AssetClass,const FString & InPrefix,FAnimAssetCreated AssetCreated,UObject * NameBaseObject=nullptr,bool bDoNotShowNameDialog=false,bool bAllowReplaceExisting=false)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116379)

<a id="sym-1136415"></a>

## AnimationEditorUtils::CreateNewAnimBlueprint

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 146 · prototype

```
void AnimationEditorUtils::CreateNewAnimBlueprint(TArray<TWeakObjectPtr<UObject>> SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116381)

<a id="sym-1136416"></a>

## AnimationEditorUtils::CreateNewAnimBlueprint

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 147 · prototype

```
void AnimationEditorUtils::CreateNewAnimBlueprint(TArray<TSoftObjectPtr<UObject>> SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116380)

<a id="sym-1136417"></a>

## AnimationEditorUtils::FillCreateAssetMenu

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 148 · prototype

```
void AnimationEditorUtils::FillCreateAssetMenu(FMenuBuilder & MenuBuilder,const TArray<TSoftObjectPtr<UObject>> & SkeletonsOrSkeletalMeshes,FAnimAssetCreated AssetCreated,bool bInContentBrowser=true)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116383)

<a id="sym-1136418"></a>

## AnimationEditorUtils::CreateUniqueAssetName

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 149 · prototype

```
void AnimationEditorUtils::CreateUniqueAssetName(const FString & InBasePackageName,const FString & InSuffix,FString & OutPackageName,FString & OutAssetName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116378)

<a id="sym-1136419"></a>

## AnimationEditorUtils::ApplyCompressionAlgorithm

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 152 · prototype

```
bool AnimationEditorUtils::ApplyCompressionAlgorithm(TArray<UAnimSequence * > & AnimSequencePtrs,UAnimBoneCompressionSettings * OverrideSettings)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116384)

Комментарий исходника

```
Applies the animation compression codecs to the sequence list with optional override settings
```

<a id="sym-1136420"></a>

## AnimationEditorUtils::CreateAnimationAsset

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 156 · function

```
T * AnimationEditorUtils::CreateAnimationAsset(UObject * SkeletonOrSkeletalMesh,const FString & AssetPath,const FString & InPrefix)
```

AST · строки 156–191

```
158 Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
159 Объявляет — USkeleton* Skeleton = Cast<USkeleton>(SkeletonOrSkeletalMesh);
160 Если (Skeleton == nullptr)
162   Записывает в SkeletalMesh значение CastChecked<USkeletalMesh>(SkeletonOrSkeletalMesh)
163   Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
166 Если (Skeleton)
168   Объявляет — FString Name;
169   Объявляет — FString PackageName;
171   Вызывает CreateUniqueAssetName(AssetPath, InPrefix, PackageName, Name)
174   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
175   Объявляет — T* NewAsset = Cast<T>(AssetToolsModule.Get().CreateAsset(Name, FPackageName::GetLongPackagePath(PackageName), T::StaticClass(), NULL));
177   Если (NewAsset)
179     Вызывает NewAsset->SetSkeleton(Skeleton)
180     Если (SkeletalMesh)
182       Вызывает NewAsset->SetPreviewMesh(SkeletalMesh)
184     Вызывает NewAsset->MarkPackageDirty()
187   Возвращает NewAsset
190 Возвращает nullptr
```

<a id="sym-1136421"></a>

## AnimationEditorUtils::RegenerateSubGraphArrays

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 194 · prototype

```
void AnimationEditorUtils::RegenerateSubGraphArrays(UAnimBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116386)

Комментарий исходника

```
The following functions are used to fix subgraph arrays for assets
```

<a id="sym-1136422"></a>

## AnimationEditorUtils::RegenerateGraphSubGraphs

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 195 · prototype

```
void AnimationEditorUtils::RegenerateGraphSubGraphs(UAnimBlueprint * OwningBlueprint,UEdGraph * GraphToFix)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116387)

<a id="sym-1136423"></a>

## AnimationEditorUtils::RemoveDuplicateSubGraphs

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 196 · prototype

```
void AnimationEditorUtils::RemoveDuplicateSubGraphs(UEdGraph * GraphToClean)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116388)

<a id="sym-1136424"></a>

## AnimationEditorUtils::FindChildGraphsFromNodes

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 197 · prototype

```
void AnimationEditorUtils::FindChildGraphsFromNodes(UEdGraph * GraphToSearch,TArray<UEdGraph * > & ChildGraphs)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116389)

<a id="sym-1136425"></a>

## AnimationEditorUtils::IsAnimGraph

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 200 · prototype

```
bool AnimationEditorUtils::IsAnimGraph(UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116385)

Комментарий исходника

```
Is the supplied UEdGraph an Animation Graph
```

<a id="sym-1136426"></a>

## AnimationEditorUtils::GetPoseWatchNodeLinkID

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 202 · prototype

```
int32 AnimationEditorUtils::GetPoseWatchNodeLinkID(UPoseWatch * PoseWatch,OUT UAnimBlueprintGeneratedClass * & AnimBPGenClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136427"></a>

## AnimationEditorUtils::SetPoseWatch

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 203 · prototype

```
void AnimationEditorUtils::SetPoseWatch(UPoseWatch * PoseWatch,UAnimBlueprint * AnimBlueprintIfKnown=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116390)

<a id="sym-1136428"></a>

## AnimationEditorUtils::FindPoseWatchForNode

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 204 · prototype

```
UPoseWatch * AnimationEditorUtils::FindPoseWatchForNode(const UEdGraphNode * Node,UAnimBlueprint * AnimBlueprintIfKnown=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116392)

<a id="sym-1136429"></a>

## AnimationEditorUtils::MakePoseWatchForNode

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 205 · prototype

```
UPoseWatch * AnimationEditorUtils::MakePoseWatchForNode(UAnimBlueprint * AnimBlueprint,UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116393)

<a id="sym-1136430"></a>

## AnimationEditorUtils::RemovePoseWatch

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 206 · prototype

```
void AnimationEditorUtils::RemovePoseWatch(UPoseWatch * PoseWatch,UAnimBlueprint * AnimBlueprintIfKnown=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116394)

<a id="sym-1136431"></a>

## AnimationEditorUtils::RemovePoseWatchFromNode

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 207 · prototype

```
void AnimationEditorUtils::RemovePoseWatchFromNode(UEdGraphNode * Node,UAnimBlueprint * AnimBlueprint)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116395)

<a id="sym-1136432"></a>

## AnimationEditorUtils::RemovePoseWatchesFromGraph

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 208 · prototype

```
void AnimationEditorUtils::RemovePoseWatchesFromGraph(UAnimBlueprint * AnimBlueprint,class UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116391)

<a id="sym-1136433"></a>

## AnimationEditorUtils::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 211 · prototype

```
AnimationEditorUtils::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPoseWatchesChanged,UAnimBlueprint *,UEdGraphNode *)
```

Явное объявление · строки 211–211

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPoseWatchesChanged,UAnimBlueprint *,UEdGraphNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1136434"></a>

## AnimationEditorUtils::OnPoseWatchesChanged

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 212 · prototype

```
FOnPoseWatchesChanged & AnimationEditorUtils::OnPoseWatchesChanged()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116396)

<a id="sym-1136435"></a>

## AnimationEditorUtils::SetupDebugLinkedAnimInstances

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 214 · prototype

```
void AnimationEditorUtils::SetupDebugLinkedAnimInstances(UAnimBlueprint * InAnimBlueprint,UObject * InRootObjectBeingDebugged)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116398)

<a id="sym-1136436"></a>

## AnimationEditorUtils::ExecuteNewAnimAsset

Source/Editor/UnrealEd/Public/AnimationEditorUtils.h, строка 219 · function

```
void AnimationEditorUtils::ExecuteNewAnimAsset(TArray<TSoftObjectPtr<UObject>> SkeletonsOrSkeletalMeshes,const FString InSuffix,FAnimAssetCreated AssetCreated,bool bInContentBrowser,bool bAllowReplaceExisting)
```

AST · строки 219–277

```
221 Если (bInContentBrowser && SkeletonsOrSkeletalMeshes.Num() == 1)
223   Объявляет — USkeletalMesh* SkeletalMesh = nullptr;
224   Объявляет — USkeleton* Skeleton = Cast<USkeleton>(SkeletonsOrSkeletalMeshes[0].LoadSynchronous());
225   Если (Skeleton == nullptr)
227     Записывает в SkeletalMesh значение CastChecked<USkeletalMesh>(SkeletonsOrSkeletalMeshes[0].LoadSynchronous())
228     Записывает в Skeleton значение SkeletalMesh->GetSkeleton()
231   Если (Skeleton)
234     Объявляет — FString Name;
235     Объявляет — FString PackageName;
236     Вызывает CreateUniqueAssetName(Skeleton->GetOutermost()->GetName(), InSuffix, PackageName, Name)
238     Объявляет — TFactory* Factory = NewObject<TFactory>();
239     Записывает в Factory->TargetSkeleton значение Skeleton
240     Записывает в Factory->PreviewSkeletalMesh значение SkeletalMesh
242     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
243     Вызывает ContentBrowserModule.Get().CreateNewAsset(Name, FPackageName::GetLongPackagePath(PackageName), T::StaticClass(), Factory)
245     Если (AssetCreated.IsBound())
249       Объявляет — UObject* Parent = FindPackage(NULL, *PackageName);
250       Объявляет — UObject* NewAsset = FindObject<UObject>(Parent, *Name, EFindObjectFlags::None);
251       Если (NewAsset)
253         Объявляет — TArray<UObject*> NewAssets;
254         Вызывает NewAssets.Add(NewAsset)
255         Если (!AssetCreated.Execute(NewAssets))
258           Перебор — for (UObject* ObjectToDelete : NewAssets)
260             Вызывает ObjectToDelete->ClearFlags(RF_Standalone | RF_Public)
261             Вызывает ObjectToDelete->RemoveFromRoot()
262             Вызывает ObjectToDelete->MarkAsGarbage()
264           Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
270 Иначе
272   Объявляет — UObject* NameBaseObject = nullptr;
273   Объявляет — const bool bDoNotShowNameDialog = false;
275   Вызывает CreateAnimationAssets(SkeletonsOrSkeletalMeshes, T::StaticClass(), InSuffix, AssetCreated, NameBaseObject, bDoNotShowNameDialog, bAllowReplaceExisting)
```

<a id="sym-1136437"></a>

## ApexClothingUtils::RemoveAssetFromSkeletalMesh

Source/Editor/UnrealEd/Public/ApexClothingUtils.h, строка 18 · prototype

```
void ApexClothingUtils::RemoveAssetFromSkeletalMesh(USkeletalMesh * SkelMesh,uint32 AssetIndex,bool bReleaseAsset=true,bool bRecreateSkelMeshComponent=false)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116402)

<a id="sym-1136438"></a>

## UAssetDefinitionDefault::OpenAssets

Source/Editor/UnrealEd/Public/AssetDefinitionDefault.h, строка 17 · prototype

```
EAssetCommandResult UAssetDefinitionDefault::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116415)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-1136439"></a>

## UAssetDefinitionDefault::PerformAssetDiff

Source/Editor/UnrealEd/Public/AssetDefinitionDefault.h, строка 18 · prototype

```
EAssetCommandResult UAssetDefinitionDefault::PerformAssetDiff(const FAssetDiffArgs & DiffArgs) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116416)

<a id="sym-1136440"></a>

## UE::Editor::FindOrCreateThumbnailInfo

Source/Editor/UnrealEd/Public/AssetDefinitionDefault.h, строка 35 · prototype

```
UThumbnailInfo * UE::Editor::FindOrCreateThumbnailInfo(UObject * AssetObject,TSubclassOf<UThumbnailInfo> ThumbnailClass)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116417)

Комментарий исходника

```
This function will find or set a new thumbnail info on the object if it either does not exist or the types don't
match.  This function has some requirements, such as the property MUST minimally exist as such,

UPROPERTY(Instanced)
TObjectPtr<class UThumbnailInfo> ThumbnailInfo;

If your class needs the thumbnail to be set using a Setter/Getter, that's ok, you can have 
Getter=GetThumbnailInfo, Setter=SetThumbnailInfo, in the UProperty declaration to take advantage of native
setters and getters.
```

<a id="sym-1136441"></a>

## UE::Editor::TrySetExistingThumbnailInfo

Source/Editor/UnrealEd/Public/AssetDefinitionDefault.h, строка 38 · prototype

```
bool UE::Editor::TrySetExistingThumbnailInfo(UObject * InAssetObject,UThumbnailInfo * InThumbnailInfo)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116418)

<a id="sym-1136442"></a>

## UE::Editor::FindOrCreateThumbnailInfo

Source/Editor/UnrealEd/Public/AssetDefinitionDefault.h, строка 41 · function

```
ThumbnailClass * UE::Editor::FindOrCreateThumbnailInfo(UObject * AssetObject)
```

AST · строки 41–44

```
43 Возвращает Cast<ThumbnailClass>(FindOrCreateThumbnailInfo(AssetObject, ThumbnailClass::StaticClass()))
```

<a id="sym-1136443"></a>

## FPendingDelete::FPendingDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 16 · prototype

```
FPendingDelete::FPendingDelete(UObject * InObject)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116444)

<a id="sym-1136444"></a>

## FPendingDelete::CheckForReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 19 · prototype

```
void FPendingDelete::CheckForReferences()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116447)

Комментарий исходника

```
Checks for references on disk and in memory for this object filling out all information.
```

<a id="sym-1136445"></a>

## FPendingDelete::GetObject

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 22 · function

```
UObject * FPendingDelete::GetObject()
```

AST · строки 22–22

```
22 Возвращает Object
```

<a id="sym-1136446"></a>

## FPendingDelete::IsObjectContained

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 25 · prototype

```
bool FPendingDelete::IsObjectContained(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116445)

Комментарий исходника

```
Checks if the object is contained in the pending delete object hierarchy
```

<a id="sym-1136447"></a>

## FPendingDelete::IsAssetContained

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 28 · prototype

```
bool FPendingDelete::IsAssetContained(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116446)

Комментарий исходника

```
Checks if the package is contained in the asset package being deleted
```

<a id="sym-1136448"></a>

## FPendingDelete::IsReferencedInMemoryByNonUndo

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 31 · function

```
bool FPendingDelete::IsReferencedInMemoryByNonUndo() const
```

AST · строки 31–31

```
31 Возвращает bIsReferencedInMemoryByNonUndo
```

<a id="sym-1136449"></a>

## FPendingDelete::IsReferencedInMemoryByUndo

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 34 · function

```
bool FPendingDelete::IsReferencedInMemoryByUndo() const
```

AST · строки 34–34

```
34 Возвращает bIsReferencedInMemoryByUndo
```

<a id="sym-1136450"></a>

## FPendingDelete::IsInternal

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 37 · function

```
bool FPendingDelete::IsInternal() const
```

AST · строки 37–37

```
37 Возвращает bIsInternal
```

<a id="sym-1136451"></a>

## FPendingDelete::IsInternal

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 40 · function

```
void FPendingDelete::IsInternal(bool Value)
```

Выполняет присваивание bIsInternal из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в bIsInternal значение Value
```

<a id="sym-1136452"></a>

## FPendingDelete::operator ==

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 43 · prototype

```
bool FPendingDelete::operator ==(const FPendingDelete & Other) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116448)

Комментарий исходника

```
Support comparing for unique insertions
```

<a id="sym-1136453"></a>

## FAssetDeleteModel::FAssetDeleteModel

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 106 · prototype

```
FAssetDeleteModel::FAssetDeleteModel(const TArray<UObject * > & InObjectsToDelete)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116419)

Комментарий исходника

```
Constructor
```

<a id="sym-1136454"></a>

## FAssetDeleteModel::~FAssetDeleteModel

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 109 · prototype

```
FAssetDeleteModel::~FAssetDeleteModel()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116420)

Комментарий исходника

```
Destructor
```

<a id="sym-1136455"></a>

## FAssetDeleteModel::AddObjectToDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 112 · prototype

```
void FAssetDeleteModel::AddObjectToDelete(UObject * InObject)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116421)

Комментарий исходника

```
Add an object to the list of pending deleted assets, this will invalidate the scanning state.
```

<a id="sym-1136456"></a>

## FAssetDeleteModel::GetPendingDeletedAssets

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 115 · function

```
const TArray<TSharedPtr<FPendingDelete>> * FAssetDeleteModel::GetPendingDeletedAssets() const
```

Применяет унарный оператор & к PendingDeletes и возвращает результат.

AST · строки 115–115

```
115 Возвращает &PendingDeletes
```

<a id="sym-1136457"></a>

## FAssetDeleteModel::GetPendingDeletedSourceFileCounts

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 118 · function

```
const TMap<FString,int32> & FAssetDeleteModel::GetPendingDeletedSourceFileCounts() const
```

Границы Ctags · строки 118–118

```
118 Возвращает SourceFileToAssetCount
```

<a id="sym-1136458"></a>

## FAssetDeleteModel::GetState

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 121 · function

```
EState FAssetDeleteModel::GetState() const
```

AST · строки 121–121

```
121 Возвращает State
```

<a id="sym-1136459"></a>

## FAssetDeleteModel::GetAssetReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 124 · function

```
const TSet<FName> & FAssetDeleteModel::GetAssetReferences() const
```

Границы Ctags · строки 124–124

```
124 Возвращает OnDiskReferences
```

<a id="sym-1136460"></a>

## FAssetDeleteModel::Tick

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 127 · prototype

```
void FAssetDeleteModel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116424)

Комментарий исходника

```
Ticks the delete model which does a little work before returning so that we don't completely block when deleting a lot of things.
```

<a id="sym-1136461"></a>

## FAssetDeleteModel::IsObjectInPendingDeletes

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 130 · prototype

```
bool FAssetDeleteModel::IsObjectInPendingDeletes(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116437)

Комментарий исходника

```
Returns true if the object is one of the pending deleted assets.
```

<a id="sym-1136462"></a>

## FAssetDeleteModel::IsAssetInPendingDeletes

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 133 · prototype

```
bool FAssetDeleteModel::IsAssetInPendingDeletes(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116438)

Комментарий исходника

```
Returns true if the package is one of the pending deleted assets.
```

<a id="sym-1136463"></a>

## FAssetDeleteModel::DeleteSourceContentFiles

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 136 · prototype

```
void FAssetDeleteModel::DeleteSourceContentFiles()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116428)

Комментарий исходника

```
Deletes any source content files referenced by the assets
```

<a id="sym-1136464"></a>

## FAssetDeleteModel::CanDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 139 · prototype

```
bool FAssetDeleteModel::CanDelete() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116429)

Комментарий исходника

```
Returns true if it is valid to delete the current objects with no problems.
```

<a id="sym-1136465"></a>

## FAssetDeleteModel::DoDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 142 · prototype

```
bool FAssetDeleteModel::DoDelete()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116430)

Комментарий исходника

```
Performs the delete if it's possible.
```

<a id="sym-1136466"></a>

## FAssetDeleteModel::CanForceDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 145 · prototype

```
bool FAssetDeleteModel::CanForceDelete() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116431)

Комментарий исходника

```
Returns true if it is valid to force the delete of the current assets.
```

<a id="sym-1136467"></a>

## FAssetDeleteModel::DoForceDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 148 · prototype

```
bool FAssetDeleteModel::DoForceDelete()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116432)

Комментарий исходника

```
Performs a force delete on the pending deleted assets if possible.
```

<a id="sym-1136468"></a>

## FAssetDeleteModel::CanReplaceReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 151 · prototype

```
bool FAssetDeleteModel::CanReplaceReferences() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116434)

Комментарий исходника

```
Returns true if it's valid to replace the references of the pending deleted objects.
```

<a id="sym-1136469"></a>

## FAssetDeleteModel::CanReplaceReferencesWith

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 154 · prototype

```
bool FAssetDeleteModel::CanReplaceReferencesWith(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116435)

Комментарий исходника

```
Returns true if it is valid to force the delete of the current assets with the provided asset.
```

<a id="sym-1136470"></a>

## FAssetDeleteModel::DoReplaceReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 157 · prototype

```
bool FAssetDeleteModel::DoReplaceReferences(const FAssetData & ReplaceReferencesWith)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116436)

Комментарий исходника

```
Performs the replace references action if possible with the provided asset.
```

<a id="sym-1136471"></a>

## FAssetDeleteModel::GetProgress

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 160 · prototype

```
float FAssetDeleteModel::GetProgress() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116439)

Комментарий исходника

```
Gets the 0..1 progress of the scanning.
```

<a id="sym-1136472"></a>

## FAssetDeleteModel::GetProgressText

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 163 · prototype

```
FText FAssetDeleteModel::GetProgressText() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116440)

Комментарий исходника

```
Gets the current text to display for the current progress of the scanning.
```

<a id="sym-1136473"></a>

## FAssetDeleteModel::IsAnythingReferencedInMemoryByNonUndo

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 166 · function

```
bool FAssetDeleteModel::IsAnythingReferencedInMemoryByNonUndo() const
```

AST · строки 166–166

```
166 Возвращает bIsAnythingReferencedInMemoryByNonUndo
```

<a id="sym-1136474"></a>

## FAssetDeleteModel::IsAnythingReferencedInMemoryByUndo

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 169 · function

```
bool FAssetDeleteModel::IsAnythingReferencedInMemoryByUndo() const
```

AST · строки 169–169

```
169 Возвращает bIsAnythingReferencedInMemoryByUndo
```

<a id="sym-1136475"></a>

## FAssetDeleteModel::HasAnySourceContentFilesToDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 172 · prototype

```
bool FAssetDeleteModel::HasAnySourceContentFilesToDelete() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116427)

Комментарий исходника

```
Check whether we have any source files residing under monitored, mounted paths to delete
```

<a id="sym-1136476"></a>

## FAssetDeleteModel::GoToNextReferenceInLevel

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 175 · prototype

```
bool FAssetDeleteModel::GoToNextReferenceInLevel() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116441)

Комментарий исходника

```
Goes to the next actor in the loaded level if it is available
```

<a id="sym-1136477"></a>

## FAssetDeleteModel::GetDeletedObjectCount

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 178 · prototype

```
int32 FAssetDeleteModel::GetDeletedObjectCount() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116442)

Комментарий исходника

```
Gets the number of objects successfully deleted.
```

<a id="sym-1136478"></a>

## FAssetDeleteModel::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 181 · prototype

```
FAssetDeleteModel::DECLARE_EVENT_OneParam(FAssetDeleteModel,FOnStateChanged,EState)
```

Явное объявление · строки 181–181

```
Объявляет событие. Аргументы объявления — (FAssetDeleteModel,FOnStateChanged,EState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1136479"></a>

## FAssetDeleteModel::OnStateChanged

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 182 · function

```
FOnStateChanged & FAssetDeleteModel::OnStateChanged()
```

Границы Ctags · строки 182–185

```
184 Возвращает StateChanged
```

<a id="sym-1136480"></a>

## FAssetDeleteModel::PrepareToDelete

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 188 · prototype

```
void FAssetDeleteModel::PrepareToDelete(UObject * InObject)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116443)

<a id="sym-1136481"></a>

## FAssetDeleteModel::SetState

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 191 · prototype

```
void FAssetDeleteModel::SetState(EState NewState)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116423)

Комментарий исходника

```
Sets the current state of the model.
```

<a id="sym-1136482"></a>

## FAssetDeleteModel::ComputeCanReplaceReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 194 · prototype

```
bool FAssetDeleteModel::ComputeCanReplaceReferences()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116433)

Комментарий исходника

```
Computes the value that should be used for CanReplaceReferences
```

<a id="sym-1136483"></a>

## FAssetDeleteModel::DiscoverSourceFileReferences

Source/Editor/UnrealEd/Public/AssetDeleteModel.h, строка 197 · prototype

```
void FAssetDeleteModel::DiscoverSourceFileReferences(FPendingDelete & PendingDelete)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116425)

Комментарий исходника

```
Discover source file references for the specified object
```

<a id="sym-1136484"></a>

## FAssetEditorModeManager::FAssetEditorModeManager

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 17 · prototype

```
FAssetEditorModeManager::FAssetEditorModeManager()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116449)

<a id="sym-1136485"></a>

## FAssetEditorModeManager::GetSelectedActors

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 21 · prototype

```
USelection * FAssetEditorModeManager::GetSelectedActors() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116451)

Комментарий исходника

```
FEditorModeTools interface
```

<a id="sym-1136486"></a>

## FAssetEditorModeManager::GetSelectedObjects

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 22 · prototype

```
USelection * FAssetEditorModeManager::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116452)

<a id="sym-1136487"></a>

## FAssetEditorModeManager::GetSelectedComponents

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 23 · prototype

```
USelection * FAssetEditorModeManager::GetSelectedComponents() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116453)

<a id="sym-1136488"></a>

## FAssetEditorModeManager::GetWorld

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 24 · prototype

```
UWorld * FAssetEditorModeManager::GetWorld() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116454)

<a id="sym-1136489"></a>

## FAssetEditorModeManager::SetPreviewScene

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 27 · prototype

```
void FAssetEditorModeManager::SetPreviewScene(FPreviewScene * NewPreviewScene)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116455)

<a id="sym-1136490"></a>

## FAssetEditorModeManager::GetPreviewScene

Source/Editor/UnrealEd/Public/AssetEditorModeManager.h, строка 28 · prototype

```
FPreviewScene * FAssetEditorModeManager::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116456)

<a id="sym-1136491"></a>

## FAssetEditorViewportConstructionArgs::FAssetEditorViewportConstructionArgs

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 28 · function

```
FAssetEditorViewportConstructionArgs::FAssetEditorViewportConstructionArgs()
```

AST · строки 28–31

```
29 Инициализирует — : ViewportType(LVT_Perspective) , bRealtime(false)
31 Пустое тело функции.
```

<a id="sym-1136492"></a>

## SAssetEditorViewportsOverlay::SLATE_BEGIN_ARGS

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 73 · function

```
SAssetEditorViewportsOverlay::SLATE_BEGIN_ARGS(SAssetEditorViewportsOverlay)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1136493"></a>

## SAssetEditorViewportsOverlay::SLATE_DEFAULT_SLOT

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 74 · prototype

```
SAssetEditorViewportsOverlay::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-1136494"></a>

## SAssetEditorViewportsOverlay::SAssetEditorViewportsOverlay

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 81 · function

```
SAssetEditorViewportsOverlay::SAssetEditorViewportsOverlay()
```

AST · строки 81–83

```
82 Инициализирует — : CachedSize(FVector2D::ZeroVector)
83 Пустое тело функции.
```

<a id="sym-1136495"></a>

## SAssetEditorViewportsOverlay::Tick

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 86 · prototype

```
void SAssetEditorViewportsOverlay::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116458)

Комментарий исходника

```
Overridden from SWidget
```

<a id="sym-1136496"></a>

## SAssetEditorViewportsOverlay::AddSlot

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 89 · prototype

```
SOverlay::FScopedWidgetSlotArguments SAssetEditorViewportsOverlay::AddSlot()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116459)

Комментарий исходника

```
Wraps SOverlay::AddSlot()
```

<a id="sym-1136497"></a>

## SAssetEditorViewportsOverlay::RemoveSlot

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 92 · prototype

```
void SAssetEditorViewportsOverlay::RemoveSlot()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116460)

Комментарий исходника

```
Wraps SOverlay::RemoveSlot()
```

<a id="sym-1136498"></a>

## SAssetEditorViewportsOverlay::GetCachedSize

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 99 · prototype

```
const FVector2D & SAssetEditorViewportsOverlay::GetCachedSize() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116461)

Комментарий исходника

```
Returns the cached size of this viewport overlay

@return	The size that was cached
```

<a id="sym-1136499"></a>

## SAssetEditorViewportsOverlay::GetViewportTab

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 102 · prototype

```
TSharedPtr<FViewportTabContent> SAssetEditorViewportsOverlay::GetViewportTab() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116462)

Комментарий исходника

```
Gets the  Viewport Tab that created this overlay
```

<a id="sym-1136500"></a>

## FAssetEditorViewportPaneLayout::~FAssetEditorViewportPaneLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 119 · prototype

```
FAssetEditorViewportPaneLayout::~FAssetEditorViewportPaneLayout()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136501"></a>

## FAssetEditorViewportPaneLayout::MakeViewportLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 127 · prototype

```
TSharedRef<SWidget> FAssetEditorViewportPaneLayout::MakeViewportLayout(TSharedPtr<FAssetEditorViewportLayout> InParentLayout,const FString & LayoutString)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136502"></a>

## FAssetEditorViewportPaneLayout::GetLayoutTypeName

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 133 · prototype

```
const FName & FAssetEditorViewportPaneLayout::GetLayoutTypeName() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136503"></a>

## FAssetEditorViewportPaneLayout::LoadConfig

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 135 · prototype

```
void FAssetEditorViewportPaneLayout::LoadConfig(const FString & LayoutString,TFunction<void (const FString &,const FName)> LoadAdditionalLayoutInfoCallback=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116463)

<a id="sym-1136504"></a>

## FAssetEditorViewportPaneLayout::SaveConfig

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 137 · prototype

```
void FAssetEditorViewportPaneLayout::SaveConfig(const FString & LayoutString,TFunction<void (const FString &)> SaveAdditionalLayoutInfoCallback=nullptr) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116464)

<a id="sym-1136505"></a>

## FAssetEditorViewportPaneLayout::ReplaceWidget

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 139 · prototype

```
void FAssetEditorViewportPaneLayout::ReplaceWidget(TSharedRef<SWidget> OriginalWidget,TSharedRef<SWidget> ReplacementWidget)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136506"></a>

## FAssetEditorViewportPaneLayout::GetTypeSpecificLayoutString

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 142 · prototype

```
FString FAssetEditorViewportPaneLayout::GetTypeSpecificLayoutString(const FString & LayoutString) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116465)

<a id="sym-1136507"></a>

## FAssetEditorViewportPaneLayout::SaveLayoutString

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 143 · function

```
void FAssetEditorViewportPaneLayout::SaveLayoutString(const FString & LayoutString) const
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1136508"></a>

## FAssetEditorViewportPaneLayout::LoadLayoutString

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 144 · function

```
void FAssetEditorViewportPaneLayout::LoadLayoutString(const FString & LayoutString)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1136509"></a>

## FAssetEditorViewportLayout::FAssetEditorViewportLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 159 · prototype

```
FAssetEditorViewportLayout::FAssetEditorViewportLayout()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116466)

Комментарий исходника

```
Constructor
```

<a id="sym-1136510"></a>

## FAssetEditorViewportLayout::~FAssetEditorViewportLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 164 · prototype

```
FAssetEditorViewportLayout::~FAssetEditorViewportLayout()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116467)

Комментарий исходника

```
Destructor
```

<a id="sym-1136511"></a>

## FAssetEditorViewportLayout::FactoryViewport

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 167 · prototype

```
TSharedRef<SWidget> FAssetEditorViewportLayout::FactoryViewport(FName InTypeName,const FAssetEditorViewportConstructionArgs & ConstructionArgs)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116468)

Комментарий исходника

```
Create an instance of a custom viewport from the specified viewport type name
```

<a id="sym-1136512"></a>

## FAssetEditorViewportLayout::Tick

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 170 · function

```
void FAssetEditorViewportLayout::Tick(float DeltaTime)
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1136513"></a>

## FAssetEditorViewportLayout::IsTickable

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 171 · function

```
bool FAssetEditorViewportLayout::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 171–171

```
171 Возвращает false
```

<a id="sym-1136514"></a>

## FAssetEditorViewportLayout::GetStatId

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 172 · function

```
TStatId FAssetEditorViewportLayout::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает TStatId()
```

<a id="sym-1136515"></a>

## FAssetEditorViewportLayout::FactoryPaneConfigurationFromTypeName

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 174 · prototype

```
void FAssetEditorViewportLayout::FactoryPaneConfigurationFromTypeName(const FName & InLayoutConfigTypeName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116469)

<a id="sym-1136516"></a>

## FAssetEditorViewportLayout::GetActivePaneConfigurationTypeName

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 175 · prototype

```
const FName FAssetEditorViewportLayout::GetActivePaneConfigurationTypeName() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116470)

<a id="sym-1136517"></a>

## FAssetEditorViewportLayout::BuildViewportLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 184 · prototype

```
TSharedRef<SWidget> FAssetEditorViewportLayout::BuildViewportLayout(TSharedPtr<SDockTab> InParentDockTab,TSharedPtr<FEditorViewportTabContent> InParentTab,const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116471)

Комментарий исходника

```
Builds a viewport layout and returns the widget containing the layout

@param InParentDockTab		The parent dock tab widget of this viewport configuration
@param InParentTab			The parent tab object
@param LayoutString			The layout string loaded from file to custom build the layout with
```

<a id="sym-1136518"></a>

## FAssetEditorViewportLayout::GetParentTabContent

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 187 · function

```
TWeakPtr<FEditorViewportTabContent> FAssetEditorViewportLayout::GetParentTabContent() const
```

AST · строки 187–187

```
187 Возвращает ParentTabContent
```

<a id="sym-1136519"></a>

## FAssetEditorViewportLayout::MakeViewportLayout

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 196 · prototype

```
TSharedRef<SWidget> FAssetEditorViewportLayout::MakeViewportLayout(const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116472)

Комментарий исходника

```
Sets up the layout based on the specific layout configuration implementation.

@param LayoutString		The layout string loaded from a file.
@return The base widget representing the layout.  This is commonly a splitter.
```

<a id="sym-1136520"></a>

## FAssetEditorViewportLayout::LoadConfig

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 198 · prototype

```
void FAssetEditorViewportLayout::LoadConfig(const FString & LayoutString)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116473)

<a id="sym-1136521"></a>

## FAssetEditorViewportLayout::SaveConfig

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 199 · prototype

```
void FAssetEditorViewportLayout::SaveConfig(const FString & LayoutString) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116474)

<a id="sym-1136522"></a>

## FAssetEditorViewportLayout::OnGetNonMaximizedVisibility

Source/Editor/UnrealEd/Public/AssetEditorViewportLayout.h, строка 208 · prototype

```
EVisibility FAssetEditorViewportLayout::OnGetNonMaximizedVisibility() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116475)

Комментарий исходника

```
Delegate called to get the visibility of the non-maximized viewports
The non-maximized viewports are not visible if there is a maximized viewport on top of them

@param EVisibility::Visible when visible, EVisibility::Collapsed otherwise
```

<a id="sym-1136523"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/AssetImportTask.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetImportTask,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1136524"></a>

## UAssetImportTask::UAssetImportTask

Source/Editor/UnrealEd/Public/AssetImportTask.h, строка 30 · prototype

```
UAssetImportTask::UAssetImportTask()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116489)

<a id="sym-1136525"></a>

## UAssetImportTask::GetObjects

Source/Editor/UnrealEd/Public/AssetImportTask.h, строка 82 · prototype

```
const TArray<UObject * > & UAssetImportTask::GetObjects() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116490)

Комментарий исходника

```
Get the list of imported objects.
Note that if the import was asynchronous, this will block until the results are ready.
To test whether asynchronous results are ready or not, use IsAsyncImportComplete().
```

<a id="sym-1136526"></a>

## UAssetImportTask::IsAsyncImportComplete

Source/Editor/UnrealEd/Public/AssetImportTask.h, строка 89 · prototype

```
bool UAssetImportTask::IsAsyncImportComplete() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116491)

Комментарий исходника

```
Query whether this asynchronous import task is complete, and the results are ready to read.
This will always return true in the case of a blocking import.
```

<a id="sym-1136527"></a>

## FAssetNotifications::SkeletonNeedsToBeSaved

Source/Editor/UnrealEd/Public/AssetNotifications.h, строка 11 · prototype

```
void FAssetNotifications::SkeletonNeedsToBeSaved(const class USkeleton * Skeleton)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116492)

Комментарий исходника

```
Inform about change in skeleton asset that requires saving
```

<a id="sym-1136528"></a>

## FAssetNotifications::CannotEditCookedAsset

Source/Editor/UnrealEd/Public/AssetNotifications.h, строка 12 · prototype

```
void FAssetNotifications::CannotEditCookedAsset(const class UObject * Asset)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116493)

<a id="sym-1136529"></a>

## FPendingPrivateAsset::FPendingPrivateAsset

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 13 · prototype

```
FPendingPrivateAsset::FPendingPrivateAsset(UObject * InObject,const EAssetAccessSpecifier InTargetAssetAccessSpecifier,UPackage * InOwningPackage=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116494)

<a id="sym-1136530"></a>

## FPendingPrivateAsset::IsReferenceIllegal

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 16 · prototype

```
bool FPendingPrivateAsset::IsReferenceIllegal(const FName & InReference)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116495)

Комментарий исходника

```
Checks if a given reference does not share the same mount point as the object. Which would be illegal if the object is made private
```

<a id="sym-1136531"></a>

## FPendingPrivateAsset::CheckForIllegalReferences

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 19 · prototype

```
void FPendingPrivateAsset::CheckForIllegalReferences()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116496)

Комментарий исходника

```
Checks for and records references on disk and in memory for this object that would be considered illegal if the object became private
```

<a id="sym-1136532"></a>

## FPendingPrivateAsset::GetObject

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 22 · function

```
UObject * FPendingPrivateAsset::GetObject()
```

AST · строки 22–22

```
22 Возвращает Object
```

<a id="sym-1136533"></a>

## FPendingPrivateAsset::GetOwningPackage

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 25 · function

```
UPackage * FPendingPrivateAsset::GetOwningPackage()
```

AST · строки 25–25

```
25 Возвращает OwningPackage
```

<a id="sym-1136534"></a>

## FPendingPrivateAsset::IsReferencedInMemoryByNonUndo

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 28 · function

```
bool FPendingPrivateAsset::IsReferencedInMemoryByNonUndo()
```

AST · строки 28–28

```
28 Возвращает bIsReferencedInMemoryByNonUndo
```

<a id="sym-1136535"></a>

## FPendingPrivateAsset::IsReferencedInMemoryByUndo

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 31 · function

```
bool FPendingPrivateAsset::IsReferencedInMemoryByUndo()
```

AST · строки 31–31

```
31 Возвращает bIsReferencedInMemoryByUndo
```

<a id="sym-1136536"></a>

## FPendingPrivateAsset::DoPrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 34 · prototype

```
void FPendingPrivateAsset::DoPrivatize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116500)

Комментарий исходника

```
Performs the privatization action
```

<a id="sym-1136537"></a>

## FAssetPrivatizeModel::FAssetPrivatizeModel

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 80 · prototype

```
FAssetPrivatizeModel::FAssetPrivatizeModel(const TArray<UObject * > & InObjectsToPrivatize,const EAssetAccessSpecifier AssetAccessSpecifier)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116501)

<a id="sym-1136538"></a>

## FAssetPrivatizeModel::AddObjectToPrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 83 · prototype

```
void FAssetPrivatizeModel::AddObjectToPrivatize(UObject * InObject,UPackage * InOwningPackage)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116502)

Комментарий исходника

```
Add an object to the list of pending private assets, this will invalidate the scanning state
```

<a id="sym-1136539"></a>

## FAssetPrivatizeModel::GetPendingPrivateAssets

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 86 · function

```
const TArray<TSharedPtr<FPendingPrivateAsset>> * FAssetPrivatizeModel::GetPendingPrivateAssets() const
```

Применяет унарный оператор & к PendingPrivateAssets и возвращает результат.

AST · строки 86–86

```
86 Возвращает &PendingPrivateAssets
```

<a id="sym-1136540"></a>

## FAssetPrivatizeModel::GetIllegalAssetReferences

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 89 · function

```
const TSet<FName> & FAssetPrivatizeModel::GetIllegalAssetReferences() const
```

Границы Ctags · строки 89–89

```
89 Возвращает IllegalOnDiskReferences
```

<a id="sym-1136541"></a>

## FAssetPrivatizeModel::Tick

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 92 · prototype

```
void FAssetPrivatizeModel::Tick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116512)

Комментарий исходника

```
Ticks the privatize model which does a timeslice of work before returning
```

<a id="sym-1136542"></a>

## FAssetPrivatizeModel::GetState

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 95 · function

```
EState FAssetPrivatizeModel::GetState()
```

AST · строки 95–95

```
95 Возвращает State
```

<a id="sym-1136543"></a>

## FAssetPrivatizeModel::GetProgress

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 98 · prototype

```
float FAssetPrivatizeModel::GetProgress() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116505)

Комментарий исходника

```
Gets the 0..1 progress of the scan
```

<a id="sym-1136544"></a>

## FAssetPrivatizeModel::GetProgressText

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 101 · prototype

```
FText FAssetPrivatizeModel::GetProgressText() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116506)

Комментарий исходника

```
Gets the current text to display for the current progress of the scan
```

<a id="sym-1136545"></a>

## FAssetPrivatizeModel::IsAnythingReferencedInMemoryByNonUndo

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 104 · function

```
bool FAssetPrivatizeModel::IsAnythingReferencedInMemoryByNonUndo() const
```

AST · строки 104–104

```
104 Возвращает bIsAnythingReferencedInMemoryByNonUndo
```

<a id="sym-1136546"></a>

## FAssetPrivatizeModel::IsAnythingReferencedInMemoryByUndo

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 107 · function

```
bool FAssetPrivatizeModel::IsAnythingReferencedInMemoryByUndo() const
```

AST · строки 107–107

```
107 Возвращает bIsAnythingReferencedInMemoryByUndo
```

<a id="sym-1136547"></a>

## FAssetPrivatizeModel::GetObjectsPrivatizedCount

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 110 · function

```
int32 FAssetPrivatizeModel::GetObjectsPrivatizedCount() const
```

AST · строки 110–110

```
110 Возвращает ObjectsPrivatized
```

<a id="sym-1136548"></a>

## FAssetPrivatizeModel::GetTargetAssetAccessSpecifier

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 113 · function

```
EAssetAccessSpecifier FAssetPrivatizeModel::GetTargetAssetAccessSpecifier() const
```

AST · строки 113–113

```
113 Возвращает TargetAssetAccessSpecifier
```

<a id="sym-1136549"></a>

## FAssetPrivatizeModel::CanPrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 116 · prototype

```
bool FAssetPrivatizeModel::CanPrivatize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116507)

Комментарий исходника

```
Returns true if it is valid to mark private the pending objects with no problems (there are no illegal references detected)
```

<a id="sym-1136550"></a>

## FAssetPrivatizeModel::DoPrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 119 · prototype

```
bool FAssetPrivatizeModel::DoPrivatize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116508)

Комментарий исходника

```
Performs the privatization action if possible
```

<a id="sym-1136551"></a>

## FAssetPrivatizeModel::CanForcePrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 122 · prototype

```
bool FAssetPrivatizeModel::CanForcePrivatize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116509)

Комментарий исходника

```
Returns true if we can't cleanly mark the pending objects as private (there are illegal references detected)
```

<a id="sym-1136552"></a>

## FAssetPrivatizeModel::DoForcePrivatize

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 125 · prototype

```
bool FAssetPrivatizeModel::DoForcePrivatize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116510)

Комментарий исходника

```
Marks the pending private objects as private and nulls out all detected illegal references
```

<a id="sym-1136553"></a>

## FAssetPrivatizeModel::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 128 · prototype

```
FAssetPrivatizeModel::DECLARE_EVENT_OneParam(FAssetPrivatizeModel,FOnStateChanged,EState)
```

Явное объявление · строки 128–128

```
Объявляет событие. Аргументы объявления — (FAssetPrivatizeModel,FOnStateChanged,EState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1136554"></a>

## FAssetPrivatizeModel::OnStateChanged

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 129 · function

```
FOnStateChanged & FAssetPrivatizeModel::OnStateChanged()
```

Границы Ctags · строки 129–132

```
131 Возвращает StateChanged
```

<a id="sym-1136555"></a>

## FAssetPrivatizeModel::SetState

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 137 · prototype

```
void FAssetPrivatizeModel::SetState(EState NewState)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116504)

Комментарий исходника

```
Sets the current state of the model
```

<a id="sym-1136556"></a>

## FAssetPrivatizeModel::ScanForReferences

Source/Editor/UnrealEd/Public/AssetPrivatizeModel.h, строка 140 · prototype

```
void FAssetPrivatizeModel::ScanForReferences()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116511)

Комментарий исходника

```
Helper that does the reference detection during scanning
```

<a id="sym-1136557"></a>

## AssetMarshalDefs::FormatName

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 23 · function

```
const TCHAR * AssetMarshalDefs::FormatName()
```

Возвращает результат TEXT с аргументами "UnrealEd/Assets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает TEXT("UnrealEd/Assets")
```

<a id="sym-1136558"></a>

## AssetUtil::ExtractAssetDataFromDrag

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 29 · prototype

```
TArray<FAssetData> AssetUtil::ExtractAssetDataFromDrag(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116529)

Комментарий исходника

```
Extract the names of the assets which are being dragged
```

<a id="sym-1136559"></a>

## AssetUtil::ExtractAssetDataFromDrag

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 31 · prototype

```
TArray<FAssetData> AssetUtil::ExtractAssetDataFromDrag(const TSharedPtr<const FDragDropOperation> & Operation)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116530)

<a id="sym-1136560"></a>

## AssetUtil::GetObjects

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 39 · prototype

```
TArray<UObject * > AssetUtil::GetObjects(const TArray<FString> & AssetNames,bool * bAllWereLoaded=NULL)
```

Комментарий исходника

```
Given an array of asset names, loads the assets into an array of objects

@param AssetNames		(In) Array of Asset names to get UObjects for
@param bAllWereLoaded	(Out) Optional param which indicates if all assets were loaded
```

<a id="sym-1136561"></a>

## AssetUtil::GetObject

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 42 · prototype

```
UObject * AssetUtil::GetObject(const FString & AssetName)
```

Комментарий исходника

```
Given an asset name, finds the object for the asset
```

<a id="sym-1136562"></a>

## AssetUtil::CanHandleAssetDrag

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 45 · prototype

```
FReply AssetUtil::CanHandleAssetDrag(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116531)

Комментарий исходника

```
Does drag event contain any asset types which have components that support drag/drop?
```

<a id="sym-1136563"></a>

## FSelectedActorInfo::FSelectedActorInfo

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 120 · function

```
FSelectedActorInfo::FSelectedActorInfo()
```

AST · строки 120–154

```
121 Инициализирует — : SelectionClass(NULL) , SharedLevel(NULL) , SharedWorld(NULL) , NumSelected(0) , NumNavPoints(0) , NumSelectedUngroupedActors(0) , NumSimulationChanges(0) , bHaveAttachedActor(false) , bAllSelectedActorsOfSameType(true) , bAllSelectedAreBrushes(false) , bHaveSelectedLockedGroup(false) , bHaveSelectedUnlockedGroup(false) , bHaveSelectedSubGroup(false) , bSelectedActorsBelongToSameLevel(true) , bAllSelectedActorsBelongToCurrentLevel(true) , bAllSelectedActorsBelongToSameWorld(true) , bAllSelectedStaticMeshesHaveCollisionModels(true) , bHaveBrush(false) , bHaveBSPBrush(false) , bHaveVolume(false) , bHaveBuilderBrush(false) , bHaveStaticMeshComponent(false) , bHaveStaticMesh(false) , bHaveLight(false) , bHavePawn(false) , bHaveSkeletalMesh(false) , bHaveEmitter(false) , bHaveHidden(false) , bHaveLandscape(false) , bHaveExperimentalClass(false) , bHaveEarlyAccessClass(false) , bHaveBrowseOverride(false)
153 Пустое тело функции.
```

<a id="sym-1136564"></a>

## FSelectedActorInfo::HasConvertableAsset

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 159 · function

```
bool FSelectedActorInfo::HasConvertableAsset() const
```

AST · строки 159–162

```
161 Возвращает NumSelected && !bHaveBuilderBrush
```

<a id="sym-1136565"></a>

## AssetSelectionUtils::IsClassPlaceable

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 174 · prototype

```
bool AssetSelectionUtils::IsClassPlaceable(const UClass * Class)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116514)

Комментарий исходника

```
Checks if a class type can be placed in a level

@param Class	The class to check
@return true if the class is placeable
```

<a id="sym-1136566"></a>

## AssetSelectionUtils::IsChildBlueprintPlaceable

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 181 · prototype

```
bool AssetSelectionUtils::IsChildBlueprintPlaceable(const UClass * Class)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116515)

Комментарий исходника

```
Checks if a Blueprint based on a class type can be placed in a level

@param Class	The class to check
@return true if the Blueprint based on this class is placeable
```

<a id="sym-1136567"></a>

## AssetSelectionUtils::GetSelectedAssets

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 188 · prototype

```
void AssetSelectionUtils::GetSelectedAssets(TArray<FAssetData> & OutSelectedAssets)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116516)

Комментарий исходника

```
Gets the selected assets in the content browser

@param SelectedLoadedAssets	(Out) The list of assets which are loaded
@param SelectedUnloadedAssets	(Out) The ist of assets which are selected but are unloaded
```

<a id="sym-1136568"></a>

## AssetSelectionUtils::BuildSelectedActorInfo

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 196 · prototype

```
FSelectedActorInfo AssetSelectionUtils::BuildSelectedActorInfo(const TArray<AActor * > & SelectedActors)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116517)

Комментарий исходника

```
Gets generic info about the selected actors or surfaces in the world

@param SelectedActors	The selected actors to build info about
@return Information about the selection
```

<a id="sym-1136569"></a>

## AssetSelectionUtils::GetSelectedActorInfo

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 203 · prototype

```
FSelectedActorInfo AssetSelectionUtils::GetSelectedActorInfo()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116518)

Комментарий исходника

```
A wrapper for the BuildSelectedActorInfo function that passes the SelectedActors array form GEditor

@return Information about the selection
```

<a id="sym-1136570"></a>

## AssetSelectionUtils::GetNumSelectedSurfaces

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 208 · prototype

```
int32 AssetSelectionUtils::GetNumSelectedSurfaces(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116519)

Комментарий исходника

```
@return the number of selected bsp surfaces
```

<a id="sym-1136571"></a>

## AssetSelectionUtils::IsAnySurfaceSelected

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 213 · prototype

```
bool AssetSelectionUtils::IsAnySurfaceSelected(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116520)

Комментарий исходника

```
@return whether any surface is selected
```

<a id="sym-1136572"></a>

## AssetSelectionUtils::IsBuilderBrushSelected

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 218 · prototype

```
bool AssetSelectionUtils::IsBuilderBrushSelected()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116521)

Комментарий исходника

```
@return true if the builder brush is in the list of selected actors; false, otherwise.
```

<a id="sym-1136573"></a>

## ActorPlacementUtils::IsLevelValidForActorPlacement

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 223 · prototype

```
bool ActorPlacementUtils::IsLevelValidForActorPlacement(ULevel * Level,TArray<FTransform> & InActorTransforms)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116522)

<a id="sym-1136574"></a>

## FActorFactoryAssetProxy::FMenuItem::FMenuItem

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 241 · function

```
FActorFactoryAssetProxy::FMenuItem::FMenuItem(UActorFactory * InFactoryToUse,const FAssetData & InAssetData)
```

AST · строки 241–244

```
242 Инициализирует — : FactoryToUse( InFactoryToUse ) , AssetData( InAssetData )
244 Пустое тело функции.
```

<a id="sym-1136575"></a>

## FActorFactoryAssetProxy::GenerateActorFactoryMenuItems

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 255 · prototype

```
void FActorFactoryAssetProxy::GenerateActorFactoryMenuItems(const FAssetData & AssetData,TArray<FMenuItem> * OutMenuItems,bool ExcludeStandAloneFactories)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116532)

Комментарий исходника

```
Builds a list of strings for populating the actor factory context menu items.  This menu is shown when
the user right-clicks in a level viewport.

@param	AssetData					The asset the factories should consider when building the menus.
@param	OutMenuItems				receives the list of menu items to use for populating an actor factory menu.
@param	ExcludeStandAloneFactories	if true, only factories that can create actors with the currently selected assets will be added
```

<a id="sym-1136576"></a>

## FActorFactoryAssetProxy::GetFactoryForAsset

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 266 · prototype

```
UActorFactory * FActorFactoryAssetProxy::GetFactoryForAsset(const FAssetData & DropData,bool bRequireValidObject=false)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116533)

Комментарий исходника

```
Find the appropriate actor factory for an asset by type.

@param	AssetData			contains information about an asset that to get a factory for
@param	bRequireValidObject	indicates whether a valid asset object is required.  specify false to allow the asset
							class's CDO to be used in place of the asset if no asset is part of the drag-n-drop

@return	the factory that is responsible for creating actors for the specified asset type.
```

<a id="sym-1136577"></a>

## FActorFactoryAssetProxy::GetFactoryForAssetObject

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 275 · prototype

```
UActorFactory * FActorFactoryAssetProxy::GetFactoryForAssetObject(UObject * AssetObj)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116534)

Комментарий исходника

```
Find the appropriate actor factory for an asset.

@param	AssetObj	The asset that to find the appropriate actor factory for

@return	The factory that is responsible for creating actors for the specified asset
```

<a id="sym-1136578"></a>

## FActorFactoryAssetProxy::AddActorForAsset

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 289 · prototype

```
AActor * FActorFactoryAssetProxy::AddActorForAsset(UObject * AssetObj,bool SelectActor=true,EObjectFlags ObjectFlags=RF_Transactional,UActorFactory * FactoryToUse=NULL,const FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116535)

Комментарий исходника

```
Places an actor instance using the factory appropriate for the type of asset

@param	AssetObj						the asset that is contained in the d&d operation
@param	ObjectFlags						The object flags to place on the actor when it is spawned
@param	FactoryToUse					optional actor factory to use to create the actor; if not specified,
										the highest priority factory that is valid will be used

@return	the actor that was created by the factory, or NULL if there aren't any factories for this asset (or
		the actor couldn't be created for some other reason)
```

<a id="sym-1136579"></a>

## FActorFactoryAssetProxy::AddActorFromSelection

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 305 · prototype

```
AActor * FActorFactoryAssetProxy::AddActorFromSelection(UClass * ActorClass,const FVector * ActorLocation=NULL,bool SelectActor=true,EObjectFlags ObjectFlags=RF_Transactional,UActorFactory * ActorFactory=NULL,const FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116536)

Комментарий исходника

```
Places an actor instance using the factory appropriate for the type of asset using the current object selection as the asset

@param	ActorClass						The type of actor to create
@param	ActorLocation					specify null to position the actor at the mouse location, 
otherwise it will be placed at the origin.
@param	ObjectFlags						The object flags to place on the actor when it is spawned
@param	FactoryToUse					optional actor factory to use to create the actor; if not specified,
										the highest priority factory that is valid will be used

@return	the actor that was created by the factory, or NULL if there aren't any factories for this asset (or
		the actor couldn't be created for some other reason)
```

<a id="sym-1136580"></a>

## FActorFactoryAssetProxy::IsActorValidForMaterialApplication

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 314 · prototype

```
bool FActorFactoryAssetProxy::IsActorValidForMaterialApplication(AActor * TargetActor)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116537)

Комментарий исходника

```
Determines if the provided actor is capable of having a material applied to it.

@param	TargetActor	Actor to check for the validity of material application

@return	true if the actor is valid for material application; false otherwise
```

<a id="sym-1136581"></a>

## FActorFactoryAssetProxy::ApplyMaterialToActor

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 325 · prototype

```
bool FActorFactoryAssetProxy::ApplyMaterialToActor(AActor * TargetActor,UMaterialInterface * MaterialToApply,int32 OptionalMaterialSlot=-1)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116538)

Комментарий исходника

```
Attempts to apply the material to the specified actor.

@param	TargetActor		the actor to apply the material to
@param	MaterialToApply	the material to apply to the actor
@param   OptionalMaterialSlot the material slot to apply it to.

@return	true if the material was successfully applied to the actor
```

<a id="sym-1136582"></a>

## FActorFactoryAssetProxy::FActorFactoryAssetProxy

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 333 · function

```
FActorFactoryAssetProxy::FActorFactoryAssetProxy()
```

AST · строки 333–335

```
334 Пустое тело функции.
```

<a id="sym-1136583"></a>

## UE::AssetPlacementUtil::PlaceAssetInCurrentLevel

Source/Editor/UnrealEd/Public/AssetSelection.h, строка 356 · prototype

```
TArray<FTypedElementHandle> UE::AssetPlacementUtil::PlaceAssetInCurrentLevel(UObject * AssetObj,const FExtraPlaceAssetOptions & ExtraParams)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116539)

Комментарий исходника

```
Places an asset instance using the factory appropriate for the type of asset

@param	AssetObj						the asset that is contained in the d&d operation

@return	the object that was created by the factory, or NULL if there aren't any factories for this asset (or
		the object couldn't be created for some other reason)
```

<a id="sym-1136584"></a>

## FAssetThumbnailConfig::FAssetThumbnailConfig

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 59 · function

```
FAssetThumbnailConfig::FAssetThumbnailConfig()
```

AST · строки 59–88

```
60 Инициализирует — : bAllowFadeIn( false ) , bForceGenericThumbnail( false ) , bAllowHintText( true ) , bAllowRealTimeOnHovered( true ) PRAGMA_DISABLE_DEPRECATION_WARNINGS , bAllowAssetSpecificThumbnailOverlay( false ) PRAGMA_ENABLE_DEPRECATION_WARNINGS , AllowAssetSpecificThumbnailOverlay( false ) , AllowAssetSpecificThumbnailOverlayIndicator() , ClassThumbnailBrushOverride( NAME_None ) , ThumbnailLabel( EThumbnailLabel::ClassName ) , HighlightedText( FText::GetEmpty() ) , HintColorAndOpacity( FLinearColor( 0.0f, 0.0f, 0.0f, 0.0f ) ) , AssetTypeColorOverride() PRAGMA_DISABLE_DEPRECATION_WARNINGS , Padding(0) PRAGMA_ENABLE_DEPRECATION_WARNINGS , BorderPadding(2.f) , AssetSystemInfoProvider(nullptr) , AdditionalTooltipInSmallView(SNullWidget::NullWidget) , AllowAssetStatusThumbnailOverlay( false ) , ShowAssetColor(true) , AssetBorderImageOverride() , ShowAssetBorder(false) , bCanDisplayEditModePrimitiveTools(false) , IsEditModeVisible() , AlwaysExpandTooltip(false)
87 Пустое тело функции.
```

<a id="sym-1136585"></a>

## FAssetThumbnailConfig::FAssetThumbnailConfig

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 91 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAssetThumbnailConfig::FAssetThumbnailConfig(const FAssetThumbnailConfig &)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136586"></a>

## FAssetThumbnailConfig::operator =

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 92 · prototype

```
FAssetThumbnailConfig & FAssetThumbnailConfig::operator =(const FAssetThumbnailConfig &)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1136587"></a>

## FAssetThumbnailConfig::FAssetThumbnailConfig

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 93 · prototype

```
FAssetThumbnailConfig::FAssetThumbnailConfig(FAssetThumbnailConfig &&)
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136588"></a>

## FAssetThumbnailConfig::operator =

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 94 · prototype

```
FAssetThumbnailConfig & FAssetThumbnailConfig::operator =(FAssetThumbnailConfig &&)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1136589"></a>

## FAssetThumbnail::FAssetThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 149 · prototype

```
FAssetThumbnail::FAssetThumbnail(UObject * InAsset,uint32 InWidth,uint32 InHeight,const TSharedPtr<class FAssetThumbnailPool> & InThumbnailPool)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116611)

Комментарий исходника

```
@param InAsset	The asset to display a thumbnail for
@param InWidth		The width that the thumbnail should be
@param InHeight	The height that the thumbnail should be
@param InThumbnailPool	The thumbnail pool to request textures from
```

<a id="sym-1136590"></a>

## FAssetThumbnail::FAssetThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 150 · prototype

```
FAssetThumbnail::FAssetThumbnail(const FAssetData & InAsset,uint32 InWidth,uint32 InHeight,const TSharedPtr<class FAssetThumbnailPool> & InThumbnailPool)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116612)

<a id="sym-1136591"></a>

## FAssetThumbnail::~FAssetThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 151 · prototype

```
FAssetThumbnail::~FAssetThumbnail()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116613)

<a id="sym-1136592"></a>

## FAssetThumbnail::GetSize

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 156 · prototype

```
FIntPoint FAssetThumbnail::GetSize() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116614)

Комментарий исходника

```
@return	The size of the viewport (thumbnail size)
```

<a id="sym-1136593"></a>

## FAssetThumbnail::GetViewportRenderTargetTexture

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 161 · prototype

```
FSlateShaderResource * FAssetThumbnail::GetViewportRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116615)

Комментарий исходника

```
@return The texture used to display the viewports content
```

<a id="sym-1136594"></a>

## FAssetThumbnail::RequiresVsync

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 166 · function

```
bool FAssetThumbnail::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 166–166

```
166 Возвращает false
```

<a id="sym-1136595"></a>

## FAssetThumbnail::GetAsset

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 171 · prototype

```
UObject * FAssetThumbnail::GetAsset() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116616)

Комментарий исходника

```
@return The object we are rendering the thumbnail for
```

<a id="sym-1136596"></a>

## FAssetThumbnail::GetAssetData

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 176 · prototype

```
const FAssetData & FAssetThumbnail::GetAssetData() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116617)

Комментарий исходника

```
@return The asset data for the object we are rendering the thumbnail for
```

<a id="sym-1136597"></a>

## FAssetThumbnail::SetAsset

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 183 · prototype

```
void FAssetThumbnail::SetAsset(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116618)

Комментарий исходника

```
Sets the asset to render the thumbnail for 

@param InAsset	The new asset
```

<a id="sym-1136598"></a>

## FAssetThumbnail::SetAsset

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 190 · prototype

```
void FAssetThumbnail::SetAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116619)

Комментарий исходника

```
Sets the asset to render the thumbnail for

@param InAssetData	Asset data containing the the new asset to render
```

<a id="sym-1136599"></a>

## FAssetThumbnail::MakeThumbnailWidget

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 195 · prototype

```
TSharedRef<SWidget> FAssetThumbnail::MakeThumbnailWidget(const FAssetThumbnailConfig & InConfig=FAssetThumbnailConfig ())
```

[Разбор связанной реализации](symbols-1117.md#sym-1116620)

Комментарий исходника

```
@return A slate widget representing this thumbnail
```

<a id="sym-1136600"></a>

## FAssetThumbnail::RefreshThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 198 · prototype

```
void FAssetThumbnail::RefreshThumbnail()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116621)

Комментарий исходника

```
Re-renders this thumbnail
```

<a id="sym-1136601"></a>

## FAssetThumbnail::SetRealTime

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 201 · prototype

```
void FAssetThumbnail::SetRealTime(bool bRealTime)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116622)

Комментарий исходника

```
Updates if this thumbnail should be realtime rendered via the pool
```

<a id="sym-1136602"></a>

## FAssetThumbnail::DECLARE_EVENT

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 203 · prototype

```
FAssetThumbnail::DECLARE_EVENT(FAssetThumbnail,FOnAssetDataChanged)
```

Явное объявление · строки 203–203

```
Объявляет событие. Аргументы объявления — (FAssetThumbnail,FOnAssetDataChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1136603"></a>

## FAssetThumbnail::OnAssetDataChanged

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 204 · function

```
FOnAssetDataChanged & FAssetThumbnail::OnAssetDataChanged()
```

Границы Ctags · строки 204–204

```
204 Возвращает AssetDataChangedEvent
```

<a id="sym-1136604"></a>

## FAssetThumbnailPool::FAssetThumbnailPool

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 234 · prototype

```
FAssetThumbnailPool::FAssetThumbnailPool(uint32 InNumInPool,double InMaxFrameTimeAllowance=0.005,uint32 InMaxRealTimeThumbnailsPerFrame=3)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116623)

Комментарий исходника

```
Constructor 

@param InNumInPool						The number of thumbnails allowed in the pool
@param InMaxFrameTimeAllowance			The maximum number of seconds per tick to spend rendering thumbnails
@param InMaxRealTimeThumbnailsPerFrame	The maximum number of real-time thumbnails to render per tick
```

<a id="sym-1136605"></a>

## FAssetThumbnailPool::FAssetThumbnailPool

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 241 · prototype

```
FAssetThumbnailPool::FAssetThumbnailPool(uint32 InNumInPool,T InMaxFrameTimeAllowance,uint32 InMaxRealTimeThumbnailsPerFrame=3)
```

Явное объявление · строки 241–241

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1136606"></a>

## FAssetThumbnailPool::~FAssetThumbnailPool

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 244 · prototype

```
FAssetThumbnailPool::~FAssetThumbnailPool()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116624)

Комментарий исходника

```
Destructor to free all remaining resources
```

<a id="sym-1136607"></a>

## FAssetThumbnailPool::GetStatId

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 247 · prototype

```
TStatId FAssetThumbnailPool::GetStatId() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116629)

Комментарий исходника

```
~ Begin FTickableObject Interface
```

<a id="sym-1136608"></a>

## FAssetThumbnailPool::IsTickable

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 250 · prototype

```
bool FAssetThumbnailPool::IsTickable() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116632)

Комментарий исходника

```
Checks if any new thumbnails are queued
```

<a id="sym-1136609"></a>

## FAssetThumbnailPool::Tick

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 253 · prototype

```
void FAssetThumbnailPool::Tick(float DeltaTime)
```

Комментарий исходника

```
Ticks the pool, rendering new thumbnails as needed
```

<a id="sym-1136610"></a>

## FAssetThumbnailPool::AccessTexture

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 266 · prototype

```
FSlateTexture2DRHIRef * FAssetThumbnailPool::AccessTexture(const FAssetData & AssetData,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116647)

Комментарий исходника

```
Accesses the texture for an object.  If a thumbnail was recently rendered this function simply returns the thumbnail.  If it was not, it requests a new one be generated
No assumptions should be made about whether or not it was rendered

@param Asset The asset to get the thumbnail for
@param Width	The width of the thumbnail
@param Height The height of the thumbnail
@return The thumbnail for the asset or NULL if one could not be produced
```

<a id="sym-1136611"></a>

## FAssetThumbnailPool::AddReferencer

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 271 · prototype

```
void FAssetThumbnailPool::AddReferencer(const FAssetThumbnail & AssetThumbnail)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116648)

Комментарий исходника

```
Adds a referencer to keep textures around as long as they are needed
```

<a id="sym-1136612"></a>

## FAssetThumbnailPool::RemoveReferencer

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 276 · prototype

```
void FAssetThumbnailPool::RemoveReferencer(const FAssetThumbnail & AssetThumbnail)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116649)

Комментарий исходника

```
Removes a referencer to clean up textures that are no longer needed
```

<a id="sym-1136613"></a>

## FAssetThumbnailPool::IsInRenderStack

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 279 · prototype

```
bool FAssetThumbnailPool::IsInRenderStack(const TSharedPtr<FAssetThumbnail> & Thumbnail) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116650)

Комментарий исходника

```
Returns true if the thumbnail for the specified asset in the specified size is in the stack of thumbnails to render
```

<a id="sym-1136614"></a>

## FAssetThumbnailPool::IsRendered

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 282 · prototype

```
bool FAssetThumbnailPool::IsRendered(const TSharedPtr<FAssetThumbnail> & Thumbnail) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116651)

Комментарий исходника

```
Returns true if the thumbnail for the specified asset in the specified size has been rendered
```

<a id="sym-1136615"></a>

## FAssetThumbnailPool::PrioritizeThumbnails

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 285 · prototype

```
void FAssetThumbnailPool::PrioritizeThumbnails(const TArray<TSharedPtr<FAssetThumbnail>> & ThumbnailsToPrioritize,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116652)

Комментарий исходника

```
Brings all items in ThumbnailsToPrioritize to the front of the render stack if they are actually in the stack
```

<a id="sym-1136616"></a>

## FAssetThumbnailPool::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 288 · prototype

```
FAssetThumbnailPool::DECLARE_EVENT_OneParam(FAssetThumbnailPool,FThumbnailRendered,const FAssetData &)
```

Явное объявление · строки 288–288

```
Объявляет событие. Аргументы объявления — (FAssetThumbnailPool,FThumbnailRendered,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1136617"></a>

## FAssetThumbnailPool::OnThumbnailRendered

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 289 · function

```
FThumbnailRendered & FAssetThumbnailPool::OnThumbnailRendered()
```

Границы Ctags · строки 289–289

```
289 Возвращает ThumbnailRenderedEvent
```

<a id="sym-1136618"></a>

## FAssetThumbnailPool::DECLARE_EVENT_OneParam

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 292 · prototype

```
FAssetThumbnailPool::DECLARE_EVENT_OneParam(FAssetThumbnailPool,FThumbnailRenderFailed,const FAssetData &)
```

Явное объявление · строки 292–292

```
Объявляет событие. Аргументы объявления — (FAssetThumbnailPool,FThumbnailRenderFailed,const FAssetData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1136619"></a>

## FAssetThumbnailPool::OnThumbnailRenderFailed

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 293 · function

```
FThumbnailRenderFailed & FAssetThumbnailPool::OnThumbnailRenderFailed()
```

Границы Ctags · строки 293–293

```
293 Возвращает ThumbnailRenderFailedEvent
```

<a id="sym-1136620"></a>

## FAssetThumbnailPool::RefreshThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 296 · prototype

```
void FAssetThumbnailPool::RefreshThumbnail(const TSharedPtr<FAssetThumbnail> & ThumbnailToRefresh)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116653)

Комментарий исходника

```
Re-renders the specified thumbnail
```

<a id="sym-1136621"></a>

## FAssetThumbnailPool::SetRealTimeThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 299 · prototype

```
void FAssetThumbnailPool::SetRealTimeThumbnail(const TSharedPtr<FAssetThumbnail> & Thumbnail,bool bRealTimeThumbnail)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116654)

Комментарий исходника

```
Enables/disables realtime thumbnail behavior
```

<a id="sym-1136622"></a>

## FAssetThumbnailPool::ReleaseResources

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 307 · prototype

```
void FAssetThumbnailPool::ReleaseResources()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116627)

Комментарий исходника

```
Releases all rendering resources held by the pool
```

<a id="sym-1136623"></a>

## FAssetThumbnailPool::FreeThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 316 · prototype

```
void FAssetThumbnailPool::FreeThumbnail(const FSoftObjectPath & ObjectPath,uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116655)

Комментарий исходника

```
Frees the rendering resources and clears a slot in the pool for an asset thumbnail at the specified width and height

@param ObjectPath	The path to the asset whose thumbnail should be free
@param Width 		The width of the thumbnail to free
@param Height		The height of the thumbnail to free
```

<a id="sym-1136624"></a>

## FAssetThumbnailPool::RefreshThumbnailsFor

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 319 · prototype

```
void FAssetThumbnailPool::RefreshThumbnailsFor(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116657)

Комментарий исходника

```
Adds the thumbnails associated with the object found at ObjectPath to the render stack
```

<a id="sym-1136625"></a>

## FAssetThumbnailPool::RefreshThumbnailFor

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 321 · prototype

```
void FAssetThumbnailPool::RefreshThumbnailFor(const FThumbId ThumbId)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116658)

Комментарий исходника

```
Adds the thumbnails associated with the ThumbId to the render stack
```

<a id="sym-1136626"></a>

## FAssetThumbnailPool::OnAssetLoaded

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 324 · prototype

```
void FAssetThumbnailPool::OnAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116659)

Комментарий исходника

```
Handler for when an asset is loaded
```

<a id="sym-1136627"></a>

## FAssetThumbnailPool::OnThumbnailDirtied

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 327 · prototype

```
void FAssetThumbnailPool::OnThumbnailDirtied(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116660)

Комментарий исходника

```
Handler for when a thumbnail gets flagged as dirty. Used to refresh the thumbnail.
```

<a id="sym-1136628"></a>

## FAssetThumbnailPool::ProcessPendingObjectThumbnails

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 330 · prototype

```
void FAssetThumbnailPool::ProcessPendingObjectThumbnails()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116630)

Комментарий исходника

```
Copies any completed object thumbnails to the local object thumbnail cache
```

<a id="sym-1136629"></a>

## FAssetThumbnailPool::ProcessRecentlyLoadedAssets

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 333 · prototype

```
void FAssetThumbnailPool::ProcessRecentlyLoadedAssets()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116631)

Комментарий исходника

```
Requests a refresh for recently loaded assets for which we have a thumbnail. Done outside of the OnAssetLoaded callback so as to minimize loading disruptions.
```

<a id="sym-1136630"></a>

## FAssetThumbnailPool::FThumbnailInfo::FThumbnailInfo

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 354 · function

```
FAssetThumbnailPool::FThumbnailInfo::FThumbnailInfo(uint32 InWidth,uint32 InHeight)
```

AST · строки 354–354

```
354 Инициализирует — : Width(InWidth), Height(InHeight)
354 Пустое тело функции.
```

<a id="sym-1136631"></a>

## FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 355 · prototype

```
FAssetThumbnailPool::FThumbnailInfo::~FThumbnailInfo()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116625)

<a id="sym-1136632"></a>

## FAssetThumbnailPool::LoadThumbnail

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 366 · prototype

```
bool FAssetThumbnailPool::LoadThumbnail(TSharedRef<FThumbnailInfo> ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender=FAssetData ())
```

[Разбор связанной реализации](symbols-1117.md#sym-1116634)

Комментарий исходника

```
Assign a thumbnail from its render target and re-render it if necessary.

@param ThumbnailInfo The thumbnail info to assign a texture to
@param bOutRetryOnFailure If the asset we want to load the thumbnail is compiling, this flag will be set to true, it wont be touch in other cases.
@param CustomAssetToRender The asset to render when generating the texture

@return true if the thumbnail was assigned to a valid texture
```

<a id="sym-1136633"></a>

## FAssetThumbnailPool::LoadThumbnailForLoadedAsset

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 367 · prototype

```
bool FAssetThumbnailPool::LoadThumbnailForLoadedAsset(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116635)

<a id="sym-1136634"></a>

## FAssetThumbnailPool::LoadThumbnailForUnloadedAsset

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 368 · prototype

```
bool FAssetThumbnailPool::LoadThumbnailForUnloadedAsset(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116639)

<a id="sym-1136635"></a>

## FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailInCache

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 371 · prototype

```
bool FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailInCache(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116640)

Комментарий исходника

```
Tries to load the thumbnail from an object thumbnail cached locally or on the asset package.
```

<a id="sym-1136636"></a>

## FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailOnDisk

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 374 · prototype

```
bool FAssetThumbnailPool::LoadThumbnailFromObjectThumbnailOnDisk(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FAssetData & CustomAssetToRender)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116641)

Комментарий исходника

```
Tries to load the thumbnail from the package on disk.
```

<a id="sym-1136637"></a>

## FAssetThumbnailPool::MakeFreshThumbnailFromRender

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 377 · prototype

```
bool FAssetThumbnailPool::MakeFreshThumbnailFromRender(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,bool & bOutRetryOnFailure,const FAssetData & CustomAssetToRender)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116642)

Комментарий исходника

```
Tries to render a fresh thumbnail if the thumbnail render frequency allows it.
```

<a id="sym-1136638"></a>

## FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 380 · prototype

```
bool FAssetThumbnailPool::CopyObjectThumbnailImageDataToSlateTextureData(const TSharedRef<FThumbnailInfo> & ThumbnailInfo,const FObjectThumbnail & ObjectThumbnail)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116645)

Комментарий исходника

```
Copies the image data from the object thumbnail to the slate texture in the thumbnail info.
```

<a id="sym-1136639"></a>

## FAssetThumbnailPool::FThumbnailInfo_RenderThread::FThumbnailInfo_RenderThread

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 393 · function

```
FAssetThumbnailPool::FThumbnailInfo_RenderThread::FThumbnailInfo_RenderThread(const FThumbnailInfo & Info)
```

AST · строки 393–398

```
394 Инициализирует — : ThumbnailTexture(Info.ThumbnailTexture) , ThumbnailRenderTarget(Info.ThumbnailRenderTarget) , Width(Info.Width) , Height(Info.Height)
398 Пустое тело функции.
```

<a id="sym-1136640"></a>

## FAssetThumbnailPool::FThumbId::FThumbId

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 408 · function

```
FAssetThumbnailPool::FThumbId::FThumbId(FSoftObjectPath InObjectPath,uint32 InWidth,uint32 InHeight)
```

AST · строки 408–412

```
409 Инициализирует — : ObjectPath( MoveTemp(InObjectPath) ) , Width( InWidth ) , Height( InHeight )
412 Пустое тело функции.
```

<a id="sym-1136641"></a>

## FAssetThumbnailPool::FThumbId::operator ==

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 414 · function

```
bool FAssetThumbnailPool::FThumbId::operator ==(const FThumbId & Other) const
```

AST · строки 414–417

```
416 Возвращает ObjectPath == Other.ObjectPath && Width == Other.Width && Height == Other.Height
```

<a id="sym-1136642"></a>

## FAssetThumbnailPool::GetTypeHash

Source/Editor/UnrealEd/Public/AssetThumbnail.h, строка 419 · function

```
uint32 FAssetThumbnailPool::GetTypeHash(const FThumbId & Id)
```

AST · строки 419–422

```
421 Возвращает GetTypeHash( Id.ObjectPath ) ^ GetTypeHash( Id.Width ) ^ GetTypeHash( Id.Height )
```

<a id="sym-1136643"></a>

## TTreeDiffSpecification::~TTreeDiffSpecification

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 82 · prototype

```
TTreeDiffSpecification::~TTreeDiffSpecification()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136644"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 90 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const InNodeType & TreeNodeA,const InNodeType & TreeNodeB) const
```

Результат определяет оператор == для левого операнда TreeNodeA и правого операнда TreeNodeB.

AST · строки 90–93

```
92 Возвращает TreeNodeA == TreeNodeB
```

<a id="sym-1136645"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 95 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const InNodeType & TreeNodeA,const InNodeType & TreeNodeB,TArray<FPropertySoftPath> * OutDifferingProperties) const
```

Возвращает результат AreValuesEqual с аргументами TreeNodeA, TreeNodeB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает AreValuesEqual(TreeNodeA, TreeNodeB)
```

<a id="sym-1136646"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 108 · function

```
bool TTreeDiffSpecification::AreMatching(const InNodeType & TreeNodeA,const InNodeType & TreeNodeB) const
```

Результат определяет оператор == для левого операнда TreeNodeA и правого операнда TreeNodeB.

AST · строки 108–111

```
110 Возвращает TreeNodeA == TreeNodeB
```

<a id="sym-1136647"></a>

## TTreeDiffSpecification::AreMatching

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 114 · function

```
bool TTreeDiffSpecification::AreMatching(const InNodeType & TreeNodeA,const InNodeType & TreeNodeB,TArray<FPropertySoftPath> * OutDifferingProperties) const
```

Результат определяет оператор == для левого операнда TreeNodeA и правого операнда TreeNodeB.

AST · строки 114–117

```
116 Возвращает TreeNodeA == TreeNodeB
```

<a id="sym-1136648"></a>

## TTreeDiffSpecification::GetChildren

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 124 · function

```
void TTreeDiffSpecification::GetChildren(const InNodeType & InParent,TArray<InNodeType> & OutChildren) const
```

AST · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-1136649"></a>

## TTreeDiffSpecification::ShouldMatchByValue

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 132 · function

```
bool TTreeDiffSpecification::ShouldMatchByValue(const InNodeType & TreeNode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-1136650"></a>

## TTreeDiffSpecification::ShouldInheritEqualFromChildren

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 141 · function

```
bool TTreeDiffSpecification::ShouldInheritEqualFromChildren(const InNodeType & TreeNodeA,const InNodeType & TreeNodeB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–144

```
143 Возвращает false
```

<a id="sym-1136651"></a>

## TDiffNode::TDiffNode

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 165 · prototype

```
TDiffNode::TDiffNode()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136652"></a>

## TDiffNode::TDiffNode

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 166 · prototype

```
TDiffNode::TDiffNode(TDiffNode && Other)
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136653"></a>

## TDiffNode::TDiffNode

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 168 · function

```
TDiffNode::TDiffNode(const ValueType & InValueA,const ValueType & InValueB,const TDiffNode * InParent)
```

AST · строки 168–170

```
169 Инициализирует — : ValueA(InValueA), ValueB(InValueB), Children(), Parent(InParent)
170 Пустое тело функции.
```

<a id="sym-1136654"></a>

## TDiffNode::SetDiffType

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 172 · prototype

```
void TDiffNode::SetDiffType(TUniquePtr<TTreeDiffSpecification<ValueType>> & Specification)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136671)

<a id="sym-1136655"></a>

## TDiffNode::operator ==

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 174 · prototype

```
bool TDiffNode::operator ==(const TDiffNode & Other) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136672)

<a id="sym-1136656"></a>

## TAsyncTreeDifferences::TAsyncTreeDifferences

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 186 · prototype

```
TAsyncTreeDifferences::TAsyncTreeDifferences(const TAttribute<TArray<ValueType>> & InRootValuesA,const TAttribute<TArray<ValueType>> & InRootValuesB)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136673)

<a id="sym-1136657"></a>

## TAsyncTreeDifferences::Tick

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 189 · prototype

```
void TAsyncTreeDifferences::Tick(float MaxAllottedTimeMs=1.f)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136674)

Комментарий исходника

```
update the differences list over time
```

<a id="sym-1136658"></a>

## TAsyncTreeDifferences::FlushQueue

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 192 · prototype

```
void TAsyncTreeDifferences::FlushQueue()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136675)

Комментарий исходника

```
process all tasks synchronously until all data is up to date. (slow)
```

<a id="sym-1136659"></a>

## TAsyncTreeDifferences::ForEach

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 195 · prototype

```
void TAsyncTreeDifferences::ForEach(ETreeTraverseOrder TraversalOrder,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method) const
```

[Разбор связанной реализации](symbols-1137.md#sym-1136676)

Комментарий исходника

```
calls Method(DiffNode) on each diff node in the tree.
```

<a id="sym-1136660"></a>

## TAsyncTreeDifferences::SetDiffSpecification

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 198 · prototype

```
void TAsyncTreeDifferences::SetDiffSpecification(TArgs...Args)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136677)

<a id="sym-1136661"></a>

## TAsyncTreeDifferences::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 204 · prototype

```
TAsyncTreeDifferences::DECLARE_MULTICAST_DELEGATE_OneParam(FOnQueueFlushed,const TAsyncTreeDifferences &)
```

Явное объявление · строки 204–204

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueueFlushed,const TAsyncTreeDifferences &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1136662"></a>

## TAsyncTreeDifferences::ProcessTopOfQueue

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 209 · prototype

```
void TAsyncTreeDifferences::ProcessTopOfQueue()
```

[Разбор связанной реализации](symbols-1137.md#sym-1136682)

Комментарий исходника

```
process one element from the top of the queue
```

<a id="sym-1136663"></a>

## TAsyncTreeDifferences::QueueParallelNodeLists

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 211 · prototype

```
void TAsyncTreeDifferences::QueueParallelNodeLists(const TArray<ValueType> & ValuesA,const TArray<ValueType> & ValuesB,DiffNodeType * ParentNode)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136683)

<a id="sym-1136664"></a>

## TAsyncTreeDifferences::CalculateLCSTableForMatchingValues

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 213 · prototype

```
TArray<TArray<int32>> TAsyncTreeDifferences::CalculateLCSTableForMatchingValues(const TArray<ValueType> & ValuesA,const TArray<ValueType> & ValuesB)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136684)

<a id="sym-1136665"></a>

## TAsyncTreeDifferences::CalculateLCSTableForDiffNodes

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 214 · prototype

```
TArray<TArray<int32>> TAsyncTreeDifferences::CalculateLCSTableForDiffNodes(const TArray<DiffNodeType> & FoundNodes,const TArray<TUniquePtr<DiffNodeType>> & ExpectedNodes)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136685)

<a id="sym-1136666"></a>

## TAsyncTreeDifferences::AreMatching

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 216 · prototype

```
bool TAsyncTreeDifferences::AreMatching(const ValueType & ValueA,const ValueType & ValueB)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136686)

<a id="sym-1136667"></a>

## TAsyncTreeDifferences::PreOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 218 · prototype

```
bool TAsyncTreeDifferences::PreOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136678)

<a id="sym-1136668"></a>

## TAsyncTreeDifferences::PostOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 219 · prototype

```
bool TAsyncTreeDifferences::PostOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136679)

<a id="sym-1136669"></a>

## TAsyncTreeDifferences::ReversePreOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 220 · prototype

```
bool TAsyncTreeDifferences::ReversePreOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136680)

<a id="sym-1136670"></a>

## TAsyncTreeDifferences::ReversePostOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 221 · prototype

```
bool TAsyncTreeDifferences::ReversePostOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

[Разбор связанной реализации](symbols-1137.md#sym-1136681)

<a id="sym-1136671"></a>

## TDiffNode::SetDiffType

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 230 · function

```
void TDiffNode::SetDiffType(TUniquePtr<TTreeDiffSpecification<ValueType>> & Specification)
```

AST · строки 230–272

```
232 Если (ValueA != NullValue && ValueB != NullValue)
234   Если (Specification->ShouldInheritEqualFromChildren(ValueA, ValueB) && !Children.IsEmpty())
237     Перебор — for (const TUniquePtr<TDiffNode>& Child : Children)
239       Если (Child->DiffResult != ETreeDiffResult::Identical)
241         Записывает в DiffResult значение ETreeDiffResult::DifferentValues
242         Завершает вызов без значения
245     Записывает в DiffResult значение ETreeDiffResult::Identical
246     Завершает вызов без значения
248   Иначе
250     Если (Specification->AreValuesEqual(ValueA, ValueB))
252       Записывает в DiffResult значение ETreeDiffResult::Identical
253       Завершает вызов без значения
255     Записывает в DiffResult значение ETreeDiffResult::DifferentValues
256     Завершает вызов без значения
259 Если (ValueA != NullValue && ValueB == NullValue)
261   Записывает в DiffResult значение ETreeDiffResult::MissingFromTree2
262   Завершает вызов без значения
264 Если (ValueA == NullValue && ValueB != NullValue)
266   Записывает в DiffResult значение ETreeDiffResult::MissingFromTree1
267   Завершает вызов без значения
270 Вызывает check(false)
271 Записывает в DiffResult значение ETreeDiffResult::Invalid
```

<a id="sym-1136672"></a>

## TDiffNode::operator ==

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 275 · function

```
bool TDiffNode::operator ==(const TDiffNode & Other) const
```

AST · строки 275–278

```
277 Возвращает Other.ValueA == ValueA && Other.ValueB == ValueB
```

<a id="sym-1136673"></a>

## TAsyncTreeDifferences::TAsyncTreeDifferences

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 281 · function

```
TAsyncTreeDifferences::TAsyncTreeDifferences(const TAttribute<TArray<ValueType>> & InRootValuesA,const TAttribute<TArray<ValueType>> & InRootValuesB)
```

AST · строки 281–288

```
282 Инициализирует — : Head(MakeUnique<DiffNodeType>()) , RootValuesA(InRootValuesA) , RootValuesB(InRootValuesB) , Specification(MakeUnique<TTreeDiffSpecification<ValueType>>())
287 Вызывает QueueParallelNodeLists(RootValuesA.Get(), RootValuesB.Get(), Head.Get())
```

<a id="sym-1136674"></a>

## TAsyncTreeDifferences::Tick

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 291 · function

```
void TAsyncTreeDifferences::Tick(float MaxAllottedTimeMs)
```

AST · строки 291–308

```
293 Если (UpdateQueue.IsEmpty())
295   Вызывает QueueParallelNodeLists(RootValuesA.Get(), RootValuesB.Get(), Head.Get())
298 Объявляет — const double StartTime = FPlatformTime::Seconds();
299 Цикл с условием — while(!UpdateQueue.IsEmpty() && FPlatformTime::Seconds() - StartTime < MaxAllottedTimeMs)
301   Вызывает ProcessTopOfQueue()
304 Если (UpdateQueue.IsEmpty())
306   Вызывает OnQueueFlushed.Broadcast(*this)
```

<a id="sym-1136675"></a>

## TAsyncTreeDifferences::FlushQueue

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 311 · function

```
void TAsyncTreeDifferences::FlushQueue()
```

AST · строки 311–318

```
313 Цикл с условием — while(!UpdateQueue.IsEmpty())
315   Вызывает ProcessTopOfQueue()
317 Вызывает OnQueueFlushed.Broadcast(*this)
```

<a id="sym-1136676"></a>

## TAsyncTreeDifferences::ForEach

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 321 · function

```
void TAsyncTreeDifferences::ForEach(ETreeTraverseOrder TraversalOrder,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method) const
```

AST · строки 321–339

```
323 Выбор ветви — switch(TraversalOrder)
325   Ветка ETreeTraverseOrder::PreOrder
326     Вызывает PreOrderRecursive(Head, Method)
327     Выходит из ближайшего цикла или switch — break;
328   Ветка ETreeTraverseOrder::PostOrder
329     Вызывает PostOrderRecursive(Head, Method)
330     Выходит из ближайшего цикла или switch — break;
331   Ветка ETreeTraverseOrder::ReversePreOrder
332     Вызывает ReversePreOrderRecursive(Head, Method)
333     Выходит из ближайшего цикла или switch — break;
334   Ветка ETreeTraverseOrder::ReversePostOrder
335     Вызывает ReversePostOrderRecursive(Head, Method)
336     Выходит из ближайшего цикла или switch — break;
337   Ветка default
337     Вызывает check(false)
```

<a id="sym-1136677"></a>

## TAsyncTreeDifferences::SetDiffSpecification

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 343 · function

```
void TAsyncTreeDifferences::SetDiffSpecification(TArgs...Args)
```

AST · строки 343–346

```
345 Записывает в Specification значение MakeUnique<SpecificationType>(Args...)
```

<a id="sym-1136678"></a>

## TAsyncTreeDifferences::PreOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 349 · function

```
bool TAsyncTreeDifferences::PreOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

AST · строки 349–369

```
351 Если (Node->DiffResult != ETreeDiffResult::Invalid)
353   Выбор ветви — switch (Method(Node))
355     Ветка ETreeTraverseControl::Break
355       Возвращает false
356     Ветка ETreeTraverseControl::SkipChildren
356       Возвращает true
360 Перебор — for (const TUniquePtr<DiffNodeType>& Child : Node->Children)
362   Если (!PreOrderRecursive(Child, Method))
364     Возвращает false
368 Возвращает true
```

<a id="sym-1136679"></a>

## TAsyncTreeDifferences::PostOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 372 · function

```
bool TAsyncTreeDifferences::PostOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

AST · строки 372–391

```
374 Перебор — for (const TUniquePtr<DiffNodeType>& Child : Node->Children)
376   Если (!PostOrderRecursive(Child, Method))
378     Возвращает false
382 Если (Node->DiffResult != ETreeDiffResult::Invalid)
384   Выбор ветви — switch (Method(Node))
386     Ветка ETreeTraverseControl::Break
386       Возвращает false
390 Возвращает true
```

<a id="sym-1136680"></a>

## TAsyncTreeDifferences::ReversePreOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 394 · function

```
bool TAsyncTreeDifferences::ReversePreOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

AST · строки 394–415

```
396 Если (Node->DiffResult != ETreeDiffResult::Invalid)
398   Выбор ветви — switch (Method(Node))
400     Ветка ETreeTraverseControl::Break
400       Возвращает false
401     Ветка ETreeTraverseControl::SkipChildren
401       Возвращает true
405 Цикл — for (int32 I = Node->Children.Num() - 1; I >= 0; --I)
407   Объявляет — const TUniquePtr<DiffNodeType>& Child = Node->Children[I];
408   Если (!ReversePreOrderRecursive(Child, Method))
410     Возвращает false
414 Возвращает true
```

<a id="sym-1136681"></a>

## TAsyncTreeDifferences::ReversePostOrderRecursive

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 418 · function

```
bool TAsyncTreeDifferences::ReversePostOrderRecursive(const TUniquePtr<DiffNodeType> & Node,const TFunction<ETreeTraverseControl (const TUniquePtr<DiffNodeType> &)> & Method)
```

AST · строки 418–438

```
420 Цикл — for (int32 I = Node->Children.Num() - 1; I >= 0; --I)
422   Объявляет — const TUniquePtr<DiffNodeType>& Child = Node->Children[I];
423   Если (!ReversePostOrderRecursive(Child, Method))
425     Возвращает false
429 Если (Node->DiffResult != ETreeDiffResult::Invalid)
431   Выбор ветви — switch (Method(Node))
433     Ветка ETreeTraverseControl::Break
433       Возвращает false
437 Возвращает true
```

<a id="sym-1136682"></a>

## TAsyncTreeDifferences::ProcessTopOfQueue

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 441 · function

```
void TAsyncTreeDifferences::ProcessTopOfQueue()
```

AST · строки 441–460

```
443 Объявляет — DiffNodeType* DiffNode = UpdateQueue.Pop();
445 Объявляет — TArray<ValueType> ChildrenA;
446 Объявляет — TArray<ValueType> ChildrenB;
447 Если (DiffNode->ValueA != DiffNodeType::NullValue)
449   Вызывает Specification->GetChildren(DiffNode->ValueA, ChildrenA)
451 Если (DiffNode->ValueB != DiffNodeType::NullValue)
453   Вызывает Specification->GetChildren(DiffNode->ValueB, ChildrenB)
456 Если (!ChildrenA.IsEmpty() || !ChildrenB.IsEmpty())
458   Вызывает QueueParallelNodeLists(ChildrenA, ChildrenB, DiffNode)
```

<a id="sym-1136683"></a>

## TAsyncTreeDifferences::QueueParallelNodeLists

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 465 · function

```
void TAsyncTreeDifferences::QueueParallelNodeLists(const TArray<ValueType> & ValuesA,const TArray<ValueType> & ValuesB,DiffNodeType * ParentNode)
```

AST · строки 465–594

```
468 Объявляет — TArray<DiffNodeType> FoundChildren;
472 Вызывает Algo::Reverse(const_cast<TArray<ValueType>&>(ValuesA))
473 Вызывает Algo::Reverse(const_cast<TArray<ValueType>&>(ValuesB))
476 Объявляет — const TArray<TArray<int32>> LCS = CalculateLCSTableForMatchingValues(ValuesA, ValuesB);
479 Объявляет — int32 IndexA = ValuesA.Num();
480 Объявляет — int32 IndexB = ValuesB.Num();
481 Цикл с условием — while (IndexA > 0 || IndexB > 0)
483   Если (IndexA == 0)
486     Вызывает FoundChildren.Add(DiffNodeType(DiffNodeType::NullValue, ValuesB[--IndexB], ParentNode))
488   Иначе
488     Если (IndexB == 0)
491       Вызывает FoundChildren.Add(DiffNodeType(ValuesA[--IndexA], DiffNodeType::NullValue, ParentNode))
493     Иначе
493       Если (AreMatching(ValuesA[IndexA - 1], ValuesB[IndexB - 1]))
496         Вызывает FoundChildren.Add(DiffNodeType(ValuesA[--IndexA], ValuesB[--IndexB], ParentNode))
498       Иначе
498         Если (LCS[IndexA - 1][IndexB] <= LCS[IndexA][IndexB - 1])
501           Вызывает FoundChildren.Add(DiffNodeType(DiffNodeType::NullValue, ValuesB[--IndexB], ParentNode))
503         Иначе
506           Вызывает FoundChildren.Add(DiffNodeType(ValuesA[--IndexA], DiffNodeType::NullValue, ParentNode))
511 Вызывает Algo::Reverse(const_cast<TArray<ValueType>&>(ValuesA))
512 Вызывает Algo::Reverse(const_cast<TArray<ValueType>&>(ValuesB))
516 Объявляет — TArray<DiffNodeType> AllFoundChildren = MoveTemp(FoundChildren);
517 Записывает в FoundChildren значение TArray<DiffNodeType>()
519 Объявляет — int32 CompressIndex = INDEX_NONE;
520 Объявляет — int32 CompressCount = 0;
521 Перебор — for (DiffNodeType& FoundChild : AllFoundChildren)
523   Если (FoundChild.ValueA == DiffNodeType::NullValue && Specification->ShouldMatchByValue(FoundChild.ValueB))
526     Если (CompressCount == 0)
528       Записывает в CompressIndex значение FoundChildren.Num()
530     Операция — ++CompressCount
531     Вызывает FoundChildren.Add(MoveTemp(FoundChild))
532     Переходит к следующей итерации — continue;
534   Если (CompressCount > 0 && FoundChild.ValueB == DiffNodeType::NullValue && Specification->ShouldMatchByValue(FoundChild.ValueA))
538     Записывает в FoundChildren[CompressIndex].ValueA значение FoundChild.ValueA
539     Операция — ++CompressIndex
540     Операция — --CompressCount
541     Переходит к следующей итерации — continue;
544   Вызывает FoundChildren.Add(MoveTemp(FoundChild))
545   Записывает в CompressIndex значение INDEX_NONE
546   Записывает в CompressCount значение 0
551 Объявляет — TArray<TUniquePtr<DiffNodeType>> ExpectedChildren = MoveTemp(ParentNode->Children);
552 Записывает в ParentNode->Children значение TArray<TUniquePtr<DiffNodeType>>()
553 Объявляет — const TArray<TArray<int32>> LCS = CalculateLCSTableForDiffNodes(FoundChildren, ExpectedChildren);
554 Объявляет — int32 FoundChildrenIndex = FoundChildren.Num();
555 Объявляет — int32 ExpectedChildrenIndex = ExpectedChildren.Num();
556 Цикл с условием — while (FoundChildrenIndex > 0)
558   Если (ExpectedChildrenIndex == 0)
561     Вызывает ParentNode->Children.Add(MakeUnique<DiffNodeType>(MoveTemp(FoundChildren[--FoundChildrenIndex])))
563   Иначе
563     Если (FoundChildren[FoundChildrenIndex - 1] == *ExpectedChildren[ExpectedChildrenIndex - 1])
566       Вызывает ParentNode->Children.Add(MoveTemp(ExpectedChildren[--ExpectedChildrenIndex]))
567       Операция — --FoundChildrenIndex
569     Иначе
569       Если (LCS[FoundChildrenIndex - 1][ExpectedChildrenIndex] <= LCS[FoundChildrenIndex][ExpectedChildrenIndex - 1])
572         Операция — --ExpectedChildrenIndex
574       Иначе
577         Вызывает ParentNode->Children.Add(MakeUnique<DiffNodeType>(MoveTemp(FoundChildren[--FoundChildrenIndex])))
581 Вызывает Algo::Reverse(ParentNode->Children)
584 Перебор — for (const TUniquePtr<DiffNodeType>& Child : ParentNode->Children)
586   Вызывает Child->SetDiffType(Specification)
590 Перебор — for (const TUniquePtr<DiffNodeType>& Child : ParentNode->Children)
592   Вызывает UpdateQueue.Add(Child.Get())
```

<a id="sym-1136684"></a>

## TAsyncTreeDifferences::CalculateLCSTableForMatchingValues

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 597 · function

```
TArray<TArray<int32>> TAsyncTreeDifferences::CalculateLCSTableForMatchingValues(const TArray<ValueType> & ValuesA,const TArray<ValueType> & ValuesB)
```

AST · строки 597–623

```
600 Объявляет — TArray<TArray<int32>> LCS;
601 Вызывает LCS.SetNum(ValuesA.Num() + 1)
602 Цикл — for (int32 I = 0; I <= ValuesA.Num(); I++)
604   Вызывает LCS[I].SetNum(ValuesB.Num() + 1)
605   Если (I == 0)
607     Переходит к следующей итерации — continue;
610   Цикл — for (int32 J = 1; J <= ValuesB.Num(); J++)
612     Если (AreMatching(ValuesA[I - 1], ValuesB[J - 1]))
614       Записывает в LCS[I][J] значение LCS[I - 1][J - 1] + 1
616     Иначе
618       Записывает в LCS[I][J] значение FMath::Max(LCS[I - 1][J], LCS[I][J - 1])
622 Возвращает LCS
```

<a id="sym-1136685"></a>

## TAsyncTreeDifferences::CalculateLCSTableForDiffNodes

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 626 · function

```
TArray<TArray<int32>> TAsyncTreeDifferences::CalculateLCSTableForDiffNodes(const TArray<DiffNodeType> & FoundNodes,const TArray<TUniquePtr<DiffNodeType>> & ExpectedNodes)
```

AST · строки 626–652

```
629 Объявляет — TArray<TArray<int32>> LCS;
630 Вызывает LCS.SetNum(FoundNodes.Num() + 1)
631 Цикл — for (int32 I = 0; I <= FoundNodes.Num(); I++)
633   Вызывает LCS[I].SetNum(ExpectedNodes.Num() + 1)
634   Если (I == 0)
636     Переходит к следующей итерации — continue;
639   Цикл — for (int32 J = 1; J <= ExpectedNodes.Num(); J++)
641     Если (FoundNodes[I - 1] == *ExpectedNodes[J - 1])
643       Записывает в LCS[I][J] значение LCS[I - 1][J - 1] + 1
645     Иначе
647       Записывает в LCS[I][J] значение FMath::Max(LCS[I - 1][J], LCS[I][J - 1])
651 Возвращает LCS
```

<a id="sym-1136686"></a>

## TAsyncTreeDifferences::AreMatching

Source/Editor/UnrealEd/Public/AsyncTreeDifferences.h, строка 655 · function

```
bool TAsyncTreeDifferences::AreMatching(const ValueType & ValueA,const ValueType & ValueB)
```

AST · строки 655–670

```
657 Объявляет — const bool bMatchValueAByValue = Specification->ShouldMatchByValue(ValueA);
658 Объявляет — const bool bMatchValueBByValue = Specification->ShouldMatchByValue(ValueB);
659 Если (bMatchValueAByValue && bMatchValueBByValue)
661   Возвращает Specification->AreValuesEqual(ValueA, ValueB)
663 Если (!bMatchValueAByValue && !bMatchValueBByValue)
665   Возвращает Specification->AreMatching(ValueA, ValueB)
669 Возвращает false
```

<a id="sym-1136687"></a>

## FAssetSourceFilenameCache::FAssetSourceFilenameCache

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 28 · prototype

```
FAssetSourceFilenameCache::FAssetSourceFilenameCache()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116667)

<a id="sym-1136688"></a>

## FAssetSourceFilenameCache::Get

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 31 · prototype

```
FAssetSourceFilenameCache & FAssetSourceFilenameCache::Get()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116668)

Комментарий исходника

```
Singleton access
```

<a id="sym-1136689"></a>

## FAssetSourceFilenameCache::ExtractAssetImportInfo

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 34 · prototype

```
TOptional<FAssetImportInfo> FAssetSourceFilenameCache::ExtractAssetImportInfo(const FAssetData & AssetData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116670)

Комментарий исходника

```
Helper functions to extract asset import information from asset registry tags
```

<a id="sym-1136690"></a>

## FAssetSourceFilenameCache::GetAssetsPertainingToFile

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 37 · prototype

```
TArray<FAssetData> FAssetSourceFilenameCache::GetAssetsPertainingToFile(const IAssetRegistry & Registry,const FString & AbsoluteFilename) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116680)

Комментарий исходника

```
Retrieve a list of assets that were imported from the specified filename
```

<a id="sym-1136691"></a>

## FAssetSourceFilenameCache::Shutdown

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 40 · prototype

```
void FAssetSourceFilenameCache::Shutdown()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116669)

Комментарий исходника

```
Shutdown this instance of the cache
```

<a id="sym-1136692"></a>

## FAssetSourceFilenameCache::DECLARE_EVENT_TwoParams

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 43 · prototype

```
FAssetSourceFilenameCache::DECLARE_EVENT_TwoParams(FAssetSourceFilenameCache,FAssetRenamedEvent,const FAssetData &,const FString &)
```

Явное объявление · строки 43–43

```
Объявляет событие. Аргументы объявления — (FAssetSourceFilenameCache,FAssetRenamedEvent,const FAssetData &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1136693"></a>

## FAssetSourceFilenameCache::OnAssetRenamed

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 44 · function

```
FAssetRenamedEvent & FAssetSourceFilenameCache::OnAssetRenamed()
```

Границы Ctags · строки 44–44

```
44 Возвращает AssetRenamedEvent
```

<a id="sym-1136694"></a>

## FAssetSourceFilenameCache::HandleOnAssetsAdded

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 48 · prototype

```
void FAssetSourceFilenameCache::HandleOnAssetsAdded(TConstArrayView<FAssetData> Assets)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116671)

Комментарий исходника

```
Delegate bindings that keep the cache up-to-date
```

<a id="sym-1136695"></a>

## FAssetSourceFilenameCache::HandleOnAssetsRemoved

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 49 · prototype

```
void FAssetSourceFilenameCache::HandleOnAssetsRemoved(TConstArrayView<FAssetData> AssetData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116674)

<a id="sym-1136696"></a>

## FAssetSourceFilenameCache::HandleOnAssetRenamed

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 50 · prototype

```
void FAssetSourceFilenameCache::HandleOnAssetRenamed(const FAssetData & AssetData,const FString & OldPath)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116676)

<a id="sym-1136697"></a>

## FAssetSourceFilenameCache::HandleOnAssetUpdated

Source/Editor/UnrealEd/Public/AutoReimport/AssetSourceFilenameCache.h, строка 51 · prototype

```
void FAssetSourceFilenameCache::HandleOnAssetUpdated(const FAssetImportInfo & OldData,const UAssetImportData * ImportData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116678)

<a id="sym-1136698"></a>

## FPathAndMountPoint::FPathAndMountPoint

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 16 · function

```
FPathAndMountPoint::FPathAndMountPoint()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1136699"></a>

## FPathAndMountPoint::FPathAndMountPoint

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 17 · function

```
FPathAndMountPoint::FPathAndMountPoint(FString InPath,FString InMountPoint)
```

AST · строки 17–17

```
17 Инициализирует — : Path(MoveTemp(InPath)), MountPoint(MoveTemp(InMountPoint))
17 Пустое тело функции.
```

<a id="sym-1136700"></a>

## UAutoReimportManager::~UAutoReimportManager

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 33 · prototype

```
UAutoReimportManager::~UAutoReimportManager()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116779)

<a id="sym-1136701"></a>

## UAutoReimportManager::Initialize

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 36 · prototype

```
void UAutoReimportManager::Initialize()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116780)

Комментарий исходника

```
Initialize during engine startup
```

<a id="sym-1136702"></a>

## UAutoReimportManager::GetMonitoredDirectories

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 39 · prototype

```
TArray<FPathAndMountPoint> UAutoReimportManager::GetMonitoredDirectories() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116785)

Комментарий исходника

```
Get a list of absolute directories that we are monitoring
```

<a id="sym-1136703"></a>

## UAutoReimportManager::IgnoreNewFile

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 42 · prototype

```
void UAutoReimportManager::IgnoreNewFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116781)

Комментарий исходника

```
Report an external change to the manager, such that a subsequent equal change reported by the os be ignored
```

<a id="sym-1136704"></a>

## UAutoReimportManager::IgnoreFileModification

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 43 · prototype

```
void UAutoReimportManager::IgnoreFileModification(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116782)

<a id="sym-1136705"></a>

## UAutoReimportManager::IgnoreMovedFile

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 44 · prototype

```
void UAutoReimportManager::IgnoreMovedFile(const FString & SrcFilename,const FString & DstFilename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116783)

<a id="sym-1136706"></a>

## UAutoReimportManager::IgnoreDeletedFile

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 45 · prototype

```
void UAutoReimportManager::IgnoreDeletedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116784)

<a id="sym-1136707"></a>

## UAutoReimportManager::AddRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 48 · prototype

```
int32 UAutoReimportManager::AddRuntimeMonitoredDirectory(const FAutoReimportDirectoryConfig & Directory)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116786)

Комментарий исходника

```
Add a directory to watch at runtime. Directories added this way are not saved in the settings. Returns a handle that can be passed to RemoveRuntimeMonitoredDirectory.
```

<a id="sym-1136708"></a>

## UAutoReimportManager::RemoveRuntimeMonitoredDirectory

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 51 · prototype

```
void UAutoReimportManager::RemoveRuntimeMonitoredDirectory(const int32 Handle)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116787)

Комментарий исходника

```
Remove runtime directory with the given handle.
```

<a id="sym-1136709"></a>

## UAutoReimportManager::BeginDestroy

Source/Editor/UnrealEd/Public/AutoReimport/AutoReimportManager.h, строка 56 · prototype

```
void UAutoReimportManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116788)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1136710"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/UnrealEd/Public/AutomatedAssetImportData.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAutomatedImport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1136711"></a>

## UAutomatedAssetImportData::UAutomatedAssetImportData

Source/Editor/UnrealEd/Public/AutomatedAssetImportData.h, строка 31 · prototype

```
UAutomatedAssetImportData::UAutomatedAssetImportData()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116890)

<a id="sym-1136712"></a>

## UAutomatedAssetImportData::IsValid

Source/Editor/UnrealEd/Public/AutomatedAssetImportData.h, строка 34 · prototype

```
bool UAutomatedAssetImportData::IsValid() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116891)

Комментарий исходника

```
@return true if this group contains enough valid data to import
```

<a id="sym-1136713"></a>

## UAutomatedAssetImportData::Initialize

Source/Editor/UnrealEd/Public/AutomatedAssetImportData.h, строка 37 · prototype

```
void UAutomatedAssetImportData::Initialize(TSharedPtr<FJsonObject> InImportGroupJsonData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116892)

Комментарий исходника

```
Initalizes the group
```

<a id="sym-1136714"></a>

## UAutomatedAssetImportData::GetDisplayName

Source/Editor/UnrealEd/Public/AutomatedAssetImportData.h, строка 40 · prototype

```
FString UAutomatedAssetImportData::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116893)

Комментарий исходника

```
@return the display name of the group
```

<a id="sym-1136715"></a>

## UBaseWidgetBlueprint::PostLoad

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 20 · prototype

```
void UBaseWidgetBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116895)

<a id="sym-1136716"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 27 · prototype

```
TArray<class UWidget * > UBaseWidgetBlueprint::GetAllSourceWidgets()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116897)

Комментарий исходника

```
Returns collection of widgets that represent the 'source' (user edited) widgets for this
blueprint - avoids calling virtual functions on instances and is therefore safe to use
throughout compilation.
```

<a id="sym-1136717"></a>

## UBaseWidgetBlueprint::GetAllSourceWidgets

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 28 · prototype

```
TArray<const class UWidget * > UBaseWidgetBlueprint::GetAllSourceWidgets() const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116899)

<a id="sym-1136718"></a>

## UBaseWidgetBlueprint::ForEachSourceWidget

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 31 · prototype

```
void UBaseWidgetBlueprint::ForEachSourceWidget(TFunctionRef<void (class UWidget *)> Fn)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116901)

Комментарий исходника

```
Identical to GetAllSourceWidgets, but as an algorithm
```

<a id="sym-1136719"></a>

## UBaseWidgetBlueprint::ForEachSourceWidget

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 32 · prototype

```
void UBaseWidgetBlueprint::ForEachSourceWidget(TFunctionRef<void (class UWidget *)> Fn) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116902)

<a id="sym-1136720"></a>

## UBaseWidgetBlueprint::ForEachSourceWidgetImpl

Source/Editor/UnrealEd/Public/BaseWidgetBlueprint.h, строка 35 · prototype

```
void UBaseWidgetBlueprint::ForEachSourceWidgetImpl(TFunctionRef<void (class UWidget *)> Fn) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116903)

<a id="sym-1136721"></a>

## FBookMarkTypeActions::GetBookmarkClass

Source/Editor/UnrealEd/Public/Bookmarks/BookMarkTypeActions.h, строка 18 · function

```
TSubclassOf<class UBookmarkBase> FBookMarkTypeActions::GetBookmarkClass()
```

Возвращает результат UBookMark::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает UBookMark::StaticClass()
```

<a id="sym-1136722"></a>

## FBookMarkTypeActions::InitFromViewport

Source/Editor/UnrealEd/Public/Bookmarks/BookMarkTypeActions.h, строка 23 · function

```
void FBookMarkTypeActions::InitFromViewport(UBookmarkBase * InBookmark,FEditorViewportClient & InViewportClient)
```

AST · строки 23–52

```
25 Если (UBookMark* Bookmark = Cast<UBookMark>(InBookmark))
27   Если (UWorld * const World = InViewportClient.GetWorld())
29     Вызывает Bookmark->Modify()
32     Объявляет — FRotator Rotation(0, 0, 0);
33     Если (!InViewportClient.IsOrtho())
35       Записывает в Rotation значение InViewportClient.GetViewRotation()
38     Записывает в Bookmark->Location значение InViewportClient.GetViewLocation()
39     Записывает в Bookmark->Rotation значение Rotation
42     Вызывает Bookmark->HiddenLevels.Empty()
43     Перебор — for (ULevelStreaming* StreamingLevel : World->GetStreamingLevels())
45       Если (StreamingLevel && !StreamingLevel->GetShouldBeVisibleInEditor())
47         Вызывает Bookmark->HiddenLevels.Add(StreamingLevel->GetFullName())
```

<a id="sym-1136723"></a>

## FBookMarkTypeActions::JumpToBookmark

Source/Editor/UnrealEd/Public/Bookmarks/BookMarkTypeActions.h, строка 54 · function

```
void FBookMarkTypeActions::JumpToBookmark(UBookmarkBase * InBookmark,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,FEditorViewportClient & InViewportClient)
```

AST · строки 54–64

```
56 Если (UBookMark* Bookmark = Cast<UBookMark>(InBookmark))
59   Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
61     Вызывает ApplyBookmarkToViewportClient(Bookmark, LevelVC)
```

<a id="sym-1136724"></a>

## FBookMarkTypeActions::ApplyBookmarkToViewportClient

Source/Editor/UnrealEd/Public/Bookmarks/BookMarkTypeActions.h, строка 68 · function

```
void FBookMarkTypeActions::ApplyBookmarkToViewportClient(UBookMark * InBookmark,FEditorViewportClient * InViewportClient)
```

AST · строки 68–78

```
70 Вызывает InViewportClient->SetViewLocation(InBookmark->Location)
71 Если (!InViewportClient->IsOrtho())
73   Вызывает InViewportClient->SetViewRotation(InBookmark->Rotation)
75 Вызывает InViewportClient->Invalidate()
77 Вызывает FEditorDelegates::OnEditorCameraMoved.Broadcast(InBookmark->Location, InBookmark->Rotation, InViewportClient->ViewportType, InViewportClient->ViewIndex)
```

<a id="sym-1136725"></a>

## FBookmarkScoped::FBookmarkScoped

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkScoped.h, строка 20 · prototype

```
FBookmarkScoped::FBookmarkScoped()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116908)

Комментарий исходника

```
Constructor; bookmark all viewports
```

<a id="sym-1136726"></a>

## FBookmarkScoped::~FBookmarkScoped

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkScoped.h, строка 23 · prototype

```
FBookmarkScoped::~FBookmarkScoped()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116909)

Комментарий исходника

```
Destructor; restore all viewports
```

<a id="sym-1136727"></a>

## FBookmarkSingleViewportActions::JumpToBookmark

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkSingleViewportActions.h, строка 14 · function

```
void FBookmarkSingleViewportActions::JumpToBookmark(UBookmarkBase * InBookmark,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,FEditorViewportClient & InViewportClient)
```

AST · строки 14–20

```
16 Если (UBookMark* Bookmark = Cast<UBookMark>(InBookmark))
18   Вызывает ApplyBookmarkToViewportClient(Bookmark, &InViewportClient)
```

<a id="sym-1136728"></a>

## FBookmarkUI::GetDefaultIcon

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 11 · function

```
FSlateIcon FBookmarkUI::GetDefaultIcon()
```

Возвращает результат FSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FSlateIcon()
```

<a id="sym-1136729"></a>

## FBookmarkUI::GetJumpToCommandName

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 16 · function

```
FName FBookmarkUI::GetJumpToCommandName(const int32 BookmarkIndex)
```

AST · строки 16–19

```
18 Возвращает FName(*FString::Printf(TEXT("JumpToBookmark%i"), BookmarkIndex))
```

<a id="sym-1136730"></a>

## FBookmarkUI::GetJumpToTooltip

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 21 · function

```
FText FBookmarkUI::GetJumpToTooltip(const int32 BookmarkIndex)
```

AST · строки 21–24

```
23 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "JumpToBookmark_ToolTip", "Moves the viewport to the location and orientation stored at bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136731"></a>

## FBookmarkUI::GetJumpToLabel

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 26 · function

```
FText FBookmarkUI::GetJumpToLabel(const int32 BookmarkIndex)
```

AST · строки 26–29

```
28 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "JumpToBookmark", "Jump to Bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136732"></a>

## FBookmarkUI::GetPlainLabel

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 31 · function

```
FText FBookmarkUI::GetPlainLabel(const int32 BookmarkIndex)
```

AST · строки 31–34

```
33 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "Bookmark", "Bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136733"></a>

## FBookmarkUI::GetSetCommandName

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 36 · function

```
FName FBookmarkUI::GetSetCommandName(const int32 BookmarkIndex)
```

AST · строки 36–39

```
38 Возвращает FName(*FString::Printf(TEXT("SetBookmark%i"), BookmarkIndex))
```

<a id="sym-1136734"></a>

## FBookmarkUI::GetSetTooltip

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 41 · function

```
FText FBookmarkUI::GetSetTooltip(const int32 BookmarkIndex)
```

AST · строки 41–44

```
43 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "SetBookmark_ToolTip", "Stores the viewports location and orientation in bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136735"></a>

## FBookmarkUI::GetSetLabel

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 46 · function

```
FText FBookmarkUI::GetSetLabel(const int32 BookmarkIndex)
```

AST · строки 46–49

```
48 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "SetBookmark", "Set Bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136736"></a>

## FBookmarkUI::GetClearCommandName

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 51 · function

```
FName FBookmarkUI::GetClearCommandName(const int32 BookmarkIndex)
```

AST · строки 51–54

```
53 Возвращает FName(*FString::Printf(TEXT("ClearBookmark%i"), BookmarkIndex))
```

<a id="sym-1136737"></a>

## FBookmarkUI::GetClearTooltip

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 56 · function

```
FText FBookmarkUI::GetClearTooltip(const int32 BookmarkIndex)
```

AST · строки 56–59

```
58 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "ClearBookmark_ToolTip", "Clears the viewports location and orientation in bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136738"></a>

## FBookmarkUI::GetClearLabel

Source/Editor/UnrealEd/Public/Bookmarks/BookmarkUI.h, строка 61 · function

```
FText FBookmarkUI::GetClearLabel(const int32 BookmarkIndex)
```

AST · строки 61–64

```
63 Возвращает FText::Format(NSLOCTEXT("Bookmarks", "ClearBookmark", "Clear Bookmark {0}"), FText::AsNumber(BookmarkIndex))
```

<a id="sym-1136739"></a>

## IBookmarkTypeActions::~IBookmarkTypeActions

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeActions.h, строка 16 · prototype

```
IBookmarkTypeActions::~IBookmarkTypeActions()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136740"></a>

## IBookmarkTypeActions::GetBookmarkClass

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeActions.h, строка 22 · prototype

```
TSubclassOf<class UBookmarkBase> IBookmarkTypeActions::GetBookmarkClass()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136741"></a>

## IBookmarkTypeActions::InitFromViewport

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeActions.h, строка 30 · prototype

```
void IBookmarkTypeActions::InitFromViewport(class UBookmarkBase * InBookmark,class FEditorViewportClient & InViewportClient)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136742"></a>

## IBookmarkTypeActions::JumpToBookmark

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeActions.h, строка 39 · prototype

```
void IBookmarkTypeActions::JumpToBookmark(class UBookmarkBase * Bookmark,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,class FEditorViewportClient & InViewportClient)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136743"></a>

## IBookmarkTypeTools::~IBookmarkTypeTools

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 15 · prototype

```
IBookmarkTypeTools::~IBookmarkTypeTools()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136744"></a>

## IBookmarkTypeTools::Get

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 19 · prototype

```
IBookmarkTypeTools & IBookmarkTypeTools::Get()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116928)

<a id="sym-1136745"></a>

## IBookmarkTypeTools::GetMaxNumberOfBookmarks

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 26 · prototype

```
const uint32 IBookmarkTypeTools::GetMaxNumberOfBookmarks(const class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136746"></a>

## IBookmarkTypeTools::CheckBookmark

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 34 · prototype

```
const bool IBookmarkTypeTools::CheckBookmark(const uint32 InIndex,const class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136747"></a>

## IBookmarkTypeTools::CreateOrSetBookmark

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 42 · prototype

```
void IBookmarkTypeTools::CreateOrSetBookmark(const uint32 InIndex,class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136748"></a>

## IBookmarkTypeTools::CompactBookmarks

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 50 · prototype

```
void IBookmarkTypeTools::CompactBookmarks(class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136749"></a>

## IBookmarkTypeTools::JumpToBookmark

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 59 · prototype

```
void IBookmarkTypeTools::JumpToBookmark(const uint32 InIndex,const TSharedPtr<struct FBookmarkBaseJumpToSettings> InSettings,class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136750"></a>

## IBookmarkTypeTools::ClearBookmark

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 67 · prototype

```
void IBookmarkTypeTools::ClearBookmark(const uint32 InIndex,class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136751"></a>

## IBookmarkTypeTools::ClearAllBookmarks

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 74 · prototype

```
void IBookmarkTypeTools::ClearAllBookmarks(class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136752"></a>

## IBookmarkTypeTools::GetBookmarkClass

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 79 · prototype

```
const TSubclassOf<class UBookmarkBase> IBookmarkTypeTools::GetBookmarkClass(const class FEditorViewportClient * InViewportClient) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136753"></a>

## IBookmarkTypeTools::RegisterBookmarkTypeActions

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 86 · prototype

```
void IBookmarkTypeTools::RegisterBookmarkTypeActions(const TSharedRef<class IBookmarkTypeActions> & InActions)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136754"></a>

## IBookmarkTypeTools::UnregisterBookmarkTypeActions

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 93 · prototype

```
void IBookmarkTypeTools::UnregisterBookmarkTypeActions(const TSharedRef<class IBookmarkTypeActions> & InActions)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136755"></a>

## IBookmarkTypeTools::UpgradeBookmarks

Source/Editor/UnrealEd/Public/Bookmarks/IBookmarkTypeTools.h, строка 102 · prototype

```
void IBookmarkTypeTools::UpgradeBookmarks(class FEditorViewportClient * InViewportClient,class AWorldSettings * InWorldSettings) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136756"></a>

## FScopedBusyCursor::FScopedBusyCursor

Source/Editor/UnrealEd/Public/BusyCursor.h, строка 13 · prototype

```
FScopedBusyCursor::FScopedBusyCursor()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116929)

<a id="sym-1136757"></a>

## FScopedBusyCursor::~FScopedBusyCursor

Source/Editor/UnrealEd/Public/BusyCursor.h, строка 14 · prototype

```
FScopedBusyCursor::~FScopedBusyCursor()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116930)

<a id="sym-1136758"></a>

## FCameraControllerUserImpulseData::FCameraControllerUserImpulseData

Source/Editor/UnrealEd/Public/CameraController.h, строка 56 · function

```
FCameraControllerUserImpulseData::FCameraControllerUserImpulseData()
```

AST · строки 56–69

```
57 Инициализирует — : MoveForwardBackwardImpulse( 0.0f ), MoveRightLeftImpulse( 0.0f ), MoveWorldUpDownImpulse( 0.0f ), MoveLocalUpDownImpulse( 0.0f ), RotateYawImpulse( 0.0f ), RotatePitchImpulse( 0.0f ), RotateRollImpulse( 0.0f ), RotateYawVelocityModifier( 0.0f ), RotatePitchVelocityModifier( 0.0f ), RotateRollVelocityModifier( 0.0f ), ZoomOutInImpulse( 0.0f )
68 Пустое тело функции.
```

<a id="sym-1136759"></a>

## FCameraControllerUserImpulseData::HasMovement

Source/Editor/UnrealEd/Public/CameraController.h, строка 71 · function

```
bool FCameraControllerUserImpulseData::HasMovement() const
```

AST · строки 71–82

```
73 Возвращает RotateYawVelocityModifier != 0.0f || RotatePitchVelocityModifier != 0.0f || RotateRollVelocityModifier != 0.0f || MoveForwardBackwardImpulse != 0.0f || MoveRightLeftImpulse != 0.0f || MoveWorldUpDownImpulse != 0.0f || MoveLocalUpDownImpulse != 0.0f || ZoomOutInImpulse != 0.0f || HasRotationalImpulse()
```

<a id="sym-1136760"></a>

## FCameraControllerUserImpulseData::HasRotationalImpulse

Source/Editor/UnrealEd/Public/CameraController.h, строка 84 · function

```
bool FCameraControllerUserImpulseData::HasRotationalImpulse() const
```

AST · строки 84–89

```
86 Возвращает RotateYawImpulse != 0.0f || RotatePitchImpulse != 0.0f || RotateRollImpulse != 0.0f
```

<a id="sym-1136761"></a>

## FCameraControllerConfig::FCameraControllerConfig

Source/Editor/UnrealEd/Public/CameraController.h, строка 200 · function

```
FCameraControllerConfig::FCameraControllerConfig()
```

AST · строки 200–229

```
201 Инициализирует — : ImpulseDeadZoneAmount( 0.2f ), bUsePhysicsBasedMovement( true ), MovementAccelerationRate( 20000.0f ), MovementVelocityDampingAmount( 10.0f ), MaximumMovementSpeed( MAX_FLT ), bUsePhysicsBasedRotation( false ), bForceRotationalPhysics( false ), RotationAccelerationRate( 1600.0f ), RotationVelocityDampingAmount( 12.0f ), MaximumRotationSpeed( MAX_FLT ), MinimumAllowedPitchRotation( -90.0f ), MaximumAllowedPitchRotation( 90.0f ), bEnableFOVRecoil( true ), bUsePhysicsBasedFOV( true ), FOVAccelerationRate( 1200.0f ), FOVVelocityDampingAmount( 10.0f ), MaximumFOVSpeed( MAX_FLT ), MinimumAllowedFOV( 5.0f ), MaximumAllowedFOV( 170.0f ), TranslationMultiplier(1.0f), RotationMultiplier(1.0f), ZoomMultiplier(1.0f), PitchTrim(0.0f), bInvertX(false), bInvertY(false), bPlanarCamera(false), bLockedPitch(true)
228 Пустое тело функции.
```

<a id="sym-1136762"></a>

## FEditorCameraController::FEditorCameraController

Source/Editor/UnrealEd/Public/CameraController.h, строка 246 · prototype

```
FEditorCameraController::FEditorCameraController()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116931)

Комментарий исходника

```
Constructor
```

<a id="sym-1136763"></a>

## FEditorCameraController::~FEditorCameraController

Source/Editor/UnrealEd/Public/CameraController.h, строка 248 · prototype

```
FEditorCameraController::~FEditorCameraController()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136764"></a>

## FEditorCameraController::SetConfig

Source/Editor/UnrealEd/Public/CameraController.h, строка 251 · function

```
void FEditorCameraController::SetConfig(const FCameraControllerConfig & InConfig)
```

Выполняет присваивание Config из InConfig. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 251–254

```
253 Записывает в Config значение InConfig
```

<a id="sym-1136765"></a>

## FEditorCameraController::GetConfig

Source/Editor/UnrealEd/Public/CameraController.h, строка 258 · function

```
FCameraControllerConfig & FEditorCameraController::GetConfig()
```

Границы Ctags · строки 258–261

```
260 Возвращает Config
```

<a id="sym-1136766"></a>

## FEditorCameraController::AccessConfig

Source/Editor/UnrealEd/Public/CameraController.h, строка 265 · function

```
FCameraControllerConfig & FEditorCameraController::AccessConfig()
```

Границы Ctags · строки 265–268

```
267 Возвращает Config
```

<a id="sym-1136767"></a>

## FEditorCameraController::UpdateSimulation

Source/Editor/UnrealEd/Public/CameraController.h, строка 283 · prototype

```
void FEditorCameraController::UpdateSimulation(const FCameraControllerUserImpulseData & UserImpulseData,const float DeltaTime,const bool bAllowRecoilIfNoImpulse,const float MovementSpeedScale,FVector & InOutCameraPosition,FVector & InOutCameraEuler,float & InOutCameraFOV)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116932)

Комментарий исходника

```
Updates the position and orientation of the camera as well as other state (like velocity.)  Should be
called every frame.

@param	UserImpulseData			Input data from the user this frame
@param	DeltaTime				Time interval since last update
@param	bAllowRecoilIfNoImpulse	True if we should recoil FOV if needed
@param	MovementSpeedScale		Scales the speed of movement
@param	InOutCameraPosition		[in, out] Camera position
@param	InOutCameraEuler		[in, out] Camera orientation
@param	InOutCameraFOV			[in, out] Camera field of view
```

<a id="sym-1136768"></a>

## FEditorCameraController::IsRotating

Source/Editor/UnrealEd/Public/CameraController.h, строка 293 · prototype

```
bool FEditorCameraController::IsRotating(void) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116934)

Комментарий исходника

```
@return True if this camera currently has rotational velocity.
```

<a id="sym-1136769"></a>

## FEditorCameraController::ResetVelocity

Source/Editor/UnrealEd/Public/CameraController.h, строка 296 · prototype

```
void FEditorCameraController::ResetVelocity()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116933)

Комментарий исходника

```
Reset the different camera velocity.
```

<a id="sym-1136770"></a>

## FEditorCameraController::ApplyImpulseDeadZone

Source/Editor/UnrealEd/Public/CameraController.h, строка 307 · prototype

```
void FEditorCameraController::ApplyImpulseDeadZone(const FCameraControllerUserImpulseData & InUserImpulse,FCameraControllerUserImpulseData & OutUserImpulse,bool & bOutAnyImpulseData)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116935)

Комментарий исходника

```
Applies the dead zone setting to the incoming user impulse data

@param	InUserImpulse	Input user impulse data
@param	OutUserImpulse	[out] Output user impulse data with dead zone applied
@param	bOutAnyImpulseData	[out] True if there was any user impulse this frame
```

<a id="sym-1136771"></a>

## FEditorCameraController::UpdatePosition

Source/Editor/UnrealEd/Public/CameraController.h, строка 320 · prototype

```
void FEditorCameraController::UpdatePosition(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,const float MovementSpeedScale,const FVector & CameraEuler,FVector & InOutCameraPosition)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116936)

Комментарий исходника

```
Updates the camera position.  Called every frame by UpdateSimulation.

@param	UserImpulse				User impulse data for the current frame
@param	DeltaTime				Time interval
@param	MovementSpeedScale		Additional movement accel/speed scale
@param	CameraEuler				Current camera rotation
@param	InOutCameraPosition		[in, out] Camera position
```

<a id="sym-1136772"></a>

## FEditorCameraController::UpdateFOV

Source/Editor/UnrealEd/Public/CameraController.h, строка 330 · prototype

```
void FEditorCameraController::UpdateFOV(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,float & InOutCameraFOV)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116938)

Комментарий исходника

```
Update the field of view.  Called every frame by UpdateSimulation.

@param	UserImpulse		User impulse data for this frame
@param	DeltaTime		Time interval
@param	InOutCameraFOV	[in, out] Camera field of view
```

<a id="sym-1136773"></a>

## FEditorCameraController::ApplyRecoil

Source/Editor/UnrealEd/Public/CameraController.h, строка 341 · prototype

```
void FEditorCameraController::ApplyRecoil(const float DeltaTime,const bool bAllowRecoilIfNoImpulse,bool bAnyUserImpulse,float & InOutCameraFOV)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116939)

Комментарий исходника

```
Applies FOV recoil (if appropriate)

@param	DeltaTime					Time interval
@param	bAllowRecoilIfNoImpulse		Whether recoil should be allowed if there wasn't any user impulse
@param	bAnyUserImpulse				True if there was user impulse data this iteration
@param	InOutCameraFOV				[in, out] Camera field of view
```

<a id="sym-1136774"></a>

## FEditorCameraController::UpdateRotation

Source/Editor/UnrealEd/Public/CameraController.h, строка 351 · prototype

```
void FEditorCameraController::UpdateRotation(const FCameraControllerUserImpulseData & UserImpulse,const float DeltaTime,FVector & InOutCameraEuler)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116937)

Комментарий исходника

```
Updates the camera rotation.  Called every frame by UpdateSimulation.

@param	UserImpulse			User impulse data for this frame
@param	DeltaTime			Time interval
@param	InOutCameraEuler	[in, out] Camera rotation
```

<a id="sym-1136775"></a>

## UE::FChangeTransactor::FChangeTransactor

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 20 · function

```
UE::FChangeTransactor::FChangeTransactor()
```

AST · строки 20–20

```
20 Инициализирует — : TransactionObject(nullptr), PendingTransactionIndex(INDEX_NONE), TransactedChanges(0)
20 Пустое тело функции.
```

<a id="sym-1136776"></a>

## UE::FChangeTransactor::FChangeTransactor

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 21 · function

```
UE::FChangeTransactor::FChangeTransactor(UObject * InTransactionObject)
```

AST · строки 21–21

```
21 Инициализирует — : TransactionObject(InTransactionObject), PendingTransactionIndex(INDEX_NONE), TransactedChanges(0)
21 Пустое тело функции.
```

<a id="sym-1136777"></a>

## UE::FChangeTransactor::~FChangeTransactor

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 22 · prototype

```
UE::FChangeTransactor::~FChangeTransactor()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136778"></a>

## UE::FChangeTransactor::SetTransactionObject

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 29 · function

```
void UE::FChangeTransactor::SetTransactionObject(UObject * InTransactionObject)
```

AST · строки 29–33

```
31 Вызывает checkf(!IsTransactionPending(), TEXT("A transaction is still pending"))
32 Записывает в TransactionObject значение InTransactionObject
```

<a id="sym-1136779"></a>

## UE::FChangeTransactor::OpenTransaction

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 40 · function

```
void UE::FChangeTransactor::OpenTransaction(const FText & TransactionDescription)
```

AST · строки 40–50

```
42 Вызывает CheckTransactionObject()
43 Вызывает checkf(!IsTransactionPending(), TEXT("A transaction is already pending"))
45 Если (CanTransactChanges())
47   Записывает в CompoundChangeData значение MakeUnique<FCompoundChangeInput>()
48   Записывает в PendingTransactionIndex значение GEngine->BeginTransaction(TEXT("FChangeTransactor"), TransactionDescription, TransactionObject.Get())
```

<a id="sym-1136780"></a>

## UE::FChangeTransactor::CloseTransaction

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 56 · function

```
void UE::FChangeTransactor::CloseTransaction()
```

AST · строки 56–80

```
58 Вызывает CheckTransactionObject()
60 Вызывает checkf(IsTransactionPending(), TEXT("No transaction was previously opened"))
62 Если (CompoundChangeData->Subchanges.Num() > 0)
64   Если (GUndo)
66     Объявляет — TUniquePtr<FCompoundChange> CompoundAction = MakeUnique<FCompoundChange>(MoveTemp(*CompoundChangeData));
67     Вызывает check(GUndo != nullptr)
68     Вызывает GUndo->StoreUndo(TransactionObject.Get(), MoveTemp(CompoundAction))
72 Если (PendingTransactionIndex != -1)
74   Вызывает GEngine->EndTransaction()
77 Записывает в PendingTransactionIndex значение -1
78 Вызывает CompoundChangeData.Reset()
79 Записывает в TransactedChanges значение 0
```

<a id="sym-1136781"></a>

## UE::FChangeTransactor::IsTransactionPending

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 85 · function

```
bool UE::FChangeTransactor::IsTransactionPending()
```

AST · строки 85–88

```
87 Возвращает PendingTransactionIndex >= 0 && CompoundChangeData.IsValid()
```

<a id="sym-1136782"></a>

## UE::FChangeTransactor::AddTransactionChange

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 96 · function

```
void UE::FChangeTransactor::AddTransactionChange(TArgs &&...Args)
```

AST · строки 96–120

```
98 Операция — static_assert(TPointerIsConvertibleFromTo</*typename*/ T, FChange>::Value, "Invalid type T, not derived from FChange");
99 Объявляет — const bool bSwapBasedChange = TPointerIsConvertibleFromTo</*typename*/ T, FSwapChange>::Value;
101 Вызывает CheckTransactionObject()
103 Если (CanTransactChanges())
105   Вызывает checkf(IsTransactionPending(), TEXT("No transaction was previously opened"))
107   Объявляет — TUniquePtr<T> Change = MakeUnique<T>(Forward<TArgs>(Args)...);
109   Если (bSwapBasedChange && CompoundChangeData.IsValid())
111     Вызывает CompoundChangeData->Subchanges.Add(MoveTemp(Change))
113   Иначе
113     Если (GUndo)
115       Вызывает checkf(CompoundChangeData->Subchanges.Num() == 0, TEXT("Cannot mix FSwapChange and FCommandChange based transactions, the Swap-based changes will be compounded - causing the ordering to be invalid"))
116       Вызывает GUndo->StoreUndo(TransactionObject.Get(), MoveTemp(Change))
117       Операция — ++TransactedChanges
```

<a id="sym-1136783"></a>

## UE::FChangeTransactor::CanTransactChanges

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 122 · function

```
bool UE::FChangeTransactor::CanTransactChanges()
```

AST · строки 122–125

```
124 Возвращает GEngine && GEngine->CanTransact() && !GIsTransacting
```

<a id="sym-1136784"></a>

## UE::FChangeTransactor::CheckTransactionObject

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 127 · function

```
void UE::FChangeTransactor::CheckTransactionObject()
```

AST · строки 127–130

```
129 Вызывает checkf(TransactionObject.IsValid(), TEXT("No valid transaction object"))
```

<a id="sym-1136785"></a>

## UE::FScopedCompoundTransaction::FScopedCompoundTransaction

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 146 · function

```
UE::FScopedCompoundTransaction::FScopedCompoundTransaction(FChangeTransactor & InTransactor,const FText & InDescription)
```

AST · строки 146–153

```
146 Инициализирует — : Transactor(InTransactor), bCreated(false)
148 Если (FChangeTransactor::CanTransactChanges() && !Transactor.IsTransactionPending())
150   Вызывает Transactor.OpenTransaction(InDescription)
151   Записывает в bCreated значение true
```

<a id="sym-1136786"></a>

## UE::FScopedCompoundTransaction::~FScopedCompoundTransaction

Source/Editor/UnrealEd/Public/ChangeTransactor.h, строка 155 · function

```
UE::FScopedCompoundTransaction::~FScopedCompoundTransaction()
```

AST · строки 155–161

```
157 Если (bCreated)
159   Вызывает Transactor.CloseTransaction()
```

<a id="sym-1136787"></a>

## INodeNameAdapter::~INodeNameAdapter

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 24 · prototype

```
INodeNameAdapter::~INodeNameAdapter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136788"></a>

## INodeNameAdapter::GetActorNodeName

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 25 · function

```
FString INodeNameAdapter::GetActorNodeName(const AActor * InActor)
```

Возвращает результат InActor->GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает InActor->GetName()
```

<a id="sym-1136789"></a>

## INodeNameAdapter::AddFbxNode

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 26 · function

```
void INodeNameAdapter::AddFbxNode(UObject * InObject,fbxsdk::FbxNode * InFbxNode)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1136790"></a>

## INodeNameAdapter::GetFbxNode

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 27 · function

```
fbxsdk::FbxNode * INodeNameAdapter::GetFbxNode(UObject * InObject)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 27–27

```
27 Возвращает nullptr
```

<a id="sym-1136791"></a>

## FCinematicExporter::~FCinematicExporter

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 37 · prototype

```
FCinematicExporter::~FCinematicExporter()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136792"></a>

## FCinematicExporter::FillExportOptions

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 47 · prototype

```
void FCinematicExporter::FillExportOptions(bool bBatchMode,bool bShowOptionDialog,const FString & FullPath,bool & OutOperationCanceled,bool & bOutExportAll)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136793"></a>

## FCinematicExporter::CreateDocument

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 52 · prototype

```
void FCinematicExporter::CreateDocument()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136794"></a>

## FCinematicExporter::SetTransformBaking

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 54 · function

```
void FCinematicExporter::SetTransformBaking(bool bBakeTransforms)
```

Выполняет присваивание bBakeKeys из bBakeTransforms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bBakeKeys значение bBakeTransforms
```

<a id="sym-1136795"></a>

## FCinematicExporter::SetKeepHierarchy

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 59 · function

```
void FCinematicExporter::SetKeepHierarchy(bool bInKeepHierarchy)
```

Выполняет присваивание bKeepHierarchy из bInKeepHierarchy. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в bKeepHierarchy значение bInKeepHierarchy
```

<a id="sym-1136796"></a>

## FCinematicExporter::ExportLevelMesh

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 67 · prototype

```
void FCinematicExporter::ExportLevelMesh(ULevel * Level,bool bSelectedOnly,INodeNameAdapter & NodeNameAdapter,bool bSaveAnimSeq=true)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136797"></a>

## FCinematicExporter::ExportLight

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 72 · prototype

```
void FCinematicExporter::ExportLight(ALight * Actor,INodeNameAdapter & NodeNameAdapter)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136798"></a>

## FCinematicExporter::ExportCamera

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 77 · prototype

```
void FCinematicExporter::ExportCamera(ACameraActor * Actor,bool bExportComponents,INodeNameAdapter & NodeNameAdapter)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136799"></a>

## FCinematicExporter::ExportBrush

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 82 · prototype

```
void FCinematicExporter::ExportBrush(ABrush * Actor,UModel * Model,bool bConvertToStaticMesh,INodeNameAdapter & NodeNameAdapter)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136800"></a>

## FCinematicExporter::ExportStaticMesh

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 87 · prototype

```
void FCinematicExporter::ExportStaticMesh(AActor * Actor,UStaticMeshComponent * StaticMeshComponent,INodeNameAdapter & NodeNameAdapter)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136801"></a>

## FCinematicExporter::WriteToFile

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 92 · prototype

```
void FCinematicExporter::WriteToFile(const TCHAR * Filename)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136802"></a>

## FCinematicExporter::CloseDocument

Source/Editor/UnrealEd/Public/CinematicExporter.h, строка 97 · prototype

```
void FCinematicExporter::CloseDocument()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136803"></a>

## FClassIconFinder::FindIconForActors

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 26 · prototype

```
const FSlateBrush * FClassIconFinder::FindIconForActors(const TArray<TWeakObjectPtr<AActor>> & InActors,UClass * & CommonBaseClass)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116940)

Комментарий исходника

```
Find the best fitting small icon to use for the supplied actor array
```

<a id="sym-1136804"></a>

## FClassIconFinder::FindIconForActor

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 29 · prototype

```
const FSlateBrush * FClassIconFinder::FindIconForActor(const TWeakObjectPtr<const AActor> & InActor)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116942)

Комментарий исходника

```
Find the small icon to use for the supplied actor
```

<a id="sym-1136805"></a>

## FClassIconFinder::FindSlateIconForActor

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 32 · prototype

```
FSlateIcon FClassIconFinder::FindSlateIconForActor(const TWeakObjectPtr<const AActor> & InActor)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116941)

Комментарий исходника

```
Find the small icon to use for the supplied actor
```

<a id="sym-1136806"></a>

## FClassIconFinder::GetIconClassForBlueprint

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 35 · prototype

```
const UClass * FClassIconFinder::GetIconClassForBlueprint(const UBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116943)

Комментарий исходника

```
Utility function to convert a Blueprint into the most suitable class possible for use by the icon finder
```

<a id="sym-1136807"></a>

## FClassIconFinder::GetIconClassForAssetData

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 38 · prototype

```
const UClass * FClassIconFinder::GetIconClassForAssetData(const FAssetData & InAssetData,bool * bOutIsClassType=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116944)

Комментарий исходника

```
Utility function to convert an asset into the most suitable class possible for use by the icon finder
```

<a id="sym-1136808"></a>

## FClassIconFinder::FindThumbnailForClass

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 41 · function

```
const FSlateBrush * FClassIconFinder::FindThumbnailForClass(const UClass * InClass,const FName & InDefaultName=FName ())
```

AST · строки 41–44

```
43 Возвращает FSlateIconFinder::FindCustomIconBrushForClass(InClass, TEXT("ClassThumbnail"), InDefaultName)
```

<a id="sym-1136809"></a>

## FClassIconFinder::LookupBrush

Source/Editor/UnrealEd/Public/ClassIconFinder.h, строка 47 · prototype

```
const FSlateBrush * FClassIconFinder::LookupBrush(FName IconName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136810"></a>

## FAnalyzeReferencedContentStat::FAssetStatsBase::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 55 · function

```
bool FAnalyzeReferencedContentStat::FAssetStatsBase::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-1136811"></a>

## FAnalyzeReferencedContentStat::FAssetStatsBase::AddLevelInfo

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 67 · prototype

```
void FAnalyzeReferencedContentStat::FAssetStatsBase::AddLevelInfo(UPackage * LevelPackage,bool bAddPerLevelDataMap=false)
```

Комментарий исходника

```
This function fills up MapsUsedIn and LevelNameToInstanceCount if bAddPerLevelDataMap is true. 

@param	LevelPackage	Level Package this object belongs to
@param	bAddPerLevelDataMap	Set this to be true if you'd like to collect this stat per level (in the Level folder)
```

<a id="sym-1136812"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::FStaticMeshStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 76 · prototype

```
FAnalyzeReferencedContentStat::FStaticMeshStats::FStaticMeshStats(UStaticMesh * StaticMesh)
```

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1136813"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 83 · prototype

```
FString FAnalyzeReferencedContentStat::FStaticMeshStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136814"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 85 · prototype

```
FString FAnalyzeReferencedContentStat::FStaticMeshStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this StatMesh used within that level *
```

<a id="sym-1136815"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 87 · function

```
bool FAnalyzeReferencedContentStat::FStaticMeshStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–90

```
89 Возвращает true
```

<a id="sym-1136816"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 97 · prototype

```
FString FAnalyzeReferencedContentStat::FStaticMeshStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136817"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 103 · prototype

```
FString FAnalyzeReferencedContentStat::FStaticMeshStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136818"></a>

## FAnalyzeReferencedContentStat::FStaticMeshStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 109 · prototype

```
FString FAnalyzeReferencedContentStat::FStaticMeshStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FStaticMeshStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136819"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::FSkeletalMeshStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 147 · prototype

```
FAnalyzeReferencedContentStat::FSkeletalMeshStats::FSkeletalMeshStats(USkeletalMesh * SkeletalMesh)
```

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1136820"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 154 · prototype

```
FString FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136821"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 156 · prototype

```
FString FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this StatMesh used within that level *
```

<a id="sym-1136822"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 158 · function

```
bool FAnalyzeReferencedContentStat::FSkeletalMeshStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–161

```
160 Возвращает true
```

<a id="sym-1136823"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 168 · prototype

```
FString FAnalyzeReferencedContentStat::FSkeletalMeshStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136824"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 174 · prototype

```
FString FAnalyzeReferencedContentStat::FSkeletalMeshStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136825"></a>

## FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 180 · prototype

```
FString FAnalyzeReferencedContentStat::FSkeletalMeshStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FSkeletalMeshStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136826"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 226 · prototype

```
FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats(UModel * Model)
```

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1136827"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 227 · prototype

```
FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats(USkeletalMesh * SkeletalMesh,FAnalyzeReferencedContentStat::FSkeletalMeshStats * SkeletalMeshStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136828"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 228 · prototype

```
FAnalyzeReferencedContentStat::FPrimitiveStats::FPrimitiveStats(UStaticMesh * SkeletalMesh,FAnalyzeReferencedContentStat::FStaticMeshStats * StaticMeshStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136829"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 235 · prototype

```
FString FAnalyzeReferencedContentStat::FPrimitiveStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136830"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 237 · prototype

```
FString FAnalyzeReferencedContentStat::FPrimitiveStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this StatMesh used within that level *
```

<a id="sym-1136831"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 239 · function

```
bool FAnalyzeReferencedContentStat::FPrimitiveStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 239–242

```
241 Возвращает true
```

<a id="sym-1136832"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 249 · prototype

```
FString FAnalyzeReferencedContentStat::FPrimitiveStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136833"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 255 · prototype

```
FString FAnalyzeReferencedContentStat::FPrimitiveStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136834"></a>

## FAnalyzeReferencedContentStat::FPrimitiveStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 261 · prototype

```
FString FAnalyzeReferencedContentStat::FPrimitiveStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FPrimitiveStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136835"></a>

## FAnalyzeReferencedContentStat::FTextureStats::FTextureStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 283 · prototype

```
FAnalyzeReferencedContentStat::FTextureStats::FTextureStats(UTexture * Texture)
```

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1136836"></a>

## FAnalyzeReferencedContentStat::FTextureStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 290 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136837"></a>

## FAnalyzeReferencedContentStat::FTextureStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 292 · function

```
bool FAnalyzeReferencedContentStat::FTextureStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 292–295

```
294 Возвращает true
```

<a id="sym-1136838"></a>

## FAnalyzeReferencedContentStat::FTextureStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 302 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136839"></a>

## FAnalyzeReferencedContentStat::FTextureStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 308 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136840"></a>

## FAnalyzeReferencedContentStat::FTextureStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 314 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FTextureStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136841"></a>

## FAnalyzeReferencedContentStat::FParticleStats::FParticleStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 340 · prototype

```
FAnalyzeReferencedContentStat::FParticleStats::FParticleStats(UParticleSystem * ParticleSystem)
```

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1136842"></a>

## FAnalyzeReferencedContentStat::FParticleStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 347 · prototype

```
FString FAnalyzeReferencedContentStat::FParticleStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136843"></a>

## FAnalyzeReferencedContentStat::FParticleStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 349 · prototype

```
bool FAnalyzeReferencedContentStat::FParticleStats::ShouldLogStat() const
```

Комментарий исходника

```
@return true if this asset type should be logged
```

<a id="sym-1136844"></a>

## FAnalyzeReferencedContentStat::FParticleStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 356 · prototype

```
FString FAnalyzeReferencedContentStat::FParticleStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136845"></a>

## FAnalyzeReferencedContentStat::FParticleStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 362 · prototype

```
FString FAnalyzeReferencedContentStat::FParticleStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136846"></a>

## FAnalyzeReferencedContentStat::FParticleStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 368 · prototype

```
FString FAnalyzeReferencedContentStat::FParticleStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FParticleStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136847"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::FTextureToParticleSystemStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 405 · prototype

```
FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::FTextureToParticleSystemStats(UTexture * InTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136848"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::AddParticleSystem

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 406 · prototype

```
void FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::AddParticleSystem(UParticleSystem * InParticleSystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136849"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 413 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136850"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 415 · function

```
bool FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 415–418

```
417 Возвращает true
```

<a id="sym-1136851"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 425 · prototype

```
FString FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136852"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetParticleSystemsContainedInCount

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 427 · function

```
const int32 FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetParticleSystemsContainedInCount() const
```

Возвращает результат ParticleSystemsContainedIn.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает ParticleSystemsContainedIn.Num()
```

<a id="sym-1136853"></a>

## FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetParticleSystemContainedIn

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 432 · function

```
FString FAnalyzeReferencedContentStat::FTextureToParticleSystemStats::GetParticleSystemContainedIn(int32 Index) const
```

AST · строки 432–440

```
434 Если ((Index >= 0) && (Index < ParticleSystemsContainedIn.Num()))
436   Возвращает ParticleSystemsContainedIn[Index]
439 Возвращает TEXT("*** INVALID ***")
```

<a id="sym-1136854"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::FAnimSequenceStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 455 · prototype

```
FAnalyzeReferencedContentStat::FAnimSequenceStats::FAnimSequenceStats(UAnimSequence * Sequence)
```

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1136855"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 462 · prototype

```
FString FAnalyzeReferencedContentStat::FAnimSequenceStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136856"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 465 · prototype

```
FString FAnalyzeReferencedContentStat::FAnimSequenceStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this AnimStat used within that level *
```

<a id="sym-1136857"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 468 · function

```
bool FAnalyzeReferencedContentStat::FAnimSequenceStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 468–471

```
470 Возвращает true
```

<a id="sym-1136858"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 478 · prototype

```
FString FAnalyzeReferencedContentStat::FAnimSequenceStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136859"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 484 · prototype

```
FString FAnalyzeReferencedContentStat::FAnimSequenceStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136860"></a>

## FAnalyzeReferencedContentStat::FAnimSequenceStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 490 · prototype

```
FString FAnalyzeReferencedContentStat::FAnimSequenceStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FAnimSequenceStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136861"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::FLightingOptimizationStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 557 · prototype

```
FAnalyzeReferencedContentStat::FLightingOptimizationStats::FLightingOptimizationStats(AStaticMeshActor * StaticMeshActor)
```

Комментарий исходника

```
Constructor, initializing all members
```

<a id="sym-1136862"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 564 · prototype

```
FString FAnalyzeReferencedContentStat::FLightingOptimizationStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136863"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 566 · function

```
bool FAnalyzeReferencedContentStat::FLightingOptimizationStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 566–569

```
568 Возвращает true
```

<a id="sym-1136864"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 576 · prototype

```
FString FAnalyzeReferencedContentStat::FLightingOptimizationStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136865"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::CalculateLightmapLightingBytesUsed

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 583 · prototype

```
int32 FAnalyzeReferencedContentStat::FLightingOptimizationStats::CalculateLightmapLightingBytesUsed(int32 Width,int32 Height,int32 NumVertices,int32 UVChannelIndex)
```

Комментарий исходника

```
Assuming DXT1 lightmaps...
  4 bits/pixel * width * height = Highest MIP Level * 1.333 MIP Factor for approx usage for a full mip chain
  Either 1 or 3 textures if we're doing simple or directional (3-axis) lightmap
  Most lightmaps require a second UV channel which is probably an extra 4 bytes (2 floats compressed to SHORT)
```

<a id="sym-1136866"></a>

## FAnalyzeReferencedContentStat::FLightingOptimizationStats::CalculateLightingOptimizationInfo

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 594 · prototype

```
void FAnalyzeReferencedContentStat::FLightingOptimizationStats::CalculateLightingOptimizationInfo(ELightMapInteractionType LMType,int32 NumVertices,int32 Width,int32 Height,int32 TexCoordIndex,FLightingOptimizationStats & LOStats)
```

Комментарий исходника

```
For a given list of parameters, compute a full spread of potential savings values using vertex light, or 256, 128, 64, 32 pixel square light maps
 @param LMType - Current type of lighting being used
 @param NumVertices - Number of vertices in the given mesh
 @param Width - Width of current lightmap
 @param Height - Height of current lightmap
 @param TexCoordIndex - channel index of the uvs currently used for lightmaps
 @param LOI - A struct to be filled in by the function with the potential savings
```

<a id="sym-1136867"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::FSoundCueStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 621 · prototype

```
FAnalyzeReferencedContentStat::FSoundCueStats::FSoundCueStats(USoundCue * SoundCue)
```

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1136868"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 628 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundCueStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136869"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 630 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundCueStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this StatMesh used within that level *
```

<a id="sym-1136870"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 632 · function

```
bool FAnalyzeReferencedContentStat::FSoundCueStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 632–635

```
634 Возвращает true
```

<a id="sym-1136871"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 642 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundCueStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136872"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 648 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundCueStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136873"></a>

## FAnalyzeReferencedContentStat::FSoundCueStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 654 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundCueStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FSoundCueStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136874"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::FSoundWaveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 673 · prototype

```
FAnalyzeReferencedContentStat::FSoundWaveStats::FSoundWaveStats(USoundWave * SoundWave)
```

Комментарий исходника

```
Constructor, initializing all members.
```

<a id="sym-1136875"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 680 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundWaveStats::ToCSV() const
```

Комментарий исходника

```
Stringifies gathered stats in CSV format.

@return comma separated list of stats
```

<a id="sym-1136876"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::ToCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 682 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundWaveStats::ToCSV(const FString & LevelName) const
```

Комментарий исходника

```
This takes a LevelName and then looks for the number of Instances of this StatMesh used within that level *
```

<a id="sym-1136877"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::ShouldLogStat

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 684 · function

```
bool FAnalyzeReferencedContentStat::FSoundWaveStats::ShouldLogStat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 684–687

```
686 Возвращает true
```

<a id="sym-1136878"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::GetCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 694 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundWaveStats::GetCSVHeaderRow()
```

Комментарий исходника

```
Returns a header row for CSV

@return comma separated header row
```

<a id="sym-1136879"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::GetSummaryCSVHeaderRow

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 700 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundWaveStats::GetSummaryCSVHeaderRow()
```

Комментарий исходника

```
This is for summary
@return command separated summary CSV header row
```

<a id="sym-1136880"></a>

## FAnalyzeReferencedContentStat::FSoundWaveStats::ToSummaryCSV

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 706 · prototype

```
FString FAnalyzeReferencedContentStat::FSoundWaveStats::ToSummaryCSV(const FString & LevelName,const TMap<FString,FSoundWaveStats> & StatsData)
```

Комментарий исходника

```
This is for summary
@return command separated summary data row
```

<a id="sym-1136881"></a>

## FAnalyzeReferencedContentStat::GetTextureStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 728 · prototype

```
FTextureStats * FAnalyzeReferencedContentStat::GetTextureStats(UTexture * Texture)
```

Комментарий исходника

```
Retrieves/ creates texture stats associated with passed in texture.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	Texture		Texture to retrieve/ create texture stats for
@return	pointer to texture stats associated with texture
```

<a id="sym-1136882"></a>

## FAnalyzeReferencedContentStat::GetStaticMeshStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 738 · prototype

```
FStaticMeshStats * FAnalyzeReferencedContentStat::GetStaticMeshStats(UStaticMesh * StaticMesh,UPackage * LevelPackage)
```

Комментарий исходника

```
Retrieves/ creates static mesh stats associated with passed in static mesh.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	StaticMesh	Static mesh to retrieve/ create static mesh stats for
@return	pointer to static mesh stats associated with static mesh
```

<a id="sym-1136883"></a>

## FAnalyzeReferencedContentStat::GetPrimitiveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 748 · prototype

```
FPrimitiveStats * FAnalyzeReferencedContentStat::GetPrimitiveStats(UObject * Object,UPackage * LevelPackage)
```

Комментарий исходника

```
Retrieves/ creates static mesh stats associated with passed in primitive stats.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	Object	Object to retrieve/ create primitive stats for
@return	pointer to primitive stats associated with object (ModelComponent, TerrainComponent)
```

<a id="sym-1136884"></a>

## FAnalyzeReferencedContentStat::GetSkeletalMeshStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 758 · prototype

```
FSkeletalMeshStats * FAnalyzeReferencedContentStat::GetSkeletalMeshStats(USkeletalMesh * SkeletalMesh,UPackage * LevelPackage)
```

Комментарий исходника

```
Retrieves/ creates skeletal mesh stats associated with passed in skeletal mesh.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	SkeletalMesh	Skeletal mesh to retrieve/ create skeletal mesh stats for
@return	pointer to skeletal mesh stats associated with skeletal mesh
```

<a id="sym-1136885"></a>

## FAnalyzeReferencedContentStat::GetParticleStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 768 · prototype

```
FParticleStats * FAnalyzeReferencedContentStat::GetParticleStats(UParticleSystem * ParticleSystem)
```

Комментарий исходника

```
Retrieves/ creates particle stats associated with passed in particle system.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	ParticleSystem	Particle system to retrieve/ create static mesh stats for
@return	pointer to particle system stats associated with static mesh
```

<a id="sym-1136886"></a>

## FAnalyzeReferencedContentStat::GetTextureToParticleSystemStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 778 · prototype

```
FTextureToParticleSystemStats * FAnalyzeReferencedContentStat::GetTextureToParticleSystemStats(UTexture * InTexture)
```

Комментарий исходника

```
Retrieves/creates texture in particle system stats associated with the passed in texture.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	InTexture	The texture to retrieve/create stats for
@return	pointer to textureinparticlesystem stats
```

<a id="sym-1136887"></a>

## FAnalyzeReferencedContentStat::GetAnimSequenceStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 788 · prototype

```
FAnimSequenceStats * FAnalyzeReferencedContentStat::GetAnimSequenceStats(UAnimSequence * AnimSequence)
```

Комментарий исходника

```
Retrieves/ creates animation sequence stats associated with passed in animation sequence.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	AnimSequence	Anim sequence to retrieve/ create anim sequence stats for
@return	pointer to particle system stats associated with anim sequence
```

<a id="sym-1136888"></a>

## FAnalyzeReferencedContentStat::GetLightingOptimizationStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 799 · prototype

```
FLightingOptimizationStats * FAnalyzeReferencedContentStat::GetLightingOptimizationStats(AStaticMeshActor * ActorComponent)
```

Комментарий исходника

```
Retrieves/ creates lighting optimization stats associated with passed in static mesh actor.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	ActorComponent	Actor component to calculate potential light map savings stats for
@return	pointer to lighting optimization stats associated with this actor component
```

<a id="sym-1136889"></a>

## FAnalyzeReferencedContentStat::GetSoundCueStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 809 · prototype

```
FSoundCueStats * FAnalyzeReferencedContentStat::GetSoundCueStats(USoundCue * SoundCue,UPackage * LevelPackage)
```

Комментарий исходника

```
Retrieves/ creates sound cue stats associated with passed in sound cue.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	SoundCue	Sound cue  to retrieve/ create sound cue  stats for
@return				pointer to sound cue  stats associated with sound cue
```

<a id="sym-1136890"></a>

## FAnalyzeReferencedContentStat::GetSoundWaveStats

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 819 · prototype

```
FSoundWaveStats * FAnalyzeReferencedContentStat::GetSoundWaveStats(USoundWave * SoundWave,UPackage * LevelPackage)
```

Комментарий исходника

```
Retrieves/ creates sound cue stats associated with passed in sound cue.

@warning: returns pointer into TMap, only valid till next time Set is called

@param	SoundCue	Sound cue  to retrieve/ create sound cue  stats for
@return				pointer to sound cue  stats associated with sound cue
```

<a id="sym-1136891"></a>

## FAnalyzeReferencedContentStat::SetIgnoreObjectFlag

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 842 · function

```
void FAnalyzeReferencedContentStat::SetIgnoreObjectFlag(int32 IgnoreObjectFlag)
```

Выполняет присваивание IgnoreObjects из IgnoreObjectFlag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 842–842

```
842 Записывает в IgnoreObjects значение IgnoreObjectFlag
```

<a id="sym-1136892"></a>

## FAnalyzeReferencedContentStat::GetIgnoreObjectFlag

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 843 · function

```
int32 FAnalyzeReferencedContentStat::GetIgnoreObjectFlag()
```

AST · строки 843–843

```
843 Возвращает IgnoreObjects
```

<a id="sym-1136893"></a>

## FAnalyzeReferencedContentStat::InIgnoreObjectFlag

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 844 · function

```
bool FAnalyzeReferencedContentStat::InIgnoreObjectFlag(int32 IgnoreObjectFlag)
```

AST · строки 844–844

```
844 Возвращает !!(IgnoreObjects & IgnoreObjectFlag)
```

<a id="sym-1136894"></a>

## FAnalyzeReferencedContentStat::WriteOutAllAvailableStatData

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 846 · prototype

```
void FAnalyzeReferencedContentStat::WriteOutAllAvailableStatData(const FString & CSVDirectory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136895"></a>

## FAnalyzeReferencedContentStat::WriteOutCSVs

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 850 · prototype

```
void FAnalyzeReferencedContentStat::WriteOutCSVs(const TMap<FString,STAT_TYPE> & StatsData,const FString & CSVDirectory,const FString & StatsName)
```

Комментарий исходника

```
This will write out the specified Stats to the AnalyzeReferencedContentCSVs dir *
```

<a id="sym-1136896"></a>

## FAnalyzeReferencedContentStat::WriteOutSummaryCSVs

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 854 · prototype

```
void FAnalyzeReferencedContentStat::WriteOutSummaryCSVs(const TMap<FString,STAT_TYPE> & StatsData,const FString & CSVDirectory,const FString & StatsName)
```

Комментарий исходника

```
This will write out the summary Stats to the AnalyzeReferencedContentCSVs dir *
```

<a id="sym-1136897"></a>

## FAnalyzeReferencedContentStat::WriteOutCSVsPerLevel

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 857 · prototype

```
void FAnalyzeReferencedContentStat::WriteOutCSVsPerLevel(const TMap<FString,STAT_TYPE> & StatsData,const FString & CSVDirectory,const FString & StatsName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136898"></a>

## FAnalyzeReferencedContentStat::GetTotalCountPerLevel

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 860 · prototype

```
int32 FAnalyzeReferencedContentStat::GetTotalCountPerLevel(const TMap<FString,STAT_TYPE> & StatsData,const FString & LevelName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136899"></a>

## FAnalyzeReferencedContentStat::WriteOutSummary

Source/Editor/UnrealEd/Public/Commandlets/AnalyzeReferencedContentStat.h, строка 862 · prototype

```
void FAnalyzeReferencedContentStat::WriteOutSummary(const FString & CSVDirectory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1136900"></a>

## FAssetRegistryGenerator::FAssetRegistryGenerator

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 45 · prototype

```
FAssetRegistryGenerator::FAssetRegistryGenerator(const ITargetPlatform * InPlatform)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116974)

Комментарий исходника

```
Constructor
```

<a id="sym-1136901"></a>

## FAssetRegistryGenerator::~FAssetRegistryGenerator

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 50 · prototype

```
FAssetRegistryGenerator::~FAssetRegistryGenerator()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116975)

Комментарий исходника

```
Destructor
```

<a id="sym-1136902"></a>

## FAssetRegistryGenerator::Initialize

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 52 · prototype

```
void FAssetRegistryGenerator::Initialize()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117006)

<a id="sym-1136903"></a>

## FAssetRegistryGenerator::InitializeAssetRegistryForCookOnTheFly

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 57 · prototype

```
void FAssetRegistryGenerator::InitializeAssetRegistryForCookOnTheFly(const FAssetRegistrySerializationOptions & DevelopmentSaveOptions)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117007)

Комментарий исходника

```
Called at the beginning of CookOnTheFly to bootstrap the targetplatform's AssetRegistry by copying it from the
editor's AssetRegistry.
```

<a id="sym-1136904"></a>

## FAssetRegistryGenerator::GetTargetPlatform

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 59 · function

```
const ITargetPlatform * FAssetRegistryGenerator::GetTargetPlatform() const
```

AST · строки 59–59

```
59 Возвращает TargetPlatform
```

<a id="sym-1136905"></a>

## FAssetRegistryGenerator::SetPreviousAssetRegistry

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 124 · prototype

```
void FAssetRegistryGenerator::SetPreviousAssetRegistry(TUniquePtr<FAssetRegistryState> && PreviousState)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116991)

Комментарий исходника

```
Sets asset registry from a previous run that is used for incremental cooking.
```

<a id="sym-1136906"></a>

## FAssetRegistryGenerator::ComputePackageDifferences

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 133 · prototype

```
void FAssetRegistryGenerator::ComputePackageDifferences(const FComputeDifferenceOptions & Options,const FAssetRegistryState & PreviousState,FAssetRegistryDifference & OutDifference)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117010)

Комментарий исходника

```
Computes differences between the current asset registry state and the provided previous state.

@param Options options to use when computing the differences
@param PreviousAssetPackageDataMap previously cooked asset package data
@param OutDifference the differences between the current and the previous state
```

<a id="sym-1136907"></a>

## FAssetRegistryGenerator::ReportGeneratorPackages

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 137 · prototype

```
void FAssetRegistryGenerator::ReportGeneratorPackages(const FAssetRegistryState & PreviousState,TMap<FName,FGeneratorPackageInfo> & OutGeneratorPackages,int32 & OutNumNeverCookPlaceHolderPackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117016)

Комментарий исходника

```
Reads Generator packages and other cooking data from the previous incrementalcook's DevelopmentAssetRegistry.
```

<a id="sym-1136908"></a>

## FAssetRegistryGenerator::RemoveStalePackages

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 144 · prototype

```
void FAssetRegistryGenerator::RemoveStalePackages(const TMap<FName,UE::Cook::Artifact::FOplogPackageData> & OplogPackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117019)

Комментарий исходника

```
Given the list of packages still in the oplog, remove any packages from the AssetRegistryState that are no longer
in the oplog (they were not referenced in the current session and were pruned for being too old or invalid).
```

<a id="sym-1136909"></a>

## FAssetRegistryGenerator::AddGlobalsToCookedAssetRegistry

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 150 · prototype

```
void FAssetRegistryGenerator::AddGlobalsToCookedAssetRegistry(UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117021)

Комментарий исходника

```
Add or update data in the generated AssetRegistry for non-package data such as management references from
PrimaryAssets and /Script PackageDatas.
```

<a id="sym-1136910"></a>

## FAssetRegistryGenerator::FinalizeChunkIDs

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 169 · prototype

```
void FAssetRegistryGenerator::FinalizeChunkIDs(const TSet<FName> & CookedPackages,const TSet<FName> & DevelopmentOnlyPackages,UE::Cook::FCookSandbox & InSandboxFile,bool bGenerateStreamingInstallManifest,const TSet<FName> & StartupPackages,const FAssetRegistrySerializationOptions & DevelopmentSaveOptions)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117023)

Комментарий исходника

```
FinalizeChunkIDs 
Create the list of packages to store in each Chunk; each Chunk corresponds to a pak file, or group of pak files if the chunk is split.
Each package may be in multiple chunks. The selection of chunks for each package is based on
ChunkIds explicitly assigned to the package in the editor (UPackage::GetChunkIds()) and
on assignment rules defined by the AssetManager

@param CookedPackages list of packages which were cooked
@param DevelopmentOnlyPackages list of packages that were specifically not cooked, but to add to the development asset registry
@param InSandboxFile sandbox to load/save data
@param bGenerateStreamingInstallManifest should we build a streaming install manifest
       If false, no manifest is written and all packages are implicitly assigned to chunk 0 by the automation tool.
       If true, packages are assigned to chunks based on settings (possibly all in chunk 0 if settings are empty)
       and a manifest of packagenames is written for each chunk
@param StartupPackages The packages the cooker recorded as being loaded at startup.
       These packages have special chunk rules.
```

<a id="sym-1136911"></a>

## FAssetRegistryGenerator::RegisterChunkDataGenerator

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 177 · prototype

```
void FAssetRegistryGenerator::RegisterChunkDataGenerator(TSharedRef<IChunkDataGenerator> InChunkDataGenerator)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117025)

Комментарий исходника

```
Register a chunk data generator with this generator.
@note Should be called prior to SaveManifests.
```

<a id="sym-1136912"></a>

## FAssetRegistryGenerator::PreSave

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 183 · prototype

```
void FAssetRegistryGenerator::PreSave(const TSet<FName> & InCookedPackages)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117026)

Комментарий исходника

```
PreSave
Notify generator that we are about to save the registry and chunk manifests
```

<a id="sym-1136913"></a>

## FAssetRegistryGenerator::PostSave

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 189 · prototype

```
void FAssetRegistryGenerator::PostSave()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117027)

Комментарий исходника

```
PostSave
Notify generator that we are finished saving registry
```

<a id="sym-1136914"></a>

## FAssetRegistryGenerator::ContainsMap

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 198 · prototype

```
bool FAssetRegistryGenerator::ContainsMap(const FName & PackageName) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116998)

Комментарий исходника

```
ContainsMap
Does this package contain a map file (determined by finding if this package contains a UWorld / ULevel object)

@param PackageName long package name of the package we want to determine if contains a map 
@return return if the package contains a UWorld / ULevel object (contains a map)
```

<a id="sym-1136915"></a>

## FAssetRegistryGenerator::GetAssetPackageData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 203 · prototype

```
FAssetPackageData * FAssetRegistryGenerator::GetAssetPackageData(const FName & PackageName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116999)

Комментарий исходника

```
Returns editable version of the asset package state being generated
```

<a id="sym-1136916"></a>

## FAssetRegistryGenerator::CleanManifestDirectories

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 208 · prototype

```
bool FAssetRegistryGenerator::CleanManifestDirectories(UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116990)

Комментарий исходника

```
Deletes temporary manifest directories.
```

<a id="sym-1136917"></a>

## FAssetRegistryGenerator::SaveManifests

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 218 · prototype

```
bool FAssetRegistryGenerator::SaveManifests(UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS,int64 InOverrideChunkSize=0,const TCHAR * InManifestSubDir=nullptr)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116997)

Комментарий исходника

```
Saves all generated manifests for each target platform.

@param InOverrideChunkSize the ChunkSize used during chunk division.
       If greater than 0, this overrides the default chunksize derived from the platform.
@param InManifestSubDir If non-null, the manifests are written into this subpath
       of the usual location.
```

<a id="sym-1136918"></a>

## FAssetRegistryGenerator::SaveAssetRegistry

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 224 · prototype

```
bool FAssetRegistryGenerator::SaveAssetRegistry(const FString & SandboxPath,bool bSerializeDevelopmentAssetRegistry,bool bForceNoFilterAssets,uint64 & OutDevelopmentAssetRegistryHash,const TSet<FName> & CookedPackages,const FAssetRegistrySerializationOptions & DevelopmentSaveOptions)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117029)

Комментарий исходника

```
Saves generated asset registry data for each platform.
```

<a id="sym-1136919"></a>

## FAssetRegistryGenerator::WriteCookerOpenOrder

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 231 · prototype

```
bool FAssetRegistryGenerator::WriteCookerOpenOrder(UE::Cook::FCookSandbox & InSandboxFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117033)

Комментарий исходника

```
Writes out CookerOpenOrder.log file
```

<a id="sym-1136920"></a>

## FAssetRegistryGenerator::AddAssetToFileOrderRecursive

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 242 · prototype

```
void FAssetRegistryGenerator::AddAssetToFileOrderRecursive(const FName & InPackageName,TArray<FName> & OutFileOrder,TSet<FName> & OutEncounteredNames,const TSet<FName> & InPackageNameSet,const TSet<FName> & InTopLevelAssets)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117028)

Комментарий исходника

```
Follows an assets dependency chain to build up a list of package names in the same order as the runtime would attempt to load them

@param InPackageName - The name of the package containing the asset to (potentially) add to the file order
@param OutFileOrder - Output array which collects the package names, maintaining order
@param OutEncounteredArray - Temporary collection of package names we've seen. Similar to OutFileOrder but updated BEFORE following dependencies so as to avoid circular references
@param InPackageNameSet - The source package name list. Used to distinguish between dependencies on other packages and internal objects
@param InTopLevelAssets - Names of packages containing top level assets such as maps
```

<a id="sym-1136921"></a>

## FAssetRegistryGenerator::GetPakchunkIndex

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 250 · prototype

```
int32 FAssetRegistryGenerator::GetPakchunkIndex(int32 ChunkId) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117052)

Комментарий исходника

```
Get pakchunk file index from ChunkID

@param ChunkID
@return Index of target pakchunk file
```

<a id="sym-1136922"></a>

## FAssetRegistryGenerator::UpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 260 · prototype

```
void FAssetRegistryGenerator::UpdateAssetRegistryData(FName PackageName,const UPackage * Package,UE::Cook::ECookResult CookResult,FSavePackageResultStruct * SavePackageResult,TOptional<TArray<FAssetData>> && AssetDatasFromSave,TOptional<FAssetPackageData> && OverrideAssetPackageData,TOptional<TArray<FAssetDependency>> && OverridePackageDependencies,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117053)

Комментарий исходника

```
Attempts to update the metadata for a package in an asset registry generator.
This is only called for CookByTheBook.

@param Package The package to update info on
@param SavePackageResult The metadata to associate with the given package name
@param bIncludeOnlyDiskAssets Include only disk assets or else also enumerate memory assets
```

<a id="sym-1136923"></a>

## FAssetRegistryGenerator::UpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 266 · prototype

```
void FAssetRegistryGenerator::UpdateAssetRegistryData(UE::Cook::FMPCollectorServerMessageContext & Context,UE::Cook::FAssetRegistryPackageMessage && Message,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117061)

<a id="sym-1136924"></a>

## FAssetRegistryGenerator::UpdateAssetManagerDatabase

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 273 · prototype

```
void FAssetRegistryGenerator::UpdateAssetManagerDatabase()
```

[Разбор связанной реализации](symbols-1117.md#sym-1116973)

Комментарий исходника

```
Check config to see whether chunk assignments use the AssetManager. If so, run the once-per-process construction
of ManageReferences and store them in the global AssetRegistry.
```

<a id="sym-1136925"></a>

## FAssetRegistryGenerator::AddChunkIdStringOverride

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 276 · prototype

```
void FAssetRegistryGenerator::AddChunkIdStringOverride(const int32 ChunkId,const FString & OverrideName)
```

Комментарий исходника

```
Sets the generated pak chunk to be named the given OverrideName rather than the chunkId. This does not update the internal asset registry number only the generated pak chunk file name.
```

<a id="sym-1136926"></a>

## FAssetRegistryGenerator::ClearChunkIdOverride

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 279 · prototype

```
bool FAssetRegistryGenerator::ClearChunkIdOverride(const int32 ChunkId)
```

Комментарий исходника

```
Removes the String Override for the given ChunkId. Returns true if an override was removed.
```

<a id="sym-1136927"></a>

## FAssetRegistryGenerator::UpdateAssetPackageFlags

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 291 · prototype

```
bool FAssetRegistryGenerator::UpdateAssetPackageFlags(const FName & PackageName,const uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117069)

Комментарий исходника

```
Updates all asset package flags in the specified package

@param PackageName The name of the package
@param PackageFlags Package flags to set
@return True if any assets exists in the package
```

<a id="sym-1136928"></a>

## FAssetRegistryGenerator::RecordUpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 293 · prototype

```
UE::Cook::FAssetRegistryPackageMessage FAssetRegistryGenerator::RecordUpdateAssetRegistryData(FName PackageName,const ITargetPlatform * TargetPlatform,UE::Cook::ECookResult CookResult,FSavePackageResultStruct * SavePackageResult,TOptional<TArray<FAssetData>> && AssetDatasFromSave,TOptional<FAssetPackageData> && OverrideAssetPackageData,TOptional<TArray<FAssetDependency>> && OverridePackageDependencies)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117054)

<a id="sym-1136929"></a>

## FAssetRegistryGenerator::StoreUpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 299 · prototype

```
void FAssetRegistryGenerator::StoreUpdateAssetRegistryData(FName PackageName,UE::Cook::FAssetRegistryPackageMessage && Message)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117055)

<a id="sym-1136930"></a>

## FAssetRegistryGenerator::RemovePackageAssetsThatDoNotExistInCookedPackage

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 301 · prototype

```
void FAssetRegistryGenerator::RemovePackageAssetsThatDoNotExistInCookedPackage(FName PackageName,const TArray<FAssetData> & AssetDatasFromSave,bool bCookSucceeded)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117056)

Комментарий исходника

```
Delete Assets we copied from the global AssetRegistry that no longer exist in the cook save of the package.
```

<a id="sym-1136931"></a>

## FAssetRegistryGenerator::SetOverridePackageDependencies

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 303 · prototype

```
void FAssetRegistryGenerator::SetOverridePackageDependencies(FName PackageName,TConstArrayView<FAssetDependency> OverridePackageDependencies)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117060)

<a id="sym-1136932"></a>

## FAssetRegistryGenerator::ComputePackageDifferences_IsPackageFileUnchanged

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 305 · prototype

```
bool FAssetRegistryGenerator::ComputePackageDifferences_IsPackageFileUnchanged(const FComputeDifferenceOptions & Options,FName PackageName,const FAssetPackageData & CurrentPackageData,const FAssetPackageData & PreviousPackageData)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117012)

<a id="sym-1136933"></a>

## FAssetRegistryGenerator::CopyAssetPackageDataForIncrementalCook

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 312 · prototype

```
FAssetPackageData FAssetRegistryGenerator::CopyAssetPackageDataForIncrementalCook(const FAssetPackageData & Source)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117013)

Комментарий исходника

```
When copying AssetPackageData from the previous saved development assetregistry into the
FGeneratorPackageInfo returned from ComputePackageDifferences that are used for incremental cook,
we only need a subset of the data; we skip copying the portions we don't need to improve performance.
```

<a id="sym-1136934"></a>

## FAssetRegistryGenerator::GetPakChunkIdToStringOverrideMap

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 356 · prototype

```
TMap<int32,FString> FAssetRegistryGenerator::GetPakChunkIdToStringOverrideMap()
```

[Разбор связанной реализации](symbols-1117.md#sym-1117000)

Комментарий исходника

```
Gets the chunkId -> String map from the asset manager
Wrapper function to confirm and error when there's an invalid characters used.
```

<a id="sym-1136935"></a>

## FAssetRegistryGenerator::GetPakChunkNameForId

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 365 · prototype

```
FString FAssetRegistryGenerator::GetPakChunkNameForId(const TMap<int32,FString> & ChunkIdToStringOveride,const int32 PakChunkId)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117002)

Комментарий исходника

```
Returns the PakChunkName for the given chunk id.
When a PakChunkId is overridden name will be wrapped by the Delimiter - so that there is an agreed format for regexing on later when loading these.
Paks will fall into the format of:
PakChunk0.pak
PakChunk-MyName-.pak
```

<a id="sym-1136936"></a>

## FAssetRegistryGenerator::GetPakChunkNameForId

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 366 · prototype

```
FString FAssetRegistryGenerator::GetPakChunkNameForId(const int32 PakChunkId)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117001)

<a id="sym-1136937"></a>

## FAssetRegistryGenerator::UpdateCollectionAssetData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 372 · prototype

```
void FAssetRegistryGenerator::UpdateCollectionAssetData()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117003)

Комментарий исходника

```
Updates AssetData with TagsAndValues corresponding to any collections 
flagged for inclusion as asset registry tags.
```

<a id="sym-1136938"></a>

## FAssetRegistryGenerator::AddPackageToManifest

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 381 · prototype

```
void FAssetRegistryGenerator::AddPackageToManifest(const FString & PackageSandboxPath,FName PackageName,int32 ChunkId)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117042)

Комментарий исходника

```
Adds a package to chunk manifest

@param The sandbox filepath of the package
@param The package name
@param The ID of the chunk to assign it to
```

<a id="sym-1136939"></a>

## FAssetRegistryGenerator::RemovePackageFromManifest

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 389 · prototype

```
void FAssetRegistryGenerator::RemovePackageFromManifest(FName PackageName,int32 ChunkId)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117043)

Комментарий исходника

```
Remove a package from a chunk manifest. Does nothing if package doesn't exist in chunk.

@param The package name
@param The ID of the chunk to assign it to
```

<a id="sym-1136940"></a>

## FAssetRegistryGenerator::FixupPackageDependenciesForChunks

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 396 · prototype

```
void FAssetRegistryGenerator::FixupPackageDependenciesForChunks(UE::Cook::FCookSandbox & InSandboxFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117048)

Комментарий исходника

```
Walks the dependency graph of assets and assigns packages to correct chunks.

@param the InSandboxFile used during cook
```

<a id="sym-1136941"></a>

## FAssetRegistryGenerator::InjectEncryptionData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 401 · prototype

```
void FAssetRegistryGenerator::InjectEncryptionData(FAssetRegistryState & TargetState)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116992)

Комментарий исходника

```
Attaches encryption key guids into the registry data for encrypted primary assets
```

<a id="sym-1136942"></a>

## FAssetRegistryGenerator::AddPackageToChunk

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 403 · prototype

```
void FAssetRegistryGenerator::AddPackageToChunk(FChunkPackageSet & ThisPackageSet,FName InPkgName,const FString & InSandboxFile,int32 PakchunkIndex,UE::Cook::FCookSandbox & SandboxPlatformFile)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117046)

<a id="sym-1136943"></a>

## FAssetRegistryGenerator::GetChunkManifestDirectory

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 407 · prototype

```
FString FAssetRegistryGenerator::GetChunkManifestDirectory(UCookOnTheFlyServer & COTFS) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117047)

Комментарий исходника

```
The output path for this generator's platform where chunk manifests are written for use during staging.
```

<a id="sym-1136944"></a>

## FAssetRegistryGenerator::GetMaxChunkSizePerPlatform

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 410 · prototype

```
int64 FAssetRegistryGenerator::GetMaxChunkSizePerPlatform(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116979)

Комментарий исходника

```
Returns the config-driven max size of a chunk for the given platform, or -1 for no limit.
```

<a id="sym-1136945"></a>

## FAssetRegistryGenerator::GetExistingPackageChunkAssignments

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 413 · prototype

```
TArray<int32> FAssetRegistryGenerator::GetExistingPackageChunkAssignments(FName PackageFName,const TSet<FName> & StartupPackages)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116980)

Комментарий исходника

```
Returns an array of chunks ID for a package name that have been assigned during the cook process.
```

<a id="sym-1136946"></a>

## FAssetRegistryGenerator::GetExplicitChunkIDs

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 419 · prototype

```
TArray<int32> FAssetRegistryGenerator::GetExplicitChunkIDs(const FName & PackageFName)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116981)

Комментарий исходника

```
Get chunks IDs for a package that were assigned to the package in the editor from AssetFileContextMenu.
These explicit chunkids are unioned with the chunkids calculated by the AssetManager.
```

<a id="sym-1136947"></a>

## FAssetRegistryGenerator::CalculateChunkIdsAndAssignToManifest

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 422 · prototype

```
void FAssetRegistryGenerator::CalculateChunkIdsAndAssignToManifest(const FName & PackageFName,const FString & PackagePathName,const FString & SandboxFilename,const FString & LastLoadedMapName,UE::Cook::FCookSandbox & InSandboxFile,const TSet<FName> & StartupPackages)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116989)

Комментарий исходника

```
Calculate the final ChunkIds used by the package and store the package in the manifest for each of those chunks.
```

<a id="sym-1136948"></a>

## FAssetRegistryGenerator::ShouldPlatformGenerateStreamingInstallManifest

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 427 · prototype

```
bool FAssetRegistryGenerator::ShouldPlatformGenerateStreamingInstallManifest(const ITargetPlatform * Platform) const
```

[Разбор связанной реализации](symbols-1117.md#sym-1116976)

Комментарий исходника

```
Returns true if the specific platform desires multiple chunks suitable for streaming install
```

<a id="sym-1136949"></a>

## FAssetRegistryGenerator::GenerateStreamingInstallManifest

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 430 · prototype

```
bool FAssetRegistryGenerator::GenerateStreamingInstallManifest(int64 InOverrideChunkSize,const TCHAR * InManifestSubDir,UE::Cook::FCookSandbox & InSandboxFile,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1117.md#sym-1116984)

Комментарий исходника

```
Generates and saves streaming install chunk manifest
```

<a id="sym-1136950"></a>

## FAssetRegistryGenerator::GatherAllPackageDependencies

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 434 · prototype

```
bool FAssetRegistryGenerator::GatherAllPackageDependencies(FName PackageName,TArray<FName> & DependentPackageNames)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117038)

Комментарий исходника

```
Gather a list of dependencies required by to completely load this package
```

<a id="sym-1136951"></a>

## FAssetRegistryGenerator::GetPackageDependencyChain

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 437 · prototype

```
bool FAssetRegistryGenerator::GetPackageDependencyChain(FName SourcePackage,FName TargetPackage,TSet<FName> & VisitedPackages,TArray<FName> & OutDependencyChain)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117036)

Комментарий исходника

```
Gather the list of dependencies that link the source to the target.  Output array includes the target
```

<a id="sym-1136952"></a>

## FAssetRegistryGenerator::GetPackageDependencies

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 440 · prototype

```
bool FAssetRegistryGenerator::GetPackageDependencies(FName PackageName,TArray<FName> & DependentPackageNames,UE::AssetRegistry::EDependencyQuery InDependencyQuery)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117037)

Комментарий исходника

```
Get an array of Packages this package will import
```

<a id="sym-1136953"></a>

## FAssetRegistryGenerator::GenerateAssetChunkInformationCSV

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 443 · prototype

```
bool FAssetRegistryGenerator::GenerateAssetChunkInformationCSV(const FString & OutputPath,bool bWriteIndividualFiles=false)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117041)

Комментарий исходника

```
Save a CSV dump of chunk asset information, if bWriteIndividualFiles is true it writes a CSV per chunk in addition to AllChunksInfo
```

<a id="sym-1136954"></a>

## FAssetRegistryGenerator::SubtractParentChunkPackagesFromChildChunks

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 446 · prototype

```
void FAssetRegistryGenerator::SubtractParentChunkPackagesFromChildChunks(const FChunkDependencyTreeNode & Node,const TSet<FName> & CumulativeParentPackages,TArray<TArray<FName>> & OutPackagesMovedBetweenChunks)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117044)

Комментарий исходника

```
Recursively remove redundant packages from child chunks based on the chunk dependency tree.
```

<a id="sym-1136955"></a>

## FAssetRegistryGenerator::CheckChunkAssetsAreNotInChild

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 450 · prototype

```
bool FAssetRegistryGenerator::CheckChunkAssetsAreNotInChild(const FChunkDependencyTreeNode & Node)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117045)

Комментарий исходника

```
Helper function to verify Chunk asset assignment is valid
```

<a id="sym-1136956"></a>

## FAssetRegistryGenerator::InitializeChunkIdPakchunkIndexMapping

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 453 · prototype

```
void FAssetRegistryGenerator::InitializeChunkIdPakchunkIndexMapping()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117070)

Комментарий исходника

```
Initialize ChunkIdPakchunkIndexMapping and PakchunkIndexChunkIdMapping.
```

<a id="sym-1136957"></a>

## FAssetRegistryGenerator::GetGeneratorPackage

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 459 · prototype

```
FName FAssetRegistryGenerator::GetGeneratorPackage(FName PackageName,const FAssetRegistryState & InState,UE::AssetRegistry::EDependencyProperty & OutDependencyPropertyOfGenerator)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117014)

Комментарий исходника

```
If InState records PackageName is generated, return the name of the Generator and the property flags of the Generator's
AssetRegistry dependency upon the generated package, otherwise return NAME_None and EDependencyProperty::None.
```

<a id="sym-1136958"></a>

## UE::Cook::IAssetRegistryReporter::~IAssetRegistryReporter

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 471 · prototype

```
UE::Cook::IAssetRegistryReporter::~IAssetRegistryReporter()
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136959"></a>

## UE::Cook::IAssetRegistryReporter::UpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 473 · prototype

```
void UE::Cook::IAssetRegistryReporter::UpdateAssetRegistryData(FName PackageName,const UPackage * Package,UE::Cook::ECookResult CookResult,FSavePackageResultStruct * SavePackageResult,TOptional<TArray<FAssetData>> && AssetDatasFromSave,TOptional<FAssetPackageData> && OverrideAssetPackageData,TOptional<TArray<FAssetDependency>> && OverridePackageDependencies,UCookOnTheFlyServer & COTFS)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136960"></a>

## UE::Cook::FAssetRegistryReporterLocal::FAssetRegistryReporterLocal

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 484 · function

```
UE::Cook::FAssetRegistryReporterLocal::FAssetRegistryReporterLocal(FAssetRegistryGenerator & InGenerator)
```

AST · строки 484–487

```
485 Инициализирует — : Generator(InGenerator)
486 Пустое тело функции.
```

<a id="sym-1136961"></a>

## UE::Cook::FAssetRegistryReporterLocal::UpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 489 · function

```
void UE::Cook::FAssetRegistryReporterLocal::UpdateAssetRegistryData(FName PackageName,const UPackage * Package,UE::Cook::ECookResult CookResult,FSavePackageResultStruct * SavePackageResult,TOptional<TArray<FAssetData>> && AssetDatasFromSave,TOptional<FAssetPackageData> && OverrideAssetPackageData,TOptional<TArray<FAssetDependency>> && OverridePackageDependencies,UCookOnTheFlyServer & COTFS)
```

AST · строки 489–497

```
494 Вызывает Generator.UpdateAssetRegistryData(PackageName, Package, CookResult, SavePackageResult, MoveTemp(AssetDatasFromSave), MoveTemp(OverrideAssetPackageData), MoveTemp(OverridePackageDependencies), COTFS)
```

<a id="sym-1136962"></a>

## UE::Cook::FAssetRegistryReporterRemote::FAssetRegistryReporterRemote

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 506 · prototype

```
UE::Cook::FAssetRegistryReporterRemote::FAssetRegistryReporterRemote(FCookWorkerClient & InClient,const ITargetPlatform * InTargetPlatform)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117062)

<a id="sym-1136963"></a>

## UE::Cook::FAssetRegistryReporterRemote::UpdateAssetRegistryData

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 508 · prototype

```
void UE::Cook::FAssetRegistryReporterRemote::UpdateAssetRegistryData(FName PackageName,const UPackage * Package,UE::Cook::ECookResult CookResult,FSavePackageResultStruct * SavePackageResult,TOptional<TArray<FAssetData>> && AssetDatasFromSave,TOptional<FAssetPackageData> && OverrideAssetPackageData,TOptional<TArray<FAssetDependency>> && OverridePackageDependencies,UCookOnTheFlyServer & COTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117063)

<a id="sym-1136964"></a>

## UE::Cook::FAssetRegistryPackageMessage::Write

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 524 · prototype

```
void UE::Cook::FAssetRegistryPackageMessage::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117064)

<a id="sym-1136965"></a>

## UE::Cook::FAssetRegistryPackageMessage::TryRead

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 525 · prototype

```
bool UE::Cook::FAssetRegistryPackageMessage::TryRead(FCbObjectView Object)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117065)

<a id="sym-1136966"></a>

## UE::Cook::FAssetRegistryPackageMessage::GetMessageType

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 526 · function

```
FGuid UE::Cook::FAssetRegistryPackageMessage::GetMessageType() const
```

AST · строки 526–526

```
526 Возвращает MessageType
```

<a id="sym-1136967"></a>

## UE::Cook::FAssetRegistryPackageMessage::GetDebugName

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 527 · function

```
const TCHAR * UE::Cook::FAssetRegistryPackageMessage::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AssetRegistryPackageMessage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает TEXT("AssetRegistryPackageMessage")
```

<a id="sym-1136968"></a>

## UE::Cook::FAssetRegistryMPCollector::FAssetRegistryMPCollector

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 544 · prototype

```
UE::Cook::FAssetRegistryMPCollector::FAssetRegistryMPCollector(UCookOnTheFlyServer & InCOTFS)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117066)

<a id="sym-1136969"></a>

## UE::Cook::FAssetRegistryMPCollector::GetMessageType

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 546 · function

```
FGuid UE::Cook::FAssetRegistryMPCollector::GetMessageType() const
```

AST · строки 546–546

```
546 Возвращает FAssetRegistryPackageMessage::MessageType
```

<a id="sym-1136970"></a>

## UE::Cook::FAssetRegistryMPCollector::GetDebugName

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 547 · function

```
const TCHAR * UE::Cook::FAssetRegistryMPCollector::GetDebugName() const
```

Возвращает результат TEXT с аргументами "AssetRegistry". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 547–547

```
547 Возвращает TEXT("AssetRegistry")
```

<a id="sym-1136971"></a>

## UE::Cook::FAssetRegistryMPCollector::ClientTickPackage

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 549 · prototype

```
void UE::Cook::FAssetRegistryMPCollector::ClientTickPackage(FMPCollectorClientTickPackageContext & Context)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117067)

<a id="sym-1136972"></a>

## UE::Cook::FAssetRegistryMPCollector::ServerReceiveMessage

Source/Editor/UnrealEd/Public/Commandlets/AssetRegistryGenerator.h, строка 550 · prototype

```
void UE::Cook::FAssetRegistryMPCollector::ServerReceiveMessage(FMPCollectorServerMessageContext & Context,FCbObjectView Message)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117068)

<a id="sym-1136973"></a>

## UCompileAllBlueprintsCommandlet::Main

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 19 · prototype

```
int32 UCompileAllBlueprintsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117182)

Комментарий исходника

```
Begin UCommandlet Interface
```

<a id="sym-1136974"></a>

## UCompileAllBlueprintsCommandlet::InitCommandLine

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 26 · prototype

```
void UCompileAllBlueprintsCommandlet::InitCommandLine(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117183)

Комментарий исходника

```
Handles setting config variables from the command line
@Param Params command line parameter string
```

<a id="sym-1136975"></a>

## UCompileAllBlueprintsCommandlet::InitKismetBlueprintCompiler

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 29 · prototype

```
void UCompileAllBlueprintsCommandlet::InitKismetBlueprintCompiler()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117193)

Комментарий исходника

```
Loads the Kismet Compiler Module
```

<a id="sym-1136976"></a>

## UCompileAllBlueprintsCommandlet::BuildBlueprintAssetList

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 32 · prototype

```
void UCompileAllBlueprintsCommandlet::BuildBlueprintAssetList()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117188)

Комментарий исходника

```
Stores FAssetData for every BlueprintAsset inside of the BlueprintAssetList member variable
```

<a id="sym-1136977"></a>

## UCompileAllBlueprintsCommandlet::BuildBlueprints

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 35 · prototype

```
void UCompileAllBlueprintsCommandlet::BuildBlueprints()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117187)

Комментарий исходника

```
Loads and builds all blueprints in the BlueprintAssetList member variable
```

<a id="sym-1136978"></a>

## UCompileAllBlueprintsCommandlet::ShouldBuildAsset

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 41 · prototype

```
bool UCompileAllBlueprintsCommandlet::ShouldBuildAsset(FAssetData const & Asset) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117189)

Комментарий исходника

```
Determines if we should try and Load / Build the asset based on config variables 
@Param Asset What asset to check
@Return True if we should build the asset
```

<a id="sym-1136979"></a>

## UCompileAllBlueprintsCommandlet::CompileBlueprint

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 46 · prototype

```
void UCompileAllBlueprintsCommandlet::CompileBlueprint(UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117192)

Комментарий исходника

```
Handles attempting to compile an individual blueprint asset.
@Param Blueprint Asset that is compiled.
```

<a id="sym-1136980"></a>

## UCompileAllBlueprintsCommandlet::ParseTagPairs

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 52 · prototype

```
void UCompileAllBlueprintsCommandlet::ParseTagPairs(const FString & FullTagString,TArray<TPair<FString,TArray<FString>>> & OutputAssetTags)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117184)

Комментарий исходника

```
Handles parsing out a string of command line tag pairs into the passed in output tag collection. Breaks these tags into a tag and a value to expect, or just a tag if any value will do.
@Param FullTagString The string from the commandline that needs to be parsed
@Param OutputAssetTags The collection of asset tags to output results to
```

<a id="sym-1136981"></a>

## UCompileAllBlueprintsCommandlet::ParseIgnoreFolders

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 57 · prototype

```
void UCompileAllBlueprintsCommandlet::ParseIgnoreFolders(const FString & FullIgnoreFolderString)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117185)

Комментарий исходника

```
Handles parsing out a string of ignore folders and puts it into the IgnoreFolders member variable
@Param FullIgnoreFolderString the string passedi n from the commandline to parse out individual folder names from
```

<a id="sym-1136982"></a>

## UCompileAllBlueprintsCommandlet::ParseAllowList

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 62 · prototype

```
void UCompileAllBlueprintsCommandlet::ParseAllowList(const FString & ListFilePath)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117186)

Комментарий исходника

```
Handles parsing out all the different files to allow from a file. These files will not be built. 
@Param ListFilePath the filepath to parse an allow list from
```

<a id="sym-1136983"></a>

## UCompileAllBlueprintsCommandlet::CheckHasTagInList

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 69 · prototype

```
bool UCompileAllBlueprintsCommandlet::CheckHasTagInList(FAssetData const & Asset,const TArray<TPair<FString,TArray<FString>>> & TagCollectionToCheck) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117190)

Комментарий исходника

```
Checks if the passed in asset has any tag inside of the passed in tag collection. 
@Param Asset  Asset to check all tags of
@Param TagCollectionToCheck Which Tag Collection to check
@Return True if it contains a match from the tag collection. False otherwise
```

<a id="sym-1136984"></a>

## UCompileAllBlueprintsCommandlet::IsAssetAllowed

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 75 · prototype

```
bool UCompileAllBlueprintsCommandlet::IsAssetAllowed(FAssetData const & Asset) const
```

[Разбор связанной реализации](symbols-1118.md#sym-1117191)

Комментарий исходника

```
Checks if the passed in asset is included in the allow list.
@Param Asset  Asset to check against the allow list
@Return True if the asset is in the list. False otherwise.
```

<a id="sym-1136985"></a>

## UCompileAllBlueprintsCommandlet::LogResults

Source/Editor/UnrealEd/Public/Commandlets/CompileAllBlueprintsCommandlet.h, строка 78 · prototype

```
void UCompileAllBlueprintsCommandlet::LogResults()
```

[Разбор связанной реализации](symbols-1118.md#sym-1117194)

Комментарий исходника

```
Handles outputting the results to the log
```

<a id="sym-1136986"></a>

## UDetectOrphanedLocalizedAssetsCommandlet::Main

Source/Editor/UnrealEd/Public/Commandlets/DetectOrphanedLocalizedAssetsCommandlet.h, строка 16 · prototype

```
int32 UDetectOrphanedLocalizedAssetsCommandlet::Main(const FString & Params)
```

[Разбор связанной реализации](symbols-1118.md#sym-1117333)

Комментарий исходника

```
~ Begin UCommandlet Interface
```

<a id="sym-1136987"></a>

## FObjectResourceStat::FObjectResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 27 · prototype

```
FObjectResourceStat::FObjectResourceStat(FName InClassName,const FString & InResourceName,int32 InResourceSize)
```

Комментарий исходника

```
Standard Constructor
```

<a id="sym-1136988"></a>

## FObjectResourceStat::FObjectResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 30 · function

```
FObjectResourceStat::FObjectResourceStat(const FObjectResourceStat & Other)
```

AST · строки 30–35

```
32 Записывает в ResourceNameIndex значение Other.ResourceNameIndex
33 Записывает в ClassName значение Other.ClassName
34 Записывает в ResourceSize значение Other.ResourceSize
```

<a id="sym-1136989"></a>

## FPackageResourceStat::FPackageResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 59 · function

```
FPackageResourceStat::FPackageResourceStat(FName InPackageName)
```

AST · строки 59–61

```
60 Инициализирует — : PackageName(InPackageName)
61 Пустое тело функции.
```

<a id="sym-1136990"></a>

## FPackageResourceStat::AddResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 72 · prototype

```
struct:FObjectResourceStat * FPackageResourceStat::AddResourceStat(FName ResourceClassName,const FString & ResourcePathName,int32 ResourceSize)
```

Комментарий исходника

```
Creates a new resource stat using the specified parameters.

@param	ResourceClassName	the name of the class for the resource
@param	ResourcePathName	the complete path name for the resource
@param	ResourceSize		the size on disk for the resource

@return	a pointer to the FObjectResourceStat that was added
```

<a id="sym-1136991"></a>

## FKismetResourceStat::FKismetResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 86 · function

```
FKismetResourceStat::FKismetResourceStat(FName InObjectName)
```

AST · строки 86–88

```
87 Инициализирует — : ObjectName(InObjectName), ReferenceCount(0)
88 Пустое тело функции.
```

<a id="sym-1136992"></a>

## FKismetResourceStat::FKismetResourceStat

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 90 · function

```
FKismetResourceStat::FKismetResourceStat(FName InObjectName,int32 InRefCount)
```

AST · строки 90–92

```
91 Инициализирует — : ObjectName(InObjectName), ReferenceCount(InRefCount)
92 Пустое тело функции.
```

<a id="sym-1136993"></a>

## FResourceStatReporter::CreateReport

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 124 · prototype

```
bool FResourceStatReporter::CreateReport(const TArray<struct FPackageResourceStat> & ResourceStats)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1136994"></a>

## FResourceStatReporter::FResourceStatReporter

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 127 · function

```
FResourceStatReporter::FResourceStatReporter()
```

AST · строки 127–129

```
128 Инициализирует — : OutputType(OUTPUTTYPE_Log)
129 Пустое тело функции.
```

<a id="sym-1136995"></a>

## FResourceStatReporter::~FResourceStatReporter

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 132 · prototype

```
FResourceStatReporter::~FResourceStatReporter()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1136996"></a>

## FResourceStatReporter_TotalMemoryPerAsset::CreateReport

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 147 · prototype

```
bool FResourceStatReporter_TotalMemoryPerAsset::CreateReport(const TArray<struct FPackageResourceStat> & ResourceStats)
```

Комментарий исходника

```
Creates a report using the specified stats.  The type of report created depends on the reporter type.

@param	ResourceStats	the list of resource stats to create a report for.

@return	true if the report was created successfully; false otherwise.
```

<a id="sym-1136997"></a>

## FResourceStatReporter_AssetDuplication::CreateReport

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 162 · prototype

```
bool FResourceStatReporter_AssetDuplication::CreateReport(const TArray<struct FPackageResourceStat> & ResourceStats)
```

Комментарий исходника

```
Creates a report using the specified stats.  The type of report created depends on the reporter type.

@param	ResourceStats	the list of resource stats to create a report for.

@return	true if the report was created successfully; false otherwise.
```

<a id="sym-1136998"></a>

## FResourceDiskSize::FResourceDiskSize

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 171 · function

```
FResourceDiskSize::FResourceDiskSize(FName InClassName)
```

AST · строки 171–173

```
172 Инициализирует — : ClassName(InClassName.ToString()), TotalSize(0)
173 Пустое тело функции.
```

<a id="sym-1136999"></a>

## FResourceDiskSize::FResourceDiskSize

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 176 · function

```
FResourceDiskSize::FResourceDiskSize(const FResourceDiskSize & Other)
```

AST · строки 176–180

```
178 Записывает в ClassName значение Other.ClassName
179 Записывает в TotalSize значение Other.TotalSize
```

<a id="sym-1137000"></a>

## FObjectReference::FObjectReference

Source/Editor/UnrealEd/Public/Commandlets/EditorCommandlets.h, строка 196 · function

```
FObjectReference::FObjectReference(UObject * InObject)
```

AST · строки 196–203

```
197 Инициализирует — : Object(InObject)
199 Если ( Object != NULL )
201   Записывает в ObjectPathName значение Object->GetPathName()
```

